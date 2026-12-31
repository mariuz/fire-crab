//! The engine's conversion of outer joins under the booleans above them.
//!
//! `RseNode::pass1Source` (jrd/RecordSourceNodes.cpp) looks at the
//! booleans of the scope above an outer join - the WHERE, and the ON of
//! an inner join that is not flattened into its parent - and when one of
//! them cannot be true for a NULL-padded row it changes the join:
//!
//! * a FULL join whose LEFT side such a boolean names becomes LEFT;
//! * then, when one names the RIGHT side, a LEFT join becomes INNER and a
//!   FULL join (still FULL) swaps its sides and becomes LEFT.
//!
//! "Cannot be true for a NULL" is `ignoreNulls` (dsql/BoolNodes.h,
//! dsql/ExprNodes.h): a comparison holding a field of the streams in
//! either operand, an OR whose every branch does, an IN whose argument
//! (or every item) does, an AND or a NOT with a part that does. IS NULL,
//! IS [NOT] DISTINCT FROM, COALESCE, CASE, DECODE, UDFs and subqueries
//! never do. Fire-crab reads the FROM chain as the engine's nesting of
//! RseNodes: `((A J1 B) J2 C)`, the last join outermost, the query's own
//! RseNode (inner, its boolean the WHERE) above them all.

/// The FROM chain `from` with each outer join converted as the engine
/// converts it under `where_s`. Unchanged when no join converts. An error
/// for what is not read here: a boolean that names an optional side in a
/// form this does not judge, a RIGHT join in a longer chain, a FULL join
/// that would swap its sides inside a chain.
pub fn convert_outer_joins(from: &str, where_s: Option<&str>) -> Result<String, String> {
    let up = from.to_ascii_uppercase();
    if !(up.contains(" LEFT ") || up.contains(" FULL ")) {
        return Ok(from.to_string());
    }
    let mut links = split_chain(from).ok_or("an outer join chain not read for its conversion")?;
    // a RIGHT join is the LEFT one with its sides exchanged (DSQL); one as
    // the LAST link is read here (a FULL one swapped is written so)
    if links.len() > 2 && links[..links.len() - 1].iter().any(|l| l.kind == Kind::Right) {
        return Err("a RIGHT join in a chain: its conversion unconverted".into());
    }
    let aliases: Vec<String> = links.iter().map(|l| l.alias.clone()).collect();
    let mut visible: Vec<String> = where_s.map(conjuncts).unwrap_or_default();
    // the parent of the last join is the query's RseNode, an inner one
    let mut parent_outer = false;
    let mut swapped = false;
    for k in (1..links.len()).rev() {
        let mut kind = links[k].kind;
        let decide = |streams: &[String], visible: &[String]| -> Result<bool, String> {
            let mut any = false;
            for b in visible {
                match ignores_nulls(b, streams) {
                    Some(true) => any = true,
                    Some(false) => {}
                    None => return Err("a boolean over an outer join's side not read for its conversion".into()),
                }
            }
            Ok(any)
        };
        if kind == Kind::Right && links.len() > 2 {
            // `<head> RIGHT JOIN T` is `T LEFT JOIN <head>`: INNER when a
            // boolean rejects the head's NULLs
            if decide(&aliases[..k], &visible)? {
                kind = Kind::Inner;
                links[k].kind = kind;
            }
        } else if matches!(kind, Kind::Left | Kind::Full) {
            let left = &aliases[..k];
            let right = std::slice::from_ref(&aliases[k]);
            if kind == Kind::Full && decide(left, &visible)? {
                kind = Kind::Left;
            }
            if decide(right, &visible)? {
                if kind == Kind::Full {
                    if k == 1 {
                        swapped = true;
                        kind = Kind::Left;
                    } else if k == links.len() - 1 {
                        // the last link swapped: `<head> RIGHT JOIN T`
                        kind = Kind::Right;
                    } else {
                        return Err("a FULL join the WHERE swaps inside a chain unconverted".into());
                    }
                } else {
                    kind = Kind::Inner;
                }
            }
            links[k].kind = kind;
        }
        let outer = kind != Kind::Inner;
        // an inner join under an outer one is not flattened: its pass1
        // pushes its ON for the joins nested in it
        if !outer && parent_outer {
            if let Some(on) = &links[k].on {
                visible.extend(conjuncts(on));
            }
        }
        parent_outer = outer;
    }
    let mut out = String::new();
    if swapped {
        // `A FULL JOIN B ON c` under a boolean on B: `B LEFT JOIN A ON c`
        out.push_str(&links[1].source);
        out.push_str(" LEFT JOIN ");
        out.push_str(&links[0].source);
        out.push_str(" ON ");
        out.push_str(links[1].on.as_deref().unwrap_or(""));
    } else {
        out.push_str(&links[0].source);
    }
    for l in &links[if swapped { 2 } else { 1 }..] {
        out.push_str(match l.kind {
            Kind::Inner => " JOIN ",
            Kind::Left => " LEFT JOIN ",
            Kind::Right => " RIGHT JOIN ",
            Kind::Full => " FULL JOIN ",
        });
        out.push_str(&l.source);
        if let Some(on) = &l.on {
            out.push_str(" ON ");
            out.push_str(on);
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Inner,
    Left,
    Right,
    Full,
}

struct Link {
    /// `TABLE [AS] ALIAS` as written
    source: String,
    /// the alias, or the table where there is none, upper case
    alias: String,
    /// the kind of the join that attaches this source (the first: Inner)
    kind: Kind,
    on: Option<String>,
}

/// `A a JOIN B b ON .. LEFT OUTER JOIN C c ON ..` into its links; None for
/// a comma, a derived table, an ON with a nested JOIN.
fn split_chain(from: &str) -> Option<Vec<Link>> {
    let up = from.to_ascii_uppercase();
    if up.contains(',') || up.contains('(') && up.contains("SELECT") {
        return None;
    }
    let mut parts = Vec::new();
    let mut at = 0;
    while let Some(p) = up[at..].find(" JOIN ") {
        parts.push((at, at + p));
        at += p + 6;
    }
    parts.push((at, up.len()));
    let mut links = Vec::new();
    let mut kind = Kind::Inner;
    for (n, &(s, e)) in parts.iter().enumerate() {
        let text = &from[s..e];
        let mut words: Vec<&str> = text.split_whitespace().collect();
        // this piece ends in the next join's kind words
        let mut next = Kind::Inner;
        if n + 1 < parts.len() {
            if words.last().is_some_and(|w| w.eq_ignore_ascii_case("OUTER")) {
                words.pop();
            }
            match words.last().map(|w| w.to_ascii_uppercase()).as_deref() {
                Some("LEFT") => { next = Kind::Left; words.pop(); }
                Some("RIGHT") => { next = Kind::Right; words.pop(); }
                Some("FULL") => { next = Kind::Full; words.pop(); }
                Some("INNER") => { words.pop(); }
                _ => {}
            }
        }
        let on_at = words.iter().position(|w| w.eq_ignore_ascii_case("ON"));
        let (src, on) = match on_at {
            Some(i) => (&words[..i], Some(words[i + 1..].join(" "))),
            None => (&words[..], None),
        };
        if src.is_empty() || src.len() > 3 || (n > 0) != on.is_some() {
            return None;
        }
        let alias = src.last()?.trim_matches('"').to_ascii_uppercase();
        links.push(Link { source: src.join(" "), alias, kind, on });
        kind = next;
    }
    Some(links)
}

/// The top-level conjuncts of a boolean.
fn conjuncts(b: &str) -> Vec<String> {
    split_top(b, "AND").into_iter().map(|s| s.trim().to_string()).collect()
}

/// `b` split at the top-level (outside parentheses and literals, and not
/// the AND of a BETWEEN) occurrences of the keyword `kw`.
fn split_top(b: &str, kw: &str) -> Vec<String> {
    let up = b.to_ascii_uppercase();
    let bytes = up.as_bytes();
    let mut out = Vec::new();
    let (mut depth, mut quote, mut start, mut between) = (0i32, false, 0usize, 0i32);
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if quote {
            if c == b'\'' {
                quote = false;
            }
        } else if c == b'\'' {
            quote = true;
        } else if c == b'(' {
            depth += 1;
        } else if c == b')' {
            depth -= 1;
        } else if depth == 0 && word_at(&up, i, "BETWEEN") {
            between += 1;
        } else if depth == 0 && word_at(&up, i, kw) {
            if kw == "AND" && between > 0 {
                between -= 1;
            } else {
                out.push(b[start..i].to_string());
                start = i + kw.len();
            }
        }
        i += 1;
    }
    out.push(b[start..].to_string());
    out
}

fn word_at(up: &str, i: usize, w: &str) -> bool {
    let b = up.as_bytes();
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c == b'.' || c == b'"';
    b[i..].starts_with(w.as_bytes())
        && (i == 0 || !ident(b[i - 1]))
        && b.get(i + w.len()).is_none_or(|c| !ident(*c))
}

/// Whether the boolean `b` ignores NULLs of `streams` (aliases, upper
/// case) - the engine's `ignoreNulls`. None for a form not judged here.
fn ignores_nulls(b: &str, streams: &[String]) -> Option<bool> {
    let mut b = b.trim();
    while let Some(inner) = b.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
        if !balanced(inner) {
            break;
        }
        b = inner.trim();
    }
    if !mentions(b, streams) {
        return Some(false);
    }
    let ors = split_top(b, "OR");
    if ors.len() > 1 {
        let r: Vec<Option<bool>> = ors.iter().map(|o| ignores_nulls(o, streams)).collect();
        return if r.contains(&Some(false)) { Some(false) } else if r.contains(&None) { None } else { Some(true) };
    }
    let ands = split_top(b, "AND");
    if ands.len() > 1 {
        let r: Vec<Option<bool>> = ands.iter().map(|a| ignores_nulls(a, streams)).collect();
        return if r.contains(&Some(true)) { Some(true) } else if r.contains(&None) { None } else { Some(false) };
    }
    let up = b.to_ascii_uppercase();
    if let Some(rest) = up.strip_prefix("NOT ") {
        return ignores_nulls(&b[b.len() - rest.len()..], streams);
    }
    // IS [NOT] NULL, IS [NOT] DISTINCT FROM: never
    if (0..up.len()).any(|i| word_at(&up, i, "IS")) {
        let after = up.split_whitespace().skip_while(|w| *w != "IS").nth(1);
        return match after {
            Some("NULL" | "DISTINCT") => Some(false),
            Some("NOT") => match up.split_whitespace().skip_while(|w| *w != "IS").nth(2) {
                Some("NULL" | "DISTINCT") => Some(false),
                _ => None,
            },
            _ => None,
        };
    }
    // a function, CASE, a subquery: not judged (some never ignore NULLs)
    let fn_call = up.char_indices().any(|(i, c)| {
        c == '(' && up[..i].trim_end().ends_with(|p: char| p.is_ascii_alphanumeric() || p == '_' || p == '"')
            && !up[..i].trim_end().ends_with(" IN") && !up[..i].trim_end().ends_with(" NOT IN")
    });
    if fn_call || up.contains("SELECT") || (0..up.len()).any(|i| word_at(&up, i, "CASE")) {
        return None;
    }
    if let Some(p) = (0..up.len()).find(|&i| word_at(&up, i, "IN")) {
        let arg = &b[..p];
        if mentions(arg, streams) {
            return Some(true);
        }
        let list = b[p + 2..].trim().strip_prefix('(')?.strip_suffix(')')?;
        return Some(list.split(',').all(|it| mentions(it, streams)));
    }
    let comparison = ["=", "<", ">"].iter().any(|o| up.contains(o))
        || ["BETWEEN", "LIKE", "CONTAINING", "STARTING", "SIMILAR"]
            .iter()
            .any(|w| (0..up.len()).any(|i| word_at(&up, i, w)));
    if comparison {
        // a field of the streams in an operand (mentions, above)
        return Some(true);
    }
    None
}

fn balanced(s: &str) -> bool {
    let mut d = 0i32;
    for c in s.chars() {
        match c {
            '(' => d += 1,
            ')' => {
                d -= 1;
                if d < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    d == 0
}

/// Whether `b` names a column of one of `streams` as `ALIAS.COL`.
fn mentions(b: &str, streams: &[String]) -> bool {
    let up = b.to_ascii_uppercase();
    let mut quote = false;
    let mut tok = String::new();
    let mut hit = false;
    for c in up.chars().chain(std::iter::once(' ')) {
        if quote {
            quote = c != '\'';
            continue;
        }
        if c == '\'' {
            quote = true;
            tok.clear();
            continue;
        }
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.' | '"') {
            tok.push(c);
        } else {
            if let Some((q, _)) = tok.split_once('.') {
                hit |= streams.iter().any(|s| s == q.trim_matches('"'));
            }
            tok.clear();
        }
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_and_left_under_a_where() {
        let f = "T0 A0 FULL JOIN T1 A1 ON A1.ID = A0.ID";
        assert_eq!(convert_outer_joins(f, None).unwrap(), f);
        assert_eq!(convert_outer_joins(f, Some("A0.ID IS NULL")).unwrap(), f);
        assert_eq!(convert_outer_joins(f, Some("A0.ID < 50")).unwrap(), "T0 A0 LEFT JOIN T1 A1 ON A1.ID = A0.ID");
        assert_eq!(convert_outer_joins(f, Some("A1.V BETWEEN 2 AND 9")).unwrap(), "T1 A1 LEFT JOIN T0 A0 ON A1.ID = A0.ID");
        assert_eq!(convert_outer_joins(f, Some("A0.V = 3 AND A1.ID = 7")).unwrap(), "T0 A0 JOIN T1 A1 ON A1.ID = A0.ID");
        assert_eq!(convert_outer_joins(f, Some("A0.V = 3 OR A1.ID = 7")).unwrap(), f);
        assert_eq!(convert_outer_joins(f, Some("(A1.V = 3 OR A1.ID = 7)")).unwrap(), "T1 A1 LEFT JOIN T0 A0 ON A1.ID = A0.ID");
        assert_eq!(convert_outer_joins(f, Some("A1.ID IN (1, 2)")).unwrap(), "T1 A1 LEFT JOIN T0 A0 ON A1.ID = A0.ID");
        assert_eq!(convert_outer_joins(f, Some("A1.ID IS NOT DISTINCT FROM 1")).unwrap(), f);
        assert!(convert_outer_joins(f, Some("COALESCE(A1.ID, 0) = 1")).is_err());
        let l = "T0 A0 LEFT JOIN T1 A1 ON A1.ID = A0.ID LEFT JOIN T2 A2 ON A2.V = A1.ID";
        assert_eq!(convert_outer_joins(l, Some("A2.V = 3")).unwrap(), "T0 A0 LEFT JOIN T1 A1 ON A1.ID = A0.ID JOIN T2 A2 ON A2.V = A1.ID");
        // the outer LEFT kept: the inner join under it pushes nothing
        assert_eq!(convert_outer_joins(l, Some("A0.V = 3")).unwrap(), l);
        // an inner join under an outer one: its ON converts the join in it
        let j = "T0 A0 FULL JOIN T1 A1 ON A1.ID = A0.ID JOIN T2 A2 ON A2.V = A1.ID LEFT JOIN T3 A3 ON A3.ID = A0.ID";
        assert_eq!(
            convert_outer_joins(j, None).unwrap(),
            "T1 A1 LEFT JOIN T0 A0 ON A1.ID = A0.ID JOIN T2 A2 ON A2.V = A1.ID LEFT JOIN T3 A3 ON A3.ID = A0.ID"
        );
        // a last FULL link a WHERE on its stream swaps: written RIGHT, and
        // read back unchanged (the conversion is idempotent)
        let r = "T0 A0 LEFT JOIN T1 A1 ON A1.ID = A0.ID FULL JOIN T2 A2 ON A2.V = A0.ID";
        let rr = "T0 A0 LEFT JOIN T1 A1 ON A1.ID = A0.ID RIGHT JOIN T2 A2 ON A2.V = A0.ID";
        assert_eq!(convert_outer_joins(r, Some("A2.V = 3")).unwrap(), rr);
        assert_eq!(convert_outer_joins(rr, Some("A2.V = 3")).unwrap(), rr);
        // ... and INNER where the head's NULLs are rejected too
        assert_eq!(convert_outer_joins(r, Some("A2.V = 3 AND A0.V = 1")).unwrap(), "T0 A0 LEFT JOIN T1 A1 ON A1.ID = A0.ID JOIN T2 A2 ON A2.V = A0.ID");
        // ... but not when the inner join is flattened into the query
        let k = "T0 A0 FULL JOIN T1 A1 ON A1.ID = A0.ID JOIN T2 A2 ON A2.V = A1.ID";
        assert_eq!(convert_outer_joins(k, None).unwrap(), k);
    }
}
