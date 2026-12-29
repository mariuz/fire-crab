//! INNER JOINS WALKED A ROW AT A TIME, as `NestedLoopJoin::internalGetRecord`
//! and `HashJoin` give theirs: each side is opened once, and the rows of the
//! join are then placed one after another on the evaluation stack, where the
//! consumer reads them. What the join holds is its sides, never its rows -
//! three times 298 rows of `RDB$TYPES` are 26 million rows of a join, which
//! no consumer that adds them up needs together.
//!
//! The rows come in the order the materialising join ([Exec::open_stream])
//! gives them: by the first side's rows, then by the second's, and so on.

use super::*;

/// A side after the first, and where the walk stands in it.
struct Step {
    side: Vec<Vec<StreamFrame>>,
    /// the equality the side is hashed by: the value of the sides before it,
    /// and this side's rows by theirs
    probe: Option<Probe>,
    /// what stood on the stack before this side's row
    mark: usize,
    at: At,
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
    steps: Vec<Step>,
    /// per side, the conditions asked there
    conds: Vec<Vec<Cond<'r>>>,
    /// all of them, in the order they are written
    whole: Vec<&'r Bool>,
    /// per side: a condition there did not evaluate - the whole decides, for
    /// the rows that get as far as the last side
    owed: Vec<bool>,
    started: bool,
    ticks: u32,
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
            self.ticks = self.ticks.wrapping_add(1);
            if self.ticks % 1024 == 0 && timed_out() {
                return Err(TIMED_OUT.into());
            }
            if level == 0 {
                ex.frames.truncate(self.base);
                let Some(row) = self.first.next() else { return Ok(false) };
                ex.frames.extend(row);
            } else {
                let step = &mut self.steps[level - 1];
                ex.frames.truncate(step.mark);
                let Some(i) = step.next() else {
                    level -= 1;
                    continue;
                };
                ex.frames.extend_from_slice(&step.side[i]);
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

    /// Begin with a side anew, for the rows placed before it.
    fn enter(&mut self, ex: &mut Exec, level: usize) -> Result<(), String> {
        let step = &mut self.steps[level - 1];
        step.mark = ex.frames.len();
        step.at = At::All(0);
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
        while self.advance(ex, last - 1)? {
            self.enter(ex, last)?;
            let by_key = matches!(self.steps[last - 1].at, At::Chain(_));
            let asked = self.conds[last].iter().any(|c| !(c.hashed && by_key)) || self.owed[..last].contains(&true);
            if !asked {
                n += self.steps[last - 1].left() as i64;
                continue;
            }
            let mark = ex.frames.len();
            while let Some(i) = self.steps[last - 1].next() {
                self.ticks = self.ticks.wrapping_add(1);
                if self.ticks % 1024 == 0 && timed_out() {
                    return Err(TIMED_OUT.into());
                }
                ex.frames.extend_from_slice(&self.steps[last - 1].side[i]);
                n += self.passes(ex, last)? as i64;
                ex.frames.truncate(mark);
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

impl Step {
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

impl Exec<'_> {
    /// The rows of an rse that is an inner join with filters over it, to be
    /// walked. None for any other.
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
                s @ Stream::Join { kind: JoinKind::Inner, .. } => break s,
                _ => return Ok(None),
            }
        };
        // the sides, each with the ON that joins it: an inner join of an
        // inner join is one of them all
        let mut sides: Vec<(&'r JoinSource, Option<&'r Bool>)> = Vec::new();
        let mut at = stream;
        loop {
            let Stream::Join { streams, on, .. } = at else { return Ok(None) };
            let nested = match &streams[0] {
                JoinSource::Nested(n) if matches!(**n, Stream::Join { kind: JoinKind::Inner, .. }) => Some(&**n),
                _ => None,
            };
            let own = match nested {
                Some(_) => streams.iter().skip(1).collect(),
                None => connected(streams, on.as_ref()),
            };
            sides.splice(0..0, own.into_iter().map(|s| (s, on.as_ref())));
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
        };
        for f in &filters {
            if self.passes_nothing(f)? {
                return Ok(Some(walk));
            }
        }
        // the conditions: the ONs', the inner ones first, then the filters'
        let mut last_on: Option<&Bool> = None;
        for (_, on) in &sides {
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
            let own = stream_contexts(sides[n].0);
            let mut hashed = None;
            if n == 0 {
                walk.first = rows.into_iter();
            } else {
                let found = walk.whole.iter().enumerate().find_map(|(i, c)| Some((i, equi_key(c, &placed, &own)?)));
                let mut probe = None;
                if let Some((i, (key, right))) = found {
                    if let Some((table, kinds)) = self.rows_by_key(&rows, &right)? {
                        if kinds.iter().all(|k| *k == 'n') {
                            hashed = Some(i);
                        }
                        let kind = kinds.first().copied().filter(|_| kinds.len() == 1);
                        probe = Some(Probe { key, rows: table, kind });
                    }
                }
                walk.steps.push(Step { side: rows, probe, mark: 0, at: At::All(0) });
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

    /// The rows of each side; fewer than there are sides when one has none.
    fn join_sides(&mut self, sides: &[(&JoinSource, Option<&Bool>)]) -> Result<Vec<Vec<Vec<StreamFrame>>>, String> {
        let (a, b) = self.open_sides(sides[0].0, sides[1].0, sides[1].1, (true, true))?;
        let mut opened = Vec::new();
        for rows in [a, b] {
            if rows.is_empty() {
                return Ok(opened);
            }
            opened.push(rows);
        }
        for (n, (src, on)) in sides.iter().enumerate().skip(2) {
            // the least of the sides before it that an equality joins it to
            let own = stream_contexts(src);
            let by = (0..n)
                .filter(|p| on.is_some_and(|on| equi_key(on, &stream_contexts(sides[*p].0), &own).is_some()))
                .min_by_key(|p| opened[*p].len());
            let rows = match by {
                Some(p) => match self.open_by_keys(src, *on, &opened[p])? {
                    Some(rows) => rows,
                    None => self.open_within_by_keys(src, *on, &opened[p])?,
                },
                None => self.open_source(src)?,
            };
            if rows.is_empty() {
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
