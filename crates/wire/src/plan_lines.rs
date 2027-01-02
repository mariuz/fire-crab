//! THE PLAN OF A WHOLE STATEMENT, put together of the plans of its parts
//! (measured on 2182; gate serve-real-planlines).
//!
//! What one table or one join reads is opt's and the plan's to say
//! ([simple_plan_line]); this is the grammar around it:
//!
//! - a subquery that stays one has a line of its own, before the line of the
//!   statement that holds it, in the order of the text;
//! - an IN or EXISTS among the WHERE's conjuncts that an equality ties to the
//!   outer streams is a semi-join (RseNode::processPossibleJoins): `HASH
//!   (<outer>, <inner>)`, or `JOIN` where the inner side reads an index by it;
//!   the last such conjunct is the innermost;
//! - a derived table, a CTE or a view puts its name before those of its
//!   streams. One that is a plain select is planned with the outer query, its
//!   columns' expressions in their places; a grouped, DISTINCT, limited or
//!   united one on its own;
//! - the members of a UNION are one list; DISTINCT, a UNION without ALL, a
//!   GROUP BY, the order of a window and an ORDER BY are a SORT each, and of
//!   the last an ORDER BY the sort below delivers is none.
//!
//! `None` wherever the text has more than this reads.

use super::*;

/// Added to the depth of a query inside a subquery that stays one: its own
/// INs are not joined.
const SUB: usize = 100;

/// The lines of the subqueries, and what the statement itself reads, as the
/// line has it after `PLAN `.
struct Read {
    subs: Vec<String>,
    line: String,
}

/// A name of the FROM list that is no table: the body, and what its streams
/// are shown under (`None`: a derived table without a name).
#[derive(Clone)]
pub(super) struct Named {
    pub name: String,
    pub def: ViewDef,
    pub shown: Option<String>,
}

pub(super) fn composed_plan_text(db: &Option<Database>, sql: &str) -> Option<String> {
    let text = sql.trim().trim_end_matches(';').trim();
    if text.contains("--") || text.contains("/*") {
        return None;
    }
    let read = match statement_reads(text) {
        Some((set, select)) => {
            let mut subs = Vec::new();
            without_subqueries(&set, &mut |q| {
                let r = query(db, q, &[], SUB)?;
                subs.extend(r.subs);
                subs.push(r.line);
                Some(())
            })?;
            let mut r = query(db, &select, &[], 0)?;
            subs.append(&mut r.subs);
            r.subs = subs;
            r
        }
        None => query(db, text, &[], 0)?,
    };
    Some(read.subs.iter().chain([&read.line]).map(|l| format!("\nPLAN {l}")).collect())
}

/// An UPDATE or a DELETE as the query of its rows, and its SET clause.
fn statement_reads(text: &str) -> Option<(String, String)> {
    let up = mask_literals(&text.to_ascii_uppercase());
    if find_word(&up, "INSERT", 0) == Some(0) && find_word_depth0(&up, "RETURNING", 0).is_none() {
        return Some((String::new(), text[find_word_depth0(&up, "SELECT", 0)?..].to_string()));
    }
    let cut = ["RETURNING", "PLAN", "ORDER", "ROWS"].iter().filter_map(|w| find_word_depth0(&up, w, 0)).min();
    if find_word(&up, "UPDATE", 0) == Some(0) {
        if cut.is_some() || find_word(&up, "OR", 0) == Some("UPDATE ".len()) {
            return None;
        }
        let set = find_word_depth0(&up, "SET", 0)?;
        let wher = find_word_depth0(&up, "WHERE", set).unwrap_or(text.len());
        Some((text[set + 3..wher].to_string(), format!("SELECT 1 FROM {} {}", text[6..set].trim(), &text[wher..])))
    } else if find_word(&up, "DELETE", 0) == Some(0) && cut.is_none() {
        let from = find_word(&up, "FROM", 0)?;
        Some((String::new(), format!("SELECT 1 {}", &text[from..])))
    } else {
        None
    }
}

/// `text` with each outermost `(SELECT ..)` of it taken by `of` and a 1 in
/// its place (a comparison for a whole EXISTS).
fn without_subqueries(text: &str, of: &mut dyn FnMut(&str) -> Option<()>) -> Option<String> {
    let masked = mask_literals(&text.to_ascii_uppercase());
    let b = masked.as_bytes();
    let mut out = String::new();
    let (mut last, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'(' {
            let inside = masked[i + 1..].trim_start();
            if find_word(inside, "SELECT", 0) == Some(0) || find_word(inside, "WITH", 0) == Some(0) {
                let close = matching_paren(b, i)?;
                of(text[i + 1..close].trim())?;
                let before = masked[..i].trim_end();
                if before.ends_with("EXISTS") {
                    out.push_str(&text[last..before.len() - "EXISTS".len()]);
                    out.push_str(" 1 = 1 ");
                } else {
                    out.push_str(&text[last..i]);
                    out.push_str(if before.ends_with(" IN") { " (1) " } else { " 1 " });
                }
                last = close + 1;
                i = close;
            }
        }
        i += 1;
    }
    out.push_str(&text[last..]);
    Some(out)
}

fn has_subquery(text: &str) -> bool {
    let mut some = false;
    without_subqueries(text, &mut |_| {
        some = true;
        Some(())
    });
    some
}

/// What stands between the outer parentheses, or a whole `SORT (..)`.
fn bare(line: &str) -> &str {
    line.strip_prefix('(').and_then(|l| l.strip_suffix(')')).unwrap_or(line)
}

fn sort(line: &str) -> String {
    format!("SORT ({})", bare(line))
}

/// The conjuncts of a WHERE.
fn conjuncts(w: &str) -> Vec<String> {
    let up = mask_literals(&w.to_ascii_uppercase());
    let (mut out, mut at, mut from) = (Vec::new(), 0, 0);
    while let Some(k) = find_word_depth0(&up, "AND", from) {
        from = k + 3;
        // (the AND of a BETWEEN)
        let open = up[at..k].rfind("BETWEEN").is_some_and(|b| find_word_depth0(&up[at..k], "AND", b).is_none() && find_word_depth0(&up[at..k], "BETWEEN", 0).is_some());
        if !open {
            out.push(w[at..k].trim().to_string());
            at = from;
        }
    }
    out.push(w[at..].trim().to_string());
    // one in parentheses of its own
    out.into_iter()
        .flat_map(|c| match c.strip_prefix('(') {
            Some(_) if matching_paren(mask_literals(&c).as_bytes(), 0) == Some(c.len() - 1) && find_word_depth0(&mask_literals(&c[1..c.len() - 1].to_ascii_uppercase()), "OR", 0).is_none() => {
                conjuncts(&c[1..c.len() - 1])
            }
            _ => vec![c],
        })
        .collect()
}

/// A stream as the references of a query see it.
struct Seen {
    name: String,
    source: String,
    cols: Vec<String>,
}

/// The tables of a FROM list with their aliases, however they are joined.
fn from_items(table: &str) -> Option<Vec<FromItem>> {
    let up = mask_literals(&table.to_ascii_uppercase());
    if up.contains('"') {
        return None;
    }
    let (mut cuts, mut depth) = (vec![(0, 0)], 0i32);
    for (i, c) in up.bytes().enumerate() {
        match c {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b',' if depth == 0 => cuts.push((i, 1)),
            b'J' if depth == 0 && find_word(&up[i..], "JOIN", 0) == Some(0) && (i == 0 || !up.as_bytes()[i - 1].is_ascii_alphanumeric() && up.as_bytes()[i - 1] != b'_') => cuts.push((i, 4)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (n, (at, skip)) in cuts.iter().enumerate() {
        let end = cuts.get(n + 1).map_or(up.len(), |c| c.0);
        let piece = &table[at + skip..end];
        let piece = &piece[..find_word_depth0(&up[at + skip..end], "ON", 0).unwrap_or(piece.len())];
        let words: Vec<&str> = piece
            .split_whitespace()
            .filter(|w| !["INNER", "LEFT", "RIGHT", "FULL", "OUTER", "CROSS", "AS"].iter().any(|k| w.eq_ignore_ascii_case(k)))
            .collect();
        let (name, alias) = match words.as_slice() {
            [t] => (t, None),
            [t, a] => (t, Some(a.to_string())),
            _ => return None,
        };
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$')) {
            return None;
        }
        out.push(FromItem { name: name.to_string(), alias, on: None });
    }
    Some(out)
}

/// The names and columns of a FROM list.
fn seen(db: &Option<Database>, table: &str, names: &[Named]) -> Option<Vec<Seen>> {
    let d = db.as_ref()?;
    let mut out = Vec::new();
    for it in from_items(table)? {
        let canon = canon_ident(&it.name)?;
        let name = it.alias.clone().unwrap_or_else(|| it.name.clone()).to_ascii_uppercase();
        let (source, cols) = match names.iter().find(|n| n.name.eq_ignore_ascii_case(&canon)) {
            Some(n) => (format!("({}) Z", n.def.source), n.def.cols.clone()),
            None if is_view(d, &canon) => (it.name.clone(), view_of(d, &canon)?.cols),
            None => (it.name.clone(), d.relation_meta(&canon)?.columns.iter().map(|c| c.name.to_ascii_uppercase()).collect()),
        };
        out.push(Seen { name, source, cols });
    }
    Some(out)
}

/// A value of the type of `<column>` of `source`, for a reference to another
/// query's stream: what it is compared with picks the same index.
fn value_like(db: &Option<Database>, source: &str, col: &str) -> Option<&'static str> {
    let q = format!("SELECT {col} FROM {source}");
    let mut ps: Vec<Option<Descriptor>> = Vec::new();
    let plan = plan_query_inner(&q, db, &mut ps)?;
    Some(match output_cols_of(&plan).first()?.sql_type & !1 {
        448 | 452 => "'1'",
        496 | 500 | 580 | 480 | 482 | 530 | 32752 | 32760 | 32762 => "1",
        570 => "DATE '2001-01-01'",
        560 => "TIME '01:01:01'",
        510 => "TIMESTAMP '2001-01-01 01:01:01'",
        32764 => "TRUE",
        _ => return None,
    })
}

/// `text`'s references to the streams of `outer` that none of `inner` is
/// meant by, as values; whether there were any.
fn outer_as_values(db: &Option<Database>, text: &str, inner: &[Seen], outer: &[Seen]) -> Option<(String, bool)> {
    let (any, fail) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    let out = map_column_refs(text, &|q, c| {
        let has = |s: &Seen| match q {
            Some(q) => s.name.eq_ignore_ascii_case(q),
            None => s.cols.iter().any(|x| x.eq_ignore_ascii_case(c)),
        };
        if inner.iter().any(has) {
            return None;
        }
        let of = outer.iter().find(|s| has(s))?;
        any.set(true);
        let v = value_like(db, &of.source, c);
        fail.set(fail.get() || v.is_none());
        v.map(str::to_string)
    });
    (!fail.get()).then(|| (out, any.get()))
}

/// The streams of a query and all its subqueries' own (the names that hide an
/// outer one).
fn all_seen(db: &Option<Database>, sql: &str, names: &[Named]) -> Option<Vec<Seen>> {
    let mut out = Vec::new();
    let members = split_union(sql).map(|(m, _)| m).unwrap_or_else(|| vec![sql.to_string()]);
    for m in &members {
        let (flat, mut more) = derived_named(db, m, names)?;
        more.extend_from_slice(names);
        let core = strip_modifiers(&flat).map(|m| m.0).unwrap_or(flat);
        let (proj, table, wher, ..) = split_query(&core)?;
        out.extend(seen(db, table, &more)?);
        for t in [Some(proj), wher].into_iter().flatten() {
            without_subqueries(t, &mut |q| {
                out.extend(all_seen(db, q, names)?);
                Some(())
            })?;
        }
    }
    Some(out)
}

/// The derived tables of a query's FROM under names of their own.
fn derived_named(db: &Option<Database>, sql: &str, names: &[Named]) -> Option<(String, Vec<Named>)> {
    let (_, table, ..) = split_query(sql)?;
    let masked = mask_literals(&table.to_ascii_uppercase());
    if find_word(&masked, "LATERAL", 0).is_some() {
        return None;
    }
    let b = masked.as_bytes();
    let (mut out, mut more) = (String::new(), Vec::new());
    let (mut last, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'(' && masked[i + 1..].trim_start().starts_with("SELECT") && !masked[..i].trim_end().ends_with([' ', 'N']) | masked[..i].trim_end().ends_with("JOIN") {
            let close = matching_paren(b, i)?;
            let source = table[i + 1..close].trim().to_string();
            let rest = masked[close + 1..].trim_start();
            let rest = rest.strip_prefix("AS ").unwrap_or(rest).trim_start();
            let word: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$')).collect();
            let aliased = !word.is_empty() && !matches!(word.as_str(), "JOIN" | "LEFT" | "INNER" | "ON" | "CROSS" | "RIGHT" | "FULL" | "NATURAL");
            if aliased && rest[word.len()..].trim_start().starts_with('(') {
                return None; // (its columns renamed)
            }
            let name = format!("FC_D{}", names.len() + more.len());
            more.push(Named { name: name.clone(), def: ViewDef { cols: columns_of(db, &source, names)?, source }, shown: aliased.then(|| format!("\"{word}\"")) });
            out.push_str(&table[last..i]);
            out.push_str(&name);
            out.push(' ');
            last = close + 1;
            i = close;
        }
        i += 1;
    }
    if more.is_empty() {
        return Some((sql.to_string(), more));
    }
    out.push_str(&table[last..]);
    let at = table.as_ptr() as usize - sql.as_ptr() as usize;
    Some((format!("{}{}{}", &sql[..at], out, &sql[at + table.len()..]), more))
}

/// The names of a select list's columns; `None` where one has none.
fn columns_of(db: &Option<Database>, sql: &str, names: &[Named]) -> Option<Vec<String>> {
    let head = split_union(sql).map(|(m, _)| m[0].clone()).unwrap_or_else(|| sql.to_string());
    let core = strip_modifiers(&head).map(|m| m.0).unwrap_or(head);
    let (proj, table, ..) = split_query(&core)?;
    let mut out = Vec::new();
    for i in split_top_level_commas(proj) {
        let (value, alias) = split_alias(i.trim());
        if alias.is_none() && value.trim().ends_with('*') {
            let of = value.trim().strip_suffix('*')?.trim().strip_suffix('.').map(str::trim);
            for s in seen(db, table, names)? {
                if of.is_none_or(|n| s.name.eq_ignore_ascii_case(n)) {
                    out.extend(s.cols);
                }
            }
            continue;
        }
        let name = alias.unwrap_or_else(|| value.rsplit('.').next().unwrap_or(value)).trim();
        let plain = !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$'));
        out.push(plain.then(|| name.to_ascii_uppercase())?);
    }
    Some(out)
}

/// `<field>` alone, qualified or not.
fn is_field(t: &str) -> bool {
    !t.is_empty() && !t.starts_with(|c: char| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.'))
}

fn squash(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ").to_ascii_uppercase()
}

/// The keys of an ORDER BY or GROUP BY without their directions, each with
/// its place in the select list where it is one of it.
fn keys_in_list(keys: &str, list: &str) -> Vec<(String, Option<usize>)> {
    let items: Vec<(String, Option<String>)> = split_top_level_commas(list)
        .iter()
        .map(|i| {
            let (value, alias) = split_alias(i.trim());
            (squash(value), alias.map(|a| squash(&a.to_string())))
        })
        .collect();
    split_top_level_commas(keys)
        .iter()
        .map(|k| {
            let mut key = squash(k);
            for tail in [" NULLS FIRST", " NULLS LAST", " ASC", " ASCENDING", " DESC", " DESCENDING"] {
                key = key.strip_suffix(tail).unwrap_or(&key).to_string();
            }
            let of = match key.parse::<usize>() {
                Ok(n) => n.checked_sub(1).filter(|n| *n < items.len()),
                Err(_) => items.iter().position(|(v, a)| *v == key || a.as_ref() == Some(&key)),
            };
            (of.map_or(key, |n| items[n].0.clone()), of)
        })
        .collect()
}

/// Do the keys name the first of the list, in its order, and only fields?
/// Then the sort of a DISTINCT or a UNION is theirs too
/// (Optimizer::checkSorts).
fn delivered(order: &str, list: &str) -> Option<bool> {
    let keys = keys_in_list(order, list);
    let last = |t: &str| t.rsplit('.').next().unwrap_or("").to_string();
    let items: Vec<String> = split_top_level_commas(list).iter().map(|i| squash(split_alias(i.trim()).0)).collect();
    if keys.iter().any(|(k, of)| of.is_none() && items.iter().any(|v| last(v) == last(k))) {
        return None; // one column spelled in two ways, or two columns
    }
    Some(keys.len() <= items.len() && keys.iter().enumerate().all(|(n, (k, of))| *of == Some(n) && is_field(k)))
}

fn query(db: &Option<Database>, sql: &str, names: &[Named], depth: usize) -> Option<Read> {
    if depth % SUB > 12 {
        return None;
    }
    let sql = sql.trim();
    let up = mask_literals(&sql.to_ascii_uppercase());
    if find_word(&up, "WITH", 0) == Some(0) {
        let (ctes, main, recursive) = parse_with(sql)?;
        if recursive {
            return None;
        }
        let mut names = names.to_vec();
        for (name, def) in ctes {
            let cols = if def.cols.is_empty() { columns_of(db, &def.source, &names)? } else { def.cols };
            names.insert(0, Named { shown: Some(format!("\"{name}\"")), def: ViewDef { source: def.source, cols }, name });
        }
        return query(db, &main, &names, depth);
    }
    if find_word(&up, "SELECT", 0) != Some(0) || find_word_depth0(&up, "PLAN", 0).is_some() || find_word_depth0(&up, "LOCK", 0).is_some() || find_depth0_for_update(&up).is_some() {
        return None;
    }
    let (core, distinct, limit) = match strip_modifiers(sql) {
        Some((core, distinct, skip, take, bad)) => {
            if bad {
                return None;
            }
            let first = take.map_or(String::new(), |n| format!("FIRST {n} "));
            (core, distinct, if skip > 0 { format!("{first}SKIP {skip} ") } else { first })
        }
        None => (sql.to_string(), false, String::new()),
    };
    if let Some((members, all)) = split_union(&core) {
        let (last, earlier) = members.split_last()?;
        let (.., order) = split_query(last)?;
        let (last, order) = match order {
            Some(o) => {
                let at = o.as_ptr() as usize - last.as_ptr() as usize;
                let by = mask_literals(&last[..at].to_ascii_uppercase()).rfind("ORDER")?;
                (last[..by].to_string(), Some(o.to_string()))
            }
            None => (last.clone(), None),
        };
        let mut subs = Vec::new();
        let mut lines = Vec::new();
        for m in earlier.iter().chain([&last]) {
            let r = query(db, m, names, depth + 1)?;
            subs.extend(r.subs);
            lines.push(bare(&r.line).to_string());
        }
        let list = split_query(&strip_modifiers(&members[0]).map(|m| m.0).unwrap_or_else(|| members[0].clone()))?.0.to_string();
        let mut line = format!("({})", lines.join(", "));
        if !all {
            line = sort(&line);
        }
        if let Some(o) = order {
            if all || !delivered(&o, &list)? {
                line = sort(&line);
            }
        }
        return Some(Read { subs, line });
    }
    one_select(db, &core, distinct, &limit, names, depth)
}

/// A select that is no UNION, its DISTINCT and its limit taken off.
fn one_select(db: &Option<Database>, core: &str, distinct: bool, limit: &str, names: &[Named], depth: usize) -> Option<Read> {
    let (core, mut all) = derived_named(db, core, names)?;
    all.extend_from_slice(names);
    let (proj, table, wher, group, having, order) = split_query(&core)?;
    if [having, order, group].into_iter().flatten().any(has_subquery) || has_subquery(table) {
        return None;
    }
    let mut subs = Vec::new();
    let mut take = |r: Read| {
        subs.extend(r.subs);
        subs.push(r.line);
    };
    let outer = seen(db, table, &all);
    // a subquery of this query's: its references to these streams as values
    let own = |q: &str| -> Option<(String, bool)> {
        match &outer {
            Some(o) => outer_as_values(db, q, &all_seen(db, q, names)?, o),
            None => Some((q.to_string(), false)),
        }
    };
    let mut of_list = Vec::new();
    let proj = without_subqueries(proj, &mut |q| {
        of_list.push(query(db, &own(q)?.0, names, depth + 1 + SUB)?);
        Some(())
    })?;
    let proj = proj.as_str();
    // the WHERE: what stays of it, and the semi-joins, the first one outermost
    let mut stay: Vec<String> = Vec::new();
    let mut semi: Vec<(String, Read)> = Vec::new();
    for c in wher.map(conjuncts).unwrap_or_default() {
        if !has_subquery(&c) {
            let up = mask_literals(&c.to_ascii_uppercase());
            match up.contains('?') {
                false => stay.push(c),
                // (a pattern that is not known picks no index)
                true if ["LIKE", "CONTAINING", "SIMILAR"].iter().any(|w| find_word(&up, w, 0).is_some()) => {}
                true => stay.push(params_as_values(db, &c, outer.as_ref()?)?),
            }
            continue;
        }
        let masked = mask_literals(&c.to_ascii_uppercase());
        let open = masked.find('(')?;
        let whole = matching_paren(masked.as_bytes(), open) == Some(c.len() - 1);
        let head = masked[..open].trim().to_string();
        let sub = whole.then(|| c[open + 1..c.len() - 1].trim().to_string());
        let head: String = head.strip_suffix(" SOME").map(|h| format!("{h} ANY")).unwrap_or(head).replace("= ANY", " IN").replace("<> ALL", " NOT IN");
        let in_left = head.strip_suffix(" IN").filter(|l| is_field(l.trim())).map(|l| l.trim().to_string());
        if let (Some(sub), true) = (&sub, head == "EXISTS" || in_left.is_some()) {
            if let Some(found) = semi_join(db, sub, in_left.as_deref(), outer.as_ref()?, &all_seen(db, sub, names)?, names, depth)? {
                semi.push(found);
                continue;
            }
            let (mut q, _) = own(sub)?;
            if let Some(l) = &in_left {
                q = with_equal(db, &q, l, outer.as_ref()?, false)?;
            }
            take(query(db, &q, names, depth + 1 + SUB)?);
            continue;
        }
        // NOT IN: whether it has a NULL or the value, after what it has
        let not_in = head.strip_suffix(" NOT IN").filter(|l| is_field(l.trim()));
        let negated = masked.trim_start().strip_prefix("NOT").map(str::trim_start).filter(|m| m.starts_with('(') && matching_paren(m.as_bytes(), 0) == Some(m.len() - 1));
        let inside = negated.map(|m| c[c.len() - m.len() + 1..c.len() - 1].trim().to_string());
        let (not_in, sub) = match &inside {
            Some(i) => {
                let m = mask_literals(&i.to_ascii_uppercase());
                let o = m.find('(')?;
                let l = m[..o].trim_end().strip_suffix(" IN").map(|l| l.trim().to_string()).filter(|l| is_field(l) && matching_paren(m.as_bytes(), o) == Some(m.len() - 1));
                (l, Some(i[o + 1..i.len() - 1].trim().to_string()))
            }
            None => (not_in.map(|l| l.trim().to_string()), sub),
        };
        if let (Some(l), Some(sub)) = (&not_in, &sub) {
            let (q, _) = own(sub)?;
            take(query(db, &q, names, depth + 1 + SUB)?);
            take(query(db, &with_equal(db, &q, l, outer.as_ref()?, true)?, names, depth + 1 + SUB)?);
            continue;
        }
        let mut tied = false;
        without_subqueries(&c, &mut |q| {
            let (q, t) = own(q)?;
            tied |= t;
            take(query(db, &q, names, depth + 1 + SUB)?);
            Some(())
        })?;
        // `<field> <op> (SELECT ..)`, of no stream of this query: a value
        let op = ["=", "<=", ">=", "<", ">"].iter().find_map(|o| head.strip_suffix(o).map(|l| (l.trim(), *o)));
        if let (true, false, Some((l, op))) = (whole, tied, op.filter(|(l, _)| is_field(l))) {
            stay.push(format!("{l} {op} {}", value_of_field(db, l, outer.as_ref()?)?));
        }
    }
    // the subqueries of the list after those of the WHERE, from its end; a
    // DISTINCT has each of them a second time, in its keys
    for _ in 0..if distinct { 2 } else { 1 } {
        for r in of_list.iter().rev() {
            take(Read { subs: r.subs.clone(), line: r.line.clone() });
        }
    }
    let wher = (!stay.is_empty()).then(|| stay.join(" AND "));
    let windows = windows_of(proj)?;
    let mut list = proj.to_string();
    let by_keys = group.map(|g| keys_in_list(g, proj));
    let group = by_keys.as_ref().map(|k| k.iter().map(|k| k.0.clone()).collect::<Vec<_>>().join(", "));
    let group = group.as_deref();
    if !windows.is_empty() {
        list = "1".to_string();
    }
    let mut sorts = windows.iter().filter(|w| !w.is_empty()).collect::<std::collections::BTreeSet<_>>().len();
    let mut by = order.map(str::to_string);
    if !windows.is_empty() && by.take().is_some() {
        sorts += 1;
    }
    // the rows of a GROUP BY of the same fields are distinct
    let grouped = by_keys.as_ref().is_some_and(|k| k.len() == split_top_level_commas(proj).len() && k.iter().enumerate().all(|(n, k)| k.1 == Some(n) && is_field(&k.0)));
    if let (Some(o), Some(g), true) = (&by, &by_keys, !distinct || grouped) {
        // ... and in the order of its keys
        let o = keys_in_list(o, proj);
        if o.len() > g.len() || !o.iter().zip(g).all(|(a, b)| a.0 == b.0 && is_field(&a.0)) {
            sorts += 1;
        }
        by = None;
    }
    if distinct && !grouped {
        sorts += match &by {
            Some(o) if !delivered(o, proj)? => 2,
            _ => 1,
        };
        by = None;
    }
    // (joined rows are grouped above the join)
    let (group, having) = if !semi.is_empty() && group.is_some() {
        sorts += 1;
        list = "1".to_string();
        (None, None)
    } else {
        (group, having)
    };
    let mut q = format!("SELECT {limit}{list} FROM {table}");
    if let Some(w) = &wher {
        q.push_str(&format!(" WHERE {w}"));
    }
    if let Some(g) = group {
        q.push_str(&format!(" GROUP BY {g}"));
    }
    if let Some(h) = having {
        q.push_str(&format!(" HAVING {h}"));
    }
    if let Some(o) = &by {
        // (a position of a list that is not all there any more)
        q.push_str(&format!(" ORDER BY {o}"));
    }
    let mut line = match reads_of(db, &q, &all, depth)? {
        Read { subs: s, line } => {
            subs.extend(s);
            line
        }
    };
    for (tied, r) in semi.into_iter().rev() {
        subs.extend(r.subs);
        line = format!("{tied} ({}, {})", bare(&line), bare(&r.line));
    }
    for _ in 0..sorts {
        line = sort(&line);
    }
    Some(Read { subs, line })
}

/// The value of `<field>` of one of these streams.
fn value_of_field(db: &Option<Database>, field: &str, of: &[Seen]) -> Option<&'static str> {
    let (q, c) = field.split_once('.').map_or((None, field), |(q, c)| (Some(q), c));
    let s = of.iter().find(|s| match q {
        Some(q) => s.name.eq_ignore_ascii_case(q),
        None => s.cols.iter().any(|x| x.eq_ignore_ascii_case(c)),
    })?;
    value_like(db, &s.source, c)
}

/// A conjunct with values for its parameters: `<field> <op> ?`, BETWEEN, IN,
/// STARTING.
fn params_as_values(db: &Option<Database>, c: &str, of: &[Seen]) -> Option<String> {
    let up = mask_literals(&c.to_ascii_uppercase());
    let field: String = c.trim().chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.')).collect();
    let rest = up.trim()[field.len()..].trim_start();
    if !is_field(&field) || rest.starts_with('(') || !["=", "<", ">", "BETWEEN ", "IN ", "IN(", "STARTING "].iter().any(|o| rest.starts_with(o)) || find_word(&up, "OR", 0).is_some() {
        return None;
    }
    Some(c.replace('?', value_of_field(db, &field, of)?))
}

/// The query of an IN with the comparison its rows are read by.
fn with_equal(db: &Option<Database>, sub: &str, left: &str, outer: &[Seen], or_null: bool) -> Option<String> {
    let core = strip_modifiers(sub);
    if core.as_ref().is_some_and(|m| m.3.is_some() || m.2 > 0) || split_union(sub).is_some() {
        return Some(sub.to_string());
    }
    let (proj, table, wher, group, ..) = split_query(sub)?;
    let items = split_top_level_commas(proj);
    let item = split_alias(items.first()?.trim()).0.trim();
    let item = item.strip_prefix("DISTINCT ").or(item.strip_prefix("distinct ")).unwrap_or(item);
    if group.is_some() || !is_field(item) {
        return Some(sub.to_string());
    }
    let mut eq = format!("{item} = {}", value_of_field(db, left, outer)?);
    if or_null {
        eq = format!("({eq} OR {item} IS NULL)");
    }
    let at = table.as_ptr() as usize - sub.as_ptr() as usize + table.len();
    Some(match wher {
        None => format!("{} WHERE {eq} {}", &sub[..at], &sub[at..]),
        Some(w) => {
            let s = w.as_ptr() as usize - sub.as_ptr() as usize;
            format!("{}({w}) AND {eq} {}", &sub[..s], &sub[s + w.len()..])
        }
    })
}

/// An IN or EXISTS that becomes a semi-join: the way it is joined, and what
/// its side reads. `Some(None)`: it stays a subquery.
#[allow(clippy::too_many_arguments)]
fn semi_join(db: &Option<Database>, sub: &str, left: Option<&str>, outer: &[Seen], inner: &[Seen], names: &[Named], depth: usize) -> Option<Option<(String, Read)>> {
    if depth >= SUB {
        return Some(None); // (a subquery's own are not)
    }
    if split_union(sub).is_some() || strip_modifiers(sub).is_some_and(|m| m.3.is_some() || m.2 > 0) {
        return Some(None);
    }
    let (_, table, wher, group, ..) = split_query(sub)?;
    let up = mask_literals(&table.to_ascii_uppercase());
    if ["LEFT", "RIGHT", "FULL"].iter().any(|w| find_word(&up, w, 0).is_some()) {
        return Some(None);
    }
    // the equalities with the outer streams, and the rest free of them
    let (mut ties, mut rest) = (Vec::new(), Vec::new());
    for c in wher.map(conjuncts).unwrap_or_default() {
        let (as_value, tied) = outer_as_values(db, &c, inner, outer)?;
        if !tied {
            rest.push(c);
            continue;
        }
        let masked = mask_literals(&c);
        let eq = masked.match_indices('=').count() == 1 && !masked.contains(['<', '>', '!', '^', '~']) && !has_subquery(&c) && find_word(&masked.to_ascii_uppercase(), "OR", 0).is_none();
        if !eq {
            return Some(None);
        }
        ties.push(as_value);
    }
    // (an IN's own query is a source of its own in it: it may not name one)
    if left.is_none() && ties.is_empty() || left.is_some() && !ties.is_empty() {
        return Some(None);
    }
    let at = table.as_ptr() as usize - sub.as_ptr() as usize + table.len();
    let tail = match wher {
        Some(w) => w.as_ptr() as usize - sub.as_ptr() as usize + w.len(),
        None => at,
    };
    let with = |conds: &[String]| {
        let w = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        format!("{}{w} {}", &sub[..at], &sub[tail..])
    };
    let free = with(&rest);
    let all: Vec<String> = rest.iter().chain(&ties).cloned().collect();
    let mut tied = with(&all);
    if let Some(l) = left {
        if group.is_none() {
            tied = with_equal(db, &tied, l, outer, false)?;
        }
    }
    let (free, tied) = (query(db, &free, names, depth + 1)?, query(db, &tied, names, depth + 1)?);
    Some(Some(if free.line == tied.line { ("HASH".to_string(), free) } else { ("JOIN".to_string(), tied) }))
}

/// The windows of a select list, each as the keys its rows are sorted by.
fn windows_of(proj: &str) -> Option<Vec<String>> {
    let up = mask_literals(&proj.to_ascii_uppercase());
    let (mut out, mut from) = (Vec::new(), 0);
    while let Some(k) = find_word(&up, "OVER", from) {
        let open = k + 4 + up[k + 4..].find('(')?;
        if !up[k + 4..open].trim().is_empty() {
            return None;
        }
        let close = matching_paren(up.as_bytes(), open)?;
        let mut keys = squash(&up[open + 1..close]);
        for frame in [" ROWS ", " RANGE ", " GROUPS "] {
            keys.truncate(keys.find(frame).unwrap_or(keys.len()));
        }
        let keys = keys.replace("PARTITION BY ", "").replace(" ORDER BY ", " | ").replace("ORDER BY ", "| ");
        out.push(keys);
        from = close;
    }
    Some(out)
}

/// What a select of no subquery and no DISTINCT reads.
fn reads_of(db: &Option<Database>, q: &str, names: &[Named], depth: usize) -> Option<Read> {
    let d = db.as_ref()?;
    let (proj, table, wher, group, having, order) = split_query(q)?;
    let items = from_items(table);
    let named = |n: &str| names.iter().any(|x| x.name.eq_ignore_ascii_case(n));
    let special = items.as_ref().is_some_and(|i| i.iter().any(|it| canon_ident(&it.name).is_some_and(|n| named(&n) || is_view(d, &n))));
    if !special {
        return Some(Read { subs: Vec::new(), line: simple_plan_line(db, q)? });
    }
    if let Some(Some((flat, shown))) = expand_join_views(d, q, names) {
        let mut line = simple_plan_line(db, &flat)?;
        for (tok, as_) in &shown {
            line = line.replace(&format!("\"{tok}\""), as_);
        }
        if shown.iter().any(|(tok, _)| line.contains(tok.as_str())) {
            return None;
        }
        return Some(Read { subs: Vec::new(), line });
    }
    // one that stays a source of its own
    let items = items?;
    if items.len() > 1 {
        return outer_over_views(db, q, &items, names);
    }
    let [it] = items.as_slice() else {
        return None;
    };
    let canon = canon_ident(&it.name)?;
    let (def, shown) = match names.iter().find(|n| n.name.eq_ignore_ascii_case(&canon)) {
        Some(n) => (n.def.clone(), n.shown.clone()),
        None => (view_of(d, &canon)?, Some(format!("\"{}\".\"{canon}\"", relation_schema(d, &canon).unwrap_or_else(|| "PUBLIC".into())))),
    };
    let shown = match (&it.alias, names.iter().any(|n| n.name.eq_ignore_ascii_case(&canon) && n.name.starts_with("FC_D"))) {
        (Some(a), false) => Some(format!("\"{}\"", a.to_ascii_uppercase())),
        _ => shown,
    };
    let inner = match wher {
        // what the WHERE asks of a UNION, each member is asked
        Some(w) => pushed(&def, it, w)?,
        None => def.source.clone(),
    };
    let outer_names: Vec<Named> = names.iter().filter(|n| !n.name.eq_ignore_ascii_case(&canon)).cloned().collect();
    let r = query(db, &inner, &outer_names, depth + 1)?;
    let before = |l: &str| match &shown {
        Some(s) => prefixed(l, s),
        None => l.to_string(),
    };
    let (subs, mut line) = (r.subs.iter().map(|l| before(l)).collect::<Vec<_>>(), before(&r.line));
    if having.is_some() && group.is_none() {
        return None;
    }
    if group.is_some() {
        line = sort(&line);
    }
    if let Some(o) = order {
        let by_group = group.is_some_and(|g| {
            let (g, o) = (keys_in_list(g, proj), keys_in_list(o, proj));
            o.len() <= g.len() && o.iter().zip(&g).all(|(a, b)| a.0 == b.0)
        });
        if !by_group {
            line = sort(&line);
        }
    }
    Some(Read { subs, line })
}

/// An outer join with views among its streams that are one table each and ask
/// nothing of it: the tables in their places.
fn outer_over_views(db: &Option<Database>, q: &str, items: &[FromItem], names: &[Named]) -> Option<Read> {
    let d = db.as_ref()?;
    let mut text = q.to_string();
    let mut shown = Vec::new();
    for (n, it) in items.iter().enumerate() {
        let canon = canon_ident(&it.name)?;
        let named = names.iter().find(|x| x.name.eq_ignore_ascii_case(&canon));
        if named.is_none() && !is_view(d, &canon) {
            continue;
        }
        let who = it.alias.clone().unwrap_or_else(|| it.name.clone());
        let Some(Some((flat, mut as_))) = expand_join_views(d, &format!("SELECT 1 FROM {} {}", it.name, it.alias.clone().unwrap_or_default()), names) else {
            return None;
        };
        let (_, table, wher, ..) = split_query(&flat)?;
        let [one] = as_.as_mut_slice() else {
            return None;
        };
        if wher.is_some() {
            return None;
        }
        let tok = format!("FCO{n}");
        let base = table.split_whitespace().next()?;
        // its columns by those of the table
        let cols = match named {
            Some(x) => x.def.cols.clone(),
            None => view_of(d, &canon)?.cols,
        };
        let mut of = Vec::new();
        for c in &cols {
            let (f, _) = expand_join_views(d, &format!("SELECT {who}.{c} FROM {} {}", it.name, it.alias.clone().unwrap_or_default()), names)??;
            let (p, ..) = split_query(&f)?;
            of.push(p.trim().replace(&format!("{}.", one.0), &format!("{tok}.")));
        }
        text = map_column_refs(&text, &|cq, c| match cq {
            Some(x) if x.eq_ignore_ascii_case(&who) => cols.iter().position(|v| v.eq_ignore_ascii_case(c)).map(|k| of[k].clone()),
            _ => None,
        });
        // the stream itself
        let (_, table, ..) = split_query(&text)?;
        let at = table.as_ptr() as usize - text.as_ptr() as usize;
        let up = table.to_ascii_uppercase();
        let k = find_word(&up, &it.name.to_ascii_uppercase(), 0)?;
        let mut end = k + it.name.len();
        if let Some(a) = &it.alias {
            end = find_word(&up, &a.to_ascii_uppercase(), end)? + a.len();
        }
        text = format!("{}{base} {tok}{}", &text[..at + k], &text[at + end..]);
        shown.push((tok, one.1.clone()));
    }
    let mut line = simple_plan_line(db, &text)?;
    for (tok, as_) in &shown {
        line = line.replace(&format!("\"{tok}\""), as_);
    }
    Some(Read { subs: Vec::new(), line })
}

/// The body of a source with the conjuncts of the outer WHERE in it that are
/// over its plain columns; a grouped one's over what it groups by.
fn pushed(def: &ViewDef, it: &FromItem, w: &str) -> Option<String> {
    let union = split_union(&def.source);
    let (members, all) = union.clone().unwrap_or_else(|| (vec![def.source.clone()], true));
    let q = it.alias.clone().unwrap_or_else(|| it.name.clone());
    let mut out = Vec::new();
    for m in &members {
        if strip_modifiers(m).is_some_and(|s| s.2 > 0 || s.3.is_some()) {
            return None;
        }
        let bare = strip_modifiers(m);
        let core = bare.as_ref().map(|b| b.0.clone()).unwrap_or_else(|| m.clone());
        let (proj, table, wher, group, ..) = split_query(&core)?;
        let items: Vec<String> = split_top_level_commas(proj).iter().map(|i| split_alias(i.trim()).0.trim().to_string()).collect();
        if items.len() != def.cols.len() {
            return None;
        }
        let keys: Option<Vec<String>> = group.map(|g| keys_in_list(g, proj).into_iter().map(|k| k.0).collect());
        let mut conds: Vec<String> = wher.map(conjuncts).unwrap_or_default();
        for c in conjuncts(w) {
            let stays = std::cell::Cell::new(false);
            let mapped = map_column_refs(&c, &|cq, col| {
                if cq.is_some_and(|x| !x.eq_ignore_ascii_case(&q)) {
                    return None;
                }
                let k = def.cols.iter().position(|x| x.eq_ignore_ascii_case(col))?;
                let grouped = keys.as_ref().is_none_or(|g| g.contains(&squash(&items[k])));
                stays.set(stays.get() || !grouped);
                Some(if is_field(&items[k]) { items[k].clone() } else { format!("({})", items[k]) })
            });
            if !stays.get() {
                conds.push(mapped);
            }
        }
        let t = table.as_ptr() as usize - core.as_ptr() as usize + table.len();
        let tail = wher.map_or(t, |w| w.as_ptr() as usize - core.as_ptr() as usize + w.len());
        let w = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        let one = format!("{}{w} {}", &core[..t], &core[tail..]);
        out.push(if bare.as_ref().is_some_and(|b| b.1) { format!("SELECT DISTINCT {}", &one[7..]) } else { one });
    }
    Some(out.join(if all { " UNION ALL " } else { " UNION " }))
}

/// A line with `name` before each of its streams.
fn prefixed(line: &str, name: &str) -> String {
    let mut out = String::new();
    let b = line.as_bytes();
    let mut i = 0;
    // a stream starts where a quoted name follows `(` or `, ` of a list of
    // reads: not the list of an INDEX
    let mut stack: Vec<bool> = Vec::new();
    let mut last = 0;
    while i < b.len() {
        match b[i] {
            b'(' => {
                stack.push(line[..i].ends_with("INDEX "));
                if b.get(i + 1) == Some(&b'"') && stack.last() == Some(&false) {
                    out.push_str(&line[last..=i]);
                    out.push_str(name);
                    out.push(' ');
                    last = i + 1;
                }
            }
            b')' => {
                stack.pop();
            }
            b',' if stack.last() != Some(&true) && b.get(i + 2) == Some(&b'"') => {
                out.push_str(&line[last..i + 2]);
                out.push_str(name);
                out.push(' ');
                last = i + 2;
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    out.push_str(&line[last..]);
    out
}

/// How one table is read: the optimizer's choice, and what to call it.
pub(super) struct TableRead {
    pub read: fire_crab_opt::retrieval::Read,
    /// the alias, or the table's whole name
    shown: String,
    schema: &'static str,
    /// its rows are sorted after it
    sorted: bool,
}

#[allow(clippy::too_many_arguments)]
fn one_read(db: &Database, it: &FromItem, wher: Option<&str>, keys: &[String], grouped: bool, aggregated: bool, first: bool, sorts: bool, only: Option<&[String]>) -> Option<TableRead> {
    let name = canon_ident(&it.name)?;
    if is_view(db, &name) {
        return None;
    }
    let meta = db.relation_meta(&name)?;
    let schema = if meta.id < 128 { "SYSTEM" } else { "PUBLIC" };
    let alias = match &it.alias {
        Some(a) => Some(canon_ident(a)?),
        None => None,
    };
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let image = db.bytes();
    let read = fire_crab_opt::retrieval::read_of(&image, db.page_size, &name, alias.as_deref(), wher, Some(&keys), grouped, aggregated, first, only).ok()?;
    let shown = match &alias {
        Some(a) => format!("\"{a}\""),
        None => format!("\"{schema}\".\"{name}\""),
    };
    let sorted = sorts && read.navigation.is_none();
    Some(TableRead { read, shown, schema, sorted })
}

/// The line of a statement that reads one table ([one_table_read]).
pub(super) fn one_table_line(db: &Option<Database>, sql: &str) -> Option<String> {
    let t = one_table_read(db, sql)?;
    let out = read_text(&t.shown, t.schema, &t.read);
    Some(format!("PLAN {}({out})", if t.sorted { "SORT " } else { "" }))
}

/// The explained plan of a statement over one table whose rows are not
/// sorted: `old`, the one written for another choice of indexes, with this
/// table's part as the optimizer has it; or the whole, where there is none
/// and the statement only filters.
pub(super) fn one_table_explained(db: &Option<Database>, sql: &str, old: &str) -> Option<String> {
    let d = db.as_ref()?;
    let a = asked(sql)?;
    let t = one_table_read_of(d, sql)?;
    if t.sorted || a.wher.as_ref().is_some_and(|w| w.to_ascii_uppercase().contains("DB_KEY")) {
        return None;
    }
    let (head, name) = match old.find("-> Table ") {
        Some(k) => {
            let line = old[k + 9..].lines().next()?;
            (old[..k].to_string(), line.strip_suffix(" Full Scan").or_else(|| line.strip_suffix(" Access By ID"))?.to_string())
        }
        None => {
            let up = sql.trim_start().to_ascii_uppercase();
            let limits = ["FIRST", "SKIP", "ROWS", "OFFSET", "FETCH", "DISTINCT", "FOR", "WITH"].iter().any(|w| find_word(&mask_literals(&up), w, 0).is_some());
            if !old.is_empty() || !up.starts_with("SELECT") || limits || a.aggregated || a.grouped || a.first {
                return None;
            }
            let items = from_items(&a.table)?;
            let table = format!("\"{}\".\"{}\"", t.schema, canon_ident(&items.first()?.name)?);
            let name = if t.shown == table { table } else { format!("{table} as {}", t.shown) };
            (format!("\nSelect Expression{}", if a.wher.is_some() { "\n    -> Filter\n        " } else { "\n    " }), name)
        }
    };
    if head.contains("-> Sort") || head.contains("-> Unique Sort") {
        return None;
    }
    let depth = head.rsplit('\n').next()?.len() / 4;
    let index = |n: &str| format!("\"{}\".\"{n}\"", t.schema);
    let mut lines = Vec::new();
    let table = match (&t.read.navigation, &t.read.scans) {
        (None, None) => "Full Scan",
        (walk, scans) => {
            if let Some(n) = walk {
                lines.push((1, format!("Index {} {}", index(n), t.read.walk)));
            }
            if let Some(s) = scans {
                s.explained(&index, 1 + walk.is_some() as usize, &mut lines);
            }
            "Access By ID"
        }
    };
    let mut out = format!("{head}-> Table {name} {table}");
    for (more, line) in lines {
        out.push_str(&format!("\n{}-> {line}", "    ".repeat(depth + more)));
    }
    Some(out)
}

/// How a stream is read, behind its name.
fn read_text(shown: &str, schema: &str, read: &fire_crab_opt::retrieval::Read) -> String {
    // (a read by the record's key has no name)
    let index = |n: &String| if n.is_empty() { String::new() } else { format!("\"{}\".\"{n}\"", schema) };
    let mut out = shown.to_string();
    if let Some(n) = &read.navigation {
        out.push_str(&format!(" ORDER {}", index(n)));
    }
    if !read.inversion.is_empty() {
        out.push_str(&format!(" INDEX ({})", read.inversion.iter().map(index).collect::<Vec<_>>().join(", ")));
    } else if read.navigation.is_none() {
        out.push_str(" NATURAL");
    }
    out
}

/// An item behind the `FIRST n SKIP m` of its select.
fn after_limit(item: &str) -> Option<&str> {
    let mut rest = item.trim();
    for w in ["FIRST", "SKIP"] {
        if find_word(&rest.to_ascii_uppercase(), w, 0) == Some(0) {
            let r = rest[w.len()..].trim_start();
            let end = if r.starts_with('(') { matching_paren(r.as_bytes(), 0)? + 1 } else { r.find(char::is_whitespace)? };
            rest = r[end..].trim_start();
        }
    }
    Some(rest)
}

/// The read of a statement over one table: a SELECT's, with its ORDER BY, its
/// GROUP BY or its lone MIN / MAX, an UPDATE's or a DELETE's.
pub(super) fn one_table_read(db: &Option<Database>, sql: &str) -> Option<TableRead> {
    one_table_read_of(db.as_ref()?, sql)
}

/// A statement over tables, as its clauses ask for it.
struct Asked {
    table: String,
    wher: Option<String>,
    keys: Vec<String>,
    /// the keys are of a GROUP BY
    grouped: bool,
    /// its rows are aggregated
    aggregated: bool,
    /// the first rows are wanted soon
    first: bool,
    /// its rows are sorted where no index has them in order
    sorts: bool,
    /// the indexes its own PLAN names
    given: Option<Vec<String>>,
}

pub(super) fn one_table_read_of(dbr: &Database, sql: &str) -> Option<TableRead> {
    let a = asked(sql)?;
    let items = from_items(&a.table)?;
    let [it] = items.as_slice() else { return None };
    if find_word(&a.table.to_ascii_uppercase(), "JOIN", 0).is_some() {
        return None;
    }
    one_read(dbr, it, a.wher.as_deref(), &a.keys, a.grouped, a.aggregated, a.first, a.sorts, a.given.as_deref())
}

/// The line of a statement over a join of tables ([fire_crab_opt::rivers]).
pub(super) fn join_line(db: &Option<Database>, sql: &str) -> Option<String> {
    use fire_crab_opt::rivers;
    let d = db.as_ref()?;
    let a = asked(sql)?;
    if a.given.is_some() {
        return None;
    }
    let image = d.bytes();
    let found = fire_crab_opt::retrieval::Names::from_tables(&a.table).ok()?;
    if found.len() < 2 {
        return None;
    }
    let mut names = Vec::new();
    for (table, alias) in &found {
        if is_view(d, table) {
            return None;
        }
        let schema = if d.relation_meta(table)?.id < 128 { "SYSTEM" } else { "PUBLIC" };
        names.push((alias.as_ref().map_or_else(|| format!("\"{schema}\".\"{table}\""), |a| format!("\"{a}\"")), schema));
    }
    let tables = rivers::tables_of(&image, d.page_size, &a.table).ok()?;
    let keys: Vec<&str> = a.keys.iter().map(String::as_str).collect();
    let plan = rivers::plan_of(&tables, &a.table, a.wher.as_deref(), &keys, a.grouped, !a.sorts && !a.keys.is_empty(), a.aggregated, a.first).ok()?;
    fn said(p: &rivers::Plan, names: &[(String, &str)]) -> String {
        let list = |w: &str, l: &[rivers::Plan]| format!("{w} ({})", l.iter().map(|p| said(p, names)).collect::<Vec<_>>().join(", "));
        match p {
            rivers::Plan::Stream(n, read) => read_text(&names[*n].0, names[*n].1, read),
            rivers::Plan::Join(l) => list("JOIN", l),
            rivers::Plan::Hash(l) => list("HASH", l),
            rivers::Plan::Sort(p) => format!("SORT ({})", said(p, names)),
            rivers::Plan::Merge(l) => format!("MERGE ({})", l.iter().map(|p| format!("SORT ({})", said(p, names))).collect::<Vec<_>>().join(", ")),
        }
    }
    Some(format!("PLAN {}", said(&plan, &names)))
}

/// Does a select list (in capitals, its texts masked) aggregate its rows?
fn has_aggregate(list: &str) -> bool {
    const NAMES: [&str; 22] = [
        "COUNT", "SUM", "AVG", "MIN", "MAX", "LIST", "LISTAGG", "STDDEV_POP", "STDDEV_SAMP", "VAR_POP", "VAR_SAMP", "COVAR_POP", "COVAR_SAMP", "CORR", "REGR_AVGX", "REGR_AVGY", "REGR_COUNT", "REGR_SLOPE", "REGR_R2",
        "ANY_VALUE", "BIN_AND_AGG", "PERCENTILE_CONT",
    ];
    NAMES.iter().any(|n| find_word(list, n, 0).is_some_and(|k| list[k + n.len()..].trim_start().starts_with('(')))
}

fn asked(sql: &str) -> Option<Asked> {
    let text = sql.trim().trim_end_matches(';').trim();
    let up = mask_literals(&text.to_ascii_uppercase());
    if up.len() != text.len() || up.match_indices("SELECT").filter(|(k, _)| find_word(&up, "SELECT", *k) == Some(*k)).count() > 1 {
        return None;
    }
    let word = |w: &str| find_word(&up, w, 0);
    if ["RETURNING", "UNION", "OVER", "CURRENT", "USING", "LATERAL"].iter().any(|w| word(w).is_some()) {
        return None;
    }
    // a PLAN of its own, already found good: the table NATURAL, or by the
    // indexes it names
    let mut given = None;
    let cut;
    let (text, up) = match word("PLAN") {
        Some(k) => {
            if word("JOIN").is_some() {
                return None;
            }
            let (_, rest) = text[k + 4..].trim().strip_prefix('(')?.split_once(char::is_whitespace)?;
            let rest = rest.trim().strip_suffix(')')?.trim();
            given = Some(match rest.to_ascii_uppercase().as_str() {
                "NATURAL" => Vec::new(),
                r => r.strip_prefix("INDEX")?.trim().strip_prefix('(')?.strip_suffix(')')?.split(',').map(|n| n.trim().to_string()).collect::<Vec<_>>(),
            });
            cut = text[..k].trim_end().to_string();
            (cut.as_str(), up[..cut.len()].to_string())
        }
        None => (text, up.clone()),
    };
    let word = |w: &str| find_word(&up, w, 0);
    // (behind the PLAN, which says it of a table)
    if word("NATURAL").is_some() {
        return None;
    }
    let (table, wher, keys, first, sorts): (&str, Option<&str>, Vec<String>, bool, bool);
    let (mut grouped, mut aggregated) = (false, false);
    if word("UPDATE") == Some(0) || word("DELETE") == Some(0) {
        if word("ORDER").is_some() || word("ROWS").is_some() {
            return None;
        }
        let w = word("WHERE");
        wher = w.map(|k| &text[k + 5..]);
        let end = w.unwrap_or(text.len());
        table = match word("DELETE") {
            Some(0) => &text[word("FROM")? + 4..end],
            _ => &text[6..word("SET").filter(|k| *k < end)?],
        };
        (keys, first, sorts) = (Vec::new(), false, false);
    } else {
        let (proj, t, w, group, _, order) = split_query(text)?;
        (table, wher) = (t, w);
        let list = mask_literals(&proj.to_ascii_uppercase());
        let list = list.trim_start();
        if find_word(list, "DISTINCT", 0).is_some() || ["ROWS", "OFFSET", "FETCH"].iter().any(|w| find_word(&up, w, 0).is_some()) {
            return None;
        }
        let one_first = find_word(list, "FIRST", 0) == Some(0);
        aggregated = group.is_some() || has_aggregate(list);
        match (group, order, lone_minmax_of(proj)) {
            (Some(g), None, _) => {
                grouped = true;
                let items = split_top_level_commas(proj);
                keys = split_top_level_commas(g)
                    .iter()
                    .map(|k| {
                        let k = k.trim();
                        match k.parse::<usize>() {
                            Ok(n) => items.get(n.checked_sub(1)?).map(|i| split_alias(i.trim()).0.trim().to_string()),
                            Err(_) => Some(k.to_string()),
                        }
                    })
                    .collect::<Option<_>>()?;
                // (FIRST is of the groups)
                (first, sorts) = (one_first, true);
            }
            (None, None, Some((max, arg))) => {
                if find_word(&arg.to_ascii_uppercase(), "DISTINCT", 0).is_some() {
                    return None;
                }
                keys = vec![format!("{arg}{}", if max { " DESC" } else { "" })];
                (first, sorts) = (true, false);
            }
            (None, None, None) => (keys, first, sorts) = (Vec::new(), one_first, false),
            (None, Some(o), None) => {
                let items = split_top_level_commas(proj);
                let star = items.iter().any(|i| i.trim().ends_with('*'));
                keys = split_top_level_commas(o)
                    .iter()
                    .map(|k| {
                        let (value, rest) = k.trim().split_once(char::is_whitespace).unwrap_or((k.trim(), ""));
                        // a column's number, or the name of an item
                        let at = match value.parse::<usize>() {
                            Ok(_) if star => return None,
                            Ok(n) => Some(n.checked_sub(1)?),
                            Err(_) => {
                                let name = canon_ident(value);
                                items.iter().position(|i| name.is_some() && split_alias(i.trim()).1.and_then(canon_ident) == name)
                            }
                        };
                        let head = match at {
                            Some(n) => {
                                let item = items.get(n)?.trim();
                                let item = if n == 0 && one_first { after_limit(item)? } else { item };
                                split_alias(item).0.trim()
                            }
                            None => value,
                        };
                        Some(format!("{head} {rest}"))
                    })
                    .collect::<Option<_>>()?;
                (first, sorts) = (one_first, true);
            }
            _ => return None,
        }
    }
    Some(Asked { table: table.to_string(), wher: wher.map(str::to_string), keys, grouped, aggregated, first, sorts, given })
}

/// What one table or one join of tables reads, as opt and the plan say it.
fn simple_plan_line(db: &Option<Database>, q: &str) -> Option<String> {
    let mut ps: Vec<Option<Descriptor>> = Vec::new();
    let plan = plan_query_inner(q, db, &mut ps)?;
    let (line, _) = part_plan_text(&plan, db, q);
    let line = line.trim().strip_prefix("PLAN ")?.to_string();
    (!line.contains('\n')).then_some(line)
}
