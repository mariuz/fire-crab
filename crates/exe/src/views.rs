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
        Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) => expr(w, a),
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
        Stream::Recurse { context, anchor, anchor_map, rec_boolean, rec_map, rec_first, rec_skip } => {
            w.ctx(context);
            rse(w, anchor);
            anchor_map.iter_mut().for_each(|(_, x)| expr(w, x));
            rec_boolean.iter_mut().for_each(|b| boolean(w, b));
            rec_map.iter_mut().for_each(|(_, x)| expr(w, x));
            rec_first.iter_mut().for_each(|x| expr(w, x));
            rec_skip.iter_mut().for_each(|x| expr(w, x));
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
        Stmt::CheckViolated | Stmt::InitVariable(_) | Stmt::Stall | Stmt::Leave(_) | Stmt::Continue(_) => {}
        Stmt::Begin(list) => list.iter_mut().for_each(|x| stmt(w, x)),
        Stmt::Label(_, x) | Stmt::Send(_, x) | Stmt::Loop(_, x) | Stmt::Savepoint(x) | Stmt::Merge(x) | Stmt::Positioned(x) => stmt(w, x),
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

/// The first walk: each stream that is a view becomes the view's rse.
struct Streams<'e, 'a> {
    ex: &'e mut Expander<'a>,
    placed: HashMap<u8, Placed>,
    next: u16,
    failed: Option<String>,
}

impl Streams<'_, '_> {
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

fn reader(b: &[u8]) -> P<'_> {
    P { b, i: 0, uses_generators: false, allow_writes: false, writes: false, rses: 0, field_target: None, trigger: false, order: Vec::new(), open: Vec::new(), loops: Vec::new(), series: Vec::new(), ahead: false, upsert: false, merging: false }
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
        let rows = catalog_rows(self.file, self.page_size, "RDB$RELATIONS", &[("RDB$RELATION_NAME", name)], &["RDB$VIEW_BLR"]);
        let blr = rows.iter().find_map(|r| self.blob(&r[0]));
        let d = match blr {
            None => {
                if !self.open.is_empty() {
                    self.read.tables.push(name.to_string());
                }
                None
            }
            // one name in two schemas: which of them is meant is not in reach
            Some(_) if rows.len() > 1 => return Err(format!("{} in more than one schema unconverted", name)),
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
        let fields = catalog_rows(
            self.file,
            self.page_size,
            "RDB$RELATION_FIELDS",
            &[("RDB$RELATION_NAME", name)],
            &["RDB$FIELD_NAME", "RDB$BASE_FIELD", "RDB$VIEW_CONTEXT", "RDB$FIELD_SOURCE"],
        );
        for f in fields {
            let text = |v: &Value| match v {
                Value::Text(t) => Some(t.trim_end().to_string()),
                _ => None,
            };
            let Some(col) = text(&f[0]) else { continue };
            let value = match (text(&f[1]), &f[2], text(&f[3])) {
                (Some(base), Value::Int(c), _) => u8::try_from(*c).ok().map(|c| Expr::Field(c, base)),
                (_, _, Some(source)) => {
                    let stored = catalog_rows(self.file, self.page_size, "RDB$FIELDS", &[("RDB$FIELD_NAME", &source)], &["RDB$COMPUTED_BLR"]);
                    match stored.first().and_then(|r| self.blob(&r[0])) {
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
