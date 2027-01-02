//! VIEWS, expanded where the engine expands them: when the request is
//! compiled, from the record selection stored in `RDB$VIEW_BLR`
//! (`RelationSourceNode::pass1Source`), a column of the view becoming the
//! base column or the expression it is defined as (`FieldNode::pass1`).
//!
//! A view's stream becomes a derived table - the view's own rse, under
//! contexts of its own at every place it is read - so all that runs a derived
//! table runs a view: a condition goes down to the base table's index, FIRST
//! stops the reading. (The engine takes the streams of a plain inner view
//! into the rse around it; the rows are the same.)

use super::*;
use std::collections::HashMap;

/// What a walk of a request's tree meets; every method may rewrite it.
trait Walk {
    /// a context, where it is bound and where it is named
    fn ctx(&mut self, _c: &mut u8) {}
    /// an expression, before what it holds: true when it is done with
    fn expr(&mut self, _e: &mut Expr) -> bool {
        false
    }
    /// a condition, before what it holds
    fn boolean(&mut self, _b: &mut Bool) {}
    fn stream(&mut self, _s: &mut Stream) {}
    /// a record selection, before what it holds
    fn rse(&mut self, _r: &mut Rse) {}
    fn side(&mut self, _s: &mut JoinSource) {}
    /// a relation read or written by its record: `MODIFY`, `ERASE`, `STORE`
    fn target(&mut self, _relation: &str) {}
}

fn exprs<W: Walk>(w: &mut W, list: &mut [Expr]) {
    list.iter_mut().for_each(|e| expr(w, e));
}

fn keys<W: Walk>(w: &mut W, list: &mut [SortKey]) {
    list.iter_mut().for_each(|k| expr(w, &mut k.expr));
}

fn expr<W: Walk>(w: &mut W, e: &mut Expr) {
    if w.expr(e) {
        return;
    }
    match e {
        Expr::Derived(streams, a) => {
            streams.iter_mut().for_each(|c| w.ctx(c));
            expr(w, a);
        }
        Expr::Field(c, _) | Expr::Fid(c, _) => w.ctx(c),
        Expr::Arith(_, a, b) => {
            expr(w, a);
            expr(w, b);
        }
        Expr::GenId(_, step) => step.iter_mut().for_each(|a| expr(w, a)),
        Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) | Expr::Checked(_, a) => expr(w, a),
        Expr::Substr(a, b, c) => {
            expr(w, a);
            expr(w, b);
            expr(w, c);
        }
        Expr::AtTz(a, zone) => {
            expr(w, a);
            zone.iter_mut().for_each(|z| expr(w, z));
        }
        Expr::Coalesce(v) | Expr::Function(_, _, v) | Expr::SysFn(_, v) | Expr::SubFunction(_, v) => exprs(w, v),
        Expr::Decode(a, conds, results) => {
            expr(w, a);
            exprs(w, conds);
            exprs(w, results);
        }
        Expr::ValueIf(c, a, b) => {
            boolean(w, c);
            expr(w, a);
            expr(w, b);
        }
        Expr::Via(r, a, b) => {
            rse(w, r);
            expr(w, a);
            expr(w, b);
        }
        Expr::BoolAsValue(b) => boolean(w, b),
        Expr::ColumnDefault(..)
        | Expr::Variable(_)
        | Expr::Parameter(..)
        | Expr::Literal(_)
        | Expr::Null
        | Expr::RowCount
        | Expr::Connection
        | Expr::SessionName(_)
        | Expr::ErrInfo(_)
        | Expr::Clock(..)
        | Expr::TriggerAction => {}
    }
}

fn boolean<W: Walk>(w: &mut W, b: &mut Bool) {
    w.boolean(b);
    match b {
        Bool::NoRecord(c) => w.ctx(c),
        Bool::Cmp(_, x, y) | Bool::Like(x, y) | Bool::Starting(x, y) => {
            expr(w, x);
            expr(w, y);
        }
        Bool::And(x, y) | Bool::Or(x, y) => {
            boolean(w, x);
            boolean(w, y);
        }
        Bool::Not(x) => boolean(w, x),
        Bool::Missing(x) => expr(w, x),
        Bool::InList(x, v) => {
            expr(w, x);
            exprs(w, v);
        }
        Bool::Between(x, lo, hi) => {
            expr(w, x);
            expr(w, lo);
            expr(w, hi);
        }
        Bool::Any(r) | Bool::UniqueRse(r) | Bool::Quantified { rse: r, .. } => rse(w, r),
    }
}

fn rse<W: Walk>(w: &mut W, r: &mut Rse) {
    w.rse(r);
    stream(w, &mut r.stream);
    r.boolean.iter_mut().for_each(|b| boolean(w, b));
    keys(w, &mut r.sort);
    r.first.iter_mut().for_each(|e| expr(w, e));
    r.skip.iter_mut().for_each(|e| expr(w, e));
    exprs(w, &mut r.project);
}

fn stream<W: Walk>(w: &mut W, s: &mut Stream) {
    w.stream(s);
    match s {
        Stream::Relation { context, .. } => w.ctx(context),
        Stream::Aggregate(a) => {
            w.ctx(&mut a.context);
            rse(w, &mut a.source);
            exprs(w, &mut a.group_by);
            for (_, m) in &mut a.map {
                match m {
                    MapItem::Agg(_, x) => x.iter_mut().for_each(|x| expr(w, x)),
                    MapItem::Fn(_, v) => exprs(w, v),
                    MapItem::List { value, delim, order, .. } => {
                        expr(w, value);
                        expr(w, delim);
                        keys(w, order);
                    }
                    MapItem::Hypo { args, order, .. } => {
                        exprs(w, args);
                        keys(w, order);
                    }
                    MapItem::Value(x) => expr(w, x),
                }
            }
        }
        Stream::Join { streams, on, .. } => {
            for side in streams {
                w.side(side);
                match side {
                    JoinSource::Rel(r) => w.ctx(&mut r.context),
                    JoinSource::Nested(n) => stream(w, n),
                }
            }
            on.iter_mut().for_each(|b| boolean(w, b));
        }
        Stream::Derived(r) => rse(w, r),
        Stream::Union { context, branches } => {
            w.ctx(context);
            for (r, map) in branches {
                rse(w, r);
                map.iter_mut().for_each(|(_, x)| expr(w, x));
            }
        }
        Stream::Series { context, args, .. } => {
            w.ctx(context);
            exprs(w, &mut args[..]);
        }
        Stream::Procedure { context, args, .. } => {
            w.ctx(context);
            exprs(w, args);
        }
        Stream::Recurse { context, anchor, anchor_map, member, rec_map } => {
            w.ctx(context);
            rse(w, anchor);
            anchor_map.iter_mut().for_each(|(_, x)| expr(w, x));
            rse(w, member);
            rec_map.iter_mut().for_each(|(_, x)| expr(w, x));
        }
        Stream::Window { source, windows } => {
            rse(w, source);
            for win in windows {
                w.ctx(&mut win.context);
                exprs(w, &mut win.partition);
                keys(w, &mut win.order);
                for (_, m) in &mut win.map {
                    match m {
                        WinItem::Agg(_, x) => x.iter_mut().for_each(|x| expr(w, x)),
                        WinItem::Fn(_, v) => exprs(w, v),
                        WinItem::Value(x) => expr(w, x),
                    }
                }
                if let Some(f) = &mut win.frame {
                    f.start.value.iter_mut().for_each(|x| expr(w, x));
                    f.end.value.iter_mut().for_each(|x| expr(w, x));
                }
            }
        }
    }
}

fn target<W: Walk>(w: &mut W, t: &mut Target) {
    if let Target::Field(c, _) = t {
        w.ctx(c);
    }
}

fn stmt<W: Walk>(w: &mut W, s: &mut Stmt) {
    match s {
        Stmt::Raise(Some((_, Raised::Message(x)))) => expr(w, x),
        Stmt::Raise(Some((_, Raised::Values(values)))) => values.iter_mut().for_each(|x| expr(w, x)),
        Stmt::Raise(_) => {}
        Stmt::CheckViolated | Stmt::InitVariable(_) | Stmt::Declared(_) | Stmt::Stall | Stmt::Leave(_) | Stmt::Continue(_) => {}
        Stmt::Begin(list) => list.iter_mut().for_each(|x| stmt(w, x)),
        Stmt::Label(_, x) | Stmt::Send(_, x) | Stmt::Loop(_, x) | Stmt::Savepoint(x) | Stmt::Merge(x, _) | Stmt::Positioned(x) => stmt(w, x),
        Stmt::For(_, r, x) => {
            rse(w, r);
            stmt(w, x);
        }
        Stmt::Assign(e, t) => {
            expr(w, e);
            target(w, t);
        }
        Stmt::If(b, then, els) => {
            boolean(w, b);
            stmt(w, then);
            els.iter_mut().for_each(|x| stmt(w, x));
        }
        Stmt::ForRange { from, to, by, body, .. } => {
            expr(w, from);
            expr(w, to);
            by.iter_mut().for_each(|x| expr(w, x));
            stmt(w, body);
        }
        Stmt::Block(x, handlers) => {
            stmt(w, x);
            handlers.iter_mut().for_each(|(_, h)| stmt(w, h));
        }
        Stmt::Modify { relation, org, new, sets, ret, .. } => {
            w.target(relation);
            w.ctx(org);
            w.ctx(new);
            sets.iter_mut().for_each(|(e, _)| expr(w, e));
            for (e, t) in ret {
                expr(w, e);
                target(w, t);
            }
        }
        Stmt::Store { relation, context, sets, ret } => {
            w.target(relation);
            w.ctx(context);
            sets.iter_mut().for_each(|(e, _)| expr(w, e));
            for (e, t) in ret {
                expr(w, e);
                target(w, t);
            }
        }
        Stmt::Erase { relation, context, ret } => {
            w.target(relation);
            w.ctx(context);
            for (e, t) in ret {
                expr(w, e);
                target(w, t);
            }
        }
        Stmt::Open(_, _, r, columns) => {
            rse(w, r);
            stmt(w, columns);
        }
        Stmt::Close(_) => {}
        Stmt::Fetch(_, way, sets) => {
            way.iter_mut().for_each(|x| expr(w, &mut x.2));
            sets.iter_mut().for_each(|x| stmt(w, x));
        }
        Stmt::CallSub(_, args, outs) => {
            exprs(w, args);
            outs.iter_mut().for_each(|t| target(w, t));
        }
    }
}

/// A view as the catalog defines it, the views it reads expanded.
struct Defined {
    rse: Rse,
    /// each column: a value over the rse's contexts
    cols: HashMap<String, Expr>,
}

/// One place a view is read: its columns under that place's contexts.
struct Placed {
    cols: HashMap<String, Expr>,
    /// the streams the view's row is made of
    streams: Vec<u8>,
}

struct Expander<'a> {
    file: &'a fire_crab_ods::Image,
    page_size: usize,
    /// the views met, `None` for a relation that is none
    known: HashMap<String, Option<std::rc::Rc<Defined>>>,
    /// the views being read, for one that would read itself
    open: Vec<String>,
    /// what they read
    read: ViewsRead,
}

/// What the views of a request read ([expand_views]), which its BLR does not
/// show.
#[derive(Default)]
pub struct ViewsRead {
    /// how many views there are
    pub views: usize,
    /// the tables, by name
    pub tables: Vec<String>,
    /// a text outside ASCII stands in one's definition
    pub foreign_text: bool,
}

struct ForeignText(bool);

impl Walk for ForeignText {
    fn expr(&mut self, e: &mut Expr) -> bool {
        self.0 |= matches!(e, Expr::Literal(Value::Text(t)) if !t.is_ascii());
        false
    }
}

/// The contexts a walk meets.
#[derive(Default)]
struct Contexts(std::collections::BTreeSet<u8>);

impl Walk for Contexts {
    fn ctx(&mut self, c: &mut u8) {
        self.0.insert(*c);
    }
}

struct Renumber(HashMap<u8, u8>);

impl Walk for Renumber {
    fn ctx(&mut self, c: &mut u8) {
        if let Some(n) = self.0.get(c) {
            *c = *n;
        }
    }
}

/// The streams that make an rse's row, as a value over it names them.
fn row_streams(s: &Stream, out: &mut Vec<u8>) {
    match s {
        Stream::Relation { context, .. }
        | Stream::Union { context, .. }
        | Stream::Series { context, .. }
        | Stream::Procedure { context, .. }
        | Stream::Recurse { context, .. } => out.push(*context),
        Stream::Aggregate(a) => out.push(a.context),
        Stream::Join { streams, .. } => {
            for side in streams {
                match side {
                    JoinSource::Rel(r) => out.push(r.context),
                    JoinSource::Nested(n) => row_streams(n, out),
                }
            }
        }
        Stream::Derived(r) => row_streams(&r.stream, out),
        Stream::Window { windows, .. } => out.extend(windows.iter().map(|w| w.context)),
    }
}

/// Whether NULLs in every column of `streams` settle a condition against the
/// row - as the engine reads it off the tree (`ExprNode::ignoreNulls`), with
/// a view's column still the column it is written as.
fn ignores_nulls(b: &Bool, streams: &[u8]) -> bool {
    let e = |x: &Expr| value_ignores_nulls(x, streams);
    match b {
        Bool::Cmp(op, ..) if *op == blr::EQUIV => false,
        Bool::Cmp(_, x, y) | Bool::Like(x, y) | Bool::Starting(x, y) => e(x) || e(y),
        Bool::Between(x, lo, hi) => e(x) || e(lo) || e(hi),
        Bool::And(x, y) => ignores_nulls(x, streams) || ignores_nulls(y, streams),
        Bool::Or(x, y) => ignores_nulls(x, streams) && ignores_nulls(y, streams),
        Bool::Not(x) => ignores_nulls(x, streams),
        Bool::InList(x, v) => e(x) || v.iter().all(e),
        Bool::NoRecord(_) | Bool::Missing(_) | Bool::Any(_) | Bool::UniqueRse(_) | Bool::Quantified { .. } => false,
    }
}

fn value_ignores_nulls(x: &Expr, streams: &[u8]) -> bool {
    let e = |x: &Expr| value_ignores_nulls(x, streams);
    match x {
        Expr::Field(c, _) | Expr::Fid(c, _) => streams.contains(c),
        Expr::Derived(_, a) | Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) | Expr::Checked(_, a) => e(a),
        Expr::Arith(_, a, b) => e(a) || e(b),
        Expr::Substr(a, b, c) => e(a) || e(b) || e(c),
        Expr::AtTz(a, zone) => e(a) || zone.as_deref().is_some_and(e),
        Expr::GenId(_, step) => step.as_deref().is_some_and(e),
        Expr::SysFn(_, v) => v.iter().any(e),
        Expr::BoolAsValue(b) => ignores_nulls(b, streams),
        _ => false,
    }
}

/// The first walk: each stream that is a view becomes the view's rse.
struct Streams<'e, 'a> {
    ex: &'e mut Expander<'a>,
    placed: HashMap<u8, Placed>,
    next: u16,
    failed: Option<String>,
}

impl Streams<'_, '_> {
    /// AN OUTER JOIN UNDER A WHERE THAT DROPS ITS EMPTY SIDE is a plain join
    /// (`RseNode::pass1Source`). For a table that changes no row; a view's
    /// column can have a value on the empty side (`COALESCE(K, 9)`), and
    /// `WHERE V.K = 9` finds none of those rows. `above`: the conditions of the
    /// record selections the join stands in.
    fn plain_joins(&mut self, s: &mut Stream, above: &mut Vec<Bool>) {
        let Stream::Join { streams, kind, .. } = s else {
            if let Stream::Derived(r) = s {
                let own = r.boolean.clone();
                let n = above.len();
                above.extend(own);
                self.plain_joins(&mut r.stream, above);
                above.truncate(n);
            }
            return;
        };
        if *kind != JoinKind::Inner && streams.len() == 2 && streams.iter().any(|s| self.has_view(s)) {
            let drops = |side: &JoinSource| {
                let mut of = Vec::new();
                match side {
                    JoinSource::Rel(r) => of.push(r.context),
                    JoinSource::Nested(n) => row_streams(n, &mut of),
                }
                above.iter().any(|b| ignores_nulls(b, &of))
            };
            *kind = match (*kind, drops(&streams[0]), drops(&streams[1])) {
                (JoinKind::Left, _, true) | (JoinKind::Right, true, _) | (JoinKind::Full, true, true) => JoinKind::Inner,
                (JoinKind::Full, true, false) => JoinKind::Left,
                (JoinKind::Full, false, true) => JoinKind::Right,
                (same, ..) => same,
            };
        }
        for side in streams {
            if let JoinSource::Nested(n) = side {
                self.plain_joins(n, above);
            }
        }
    }

    fn has_view(&mut self, side: &JoinSource) -> bool {
        match side {
            JoinSource::Rel(r) => matches!(self.ex.defined(&r.name), Ok(Some(_))),
            JoinSource::Nested(n) => match &**n {
                Stream::Relation { name, .. } => matches!(self.ex.defined(name), Ok(Some(_))),
                Stream::Join { streams, .. } => streams.iter().any(|s| self.has_view(s)),
                Stream::Derived(_) => true,
                _ => false,
            },
        }
    }

    fn place(&mut self, name: &str, context: u8) -> Option<Rse> {
        if self.failed.is_some() {
            return None;
        }
        let def = match self.ex.defined(name) {
            Ok(d) => d?,
            Err(e) => {
                self.failed = Some(e);
                return None;
            }
        };
        let mut seen = Contexts::default();
        let mut body = def.rse.clone();
        rse(&mut seen, &mut body);
        let mut cols = def.cols.clone();
        cols.values_mut().for_each(|e| expr(&mut seen, e));
        let mut map = HashMap::new();
        for c in seen.0 {
            if self.next > u8::MAX as u16 {
                self.failed = Some("a view's contexts past 255".into());
                return None;
            }
            map.insert(c, self.next as u8);
            self.next += 1;
        }
        let mut renumber = Renumber(map);
        rse(&mut renumber, &mut body);
        cols.values_mut().for_each(|e| expr(&mut renumber, e));
        let mut streams = Vec::new();
        row_streams(&body.stream, &mut streams);
        if self.placed.insert(context, Placed { cols, streams }).is_some() {
            self.failed = Some("a context bound twice beside a view".into());
        }
        Some(body)
    }
}

impl Walk for Streams<'_, '_> {
    fn rse(&mut self, r: &mut Rse) {
        if self.failed.is_none() {
            let mut above: Vec<Bool> = r.boolean.iter().cloned().collect();
            self.plain_joins(&mut r.stream, &mut above);
        }
    }
    fn stream(&mut self, s: &mut Stream) {
        if let Stream::Relation { name, context } = s {
            if let Some(body) = self.place(name, *context) {
                *s = Stream::Derived(Box::new(body));
            }
        }
    }
    fn side(&mut self, s: &mut JoinSource) {
        if let JoinSource::Rel(r) = s {
            if let Some(body) = self.place(&r.name, r.context) {
                *s = JoinSource::Nested(Box::new(Stream::Derived(Box::new(body))));
            }
        }
    }
    fn target(&mut self, relation: &str) {
        match self.ex.defined(relation) {
            Ok(None) => {}
            Ok(Some(_)) => self.failed = Some("a write into a view unconverted".into()),
            Err(e) => self.failed = Some(e),
        }
    }
}

/// The second: each column of one, its definition there.
struct Columns {
    placed: HashMap<u8, Placed>,
    failed: Option<String>,
}

impl Walk for Columns {
    fn expr(&mut self, e: &mut Expr) -> bool {
        match e {
            Expr::Field(c, name) => {
                let Some(view) = self.placed.get(c) else { return false };
                match view.cols.get(name.as_str()) {
                    Some(col) => *e = col.clone(),
                    None => self.failed = Some(format!("{} of a view unconverted", name)),
                }
                true
            }
            Expr::Derived(streams, a) => {
                *streams = streams
                    .iter()
                    .flat_map(|c| self.placed.get(c).map_or(vec![*c], |v| v.streams.clone()))
                    .collect();
                expr(self, a);
                true
            }
            _ => false,
        }
    }
    fn ctx(&mut self, c: &mut u8) {
        if self.placed.contains_key(c) {
            self.failed = Some("a view's stream named as a record unconverted".into());
        }
    }
}

pub(crate) fn reader(b: &[u8]) -> P<'_> {
    P { cursors: Vec::new(), calls: Vec::new(), b, i: 0, long_literals: 0, uses_generators: false, allow_writes: false, writes: false, rses: 0, recursing: false, field_target: None, trigger: false, order: Vec::new(), open: Vec::new(), loops: Vec::new(), series: Vec::new(), streamed: false, ahead: false, upsert: false, merging: false, names: None, rule: None, wide: false, foreign: false, tells: false, param_rules: Vec::new(), var_rules: Vec::new(), of: Body::Unnamed, locals: crate::local::Locals::new() }
}

impl<'a> Expander<'a> {
    fn blob(&self, v: &Value) -> Option<Vec<u8>> {
        match v {
            Value::Blob(rel, rec) => read_blob_content(self.file, self.page_size, *rel, *rec),
            _ => None,
        }
    }

    /// The definition of `name`, or `None` for what is no view.
    fn defined(&mut self, name: &str) -> Result<Option<std::rc::Rc<Defined>>, String> {
        if let Some(d) = self.known.get(name) {
            return Ok(d.clone());
        }
        // (a recursion's name is no relation's)
        // (how many relations are so named, and the first definition: held,
        // since every statement asks it of every relation it reads)
        let (named, blr) = fire_crab_ods::memo::memo(self.file, "exe::view_blr", name, || {
            let rows = catalog_rows(self.file, self.page_size, "RDB$RELATIONS", &[("RDB$RELATION_NAME", name)], &["RDB$VIEW_BLR"]);
            let blr = rows.iter().find_map(|r| self.blob(&r[0]));
            (rows.len(), blr)
        });
        let d = match blr {
            None => {
                if !self.open.is_empty() {
                    self.read.tables.push(name.to_string());
                }
                None
            }
            // one name in two schemas: which of them is meant is not in reach
            Some(_) if named > 1 => return Err(format!("{} in more than one schema unconverted", name)),
            Some(_) if self.open.iter().any(|v| v == name) || self.open.len() > 32 => {
                return Err(format!("the view {} over itself", name));
            }
            Some(blr) => {
                self.open.push(name.to_string());
                let d = self.define(name, &blr);
                self.open.pop();
                Some(std::rc::Rc::new(d?))
            }
        };
        self.known.insert(name.to_string(), d.clone());
        Ok(d)
    }

    fn define(&mut self, name: &str, view_blr: &[u8]) -> Result<Defined, String> {
        let mut p = reader(view_blr);
        if !p.version5()? || p.u8()? != blr::RSE {
            return Err(format!("the view {}: not an rse of blr_version5", name));
        }
        let mut body = p.rse_body()?;
        if p.u8()? != blr::EOC || p.uses_generators {
            return Err(format!("the view {} unconverted", name));
        }
        let mut own = Contexts::default();
        rse(&mut own, &mut body);
        let mut streams = Vec::new();
        row_streams(&body.stream, &mut streams);
        let mut cols = HashMap::new();
        let fields = fire_crab_ods::memo::memo(self.file, "exe::view_fields", name, || {
            catalog_rows(
                self.file,
                self.page_size,
                "RDB$RELATION_FIELDS",
                &[("RDB$RELATION_NAME", name)],
                &["RDB$FIELD_NAME", "RDB$BASE_FIELD", "RDB$VIEW_CONTEXT", "RDB$FIELD_SOURCE"],
            )
        });
        for f in fields {
            let text = |v: &Value| match v {
                Value::Text(t) => Some(t.trim_end().to_string()),
                _ => None,
            };
            let Some(col) = text(&f[0]) else { continue };
            let value = match (text(&f[1]), &f[2], text(&f[3])) {
                (Some(base), Value::Int(c), _) => u8::try_from(*c).ok().map(|c| Expr::Field(c, base)),
                (_, _, Some(source)) => {
                    let computed = fire_crab_ods::memo::memo(self.file, "exe::field_blr", &source, || {
                        let stored = catalog_rows(self.file, self.page_size, "RDB$FIELDS", &[("RDB$FIELD_NAME", &source)], &["RDB$COMPUTED_BLR"]);
                        stored.first().and_then(|r| self.blob(&r[0]))
                    });
                    match computed {
                        Some(b) => {
                            let mut p = reader(&b);
                            let e = if p.version5()? { p.expr() } else { Err("not blr_version5".into()) };
                            // (one this does not read refuses where it is named)
                            e.ok().filter(|_| !p.uses_generators).map(|mut e| {
                                // A VALUE OF NONE OF THE VIEW'S STREAMS is NULL
                                // where an outer join found the view no row; one
                                // that reads them is what it comes to over their
                                // NULLs (CORE-1245)
                                let mut read = Contexts::default();
                                expr(&mut read, &mut e);
                                if read.0.is_disjoint(&own.0) {
                                    e = Expr::Derived(streams.clone(), Box::new(e));
                                }
                                e
                            })
                        }
                        None => None,
                    }
                }
                _ => None,
            };
            if let Some(e) = value {
                cols.insert(col, e);
            }
        }
        // the views it reads, in the rse and in the columns alike
        let mut seen = own;
        cols.values_mut().for_each(|e| expr(&mut seen, e));
        let next = seen.0.last().map_or(0, |c| *c as u16) + 1;
        let mut first = Streams { ex: self, placed: HashMap::new(), next, failed: None };
        rse(&mut first, &mut body);
        cols.values_mut().for_each(|e| expr(&mut first, e));
        let Streams { placed, failed, .. } = first;
        if let Some(e) = failed {
            return Err(e);
        }
        if !placed.is_empty() {
            let mut second = Columns { placed, failed: None };
            rse(&mut second, &mut body);
            if let Some(e) = second.failed {
                return Err(e);
            }
            cols.retain(|_, e| {
                second.failed = None;
                expr(&mut second, e);
                second.failed.is_none()
            });
        }
        let mut foreign = ForeignText(false);
        rse(&mut foreign, &mut body);
        cols.values_mut().for_each(|e| expr(&mut foreign, e));
        self.read.foreign_text |= foreign.0;
        self.read.views += 1;
        Ok(Defined { rse: body, cols })
    }
}

/// The views of a database, by name.
pub fn view_names(file: &fire_crab_ods::Image, page_size: usize) -> std::collections::HashSet<String> {
    catalog_rows(file, page_size, "RDB$RELATIONS", &[], &["RDB$RELATION_NAME", "RDB$VIEW_BLR"])
        .into_iter()
        .filter_map(|r| match (&r[0], &r[1]) {
            (Value::Text(n), Value::Blob(..)) => Some(n.trim_end().to_string()),
            _ => None,
        })
        .collect()
}

struct Named<'a>(&'a std::collections::HashSet<String>, bool);

impl Walk for Named<'_> {
    fn stream(&mut self, s: &mut Stream) {
        if let Stream::Relation { name, .. } = s {
            self.1 |= self.0.contains(name.trim_end());
        }
    }
    fn side(&mut self, s: &mut JoinSource) {
        if let JoinSource::Rel(r) = s {
            self.1 |= self.0.contains(r.name.trim_end());
        }
    }
}

struct Read(Vec<String>);

impl Walk for Read {
    fn stream(&mut self, s: &mut Stream) {
        if let Stream::Relation { name, .. } = s {
            self.0.push(name.trim_end().to_string());
        }
    }
    fn side(&mut self, s: &mut JoinSource) {
        if let JoinSource::Rel(r) = s {
            self.0.push(r.name.trim_end().to_string());
        }
    }
}

/// The relations `body` reads, anywhere in it.
pub(crate) fn relations_read(body: &Stmt) -> Vec<String> {
    let mut w = Read(Vec::new());
    stmt(&mut w, &mut body.clone());
    w.0.sort();
    w.0.dedup();
    w.0
}

/// ...and those it writes.
pub(crate) fn relations_named(body: &Stmt) -> Vec<String> {
    struct Named(Read);
    impl Walk for Named {
        fn stream(&mut self, s: &mut Stream) {
            self.0.stream(s);
        }
        fn side(&mut self, s: &mut JoinSource) {
            self.0.side(s);
        }
        fn target(&mut self, relation: &str) {
            self.0 .0.push(relation.trim_end().to_string());
        }
    }
    let mut w = Named(Read(Vec::new()));
    stmt(&mut w, &mut body.clone());
    w.0 .0.sort();
    w.0 .0.dedup();
    w.0 .0
}

/// ...and those of one query.
pub(crate) fn relations_of_query(rse: &Rse) -> Vec<String> {
    relations_read(&Stmt::For(None, rse.clone(), Box::new(Stmt::Begin(Vec::new()))))
}

/// The columns of the procedures `req` reads rows of, by their place among the
/// outputs. An error: a procedure, or a column, this executor does not know.
pub fn place_procedures(file: &fire_crab_ods::Image, page_size: usize, req: &mut Request) -> Result<(), String> {
    if !req.streamed {
        return Ok(());
    }
    // (those the body declares, which each of them reads too)
    let nested: Vec<(String, Vec<String>)> =
        req.subs.iter().filter(|s| !s.function).map(|s| (format!(".{}", s.name), s.columns.clone())).collect();
    for sub in &mut req.subs {
        if sub.request.streamed && !sub.name.starts_with(crate::IN_STORED) {
            let sub = std::sync::Arc::get_mut(sub).ok_or("a nested routine in use - unconverted")?;
            place_in(file, page_size, &mut sub.request, &nested)?;
        }
    }
    place_in(file, page_size, req, &nested)
}

fn place_in(file: &fire_crab_ods::Image, page_size: usize, req: &mut Request, nested: &[(String, Vec<String>)]) -> Result<(), String> {
    #[derive(Default)]
    struct Found(Vec<(u8, String)>);
    impl Walk for Found {
        fn stream(&mut self, s: &mut Stream) {
            if let Stream::Procedure { name, context, .. } = s {
                self.0.push((*context, name.clone()));
            }
        }
    }
    struct Placed(HashMap<u8, Vec<String>>, Option<String>);
    impl Walk for Placed {
        fn expr(&mut self, e: &mut Expr) -> bool {
            if let Expr::Field(c, name) = e {
                if let Some(called) = self.0.get(c) {
                    match called.iter().position(|n| n == name.trim_end()) {
                        Some(i) => *e = Expr::Fid(*c, i as u16),
                        None => self.1 = Some(format!("column {} of a procedure - unconverted", name.trim_end())),
                    }
                }
            }
            false
        }
    }
    if !req.streamed {
        return Ok(());
    }
    let mut found = Found::default();
    stmt(&mut found, &mut req.body);
    let mut placed = Placed(HashMap::new(), None);
    for (context, name) in found.0 {
        let called = match nested.iter().find(|n| n.0 == name) {
            Some((_, columns)) => columns.clone(),
            None => procedure_outputs(file, page_size, &name)?,
        };
        if placed.0.insert(context, called.clone()).is_some_and(|was| was != called) {
            return Err("a context of two procedures - unconverted".into());
        }
    }
    stmt(&mut placed, &mut req.body);
    placed.1.map_or(Ok(()), Err)
}

/// Does `req` read one of the relations `names`?
pub fn reads_one_of(req: &mut Request, names: &std::collections::HashSet<String>) -> bool {
    let mut w = Named(names, false);
    stmt(&mut w, &mut req.body);
    w.1
}

/// Every view `req` reads, replaced by its definition. An error: a view this
/// does not expand, or one that is written.
pub fn expand_views(file: &fire_crab_ods::Image, page_size: usize, req: &mut Request) -> Result<ViewsRead, String> {
    let mut seen = Contexts::default();
    stmt(&mut seen, &mut req.body);
    let next = seen.0.last().map_or(0, |c| *c as u16) + 1;
    let mut ex = Expander { file, page_size, known: HashMap::new(), open: Vec::new(), read: ViewsRead::default() };
    let mut first = Streams { ex: &mut ex, placed: HashMap::new(), next, failed: None };
    stmt(&mut first, &mut req.body);
    let Streams { placed, failed, .. } = first;
    if let Some(e) = failed {
        return Err(e);
    }
    if !placed.is_empty() {
        let mut second = Columns { placed, failed: None };
        stmt(&mut second, &mut req.body);
        if let Some(e) = second.failed {
            return Err(e);
        }
    }
    let mut read = ex.read;
    read.tables.sort();
    read.tables.dedup();
    req.streamed |= read.views > 0;
    Ok(read)
}

/// A whole number written as text and compared with a NUMERIC column - `ID =
/// '7'` - is that number: the engine converts it once, when it compiles the
/// request. `numeric` says of a relation's field whether it is one.
pub fn number_texts(req: &mut Request, numeric: impl Fn(&str, &str) -> bool) {
    #[derive(Default)]
    struct Names(HashMap<u8, String>);
    impl Walk for Names {
        fn stream(&mut self, s: &mut Stream) {
            if let Stream::Relation { name, context } = s {
                self.0.insert(*context, name.clone());
            }
        }
        fn side(&mut self, s: &mut JoinSource) {
            if let JoinSource::Rel(r) = s {
                self.0.insert(r.context, r.name.clone());
            }
        }
    }
    struct Numbers<F> {
        names: HashMap<u8, String>,
        numeric: F,
    }
    impl<F: Fn(&str, &str) -> bool> Numbers<F> {
        fn pair(&self, field: &Expr, text: &mut Expr) {
            let Expr::Field(c, name) = field else { return };
            let Expr::Literal(Value::Text(t)) = text else { return };
            let whole = t.trim_matches(' ');
            let digits = whole.trim_start_matches(['+', '-']);
            if digits.is_empty() || digits.len() > 18 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return;
            }
            let Ok(n) = whole.parse::<i64>() else { return };
            if self.names.get(c).is_some_and(|r| (self.numeric)(r, name)) {
                *text = Expr::Literal(Value::Int(n));
            }
        }
    }
    impl<F: Fn(&str, &str) -> bool> Walk for Numbers<F> {
        fn boolean(&mut self, b: &mut Bool) {
            match b {
                Bool::Cmp(_, x, y) => {
                    self.pair(x, y);
                    self.pair(y, x);
                }
                Bool::InList(x, v) => v.iter_mut().for_each(|y| self.pair(x, y)),
                Bool::Between(x, lo, hi) => {
                    self.pair(x, lo);
                    self.pair(x, hi);
                }
                _ => {}
            }
        }
    }
    let mut names = Names::default();
    stmt(&mut names, &mut req.body);
    stmt(&mut Numbers { names: names.0, numeric }, &mut req.body);
}
