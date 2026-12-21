//! THE TRACE SERVICE's configuration - `utilities/ntrace/TraceConfiguration.cpp`
//! and the `ConfigFile` grammar under it (`common/config/config_file.cpp`),
//! converted.
//!
//! A session's text is read once per DATABASE that attaches while the
//! session runs (the engine creates its trace plugin per attachment's
//! database): the first section whose key names that database - by its
//! exact file name, else as a `SIMILAR TO` pattern with `\` as the escape,
//! else a section with no value at all - gives the parameters. A database
//! no section names is not traced by that session. A text the reader
//! rejects is not refused at the session's START either: the engine writes
//! the reason into the session's log when a database attaches (core_3413).

use std::collections::BTreeMap;

/// The engine's prefix for every reader error (`ERROR_PREFIX`).
pub const ERROR_PREFIX: &str = "error while parsing trace configuration\n\t";

/// One line of the config text as the engine's `parseLine` reads it.
#[derive(Debug, PartialEq)]
enum Line {
    Regular { name: String, value: Option<String> },
    StartSub { name: Option<String>, value: Option<String> },
    EndSub,
    Bad,
}

/// `ConfigFile::parseLine` under the flags the trace reader passes
/// (HAS_SUB_CONF | NATIVE_ORDER | REGEXP_SUPPORT): a `#` outside a quoted
/// value starts a comment, `{` opens a sub-configuration and ends the line,
/// `}` closes one and must be the last thing on its line, a doubled `{{` or
/// `}}` is one literal brace. The name is everything before the first `=`,
/// trimmed (compared case-insensitively by every caller); the value is the
/// rest, trimmed of blanks and then of double quotes.
fn parse_line(input: &str) -> Line {
    let mut input: Vec<char> = input.chars().collect();
    let mut in_string = 0;
    let mut name: Option<String> = None;
    let mut val_start = 0usize;
    let mut eol: Option<usize> = None;
    let mut has_sub = false;
    let mut n = 0usize;
    while n < input.len() {
        match input[n] {
            '"' => {
                if name.is_none() || in_string >= 2 {
                    return Line::Bad;
                }
                in_string += 1;
            }
            '=' => {
                if name.is_none() {
                    let k: String = input[..n].iter().collect::<String>().trim_end_matches([' ', '\t', '\r']).to_string();
                    if k.is_empty() {
                        return Line::Bad;
                    }
                    name = Some(k);
                    val_start = n + 1;
                } else if in_string >= 2 {
                    return Line::Bad;
                }
            }
            '#' => {
                if in_string != 1 {
                    eol = Some(n);
                    break;
                }
            }
            ' ' | '\t' | '\r' => {}
            '{' | '}' => {
                if n + 1 < input.len() && input[n + 1] == input[n] {
                    input.remove(n);
                } else if in_string != 1 {
                    if input[n] == '}' {
                        let rest: String = input[n + 1..].iter().collect();
                        let rest = rest.trim_start_matches([' ', '\t', '\r']);
                        if !rest.is_empty() && !rest.starts_with('#') {
                            return Line::Bad;
                        }
                        return Line::EndSub;
                    }
                    has_sub = true;
                    in_string = 2;
                    eol = Some(n);
                }
            }
            _ => {
                if in_string >= 2 {
                    return Line::Bad;
                }
            }
        }
        n += 1;
    }
    if in_string == 1 {
        return Line::Bad;
    }
    let end = eol.unwrap_or(input.len());
    let trim = |s: &str| s.trim_matches([' ', '\t', '\r']).trim_matches('"').to_string();
    let (name, value) = match name {
        None => {
            let k: String = input[..end].iter().collect::<String>().trim_end_matches([' ', '\t', '\r']).to_string();
            (k, None)
        }
        Some(k) => {
            let v: String = input[val_start.min(end)..end].iter().collect();
            (k, Some(trim(&v)))
        }
    };
    if has_sub {
        Line::StartSub { name: (!name.is_empty()).then_some(name), value }
    } else {
        Line::Regular { name, value }
    }
}

/// One parameter of a config text, with its 1-based line and - for a
/// section - its sub-configuration.
#[derive(Debug)]
struct Param {
    name: String,
    value: Option<String>,
    line: usize,
    sub: Option<Vec<Param>>,
}

/// `isc_conf_line`'s text: "Wrong line in configuration file <stream>: <line>"
/// is the engine's message (`ConfigFile::badLine`); the stream of a text
/// config is `TextStream::STREAM_NAME`.
fn bad_line(line: &str) -> String {
    format!("Wrong line in configuration file text: {}", line)
}

/// `ConfigFile::parse` over `lines` (the text, numbered from `first`):
/// a `{` alone on its line belongs to the parameter before it, and a
/// sub-configuration runs to its matching `}`.
fn parse_params(lines: &[(usize, &str)]) -> Result<Vec<Param>, String> {
    let mut out: Vec<Param> = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let (no, text) = lines[i];
        i += 1;
        let t = text.trim_matches([' ', '\t', '\r']);
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        match parse_line(t) {
            Line::Bad | Line::EndSub => return Err(bad_line(t)),
            Line::Regular { name, value } => {
                if name.is_empty() {
                    return Err(bad_line(t));
                }
                out.push(Param { name, value, line: no, sub: None });
            }
            Line::StartSub { name, value } => {
                if let Some(name) = name {
                    out.push(Param { name, value, line: no, sub: None });
                }
                if out.is_empty() {
                    return Err(bad_line("master parameter is missing before subconfig start '{'"));
                }
                let mut level = 1;
                let mut body: Vec<(usize, &str)> = Vec::new();
                while i < lines.len() {
                    let (bno, btext) = lines[i];
                    i += 1;
                    let bt = btext.trim_matches([' ', '\t', '\r']);
                    match parse_line(bt) {
                        Line::StartSub { .. } => {
                            level += 1;
                            body.push((bno, btext));
                        }
                        Line::EndSub => {
                            level -= 1;
                            if level > 0 {
                                body.push((bno, btext));
                            } else {
                                // what precedes the `}` on its line is the
                                // sub-configuration's last line
                                let before = bt.split('}').next().unwrap_or("").trim();
                                if !before.is_empty() {
                                    body.push((bno, before));
                                }
                                break;
                            }
                        }
                        Line::Bad if !(bt.is_empty() || bt.starts_with('#')) => return Err(bad_line(bt)),
                        _ => body.push((bno, btext)),
                    }
                }
                if level > 0 {
                    return Err(bad_line("missed closing bracket '}'"));
                }
                let sub = parse_params(&body)?;
                out.last_mut().expect("a master parameter").sub = Some(sub);
            }
        }
    }
    Ok(out)
}

/// A parameter's kind in `paramtable.h`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Path,
    Str,
    Bool,
    Uint,
}

/// `paramtable.h`: the parameters every section takes, then the database
/// sections' own, then the service sections' own - each with its default.
const COMMON: &[(&str, Kind, &str)] = &[
    ("include_schema_filter", Kind::Str, ""),
    ("exclude_schema_filter", Kind::Str, ""),
    ("include_filter", Kind::Str, ""),
    ("exclude_filter", Kind::Str, ""),
    ("log_filename", Kind::Path, ""),
    ("log_errors", Kind::Bool, "false"),
    ("log_warnings", Kind::Bool, "false"),
    ("include_gds_codes", Kind::Str, ""),
    ("exclude_gds_codes", Kind::Str, ""),
    ("log_initfini", Kind::Bool, "true"),
    ("enabled", Kind::Bool, "false"),
    ("max_log_size", Kind::Uint, "0"),
];
const DATABASE: &[(&str, Kind, &str)] = &[
    ("log_connections", Kind::Bool, "false"),
    ("connection_id", Kind::Uint, "0"),
    ("log_transactions", Kind::Bool, "false"),
    ("log_statement_prepare", Kind::Bool, "false"),
    ("log_statement_free", Kind::Bool, "false"),
    ("log_statement_start", Kind::Bool, "false"),
    ("log_statement_finish", Kind::Bool, "false"),
    ("log_procedure_compile", Kind::Bool, "false"),
    ("log_procedure_start", Kind::Bool, "false"),
    ("log_procedure_finish", Kind::Bool, "false"),
    ("log_function_compile", Kind::Bool, "false"),
    ("log_function_start", Kind::Bool, "false"),
    ("log_function_finish", Kind::Bool, "false"),
    ("log_trigger_compile", Kind::Bool, "false"),
    ("log_trigger_start", Kind::Bool, "false"),
    ("log_trigger_finish", Kind::Bool, "false"),
    ("print_plan", Kind::Bool, "false"),
    ("explain_plan", Kind::Bool, "false"),
    ("print_perf", Kind::Bool, "false"),
    ("log_context", Kind::Bool, "false"),
    ("log_blr_requests", Kind::Bool, "false"),
    ("print_blr", Kind::Bool, "false"),
    ("log_dyn_requests", Kind::Bool, "false"),
    ("print_dyn", Kind::Bool, "false"),
    ("log_sweep", Kind::Bool, "false"),
    ("max_sql_length", Kind::Uint, "300"),
    ("max_blr_length", Kind::Uint, "500"),
    ("max_dyn_length", Kind::Uint, "500"),
    ("max_arg_length", Kind::Uint, "80"),
    ("max_arg_count", Kind::Uint, "30"),
    ("time_threshold", Kind::Uint, "100"),
];
const SERVICE: &[(&str, Kind, &str)] = &[("log_services", Kind::Bool, "false"), ("log_service_query", Kind::Bool, "false")];

/// A parameter's value once read.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Uint(u32),
    Text(String),
}

/// The parameters a session applies to one database (or to the services):
/// the table's defaults with the matching section's elements over them.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    values: BTreeMap<&'static str, Value>,
}

impl Config {
    fn defaults(database: bool) -> Config {
        let own = if database { DATABASE } else { SERVICE };
        let mut values = BTreeMap::new();
        for (name, kind, def) in COMMON.iter().chain(own) {
            values.insert(
                *name,
                match kind {
                    Kind::Bool => Value::Bool(*def == "true"),
                    Kind::Uint => Value::Uint(def.parse().unwrap_or(0)),
                    Kind::Str | Kind::Path => Value::Text(def.to_string()),
                },
            );
        }
        Config { values }
    }

    /// A boolean parameter (false for a name the table lacks).
    pub fn flag(&self, name: &str) -> bool {
        matches!(self.values.get(name), Some(Value::Bool(true)))
    }

    /// An unsigned parameter (0 for a name the table lacks).
    pub fn uint(&self, name: &str) -> u32 {
        match self.values.get(name) {
            Some(Value::Uint(n)) => *n,
            _ => 0,
        }
    }

    /// A string parameter ("" for a name the table lacks).
    pub fn text(&self, name: &str) -> &str {
        match self.values.get(name) {
            Some(Value::Text(s)) => s,
            _ => "",
        }
    }
}

/// Which section kind a key opens (`parseSectionKey`).
#[derive(Clone, Copy, PartialEq)]
enum Section {
    Database,
    DatabaseName,
    DatabaseRegex,
    Services,
}

/// `parseBoolean`.
fn parse_bool(p: &Param, v: &str) -> Result<bool, String> {
    match v.to_ascii_uppercase().as_str() {
        "1" | "ON" | "YES" | "TRUE" => Ok(true),
        "0" | "OFF" | "NO" | "FALSE" => Ok(false),
        _ => Err(format!(
            "{}line {}, element \"{}\": \"{}\" is not a valid boolean value",
            ERROR_PREFIX, p.line, p.name, v
        )),
    }
}

/// `parseUInteger`: `sscanf("%u")` - the leading digits (a sign and blanks
/// before them as C reads them), refused when there are none.
fn parse_uint(p: &Param, v: &str) -> Result<u32, String> {
    let t = v.trim_start();
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'+') => (false, &t[1..]),
        Some(b'-') => (true, &t[1..]),
        _ => (false, t),
    };
    let lead: String = digits.chars().take_while(|c| c.is_ascii_digit()).collect();
    if lead.is_empty() {
        return Err(format!(
            "{}line {}, element \"{}\": \"{}\" is not a valid integer value",
            ERROR_PREFIX, p.line, p.name, v
        ));
    }
    let n = lead.parse::<u64>().unwrap_or(u64::MAX).min(u32::MAX as u64) as u32;
    Ok(if neg { n.wrapping_neg() } else { n })
}

/// `expandPattern` for a PATH parameter: quotes stripped, `\\` a backslash,
/// `\N` the N-th group of the database pattern's match.
fn expand_path(p: &Param, v: &str, db: &str, groups: &[Option<(usize, usize)>]) -> Result<String, String> {
    let s: Vec<char> = v.trim_matches([' ', '\'', '"']).chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let invalid = || format!("{}line {}, element \"{}\": pattern is invalid\n\t {}", ERROR_PREFIX, p.line, p.name, v);
    while i < s.len() {
        if s[i] == '\\' {
            let c = *s.get(i + 1).ok_or_else(invalid)?;
            if c == '\\' {
                out.push('\\');
                i += 2;
                continue;
            }
            if let Some(d) = c.to_digit(10) {
                if let Some(Some((a, b))) = groups.get(d as usize) {
                    out.push_str(db.get(*a..*b).unwrap_or(""));
                }
                i += 2;
                continue;
            }
            return Err(invalid());
        }
        out.push(s[i]);
        i += 1;
    }
    Ok(out)
}

/// What a session's text says about one DATABASE (`database_name` its
/// file, as the attachment names it) - or, with an empty name, about the
/// services. `Ok(None)`: no section names it, so this session does not
/// trace it. `Err`: the engine's reader error, to be written into the
/// session's log.
///
/// `similar` compiles and matches a `SIMILAR TO` pattern (the escape `\`):
/// `Err(())` when the pattern does not compile.
pub fn read_config(
    text: &str,
    database_name: &str,
    similar: &dyn Fn(&str, &str) -> Result<bool, ()>,
) -> Result<Option<Config>, String> {
    let lines: Vec<(usize, &str)> = text.split('\n').enumerate().map(|(i, l)| (i + 1, l)).collect();
    let params = parse_params(&lines)?;
    let (mut def_db, mut def_svc) = (false, false);
    let mut chosen: Option<(Config, bool)> = None;
    for section in &params {
        let kind = match section.name.to_ascii_lowercase().as_str() {
            "database" => Section::Database,
            "databasename" => Section::DatabaseName,
            "databaseregex" => Section::DatabaseRegex,
            "services" => Section::Services,
            _ => {
                return Err(format!(
                    "{}line {}: wrong section header, \"database\", \"databaseName\", \"databaseRegex\" or \"services\" is expected",
                    ERROR_PREFIX, section.line
                ))
            }
        };
        let is_db = kind != Section::Services;
        let pattern = section.value.clone().unwrap_or_default();
        let mut matched = false;
        let mut exact = false;
        if pattern.is_empty() {
            if is_db {
                if def_db {
                    return Err(format!("{}line {}: second default database section is not allowed", ERROR_PREFIX, section.line));
                }
                matched = !database_name.is_empty();
                def_db = true;
            } else {
                if def_svc {
                    return Err(format!("{}line {}: second default service section is not allowed", ERROR_PREFIX, section.line));
                }
                matched = database_name.is_empty();
                def_svc = true;
            }
        } else if is_db && !database_name.is_empty() {
            let unquoted = pattern.trim_matches([' ', '\'']);
            if kind != Section::DatabaseRegex && database_name == unquoted {
                matched = true;
                exact = true;
            } else if kind != Section::DatabaseName {
                match similar(&pattern, database_name) {
                    Ok(true) => {
                        matched = true;
                        exact = true;
                    }
                    Ok(false) => {}
                    Err(()) => {
                        return Err(format!(
                            "{}line {}: error while compiling regular expression \"{}\"",
                            ERROR_PREFIX, section.line, pattern
                        ))
                    }
                }
            }
        }
        if !matched {
            continue;
        }
        let Some(sub) = &section.sub else {
            return Err(format!("{}Trace parameters are not present", ERROR_PREFIX));
        };
        // a later matching section's elements go over an earlier one's -
        // the engine reads them into the same config - until an exact match
        let (mut cfg, _) = chosen.take().unwrap_or((Config::defaults(is_db), is_db));
        let own = if is_db { DATABASE } else { SERVICE };
        for el in sub {
            let Some(v) = el.value.as_deref().filter(|v| !v.is_empty()) else {
                return Err(format!(
                    "{}line {}: element \"{}\" have no attribute value set",
                    ERROR_PREFIX, el.line, el.name
                ));
            };
            let key = el.name.to_ascii_lowercase();
            let Some((name, kind, _)) = COMMON.iter().chain(own).find(|(n, _, _)| *n == key) else {
                return Err(format!("{}line {}: element \"{}\" is unknown", ERROR_PREFIX, el.line, el.name));
            };
            let value = match kind {
                Kind::Bool => Value::Bool(parse_bool(el, v)?),
                Kind::Uint => Value::Uint(parse_uint(el, v)?),
                Kind::Str => Value::Text(v.to_string()),
                Kind::Path => Value::Text(expand_path(el, v, database_name, &[Some((0, database_name.len()))])?),
            };
            cfg.values.insert(name, value);
        }
        chosen = Some((cfg, is_db));
        if exact {
            break;
        }
    }
    Ok(chosen.map(|(c, _)| c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `%` any run, `_` one character, `[\\/]` a backslash or a slash -
    /// the patterns the upstream suite writes, with no class beyond that
    fn sim(p: &str, v: &str) -> Result<bool, ()> {
        fn go(p: &[char], v: &[char]) -> bool {
            match p.first() {
                None => v.is_empty(),
                Some('%') => (0..=v.len()).any(|k| go(&p[1..], &v[k..])),
                Some('_') => !v.is_empty() && go(&p[1..], &v[1..]),
                Some('[') => {
                    let close = p.iter().position(|c| *c == ']').unwrap();
                    let set: Vec<char> = p[1..close].iter().filter(|c| **c != '\\').copied().collect();
                    let set = if p[1..close].contains(&'\\') { [set, vec!['\\']].concat() } else { set };
                    !v.is_empty() && set.contains(&v[0]) && go(&p[close + 1..], &v[1..])
                }
                Some(c) => v.first() == Some(c) && go(&p[1..], &v[1..]),
            }
        }
        let p: Vec<char> = p.chars().collect();
        let v: Vec<char> = v.chars().collect();
        Ok(go(&p, &v))
    }

    #[test]
    fn the_suite_s_section_reads() {
        // what the firebird-qa plugin writes (`act.trace(db_events=...)`)
        let text = "database=%[\\\\/]test.fdb\n{\nenabled = true\ntime_threshold = 0\nlog_statement_finish = true\n}";
        let c = read_config(text, "/tmp/x/test.fdb", &sim).unwrap().expect("matched");
        assert!(c.flag("enabled") && c.flag("log_statement_finish") && c.flag("log_initfini"));
        assert!(!c.flag("log_connections"));
        assert_eq!(c.uint("time_threshold"), 0);
        assert_eq!(c.uint("max_sql_length"), 300);
        // another database is not this session's
        assert_eq!(read_config(text, "/tmp/x/other.fdb", &sim).unwrap(), None);
        // the services are not named by a database section
        assert_eq!(read_config(text, "", &sim).unwrap(), None);
    }

    #[test]
    fn the_reader_s_errors_are_the_engine_s() {
        // core_3413's expectation: ELEMENT "LOG_STATEMENT_FINISH": "FOO" IS NOT A VALID
        let text = "database=%[\\\\/]test.fdb\n{\nenabled = true\nlog_initfini = false\ntime_threshold = 0\nlog_statement_finish = foo\n}";
        assert_eq!(
            read_config(text, "/tmp/test.fdb", &sim).unwrap_err(),
            "error while parsing trace configuration\n\tline 6, element \"log_statement_finish\": \"foo\" is not a valid boolean value"
        );
        let e = read_config("database\n{\nenabled = true\nnosuch = 1\n}", "/a.fdb", &sim).unwrap_err();
        assert!(e.ends_with("line 4: element \"nosuch\" is unknown"), "{e}");
        let e = read_config("database\n{\nmax_sql_length = x\n}", "/a.fdb", &sim).unwrap_err();
        assert!(e.ends_with("line 3, element \"max_sql_length\": \"x\" is not a valid integer value"), "{e}");
        let e = read_config("db\n{\n}", "/a.fdb", &sim).unwrap_err();
        assert!(e.contains("line 1: wrong section header"), "{e}");
        let e = read_config("database\n{\nenabled = true\n}\ndatabase\n{\n}", "/a.fdb", &sim).unwrap_err();
        assert!(e.ends_with("line 5: second default database section is not allowed"), "{e}");
        assert!(read_config("database\n{\nenabled = true\n", "/a.fdb", &sim).unwrap_err().contains("missed closing bracket"));
    }

    #[test]
    fn sections_braces_and_comments() {
        // the brace on the header line, a comment, an exact name before a pattern
        let text = "# a comment\ndatabase = /a.fdb {\n  enabled = 1 # on\n  log_errors = yes\n}\ndatabase\n{\nenabled = false\n}";
        let c = read_config(text, "/a.fdb", &sim).unwrap().unwrap();
        assert!(c.flag("enabled") && c.flag("log_errors"));
        // the default section serves any other database
        let c = read_config(text, "/b.fdb", &sim).unwrap().unwrap();
        assert!(!c.flag("enabled"));
        // a services section serves the empty name
        let c = read_config("services\n{\nenabled = true\nlog_services = true\n}", "", &sim).unwrap().unwrap();
        assert!(c.flag("log_services"));
        // names are case-insensitive, values quoted or not
        let c = read_config("DATABASE\n{\nEnabled = \"true\"\nMAX_SQL_LENGTH = 5000\n}", "/a.fdb", &sim).unwrap().unwrap();
        assert!(c.flag("enabled"));
        assert_eq!(c.uint("max_sql_length"), 5000);
    }
}
