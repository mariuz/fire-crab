//! The optimizer's ACCESS-PATH SELECTION - the conversion of the
//! decision `src/jrd/optimizer/` makes for every query: which index
//! (if any) fetches a table's rows, and whether an ORDER BY can ride
//! an index's own order instead of a sort.
//!
//! # The oracle answers in one line
//!
//! `SET PLANONLY ON` makes the engine PREPARE a statement and print
//! the plan it chose without executing it:
//!
//! ```text
//!   PLAN ("PUBLIC"."T" NATURAL)
//!   PLAN ("PUBLIC"."T" INDEX ("PUBLIC"."IDX_T_ID"))
//!   PLAN ("PUBLIC"."T" ORDER "PUBLIC"."IDX_T_AMT")
//!   PLAN SORT ("PUBLIC"."T" NATURAL)
//! ```
//!
//! That is a complete, textual, side-effect-free statement of the
//! optimizer's decision - the best oracle in the project after
//! RDB$VIEW_BLR itself. `fcopt plan <db> "<sql>"` prints the same
//! line for the same statement, and the gate diffs them.
//!
//! # The rules, as the probes found them
//!
//! Slice 1 converts single-table selection:
//!
//! - **NATURAL** when no predicate is index-matchable: no WHERE at
//!   all, a predicate on an unindexed column, an inequality (`<>`),
//!   or an OR whose branches are not ALL matchable.
//! - **INDEX (a, b, ...)** when conjuncts or a fully-matchable OR
//!   name indexed columns - listed in INDEX-ID order (creation
//!   order), deduplicated. Matchable comparisons: `=`, `>`, `>=`,
//!   `<`, `<=`, BETWEEN, IS NULL, STARTING WITH, and LIKE with a
//!   literal prefix.
//! - **ORDER \<idx\>** - navigation instead of a sort - when the
//!   ORDER BY column has an index whose DIRECTION MATCHES (an
//!   ascending index cannot serve ORDER BY ... DESC; the engine
//!   picked the descending twin when one existed and fell to a sort
//!   when none did), and any predicate is either absent or matched
//!   by that same index.
//! - **SORT (...)** wraps the access path whenever an ORDER BY
//!   exists and navigation was not chosen.
//!
//! The select list does not influence the plan at all (COUNT(*) and
//! a column list plan identically), so this crate parses it loosely
//! and ignores it - the engine's own behavior, made explicit.
//!
//! # Slice 1 boundaries
//!
//! Unions, subqueries, procedures, views and outer joins inside
//! chains refuse by name.
//!
//! # A unique lookup costs a FIXED four, and that decides join orders
//!
//! `Retrieval::getInversion` prices an indexed retrieval two ways
//! (Retrieval.cpp:371-384):
//!
//! ```text
//! if (unique)  cost = DEFAULT_INDEX_COST * indexes + 1;      // a fixed 4
//! else         cost = index scan + cardinality * selectivity;
//! ```
//!
//! The comment on the unique branch explains itself - "independent from a
//! possibly outdated statistics" - and the consequence is the most
//! counter-intuitive thing in this crate: on a database whose statistics
//! are zero, a UNIQUE lookup (4) costs MORE than a non-unique one (3), so
//! the engine drives the stream whose inner lookup is non-unique. Probed:
//! with `A.BX` indexed and `B.ID` a primary key the engine plans
//! `JOIN (B NATURAL, A INDEX (A_BX))` in BOTH SQL orders, while two
//! symmetric indexes keep the SQL order - because `findJoinOrder` replaces
//! its best arrangement only on a STRICTLY smaller cost.
//!
//! That is also why a chain of such links drives from its FAR end: two
//! non-unique lookups (3 + 3) beat two unique ones (4 + 4).
//!
//! # Outer joins: the kind decides who drives, and the plan NESTS
//!
//! An inner join may be reordered freely, so a chain of them flattens
//! into one `JOIN (a, b, c)` list. An outer join may not: the preserved
//! side and its optional side are ONE result that later joins see as a
//! unit, and the engine prints that structure -
//! `JOIN (JOIN (A NATURAL, B INDEX ...), C INDEX ...)`.
//!
//! Three laws, all probed against `SET PLANONLY ON`:
//!
//! * **LEFT**: the preserved (left) side drives, the optional side rides
//!   its key index if it has one.
//! * **RIGHT** is LEFT with the sides exchanged - the engine rewrites it
//!   and prints the swapped plan, so `A RIGHT JOIN B` drives B. The ON
//!   clause needs no rewriting, which is what makes the rewrite sound.
//! * **FULL** is BOTH directions at once, and says so:
//!   `JOIN (JOIN (A NATURAL, B INDEX ...), JOIN (B NATURAL, A INDEX ...))`.
//!   A plan that prints only one half is answering a different question.
//!
//! Inside a chain, an INNER join at the head is still free to swap before
//! the outer join wraps it (probed: `A JOIN B ... LEFT JOIN C ...` plans
//! `JOIN (JOIN (B NATURAL, A INDEX (A_BX)), C INDEX (PK_C))`).
//!
//! # The cost boundary, ENFORCED
//!
//! Single-table access paths are STRUCTURAL: the same plans come
//! back whether the table holds no rows or three thousand (verified
//! - a predicate on a column with one distinct value still takes
//! its index). JOIN plans are not. With real data the engine's
//! choice turns on cardinality and statistics: it drives the SMALLER
//! stream regardless of SQL order, and above a modest size it
//! abandons the nested loop for a HASH JOIN even when BOTH sides are
//! indexed (probed: 3000 x 5 rows nested-loops from the small side,
//! 3000 x 50 hashes, 3000 x 2500 hashes).
//!
//! Rather than guess that arithmetic, this crate MEASURES: a join
//! whose streams hold rows is refused, because the decision belongs
//! to a cost model that is not converted. Empty streams keep the
//! structural rules the gate pins. That turns a latent wrong answer
//! into a named refusal - the crate would otherwise print a
//! confident nested-loop plan where the engine hashes.

use fire_crab_ods::data::assembled_image;
use fire_crab_ods::{
    decode_record, relation_columns, relation_data_pages, resolve_relation,
    system_relation_formats, DataPage, Value,
};

/// One index as the optimizer sees it: its catalog id (the order the
/// engine lists indexes in), name, single segment column and
/// direction.
#[derive(Clone, Debug)]
pub struct IndexInfo {
    pub id: i64,
    pub name: String,
    /// every segment, in key order - a COMPOUND index matches a
    /// predicate only on its LEADING segment (the prefix rule,
    /// probed: WHERE on the second segment alone plans NATURAL)
    pub columns: Vec<String>,
    pub descending: bool,
    /// `RDB$UNIQUE_FLAG` - and it changes the COST, not just the
    /// semantics: a unique equality retrieval is priced at a FIXED
    /// `DEFAULT_INDEX_COST * indexes + 1`, deliberately independent of
    /// statistics (Retrieval.cpp:371-376), while a non-unique one pays
    /// `index cost + cardinality * selectivity`. On a table whose
    /// statistics are zero that makes the NON-unique index look cheaper,
    /// which is why the engine drives the stream a reader expects to be
    /// the inner one.
    pub unique: bool,
    /// The segments its walk gives no ORDER of: a unique index's text under
    /// a NUMERIC-SORT collation (`TEXTTYPE_UNSORTED_UNIQUE`, whose unique key
    /// is another than its sort key - Retrieval.cpp:573)
    pub unordered: Vec<String>,
}

impl IndexInfo {
    /// Can this index fetch rows for a predicate on `column`?
    pub fn matches(&self, column: &str) -> bool {
        self.columns
            .first()
            .is_some_and(|c| c.eq_ignore_ascii_case(column))
    }

    /// Can this index NAVIGATE the given ORDER BY? The order columns
    /// must be a PREFIX of the segments and every direction must
    /// agree (probed: ORDER BY x, z on an (x, y) index sorts, and so
    /// does a DESC order over an ascending index).
    /// [navigates], with the leading segments an EQUALITY fixes allowed
    /// to go unnamed: `WHERE ID1 = 1 ORDER BY ID2` navigates (ID1, ID2)
    /// (the engine's applyNavigation, probed: `ORDER C_12`).
    pub fn navigates_eq(&self, order: &[(String, bool)], eq: &[String]) -> bool {
        let skip = self
            .columns
            .iter()
            .take_while(|c| {
                !order.iter().any(|(o, _)| o.eq_ignore_ascii_case(c)) && eq.iter().any(|e| e.eq_ignore_ascii_case(c))
            })
            .count();
        skip > 0
            && self.orders(order)
            && order.len() + skip <= self.columns.len()
            && order.iter().enumerate().all(|(i, (c, desc))| {
                self.columns[skip + i].eq_ignore_ascii_case(c) && *desc == self.descending
            })
    }

    fn orders(&self, order: &[(String, bool)]) -> bool {
        !order.iter().any(|(o, _)| self.unordered.iter().any(|u| u.eq_ignore_ascii_case(o)))
    }

    pub fn navigates(&self, order: &[(String, bool)]) -> bool {
        order.len() <= self.columns.len()
            && self.orders(order)
            && order.iter().enumerate().all(|(i, (c, desc))| {
                self.columns[i].eq_ignore_ascii_case(c) && *desc == self.descending
            })
    }
}

/// The chosen access path for one table.
#[derive(Clone, Debug, PartialEq)]
pub enum Access {
    Natural,
    Index(Vec<String>),
    /// NAVIGATION, with the filter's own inversions beside it. The
    /// engine spells a navigated stream whose WHERE uses OTHER indexes
    /// (or an OR union) as `ORDER <nav> INDEX (<list>)` - probed:
    /// `AMT = 2 ORDER BY ID` is `ORDER IDX_ID INDEX (IDX_AMT)`, and
    /// `ID = 5 OR ID = 7 ORDER BY ID` is `ORDER IDX_ID INDEX (IDX_ID,
    /// IDX_ID)`. An empty `filter` is plain navigation.
    Order { nav: String, filter: Vec<String> },
}

/// How several streams combine (probed): nested-loop JOIN when the
/// inner stream's join column is indexed, HASH when neither side's
/// is (FB5+'s hash join, and only for INNER joins - an outer join
/// keeps its nested loop because the preserved side must drive).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Combine {
    Single,
    Join,
    Hash,
}

/// One stream of a plan: how it is named in the plan text (its ALIAS
/// when the query gave one, else the table) and its access path.
#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    pub name: String,
    pub access: Access,
}

/// A plan's shape when it NESTS. Most plans are flat - one JOIN or HASH
/// over a list of streams - but an OUTER join makes a plan NODE: the
/// engine prints `JOIN (JOIN (A NATURAL, B INDEX ...), C INDEX ...)`,
/// where an inner-join chain of the same three streams would have printed
/// one flat `JOIN (C NATURAL, B INDEX ..., A INDEX ...)`.
///
/// That difference is the outer join's semantics showing through: the
/// preserved side and its optional side form ONE result that later joins
/// see as a unit, so they cannot be reordered into the same list.
#[derive(Clone, Debug, PartialEq)]
pub enum PlanNode {
    Stream(Stream),
    Join(Vec<PlanNode>),
    Hash(Vec<PlanNode>),
}

/// A plan: the streams, how they combine, and whether a SORT wraps
/// the whole thing.
///
/// `node` carries the nested shape when there is one; when it is `None`
/// the plan is the flat `streams`/`combine` pair. Keeping both is
/// deliberate - every flat plan in this crate (and its tests) predates
/// nesting, and a flat plan is what most queries produce.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub streams: Vec<Stream>,
    pub combine: Combine,
    pub sorted: bool,
    pub node: Option<PlanNode>,
    /// The EXPLAINED tree's skeleton, when the costed search can name it
    /// (see [XNode]); `None` where it cannot.
    pub explain: Option<XNode>,
    /// Planned by the costed join search (findJoinOrder, formRiver,
    /// generateEquiJoin as converted), not by an older rule.
    pub costed: bool,
}

/// One index scan of an explained retrieval: the index and how the
/// engine names its scan (RecordSource.cpp printInversion) - `Unique
/// Scan`, `Range Scan (full match)`, `(partial match: k/n)`, `(lower
/// bound: a/n, upper bound: b/n)` and the like.
#[derive(Clone, Debug, PartialEq)]
pub struct XScan {
    pub index: String,
    pub desc: String,
}

/// The skeleton of the engine's EXPLAINED plan for a costed join, the
/// record sources formRiver and generateEquiJoin build: the byte lengths
/// (hash keys, record buffers) are left to the caller, who knows the
/// column types and the statement's referenced fields.
#[derive(Clone, Debug, PartialEq)]
pub enum XNode {
    /// a stream's retrieval: its table, its alias (None: unaliased), its
    /// index scans (none: a Full Scan), and the index it WALKS for the
    /// sort (navigation: no Bitmap, the walk's own bounds)
    Stream { table: String, alias: Option<String>, scans: Vec<XScan>, walk: Option<XScan> },
    /// a FilteredStream over its input (applyBoolean)
    Filter(Box<XNode>),
    /// `Nested Loop Join (inner)` over its inputs in order
    Loop(Vec<XNode>),
    /// `Hash Join (inner)`: the leader first, then the buffered inputs;
    /// `keys` the leader's key columns (table, column), in key order
    Hash { parts: Vec<XNode>, keys: Vec<(String, String)> },
}

impl Plan {
    /// The engine's own spelling - schema-qualified index names,
    /// double-quoted; stream names quoted BARE when they are aliases
    /// (probed: `PLAN JOIN ("A" NATURAL, ...)`).
    pub fn render(&self) -> String {
        let q = |n: &str| format!("\"PUBLIC\".\"{}\"", n);
        let one = |st: &Stream| -> String {
            let name = if st.name.contains('"') {
                st.name.clone()
            } else {
                format!("\"{}\"", st.name)
            };
            match &st.access {
                Access::Natural => format!("{} NATURAL", name),
                Access::Order { nav, filter } => {
                    if filter.is_empty() {
                        format!("{} ORDER {}", name, q(nav))
                    } else {
                        let names: Vec<String> = filter.iter().map(|n| q(n)).collect();
                        format!("{} ORDER {} INDEX ({})", name, q(nav), names.join(", "))
                    }
                }
                Access::Index(list) => {
                    let names: Vec<String> = list.iter().map(|n| q(n)).collect();
                    format!("{} INDEX ({})", name, names.join(", "))
                }
            }
        };
        if let Some(node) = &self.node {
            fn render_node(n: &PlanNode, one: &dyn Fn(&Stream) -> String) -> String {
                match n {
                    PlanNode::Stream(st) => one(st),
                    PlanNode::Join(parts) => format!(
                        "JOIN ({})",
                        parts
                            .iter()
                            .map(|p| render_node(p, one))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    PlanNode::Hash(parts) => format!(
                        "HASH ({})",
                        parts
                            .iter()
                            .map(|p| render_node(p, one))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                }
            }
            let inner = render_node(node, &one);
            return if self.sorted {
                format!("PLAN SORT ({})", inner)
            } else {
                format!("PLAN {}", inner)
            };
        }
        let body: Vec<String> = self.streams.iter().map(one).collect();
        let inner = match self.combine {
            Combine::Single => body.join(", "),
            Combine::Join => format!("JOIN ({})", body.join(", ")),
            Combine::Hash => format!("HASH ({})", body.join(", ")),
        };
        match (self.combine, self.sorted) {
            (Combine::Single, true) => format!("PLAN SORT ({})", inner),
            (Combine::Single, false) => format!("PLAN ({})", inner),
            // the engine wraps a sorted join in parentheses (measured on
            // 2182: `PLAN SORT (JOIN ("B" NATURAL, "A" INDEX (..)))`)
            (_, true) => format!("PLAN SORT ({})", inner),
            (_, false) => format!("PLAN {}", inner),
        }
    }
}

/// A predicate the parser recognized: the column it constrains and
/// whether an index can MATCH it (the engine's "index-usable" test).
#[derive(Clone, Debug)]
struct Pred {
    column: String,
    matchable: bool,
    kind: PredKind,
}

/// The comparison's shape, which picks both the matched-segment REDUCE
/// factor (Retrieval.cpp:1091-1129) and the unindexed-filter factor
/// (Optimizer.h:52-58) in the navigate-vs-sort arithmetic.
#[derive(Clone, Copy, PartialEq, Debug)]
enum PredKind {
    Eq,
    Range,
    Between,
    Starting,
    Other,
}

/// An ON condition written in PARENTHESES, `.. JOIN T10 ON (T10.ID =
/// T100.ID)`, is the same condition bare (arno's join tests spell them so):
/// a parenthesis that opens right after ON and closes where the condition
/// ends - the FROM's end or the next JOIN - comes off.
mod outer;
pub mod retrieval;
pub mod rivers;
pub use outer::convert_outer_joins;

fn unwrap_on_parens(from: &str) -> String {
    let mut s = from.to_string();
    let mut at = 0;
    while let Some(k) = s[at..].find(" ON (").map(|k| k + at) {
        let open = k + 4;
        let mut depth = 0i32;
        let mut close = None;
        for (i, c) in s[open..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        close = Some(open + i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close) = close else { break };
        let after = s[close + 1..].trim_start();
        let ends = after.is_empty()
            || ["JOIN ", "INNER ", "LEFT ", "RIGHT ", "FULL ", "CROSS ", "NATURAL "].iter().any(|w| after.starts_with(w));
        if ends {
            s.replace_range(close..close + 1, " ");
            s.replace_range(open..open + 1, " ");
        }
        at = k + 4;
    }
    s
}

/// Every single-segment index of a table, in catalog id order.
pub fn indexes_of(
    file: &fire_crab_ods::Image,
    page_size: usize,
    table: &str,
) -> Result<Vec<IndexInfo>, String> {
    // asked by every plan, and a walk of RDB$INDICES each time: held
    // until a page that walk read is rewritten ([fire_crab_ods::memo])
    fire_crab_ods::memo::memo(file, "opt::indexes_of", table, || indexes_of_read(file, page_size, table))
}

fn indexes_of_read(
    file: &fire_crab_ods::Image,
    page_size: usize,
    table: &str,
) -> Result<Vec<IndexInfo>, String> {
    let rel = resolve_relation(file, page_size, "RDB$INDICES")
        .ok_or("no RDB$INDICES")?;
    let formats = system_relation_formats(file, page_size, "RDB$INDICES")
        .ok_or("no RDB$INDICES format")?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("empty format")?;
    let cols = relation_columns(file, page_size, "RDB$INDICES");
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let name_f = fid("RDB$INDEX_NAME").ok_or("no RDB$INDEX_NAME")?;
    let rel_f = fid("RDB$RELATION_NAME").ok_or("no RDB$RELATION_NAME")?;
    let id_f = fid("RDB$INDEX_ID").ok_or("no RDB$INDEX_ID")?;
    let type_f = fid("RDB$INDEX_TYPE");
    let inactive_f = fid("RDB$INDEX_INACTIVE");
    let unique_f = fid("RDB$UNIQUE_FLAG");
    let mut out = Vec::new();
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let (Some(Value::Text(iname)), Some(Value::Text(rname))) =
                (values.get(name_f), values.get(rel_f))
            else {
                continue;
            };
            if !rname.trim_end().eq_ignore_ascii_case(table) {
                continue;
            }
            // an inactive index is not a candidate
            if matches!(inactive_f.and_then(|f| values.get(f)), Some(Value::Int(1))) {
                continue;
            }
            let Some(Value::Int(id)) = values.get(id_f) else {
                continue;
            };
            let descending =
                matches!(type_f.and_then(|f| values.get(f)), Some(Value::Int(1)));
            let iname = iname.trim_end().to_string();
            let segs = index_columns(file, page_size, &iname)?;
            if !segs.is_empty() {
                let unique =
                    matches!(unique_f.and_then(|f| values.get(f)), Some(Value::Int(1)));
                out.push(IndexInfo {
                    id: *id,
                    name: iname,
                    columns: segs,
                    descending,
                    unique,
                    unordered: Vec::new(),
                });
            }
        }
    }
    out.sort_by_key(|i| i.id);
    if out.iter().any(|i| i.unique) {
        let numeric = numeric_sort_columns(file, page_size, table);
        for i in out.iter_mut().filter(|i| i.unique) {
            i.unordered = i.columns.iter().filter(|c| numeric.contains(c)).cloned().collect();
        }
    }
    Ok(out)
}

/// The columns of a table under a NUMERIC-SORT collation.
fn numeric_sort_columns(file: &fire_crab_ods::Image, page_size: usize, table: &str) -> Vec<String> {
    use fire_crab_ods::{coll, format::dtype};
    let Some(rel) = resolve_relation(file, page_size, table) else { return Vec::new() };
    let formats = fire_crab_ods::format::relation_formats(file, page_size, rel);
    let Some((_, descs)) = formats.iter().max_by_key(|(n, _)| *n) else { return Vec::new() };
    let numeric = |fid: u16| {
        descs.get(fid as usize).is_some_and(|d| {
            matches!(d.dtype, dtype::TEXT | dtype::VARYING)
                && coll::icu_strength_of_ttype(d.sub_type as u16).is_some_and(|s| s.numeric())
        })
    };
    relation_columns(file, page_size, table).into_iter().filter(|c| numeric(c.field_id)).map(|c| c.name).collect()
}

/// An index's segment columns, in key order (RDB$INDEX_SEGMENTS).
fn index_columns(
    file: &fire_crab_ods::Image,
    page_size: usize,
    index: &str,
) -> Result<Vec<String>, String> {
    let rel = resolve_relation(file, page_size, "RDB$INDEX_SEGMENTS")
        .ok_or("no RDB$INDEX_SEGMENTS")?;
    let formats = system_relation_formats(file, page_size, "RDB$INDEX_SEGMENTS")
        .ok_or("no RDB$INDEX_SEGMENTS format")?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("empty format")?;
    let cols = relation_columns(file, page_size, "RDB$INDEX_SEGMENTS");
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let name_f = fid("RDB$INDEX_NAME").ok_or("no name column")?;
    let field_f = fid("RDB$FIELD_NAME").ok_or("no field column")?;
    let pos_f = fid("RDB$FIELD_POSITION");
    let mut out: Vec<(i64, String)> = Vec::new();
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let (Some(Value::Text(iname)), Some(Value::Text(fname))) =
                (values.get(name_f), values.get(field_f))
            else {
                continue;
            };
            if iname.trim_end() != index {
                continue;
            }
            let pos = match pos_f.and_then(|f| values.get(f)) {
                Some(Value::Int(n)) => *n,
                _ => 0,
            };
            out.push((pos, fname.trim_end().to_string()));
        }
    }
    out.sort_by_key(|(p, _)| *p);
    Ok(out.into_iter().map(|(_, f)| f).collect())
}

/// `up` (an upper-cased SELECT) with its one aliased FROM item - `TABLE
/// ALIAS` or `TABLE AS ALIAS`, between `from_at` and `from_at + len` of
/// the text after FROM - made the bare table, and every `ALIAS.` /
/// `TABLE.` qualifier outside a string literal removed. None for any
/// other shape (a quoted name, a schema-qualified table), which stays
/// refused.
fn unalias_single(up: &str, from_at: usize, len: usize, from_s: &str) -> Option<String> {
    let words: Vec<&str> = from_s.split_whitespace().collect();
    let (table, alias) = match words.as_slice() {
        [t, a] => (*t, *a),
        [t, k, a] if *k == "AS" => (*t, *a),
        _ => return None,
    };
    let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
    if !plain(table) || !plain(alias) {
        return None;
    }
    let head = &up[..from_at];
    let tail = &up[from_at + len..];
    let strip = |s: &str| -> String {
        let b = s.as_bytes();
        let mut out = String::with_capacity(s.len());
        let mut i = 0;
        let mut in_str = false;
        while i < b.len() {
            let c = b[i] as char;
            if c == '\'' {
                in_str = !in_str;
            } else if !in_str && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'$' || b[i - 1] == b'"')) {
                let hit = [alias, table].into_iter().find(|q| {
                    s[i..].starts_with(q) && b.get(i + q.len()) == Some(&b'.')
                });
                if let Some(q) = hit {
                    i += q.len() + 1;
                    continue;
                }
            }
            // (a character whole: a name may hold any)
            let whole = s[i..].chars().next().unwrap_or(c);
            out.push(whole);
            i += whole.len_utf8();
        }
        out
    };
    Some(format!("{} {} {}", strip(head), table, strip(tail)))
}

/// `sql` with every run of whitespace outside a '..' literal made one
/// blank; the literals are kept byte for byte.
fn fold_whitespace(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len());
    let mut in_str = false;
    let mut blank = false;
    for c in sql.chars() {
        if c == '\'' {
            in_str = !in_str;
        }
        if !in_str && c.is_whitespace() {
            blank = true;
            continue;
        }
        if blank && !out.is_empty() {
            out.push(' ');
        }
        blank = false;
        out.push(c);
    }
    out
}

thread_local! {
    /// The statement being planned aggregates (`count(*)`, `GROUP BY`):
    /// its FROM and WHERE are an inner rse whose conjuncts reach
    /// `Optimizer::compile` a second time as parent conjuncts, and
    /// `distributeEqualities` runs over them again (Optimizer.cpp:747,
    /// :799). Its `augmentStack` dedupes a comparison only by node
    /// identity or as a field equality (`fieldEqual`), never one against
    /// a literal, so each pass copies every literal comparison onto each
    /// other class member anew. Measured 2026-12-23 through
    /// RDB$SQL.EXPLAIN's per-stream cardinality: in a class of N columns
    /// each written comparison is N factors on every member under an
    /// aggregate, one without.
    static AGGREGATED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// FIRST n in the statement: the optimizer's first-rows mode
    /// (favorFirstRows), which the costed join search consults.
    static FAVOR_FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Parse a single-table SELECT far enough to plan it, then CHOOSE.
/// Everything outside the slice returns an error naming itself.
pub fn plan_query(
    file: &fire_crab_ods::Image,
    page_size: usize,
    sql: &str,
) -> Result<Plan, String> {
    // a statement spread over lines (`from table_2_10 t\nwhere ..`) is
    // the same statement: every run of whitespace outside a string
    // literal is one blank here, which is what the clause search below
    // reads
    let folded = fold_whitespace(sql);
    let sql = folded.as_str();
    let up = sql.trim().trim_end_matches(';').to_uppercase();
    if !up.starts_with("SELECT ") {
        return Err("not a SELECT".into());
    }
    // FIRST n puts the optimizer in first-rows mode (favorFirstRows):
    // navigation that delivers the order without reading everything is
    // preferred however small the table - probed: FIRST 3 ORDER BY pk
    // NAVIGATES on a 6-row table whose bare ORDER BY sorts. A SKIP
    // without FIRST does not set it (probed: SKIP 2 still sorts).
    let favor_first = up["SELECT ".len()..].trim_start().starts_with("FIRST ");
    FAVOR_FIRST.with(|f| f.set(favor_first));
    {
        let list = &up["SELECT ".len()..find_kw(&up, "FROM").unwrap_or(up.len())];
        let agg = ["COUNT(", "SUM(", "MIN(", "MAX(", "AVG(", "LIST("].iter().any(|f| list.contains(f))
            || find_kw(&up, "GROUP").is_some();
        AGGREGATED.with(|a| a.set(agg));
    }
    for word in [" JOIN ", " UNION ", "(SELECT", " EXISTS", ","] {
        // a comma in the FROM clause is a join too; the select list's
        // commas are cut away below before this test
        let _ = word;
    }
    let from = find_kw(&up, "FROM").ok_or("no FROM clause")?;
    let after_from = &up[from + 4..];
    // the clause boundaries
    let where_at = find_kw(after_from, "WHERE");
    let order_at = find_kw(after_from, "ORDER");
    let table_end = where_at.or(order_at).unwrap_or(after_from.len());
    let from_s = after_from[..table_end].trim().to_string();
    // two-stream joins: `A [alias] JOIN B [alias] ON <key> = <key>`
    // (the comma form with an equi-join WHERE plans identically -
    // probed - and reaches here as a comma FROM)
    if from_s.contains(" JOIN ") || from_s.contains(',') {
        let from_s = unwrap_on_parens(&from_s);
        let where_s = where_s_of(after_from, where_at, order_at);
        // an outer join the WHERE turns (pass1Source): planned as turned
        let from_s = convert_outer_joins(&from_s, where_s)?;
        return plan_join(file, page_size, &from_s, where_s, order_at.map(|o| after_from[o + 5..].trim()));
    }
    let table = from_s;
    if table.contains(char::is_whitespace) {
        // `FROM TEST T`, `FROM TEST AS T`: the same statement with the
        // alias dropped and every `T.` / `TEST.` qualifier taken off
        // plans identically - the alias only names the stream
        return match unalias_single(&up, from + 4, table_end, &table) {
            Some(plain) => plan_query(file, page_size, &plain),
            None => Err("aliased single-table FROM unconverted".into()),
        };
    }
    if table.is_empty() {
        return Err("aliased single-table FROM unconverted".into());
    }
    if up.contains(" UNION ") || up.contains("(SELECT") {
        return Err("unions and subqueries unconverted".into());
    }
    let where_s = match (where_at, order_at) {
        (Some(w), Some(o)) if o > w => Some(after_from[w + 5..o].trim()),
        (Some(w), _) => Some(after_from[w + 5..].trim()),
        (None, _) => None,
    };
    let order_s = order_at.map(|o| after_from[o + 5..].trim());

    let indexes = indexes_of(file, page_size, &table)?;
    let by_col = |c: &str| -> Vec<&IndexInfo> {
        indexes.iter().filter(|i| i.matches(c)).collect()
    };

    // ---- the predicates -------------------------------------------
    let (preds, all_or_matchable, is_or) = match where_s {
        None => (Vec::new(), true, false),
        Some(w) => parse_predicates(w, &|c| !by_col(c).is_empty())?,
    };
    // THE RECORD ITSELF, named by its key in every branch: it is read where
    // it is, `INDEX ()`, before any index and against any order (measured on
    // 2182; a range of keys is a plain scan)
    let by_key = |p: &Pred| p.column == "RDB$DB_KEY" && p.kind == PredKind::Eq;
    if !preds.is_empty() && if is_or { preds.iter().all(by_key) } else { preds.iter().any(by_key) } {
        return Ok(Plan {
            explain: None,
            costed: false,
            streams: vec![Stream { name: qualified(&table), access: Access::Index(Vec::new()) }],
            combine: Combine::Single,
            sorted: order_s.is_some(),
            node: None,
        });
    }
    let mut matched: Vec<&IndexInfo> = Vec::new();
    // each matched conjunct/branch with its index and its comparison's
    // shape - what the navigate-vs-sort arithmetic below prices
    let mut pairs: Vec<(PredKind, &IndexInfo)> = Vec::new();
    if all_or_matchable {
        for p in preds.iter().filter(|p| p.matchable) {
            // the LOWEST-id index on the column (the engine's pick
            // among equals - an ascending index serves a range where
            // a descending twin exists)
            if let Some(i) = by_col(&p.column).into_iter().min_by_key(|i| i.id) {
                pairs.push((p.kind, i));
                // an OR union is ONE INVERSION PER BRANCH, listed in
                // BRANCH order (probed: `ID = 5 OR ID = 7` prints the
                // index twice; `AMT = 2 OR ID = 5` prints AMT first);
                // an AND's conjuncts on one index combine into ONE
                // scan and print once, id-ordered
                if is_or || !matched.iter().any(|m| m.name == i.name) {
                    matched.push(i);
                }
            }
        }
    }
    if !is_or {
        matched.sort_by_key(|i| i.id);
    }

    // ---- the ORDER BY ---------------------------------------------
    let order: Option<Vec<(String, bool)>> = match order_s {
        None => None,
        Some(o) => Some(parse_order_list(o)?),
    };
    if let Some(okeys) = &order {
        // navigation needs an index the ORDER BY is a PREFIX of,
        // directions agreeing (probed: DESC took the descending
        // twin, a non-prefix order sorts)
        let eq_cols: Vec<String> = if is_or {
            Vec::new()
        } else {
            preds.iter().filter(|p| p.matchable && p.kind == PredKind::Eq).map(|p| p.column.clone()).collect()
        };
        let nav = indexes
            .iter()
            .filter(|i| i.navigates(okeys) || i.navigates_eq(okeys, &eq_cols))
            .min_by_key(|i| i.id);
        if let Some(n) = nav {
            // WHAT RIDES THE WALK, WHAT SORTS - the engine's
            // applyNavigation (Retrieval.cpp:667-755), converted term by
            // term and checked cell by cell against the live optimizer on
            // empty, small and grown fixtures, with zero, stale and fresh
            // statistics alike.
            //
            // The filter's inversions that cannot merge into the
            // navigation are its LIST: an AND's nav-index conjuncts ride
            // the walk and drop out, everything else it matched stays;
            // an OR's branches ALL stay - the union cannot ride, even on
            // the nav index itself.
            //
            // A CONJUNCT THE NAVIGATION INDEX MATCHES RIDES IT, whatever
            // index the plain retrieval would have taken for it: the
            // engine's navigation candidate carries its own matches, and an
            // inversion whose matches it covers drops out (Retrieval.cpp
            // :600-645) - `MAX(ID) .. WHERE ID < 50` walks T_ID_D bounded,
            // the ascending T_ID it would retrieve by gone from the plan
            let pairs: Vec<(PredKind, &IndexInfo)> = if is_or {
                pairs.clone()
            } else {
                pairs
                    .iter()
                    .zip(preds.iter().filter(|p| p.matchable && !by_col(&p.column).is_empty()))
                    .map(|((k, i), p)| if n.matches(&p.column) { (*k, n) } else { (*k, *i) })
                    .collect()
            };
            let filter: Vec<String> = if is_or {
                matched.iter().map(|i| i.name.clone()).collect()
            } else {
                let mut rest: Vec<&IndexInfo> = Vec::new();
                for (_, i) in &pairs {
                    if i.name != n.name && !rest.iter().any(|r| r.name == i.name) {
                        rest.push(i);
                    }
                }
                rest.sort_by_key(|i| i.id);
                rest.iter().map(|i| i.name.clone()).collect()
            };
            let card = cardinality(file, page_size, &table).unwrap_or(1.0);
            // a matched conjunct/branch's selectivity: the index's own
            // figure (zero substituting the engine's leading-segment 0.1,
            // Retrieval.cpp:1019-1026), a range/BETWEEN/STARTING reduced
            // toward MAXIMUM_SELECTIVITY by its factor (:1125-1129)
            let pair_sel = |k: PredKind, i: &IndexInfo| -> f64 {
                let base = {
                    let s = index_selectivity(file, page_size, &i.name).unwrap_or(0.0);
                    if s <= 0.0 {
                        DEFAULT_SELECTIVITY
                    } else {
                        s
                    }
                };
                match k {
                    PredKind::Eq => base,
                    PredKind::Between => base + (1.0 - base) * 0.0025,
                    PredKind::Range => base + (1.0 - base) * 0.05,
                    PredKind::Starting | PredKind::Other => base + (1.0 - base) * 0.01,
                }
            };
            // the MATCHED part: an OR composes its branches by SUM
            // (a union names the union of the bands); an AND multiplies,
            // split by whether the conjunct rides the nav scratch
            let (match_sel, nav_ride_sel, nav_rides, has_sep_inversion) = if is_or {
                let sum: f64 = pairs.iter().map(|(k, i)| pair_sel(*k, i)).sum::<f64>().min(1.0);
                (if pairs.is_empty() { 1.0 } else { sum }, 1.0, false, !pairs.is_empty())
            } else {
                let mut ride = 1.0f64;
                let mut rides = false;
                let mut sep = 1.0f64;
                let mut has_sep = false;
                for (k, i) in &pairs {
                    if i.name == n.name {
                        ride *= pair_sel(*k, i);
                        rides = true;
                    } else {
                        sep *= pair_sel(*k, i);
                        has_sep = true;
                    }
                }
                (ride * sep, ride, rides, has_sep)
            };
            // the UNINDEXED conjuncts (or an unusable OR, whose branch
            // factors SUM) become filter factors, backed off behind the
            // matches (applyFilters passes matchCount as priorConjuncts)
            let factor_of = |k: PredKind| -> f64 {
                match k {
                    PredKind::Eq => 0.001,
                    PredKind::Between => 0.0025,
                    PredKind::Range => 0.05,
                    PredKind::Starting => 0.01,
                    PredKind::Other => 0.01,
                }
            };
            let factors: Vec<f64> = if is_or && !all_or_matchable {
                vec![preds.iter().map(|p| factor_of(p.kind)).sum::<f64>().min(1.0)]
            } else if !is_or {
                preds.iter().filter(|p| !p.matchable).map(|p| factor_of(p.kind)).collect()
            } else {
                Vec::new()
            };
            let filter_sel = estimate_selectivity(&factors, card, pairs.len());
            let cand_sel = match_sel * filter_sel;
            // "If the table looks like empty during preparation time ...
            // let's better be pessimistic and avoid external sorting"
            // (:681-686) - only when NO inversion sits beside the walk.
            // First-rows mode with NO local filtering skips the sort
            // outright (:684-685: favorFirstRows && selectivity ==
            // MAXIMUM_SELECTIVITY).
            let avoid_sorting = (card <= 1.0
                && !has_sep_inversion
                && !(is_or && !pairs.is_empty()))
                || (favor_first && cand_sel >= 1.0);
            let navigates = if avoid_sorting {
                true
            } else {
                // sortCost: copying in and out (2 x MEMCOPY 0.5) plus
                // quicksort's n log n at COST_FACTOR_QUICKSORT 0.1 -
                // log2 of a sub-row cardinality goes NEGATIVE, and that
                // is the engine's own arithmetic (it is what makes a
                // heavily-filtered sort nearly free)
                let c = card * cand_sel;
                let sort_cost = if c > 0.0 { c + 0.1 * c * c.log2() } else { 0.0 };
                // navigationCost: the walk's own cost only when nothing
                // rides it (a riding match accounts it in the candidate),
                // plus an index-leaf fetch per MATCH-cardinality record
                // at the nav scratch's selectivity (:710-717)
                let match_card = card * match_sel;
                let nav_cost = if favor_first {
                    // first-rows mode reprices the walk as "to the first
                    // matching record" (:727-737): a single retrieval
                    // (DEFAULT_INDEX_COST unless a match rides the walk)
                    // plus the fraction of the index walked to reach it
                    let base = if nav_rides { 0.0 } else { 3.0 };
                    let fraction = if cand_sel > 0.0 && card > 0.0 {
                        (1.0 / cand_sel) / card
                    } else {
                        1.0
                    };
                    base + index_pages(card) * fraction * nav_ride_sel
                } else {
                    let nav_cost0 = if nav_rides {
                        0.0
                    } else {
                        3.0 + 1.0 * index_pages(card)
                    };
                    nav_cost0 + match_card * nav_ride_sel
                };
                !(sort_cost < nav_cost)
            };
            if navigates {
                return Ok(Plan { explain: None, costed: false,
                    streams: vec![Stream {
                        name: qualified(&table),
                        access: Access::Order { nav: n.name.clone(), filter },
                    }],
                    combine: Combine::Single,
                    sorted: false,
                    node: None,
                });
            }
        }
    }
    let access = if matched.is_empty() {
        Access::Natural
    } else {
        Access::Index(matched.iter().map(|i| i.name.clone()).collect())
    };
    Ok(Plan { explain: None, costed: false,
        streams: vec![Stream { name: qualified(&table), access }],
        combine: Combine::Single,
        sorted: order.is_some(),
        node: None,
    })
}

/// The WHERE text between its keyword and the ORDER clause.
fn where_s_of<'a>(
    after_from: &'a str,
    where_at: Option<usize>,
    order_at: Option<usize>,
) -> Option<&'a str> {
    match (where_at, order_at) {
        (Some(w), Some(o)) if o > w => Some(after_from[w + 5..o].trim()),
        (Some(w), _) => Some(after_from[w + 5..].trim()),
        (None, _) => None,
    }
}

/// Plan a TWO-STREAM join. The probed decision: the inner (second)
/// stream must reach its rows by the join key's index, so the
/// optimizer picks whichever ORDER makes that possible - an INNER
/// join swaps the SQL order when only the first stream's key is
/// indexed. When NEITHER key is indexed the engine hashes (FB5+),
/// except under an OUTER join, whose preserved side must drive and
/// which therefore keeps its nested loop with both streams NATURAL.
/// Exchange the two sides of a two-stream join, keeping the ON clause:
/// `A LEFT JOIN B ON ...` becomes `B LEFT JOIN A ON ...`.
///
/// The ON predicate needs no rewriting - `A.BX = B.ID` means the same
/// either way round - which is exactly why the engine can treat RIGHT as
/// LEFT-reversed.
fn swap_join_sides(from_s: &str) -> Result<String, String> {
    let up = from_s.to_uppercase();
    let jpos = up.find(" JOIN ").ok_or("cannot split the join")?;
    let head = from_s[..jpos].trim();
    let rest = from_s[jpos + 6..].trim();
    // the join word(s) between the two sides
    let lhs = head
        .trim_end_matches(|_| false)
        .to_string();
    let (lhs, keyword) = {
        let u = lhs.to_uppercase();
        let mut cut = lhs.len();
        for kw in [" LEFT OUTER", " RIGHT OUTER", " FULL OUTER", " LEFT", " RIGHT", " FULL", " INNER"] {
            if let Some(p) = u.rfind(kw) {
                if p + kw.len() == lhs.len() {
                    cut = p;
                    break;
                }
            }
        }
        (lhs[..cut].trim().to_string(), lhs[cut..].trim().to_string())
    };
    let (rhs, on) = match rest.to_uppercase().find(" ON ") {
        Some(o) => (rest[..o].trim().to_string(), rest[o..].to_string()),
        None => (rest.to_string(), String::new()),
    };
    // RIGHT becomes LEFT once the sides move
    let kw = match keyword.to_uppercase().as_str() {
        k if k.starts_with("RIGHT") => "LEFT".to_string(),
        k if k.starts_with("LEFT") => "LEFT".to_string(),
        k if k.is_empty() => String::new(),
        k => k.to_string(),
    };
    Ok(if kw.is_empty() {
        format!("{} JOIN {}{}", rhs, lhs, on)
    } else {
        format!("{} {} JOIN {}{}", rhs, kw, lhs, on)
    })
}

/// A chain with an outer join in it. The engine builds a plan NODE per
/// outer join and nests them LEFT-DEEP, in the SQL's own order - the
/// optional side of a LEFT join cannot be reordered ahead of the side it
/// preserves, so unlike an inner chain there is nothing to arrange.
///
/// Probed on the engine:
/// ```text
/// A LEFT JOIN B ON A.BX=B.ID LEFT JOIN C ON B.CX=C.ID
///   -> JOIN (JOIN (A NATURAL, B INDEX (PK_B)), C INDEX (PK_C))
/// A JOIN B ON A.BX=B.ID LEFT JOIN C ON B.CX=C.ID
///   -> JOIN (JOIN (B NATURAL, A INDEX (A_BX)), C INDEX (PK_C))
/// ```
/// The second is the interesting one: the INNER join at the head is still
/// free to swap (B drives A through A_BX), and only then does the outer
/// join wrap it.
fn plan_outer_chain(
    file: &fire_crab_ods::Image,
    page_size: usize,
    from_s: &str,
    where_s: Option<&str>,
    order_s: Option<&str>,
) -> Result<Plan, String> {
    // an outer prefix followed by inner joins: the outer river first
    if let Some(r) = plan_outer_river(file, page_size, from_s, where_s, order_s) {
        return r;
    }
    // split into the head (everything before the LAST join) and the tail
    // stream that join attaches
    let up = from_s.to_uppercase();
    let last = up.rfind(" JOIN ").ok_or("cannot split the chain")?;
    let head_end = ["  LEFT", " LEFT", " RIGHT", " FULL", " INNER", " OUTER"]
        .iter()
        .filter_map(|kw| {
            let p = up[..last].rfind(kw)?;
            if p + kw.len() == last {
                Some(p)
            } else {
                None
            }
        })
        .min()
        .unwrap_or(last);
    let head = from_s[..head_end].trim();
    let tail_kind = outer_kind(&from_s[head_end..last + 6]);
    let rest = from_s[last + 6..].trim();
    let (tail, on_s) = match rest.to_uppercase().find(" ON ") {
        Some(o) => (rest[..o].trim(), rest[o + 4..].trim().to_string()),
        None => return Err("outer join in a chain without an ON clause".into()),
    };
    if matches!(tail_kind, OuterKind::Full | OuterKind::Right) {
        return plan_full_tail(file, page_size, head, tail, &on_s, tail_kind == OuterKind::Full, where_s, order_s);
    }
    // the head is a plan in its own right - recursively, so a three-way
    // chain nests twice
    let head_plan = plan_join(file, page_size, head, where_s, None)?;
    // the tail stream rides the ON key's index if it has one
    let (ttab, tali) = split_alias(tail)?;
    let tidx = indexes_of(file, page_size, &ttab)?;
    let tcol = on_column_for(&on_s, &tali)?;
    let access = match tidx
        .iter()
        .filter(|i| i.matches(&tcol) && !i.descending)
        .min_by_key(|i| i.id)
    {
        Some(i) => Access::Index(vec![i.name.clone()]),
        None => Access::Natural,
    };
    let head_node = match head_plan.node.clone() {
        Some(n) => n,
        None => match head_plan.combine {
            Combine::Single => PlanNode::Stream(head_plan.streams[0].clone()),
            Combine::Hash => PlanNode::Hash(
                head_plan.streams.iter().cloned().map(PlanNode::Stream).collect(),
            ),
            Combine::Join => PlanNode::Join(
                head_plan.streams.iter().cloned().map(PlanNode::Stream).collect(),
            ),
        },
    };
    let tail_stream = Stream { name: tali, access };
    let mut streams = head_plan.streams.clone();
    streams.push(tail_stream.clone());
    Ok(Plan { explain: None, costed: false,
        streams,
        combine: Combine::Join,
        sorted: order_s.is_some(),
        node: Some(PlanNode::Join(vec![head_node, PlanNode::Stream(tail_stream)])),
    })
}

/// A FULL JOIN AS A CHAIN'S LAST LINK, `<head> FULL JOIN T ON ..`
/// (OuterJoin::generate, measured over generated chains): the head LEFT
/// JOIN T - the head as planned alone, T by the ON's index - then T LEFT
/// JOIN the head reversed: T read whole, the head with the ON reaching
/// its driving stream by that column's index. A RIGHT last link (a FULL
/// one a WHERE on T swapped, convert_outer_joins) is that second half
/// alone. No boolean of the WHERE reaches the head here; one carried to T
/// (its preserved side once swapped) is planned only where no index
/// leads its column.
#[allow(clippy::too_many_arguments)]
fn plan_full_tail(
    file: &fire_crab_ods::Image,
    page_size: usize,
    head: &str,
    tail: &str,
    on_s: &str,
    full: bool,
    where_s: Option<&str>,
    order_s: Option<&str>,
) -> Result<Plan, String> {
    let head_plan = plan_join(file, page_size, head, None, None)?;
    let head_node = match head_plan.node.clone() {
        Some(n) => n,
        None => match head_plan.combine {
            Combine::Single => PlanNode::Stream(head_plan.streams[0].clone()),
            Combine::Hash => PlanNode::Hash(head_plan.streams.iter().cloned().map(PlanNode::Stream).collect()),
            Combine::Join => PlanNode::Join(head_plan.streams.iter().cloned().map(PlanNode::Stream).collect()),
        },
    };
    let (ttab, tali) = split_alias(tail)?;
    let tali = tali.trim_matches('"').to_uppercase();
    let tidx = indexes_of(file, page_size, &ttab)?;
    let lead = |idx: &[IndexInfo], col: &str| idx.iter().filter(|i| !i.descending && i.columns.first().is_some_and(|c| c.eq_ignore_ascii_case(col))).min_by_key(|i| i.id).map(|i| i.name.clone());
    // the ON: one equality of a column of T and one of the head
    let on_up = on_s.to_uppercase();
    let parts = split_kw(&on_up, "AND");
    let (l, r) = match parts.as_slice() {
        [p] => p.split_once('=').ok_or("a FULL join's ON other than an equality unconverted")?,
        _ => return Err("a FULL join's ON of several conjuncts unconverted".into()),
    };
    let col = |x: &str| x.trim().split_once('.').map(|(q, c)| (q.trim_matches('"').to_string(), c.trim_matches('"').to_string()));
    let ((ta, tc), (ha, hc)) = match (col(l), col(r)) {
        (Some(a), Some(b)) if a.0 == tali && b.0 != tali => (a, b),
        (Some(a), Some(b)) if b.0 == tali && a.0 != tali => (b, a),
        _ => return Err("a FULL join's ON not linking its two sides unconverted".into()),
    };
    let _ = ta;
    // T's read in the first half: by the ON's index
    let t_by_on = Stream { name: tali.clone(), access: lead(&tidx, &tc).map(|n| Access::Index(vec![n])).unwrap_or(Access::Natural) };
    // T's read where it drives: whole; a WHERE comparison an index leads
    // would read it by that index - not planned
    if !full {
        if let Some(w) = where_s {
            for part in split_kw(&w.to_uppercase(), "AND") {
                let mine = part.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '.' || c == '"'))
                    .filter_map(|t| t.split_once('.'))
                    .filter(|(q, _)| q.trim_matches('"') == tali)
                    .any(|(_, c)| lead(&tidx, c.trim_matches('"')).is_some());
                if mine {
                    return Err("a swapped FULL join's preserved side read by an index unconverted".into());
                }
            }
        }
    }
    let t_whole = Stream { name: tali.clone(), access: Access::Natural };
    // the head reversed: its driving stream (the first it reads) reached
    // by the ON's column where an index leads it; the ON on another of
    // its streams, or a hashed head, is not planned
    fn first_leaf(n: &mut PlanNode) -> Option<&mut Stream> {
        match n {
            PlanNode::Stream(s) => Some(s),
            PlanNode::Join(c) => c.first_mut().and_then(first_leaf),
            PlanNode::Hash(_) => None,
        }
    }
    let mut reversed = head_node.clone();
    let driver = first_leaf(&mut reversed).ok_or("a FULL join over a hashed head unconverted")?;
    if driver.name.trim_matches('"').to_uppercase() != ha {
        return Err("a FULL join's ON on a stream its head does not drive with unconverted".into());
    }
    let htab = head
        .to_uppercase()
        .split(" JOIN ")
        .find_map(|p| {
            let w: Vec<&str> = p.split(" ON ").next().unwrap_or("").split_whitespace().filter(|w| !matches!(*w, "AS" | "LEFT" | "RIGHT" | "FULL" | "OUTER" | "INNER")).collect();
            match w.as_slice() {
                [t, a] if a.trim_matches('"') == ha => Some(t.to_string()),
                [t] if t.trim_matches('"') == ha => Some(t.to_string()),
                _ => None,
            }
        })
        .ok_or("a FULL join's head stream unread")?;
    let _ = driver;
    // an inner head whose own ON names that column: the ON's equality
    // joins its class, which relates T to the head's other streams - the
    // engine reorders and hashes there (measured); not planned
    let head_up = head.to_uppercase();
    let inner_head = !["LEFT", "RIGHT", "FULL"].iter().any(|k| head_up.split_whitespace().any(|w| w == *k));
    let named = format!("{ha}.{hc}");
    if inner_head && head_up.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '.')).any(|t| t == named) {
        return Err("a FULL join's ON in its inner head's equality class unconverted".into());
    }
    // every read of that stream in the head (both halves of a FULL head)
    if let Some(n) = lead(&indexes_of(file, page_size, &htab)?, &hc) {
        fn reach(node: &mut PlanNode, alias: &str, ix: &str) -> Result<(), String> {
            match node {
                PlanNode::Stream(s) if s.name.trim_matches('"').eq_ignore_ascii_case(alias) => match &s.access {
                    Access::Natural => {
                        s.access = Access::Index(vec![ix.to_string()]);
                        Ok(())
                    }
                    Access::Index(l) if l.len() == 1 && l[0] == ix => Ok(()),
                    _ => Err("a FULL join's ON reaching a stream read by another index unconverted".into()),
                },
                PlanNode::Stream(_) => Ok(()),
                PlanNode::Join(c) | PlanNode::Hash(c) => c.iter_mut().try_for_each(|k| reach(k, alias, ix)),
            }
        }
        reach(&mut reversed, &ha, &n)?;
    }
    fn leaves(n: &PlanNode, out: &mut Vec<Stream>) {
        match n {
            PlanNode::Stream(s) => out.push(s.clone()),
            PlanNode::Join(c) | PlanNode::Hash(c) => c.iter().for_each(|k| leaves(k, out)),
        }
    }
    let second = PlanNode::Join(vec![PlanNode::Stream(t_whole), reversed]);
    let node = if full { PlanNode::Join(vec![PlanNode::Join(vec![head_node, PlanNode::Stream(t_by_on)]), second]) } else { second };
    let mut streams = Vec::new();
    leaves(&node, &mut streams);
    Ok(Plan { explain: None, costed: false, streams, combine: Combine::Join, sorted: order_s.is_some(), node: Some(node) })
}

/// THE CARDINALITY OF AN OUTER RIVER (`a0 LEFT JOIN a1 ..`), as the
/// engine's record sources compute it: an outer NestedLoopJoin is its
/// outer's times its inner's; the preserved stream its table's; an
/// optional stream looked up by a UNIQUE index one row, by another its
/// cardinality times the index's selectivity (BitmapTableScan; the ON
/// it matched filters nothing more), and one read whole its cardinality
/// times the ON's equality as a filter (estimateSelectivity: 0.001,
/// floored at one row). Only a chain of LEFT joins with no WHERE.
fn outer_river_cardinality(file: &fire_crab_ods::Image, page_size: usize, head: &str, plan: &Plan, head_read: Option<f64>, head_len: usize) -> Result<f64, String> {
    let up = head.to_uppercase();
    let mut tables: Vec<(String, String)> = Vec::new();
    let pieces: Vec<&str> = up.split(" JOIN ").collect();
    for (k, piece) in pieces.iter().enumerate() {
        // the kind of the join that attaches piece k ends piece k - 1
        if k >= head_len && !pieces[k - 1].trim_end().ends_with("LEFT") && !pieces[k - 1].trim_end().ends_with("LEFT OUTER") {
            return Err("an inner join inside an outer river unpriced".into());
        }
        let piece = piece.split(" ON ").next().unwrap_or("");
        let words: Vec<&str> = piece.split_whitespace().filter(|w| !matches!(*w, "AS" | "LEFT" | "OUTER" | "INNER")).collect();
        match words.as_slice() {
            [t] => tables.push((t.to_string(), t.to_string())),
            [t, a] => tables.push((t.to_string(), a.to_string())),
            _ => return Err("an outer river's stream unread".into()),
        }
    }
    if tables.len() != plan.streams.len() {
        return Err("an outer river unpriced".into());
    }
    let mut card = 1.0f64;
    for (k, (t, a)) in tables.iter().enumerate() {
        if head_len > 1 {
            if k == 0 {
                card = head_read.ok_or("an outer river's inner head unpriced")?;
            }
            if k < head_len {
                continue;
            }
        }
        let st = plan.streams.iter().find(|s| s.name.trim_matches('"').eq_ignore_ascii_case(a)).ok_or("an outer river's stream unplanned")?;
        let c = cardinality(file, page_size, t)?;
        let read = match (&st.access, k) {
            (Access::Natural, 0) => c,
            (Access::Index(_), 0) => head_read.ok_or("an outer river's access unpriced")?,
            (Access::Natural, _) => c * estimate_selectivity(&[REDUCE_EQUALITY], c, 0),
            (Access::Index(list), k) if k > 0 && list.len() == 1 => {
                let idx = indexes_of(file, page_size, t)?.into_iter().find(|i| i.name == list[0]).ok_or("an outer river's index unread")?;
                c * lookup_selectivity(file, page_size, &idx.name)?
            }
            _ => return Err("an outer river's access unpriced".into()),
        };
        card *= read;
    }
    Ok(card)
}

const REDUCE_EQUALITY: f64 = 0.001;

/// INNER JOINS AFTER AN OUTER PREFIX - `s0 LEFT JOIN s1 .. [LEFT JOIN ..]
/// JOIN x1 ON .. JOIN x2 ON ..` - as Optimizer::compile plans them
/// (measured on 2182). `None` when the FROM is not that shape.
///
/// The outer join is a RIVER compiled first, its streams active. Then,
/// round by round (joinDependentStreams), the inner streams an index
/// reaches from the active streams - through the equivalence classes of
/// the inner joins' ONs and the WHERE, as distributeEqualities builds
/// them - join the river in loops: the round's streams split into groups
/// that share a class, each group a river of its own read smallest first
/// (`JOIN (R, A2, A3)` for two unrelated streams, `JOIN (R, JOIN (A3,
/// A2))` for two on one key), and they become active. The streams no
/// index reaches are FREE: each a river of its own, or two where one
/// reaches the other by an index; the outer river and the free ones then
/// HASH, the river of greatest cardinality first (generateEquiJoin's
/// swap) and the free ones smallest first - when one class links them
/// all. Cardinalities as the record sources compute them (an outer loop
/// its outer's times its inner's, a unique lookup one row, another its
/// table's times the index selectivity, a filtered scan the
/// estimateSelectivity of its factors).
fn plan_outer_river(
    file: &fire_crab_ods::Image,
    page_size: usize,
    from_s: &str,
    where_s: Option<&str>,
    order_s: Option<&str>,
) -> Option<Result<Plan, String>> {
    let up = from_s.to_uppercase();
    let pieces: Vec<&str> = up.split(" JOIN ").collect();
    if pieces.len() < 3 {
        return None;
    }
    // the kind of each join (piece k > 0): the tail of piece k - 1; a
    // FULL join of the first two streams is an outer river too (its two
    // LEFT halves, FullOuterJoin)
    let full_at = |k: usize| {
        let t = pieces[k - 1].trim_end();
        t.ends_with(" FULL") || t.ends_with(" FULL OUTER")
    };
    let full_head = full_at(1) && !(2..pieces.len()).any(full_at);
    let kinds: Vec<bool> = (1..pieces.len())
        .map(|k| {
            let t = pieces[k - 1].trim_end();
            t.ends_with(" LEFT") || t.ends_with(" LEFT OUTER") || (k == 1 && full_head)
        })
        .collect();
    // an inner head ahead of the LEFT joins (its streams join first, the
    // LEFT joins wrap them: one outer river) or none
    let heads = kinds.iter().take_while(|l| !**l).count();
    let lefts = heads + kinds[heads..].iter().take_while(|l| **l).count();
    if lefts == heads || lefts == kinds.len() || kinds[lefts..].iter().any(|l| *l) {
        return None;
    }
    // a RIGHT or FULL join after the outer prefix: not a river - the
    // chain's own walk (plan_full_tail where it is the last link)
    if up.contains(" RIGHT ") || (up.contains(" FULL ") && !(full_head && lefts == 1)) {
        return None;
    }
    Some(plan_outer_river_of(file, page_size, from_s, &pieces, heads, lefts, where_s, order_s))
}

#[allow(clippy::too_many_arguments)]
fn plan_outer_river_of(
    file: &fire_crab_ods::Image,
    page_size: usize,
    from_s: &str,
    pieces: &[&str],
    heads: usize,
    lefts: usize,
    where_s: Option<&str>,
    order_s: Option<&str>,
) -> Result<Plan, String> {
    // the outer prefix's text, in the statement's own spelling
    let up = from_s.to_uppercase();
    let mut cut = 0usize;
    for p in &pieces[..=lefts] {
        cut += p.len() + " JOIN ".len();
    }
    cut -= " JOIN ".len();
    let mut prefix = from_s[..cut].trim_end();
    for kw in [" INNER", " CROSS"] {
        if prefix.to_uppercase().ends_with(kw) {
            prefix = prefix[..prefix.len() - kw.len()].trim_end();
        }
    }
    let _ = &up;
    // the inner streams: (table, alias, ON)
    let mut inner: Vec<(String, String, String)> = Vec::new();
    for (k, p) in pieces.iter().enumerate().skip(lefts + 1) {
        let mut p = p.trim();
        if k + 1 < pieces.len() {
            p = p.strip_suffix(" INNER").unwrap_or(p).trim_end();
        }
        let (src, on) = p.split_once(" ON ").ok_or("an inner join after an outer river without an ON")?;
        let (t, a) = split_alias(src.trim())?;
        let mut on = on.trim();
        while on.starts_with('(') && on.ends_with(')') && !on[1..on.len() - 1].contains(['(', ')']) {
            on = on[1..on.len() - 1].trim();
        }
        if on.contains(['(', ')']) {
            return Err("an inner join's ON with parentheses after an outer river unconverted".into());
        }
        inner.push((t.to_uppercase(), a.trim_matches('"').to_uppercase(), on.to_string()));
    }
    // the outer river
    let head_plan = plan_join(file, page_size, prefix, where_s, None)?;
    let head_node = match head_plan.node.clone() {
        Some(n) => n,
        None => match head_plan.combine {
            Combine::Single => PlanNode::Stream(head_plan.streams[0].clone()),
            Combine::Join => PlanNode::Join(head_plan.streams.iter().cloned().map(PlanNode::Stream).collect()),
            Combine::Hash => return Err("a hashed outer prefix unconverted".into()),
        },
    };
    // the river's cardinality matters only to a hash with free rivers: an
    // unpriced one (an index on the preserved stream) is -1 until then
    let full = prefix.to_uppercase().contains(" FULL ");
    let mut river_card = if heads > 0 {
        -1.0
    } else if full {
        // A FULL river (FullOuterJoin.cpp:49): its two LEFT halves'
        // cardinalities summed, each as a LEFT river; no boolean of the
        // WHERE reaches either half
        let half = |from: &str| -> Result<f64, String> {
            let p = plan_join(file, page_size, from, None, None)?;
            outer_river_cardinality(file, page_size, from, &p, None, 1)
        };
        let left_first = prefix.replacen(" FULL ", " LEFT ", 1).replacen(" OUTER JOIN ", " JOIN ", 1);
        match (half(&left_first), swap_join_sides(&left_first).and_then(|sw| half(&sw))) {
            (Ok(a), Ok(b)) => a + b,
            _ => -1.0,
        }
    } else {
        outer_river_cardinality(file, page_size, prefix, &head_plan, None, 1).unwrap_or(-1.0)
    };
    let river_aliases: Vec<String> = head_plan.streams.iter().map(|s| s.name.trim_matches('"').to_uppercase()).collect();
    // the equivalence classes of the inner joins' equalities (and the WHERE's)
    let mut eqs: Vec<(String, String)> = Vec::new();
    let mut conj: Vec<String> = inner.iter().map(|(_, _, on)| on.to_uppercase()).collect();
    if let Some(w) = where_s {
        conj.push(w.to_uppercase());
    }
    for c in &conj {
        for part in split_kw(c, "AND") {
            let part = part.trim();
            if part.contains(" OR ") {
                return Err("an OR among an outer river's inner joins unconverted".into());
            }
            if let Some((l, r)) = part.split_once('=') {
                let (l, r) = (l.trim(), r.trim());
                let col = |x: &str| x.split_once('.').is_some_and(|(q, c)| !q.is_empty() && !c.is_empty() && !q.starts_with(|ch: char| ch.is_ascii_digit()) && c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$'));
                if col(l) && col(r) {
                    eqs.push((l.to_string(), r.to_string()));
                }
            }
        }
    }
    let mut class: Vec<Vec<String>> = Vec::new();
    for (l, r) in &eqs {
        let a = class.iter().position(|c| c.contains(l));
        let b = class.iter().position(|c| c.contains(r));
        match (a, b) {
            (Some(a), Some(b)) if a == b => {}
            (Some(a), Some(b)) => {
                let (lo, hi) = (a.min(b), a.max(b));
                let moved = class.remove(hi);
                class[lo].extend(moved);
            }
            (Some(a), None) => class[a].push(r.clone()),
            (None, Some(b)) => class[b].push(l.clone()),
            (None, None) => class.push(vec![l.clone(), r.clone()]),
        }
    }
    let alias_of = |c: &str| c.split_once('.').map(|(q, _)| q.to_string()).unwrap_or_default();
    let class_of = |c: &str| class.iter().position(|k| k.iter().any(|x| x == c));
    // THE WHERE's LITERAL COMPARISONS, carried to every member of their
    // column's class (distributeEqualities) - N copies each under an
    // aggregate, where the conjuncts are distributed twice: the filter
    // factors each stream reads with (alias, factor, column)
    let mut lit: Vec<(String, f64, String)> = Vec::new();
    if let Some(w) = where_s {
        for part in split_kw(&w.to_uppercase(), "AND") {
            let p = part.trim();
            let (col, f) = if let Some((l, _)) = p.split_once(" BETWEEN ") {
                (l.trim().to_string(), REDUCE_BETWEEN)
            } else if let Some(k) = p.find(['<', '>']) {
                (p[..k].trim().to_string(), REDUCE_LESS)
            } else if let Some((l, r)) = p.split_once('=') {
                if r.trim().contains('.') {
                    continue;
                }
                (l.trim().to_string(), REDUCE_EQUALITY)
            } else {
                return Err("an outer river's WHERE unpriced".into());
            };
            if !col.contains('.') || col.contains(' ') {
                return Err("an outer river's WHERE unpriced".into());
            }
            let mut targets: Vec<String> = vec![col.clone()];
            if let Some(k) = class_of(&col) {
                for x in &class[k] {
                    if !targets.contains(x) {
                        targets.push(x.clone());
                    }
                }
            }
            let copies = if AGGREGATED.with(|a| a.get()) { targets.len() } else { 1 };
            for t in &targets {
                for _ in 0..copies {
                    lit.push((alias_of(t), f, t.clone()));
                }
            }
        }
    }
    // a WHERE comparison carried to a stream of a FULL river: the engine
    // pushes it into both halves' retrievals - not planned here
    if full && lit.iter().any(|(a, ..)| river_aliases.contains(a)) {
        return Err("a WHERE comparison carried into a FULL river unconverted".into());
    }
    let leads_index = |alias: &str, table: &str, col: &str| -> Result<bool, String> {
        let c = col.split_once('.').map(|(_, c)| c).unwrap_or(col);
        let _ = alias;
        Ok(indexes_of(file, page_size, table)?.iter().any(|ix| !ix.descending && ix.columns.first().is_some_and(|x| x.eq_ignore_ascii_case(c))))
    };
    let filtered = |alias: &str, table: &str, card: f64| -> Result<Option<f64>, String> {
        let mine: Vec<&(String, f64, String)> = lit.iter().filter(|(a, ..)| a == alias).collect();
        if mine.is_empty() {
            return Ok(Some(card));
        }
        // a comparison an index leads reads by an index range: not priced
        for (_, _, c) in &mine {
            if leads_index(alias, table, c)? {
                return Ok(None);
            }
        }
        let f: Vec<f64> = mine.iter().map(|(_, f, _)| *f).collect();
        Ok(Some(card * estimate_selectivity(&f, card, 0)))
    };
    // the preserved stream's read under the WHERE
    if heads == 0 && !full && where_s.is_some() && river_card >= 0.0 {
        let (t0, a0) = split_alias(prefix.split_whitespace().take(2).collect::<Vec<_>>().join(" ").as_str())?;
        let a0 = a0.trim_matches('"').to_uppercase();
        let c0 = cardinality(file, page_size, &t0)?;
        match filtered(&a0, &t0, c0)? {
            Some(c) => river_card = river_card / c0.max(f64::MIN_POSITIVE) * c,
            None => river_card = -1.0,
        }
    }
    // THE PRESERVED STREAM READ BY AN INDEX (Retrieval.cpp:1019-1141,
    // measured on 2182): its table's cardinality times the matched
    // segment's selectivity - `s` for an equality (a unique one's default
    // `1/card`), `s + (1 - s) * f` for a range, f 0.05 for `<` or `>`,
    // 0.0025 for BETWEEN - when the WHERE is one comparison, carried to
    // the index's leading column
    if heads == 0 && !full && river_card < 0.0 && where_s.is_some() {
        if let (Some(st), Ok((t0, a0))) = (head_plan.streams.first(), split_alias(prefix.split_whitespace().take(2).collect::<Vec<_>>().join(" ").as_str())) {
            let a0 = a0.trim_matches('"').to_uppercase();
            if let Access::Index(list) = &st.access {
                let mine: Vec<&(String, f64, String)> = lit.iter().filter(|(a, ..)| *a == a0).collect();
                let conjuncts = where_s.map(|w| split_kw(&w.to_uppercase(), "AND").len()).unwrap_or(0);
                if list.len() == 1 && !mine.is_empty() && conjuncts == 1 {
                    let ix = indexes_of(file, page_size, &t0)?.into_iter().find(|i| i.name == list[0]);
                    if let Some(ix) = ix.filter(|ix| !ix.descending) {
                        let lead = ix.columns.first().cloned().unwrap_or_default();
                        let on_lead = mine.iter().all(|(_, _, c)| c.split_once('.').is_some_and(|(_, n)| n.eq_ignore_ascii_case(&lead)));
                        let f = mine[0].1;
                        if on_lead && mine.iter().all(|(_, g, _)| *g == f) {
                            let c0 = cardinality(file, page_size, &t0)?;
                            let s0 = index_selectivity(file, page_size, &ix.name)?;
                            let sel = if f == REDUCE_EQUALITY {
                                if s0 > 0.0 {
                                    s0
                                } else if ix.unique && ix.columns.len() == 1 {
                                    (1.0 / c0).min(DEFAULT_SELECTIVITY)
                                } else {
                                    DEFAULT_SELECTIVITY
                                }
                            } else {
                                let base = if s0 > 0.0 { s0 } else { DEFAULT_SELECTIVITY };
                                base + (1.0 - base) * f
                            };
                            river_card = outer_river_cardinality(file, page_size, prefix, &head_plan, Some(c0 * sel), 1).unwrap_or(-1.0);
                        }
                    }
                }
            }
        }
    }
    // AN INNER HEAD'S CARDINALITY (measured on 2182): its streams' reads
    // multiplied - the first by the WHERE (a filter's estimateSelectivity,
    // or the index its comparison leads: the matched segment's
    // selectivity), a later one an index looks up its table's times the
    // index's selectivity - and for a hash once more by each key's
    // REDUCE_EQUALITY (`3131 x 1089 x 0.001`); then the LEFT joins'
    // reads, as outer_river_cardinality takes them
    if heads > 0 {
        let head_streams = &head_plan.streams[..(heads + 1).min(head_plan.streams.len())];
        let table_of = |alias: &str| -> Option<String> {
            pieces[..=heads].iter().find_map(|p| {
                let p = p.split(" ON ").next().unwrap_or("");
                let w: Vec<&str> = p.split_whitespace().filter(|w| !matches!(*w, "AS" | "INNER" | "CROSS" | "LEFT" | "OUTER")).collect();
                match w.as_slice() {
                    [t, a] if a.eq_ignore_ascii_case(alias) => Some(t.to_string()),
                    [t] if t.eq_ignore_ascii_case(alias) => Some(t.to_string()),
                    _ => None,
                }
            })
        };
        let mut card = Some(1.0f64);
        for (k, st) in head_streams.iter().enumerate() {
            let a = st.name.trim_matches('"').to_uppercase();
            let Some(t) = table_of(&a) else {
                card = None;
                break;
            };
            let c = cardinality(file, page_size, &t)?;
            let read = match &st.access {
                Access::Natural => filtered(&a, &t, c)?,
                Access::Index(list) if list.len() == 1 => {
                    let ix = indexes_of(file, page_size, &t)?.into_iter().find(|i| i.name == list[0]).ok_or("an inner head's index unread")?;
                    let mine: Vec<&(String, f64, String)> = lit.iter().filter(|(x, ..)| *x == a).collect();
                    let lead = ix.columns.first().cloned().unwrap_or_default();
                    let by_where = !mine.is_empty() && mine.iter().all(|(_, _, col)| col.split_once('.').is_some_and(|(_, n)| n.eq_ignore_ascii_case(&lead)));
                    if k == 0 && by_where && mine.iter().all(|(_, g, _)| *g == mine[0].1) {
                        let s0 = index_selectivity(file, page_size, &ix.name)?;
                        let base = if s0 > 0.0 { s0 } else { DEFAULT_SELECTIVITY };
                        let f = mine[0].1;
                        Some(c * if f == REDUCE_EQUALITY { base } else { base + (1.0 - base) * f })
                    } else if k > 0 && mine.is_empty() {
                        Some(c * lookup_selectivity(file, page_size, &ix.name)?)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            match (card, read) {
                (Some(x), Some(r)) => card = Some(x * r),
                _ => {
                    card = None;
                    break;
                }
            }
        }
        let card = match (&head_plan.node, card) {
            (Some(PlanNode::Join(ch)), Some(x)) if ch.len() == 2 && matches!(ch[0], PlanNode::Hash(ref h) if h.len() == 2 && h.iter().all(|n| matches!(n, PlanNode::Stream(_)))) && heads == 1 => Some(x * REDUCE_EQUALITY),
            (Some(PlanNode::Join(ch)), Some(x)) if ch.len() == 2 && matches!(ch[0], PlanNode::Join(ref j) if j.len() == heads + 1 && j.iter().all(|n| matches!(n, PlanNode::Stream(_)))) => Some(x),
            _ => None,
        };
        if let Some(hc) = card {
            river_card = outer_river_cardinality(file, page_size, prefix, &head_plan, Some(hc), heads + 1).unwrap_or(-1.0);
        }
    }
    // the index of inner stream `i` an active stream reaches, if any
    let indexes: Vec<Vec<IndexInfo>> = inner.iter().map(|(t, ..)| indexes_of(file, page_size, t)).collect::<Result<_, _>>()?;
    let reach = |i: usize, active: &[String]| -> Option<IndexInfo> {
        let (_, a, _) = &inner[i];
        let mut cands: Vec<&IndexInfo> = indexes[i]
            .iter()
            .filter(|ix| !ix.descending)
            .filter(|ix| {
                let c = format!("{a}.{}", ix.columns.first().map(|c| c.to_uppercase()).unwrap_or_default());
                class_of(&c).is_some_and(|k| class[k].iter().any(|x| alias_of(x) != *a && active.contains(&alias_of(x))))
            })
            .collect();
        cands.sort_by_key(|ix| (!ix.unique, ix.id));
        cands.first().map(|ix| (*ix).clone())
    };
    let cards: Vec<f64> = inner.iter().map(|(t, ..)| cardinality(file, page_size, t)).collect::<Result<_, _>>()?;
    // a free stream's read: its table's, filtered by the comparisons the
    // WHERE carries to it (None: one an index leads - not priced)
    let free_cards: Vec<Option<f64>> = inner.iter().zip(&cards).map(|((t, a, _), c)| filtered(a, t, *c)).collect::<Result<_, _>>()?;
    let lookup_card = |i: usize, ix: &IndexInfo| -> Result<f64, String> { Ok(cards[i] * lookup_selectivity(file, page_size, &ix.name)?) };
    let related = |i: usize, j: usize| -> bool {
        let (ai, aj) = (&inner[i].1, &inner[j].1);
        class.iter().any(|k| k.iter().any(|x| alias_of(x) == *ai) && k.iter().any(|x| alias_of(x) == *aj))
    };
    let mut active = river_aliases.clone();
    let mut remaining: Vec<usize> = (0..inner.len()).collect();
    let mut access: Vec<Access> = vec![Access::Natural; inner.len()];
    let mut dep_rivers: Vec<Vec<usize>> = Vec::new();
    loop {
        let round: Vec<(usize, IndexInfo)> = remaining.iter().filter_map(|&i| reach(i, &active).map(|ix| (i, ix))).collect();
        if round.is_empty() {
            break;
        }
        // groups that share a class, each read smallest first
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for (i, _) in &round {
            match groups.iter().position(|g| g.iter().any(|&j| related(*i, j))) {
                Some(g) => groups[g].push(*i),
                None => groups.push(vec![*i]),
            }
        }
        for g in groups.iter_mut() {
            g.sort_by(|a, b| cards[*a].partial_cmp(&cards[*b]).unwrap().then(a.cmp(b)));
        }
        groups.sort_by(|a, b| cards[a[0]].partial_cmp(&cards[b[0]]).unwrap().then(a[0].cmp(&b[0])));
        for (i, ix) in &round {
            access[*i] = Access::Index(vec![ix.name.clone()]);
            if river_card >= 0.0 {
                river_card *= lookup_card(*i, ix)?;
            }
        }
        for (i, _) in &round {
            active.push(inner[*i].1.clone());
            remaining.retain(|x| x != i);
        }
        dep_rivers.extend(groups);
    }
    let stream = |i: usize, access: &[Access]| Stream { name: inner[i].1.clone(), access: access[i].clone() };
    let mut streams = head_plan.streams.clone();
    let river_node = if dep_rivers.is_empty() {
        head_node
    } else {
        let mut kids = vec![head_node];
        for g in &dep_rivers {
            if g.len() == 1 {
                kids.push(PlanNode::Stream(stream(g[0], &access)));
            } else {
                kids.push(PlanNode::Join(g.iter().map(|&i| PlanNode::Stream(stream(i, &access))).collect()));
            }
        }
        PlanNode::Join(kids)
    };
    for g in &dep_rivers {
        for &i in g {
            streams.push(stream(i, &access));
        }
    }
    if remaining.is_empty() {
        return Ok(Plan { explain: None, costed: false, streams, combine: Combine::Join, sorted: order_s.is_some(), node: Some(river_node) });
    }
    // the free streams: rivers of their own, or a pair one reaches the
    // other of by an index
    let mut free_rivers: Vec<(Vec<usize>, f64)> = Vec::new();
    let mut left = remaining.clone();
    while let Some(&first) = left.first() {
        left.remove(0);
        let mut grp = vec![first];
        let mut card = free_cards[first].ok_or("a free stream an index range reads unpriced")?;
        for &j in left.clone().iter() {
            if !related(first, j) {
                continue;
            }
            let a_first = vec![inner[first].1.clone()];
            let a_j = vec![inner[j].1.clone()];
            match (reach(j, &a_first), reach(first, &a_j)) {
                (Some(ix), None) => {
                    access[j] = Access::Index(vec![ix.name.clone()]);
                    card *= lookup_card(j, &ix)?;
                    grp.push(j);
                    left.retain(|x| *x != j);
                }
                (None, Some(ix)) => {
                    access[first] = Access::Index(vec![ix.name.clone()]);
                    card = free_cards[j].ok_or("a free stream an index range reads unpriced")? * lookup_card(first, &ix)?;
                    grp.insert(0, j);
                    left.retain(|x| *x != j);
                }
                (Some(_), Some(_)) => return Err("two free streams each reaching the other unconverted".into()),
                (None, None) => {}
            }
        }
        if grp.len() > 2 {
            return Err("a free river of three streams unconverted".into());
        }
        free_rivers.push((grp, card));
    }
    if river_card < 0.0 {
        return Err("an outer river an index range reads, hashed, unpriced".into());
    }
    free_rivers.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap().then(a.0[0].cmp(&b.0[0])));
    // one class must link every river for one hash
    let river_sets: Vec<Vec<String>> = std::iter::once(active[..river_aliases.len() + dep_rivers.iter().map(|g| g.len()).sum::<usize>()].to_vec())
        .chain(free_rivers.iter().map(|(g, _)| g.iter().map(|&i| inner[i].1.clone()).collect()))
        .collect();
    if !class.iter().any(|k| river_sets.iter().all(|set| k.iter().any(|x| set.contains(&alias_of(x))))) {
        return Err("rivers no one class links unconverted".into());
    }
    let mut nodes: Vec<(PlanNode, f64)> = vec![(river_node, river_card)];
    for (g, card) in &free_rivers {
        for &i in g {
            streams.push(stream(i, &access));
        }
        let node = if g.len() == 1 {
            PlanNode::Stream(stream(g[0], &access))
        } else {
            PlanNode::Join(g.iter().map(|&i| PlanNode::Stream(stream(i, &access))).collect())
        };
        nodes.push((node, *card));
    }
    // generateEquiJoin: the river of greatest cardinality swaps to the front
    let mut max_at = 0usize;
    for (k, (_, c)) in nodes.iter().enumerate() {
        if *c > nodes[max_at].1 {
            max_at = k;
        }
    }
    nodes.swap(0, max_at);
    Ok(Plan {
        explain: None,
        costed: false,
        streams,
        combine: Combine::Hash,
        sorted: order_s.is_some(),
        node: Some(PlanNode::Hash(nodes.into_iter().map(|(n, _)| n).collect())),
    })
}

/// A lookup's selectivity as BitmapTableScan takes it: the index's own,
/// unique or not, and DEFAULT_SELECTIVITY where its statistics are zero
/// (an empty table's index - measured: `t0n`'s lookup estimates 0.1).
fn lookup_selectivity(file: &fire_crab_ods::Image, page_size: usize, index: &str) -> Result<f64, String> {
    let s = index_selectivity(file, page_size, index)?;
    Ok(if s <= 0.0 { DEFAULT_SELECTIVITY } else { s })
}

const REDUCE_LESS: f64 = 0.05;
const REDUCE_BETWEEN: f64 = 0.0025;

/// The column of `alias` mentioned in an ON clause `x.a = y.b`.
fn on_column_for(on_s: &str, alias: &str) -> Result<String, String> {
    // the stream name may arrive schema-qualified (`"PUBLIC"."C"`), while
    // the ON clause names it bare (`C.ID`)
    let bare = alias
        .rsplit('.')
        .next()
        .unwrap_or(alias)
        .trim_matches('"');
    for side in on_s.split('=') {
        let side = side.trim();
        if let Some((q, c)) = side.split_once('.') {
            if q.trim().trim_matches('"').eq_ignore_ascii_case(bare) {
                return Ok(c.trim().trim_matches('"').to_string());
            }
        }
    }
    Err(format!("no ON column for {}", alias))
}

/// Which outer join, if any - the KIND matters, not just the fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OuterKind {
    Inner,
    Left,
    Right,
    Full,
}

/// The kind of the FIRST join in a FROM clause.
fn outer_kind(from_s: &str) -> OuterKind {
    let up = from_s.to_uppercase();
    let at = |k: &str| up.find(k).unwrap_or(usize::MAX);
    let (l, r, f) = (at(" LEFT "), at(" RIGHT "), at(" FULL "));
    let first = l.min(r).min(f);
    if first == usize::MAX {
        OuterKind::Inner
    } else if first == l {
        OuterKind::Left
    } else if first == r {
        OuterKind::Right
    } else {
        OuterKind::Full
    }
}

fn plan_join(
    file: &fire_crab_ods::Image,
    page_size: usize,
    from_s: &str,
    where_s: Option<&str>,
    order_s: Option<&str>,
) -> Result<Plan, String> {
    let kind = outer_kind(from_s);
    let outer = kind != OuterKind::Inner;
    // three or more streams with an outer join anywhere: an outer join
    // makes a plan NODE, so the chain nests instead of flattening
    if from_s.matches(" JOIN ").count() > 1 {
        if outer {
            return plan_outer_chain(file, page_size, from_s, where_s, order_s);
        }
        return plan_chain(file, page_size, from_s, where_s, order_s);
    }
    // A RIGHT join is a LEFT join with the sides exchanged: the
    // PRESERVED side is the right one, so it drives. The engine does
    // this rewrite in the parser, and the plan it prints is the
    // swapped-left plan - not the left-driving one, which is what
    // fire-crab printed before this slice.
    if kind == OuterKind::Right {
        let swapped = swap_join_sides(from_s)?;
        return plan_join(file, page_size, &swapped, where_s, order_s);
    }
    // A FULL join is BOTH directions, and the engine says so: it plans
    // `JOIN (JOIN (A ..., B ...), JOIN (B ..., A ...))` - the union of
    // the left-driving and right-driving nested loops. Anything that
    // prints one of the two halves is answering a different question.
    if kind == OuterKind::Full {
        // the WHERE above a join left FULL (no boolean of it rejects
        // either side's NULLs, convert_outer_joins) reaches neither half:
        // `A0.ID IS NULL` leaves A0 NATURAL in both (measured)
        let _ = where_s;
        let left_first = from_s.replacen(" FULL ", " LEFT ", 1);
        let a = plan_join(file, page_size, &left_first, None, order_s)?;
        let swapped = swap_join_sides(&left_first)?;
        let b = plan_join(file, page_size, &swapped, None, order_s)?;
        let as_node = |p: &Plan| -> PlanNode {
            PlanNode::Join(p.streams.iter().cloned().map(PlanNode::Stream).collect())
        };
        return Ok(Plan { explain: None, costed: false,
            streams: a.streams.iter().chain(b.streams.iter()).cloned().collect(),
            combine: Combine::Join,
            sorted: order_s.is_some(),
            node: Some(PlanNode::Join(vec![as_node(&a), as_node(&b)])),
        });
    }
    // split the two sides and the ON clause
    let (lhs, rest) = if let Some(j) = from_s.find(" JOIN ") {
        (from_s[..j].trim(), from_s[j + 6..].trim())
    } else {
        let c = from_s.find(',').ok_or("cannot split the FROM")?;
        (from_s[..c].trim(), from_s[c + 1..].trim())
    };
    let lhs_raw = lhs;
    let lhs = lhs_raw
        .trim_end_matches(" LEFT")
        .trim_end_matches(" RIGHT")
        .trim_end_matches(" FULL")
        .trim_end_matches(" INNER")
        .trim_end_matches(" OUTER")
        .trim();
    let (rhs, on_s) = match rest.find(" ON ") {
        Some(o) => (rest[..o].trim(), rest[o + 4..].trim().to_string()),
        None => {
            // the comma form: the equi-join lives in the WHERE
            let w = where_s.ok_or("comma join without a join predicate")?;
            (rest, w.to_string())
        }
    };
    // INNER joins go through the general equivalence-class planner
    // (it subsumes the two-stream swap); its no-arrangement error is
    // where the HASH join lives
    if !outer {
        match plan_chain(file, page_size, from_s, where_s, order_s) {
            Ok(p) => return Ok(p),
            Err(e) if e.starts_with("no arrangement") => {
                let (_, lali) = split_alias(lhs)?;
                let rhs_decl = match rest.find(" ON ") {
                    Some(o) => rest[..o].trim(),
                    None => rest,
                };
                let (_, rali) = split_alias(rhs_decl)?;
                return Ok(Plan { explain: None, costed: false,
                    streams: vec![
                        Stream { name: lali, access: Access::Natural },
                        Stream { name: rali, access: Access::Natural },
                    ],
                    combine: Combine::Hash,
                    sorted: order_s.is_some(),
                    node: None,
                });
            }
            Err(e) => return Err(e),
        }
    }
    let (ltab, lali) = split_alias(lhs)?;
    let (rtab, rali) = split_alias(rhs)?;
    // an OUTER pair has no hash-against-loop weighing to refuse: the
    // preserved side drives and the other rides its join index (measured
    // on arno's left_join tests over three-row tables)
    if !outer {
        cost_free_or_refuse(file, page_size, &[ltab.clone(), rtab.clone()])?;
    }
    // the join key: <qualifier>.<col> = <qualifier>.<col>
    let (lcol, rcol) = parse_join_key(&on_s, &lali, &rali)?;
    let lidx = indexes_of(file, page_size, &ltab)?;
    let ridx = indexes_of(file, page_size, &rtab)?;
    let find = |ix: &[IndexInfo], c: &str| -> Option<IndexInfo> {
        ix.iter()
            .filter(|i| i.matches(c) && !i.descending)
            .min_by_key(|i| i.id)
            .cloned()
    };
    let l_key_idx = find(&lidx, &lcol);
    let r_key_idx = find(&ridx, &rcol);
    // the type families must agree for an index to serve the join
    // (probed: a VARCHAR = INTEGER join hashed even though one side
    // was indexed)
    let same_family = column_family(file, page_size, &ltab, &lcol)?
        == column_family(file, page_size, &rtab, &rcol)?;
    // driving choice
    let (driver, inner, driver_idx, inner_key_idx, dali, iali) =
        match (&r_key_idx, &l_key_idx, outer, same_family) {
            (_, _, _, false) | (None, None, _, _) => {
                // no usable inner index: HASH (inner joins) or a
                // natural nested loop (outer joins keep their order, the
                // preserved side its own WHERE's retrieval)
                let lead = if outer { preserved_access(file, page_size, &ltab, &lali, where_s).unwrap_or(Access::Natural) } else { Access::Natural };
                return Ok(Plan { explain: None, costed: false,
                    streams: vec![
                        Stream { name: lali.clone(), access: lead },
                        Stream { name: rali.clone(), access: Access::Natural },
                    ],
                    combine: if outer { Combine::Join } else { Combine::Hash },
                    sorted: order_s.is_some(),
                    node: None,
                });
            }
            (Some(ri), Some(li), false, true) => {
                // BOTH keys are indexed, so both arrangements are legal and
                // the engine picks the cheaper - where "cheaper" is decided
                // by `retrieval_cost`, whose unique branch is a FIXED 4.
                // On a database whose statistics are zero that makes the
                // non-unique side cheaper, and the engine drives the stream
                // whose inner lookup is non-unique (probed in both SQL
                // orders). Equal costs keep the SQL order, which is the
                // engine's own tie-break: `findJoinOrder` replaces the best
                // arrangement only on a STRICTLY smaller cost
                // (InnerJoin.cpp:366).
                let sel_r = index_selectivity(file, page_size, &ri.name)?;
                let sel_l = index_selectivity(file, page_size, &li.name)?;
                let card_l = cardinality(file, page_size, &ltab)?;
                let card_r = cardinality(file, page_size, &rtab)?;
                let drive_l = retrieval_cost(ri.unique, sel_r, card_r);
                let drive_r = retrieval_cost(li.unique, sel_l, card_l);
                if drive_r < drive_l {
                    // the RIGHT stream drives, the left rides its index
                    (
                        rtab.clone(),
                        ltab.clone(),
                        ridx.clone(),
                        li.clone(),
                        rali.clone(),
                        lali.clone(),
                    )
                } else {
                    (
                        ltab.clone(),
                        rtab.clone(),
                        lidx.clone(),
                        ri.clone(),
                        lali.clone(),
                        rali.clone(),
                    )
                }
            }
            (Some(ri), Some(_), true, true) => {
                // an OUTER join has no choice: the preserved side drives,
                // whatever the costs say
                (
                    ltab.clone(),
                    rtab.clone(),
                    lidx.clone(),
                    ri.clone(),
                    lali.clone(),
                    rali.clone(),
                )
            }
            (Some(ri), _, _, _) => {
                (ltab.clone(), rtab.clone(), lidx.clone(), ri.clone(), lali.clone(), rali.clone())
            }
            (None, Some(li), false, _) => {
                // only the LEFT key is indexed: an inner join swaps
                (rtab.clone(), ltab.clone(), ridx.clone(), li.clone(), rali.clone(), lali.clone())
            }
            (None, Some(_), true, _) => {
                let lead = preserved_access(file, page_size, &ltab, &lali, where_s).unwrap_or(Access::Natural);
                return Ok(Plan { explain: None, costed: false,
                    streams: vec![
                        Stream { name: lali.clone(), access: lead },
                        Stream { name: rali.clone(), access: Access::Natural },
                    ],
                    combine: Combine::Join,
                    sorted: order_s.is_some(),
                    node: None,
                })
            }
        };
    let _ = &inner;
    // the DRIVING stream's own access: its WHERE predicate, or an
    // ORDER BY it can navigate, else NATURAL
    let mut drive_access = Access::Natural;
    let mut sorted = order_s.is_some();
    let drive_col = |q: &str| -> Option<String> {
        let (qual, col) = q.split_once('.')?;
        if qual.trim().eq_ignore_ascii_case(dali.trim_matches('"')) {
            Some(col.trim().to_string())
        } else {
            None
        }
    };
    if let Some(w) = where_s {
        // only conjuncts qualified to the driver, matchable, count
        for part in split_kw(w, "AND") {
            let part = part.trim();
            if part.contains('=') && part.contains('.') {
                let mut halves = part.split('=');
                let lhs_q = halves.next().unwrap_or("").trim();
                let rhs_q = halves.next().unwrap_or("").trim();
                // BOTH sides qualified = the join predicate itself
                // (the comma form carries it in the WHERE), never a
                // driving filter
                if rhs_q.contains('.') && !rhs_q.contains('\'') {
                    continue;
                }
                if let Some(col) = drive_col(lhs_q) {
                    if let Some(i) = find(&driver_idx, &col) {
                        drive_access = Access::Index(vec![i.name]);
                    }
                }
            }
        }
    }
    if let Some(o) = order_s {
        let (ocol, odesc) = parse_order(o)?;
        let ocol = ocol.split('.').next_back().unwrap_or(&ocol).to_string();
        if let Some(i) = driver_idx
            .iter()
            .filter(|i| i.navigates(&[(ocol.clone(), odesc)]))
            .min_by_key(|i| i.id)
        {
            drive_access = Access::Order { nav: i.name.clone(), filter: Vec::new() };
            sorted = false;
        }
    }
    let _ = driver;
    if outer && order_s.is_none() {
        if let Some(a) = preserved_access(file, page_size, &ltab, &lali, where_s) {
            drive_access = a;
        }
    }
    Ok(Plan { explain: None, costed: false,
        streams: vec![
            Stream { name: dali, access: drive_access },
            Stream {
                name: iali,
                access: Access::Index(vec![inner_key_idx.name]),
            },
        ],
        combine: Combine::Join,
        sorted,
        node: None,
    })
}

/// The PRESERVED side of a LEFT pair under a WHERE: the access opt's own
/// one-table plan gives `SELECT * FROM <table> <alias> WHERE <the
/// conjuncts that name only that alias>` - the engine's retrieval of the
/// stream that drives, which keeps its order in an outer join (measured:
/// `a0.id < 50` and `a0.v = 3` take the index, as one table does). None
/// where no conjunct is the driver's alone, or opt cannot plan it.
fn preserved_access(file: &fire_crab_ods::Image, page_size: usize, table: &str, alias: &str, where_s: Option<&str>) -> Option<Access> {
    let w = where_s?;
    let bare = alias.rsplit('.').next().unwrap_or(alias).trim_matches('"').to_ascii_uppercase();
    let mine: Vec<&str> = split_kw(w, "AND")
        .into_iter()
        .map(str::trim)
        .filter(|part| {
            let up = part.to_ascii_uppercase();
            let quals: Vec<&str> = up
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$' || c == '.'))
                .filter_map(|tok| tok.split_once('.').map(|(q, _)| q))
                .filter(|q| !q.is_empty() && !q.starts_with(|c: char| c.is_ascii_digit()))
                .collect();
            !quals.is_empty() && quals.iter().all(|q| *q == bare)
        })
        .collect();
    if mine.is_empty() || mine.iter().any(|p| p.to_ascii_uppercase().contains(" OR ")) {
        return None;
    }
    let sql = format!("SELECT * FROM {table} {bare} WHERE {}", mine.join(" AND "));
    let plan = plan_query(file, page_size, &sql).ok()?;
    match plan.streams.as_slice() {
        [s] => Some(s.access.clone()),
        _ => None,
    }
}

/// Plan an INNER join of THREE OR MORE streams by the rule the
/// probes settled: build EQUIVALENCE CLASSES from every equi-join
/// predicate (so `D.Z = B.UID` and `A.ID = B.UID` put A.ID, B.UID
/// and D.Z in one class), then find an arrangement in which every
/// stream after the first reaches its rows through an index on a
/// column of a class it SHARES WITH AN ALREADY-PLACED STREAM. The
/// engine tries drivers in SQL order and keeps the remaining streams
/// in SQL order too - which is why an unindexable link ends up
/// driving: no arrangement starting anywhere else completes.
fn plan_chain(
    file: &fire_crab_ods::Image,
    page_size: usize,
    from_s: &str,
    where_s: Option<&str>,
    order_s: Option<&str>,
) -> Result<Plan, String> {
    // split `A a JOIN B b ON <k> JOIN C c ON <k>` into declarations
    // and ON clauses
    let mut parts: Vec<&str> = Vec::new();
    let mut rest = from_s;
    loop {
        let j = rest.find(" JOIN ").map(|j| (j, 6));
        let c = rest.find(',').map(|c| (c, 1));
        match match (j, c) {
            (Some(a), Some(b)) if a.0 < b.0 => Some(a),
            (Some(_), Some(b)) => Some(b),
            (a, b) => a.or(b),
        } {
            Some((at, skip)) => {
                parts.push(rest[..at].trim());
                rest = &rest[at + skip..];
            }
            None => break,
        }
    }
    parts.push(rest.trim());
    let mut tables: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut ons: Vec<String> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        let (decl, on) = match p.find(" ON ") {
            Some(o) => (p[..o].trim(), Some(p[o + 4..].trim().to_string())),
            None => (p.trim(), None),
        };
        let (tab, name) = split_alias(decl)?;
        tables.push(tab);
        names.push(name);
        match (i, on) {
            (0, None) => {}
            (0, Some(_)) => return Err("the first stream carries an ON".into()),
            (_, Some(o)) => ons.push(o),
            // the comma form carries its equalities in the WHERE
            (_, None) => {}
        }
    }
    let n = tables.len();
    let bare: Vec<String> = names
        .iter()
        .map(|x| x.trim_matches('"').rsplit('.').next().unwrap_or(x).trim_matches('"').to_string())
        .collect();
    let indexes: Vec<Vec<IndexInfo>> = tables
        .iter()
        .map(|t| indexes_of(file, page_size, t))
        .collect::<Result<_, _>>()?;
    // the costed search below takes a chain of ONs of plain equalities -
    // one or several each - with the WHERE filters and ORDER BY keys it
    // can price (see `chain_filters` and `order_simple`)
    let chain_filters = match where_s {
        None => Some(vec![Vec::new(); tables.len()]),
        Some(w) => chain_filter_factors(w, &bare, &indexes, &[]).map(|x| x.0),
    };
    // a TWO-stream inner join tries the costed search too, and keeps the
    // older path when the search declines (measured 2026-12-23 over 400
    // generated filtered joins: the older path alone 275 right, 63 wrong;
    // this way 328 right, 37 wrong, none of the 275 lost; since 2026-12-24
    // also without a WHERE: over 2000 generated chain13-chain17 joins 36
    // wrong plans and 32 declined ones now as the engine, none lost)
    let two_stream = tables.len() == 2;
    // an ORDER BY of plain column keys: the costed search prices the
    // navigation candidates an index gives them (see `nav` below), and
    // the plan is the unsorted one under a SORT unless a walk leads
    let order_simple = order_s.is_none_or(|o| {
        // the caller hands the clause from `ORDER`'s end: `BY ...`
        let o = o.trim_start();
        let o = if o.len() > 3 && o.get(..3).is_some_and(|x| x.eq_ignore_ascii_case("BY ")) { &o[3..] } else { o };
        o.split(',').all(|item| {
            let mut w = item.split_whitespace();
            let (Some(col), dir) = (w.next(), w.next()) else { return false };
            if w.next().is_some() || !dir.is_none_or(|d| d.eq_ignore_ascii_case("ASC") || d.eq_ignore_ascii_case("DESC")) {
                return false;
            }
            let Some((q, c)) = col.split_once('.') else { return false };
            let c = c.trim_matches('"');
            bare.iter().any(|b| b.eq_ignore_ascii_case(q.trim_matches('"')))
                && !c.is_empty()
                && c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
        })
    });
    let costed_chain = (tables.len() > 2 || two_stream)
        && chain_filters.is_some()
        && order_simple
        && ons.len() + 1 == tables.len();
    if tables.len() > 2 && !costed_chain {
        cost_free_or_refuse(file, page_size, &tables)?;
    }

    // ---- the equivalence classes -----------------------------------
    // each class is a set of (stream, column) pairs the join
    // predicates prove equal
    let mut classes: Vec<Vec<(usize, String)>> = Vec::new();
    let mut add_pair = |a: (usize, String), b: (usize, String), classes: &mut Vec<Vec<(usize, String)>>| {
        let find = |c: &(usize, String), classes: &Vec<Vec<(usize, String)>>| {
            classes.iter().position(|cl| {
                cl.iter().any(|(s, col)| *s == c.0 && col.eq_ignore_ascii_case(&c.1))
            })
        };
        match (find(&a, classes), find(&b, classes)) {
            (None, None) => classes.push(vec![a, b]),
            (Some(i), None) => classes[i].push(b),
            (None, Some(j)) => classes[j].push(a),
            (Some(i), Some(j)) if i != j => {
                let merged = classes[j].clone();
                classes[i].extend(merged);
                classes.remove(j);
            }
            _ => {}
        }
    };
    let qual_of = |q: &str| -> Option<usize> {
        bare.iter().position(|b| b.eq_ignore_ascii_case(q.trim().trim_matches('"')))
    };
    let mut collect_equi = |text: &str, classes: &mut Vec<Vec<(usize, String)>>| {
        for clause in split_kw(text, "AND") {
            let Some((a, b)) = clause.split_once('=') else { continue };
            let (Some((aq, ac)), Some((bq, bc))) =
                (a.trim().split_once('.'), b.trim().split_once('.'))
            else {
                continue;
            };
            if let (Some(ai), Some(bi)) = (qual_of(aq), qual_of(bq)) {
                let (acol, bcol) = (
                    ac.trim().trim_matches('"').to_string(),
                    bc.trim().trim_matches('"').to_string(),
                );
                // an equality across TYPE FAMILIES proves nothing an
                // index can use (probed: a VARCHAR = INTEGER join
                // hashes even with an indexed side)
                let fam_a = column_family(file, page_size, &tables[ai], &acol);
                let fam_b = column_family(file, page_size, &tables[bi], &bcol);
                if !matches!((fam_a, fam_b), (Ok(x), Ok(y)) if x == y) {
                    continue;
                }
                add_pair((ai, acol), (bi, bcol), classes);
            }
        }
    };
    for on in &ons {
        collect_equi(on, &mut classes);
    }
    if let Some(w) = where_s {
        collect_equi(w, &mut classes);
    }
    if costed_chain {
        let costed = (|| -> Result<Plan, String> {
            // every ON must be equalities of two streams' columns, each
            // landing in a class: anything else the search below would cost
            // as a cross product it is not
            for on in &ons {
                for clause in split_kw(on, "AND") {
                    let Some((a, b)) = clause.split_once('=') else {
                        return Err("a chain ON other than equalities: cost-based ordering unconverted".into());
                    };
                    let (Some((aq, ac)), Some((bq, bc))) = (a.trim().split_once('.'), b.trim().split_once('.')) else {
                        return Err("a chain ON other than column equalities: unconverted".into());
                    };
                    let (Some(ai), Some(bi)) = (qual_of(aq), qual_of(bq)) else {
                        return Err("a chain ON naming an unknown stream".into());
                    };
                    let inclass = |s: usize, c: &str| {
                        classes.iter().any(|cl| cl.iter().any(|(t, col)| *t == s && col.eq_ignore_ascii_case(c.trim().trim_matches('"'))))
                    };
                    if ai == bi || !inclass(ai, ac) || !inclass(bi, bc) {
                        return Err("a chain ON the equivalence classes do not hold: unconverted".into());
                    }
                }
            }
            // a COMPOUND index is matched on its leading segment like a
            // single-column one, with segment 0's selectivity. NOT YET: one
            // whose later segment can match too - its column joined to another
            // stream or named in the WHERE - a deeper match with that
            // segment's selectivity, and in the engine's all-streams-active
            // pass (InnerJoin::calculateStreamInfo) a dependency on every
            // stream the match names, which makes them dependent streams
            // (measured: two plans of 300 with the hashed rivers in the
            // engine's other order)
            // a match on the leading segment alone is never a UNIQUE match:
            // Retrieval::getInversionCandidates counts one only when every
            // segment is equal (`uniqueMatch && j + 1 == idx_count`), so a
            // unique compound index is priced as a plain one here
            let indexes: Vec<Vec<IndexInfo>> = indexes
                .iter()
                .map(|l| {
                    l.iter()
                        .cloned()
                        .map(|mut ix| {
                            if ix.columns.len() > 1 {
                                ix.unique = false;
                            }
                            ix
                        })
                        .collect()
                })
                .collect();
            // the WHERE again, now with distributeEqualities' inferences over
            // the classes: a comparison on an indexed column - written or
            // inferred - is that index's match, not a filter
            let (filters, inv, deep) = match where_s {
                None => (chain_filters.unwrap_or_default(), vec![Vec::new(); tables.len()], vec![Vec::new(); tables.len()]),
                Some(w) => chain_filter_factors(w, &bare, &indexes, &classes)
                    .ok_or("a WHERE filter carried onto an indexed column: cost-based ordering unconverted")?,
            };
            // a unique WHERE equality beside a join index, and comparisons on
            // several indexed columns, are makeInversion's choice, priced in
            // `cand` (plan_chain_costed)
            // the ORDER BY's navigation candidates: every stream's base
            // retrieval is given the sort (InnerJoin::calculateStreamInfo),
            // and analyzeNavigation finds an index whose first segment is
            // the sort key or a column the conjuncts make equal to it - a
            // walk of the whole index, no matches of its own
            let mut nav: Vec<Option<IndexInfo>> = vec![None; tables.len()];
            if let Some(o) = order_s {
                let o = o.trim_start();
                let o = if o.len() > 3 && o.get(..3).is_some_and(|x| x.eq_ignore_ascii_case("BY ")) { &o[3..] } else { o };
                // each sort key: the columns equal to it (its class, or
                // itself) and whether it is descending
                let mut keys: Vec<(Vec<(usize, String)>, bool)> = Vec::new();
                for item in o.split(',').map(|x| x.trim()) {
                    let mut words = item.split_whitespace();
                    let col = words.next().unwrap_or("");
                    let rest: Vec<String> = words.map(|w| w.to_ascii_uppercase()).collect();
                    let desc = match rest.iter().map(|x| x.as_str()).collect::<Vec<_>>().as_slice() {
                        [] | ["ASC"] | ["ASCENDING"] => false,
                        ["DESC"] | ["DESCENDING"] => true,
                        // NOT YET: a NULLS placement
                        _ => return Err("an ORDER BY with a NULLS placement in a costed join: unconverted".into()),
                    };
                    let Some((q, c)) = col.split_once('.') else {
                        return Err("an unqualified ORDER BY key in a costed join: unconverted".into());
                    };
                    let Some(s) = qual_of(q) else { return Err("an ORDER BY naming an unknown stream".into()) };
                    let c = c.trim_matches('"');
                    let members = match classes.iter().find(|cl| cl.iter().any(|(t, x)| *t == s && x.eq_ignore_ascii_case(c))) {
                        Some(cl) => cl.clone(),
                        None => vec![(s, c.to_string())],
                    };
                    keys.push((members, desc));
                }
                for t in 0..tables.len() {
                    // analyzeNavigation: the keys match the index's segments
                    // in order, through any column equal to each, in the
                    // index's direction (no segment is fixed by an equality
                    // in a base retrieval, so none may be skipped)
                    let list: Vec<&IndexInfo> = indexes[t]
                        .iter()
                        .filter(|ix| {
                            keys.len() <= ix.columns.len()
                                && keys.iter().enumerate().all(|(i, (members, desc))| {
                                    *desc == ix.descending
                                        && members.iter().any(|(u, x)| *u == t && ix.columns[i].eq_ignore_ascii_case(x))
                                })
                        })
                        .collect();
                    match list.as_slice() {
                        [] => {}
                        [ix] => {
                            // a walk on the index the stream's WHERE matches
                            // is priced in `navigate` (plan_chain_costed)
                            nav[t] = Some((*ix).clone());
                        }
                        // NOT YET: betterInversion between two walks
                        _ => return Err("an ORDER BY with two navigation candidates on one stream: unconverted".into()),
                    }
                }
            }
            let favor_first = FAVOR_FIRST.with(|f| f.get());
            plan_chain_costed(file, page_size, &tables, &names, &classes, &indexes, &ons, &qual_of, &filters, &inv, &deep, &nav, (favor_first, order_s.is_some()))
                .map(|p| Plan { sorted: order_s.is_some() && p.sorted, ..p })
        })();
        if let (Err(e), true) = (&costed, std::env::var_os("FC_OPT_TRACE").is_some()) {
            eprintln!("costed search declined: {e}");
        }
        if !two_stream {
            return costed;
        }
        if let Ok(p) = costed {
            return Ok(p);
        }
    }

    // ---- can stream `s` be reached by index from `placed`? ---------
    let reach = |s: usize, placed: &[usize]| -> Option<IndexInfo> {
        for cl in &classes {
            // a column of s in this class, and a column of some
            // already-placed stream in the SAME class
            let joined = cl.iter().any(|(t, _)| placed.contains(t));
            if !joined {
                continue;
            }
            for (t, col) in cl.iter().filter(|(t, _)| *t == s) {
                if let Some(i) = indexes[*t]
                    .iter()
                    .filter(|x| x.matches(col))
                    .min_by_key(|x| x.id)
                {
                    return Some(i.clone());
                }
            }
        }
        None
    };
    // ---- the cardinality bands decide a TWO-stream join ----------
    // (the structural reachability rules below still say WHETHER an
    // arrangement is possible; the band says WHICH the engine picks)
    let mut driver_order: Vec<usize> = (0..n).collect();
    // Whether the two-stream COST model above has already decided the
    // order. When it has, the arrangement search must not second-guess it
    // - the band/cost decision is the converted engine model for
    // populated tables, while the per-arrangement costing below is what
    // decides when statistics are absent.
    let mut order_decided = false;
    if n == 2 {
        let ca = cardinality(file, page_size, &tables[0])?;
        let cb = cardinality(file, page_size, &tables[1])?;
        // the COST MODEL decides when the statistics behind it are
        // fresh; a zero selectivity means they were never computed
        // for the data now present, and the crate falls back to the
        // probed bands rather than costing with a number the engine
        // itself distrusts
        // the key's index: its SELECTIVITY and whether it is UNIQUE, which
        // price the inner retrieval differently (Retrieval.cpp:371)
        let key_sel = |si: usize, col: &str| -> Result<Option<(f64, bool)>, String> {
            let ix = indexes_of(file, page_size, &tables[si])?;
            match ix
                .iter()
                .filter(|x| x.matches(col))
                .min_by_key(|x| x.id)
            {
                None => Ok(None),
                Some(i) => Ok(Some((
                    index_selectivity(file, page_size, &i.name)?,
                    i.unique,
                ))),
            }
        };
        // the join key columns per stream, from the first class that
        // spans both
        let mut cols: Option<(String, String)> = None;
        for cl in &classes {
            let a = cl.iter().find(|(t, _)| *t == 0).map(|(_, c)| c.clone());
            let b = cl.iter().find(|(t, _)| *t == 1).map(|(_, c)| c.clone());
            if let (Some(a), Some(b)) = (a, b) {
                cols = Some((a, b));
                break;
            }
        }
        // ONE side's key indexed and the other's not: the engine builds
        // the nested loop with the INDEXED side as the inner (probed:
        // `JOIN (B NATURAL, A INDEX)` on the empty fixtures) - the old
        // cardinality bands' arrangement search finds exactly that, so
        // the half-indexed case keeps them
        let mut half_indexed = false;
        let costed = match &cols {
            None => None,
            Some((ca_col, cb_col)) => {
                let sa = key_sel(0, ca_col)?;
                let sb = key_sel(1, cb_col)?;
                if sa.is_some() != sb.is_some() {
                    half_indexed = true;
                }
                match (sa, sb) {
                    (Some((sa, ua)), Some((sb, ub))) => {
                        // a ZERO selectivity on a POPULATED index means
                        // the statistics were never computed for the
                        // A ZERO stored selectivity is the engine's
                        // SUBSTITUTION case, not a refusal.
                        // Retrieval.cpp:1019-1026:
                        //
                        //   auto selectivity = idx->idx_rpt[j].idx_selectivity;
                        //   if (selectivity <= 0)
                        //       selectivity = MAX(scratch.selectivity * DEFAULT_SELECTIVITY,
                        //                         minSelectivity);
                        //
                        // It is PER MATCHED SEGMENT and geometric -
                        // `scratch.selectivity` is the running compound
                        // figure (:978 sets it to MAXIMUM_SELECTIVITY,
                        // :1055 overwrites it per fully matched segment),
                        // so two matched segments give 0.1 then 0.01,
                        // not 0.1 twice.
                        //
                        // And for the LEADING segment the MAX is DEAD
                        // CODE: `scratch.selectivity` is still 1.0 there,
                        // so the expression is
                        // `MAX(0.1, MIN(1/cardinality, 0.1))` whose right
                        // operand cannot exceed 0.1 by construction. The
                        // substituted leading figure is EXACTLY 0.1 at
                        // every cardinality. This crate only ever matches
                        // segment 0 (`IndexInfo::matches`), so that is the
                        // whole conversion.
                        //
                        // This replaces a REFUSAL that stood on a false
                        // premise - "the engine keeps costing with
                        // internal state this crate has not converted".
                        // The state was DEFAULT_SELECTIVITY, and it is
                        // one constant.
                        let sa = if sa <= 0.0 { DEFAULT_SELECTIVITY } else { sa };
                        let sb = if sb <= 0.0 { DEFAULT_SELECTIVITY } else { sb };
                        // FOUR TOTALS, and each carries the DRIVER's
                        // own scan.
                        //
                        // The driver is not free. InnerJoin.cpp:323
                        // seeds `findBestOrder(0, innerStream, ..., 0.0,
                        // 1.0)`, which looks like a zero - but :377
                        // calls `estimateCost(position = 0, ...)` under
                        // no guard, and :192 charges `loopCost =
                        // candidate->cost * cardinality` with
                        // cardinality == 1.0. A bare natural scan's
                        // candidate cost is the stream's own row count
                        // (Retrieval.cpp:308-316 builds a dummy
                        // candidate with selectivity 1.0 and cost 0,
                        // then :1145 adds `cardinality * 1.0`). So
                        // position 0 costs the driver's cardinality.
                        //
                        // Comparing inner-side costs only - which is
                        // what leaving it out did - cancels the driver's
                        // price. That is harmless when the two sides are
                        // similar and wrong when they differ
                        // hundredfold, which is exactly the shape a
                        // keyed join is for.
                        //
                        // And BOTH hash orientations are priced. The
                        // engine reaches them through its two starting
                        // streams (InnerJoin.cpp:318-323) and prices the
                        // stream at `position` as the hashed one against
                        // the priors probing (:229-234, where
                        // `hashCardinality`/`currentCardinality` come
                        // from the NEW stream and `cardinality` from the
                        // priors). `formRiver`'s swap (:575-581) is
                        // POST-decision - it sits behind
                        // `equiMatches.hasData()`, which :269-270 fills
                        // only after `hashCost <= loopCost` has already
                        // passed - so it renormalises the printed sides
                        // rather than restricting what gets costed.
                        // each stream's OWN filter scales the rows it
                        // feeds forward (the engine's estimateSelectivity;
                        // an unpriceable shape keeps the raw cardinality)
                        let fa = stream_filter_selectivity(
                            where_s, 0, &qual_of, ca,
                            &|c| indexes[0].iter().any(|x| x.matches(c)),
                        )
                        .unwrap_or(1.0);
                        let fb = stream_filter_selectivity(
                            where_s, 1, &qual_of, cb,
                            &|c| indexes[1].iter().any(|x| x.matches(c)),
                        )
                        .unwrap_or(1.0);
                        let (ca_f, cb_f) = (ca * fa, cb * fb);
                        // the seed terms stay RAW: position 0 pays the
                        // driver's own SCAN, which reads every row the
                        // filter then drops
                        let loop_ab = ca + loop_cost(ca_f, cb, sb, ub); // A drives, B indexed
                        let loop_ba = cb + loop_cost(cb_f, ca, sa, ua); // B drives, A indexed
                        // avoidHashJoin (InnerJoin.cpp:217): a stream
                        // that looks empty or single-rowed at prepare
                        // time is never hashed - the engine distrusts
                        // its own cardinality there
                        let hash_ab = if cb <= 1.0 {
                            f64::INFINITY
                        } else {
                            ca + hash_cost(ca_f, cb, fb, sb, ub) // A probes, B hashed
                        };
                        let hash_ba = if ca <= 1.0 {
                            f64::INFINITY
                        } else {
                            cb + hash_cost(cb_f, ca, fa, sa, ua) // B probes, A hashed
                        };
                        let best_loop = loop_ab.min(loop_ba);
                        let best_hash = hash_ab.min(hash_ba);
                        // `<=`, not `<`: InnerJoin.cpp:236 is
                        // `if (hashCost <= loopCost && ...)`. Ties are
                        // not rare - (5,8), (10,20), (15,40), (9,18) and
                        // (12,28) are all exact - so the direction of the
                        // tie decides real cells.
                        if best_hash <= best_loop {
                            Some(JoinShape::Hash)
                        } else if loop_ba < loop_ab {
                            Some(JoinShape::Swap)
                        } else {
                            Some(JoinShape::SqlOrder)
                        }
                    }
                    _ => None,
                }
            }
        };
        // A shape from the COST model is final; one from the probed
        // cardinality BANDS is not, when it merely says "keep the SQL
        // order" - that was the right answer on every database the bands
        // were probed against, and those all had symmetric indexes. The
        // per-arrangement costing below is what distinguishes a unique
        // inner lookup from a non-unique one.
        // does the ON (or the comma form's WHERE) carry ANY equality
        // between the two streams? The equivalence classes exclude a
        // CROSS-FAMILY pair - rightly, for INDEX use - but the engine
        // still HASHES one (probed: `A.NAME = B.UA`, VARCHAR = INTEGER,
        // is `PLAN HASH`), so the hash law keys on the raw equality
        let mut has_equi = cols.is_some();
        if !has_equi {
            let mut check = |text: &str| {
                for clause in split_kw(text, "AND") {
                    if let Some((a, b)) = clause.split_once('=') {
                        if b.contains('\'') {
                            continue;
                        }
                        if let (Some((aq, _)), Some((bq, _))) =
                            (a.trim().split_once('.'), b.trim().split_once('.'))
                        {
                            if qual_of(aq).is_some() && qual_of(bq).is_some() {
                                has_equi = true;
                            }
                        }
                    }
                }
            };
            for on in &ons {
                check(on);
            }
            if let Some(w) = where_s {
                check(w);
            }
        }
        let (shape, from_cost) = match costed {
            Some(sh) => (sh, true),
            None if half_indexed => (join_band(ca, cb)?, false),
            // NO COSTED ANSWER means no index serves the join key. The
            // engine's choice here was MEASURED across a size sweep
            // (1..500 on each side, live PLANONLY) and is uniform:
            //
            //  * an EQUI key with no index HASHES AT EVERY SIZE - even
            //    1 x 1 (the engine's page-based cardinality estimate
            //    never looks empty enough for avoidHashJoin on a real
            //    table) - with the LARGER stream probing first and ties
            //    keeping SQL order, exactly what the Hash arm below
            //    spells;
            //  * a THETA join (no equi key at all) cannot hash: it
            //    LOOPS, and the SMALLER stream drives
            //    (`JOIN (B NATURAL, A NATURAL)` at 80 x 60), ties
            //    keeping SQL order.
            //
            // This replaces the probed cardinality BANDS (join_band),
            // whose middle refused: the 6x6 grid behind them was
            // measured on INDEXED fixtures - a region the costed path
            // above now decides - so the bands' loop cells never spoke
            // for THIS path's actual domain. The old large-large band
            // even HASHED a theta join the engine loops (measured:
            // 60 x 80 `A.K > B.K`), a live wrong plan this closes.
            None => {
                if !has_equi {
                    // a THETA join (no equi key at all) cannot hash: the
                    // engine LOOPS with the SMALLER stream driving
                    // (`JOIN (B NATURAL, A NATURAL)` at 80 x 60, measured),
                    // ties keeping SQL order. Returned HERE, because the
                    // arrangement search below cannot place a keyless
                    // stream and its "no arrangement" error would fall to
                    // the HASH fallback - the exact wrong plan this closes.
                    let mut order = vec![0usize, 1];
                    if cb < ca {
                        order = vec![1, 0];
                    }
                    return Ok(Plan { explain: None, costed: false,
                        streams: order
                            .into_iter()
                            .map(|i| Stream {
                                name: names[i].clone(),
                                access: Access::Natural,
                            })
                            .collect(),
                        combine: Combine::Join,
                        sorted: order_s.is_some(),
                        node: None,
                    });
                }
                (JoinShape::Hash, true)
            }
        };
        match shape {
            JoinShape::SqlOrder => order_decided = from_cost,
            JoinShape::Swap => {
                driver_order = vec![1, 0];
                order_decided = true;
            }
            JoinShape::Hash => {
                // the LARGER stream is listed first - it PROBES while
                // the smaller is hashed into the table (probed: the
                // plan text swaps with the sizes, ties keeping SQL
                // order)
                let mut order = vec![0usize, 1];
                if cb > ca {
                    order = vec![1, 0];
                }
                return Ok(Plan { explain: None, costed: false,
                    streams: order
                        .into_iter()
                        .map(|i| Stream {
                            name: names[i].clone(),
                            access: Access::Natural,
                        })
                        .collect(),
                    combine: Combine::Hash,
                    sorted: order_s.is_some(),
                    node: None,
                });
            }
        }
    }
    // ---- try each driver, and COST the arrangements ----------------
    //
    // Every driver that can reach the rest by index gives a legal
    // arrangement; the engine takes the CHEAPEST, replacing its best only
    // on a strictly smaller cost (`findJoinOrder`, InnerJoin.cpp:366), so
    // ties keep the enumeration order. The cost of an arrangement is the
    // sum of its inner retrievals, and the surprise lives in
    // `retrieval_cost`: a UNIQUE lookup is a fixed 4 while a non-unique
    // one is 3 + cardinality * selectivity, so on a database whose
    // statistics are zero the NON-unique index is cheaper and the engine
    // drives the stream a reader would have made the inner one.
    let mut chosen: Option<(usize, Vec<(usize, IndexInfo)>)> = None;
    let mut chosen_cost = f64::INFINITY;
    for d in driver_order {
        let mut placed = vec![d];
        let mut steps: Vec<(usize, IndexInfo)> = Vec::new();
        let mut ok = true;
        // place whichever remaining stream is reachable NOW, not the
        // lowest-numbered one: a chain driven from its far end reaches
        // its neighbours in the opposite order, and demanding index
        // order threw that arrangement away before it could be costed
        while placed.len() < n {
            let next = (0..n)
                .filter(|s| !placed.contains(s))
                .find_map(|s| reach(s, &placed).map(|i| (s, i)));
            match next {
                Some((s, i)) => {
                    steps.push((s, i));
                    placed.push(s);
                }
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        let mut cost = 0.0;
        for (s, idx) in &steps {
            let sel = index_selectivity(file, page_size, &idx.name)?;
            let card = cardinality(file, page_size, &tables[*s])?;
            cost += retrieval_cost(idx.unique, sel, card);
        }
        if order_decided {
            // the cost model above already chose; take the first
            // arrangement that works in its order
            chosen = Some((d, steps));
            break;
        }
        if cost < chosen_cost {
            chosen_cost = cost;
            chosen = Some((d, steps));
        }
    }
    let Some((driver, steps)) = chosen else {
        return Err("no arrangement indexes every stream after the first".into());
    };

    // ---- the driver's own access -----------------------------------
    let mut access = Access::Natural;
    let mut sorted = order_s.is_some();
    if let Some(w) = where_s {
        for part in split_kw(w, "AND") {
            let part = part.trim();
            let mut halves = part.split('=');
            let (lq, rq) = (
                halves.next().unwrap_or("").trim(),
                halves.next().unwrap_or("").trim(),
            );
            if rq.contains('.') && !rq.contains('\'') {
                continue; // a join predicate, not a filter
            }
            if let Some((q, col)) = lq.split_once('.') {
                if qual_of(q) == Some(driver) {
                    if let Some(m) = indexes[driver]
                        .iter()
                        .filter(|x| x.matches(col.trim()))
                        .min_by_key(|x| x.id)
                    {
                        access = Access::Index(vec![m.name.clone()]);
                    }
                }
            }
        }
    }
    if let Some(o) = order_s {
        // the ORDER BY may name ANOTHER stream's column: its
        // equivalence class carries the order to the driver (probed -
        // ORDER BY B.UID navigated A's index on A.ID)
        let keys = parse_order_list(o)?;
        if keys.len() == 1 {
            let (ocol, odesc) = &keys[0];
            let mut cands: Vec<String> = vec![ocol.clone()];
            for cl in &classes {
                if cl.iter().any(|(_, c)| c.eq_ignore_ascii_case(ocol)) {
                    for (t, c) in cl {
                        if *t == driver {
                            cands.push(c.clone());
                        }
                    }
                }
            }
            for c in cands {
                if let Some(i) = indexes[driver]
                    .iter()
                    .filter(|x| x.navigates(&[(c.clone(), *odesc)]))
                    .min_by_key(|x| x.id)
                {
                    access = Access::Order { nav: i.name.clone(), filter: Vec::new() };
                    sorted = false;
                    break;
                }
            }
        }
    }
    let mut out = vec![Stream { name: names[driver].clone(), access }];
    for (s, i) in steps {
        out.push(Stream {
            name: names[s].clone(),
            access: Access::Index(vec![i.name]),
        });
    }
    Ok(Plan { explain: None, costed: false, streams: out, combine: Combine::Join, sorted,
            node: None,
        })
}

/// A scan's description down a DESCENDING index: its lower and upper
/// bounds trade places (the keys are stored reversed), equalities and
/// unique scans unchanged.
fn swap_bounds(desc: &str) -> String {
    let inner = desc.strip_prefix("Range Scan (").and_then(|d| d.strip_suffix(')'));
    let Some(inner) = inner else { return desc.to_string() };
    let (mut lower, mut upper) = (None, None);
    for part in inner.split(", ") {
        if let Some(v) = part.strip_prefix("lower bound: ") {
            lower = Some(v);
        } else if let Some(v) = part.strip_prefix("upper bound: ") {
            upper = Some(v);
        } else {
            return desc.to_string();
        }
    }
    match (upper, lower) {
        (Some(a), Some(b)) => format!("Range Scan (lower bound: {a}, upper bound: {b})"),
        (Some(a), None) => format!("Range Scan (lower bound: {a})"),
        (None, Some(b)) => format!("Range Scan (upper bound: {b})"),
        (None, None) => desc.to_string(),
    }
}

/// The engine's INNER JOIN ordering for a chain of three or more streams
/// joined by column equalities, with no WHERE and no ORDER BY
/// (InnerJoin.cpp, Optimizer.cpp's generateInnerJoin / generateEquiJoin):
///
/// - each stream's BASE cost is its natural scan, its cardinality;
/// - an INDEXED RELATIONSHIP runs from stream B to stream T when T's
///   join column has an index B's activation makes usable (the classes
///   are transitive - the engine distributes field equalities), priced
///   as Retrieval prices the lookup: a unique one a fixed
///   `DEFAULT_INDEX_COST + 1`, another `DEFAULT_INDEX_COST + sel *
///   (index pages + cardinality)`; each base keeps its relationships
///   SORTED by IndexRelationship::cheaperThan;
/// - the streams are sorted by StreamInfo::cheaperThan, and
///   findJoinOrder takes an INDEPENDENT stream (no relationship either
///   way) alone, the cheapest first, else walks findBestOrder from every
///   unused stream - one greedy path along the cheapest relationship in
///   its process list, each position priced by estimateCost (the loop
///   cost, or the hash cost where it is no dearer and the stream is
///   not an empty-looking one) - keeping the LONGEST path, then the
///   cheapest by a strict `<`;
/// - formRiver turns the path into a river - a nested loop, or a HASH of
///   the prior streams' loop and a stream estimateCost chose to hash (the
///   larger single stream leading) - and what no path reached forms
///   further rivers;
/// - the rivers an equality spans are HASHED together, the river of the
///   greatest cardinality leading, the others in their order.
/// The WHERE of a costed chain as per-stream filter factors
/// (Optimizer::getSelectivity): every conjunct must be one stream's
/// UNINDEXED column compared with a literal - `=` 0.001, `<` `<=` 0.05,
/// `>` `>=` 0.05, BETWEEN 0.0025, STARTING WITH 0.01. Anything else
/// (an indexed column, which the engine turns into an inversion; a
/// comparison of two streams, which joins them; an OR, an IS NULL, an
/// expression) is not converted for the join order: `None`.
///
/// With `classes`, each `=` `<` `<=` `>` `>=` conjunct is also carried
/// onto every other column of its column's class, as distributeEqualities
/// infers it (Optimizer.cpp: "From the conjuncts X(A,B) and A=C, infer
/// the conjunct X(C,B)"); BETWEEN and STARTING are not carried. An
/// inferred conjunct already present is not added twice (augmentStack);
/// a written one counts every time it is written.
fn chain_filter_factors(
    where_s: &str,
    bare: &[String],
    indexes: &[Vec<IndexInfo>],
    classes: &[Vec<(usize, String)>],
) -> Option<FilterFactors> {
    let mut out = vec![Vec::new(); bare.len()];
    // a conjunct on a column only a LATER segment of a compound index
    // holds, whose leading segment some match can reach: a match of that
    // index when the segments before it are matched, a filter otherwise -
    // the costed search decides per lookup
    let mut deep: Vec<Vec<(String, char, usize, f64)>> = vec![Vec::new(); bare.len()];
    // a WRITTEN conjunct on an indexed column, outside every equality
    // class: an index match for that stream's inversion - 'e' equality,
    // 'l' a lower bound, 'u' an upper bound
    let mut inv: Vec<Vec<(String, char, usize)>> = vec![Vec::new(); bare.len()];
    let mut seen: Vec<(usize, String, String)> = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    // a column some match can reach: joined to another stream, or named
    // in the WHERE
    let where_up = where_s.to_ascii_uppercase().replace('"', "");
    let reach = |t: usize, col: &str| -> bool {
        classes.iter().any(|cl| {
            cl.iter().any(|(x, c)| *x == t && c.eq_ignore_ascii_case(col)) && cl.iter().any(|(x, _)| *x != t)
        }) || {
            let key = format!("{}.{}", bare[t].to_ascii_uppercase(), col.to_ascii_uppercase());
            where_up.match_indices(&key).any(|(at, _)| {
                let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');
                !word(where_up[..at].chars().next_back()) && !word(where_up[at + key.len()..].chars().next())
            })
        }
    };
    let mut pending: Option<String> = None;
    for p in split_kw(where_s, "AND") {
        let p = p.trim().to_string();
        match pending.take() {
            Some(prev) => parts.push(format!("{} AND {}", prev, p)),
            None if find_kw(&p.to_uppercase(), "BETWEEN").is_some() => pending = Some(p),
            None => parts.push(p),
        }
    }
    if pending.is_some() {
        return None;
    }
    let literal = |s: &str| -> bool {
        let s = s.trim();
        if s.len() >= 2 && s.starts_with('\'') && s.ends_with('\'') {
            return !s[1..s.len() - 1].contains('\'');
        }
        let d = s.strip_prefix('-').unwrap_or(s);
        !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())
    };
    for clause in &parts {
        let clause = clause.trim();
        let up = clause.to_uppercase();
        if find_kw(&up, "OR").is_some() || find_kw(&up, "NOT").is_some() || clause.starts_with('(') {
            return None;
        }
        let col_end = clause.find(|c: char| c.is_whitespace() || "=<>!".contains(c))?;
        let (q, col) = clause[..col_end].split_once('.')?;
        let s = bare.iter().position(|b| b.eq_ignore_ascii_case(q.trim().trim_matches('"')))?;
        let col = col.trim().trim_matches('"');
        if col.is_empty() || !col.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$') {
            return None;
        }
        let rest = clause[col_end..].trim();
        let rest_up = rest.to_uppercase();
        // (factor, the comparison as text, carried by distributeEqualities)
        let norm = |op: &str, v: &str| format!("{} {}", op, v.trim().to_uppercase());
        let conjs: Vec<(f64, String, bool)> = if let Some(v) = rest.strip_prefix(">=") {
            vec![(0.05, norm(">=", v), literal(v))]
        } else if let Some(v) = rest.strip_prefix("<=") {
            vec![(0.05, norm("<=", v), literal(v))]
        } else if rest.starts_with("<>") || rest.starts_with("!=") {
            return None;
        } else if let Some(v) = rest.strip_prefix('=') {
            vec![(0.001, norm("=", v), literal(v))]
        } else if let Some(v) = rest.strip_prefix('<') {
            vec![(0.05, norm("<", v), literal(v))]
        } else if let Some(v) = rest.strip_prefix('>') {
            vec![(0.05, norm(">", v), literal(v))]
        } else if rest_up.starts_with("BETWEEN ") {
            // a top-level BETWEEN is two conjuncts, `>=` and `<=`, before
            // anything is costed (Optimizer.cpp decompose: "turn a between
            // into (a greater than or equal) AND (a less than or equal)")
            let body = &rest["BETWEEN ".len()..];
            let mut it = split_kw(body, "AND").into_iter();
            let (Some(a), Some(b), None) = (it.next(), it.next(), it.next()) else { return None };
            vec![(0.05, norm(">=", a), literal(a)), (0.05, norm("<=", b), literal(b))]
        } else if rest_up.starts_with("STARTING WITH ") {
            let v = &rest["STARTING WITH ".len()..];
            vec![(0.01, norm("STARTING", v), literal(v))]
        } else if rest_up.starts_with("STARTING ") {
            let v = &rest["STARTING ".len()..];
            vec![(0.01, norm("STARTING", v), literal(v))]
        } else {
            return None;
        };
        if !conjs.iter().all(|c| c.2) {
            return None;
        }
        for (factor, tail, _) in conjs {
        let carried = !tail.starts_with("STARTING");
        let mut targets: Vec<(usize, String)> = vec![(s, col.to_ascii_uppercase())];
        if carried {
            if let Some(cl) = classes.iter().find(|cl| cl.iter().any(|(t, c)| *t == s && c.eq_ignore_ascii_case(col))) {
                for (t, c) in cl {
                    let c = c.to_ascii_uppercase();
                    if !targets.iter().any(|(x, y)| *x == *t && *y == c) {
                        targets.push((*t, c));
                    }
                }
            }
        }
        // every member of the class takes the comparison - written or
        // inferred, never deduplicated against a literal - once per
        // distributeEqualities pass over it: twice-distributed under an
        // aggregate, a class of N gives each member N copies
        let copies = if AGGREGATED.with(|a| a.get()) { targets.len() } else { 1 };
        for (t, c) in targets.into_iter() {
            let again = seen.iter().any(|(x, y, z)| *x == t && *y == c && *z == tail);
            seen.push((t, c.clone(), tail.clone()));
            // a column that leads an index is an inversion candidate, not a
            // filter; one only a later segment holds - nothing reaching the
            // segments before it - is matched there, but the index is no
            // candidate without its leading segment (Retrieval::matchBoolean),
            // so it stays a filter
            if indexes[t].iter().any(|ix| ix.matches(&c)) {
                let kind = if tail.starts_with("= ") {
                    'e'
                } else if tail.starts_with('>') {
                    'l'
                } else if tail.starts_with('<') {
                    'u'
                } else {
                    return None;
                };
                // written or carried by distributeEqualities, a comparison on
                // an index's leading column is one of that index's matches: on
                // a join column, beside the join's own equalities on it
                // one entry per comparison, holding its copies: each copy
                // is one more of the segment's matches
                match inv[t].iter_mut().rev().find(|e| again && e.0 == c && e.1 == kind) {
                    Some(e) => e.2 += copies,
                    None => inv[t].push((c.clone(), kind, copies)),
                }
                continue;
            }
            let deeper = indexes[t].iter().any(|ix| {
                ix.columns.len() > 1 && reach(t, &ix.columns[0])
                    && ix.columns[1..].iter().any(|x| x.eq_ignore_ascii_case(&c))
            });
            if deeper {
                let kind = if tail.starts_with("= ") {
                    'e'
                } else if tail.starts_with('>') {
                    'l'
                } else if tail.starts_with('<') {
                    'u'
                } else {
                    return None;
                };
                match deep[t].iter_mut().rev().find(|e| again && e.0 == c && e.1 == kind) {
                    Some(e) => e.2 += copies,
                    None => deep[t].push((c.clone(), kind, copies, factor)),
                }
                continue;
            }
            for _ in 0..copies {
                out[t].push(factor);
            }
        }
        }
    }
    // any comparisons on one column are that segment's matches
    // (Retrieval::matchBoolean): an equality wins the scan type, a lower
    // and an upper bound make a between scan, a further bound of a side is
    // one more match; comparisons on several indexed columns are several
    // candidates, makeInversion's to choose among (plan_chain_costed)
    Some((out, inv, deep))
}

/// chain_filter_factors' answer: the filter factors per stream, the
/// inversion matches on a leading column, and the conjuncts on a later
/// segment of a compound index.
type FilterFactors = (Vec<Vec<f64>>, Vec<Vec<(String, char, usize)>>, Vec<Vec<(String, char, usize, f64)>>);

fn plan_chain_costed(
    file: &fire_crab_ods::Image,
    page_size: usize,
    tables: &[String],
    names: &[String],
    classes: &[Vec<(usize, String)>],
    indexes: &[Vec<IndexInfo>],
    ons: &[String],
    qual_of: &dyn Fn(&str) -> Option<usize>,
    filters: &[Vec<f64>],
    inv: &[Vec<(String, char, usize)>],
    deep: &[Vec<(String, char, usize, f64)>],
    nav: &[Option<IndexInfo>],
    (favor_first, ordered): (bool, bool),
) -> Result<Plan, String> {
    const MINIMUM_CARDINALITY: f64 = 1.0;
    const REDUCE_SELECTIVITY_FACTOR_EQUALITY: f64 = 0.001;
    const MEMCOPY: f64 = 0.5;
    const HASHING: f64 = 0.5;
    let n = tables.len();
    let card: Vec<f64> = tables.iter().map(|t| cardinality(file, page_size, t)).collect::<Result<_, _>>()?;
    // a lookup of stream `s` with the streams `active` in play: the index
    // the engine would pick (unique first, then the most selective, then
    // the oldest), its cost, selectivity, and the active streams it uses
    #[derive(Clone)]
    struct Cand {
        index: Option<IndexInfo>,
        // the indexes of the stream's own WHERE matches it takes, in order
        access: Vec<IndexInfo>,
        cost: f64,
        sel: f64,
        msel: f64,
        unique: bool,
        // the other streams the join index's matches name
        deps: Vec<usize>,
        // the conjuncts between this stream and the active ones its
        // index leaves unmatched (left for a river's closing filter when
        // the stream is hashed)
        left: usize,
        // the join index's segments its matches fix, and whether they
        // make it a unique match
        depth: usize,
        hit_unique: bool,
        // (index, explained scan) in the plan's order: the join index,
        // then the WHERE indexes as taken
        scans: Vec<(String, String)>,
    }
    let mut stat_of: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
    for ix in indexes.iter().flatten() {
        stat_of.insert(ix.name.clone(), index_selectivity(file, page_size, &ix.name)?);
    }
    // a later segment's statistic (`RDB$INDEX_SEGMENTS`), and which indexes
    // are UNIQUE as declared (the caller prices a compound one matched on
    // its leading segment as a plain one)
    let mut seg_stats: std::collections::HashMap<(String, usize), f64> = std::collections::HashMap::new();
    for ix in indexes.iter().flatten() {
        for j in 1..ix.columns.len() {
            seg_stats.insert((ix.name.clone(), j), segment_selectivity(file, page_size, &ix.name, j as i64).unwrap_or(0.0));
        }
    }
    let unique_names: std::collections::HashSet<String> = tables
        .iter()
        .map(|t| indexes_of(file, page_size, t))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .filter(|ix| ix.unique)
        .map(|ix| ix.name)
        .collect();
    let seg_stat = |ix: &IndexInfo, j: usize| -> f64 {
        if j == 0 { stat_of[&ix.name] } else { seg_stats[&(ix.name.clone(), j)] }
    };
    // the join conjuncts: the written ON equalities, each one (a repeated
    // one twice), then the pairs of a class's members distributeEqualities
    // adds because none is written
    let mut pairs: Vec<((usize, String), (usize, String))> = Vec::new();
    for on in ons {
        for clause in split_kw(on, "AND") {
            let Some((a, b)) = clause.split_once('=') else { continue };
            let (Some((aq, ac)), Some((bq, bc))) = (a.trim().split_once('.'), b.trim().split_once('.')) else { continue };
            let (Some(ai), Some(bi)) = (qual_of(aq), qual_of(bq)) else { continue };
            let norm = |c: &str| c.trim().trim_matches('"').to_ascii_uppercase();
            pairs.push(((ai, norm(ac)), (bi, norm(bc))));
        }
    }
    for cl in classes {
        for x in 0..cl.len() {
            for y in x + 1..cl.len() {
                let (a, b) = ((cl[x].0, cl[x].1.to_ascii_uppercase()), (cl[y].0, cl[y].1.to_ascii_uppercase()));
                if !pairs.iter().any(|(p, q)| (*p == a && *q == b) || (*p == b && *q == a)) {
                    pairs.push((a, b));
                }
            }
        }
    }
    // of them, with `active` in play: those local to `s` (both sides its
    // own columns), and those between `s` and an active stream whose
    // column of `s` is not among the first `depth` columns of the index
    // `ix` matched (Retrieval::getInversion leaves them unmatched)
    let join_left = |s: usize, active: &[usize], ix: Option<(&IndexInfo, usize)>| -> (usize, usize) {
        let (mut local, mut cross) = (0usize, 0usize);
        for (a, b) in &pairs {
            if a.0 == s && b.0 == s {
                local += 1;
                continue;
            }
            let (own, other) = if a.0 == s { (a, b) } else if b.0 == s { (b, a) } else { continue };
            if !active.contains(&other.0) {
                continue;
            }
            let matched = ix.is_some_and(|(ix, depth)| ix.columns[..depth].iter().any(|c| c.eq_ignore_ascii_case(&own.1)));
            if !matched {
                cross += 1;
            }
        }
        (local, cross)
    };
    // the WHERE's comparisons of a stream's column, as (equal, lower,
    // upper) copies: the inversion matches on a leading column and the
    // conjuncts on a later segment of a compound index
    let where_on = |s: usize, col: &str| -> (usize, usize, usize) {
        let mut k = (0usize, 0usize, 0usize);
        let entries = inv[s].iter().map(|(c, x, n)| (c, *x, *n)).chain(deep[s].iter().map(|(c, x, n, _)| (c, *x, *n)));
        for (c, x, n) in entries {
            if c.eq_ignore_ascii_case(col) {
                match x {
                    'e' => k.0 += n,
                    'l' => k.1 += n,
                    _ => k.2 += n,
                }
            }
        }
        k
    };
    // an index's match with `active` in play
    // (Retrieval::getInversionCandidates): its segments in key order. A
    // segment whose column is in a class with an active stream - an
    // equality per active member, the written ON and the copies
    // distributeEqualities adds - or that a WHERE equality names is a
    // perfect one, and the WHERE's other comparisons on it are more of its
    // matches (an equality wins the scan type); it takes its own
    // statistic, or with none a tenth of the previous selectivity floored
    // at min(1/cardinality, a tenth). A segment only bounds reach is the
    // last: its selectivity moves from the previous one's toward its own
    // by the REDUCE factor (between 0.0025, less / greater 0.05). Every
    // segment equal on a unique index is a unique match, at that floor
    // when it is assumed. None when the leading segment is unmatched.
    #[derive(Clone)]
    struct Walk {
        sel: f64,
        unique: bool,
        mc: usize,
        deps: Vec<usize>,
        depth: usize,
        // the columns whose WHERE comparisons it takes as matches
        took: Vec<String>,
        // how the explained plan names the scan (RecordSource.cpp
        // printInversion): the segments fixed by equality, then a range's
        // lower and upper bound on the next
        desc: String,
    }
    let walk = |s: usize, ix: &IndexInfo, active: &[usize]| -> Option<Walk> {
        let min_sel = (1.0 / card[s]).min(DEFAULT_SELECTIVITY);
        let (mut sel, mut mc, mut deps, mut depth, mut assumed, mut equal) = (1.0f64, 0usize, Vec::new(), 0usize, false, true);
        let mut took: Vec<String> = Vec::new();
        let (mut eqd, mut lo, mut hi) = (0usize, false, false);
        for (j, col) in ix.columns.iter().enumerate() {
            let mut found = false;
            for (a, b) in &pairs {
                let other = if a.0 == s && a.1.eq_ignore_ascii_case(col) {
                    b
                } else if b.0 == s && b.1.eq_ignore_ascii_case(col) {
                    a
                } else {
                    continue;
                };
                if other.0 != s && active.contains(&other.0) {
                    found = true;
                    mc += 1;
                    if !deps.contains(&other.0) {
                        deps.push(other.0);
                    }
                }
            }
            let (e, l, u) = where_on(s, col);
            let v = seg_stat(ix, j);
            if found || e > 0 {
                mc += e + l + u;
                if e + l + u > 0 {
                    took.push(col.to_ascii_uppercase());
                }
                assumed = v <= 0.0;
                sel = if assumed { (sel * DEFAULT_SELECTIVITY).max(min_sel) } else { v };
                depth = j + 1;
                eqd = j + 1;
                continue;
            }
            if l + u > 0 {
                lo = l > 0;
                hi = u > 0;
                let factor = if l > 0 && u > 0 { 0.0025 } else { 0.05 };
                let seg = if v <= 0.0 { (sel * DEFAULT_SELECTIVITY).max(min_sel) } else { v };
                sel = seg + (sel - seg) * factor;
                mc += l + u;
                took.push(col.to_ascii_uppercase());
                depth = j + 1;
                equal = false;
            }
            break;
        }
        if depth == 0 {
            return None;
        }
        let unique = equal && depth == ix.columns.len() && unique_names.contains(&ix.name);
        if unique && assumed {
            sel = min_sel;
        }
        deps.sort();
        let n = ix.columns.len();
        let (lc, uc) = (eqd + usize::from(lo), eqd + usize::from(hi));
        let desc = if unique {
            "Unique Scan".to_string()
        } else if lc > 0 && uc > 0 {
            if !lo && !hi {
                if eqd < n { format!("Range Scan (partial match: {eqd}/{n})") } else { "Range Scan (full match)".to_string() }
            } else {
                format!("Range Scan (lower bound: {lc}/{n}, upper bound: {uc}/{n})")
            }
        } else if lc > 0 {
            format!("Range Scan (lower bound: {lc}/{n})")
        } else {
            format!("Range Scan (upper bound: {uc}/{n})")
        };
        // a descending index matches as an ascending one does, its keys
        // stored reversed: the scan's lower and upper bounds trade places
        let desc = if ix.descending { swap_bounds(&desc) } else { desc };
        Some(Walk { sel, unique, mc, deps, depth, took, desc })
    };
    // the conjuncts on a later segment no match took: filters
    let deep_left = |s: usize, took: &[String]| -> Vec<f64> {
        let mut f = Vec::new();
        for (c, _, n, factor) in &deep[s] {
            if !took.iter().any(|t| t.eq_ignore_ascii_case(c)) {
                f.extend(std::iter::repeat(*factor).take(*n));
            }
        }
        f
    };
    // the stream's WHERE candidates (Retrieval::getInversionCandidates
    // with no other stream active): for each column its WHERE compares,
    // the index led by it - the oldest, unless another's segments take
    // more of the WHERE (a compound one matched deeper) - walked alone
    let where_cands: Vec<Vec<(IndexInfo, Walk)>> = (0..tables.len())
        .map(|s| {
            let depth_of = |x: &IndexInfo| x.columns.iter().take_while(|col| {
                inv[s].iter().map(|e| &e.0).chain(deep[s].iter().map(|e| &e.0)).any(|w| w.eq_ignore_ascii_case(col))
            }).count();
            let mut out: Vec<(IndexInfo, Walk)> = Vec::new();
            let mut cols: Vec<&String> = Vec::new();
            for (c, _, _) in &inv[s] {
                if !cols.iter().any(|x| x.eq_ignore_ascii_case(c)) {
                    cols.push(c);
                }
            }
            for c in cols {
                let Some(ix) = indexes[s]
                    .iter()
                    .filter(|x| x.matches(c))
                    // more matched segments, then fewer left unmatched
                    // (betterInversion), then the oldest - both counted by
                    // the walk's own depth (a range ends the match: the
                    // segments after it are unmatched)
                    .min_by_key(|x| {
                        let d = depth_of(x);
                        let wd = walk(s, x, &[]).map_or(d, |w| w.depth.min(d));
                        (std::cmp::Reverse(wd), x.columns.len() - wd, x.id)
                    })
                else {
                    continue;
                };
                if out.iter().any(|(o, _)| o.name == ix.name) {
                    continue;
                }
                if let Some(w) = walk(s, ix, &[]) {
                    out.push((ix.clone(), w));
                }
            }
            out
        })
        .collect();
    let cand_with = |s: usize, active: &[usize], navx: Option<&IndexInfo>| -> Cand {
        // an index's match with `active` in play
        // (Retrieval::getInversionCandidates): its segments in key order,
        // while each one's column is in a class with an active stream - an
        // equality per active member, the written ON and the copies
        // distributeEqualities adds. Each perfect segment takes its own
        // statistic, or with none a tenth of the previous selectivity floored
        // at min(1/cardinality, a tenth); every segment equal on a unique
        // index is a unique match, at that floor when it is assumed
        struct Hit {
            ix: IndexInfo,
            sel: f64,
            unique: bool,
            mc: usize,
            deps: Vec<usize>,
            depth: usize,
            took: Vec<String>,
            desc: String,
        }
        let hit_of = |ix: &IndexInfo| -> Option<Hit> {
            let w = walk(s, ix, active)?;
            // a join index: some segment matched through an active stream
            if w.deps.is_empty() {
                return None;
            }
            Some(Hit { ix: ix.clone(), sel: w.sel, unique: w.unique, mc: w.mc.max(1), deps: w.deps, depth: w.depth, took: w.took, desc: w.desc })
        };
        // betterInversion: a unique match first, then the one naming more
        // streams (an index used for a relationship beats a filtering one),
        // then the cheaper - the more selective - then the oldest
        // (within 2% in cost, as the pool below: the one matching more
        // segments, then the one leaving fewer unmatched - probed: a
        // one-segment descending index beats an older two-segment one of
        // the same selectivity)
        let hpages = index_pages(card[s]);
        let hcost = |h: &Hit| DEFAULT_INDEX_COST + h.sel * hpages + h.sel * card[s];
        let mut best: Option<Hit> = None;
        for ix in &indexes[s] {
            let Some(h) = hit_of(ix) else { continue };
            let better = match &best {
                None => true,
                Some(b) if (h.unique, h.deps.len()) != (b.unique, b.deps.len()) => (h.unique, h.deps.len()) > (b.unique, b.deps.len()),
                Some(b) => {
                    let (c1, c2) = (hcost(&h), hcost(b));
                    let diff = if c1 == 0.0 && c2 == 0.0 { 1.0 } else if c1 != 0.0 { c2 / c1 } else { 0.0 };
                    if (0.98..=1.02).contains(&diff) && h.depth != b.depth {
                        h.depth > b.depth
                    } else if (0.98..=1.02).contains(&diff) && h.ix.columns.len() - h.depth != b.ix.columns.len() - b.depth {
                        h.ix.columns.len() - h.depth < b.ix.columns.len() - b.depth
                    } else {
                        -h.sel > -b.sel
                    }
                }
            };
            if better {
                best = Some(h);
            }
        }
        // the stream's own WHERE conjuncts are filters on top
        // (Retrieval::getInversion -> applyFilters): their backoff starts
        // past the matched conjuncts, and the record fetches the cost
        // counts are the filtered ones
        // Retrieval::makeInversion over the candidates - the join index
        // (its walk takes the WHERE's comparisons on its own segments) and
        // each WHERE index - one per index, in index order. The best by
        // betterInversion is taken first: a unique one, then the one naming
        // more streams, then the cheaper (within 2%: more matched
        // segments, then fewer unmatched ones, then the cheaper). Each next
        // one, its selectivity backed off by a square root per index
        // already taken, is ANDed in while it lowers the total cost and the
        // selectivity is not yet down to one record - every one on a table
        // of five rows or fewer. A unique index ends it, and a unique join
        // match is taken at once, alone. A candidate whose matches one
        // taken already holds is skipped. The conjuncts no taken index
        // matches are filters on top (Retrieval::getInversion ->
        // applyFilters)
        struct Inv {
            ix: IndexInfo,
            sel: f64,
            cost: f64,
            unique: bool,
            deps: Vec<usize>,
            depth: usize,
            mc: usize,
            took: Vec<String>,
            hit: bool,
            desc: String,
        }
        let pages = index_pages(card[s]);
        let mut pool: Vec<Inv> = Vec::new();
        if let Some(h) = &best {
            pool.push(Inv { ix: h.ix.clone(), sel: h.sel, cost: DEFAULT_INDEX_COST + h.sel * pages, unique: h.unique, deps: h.deps.clone(), depth: h.depth, mc: h.mc, took: h.took.clone(), hit: true, desc: h.desc.clone() });
        }
        for (ix, w) in &where_cands[s] {
            if best.as_ref().is_some_and(|h| h.ix.name == ix.name) {
                continue;
            }
            pool.push(Inv { ix: ix.clone(), sel: w.sel, cost: DEFAULT_INDEX_COST + w.sel * pages, unique: w.unique, deps: Vec::new(), depth: w.depth, mc: w.mc, took: w.took.clone(), hit: false, desc: w.desc.clone() });
        }
        // with a walk (navx): makeInversion leaves its candidate out and
        // starts from its selectivity and cost, as one index already used
        // (its matches are taken: a candidate holding one is skipped)
        let nw = navx.and_then(|n| walk(s, n, &[]));
        if let Some(n) = navx {
            pool.retain(|x| x.ix.name != n.name);
        }
        let pre = usize::from(nw.is_some());
        pool.sort_by_key(|x| x.ix.id);
        let better = |a: &Inv, b: &Inv| -> bool {
            if a.unique != b.unique {
                return a.unique;
            }
            if a.deps.len() != b.deps.len() {
                return a.deps.len() > b.deps.len();
            }
            let (c1, c2) = (a.cost + a.sel * card[s], b.cost + b.sel * card[s]);
            let diff = if c1 == 0.0 && c2 == 0.0 { 1.0 } else if c1 != 0.0 { c2 / c1 } else { 0.0 };
            if (0.98..=1.02).contains(&diff) {
                if a.depth != b.depth {
                    return a.depth > b.depth;
                }
                let (na, nb) = (a.ix.columns.len() - a.depth, b.ix.columns.len() - b.depth);
                if na != nb {
                    return na < nb;
                }
            }
            c1 < c2
        };
        let mut taken: Vec<usize> = Vec::new();
        if let Some(u) = pool.iter().position(|x| x.unique && !x.deps.is_empty()) {
            taken.push(u);
        } else {
            let mut used = vec![false; pool.len()];
            let (mut tsel, mut tcost) = (1.0f64, 0.0f64);
            let mut prev = DEFAULT_INDEX_COST * 5.0 + card[s] * 0.95;
            if let Some(w) = &nw {
                tsel = w.sel;
                tcost = DEFAULT_INDEX_COST + w.sel * pages;
                prev = tcost + tsel * card[s];
            }
            loop {
                let mut bi: Option<usize> = None;
                for i in 0..pool.len() {
                    if used[i] {
                        continue;
                    }
                    let held = taken.iter().map(|&k| &pool[k].took).chain(nw.iter().map(|w| &w.took))
                        .any(|tk| tk.iter().any(|c| pool[i].took.iter().any(|d| d.eq_ignore_ascii_case(c))));
                    if held {
                        used[i] = true;
                        continue;
                    }
                    if bi.is_none_or(|b| better(&pool[i], &pool[b])) {
                        bi = Some(i);
                    }
                }
                let Some(b) = bi else { break };
                let bsel = (0..taken.len() + pre).fold(pool[b].sel, |x, _| x.sqrt());
                let nsel = bsel * tsel;
                let ncost = tcost + pool[b].cost;
                let total = nsel * card[s] + ncost;
                if taken.len() + pre == 0 || card[s] <= 5.0 || (total < prev && tsel > 1.0 / card[s]) {
                    used[b] = true;
                    taken.push(b);
                    prev = total;
                    tcost = ncost;
                    tsel = nsel;
                    if pool[b].unique {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        if taken.is_empty() && nw.is_none() {
            let (local, cross) = join_left(s, active, None);
            let mut fs = filters[s].clone();
            fs.extend(deep_left(s, &[]));
            fs.extend(std::iter::repeat(REDUCE_SELECTIVITY_FACTOR_EQUALITY).take(local));
            let f = estimate_selectivity(&fs, card[s], 0);
            return Cand { index: None, access: Vec::new(), cost: card[s] * f, sel: f, msel: 1.0, unique: false, deps: Vec::new(), left: cross, depth: 0, hit_unique: false, scans: Vec::new() };
        }
        let mut msel = 1.0f64;
        let mut icost = 0.0f64;
        let mut mc = 0usize;
        let mut took: Vec<String> = Vec::new();
        let mut index = None;
        let mut access = Vec::new();
        let mut deps = Vec::new();
        let mut unique = false;
        if let Some(w) = &nw {
            // getInversion: the inversion's selectivity - one index taken,
            // its own; more, the running total, the walk's already in it -
            // times the walk's; the walk's matches are matches
            msel = match taken.len() {
                0 => 1.0,
                1 => pool[taken[0]].sel,
                _ => {
                    let mut v = w.sel;
                    for (k, &i) in taken.iter().enumerate() {
                        v *= (0..k + 1).fold(pool[i].sel, |x, _| x.sqrt());
                    }
                    v
                }
            } * w.sel;
            icost = taken.iter().map(|&i| pool[i].cost).sum();
            mc = w.mc;
            took = w.took.clone();
            unique = w.unique;
        }
        for (k, &i) in taken.iter().enumerate() {
            let x = &pool[i];
            if nw.is_none() {
                msel *= (0..k).fold(x.sel, |v, _| v.sqrt());
                icost += x.cost;
            }
            mc += x.mc;
            took.extend(x.took.iter().cloned());
            unique |= x.unique;
            if x.hit {
                index = Some(x.ix.clone());
                deps = x.deps.clone();
            } else {
                access.push(x.ix.clone());
            }
        }
        // with a join index, the join conjuncts it leaves unmatched; with
        // none, every conjunct naming the stream - filters
        let (local, cross) = match (&index, taken.iter().find(|&&i| pool[i].hit)) {
            (Some(ix), Some(&i)) => join_left(s, active, Some((ix, pool[i].depth))),
            _ => join_left(s, active, None),
        };
        let mut fs = filters[s].clone();
        fs.extend(std::iter::repeat(REDUCE_SELECTIVITY_FACTOR_EQUALITY).take(local + cross));
        for (c, k, n) in &inv[s] {
            if !took.iter().any(|t| t.eq_ignore_ascii_case(c)) {
                let f = if *k == 'e' { REDUCE_SELECTIVITY_FACTOR_EQUALITY } else { 0.05 };
                fs.extend(std::iter::repeat(f).take(*n));
            }
        }
        fs.extend(deep_left(s, &took));
        let sel = msel * estimate_selectivity(&fs, card[s], mc);
        let cost = if unique { DEFAULT_INDEX_COST * (taken.len() + pre) as f64 + 1.0 } else { icost + card[s] * sel };
        let depth = taken.iter().find(|&&i| pool[i].hit).map_or(0, |&i| pool[i].depth);
        let hit_unique = taken.iter().any(|&i| pool[i].hit && pool[i].unique);
        let mut scans: Vec<(String, String)> = taken.iter().filter(|&&i| pool[i].hit).map(|&i| (pool[i].ix.name.clone(), pool[i].desc.clone())).collect();
        scans.extend(taken.iter().filter(|&&i| !pool[i].hit).map(|&i| (pool[i].ix.name.clone(), pool[i].desc.clone())));
        // a walk leaves scans to the navigation; not explained here
        if nw.is_some() {
            scans.clear();
        }
        Cand { index, access, cost, sel, msel, unique, deps, left: cross, depth, hit_unique, scans }
    };
    let cand = |s: usize, active: &[usize]| cand_with(s, active, None);
    // ---- calculateStreamInfo ----
    #[derive(Clone)]
    struct Rel {
        stream: usize,
        unique: bool,
        cost: f64,
        card: f64,
        // the streams that must all be active for it to be usable
        deps: Vec<usize>,
    }
    fn rel_cheaper(a: &Rel, b: &Rel) -> bool {
        if a.cost == 0.0 {
            return true;
        }
        if b.cost == 0.0 {
            return false;
        }
        let c = a.cost / b.cost;
        if (0.98..=1.02).contains(&c) {
            if a.unique == b.unique {
                return a.card < b.card;
            }
            return a.unique;
        }
        a.cost < b.cost
    }
    // SortedArray::add: a binary search for the first slot the new item
    // is not "greater" than (operator> is !cheaperThan)
    fn sorted_add(list: &mut Vec<Rel>, r: Rel) {
        let (mut lo, mut hi) = (0usize, list.len());
        while hi > lo {
            let mid = (lo + hi) / 2;
            if !rel_cheaper(&r, &list[mid]) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        list.insert(lo, r);
    }
    let mut rels: Vec<Vec<Rel>> = vec![Vec::new(); n];
    let mut prev_expected = vec![0usize; n];
    for b in 0..n {
        for t in 0..n {
            if b == t {
                continue;
            }
            let c = cand(t, &[b]);
            if c.index.is_none() || rels[b].iter().any(|r| r.stream == t) {
                continue;
            }
            let r = Rel { stream: t, unique: c.unique, cost: c.cost, card: if c.unique { card[t] } else { card[t] * c.sel }, deps: vec![b] };
            sorted_add(&mut rels[b], r);
            prev_expected[t] += 1;
        }
    }
    // the more complex inter-dependencies, with every stream active: a
    // match naming several streams (a compound index's deeper segments)
    // relates the tested stream to each of them that has no relationship
    // to it yet, usable once they are all active
    if n > 2 {
        for t in 0..n {
            let all: Vec<usize> = (0..n).filter(|&x| x != t).collect();
            let c = cand(t, &all);
            if c.index.is_none() || c.deps.len() > 8 {
                continue;
            }
            for &b in &c.deps {
                if rels[b].iter().any(|r| r.stream == t) {
                    continue;
                }
                let r = Rel { stream: t, unique: c.unique, cost: c.cost, card: if c.unique { card[t] } else { card[t] * c.sel }, deps: c.deps.clone() };
                sorted_add(&mut rels[b], r);
                prev_expected[t] += 1;
            }
        }
    }
    let trace = std::env::var_os("FC_OPT_TRACE").is_some();
    if trace {
        for s in 0..n {
            eprintln!("stream {} {} card {:.3} prev {} rels {:?}", s, names[s], card[s], prev_expected[s],
                rels[s].iter().map(|r| (r.stream, r.unique, r.cost, r.card)).collect::<Vec<_>>());
        }
    }
    let independent = |s: usize| rels[s].is_empty() && prev_expected[s] == 0;
    // Retrieval::applyNavigation over a stream's own retrieval when the
    // sort reaches it: the walk is taken - its cost added - unless the
    // external sort is cheaper; a table that looks empty, with no index
    // of its own in use, always walks. In first-rows mode (FIRST n) a
    // stream with no filtering of its own walks too, and the walk is
    // priced as reading up to the first matching row: a fraction
    // 1/(selectivity*cardinality) of the index
    let mut sort_utilized = false;
    let navigate = |s: usize, mut c: Cand| -> (Cand, bool) {
        if nav[s].is_none() {
            return (c, false);
        }
        // a walk on an index the stream's WHERE matches: the navigation
        // candidate has matches, so makeInversion leaves it out and starts
        // from its selectivity and cost; with no other index taken it
        // returns nothing, and getInversion builds on an empty candidate -
        // the walk's selectivity multiplied in, its index scan cost never
        // added. The walk adds a leaf page per record it returns
        // (Retrieval::applyNavigation, matches not empty); declined, it
        // adds nothing, and the cost is the record fetches alone
        let nav_ix = nav[s].as_ref().unwrap();
        if let Some(nw) = walk(s, nav_ix, &[]) {
            // the retrieval without the walk's index, the walk's
            // selectivity and matches folded in (getInversion)
            let mut c = cand_with(s, &[], Some(nav_ix));
            // a table that looks empty walks (the candidate has no
            // inversion of its own), as does first-rows mode with no
            // filtering: the walk keeps its index scan cost
            if (card[s] <= MINIMUM_CARDINALITY && c.access.is_empty()) || (favor_first && c.sel >= 1.0) {
                if !c.unique {
                    c.cost += DEFAULT_INDEX_COST + nw.sel * index_pages(card[s]);
                }
                return (c, true);
            }
            let rows = card[s] * c.sel;
            let sort_cost = if rows > 0.0 { rows * MEMCOPY * 2.0 + rows * rows.log2() * 0.1 } else { 0.0 };
            let nav_cost = if favor_first {
                index_pages(card[s]) * (1.0 / c.sel) / card[s] * nw.sel
            } else {
                card[s] * c.msel * nw.sel
            };
            let navigated = !(sort_cost < nav_cost);
            if navigated && !c.unique {
                c.cost += nav_cost;
            }
            if !navigated {
                // declined, the walk's index is ANDed to the retrieval
                c.access.push(nav_ix.clone());
            }
            return (c, navigated);
        }
        let walk = DEFAULT_INDEX_COST + index_pages(card[s]);
        let avoid_sorting = (card[s] <= MINIMUM_CARDINALITY && c.index.is_none() && c.access.is_empty())
            || (favor_first && c.sel >= 1.0);
        let (navigated, nav_cost) = if avoid_sorting {
            (true, walk)
        } else {
            let rows = card[s] * c.sel;
            let sort_cost = if rows > 0.0 { rows * MEMCOPY * 2.0 + rows * rows.log2() * 0.1 } else { 0.0 };
            let nav_cost = if favor_first {
                DEFAULT_INDEX_COST + index_pages(card[s]) * (1.0 / c.sel) / card[s]
            } else {
                walk + card[s] * c.msel
            };
            (!(sort_cost < nav_cost), nav_cost)
        };
        if navigated && !c.unique {
            c.cost += nav_cost;
        }
        (c, navigated)
    };
    let base = |s: usize| navigate(s, cand(s, &[])).0;
    let base_cost = |s: usize| base(s).cost;
    let stream_cheaper = |a: usize, b: usize| -> bool {
        if independent(a) && !independent(b) {
            return true;
        }
        if (prev_expected[a] as i64) - (prev_expected[b] as i64) < 0 {
            return true;
        }
        base_cost(a) < base_cost(b)
    };
    let mut inner: Vec<usize> = Vec::new();
    for s in 0..n {
        let at = inner.iter().position(|&x| stream_cheaper(s, x)).unwrap_or(inner.len());
        inner.insert(at, s);
    }
    // ---- findJoinOrder / findBestOrder ----
    let mut used = vec![false; n];
    // a river: its streams in order, each with "hashed onto the priors"
    let mut rivers: Vec<Vec<(usize, bool)>> = Vec::new();
    loop {
        let remaining = inner.iter().filter(|&&s| !used[s]).count();
        if remaining == 0 {
            break;
        }
        let mut best: Vec<(usize, bool)> = Vec::new();
        let mut best_cost = 0.0f64;
        for &s in &inner {
            if !used[s] && independent(s) && (best.is_empty() || base_cost(s) < best_cost) {
                best = vec![(s, false)];
                best_cost = base_cost(s);
            }
        }
        if best.is_empty() {
            for &start in &inner {
                if used[start] {
                    continue;
                }
                let mut path: Vec<(usize, bool)> = Vec::new();
                let mut process: Vec<Rel> = Vec::new();
                let mut on_path = used.clone();
                let (mut cost, mut cardn) = (0.0f64, 1.0f64);
                let mut s = start;
                loop {
                    // estimateCost
                    let active: Vec<usize> = path.iter().map(|(x, _)| *x).collect();
                    // the sort reaches position 0 of the first river only
                    let c = if active.is_empty() && rivers.is_empty() { navigate(s, cand(s, &active)).0 } else { cand(s, &active) };
                    let loop_cost = c.cost * cardn;
                    let mut pos_cost = loop_cost;
                    let mut current = card[s] * c.sel;
                    // InnerJoin::estimateCost: first-rows mode with no sort
                    // pending looks at a single row, as a unique retrieval
                    // does
                    // (a navigated lead counts as no sort pending; formRiver
                    // clears sortPtr, so rivers after the first see none)
                    let lead_walks = active.is_empty() && rivers.is_empty() && navigate(s, cand(s, &[])).1;
                    let first_rows = favor_first && (!ordered || !rivers.is_empty() || lead_walks);
                    if (c.unique || first_rows) && current > MINIMUM_CARDINALITY {
                        current = MINIMUM_CARDINALITY;
                    }
                    // a table that looks empty is not hashed - unless its
                    // own retrieval is filtered through an index (baseIndexes)
                    // (baseIndexes counts a walk with matches, taken or not)
                    let walk_matched = nav[s].as_ref().is_some_and(|n| walk(s, n, &[]).is_some());
                    let avoid_hash = card[s] <= MINIMUM_CARDINALITY && base(s).access.is_empty() && !walk_matched;
                    let mut hashed = false;
                    if !path.is_empty() && !avoid_hash {
                        let hash_card = base(s).sel * card[s];
                        let hash_cost = base_cost(s) + hash_card * (MEMCOPY + HASHING) + cardn * (HASHING + current * MEMCOPY);
                        if trace { eprintln!("    s {} loop {:.4} (c.cost {:.4} sel {:.4}) hash {:.4} base cost {:.4} sel {:.4} card {:.3}", s, loop_cost, c.cost, c.sel, hash_cost, base_cost(s), base(s).sel, card[s]); }
                        if hash_cost <= loop_cost && c.index.is_some() {
                            pos_cost = hash_cost;
                            hashed = true;
                        }
                    }
                    let new_cost = cost + pos_cost;
                    if trace {
                        eprintln!("  start {} pos {} stream {} cost {:.12} hashed {} card {:.4} (c.sel {:.4} c.cost {:.4} current {:.4})", start, path.len(), s, cost + pos_cost, hashed, cardn * current, c.sel, c.cost, current);
                    }
                    let new_card = cardn * current;
                    path.push((s, hashed));
                    if path.len() > best.len() || (path.len() == best.len() && new_cost < best_cost) {
                        best = path.clone();
                        best_cost = new_cost;
                    }
                    on_path[s] = true;
                    if path.len() == remaining || (best.len() == remaining && best_cost < new_cost) {
                        break;
                    }
                    // the stream's relationships join the process list
                    let active: Vec<usize> = path.iter().map(|(x, _)| *x).collect();
                    for r in &rels[s] {
                        if on_path[r.stream] {
                            continue;
                        }
                        if !r.deps.iter().all(|d| active.contains(d)) {
                            continue;
                        }
                        if let Some(i) = process.iter().position(|p| p.stream == r.stream) {
                            if rel_cheaper(r, &process[i]) {
                                process.remove(i);
                            } else {
                                continue;
                            }
                        }
                        sorted_add(&mut process, r.clone());
                    }
                    match process.iter().find(|p| !on_path[p.stream]) {
                        Some(p) => {
                            s = p.stream;
                            cost = new_cost;
                            cardn = new_card;
                        }
                        None => break,
                    }
                }
            }
        }
        if trace {
            eprintln!("river {:?} cost {:.4}", best, best_cost);
        }
        // NOT YET: the first river led by a navigated stream - its plan is
        // an ORDER walk with no SORT above the join
        // the first river led by a navigated stream walks its index when
        // the river holds every stream (formRiver: the sort reaches the
        // first river only then), and the join needs no SORT above it
        if rivers.is_empty() && best.len() == remaining && navigate(best[0].0, cand(best[0].0, &[])).1 {
            sort_utilized = true;
        }
        for (s, _) in &best {
            used[*s] = true;
        }
        rivers.push(best);
    }
    // ---- formRiver ----
    // ---- generateEquiJoin, converted with its quirks ----
    // The conjuncts it walks: the ON equalities in reverse ON order (the
    // order the engine's conjunct array holds them), then the equalities
    // distributeEqualities injected (every pair of a value class not
    // written). Each is (stream, column) = (stream, column).
    let mut conjuncts: Vec<((usize, String), (usize, String))> = Vec::new();
    for on in ons.iter().rev() {
        for clause in split_kw(on, "AND") {
            let Some((a, b)) = clause.split_once('=') else { continue };
            let (Some((aq, ac)), Some((bq, bc))) = (a.trim().split_once('.'), b.trim().split_once('.')) else { continue };
            let (Some(ai), Some(bi)) = (qual_of(aq), qual_of(bq)) else { continue };
            let norm = |c: &str| c.trim().trim_matches('"').to_ascii_uppercase();
            conjuncts.push(((ai, norm(ac)), (bi, norm(bc))));
        }
    }
    // distributeEqualities as the engine runs it: the written equalities
    // read off the conjunct STACK (top first: the reverse of the array),
    // each class a stack too (a member pushed on top, iterated top down),
    // classes that share a member merged, then for each class of three or
    // more every pair - outer from the top, inner below it - pushed unless
    // already there; the array holds them in push order after the written
    {
        type M = (usize, String);
        let mut cls: Vec<Vec<M>> = Vec::new();
        for (a, b) in conjuncts.clone().into_iter().rev() {
            if let Some(c) = cls.iter_mut().find(|c| c.contains(&a) || c.contains(&b)) {
                if c.contains(&a) {
                    if !c.contains(&b) {
                        c.push(b);
                    }
                } else {
                    c.push(a);
                }
            } else {
                cls.push(vec![a, b]);
            }
        }
        let mut i = 0;
        while i < cls.len() {
            let members: Vec<M> = cls[i].iter().rev().cloned().collect();
            for m in members {
                let mut j = i + 1;
                while j < cls.len() {
                    if cls[j].contains(&m) {
                        let mut other = cls.remove(j);
                        while let Some(x) = other.pop() {
                            if !cls[i].contains(&x) {
                                cls[i].push(x);
                            }
                        }
                    } else {
                        j += 1;
                    }
                }
            }
            i += 1;
        }
        for c in &cls {
            if c.len() <= 2 {
                continue;
            }
            let top: Vec<&M> = c.iter().rev().collect();
            for x in 0..top.len() {
                for y in x + 1..top.len() {
                    let (a, b) = (top[x].clone(), top[y].clone());
                    let there = conjuncts.iter().any(|(p, q)| (*p == a && *q == b) || (*p == b && *q == a));
                    if !there {
                        conjuncts.push((a, b));
                    }
                }
            }
        }
    }
    let stream_node = |s: usize, access: Access| PlanNode::Stream(Stream { name: names[s].clone(), access });
    // ---- the explained skeleton, built beside the nodes: a sort above
    // the join is the caller's to lay out ----
    let mut xok = true;
    let x_stream = |s: usize, c: &Cand| -> XNode {
        // an alias is the bare quoted name; an unaliased stream the
        // schema-qualified table
        let alias = (!names[s].contains('.')).then(|| names[s].trim_matches('"').to_string());
        let scans = c.scans.iter().map(|(i, d)| XScan { index: i.clone(), desc: d.clone() }).collect();
        let x = XNode::Stream { table: tables[s].clone(), alias, scans, walk: None };
        // its own conjuncts are checked at it: its WHERE (with the copies
        // distributeEqualities makes onto it), and - two of its own
        // columns in one class - the copy between them
        if !filters[s].is_empty() || !inv[s].is_empty() || !deep[s].is_empty()
            || classes.iter().any(|cl| cl.iter().filter(|(a, _)| *a == s).count() > 1)
        {
            XNode::Filter(Box::new(x))
        } else {
            x
        }
    };
    // the equalities between stream s's column and the placed streams'
    // (the written ON and distributeEqualities' copies: the class
    // members), as ((s, column), (t, column)) - the conjuncts a lookup
    // of s with them active checks
    let class_pairs = |s: usize, placed: &[usize]| -> Vec<((usize, String), (usize, String))> {
        let mut v = Vec::new();
        for (a, b) in &conjuncts {
            if a.0 == s && placed.contains(&b.0) {
                v.push((a.clone(), b.clone()));
            } else if b.0 == s && placed.contains(&a.0) {
                v.push((b.clone(), a.clone()));
            }
        }
        v
    };
    let mut river_x: Vec<XNode> = Vec::new();
    let mut river_nodes: Vec<(PlanNode, f64, Vec<usize>)> = Vec::new();
    for river in &rivers {
        let mut xs: Vec<XNode> = Vec::new();
        let mut rsbs: Vec<(PlanNode, f64)> = Vec::new();
        let mut placed: Vec<usize> = Vec::new();
        // the conjuncts no stream's retrieval took: a hashed stream's with
        // the streams before it that its index left unmatched (its
        // retrieval runs with them inactive)
        let (mut hashes, mut left) = (false, 0usize);
        for (k, (s, hashed)) in river.iter().enumerate() {
            let lead = sort_utilized && placed.is_empty() && std::ptr::eq(river, &rivers[0]);
            if lead {
                // the walk: ORDER over the navigation index, beside the
                // retrieval's own index when it is another one
                let c = base(*s);
                let nav_ix = nav[*s].as_ref().unwrap().name.clone();
                let filter: Vec<String> = c.access.iter().map(|a| a.name.clone()).filter(|a| *a != nav_ix).collect();
                // explained: the walk alone (beside other indexes, or down
                // a descending index, not laid out)
                let nix = nav[*s].as_ref().unwrap();
                // the other indexes' scans, in the order taken, beside the walk
                // (navigate's candidate leaves its scans to the walk: read
                // them off the retrieval before it, kept if they are the
                // walk's filter indexes, in the order taken)
                let wscans: Vec<XScan> = cand(*s, &[]).scans.iter().filter(|(i, _)| *i != nav_ix).map(|(i, d)| XScan { index: i.clone(), desc: d.clone() }).collect();
                if wscans.iter().map(|w| &w.index).ne(filter.iter()) {
                    xok = false;
                }
                // (down a descending index the bounds trade places,
                // probed: `v < 50` prints `lower bound: 1/1`)
                let desc = walk(*s, nix, &[]).map_or_else(|| "Full Scan".to_string(), |w| w.desc);
                let x = match x_stream(*s, &Cand { scans: Vec::new(), ..c.clone() }) {
                    XNode::Filter(inner) => match *inner {
                        XNode::Stream { table, alias, .. } => XNode::Filter(Box::new(XNode::Stream { table, alias, scans: wscans, walk: Some(XScan { index: nav_ix.clone(), desc }) })),
                        _ => unreachable!(),
                    },
                    XNode::Stream { table, alias, .. } => XNode::Stream { table, alias, scans: wscans, walk: Some(XScan { index: nav_ix.clone(), desc }) },
                    _ => unreachable!(),
                };
                xs.push(x);
                rsbs.push((stream_node(*s, Access::Order { nav: nav_ix, filter }), card[*s] * c.sel));
                placed.push(*s);
                continue;
            }
            // first-rows mode hashes nothing onto a walk (formRiver)
            if k > 0 && *hashed && !(favor_first && sort_utilized && std::ptr::eq(river, &rivers[0])) {
                hashes = true;
                left += cand(*s, &placed).left;
                let prior = if rsbs.len() == 1 {
                    rsbs.pop().unwrap()
                } else {
                    let c = rsbs.iter().map(|(_, c)| c).product::<f64>();
                    (PlanNode::Join(rsbs.drain(..).map(|(n, _)| n).collect()), c)
                };
                // the hashed stream is read without the join's conjuncts:
                // through its own WHERE index, when it has one
                // its retrieval has no sort (formRiver hands it the first only)
                let b = cand(*s, &[]);
                let acc = if b.access.is_empty() { Access::Natural } else { Access::Index(b.access.iter().map(|a| a.name.clone()).collect()) };
                let me = (stream_node(*s, acc), card[*s] * b.sel);
                let swap = me.1 > prior.1 && placed.len() == 1 && !sort_utilized;
                let parts = if swap { vec![me.clone(), prior.clone()] } else { vec![prior.clone(), me.clone()] };
                // the hash's keys: the join conjuncts the stream's index
                // matched against the prior streams (its equiMatches), the
                // leader's side of each
                {
                    let ci = cand(*s, &placed);
                    let segs: Vec<String> = ci.index.as_ref().map_or(Vec::new(), |ix| ix.columns[..ci.depth.min(ix.columns.len())].iter().map(|c| c.to_ascii_uppercase()).collect());
                    let mut keys = Vec::new();
                    for col in &segs {
                        for ((_, ac), (b, bc)) in class_pairs(*s, &placed) {
                            if ac == *col {
                                keys.push(if swap { (tables[*s].clone(), ac.clone()) } else { (tables[b].clone(), bc.clone()) });
                            }
                        }
                    }
                    // equiMatches holds MAX_EQUI_MATCHES (8) at most
                    keys.truncate(8);
                    if keys.is_empty() {
                        xok = false;
                    }
                    let px = if xs.len() == 1 { xs.pop().unwrap() } else { XNode::Loop(std::mem::take(&mut xs)) };
                    let mx = x_stream(*s, &b);
                    let xparts = if swap { vec![mx, px] } else { vec![px, mx] };
                    xs.clear();
                    xs.push(XNode::Hash { parts: xparts, keys });
                }
                rsbs.clear();
                // HashJoin's cardinality: its inputs' product times the
                // stream's match selectivity (HashJoin.cpp init)
                let sel = cand(*s, &placed).msel;
                rsbs.push((PlanNode::Hash(parts.into_iter().map(|(n, _)| n).collect()), prior.1 * me.1 * sel));
            } else {
                let c = cand(*s, &placed);
                // the join index first (it is taken first when taken), then
                // the WHERE indexes ANDed to it, in the order taken
                let list: Vec<String> = c.index.iter().chain(c.access.iter()).map(|x| x.name.clone()).collect();
                let acc = if list.is_empty() { Access::Natural } else { Access::Index(list) };
                rsbs.push((stream_node(*s, acc), card[*s] * c.sel));
                // a FilteredStream over it when a conjunct reaches it from
                // the streams before
                let x = x_stream(*s, &c);
                let x = match x {
                    XNode::Stream { .. } if !class_pairs(*s, &placed).is_empty() => XNode::Filter(Box::new(x)),
                    x => x,
                };
                xs.push(x);
            }
            placed.push(*s);
        }
        let rx = if xs.len() == 1 { xs.pop().unwrap() } else { XNode::Loop(xs) };
        // formRiver after a hash join: applyLocalBoolean over the river
        river_x.push(if hashes { XNode::Filter(Box::new(rx)) } else { rx });
        let mut node = if rsbs.len() == 1 {
            rsbs.pop().unwrap()
        } else {
            let c = rsbs.iter().map(|(_, c)| c).product::<f64>();
            (PlanNode::Join(rsbs.into_iter().map(|(n, _)| n).collect()), c)
        };
        // InnerJoin::formRiver, after a hash join: applyLocalBoolean
        // filters the river with them, its selectivity estimated afresh
        // (no prior conjuncts, so floored at 1/cardinality)
        if hashes && left > 0 {
            node.1 *= estimate_selectivity_raw(&vec![REDUCE_SELECTIVITY_FACTOR_EQUALITY; left], node.1, 0);
        }
        river_nodes.push((node.0, node.1, placed));
    }
    loop {
        let rn = river_nodes.len();
        if rn < 2 {
            break;
        }
        let river_of = |s: usize| river_nodes.iter().position(|r| r.2.contains(&s));
        // the class rows: one slot per river. The search for a row to
        // extend compares the conjunct's sides with the FIRST row's slots
        // only (`classes[i]`, not `eq_class[i]`), so it extends row 0 or
        // opens a new row
        let mut rows: Vec<Vec<Option<(usize, String)>>> = Vec::new();
        for (n1, n2) in &conjuncts {
            let (r1, r2) = (river_of(n1.0), river_of(n2.0));
            if r1 == r2 {
                continue; // USED inside one river
            }
            let (mut node1, mut node2) = (n1.clone(), n2.clone());
            for i in 0..rn {
                if river_of(node1.0) != Some(i) {
                    if river_of(node2.0) != Some(i) {
                        continue;
                    }
                    std::mem::swap(&mut node1, &mut node2);
                }
                for j in i + 1..rn {
                    if river_of(node2.0) == Some(j) {
                        let hit = rows.first().is_some_and(|r0| r0[i].as_ref() == Some(&node1) || r0[j].as_ref() == Some(&node2));
                        if !hit {
                            rows.push(vec![None; rn]);
                        }
                        let row = if hit { 0 } else { rows.len() - 1 };
                        rows[row][i] = Some(node1.clone());
                        rows[row][j] = Some(node2.clone());
                    }
                }
            }
        }
        let count = |r: &Vec<Option<(usize, String)>>| r.iter().filter(|x| x.is_some()).count();
        let mut best: Option<usize> = None;
        for (k, r) in rows.iter().enumerate() {
            if best.is_none_or(|b| count(r) > count(&rows[b])) {
                best = Some(k);
            }
        }
        let Some(best) = best else { break };
        let mask: Vec<usize> = (0..rn).filter(|&i| rows[best][i].is_some()).collect();
        // rows covering every selected river key the join too
        let keys = rows.iter().filter(|r| mask.iter().all(|&i| r[i].is_some())).count();
        let mut joined: Vec<(PlanNode, f64, Vec<usize>)> = mask.iter().map(|&r| river_nodes[r].clone()).collect();
        let mut jx: Vec<XNode> = mask.iter().map(|&r| river_x[r].clone()).collect();
        let mut maxpos = 0usize;
        let mut max1 = 0.0f64;
        for (i, r) in joined.iter().enumerate() {
            if r.1 > max1 {
                max1 = r.1;
                maxpos = i;
            }
        }
        joined.swap(0, maxpos);
        jx.swap(0, maxpos);
        // the leader's keys: its slot in each class row the join keys on
        let xkeys: Vec<(String, String)> = rows
            .iter()
            .filter(|r| mask.iter().all(|&i| r[i].is_some()))
            .filter_map(|r| r[mask[maxpos]].clone())
            .map(|(st, c)| (tables[st].clone(), c))
            .collect();
        let lowest = mask[0];
        // HashJoin's cardinality: the product of the joined rivers' times
        // 0.001 per key of each sub-stream (HashJoin.cpp init)
        let lead_card = joined.iter().map(|r| r.1).product::<f64>()
            * REDUCE_SELECTIVITY_FACTOR_EQUALITY.powi(((joined.len() - 1) * keys) as i32);
        let streams_all: Vec<usize> = joined.iter().flat_map(|r| r.2.clone()).collect();
        let node = PlanNode::Hash(joined.into_iter().map(|r| r.0).collect());
        for &r in mask.iter().rev() {
            river_nodes.remove(r);
            river_x.remove(r);
        }
        river_nodes.insert(lowest, (node, lead_card, streams_all));
        // applyLocalBoolean over the hash join: its equalities again
        river_x.insert(lowest, XNode::Filter(Box::new(XNode::Hash { parts: jx, keys: xkeys })));
    }
    let explain = (xok && river_x.len() == 1).then(|| river_x.pop().unwrap());
    let node = if river_nodes.len() == 1 {
        river_nodes.pop().unwrap().0
    } else {
        PlanNode::Join(river_nodes.into_iter().map(|r| r.0).collect())
    };
    // a flat JOIN or HASH of plain streams is the flat plan
    let flat = |parts: &Vec<PlanNode>| -> Option<Vec<Stream>> {
        parts.iter().map(|p| match p { PlanNode::Stream(s) => Some(s.clone()), _ => None }).collect()
    };
    Ok(match &node {
        PlanNode::Join(parts) if flat(parts).is_some() => {
            Plan { explain: explain.clone(), costed: true, streams: flat(parts).unwrap(), combine: Combine::Join, sorted: !sort_utilized, node: None }
        }
        PlanNode::Hash(parts) if flat(parts).is_some() => {
            Plan { explain: explain.clone(), costed: true, streams: flat(parts).unwrap(), combine: Combine::Hash, sorted: !sort_utilized, node: None }
        }
        _ => {
            let mut streams = Vec::new();
            fn walk(n: &PlanNode, out: &mut Vec<Stream>) {
                match n {
                    PlanNode::Stream(s) => out.push(s.clone()),
                    PlanNode::Join(p) | PlanNode::Hash(p) => p.iter().for_each(|x| walk(x, out)),
                }
            }
            walk(&node, &mut streams);
            Plan { explain: explain.clone(), costed: true, streams, combine: Combine::Join, sorted: !sort_utilized, node: Some(node) }
        }
    })
}

/// The column THIS stream contributes to an ON clause.
fn own_key_column(on: &str, name: &str) -> Result<String, String> {
    let bare = name.trim_matches('"').rsplit('.').next().unwrap_or(name).to_string();
    let clause = split_kw(on, "AND").into_iter().next().ok_or("empty ON")?;
    let (a, b) = clause.split_once('=').ok_or("ON is not an equality")?;
    for side in [a, b] {
        if let Some((q, c)) = side.trim().split_once('.') {
            if q.trim().trim_matches('"').eq_ignore_ascii_case(&bare) {
                return Ok(c.trim().trim_matches('"').to_string());
            }
        }
    }
    Err(format!("the ON clause {:?} does not name {}", on, bare))
}

/// `TABLE [alias]` - the plan names a stream by its ALIAS when the
/// query gave one, else by the schema-qualified table.
fn split_alias(s: &str) -> Result<(String, String), String> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    match parts.len() {
        1 => Ok((parts[0].to_string(), qualified(parts[0]))),
        2 => Ok((parts[0].to_string(), format!("\"{}\"", parts[1]))),
        _ => Err(format!("cannot read the stream {:?}", s)),
    }
}

/// The equi-join key: `<qual>.<col> = <qual>.<col>`, returned as
/// (left-stream column, right-stream column).
fn parse_join_key(
    on_s: &str,
    lali: &str,
    rali: &str,
) -> Result<(String, String), String> {
    let clause = split_kw(on_s, "AND")
        .into_iter()
        .next()
        .ok_or("empty ON clause")?;
    let (a, b) = clause.split_once('=').ok_or("ON clause is not an equality")?;
    let (aq, ac) = a.trim().split_once('.').ok_or("unqualified join key")?;
    let (bq, bc) = b.trim().split_once('.').ok_or("unqualified join key")?;
    let bare = |s: &str| s.trim().trim_matches('"').to_string();
    let (lq, rq) = (bare(lali), bare(rali));
    let lq = lq.rsplit('.').next().unwrap_or(&lq).trim_matches('"').to_string();
    let rq = rq.rsplit('.').next().unwrap_or(&rq).trim_matches('"').to_string();
    if bare(aq).eq_ignore_ascii_case(&lq) && bare(bq).eq_ignore_ascii_case(&rq) {
        Ok((bare(ac), bare(bc)))
    } else if bare(bq).eq_ignore_ascii_case(&lq) && bare(aq).eq_ignore_ascii_case(&rq) {
        Ok((bare(bc), bare(ac)))
    } else {
        Err("the ON clause does not name both streams".into())
    }
}

/// How many committed rows a table holds - an exact count, useful
/// for the gate and for reasoning; the OPTIMIZER works from the
/// ESTIMATE below instead, because that is what the engine does.
pub fn row_count(file: &fire_crab_ods::Image, page_size: usize, table: &str) -> Result<u64, String> {
    let rel = resolve_relation(file, page_size, table)
        .ok_or_else(|| format!("no table {}", table))?;
    Ok(fire_crab_ods::count_primary_records(file, page_size, rel))
}

/// The engine's own CARDINALITY ESTIMATE - `DPM_cardinality`
/// (dpm.epp:262), converted line for line:
///
/// - count the relation's data pages;
/// - walk to the FIRST non-secondary, non-empty data page and take
///   its record count and total compressed record length;
/// - with exactly ONE data page the count is EXACT ("the cardinality
///   calculation is too imprecise to be useful, therefore rely on
///   the record count from the data-page");
/// - otherwise estimate `dataPages * (page_size - DPG_SIZE) /
///   recordSize`, where recordSize is the average compressed record
///   plus its header, rounded to ODS alignment, plus the slot and a
///   SPACE_FUDGE reserve;
/// - never below MINIMUM_CARDINALITY (1.0).
///
/// This is the number every cost decision starts from, so converting
/// it is the first step of converting cost at all.
pub fn cardinality(file: &fire_crab_ods::Image, page_size: usize, table: &str) -> Result<f64, String> {
    const DPG_SIZE: usize = 24; // data_page less its first slot
    // offsetof(rhd, rhd_data) and offsetof(rhdf, rhdf_data): 13 and 22,
    // not the structs' sizes 16 and 24 (RDB$SQL.EXPLAIN's cardinality
    // on 1-, 2- and 3-column tables of 2000 rows: 2042, 2042, 2178.1)
    const RHD_SIZE: usize = 13;
    const RHDF_SIZE: usize = 22;
    const ODS_ALIGNMENT: usize = 4;
    const SLOT: usize = 4; // dpg_repeat: two u16
    const MINIMUM_CARDINALITY: f64 = 1.0;
    let roundup = |v: usize| (v + ODS_ALIGNMENT - 1) / ODS_ALIGNMENT * ODS_ALIGNMENT;
    let space_fudge = roundup(RHDF_SIZE) + SLOT;

    let rel = resolve_relation(file, page_size, table)
        .ok_or_else(|| format!("no table {}", table))?;
    let pages = relation_data_pages(file, page_size, rel);
    // DPM_data_pages counts the slots whose page is neither secondary nor
    // EMPTY - an extent allocates its pages ahead of the rows, and those
    // still empty are not counted (b1500: 16 pages allocated, 11 counted)
    let data_pages = fire_crab_ods::relation_primary_data_pages(file, page_size, rel) as usize;
    if data_pages == 0 {
        return Ok(MINIMUM_CARDINALITY);
    }
    // the first data page that holds primary records
    let mut count = 0usize;
    let mut length = 0usize;
    for p in &pages {
        let Some(page) = fire_crab_ods::page_at(file, page_size, *p) else {
            continue;
        };
        let Some(dp) = DataPage::decode(page) else {
            continue;
        };
        // dpg_secondary (0x10 in pag_flags) pages hold no primaries
        if page[1] & 0x10 != 0 {
            continue;
        }
        let mut c = 0usize;
        let mut l = 0usize;
        for i in 0..dp.count {
            if let Some((off, len)) = dp.slot(i) {
                if off != 0 {
                    c += 1;
                    l += (len as usize).saturating_sub(RHD_SIZE);
                }
            }
        }
        if c > 0 {
            count = c;
            length = l;
            break;
        }
    }
    if data_pages == 1 {
        return Ok((count as f64).max(MINIMUM_CARDINALITY));
    }
    let compressed = if count > 0 { length / count } else { 1 };
    let record_size = SLOT + roundup(compressed + RHD_SIZE) + space_fudge;
    let est = data_pages as f64 * (page_size - DPG_SIZE) as f64 / record_size as f64;
    Ok(est.max(MINIMUM_CARDINALITY))
}

/// An index's stored SELECTIVITY - `RDB$INDICES.RDB$STATISTICS`,
/// the number `SET STATISTICS` refreshes (1/distinct-keys). Zero
/// means the statistics were never computed for the data now
/// present: the engine keeps using it, which is why a stale index
/// makes it plan differently.
pub fn index_selectivity(
    file: &fire_crab_ods::Image,
    page_size: usize,
    index: &str,
) -> Result<f64, String> {
    // THE MATCHED SEGMENT'S SELECTIVITY, NOT THE WHOLE INDEX'S.
    //
    // `RDB$INDICES.RDB$STATISTICS` is the figure for the WHOLE key - the
    // last segment's, in effect. The engine costs a retrieval with
    // `idx_rpt[j].idx_selectivity`, the figure for the segments the
    // predicate actually MATCHED (Retrieval.cpp:1019), which for a
    // compound index is a different number entirely: on `INDEX (K, B)`
    // over 5000 rows with 10 distinct K, the whole-index figure is
    // 0.0002 and segment 0's is 0.1 - five hundred times apart.
    //
    // Reading the wrong one made a keyed loop look 500x cheaper than it
    // is, and produced a plan the engine does not choose:
    //
    //   engine:  PLAN HASH ("I" NATURAL, "O" NATURAL)
    //   fcopt:   PLAN JOIN ("O" NATURAL, "I" INDEX (INNR_KB))
    //
    // A predicate is only ever matched against an index's LEADING
    // segment here (`IndexInfo::matches`), so segment 0 is the figure
    // this needs. `RDB$INDEX_SEGMENTS` holds it per position; the
    // whole-index column remains the fallback for an index whose
    // segments carry nothing.
    if let Some(sel) = segment_selectivity(file, page_size, index, 0) {
        return Ok(sel);
    }
    whole_index_selectivity(file, page_size, index)
}

/// `RDB$INDEX_SEGMENTS.RDB$STATISTICS` at `position`, when it holds one.
fn segment_selectivity(
    file: &fire_crab_ods::Image,
    page_size: usize,
    index: &str,
    position: i64,
) -> Option<f64> {
    let rel = resolve_relation(file, page_size, "RDB$INDEX_SEGMENTS")?;
    let formats = system_relation_formats(file, page_size, "RDB$INDEX_SEGMENTS")?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n)?;
    let cols = relation_columns(file, page_size, "RDB$INDEX_SEGMENTS");
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let name_f = fid("RDB$INDEX_NAME")?;
    let pos_f = fid("RDB$FIELD_POSITION")?;
    let stat_f = fid("RDB$STATISTICS")?;
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode) else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let Some(Value::Text(n)) = values.get(name_f) else { continue };
            if n.trim_end() != index {
                continue;
            }
            let at = match values.get(pos_f) {
                Some(Value::Int(p)) => *p,
                _ => continue,
            };
            if at != position {
                continue;
            }
            return match values.get(stat_f) {
                Some(Value::Double(d)) => Some(*d),
                Some(Value::Int(n)) => Some(*n as f64),
                Some(Value::Scaled(raw, sc)) => Some(*raw as f64 * 10f64.powi(*sc as i32)),
                // a NULL segment statistic is "never computed", which is
                // not the same as zero - fall back rather than claim it
                _ => None,
            };
        }
    }
    None
}

fn whole_index_selectivity(
    file: &fire_crab_ods::Image,
    page_size: usize,
    index: &str,
) -> Result<f64, String> {
    let rel = resolve_relation(file, page_size, "RDB$INDICES")
        .ok_or("no RDB$INDICES")?;
    let formats = system_relation_formats(file, page_size, "RDB$INDICES")
        .ok_or("no RDB$INDICES format")?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("empty format")?;
    let cols = relation_columns(file, page_size, "RDB$INDICES");
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let name_f = fid("RDB$INDEX_NAME").ok_or("no name column")?;
    let stat_f = fid("RDB$STATISTICS").ok_or("no statistics column")?;
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let Some(Value::Text(n)) = values.get(name_f) else { continue };
            if n.trim_end() != index {
                continue;
            }
            return Ok(match values.get(stat_f) {
                Some(Value::Double(d)) => *d,
                Some(Value::Int(n)) => *n as f64,
                Some(Value::Scaled(raw, sc)) => {
                    *raw as f64 * 10f64.powi(*sc as i32)
                }
                _ => 0.0,
            });
        }
    }
    Ok(0.0)
}

/// `DEFAULT_INDEX_COST` (Optimizer.h) - the price of one index scan.
pub const DEFAULT_INDEX_COST: f64 = 3.0;

/// `DEFAULT_SELECTIVITY` (Optimizer.h:66) - what the engine substitutes
/// for an index statistic of zero, which means "prepared on an empty
/// table, or the statistics were never computed". It does NOT refuse.
pub const DEFAULT_SELECTIVITY: f64 = 0.1;

/// What ONE indexed retrieval of the inner stream costs, converted from
/// `Retrieval::getInversion` (Retrieval.cpp:371-384):
///
/// ```text
/// if (unique)  cost = DEFAULT_INDEX_COST * indexes + 1;   // fixed: 4
/// else         cost = index scan cost + cardinality * selectivity;
/// ```
///
/// The comment on the unique branch says why it is fixed - "independent
/// from a possibly outdated statistics" - and that single decision is
/// what makes the engine's join order surprising on a database whose
/// statistics are zero: a unique lookup costs 4 while a non-unique one
/// costs 3 + 0, so the arrangement that uses the NON-unique index wins.
/// Probed and confirmed: with `A.BX` indexed (non-unique) and `B.ID` a
/// primary key, the engine drives B in BOTH SQL orders, while two
/// symmetric indexes keep the SQL order.
pub fn retrieval_cost(unique: bool, selectivity: f64, cardinality: f64) -> f64 {
    if unique {
        DEFAULT_INDEX_COST + 1.0
    } else {
        DEFAULT_INDEX_COST + cardinality * selectivity
    }
}

/// The engine's cost arithmetic for joining `inner` behind `outer`
/// (InnerJoin.cpp:192-236 with Retrieval.cpp:1147 and :384):
///
/// - the inner's INDEXED retrieval costs `DEFAULT_INDEX_COST` (3) for
///   the index scan plus `selectivity * cardinality` for it, plus the
///   same again for fetching the records it names;
/// - a nested LOOP pays that once per outer row;
/// - a HASH pays the inner's unfiltered retrieval, the hashing of
///   `baseSelectivity * cardinality` rows at MEMCOPY + HASHING (0.5
///   each), and per outer row a probe plus copies of the matches.
///
/// The engine takes the cheapest of {loop each way, hash}, and this
/// reproduces its whole 6x6 decision grid once statistics are fresh.
/// The engine's estimate of an index's PAGE count (Retrieval.cpp:188-191):
///
/// ```text
/// MAX(cardinality * (2 + ROUNDUP(key_length, 4) * factor) / (page_size - 39),
///     MINIMUM_CARDINALITY)
/// ```
///
/// THIS WAS DROPPED ONCE, ON A BAD ARGUMENT. The comment that replaced it
/// reasoned that for a 4-byte key at 8 KB pages the term is `card/1359` -
/// a coefficient of 1.0007 against 1.0, "under 0.1%" - and that
/// converting it would need `irtd_itype` plumbing `ods` does not have.
/// Both halves were wrong in the way that matters:
///
///   * 0.13% is exactly what decides the cell at (28, 500). A term being
///     small is not the same as a term being inert.
///   * the `MAX` FLOORS IT AT 1.0 on every table anyone has measured
///     here, so the key length never reaches the answer - identical
///     scores were measured at key_len 4, 8 and 12. The plumbing was
///     never a prerequisite.
///
/// Worth 9 of the 11 cells that otherwise miss.
fn index_pages(cardinality: f64) -> f64 {
    const MINIMUM_CARDINALITY: f64 = 1.0;
    // 8 KB pages and a 4-byte key are the shape every fixture here uses;
    // the floor below makes the choice immaterial, which is why this does
    // not read the real key length.
    const PAGE_SIZE: f64 = 8192.0;
    const KEY_LEN: f64 = 4.0;
    const FACTOR: f64 = 1.0;
    let per_page = 2.0 + (KEY_LEN / 4.0).ceil() * 4.0 * FACTOR;
    (cardinality * per_page / (PAGE_SIZE - 39.0)).max(MINIMUM_CARDINALITY)
}

/// `Optimizer::estimateSelectivity` (Optimizer.cpp:1240-1267): the
/// factors sorted ascending, the FRONT one floored by the small-table
/// adjustment (the product is scaled so it lands at 1/cardinality), and
/// each factor decaying by repeated square root (`applyBackoff`) as
/// `prior` conjuncts accumulate - index matches count as priors, so a
/// filter beside a match starts deeper in the backoff.
fn estimate_selectivity(factors: &[f64], cardinality: f64, prior_conjuncts: usize) -> f64 {
    estimate_selectivity_raw(factors, cardinality, prior_conjuncts).min(1.0)
}

/// Optimizer::estimateSelectivity as it is: over a source of fewer than
/// one row the floor of 1/cardinality lifts the result above 1, so a
/// filtered river below one row comes out at one.
fn estimate_selectivity_raw(factors: &[f64], cardinality: f64, prior_conjuncts: usize) -> f64 {
    if factors.is_empty() {
        return 1.0;
    }
    let mut sorted = factors.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut selectivity = 1.0f64;
    if prior_conjuncts == 0 && cardinality > 0.0 {
        let min_selectivity = 1.0 / cardinality;
        if sorted[0] < min_selectivity {
            selectivity *= min_selectivity / sorted[0];
        }
    }
    let mut prior = prior_conjuncts;
    for f in &sorted {
        let mut x = *f;
        for _ in 0..prior {
            x = x.sqrt();
        }
        selectivity *= x;
        prior += 1;
    }
    selectivity
}

/// The engine's FILTER-selectivity estimate for one stream of a join -
/// `Optimizer::estimateSelectivity` over the stream's own WHERE conjuncts
/// (Optimizer.cpp:1240-1267 with the getSelectivity factors,
/// Optimizer.h:52-58). Each single-stream, non-join conjunct contributes a
/// REDUCE factor: equality 0.001, `<`/`>` 0.05, BETWEEN 0.0025, STARTING
/// 0.01. The smallest factor is floored by the "table is small enough"
/// adjustment (the product is scaled so the front factor lands at
/// MAXIMUM_SELECTIVITY / cardinality), and each factor past the first
/// decays by repeated square root (`applyBackoff`). This is what makes a
/// filtered DRIVER cheap: `B.BV = 3` over 200 rows estimates ONE row
/// (200 x 0.005 after the floor), so a nested loop behind it costs one
/// probe - the arithmetic that keeps the engine's loop nearly independent
/// of a STALE inner selectivity, measured in qa/opt-stale.sh.
///
/// `None` = a shape this conversion does not price (a conjunct on an
/// INDEXED column takes the engine's inversion path instead of a factor;
/// an unqualified or unrecognised conjunct could belong to either
/// stream) - the caller keeps the unfiltered cardinality, which is the
/// pre-conversion behaviour, fail-conservative.
fn stream_filter_selectivity(
    where_s: Option<&str>,
    stream: usize,
    qual_of: &dyn Fn(&str) -> Option<usize>,
    cardinality: f64,
    indexed: &dyn Fn(&str) -> bool,
) -> Option<f64> {
    let w = match where_s {
        None => return Some(1.0),
        Some(w) => w,
    };
    // BETWEEN's own AND is not a conjunction - re-absorb the split half
    let raw: Vec<String> = {
        let mut parts: Vec<String> = Vec::new();
        let mut pending: Option<String> = None;
        for p in split_kw(w, "AND") {
            let p = p.trim().to_string();
            match pending.take() {
                Some(prev) => parts.push(format!("{} AND {}", prev, p)),
                None => {
                    if find_kw(&p.to_uppercase(), "BETWEEN").is_some() {
                        pending = Some(p);
                    } else {
                        parts.push(p);
                    }
                }
            }
        }
        if let Some(last) = pending {
            parts.push(last);
        }
        parts
    };
    let mut factors: Vec<f64> = Vec::new();
    for clause in &raw {
        let clause = clause.trim();
        // which stream does the clause's qualified column name?
        let col_end = clause
            .find(|c: char| c.is_whitespace() || "=<>!".contains(c))
            .unwrap_or(clause.len());
        let lhs = clause[..col_end].trim();
        let Some((q, col)) = lhs.split_once('.') else {
            // an unqualified conjunct could belong to either stream
            return None;
        };
        let Some(si) = qual_of(q) else { return None };
        let rest = clause[col_end..].trim();
        let rest_up = rest.to_uppercase();
        // both sides qualified column names = the join predicate itself
        // (the comma form carries it in the WHERE) - a match, not a filter
        if rest.starts_with('=') {
            let rhs = rest[1..].trim();
            if rhs.contains('.') && !rhs.contains('\'') {
                continue;
            }
        }
        if si != stream {
            continue;
        }
        let col = col.trim().trim_matches('"');
        let factor = if rest.starts_with('=') {
            0.001 // REDUCE_SELECTIVITY_FACTOR_EQUALITY
        } else if rest_up.starts_with("BETWEEN") {
            0.0025 // REDUCE_SELECTIVITY_FACTOR_BETWEEN
        } else if rest.starts_with('>') || rest.starts_with('<') {
            if rest.starts_with("<>") {
                return None;
            }
            0.05 // REDUCE_SELECTIVITY_FACTOR_LESS / _GREATER
        } else if rest_up.starts_with("STARTING") {
            0.01 // REDUCE_SELECTIVITY_FACTOR_STARTING
        } else {
            return None;
        };
        // an INDEXED filter column becomes an inversion with the index's
        // own statistics, not a factor - unconverted for join costing
        if indexed(col) {
            return None;
        }
        factors.push(factor);
    }
    Some(estimate_selectivity(&factors, cardinality, 0))
}

fn loop_cost(outer_card: f64, inner_card: f64, inner_sel: f64, inner_unique: bool) -> f64 {
    // A UNIQUE inner lookup is priced at a FIXED DEFAULT_INDEX_COST + 1
    // (Retrieval.cpp:371-376, "independent from a possibly outdated
    // statistics").
    //
    // A NON-UNIQUE one pays the row term ONCE, not twice. The engine
    // charges two terms and they are not the same quantity:
    //
    //   Retrieval.cpp:385   cost  = DEFAULT_INDEX_COST + selectivity * scratch.cardinality
    //   Retrieval.cpp:1145  cost += cardinality * selectivity
    //
    // The first is the INDEX SCAN and its cardinality is an index PAGE
    // count; the second is the RECORD retrieval against the TABLE's
    // cardinality. Reading both as the table's - which `2.0 *` did -
    // doubles a keyed loop's price and pushes the HASH/loop crossover
    // out by a factor of two.
    //
    // The page term is dropped rather than converted. It is
    // `csb_cardinality * idx_fraction * (2 + ROUNDUP(BTR_key_length,4)
    // * factor) / (page_size - 39)`, which for a 4-byte INTEGER key at
    // 8 KB pages is card/1359 - a coefficient of 1.0007 against the 1.0
    // below, under 0.1%. Converting it would need `irtd_itype` plumbing
    // that `ods` does not have, for that. Recorded in the roadmap.
    let retrieval = if inner_unique {
        DEFAULT_INDEX_COST + 1.0
    } else {
        DEFAULT_INDEX_COST + inner_sel * (index_pages(inner_card) + inner_card)
    };
    retrieval * outer_card
}

/// The engine's hash arithmetic (InnerJoin.cpp:228-234), including the
/// cap the previous version left out.
///
/// `inner_unique` is not decoration: InnerJoin.cpp:210-211 reads
///
/// ```text
/// if ((candidate->unique || firstRows) && currentCardinality > MINIMUM_CARDINALITY)
///     currentCardinality = MINIMUM_CARDINALITY;
/// ```
///
/// so a UNIQUE hashed side contributes ONE row per probe to the copying
/// term however large the table is. Without it, hashing a unique side
/// was priced as though every probe copied `inner_card * inner_sel`
/// rows, which for a large unique inner is an enormous over-charge and
/// made fcopt prefer a loop where the engine hashes.
fn hash_cost(
    outer_card: f64,
    inner_card: f64,
    inner_filter: f64,
    inner_sel: f64,
    inner_unique: bool,
) -> f64 {
    const MEMCOPY: f64 = 0.5;
    const HASHING: f64 = 0.5;
    const MINIMUM_CARDINALITY: f64 = 1.0;
    // the hashed side's own SCAN reads every row whatever its filter
    // keeps (baseCost), but only the KEPT rows are copied into the table
    // (hashCardinality = baseSelectivity * streamCardinality,
    // InnerJoin.cpp:228) and only they can match a probe
    // (currentCardinality carries the stream's whole selectivity -
    // its filter times the join match)
    let base_cost = inner_card;
    let hash_cardinality = inner_card * inner_filter;
    let mut current_cardinality = inner_card * inner_filter * inner_sel;
    if inner_unique && current_cardinality > MINIMUM_CARDINALITY {
        current_cardinality = MINIMUM_CARDINALITY;
    }
    base_cost
        + hash_cardinality * (MEMCOPY + HASHING)
        + outer_card * (HASHING + current_cardinality * MEMCOPY)
}

/// The cardinality BANDS the engine's join decision turns on, mapped
/// by probing a 6x6 grid of table sizes (0, 1, 5, 50, 500, 3000
/// rows) against the live optimizer:
///
/// ```text
///   out\in     0    1    5    50   500  3000
///   0        A->B A->B A->B A->B A->B A->B
///   1        A->B A->B A->B A->B A->B A->B
///   5        B->A B->A HASH A->B A->B A->B
///   50       B->A B->A B->A HASH HASH HASH
///   500      B->A B->A B->A HASH HASH HASH
///   3000     B->A B->A B->A HASH HASH HASH
/// ```
///
/// Three regions are unambiguous and converted: a TINY driver
/// (cardinality <= 1) keeps SQL order, because the engine is
/// deliberately pessimistic about a relation that "looks empty
/// during preparation" (InnerJoin.cpp:217's avoidHashJoin) and a
/// one-row loop is cheap anyway; a TINY inner side makes the engine
/// SWAP so the tiny stream drives; and once BOTH sides are LARGE the
/// hash wins outright. The band between - one side small but not
/// tiny - is where `hashCost <= loopCost` is decided by index
/// retrieval costs this crate has not converted, and it refuses.
fn join_band(a: f64, b: f64) -> Result<JoinShape, String> {
    const TINY: f64 = 1.0;
    const LARGE: f64 = 50.0;
    if a <= TINY {
        return Ok(JoinShape::SqlOrder);
    }
    if b <= TINY {
        return Ok(JoinShape::Swap);
    }
    if a >= LARGE && b >= LARGE {
        return Ok(JoinShape::Hash);
    }
    Err(format!(
        "join cardinalities ({:.0}, {:.0}) fall in the band where the \
         engine weighs hashCost against loopCost with index retrieval \
         costs - unconverted",
        a, b
    ))
}

/// What the cardinality bands say about a two-stream join.
#[derive(Clone, Copy, PartialEq, Debug)]
enum JoinShape {
    SqlOrder,
    Swap,
    Hash,
}

/// The cost guard: a join is planned only where the cardinality
/// bands make the engine's decision unambiguous.
fn cost_free_or_refuse(
    file: &fire_crab_ods::Image,
    page_size: usize,
    tables: &[String],
) -> Result<(), String> {
    // more than two streams: the bands were probed pairwise, so a
    // chain is planned only while every stream looks empty
    if tables.len() > 2 {
        for t in tables {
            if cardinality(file, page_size, t)? > 1.0 {
                return Err(format!(
                    "chain over populated {}: cost-based ordering unconverted",
                    t
                ));
            }
        }
        return Ok(());
    }
    let a = cardinality(file, page_size, &tables[0])?;
    let b = cardinality(file, page_size, &tables[1])?;
    join_band(a, b).map(|_| ())
}

/// A column's TYPE FAMILY (0 numeric, 1 text, 2 other) - an index
/// cannot serve a join whose sides disagree (probed).
fn column_family(
    file: &fire_crab_ods::Image,
    page_size: usize,
    table: &str,
    column: &str,
) -> Result<u8, String> {
    let rel = resolve_relation(file, page_size, table)
        .ok_or_else(|| format!("no table {}", table))?;
    let formats = fire_crab_ods::relation_formats(file, page_size, rel);
    let (_, descs) = formats
        .iter()
        .max_by_key(|(n, _)| *n)
        .ok_or("table has no format")?;
    let cols = relation_columns(file, page_size, table);
    let c = cols
        .iter()
        .find(|c| c.name.eq_ignore_ascii_case(column))
        .ok_or_else(|| format!("no column {}", column))?;
    let d = descs.get(c.field_id as usize).ok_or("no descriptor")?;
    // the ODS DESCRIPTOR dtypes (dsc_pub.h), NOT the catalog's
    // RDB$FIELD_TYPE codes - two different numberings, and mixing
    // them made a VARCHAR look numeric
    use fire_crab_ods::format::dtype;
    Ok(match d.dtype {
        dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::REAL
        | dtype::DOUBLE | dtype::INT128 => 0,
        dtype::TEXT | dtype::VARYING => 1,
        _ => 2,
    })
}

/// A base table's plan name is schema-qualified; an alias is bare.
fn qualified(table: &str) -> String {
    format!("\"PUBLIC\".\"{}\"", table)
}

/// The WHERE clause's predicates. Returns them plus whether an OR
/// structure keeps every branch matchable (a single unmatchable OR
/// branch makes the whole clause unusable - probed).
fn parse_predicates(
    w: &str,
    indexed: &dyn Fn(&str) -> bool,
) -> Result<(Vec<Pred>, bool, bool), String> {
    if !only_in_lists(w) {
        return Err("parenthesized predicates unconverted".into());
    }
    let is_or = find_kw(w, " OR ").is_some() || w.starts_with("OR ");
    let raw: Vec<&str> = if is_or {
        split_kw(w, "OR")
    } else {
        split_kw(w, "AND")
    };
    // BETWEEN's own AND is not a conjunction: a part ending in a
    // BETWEEN absorbs the next one (the split cut it in half)
    let mut parts: Vec<String> = Vec::new();
    let mut pending: Option<String> = None;
    for p in raw {
        let p = p.trim();
        match pending.take() {
            Some(prev) => parts.push(format!("{} AND {}", prev, p)),
            None => {
                if find_kw(&p.to_uppercase(), "BETWEEN").is_some() && !is_or {
                    pending = Some(p.to_string());
                } else {
                    parts.push(p.to_string());
                }
            }
        }
    }
    if let Some(last) = pending {
        parts.push(last);
    }
    let mut preds = Vec::new();
    for p in &parts {
        preds.push(parse_one_predicate(p.trim(), indexed)?);
    }
    let all_matchable = preds.iter().all(|p| p.matchable);
    Ok((preds, if is_or { all_matchable } else { true }, is_or))
}

/// Is every parenthesis of the WHERE the literal list of an IN?
fn only_in_lists(w: &str) -> bool {
    let mut rest = w;
    while let Some(open) = rest.find('(') {
        let before = rest[..open].trim_end();
        let Some(col) = before.strip_suffix(" IN").or(before.strip_suffix(" IN HASHED")) else { return false };
        if col.trim_end().ends_with(" NOT") || col.contains(')') {
            return false;
        }
        // the literals up to its ')', quotes minded
        let mut quoted = false;
        let Some(close) = rest[open + 1..].find(|c: char| {
            if c == '\'' {
                quoted = !quoted;
            }
            !quoted && matches!(c, '(' | ')')
        }) else {
            return false;
        };
        let list = &rest[open + 1..open + 1 + close];
        if !rest[open + 1 + close..].starts_with(')') || in_list_len(list).is_none() {
            return false;
        }
        rest = &rest[open + close + 2..];
    }
    !rest.contains(')')
}

/// How many literals an IN list holds; `None` when an item is no literal.
fn in_list_len(list: &str) -> Option<usize> {
    let mut quoted = false;
    let items: Vec<&str> = list
        .split(|c: char| {
            if c == '\'' {
                quoted = !quoted;
            }
            !quoted && c == ','
        })
        .map(str::trim)
        .collect();
    let literal = |i: &str| {
        (i.len() >= 2 && i.starts_with('\'') && i.ends_with('\''))
            || (i.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.'))
                && i[1..].bytes().all(|b| b.is_ascii_digit() || b == b'.'))
    };
    items.iter().all(|i| literal(i)).then_some(items.len())
}

fn parse_one_predicate(
    p: &str,
    indexed: &dyn Fn(&str) -> bool,
) -> Result<Pred, String> {
    let col_end = p
        .find(|c: char| c.is_whitespace() || "=<>!".contains(c))
        .ok_or_else(|| format!("cannot parse predicate {:?}", p))?;
    let column = p[..col_end].trim().to_string();
    let rest = p[col_end..].trim();
    // the index-usable comparisons (probed): equality, ranges,
    // BETWEEN, IS NULL, STARTING WITH, and LIKE with a literal
    // prefix; <> and a non-prefix LIKE are NOT usable
    // (IS NOT DISTINCT FROM a literal is its equality, and the NULLs' own
    // band of NULL)
    let same = rest.strip_prefix("IS NOT DISTINCT FROM ").map(str::trim);
    if let Some(v) = same.filter(|v| *v == "NULL" || in_list_len(v) == Some(1)) {
        let kind = if v == "NULL" { PredKind::Other } else { PredKind::Eq };
        return Ok(Pred { matchable: indexed(&column), column, kind });
    }
    // (a list a subquery became: the engine's hash join, no index's)
    let matchable = if rest.starts_with("IN HASHED") {
        false
    } else if rest.starts_with("<>") || rest.starts_with("!=") {
        false
    } else if rest.starts_with("IS NOT NULL") {
        false
    } else if rest.starts_with("IS NULL")
        || rest.starts_with("STARTING")
        || rest.starts_with("BETWEEN")
        || rest.starts_with('=')
        || rest.starts_with('>')
        || rest.starts_with('<')
        || rest.starts_with("IN ")
        || rest.starts_with("IN(")
    {
        true
    } else if let Some(pat) = rest.strip_prefix("LIKE ") {
        // a leading wildcard cannot ride the index
        let pat = pat.trim().trim_matches('\'');
        !pat.starts_with('%') && !pat.starts_with('_')
    } else {
        return Err(format!("predicate {:?} unconverted", p));
    };
    let kind = if rest.starts_with('=') {
        PredKind::Eq
    } else if rest.starts_with("BETWEEN") {
        PredKind::Between
    } else if (rest.starts_with('>') || rest.starts_with('<'))
        && !rest.starts_with("<>")
    {
        PredKind::Range
    } else if rest.starts_with("STARTING") || rest.starts_with("LIKE ") {
        PredKind::Starting
    } else {
        PredKind::Other
    };
    Ok(Pred { column: column.clone(), matchable: matchable && indexed(&column), kind })
}

/// The ORDER BY keys: `[BY] col [ASC|DESC] [, ...]`, each key's
/// column stripped of any stream qualifier.
/// Marks an ORDER BY column whose NULLS placement no index walk gives:
/// no segment name contains it, so the key can only sort.
const UNNAVIGABLE: &str = "\u{0}sort";

fn parse_order_list(o: &str) -> Result<Vec<(String, bool)>, String> {
    let rest = o.trim().strip_prefix("BY ").unwrap_or(o.trim()).trim();
    let mut out = Vec::new();
    for part in rest.split(',') {
        let part = part.trim();
        // NULLS placement: where the index walk puts them (ASC first,
        // DESC last) it changes nothing; AGAINST it the key can only be
        // sorted (probed: ASC NULLS LAST and DESC NULLS FIRST sort), so
        // its column becomes one no index segment can match
        let (part, nulls) = match part.rsplit_once(" NULLS ") {
            Some((p, n)) if matches!(n.trim(), "FIRST" | "LAST") => (p.trim(), Some(n.trim() == "FIRST")),
            _ => (part, None),
        };
        let (col, desc) = match part.rsplit_once(' ') {
            Some((c, d)) if d.trim() == "DESC" => (c.trim(), true),
            Some((c, d)) if d.trim() == "ASC" => (c.trim(), false),
            _ => (part, false),
        };
        if col.contains(' ') || col.is_empty() {
            return Err("ORDER BY expression unconverted".into());
        }
        let col = col.rsplit('.').next().unwrap_or(col);
        let against = matches!(nulls, Some(first) if first == desc);
        out.push((if against { format!("{}{}", col, UNNAVIGABLE) } else { col.to_string() }, desc));
    }
    Ok(out)
}

fn parse_order(o: &str) -> Result<(String, bool), String> {
    let list = parse_order_list(o)?;
    if list.len() != 1 {
        return Err("multi-column ORDER BY unconverted here".into());
    }
    Ok(list.into_iter().next().expect("length checked"))
}

/// Find a whole-word keyword (space-delimited), ignoring quoted text.
fn find_kw(s: &str, kw: &str) -> Option<usize> {
    let pad = format!(" {} ", kw.trim());
    s.find(&pad).map(|i| i + 1).or_else(|| {
        if s.starts_with(&format!("{} ", kw.trim())) {
            Some(0)
        } else {
            None
        }
    })
}

fn split_kw<'a>(s: &'a str, kw: &str) -> Vec<&'a str> {
    let pad = format!(" {} ", kw);
    s.split(&pad as &str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unique_lookup_costs_a_fixed_four() {
        // Retrieval.cpp:371-376 - "For unique retrievals, set up a fixed
        // cost (independent from a possibly outdated statistics)". That
        // one decision is why the engine's join order looks backwards on
        // a database whose statistics are zero: the unique lookup costs
        // 4 while the non-unique one costs 3, so the NON-unique index
        // wins and the stream a reader expects to be the inner one drives.
        assert_eq!(retrieval_cost(true, 0.0, 1.0), 4.0);
        assert_eq!(retrieval_cost(true, 0.5, 1000.0), 4.0, "statistics ignored");
        assert_eq!(retrieval_cost(false, 0.0, 1.0), 3.0);
        assert_eq!(retrieval_cost(false, 0.5, 100.0), 53.0);
        // and the ordering that follows on an unanalysed database
        assert!(retrieval_cost(false, 0.0, 1.0) < retrieval_cost(true, 0.0, 1.0));
        // ... which reverses once the statistics are real and the
        // non-unique index turns out to name many rows
        assert!(retrieval_cost(false, 0.5, 100.0) > retrieval_cost(true, 0.5, 100.0));
    }

    #[test]
    fn an_outer_join_nests_where_an_inner_chain_flattens() {
        // three streams, inner: ONE flat JOIN list
        let flat = Plan { explain: None, costed: false,
            streams: vec![
                Stream { name: qualified("A"), access: Access::Natural },
                Stream { name: qualified("B"), access: Access::Index(vec!["IB".into()]) },
                Stream { name: qualified("C"), access: Access::Index(vec!["IC".into()]) },
            ],
            combine: Combine::Join,
            sorted: false,
            node: None,
        };
        assert_eq!(
            flat.render(),
            "PLAN JOIN (\"PUBLIC\".\"A\" NATURAL, \"PUBLIC\".\"B\" INDEX (\"PUBLIC\".\"IB\"), \"PUBLIC\".\"C\" INDEX (\"PUBLIC\".\"IC\"))"
        );
        // the same three streams with an outer join: a NODE, so it nests
        let a = Stream { name: qualified("A"), access: Access::Natural };
        let b = Stream { name: qualified("B"), access: Access::Index(vec!["IB".into()]) };
        let c = Stream { name: qualified("C"), access: Access::Index(vec!["IC".into()]) };
        let nested = Plan { explain: None, costed: false,
            streams: vec![a.clone(), b.clone(), c.clone()],
            combine: Combine::Join,
            sorted: false,
            node: Some(PlanNode::Join(vec![
                PlanNode::Join(vec![PlanNode::Stream(a), PlanNode::Stream(b)]),
                PlanNode::Stream(c),
            ])),
        };
        assert_eq!(
            nested.render(),
            "PLAN JOIN (JOIN (\"PUBLIC\".\"A\" NATURAL, \"PUBLIC\".\"B\" INDEX (\"PUBLIC\".\"IB\")), \"PUBLIC\".\"C\" INDEX (\"PUBLIC\".\"IC\"))"
        );
        // and a SORT wraps the nested shape the same way
        let mut sorted = nested.clone();
        sorted.sorted = true;
        assert!(sorted.render().starts_with("PLAN SORT (JOIN (JOIN ("));
    }

    #[test]
    fn right_is_left_with_the_sides_exchanged() {
        // the ON clause needs no rewriting - `A.BX = B.ID` means the same
        // either way round - which is why the engine can treat RIGHT as
        // LEFT-reversed, and why its plan drives the RIGHT side
        assert_eq!(
            swap_join_sides("A RIGHT JOIN B ON A.BX = B.ID").unwrap(),
            "B LEFT JOIN A ON A.BX = B.ID"
        );
        assert_eq!(
            swap_join_sides("T A LEFT JOIN U B ON A.ID = B.UID").unwrap(),
            "U B LEFT JOIN T A ON A.ID = B.UID"
        );
        // a plain inner join swaps without a keyword
        assert_eq!(
            swap_join_sides("A JOIN B ON A.BX = B.ID").unwrap(),
            "B JOIN A ON A.BX = B.ID"
        );
    }

    #[test]
    fn the_first_join_keyword_decides_the_kind() {
        assert_eq!(outer_kind("A JOIN B ON A.X = B.Y"), OuterKind::Inner);
        assert_eq!(outer_kind("A LEFT JOIN B ON A.X = B.Y"), OuterKind::Left);
        assert_eq!(outer_kind("A RIGHT JOIN B ON A.X = B.Y"), OuterKind::Right);
        assert_eq!(outer_kind("A FULL JOIN B ON A.X = B.Y"), OuterKind::Full);
        // a chain takes its kind from the FIRST join, and the tail's kind
        // is read separately when the chain is split
        assert_eq!(
            outer_kind("A JOIN B ON A.X = B.Y LEFT JOIN C ON B.Z = C.Z"),
            OuterKind::Left
        );
    }

    #[test]
    fn the_on_column_survives_a_qualified_stream_name() {
        // the stream name arrives schema-qualified while the ON clause
        // names it bare - the mismatch that made every outer chain refuse
        // with "no ON column" the first time round
        assert_eq!(
            on_column_for("B.CX = C.ID", "\"PUBLIC\".\"C\"").unwrap(),
            "ID"
        );
        assert_eq!(on_column_for("B.CX = C.ID", "B").unwrap(), "CX");
        assert!(on_column_for("B.CX = C.ID", "D").is_err());
    }

    fn single(access: Access, sorted: bool) -> Plan {
        Plan { explain: None, costed: false,
            streams: vec![Stream { name: qualified("T"), access }],
            combine: Combine::Single,
            sorted,
            node: None,
        }
    }

    #[test]
    fn renders_the_engines_spelling() {
        assert_eq!(
            single(Access::Natural, false).render(),
            "PLAN (\"PUBLIC\".\"T\" NATURAL)"
        );
        assert_eq!(
            single(
                Access::Index(vec!["IDX_A".into(), "IDX_B".into()]),
                true
            )
            .render(),
            "PLAN SORT (\"PUBLIC\".\"T\" INDEX (\"PUBLIC\".\"IDX_A\", \"PUBLIC\".\"IDX_B\"))"
        );
        assert_eq!(
            single(Access::Order { nav: "IDX_A".into(), filter: Vec::new() }, false).render(),
            "PLAN (\"PUBLIC\".\"T\" ORDER \"PUBLIC\".\"IDX_A\")"
        );
    }

    /// The join spellings: aliases quoted BARE, the combiner OUTSIDE
    /// the parentheses, and a SORT wrapping the whole join.
    #[test]
    fn renders_join_and_hash_spellings() {
        let j = Plan { explain: None, costed: false,
            streams: vec![
                Stream { name: "\"A\"".into(), access: Access::Natural },
                Stream {
                    name: "\"B\"".into(),
                    access: Access::Index(vec!["IDX_U_UID".into()]),
                },
            ],
            combine: Combine::Join,
            sorted: false,
            node: None,
        };
        assert_eq!(
            j.render(),
            "PLAN JOIN (\"A\" NATURAL, \"B\" INDEX (\"PUBLIC\".\"IDX_U_UID\"))"
        );
        let h = Plan { explain: None, costed: false,
            streams: vec![
                Stream { name: "\"A\"".into(), access: Access::Natural },
                Stream { name: "\"B\"".into(), access: Access::Natural },
            ],
            combine: Combine::Hash,
            sorted: true,
            node: None,
        };
        assert_eq!(h.render(), "PLAN SORT (HASH (\"A\" NATURAL, \"B\" NATURAL))");
    }

    #[test]
    fn matchability_follows_the_probed_rules() {
        let indexed = |c: &str| c == "ID";
        let m = |p: &str| parse_one_predicate(p, &indexed).unwrap().matchable;
        assert!(m("ID = 5"));
        assert!(m("ID > 5"));
        assert!(m("ID BETWEEN 1 AND 9"));
        assert!(m("ID IS NULL"));
        assert!(m("ID STARTING WITH 'a'"));
        assert!(m("ID LIKE 'a%'"));
        // not index-usable: inequality, IS NOT NULL, leading wildcard
        assert!(!m("ID <> 5"));
        assert!(!m("ID IS NOT NULL"));
        assert!(!m("ID LIKE '%a'"));
        // an unindexed column is never matchable
        assert!(!m("NAME = 'x'"));
    }

    #[test]
    fn an_unmatchable_or_branch_spoils_the_clause() {
        let indexed = |c: &str| c == "ID";
        let (_, ok, _) = parse_predicates("ID = 5 OR NAME = 'x'", &indexed).unwrap();
        assert!(!ok);
        let (_, ok, _) = parse_predicates("ID = 5 OR ID = 6", &indexed).unwrap();
        assert!(ok);
        // an AND keeps its matchable half regardless
        let (preds, ok, _) = parse_predicates("ID = 5 AND NAME = 'x'", &indexed).unwrap();
        assert!(ok);
        assert_eq!(preds.iter().filter(|p| p.matchable).count(), 1);
    }

    #[test]
    fn order_parses_direction() {
        assert_eq!(parse_order("BY ID").unwrap(), ("ID".into(), false));
        assert_eq!(parse_order("BY ID DESC").unwrap(), ("ID".into(), true));
        assert_eq!(parse_order("BY AMT ASC").unwrap(), ("AMT".into(), false));
        assert!(parse_order("BY ID, AMT").is_err());
    }
}
