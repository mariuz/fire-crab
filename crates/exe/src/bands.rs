//! What an index is read by: the part ("band") of its keys a condition names.
//!
//! An index of any number of columns, or of an expression, serves by the
//! equalities on its first segments and by what the next one is held to - a
//! range, a text's beginning. The records a band names are only candidates:
//! the whole condition is evaluated on each, so a band may hold more than it
//! needs to and must never hold less. Of several indexes the one whose
//! statistics promise the fewest records is read, and the two sides of an OR
//! each by their own.

use super::*;
use fire_crab_ods::{btr, btw, format::dtype};

/// A part of one index, as [btr::lookup_range] walks it.
pub(crate) struct Band {
    index: u8,
    descending: bool,
    from: btw::Bound,
    to: btw::Bound,
}

/// The bands that hold every record of a condition (none: no record is it).
pub(crate) struct Found {
    bands: Vec<Band>,
    /// the part of the relation they hold, as the statistics have it
    share: f64,
    /// whether a value is looked up, not a range read
    pub(crate) keyed: bool,
}

struct Index {
    id: u8,
    descending: bool,
    unique: bool,
    /// field and key type of each segment
    segments: Vec<(usize, u16)>,
    shares: Vec<f64>,
    /// an expression's index: the expression, over context 0
    of: Option<String>,
}

/// One side of a comparison, as an index may be over it.
struct Operand<'e> {
    field: Option<usize>,
    expr: &'e Expr,
}

fn operand<'e>(asked: &Asked<'_>, expr: &'e Expr) -> Operand<'e> {
    let field = match expr {
        Expr::Field(c, f) if *c == asked.context => asked.table.fids.get(f.trim_end()).copied(),
        _ => None,
    };
    Operand { field, expr }
}

enum Test<'e> {
    Is(&'e Expr),
    Null,
    /// a bound, and whether it is in the range
    From(&'e Expr, bool),
    To(&'e Expr, bool),
    Starts(&'e Expr),
    In(&'e [Expr]),
}

/// A value as a segment's key is made of it.
enum Key {
    Value(Value),
    /// no record has it
    Nowhere,
    /// not one to read the index by
    Other,
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Equal,
    From,
    To,
}

pub(crate) struct Asked<'t> {
    pub(crate) rel: u16,
    pub(crate) name: &'t str,
    pub(crate) context: u8,
    pub(crate) table: &'t Table,
    /// is the expression a value while this relation is read?
    pub(crate) value: &'t dyn Fn(&Expr) -> bool,
}

/// An expression with the relation's own context written as 0. (A literal's
/// quotes are escaped where it is printed: none reads like a field.)
fn spelled(e: &Expr, context: u8) -> String {
    format!("{e:?}").replace(&format!("Field({context}, \""), "Field(0, \"")
}

/// The expression an index is over, as [spelled] has it.
fn expression_of(file: &fire_crab_ods::Image, page_size: usize, relation: &str, id: u8) -> Option<String> {
    let relation = relation.rsplit('.').next().unwrap_or(relation).trim_matches('"').trim_end().to_string();
    fire_crab_ods::memo::memo(file, "exe::index_expression", &format!("{relation}\u{1f}{id}"), || {
        let rows = catalog_rows(file, page_size, "RDB$INDICES", &[("RDB$RELATION_NAME", &relation)], &["RDB$INDEX_ID", "RDB$EXPRESSION_BLR"]);
        let mut of_it = rows.into_iter().filter(|r| matches!(r.first(), Some(Value::Int(n)) if *n == id as i64 + 1));
        // (tables of one name in two schemas: which is this one's?)
        let (Some(row), None) = (of_it.next(), of_it.next()) else { return None };
        let Some(Value::Blob(rel, rec)) = row.get(1) else { return None };
        Some(spelled(&parse_value_blr(&read_blob_content(file, page_size, *rel, *rec)?).ok()?, 0))
    })
}

/// A number at a column's scale - for a bound, the next one on its side that
/// leaves no record out.
fn at_scale(raw: i128, from: i8, to: i8, side: Side) -> Key {
    let shift = from as i32 - to as i32;
    let Some(pow) = 10i128.checked_pow(shift.unsigned_abs()) else { return Key::Other };
    if shift >= 0 {
        return raw.checked_mul(pow).map_or(Key::Other, |r| Key::Value(mk_num(r, to)));
    }
    let (q, r) = (raw.div_euclid(pow), raw.rem_euclid(pow));
    match side {
        _ if r == 0 => Key::Value(mk_num(q, to)),
        Side::Equal => Key::Nowhere,
        Side::From => Key::Value(mk_num(q, to)),
        Side::To => Key::Value(mk_num(q + 1, to)),
    }
}

fn is_text_key(itype: u16) -> bool {
    matches!(itype, btw::IDX_STRING | btw::IDX_METADATA) || btw::intl_binary_charset(itype).is_some()
}

/// Only what is keyed as its own bytes whatever the character set is, and
/// nothing below the blank: the comparison fills up with blanks.
fn plain_text(s: &str) -> bool {
    s.bytes().all(|b| (b' '..0x7F).contains(&b))
}

/// `v` as the key of a segment of `itype` over a column `d` (None: over an
/// expression, whose keys say their own scale).
fn key_of(v: Value, d: Option<&fire_crab_ods::Descriptor>, itype: u16, side: Side) -> Key {
    if matches!(v, Value::Null) {
        return Key::Nowhere;
    }
    let exact = d.is_none_or(|d| matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::INT128));
    match itype {
        _ if is_text_key(itype) => match v {
            Value::Text(s) if plain_text(&s) => Key::Value(Value::Text(s)),
            _ => Key::Other,
        },
        btw::IDX_NUMERIC | btw::IDX_NUMERIC2 | btw::IDX_BCD if exact => match (num_parts(&v), d) {
            (Some((raw, sc)), Some(d)) => at_scale(raw, sc, d.scale, side),
            // (a double's key is the nearest one: an expression's own may be another)
            (Some(_), None) if itype == btw::IDX_NUMERIC2 => Key::Value(v),
            (Some((_, 0)), None) if itype == btw::IDX_NUMERIC => Key::Value(v),
            _ => Key::Other,
        },
        btw::IDX_NUMERIC if d.is_some_and(|d| d.dtype == dtype::DOUBLE) => match v {
            Value::Double(x) if x.is_finite() && x != 0.0 => Key::Value(v),
            Value::Int(n) if n != 0 && n.unsigned_abs() < 1 << 53 => Key::Value(Value::Double(n as f64)),
            _ => Key::Other,
        },
        btw::IDX_SQL_DATE if matches!(v, Value::Date(_)) => Key::Value(v),
        btw::IDX_SQL_TIME if matches!(v, Value::Time(_)) => Key::Value(v),
        btw::IDX_TIMESTAMP => match v {
            Value::Timestamp(..) => Key::Value(v),
            Value::Date(d) => Key::Value(Value::Timestamp(d, 0)),
            _ => Key::Other,
        },
        btw::IDX_BOOLEAN if matches!(v, Value::Bool(_)) => Key::Value(v),
        _ => Key::Other,
    }
}

/// Does a cast in it name a collation of its own?
fn collated(e: &Expr) -> bool {
    match e {
        Expr::Cast(slot, inner) => slot.ttype >> 8 != 0 && matches!(slot.dtype, blr::DT_TEXT2 | blr::DT_VARYING2) || collated(inner),
        _ => false,
    }
}

impl<'a> Exec<'a> {
    /// The indexes of a relation a condition may be looked up in.
    fn indexes_of(&mut self, asked: &Asked<'_>) -> Result<Vec<Index>, String> {
        let Some(irt) = btr::find_index_root(self.file, self.page_size, asked.rel) else { return Ok(Vec::new()) };
        let tips = self.tip_chain()?;
        let mut out = Vec::new();
        for e in irt.live_entries().filter(|e| !e.is_dropping(Some(&tips))) {
            let n = e.key_count as usize;
            let Some((segs, flags)) = btw::index_segments(self.file, self.page_size, asked.rel, e.id, n) else { continue };
            if flags & btw::IRT_CONDITION != 0 || segs.is_empty() {
                continue;
            }
            let of = if flags & btw::IRT_EXPRESSION != 0 {
                let Some(of) = expression_of(self.file, self.page_size, asked.name, e.id) else { continue };
                Some(of)
            } else {
                None
            };
            let shares = btw::segment_selectivities(self.file, self.page_size, asked.rel, e.id, n).unwrap_or_default();
            out.push(Index {
                id: e.id,
                descending: flags & btw::IRT_DESCENDING != 0,
                unique: flags & btw::IRT_UNIQUE != 0,
                segments: segs.iter().map(|s| (s.0 as usize, s.1)).collect(),
                // (no statistics: as the engine, a tenth)
                shares: (0..n).map(|i| shares.get(i).copied().filter(|s| *s > 0.0).map_or(0.1, |s| s as f64)).collect(),
                of,
            });
        }
        Ok(out)
    }

    /// The bands `b` is read by, None where no index serves it; without
    /// `ranges`, only by a value its first segment equals.
    pub(crate) fn bands_of(&mut self, asked: &Asked<'_>, b: &Bool, ranges: bool) -> Result<Option<Found>, String> {
        let indexes = self.indexes_of(asked)?;
        if indexes.is_empty() {
            return Ok(None);
        }
        self.bands_by(asked, &indexes, b, ranges, &mut Vec::new())
    }

    fn bands_by(&mut self, asked: &Asked<'_>, indexes: &[Index], b: &Bool, ranges: bool, known: &mut Vec<(usize, Value)>) -> Result<Option<Found>, String> {
        let mut cs = Vec::new();
        conjuncts_of(Some(b), &mut cs);
        let mut tests: Vec<(Operand<'_>, Test<'_>)> = Vec::new();
        let own = |e: &Expr| !matches!(e, Expr::Literal(_) | Expr::Parameter(..) | Expr::Variable(_)) && !(asked.value)(e);
        let value = |e: &Expr| (asked.value)(e) && !collated(e);
        let mut best: Option<Found> = None;
        let mut keep = |found: Found| {
            if best.as_ref().is_none_or(|b| found.share < b.share) {
                best = Some(found);
            }
        };
        for c in cs {
            match c {
                Bool::Cmp(op, x, y) => {
                    let (e, v, op) = if own(x) && value(y) {
                        (x, y, *op)
                    } else if own(y) && value(x) {
                        let turned = match *op {
                            blr::LSS => blr::GTR,
                            blr::LEQ => blr::GEQ,
                            blr::GTR => blr::LSS,
                            blr::GEQ => blr::LEQ,
                            o => o,
                        };
                        (y, x, turned)
                    } else {
                        continue;
                    };
                    let test = match op {
                        blr::EQL => Test::Is(v),
                        blr::GTR | blr::GEQ => Test::From(v, op == blr::GEQ),
                        blr::LSS | blr::LEQ => Test::To(v, op == blr::LEQ),
                        _ => continue,
                    };
                    tests.push((operand(asked, e), test));
                }
                Bool::Between(e, lo, hi) if own(e) && value(lo) && value(hi) => {
                    tests.push((operand(asked, e), Test::From(lo, true)));
                    tests.push((operand(asked, e), Test::To(hi, true)));
                }
                Bool::Missing(e) if own(e) => tests.push((operand(asked, e), Test::Null)),
                Bool::Starting(e, v) | Bool::Like(e, v) if own(e) && value(v) => {
                    tests.push((operand(asked, e), Test::Starts(v)));
                }
                Bool::InList(e, list) if own(e) && list.iter().all(value) => tests.push((operand(asked, e), Test::In(list))),
                Bool::Or(x, y) => {
                    let Some(a) = self.bands_by(asked, indexes, x, ranges, known)? else { continue };
                    let Some(b) = self.bands_by(asked, indexes, y, ranges, known)? else { continue };
                    let mut bands = a.bands;
                    bands.extend(b.bands);
                    keep(Found { bands, share: a.share + b.share, keyed: a.keyed && b.keyed });
                }
                _ => {}
            }
        }
        let likes: Vec<*const Expr> = {
            let mut cs = Vec::new();
            conjuncts_of(Some(b), &mut cs);
            cs.iter().filter_map(|c| if let Bool::Like(_, v) = c { Some(v as *const Expr) } else { None }).collect()
        };
        for ix in indexes {
            let total = ix.segments.len();
            let mut equal: Vec<Value> = Vec::new();
            let (mut from, mut to) = (Value::Null, Value::Null);
            let (mut from_held, mut to_held) = (true, true);
            let mut starts: Option<String> = None;
            let mut list: Option<Vec<Value>> = None;
            let mut nowhere = false;
            'segments: for &(fid, itype) in &ix.segments {
                let d = if ix.of.is_some() { None } else { asked.table.descs.get(fid) };
                if ix.of.is_none() && d.is_none() {
                    break;
                }
                let mut of_it: Vec<&Test<'_>> = Vec::new();
                for (o, t) in &tests {
                    let it = match &ix.of {
                        Some(of) => spelled(o.expr, asked.context) == *of,
                        None => o.field == Some(fid),
                    };
                    if it {
                        of_it.push(t);
                    }
                }
                for t in &of_it {
                    match t {
                        Test::Is(e) => match key_of(self.value_once(e, known)?, d, itype, Side::Equal) {
                            Key::Value(v) => {
                                equal.push(v);
                                continue 'segments;
                            }
                            Key::Nowhere => {
                                nowhere = true;
                                break 'segments;
                            }
                            Key::Other => {}
                        },
                        Test::Null => {
                            equal.push(Value::Null);
                            continue 'segments;
                        }
                        _ => {}
                    }
                }
                // behind the equal ones: one more, held to less
                for t in &of_it {
                    match t {
                        Test::Starts(e) if is_text_key(itype) && starts.is_none() => {
                            let Value::Text(s) = self.value_once(e, known)? else { continue };
                            let s = if likes.contains(&(*e as *const Expr)) { s.split(['%', '_']).next().unwrap_or("").to_string() } else { s };
                            // (a key has no blanks at its end)
                            let s = s.trim_end_matches(' ');
                            if !s.is_empty() && plain_text(s) {
                                starts = Some(s.to_string());
                            }
                        }
                        Test::In(values) if equal.is_empty() && list.is_none() => {
                            let mut keys = Vec::new();
                            for e in *values {
                                match key_of(self.value_once(e, known)?, d, itype, Side::Equal) {
                                    Key::Value(v) => keys.push(v),
                                    Key::Nowhere => {}
                                    Key::Other => {
                                        keys.clear();
                                        break;
                                    }
                                }
                            }
                            if !keys.is_empty() {
                                list = Some(keys);
                            }
                        }
                        Test::From(e, holds) | Test::To(e, holds) => {
                            let side = if matches!(t, Test::From(..)) { Side::From } else { Side::To };
                            let (bound, held) = if side == Side::From { (&mut from, &mut from_held) } else { (&mut to, &mut to_held) };
                            let asked = self.value_once(e, known)?;
                            match key_of(asked.clone(), d, itype, side) {
                                Key::Value(v) => {
                                    // (a key that is not the value alone keeps its end: another may share it)
                                    let exact = matches!(itype, btw::IDX_SQL_DATE | btw::IDX_SQL_TIME)
                                        || d.is_some_and(|d| matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64)) && value_cmp(&asked, &v) == Some(std::cmp::Ordering::Equal);
                                    let holds = *holds || !exact;
                                    let tighter = match value_cmp(&v, bound) {
                                        Some(std::cmp::Ordering::Greater) => side == Side::From,
                                        Some(std::cmp::Ordering::Less) => side == Side::To,
                                        Some(std::cmp::Ordering::Equal) => !holds,
                                        None => false,
                                    };
                                    if matches!(bound, Value::Null) || tighter {
                                        (*bound, *held) = (v, holds);
                                    }
                                }
                                Key::Nowhere => {
                                    nowhere = true;
                                    break 'segments;
                                }
                                Key::Other => {}
                            }
                        }
                        _ => {}
                    }
                }
                break;
            }
            let n = equal.len();
            if nowhere {
                // (a value behind other segments says as much)
                return Ok(Some(Found { bands: Vec::new(), share: 0.0, keyed: true }));
            }
            let segment = |k: usize, value| {
                let (fid, itype) = ix.segments[k];
                let d = if ix.of.is_some() { None } else { asked.table.descs.get(fid) };
                // (an exact value goes by its own scale)
                let scale = d.map_or(num_parts_scale(value), |d| d.scale);
                btw::KeySeg { itype, value, scale, charset: 0 }
            };
            let band = |equal: &[btw::KeySeg<'_>], next: btw::Next<'_>| {
                let (from, to) = btw::key_band(equal, next, total, ix.descending, ix.unique)?;
                Some(Band { index: ix.id, descending: ix.descending, from, to })
            };
            if let Some(list) = list {
                let bands: Option<Vec<Band>> = list.iter().map(|v| band(&[segment(0, v)], btw::Next::Nothing)).collect();
                if let Some(bands) = bands {
                    keep(Found { share: ix.shares[0] * bands.len() as f64, bands, keyed: true });
                }
                continue;
            }
            let bounded = !(matches!(from, Value::Null) && matches!(to, Value::Null));
            if n == 0 && !(ranges && (bounded || starts.is_some())) {
                continue;
            }
            let segs: Vec<btw::KeySeg<'_>> = equal.iter().enumerate().map(|(k, v)| segment(k, v)).collect();
            let mut share = if n == 0 { 1.0 } else { ix.shares[n - 1] };
            if n == total && ix.unique && !equal.iter().any(|v| matches!(v, Value::Null)) {
                share = 0.0;
            }
            let next = if let Some(s) = &starts {
                share *= 0.05;
                btw::Next::Starts(s.as_bytes())
            } else if bounded {
                share *= if matches!(from, Value::Null) || matches!(to, Value::Null) { 0.3 } else { 0.1 };
                let like = if matches!(from, Value::Null) { &to } else { &from };
                let s = segment(n, like);
                btw::Next::Range { itype: s.itype, scale: s.scale, charset: 0, from: &from, to: &to, holds: (from_held, to_held) }
            } else {
                btw::Next::Nothing
            };
            if let Some(b) = band(&segs, next) {
                keep(Found { bands: vec![b], share, keyed: n > 0 });
            }
        }
        Ok(best)
    }

    /// A value the indexes are asked for, evaluated once for them all.
    fn value_once(&mut self, e: &Expr, known: &mut Vec<(usize, Value)>) -> Result<Value, String> {
        let at = e as *const Expr as usize;
        if let Some((_, v)) = known.iter().find(|(a, _)| *a == at) {
            return Ok(v.clone());
        }
        let v = self.eval(e)?;
        known.push((at, v.clone()));
        Ok(v)
    }

    /// The numbers of the records in the bands, None where one cannot be read.
    pub(crate) fn records_in(&self, rel: u16, found: &Found) -> Option<Vec<u64>> {
        let mut out = Vec::new();
        for b in &found.bands {
            let (from, to) = (b.from.as_ref().map(|(k, i)| (k.as_slice(), *i)), b.to.as_ref().map(|(k, i)| (k.as_slice(), *i)));
            btr::for_each_in_range(self.file, self.page_size, rel, b.index, from, to, b.descending, |_, recno| {
                out.push(recno);
                true
            })?;
        }
        out.sort_unstable();
        out.dedup();
        Some(out)
    }
}

fn num_parts_scale(v: &Value) -> i8 {
    num_parts(v).map_or(0, |(_, s)| s)
}
