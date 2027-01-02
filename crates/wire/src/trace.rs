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

// ---------------------------------------------------------------------
// THE SESSIONS (jrd/trace/TraceService.cpp, TraceSvcJrd) and their logs.
// ---------------------------------------------------------------------

use std::collections::{BTreeSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// What a session's reader gets from [read].
#[derive(Debug, PartialEq)]
pub enum Read {
    /// one line of the log, its newline taken off
    Line(String),
    /// nothing came within the wait
    Timeout,
    /// the session is stopped and its log drained
    End,
}

/// One attachment's plugin within a session: the engine creates a trace
/// plugin per attachment whose database the session's text names
/// (traceplugin.cpp's `trace_create`), and drops it at the detach.
struct Plugin {
    config: Config,
    /// the `%p` of the record header: the plugin's own address
    ptr: u64,
}

struct Session {
    id: u32,
    name: String,
    user: String,
    admin: bool,
    local: bool,
    active: bool,
    /// the start, local time, as the list prints it
    start: String,
    text: String,
    /// lines not yet read
    lines: VecDeque<String>,
    stopped: bool,
    /// attachment id -> its plugin; `None` once the text was found not to
    /// trace that attachment (or could not be read for it)
    plugins: BTreeMap<i64, Option<Plugin>>,
}

struct Registry {
    next_id: u32,
    sessions: Vec<Session>,
}

static REGISTRY: OnceLock<(Mutex<Registry>, Condvar)> = OnceLock::new();
/// how many sessions exist - the cheap test every event hook makes first
static LIVE: AtomicUsize = AtomicUsize::new(0);

fn registry() -> &'static (Mutex<Registry>, Condvar) {
    REGISTRY.get_or_init(|| (Mutex::new(Registry { next_id: 1, sessions: Vec::new() }), Condvar::new()))
}

/// Is any trace session running? Every hook asks this before it builds
/// anything.
pub fn any() -> bool {
    LIVE.load(Ordering::Relaxed) > 0
}

/// The local time as `YYYY-MM-DD HH:MM:SS` and the four-digit fraction
/// (`ISC_TIME_SECONDS_PRECISION`), read off the system clock.
fn local_now() -> (String, u32) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as i64 + crate::server::local_utc_offset_secs();
    let frac = now.subsec_micros() / 100;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // civil from days (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, m, d, rem / 3600, rem / 60 % 60, rem % 60),
        frac as u32,
    )
}

/// `TraceSvcJrd::startSession` for an interactive session (the service's
/// reader is its log): the reply is the first line of the service output.
pub fn start(name: &str, text: &str, user: &str, role: &str, local: bool) -> (u32, String) {
    let (lock, _) = registry();
    let mut reg = lock.lock().unwrap();
    let id = reg.next_id;
    reg.next_id += 1;
    let admin = user.eq_ignore_ascii_case("SYSDBA") || role.eq_ignore_ascii_case("RDB$ADMIN");
    reg.sessions.push(Session {
        id,
        name: name.to_string(),
        user: user.to_string(),
        admin,
        local,
        active: true,
        start: local_now().0,
        text: text.to_string(),
        lines: VecDeque::new(),
        stopped: false,
        plugins: BTreeMap::new(),
    });
    // the reply is the log's first line: the reader gets it the way it
    // gets the rest (fbtracemgr flushes what a read brings only beside
    // the timeout marker that read ends with)
    let line = format!("Trace session ID {} started\n", id);
    if let Some(s) = reg.sessions.last_mut() {
        s.lines.push_back(line.trim_end().to_string());
    }
    LIVE.fetch_add(1, Ordering::Relaxed);
    (id, line)
}

/// `checkPrivileges`: the session's owner, or an administrator.
fn may_touch(s: &Session, user: &str, admin: bool) -> bool {
    admin || s.user.eq_ignore_ascii_case(user)
}

/// `TraceSvcJrd::stopSession`.
pub fn stop(id: u32, user: &str, admin: bool) -> String {
    let (lock, cv) = registry();
    let mut reg = lock.lock().unwrap();
    let Some(s) = reg.sessions.iter_mut().find(|s| s.id == id && !s.stopped) else {
        return format!("Trace session ID {} not found\n", id);
    };
    if !may_touch(s, user, admin) {
        return "No permissions to stop other user trace session\n".to_string();
    }
    // every plugin still alive is finalised: TRACE_FINI into the log
    let pids: Vec<i64> = s.plugins.keys().copied().collect();
    for att in pids {
        if let Some(Some(p)) = s.plugins.remove(&att) {
            if p.config.flag("log_initfini") {
                let rec = record(p.ptr, "TRACE_FINI", &format!("\tSESSION_{} {}\n\t{}\n", s.id, shown_name(&s.name), p.config.text("log_filename")));
                push_record(s, &rec);
            }
        }
    }
    s.stopped = true;
    cv.notify_all();
    format!("Trace session ID {} stopped\n", id)
}

/// `TraceSvcJrd::setActive` - pause or resume.
pub fn set_active(id: u32, active: bool, user: &str, admin: bool) -> String {
    let (lock, _) = registry();
    let mut reg = lock.lock().unwrap();
    let Some(s) = reg.sessions.iter_mut().find(|s| s.id == id && !s.stopped) else {
        return format!("Trace session ID {} not found\n", id);
    };
    if !may_touch(s, user, admin) {
        return "No permissions to change other user trace session\n".to_string();
    }
    s.active = active;
    format!("Trace session ID {} {}\n", id, if active { "resumed" } else { "paused" })
}

/// `TraceSvcJrd::listSessions`: the sessions this user may see.
pub fn list(user: &str, admin: bool) -> String {
    let (lock, _) = registry();
    let reg = lock.lock().unwrap();
    let mut out = String::new();
    for s in reg.sessions.iter().filter(|s| !s.stopped && may_touch(s, user, admin)) {
        out.push_str(&format!("\nSession ID: {}\n", s.id));
        if !s.name.is_empty() {
            out.push_str(&format!("  name:    {}\n", s.name));
        }
        out.push_str(&format!("  user:    {}\n", s.user));
        out.push_str(&format!("  date:    {}\n", s.start));
        let mut flags = String::from(if s.active { "active" } else { "suspend" });
        // trs_admin is set only when the service names a user of its own
        // (TraceSvcJrd::setAttachInfo); a remote service never does -
        // measured: SYSDBA's session lists "active, local, trace"
        if s.local {
            flags.push_str(", local");
        }
        // an interactive session has a log file: "trace", not "audit"
        flags.push_str(", trace");
        out.push_str(&format!("  flags:   {}\n", flags));
        out.push_str("  plugins: <default>\n");
    }
    out
}

/// The next line of session `id`'s log, waiting up to `wait` for one
/// (`None`: no wait - an empty answer is `Timeout` while the session runs).
pub fn read(id: u32, wait: Option<Duration>) -> Read {
    let (lock, cv) = registry();
    let deadline = wait.map(|w| Instant::now() + w);
    let mut reg = lock.lock().unwrap();
    loop {
        let Some(s) = reg.sessions.iter_mut().find(|s| s.id == id) else {
            return Read::End;
        };
        if let Some(l) = s.lines.pop_front() {
            return Read::Line(l);
        }
        if s.stopped {
            return Read::End;
        }
        let now = Instant::now();
        match deadline {
            Some(d) if d > now => {
                reg = cv.wait_timeout(reg, d - now).unwrap().0;
            }
            _ => return Read::Timeout,
        }
    }
}

/// What `isc_info_svc_to_eof` gets from a session's log.
#[derive(Debug, PartialEq)]
pub enum Chunk {
    /// the text, newlines kept; `timed_out` when the wait ran out before
    /// the buffer filled (svc.cpp get(): it waits the whole timeout,
    /// gathering what comes)
    Text { text: String, timed_out: bool },
    /// the buffer filled first: more is waiting
    Full(String),
    /// the session is stopped and its log drained (what was left, if any)
    End(String),
}

/// `Service::get` with GET_EOF: gather the log, newlines kept, until
/// `max` bytes or the wait runs out (no wait: until the buffer fills or
/// the session ends).
pub fn read_to_eof(id: u32, wait: Option<Duration>, max: usize) -> Chunk {
    let (lock, cv) = registry();
    let deadline = wait.map(|w| Instant::now() + w);
    let mut text = String::new();
    let mut reg = lock.lock().unwrap();
    loop {
        let Some(s) = reg.sessions.iter_mut().find(|s| s.id == id) else {
            return Chunk::End(text);
        };
        while let Some(mut l) = s.lines.pop_front() {
            l.push('\n');
            let room = max.saturating_sub(text.len());
            if l.len() > room {
                // the part that fits; the rest stays first in the log
                let mut cut = room;
                while cut > 0 && !l.is_char_boundary(cut) {
                    cut -= 1;
                }
                text.push_str(&l[..cut]);
                let rest = l[cut..].trim_end_matches('\n').to_string();
                s.lines.push_front(rest);
                return Chunk::Full(text);
            }
            text.push_str(&l);
        }
        if s.stopped {
            return Chunk::End(text);
        }
        let now = Instant::now();
        match deadline {
            Some(d) if d > now => {
                reg = cv.wait_timeout(reg, d - now).unwrap().0;
            }
            Some(_) => return Chunk::Text { text, timed_out: true },
            None => {
                reg = cv.wait(reg).unwrap();
            }
        }
    }
}

/// The session's reader went away (its service detached): the engine
/// removes an interactive session then.
pub fn end(id: u32) {
    let (lock, cv) = registry();
    let mut reg = lock.lock().unwrap();
    let before = reg.sessions.len();
    reg.sessions.retain(|s| s.id != id);
    if reg.sessions.len() < before {
        LIVE.fetch_sub(1, Ordering::Relaxed);
    }
    cv.notify_all();
}

/// `TracePluginImpl::logRecord`: the header line - the local time to the
/// ten-thousandth, the process id and the plugin's address, the action -
/// then the record's text and an empty line.
fn record(ptr: u64, action: &str, body: &str) -> String {
    let (ts, frac) = local_now();
    format!(
        "{}.{:04} ({}:0x{:x}) {}\n{}\n",
        ts.replacen(' ', "T", 1),
        frac,
        std::process::id(),
        ptr,
        action,
        body
    )
}

/// A record into the session's log, one line per line.
fn push_record(s: &mut Session, rec: &str) {
    let mut lines: Vec<&str> = rec.split('\n').collect();
    // the text ends with its newline: no line after it
    if lines.last() == Some(&"") {
        lines.pop();
    }
    for l in lines {
        s.lines.push_back(l.to_string());
    }
}

/// One attachment as a trace record describes it.
#[derive(Clone, Debug)]
pub struct Att {
    pub id: i64,
    /// the database file
    pub db: String,
    pub user: String,
    /// the role, `NONE` when none was asked for
    pub role: String,
    pub charset: String,
    /// `TCPv4:127.0.0.1/49420`
    pub remote: Option<String>,
    /// the client process and its id, from the DPB
    pub process: Option<(String, i32)>,
}

impl Att {
    /// `register_connection`'s description: the file, `ATT_<id>`, the user
    /// and role, the character set, the remote end - then the process.
    fn description(&self) -> String {
        let mut d = format!("\t{} (ATT_{}", self.db, self.id);
        if self.role.is_empty() {
            d.push_str(&format!(", {}", self.user));
        } else {
            d.push_str(&format!(", {}:{}", self.user, self.role));
        }
        d.push_str(&format!(", {}", if self.charset.is_empty() { "NONE" } else { &self.charset }));
        match &self.remote {
            Some(r) => d.push_str(&format!(", {})", r)),
            None => d.push_str(", <internal>)"),
        }
        if let Some((name, pid)) = &self.process {
            if !name.is_empty() {
                d.push_str(&format!("\n\t{}:{}", name, pid));
            }
        }
        d.push('\n');
        d
    }
}

/// The plugin of session `s` for attachment `att`, created on first use:
/// the text read for the attachment's database, TRACE_INIT written when it
/// traces it, the reader's error written when it cannot be read.
fn plugin_for<'a>(s: &'a mut Session, att: &Att, similar: &dyn Fn(&str, &str) -> Result<bool, ()>) -> Option<&'a Plugin> {
    if !s.plugins.contains_key(&att.id) {
        let made = match read_config(&s.text, &att.db, similar) {
            Ok(Some(c)) if c.flag("enabled") && (c.uint("connection_id") == 0 || c.uint("connection_id") as i64 == att.id) => {
                let ptr = 0x7f00_0000_0000u64 + ((s.id as u64) << 24) + ((att.id as u64 & 0xff_ffff) << 4);
                if c.flag("log_initfini") {
                    let rec = record(ptr, "TRACE_INIT", &format!("\tSESSION_{} {}\n\t{}\n", s.id, shown_name(&s.name), c.text("log_filename")));
                    push_record(s, &rec);
                }
                Some(Plugin { config: c, ptr })
            }
            Ok(_) => None,
            Err(e) => {
                let err = format!("Error creating trace session for database \"{}\":\n{}\n", att.db, e);
                push_record(s, &err);
                None
            }
        };
        s.plugins.insert(att.id, made);
    }
    s.plugins.get(&att.id).and_then(|p| p.as_ref())
}

/// An event of attachment `att`: for every active session tracing it whose
/// config `wants` it, the record `action` with the text `body` makes -
/// under the attachment's description (and, for a transaction's event,
/// the transaction's before it: `tra`).
pub fn event(
    att: &Att,
    similar: &dyn Fn(&str, &str) -> Result<bool, ()>,
    wants: &dyn Fn(&Config) -> bool,
    action: &str,
    tra: Option<&str>,
    body: &dyn Fn(&Config) -> String,
) {
    if !any() {
        return;
    }
    let (lock, cv) = registry();
    let mut reg = lock.lock().unwrap();
    let mut wrote = false;
    for s in reg.sessions.iter_mut().filter(|s| !s.stopped) {
        let active = s.active;
        let Some(p) = plugin_for(s, att, similar) else {
            continue;
        };
        if !active || !wants(&p.config) {
            continue;
        }
        let text = format!("{}{}{}", att.description(), tra.unwrap_or(""), body(&p.config));
        let rec = record(p.ptr, action, &text);
        push_record(s, &rec);
        wrote = true;
    }
    if wrote {
        cv.notify_all();
    }
}

/// The attachment's end: DETACH_DATABASE (DROP_DATABASE) where connections
/// are logged, then the plugin's TRACE_FINI, and the plugin dropped.
pub fn detach(att: &Att, drop: bool, similar: &dyn Fn(&str, &str) -> Result<bool, ()>) {
    if !any() {
        return;
    }
    event(att, similar, &|c| c.flag("log_connections"), if drop { "DROP_DATABASE" } else { "DETACH_DATABASE" }, None, &|_| String::new());
    let (lock, cv) = registry();
    let mut reg = lock.lock().unwrap();
    for s in reg.sessions.iter_mut() {
        if let Some(Some(p)) = s.plugins.remove(&att.id) {
            if p.config.flag("log_initfini") && !s.stopped {
                let rec = record(p.ptr, "TRACE_FINI", &format!("\tSESSION_{} {}\n\t{}\n", s.id, shown_name(&s.name), p.config.text("log_filename")));
                push_record(s, &rec);
            }
        }
    }
    cv.notify_all();
}

/// The transaction description of `register_transaction`: `TRA_<id>`,
/// `INIT_<id>` when a retaining commit moved it on, the isolation, the
/// wait and the access mode.
pub fn transaction_description(id: i64, initial: Option<i64>, isolation: &str, wait: Option<i32>, read_only: bool) -> String {
    let mut d = format!("\t\t(TRA_{}, ", id);
    if let Some(i) = initial.filter(|i| *i != id) {
        d.push_str(&format!("INIT_{}, ", i));
    }
    d.push_str(isolation);
    match wait {
        None => d.push_str(" | WAIT"),
        Some(0) => d.push_str(" | NOWAIT"),
        Some(n) => d.push_str(&format!(" | WAIT {}", n)),
    }
    d.push_str(if read_only { " | READ_ONLY" } else { " | READ_WRITE" });
    d.push_str(")\n");
    d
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

/// `SIMILAR TO` as the trace reader runs it: the server's own compiler with
/// `\` as the escape (TraceConfiguration.cpp builds its matcher that way).
pub fn similar(pattern: &str, value: &str) -> Result<bool, ()> {
    let re = crate::server::sim_compile(pattern, Some('\\')).ok_or(())?;
    Ok(crate::server::sim_match(&re, value))
}

/// The session's name as a plugin prints it: an unnamed session's is one
/// space (TracePluginImpl's `ses_name && *ses_name ? ses_name : " "`).
fn shown_name(name: &str) -> &str {
    if name.is_empty() {
        " "
    } else {
        name
    }
}

/// One element of a status vector, as the wire carries it.
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Gds(u32),
    Num(i32),
    Str(String),
}

/// The engine's text for a status code (`msgtext`, generated from its
/// message headers).
fn message(code: u32) -> Option<&'static str> {
    let m = crate::msgtext::MESSAGES;
    m.binary_search_by_key(&code, |e| e.0).ok().map(|i| m[i].1)
}

/// `TraceStatusVectorImpl::getText`: each code as `%9lu : <message>`, the
/// message's `@n` filled from the arguments after it (fb_interpret).
pub fn status_text(v: &[Status]) -> String {
    status_messages(v).into_iter().map(|(code, text)| format!("{:9} : {}\n", code, text)).collect()
}

/// ...the messages alone.
pub fn status_lines(v: &[Status]) -> Vec<String> {
    status_messages(v).into_iter().map(|m| m.1).collect()
}

fn status_messages(v: &[Status]) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < v.len() {
        let Status::Gds(code) = v[i] else {
            i += 1;
            continue;
        };
        i += 1;
        if code == 0 {
            continue;
        }
        let mut args: Vec<String> = Vec::new();
        while i < v.len() {
            match &v[i] {
                Status::Gds(_) => break,
                Status::Num(n) => args.push(n.to_string()),
                Status::Str(s) => args.push(s.clone()),
            }
            i += 1;
        }
        let text = match message(code) {
            Some(t) => {
                let mut s = t.to_string();
                // @10 before @1, so the longer marker is not half-filled
                for k in (1..=args.len()).rev() {
                    s = s.replace(&format!("@{}", k), &args[k - 1]);
                }
                s
            }
            None => format!("unknown ISC error {}", code),
        };
        out.push((code, text));
    }
    out
}

/// `register_sql_statement`'s description: `Statement <id>:` when the
/// statement has one (an EXECUTE IMMEDIATE has none), the 79-dash rule,
/// the text - cut to `max_sql_length` with `...` after it.
pub fn statement_text(c: &Config, id: i64, sql: &str) -> String {
    let mut d = String::from("\n");
    if id != 0 {
        d.push_str(&format!("Statement {}:\n", id));
    }
    d.push_str(&"-".repeat(79));
    d.push('\n');
    let max = c.uint("max_sql_length") as usize;
    if max > 3 && sql.len() > max {
        let mut cut = max - 3;
        while !sql.is_char_boundary(cut) {
            cut -= 1;
        }
        d.push_str(&sql[..cut]);
        d.push_str("...");
    } else {
        d.push_str(sql);
    }
    d.push('\n');
    d
}

/// `checkStatement`'s filters: `include_filter` must match the text and
/// `exclude_filter` must not (SIMILAR TO, the whole text).
pub fn statement_wanted(c: &Config, sql: &str, similar: &dyn Fn(&str, &str) -> Result<bool, ()>) -> bool {
    let inc = c.text("include_filter");
    if !inc.is_empty() && !similar(inc, sql).unwrap_or(false) {
        return false;
    }
    let exc = c.text("exclude_filter");
    if !exc.is_empty() && similar(exc, sql).unwrap_or(false) {
        return false;
    }
    true
}

/// `appendGlobalCounts` with only the time this server measures: its
/// page counters are not kept per statement, and a count it cannot
/// stand behind is left out, as the engine leaves out a zero.
pub fn elapsed_line(ms: u128) -> String {
    format!("{:7} ms\n", ms)
}

/// One statement parameter as the trace prints it: its type (what the
/// client's message BLR declares, `appendParams`' names) and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct StmtParam {
    pub ty: String,
    pub val: PVal,
}

/// A parameter's value, kept as the message carried it.
#[derive(Clone, Debug, PartialEq)]
pub enum PVal {
    Null,
    /// the bytes and their charset
    Text(Vec<u8>, u8),
    /// an exact number and its scale
    Exact(i128, i8),
    /// a double (`%.15g`) or a float (`%.7g`)
    Approx(f64, usize),
    Date(i32),
    Time(u32),
    Timestamp(i32, u32),
    Bool(bool),
    /// a DECFLOAT's text
    Dec(String),
    /// a blob / array / quad id: its two words
    Quad(u32, u32),
}

/// The parameter types the message BLR declares, with a text's charset
/// (`att_cs` for a bare blr_text / blr_varying, or charset 127, the
/// attachment's): as `parse_param_blr` reads the same BLR. None when it
/// is a shape the reader refuses too.
pub fn param_types(b: &[u8], att_cs: u8) -> Option<Vec<(String, u8)>> {
    if b.len() < 6 || !matches!(b[0], 4 | 5) || b[1] != 2 || b[2] != 4 {
        return None;
    }
    let count = u16::from_le_bytes([b[4], b[5]]) as usize;
    let mut out = Vec::with_capacity(count / 2);
    let mut i = 6;
    let word = |i: usize| -> Option<u16> { Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?])) };
    let cs_of = |c: u16| if c == 127 { att_cs } else { c as u8 };
    let scaled = |name: &str, s: i8| if s != 0 { format!("{name}(*, {s})") } else { name.to_string() };
    for field in 0..count {
        let dt = *b.get(i)?;
        i += 1;
        let ty = match dt {
            14 => {
                let len = word(i)?;
                i += 2;
                (format!("char({len})"), att_cs)
            }
            15 | 38 => {
                let cs = cs_of(word(i)?);
                let len = word(i + 2)?;
                i += 4;
                let name = match (dt, cs == 1) {
                    (15, true) => "binary",
                    (15, false) => "char",
                    (_, true) => "varbinary",
                    (_, false) => "varchar",
                };
                (format!("{name}({len})"), cs)
            }
            37 => {
                let len = word(i)?;
                i += 2;
                (format!("varchar({len})"), att_cs)
            }
            7 | 8 | 16 | 26 => {
                let s = *b.get(i)? as i8;
                i += 1;
                let name = match dt {
                    7 => "smallint",
                    8 => "integer",
                    16 => "bigint",
                    _ => "int128",
                };
                (scaled(name, s), 0)
            }
            27 | 11 => ("double precision".to_string(), 0),
            10 => ("float".to_string(), 0),
            35 => ("timestamp".to_string(), 0),
            12 => ("date".to_string(), 0),
            13 => ("time".to_string(), 0),
            23 => ("boolean".to_string(), 0),
            24 => ("decfloat(16)".to_string(), 0),
            25 => ("decfloat(34)".to_string(), 0),
            28 | 30 => ("time with time zone".to_string(), 0),
            29 | 31 => ("timestamp with time zone".to_string(), 0),
            9 => {
                i += 1;
                ("quad".to_string(), 0)
            }
            17 => {
                i += 4;
                ("blob".to_string(), 0)
            }
            _ => return None,
        };
        if field % 2 == 0 {
            out.push(ty);
        }
    }
    Some(out)
}

/// `exactNumericToStr` (common/utils.cpp): zero is `0` at any scale; a
/// negative scale puts the point in, with a leading `0.` and zeros when
/// the digits are fewer; a positive one appends zeros.
pub fn exact_text(v: i128, scale: i8) -> String {
    if v == 0 {
        return "0".to_string();
    }
    let mut digits = v.unsigned_abs().to_string();
    if scale > 0 {
        digits.push_str(&"0".repeat(scale as usize));
    } else if scale < 0 {
        let frac = (-(scale as i32)) as usize;
        if digits.len() <= frac {
            digits = format!("0.{}{}", "0".repeat(frac - digits.len()), digits);
        } else {
            digits.insert(digits.len() - frac, '.');
        }
    }
    if v < 0 {
        digits.insert(0, '-');
    }
    digits
}

/// C's `%.<p>g`.
pub fn c_g(v: f64, p: usize) -> String {
    if v.is_nan() {
        return if v.is_sign_negative() { "-nan" } else { "nan" }.to_string();
    }
    if v.is_infinite() {
        return if v < 0.0 { "-inf" } else { "inf" }.to_string();
    }
    let p = p.max(1);
    if v == 0.0 {
        return if v.is_sign_negative() { "-0" } else { "0" }.to_string();
    }
    let e = format!("{:.*e}", p - 1, v);
    let (mant, exp) = e.split_once('e').unwrap();
    let x: i32 = exp.parse().unwrap();
    let strip = |s: &str| -> String {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if x < -4 || x >= p as i32 {
        format!("{}e{}{:02}", strip(mant), if x < 0 { '-' } else { '+' }, x.abs())
    } else {
        strip(&format!("{:.*}", (p as i32 - 1 - x).max(0) as usize, v))
    }
}

fn date_text(d: i32) -> String {
    let (y, m, dd) = fire_crab_exe::cvt_datetime::civil_of(d);
    format!("{y:04}-{m:02}-{dd:02}")
}

fn time_text(t: u32) -> String {
    let s = t / 10000;
    format!("{:02}:{:02}:{:02}.{:04}", s / 3600, s / 60 % 60, s % 60, t % 10000)
}

/// The text a string parameter reads as (`descToUTF8`, TraceObjects.cpp):
/// OCTETS and [VAR]BINARY as upper-case hex (gh_8356), UTF-8 as it is,
/// NONE with `?` for each byte past 127 (measured: `héllo` under NONE
/// printed `h??llo`), another charset decoded by its table.
fn utf8_of(b: &[u8], cs: u8) -> Vec<u8> {
    match cs {
        1 => b.iter().flat_map(|x| format!("{x:02X}").into_bytes()).collect(),
        0 | 2 => b.iter().map(|&x| if x > 127 { b'?' } else { x }).collect(),
        3 | 4 => b.to_vec(),
        _ => fire_crab_ods::intl::decode_text(cs, b).map(String::into_bytes).unwrap_or_else(|| b.to_vec()),
    }
}

/// The parameter lines (`appendParams`): `param<i> = <type>, "<value>"`,
/// a string cut to `max_arg_length` with `...`, past `max_arg_count`
/// one `...<n> more arguments skipped...` line.
pub fn params_text(c: &Config, ps: &[StmtParam]) -> String {
    let max_len = c.uint("max_arg_length") as usize;
    let max_count = c.uint("max_arg_count") as usize;
    let mut out = String::new();
    for (i, p) in ps.iter().enumerate() {
        if max_count != 0 && i >= max_count {
            out.push_str(&format!("...{} more arguments skipped...\n", ps.len() - i));
            break;
        }
        let v = match &p.val {
            PVal::Null => "<NULL>".to_string(),
            PVal::Text(b, cs) => {
                let u = utf8_of(b, *cs);
                if max_len != 0 && u.len() > max_len {
                    let keep = max_len.saturating_sub(3).min(u.len());
                    format!("{}...", String::from_utf8_lossy(&u[..if max_len < 3 { 0 } else { keep }]))
                } else {
                    String::from_utf8_lossy(&u).into_owned()
                }
            }
            PVal::Exact(v, s) => exact_text(*v, *s),
            PVal::Approx(v, p) => c_g(*v, *p),
            PVal::Date(d) => date_text(*d),
            PVal::Time(t) => time_text(*t),
            PVal::Timestamp(d, t) => format!("{}T{}", date_text(*d), time_text(*t)),
            PVal::Bool(b) => if *b { "<true>" } else { "<false>" }.to_string(),
            PVal::Dec(s) => s.clone(),
            PVal::Quad(h, l) => format!("{h:08X}{l:08X}"),
        };
        out.push_str(&format!("param{i} = {}, \"{v}\"\n", p.ty));
    }
    out
}

#[cfg(test)]
mod record_tests {
    use super::*;

    /// the engine's own text for `select * from nosuch` (captured from
    /// LI-T6.0.0.2182's trace log, ERROR AT JStatement::prepare)
    #[test]
    fn a_status_vector_reads_as_the_engine_prints_it() {
        let v = vec![
            Status::Gds(335544569),
            Status::Gds(335544436),
            Status::Num(-204),
            Status::Gds(335544580),
            Status::Gds(335544382),
            Status::Str("\"NOSUCH\"".into()),
            Status::Gds(336397208),
            Status::Num(1),
            Status::Num(15),
        ];
        assert_eq!(
            status_text(&v),
            "335544569 : Dynamic SQL Error\n\
             335544436 : SQL error code = -204\n\
             335544580 : Table unknown\n\
             335544382 : \"NOSUCH\"\n\
             336397208 : At line 1, column 15\n"
        );
    }

    fn config(text: &str) -> Config {
        read_config(text, "/x/a.fdb", &|_, _| Ok(true)).unwrap().unwrap()
    }

    #[test]
    fn parameters_read_as_append_params_prints_them() {
        let c = config("database\n{\nenabled = true\nmax_arg_length = 10\nmax_arg_count = 3\n}\n");
        assert_eq!(exact_text(1234, -2), "12.34");
        assert_eq!(exact_text(-5, -4), "-0.0005");
        assert_eq!(exact_text(0, -2), "0");
        assert_eq!(exact_text(7, 2), "700");
        assert_eq!(exact_text(-1005, -3), "-1.005");
        assert_eq!(c_g(1.5, 15), "1.5");
        assert_eq!(c_g(0.25, 7), "0.25");
        assert_eq!(c_g(1e20, 15), "1e+20");
        assert_eq!(c_g(0.1 + 0.2, 15), "0.3");
        assert_eq!(c_g(123456789.0, 7), "1.234568e+08");
        assert_eq!(c_g(0.00001, 15), "1e-05");
        // blr_version5 begin message 0 count 6: text2 cs0 6, short; varying 5, short; long scale -2, short
        let blr = [5u8, 2, 4, 0, 6, 0, 15, 0, 0, 6, 0, 7, 0, 37, 5, 0, 7, 0, 8, 254, 7, 0, 255, 76];
        let ty = param_types(&blr, 4).unwrap();
        assert_eq!(ty, vec![("char(6)".to_string(), 0), ("varchar(5)".to_string(), 4), ("integer(*, -2)".to_string(), 0)]);
        let ps = vec![
            StmtParam { ty: ty[0].0.clone(), val: PVal::Text("h\u{e9}llo".as_bytes().to_vec(), 0) },
            StmtParam { ty: ty[1].0.clone(), val: PVal::Text(b"abcdefghijklmnop".to_vec(), 4) },
            StmtParam { ty: ty[2].0.clone(), val: PVal::Null },
            StmtParam { ty: "date".into(), val: PVal::Date(61395) },
        ];
        assert_eq!(
            params_text(&c, &ps),
            "param0 = char(6), \"h??llo\"\nparam1 = varchar(5), \"abcdefg...\"\nparam2 = integer(*, -2), \"<NULL>\"\n...1 more arguments skipped...\n"
        );
        let bin = vec![StmtParam { ty: "varbinary(16)".into(), val: PVal::Text(vec![0xD0, 0xEC, 0x01], 1) }];
        assert_eq!(params_text(&c, &bin), "param0 = varbinary(16), \"D0EC01\"\n");
        assert_eq!(date_text(61395), "2026-12-21");
        assert_eq!(time_text((13 * 3600 + 45 * 60 + 6) * 10000 + 1234), "13:45:06.1234");
    }

    #[test]
    fn a_statement_reads_with_its_id_and_rule() {
        let c = config("database\n{\nenabled = true\n}\n");
        let rule = "-".repeat(79);
        assert_eq!(statement_text(&c, 395, "insert into t1 values (1)"), format!("\nStatement 395:\n{}\ninsert into t1 values (1)\n", rule));
        assert_eq!(statement_text(&c, 0, "commit"), format!("\n{}\ncommit\n", rule));
        let c = config("database\n{\nenabled = true\nmax_sql_length = 10\n}\n");
        assert_eq!(statement_text(&c, 0, "select 1 from rdb$database"), format!("\n{}\nselect ...\n", rule));
    }

    #[test]
    fn a_transaction_reads_as_the_engine_describes_it() {
        assert_eq!(transaction_description(9, None, "CONCURRENCY", None, false), "\t\t(TRA_9, CONCURRENCY | WAIT | READ_WRITE)\n");
        assert_eq!(
            transaction_description(10, Some(6), "READ_COMMITTED | REC_VERSION", None, true),
            "\t\t(TRA_10, INIT_6, READ_COMMITTED | REC_VERSION | WAIT | READ_ONLY)\n"
        );
        assert_eq!(transaction_description(5, None, "CONSISTENCY", Some(0), false), "\t\t(TRA_5, CONSISTENCY | NOWAIT | READ_WRITE)\n");
        assert_eq!(transaction_description(5, None, "CONCURRENCY", Some(7), false), "\t\t(TRA_5, CONCURRENCY | WAIT 7 | READ_WRITE)\n");
        assert_eq!(elapsed_line(30), "     30 ms\n");
    }

    #[test]
    fn the_session_registry_answers_as_the_service_does() {
        let (id, line) = start("", "database\n{\nenabled = true\n}\n", "ALICE", "", true);
        assert_eq!(line, format!("Trace session ID {} started\n", id));
        assert_eq!(read(id, None), Read::Line(format!("Trace session ID {} started", id)));
        assert_eq!(set_active(id, false, "BOB", false), "No permissions to change other user trace session\n");
        assert_eq!(set_active(id, false, "ALICE", false), format!("Trace session ID {} paused\n", id));
        assert!(list("ALICE", false).contains("  flags:   suspend, local, trace\n"));
        assert!(!list("BOB", false).contains(&format!("Session ID: {}\n", id)));
        assert_eq!(read(id, None), Read::Timeout);
        assert_eq!(stop(id, "BOB", false), "No permissions to stop other user trace session\n");
        assert_eq!(stop(id, "SYSDBA", true), format!("Trace session ID {} stopped\n", id));
        assert_eq!(read(id, None), Read::End);
        assert_eq!(stop(id, "SYSDBA", true), format!("Trace session ID {} not found\n", id));
        end(id);
    }
}
