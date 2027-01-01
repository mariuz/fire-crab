//! ARGUMENTS BY NAME, AND `DEFAULT`, in a statement's calls:
//! `P(C => 1, A => 2)`, `F(1, DEFAULT)`. A statement's call is respelled by
//! position before it is planned: the routine's parameters are in the catalog,
//! and the default of one is a literal or a context variable, whose text
//! stands for it. (A stored body keeps the names, in its BLR.)

use fire_crab_ods::format::Value;

use super::{
    find_word, mask_literals, for_each_catalog_named, quoted_span_end, read_source_blob, routine_ddl_head, sys_rel, Database, EvalErr, StatusItem,
    GDS_DSQL_ERROR, GDS_NO_META_UPDATE,
};

/// What is wrong with a call's arguments, one line of the engine's each.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Mismatch {
    Twice(String),
    NoDefault(String),
    Unknown(String),
}

impl Mismatch {
    /// The engine's message and its argument.
    pub(crate) fn line(&self) -> (i32, &str) {
        match self {
            Mismatch::Unknown(n) => (335545290, n),
            Mismatch::NoDefault(n) => (335545291, n),
            Mismatch::Twice(n) => (335545292, n),
        }
    }
}

#[derive(Clone)]
struct Routine {
    function: bool,
    shown: String,
    /// name and default, in order
    params: Vec<(String, Option<String>)>,
}

/// The routine's input parameters; `None` where there is no such one, or it
/// has none.
fn routine(db: &Database, function: bool, path: &[String]) -> Option<Routine> {
    let (schema, package, name) = match path {
        [n] => (None, None, n),
        [p, n] if p == "PUBLIC" => (None, None, n),
        [p, n] => (None, Some(p), n),
        [s, p, n] => (Some(s), Some(p), n),
        _ => return None,
    };
    let (relation, id, name_c, order_c, arg_c) = match function {
        true => ("RDB$FUNCTION_ARGUMENTS", 15, "RDB$FUNCTION_NAME", "RDB$ARGUMENT_POSITION", "RDB$ARGUMENT_NAME"),
        false => ("RDB$PROCEDURE_PARAMETERS", 27, "RDB$PROCEDURE_NAME", "RDB$PARAMETER_NUMBER", "RDB$PARAMETER_NAME"),
    };
    let (cols, descs) = sys_rel(db, relation)?;
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let (name_f, order_f, arg_f, src_f) = (fid(name_c)?, fid(order_c)?, fid(arg_c)?, fid("RDB$DEFAULT_SOURCE")?);
    let (schema_f, package_f, type_f) = (fid("RDB$SCHEMA_NAME")?, fid("RDB$PACKAGE_NAME")?, fid("RDB$PARAMETER_TYPE"));
    let mut of_schema: Option<String> = None;
    let mut params: Vec<(i64, String, Option<String>)> = Vec::new();
    let text = |v: Option<&Value>| match v {
        Some(Value::Text(t)) => Some(t.trim_end().to_string()),
        _ => None,
    };
    for_each_catalog_named(db, id, &[(0u8, descs)], name_f, &[name.as_str()], |v| {
        let Some(s) = text(v.get(schema_f)) else { return };
        let seen = match schema {
            Some(want) => s == *want,
            None => s == "PUBLIC" || s == "SYSTEM",
        };
        if text(v.get(name_f)).as_ref() != Some(name) || text(v.get(package_f)).as_ref() != package || !seen {
            return;
        }
        // (PUBLIC is searched first)
        if of_schema.as_ref().is_some_and(|o| *o != s) {
            if s != "PUBLIC" {
                return;
            }
            params.clear();
        }
        of_schema = Some(s);
        let Some(Value::Int(at)) = v.get(order_f) else { return };
        // a function's argument 0 is what it returns
        let input = match function {
            true => *at > 0,
            false => matches!(type_f.and_then(|f| v.get(f)), Some(Value::Int(0))),
        };
        let Some(arg) = text(v.get(arg_f)).filter(|_| input) else { return };
        let default = match v.get(src_f) {
            Some(Value::Blob(r, n)) => read_source_blob(db, *r, *n).and_then(|b| String::from_utf8(b).ok()),
            _ => None,
        };
        params.push((*at, arg, default.map(|d| default_value(&d).to_string())));
    });
    params.sort_by_key(|p| p.0);
    let schema = of_schema?;
    let shown = match package {
        Some(p) => format!("\"{schema}\".\"{p}\".\"{name}\""),
        None => format!("\"{schema}\".\"{name}\""),
    };
    (!params.is_empty()).then(|| Routine { function, shown, params: params.into_iter().map(|p| (p.1, p.2)).collect() })
}

/// `DEFAULT 5`, `= 5`: the value.
fn default_value(source: &str) -> &str {
    let s = source.trim();
    let s = match s.get(..7) {
        Some(h) if h.eq_ignore_ascii_case("DEFAULT") => &s[7..],
        _ => s.strip_prefix('=').unwrap_or(s),
    };
    s.trim()
}

/// The routine a CREATE PROCEDURE or FUNCTION makes, from its text.
fn made(sql: &str, stored: bool) -> Option<(Vec<String>, Routine)> {
    let open = sql.find('(').filter(|_| stored)?;
    let (path, start) = path_before(sql, open)?;
    let function = match &word_before(sql, start)[..] {
        "FUNCTION" => true,
        "PROCEDURE" => false,
        _ => return None,
    };
    let (args, _) = arguments(sql, open)?;
    let mut params = Vec::new();
    for a in &args {
        let text = sql[a.value.clone()].trim();
        let end = match text.as_bytes().first()? {
            b'"' => quoted_span_end(text.as_bytes(), 0),
            _ => text.bytes().position(|c| !in_name(c))?,
        };
        let masked = mask_literals(&text.to_ascii_uppercase());
        let at = masked.find('=').map(|i| i + 1).or_else(|| find_word(&masked, "DEFAULT", end).map(|i| i + 7));
        params.push((spelled(&text[..end]), at.map(|i| text[i..].trim().to_string())));
    }
    let shown = format!("\"PUBLIC\".\"{}\"", path.last()?);
    Some((path, Routine { function, shown, params }))
}

fn in_name(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80
}

/// The name a token spells: folded, unless quoted.
fn spelled(token: &str) -> String {
    match token.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        Some(q) => q.replace("\"\"", "\""),
        None => token.to_uppercase(),
    }
}

/// The dotted name that ends at byte `end`, and where it starts.
fn path_before(sql: &str, end: usize) -> Option<(Vec<String>, usize)> {
    let b = sql.as_bytes();
    let mut path = Vec::new();
    let mut at = end;
    loop {
        while at > 0 && b[at - 1].is_ascii_whitespace() {
            at -= 1;
        }
        let stop = at;
        if at > 0 && b[at - 1] == b'"' {
            at = sql[..at - 1].rfind('"')?;
        } else {
            while at > 0 && in_name(b[at - 1]) {
                at -= 1;
            }
        }
        if at == stop || b[at].is_ascii_digit() {
            return None;
        }
        path.insert(0, spelled(&sql[at..stop]));
        let before = sql[..at].trim_end();
        if !before.ends_with('.') {
            return Some((path, at));
        }
        at = before.len() - 1;
    }
}

/// The word that stands before byte `end`.
fn word_before(sql: &str, end: usize) -> String {
    let s = sql[..end].trim_end();
    let from = s.bytes().rposition(|c| !in_name(c)).map_or(0, |i| i + 1);
    s[from..].to_ascii_uppercase()
}

/// One argument: its name, if it has one, and its value's span.
struct Arg {
    name: Option<String>,
    value: std::ops::Range<usize>,
}

/// The arguments in the parentheses that open at `open`, and their end.
fn arguments(sql: &str, open: usize) -> Option<(Vec<Arg>, usize)> {
    let b = sql.as_bytes();
    let (mut depth, mut i, mut from, mut name) = (0usize, open, open + 1, None);
    let mut out = Vec::new();
    while i < b.len() {
        match b[i] {
            b'\'' | b'"' => {
                i = quoted_span_end(b, i);
                continue;
            }
            b'(' | b'[' => depth += 1,
            b')' | b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    if !sql[from..i].trim().is_empty() || !out.is_empty() {
                        out.push(Arg { name: name.take(), value: from..i });
                    }
                    return Some((out, i));
                }
            }
            b',' if depth == 1 => {
                out.push(Arg { name: name.take(), value: from..i });
                from = i + 1;
            }
            b'=' if depth == 1 && b.get(i + 1) == Some(&b'>') && name.is_none() => {
                let (path, start) = path_before(sql, i)?;
                let [n] = &path[..] else { return None };
                if !sql[from..start].trim().is_empty() {
                    return None;
                }
                name = Some(n.clone());
                from = i + 2;
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The statement with its calls' arguments by position; `None` where it has
/// none by name and no DEFAULT, or one of them is not known here - the
/// planner refuses what is left. The text of a routine, a trigger or a view
/// stays as it is, and its calls are checked.
pub(crate) fn by_position(sql: &str, db: &Database) -> Result<Option<String>, EvalErr> {
    let b = sql.as_bytes();
    if !sql.contains("=>") && !b.windows(7).any(|w| w.eq_ignore_ascii_case(b"DEFAULT")) {
        return Ok(None);
    }
    let upper = sql.to_ascii_uppercase();
    let words: Vec<&str> = upper.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).filter(|w| !w.is_empty()).collect();
    let head = words.first().copied().unwrap_or("");
    let stored = matches!(head, "CREATE" | "ALTER" | "RECREATE");
    if stored && !sql.contains("=>") || matches!(head, "DROP" | "COMMENT" | "GRANT" | "REVOKE" | "DECLARE" | "SET") {
        return Ok(None);
    }
    let text = Text {
        sql,
        // (a block's text is what its errors' places are counted in)
        block: head == "EXECUTE" && words.get(1) == Some(&"BLOCK"),
        stored,
        package: words.windows(3).find(|w| stored && w[0] == "PACKAGE" && w[1] == "BODY").map(|w| w[2].to_string()),
        own: words.windows(3).filter(|w| w[0] == "DECLARE" && matches!(w[1], "PROCEDURE" | "FUNCTION")).map(|w| w[2].to_string()).collect(),
        made: None,
    };
    let mut text = text;
    text.made = made(sql, stored);
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\'' | b'"' => {
                i = quoted_span_end(b, i);
                continue;
            }
            b'(' => {
                if let Some(new) = text.call(i, db)? {
                    // (calls in its arguments, and after it)
                    return Ok(Some(by_position(&new, db)?.unwrap_or(new)));
                }
            }
            _ => {}
        }
        i += 1;
    }
    Ok(None)
}

struct Text<'a> {
    sql: &'a str,
    block: bool,
    stored: bool,
    /// the package whose body it is
    package: Option<String>,
    /// the routines it declares
    own: Vec<String>,
    /// the routine it makes, as it is to be
    made: Option<(Vec<String>, Routine)>,
}

impl Text<'_> {
    /// The text with the call that opens at `open` respelled.
    fn call(&self, open: usize, db: &Database) -> Result<Option<String>, EvalErr> {
        let sql = self.sql;
        let Some((args, end)) = arguments(sql, open) else { return Ok(None) };
        let value = |a: &Arg| sql[a.value.clone()].trim();
        let defaulted = |a: &Arg| value(a).eq_ignore_ascii_case("DEFAULT");
        let named = args.iter().any(|a| a.name.is_some());
        if !named && (self.stored || !args.iter().any(defaulted)) {
            return Ok(None);
        }
        // (all the named ones come last)
        let positional = args.iter().take_while(|a| a.name.is_none()).count();
        if let Some(a) = args[positional..].iter().find(|a| a.name.is_none()) {
            let at = a.value.end - sql[a.value.clone()].trim_start().len();
            return Err(unexpected_at(sql, at));
        }
        let Some((mut path, start)) = path_before(sql, open) else { return Ok(None) };
        if let [n] = &path[..] {
            if self.own.contains(n) {
                return Ok(None); // (the compiler's, which knows it)
            }
        }
        let before = word_before(sql, start);
        let listed = sql[..start].trim_end().ends_with(',');
        let find = |path: &[String]| match &before[..] {
            "FROM" | "JOIN" | "PROCEDURE" => routine(db, false, path),
            _ => match (routine(db, true, path), routine(db, false, path)) {
                (Some(f), None) => Some(f),
                (None, p) if listed => p,
                _ => None,
            },
        };
        let mut found = self.made.as_ref().filter(|m| m.0 == path).map(|m| m.1.clone());
        if let (Some(p), [n], None) = (&self.package, &path[..], &found) {
            found = find(&[p.clone(), n.clone()]);
        }
        if found.is_none() {
            found = find(&std::mem::take(&mut path));
        }
        let Some(r) = found else {
            // (who knows its parameters' names?)
            return if self.stored { Err(EvalErr::Status(vec![StatusItem::Gds(GDS_DSQL_ERROR)])) } else { Ok(None) };
        };
        if positional > r.params.len() {
            return Ok(None); // (too many: said where it is called)
        }
        let (mut wrong, mut unknown) = (Vec::new(), Vec::new());
        let mut given: Vec<Option<&Arg>> = vec![None; r.params.len()];
        for (i, a) in args[..positional].iter().enumerate() {
            given[i] = Some(a);
        }
        for a in &args[positional..] {
            let n = a.name.as_deref().unwrap_or("");
            match r.params.iter().position(|p| p.0 == n) {
                Some(i) if given[i].is_some() => wrong.push(Mismatch::Twice(n.to_string())),
                Some(i) => given[i] = Some(a),
                None => unknown.push(Mismatch::Unknown(n.to_string())),
            }
        }
        for (p, _) in r.params.iter().zip(&given).filter(|(p, g)| g.is_none() && p.1.is_none()) {
            wrong.push(Mismatch::NoDefault(p.0.clone()));
        }
        // a name that is not there is found first, and by the compiler
        if !unknown.is_empty() {
            let mut e = ddl_head(sql).filter(|_| self.stored).unwrap_or_default();
            e.extend(mismatch(r.function, &r.shown, &unknown));
            return Err(EvalErr::Status(e));
        }
        if !wrong.is_empty() {
            return Err(EvalErr::Status(mismatch(r.function, &r.shown, &wrong)));
        }
        if self.stored {
            return Ok(None);
        }
        // (the default of one that has none is NULL)
        let given: Vec<Option<&Arg>> = given.into_iter().map(|a| a.filter(|a| !defaulted(a))).collect();
        // parameter marks are numbered as they are written
        let marks: Vec<usize> = given.iter().flatten().filter(|a| value(a).contains('?')).map(|a| a.value.start).collect();
        if !marks.is_sorted() {
            return Ok(None);
        }
        // (up to the last that has no default to be left out for)
        let last = given.iter().zip(&r.params).rposition(|(g, p)| g.is_some() || p.1.is_none()).map_or(0, |i| i + 1);
        let values: Vec<&str> =
            given[..last].iter().zip(&r.params).map(|(g, p)| g.map_or_else(|| p.1.as_deref().unwrap_or("NULL"), value)).collect();
        let mut new = values.join(", ");
        let room = end - open - 1;
        if self.block && new.len() > room {
            return Ok(None);
        }
        while new.len() < room {
            new.push(' ');
        }
        Ok(Some(format!("{}({}{}", &sql[..open], new, &sql[end..])))
    }
}

/// "Token unknown", of the one that stands at `at`.
fn unexpected_at(sql: &str, at: usize) -> EvalErr {
    let (b, rest) = (sql.as_bytes(), &sql[at..]);
    let len = match b.get(at) {
        Some(b'\'' | b'"') => quoted_span_end(b, at) - at,
        Some(c) if in_name(*c) => rest.bytes().position(|c| !in_name(c)).unwrap_or(rest.len()),
        _ => rest.chars().next().map_or(0, char::len_utf8),
    };
    let line = sql[..at].matches('\n').count() + 1;
    let col = sql[..at].rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    EvalErr::TokenUnknown { line: line as _, col: col as _, token: rest[..len].to_string() }
}

fn mismatch(function: bool, routine: &str, wrong: &[Mismatch]) -> Vec<StatusItem> {
    let mut e = vec![StatusItem::Gds(if function { 335545101 } else { 335544512 }), StatusItem::Str(routine.to_string())];
    for m in wrong {
        let (code, name) = m.line();
        e.extend([StatusItem::Gds(code), StatusItem::Str(name.to_string())]);
    }
    e
}

/// "CREATE .. failed", of a routine or a view.
fn ddl_head(sql: &str) -> Option<Vec<StatusItem>> {
    if let Some((head, _, _)) = routine_ddl_head(sql) {
        return Some(head);
    }
    let upper = sql.to_ascii_uppercase();
    let words: Vec<&str> = upper.split_whitespace().take(4).collect();
    let verb = match words.iter().position(|w| *w == "VIEW").map(|k| &words[..k])? {
        ["CREATE"] => 0,
        ["ALTER"] => 1,
        ["CREATE", "OR", "ALTER"] => 2,
        ["RECREATE"] => 3,
        _ => return None,
    };
    let at = upper.find("VIEW")? + 4;
    let end = at + sql[at..].len() - sql[at..].trim_start().len();
    let stop = end + sql[end..].find(|c: char| c.is_whitespace() || c == '(')?;
    let (path, _) = path_before(sql, stop)?;
    let name = path.last()?;
    Some(vec![StatusItem::Gds(GDS_NO_META_UPDATE), StatusItem::Gds(336397286 + verb), StatusItem::Str(format!("\"PUBLIC\".\"{name}\""))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_is_read() {
        let sql = "select * from k.\"q x\" (1, 'a,)', b => f(2, 3), \"c\" => default)";
        let open = sql.find('(').unwrap();
        let (args, end) = arguments(sql, open).unwrap();
        assert_eq!(end, sql.len() - 1);
        let read: Vec<_> = args.iter().map(|a| (a.name.as_deref(), sql[a.value.clone()].trim())).collect();
        assert_eq!(read, [(None, "1"), (None, "'a,)'"), (Some("B"), "f(2, 3)"), (Some("c"), "default")]);
        let (path, start) = path_before(sql, open).unwrap();
        assert_eq!(path, ["K", "q x"]);
        assert_eq!(word_before(sql, start), "FROM");
        assert_eq!(default_value("default  5"), "5");
        assert_eq!(default_value("= 'x'"), "'x'");
    }
}
