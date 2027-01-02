//! The join planner: Optimizer::compile with InnerJoin and OuterJoin
//! (jrd/optimizer/{Optimizer,InnerJoin,OuterJoin}.cpp), over the FROM of a
//! query as RseNode::pass1 leaves it. The steps and their names are the
//! engine's, so that what one says of a query can be followed in the other.

use crate::retrieval::{decompose, distribute, ignores_nulls, possibly_unknown, selectivity, streams, Bool, Found, From, Index, JoinKind, Names, Op, Read, Retrieval, Val};
use fire_crab_ods::Image;

const MINIMUM_CARDINALITY: f64 = 1.0;
const EQUALITY: f64 = 0.001;
const MEMCOPY: f64 = 0.5;
const HASHING: f64 = 0.5;
/// HashJoin::maxCapacity
const HASH_CAPACITY: f64 = 1009.0 * 1000.0;
const MAX_EQUI_MATCHES: usize = 8;
const MAX_DEP_STREAMS: usize = 8;

type Key = (Val, bool, Option<bool>);

/// What the plan says of a record source.
#[derive(Clone, Debug, PartialEq)]
pub enum Plan {
    Stream(usize, Read),
    Join(Vec<Plan>),
    Hash(Vec<Plan>),
    /// each of its members sorted by the keys
    Merge(Vec<Plan>),
    Sort(Box<Plan>),
}

/// A record source: its plan, how many rows, which streams it has, and which
/// other ones its parts ask for.
#[derive(Clone, Debug)]
struct Source {
    plan: Plan,
    cardinality: f64,
    streams: u32,
    asks: u32,
}

/// An RseNode: inner, left or full; a left one has its outer side first.
#[derive(Clone, Debug)]
struct Rse {
    relations: Vec<Node>,
    kind: JoinKind,
    boolean: Option<Bool>,
    sort: Option<Sort>,
}

/// An ORDER BY, a GROUP BY, or what an index may deliver for a MIN or MAX.
#[derive(Clone, Debug)]
struct Sort {
    keys: Vec<Key>,
    grouped: bool,
    /// it is only had by an index, or not at all
    wished: bool,
}

#[derive(Clone, Debug)]
enum Node {
    Stream(usize),
    Rse(Rse),
}

impl Node {
    fn streams(&self) -> u32 {
        match self {
            Node::Stream(n) => 1 << n,
            Node::Rse(r) => r.streams(),
        }
    }
}

impl Rse {
    fn streams(&self) -> u32 {
        self.relations.iter().fold(0, |m, n| m | n.streams())
    }

    /// The tree of a FROM as DSQL hands it over.
    fn of(from: From) -> Node {
        match from {
            From::Table(n) => Node::Stream(n),
            From::Join(l, kind, r, on) => {
                let (l, r) = (Rse::of(*l), Rse::of(*r));
                let (kind, relations) = match kind {
                    JoinKind::Right => (JoinKind::Left, vec![r, l]),
                    k => (k, vec![l, r]),
                };
                Node::Rse(Rse { relations, kind, boolean: on, sort: None })
            }
        }
    }

    /// RseNode::pass1: inner joins in an inner one are one.
    fn pass1(&mut self, above: &mut Vec<Bool>) {
        let inner = self.kind == JoinKind::Inner;
        let pushed = inner && self.boolean.is_some();
        if pushed {
            above.extend(self.boolean.clone());
        }
        let (mut boolean, mut out) = (None, Vec::new());
        for n in std::mem::take(&mut self.relations) {
            n.pass1_source(inner, above, &mut boolean, &mut out);
        }
        if pushed {
            above.pop();
        }
        self.relations = out;
        self.boolean = both(boolean, self.boolean.take());
    }
}

impl Rse {
    /// checkSorts: an order by one stream's columns is that of the joins it is
    /// the outermost stream of.
    fn move_sort(&mut self) {
        let Some(s) = self.sort.as_ref().filter(|s| !s.wished) else { return };
        let of = s.keys.iter().fold(0, |m, k| m | k.0.streams);
        if of.count_ones() != 1 || s.keys.len() > 1 && s.keys.iter().any(|k| !k.0.field) {
            return;
        }
        let stream = of.trailing_zeros() as usize;
        let sort = self.sort.take();
        if !self.take_sort(stream, &sort, true) {
            self.sort = sort;
        }
    }

    fn take_sort(&mut self, stream: usize, sort: &Option<Sort>, top: bool) -> bool {
        if !top && self.sort.is_some() {
            return false;
        }
        let single = self.relations.len() == 1;
        let here = match self.kind {
            JoinKind::Inner if !single => !top && self.relations.iter().any(|n| matches!(n, Node::Stream(s) if *s == stream)),
            JoinKind::Inner | JoinKind::Left => match &mut self.relations[0] {
                Node::Rse(r) => return r.take_sort(stream, sort, false),
                Node::Stream(s) => !top && *s == stream,
            },
            _ => false,
        };
        if here {
            self.sort = sort.clone();
        }
        here
    }
}

fn both(l: Option<Bool>, r: Option<Bool>) -> Option<Bool> {
    match (l, r) {
        (Some(l), Some(r)) => Some(Bool::And(Box::new(l), Box::new(r))),
        (l, r) => l.or(r),
    }
}

impl Node {
    /// RseNode::pass1Source.
    fn pass1_source(self, in_inner: bool, above: &mut Vec<Bool>, boolean: &mut Option<Bool>, out: &mut Vec<Node>) {
        let mut r = match self {
            Node::Stream(_) => return out.push(self),
            Node::Rse(r) => r,
        };
        if r.kind != JoinKind::Inner {
            let rejects = |streams: u32| above.iter().any(|b| ignores_nulls(b) & streams != 0);
            let (one, two) = (r.relations[0].streams(), r.relations[1].streams());
            if r.kind == JoinKind::Full && rejects(one) {
                r.kind = JoinKind::Left;
            }
            if rejects(two) {
                if r.kind == JoinKind::Full {
                    r.relations.swap(0, 1);
                    r.kind = JoinKind::Left;
                } else {
                    r.kind = JoinKind::Inner;
                }
            }
        }
        if in_inner && r.kind == JoinKind::Inner {
            for n in r.relations {
                n.pass1_source(true, above, boolean, out);
            }
            *boolean = both(r.boolean, boolean.take());
            return;
        }
        r.pass1(above);
        out.push(Node::Rse(r));
    }
}

/// The streams of a statement, with what is known of their tables.
pub struct Tables {
    pub names: Names,
    indexes: Vec<Vec<Index>>,
    cardinality: Vec<f64>,
    page_size: usize,
}

struct Planner<'a> {
    tables: &'a Tables,
    /// the streams whose records are there (csb_active)
    active: u32,
}

#[derive(Clone)]
struct Conjunct {
    node: Bool,
    used: bool,
    matched: bool,
    joined: bool,
    /// which of the parent's it is
    of: Option<usize>,
}

/// A river: streams joined together.
struct River {
    source: Source,
    streams: u32,
}

/// The state of one Optimizer.
struct Optimizer {
    kind: JoinKind,
    conjuncts: Vec<Conjunct>,
    base: usize,
    base_parent: usize,
    base_missing: usize,
    compile_streams: Vec<usize>,
    outer_streams: u32,
    sort: Vec<Key>,
    grouped: bool,
    first_rows: bool,
    /// it has an order of its own
    sorted: bool,
}

impl Optimizer {
    fn range(&self, outer: bool, inner: bool) -> std::ops::Range<usize> {
        (if outer { self.base_parent } else { 0 })..if inner { self.base_missing } else { self.conjuncts.len() }
    }

    /// The parent's that were asked here.
    fn used(&self) -> Vec<(usize, Conjunct)> {
        self.conjuncts.iter().filter(|c| c.used).filter_map(|c| Some((c.of?, c.clone()))).collect()
    }

    fn estimate(filters: &[f64], cardinality: f64) -> f64 {
        crate::estimate_selectivity_raw(filters, cardinality, 0)
    }

    /// composeBoolean: the booleans that can be asked now, and what they are
    /// expected to let through.
    fn compose(&mut self, range: std::ops::Range<usize>, active: Option<u32>) -> Option<(u32, Vec<f64>)> {
        let (mut asks, mut filters, mut any) = (0, Vec::new(), false);
        for c in &mut self.conjuncts[range] {
            let of = streams(&c.node);
            if c.used || active.is_some_and(|a| of & !a != 0) {
                continue;
            }
            c.used = true;
            any = true;
            asks |= of;
            if !c.matched && !c.joined {
                filters.push(selectivity(&c.node));
            }
        }
        any.then_some((asks, filters))
    }

    fn apply(&mut self, mut source: Source, range: std::ops::Range<usize>, active: Option<u32>) -> Source {
        if let Some((asks, filters)) = self.compose(range, active) {
            source.cardinality *= Self::estimate(&filters, source.cardinality);
            source.asks |= asks;
        }
        source
    }
}

/// A join of record sources (NestedLoopJoin, HashJoin).
fn joined(parts: Vec<Source>, plan: fn(Vec<Plan>) -> Plan, selectivity: f64) -> Source {
    Source {
        cardinality: parts.iter().map(|p| p.cardinality).product::<f64>() * selectivity,
        streams: parts.iter().fold(0, |m, p| m | p.streams),
        asks: parts.iter().fold(0, |m, p| m | p.asks),
        plan: plan(parts.into_iter().map(|p| p.plan).collect()),
    }
}

fn nested(mut parts: Vec<Source>) -> Source {
    if parts.len() == 1 {
        return parts.remove(0);
    }
    joined(parts, Plan::Join, 1.0)
}

/// An index that a stream can be looked up by once others are read.
#[derive(Clone, Debug)]
struct Relationship {
    stream: usize,
    unique: bool,
    cost: f64,
    cardinality: f64,
    depends: u32,
}

impl Relationship {
    fn cheaper_than(&self, other: &Relationship) -> bool {
        if self.cost == 0.0 {
            return true;
        }
        if other.cost == 0.0 {
            return false;
        }
        let ratio = self.cost / other.cost;
        if (0.98..=1.02).contains(&ratio) {
            if self.unique == other.unique { self.cardinality < other.cardinality } else { self.unique }
        } else {
            self.cost < other.cost
        }
    }
}

/// Into a SortedArray: a binary search by `operator>`.
fn add_sorted(list: &mut Vec<Relationship>, r: Relationship) {
    let (mut low, mut high) = (0, list.len());
    while high > low {
        let mid = (low + high) / 2;
        if !r.cheaper_than(&list[mid]) {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    list.insert(low, r);
}

#[derive(Clone, Debug)]
struct StreamInfo {
    number: usize,
    cost: f64,
    selectivity: f64,
    indexes: usize,
    used: bool,
    expected: usize,
    relationships: Vec<Relationship>,
}

impl StreamInfo {
    fn independent(&self) -> bool {
        self.relationships.is_empty() && self.expected == 0
    }

    fn cheaper_than(&self, other: &StreamInfo) -> bool {
        self.independent() && !other.independent() || self.expected < other.expected || self.cost < other.cost
    }
}

#[derive(Clone, Debug)]
struct Joined {
    number: usize,
    selectivity: f64,
    equi: Vec<usize>,
}

struct InnerJoin {
    inner: Vec<StreamInfo>,
    joined: Vec<Joined>,
    best: Vec<Joined>,
    best_cost: f64,
    remaining: usize,
    /// the sort may be had by walking an index
    sort: bool,
}

impl InnerJoin {
    fn info(&self, stream: usize) -> usize {
        self.inner.iter().position(|s| s.number == stream).expect("one of its streams")
    }
}

impl Planner<'_> {
    fn bit(stream: usize) -> u32 {
        1 << stream
    }

    fn retrieval(&self, o: &Optimizer, stream: usize, outer: bool, inner: bool, sort: bool) -> Found {
        let (at, conjuncts): (Vec<usize>, Vec<Bool>) = o.range(outer, inner).filter(|n| !o.conjuncts[*n].used).map(|n| (n, o.conjuncts[n].node.clone())).unzip();
        let mut found = Retrieval {
            names: &self.tables.names,
            stream,
            active: self.active,
            indexes: &self.tables.indexes[stream],
            cardinality: self.tables.cardinality[stream],
            page_size: self.tables.page_size,
            conjuncts: &conjuncts,
            sort: if sort { &o.sort } else { &[] },
            sort_unique: o.grouped,
            first_rows: o.first_rows,
        }
        .find();
        for p in &mut found.places {
            *p = at[*p];
        }
        found
    }

    /// checkEquiJoin and getEquiJoinKeys.
    fn equi_keys<'b>(&self, b: &'b Bool) -> Option<(&'b Val, &'b Val)> {
        match b {
            Bool::Cmp(Op::Eq | Op::Equiv, l, r) if self.tables.names.comparable(l, r) => Some((l, r)),
            _ => None,
        }
    }

    /// generateRetrieval. `outer` is that of an outer join's outer side.
    fn generate(&mut self, o: &mut Optimizer, stream: usize, sort: bool, outer: bool, inner: bool) -> Source {
        let own = Self::bit(stream);
        self.active |= own;
        let found = self.retrieval(o, stream, outer, inner, sort);
        let range = o.range(outer, inner);
        for n in &found.places {
            o.conjuncts[*n].matched = true;
        }
        let navigated = found.read.navigation.is_some();
        if navigated {
            o.sort.clear();
        }
        let mut asks = found.depends;
        if outer {
            if let Some((a, _)) = o.compose(0..o.base, Some(self.active)) {
                asks |= a & !own;
            }
        }
        let inversion = !found.read.inversion.is_empty();
        let (mut filters, mut any) = (Vec::new(), false);
        for c in &mut o.conjuncts[range] {
            let of = streams(&c.node);
            if c.used || of & !self.active != 0 || if inversion { of & own == 0 } else { of & !own != 0 } {
                continue;
            }
            c.used = true;
            any = true;
            asks |= of;
            if !c.matched && !c.joined {
                filters.push(selectivity(&c.node));
            }
        }
        let rows = self.tables.cardinality[stream];
        let mut cardinality = rows;
        if navigated {
            cardinality *= found.navigation_selectivity;
            if any {
                cardinality *= Optimizer::estimate(&filters, cardinality);
            }
        } else {
            if inversion {
                cardinality *= found.match_selectivity;
                if found.condition {
                    cardinality = (rows + cardinality) / 2.0;
                }
            }
            if any {
                cardinality *= found.filter_selectivity;
            }
        }
        Source { plan: Plan::Stream(stream, found.read), cardinality, streams: own, asks: asks & !own }
    }

    /// InnerJoin's constructor: calculateStreamInfo.
    fn inner_join(&mut self, o: &Optimizer, list: &[usize], sort: bool) -> InnerJoin {
        let mut j = InnerJoin { inner: Vec::new(), joined: Vec::new(), best: Vec::new(), best_cost: 0.0, remaining: 0, sort };
        for &number in list {
            self.active |= Self::bit(number);
            let f = self.retrieval(o, number, false, false, sort);
            self.active &= !Self::bit(number);
            j.inner.push(StreamInfo { number, cost: f.cost, selectivity: f.selectivity, indexes: f.indexes, used: false, expected: 0, relationships: Vec::new() });
        }
        for &base in list {
            self.active |= Self::bit(base);
            for k in 0..list.len() {
                if list[k] != base {
                    self.active |= Self::bit(list[k]);
                    self.relationships(o, &mut j, k);
                    self.active &= !Self::bit(list[k]);
                }
            }
            self.active &= !Self::bit(base);
        }
        if list.len() > 2 {
            let before = self.active;
            self.active |= list.iter().fold(0, |m, s| m | Self::bit(*s));
            for k in 0..list.len() {
                self.relationships(o, &mut j, k);
            }
            self.active = before;
        }
        let mut sorted: Vec<StreamInfo> = Vec::new();
        for s in std::mem::take(&mut j.inner) {
            let at = sorted.iter().position(|t| s.cheaper_than(t)).unwrap_or(sorted.len());
            sorted.insert(at, s);
        }
        j.inner = sorted;
        j
    }

    /// getIndexedRelationships.
    fn relationships(&mut self, o: &Optimizer, j: &mut InnerJoin, test: usize) {
        let stream = j.inner[test].number;
        let f = self.retrieval(o, stream, false, false, false);
        if f.depends.count_ones() as usize > MAX_DEP_STREAMS {
            return;
        }
        for base in 0..j.inner.len() {
            let b = &mut j.inner[base];
            if b.number == stream || f.depends & Self::bit(b.number) == 0 || b.relationships.iter().any(|r| r.stream == stream) {
                continue;
            }
            let rows = self.tables.cardinality[stream];
            let cardinality = if f.unique { rows } else { rows * f.selectivity };
            add_sorted(&mut b.relationships, Relationship { stream, unique: f.unique, cost: f.cost, cardinality, depends: f.depends });
            j.inner[test].expected += 1;
        }
    }

    /// estimateCost: the cost, and the rows a row before it gives.
    fn estimate_cost(&mut self, o: &Optimizer, j: &mut InnerJoin, position: usize, info: usize, before: f64) -> (f64, f64) {
        let s = &j.inner[info];
        let sort = position == 0 && j.sort;
        let f = self.retrieval(o, s.number, false, false, sort);
        j.joined[position].selectivity = f.match_selectivity;
        let loops = f.cost * before;
        let mut cost = loops;
        let rows = self.tables.cardinality[s.number];
        let mut now = rows * f.selectivity;
        let first_rows = o.first_rows && (!j.sort || o.sort.is_empty() || f.read.navigation.is_some());
        if (f.unique || first_rows) && now > MINIMUM_CARDINALITY {
            now = MINIMUM_CARDINALITY;
        }
        let avoid = rows <= MINIMUM_CARDINALITY && s.indexes == 0;
        if position > 0 && !f.condition && !avoid {
            let hashed = s.selectivity * rows;
            let hash = s.cost + hashed * (MEMCOPY + HASHING) + before * (HASHING + now * MEMCOPY);
            if hash <= loops && hashed <= HASH_CAPACITY {
                let prior = j.joined[..position].iter().fold(0, |m, p| m | Self::bit(p.number));
                let equal = |n: &&usize| self.equi_keys(&o.conjuncts[**n].node).is_some() && streams(&o.conjuncts[**n].node) & prior != 0;
                let equi: Vec<usize> = f.places.iter().filter(equal).take(MAX_EQUI_MATCHES).copied().collect();
                if !equi.is_empty() {
                    cost = hash;
                }
                j.joined[position].equi = equi;
            }
        }
        (cost, now)
    }

    fn find_join_order(&mut self, o: &Optimizer, j: &mut InnerJoin) -> bool {
        j.best.clear();
        j.remaining = 0;
        for s in j.inner.iter().filter(|s| !s.used) {
            j.remaining += 1;
            if s.independent() && (j.best.is_empty() || s.cost < j.best_cost) {
                j.best = vec![Joined { number: s.number, selectivity: 0.0, equi: Vec::new() }];
                j.best_cost = s.cost;
            }
        }
        if j.best.is_empty() {
            for k in 0..j.inner.len() {
                if !j.inner[k].used {
                    self.find_best_order(o, j, 0, k, &mut Vec::new(), 0.0, 1.0);
                }
            }
        }
        for b in j.best.clone() {
            let k = j.info(b.number);
            j.inner[k].used = true;
        }
        !j.best.is_empty()
    }

    #[allow(clippy::too_many_arguments)]
    fn find_best_order(&mut self, o: &Optimizer, j: &mut InnerJoin, position: usize, info: usize, list: &mut Vec<Relationship>, cost: f64, cardinality: f64) {
        let number = j.inner[info].number;
        self.active |= Self::bit(number);
        j.joined.truncate(position);
        j.joined.push(Joined { number, selectivity: 0.0, equi: Vec::new() });
        let used: Vec<bool> = j.inner.iter().map(|s| s.used).collect();
        let (add, rows) = self.estimate_cost(o, j, position, info, cardinality);
        let (cost, cardinality) = (cost + add, cardinality * rows);
        let position = position + 1;
        if position > j.best.len() || position == j.best.len() && cost < j.best_cost {
            j.best = j.joined[..position].to_vec();
            j.best_cost = cost;
        }
        j.inner[info].used = true;
        let done = position == j.remaining || j.best.len() == j.remaining && j.best_cost < cost;
        if !done {
            for r in j.inner[info].relationships.clone() {
                if j.inner[j.info(r.stream)].used || r.depends & !self.active != 0 {
                    continue;
                }
                if let Some(k) = list.iter().position(|p| p.stream == r.stream) {
                    if !r.cheaper_than(&list[k]) {
                        continue;
                    }
                    list.remove(k);
                }
                add_sorted(list, r);
            }
            if let Some(next) = list.iter().map(|r| j.info(r.stream)).find(|k| !j.inner[*k].used) {
                self.find_best_order(o, j, position, next, list, cost, cardinality);
            }
        }
        self.active &= !Self::bit(number);
        for (s, u) in j.inner.iter_mut().zip(used) {
            s.used = u;
        }
    }

    fn form_river(&mut self, o: &mut Optimizer, j: &mut InnerJoin) -> River {
        let had = j.sort && !o.sort.is_empty();
        if j.best.len() != j.inner.len() {
            j.sort = false;
        }
        let (mut of, mut count) = (0u32, 0);
        let mut sources: Vec<Source> = Vec::new();
        let mut matches: Vec<usize> = Vec::new();
        for s in std::mem::take(&mut j.best) {
            let utilized = had && o.sort.is_empty();
            let source = if !sources.is_empty() && !s.equi.is_empty() && (!o.first_rows || !utilized) {
                let before = self.active;
                self.active &= !of;
                let one = self.generate(o, s.number, j.sort, false, false);
                self.active |= before & of;
                let prior = nested(std::mem::take(&mut sources));
                let keys = s.equi.len();
                matches.extend(s.equi);
                let parts = if one.cardinality > prior.cardinality && count == 1 && !utilized { vec![one, prior] } else { vec![prior, one] };
                let selectivity = if s.selectivity == 0.0 { EQUALITY.powi(keys as i32) } else { s.selectivity };
                joined(parts, Plan::Hash, selectivity)
            } else {
                self.generate(o, s.number, j.sort, false, false)
            };
            sources.push(source);
            of |= Self::bit(s.number);
            count += 1;
            j.sort = false;
        }
        let mut source = nested(sources);
        if !matches.is_empty() {
            for n in matches {
                o.conjuncts[n].joined = true;
            }
            source = o.apply(source, 0..o.conjuncts.len(), Some(of));
        }
        self.active &= !of;
        River { source, streams: of }
    }

    fn generate_inner_join(&mut self, o: &mut Optimizer, list: &[usize], rivers: &mut Vec<River>, sort: bool) {
        if list.is_empty() {
            return;
        }
        let mut j = self.inner_join(o, list, sort && !o.sort.is_empty());
        while self.find_join_order(o, &mut j) {
            rivers.push(self.form_river(o, &mut j));
        }
    }

    /// generateEquiJoin over the rivers: are two or more of them one now?
    fn generate_equi_join(&mut self, o: &mut Optimizer, rivers: &mut Vec<River>) -> bool {
        let count = rivers.len();
        if count < 2 {
            return false;
        }
        let mut classes: Vec<Vec<Option<Val>>> = Vec::new();
        for k in 0..o.base {
            let c = &o.conjuncts[k];
            if c.used || streams(&c.node) & !self.active != 0 {
                continue;
            }
            let Some((l, r)) = self.equi_keys(&c.node) else { continue };
            let (mut l, mut r) = (l.clone(), r.clone());
            let has = |river: &River, v: &Val| v.streams != 0 && v.streams & !river.streams == 0;
            let mut joined = false;
            for i in 0..count {
                if !has(&rivers[i], &l) {
                    if !has(&rivers[i], &r) {
                        continue;
                    }
                    std::mem::swap(&mut l, &mut r);
                }
                for n in i + 1..count {
                    if !has(&rivers[n], &r) {
                        continue;
                    }
                    // (it is the first class that is looked at, whichever
                    // class the search stands at)
                    let same = classes.first().is_some_and(|c| c[i].as_ref() == Some(&l) || c[n].as_ref() == Some(&r));
                    if !same {
                        classes.push(vec![None; count]);
                    }
                    let class = if same { &mut classes[0] } else { classes.last_mut().expect("just added") };
                    (class[i], class[n]) = (Some(l.clone()), Some(r.clone()));
                    joined = true;
                }
            }
            o.conjuncts[k].joined |= joined;
        }
        let mask = |c: &[Option<Val>]| c.iter().enumerate().fold(0u32, |m, (n, v)| m | (v.is_some() as u32) << n);
        let (mut most, mut chosen, mut keys) = (0, 0u32, 0);
        for c in &classes {
            let m = mask(c);
            if m.count_ones() > most {
                (most, chosen, keys) = (m.count_ones(), m, 1);
            } else if chosen & m == chosen {
                keys += 1;
            }
        }
        if most == 0 {
            return false;
        }
        let at = chosen.trailing_zeros() as usize;
        let (mut parts, mut rest) = (Vec::new(), Vec::new());
        for (n, r) in rivers.drain(..).enumerate() {
            if chosen & 1 << n != 0 { parts.push(r.source) } else { rest.push(r) }
        }
        *rivers = rest;
        let (mut first, mut second, mut largest) = (0.0, 0.0, 0);
        for (n, p) in parts.iter().enumerate() {
            if p.cardinality > first {
                (second, first, largest) = (first, p.cardinality, n);
            } else if p.cardinality > second {
                second = p.cardinality;
            }
        }
        // (HashJoin counts the keys of the hashed ones only)
        let selectivity = EQUALITY.powi((keys * (parts.len() - 1)) as i32);
        let source = if second > HASH_CAPACITY {
            let n = parts.len() as i32;
            joined(parts, Plan::Merge, EQUALITY.powi(keys as i32 * n))
        } else {
            parts.swap(0, largest);
            joined(parts, Plan::Hash, selectivity)
        };
        let of = source.streams;
        let source = o.apply(source, 0..o.base, Some(of));
        rivers.insert(at.min(rivers.len()), River { source, streams: of });
        true
    }

    /// CrossJoin.
    fn cross_join(&mut self, o: &mut Optimizer, rivers: &mut Vec<River>) -> River {
        let of = rivers.iter().fold(0, |m, r| m | r.streams);
        let before = self.active;
        self.active &= !of;
        let mut parts = Vec::new();
        for r in rivers.drain(..) {
            self.active |= r.streams;
            parts.push(o.apply(r.source, 0..o.base, Some(self.active)));
        }
        self.active = before;
        River { source: nested(parts), streams: of }
    }

    /// findDependentStreams: those an index of looks up by what is read, and
    /// the others.
    fn dependent_streams(&mut self, o: &Optimizer, rivers: &[River], list: &[usize]) -> (Vec<usize>, Vec<usize>) {
        list.iter().partition(|s| {
            let own = Self::bit(**s);
            self.active |= own;
            let depends = !o.conjuncts.is_empty() && self.retrieval(o, **s, false, false, false).depends != 0;
            self.active &= !own;
            depends && !rivers.iter().any(|r| r.source.asks & own != 0)
        })
    }

    fn join_dependent_streams(&mut self, o: &mut Optimizer, list: &mut Vec<usize>, rivers: &mut Vec<River>) -> bool {
        let (mut any, mut sort) = (false, true);
        loop {
            let (dependent, free) = self.dependent_streams(o, rivers, list);
            sort &= dependent.is_empty() || free.is_empty();
            if dependent.is_empty() {
                // (measured on 2182: those joined stay active where there are
                // dependent ones, so a free one's filter may name them)
                if !any && !free.is_empty() {
                    self.active &= !rivers.iter().fold(0, |m, r| m | r.streams);
                }
                return any;
            }
            any = true;
            *list = free;
            self.generate_inner_join(o, &dependent, rivers, sort);
            self.active |= dependent.iter().fold(0, |m, s| m | Self::bit(*s));
        }
    }

    /// RseNode::compile: one in another.
    fn compile_sub(&mut self, o: &mut Optimizer, rse: &Rse, inner_sub: bool) -> Source {
        let of = rse.streams();
        let (inner, kept) = (o.kind == JoinKind::Inner, self.active & o.outer_streams);
        let range = if inner || inner_sub { o.range(false, !inner) } else { o.range(true, false) };
        if !inner && inner_sub {
            self.active |= o.outer_streams;
        }
        let parents: Vec<(usize, Bool)> = range.filter(|n| streams(&o.conjuncts[*n].node) & of != 0).map(|n| (n, o.conjuncts[n].node.clone())).collect();
        // (the first rows are of no use where all are sorted after)
        let (source, used) = self.compile(rse, Some(parents), o.first_rows && !o.sorted);
        // what was asked there is not asked again, but of an outer join's
        // inner side
        let again = match rse.kind {
            JoinKind::Inner => 0,
            JoinKind::Left => rse.relations[1].streams(),
            _ => u32::MAX,
        };
        for (n, c) in used {
            let own = &mut o.conjuncts[n];
            if streams(&own.node) & again == 0 {
                (own.used, own.matched, own.joined) = (true, own.matched || c.matched, own.joined || c.joined);
            }
        }
        self.active = self.active & !o.outer_streams | kept;
        source
    }

    /// OuterJoin::process.
    fn process(&mut self, o: &mut Optimizer, nodes: [&Node; 2], sources: [Option<Source>; 2]) -> Source {
        let full = o.kind == JoinKind::Full;
        let [outer, inner] = sources;
        let outer = match (nodes[0], outer) {
            (Node::Stream(n), _) => self.generate(o, *n, !full, true, false),
            (Node::Rse(r), s) => {
                let s = s.unwrap_or_else(|| {
                    let s = self.compile_sub(o, r, false);
                    self.active |= s.streams;
                    s
                });
                o.compose(0..o.base, Some(self.active));
                s
            }
        };
        let inner = match (nodes[1], inner) {
            (Node::Stream(n), _) => self.generate(o, *n, false, false, true),
            (Node::Rse(r), s) => s.unwrap_or_else(|| {
                o.outer_streams = outer.streams;
                self.compile_sub(o, r, true)
            }),
        };
        let inner = o.apply(inner, 0..o.base, None);
        joined(vec![outer, inner], Plan::Join, 1.0)
    }

    /// Optimizer::compile.
    fn compile(&mut self, rse: &Rse, parents: Option<Vec<(usize, Bool)>>, first_rows: bool) -> (Source, Vec<(usize, Conjunct)>) {
        let mut rse = rse.clone();
        rse.move_sort();
        let (mut source, sorted, used) = self.compile_rows(&rse, parents, first_rows);
        if sorted && rse.sort.is_some_and(|s| !s.wished) {
            source.plan = Plan::Sort(Box::new(source.plan));
        }
        (source, used)
    }

    /// Its rows, and whether they must still be sorted.
    fn compile_rows(&mut self, rse: &Rse, parents: Option<Vec<(usize, Bool)>>, first_rows: bool) -> (Source, bool, Vec<(usize, Conjunct)>) {
        let (sort, grouped) = rse.sort.as_ref().map_or_else(Default::default, |s| (s.keys.clone(), s.grouped));
        let outer = rse.kind != JoinKind::Inner;
        let base = distribute(rse.boolean.clone().map(decompose).unwrap_or_default());
        let count = base.len();
        let (mut stack, mut missing, mut places) = (base, Vec::new(), Vec::new());
        let distributed = parents.is_some();
        for (n, p) in parents.into_iter().flatten().rev() {
            if outer && possibly_unknown(&p) {
                if rse.kind != JoinKind::Full {
                    missing.push((Some(n), p));
                }
            } else {
                stack.push(p);
                places.push(Some(n));
            }
        }
        let with_parents = stack.len();
        let stack = if distributed { distribute(stack) } else { stack };
        let plain = |b: &Bool| (None, b.clone());
        let parents = places.iter().copied().zip(stack[count..with_parents].iter().cloned());
        let order = stack[..count].iter().map(plain).chain(stack[with_parents..].iter().map(plain)).chain(parents).chain(missing.into_iter().rev());
        let mut o = Optimizer {
            kind: rse.kind,
            conjuncts: order.map(|(of, node)| Conjunct { used: !outer && streams(&node) == 0, node, matched: false, joined: false, of }).collect(),
            base: count,
            base_parent: count + stack.len() - with_parents,
            base_missing: stack.len(),
            compile_streams: Vec::new(),
            outer_streams: 0,
            sort,
            grouped,
            first_rows,
            sorted: rse.sort.is_some(),
        };
        self.active &= !rse.streams();
        let mut rivers: Vec<River> = Vec::new();
        let mut sources: Vec<Option<Source>> = Vec::new();
        for (n, node) in rse.relations.iter().enumerate() {
            let sub = match node {
                Node::Stream(s) => {
                    o.compile_streams.push(*s);
                    o.outer_streams |= Self::bit(*s);
                    sources.push(None);
                    continue;
                }
                Node::Rse(r) => r,
            };
            let mut source = self.compile_sub(&mut o, sub, n > 0);
            let of = source.streams;
            if !outer || n == 0 {
                source = o.apply(source, o.range(outer, false), Some(of));
                o.outer_streams |= of;
                // (active again once all are there)
                if outer {
                    sources.push(Some(source));
                } else {
                    rivers.push(River { source, streams: of });
                }
            } else {
                sources.push(Some(source));
            }
            self.active &= !of;
        }
        if outer {
            let nodes = [&rse.relations[0], &rse.relations[1]];
            if sources[0].is_some() {
                self.active |= nodes[0].streams();
            }
            let second = sources.pop().flatten();
            let first = sources.pop().flatten();
            let mut source = self.process(&mut o, nodes, [first, second]);
            if rse.kind == JoinKind::Full {
                self.active &= !rse.streams();
                for c in o.conjuncts.iter_mut().filter(|c| c.used) {
                    (c.used, c.matched, c.joined) = (false, false, false);
                }
                let other = self.process(&mut o, [nodes[1], nodes[0]], [None, None]);
                let rows = source.cardinality + other.cardinality;
                source = joined(vec![source, other], Plan::Join, 1.0);
                source.cardinality = rows;
            }
            let used = o.used();
            return (source, !o.sort.is_empty(), used);
        }
        self.active |= rivers.iter().fold(0, |m, r| m | r.streams);
        let wanted = !o.sort.is_empty();
        let mut lost = false;
        if !rivers.is_empty() {
            o.sort.clear();
            lost = true;
            while self.generate_equi_join(&mut o, &mut rivers) {}
        }
        if !o.compile_streams.is_empty() {
            let mut list = o.compile_streams.clone();
            if self.join_dependent_streams(&mut o, &mut list, &mut rivers) {
                if !list.is_empty() {
                    o.sort.clear();
                    lost = true;
                }
                let one = self.cross_join(&mut o, &mut rivers);
                rivers.push(one);
            }
            self.generate_inner_join(&mut o, &list, &mut rivers, true);
        }
        self.active |= rivers.iter().fold(0, |m, r| m | r.streams);
        while self.generate_equi_join(&mut o, &mut rivers) {}
        let last = self.cross_join(&mut o, &mut rivers);
        let source = o.apply(last.source, 0..o.base, None);
        let used = o.used();
        (source, wanted && lost || !o.sort.is_empty(), used)
    }
}

/// The plan of `FROM from WHERE wher` in the order of `order` ([tables_of]: its
/// tables). An order that is only `wished` for is not sorted after. What is
/// `aggregated` is one RseNode in another.
pub fn plan_of(tables: &Tables, from: &str, wher: Option<&str>, order: &[&str], grouped: bool, wished: bool, aggregated: bool, first_rows: bool) -> Result<Plan, String> {
    let list = tables.names.from_tree(from)?;
    let boolean = wher.map(|w| tables.names.boolean(w)).transpose()?;
    let keys = order.iter().map(|k| tables.names.key(k)).collect::<Result<Vec<_>, _>>()?;
    let sort = (!keys.is_empty()).then_some(Sort { keys, grouped, wished });
    let mut rse = Rse { relations: list.into_iter().map(Rse::of).collect(), kind: JoinKind::Inner, boolean, sort: None };
    rse.pass1(&mut Vec::new());
    rse.sort = sort;
    Ok(Planner { tables, active: 0 }.compile(&rse, aggregated.then(Vec::new), first_rows).0.plan)
}

/// The tables a FROM names, in the order of the text.
pub fn tables_of(file: &Image, page_size: usize, from: &str) -> Result<Tables, String> {
    let mut t = Tables { names: Names::none(), indexes: Vec::new(), cardinality: Vec::new(), page_size };
    for (table, alias) in Names::from_tables(from)? {
        t.names.add(file, page_size, &table, alias.as_deref())?;
        t.indexes.push(crate::retrieval::indexes(file, page_size, &table)?);
        t.cardinality.push(crate::cardinality(file, page_size, &table)?);
    }
    if t.cardinality.len() > 31 {
        return Err("more than 31 tables".into());
    }
    Ok(t)
}
