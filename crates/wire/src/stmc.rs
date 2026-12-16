//! THE STATEMENT CACHE - the plan a statement resolves to, kept, so
//! the same text does not have to be planned twice.
//!
//! Measured with `FC_SRV_TIME=1` on an indexed table, an INSERT of
//! 3.6ms: **the SELECT plan 1003us and the DML plan 420us**, against a
//! record write of 2us and index maintenance of 6us. Most of the
//! SELECT's share is `choose_index`, which calls the optimizer, which
//! re-derives its answer from the SQL text and the index metadata
//! every single time - for a statement the client sends over and over.
//!
//! The engine caches prepared statements and drops them when the
//! metadata they were compiled against changes; this does the same,
//! keyed by the SAME GENERATION the metadata cache uses, so one DDL
//! invalidates both.
//!
//! WHAT IT IS NOT. It is keyed by the statement's TEXT, so a client
//! that inlines its values (`WHERE ID = 1`, `WHERE ID = 2`, ...) makes
//! a new entry each time and hits nothing - which is why the cache is
//! BOUNDED and drops everything when it fills rather than growing
//! without limit. Parameterised statements, which is what the cache is
//! for, hit every time after the first.
//!
//! `FC_NO_STMTCACHE=1` turns it off, so a gate can show the same
//! answers with and without it.
//!
//! # Wired for DML, and not for SELECT
//!
//! The asymmetry is the finding. **A DML plan IS a pure function of
//! (schema, text)**: its defaults are kept as `CurrentTimestamp`/`User`
//! VARIANTS and evaluated at execute, and its checks, foreign keys,
//! index operations and formats are catalog. So DML plans are cached,
//! and `qa/serve-real-defaultcurrent.sh` is the check that says the
//! defaults still happen per row.
//!
//! A SELECT plan is not, which is what stopped this the first time:
//!
//! Wiring it made a statement answer wrongly, which is exactly what a
//! cache must never do, and the reason is worth more than the cache:
//! **a plan is not a pure function of (schema, text)**. An unfiltered
//! `SELECT COUNT(*)` is FOLDED TO A CONSTANT at prepare time - the
//! planner counts the records and answers `Plan::Scalar(n)` - so a
//! cached plan freezes the count at whatever it was when the text was
//! first seen. Measured, with the cache on: 1 row, insert a row, ask
//! again - 1. The same query WITH a filter, which is not folded,
//! answered 2 correctly.
//!
//! So the prepare-time fold has to move to EXECUTE before the SELECT
//! side can be cached, and that is the next step: an unfiltered COUNT(*)
//! should plan to the aggregate the FILTERED one already plans to, and
//! the fetch should compute it. Then the cache holds only what the
//! schema decides, and this module goes in unchanged - it is written
//! and tested against that day.
//!
//! (The same question is worth asking of every other plan-time
//! shortcut before it is trusted: what did the planner READ that the
//! schema does not decide?)
//!
//! MEASURED, on a repeated parameterised INSERT - the shape a cache is
//! for, since a client that inlines its literals sends a new text every
//! time: `plan(dml)` 645us -> 514us, the statement 3.08ms -> 3.00ms.
//! The saving is smaller than the planning it skips because a hit
//! CLONES the plan out of the cache, and a DML plan is not small.
//! Handing back an `Arc` instead is the next thing to do here.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;

/// How many prepared statements one database keeps. The engine's own
/// cache is bounded by memory; this is bounded by count, and when it
/// fills it is emptied rather than evicted one at a time - a cache that
/// grows without limit inside a long-lived server is a leak with good
/// manners.
const CAPACITY: usize = 256;

#[derive(Default)]
pub struct Stats {
    pub hits: AtomicU64,
    pub misses: AtomicU64,
    pub invalidations: AtomicU64,
    pub evictions: AtomicU64,
}

fn stats() -> &'static Stats {
    static S: OnceLock<Stats> = OnceLock::new();
    S.get_or_init(Stats::default)
}

pub fn stats_line() -> String {
    let s = stats();
    format!(
        "hits {} misses {} invalidations {} evictions {}",
        s.hits.load(Ordering::Relaxed),
        s.misses.load(Ordering::Relaxed),
        s.invalidations.load(Ordering::Relaxed),
        s.evictions.load(Ordering::Relaxed),
    )
}

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("FC_NO_STMTCACHE").is_err())
}

/// One attachment's prepared statements.
///
/// `Rc`, not `Arc`, and a `RefCell` rather than a `Mutex`: this belongs
/// to one connection - a `Plan` holds `Rc`s and cannot cross a thread
/// anyway - and a hit hands back a REFERENCE. Cloning the plan out was
/// most of what a hit cost: 291us of a cached SELECT plan, against a
/// lookup that should be a hash and a refcount.
pub struct DbStatements<P, D> {
    cache: RefCell<HashMap<(u64, String), (Rc<P>, Rc<Vec<D>>)>>,
    /// Plans that READ ROWS ([DbStatements::plan_if]'s `cacheable` said
    /// no), kept as TEMPLATES only: their describe and shape are those of
    /// any later plan of the same text under the same schema, their
    /// folded data is not. See [DbStatements::plan_or_template].
    templates: RefCell<HashMap<(u64, String), (Rc<P>, Rc<Vec<D>>)>>,
}

impl<P, D> Default for DbStatements<P, D> {
    fn default() -> Self {
        DbStatements {
            cache: RefCell::new(HashMap::new()),
            templates: RefCell::new(HashMap::new()),
        }
    }
}

impl<P, D> DbStatements<P, D> {
    /// The plan this text resolves to under `generation`, from the
    /// cache or from `plan`.
    ///
    /// `plan` returning `None` is NOT cached: a statement this server
    /// cannot plan is a refusal, and refusals are cheap to repeat and
    /// dangerous to remember (the next attempt may be against a schema
    /// that can answer it - the generation covers DDL, but not the
    /// reasons a planner declines).
    pub fn plan<F>(&self, generation: u64, sql: &str, plan: F) -> Option<(Rc<P>, Rc<Vec<D>>)>
    where
        F: FnOnce() -> Option<(P, Vec<D>)>,
    {
        self.plan_if(generation, sql, plan, || true)
    }

    /// The same, with the plan itself deciding whether it may be KEPT.
    ///
    /// `cacheable` is asked AFTER the build, because what a plan read is
    /// not always visible in its text: a subquery folded into a literal,
    /// an IN list or a correlated lookup table reads ROW DATA, and a
    /// view body can hide one from a statement whose own text carries no
    /// SELECT of its own. Such a plan is not a function of (schema,
    /// text) - keeping it freezes the rows it read, which is the one
    /// thing a cache must never do (measured: `WHERE ID IN (SELECT ID
    /// FROM P)` answered the FIRST execution's set for ever). A plan
    /// that is not kept is simply re-planned every time, as it was
    /// before this cache existed.
    pub fn plan_if<F, C>(
        &self,
        generation: u64,
        sql: &str,
        plan: F,
        cacheable: C,
    ) -> Option<(Rc<P>, Rc<Vec<D>>)>
    where
        F: FnOnce() -> Option<(P, Vec<D>)>,
        C: FnOnce() -> bool,
    {
        if !enabled() {
            let (p, d) = plan()?;
            return Some((Rc::new(p), Rc::new(d)));
        }
        let key = (generation, sql.to_string());
        if let Some((p, d)) = self.cache.borrow().get(&key) {
            stats().hits.fetch_add(1, Ordering::Relaxed);
            return Some((Rc::clone(p), Rc::clone(d)));
        }
        stats().misses.fetch_add(1, Ordering::Relaxed);
        let (p, d) = plan()?;
        let built = (Rc::new(p), Rc::new(d));
        if !cacheable() {
            return Some(built);
        }
        let mut c = self.cache.borrow_mut();
        if c.len() >= CAPACITY {
            // full: everything here was planned against some generation,
            // and dropping the lot costs one re-plan each rather than a
            // policy nobody has measured
            c.clear();
            stats().evictions.fetch_add(1, Ordering::Relaxed);
        }
        c.insert(key, (Rc::clone(&built.0), Rc::clone(&built.1)));
        Some(built)
    }

    /// [DbStatements::plan_if], and where the plan may not be kept, kept
    /// as a TEMPLATE: the third value says the plan handed back is one -
    /// an earlier plan of this text, whose describe is right and whose
    /// folded rows are not. Its caller may serve the statement by a path
    /// that reads the data itself (the BLR route) and must plan it again
    /// before anything reads the plan's own rows. A planner that folds a
    /// correlated subquery reads the inner table at every prepare - two
    /// thirds of a correlated EXISTS that the route then answered on its
    /// own. `templatable` says whether a built plan may be one (a refusal
    /// may not: it is cheap and may not hold next time).
    pub fn plan_or_template<F, C, T>(
        &self,
        generation: u64,
        sql: &str,
        plan: F,
        cacheable: C,
        templatable: T,
    ) -> Option<(Rc<P>, Rc<Vec<D>>, bool)>
    where
        F: FnOnce() -> Option<(P, Vec<D>)>,
        C: FnOnce() -> bool,
        T: FnOnce(&P) -> bool,
    {
        if !enabled() {
            let (p, d) = plan()?;
            return Some((Rc::new(p), Rc::new(d), false));
        }
        let key = (generation, sql.to_string());
        if let Some((p, d)) = self.cache.borrow().get(&key) {
            stats().hits.fetch_add(1, Ordering::Relaxed);
            return Some((Rc::clone(p), Rc::clone(d), false));
        }
        if let Some((p, d)) = self.templates.borrow().get(&key) {
            stats().hits.fetch_add(1, Ordering::Relaxed);
            return Some((Rc::clone(p), Rc::clone(d), true));
        }
        stats().misses.fetch_add(1, Ordering::Relaxed);
        let (p, d) = plan()?;
        let built = (Rc::new(p), Rc::new(d));
        let map = if cacheable() {
            &self.cache
        } else if templatable(&built.0) {
            &self.templates
        } else {
            return Some((built.0, built.1, false));
        };
        let mut c = map.borrow_mut();
        if c.len() >= CAPACITY {
            c.clear();
            stats().evictions.fetch_add(1, Ordering::Relaxed);
        }
        c.insert(key, (Rc::clone(&built.0), Rc::clone(&built.1)));
        Some((built.0, built.1, false))
    }

    /// The schema changed: every plan here was compiled against the old
    /// one.
    pub fn invalidate(&self) {
        self.templates.borrow_mut().clear();
        let mut c = self.cache.borrow_mut();
        if !c.is_empty() {
            c.clear();
            stats().invalidations.fetch_add(1, Ordering::Relaxed);
        }
    }

    pub fn len(&self) -> usize {
        self.cache.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn the_same_text_is_planned_once_per_schema() {
        let c: DbStatements<String, u8> = DbStatements::default();
        let planned = AtomicUsize::new(0);
        let mut once = || {
            planned.fetch_add(1, Ordering::Relaxed);
            Some(("PLAN".to_string(), vec![1u8]))
        };
        assert!(c.plan(0, "SELECT 1", &mut once).is_some());
        assert!(c.plan(0, "SELECT 1", &mut once).is_some());
        assert_eq!(planned.load(Ordering::Relaxed), 1);

        // a different generation is a different schema
        assert!(c.plan(1, "SELECT 1", &mut once).is_some());
        assert_eq!(planned.load(Ordering::Relaxed), 2);

        // ...and so is a different text
        assert!(c.plan(1, "SELECT 2", &mut once).is_some());
        assert_eq!(planned.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn a_plan_that_read_rows_is_not_kept() {
        let c: DbStatements<String, u8> = DbStatements::default();
        let planned = AtomicUsize::new(0);
        let mut once = || {
            planned.fetch_add(1, Ordering::Relaxed);
            Some(("PLAN".to_string(), vec![1u8]))
        };
        // the same text, twice, with the plan declaring it read rows:
        // every execution re-plans and nothing is remembered
        assert!(c.plan_if(0, "SELECT (SELECT 1 FROM T)", &mut once, || false).is_some());
        assert!(c.plan_if(0, "SELECT (SELECT 1 FROM T)", &mut once, || false).is_some());
        assert_eq!(planned.load(Ordering::Relaxed), 2);
        assert!(c.is_empty());
    }

    #[test]
    fn a_refusal_is_not_remembered() {
        let c: DbStatements<String, u8> = DbStatements::default();
        let tried = AtomicUsize::new(0);
        let mut never = || {
            tried.fetch_add(1, Ordering::Relaxed);
            None
        };
        assert!(c.plan(0, "NONSENSE", &mut never).is_none());
        assert!(c.plan(0, "NONSENSE", &mut never).is_none());
        assert_eq!(tried.load(Ordering::Relaxed), 2, "refusals are re-decided");
        assert!(c.is_empty());
    }

    #[test]
    fn it_is_bounded() {
        let c: DbStatements<String, u8> = DbStatements::default();
        for i in 0..(CAPACITY + 10) {
            let _ = c.plan(0, &format!("SELECT {}", i), || {
                Some((format!("P{}", i), vec![]))
            });
        }
        assert!(c.len() <= CAPACITY, "a cache in a long-lived server has a ceiling");
    }

    #[test]
    fn ddl_drops_every_plan() {
        let c: DbStatements<String, u8> = DbStatements::default();
        let _ = c.plan(0, "SELECT 1", || Some(("P".into(), vec![])));
        assert_eq!(c.len(), 1);
        c.invalidate();
        assert!(c.is_empty());
    }
}
