//! WHO MAY DO WHAT: the engine's access checks (`scl.epp`, `Statement::
//! verifyAccess`, the `checkPermission` of each DDL node).
//!
//! The engine collects an access list while it compiles a request and
//! verifies it once the request is compiled. The planners here keep no
//! such list, so the statement is read a second time: [Scan] walks the
//! tokens of the text and lists what it reads, writes and calls. The
//! same walk over a view's, a routine's or a trigger's stored source
//! gives what THEY do, and [verify] holds each item against the ACL of
//! its security class the way `walk_acl` does.
//!
//! * a view's tables are checked for the view's OWNER;
//! * a routine's or a trigger's body is checked for the caller OR the
//!   routine itself (`GRANT .. TO PROCEDURE P`), and for the owner when
//!   it is `SQL SECURITY DEFINER`;
//! * SYSDBA, the user the server was started with, the database's owner
//!   and whoever has RDB$ADMIN in force pass without being looked at.
//!
//! DML is refused at PREPARE, DDL at EXECUTE inside its own `.. failed`
//! wrapper, as measured on the engine.

use fire_crab_ods::names::guard;
use super::*;
use fire_crab_ods::format::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};

const SELECT: u32 = 1;
const DROP: u32 = 2;
const CONTROL: u32 = 4;
const ALTER: u32 = 16;
const INSERT: u32 = 64;
const DELETE: u32 = 128;
const UPDATE: u32 = 256;
const REFERENCES: u32 = 512;
const EXECUTE: u32 = 1024;
const USAGE: u32 = 2048;
const CREATE: u32 = 4096;
const ALL: u32 = !0;

/// `RDB$ROLES.RDB$SYSTEM_PRIVILEGES` bits (`SystemPrivileges.h`).
pub(super) const USER_MANAGEMENT: u32 = 1;
pub(super) const MONITOR_ANY_ATTACHMENT: u32 = 7;
const CHANGE_SHUTDOWN_MODE: u32 = 5;
const ACCESS_SHUTDOWN_DATABASE: u32 = 8;
const USE_GFIX_UTILITY: u32 = 13;
const USE_NBACKUP_UTILITY: u32 = 4;
const USE_GBAK_UTILITY: u32 = 11;
const USE_GSTAT_UTILITY: u32 = 12;
const CHANGE_HEADER_SETTINGS: u32 = 15;
pub(super) const IGNORE_DB_TRIGGERS: u32 = 14;
pub(super) const USE_GRANTED_BY_CLAUSE: u32 = 20;
pub(super) const READ_RAW_PAGES: u32 = 2;
const MODIFY_EXT_CONN_POOL: u32 = 25;
const DROP_DATABASE: u32 = 10;
const SELECT_ANY_OBJECT: u32 = 16;
const ACCESS_ANY_OBJECT: u32 = 17;
const MODIFY_ANY_OBJECT: u32 = 18;
const CHANGE_MAPPING_RULES: u32 = 19;
const GRANT_REVOKE_ON_ANY_OBJECT: u32 = 21;
const GRANT_REVOKE_ANY_DDL_RIGHT: u32 = 22;

const GDS_NO_PRIV: i32 = 335544352;
const GDS_EFFECTIVE_USER: i32 = 335545254;
const DYN: i32 = 336068608;

fn mask_name(mask: u32) -> &'static str {
    // raiseError (scl.epp) names the first of its table's order
    [
        (ALTER, "ALTER"),
        (CONTROL, "CONTROL"),
        (DROP, "DROP"),
        (INSERT, "INSERT"),
        (UPDATE, "UPDATE"),
        (DELETE, "DELETE"),
        (SELECT, "SELECT"),
        (REFERENCES, "REFERENCES"),
        (EXECUTE, "EXECUTE"),
        (USAGE, "USAGE"),
        (CREATE, "CREATE"),
    ]
    .iter()
    .find(|(m, _)| mask & m != 0)
    .map_or("", |(_, n)| n)
}

/// The kinds of object a class guards, in the engine's own order
/// (`obj.h`: an access list is sorted by type first).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
enum Kind {
    Database = 21,
    Relation = 22,
    Procedure = 24,
    Function = 25,
    Package = 26,
    Generator = 27,
    Domain = 28,
    Exception = 29,
    Role = 30,
    Charset = 31,
    Collation = 32,
    Filter = 33,
    Schema = 39,
    Column = 102,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Database => "DATABASE",
            Kind::Relation => "TABLE",
            Kind::Procedure => "PROCEDURE",
            Kind::Function => "FUNCTION",
            Kind::Package => "PACKAGE",
            Kind::Generator => "GENERATOR",
            Kind::Domain => "DOMAIN",
            Kind::Exception => "EXCEPTION",
            Kind::Role => "ROLE",
            Kind::Charset => "CHARACTER SET",
            Kind::Collation => "COLLATION",
            Kind::Filter => "FILTER",
            Kind::Schema => "SCHEMA",
            Kind::Column => "COLUMN",
        }
    }

    /// The catalog relation and its name column.
    fn catalog(self) -> (&'static str, &'static str) {
        match self {
            Kind::Database => ("RDB$DATABASE", ""),
            Kind::Relation | Kind::Column => ("RDB$RELATIONS", "RDB$RELATION_NAME"),
            Kind::Procedure => ("RDB$PROCEDURES", "RDB$PROCEDURE_NAME"),
            Kind::Function => ("RDB$FUNCTIONS", "RDB$FUNCTION_NAME"),
            Kind::Package => ("RDB$PACKAGES", "RDB$PACKAGE_NAME"),
            Kind::Generator => ("RDB$GENERATORS", "RDB$GENERATOR_NAME"),
            Kind::Domain => ("RDB$FIELDS", "RDB$FIELD_NAME"),
            Kind::Exception => ("RDB$EXCEPTIONS", "RDB$EXCEPTION_NAME"),
            Kind::Role => ("RDB$ROLES", "RDB$ROLE_NAME"),
            Kind::Charset => ("RDB$CHARACTER_SETS", "RDB$CHARACTER_SET_NAME"),
            Kind::Collation => ("RDB$COLLATIONS", "RDB$COLLATION_NAME"),
            Kind::Filter => ("RDB$FILTERS", "RDB$FUNCTION_NAME"),
            Kind::Schema => ("RDB$SCHEMAS", "RDB$SCHEMA_NAME"),
        }
    }

    fn schema_bound(self) -> bool {
        !matches!(self, Kind::Database | Kind::Role | Kind::Filter | Kind::Schema)
    }

    fn of_word(w: &str) -> Option<Kind> {
        Some(match w {
            "DATABASE" => Kind::Database,
            "TABLE" | "VIEW" => Kind::Relation,
            "PROCEDURE" => Kind::Procedure,
            "FUNCTION" => Kind::Function,
            "PACKAGE" => Kind::Package,
            "SEQUENCE" | "GENERATOR" => Kind::Generator,
            "DOMAIN" => Kind::Domain,
            "EXCEPTION" => Kind::Exception,
            "ROLE" => Kind::Role,
            "COLLATION" => Kind::Collation,
            "FILTER" => Kind::Filter,
            "SCHEMA" => Kind::Schema,
            _ => return None,
        })
    }
}

fn quoted(n: &str) -> String {
    format!("\"{}\"", n.replace('"', "\"\""))
}

// ---------------------------------------------------------------------
// THE CATALOG
// ---------------------------------------------------------------------

/// What a check needs of one object's catalog row.
#[derive(Clone, Debug, Default, PartialEq)]
struct Object {
    schema: String,
    name: String,
    owner: String,
    class: Option<String>,
    /// `RDB$RELATIONS.RDB$DEFAULT_CLASS`: the class of every column that
    /// has none of its own
    default_class: Option<String>,
    id: i64,
    system: bool,
    view: bool,
    /// `RDB$SQL_SECURITY`
    definer: bool,
}

impl Object {
    fn qualified(&self, kind: Kind) -> String {
        match kind {
            Kind::Database => String::new(),
            Kind::Role => quoted(&self.name),
            k if k.schema_bound() => format!("{}.{}", quoted(&self.schema), quoted(&self.name)),
            _ => quoted(&self.name),
        }
    }
}

fn text(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::Text(t)) => {
            let t = t.trim_end();
            (!t.is_empty()).then(|| t.to_string())
        }
        _ => None,
    }
}

fn number(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Int(n)) => Some(*n),
        _ => None,
    }
}

/// Every row of a catalog relation, the named columns only (a column the
/// file does not have reads as NULL).
pub(super) fn each_row(db: &Database, relation: &str, columns: &[&str], mut f: impl FnMut(&[Option<&Value>])) {
    let Some((cols, descs)) = sys_rel(db, relation) else { return };
    let Some(rel) = fire_crab_ods::resolve_relation(&db.bytes(), db.page_size, relation) else { return };
    let ids: Vec<Option<usize>> =
        columns.iter().map(|n| cols.iter().find(|c| c.name == *n).map(|c| c.field_id as usize)).collect();
    for_each_catalog_record(db, rel, &[(0u8, descs)], usize::MAX, |v| {
        let row: Vec<Option<&Value>> = ids.iter().map(|i| i.and_then(|i| v.get(i))).collect();
        f(&row);
    });
}

/// The object a name means: the schema written, else PUBLIC, else SYSTEM.
/// `package` is the package a routine is a member of.
fn object(db: &Database, kind: Kind, schema: Option<&str>, package: Option<&str>, name: &str) -> Option<Object> {
    let key = format!("{:?}\u{1f}{:?}\u{1f}{:?}\u{1f}{}", kind, schema, package, name);
    db_memo(db, "privs-object", &key, || object_read(db, kind, schema, package, name))
}

/// `MET_get_ss_definer`: what SQL SECURITY an object that does not say has,
/// its schema's or the database's.
fn default_definer(db: &Database, schema: &str) -> bool {
    db_memo(db, "privs-definer", schema, || {
        let (mut of_schema, mut of_database) = (None, None);
        each_row(db, "RDB$SCHEMAS", &["RDB$SCHEMA_NAME", "RDB$SQL_SECURITY"], |v| {
            if let (Some(n), Some(Value::Bool(b))) = (text(v[0]), v[1]) {
                if n == schema {
                    of_schema = Some(*b);
                }
            }
        });
        each_row(db, "RDB$DATABASE", &["RDB$SQL_SECURITY"], |v| {
            if let Some(Value::Bool(b)) = v[0] {
                of_database = Some(*b);
            }
        });
        of_schema.or(of_database).unwrap_or(false)
    })
}

fn object_read(db: &Database, kind: Kind, schema: Option<&str>, package: Option<&str>, name: &str) -> Option<Object> {
    let (relation, name_column) = kind.catalog();
    let id_column = match kind {
        Kind::Procedure => "RDB$PROCEDURE_ID",
        Kind::Function => "RDB$FUNCTION_ID",
        _ => "RDB$RELATION_ID",
    };
    let runs_bodies = matches!(kind, Kind::Relation | Kind::Procedure | Kind::Function | Kind::Package);
    let mut best: Option<(usize, Object)> = None;
    each_row(
        db,
        relation,
        &[
            name_column,
            "RDB$SCHEMA_NAME",
            "RDB$PACKAGE_NAME",
            "RDB$OWNER_NAME",
            "RDB$SECURITY_CLASS",
            "RDB$DEFAULT_CLASS",
            id_column,
            "RDB$SYSTEM_FLAG",
            "RDB$VIEW_SOURCE",
            "RDB$SQL_SECURITY",
        ],
        |v| {
            let row_name = text(v[0]).unwrap_or_default();
            let row_package = if kind == Kind::Package { None } else { text(v[2]) };
            if (kind != Kind::Database && row_name != name) || row_package.as_deref() != package {
                return;
            }
            let row_schema = match kind {
                Kind::Schema => name.to_string(),
                _ => text(v[1]).unwrap_or_else(|| "PUBLIC".into()),
            };
            let rank = match schema {
                Some(s) if s == row_schema => 0,
                Some(_) => return,
                None if row_schema == "PUBLIC" || !kind.schema_bound() => 0,
                None if row_schema == "SYSTEM" => 1,
                None => return,
            };
            if best.as_ref().is_some_and(|(r, _)| *r <= rank) {
                return;
            }
            best = Some((
                rank,
                Object {
                    name: row_name,
                    owner: text(v[3]).unwrap_or_else(|| "SYSDBA".into()),
                    class: text(v[4]),
                    default_class: text(v[5]),
                    id: number(v[6]).unwrap_or(0),
                    system: row_schema == "SYSTEM" || number(v[7]).unwrap_or(0) == 1,
                    view: matches!(v[8], Some(Value::Blob(..))),
                    definer: match v[9] {
                        Some(Value::Bool(b)) => *b,
                        _ => runs_bodies && default_definer(db, &row_schema),
                    },
                    schema: row_schema,
                },
            ));
        },
    );
    best.map(|(_, o)| o)
}

/// The ACL of a security class; None where there is no such class.
fn acl_of(db: &Database, class: &str) -> Option<std::rc::Rc<Vec<u8>>> {
    db_memo(db, "privs-acl", class, || {
        let mut out = None;
        each_row(db, "RDB$SECURITY_CLASSES", &["RDB$SECURITY_CLASS", "RDB$ACL"], |v| {
            if text(v[0]).as_deref() == Some(class) {
                if let Some(Value::Blob(r, n)) = v[1] {
                    out = fire_crab_blb::read_blob_content(&db.bytes(), db.page_size, *r, *n).map(std::rc::Rc::new);
                }
            }
        });
        out
    })
}

/// One row of `RDB$USER_PRIVILEGES`.
#[derive(Clone, Debug)]
struct Grant {
    user: String,
    user_type: i64,
    grantor: String,
    letter: String,
    option: i64,
    object: String,
    field: Option<String>,
    object_type: i64,
}

fn grants_on(db: &Database, object: &str, object_type: i64) -> std::rc::Rc<Vec<Grant>> {
    db_memo(db, "privs-grants", &format!("{object}\u{1f}{object_type}"), || {
        std::rc::Rc::new(grants_where(db, |g| g.object == object && g.object_type == object_type))
    })
}

fn grants_where(db: &Database, keep: impl Fn(&Grant) -> bool) -> Vec<Grant> {
    let mut out = Vec::new();
    each_row(
        db,
        "RDB$USER_PRIVILEGES",
        &[
            "RDB$USER",
            "RDB$USER_TYPE",
            "RDB$GRANTOR",
            "RDB$PRIVILEGE",
            "RDB$GRANT_OPTION",
            "RDB$RELATION_NAME",
            "RDB$FIELD_NAME",
            "RDB$OBJECT_TYPE",
        ],
        |v| {
            let g = Grant {
                user: text(v[0]).unwrap_or_default(),
                user_type: number(v[1]).unwrap_or(8),
                grantor: text(v[2]).unwrap_or_default(),
                letter: text(v[3]).unwrap_or_default(),
                option: number(v[4]).unwrap_or(0),
                object: text(v[5]).unwrap_or_default(),
                field: text(v[6]),
                object_type: number(v[7]).unwrap_or(0),
            };
            if keep(&g) {
                out.push(g);
            }
        },
    );
    out
}

// ---------------------------------------------------------------------
// THE USER
// ---------------------------------------------------------------------

/// A user with the roles in force (`UserId::roleInUse`) and the system
/// privileges they carry.
#[derive(Clone, Debug)]
struct Who {
    name: String,
    roles: BTreeSet<String>,
    system: u64,
}

impl Who {
    fn holds(&self, privilege: u32) -> bool {
        self.system >> privilege & 1 == 1
    }

    /// `get_sys_privileges`
    fn any_object(&self) -> u32 {
        let select = SELECT | REFERENCES;
        let access = select | INSERT | UPDATE | DELETE | EXECUTE | USAGE;
        let modify = CREATE | ALTER | CONTROL | DROP;
        (if self.holds(SELECT_ANY_OBJECT) { select } else { 0 })
            | (if self.holds(ACCESS_ANY_OBJECT) { access } else { 0 })
            | (if self.holds(MODIFY_ANY_OBJECT) { modify } else { 0 })
    }
}

/// Nobody asks these users anything: SYSDBA, the user the server was
/// started with, the database's owner.
fn above_checks(db: &Database, name: &str) -> bool {
    name == "SYSDBA"
        || SERVER_USER.get().is_some_and(|u| guard(u) == name)
        || object(db, Kind::Database, None, None, "").is_some_and(|d| d.owner == name)
}

/// `name` with the session role `role` (None for anybody but the session's
/// own user: an owner acts with the DEFAULT roles alone).
fn who(db: &Database, name: &str, role: Option<&str>) -> Who {
    let key = format!("{name}\u{1f}{}", role.unwrap_or(""));
    db_memo(db, "privs-who", &key, || {
        if above_checks(db, name) {
            return Who { name: name.into(), roles: BTreeSet::new(), system: ALL as u64 | !0 };
        }
        let memberships = grants_where(db, |g| g.object_type == 13 && g.letter == "M");
        let mut roles = BTreeSet::new();
        // the session's role brings every role granted to it; a DEFAULT
        // one only what was granted to it by DEFAULT too
        let mut todo: Vec<(String, bool)> = Vec::new();
        if let Some(r) = role.filter(|r| *r != NO_ROLE) {
            todo.push((r.to_string(), true));
        }
        todo.extend(
            memberships
                .iter()
                .filter(|g| g.user_type == 8 && (g.user == name || g.user == "PUBLIC") && g.field.as_deref() == Some("D"))
                .map(|g| (g.object.clone(), false)),
        );
        let mut seen = HashSet::new();
        while let Some((r, every)) = todo.pop() {
            if !seen.insert((r.clone(), every)) {
                continue;
            }
            for g in &memberships {
                if g.user_type == 13 && g.user == r && (every || g.field.as_deref() == Some("D")) {
                    todo.push((g.object.clone(), every));
                }
            }
            roles.insert(r);
        }
        let mut system = 0u64;
        each_row(db, "RDB$ROLES", &["RDB$ROLE_NAME", "RDB$SYSTEM_PRIVILEGES"], |v| {
            let Some(n) = text(v[0]).filter(|n| roles.contains(n)) else { return };
            if n == "RDB$ADMIN" {
                system = !0;
                return;
            }
            let raw: Vec<u8> = match v[1] {
                Some(Value::Text(t)) => t.chars().map(|c| c as u32 as u8).collect(),
                _ => return,
            };
            for (i, b) in raw.iter().take(8).enumerate() {
                system |= (*b as u64) << (8 * i);
            }
        });
        Who { name: name.into(), roles, system }
    })
}

/// The session's roles in use and its system privilege bits: what
/// RDB$ROLE_IN_USE and RDB$SYSTEM_PRIVILEGE answer. One above the checks
/// has RDB$ADMIN in use and every privilege (measured: SYSDBA's
/// `RDB$ROLE_IN_USE('RDB$ADMIN')` is TRUE).
pub(super) fn session_roles(db: &Database) -> (BTreeSet<String>, u64) {
    let name = guard(&session_user()).into_owned();
    let role = guard(&current_role()).into_owned();
    if above_checks(db, &name) {
        let mut roles = BTreeSet::new();
        roles.insert("RDB$ADMIN".to_string());
        if role != NO_ROLE && !role.is_empty() {
            roles.insert(role);
        }
        return (roles, !0);
    }
    let w = who(db, &name, Some(&role));
    (w.roles, w.system)
}

pub(super) fn session_user() -> String {
    CURRENT_USER_NAME.with(|u| u.borrow().clone())
}

/// The session's user, or None when it passes every check.
fn checked_user(db: &Database) -> Option<Who> {
    let name = guard(&session_user()).into_owned();
    if name == "SYSDBA" || SERVER_USER.get().is_some_and(|u| guard(u) == name) {
        return None;
    }
    let w = who(db, &name, Some(&guard(&current_role())));
    (w.system != !0).then_some(w)
}

/// Does the session's user hold a system privilege?
pub(super) fn session_holds(db: &Database, privilege: u32) -> bool {
    checked_user(db).is_none_or(|w| w.holds(privilege))
}

/// Is the session's user one no check applies to?
pub(super) fn session_is_admin(db: &Database) -> bool {
    checked_user(db).is_none()
}

// ---------------------------------------------------------------------
// THE ACL
// ---------------------------------------------------------------------

/// The routine or trigger whose body asks: its ACL id and its name.
#[derive(Clone, Debug, PartialEq)]
struct Caller {
    acl_id: u8,
    schema: String,
    name: String,
}

const ID_TRIGGER: u8 = 9;
const ID_PROCEDURE: u8 = 10;
const ID_PACKAGE: u8 = 12;
const ID_FUNCTION: u8 = 13;

/// `walk_acl`: what the list gives this user, or this caller. An ACL that
/// cannot be read gives nothing.
fn walk_acl(acl: &[u8], user: &Who, caller: Option<&Caller>) -> u32 {
    /// a name of the list, as this process has names
    fn string(acl: &[u8], at: &mut usize) -> Option<String> {
        let n = *acl.get(*at)? as usize;
        let s = acl.get(*at + 1..*at + 1 + n)?;
        *at += 1 + n;
        Some(guard(&String::from_utf8_lossy(s)).into_owned())
    }
    let mut walk = || -> Option<u32> {
        if *acl.first()? != 2 {
            return None; // ACL_version
        }
        let (mut at, mut hit, mut mask) = (1, false, 0);
        loop {
            let c = *acl.get(at)?;
            at += 1;
            match c {
                0 => return Some(mask),
                1 => {
                    hit = true;
                    loop {
                        let id = *acl.get(at)?;
                        at += 1;
                        match id {
                            0 => break,
                            3 => hit &= string(acl, &mut at)? == user.name,
                            11 => {
                                let role = string(acl, &mut at)?;
                                hit &= user.roles.contains(&role);
                            }
                            7 | ID_TRIGGER | ID_PROCEDURE | ID_PACKAGE | ID_FUNCTION => {
                                let schema = string(acl, &mut at)?;
                                let name = string(acl, &mut at)?;
                                hit &= caller.is_some_and(|c| {
                                    c.acl_id == id && c.schema == schema && c.name == name
                                });
                            }
                            15 => {
                                let n: Option<u32> = string(acl, &mut at)?.trim().parse().ok();
                                hit &= n.is_some_and(|n| n < 64 && user.holds(n));
                            }
                            // a node is let through; groups, projects and
                            // the like are nobody's here
                            10.. => {
                                string(acl, &mut at)?;
                                hit = false;
                            }
                            _ => {
                                string(acl, &mut at)?;
                                hit = false;
                            }
                        }
                    }
                }
                2 => loop {
                    let p = *acl.get(at)?;
                    at += 1;
                    let m = match p {
                        0 => break,
                        1 => CONTROL,
                        2 => 0,
                        3 => DROP,
                        4 => SELECT | REFERENCES,
                        5 => INSERT | UPDATE | DELETE,
                        6 => ALTER,
                        7 => INSERT,
                        8 => DELETE,
                        9 => UPDATE,
                        10 => REFERENCES,
                        11 => EXECUTE,
                        12 => USAGE,
                        13 => CREATE,
                        _ => return None,
                    };
                    if hit {
                        mask |= m;
                    }
                },
                _ => return None,
            }
        }
    };
    walk().unwrap_or(0)
}

/// What a class gives. No class guards nothing, as on the engine.
fn class_mask(db: &Database, class: Option<&str>, user: &Who, caller: Option<&Caller>) -> u32 {
    match class.and_then(|c| acl_of(db, c)) {
        None => ALL,
        Some(acl) => walk_acl(&acl, user, caller),
    }
}

fn no_privilege(mask: u32, label: &str, name: String, user: Option<&str>) -> Vec<StatusItem> {
    let mut v = vec![
        StatusItem::Gds(GDS_NO_PRIV),
        StatusItem::Str(mask_name(mask).into()),
        StatusItem::Str(label.into()),
        StatusItem::Str(name),
    ];
    if let Some(u) = user {
        v.push(StatusItem::Gds(GDS_EFFECTIVE_USER));
        v.push(StatusItem::Str(u.into()));
    }
    v
}

// ---------------------------------------------------------------------
// READING A STATEMENT
// ---------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    /// a bare word, upper-cased
    Word(String),
    /// a quoted identifier, unquoted
    Quoted(String),
    Literal,
    Punct(char),
}

impl Tok {
    fn is(&self, w: &str) -> bool {
        matches!(self, Tok::Word(x) if x == w)
    }
    fn name(&self) -> Option<&str> {
        match self {
            Tok::Word(w) | Tok::Quoted(w) => Some(w),
            _ => None,
        }
    }
}

fn tokens(sql: &str) -> Vec<Tok> {
    let c: Vec<char> = sql.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let quoted_run = |i: &mut usize, q: char| -> String {
        let mut s = String::new();
        *i += 1;
        while *i < c.len() {
            if c[*i] == q {
                if c.get(*i + 1) == Some(&q) {
                    *i += 1;
                } else {
                    *i += 1;
                    break;
                }
            }
            s.push(c[*i]);
            *i += 1;
        }
        s
    };
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '-' && c.get(i + 1) == Some(&'-') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
        } else if (ch == 'q' || ch == 'Q') && c.get(i + 1) == Some(&'\'') && i + 2 < c.len() {
            // q'{..}' - an alternative quote
            let close = match c[i + 2] {
                '(' => ')',
                '[' => ']',
                '{' => '}',
                '<' => '>',
                x => x,
            };
            i += 3;
            while i < c.len() && !(c[i] == close && c.get(i + 1) == Some(&'\'')) {
                i += 1;
            }
            i += 2;
            out.push(Tok::Literal);
        } else if ch == '\'' {
            quoted_run(&mut i, '\'');
            out.push(Tok::Literal);
        } else if ch == '"' {
            out.push(Tok::Quoted(quoted_run(&mut i, '"')));
        } else if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '$') {
                i += 1;
            }
            out.push(Tok::Word(c[start..i].iter().collect::<String>().to_uppercase()));
        } else if ch.is_ascii_digit() {
            // a number, its fraction and exponent; not a range of names
            while i < c.len() && (c[i].is_ascii_alphanumeric() || (c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()))) {
                i += 1;
            }
            out.push(Tok::Literal);
        } else {
            out.push(Tok::Punct(ch));
            i += 1;
        }
    }
    out
}

/// One thing a request does to one object (`AccessItem`), ordered the way
/// the engine keeps its list.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Access {
    kind: Kind,
    class: String,
    /// whom it is checked for, when that is not whoever runs the request:
    /// the owner of the view it was reached through
    owner: Option<String>,
    mask: u32,
    name: String,
    column: Option<String>,
}

/// What a request runs besides itself (`ExternalAccess`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Runs {
    /// schema, package, name
    Procedure(i64, String, Option<String>, String),
    Function(i64, String, Option<String>, String),
    /// the triggers of a relation: its id, 1 insert / 2 update / 3 delete
    Triggers(u8, i64, String, String),
}

#[derive(Clone, Debug, Default)]
struct Uses {
    access: BTreeSet<Access>,
    runs: BTreeSet<(Runs, Option<String>)>,
    /// the relations named after FROM / JOIN / INTO, in text order
    relations: Vec<Object>,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Clause {
    #[default]
    Other,
    From,
}

/// One bracket level of a statement.
#[derive(Default)]
struct Frame {
    clause: Clause,
    /// the next name is a table's
    expect: bool,
    has_select: bool,
    /// alias (or name) and columns of what FROM lists
    sources: Vec<(String, Vec<String>)>,
    /// the column names used: qualifier, name
    refs: Vec<(Option<String>, String)>,
    /// refs no source of an earlier UNION arm claimed
    left_over: Vec<(Option<String>, String)>,
    /// WITH names: name, body start, body end, recursive
    ctes: Vec<(String, usize, usize, bool)>,
    /// the list of columns of an INSERT: names, not references
    column_list: bool,
    case_depth: usize,
}

impl Frame {
    /// Bind the references to this level's tables; what is left belongs
    /// to a level outside.
    fn bind(&mut self) {
        let refs = std::mem::take(&mut self.refs);
        for (q, n) in refs {
            let known = match &q {
                Some(q) => self.sources.iter().any(|(a, _)| a == q),
                None => self.sources.iter().any(|(_, cols)| cols.contains(&n)),
            };
            if !known {
                self.left_over.push((q, n));
            }
        }
        self.sources.clear();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Verb {
    Insert,
    Update,
    Delete,
    Merge,
    Upsert,
}

/// The INSERT, UPDATE, DELETE, MERGE in progress at the outermost level.
struct Dml {
    verb: Verb,
    target: Object,
    alias: String,
    /// inside SET; true while the next name is a column being assigned
    set: Option<bool>,
    columns: BTreeSet<String>,
    returning: bool,
    returning_refs: Vec<(Option<String>, String)>,
    /// RETURNING * / RETURNING T.*
    returning_all: bool,
    after_into: bool,
    updates: bool,
    inserts: bool,
    deletes: bool,
}

struct Scan<'a> {
    db: &'a Database,
    toks: &'a [Tok],
    frames: Vec<Frame>,
    dml: Option<Dml>,
    uses: Uses,
    /// subroutines declared in the body: they hide the catalog's
    locals: HashSet<String>,
    /// the package a body belongs to: an unqualified call may mean a
    /// sibling
    package: Option<(String, String)>,
    in_when: bool,
}

/// Words that follow a table in FROM and are no alias of it.
const AFTER_TABLE: &[&str] = &[
    "ON", "JOIN", "LEFT", "RIGHT", "FULL", "INNER", "CROSS", "NATURAL", "OUTER", "WHERE", "GROUP", "ORDER", "HAVING",
    "UNION", "PLAN", "ROWS", "OFFSET", "FETCH", "FOR", "WITH", "WINDOW", "USING", "INTO", "DO", "RETURNING", "SET",
    "WHEN", "OPTIMIZE", "SKIP", "VALUES", "SELECT", "DEFAULT", "OVERRIDING", "MATCHING", "LATERAL", "THEN", "BEGIN",
];

impl<'a> Scan<'a> {
    fn run(db: &'a Database, toks: &'a [Tok], package: Option<(String, String)>) -> Uses {
        let mut locals = HashSet::new();
        for w in toks.windows(3) {
            if w[0].is("DECLARE") && (w[1].is("PROCEDURE") || w[1].is("FUNCTION")) {
                locals.extend(w[2].name().map(str::to_string));
            }
        }
        let mut s = Scan {
            db,
            toks,
            frames: vec![Frame::default()],
            dml: None,
            uses: Uses::default(),
            locals,
            package,
            in_when: false,
        };
        let mut i = 0;
        while i < toks.len() {
            i = s.step(i);
        }
        s.end_statement();
        s.uses
    }

    fn word(&self, i: usize) -> &str {
        match self.toks.get(i) {
            Some(Tok::Word(w)) => w,
            _ => "",
        }
    }

    fn punct(&self, i: usize, c: char) -> bool {
        self.toks.get(i) == Some(&Tok::Punct(c))
    }

    /// A dotted name starting at `i`: its parts and the index after it.
    fn dotted(&self, mut i: usize) -> (Vec<String>, usize) {
        let mut parts = Vec::new();
        while let Some(n) = self.toks.get(i).and_then(Tok::name) {
            parts.push(n.to_string());
            i += 1;
            if self.punct(i, '.') && self.toks.get(i + 1).is_some_and(|t| t.name().is_some()) {
                i += 1;
            } else {
                break;
            }
        }
        (parts, i)
    }

    fn top(&mut self) -> &mut Frame {
        self.frames.last_mut().expect("a frame")
    }

    fn pop(&mut self) {
        if self.frames.len() < 2 {
            return;
        }
        let mut f = self.frames.pop().expect("a frame");
        // a bracketed join's tables are its surrounding level's
        if !f.has_select && f.clause == Clause::From {
            let sources = std::mem::take(&mut f.sources);
            self.top().sources.extend(sources);
        }
        f.bind();
        if self.frames.len() == 1 && self.dml.as_ref().is_some_and(|d| d.returning) {
            if let Some(d) = &mut self.dml {
                d.returning_refs.extend(f.left_over);
            }
        } else {
            self.top().refs.extend(f.left_over);
        }
    }

    fn end_statement(&mut self) {
        while self.frames.len() > 1 {
            self.pop();
        }
        self.top().bind();
        let left = std::mem::take(&mut self.top().left_over);
        if let Some(d) = self.dml.take() {
            let columns = self.db.columns(&d.target.name).iter().map(|c| c.name.clone()).collect::<Vec<_>>();
            let reads = |(q, n): &(Option<String>, String)| match q {
                Some(q) => *q == d.alias || *q == d.target.name || q == "OLD" || q == "NEW",
                None => columns.contains(n) || n == "RDB$DB_KEY" || n == "RDB$RECORD_VERSION",
            };
            let selects = match d.verb {
                Verb::Merge | Verb::Upsert => true,
                // an INSERT's source cannot name the row being made
                Verb::Insert => false,
                _ => left.iter().any(&reads),
            } || d.returning_all
                || d.returning_refs.iter().any(&reads);
            if selects {
                self.relation(&d.target, SELECT, &BTreeSet::new(), None, &mut Vec::new());
            }
            for (on, mask) in [(d.inserts, INSERT), (d.updates, UPDATE), (d.deletes, DELETE)] {
                if on {
                    self.relation(&d.target, mask, &d.columns, None, &mut Vec::new());
                }
            }
        }
        *self.top() = Frame::default();
    }

    /// One token (or the few that belong together); the next index.
    fn step(&mut self, i: usize) -> usize {
        match &self.toks[i] {
            Tok::Literal => i + 1,
            Tok::Punct(p) => {
                match p {
                    '(' => {
                        let before = i.checked_sub(1).map(|j| &self.toks[j]);
                        let after_target = self.frames.len() == 1
                            && before.is_some_and(|t| t.name().is_some())
                            && self.dml.as_ref().is_some_and(|d| d.columns.is_empty() && d.set.is_none() && !d.returning)
                            && !self.frames[0].has_select
                            && self.dml.as_ref().is_some_and(|d| matches!(d.verb, Verb::Insert | Verb::Upsert) || d.inserts)
                            && !before.is_some_and(|t| t.is("VALUES"));
                        let f = self.top();
                        let table = f.expect && f.clause == Clause::From;
                        f.expect = false;
                        let mut inner = Frame { column_list: after_target, ..Frame::default() };
                        if table {
                            inner.clause = Clause::From;
                            inner.expect = true;
                        }
                        self.frames.push(inner);
                    }
                    ')' => self.pop(),
                    ',' => {
                        let f = self.top();
                        if f.clause == Clause::From {
                            f.expect = true;
                        }
                        if self.frames.len() == 1 {
                            if let Some(s) = self.dml.as_mut().and_then(|d| d.set.as_mut()) {
                                *s = true;
                            }
                        }
                    }
                    ';' => self.end_statement(),
                    ':' => {
                        // a variable, a parameter
                        let (_, next) = self.dotted(i + 1);
                        return next.max(i + 1);
                    }
                    '*' if self.frames.len() == 1
                        && self.toks.get(i.wrapping_sub(1)).is_some_and(|t| {
                            t.is("RETURNING") || *t == Tok::Punct(',') || *t == Tok::Punct('.')
                        }) =>
                    {
                        if let Some(d) = self.dml.as_mut().filter(|d| d.returning) {
                            d.returning_all = true;
                        }
                    }
                    _ => {}
                }
                i + 1
            }
            Tok::Quoted(_) => self.name(i),
            Tok::Word(w) => {
                let w = w.clone();
                self.keyword(i, &w).unwrap_or_else(|| self.name(i))
            }
        }
    }

    /// The words that shape a statement; None for any other word, which is
    /// then a name.
    fn keyword(&mut self, i: usize, w: &str) -> Option<usize> {
        // `T.SET`, `X.FROM`: a name
        if i > 0 && self.punct(i - 1, '.') {
            return None;
        }
        let merging = self.dml.as_ref().is_some_and(|d| d.verb == Verb::Merge);
        let at_base = self.frames.len() == 1;
        match w {
            "WITH" => {
                // WITH [RECURSIVE] name [(columns)] AS ( .. ), ..
                let recursive = self.word(i + 1) == "RECURSIVE";
                let mut j = i + 1 + recursive as usize;
                let mut found = Vec::new();
                loop {
                    let Some(n) = self.toks.get(j).and_then(Tok::name).map(str::to_string) else { break };
                    let mut k = j + 1;
                    if self.punct(k, '(') {
                        k = self.closing(k) + 1;
                    }
                    if !(self.toks.get(k).is_some_and(|t| t.is("AS")) && self.punct(k + 1, '(')) {
                        break;
                    }
                    let end = self.closing(k + 1);
                    found.push((n, k + 1, end, recursive));
                    if !self.punct(end + 1, ',') {
                        break;
                    }
                    j = end + 2;
                }
                let f = self.top();
                f.clause = Clause::Other;
                f.expect = false;
                f.ctes.extend(found);
                Some(i + 1)
            }
            "SELECT" => {
                let f = self.top();
                f.has_select = true;
                f.clause = Clause::Other;
                f.expect = false;
                Some(i + 1)
            }
            "UNION" => {
                let f = self.top();
                f.bind();
                f.clause = Clause::Other;
                Some(i + 1)
            }
            "FROM" => {
                let of_select = self.frames.last().is_some_and(|f| f.has_select);
                // IS [NOT] DISTINCT FROM; NTH_VALUE(..) FROM FIRST | LAST OVER
                let comparison = i > 0 && self.toks[i - 1].is("DISTINCT");
                let nth = matches!(self.word(i + 1), "FIRST" | "LAST") && self.word(i + 2) == "OVER";
                if of_select && !comparison && !nth {
                    let f = self.top();
                    f.clause = Clause::From;
                    f.expect = true;
                }
                Some(i + 1)
            }
            "JOIN" => {
                let f = self.top();
                if f.clause == Clause::From {
                    f.expect = true;
                }
                Some(i + 1)
            }
            "LATERAL" | "ON" | "AS" | "AND" | "OR" | "NOT" | "NULL" | "IS" | "IN" | "BY" => Some(i + 1),
            "WHERE" | "GROUP" | "HAVING" | "ORDER" | "PLAN" | "ROWS" | "OFFSET" | "FETCH" | "WINDOW" | "FOR"
            | "RETURNING" | "INTO" | "VALUES" => {
                let f = self.top();
                f.clause = Clause::Other;
                f.expect = false;
                if at_base {
                    if let Some(d) = &mut self.dml {
                        d.set = None;
                        if w == "RETURNING" {
                            d.returning = true;
                        }
                        if w == "INTO" && d.returning {
                            d.after_into = true;
                        }
                    }
                }
                Some(i + 1)
            }
            "CASE" => {
                self.top().case_depth += 1;
                Some(i + 1)
            }
            "END" => {
                let f = self.top();
                if f.case_depth > 0 {
                    f.case_depth -= 1;
                } else if at_base {
                    self.end_statement();
                }
                Some(i + 1)
            }
            "WHEN" if at_base && self.frames[0].case_depth == 0 => {
                if merging {
                    if let Some(d) = &mut self.dml {
                        d.set = None;
                    }
                    self.frames[0].clause = Clause::Other;
                } else {
                    self.in_when = true;
                }
                Some(i + 1)
            }
            "DO" | "BEGIN" | "THEN" | "ELSE" if at_base && self.frames[0].case_depth == 0 && !merging => {
                if w == "DO" {
                    self.in_when = false;
                }
                self.end_statement();
                Some(i + 1)
            }
            "USING" if at_base && merging && !self.frames[0].has_select && self.frames[0].sources.is_empty() => {
                let f = self.top();
                f.clause = Clause::From;
                f.expect = true;
                Some(i + 1)
            }
            "MERGE" if self.word(i + 1) == "INTO" => Some(self.target(i + 2, Verb::Merge)),
            "INSERT" => {
                if merging {
                    if let Some(d) = &mut self.dml {
                        d.inserts = true;
                        d.set = None;
                        // (the column list that may follow is told from a
                        // call by this)
                    }
                    if self.punct(i + 1, '(') {
                        return Some(self.closing(i + 1) + 1);
                    }
                    return Some(i + 1);
                }
                (self.word(i + 1) == "INTO").then(|| self.target(i + 2, Verb::Insert))
            }
            "UPDATE" => {
                if i > 0 && self.toks[i - 1].is("FOR") {
                    return Some(i + 1);
                }
                if merging && self.word(i + 1) == "SET" {
                    if let Some(d) = &mut self.dml {
                        d.updates = true;
                    }
                    return Some(i + 1);
                }
                if self.word(i + 1) == "OR" && self.word(i + 2) == "INSERT" && self.word(i + 3) == "INTO" {
                    return Some(self.target(i + 4, Verb::Upsert));
                }
                Some(self.target(i + 1, Verb::Update))
            }
            "DELETE" => {
                if merging {
                    if let Some(d) = &mut self.dml {
                        d.deletes = true;
                    }
                    return Some(i + 1);
                }
                (self.word(i + 1) == "FROM").then(|| self.target(i + 2, Verb::Delete))
            }
            "SET" if at_base && self.dml.as_ref().is_some_and(|d| d.updates) => {
                if let Some(d) = &mut self.dml {
                    d.set = Some(true);
                }
                Some(i + 1)
            }
            "EXECUTE" if self.word(i + 1) == "PROCEDURE" => {
                let (parts, next) = self.dotted(i + 2);
                self.procedure(&parts);
                Some(next)
            }
            "CALL" if self.toks.get(i + 1).is_some_and(|t| t.name().is_some()) => {
                let (parts, next) = self.dotted(i + 1);
                self.procedure(&parts);
                Some(next)
            }
            "NEXT" if self.word(i + 1) == "VALUE" && self.word(i + 2) == "FOR" => {
                let (parts, next) = self.dotted(i + 3);
                self.plain(Kind::Generator, &parts, USAGE);
                Some(next)
            }
            "GEN_ID" if self.punct(i + 1, '(') => {
                let (parts, next) = self.dotted(i + 2);
                self.plain(Kind::Generator, &parts, USAGE);
                self.frames.push(Frame::default());
                Some(next)
            }
            "EXCEPTION" if !self.in_when => {
                let (parts, next) = self.dotted(i + 1);
                if !parts.is_empty() {
                    self.plain(Kind::Exception, &parts, USAGE);
                }
                Some(next.max(i + 1))
            }
            _ => None,
        }
    }

    /// The index of the bracket that closes the one at `i` (or the last
    /// token).
    fn closing(&self, i: usize) -> usize {
        let mut depth = 0;
        for (j, t) in self.toks.iter().enumerate().skip(i) {
            match t {
                Tok::Punct('(') => depth += 1,
                Tok::Punct(')') => {
                    depth -= 1;
                    if depth == 0 {
                        return j;
                    }
                }
                _ => {}
            }
        }
        self.toks.len()
    }

    /// The relation a DML statement writes.
    fn target(&mut self, i: usize, verb: Verb) -> usize {
        let (parts, mut next) = self.dotted(i);
        if self.toks.get(next).is_some_and(|t| t.is("AS")) {
            next += 1;
        }
        let mut alias = parts.last().cloned().unwrap_or_default();
        if let Some(n) = self.toks.get(next).and_then(Tok::name) {
            let keyword = matches!(&self.toks[next], Tok::Word(w) if AFTER_TABLE.contains(&w.as_str()));
            if !keyword {
                alias = n.to_string();
                next += 1;
            }
        }
        if let Some(target) = self.find(Kind::Relation, &parts) {
            self.uses.relations.push(target.clone());
            self.dml = Some(Dml {
                verb,
                target,
                alias,
                set: None,
                columns: BTreeSet::new(),
                returning: false,
                returning_refs: Vec::new(),
                returning_all: false,
                after_into: false,
                updates: matches!(verb, Verb::Update | Verb::Upsert),
                inserts: matches!(verb, Verb::Insert | Verb::Upsert),
                deletes: verb == Verb::Delete,
            });
            if verb == Verb::Upsert && self.punct(next, '(') {
                let end = self.closing(next);
                let columns: Vec<String> =
                    self.toks[next..end.min(self.toks.len())].iter().filter_map(|t| t.name().map(str::to_string)).collect();
                if let Some(d) = &mut self.dml {
                    d.columns.extend(columns);
                }
                next = end + 1;
            }
        }
        next.max(i)
    }

    fn find(&self, kind: Kind, parts: &[String]) -> Option<Object> {
        match parts {
            [n] => object(self.db, kind, None, None, n),
            [s, n] => object(self.db, kind, Some(s), None, n),
            _ => None,
        }
    }

    /// A name that is no keyword.
    fn name(&mut self, i: usize) -> usize {
        let (parts, next) = self.dotted(i);
        if parts.is_empty() {
            return i + 1;
        }
        let f = self.frames.last().expect("a frame");
        if f.expect && f.clause == Clause::From {
            return self.source(i, &parts, next);
        }
        if f.column_list {
            return next;
        }
        if self.punct(next, '(') {
            self.function(&parts);
            return next;
        }
        if self.frames.len() == 1 {
            if let Some(d) = &mut self.dml {
                if d.set == Some(true) {
                    d.set = Some(false);
                    d.columns.insert(parts.last().cloned().unwrap_or_default());
                    return next;
                }
            }
        }
        let qualifier = parts.len().checked_sub(2).map(|k| parts[k].clone());
        let star = self.punct(next, '.') && self.punct(next + 1, '*');
        let item = if star {
            (parts.last().cloned(), "*".to_string())
        } else {
            (qualifier, parts.last().cloned().unwrap_or_default())
        };
        match &mut self.dml {
            Some(d) if d.returning && self.frames.len() == 1 => {
                if !d.after_into {
                    d.returning_refs.push(item);
                }
            }
            Some(_) => self.top().refs.push(item),
            None => {}
        }
        next
    }

    /// Is `name` a WITH query here? And does it hide nothing that could be
    /// read instead: outside its own body, after it.
    fn cte(&self, name: &str, at: usize) -> (bool, bool) {
        for f in self.frames.iter().rev() {
            if let Some((_, start, end, recursive)) = f.ctes.iter().find(|(n, ..)| n == name) {
                if at > *end || (*recursive && at > *start) {
                    return (true, true);
                }
                if at < *start {
                    return (true, false);
                }
            }
        }
        (false, false)
    }

    /// A table, a view or a selectable procedure in FROM.
    fn source(&mut self, i: usize, parts: &[String], mut next: usize) -> usize {
        self.top().expect = false;
        let (is_cte, certain) = if parts.len() == 1 { self.cte(&parts[0], i) } else { (false, false) };
        let mut columns = Vec::new();
        if !certain {
            let local = parts.len() == 1 && self.locals.contains(&parts[0]);
            let called = self.punct(next, '(');
            if local {
                // a subroutine of this body
            } else if let Some(r) = self.find(Kind::Relation, parts).filter(|_| !called) {
                self.uses.relations.push(r.clone());
                columns = self.db.columns(&r.name).iter().map(|c| c.name.clone()).collect();
                self.relation(&r, SELECT, &BTreeSet::new(), None, &mut Vec::new());
                // SELECT .. WITH LOCK modifies the row it locks: the engine
                // checks UPDATE on the relation too (StmtNodes.cpp's
                // pass1Update, SCL_update - core_3736)
                if self.locked_from(next) {
                    self.relation(&r, UPDATE, &BTreeSet::new(), None, &mut Vec::new());
                }
            } else if !is_cte {
                self.procedure(parts);
            }
        }
        if self.punct(next, '(') {
            // the call's arguments: an ordinary bracket
            let end = self.closing(next);
            self.frames.push(Frame::default());
            let mut j = next + 1;
            while j < end.min(self.toks.len()) {
                j = self.step(j);
            }
            self.pop();
            next = end + 1;
        }
        if self.toks.get(next).is_some_and(|t| t.is("AS")) && !self.toks.get(next + 1).is_some_and(|t| t.is("CURSOR")) {
            next += 1;
        }
        let mut alias = parts.last().cloned().unwrap_or_default();
        if let Some(n) = self.toks.get(next).and_then(Tok::name) {
            let keyword = matches!(&self.toks[next], Tok::Word(w) if AFTER_TABLE.contains(&w.as_str()) || w == "AS");
            if !keyword {
                alias = n.to_string();
                next += 1;
            }
        }
        self.top().sources.push((alias, columns));
        next.max(i + 1)
    }

    /// A `WITH LOCK` closing the statement this source is read by: at the
    /// source's own bracket depth, before the statement's `;`.
    fn locked_from(&self, mut i: usize) -> bool {
        let mut depth = 0usize;
        while i < self.toks.len() {
            if self.punct(i, '(') {
                depth += 1;
            } else if self.punct(i, ')') {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            } else if self.punct(i, ';') {
                return false;
            } else if depth == 0 && self.toks[i].is("WITH") && self.toks.get(i + 1).is_some_and(|t| t.is("LOCK")) {
                return true;
            }
            i += 1;
        }
        false
    }

    fn plain(&mut self, kind: Kind, parts: &[String], mask: u32) {
        if let Some(o) = self.find(kind, parts).filter(|o| !o.system) {
            self.uses.access.insert(Access {
                kind,
                class: o.class.clone().unwrap_or_default(),
                owner: None,
                mask,
                name: o.qualified(kind),
                column: None,
            });
        }
    }

    fn procedure(&mut self, parts: &[String]) {
        self.routine(Kind::Procedure, parts);
    }

    fn function(&mut self, parts: &[String]) {
        self.routine(Kind::Function, parts);
    }

    fn routine(&mut self, kind: Kind, parts: &[String]) {
        if let [n] = parts {
            if self.locals.contains(n) {
                return;
            }
        }
        let runs = |o: &Object, package: Option<String>| match kind {
            Kind::Procedure => Runs::Procedure(o.id, o.schema.clone(), package, o.name.clone()),
            _ => Runs::Function(o.id, o.schema.clone(), package, o.name.clone()),
        };
        // a sibling in the same package needs no right of its own
        if let ([n], Some((schema, package))) = (parts, self.package.clone()) {
            if let Some(o) = object(self.db, kind, Some(&schema), Some(&package), n) {
                self.uses.runs.insert((runs(&o, Some(package)), None));
                return;
            }
        }
        let (schema, package, name) = match parts {
            [n] => (None, None, n),
            [s, n] if object(self.db, Kind::Schema, None, None, s).is_some() => (Some(s.as_str()), None, n),
            [p, n] => (None, Some(p.as_str()), n),
            [s, p, n] => (Some(s.as_str()), Some(p.as_str()), n),
            _ => return,
        };
        let Some(o) = object(self.db, kind, schema, package, name) else { return };
        // the guard of a packaged routine is its package
        let (guard_kind, guard) = match package {
            Some(p) => match object(self.db, Kind::Package, Some(&o.schema), None, p) {
                Some(g) => (Kind::Package, g),
                None => return,
            },
            None => (kind, o.clone()),
        };
        if guard.system {
            return;
        }
        self.uses.access.insert(Access {
            kind: guard_kind,
            class: guard.class.clone().unwrap_or_default(),
            owner: None,
            mask: EXECUTE,
            name: guard.qualified(guard_kind),
            column: None,
        });
        self.uses.runs.insert((runs(&o, package.map(str::to_string)), None));
    }

    /// `mask` on a relation, and on what lies beneath it when it is a
    /// view - that, for the view's owner.
    fn relation(&mut self, r: &Object, mask: u32, columns: &BTreeSet<String>, owner: Option<&str>, path: &mut Vec<String>) {
        let mut add = |class: Option<&String>, kind, column| {
            self.uses.access.insert(Access {
                kind,
                class: class.cloned().unwrap_or_default(),
                owner: owner.map(str::to_string),
                mask,
                name: r.qualified(Kind::Relation),
                column,
            });
        };
        add(r.class.as_ref(), Kind::Relation, None);
        if mask == UPDATE && !r.system {
            for (column, class) in column_classes(self.db, r).iter().filter(|(c, _)| columns.contains(c)) {
                add(class.as_ref().or(r.default_class.as_ref()), Kind::Column, Some(column.clone()));
            }
        }
        let event = match mask {
            INSERT => 1,
            UPDATE => 2,
            DELETE => 3,
            _ => 0,
        };
        let fires = event != 0 && triggers_of(self.db, r).iter().any(|t| t.events.contains(&event));
        if fires {
            let t = Runs::Triggers(event, r.id, r.schema.clone(), r.name.clone());
            self.uses.runs.insert((t, owner.map(str::to_string)));
        }
        if !r.view || path.contains(&r.name) || path.len() > 64 {
            return;
        }
        path.push(r.name.clone());
        let body = view_uses(self.db, &r.name);
        if mask == SELECT {
            for a in &body.access {
                let mut a = a.clone();
                a.owner.get_or_insert_with(|| r.owner.clone());
                self.uses.access.insert(a);
            }
            for (t, o) in &body.runs {
                self.uses.runs.insert((t.clone(), Some(o.clone().unwrap_or_else(|| r.owner.clone()))));
            }
        } else if !fires {
            // written through: the same on the one table it shows
            if let Some(base) = body.relations.first().cloned() {
                self.relation(&base, mask, columns, Some(&r.owner), path);
            }
        }
        path.pop();
    }
}

/// What a view's own query does (its nested views included).
fn view_uses(db: &Database, name: &str) -> std::rc::Rc<Uses> {
    db_memo(db, "privs-view", name, || {
        let source = VIEW_DEPTH.with(|d| {
            if d.get() > 64 {
                return None;
            }
            view_of(db, name).map(|v| v.source)
        });
        let Some(source) = source else { return std::rc::Rc::new(Uses::default()) };
        VIEW_DEPTH.with(|d| d.set(d.get() + 1));
        let uses = Scan::run(db, &tokens(&source), None);
        VIEW_DEPTH.with(|d| d.set(d.get() - 1));
        std::rc::Rc::new(uses)
    })
}

thread_local! {
    /// How deep view sources are nested: a cycle in the catalog stops here.
    static VIEW_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// A relation's columns with the class of each that has one.
fn column_classes(db: &Database, r: &Object) -> std::rc::Rc<Vec<(String, Option<String>)>> {
    db_memo(db, "privs-columns", &format!("{}\u{1f}{}", r.schema, r.name), || {
        let mut out = Vec::new();
        each_row(
            db,
            "RDB$RELATION_FIELDS",
            &["RDB$RELATION_NAME", "RDB$SCHEMA_NAME", "RDB$FIELD_NAME", "RDB$SECURITY_CLASS", "RDB$PACKAGE_NAME"],
            |v| {
                if text(v[0]).as_deref() == Some(&r.name)
                    && text(v[1]).is_none_or(|s| s == r.schema)
                    && text(v[4]).is_none()
                {
                    out.push((text(v[2]).unwrap_or_default(), text(v[3])));
                }
            },
        );
        std::rc::Rc::new(out)
    })
}

#[derive(Clone, Debug)]
struct Trigger {
    name: String,
    events: Vec<u8>,
    source: String,
    definer: Option<bool>,
}

/// A relation's active triggers and its CHECK constraints (system flag 3),
/// which ask for whoever writes; the referential ones are the engine's own.
fn triggers_of(db: &Database, r: &Object) -> std::rc::Rc<Vec<Trigger>> {
    db_memo(db, "privs-triggers", &format!("{}\u{1f}{}", r.schema, r.name), || {
        let mut out = Vec::new();
        each_row(
            db,
            "RDB$TRIGGERS",
            &[
                "RDB$RELATION_NAME",
                "RDB$SCHEMA_NAME",
                "RDB$TRIGGER_NAME",
                "RDB$TRIGGER_TYPE",
                "RDB$TRIGGER_INACTIVE",
                "RDB$SYSTEM_FLAG",
                "RDB$TRIGGER_SOURCE",
                "RDB$SQL_SECURITY",
            ],
            |v| {
                if text(v[0]).as_deref() != Some(&r.name)
                    || text(v[1]).is_some_and(|s| s != r.schema)
                    || number(v[4]).unwrap_or(0) != 0
                    || !matches!(number(v[5]).unwrap_or(0), 0 | 3)
                {
                    return;
                }
                let Some((_, events)) = number(v[3]).and_then(dml_trigger_events) else { return };
                let source = match v[6] {
                    Some(Value::Blob(r, n)) => fire_crab_blb::read_blob_content(&db.bytes(), db.page_size, *r, *n)
                        .map(|b| String::from_utf8_lossy(&b).into_owned())
                        .unwrap_or_default(),
                    _ => String::new(),
                };
                let definer = match v[7] {
                    Some(Value::Bool(b)) => Some(*b),
                    _ => None,
                };
                out.push(Trigger { name: text(v[2]).unwrap_or_default(), events, source, definer });
            },
        );
        std::rc::Rc::new(out)
    })
}

/// What a routine's or a trigger's body does.
fn body_uses(db: &Database, key: &str, package: Option<(String, String)>, source: impl FnOnce() -> Option<String>) -> std::rc::Rc<Uses> {
    db_memo(db, "privs-body", key, || {
        std::rc::Rc::new(source().map(|s| Scan::run(db, &tokens(&s), package)).unwrap_or_default())
    })
}

// ---------------------------------------------------------------------
// THE VERDICT
// ---------------------------------------------------------------------

/// The bodies a request runs, each with what it does, whom it runs for
/// and the caller its grants name.
struct Body {
    uses: std::rc::Rc<Uses>,
    user: Option<String>,
    caller: Caller,
    /// a trigger's own table is not asked about
    own_table: Option<String>,
}

fn bodies(db: &Database, uses: &Uses, user: Option<&str>, out: &mut BTreeMap<(Runs, String, Option<String>), Body>) {
    for (what, owner) in &uses.runs {
        let user = owner.as_deref().or(user);
        let found: Vec<Body> = match what {
            Runs::Procedure(_, schema, package, name) | Runs::Function(_, schema, package, name) => {
                let procedure = matches!(what, Runs::Procedure(..));
                let kind = if procedure { Kind::Procedure } else { Kind::Function };
                let Some(o) = object(db, kind, Some(schema), package.as_deref(), name) else { continue };
                let guard = package.as_ref().and_then(|p| object(db, Kind::Package, Some(schema), None, p));
                let dotted = match package {
                    Some(p) => format!("{schema}.{p}.{name}"),
                    None => name.clone(),
                };
                let body = body_uses(
                    db,
                    &format!("{procedure}\u{1f}{dotted}"),
                    package.clone().map(|p| (schema.clone(), p)),
                    || if procedure { load_procedure(db, &dotted) } else { load_function(db, &dotted) }.map(|m| m.source),
                );
                let definer = guard.as_ref().map_or(o.definer, |g| g.definer);
                let owner = guard.as_ref().map_or(&o.owner, |g| &g.owner);
                let acl_id = match (&package, procedure) {
                    (Some(_), _) => ID_PACKAGE,
                    (None, true) => ID_PROCEDURE,
                    (None, false) => ID_FUNCTION,
                };
                vec![Body {
                    uses: body,
                    user: if definer { Some(owner.clone()) } else { user.map(str::to_string) },
                    caller: Caller { acl_id, schema: schema.clone(), name: package.clone().unwrap_or_else(|| name.clone()) },
                    own_table: None,
                }]
            }
            Runs::Triggers(event, _, schema, name) => {
                let Some(r) = object(db, Kind::Relation, Some(schema), None, name) else { continue };
                triggers_of(db, &r)
                    .iter()
                    .filter(|t| t.events.contains(event))
                    .map(|t| Body {
                        uses: body_uses(db, &format!("trigger\u{1f}{schema}\u{1f}{}", t.name), None, || Some(t.source.clone())),
                        user: if t.definer.unwrap_or(r.definer) { Some(r.owner.clone()) } else { user.map(str::to_string) },
                        caller: Caller { acl_id: ID_TRIGGER, schema: schema.clone(), name: t.name.clone() },
                        own_table: (!r.system).then(|| r.qualified(Kind::Relation)),
                    })
                    .collect()
            }
        };
        for b in found {
            let key = (what.clone(), b.caller.name.clone(), b.user.clone());
            if out.contains_key(&key) {
                continue;
            }
            let (uses, user) = (b.uses.clone(), b.user.clone());
            out.insert(key, b);
            bodies(db, &uses, user.as_deref(), out);
        }
    }
}

/// `SCL_check_access` on one item.
fn check(db: &Database, a: &Access, session: &Who, user: Option<&str>, caller: Option<&Caller>) -> Result<(), EvalErr> {
    let effective = match a.owner.as_deref().or(user) {
        Some(n) => std::borrow::Cow::Owned(who(db, n, None)),
        None => std::borrow::Cow::Borrowed(session),
    };
    let w: &Who = &effective;
    if a.mask & w.any_object() != 0 {
        return Ok(());
    }
    let class = (!a.class.is_empty()).then_some(a.class.as_str());
    let given = match class {
        // a system table with no class of its own: PUBLIC reads it
        None if a.name.starts_with("\"SYSTEM\".") => SELECT,
        _ => class_mask(db, class, w, caller),
    };
    if a.mask & given != 0 {
        return Ok(());
    }
    // a routine may always call itself
    if let Some(c) = caller {
        let own = matches!((a.kind, c.acl_id), (Kind::Procedure, ID_PROCEDURE) | (Kind::Function, ID_FUNCTION));
        if own && a.name == format!("{}.{}", quoted(&c.schema), quoted(&c.name)) {
            return Ok(());
        }
    }
    let name = match &a.column {
        Some(c) => format!("{}.{}", a.name, quoted(c)),
        None => a.name.clone(),
    };
    Err(EvalErr::Status(no_privilege(a.mask, a.kind.label(), name, Some(&w.name))))
}

/// `Statement::verifyAccess`: the bodies it runs first, then its own list.
fn verify(db: &Database, uses: &Uses, session: &Who, user: Option<&str>, caller: Option<&Caller>) -> Result<(), EvalErr> {
    let mut run = BTreeMap::new();
    bodies(db, uses, user, &mut run);
    for b in run.values() {
        for a in &b.uses.access {
            if b.own_table.as_ref() == Some(&a.name) && matches!(a.kind, Kind::Relation | Kind::Column) {
                continue;
            }
            check(db, a, session, b.user.as_deref(), Some(&b.caller))?;
        }
    }
    uses.access.iter().try_for_each(|a| check(db, a, session, user, caller))
}

// EXECUTE STATEMENT runs with the caller's grants
#[derive(Clone)]
pub(super) struct Running {
    caller: Caller,
    user: Option<String>,
}

thread_local! {
    /// The routine whose body is running ([enter]).
    static RUNNING: std::cell::RefCell<Vec<Running>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// The text running now is WITH CALLER PRIVILEGES.
    static CALLING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run a text built by a body: what is granted to the routine counts for
/// it only WITH CALLER PRIVILEGES.
pub(super) fn calling<T>(caller: bool, run: impl FnOnce() -> T) -> T {
    let outer = CALLING.with(|c| c.replace(caller));
    let r = run();
    CALLING.with(|c| c.set(outer));
    r
}

/// Leaves the routine again when dropped.
pub(super) struct Entered(bool);

impl Drop for Entered {
    fn drop(&mut self) {
        if self.0 {
            RUNNING.with(|r| r.borrow_mut().pop());
        }
    }
}

/// Note that a stored routine's body runs from here on: what it builds and
/// runs as text is checked for its owner when it is SQL SECURITY DEFINER,
/// and with its grants where the text asks for them ([calling]).
pub(super) fn enter(db: &Database, procedure: bool, dotted: &str) -> Entered {
    if checked_user(db).is_none() {
        return Entered(false);
    }
    let parts: Vec<&str> = dotted.split('.').collect();
    let (schema, package, name) = match parts.as_slice() {
        [n] => (None, None, *n),
        [p, n] => (None, Some(*p), *n),
        [s, p, n] => (Some(*s), Some(*p), *n),
        _ => return Entered(false),
    };
    let kind = if procedure { Kind::Procedure } else { Kind::Function };
    let Some(o) = object(db, kind, schema, package, name) else { return Entered(false) };
    let guard = package.and_then(|p| object(db, Kind::Package, Some(&o.schema), None, p));
    let (acl_id, of) = match (&guard, procedure) {
        (Some(g), _) => (ID_PACKAGE, g),
        (None, true) => (ID_PROCEDURE, &o),
        (None, false) => (ID_FUNCTION, &o),
    };
    let outer = RUNNING.with(|r| r.borrow().last().and_then(|r| r.user.clone()));
    let running = Running {
        caller: Caller { acl_id, schema: of.schema.clone(), name: of.name.clone() },
        user: if of.definer { Some(of.owner.clone()) } else { outer },
    };
    RUNNING.with(|r| r.borrow_mut().push(running));
    Entered(true)
}

/// This thread serves `user`: who its statements run as, who owns what its
/// DDL makes, and whether its REVOKE reaches the grants of others.
pub(super) fn act_as(user: &str, database: &Option<Database>) {
    if CURRENT_USER_NAME.with(|u| *u.borrow() != user) {
        CURRENT_USER_NAME.with(|u| *u.borrow_mut() = user.to_string());
    }
    fire_crab_ods::ddl::set_effective_user(&guard(user));
    fire_crab_ods::ddl::take_revoke_misses();
    let checked = database.as_ref().is_some_and(|db| !session_is_admin(db));
    CHECKED.with(|c| c.set(checked));
    fire_crab_ods::ddl::set_revoke_any(database.as_ref().is_none_or(|db| session_holds(db, GRANT_REVOKE_ON_ANY_OBJECT)));
}

/// May the session's user run this statement? Asked once it is planned:
/// a name nobody has is an error of its own, and comes first.
pub(super) fn statement_refusal(sql: &str, database: &Option<Database>) -> Option<EvalErr> {
    let db = database.as_ref()?;
    let session = checked_user(db)?;
    let running = RUNNING.with(|r| r.borrow().last().cloned());
    let calling = CALLING.with(|c| c.get());
    let key = format!("{}\u{1f}{:?}\u{1f}{:?}\u{1f}{}", session.name, session.roles, running.as_ref().map(|r| (calling.then_some(&r.caller), &r.user)), sql);
    db_memo(db, "privs-refusal", &key, || {
        let uses = Scan::run(db, &tokens(sql), None);
        let (caller, user) = match &running {
            Some(r) => (calling.then_some(&r.caller), r.user.as_deref()),
            None => (None, None),
        };
        verify(db, &uses, &session, user, caller).err()
    })
}

/// May it read or write one relation - an array slice, a BLR request?
pub(super) fn relation_refusal(db: &Database, relation: &str, write: bool) -> Option<EvalErr> {
    let session = checked_user(db)?;
    let r = object(db, Kind::Relation, None, None, relation)?;
    let mut s = Scan {
        db,
        toks: &[],
        frames: vec![Frame::default()],
        dml: None,
        uses: Uses::default(),
        locals: HashSet::new(),
        package: None,
        in_when: false,
    };
    for mask in if write { vec![INSERT, UPDATE, DELETE] } else { vec![SELECT] } {
        s.relation(&r, mask, &BTreeSet::new(), None, &mut Vec::new());
    }
    verify(db, &s.uses, &session, None, None).err()
}

// ---------------------------------------------------------------------
// BLOB IDS
// ---------------------------------------------------------------------

thread_local! {
    /// The session's user is one the checks apply to ([act_as]).
    static CHECKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The blob ids this session was sent: those it may open
    static SENT: std::cell::RefCell<HashSet<(u16, u64)>> = std::cell::RefCell::new(HashSet::new());
    /// Ids a statement's parameters named that it was never sent
    static UNSENT: std::cell::RefCell<Vec<u16>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(super) fn note_blob_sent(rel: u16, num: u64) {
    if rel != 0 && CHECKED.with(|c| c.get()) {
        SENT.with(|s| s.borrow_mut().insert((rel, num)));
    }
}

pub(super) fn note_blob_parameter(rel: u16, num: u64) {
    if rel != 0 && CHECKED.with(|c| c.get()) && !SENT.with(|s| s.borrow().contains(&(rel, num))) {
        UNSENT.with(|u| u.borrow_mut().push(rel));
    }
}

/// A blob id is a place in a relation, and anybody can make one up: one
/// this session was not sent needs SELECT on its relation
/// (`jrd_tra::checkBlob`).
pub(super) fn blob_refusal(db: &Database, rel: u16, num: u64) -> Option<EvalErr> {
    if rel == 0 || SENT.with(|s| s.borrow().contains(&(rel, num))) {
        return None;
    }
    relation_id_refusal(db, rel)
}

pub(super) fn blob_parameter_refusal(db: &Database) -> Option<EvalErr> {
    let ids = UNSENT.with(|u| std::mem::take(&mut *u.borrow_mut()));
    ids.into_iter().find_map(|rel| relation_id_refusal(db, rel))
}

fn relation_id_refusal(db: &Database, rel: u16) -> Option<EvalErr> {
    checked_user(db)?;
    let mut name = None;
    each_row(db, "RDB$RELATIONS", &["RDB$RELATION_ID", "RDB$RELATION_NAME"], |v| {
        if number(v[0]) == Some(rel as i64) {
            name = text(v[1]);
        }
    });
    match name {
        Some(n) => relation_refusal(db, &n, false),
        None => Some(EvalErr::Status(no_privilege(SELECT, "BLOB", String::new(), Some(&session_user())))),
    }
}

// ---------------------------------------------------------------------
// DDL
// ---------------------------------------------------------------------

type Refused = Vec<StatusItem>;

struct Ddl<'a> {
    db: &'a Database,
    user: Who,
    toks: Vec<Tok>,
    /// the user a `GRANTED BY` names: a REVOKE's rows are that user's
    revoker: Option<String>,
}

impl Ddl<'_> {
    fn w(&self, i: usize) -> &str {
        match self.toks.get(i) {
            Some(Tok::Word(w)) => w,
            _ => "",
        }
    }

    /// A possibly qualified name at `i`: schema, name, the index after.
    fn name(&self, i: usize) -> Option<(Option<String>, String, usize)> {
        let first = self.toks.get(i)?.name()?.to_string();
        if self.toks.get(i + 1) == Some(&Tok::Punct('.')) {
            let second = self.toks.get(i + 2)?.name()?.to_string();
            return Some((Some(first), second, i + 3));
        }
        Some((None, first, i + 1))
    }

    fn find(&self, kind: Kind, i: usize) -> Option<Object> {
        let (schema, name, _) = self.name(i)?;
        object(self.db, kind, schema.as_deref(), None, &name)
    }

    /// The class of a kind's `GRANT CREATE | ALTER ANY | DROP ANY`.
    fn any_mask(&self, kind: Kind, view: bool, schema: &str) -> u32 {
        let number = if view { 23 } else { kind as u32 };
        let class = format!("SQL$D{:02}{}", number, if kind.schema_bound() { schema } else { "" });
        // (a file without the classes gives nobody but its owner the right)
        acl_of(self.db, &class).map_or(0, |acl| walk_acl(&acl, &self.user, None))
    }

    /// `SCL_check_create_access`
    fn create(&self, kind: Kind, view: bool, schema: Option<&str>) -> Result<(), Refused> {
        if self.user.holds(MODIFY_ANY_OBJECT) || self.any_mask(kind, view, schema.unwrap_or("PUBLIC")) & CREATE != 0 {
            return Ok(());
        }
        // ("No permission for CREATE @1 operation")
        let what = if view { "VIEW" } else { kind.label() };
        Err(vec![StatusItem::Gds(335545264), StatusItem::Str(what.into())])
    }

    /// ALTER, DROP or another right on one object.
    fn on(&self, kind: Kind, o: &Object, mask: u32) -> Result<(), Refused> {
        let given = self.user.any_object()
            | match &o.class {
                Some(_) => class_mask(self.db, o.class.as_deref(), &self.user, None),
                None if o.owner == self.user.name => ALL,
                None if mask & (SELECT | REFERENCES) != 0 && !o.system => ALL,
                None => 0,
            }
            | if mask & (ALTER | DROP) != 0 { self.any_mask(kind, o.view, &o.schema) & (ALTER | DROP) } else { 0 };
        if given & mask != 0 {
            return Ok(());
        }
        if kind == Kind::Database {
            return Err(no_privilege(mask, kind.label(), String::new(), None));
        }
        let label = if o.view { "VIEW" } else { kind.label() };
        Err(no_privilege(mask, label, o.qualified(kind), Some(&self.user.name)))
    }

    fn database(&self, mask: u32) -> Result<(), Refused> {
        let o = object(self.db, Kind::Database, None, None, "").unwrap_or_default();
        self.on(Kind::Database, &o, mask)
    }

    /// The relation of an index or a trigger; None when there is none of
    /// the name, and Some(None) for a trigger of the database.
    fn relation_of(&self, catalog: &str, column: &str, i: usize) -> Option<Option<Object>> {
        let (_, name, _) = self.name(i)?;
        let mut found = None;
        each_row(self.db, catalog, &[column, "RDB$RELATION_NAME", "RDB$SCHEMA_NAME"], |v| {
            if text(v[0]).as_deref() == Some(&name) {
                found = Some((text(v[1]), text(v[2])));
            }
        });
        let (relation, schema) = found?;
        Some(relation.and_then(|r| object(self.db, Kind::Relation, schema.as_deref(), None, &r)))
    }

    /// Every table a CREATE or ALTER TABLE references.
    fn references(&self) -> Result<(), Refused> {
        for i in 0..self.toks.len() {
            if self.w(i) == "REFERENCES" {
                if let Some(o) = self.find(Kind::Relation, i + 1) {
                    self.on(Kind::Relation, &o, REFERENCES)?;
                }
            }
        }
        Ok(())
    }

    /// A view's query: SELECT on each table it names.
    fn view_query(&self, from: usize) -> Result<(), Refused> {
        let Some(at) = (from..self.toks.len()).find(|i| self.w(*i) == "AS") else { return Ok(()) };
        for r in Scan::run(self.db, &self.toks[at + 1..], None).relations {
            let given = self.user.any_object() | class_mask(self.db, r.class.as_deref(), &self.user, None);
            if given & SELECT == 0 && !(r.system && r.class.is_none()) {
                return Err(no_privilege(SELECT, "TABLE/VIEW", r.qualified(Kind::Relation), None));
            }
        }
        Ok(())
    }

    /// What the statement may not do; Ok for one that may run or names
    /// nothing that exists (its own error is the executor's).
    fn verdict(&self) -> Result<(), Refused> {
        let first = self.w(0).to_string();
        match first.as_str() {
            "COMMENT" => return self.comment(),
            "SET" if self.w(1) == "GENERATOR" => {
                return self.find(Kind::Generator, 2).map_or(Ok(()), |o| self.on(Kind::Generator, &o, ALTER))
            }
            "SET" if self.w(1) == "STATISTICS" => {
                return match self.relation_of("RDB$INDICES", "RDB$INDEX_NAME", 3) {
                    Some(Some(o)) => self.on(Kind::Relation, &o, ALTER),
                    _ => Ok(()),
                }
            }
            "DECLARE" if self.w(1) == "FILTER" => return self.create(Kind::Filter, false, None),
            "GRANT" | "REVOKE" => return Ok(()), // [grant_refusal]
            _ => {}
        }
        // CREATE [OR ALTER] | RECREATE | ALTER | DROP <kind> [IF ..] <name>
        let or_alter = first == "CREATE" && self.w(1) == "OR" && self.w(2) == "ALTER";
        let mut k = if or_alter { 3 } else { 1 };
        while matches!(
            self.w(k),
            "GLOBAL" | "LOCAL" | "TEMPORARY" | "UNIQUE" | "ASC" | "ASCENDING" | "DESC" | "DESCENDING" | "EXTERNAL"
        ) {
            k += 1;
        }
        let word = self.w(k).to_string();
        k += 1;
        if word == "PACKAGE" && self.w(k) == "BODY" {
            // a body belongs to its package; with no package, a user who
            // could not create one is told so before "not found"
            // (measured: CREATE PACKAGE BODY of a missing package without
            // the right is "No permission for CREATE PACKAGE operation")
            let at = self.after_if(k + 1);
            return match self.find(Kind::Package, at) {
                Some(o) => self.on(Kind::Package, &o, ALTER),
                None => self.create(Kind::Package, false, self.name(at).and_then(|n| n.0).as_deref()),
            };
        }
        if word == "CHARACTER" {
            return match self.find(Kind::Charset, k + 1) {
                Some(o) => self.on(Kind::Charset, &o, ALTER),
                None => Ok(()),
            };
        }
        let at = self.after_if(k);
        match word.as_str() {
            // the server's pool: a system privilege of its own (measured:
            // *System privilege MODIFY_EXT_CONN_POOL is missing*)
            // (EXTERNAL is passed over above, as a modifier)
            "CONNECTIONS" if first == "ALTER" && self.w(k) == "POOL" => {
                return if self.user.holds(MODIFY_EXT_CONN_POOL) {
                    Ok(())
                } else {
                    Err(vec![StatusItem::Gds(335545112), StatusItem::Str("MODIFY_EXT_CONN_POOL".into())])
                };
            }
            // a GLOBAL one is the security database's: its administrators
            // alone (measured: a holder of CHANGE_MAPPING_RULES in this
            // database is refused, a user with the admin role is not),
            // the outer "failed" naming DROP whatever the verb (measured)
            "MAPPING" if (1..k).any(|i| self.w(i) == "GLOBAL") => {
                let user = &self.user.name;
                if server_admin(user) || super::sec_user_for_login(&format!("\"{user}\"")).is_some_and(|u| u.admin) {
                    return Ok(());
                }
                let name = self.name(k).map(|n| n.1).unwrap_or_default();
                let verb = match first.as_str() {
                    "CREATE" if self.w(1) == "OR" => "CREATE OR ALTER",
                    v => v,
                };
                return Err(vec![
                    StatusItem::Gds(336397322),
                    StatusItem::Str(name.clone()),
                    StatusItem::Str("DROP".into()),
                    StatusItem::Gds(336397322),
                    StatusItem::Str(name.clone()),
                    StatusItem::Str(verb.into()),
                    StatusItem::Gds(335544788),
                    StatusItem::Gds(335545112),
                    StatusItem::Str("CHANGE_MAPPING_RULES".into()),
                ]);
            }
            "MAPPING" if !self.user.holds(CHANGE_MAPPING_RULES) => {
                return Err(vec![
                    StatusItem::Gds(335544788),
                    StatusItem::Gds(335545112),
                    StatusItem::Str("CHANGE_MAPPING_RULES".into()),
                ])
            }
            "MAPPING" | "USER" => return Ok(()), // [user_refusal]
            // BEGIN | END BACKUP alone is nbackup's, and USE_NBACKUP_UTILITY
            // is enough for it (AlterDatabaseNode::checkPermission)
            "DATABASE"
                if first == "ALTER"
                    && matches!(self.w(k), "BEGIN" | "END")
                    && self.w(k + 1) == "BACKUP"
                    && self.w(k + 2).is_empty()
                    && self.user.holds(USE_NBACKUP_UTILITY) =>
            {
                return Ok(())
            }
            "DATABASE" => return self.database(if first == "DROP" { DROP } else { ALTER }),
            "INDEX" => {
                let relation = if first == "CREATE" {
                    (at..self.toks.len()).find(|i| self.w(*i) == "ON").and_then(|i| self.find(Kind::Relation, i + 1))
                } else {
                    self.relation_of("RDB$INDICES", "RDB$INDEX_NAME", at).flatten()
                };
                return relation.map_or(Ok(()), |o| self.on(Kind::Relation, &o, ALTER));
            }
            "TRIGGER" => {
                if let Some(existing) = self.relation_of("RDB$TRIGGERS", "RDB$TRIGGER_NAME", at) {
                    if first != "CREATE" || or_alter {
                        match existing {
                            Some(o) => self.on(Kind::Relation, &o, ALTER)?,
                            None => self.database(ALTER)?,
                        }
                    }
                }
                if first == "CREATE" || first == "RECREATE" {
                    let end = (at..self.toks.len()).find(|i| matches!(self.w(*i), "AS" | "EXTERNAL")).unwrap_or(self.toks.len());
                    // FOR <table> .. | <when> ON <table> | ON CONNECT ..
                    let named = (at + 1..end)
                        .filter(|i| matches!(self.w(*i), "FOR" | "ON"))
                        .find_map(|i| self.find(Kind::Relation, i + 1));
                    return match named {
                        Some(o) => self.on(Kind::Relation, &o, ALTER),
                        None => self.database(ALTER),
                    };
                }
                return Ok(());
            }
            _ => {}
        }
        // a kind this does not know is not let through
        let Some(kind) = Kind::of_word(&word) else {
            return Err(no_privilege(ALTER, "DATABASE", String::new(), None));
        };
        let view = word == "VIEW";
        let existing = self.find(kind, at);
        match (first.as_str(), &existing) {
            ("DROP", Some(o)) => self.on(kind, o, DROP)?,
            ("ALTER", Some(o)) => self.on(kind, o, ALTER)?,
            ("CREATE", Some(o)) if or_alter => self.on(kind, o, ALTER)?,
            // its own "already exists"
            ("CREATE", Some(_)) => return Ok(()),
            ("DROP" | "ALTER", None) => return Ok(()),
            ("RECREATE", found) => {
                if let Some(o) = found {
                    self.on(kind, o, DROP)?;
                }
                self.create(kind, view, None)?;
            }
            _ => {
                let schema = self.name(at).and_then(|(s, ..)| s);
                self.create(kind, view, schema.as_deref())?;
            }
        }
        if first != "DROP" && kind == Kind::Relation {
            if view {
                self.view_query(at)?;
            } else {
                self.references()?;
            }
        }
        Ok(())
    }

    /// Past `IF [NOT] EXISTS`.
    fn after_if(&self, k: usize) -> usize {
        match (self.w(k), self.w(k + 1), self.w(k + 2)) {
            ("IF", "NOT", "EXISTS") => k + 3,
            ("IF", "EXISTS", _) => k + 2,
            _ => k,
        }
    }

    fn comment(&self) -> Result<(), Refused> {
        // COMMENT ON <kind> <name> IS ..
        let word = self.w(2).to_string();
        let relation = |i: usize| self.find(Kind::Relation, i).map_or(Ok(()), |o| self.on(Kind::Relation, &o, ALTER));
        match word.as_str() {
            "COLUMN" => {
                // T.C or S.T.C
                let parts: Vec<String> =
                    self.toks[3..].iter().step_by(2).map_while(|t| t.name().map(str::to_string)).take(3).collect();
                let table = match parts.as_slice() {
                    [s, t, _] if self.toks.get(6) == Some(&Tok::Punct('.')) => object(self.db, Kind::Relation, Some(s), None, t),
                    [t, ..] => object(self.db, Kind::Relation, None, None, t),
                    _ => None,
                };
                table.map_or(Ok(()), |o| self.on(Kind::Relation, &o, ALTER))
            }
            "PARAMETER" | "PROCEDURE" | "FUNCTION" => {
                let at = if word == "PARAMETER" || self.w(3) == "PARAMETER" { 3 + (self.w(3) == "PARAMETER") as usize } else { 3 };
                let kinds: &[Kind] = match word.as_str() {
                    "PROCEDURE" => &[Kind::Procedure],
                    "FUNCTION" => &[Kind::Function],
                    _ => &[Kind::Procedure, Kind::Function],
                };
                kinds.iter().find_map(|k| self.find(*k, at).map(|o| self.on(*k, &o, ALTER))).unwrap_or(Ok(()))
            }
            "INDEX" => match self.relation_of("RDB$INDICES", "RDB$INDEX_NAME", 3) {
                Some(Some(o)) => self.on(Kind::Relation, &o, ALTER),
                _ => Ok(()),
            },
            "TRIGGER" => match self.relation_of("RDB$TRIGGERS", "RDB$TRIGGER_NAME", 3) {
                Some(Some(o)) => self.on(Kind::Relation, &o, ALTER),
                Some(None) => self.database(ALTER),
                None => Ok(()),
            },
            "TABLE" | "VIEW" => relation(3),
            "CHARACTER" => self.find(Kind::Charset, 4).map_or(Ok(()), |o| self.on(Kind::Charset, &o, ALTER)),
            _ => match Kind::of_word(&word) {
                Some(Kind::Database) | None => self.database(ALTER),
                Some(k) => self.find(k, 3).map_or(Ok(()), |o| self.on(k, &o, ALTER)),
            },
        }
    }

    // --- GRANT and REVOKE -------------------------------------------

    /// `getGrantorOption`: 2 with ADMIN OPTION, 1 without, 0 no member.
    fn role_option(&self, role: &str) -> u8 {
        grants_on(self.db, role, 13)
            .iter()
            .filter(|g| g.letter == "M" && self.is_mine(g))
            .map(|g| if g.option == 2 { 2 } else { 1 })
            .max()
            .unwrap_or(0)
    }

    /// A row of the user's own, or of a role in force.
    fn is_mine(&self, g: &Grant) -> bool {
        (g.user_type == 8 && g.user == self.user.name) || (g.user_type == 13 && self.user.roles.contains(&g.user))
    }

    /// `checkGrantorCanGrant..`: may the user give this privilege away?
    fn may_grant(&self, target: &Granted, letter: char, field: Option<&str>) -> Result<(), Refused> {
        use StatusItem::{Gds, Str};
        let me = &self.user.name;
        let privilege = letter_name(letter);
        match target {
            Granted::Role(role) => {
                let Some(o) = object(self.db, Kind::Role, None, None, role) else { return Ok(()) };
                if self.user.holds(GRANT_REVOKE_ON_ANY_OBJECT) || (o.owner == *me && !o.system) {
                    return Ok(());
                }
                match self.role_option(role) {
                    2 => Ok(()),
                    1 => Err(vec![Gds(DYN + 189), Str(me.clone()), Str(role.clone())]),
                    _ => Err(vec![Gds(DYN + 190), Str(me.clone()), Str(role.clone())]),
                }
            }
            Granted::Ddl(name, number) => {
                let held = grants_on(self.db, name, *number)
                    .iter()
                    .any(|g| g.letter == letter.to_string() && g.option != 0 && self.is_mine(g));
                if held || self.user.holds(GRANT_REVOKE_ANY_DDL_RIGHT) {
                    return Ok(());
                }
                Err(vec![Gds(DYN + 299), Str(privilege.into()), Str(target.printed(self.db))])
            }
            Granted::Object(kind, name) => {
                let Some(o) = object(self.db, *kind, None, None, name) else { return Ok(()) };
                if self.user.holds(GRANT_REVOKE_ON_ANY_OBJECT) || (o.owner == *me && !o.system) {
                    return Ok(());
                }
                let printed = o.qualified(*kind);
                let number = target.number();
                let rows = grants_on(self.db, name, number);
                let of = |f: Option<&str>| {
                    rows.iter()
                        .filter(|g| g.letter == letter.to_string() && g.field.as_deref() == f && self.is_mine(g))
                        .map(|g| g.option != 0)
                        .max()
                };
                let whole = of(None);
                if *kind != Kind::Relation {
                    return match whole {
                        Some(true) => Ok(()),
                        _ => Err(vec![Gds(DYN + 300), Str(privilege.into()), Str(printed)]),
                    };
                }
                let (code, args) = match (field.map(|f| (f, of(Some(f)))), whole) {
                    (None, Some(true)) | (Some((_, Some(true))), _) => return Ok(()),
                    (Some((f, Some(false))), _) => (167, vec![privilege.to_string(), quoted(f), printed]),
                    (Some(_), Some(true)) => return Ok(()),
                    (Some((f, None)), Some(false)) => (169, vec![privilege.to_string(), printed, quoted(f)]),
                    (Some((f, None)), None) => (171, vec![privilege.to_string(), printed, quoted(f)]),
                    (None, Some(false)) => (173, vec![privilege.to_string(), printed]),
                    (None, None) => (174, vec![privilege.to_string(), printed]),
                };
                let mut v = vec![Gds(DYN + code)];
                v.extend(args.into_iter().map(Str));
                Err(v)
            }
        }
    }

    /// A REVOKE reaches the rows its own user granted, and no others.
    fn may_revoke(&self, target: &Granted, letter: char, field: Option<&str>, grantee: &(String, i64)) -> Result<(), Refused> {
        if self.user.holds(GRANT_REVOKE_ON_ANY_OBJECT) {
            return Ok(());
        }
        if let Granted::Role(role) = target {
            let owner = object(self.db, Kind::Role, None, None, role).is_some_and(|o| o.owner == self.user.name);
            if grantee.0 != self.user.name && (owner || self.role_option(role) == 2) {
                return Ok(());
            }
        }
        let rows = grants_on(self.db, target.name(), target.number());
        let mut theirs = rows.iter().filter(|g| {
            g.letter == letter.to_string()
                && g.user == grantee.0
                && g.user_type == grantee.1
                && (field.is_none() || g.field.as_deref() == field)
        });
        // (GRANTED BY revokes as the user it names)
        let revoker = self.revoker.as_deref().unwrap_or(&self.user.name);
        if theirs.clone().next().is_none() || theirs.any(|g| g.grantor == revoker) {
            return Ok(());
        }
        Err(vec![
            StatusItem::Gds(DYN + 246),
            StatusItem::Str(revoker.to_string()),
            StatusItem::Str(letter_name(letter).into()),
            StatusItem::Str(target.printed(self.db)),
            StatusItem::Str(quoted(&grantee.0)),
        ])
    }
}

fn letter_name(letter: char) -> &'static str {
    match letter {
        'S' => "SELECT",
        'I' => "INSERT",
        'U' => "UPDATE",
        'D' => "DELETE",
        'R' => "REFERENCES",
        'X' => "EXECUTE",
        'G' => "USAGE",
        'M' => "ROLE",
        'C' => "CREATE",
        'L' => "ALTER",
        'O' => "DROP",
        _ => "",
    }
}

/// What a GRANT or REVOKE is about.
enum Granted {
    Object(Kind, String),
    Role(String),
    /// `SQL$TABLES` and the kind's number
    Ddl(String, i64),
}

impl Granted {
    fn name(&self) -> &str {
        match self {
            Granted::Object(_, n) | Granted::Role(n) | Granted::Ddl(n, _) => n,
        }
    }

    /// `RDB$USER_PRIVILEGES.RDB$OBJECT_TYPE`
    fn number(&self) -> i64 {
        match self {
            Granted::Role(_) => 13,
            Granted::Ddl(_, n) => *n,
            Granted::Object(k, _) => match k {
                Kind::Procedure => 5,
                Kind::Function => 15,
                Kind::Generator => 14,
                Kind::Exception => 7,
                Kind::Package => 18,
                _ => 0,
            },
        }
    }

    fn printed(&self, db: &Database) -> String {
        match self {
            Granted::Object(k, n) => object(db, *k, None, None, n)
                .map_or_else(|| format!("\"PUBLIC\".{}", quoted(n)), |o| o.qualified(*k)),
            Granted::Role(n) => quoted(n),
            Granted::Ddl(n, number) if matches!(number, 21 | 30 | 33 | 39) => quoted(n),
            Granted::Ddl(n, _) => format!("\"PUBLIC\".{}", quoted(n)),
        }
    }
}

/// The grant a planned GRANT or REVOKE makes, item by item.
fn grant_refusal(d: &Ddl, plan: &Plan) -> Result<(), Refused> {
    let db = d.db;
    let resolved = |g: &[Grantee]| -> Vec<(String, i64)> {
        g.iter()
            .map(|g| {
                let role = || g.name != "PUBLIC" && object(db, Kind::Role, None, None, &g.name).is_some();
                (g.name.clone(), g.kind.unwrap_or_else(|| if role() { 13 } else { 8 }))
            })
            .collect()
    };
    let judge = |target: Granted, letters: &[char], fields: &[String], grantees: &[Grantee], revoke: bool| {
        let fields: Vec<Option<&str>> =
            if fields.is_empty() { vec![None] } else { fields.iter().map(|f| Some(f.as_str())).collect() };
        for grantee in resolved(grantees) {
            for letter in letters {
                for field in &fields {
                    if revoke {
                        d.may_revoke(&target, *letter, *field, &grantee)?;
                    } else {
                        d.may_grant(&target, *letter, *field)?;
                    }
                }
            }
        }
        Ok(())
    };
    match plan {
        Plan::Grant { table, grantees, privileges, fields, revoke, .. } => {
            judge(Granted::Object(Kind::Relation, table.clone()), privileges, fields, grantees, *revoke)
        }
        Plan::GrantProcedure { procedure, object_type, grantees, revoke, .. } => {
            let kind = match object_type {
                15 => Kind::Function,
                18 => Kind::Package,
                _ => Kind::Procedure,
            };
            judge(Granted::Object(kind, procedure.to_uppercase()), &['X'], &[], grantees, *revoke)
        }
        Plan::GrantUsage { name, is_exception, grantees, revoke, .. } => {
            let kind = if *is_exception { Kind::Exception } else { Kind::Generator };
            judge(Granted::Object(kind, name.to_uppercase()), &['G'], &[], grantees, *revoke)
        }
        Plan::GrantRole { role, grantees, revoke, .. } => {
            judge(Granted::Role(role.clone()), &['M'], &[], grantees, *revoke)
        }
        Plan::GrantDdl { letters, sql_name, object_type, grantees, revoke, .. } => {
            judge(Granted::Ddl(sql_name.to_string(), *object_type), letters, &[], grantees, *revoke)
        }
        // it takes only the rows its user granted ([ddl::set_revoke_any])
        Plan::RevokeAll { .. } => Ok(()),
        _ => Err(no_privilege(CONTROL, "DATABASE", String::new(), None)),
    }
}

/// CREATE, ALTER and DROP USER: an ordinary user changes their own entry
/// in the security database and no other's.
fn user_refusal(d: &Ddl, plan: &Plan) -> Option<EvalErr> {
    use StatusItem::{Gds, Str};
    let Plan::UserDdl { ddl } = plan else { return None };
    if d.user.holds(USER_MANAGEMENT) {
        return None;
    }
    let own = ddl.name.as_deref().is_none_or(|n| n == d.user.name);
    let name = ddl.name.clone().unwrap_or_else(|| d.user.name.clone());
    let refused = |code: i32, mask: u32| {
        let mut v = vec![Gds(code)];
        v.extend(no_privilege(mask, "TABLE", "\"PLG$SRP\".\"PLG$SRP_VIEW\"".into(), Some(&d.user.name)));
        Some(EvalErr::Status(v))
    };
    match ddl.verb {
        UserVerb::Alter | UserVerb::CreateOrAlter if own => {
            if ddl.admin.is_none() {
                return None;
            }
            let verb = if ddl.admin == Some(true) { 336397319 } else { 336397320 };
            Some(EvalErr::Status(vec![
                Gds(336723988),
                Gds(GDS_NO_META_UPDATE),
                Gds(verb),
                Gds(DYN + 190),
                Str(d.user.name.clone()),
                Str("RDB$ADMIN".into()),
            ]))
        }
        UserVerb::Alter => Some(EvalErr::Status(vec![Gds(336723990), Str(name)])),
        UserVerb::Drop { .. } => refused(336723991, DELETE),
        _ => refused(336723987, INSERT),
    }
}

/// May the session's user run this DDL statement? Asked when it is run.
pub(super) fn ddl_refusal(sql: &str, database: &Option<Database>) -> Option<EvalErr> {
    let db = database.as_ref()?;
    let session = checked_user(db)?;
    // GRANTED BY: only a holder of USE_GRANTED_BY_CLAUSE may name a
    // grantor, even itself (measured); the rest is checked for the
    // SESSION's user, as the engine's grant-option check is
    let stripped;
    let mut by_refused = false;
    let mut revoker = None;
    let sql = match super::split_granted_by(sql) {
        Some((s, by)) => {
            revoker = Some(by);
            by_refused = !session_holds(db, USE_GRANTED_BY_CLAUSE);
            stripped = s;
            stripped.as_str()
        }
        None => sql,
    };
    let toks = tokens(sql);
    let first = match toks.first() {
        Some(Tok::Word(w)) => w.clone(),
        _ => return None,
    };
    let is_ddl = matches!(
        first.as_str(),
        "CREATE" | "ALTER" | "DROP" | "RECREATE" | "COMMENT" | "GRANT" | "REVOKE" | "DECLARE"
    ) || (first == "SET" && toks.get(1).is_some_and(|t| t.is("GENERATOR") || t.is("STATISTICS")));
    if !is_ddl || (first == "ALTER" && toks.get(1).is_some_and(|t| t.is("SESSION"))) {
        return None;
    }
    // text a SQL SECURITY DEFINER routine built runs for its owner
    let user = match RUNNING.with(|r| r.borrow().last().and_then(|r| r.user.clone())) {
        Some(owner) => who(db, &owner, None),
        None => session,
    };
    if user.system == !0 {
        return None;
    }
    let d = Ddl { db, user, toks, revoker };
    if let Some((plan, _)) = plan_user_ddl(sql) {
        return user_refusal(&d, &plan);
    }
    let verdict = if by_refused {
        // ("Only @1 or user with privilege USE_GRANTED_BY_CLAUSE can use
        // GRANTED BY clause")
        Err(vec![StatusItem::Gds(336068860), StatusItem::Str("SYSDBA".into())])
    } else if matches!(first.as_str(), "GRANT" | "REVOKE") {
        let plan = plan_grant_procedure(sql)
            .or_else(|| plan_grant_usage(sql))
            .or_else(|| plan_revoke_all(sql))
            .or_else(|| plan_grant_ddl(sql))
            .or_else(|| plan_grant(sql))
            .or_else(|| plan_grant_role(sql));
        match plan {
            Some((p, _)) => grant_refusal(&d, &p),
            None => Ok(()), // no plan, nothing runs
        }
    } else {
        d.verdict()
    };
    let inner = verdict.err()?;
    // inside the statement's own "<VERB> <object> failed" - but a GLOBAL
    // MAPPING's refusal brings both of its "failed" lines itself
    let mut items = match ddl_savepoint_vector(sql, "") {
        _ if matches!(inner.first(), Some(StatusItem::Gds(336397322))) => vec![StatusItem::Gds(GDS_NO_META_UPDATE)],
        Some(EvalErr::Status(mut v)) => {
            v.truncate(v.len().saturating_sub(2));
            v
        }
        _ if first == "COMMENT" => {
            vec![StatusItem::Gds(GDS_NO_META_UPDATE), StatusItem::Gds(336397259), StatusItem::Str(String::new())]
        }
        _ => vec![StatusItem::Gds(GDS_NO_META_UPDATE)],
    };
    items.extend(inner);
    Some(EvalErr::Status(items))
}

// ---------------------------------------------------------------------
// THE SERVER'S OWN WORK
// ---------------------------------------------------------------------

/// The server's administrators: no database is open to ask about roles.
fn server_admin(user: &str) -> bool {
    user == "SYSDBA" || SERVER_USER.get().is_some_and(|u| u == user)
}

fn missing_system_privilege(name: &str) -> EvalErr {
    EvalErr::Status(vec![StatusItem::Gds(335544788), StatusItem::Gds(335545112), StatusItem::Str(name.into())])
}

/// CREATE DATABASE by a user who is none of them: `GRANT CREATE DATABASE`
/// lives in a security database this server does not have.
///
/// A user the security store marks ADMIN (`ALTER USER .. GRANT ADMIN ROLE`)
/// has RDB$ADMIN as the trusted role, and that role's create is ASSUMED
/// (DbCreators.cpp checkCreateDatabaseGrant).
pub(super) fn create_database_refusal(user: &str, path: &str) -> Option<EvalErr> {
    let admin = server_admin(user) || super::sec_user_for_login(&format!("\"{user}\"")).is_some_and(|u| u.admin);
    (!admin).then(|| EvalErr::Status(no_privilege(CREATE, "DATABASE", path.into(), None)))
}

/// What an attach asks of gfix's work - `(shutdown, anything else)` - and
/// of a database that is shut down.
pub(super) fn attach_refusal(
    db: &Database,
    user: &str,
    role: Option<&str>,
    is_shut: bool,
    asks: (bool, bool),
) -> Option<EvalErr> {
    if server_admin(user) || !(is_shut || asks.0 || asks.1) {
        return None;
    }
    let w = who(db, user, role);
    if asks.0 && !w.holds(CHANGE_SHUTDOWN_MODE) {
        let v = vec![
            StatusItem::Gds(GDS_NO_PRIV),
            StatusItem::Str("shutdown".into()),
            StatusItem::Str("database".into()),
            StatusItem::Str(db.path.clone()),
        ];
        return Some(EvalErr::Status(v));
    }
    if asks.1 && !w.holds(USE_GFIX_UTILITY) {
        return Some(missing_system_privilege("USE_GFIX_UTILITY"));
    }
    (is_shut && !w.holds(ACCESS_SHUTDOWN_DATABASE))
        .then(|| EvalErr::Status(vec![StatusItem::Gds(GDS_SHUTDOWN), StatusItem::Str(db.path.clone())]))
}

/// A service action by a user who is no administrator. The engine asks
/// the database for the matching system privilege; here the owner or role
/// that holds one works over an attachment instead.
pub(super) fn service_refusal(user: &str, spb: &[u8], role: Option<&str>, cmd_db: Option<&str>) -> Option<EvalErr> {
    use fire_crab_svc::{action, prp};
    if server_admin(user) {
        return None;
    }
    // what the engine's own attachment for the action asks (jrd.cpp
    // attachDatabase): the utility's privilege; gfix and gstat attach
    // with no database triggers, so IGNORE_DB_TRIGGERS too; a header
    // property CHANGE_HEADER_SETTINGS, a shutdown or online one
    // CHANGE_SHUTDOWN_MODE (SHUT_database)
    let act = spb.first().copied().unwrap_or(0);
    let mut need: Vec<(u32, &str)> = match act {
        action::BACKUP => vec![(USE_GBAK_UTILITY, "USE_GBAK_UTILITY")],
        // (a restore's database is not there yet to ask)
        action::RESTORE => return Some(missing_system_privilege("USE_GBAK_UTILITY")),
        action::DB_STATS => vec![(USE_GSTAT_UTILITY, "USE_GSTAT_UTILITY"), (IGNORE_DB_TRIGGERS, "IGNORE_DB_TRIGGERS")],
        action::NBAK | action::NREST => vec![(USE_NBACKUP_UTILITY, "USE_NBACKUP_UTILITY")],
        action::REPAIR | action::PROPERTIES | action::VALIDATE => {
            vec![(USE_GFIX_UTILITY, "USE_GFIX_UTILITY"), (IGNORE_DB_TRIGGERS, "IGNORE_DB_TRIGGERS")]
        }
        // (the users live in the security database, not one we open)
        action::ADD_USER | action::DELETE_USER | action::MODIFY_USER | action::DISPLAY_USER => {
            return Some(missing_system_privilege("USER_MANAGEMENT"))
        }
        _ => return Some(EvalErr::Status(vec![StatusItem::Gds(335544788), StatusItem::Gds(335545114)])),
    };
    let parsed = fire_crab_svc::parse(fire_crab_svc::Grammar::SpbStart, spb).ok();
    if let (action::PROPERTIES, Some(b)) = (act, &parsed) {
        let has = |tags: &[u8]| tags.iter().any(|t| b.first(*t).is_some());
        if has(&[prp::SWEEP_INTERVAL, prp::SET_SQL_DIALECT, prp::WRITE_MODE, prp::RESERVE_SPACE, prp::ACCESS_MODE, prp::REPLICA_MODE]) {
            need.push((CHANGE_HEADER_SETTINGS, "CHANGE_HEADER_SETTINGS"));
        }
        if has(&[
            prp::SHUTDOWN_DB,
            prp::DENY_NEW_ATTACHMENTS,
            prp::DENY_NEW_TRANSACTIONS,
            prp::FORCE_SHUTDOWN,
            prp::ATTACHMENTS_SHUTDOWN,
            prp::TRANSACTIONS_SHUTDOWN,
            prp::SHUTDOWN_MODE,
            prp::ONLINE_MODE,
        ]) {
            need.push((CHANGE_SHUTDOWN_MODE, "CHANGE_SHUTDOWN_MODE"));
        }
    }
    let db = parsed
        .as_ref()
        .and_then(|b| b.text(fire_crab_svc::spb::DBNAME))
        .or(cmd_db.map(str::to_string))
        .and_then(|name| super::load_database(&super::resolve_db_alias(&name).unwrap_or(name)));
    let who = match &db {
        Some(db) if above_checks(db, user) => return None,
        Some(db) => Some(who(db, user, role)),
        None => None,
    };
    need.iter()
        .find(|(n, _)| !who.as_ref().is_some_and(|w| w.holds(*n)))
        .map(|(_, name)| missing_system_privilege(name))
}

/// DROP DATABASE: its owner, or whoever holds DROP_DATABASE.
pub(super) fn drop_database_refusal(db: &Database) -> Option<EvalErr> {
    (!session_holds(db, DROP_DATABASE)).then(|| EvalErr::Status(no_privilege(DROP, "DATABASE", String::new(), None)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn me(name: &str, roles: &[&str]) -> Who {
        Who { name: name.into(), roles: roles.iter().map(|r| r.to_string()).collect(), system: 0 }
    }

    #[test]
    fn an_acl_gives_each_grantee_its_own() {
        // owner SYSDBA: all; role R1: select; procedure PUBLIC.P: insert; everybody: usage
        let mut acl = vec![2u8, 1, 3, 6];
        acl.extend(b"SYSDBA");
        acl.extend([0, 2, 1, 4, 7, 0]);
        acl.extend([1, 11, 2, b'R', b'1', 0, 2, 4, 0]);
        acl.extend([1, 10, 6]);
        acl.extend(b"PUBLIC");
        acl.extend([1, b'P', 0, 2, 7, 0]);
        acl.extend([1, 0, 2, 12, 0, 0]);
        assert_eq!(walk_acl(&acl, &me("SYSDBA", &[]), None), CONTROL | SELECT | REFERENCES | INSERT | USAGE);
        assert_eq!(walk_acl(&acl, &me("A", &[]), None), USAGE);
        assert_eq!(walk_acl(&acl, &me("A", &["R1"]), None), USAGE | SELECT | REFERENCES);
        let p = |id, n: &str| Caller { acl_id: id, schema: "PUBLIC".into(), name: n.into() };
        assert_eq!(walk_acl(&acl, &me("A", &[]), Some(&p(ID_PROCEDURE, "P"))), USAGE | INSERT);
        assert_eq!(walk_acl(&acl, &me("A", &[]), Some(&p(ID_PROCEDURE, "Q"))), USAGE);
        assert_eq!(walk_acl(&acl, &me("A", &[]), Some(&p(ID_FUNCTION, "P"))), USAGE);
        // one cut short or of another version gives nothing
        assert_eq!(walk_acl(&acl[..acl.len() - 1], &me("SYSDBA", &[]), None), 0);
        assert_eq!(walk_acl(&[1, 0], &me("SYSDBA", &[]), None), 0);
    }

    #[test]
    fn comments_and_literals_are_no_names() {
        let t = tokens("select 'FROM T' , q'{it's}' -- FROM T\n from /* U */ \"t\" where A=1.5e3");
        let names: Vec<&str> = t.iter().filter_map(Tok::name).collect();
        assert_eq!(names, ["SELECT", "FROM", "t", "WHERE", "A"]);
    }
}
