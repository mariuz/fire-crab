//! How one table is read: a port of `jrd/optimizer/Retrieval.cpp` - which
//! index scans a WHERE gives, how they are put together, and whether an index
//! is walked for the order of the rows.
//!
//! A [Bool] is a WHERE as `Optimizer::decomposeBoolean` has it; the names
//! below are the engine's.

use fire_crab_ods::{btr, btw, coll, ddl, format, relation_columns, resolve_relation, system_relation_formats, Image};

const MAXIMUM_SELECTIVITY: f64 = 1.0;
const DEFAULT_SELECTIVITY: f64 = 0.1;
const MINIMUM_CARDINALITY: f64 = 1.0;
const THRESHOLD_CARDINALITY: f64 = 5.0;
const DEFAULT_INDEX_COST: f64 = 3.0;
const MAX_INDEX_SEGMENTS: usize = 16;
const DB_KEY: &str = "RDB$DB_KEY";
const BTR_SIZE: f64 = 39.0;

const EQUALITY: f64 = 0.001;
const BETWEEN: f64 = 0.0025;
const LESS: f64 = 0.05;
const GREATER: f64 = 0.05;
const STARTING: f64 = 0.01;
const OTHER: f64 = 0.01;

/// An index as the optimizer has it (`index_desc`).
#[derive(Clone, Debug)]
pub struct Index {
    pub name: String,
    pub system: bool,
    pub descending: bool,
    pub unique: bool,
    pub primary: bool,
    /// the columns; of an expression index one without a name
    pub columns: Vec<String>,
    /// `RDB$EXPRESSION_SOURCE` and `RDB$CONDITION_SOURCE`, spelled by [Names]
    pub expression: Option<String>,
    pub condition: Option<Vec<Bool>>,
    selectivity: Vec<f64>,
    key_length: f64,
    /// per segment: a STARTING may be looked up, its collation's keys are of
    /// several levels (`TEXTTYPE_SEPARATE_UNIQUE`), not in the order of a
    /// unique index's keys (`TEXTTYPE_UNSORTED_UNIQUE`)
    text: Vec<(bool, bool, bool)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Eq,
    Equiv,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
    Starting,
    Like,
    Similar,
    Containing,
}

/// A value: its text in one spelling, whether it names a column of the table,
/// and what it is where that is plain.
#[derive(Clone, PartialEq, Debug)]
pub struct Val {
    pub text: String,
    pub refers: bool,
    pub field: bool,
    /// a literal or a parameter
    pub plain: bool,
    pub kind: Kind,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Kind {
    Text(String),
    Number,
    Other,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Bool {
    And(Box<Bool>, Box<Bool>),
    Or(Box<Bool>, Box<Bool>),
    Not(Box<Bool>),
    Cmp(Op, Val, Val),
    Between(Val, Val, Val),
    List(Val, Vec<Val>),
    Missing(Val),
    /// one no index answers, by its text
    Other(String),
}

/// The table's indexes, in the order of their ids.
pub fn indexes(file: &Image, page_size: usize, table: &str) -> Result<Vec<Index>, String> {
    fire_crab_ods::memo::memo(file, "opt::retrieval::indexes", table, || read_indexes(file, page_size, table))
}

fn read_indexes(file: &Image, page_size: usize, table: &str) -> Result<Vec<Index>, String> {
    let rel = resolve_relation(file, page_size, table).ok_or_else(|| format!("no table {table}"))?;
    let listed = crate::indexes_of(file, page_size, table)?;
    let named = index_rows(file, page_size, table)?;
    let formats = match system_relation_formats(file, page_size, table) {
        Some(f) if rel < 128 => f,
        _ => format::relation_formats(file, page_size, rel),
    };
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("no format")?;
    let Some(root) = btr::find_index_root(file, page_size, rel) else {
        return Ok(Vec::new());
    };
    let names = Names::new(file, page_size, table, None)?;
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    let mut out = Vec::new();
    for e in root.live_entries() {
        if e.is_dropping(tips.as_ref()) {
            continue;
        }
        let Some((name, sources)) = named.iter().find(|(_, id, _)| *id == e.id as i64 + 1).map(|(n, _, s)| (n, *s)) else {
            continue;
        };
        let (segs, flags) = btw::index_segments(file, page_size, rel, e.id, e.key_count as usize).ok_or("no index segments")?;
        let (mut expression, mut condition) = (None, None);
        if sources {
            let src = ddl::index_sources(file, page_size, name).ok_or("no index sources")?;
            let whole = |t: &str| t.trim().strip_prefix("where ").or(t.trim().strip_prefix("WHERE ")).unwrap_or(t).to_string();
            expression = src.expression.as_deref().map(|t| names.value(t).map(|v| v.text)).transpose()?;
            condition = src.condition.as_deref().map(|t| names.conjuncts(&whole(t))).transpose()?;
        }
        let of = |d: &format::Descriptor| d.length - if d.dtype == format::dtype::VARYING { 2 } else { 0 };
        let lengths: Vec<(u16, u16)> = match &expression {
            // (as long as the longest text it is made of)
            Some(e) => {
                let named = |n: &str| e.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '$'))).any(|w| w == n);
                let longest = relation_columns(file, page_size, table).iter().filter(|c| named(&c.name)).filter_map(|c| descs.get(c.field_id as usize)).map(of).max();
                segs.iter().map(|(_, t)| (*t, longest.unwrap_or(8))).collect()
            }
            None => segs.iter().map(|(f, t)| (*t, descs.get(*f as usize).map_or(8, of))).collect(),
        };
        let descending = flags & btw::IRT_DESCENDING != 0;
        let columns = match listed.iter().find(|i| i.name == *name) {
            Some(i) if expression.is_none() => i.columns.clone(),
            _ => vec![String::new()],
        };
        let figure = |n: usize| crate::segment_selectivity(file, page_size, name, n as i64).or_else(|| crate::whole_index_selectivity(file, page_size, name).ok()).unwrap_or(0.0);
        out.push(Index {
            name: name.clone(),
            system: rel < 128,
            descending,
            unique: flags & btw::IRT_UNIQUE != 0,
            primary: flags & btw::IRT_PRIMARY != 0,
            selectivity: if expression.is_some() { vec![crate::whole_index_selectivity(file, page_size, name).unwrap_or(0.0)] } else { (0..columns.len()).map(figure).collect() },
            key_length: key_length(&lengths, descending),
            text: segs
                .iter()
                .map(|(_, t)| {
                    let strength = btw::intl_icu_ttype(*t).and_then(coll::icu_strength_of_ttype);
                    let text = expression.is_some() || matches!(*t, btw::IDX_STRING | btw::IDX_BYTE_ARRAY | btw::IDX_METADATA) || *t >= 64;
                    (text, strength.as_ref().is_some_and(|s| s.folds()), strength.as_ref().is_some_and(|s| s.numeric()))
                })
                .collect(),
            columns,
            expression,
            condition,
        });
    }
    Ok(out)
}

/// BTR_key_length, to a multiple of four.
fn key_length(segs: &[(u16, u16)], descending: bool) -> f64 {
    let one = |s: (u16, u16)| btr::build_key_length(&[s], false) as u32;
    let prefix = descending as u32;
    // (build_key_length has a byte more and eights)
    let exact = |s: (u16, u16)| match s.0 {
        0 | 7 | 12 => 8,
        5 | 6 | 11 => 4,
        8 => 10,
        9 => 1,
        10 => 17,
        13 => 19,
        t if btw::intl_icu_ttype(t).is_some() => one(s),
        _ => s.1 as u32,
    };
    let n: u32 = match segs {
        [s] => exact(*s) + prefix,
        _ => segs.iter().map(|s| (exact(*s) + prefix).div_ceil(4) * 5).sum(),
    };
    (n.div_ceil(4) * 4) as f64
}

/// Every row of a catalog relation, the named columns of each.
fn catalog_rows(file: &Image, page_size: usize, name: &str, columns: &[&str], mut each: impl FnMut(&[Option<&fire_crab_ods::Value>])) -> Option<()> {
    use fire_crab_ods::{decode_record, relation_data_pages, DataPage};
    let rel = resolve_relation(file, page_size, name)?;
    let formats = system_relation_formats(file, page_size, name)?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n)?;
    let cols = relation_columns(file, page_size, name);
    let at: Vec<usize> = columns.iter().map(|n| cols.iter().find(|c| c.name == *n).map(|c| c.field_id as usize)).collect::<Option<_>>()?;
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for no in relation_data_pages(file, page_size, rel) {
        let Some(page) = fire_crab_ods::page_at(file, page_size, no).and_then(DataPage::decode) else { continue };
        for r in page.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let v = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            each(&at.iter().map(|k| v.get(*k)).collect::<Vec<_>>());
        }
    }
    Some(())
}

/// RDB$INDICES' active rows of a table: name, id, whether one has a source.
fn index_rows(file: &Image, page_size: usize, table: &str) -> Result<Vec<(String, i64, bool)>, String> {
    use fire_crab_ods::Value;
    let mut out = Vec::new();
    let columns = ["RDB$INDEX_NAME", "RDB$RELATION_NAME", "RDB$INDEX_ID", "RDB$INDEX_INACTIVE", "RDB$EXPRESSION_BLR", "RDB$CONDITION_BLR"];
    catalog_rows(file, page_size, "RDB$INDICES", &columns, |v| {
        let [Some(Value::Text(n)), Some(Value::Text(t)), Some(Value::Int(i)), off, expr, cond] = v else { return };
        if t.trim_end() == table && !matches!(off, Some(Value::Int(1))) {
            let has = |k: &Option<&Value>| matches!(k, Some(Value::Blob(..)));
            out.push((n.trim_end().to_string(), *i, has(expr) || has(cond)));
        }
    })
    .ok_or("no RDB$INDICES")?;
    Ok(out)
}

/// A table's computed columns, each with its source.
fn computed_columns(file: &Image, page_size: usize, table: &str) -> Vec<(String, String)> {
    fire_crab_ods::memo::memo(file, "opt::retrieval::computed", table, || {
        use fire_crab_ods::Value;
        let mut members: Vec<(String, String)> = Vec::new();
        catalog_rows(file, page_size, "RDB$RELATION_FIELDS", &["RDB$RELATION_NAME", "RDB$FIELD_NAME", "RDB$FIELD_SOURCE"], |v| {
            if let [Some(Value::Text(t)), Some(Value::Text(n)), Some(Value::Text(s))] = v {
                if t.trim_end() == table {
                    members.push((n.trim_end().to_string(), s.trim_end().to_string()));
                }
            }
        });
        let mut out = Vec::new();
        catalog_rows(file, page_size, "RDB$FIELDS", &["RDB$FIELD_NAME", "RDB$COMPUTED_SOURCE"], |v| {
            let [Some(Value::Text(n)), Some(Value::Blob(r, b))] = v else { return };
            for (column, _) in members.iter().filter(|(_, s)| s == n.trim_end()) {
                if let Some(text) = format::read_blob_content(file, page_size, *r, *b) {
                    out.push((column.clone(), String::from_utf8_lossy(&text).into_owned()));
                }
            }
        });
        out
    })
}

// ---------------------------------------------------------------------------
// the text of a WHERE

/// The names a statement's text may have for the table: itself, its alias, its
/// columns, and the computed ones with what they stand for.
pub struct Names {
    table: String,
    alias: Option<String>,
    columns: Vec<(String, u8)>,
    computed: Vec<(String, String)>,
}

#[derive(Clone, PartialEq, Debug)]
enum Tok {
    Word(String),
    Quoted(String),
    Text(String),
    Number(String),
    Sign(&'static str),
}

const SIGNS: [&str; 26] = ["<>", "!=", "^=", "~=", "<=", ">=", "!<", "!>", "^<", "^>", "||", "=", "<", ">", "(", ")", ",", "+", "-", "*", "/", ".", "?", "[", "]", ":"];

fn tokens(text: &str) -> Result<Vec<Tok>, String> {
    let b = text.as_bytes();
    let (mut i, mut out) = (0, Vec::new());
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_whitespace() {
            i += 1;
        } else if c == b'\'' || c == b'"' {
            let (start, mut s) = (i + 1, String::new());
            i = start;
            let mut from = start;
            loop {
                match b.get(i) {
                    None => return Err("unterminated text".into()),
                    Some(q) if *q == c => {
                        s.push_str(&text[from..i]);
                        if b.get(i + 1) != Some(&c) {
                            break;
                        }
                        from = i + 1;
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
            i += 1;
            out.push(if c == b'"' { Tok::Quoted(s) } else { Tok::Text(s) });
        } else if c.is_ascii_digit() || c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || matches!(b[i], b'+' | b'-') && matches!(b[i - 1], b'e' | b'E') && !text[start..i].starts_with("0x")) {
                i += 1;
            }
            out.push(Tok::Number(text[start..i].to_uppercase()));
        } else if c.is_ascii_alphabetic() || c == b'_' || c >= 0x80 {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'$') || b[i] >= 0x80) {
                i += 1;
            }
            out.push(Tok::Word(text[start..i].to_uppercase()));
        } else {
            let sign = SIGNS.iter().find(|s| text[i..].starts_with(**s)).ok_or_else(|| format!("unexpected {:?}", c as char))?;
            i += sign.len();
            out.push(Tok::Sign(sign));
        }
    }
    Ok(out)
}

struct Reader<'a> {
    toks: Vec<Tok>,
    at: usize,
    names: &'a Names,
    depth: usize,
}

impl Names {
    pub fn new(file: &Image, page_size: usize, table: &str, alias: Option<&str>) -> Result<Names, String> {
        let rel = resolve_relation(file, page_size, table).ok_or_else(|| format!("no table {table}"))?;
        let formats = match system_relation_formats(file, page_size, table) {
            Some(f) if rel < 128 => f,
            _ => format::relation_formats(file, page_size, rel),
        };
        let descs = formats.iter().max_by_key(|(n, _)| *n).map(|(_, d)| d.clone()).unwrap_or_default();
        let columns: Vec<(String, u8)> = relation_columns(file, page_size, table)
            .into_iter()
            .map(|c| (c.name, descs.get(c.field_id as usize).map_or(0, |d| d.dtype)))
            .collect();
        let computed = if rel < 128 { Vec::new() } else { computed_columns(file, page_size, table) };
        Ok(Names { table: table.to_string(), alias: alias.map(str::to_string), columns, computed })
    }

    fn reader(&self, text: &str) -> Result<Reader<'_>, String> {
        Ok(Reader { toks: tokens(text)?, at: 0, names: self, depth: 0 })
    }

    pub fn value(&self, text: &str) -> Result<Val, String> {
        let mut r = self.reader(text)?;
        let v = r.value()?;
        r.end()?;
        Ok(v)
    }

    pub fn conjuncts(&self, text: &str) -> Result<Vec<Bool>, String> {
        let mut r = self.reader(text)?;
        let b = r.or()?;
        r.end()?;
        Ok(distribute(decompose(b)))
    }

    /// The key of an ORDER BY: a column, or an expression.
    pub fn key(&self, text: &str) -> Result<(Val, bool, Option<bool>), String> {
        let mut r = self.reader(text)?;
        let v = r.value()?;
        let desc = r.word("DESC") || r.word("DESCENDING");
        if !desc {
            let _ = r.word("ASC") || r.word("ASCENDING");
        }
        let nulls = match r.word("NULLS") {
            true if r.word("FIRST") => Some(true),
            true if r.word("LAST") => Some(false),
            true => return Err("NULLS".into()),
            false => None,
        };
        r.end()?;
        Ok((v, desc, nulls))
    }

    fn dtype(&self, column: &str) -> u8 {
        self.columns.iter().find(|(n, _)| n == column).map_or(0, |(_, d)| *d)
    }
}

impl Reader<'_> {
    fn end(&self) -> Result<(), String> {
        match self.toks.get(self.at) {
            None => Ok(()),
            Some(t) => Err(format!("unexpected {t:?}")),
        }
    }

    fn sign(&mut self, s: &str) -> bool {
        let is = matches!(self.toks.get(self.at), Some(Tok::Sign(x)) if *x == s);
        self.at += is as usize;
        is
    }

    fn word(&mut self, w: &str) -> bool {
        let is = matches!(self.toks.get(self.at), Some(Tok::Word(x)) if x == w);
        self.at += is as usize;
        is
    }

    fn or(&mut self) -> Result<Bool, String> {
        let mut l = self.and()?;
        while self.word("OR") {
            l = Bool::Or(Box::new(l), Box::new(self.and()?));
        }
        Ok(l)
    }

    fn and(&mut self) -> Result<Bool, String> {
        let mut l = self.not()?;
        while self.word("AND") {
            l = Bool::And(Box::new(l), Box::new(self.not()?));
        }
        Ok(l)
    }

    fn not(&mut self) -> Result<Bool, String> {
        if self.word("NOT") {
            return Ok(negated(self.not()?));
        }
        self.depth += 1;
        if self.depth > 200 {
            return Err("nested too deep".into());
        }
        // a parenthesis of a boolean, or else of a value
        let at = self.at;
        if self.sign("(") {
            if let Ok(b) = self.or() {
                let op = |r: &Self| matches!(r.toks.get(r.at), Some(Tok::Sign(s)) if *s != ")" && *s != ",") || matches!(r.toks.get(r.at), Some(Tok::Word(w)) if !matches!(w.as_str(), "AND" | "OR"));
                if self.sign(")") && !op(self) {
                    self.depth -= 1;
                    return Ok(b);
                }
            }
            self.at = at;
        }
        let p = self.predicate();
        self.depth -= 1;
        p
    }

    fn predicate(&mut self) -> Result<Bool, String> {
        let l = self.value()?;
        let op = match self.toks.get(self.at) {
            Some(Tok::Sign(s)) => match *s {
                "=" => Op::Eq,
                "<>" | "!=" | "^=" | "~=" => Op::Ne,
                "<" => Op::Lt,
                ">" => Op::Gt,
                "<=" | "!>" | "^>" => Op::Le,
                ">=" | "!<" | "^<" => Op::Ge,
                _ => return Ok(truth(l)),
            },
            Some(Tok::Word(_)) => {
                let not = self.word("NOT");
                let b = self.worded(l)?;
                return Ok(if not { negated(b) } else { b });
            }
            _ => return Ok(truth(l)),
        };
        self.at += 1;
        if ["ANY", "SOME", "ALL"].iter().any(|w| matches!(self.toks.get(self.at), Some(Tok::Word(x)) if x == w)) {
            return Err("a quantified comparison".into());
        }
        Ok(Bool::Cmp(op, l, self.value()?))
    }

    /// The predicates whose operator is a word.
    fn worded(&mut self, l: Val) -> Result<Bool, String> {
        if self.word("BETWEEN") {
            let lo = self.value()?;
            if !self.word("AND") {
                return Err("BETWEEN without AND".into());
            }
            return Ok(Bool::Between(l, lo, self.value()?));
        }
        if self.word("IN") {
            if !self.sign("(") {
                return Err("IN without a list".into());
            }
            let mut list = vec![self.value()?];
            while self.sign(",") {
                list.push(self.value()?);
            }
            if !self.sign(")") {
                return Err("IN without an end".into());
            }
            // items that are columns are comparisons of their own
            // (InListBoolNode::decompose); one value is a comparison
            let (of, mut values): (Vec<Val>, Vec<Val>) = list.into_iter().partition(|v| v.refers);
            let mut out = of.into_iter().map(|v| Bool::Cmp(Op::Eq, l.clone(), v)).reduce(|a, b| Bool::Or(Box::new(a), Box::new(b)));
            if !values.is_empty() {
                let rest = if values.len() == 1 { Bool::Cmp(Op::Eq, l, values.remove(0)) } else { Bool::List(l, values) };
                out = Some(match out {
                    Some(o) => Bool::Or(Box::new(o), Box::new(rest)),
                    None => rest,
                });
            }
            return out.ok_or_else(|| "an empty list".into());
        }
        if self.word("LIKE") {
            let p = self.value()?;
            if self.word("ESCAPE") {
                let e = self.value()?;
                let plain = Val { text: format!("{} ESCAPE {}", p.text, e.text), ..p };
                return Ok(Bool::Cmp(Op::Like, l, plain));
            }
            return Ok(Bool::Cmp(Op::Like, l, p));
        }
        if self.word("SIMILAR") {
            self.word("TO");
            let p = self.value()?;
            if self.word("ESCAPE") {
                return Err("SIMILAR TO with ESCAPE".into());
            }
            return Ok(Bool::Cmp(Op::Similar, l, p));
        }
        if self.word("CONTAINING") {
            return Ok(Bool::Cmp(Op::Containing, l, self.value()?));
        }
        if self.word("STARTING") {
            self.word("WITH");
            return Ok(Bool::Cmp(Op::Starting, l, self.value()?));
        }
        if self.word("IS") {
            let not = self.word("NOT");
            let b = if self.word("NULL") || self.word("UNKNOWN") {
                Bool::Missing(l)
            } else if self.word("DISTINCT") {
                self.word("FROM");
                // (IS DISTINCT FROM is the negation)
                let e = Bool::Cmp(Op::Equiv, l, self.value()?);
                return Ok(if not { e } else { negated(e) });
            } else if self.word("TRUE") {
                // (never unknown: ComparativeBoolNode blr_equiv)
                Bool::Cmp(Op::Equiv, l, value_of("TRUE"))
            } else if self.word("FALSE") {
                Bool::Cmp(Op::Equiv, l, value_of("FALSE"))
            } else {
                return Err("IS what".into());
            };
            return Ok(if not { negated(b) } else { b });
        }
        Ok(truth(l))
    }

    fn value(&mut self) -> Result<Val, String> {
        self.chain(&["||"], |r| r.chain(&["+", "-"], |r| r.chain(&["*", "/"], |r| r.unary())))
    }

    fn chain(&mut self, signs: &[&str], next: impl Fn(&mut Self) -> Result<Val, String>) -> Result<Val, String> {
        let mut l = next(self)?;
        while let Some(s) = signs.iter().find(|s| matches!(self.toks.get(self.at), Some(Tok::Sign(x)) if x == *s)) {
            self.at += 1;
            let mut r = next(self)?;
            // (either order of a sum or a product is the same)
            if matches!(*s, "+" | "*") && r.text < l.text {
                (l, r) = (r, l);
            }
            l = Val { text: format!("({} {s} {})", l.text, r.text), refers: l.refers || r.refers, field: false, plain: false, kind: Kind::Other };
        }
        Ok(l)
    }

    fn unary(&mut self) -> Result<Val, String> {
        if self.sign("-") {
            let v = self.unary()?;
            return Ok(Val { text: format!("-{}", v.text), field: false, ..v });
        }
        self.sign("+");
        let v = self.primary()?;
        if !self.word("COLLATE") {
            return Ok(v);
        }
        match self.toks.get(self.at).cloned() {
            Some(Tok::Word(c) | Tok::Quoted(c)) => {
                self.at += 1;
                Ok(Val { text: format!("{} COLLATE {c}", v.text), refers: v.refers, field: false, plain: false, kind: Kind::Other })
            }
            _ => Err("COLLATE what".into()),
        }
    }

    fn primary(&mut self) -> Result<Val, String> {
        let t = self.toks.get(self.at).cloned().ok_or("unexpected end")?;
        self.at += 1;
        let plain = |text: String, kind: Kind| Val { text, refers: false, field: false, plain: true, kind };
        match t {
            Tok::Text(s) => Ok(plain(format!("'{s}'"), Kind::Text(s))),
            Tok::Number(s) => Ok(plain(s, Kind::Number)),
            Tok::Sign("?") => Ok(plain("?".into(), Kind::Other)),
            Tok::Sign("(") => {
                if matches!(self.toks.get(self.at), Some(Tok::Word(w)) if w == "SELECT") {
                    return Err("a subquery".into());
                }
                let v = self.value()?;
                if !self.sign(")") {
                    return Err("a list in parentheses".into());
                }
                Ok(v)
            }
            Tok::Quoted(n) => self.name(n, true),
            Tok::Word(w) if w == "CASE" => self.seq("CASE", &["END"]),
            // a typed literal
            Tok::Word(w) if matches!(w.as_str(), "DATE" | "TIME" | "TIMESTAMP") && matches!(self.toks.get(self.at), Some(Tok::Text(_))) => {
                let Some(Tok::Text(s)) = self.toks.get(self.at).cloned() else { return Err("a literal".into()) };
                self.at += 1;
                Ok(plain(format!("{w} '{s}'"), Kind::Other))
            }
            Tok::Word(w) if matches!(w.as_str(), "SELECT" | "EXISTS" | "SINGULAR" | "UNIQUE") => Err("a subquery".into()),
            Tok::Word(w) => self.name(w, false),
            Tok::Sign(s) => Err(format!("unexpected {s}")),
        }
    }

    fn name(&mut self, w: String, quoted: bool) -> Result<Val, String> {
        if !quoted && self.sign("(") {
            return self.seq(&format!("{w}("), &[")"]);
        }
        let mut column = w;
        if self.sign(".") {
            let known = self.names.alias.as_ref().unwrap_or(&self.names.table);
            if *known != column {
                return Err(format!("another stream's {column}"));
            }
            column = match self.toks.get(self.at) {
                Some(Tok::Word(c) | Tok::Quoted(c)) => c.clone(),
                _ => return Err("a name without an end".into()),
            };
            self.at += 1;
        }
        if let Some((_, source)) = self.names.computed.iter().find(|(n, _)| *n == column) {
            if self.depth > 190 {
                return Err("computed by itself".into());
            }
            let mut r = self.names.reader(source)?;
            r.depth = self.depth + 20;
            let v = r.value()?;
            r.end()?;
            // (cast to the column's type, FieldNode::pass1)
            return Ok(Val { text: format!("\u{1}{}\u{2}{column}", v.text), refers: v.refers, field: false, plain: false, kind: Kind::Other });
        }
        if column == DB_KEY {
            return Ok(Val { text: column, refers: true, field: false, plain: false, kind: Kind::Other });
        }
        if self.names.columns.iter().any(|(n, _)| *n == column) {
            return Ok(Val { text: column, refers: true, field: true, plain: false, kind: Kind::Other });
        }
        if quoted {
            return Err(format!("no column {column}"));
        }
        Ok(value_of(&column))
    }

    /// The inside of a function's parentheses or of a CASE, token by token
    /// where it is no value.
    fn seq(&mut self, head: &str, ends: &[&str]) -> Result<Val, String> {
        let (mut text, mut refers) = (head.to_string(), false);
        loop {
            match self.toks.get(self.at).cloned() {
                None => return Err("no end".into()),
                Some(Tok::Word(w)) if ends.contains(&w.as_str()) => {
                    self.at += 1;
                    break;
                }
                Some(Tok::Sign(")")) if ends.contains(&")") => {
                    self.at += 1;
                    break;
                }
                Some(Tok::Sign(s)) if !matches!(s, "(" | "-" | "+" | "?") => {
                    self.at += 1;
                    text.push_str(s);
                }
                Some(Tok::Word(w)) if matches!(w.as_str(), "AS" | "FROM" | "FOR" | "WHEN" | "THEN" | "ELSE" | "IN" | "AND" | "OR" | "NOT" | "IS" | "NULL" | "TO" | "BOTH" | "LEADING" | "TRAILING" | "PLACING" | "BETWEEN" | "LIKE") => {
                    self.at += 1;
                    text.push_str(&format!(" {w} "));
                }
                _ => {
                    let v = self.value()?;
                    refers |= v.refers;
                    text.push_str(&format!(" {} ", v.text));
                }
            }
        }
        text.push_str(ends[0]);
        Ok(Val { text, refers, field: false, plain: false, kind: Kind::Other })
    }
}

fn value_of(text: &str) -> Val {
    Val { text: text.to_string(), refers: false, field: false, plain: matches!(text, "TRUE" | "FALSE"), kind: Kind::Other }
}

/// A value that stands for a boolean: `<value> = TRUE`.
fn truth(v: Val) -> Bool {
    Bool::Cmp(Op::Eq, v, value_of("TRUE"))
}

/// NotBoolNode::process: the comparison turned, the others under a NOT.
fn negated(b: Bool) -> Bool {
    match b {
        Bool::And(a, b) => Bool::Or(Box::new(negated(*a)), Box::new(negated(*b))),
        Bool::Or(a, b) => Bool::And(Box::new(negated(*a)), Box::new(negated(*b))),
        Bool::Not(a) => *a,
        Bool::Between(v, lo, hi) => Bool::Or(Box::new(Bool::Cmp(Op::Lt, v.clone(), lo)), Box::new(Bool::Cmp(Op::Gt, v, hi))),
        Bool::Cmp(op, l, r) => {
            let turned = match op {
                Op::Eq => Op::Ne,
                Op::Ne => Op::Eq,
                Op::Gt => Op::Le,
                Op::Ge => Op::Lt,
                Op::Lt => Op::Ge,
                Op::Le => Op::Gt,
                _ => return Bool::Not(Box::new(Bool::Cmp(op, l, r))),
            };
            Bool::Cmp(turned, l, r)
        }
        b => Bool::Not(Box::new(b)),
    }
}

/// Optimizer::decomposeBoolean.
fn decompose(b: Bool) -> Vec<Bool> {
    let ands = |v: Vec<Bool>| v.into_iter().rev().reduce(|r, l| Bool::And(Box::new(l), Box::new(r)));
    match b {
        Bool::And(l, r) => {
            let mut v = decompose(*l);
            v.extend(decompose(*r));
            v
        }
        Bool::Or(l, r) => match (ands(decompose(*l)), ands(decompose(*r))) {
            (Some(l), Some(r)) => vec![Bool::Or(Box::new(l), Box::new(r))],
            _ => Vec::new(),
        },
        Bool::Between(v, lo, hi) => vec![Bool::Cmp(Op::Ge, v.clone(), lo), Bool::Cmp(Op::Le, v, hi)],
        Bool::Cmp(op @ (Op::Like | Op::Similar), l, r) => {
            let head = match &r.kind {
                Kind::Text(p) => pattern_head(op, p, &r.text),
                _ => None,
            };
            match head {
                Some(h) => vec![Bool::Cmp(Op::Starting, l.clone(), Val { text: format!("'{h}'"), refers: false, field: false, plain: true, kind: Kind::Text(h) }), Bool::Cmp(op, l, r)],
                None => vec![Bool::Cmp(op, l, r)],
            }
        }
        // (one spelling of the truth of a boolean)
        Bool::Cmp(op @ (Op::Eq | Op::Ne), l, r) if r.text == "TRUE" || r.text == "FALSE" || l.text == "TRUE" || l.text == "FALSE" => {
            let (v, t) = if r.text == "TRUE" || r.text == "FALSE" { (l, r) } else { (r, l) };
            let is = (t.text == "TRUE") == (op == Op::Eq);
            vec![Bool::Cmp(Op::Eq, v, value_of(if is { "TRUE" } else { "FALSE" }))]
        }
        b => vec![b],
    }
}

/// The same boolean, an equality either way round (sameAs).
fn same(a: &Bool, b: &Bool) -> bool {
    match (a, b) {
        (Bool::And(a, b), Bool::And(x, y)) | (Bool::Or(a, b), Bool::Or(x, y)) => same(a, x) && same(b, y),
        (Bool::Not(a), Bool::Not(x)) => same(a, x),
        (Bool::Cmp(op @ (Op::Eq | Op::Equiv | Op::Ne), a, b), Bool::Cmp(o, x, y)) if op == o => a == x && b == y || a == y && b == x,
        _ => a == b,
    }
}

/// Optimizer::distributeEqualities: what holds for a column holds for those
/// equal to it. The stacks are read from their tops, as the engine's.
fn distribute(mut stack: Vec<Bool>) -> Vec<Bool> {
    let limit = stack.len().max(256);
    if stack.len() > 1024 {
        return stack;
    }
    let add = |v: Val, class: &mut Vec<Val>| {
        if !class.contains(&v) {
            class.push(v);
        }
    };
    let mut classes: Vec<Vec<Val>> = Vec::new();
    for b in stack.iter().rev() {
        let Bool::Cmp(Op::Eq, l, r) = b else { continue };
        if !l.field || !r.field {
            continue;
        }
        match classes.iter_mut().find(|c| c.contains(l) || c.contains(r)) {
            Some(c) if c.contains(l) => add(r.clone(), c),
            Some(c) => c.push(l.clone()),
            None => classes.push(vec![l.clone(), r.clone()]),
        }
    }
    for k in 0..classes.len() {
        for j in k + 1..classes.len() {
            if classes[k].iter().any(|v| classes[j].contains(v)) {
                while let Some(v) = classes[j].pop() {
                    add(v, &mut classes[k]);
                }
            }
        }
    }
    let mut count = 0;
    let mut inject = |b: Bool, stack: &mut Vec<Bool>| {
        if count < limit && !stack.iter().any(|s| same(s, &b)) {
            stack.push(b);
            count += 1;
        }
    };
    for c in classes.iter().filter(|c| c.len() > 2) {
        for o in (0..c.len()).rev() {
            for i in (0..o).rev() {
                inject(Bool::Cmp(Op::Eq, c[o].clone(), c[i].clone()), &mut stack);
            }
        }
    }
    let plain = |v: &Val| !v.field && v.plain;
    for b in stack.clone().iter().rev() {
        let (field, with): (&Val, Box<dyn Fn(&Val) -> Bool>) = match b {
            Bool::Cmp(op, l, r) if !matches!(op, Op::Ne | Op::Equiv | Op::Starting) => {
                let op = *op;
                match (l.field, r.field) {
                    (true, _) if plain(r) => (l, Box::new(move |v| Bool::Cmp(op, v.clone(), r.clone()))),
                    (false, true) if plain(l) => (r, Box::new(move |v| Bool::Cmp(op, l.clone(), v.clone()))),
                    _ => continue,
                }
            }
            Bool::List(l, v) if l.field && v.iter().all(plain) => (l, Box::new(move |f| Bool::List(f.clone(), v.clone()))),
            _ => continue,
        };
        if let Some(c) = classes.iter().find(|c| c.contains(field)) {
            for v in c.iter().rev().filter(|v| *v != field) {
                inject(with(v), &mut stack);
            }
        }
    }
    stack
}

/// What a pattern starts with, if that is anything (optimizeLikeSimilar).
fn pattern_head(op: Op, pattern: &str, text: &str) -> Option<String> {
    let escape = text.split(" ESCAPE '").nth(1).and_then(|e| e.chars().next());
    let first = pattern.chars().next();
    if op == Op::Like {
        if first != escape && matches!(first, Some('%' | '_')) {
            return None;
        }
        let (mut head, mut it) = (String::new(), pattern.chars());
        while let Some(c) = it.next() {
            if Some(c) == escape {
                match it.next() {
                    Some(c) => head.push(c),
                    None => break,
                }
            } else if matches!(c, '%' | '_') {
                break;
            } else {
                head.push(c);
            }
        }
        return Some(head);
    }
    // an alternative anywhere leaves nothing sure
    if pattern.contains('|') {
        return None;
    }
    let special = |c: char| "%_[](){}*+?-^|".contains(c);
    let mut head: String = pattern.chars().take_while(|c| !special(*c)).collect();
    // (the last one may be repeated, or not be there)
    if matches!(pattern[head.len()..].chars().next(), Some('*' | '?' | '{' | '+')) {
        head.pop();
    }
    (!head.is_empty()).then_some(head)
}

/// Optimizer::getSelectivity.
pub fn selectivity(b: &Bool) -> f64 {
    let f = match b {
        Bool::Not(b) => MAXIMUM_SELECTIVITY - selectivity(b),
        Bool::And(l, r) => selectivity(l) * selectivity(r),
        Bool::Or(l, r) => {
            let (l, r) = (selectivity(l), selectivity(r));
            l + r - l * r
        }
        Bool::List(_, l) => EQUALITY * l.len() as f64,
        Bool::Missing(_) => EQUALITY,
        Bool::Between(..) => BETWEEN,
        Bool::Cmp(op, ..) => match op {
            Op::Eq | Op::Equiv => EQUALITY,
            Op::Gt | Op::Ge => GREATER,
            Op::Lt | Op::Le => LESS,
            Op::Starting => STARTING,
            _ => OTHER,
        },
        Bool::Other(_) => OTHER,
    };
    if f == 0.0 { DEFAULT_SELECTIVITY } else { f.min(MAXIMUM_SELECTIVITY) }
}

// ---------------------------------------------------------------------------
// the retrieval

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scan {
    None,
    Equal,
    Equivalent,
    Between,
    Less,
    Greater,
    Starting,
    Missing,
    List(usize),
}

#[derive(Clone, Debug)]
struct Segment {
    scan: Scan,
    matches: Vec<usize>,
    scope: u32,
}

#[derive(Clone, Debug)]
struct Scratch {
    index: usize,
    cardinality: f64,
    fraction: f64,
    candidate: bool,
    lower: usize,
    upper: usize,
    segments: Vec<Segment>,
    matches: Vec<usize>,
}

/// An InversionCandidate. A boolean is known by its number.
#[derive(Clone, Debug)]
struct Candidate {
    selectivity: f64,
    cost: f64,
    unmatched: usize,
    matched: usize,
    indexes: usize,
    boolean: Option<usize>,
    condition: bool,
    /// the scans, as the plan lists them
    inversion: Vec<String>,
    scratch: Option<usize>,
    used: bool,
    unique: bool,
    matches: Vec<usize>,
}

impl Candidate {
    fn new() -> Candidate {
        Candidate {
            selectivity: MAXIMUM_SELECTIVITY,
            cost: 0.0,
            unmatched: MAX_INDEX_SEGMENTS + 1,
            matched: 0,
            indexes: 0,
            boolean: None,
            condition: false,
            inversion: Vec::new(),
            scratch: None,
            used: false,
            unique: false,
            matches: Vec::new(),
        }
    }
}

fn join(into: &mut Vec<usize>, from: &[usize]) {
    for m in from {
        if !into.contains(m) {
            into.push(*m);
        }
    }
}

/// One read of a table: how ordered, and by which scans.
#[derive(Clone, Debug, PartialEq)]
pub struct Read {
    pub navigation: Option<String>,
    pub inversion: Vec<String>,
}

pub struct Retrieval<'a> {
    pub names: &'a Names,
    pub indexes: &'a [Index],
    pub cardinality: f64,
    pub page_size: usize,
    pub conjuncts: &'a [Bool],
    /// the ORDER BY's keys: the value, descending, NULLS FIRST or LAST
    pub sort: &'a [(Val, bool, Option<bool>)],
    /// the sort is that of a GROUP BY (or a DISTINCT)
    pub sort_unique: bool,
    pub first_rows: bool,
}

impl Retrieval<'_> {
    pub fn read(&self) -> Read {
        // every boolean there is, a number each: equal ones are one
        let mut all: Vec<Bool> = Vec::new();
        let mut scratches: Vec<Scratch> = Vec::new();
        for (n, i) in self.indexes.iter().enumerate() {
            let (mut fraction, mut matches) = (1.0, Vec::new());
            if let Some(cond) = &i.condition {
                match self.condition_holds(cond, &mut all) {
                    Some((f, m)) => (fraction, matches) = (f, m),
                    None => continue,
                }
            }
            let factor = if i.columns.len() == 1 { 0.5 } else { 0.7 };
            let pages = self.cardinality * fraction * (2.0 + i.key_length * factor) / (self.page_size as f64 - BTR_SIZE);
            scratches.push(Scratch {
                index: n,
                cardinality: pages.max(MINIMUM_CARDINALITY),
                fraction,
                candidate: false,
                lower: 0,
                upper: 0,
                segments: vec![Segment { scan: Scan::None, matches: Vec::new(), scope: 0 }; i.columns.len()],
                matches,
            });
        }
        let mut inversions = Vec::new();
        for c in self.conjuncts.iter().filter(|c| !matches!(c, Bool::Or(..))) {
            inversions.extend(self.match_on_indexes(&mut scratches, c, 1, &mut all));
        }
        self.candidates(&mut inversions, &mut scratches, 1);
        for c in self.conjuncts.iter().filter(|c| matches!(c, Bool::Or(..))) {
            if let Some(mut i) = self.match_on_indexes(&mut scratches, c, 1, &mut all) {
                i.boolean = Some(number(&mut all, c));
                inversions.push(i);
            }
        }
        let mut navigation = if self.sort.is_empty() { None } else { self.navigation(&inversions, &scratches) };
        let found = self.make_inversion(&mut inversions, navigation.as_ref(), &scratches);
        let mut inv = found.unwrap_or_else(Candidate::new);
        if let Some(n) = navigation.as_ref().filter(|n| !n.matches.is_empty()) {
            inv.unique |= n.unique;
            inv.selectivity *= n.selectivity;
            inv.indexes += n.indexes;
            join(&mut inv.matches, &n.matches);
        }
        inv.selectivity = inv.selectivity.min(MAXIMUM_SELECTIVITY);
        let match_selectivity = inv.selectivity;
        let filters: Vec<f64> = self.conjuncts.iter().filter(|c| !inv.matches.contains(&number(&mut all, c))).map(selectivity).collect();
        inv.selectivity *= crate::estimate_selectivity_raw(&filters, self.cardinality, inv.matches.len());
        if let Some(nav) = navigation.as_mut() {
            if !self.navigated(&inv, match_selectivity, nav, &scratches) {
                if !nav.matches.is_empty() {
                    let scan = self.scan_of(nav, &scratches);
                    inv.inversion.extend(scan);
                }
                navigation = None;
            }
        }
        Read { navigation: navigation.and_then(|n| n.scratch).map(|s| self.indexes[scratches[s].index].name.clone()), inversion: inv.inversion }
    }

    fn scan_of(&self, c: &Candidate, scratches: &[Scratch]) -> Vec<String> {
        match c.scratch {
            Some(s) if c.inversion.is_empty() => vec![self.indexes[scratches[s].index].name.clone()],
            _ => c.inversion.clone(),
        }
    }

    /// checkIndexCondition: the fraction of the rows the index has, and the
    /// conjuncts that say a row is one of them.
    fn condition_holds(&self, cond: &[Bool], all: &mut Vec<Bool>) -> Option<(f64, Vec<usize>)> {
        fn subset(b: &Bool, sub: &Bool) -> bool {
            if same(b, sub) {
                return true;
            }
            let Bool::Or(l, r) = b else { return false };
            if subset(l, sub) || subset(r, sub) {
                return true;
            }
            matches!(sub, Bool::Or(x, y) if subset(b, x) && subset(b, y))
        }
        let (mut fraction, mut matches) = (1.0, Vec::new());
        for c in cond {
            if let Some(m) = self.conjuncts.iter().find(|m| subset(c, m)) {
                matches.push(number(all, m));
            }
            if let Bool::Not(n) = c {
                if let Bool::Missing(v) = n.as_ref() {
                    let names = |m: &&Bool| matches!(m, Bool::Cmp(op, l, r) if *op != Op::Equiv && (l == v || r == v));
                    if let Some(m) = self.conjuncts.iter().find(names) {
                        matches.push(number(all, m));
                    }
                }
            }
            fraction *= selectivity(c);
        }
        (matches.len() >= cond.len()).then_some((fraction, matches))
    }

    fn match_on_indexes(&self, scratches: &mut [Scratch], b: &Bool, scope: u32, all: &mut Vec<Bool>) -> Option<Candidate> {
        match b {
            Bool::Or(l, r) => {
                let scope = scope + 1;
                let mut side = |b: &Bool| {
                    let mut own = scratches.to_vec();
                    let mut inversions: Vec<Candidate> = self.match_on_indexes(&mut own, b, scope, all).into_iter().collect();
                    if !matches!(b, Bool::Or(..)) {
                        self.candidates(&mut inversions, &mut own, scope);
                    }
                    self.make_inversion(&mut inversions, None, &own)
                };
                let (one, two) = (side(l), side(r));
                let good = |c: &Option<Candidate>| c.as_ref().is_some_and(|c| c.indexes > 0 || c.unique);
                if good(&one) && good(&two) {
                    let (one, two) = (one?, two?);
                    let mut c = Candidate::new();
                    c.inversion = one.inversion.into_iter().chain(two.inversion).collect();
                    c.selectivity = one.selectivity + two.selectivity - one.selectivity * two.selectivity;
                    c.cost = one.cost + two.cost;
                    c.indexes = one.indexes + two.indexes;
                    c.unmatched = 0;
                    c.matched = one.matched.min(two.matched);
                    c.condition = one.condition || two.condition;
                    c.matches = one.matches.into_iter().filter(|m| two.matches.contains(m)).collect();
                    return Some(c);
                }
                // one side alone, where the other can be asked before any row
                // is read
                for (c, other) in [(one, r), (two, l)] {
                    if let (Some(mut c), false) = (c, refers(other)) {
                        c.condition = true;
                        return Some(c);
                    }
                }
                None
            }
            Bool::And(l, r) => {
                let mut inversions: Vec<Candidate> = self.match_on_indexes(scratches, l, scope, all).into_iter().collect();
                inversions.extend(self.match_on_indexes(scratches, r, scope, all));
                self.make_inversion(&mut inversions, None, scratches)
            }
            _ => {
                let n = number(all, b);
                if let Some(c) = self.match_dbkey(b, n) {
                    return Some(c);
                }
                for s in scratches.iter_mut() {
                    self.match_boolean(s, b, n, scope);
                }
                None
            }
        }
    }

    /// matchDbKey: a record by its key is read as by a unique index.
    fn match_dbkey(&self, b: &Bool, n: usize) -> Option<Candidate> {
        let is = |v: &Val| v.text == DB_KEY;
        let equal = match b {
            Bool::Cmp(op @ (Op::Eq | Op::Equiv), l, r) if is(l) && !r.refers || is(r) && !l.refers => *op == Op::Eq || *op == Op::Equiv,
            Bool::Cmp(Op::Gt | Op::Ge | Op::Lt | Op::Le, l, r) if is(l) && !r.refers || is(r) && !l.refers => false,
            Bool::List(l, v) if is(l) && v.iter().all(|v| !v.refers) => true,
            _ => return None,
        };
        let mut c = Candidate::new();
        c.unmatched = 0;
        c.matched = 1;
        c.boolean = Some(n);
        c.matches.push(n);
        if !equal {
            // (a range of the pages, no index)
            c.selectivity = GREATER;
            return Some(c);
        }
        let one = 1.0 / self.cardinality;
        c.unique = matches!(b, Bool::Cmp(..));
        c.selectivity = match b {
            Bool::List(_, v) => (one * v.len() as f64).min(MAXIMUM_SELECTIVITY),
            _ => one,
        };
        c.inversion = vec![String::new()];
        Some(c)
    }

    /// Is this the index's expression, or the column of its segment?
    fn is_key(&self, i: &Index, v: &Val) -> bool {
        match &i.expression {
            // (the cast a computed column has over its source is looked through)
            Some(e) => *e == v.text || v.text.strip_prefix('\u{1}').and_then(|t| t.rsplit_once('\u{2}')).is_some_and(|(t, _)| t == e),
            None => v.field && i.columns.contains(&v.text),
        }
    }

    fn match_boolean(&self, s: &mut Scratch, b: &Bool, n: usize, scope: u32) {
        let i = &self.indexes[s.index];
        if i.condition.as_ref().is_some_and(|c| matches!(c.as_slice(), [c] if same(c, b))) {
            return;
        }
        let (key, scan) = match b {
            Bool::Cmp(op, l, r) => {
                let forward = self.is_key(i, l) && !r.refers;
                if !forward && (*op == Op::Starting || !self.is_key(i, r) || l.refers) {
                    return;
                }
                let (key, value) = if forward { (l, r) } else { (r, l) };
                if !self.comparable(key, value) {
                    return;
                }
                let scan = match op {
                    Op::Eq => Scan::Equal,
                    Op::Equiv => Scan::Equivalent,
                    Op::Gt | Op::Ge if forward => Scan::Greater,
                    Op::Lt | Op::Le if forward => Scan::Less,
                    Op::Gt | Op::Ge => Scan::Less,
                    Op::Lt | Op::Le => Scan::Greater,
                    // NOT of a boolean is an equality with the other
                    Op::Ne if self.names.dtype(&key.text) == format::dtype::BOOLEAN => Scan::Equal,
                    Op::Starting if value.kind != Kind::Text(String::new()) => Scan::Starting,
                    _ => return,
                };
                (key, scan)
            }
            Bool::List(l, v) if self.is_key(i, l) && v.iter().all(|v| self.comparable(l, v)) => (l, Scan::List(v.len())),
            Bool::Missing(l) if self.is_key(i, l) => (l, Scan::Missing),
            _ => return,
        };
        let at = if i.expression.is_some() { 0 } else { i.columns.iter().position(|c| *c == key.text).unwrap_or(0) };
        if scan == Scan::Starting && !i.text.get(at).is_some_and(|t| t.0) {
            return;
        }
        let seg = &mut s.segments[at];
        seg.matches.push(n);
        let exact = matches!(seg.scan, Scan::Equal | Scan::Equivalent);
        let fixed = exact || matches!(seg.scan, Scan::List(_));
        seg.scan = match scan {
            Scan::Equal => scan,
            Scan::Equivalent if seg.scan != Scan::Equal => scan,
            Scan::Greater if !fixed && seg.scan != Scan::Between => {
                if seg.scan == Scan::Less { Scan::Between } else { scan }
            }
            Scan::Less if !fixed && seg.scan != Scan::Between => {
                if seg.scan == Scan::Greater { Scan::Between } else { scan }
            }
            Scan::Starting | Scan::List(_) | Scan::Missing if !exact => scan,
            _ => seg.scan,
        };
        seg.scope = seg.scope.max(scope);
        s.candidate |= at == 0;
    }

    /// BTR_types_comparable, where both types are plain.
    fn comparable(&self, key: &Val, value: &Val) -> bool {
        use format::dtype;
        if !key.field {
            return true;
        }
        let text = matches!(self.names.dtype(&key.text), dtype::TEXT | dtype::VARYING);
        !(text && value.kind == Kind::Number)
    }

    /// getInversionCandidates.
    fn candidates(&self, inversions: &mut Vec<Candidate>, scratches: &mut [Scratch], scope: u32) {
        let least = (MAXIMUM_SELECTIVITY / self.cardinality).min(DEFAULT_SELECTIVITY);
        for (n, s) in scratches.iter_mut().enumerate() {
            let i = &self.indexes[s.index];
            (s.lower, s.upper) = (0, 0);
            if !s.candidate {
                if i.condition.is_some() {
                    let mut c = Candidate::new();
                    c.selectivity = s.fraction;
                    c.cost = DEFAULT_INDEX_COST + s.cardinality;
                    c.indexes = 1;
                    c.scratch = Some(n);
                    c.unmatched = s.segments.len();
                    c.matches = s.matches.clone();
                    inversions.push(c);
                }
                continue;
            }
            let mut matches = s.matches.clone();
            let (mut selectivity, mut unmatched) = (MAXIMUM_SELECTIVITY, MAX_INDEX_SEGMENTS + 1);
            let (mut unique, mut partial, mut list, mut most, mut in_scope) = (false, false, 0, MAXIMUM_SELECTIVITY, false);
            for (j, seg) in s.segments.iter().enumerate() {
                in_scope |= seg.scope == scope;
                let scan = seg.scan;
                let separate = i.text.get(j).is_some_and(|t| t.1);
                partial |= separate && scan != Scan::Missing && !i.unique || scan == Scan::Starting && i.text.get(j).is_some_and(|t| t.1 || t.2);
                let mut sel = i.selectivity.get(j).copied().unwrap_or(0.0);
                let assumed = sel <= 0.0;
                if assumed {
                    sel = (selectivity * DEFAULT_SELECTIVITY).max(least);
                }
                if let Scan::List(len) = scan {
                    if list > 0 {
                        break;
                    }
                    (list, most) = (len, selectivity);
                }
                let factor = match scan {
                    Scan::Equal | Scan::Equivalent | Scan::Missing | Scan::List(_) if !partial => {
                        s.lower += 1;
                        s.upper += 1;
                        unmatched = i.columns.len() - (j + 1);
                        matches.extend(&seg.matches);
                        selectivity = sel;
                        let once = scan == Scan::Equal && i.unique || matches!(scan, Scan::Equivalent | Scan::Missing) && i.primary;
                        if once && j + 1 == i.columns.len() {
                            unique = true;
                            if assumed {
                                selectivity = least;
                            }
                            break;
                        }
                        continue;
                    }
                    Scan::None => break,
                    Scan::Between => {
                        s.lower += 1;
                        s.upper += 1;
                        BETWEEN
                    }
                    Scan::Less => {
                        s.upper += 1;
                        LESS
                    }
                    Scan::Greater => {
                        s.lower += 1;
                        GREATER
                    }
                    _ => {
                        s.lower += 1;
                        s.upper += 1;
                        STARTING
                    }
                };
                // the last segment there is a use for
                selectivity = sel + (selectivity - sel) * factor;
                unmatched = i.columns.len() - j;
                matches.extend(&seg.matches);
                break;
            }
            if !in_scope {
                continue;
            }
            let mut c = Candidate::new();
            c.cost = DEFAULT_INDEX_COST + selectivity * s.cardinality;
            if list > 0 {
                selectivity = (selectivity * list as f64).min(most);
                let (roots, siblings) = (c.cost * list as f64, DEFAULT_INDEX_COST + s.cardinality * most * (list - 1) as f64 / (list + 1) as f64);
                c.cost = roots.min(siblings);
            }
            c.unique = unique;
            c.selectivity = s.fraction * selectivity;
            c.unmatched = unmatched;
            c.matched = s.lower.max(s.upper);
            c.indexes = 1;
            c.scratch = Some(n);
            c.matches = matches;
            inversions.push(c);
        }
    }

    /// Is the first the better one?
    fn better(&self, a: &Candidate, b: &Candidate, navigation: bool) -> bool {
        if a.unique != b.unique {
            return a.unique;
        }
        let cost = |c: &Candidate| c.cost + c.selectivity * self.cardinality;
        let (ca, cb) = (cost(a), cost(b));
        let ratio = if ca == 0.0 && cb == 0.0 { 1.0 } else if ca != 0.0 { cb / ca } else { 0.0 };
        if !(0.98..=1.02).contains(&ratio) {
            return ca < cb;
        }
        let mut diff = a.indexes as i64 - b.indexes as i64;
        if diff == 0 {
            diff = b.matched as i64 - a.matched as i64;
            if diff == 0 && !navigation {
                diff = a.unmatched as i64 - b.unmatched as i64;
                if diff == 0 && ca < cb {
                    return true;
                }
            }
        }
        diff < 0
    }

    fn make_inversion(&self, inversions: &mut [Candidate], navigation: Option<&Candidate>, scratches: &[Scratch]) -> Option<Candidate> {
        if inversions.is_empty() && navigation.is_none() {
            return None;
        }
        let card = self.cardinality;
        let small = card <= THRESHOLD_CARDINALITY;
        let (mut total_sel, mut total_cost) = (MAXIMUM_SELECTIVITY, 0.0);
        let mut previous = DEFAULT_INDEX_COST * 5.0 + card * 0.95;
        let least = 1.0 / card;
        let mut used = 0;
        let mut out: Option<Candidate> = None;
        // (the walked index is known by its scratch)
        for inv in inversions.iter_mut() {
            if navigation.is_some_and(|n| n.scratch.is_some() && n.scratch == inv.scratch) {
                inv.used = true;
            }
        }
        let mut matches: Vec<usize> = Vec::new();
        if let Some(n) = navigation {
            join(&mut matches, &n.matches);
            total_sel = n.selectivity;
            total_cost = n.cost;
            previous = total_cost + total_sel * card;
            used += (n.matched > 0) as u32;
        }
        'rounds: for _ in 0..inversions.len() {
            let mut best: Option<usize> = None;
            for k in 0..inversions.len() {
                if inversions[k].used {
                    continue;
                }
                let inv = &inversions[k];
                let of_walk = |m: &usize| navigation.is_some_and(|n| n.matches.contains(m));
                let (mut taken, mut by_walk) = (false, false);
                if let Some(m) = inv.matches.iter().find(|m| matches.contains(m)) {
                    taken = true;
                    by_walk = of_walk(m);
                }
                if let Some(m) = inv.boolean {
                    if matches.contains(&m) {
                        taken = true;
                        by_walk |= of_walk(&m);
                    } else if by_walk {
                        taken = false;
                    }
                }
                if taken {
                    if !by_walk {
                        let (m, b) = (inv.matches.clone(), inv.boolean);
                        join(&mut matches, &m);
                        join(&mut matches, b.as_slice());
                    }
                    inversions[k].used = true;
                    continue 'rounds;
                }
                match best {
                    None => best = Some(k),
                    Some(b) => {
                        if inversions[k].condition {
                            inversions[k].used = true;
                            continue 'rounds;
                        }
                        if inversions[b].condition {
                            inversions[b].used = true;
                            continue 'rounds;
                        }
                        if self.better(&inversions[k], &inversions[b], false) {
                            best = Some(k);
                        }
                    }
                }
            }
            let Some(b) = best else { break };
            let mut sel = inversions[b].selectivity;
            for _ in 0..used {
                sel = sel.sqrt();
            }
            let new_sel = sel * total_sel;
            let new_cost = total_cost + inversions[b].cost;
            let whole = new_sel * card + new_cost;
            if !(small || used == 0 || whole < previous && total_sel > least) {
                break;
            }
            inversions[b].used = true;
            used += 1;
            (previous, total_cost, total_sel) = (whole, new_cost, new_sel);
            let c = &inversions[b];
            let scan = self.scan_of(c, scratches);
            let mut add: Vec<usize> = c.matches.clone();
            join(&mut add, c.boolean.as_slice());
            match &mut out {
                None => {
                    let mut first = Candidate { inversion: scan, unmatched: 0, boolean: None, scratch: None, used: false, matches: Vec::new(), ..c.clone() };
                    join(&mut first.matches, &add);
                    out = Some(first);
                }
                Some(o) if !c.condition => {
                    o.inversion.extend(scan);
                    o.unique |= c.unique;
                    o.selectivity = total_sel;
                    o.cost += c.cost;
                    o.indexes += c.indexes;
                    o.matched = o.matched.max(c.matched);
                    join(&mut o.matches, &add);
                }
                _ => {}
            }
            if let Some(o) = &out {
                join(&mut matches, &o.matches);
                if o.unique {
                    break;
                }
            }
        }
        out
    }

    /// analyzeNavigation: the index whose walk gives the order.
    fn navigation(&self, inversions: &[Candidate], scratches: &[Scratch]) -> Option<Candidate> {
        let mut best: Option<Candidate> = None;
        for (n, s) in scratches.iter().enumerate() {
            let i = &self.indexes[s.index];
            if self.sort.len() > i.columns.len() || i.expression.is_some() && self.sort.len() != 1 {
                continue;
            }
            let equal = s.segments[..s.lower.min(s.upper)].iter().filter(|g| matches!(g.scan, Scan::Equal | Scan::Equivalent | Scan::Missing)).count();
            let mut at = 0;
            let usable = self.sort.iter().all(|(key, desc, nulls)| {
                // what the WHERE has equal to the key is as good
                let mut nodes = vec![key];
                for c in self.conjuncts {
                    if let Bool::Cmp(Op::Eq | Op::Equiv, l, r) = c {
                        if l == key {
                            nodes.push(r);
                        }
                        if r == key {
                            nodes.push(l);
                        }
                    }
                }
                let found = nodes.into_iter().any(|node| {
                    if i.expression.is_some() {
                        if !self.is_key(i, node) {
                            return false;
                        }
                    } else if !node.field {
                        return false;
                    } else {
                        while at < i.columns.len() && i.columns[at] != node.text && at < equal {
                            at += 1;
                        }
                        if i.columns.get(at) != Some(&node.text) {
                            return false;
                        }
                    }
                    if !self.sort_unique && *desc != i.descending || *nulls == Some(true) && *desc || *nulls == Some(false) && !*desc {
                        return false;
                    }
                    let (_, separate, unsorted) = i.text.get(at).copied().unwrap_or_default();
                    !(i.unique && unsorted || !i.unique && self.sort_unique && separate)
                });
                at += 1;
                found
            });
            if !usable {
                continue;
            }
            let own = inversions.iter().find(|c| c.scratch == Some(n));
            if let (Some(c), false) = (own, self.first_rows) {
                if inversions.iter().any(|o| o.scratch != Some(n) && o.matches.iter().any(|m| c.matches.contains(m)) && self.better(o, c, true)) {
                    continue;
                }
            }
            let c = own.cloned().unwrap_or_else(|| {
                let mut c = Candidate::new();
                c.cost = DEFAULT_INDEX_COST + s.cardinality;
                c.indexes = 1;
                c.scratch = Some(n);
                c.unmatched = s.segments.len();
                c
            });
            if best.as_ref().is_none_or(|b| self.better(&c, b, false)) {
                best = Some(c);
            }
        }
        best
    }

    /// applyNavigation: is the walk better than a sort?
    fn navigated(&self, c: &Candidate, match_selectivity: f64, nav: &mut Candidate, scratches: &[Scratch]) -> bool {
        let card = self.cardinality;
        if card <= MINIMUM_CARDINALITY && c.inversion.is_empty() || self.first_rows && c.selectivity == MAXIMUM_SELECTIVITY {
            return true;
        }
        let rows = card * c.selectivity;
        let sort = rows + rows * rows.log2() * 0.1;
        let bare = nav.matches.is_empty();
        let mut walk = if bare { nav.cost } else { 0.0 } + card * match_selectivity * nav.selectivity;
        if self.first_rows {
            walk = if bare { DEFAULT_INDEX_COST } else { 0.0 };
            let pages = nav.scratch.map_or(MINIMUM_CARDINALITY, |s| scratches[s].cardinality);
            walk += pages * (MAXIMUM_SELECTIVITY / c.selectivity / card) * nav.selectivity;
        }
        sort >= walk
    }
}

fn number(all: &mut Vec<Bool>, b: &Bool) -> usize {
    all.iter().position(|x| same(x, b)).unwrap_or_else(|| {
        all.push(b.clone());
        all.len() - 1
    })
}

fn refers(b: &Bool) -> bool {
    match b {
        Bool::And(l, r) | Bool::Or(l, r) => refers(l) || refers(r),
        Bool::Not(b) => refers(b),
        Bool::Cmp(_, l, r) => l.refers || r.refers,
        Bool::Between(a, b, c) => a.refers || b.refers || c.refers,
        Bool::List(l, v) => l.refers || v.iter().any(|v| v.refers),
        Bool::Missing(v) => v.refers,
        Bool::Other(_) => true,
    }
}

/// What a select from one table reads: its WHERE, its ORDER BY (or the keys of
/// its GROUP BY), as texts. `only`: the indexes there may be.
#[allow(clippy::too_many_arguments)]
pub fn read_of(file: &Image, page_size: usize, table: &str, alias: Option<&str>, wher: Option<&str>, order: Option<&[&str]>, grouped: bool, first_rows: bool, only: Option<&[String]>) -> Result<Read, String> {
    let names = Names::new(file, page_size, table, alias)?;
    let conjuncts = wher.map(|w| names.conjuncts(w)).transpose()?.unwrap_or_default();
    let sort = order.unwrap_or_default().iter().map(|k| names.key(k)).collect::<Result<Vec<_>, _>>()?;
    let mut indexes = indexes(file, page_size, table)?;
    // (the indexes a PLAN of the statement names)
    if let Some(only) = only {
        indexes.retain(|i| only.contains(&i.name));
    }
    let sort = if only.is_some() { Vec::new() } else { sort };
    let cardinality = crate::cardinality(file, page_size, table)?;
    Ok(Retrieval { names: &names, indexes: &indexes, cardinality, page_size, conjuncts: &conjuncts, sort: &sort, sort_unique: grouped, first_rows }.read())
}
