//! JOINS WALKED A ROW AT A TIME, as `NestedLoopJoin::internalGetRecord`
//! and `HashJoin` give theirs: each side is opened once, and the rows of the
//! join are then placed one after another on the evaluation stack, where the
//! consumer reads them. What the join holds is its sides, never its rows -
//! three times 298 rows of `RDB$TYPES` are 26 million rows of a join, which
//! no consumer that adds them up needs together. A side joined by LEFT or
//! RIGHT is asked its own ON, and where no row of it meets that one the row
//! of NULLs stands in, once; a FULL join is collected.
//!
//! The rows come in the order the materialising join ([Exec::open_stream])
//! gives them: by the first side's rows, then by the second's, and so on.

use super::*;

/// A side after the first, and where the walk stands in it.
struct Step<'r> {
    side: Vec<Vec<StreamFrame>>,
    /// the equality the side is hashed by: the value of the sides before it,
    /// and this side's rows by theirs
    probe: Option<Probe>,
    /// of a side whose lack does not lose the row before it
    outer: Option<Outer<'r>>,
    /// what stood on the stack before this side's row
    mark: usize,
    at: At,
}

struct Outer<'r> {
    on: Option<&'r Bool>,
    /// the ON is one equality, which the hash decides
    hashed: bool,
    /// the row of NULLs
    pad: Vec<StreamFrame>,
    /// the row before has had one of this side's, or the NULLs
    met: bool,
}

/// A side of a join as it is written.
struct Side<'r> {
    src: &'r JoinSource,
    on: Option<&'r Bool>,
    outer: bool,
}

struct Probe {
    key: Expr,
    rows: KeyRows,
    /// the one kind the keys have; None where they have several
    kind: Option<char>,
}

#[derive(Clone, Copy)]
enum At {
    /// the next row of this one's key ([KeyRows::END]: none)
    Chain(u32),
    /// the next row, of all of them
    All(usize),
}

/// A condition of the ONs and the filters: placed at the first side that has
/// all it reads.
struct Cond<'r> {
    test: &'r Bool,
    /// the hash decides it for every pair that it gives
    hashed: bool,
}

pub(crate) struct JoinWalk<'r> {
    /// what stood on the stack before the first side's row
    base: usize,
    first: std::vec::IntoIter<Vec<StreamFrame>>,
    steps: Vec<Step<'r>>,
    /// per side, the conditions asked there
    conds: Vec<Vec<Cond<'r>>>,
    /// all of them, in the order they are written
    whole: Vec<&'r Bool>,
    /// per side: a condition there did not evaluate - the whole decides, for
    /// the rows that get as far as the last side
    owed: Vec<bool>,
    started: bool,
    ticks: u32,
    /// one table instead of a first side ([Exec::table_walk])
    table: Option<Blocks>,
}

/// A table read a few pages at a time, each row put in the frame of the one
/// before it.
struct Blocks {
    name: String,
    context: u8,
    wanted: Option<std::rc::Rc<Vec<bool>>>,
    hits: std::vec::IntoIter<RowHit>,
    /// the pages to read next, while there are more
    pages: Option<std::ops::Range<usize>>,
    relation: std::sync::Arc<str>,
}

impl Blocks {
    /// Its next row at `base`, the top of the stack; false when there is none.
    fn place(&mut self, ex: &mut Exec, base: usize) -> Result<bool, String> {
        /// (some six thousand rows: more fill the memory near the processor)
        const MOST: usize = 64;
        let hit = loop {
            if let Some(hit) = self.hits.next() {
                break hit;
            }
            let Some(pages) = self.pages.take() else {
                ex.frames.truncate(base);
                return Ok(false);
            };
            let wanted = self.wanted.as_deref().map(|v| v.as_slice());
            let (rows, more) = ex.scan_relation_pages(&self.name, wanted, pages.clone(), None)?;
            self.hits = rows.into_iter();
            self.pages = more.then(|| pages.end..pages.end + (2 * pages.len()).min(MOST));
        };
        if ex.frames.len() == base {
            ex.frames.push(StreamFrame {
                context: self.context,
                relation: Some(self.relation.clone()),
                row: std::sync::Arc::new(hit.row),
                recno: Some(hit.recno),
                txn: Some(hit.txn),
                slot_descs: None,
            });
            return Ok(true);
        }
        ex.frames.truncate(base + 1);
        let frame = &mut ex.frames[base];
        match std::sync::Arc::get_mut(&mut frame.row) {
            Some(row) => *row = hit.row,
            None => frame.row = std::sync::Arc::new(hit.row),
        }
        (frame.recno, frame.txn) = (Some(hit.recno), Some(hit.txn));
        Ok(true)
    }
}

impl JoinWalk<'_> {
    /// Place the next row of the join; false when there is none, and the
    /// stack is then as it was.
    pub(crate) fn next(&mut self, ex: &mut Exec) -> Result<bool, String> {
        let last = self.steps.len();
        let found = self.advance(ex, last);
        if found.is_err() {
            ex.frames.truncate(self.base);
        }
        found
    }

    /// ...the next one of the first `last` + 1 sides.
    fn advance(&mut self, ex: &mut Exec, last: usize) -> Result<bool, String> {
        let mut level = if self.started { last } else { 0 };
        self.started = true;
        loop {
            if level == 0 {
                self.tick()?;
                if let Some(t) = &mut self.table {
                    if !t.place(ex, self.base)? {
                        return Ok(false);
                    }
                    if self.passes(ex, 0)? {
                        return Ok(true);
                    }
                    continue;
                }
                ex.frames.truncate(self.base);
                let Some(row) = self.first.next() else { return Ok(false) };
                ex.frames.extend(row);
            } else if !self.place(ex, level)? {
                level -= 1;
                continue;
            }
            if !self.passes(ex, level)? {
                continue;
            }
            if level == last {
                return Ok(true);
            }
            level += 1;
            self.enter(ex, level)?;
        }
    }

    fn tick(&mut self) -> Result<(), String> {
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 1024 == 0 && timed_out() {
            return Err(TIMED_OUT.into());
        }
        Ok(())
    }

    /// Place the next row of a side; false when there is none.
    fn place(&mut self, ex: &mut Exec, level: usize) -> Result<bool, String> {
        loop {
            self.tick()?;
            let step = &mut self.steps[level - 1];
            ex.frames.truncate(step.mark);
            let Some(i) = step.next() else {
                let Some(o) = step.outer.as_mut().filter(|o| !o.met) else { return Ok(false) };
                o.met = true;
                ex.frames.extend_from_slice(&o.pad);
                // (what stands beside the key raises there: [Exec::partnerless])
                if let Some(on @ Bool::And(..)) = o.on {
                    ex.bool_eval(on)?;
                }
                return Ok(true);
            };
            ex.frames.extend_from_slice(&step.side[i]);
            let by_key = matches!(step.at, At::Chain(_));
            let Some(o) = &mut step.outer else { return Ok(true) };
            let holds = match o.on {
                Some(on) if !(o.hashed && by_key) => ex.bool_eval(on)? == Some(true),
                _ => true,
            };
            if holds {
                o.met = true;
                return Ok(true);
            }
        }
    }

    /// Begin with a side anew, for the rows placed before it.
    fn enter(&mut self, ex: &mut Exec, level: usize) -> Result<(), String> {
        let step = &mut self.steps[level - 1];
        step.mark = ex.frames.len();
        step.at = At::All(0);
        if let Some(o) = &mut step.outer {
            o.met = false;
        }
        if let Some(p) = &step.probe {
            step.at = match probe_key(&ex.eval(&p.key)?) {
                // (NULL: never equal)
                Some(None) => At::Chain(KeyRows::END),
                Some(Some(k)) if p.kind == Some(k.kind()) => At::Chain(p.rows.first(&k)),
                // a key of another kind is no equality but a pair that may
                // not compare: each is asked
                _ => At::All(0),
            };
        }
        Ok(())
    }

    fn passes(&mut self, ex: &mut Exec, level: usize) -> Result<bool, String> {
        let last = level == self.steps.len();
        let by_key = level > 0 && matches!(self.steps[level - 1].at, At::Chain(_));
        let mut owed = false;
        for c in &self.conds[level] {
            if c.hashed && by_key {
                continue;
            }
            match ex.bool_eval(c.test) {
                Ok(Some(true)) => {}
                Ok(_) => return Ok(false),
                Err(e) if last => return Err(e),
                Err(_) => {
                    owed = true;
                    break;
                }
            }
        }
        self.owed[level] = owed;
        if last && self.owed.contains(&true) {
            for test in &self.whole {
                if ex.bool_eval(test)? != Some(true) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// How many rows the join has. Those of the last side are not placed
    /// where nothing is asked of them.
    pub(crate) fn count(&mut self, ex: &mut Exec) -> Result<i64, String> {
        let last = self.steps.len();
        let n = self.count_rows(ex, last);
        ex.frames.truncate(self.base);
        n
    }

    fn count_rows(&mut self, ex: &mut Exec, last: usize) -> Result<i64, String> {
        let mut n = 0i64;
        if last == 0 {
            while self.table.is_some() && self.advance(ex, 0)? {
                n += 1;
            }
            return Ok(n);
        }
        while self.advance(ex, last - 1)? {
            self.enter(ex, last)?;
            let by_key = matches!(self.steps[last - 1].at, At::Chain(_));
            let asked = self.conds[last].iter().any(|c| !(c.hashed && by_key)) || self.owed[..last].contains(&true);
            let step = &self.steps[last - 1];
            let own = step.outer.as_ref().is_some_and(|o| o.on.is_some() && !(o.hashed && by_key));
            if !asked && !own {
                n += step.left().max(step.outer.is_some() as usize) as i64;
                continue;
            }
            while self.place(ex, last)? {
                n += (!asked || self.passes(ex, last)?) as i64;
            }
        }
        Ok(n)
    }

    /// The row placed, as a binding of its own.
    pub(crate) fn placed(&self, ex: &Exec) -> Vec<StreamFrame> {
        ex.frames[self.base..].to_vec()
    }

    /// Take the row placed off the stack: the walk is over.
    pub(crate) fn leave(&self, ex: &mut Exec) {
        ex.frames.truncate(self.base);
    }
}

impl Step<'_> {
    fn next(&mut self) -> Option<usize> {
        match &mut self.at {
            At::Chain(KeyRows::END) => None,
            At::Chain(at) => {
                let i = *at as usize;
                *at = self.probe.as_ref()?.rows.next[i];
                Some(i)
            }
            At::All(i) => {
                *i += 1;
                (*i <= self.side.len()).then(|| *i - 1)
            }
        }
    }

    /// how many rows are to come
    fn left(&self) -> usize {
        match (self.at, &self.probe) {
            (At::Chain(at), Some(p)) => KeyRowsOf { next: &p.rows.next, at }.count(),
            (At::Chain(_), None) => 0,
            (At::All(i), _) => self.side.len() - i,
        }
    }
}

/// Nothing that reads other rows or runs a routine.
fn plain(e: &Expr) -> bool {
    match e {
        Expr::Field(..) | Expr::Fid(..) | Expr::Literal(_) | Expr::Null | Expr::Variable(_) | Expr::Parameter(..) => true,
        Expr::Arith(_, a, b) => plain(a) && plain(b),
        Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) => plain(a),
        Expr::Substr(a, b, c) => plain(a) && plain(b) && plain(c),
        Expr::Coalesce(v) | Expr::SysFn(_, v) => v.iter().all(plain),
        Expr::ValueIf(b, x, y) => plain_test(b) && plain(x) && plain(y),
        Expr::Decode(x, of, to) => plain(x) && of.iter().all(plain) && to.iter().all(plain),
        _ => false,
    }
}

fn plain_test(b: &Bool) -> bool {
    match b {
        Bool::Cmp(_, x, y) | Bool::Like(x, y) | Bool::Starting(x, y) => plain(x) && plain(y),
        Bool::And(x, y) | Bool::Or(x, y) => plain_test(x) && plain_test(y),
        Bool::Not(x) => plain_test(x),
        Bool::Missing(x) => plain(x),
        Bool::InList(x, v) => plain(x) && v.iter().all(plain),
        Bool::Between(x, y, z) => plain(x) && plain(y) && plain(z),
        _ => false,
    }
}

impl Exec<'_> {
    /// The rows an aggregate reads of one table with filters over it, each
    /// placed as it is read: `SUM(A + 1)` held every record as a row and a
    /// frame before it added up the first, and half of its time was in
    /// making and freeing them. None for any other source.
    pub(crate) fn table_walk<'r>(&mut self, agg: &'r Aggregate) -> Result<Option<JoinWalk<'r>>, String> {
        let items = agg.map.iter().all(|(_, m)| match m {
            MapItem::Agg(_, e) => e.as_ref().is_none_or(plain),
            MapItem::Fn(_, v) => v.iter().all(plain),
            MapItem::Value(e) => plain(e),
            _ => false,
        });
        if !items || !agg.group_by.iter().all(plain) || decode_all() {
            return Ok(None);
        }
        let (mut src, mut filters) = (&*agg.source, Vec::new());
        let (name, context) = loop {
            let bare = src.sort.is_empty() && src.project.is_empty() && src.plan_indices.is_empty();
            if !bare || src.first.is_some() || src.skip.is_some() || src.singular || src.lock || !src.boolean.as_ref().is_none_or(plain_test) {
                return Ok(None);
            }
            filters.push(src);
            match &src.stream {
                Stream::Derived(inner) => src = inner,
                Stream::Relation { name, context } => break (name, *context),
                _ => return Ok(None),
            }
        };
        let Some(rel) = resolve_relation(self.file, self.page_size, name) else { return Ok(None) };
        if self.overlay.contains_key(&rel)
            || self.stored.contains(&rel)
            || self.opened.iter().any(|(c, _)| *c == context)
            || self.pushed_to(context).is_some()
        {
            return Ok(None);
        }
        let mut walk = JoinWalk {
            base: self.frames.len(),
            first: Vec::new().into_iter(),
            steps: Vec::new(),
            conds: vec![Vec::new()],
            whole: Vec::new(),
            owed: vec![false],
            started: false,
            ticks: 0,
            table: None,
        };
        for f in &filters {
            if self.passes_nothing(f)? {
                return Ok(Some(walk));
            }
        }
        // (the innermost filter first)
        walk.conds[0] = filters.iter().rev().filter_map(|f| f.boolean.as_ref()).map(|test| Cond { test, hashed: false }).collect();
        let whole = walk.conds[0].iter().map(|c| c.test.clone()).reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
        let keyed = match &whole {
            Some(b) => self.keyed_scan(name, context, Some(b))?,
            None => None,
        };
        let pages = keyed.is_none().then_some(0..4);
        walk.table = Some(Blocks {
            name: name.clone(),
            context,
            wanted: self.wanted(context, name),
            hits: keyed.unwrap_or_default().into_iter(),
            pages,
            relation: std::sync::Arc::from(name.as_str()),
        });
        Ok(Some(walk))
    }

    /// The rows of an rse that is a join with filters over it, to be walked.
    /// None for any other, and for a FULL join.
    pub(crate) fn join_walk<'r>(&mut self, rse: &'r Rse) -> Result<Option<JoinWalk<'r>>, String> {
        // (derived tables and views that only filter: their conditions with it)
        let (mut src, mut filters) = (rse, Vec::new());
        let stream = loop {
            let plain = src.sort.is_empty() && src.project.is_empty() && src.plan_indices.is_empty();
            // (the outermost FIRST is the caller's)
            let whole = std::ptr::eq(src, rse) || (src.first.is_none() && src.skip.is_none());
            if !plain || !whole || src.singular || src.lock {
                return Ok(None);
            }
            filters.push(src);
            match &src.stream {
                Stream::Derived(inner) => src = inner,
                s @ Stream::Join { kind: JoinKind::Inner | JoinKind::Left | JoinKind::Right, .. } => break s,
                _ => return Ok(None),
            }
        };
        // the sides, each with the ON that joins it: a join whose first side
        // is one itself is one of them all
        let mut sides: Vec<Side<'r>> = Vec::new();
        let mut at = stream;
        loop {
            let Stream::Join { streams, on, kind } = at else { return Ok(None) };
            if streams.is_empty() || streams.iter().any(|s| lateral(s, streams)) {
                return Ok(None);
            }
            let on = on.as_ref();
            let nested = match &streams[0] {
                JoinSource::Nested(n) if matches!(**n, Stream::Join { kind: JoinKind::Inner | JoinKind::Left | JoinKind::Right, .. }) => Some(&**n),
                _ => None,
            };
            let side = |src, on, outer| Side { src, on, outer };
            let (own, nested): (Vec<_>, _) = match (kind, nested, &streams[..]) {
                (JoinKind::Inner, Some(n), [_, rest @ ..]) => (rest.iter().map(|s| side(s, on, false)).collect(), Some(n)),
                (JoinKind::Inner, None, _) => (connected(streams, on).into_iter().map(|s| side(s, on, false)).collect(), None),
                (JoinKind::Left, Some(n), [_, b]) => (vec![side(b, on, true)], Some(n)),
                (JoinKind::Left, None, [a, b]) => (vec![side(a, None, false), side(b, on, true)], None),
                // (the preserved side drives)
                (JoinKind::Right, _, [a, b]) => (vec![side(b, None, false), side(a, on, true)], None),
                _ => return Ok(None),
            };
            sides.splice(0..0, own);
            match nested {
                Some(n) => at = n,
                None => break,
            }
        }
        if sides.len() < 2 {
            return Ok(None);
        }
        let mut walk = JoinWalk {
            base: self.frames.len(),
            first: Vec::new().into_iter(),
            steps: Vec::new(),
            conds: Vec::new(),
            whole: Vec::new(),
            owed: vec![false; sides.len()],
            started: false,
            ticks: 0,
            table: None,
        };
        for f in &filters {
            if self.passes_nothing(f)? {
                return Ok(Some(walk));
            }
        }
        // the conditions: the inner joins' ONs, the inner ones first, then the
        // filters'. An outer join's is its side's own ([JoinWalk::place])
        let mut last_on: Option<&Bool> = None;
        for Side { on, .. } in sides.iter().filter(|s| !s.outer) {
            if on.map(|b| b as *const Bool) != last_on.map(|b| b as *const Bool) {
                conjuncts_of(*on, &mut walk.whole);
                last_on = *on;
            }
        }
        let mut over = Vec::new();
        for f in filters.iter().rev() {
            conjuncts_of(f.boolean.as_ref(), &mut over);
        }
        let outer: Vec<u8> = self.frames.iter().map(|f| f.context).collect();
        let mark = self.pushed.len();
        push_down(stream, &over, &outer, &mut self.pushed);
        walk.whole.extend(over);
        let opened = self.join_sides(&sides);
        self.pushed.truncate(mark);
        let opened = opened?;
        if opened.len() < sides.len() {
            return Ok(Some(walk));
        }
        let mut placed: Vec<u8> = Vec::new();
        let mut taken = vec![false; walk.whole.len()];
        for (n, rows) in opened.into_iter().enumerate() {
            let own = stream_contexts(sides[n].src);
            let mut hashed = None;
            if n == 0 {
                walk.first = rows.into_iter();
            } else {
                let Side { src, on, outer } = sides[n];
                let found = match (outer, on) {
                    (true, on) => on.and_then(|on| Some((None, equi_key(on, &placed, &own)?))),
                    _ => walk.whole.iter().enumerate().find_map(|(i, c)| Some((Some(i), equi_key(c, &placed, &own)?))),
                };
                let mut probe = None;
                let mut decided = false;
                if let Some((i, (key, right))) = found {
                    if let Some((table, kinds)) = self.rows_by_key(&rows, &right)? {
                        if kinds.iter().all(|k| *k == 'n') {
                            hashed = i;
                            decided = matches!(on, Some(Bool::Cmp(..)));
                        }
                        let kind = kinds.first().copied().filter(|_| kinds.len() == 1);
                        probe = Some(Probe { key, rows: table, kind });
                    }
                }
                let outer = outer.then(|| Outer { on, hashed: decided, pad: padding_frames(src), met: false });
                walk.steps.push(Step { side: rows, probe, outer, mark: 0, at: At::All(0) });
            }
            placed.extend(own);
            let bound: Vec<u8> = placed.iter().chain(&outer).copied().collect();
            let mut here = Vec::new();
            for (i, test) in walk.whole.iter().enumerate() {
                if !taken[i] && (n + 1 == sides.len() || reads_only_placed(test, &bound)) {
                    taken[i] = true;
                    here.push(Cond { test, hashed: hashed == Some(i) });
                }
            }
            walk.conds.push(here);
        }
        Ok(Some(walk))
    }

    /// The rows of each side; fewer than there are sides when one that the
    /// join needs has none.
    fn join_sides(&mut self, sides: &[Side]) -> Result<Vec<Vec<Vec<StreamFrame>>>, String> {
        let (a, b) = self.open_sides(sides[0].src, sides[1].src, sides[1].on, (!sides[1].outer, true))?;
        let mut opened = Vec::new();
        for (rows, side) in [a, b].into_iter().zip(sides) {
            if rows.is_empty() && !side.outer {
                return Ok(opened);
            }
            opened.push(rows);
        }
        for (n, Side { src, on, outer }) in sides.iter().enumerate().skip(2) {
            // the least of the sides before it that an equality joins it to
            let own = stream_contexts(src);
            let by = (0..n)
                .filter(|p| on.is_some_and(|on| equi_key(on, &stream_contexts(sides[*p].src), &own).is_some()))
                .min_by_key(|p| opened[*p].len());
            let rows = match by {
                Some(p) => match self.open_by_keys(src, *on, &opened[p])? {
                    Some(rows) => rows,
                    None => self.open_within_by_keys(src, *on, &opened[p])?,
                },
                None => self.open_source(src)?,
            };
            if rows.is_empty() && !outer {
                return Ok(opened);
            }
            opened.push(rows);
        }
        Ok(opened)
    }

    /// A side's rows by the value of `key`, and the kinds of the values; None
    /// where one does not hash.
    fn rows_by_key(&mut self, rows: &[Vec<StreamFrame>], key: &Expr) -> Result<Option<(KeyRows, Vec<char>)>, String> {
        let mut table = KeyRows::default();
        let mut kinds = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            match self.key_in(row, key)? {
                Some(Some(k)) => {
                    if !kinds.contains(&k.kind()) {
                        kinds.push(k.kind());
                    }
                    table.push(k, i);
                }
                Some(None) => {}
                None => return Ok(None),
            }
        }
        Ok(Some((table, kinds)))
    }
}
