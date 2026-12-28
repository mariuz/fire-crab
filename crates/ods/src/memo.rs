//! A MEMO FOR WHAT IS READ FROM THE CATALOG, valid for exactly as long as
//! the pages it was read from.
//!
//! Every statement resolves names, column lists and field sources by
//! walking catalog relations, and it does so many times over - once per
//! call site, and in an executor once per ROW. On a 20000-row table that
//! was the whole cost of a statement: `SELECT S FROM T WHERE ID = ?` spent
//! 8 ms where the engine spends 0.3, a subquery probed per row spent 9 s.
//!
//! The answer to such a read is a pure function of (a) the pages it looked
//! at and (b) the thread's catalog reader view ([crate::tra::reader_view]).
//! An [Image] page is an `Arc<[u8]>` that a writer REPLACES rather than
//! edits while anyone else holds it ([Image::page_mut] copies a shared
//! page), so "the same pages" is a pointer comparison: the memo records
//! which pages a computation read - holding each `Arc`, which is also what
//! keeps a writer from editing it in place and keeps its address from being
//! reused - and an entry is served only while every one of them is still
//! the page in the image asked about, the image has the same number of
//! pages, and the reader view and the DDL transaction are the same.
//!
//! So nothing is invalidated by hand, and nothing can be forgotten: DDL
//! rewrites a catalog page, which is a different `Arc`. A write to a USER
//! table touches none of them and costs the memo nothing.
//!
//! THE TRANSACTION INVENTORY is no such page: every commit rewrites it, and
//! with it each short transaction read the whole catalog again. What a
//! computation asks of it is the state of a few transactions, those that
//! wrote the rows it met - so the entry holds the questions and their
//! answers ([Asked]), and is served while they are answered the same. The
//! reader's own transactions are asked about in the same way: is this row's
//! writer one of mine?
//!
//! A computation that asks for the image as a whole (`pages()`,
//! `to_bytes()`) depends on all of it and is not stored.
use crate::Image;
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use crate::table::PageTable;
use std::sync::Arc;

#[derive(Default)]
struct Rec {
    pages: Vec<u32>,
    whole: bool,
    asked: Asked,
    /// it asked how many pages there are
    size: bool,
    /// it asked WHICH pages are TIP pages / pointer pages
    kinds: [bool; NKINDS],
}

/// What a computation asked about transactions, and was told.
#[derive(Default, Clone)]
struct Asked {
    states: HashMap<u64, Option<crate::tip::TxState>>,
    /// is it one of the reader's own?
    own: HashMap<u64, bool>,
    /// is any in limbo?
    limbo: Option<bool>,
    /// it looked at the reader's transactions as a whole
    own_whole: bool,
}

impl Asked {
    fn add(&mut self, o: &Asked) {
        self.states.extend(o.states.iter().map(|(k, v)| (*k, *v)));
        self.own.extend(o.own.iter().map(|(k, v)| (*k, *v)));
        self.limbo = self.limbo.or(o.limbo);
        self.own_whole |= o.own_whole;
    }

    /// Would the reader be told the same of its own transactions?
    fn same_reader(&self, was: &Option<crate::tra::OwnTx>, now: &Option<crate::tra::OwnTx>) -> bool {
        was == now
            || !self.own_whole
                && match (was, now) {
                    (Some(a), Some(b)) => a.wide() == b.wide() && self.own.iter().all(|(id, mine)| b.has(*id) == *mine),
                    _ => false,
                }
    }

    /// Does the inventory of `file` answer the same?
    fn same_states(&self, file: &Image) -> bool {
        if self.states.is_empty() && self.limbo.is_none() {
            return true;
        }
        let Some(tips) = crate::tra::TipChain::read(file, file.page_size()) else { return false };
        self.states.iter().all(|(id, s)| tips.look(*id) == *s) && self.limbo.is_none_or(|l| tips.look_limbo() == l)
    }
}

fn ask(f: impl FnOnce(&mut Asked)) {
    if DEPTH.with(|d| d.get()) > 0 {
        RECS.with(|r| {
            if let Some(top) = r.borrow_mut().last_mut() {
                f(&mut top.asked);
            }
        });
    }
}

/// [crate::tra::TipChain::state] reports what it answers...
#[inline]
pub(crate) fn asked_state(id: u64, state: Option<crate::tip::TxState>) {
    ask(|a| {
        a.states.insert(id, state);
    });
}

/// ...as `any_limbo` does...
pub(crate) fn asked_limbo(any: bool) {
    ask(|a| a.limbo = Some(any));
}

/// ...and [crate::tra::OwnTx]: of one transaction,
#[inline]
pub(crate) fn asked_own(id: u64, mine: bool) {
    ask(|a| {
        a.own.insert(id, mine);
    });
}

/// or of all.
pub(crate) fn asked_own_whole() {
    ask(|a| a.own_whole = true);
}

struct Entry {
    /// the image this was last found valid for: the same stamp is the
    /// same bytes, and nothing else needs looking at
    stamp: Cell<u64>,
    /// the generation of the TIP / pointer page SET it was computed over
    kinds: [Option<u64>; NKINDS],
    /// if it asked for that
    num_pages: Option<usize>,
    ddl_tx: Option<u64>,
    view: Option<crate::tra::OwnTx>,
    asked: Asked,
    deps: Vec<(u32, Option<Arc<[u8]>>)>,
    value: Box<dyn Any>,
}

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static RECS: RefCell<Vec<Rec>> = const { RefCell::new(Vec::new()) };
    static CACHE: RefCell<HashMap<&'static str, HashMap<String, Entry>>> = RefCell::new(HashMap::new());
    static ENTRIES: Cell<usize> = const { Cell::new(0) };
}

/// More entries than this and the thread's memo starts over - a bound,
/// not a policy: a session that touches this many distinct names is rare.
const MAX_ENTRIES: usize = 8192;

/// [Image::page] reports every page it serves while a computation is
/// being recorded. One thread-local read when nothing is.
#[inline]
pub(crate) fn touch(page: u32) {
    if DEPTH.with(|d| d.get()) > 0 {
        RECS.with(|r| {
            if let Some(top) = r.borrow_mut().last_mut() {
                top.pages.push(page);
            }
        });
    }
}

/// The computation asked how many pages the image has.
#[inline]
pub(crate) fn touch_size() {
    if DEPTH.with(|d| d.get()) > 0 {
        RECS.with(|r| {
            if let Some(top) = r.borrow_mut().last_mut() {
                top.size = true;
            }
        });
    }
}

/// The computation looked at the image as a whole.
#[inline]
pub(crate) fn touch_all() {
    if DEPTH.with(|d| d.get()) > 0 {
        RECS.with(|r| {
            if let Some(top) = r.borrow_mut().last_mut() {
                top.whole = true;
            }
        });
    }
}

struct Recording;
impl Recording {
    fn start() -> Recording {
        DEPTH.with(|d| d.set(d.get() + 1));
        RECS.with(|r| r.borrow_mut().push(Rec::default()));
        Recording
    }
}
impl Drop for Recording {
    // also on a panic inside the computation: the recorder is popped and
    // what it saw is handed to the one around it
    fn drop(&mut self) {
        DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
        RECS.with(|r| {
            let mut r = r.borrow_mut();
            if let Some(mine) = r.pop() {
                if let Some(outer) = r.last_mut() {
                    outer.pages.extend(mine.pages);
                    outer.whole |= mine.whole;
                    outer.size |= mine.size;
                    outer.asked.add(&mine.asked);
                    for k in 0..NKINDS {
                        outer.kinds[k] |= mine.kinds[k];
                    }
                }
            }
        });
    }
}

fn valid(e: &Entry, file: &Image, view: &Option<crate::tra::OwnTx>) -> bool {
    if e.ddl_tx != file.ddl_tx || !e.asked.same_reader(&e.view, view) {
        return false;
    }
    if e.stamp.get() == file.stamp() {
        return true;
    }
    let ok = e.num_pages.is_none_or(|n| n == file.page_table().len())
        && (0..NKINDS).all(|k| e.kinds[k].is_none_or(|g| kind_generation(file, k) == g))
        && e.deps.iter().all(|(n, was)| match (file.page_arc(*n), was) {
            (Some(now), Some(was)) => Arc::ptr_eq(now, was),
            (None, None) => true,
            _ => false,
        })
        && e.asked.same_states(file);
    if ok {
        e.stamp.set(file.stamp());
    }
    ok
}

/// A fresh image stamp - see [Image]'s `stamp`.
pub(crate) fn next_stamp() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// WHICH PAGES ARE OF A KIND. The readers found the TIP pages and a
/// relation's pointer pages by looking at the type byte of EVERY page of
/// the file, on every call - catalog-free, and the whole cost of a small
/// statement on a large file. The set is kept here instead, per thread,
/// and brought up to an image by comparing page identities with the image
/// it was last brought up to: only a page that is a different `Arc` has
/// its type byte read again. Same stamp, nothing to do at all.
#[derive(Clone, Default)]
struct KindIndex {
    stamp: u64,
    page_size: usize,
    held: Option<PageTable>,
    held_private: Option<PageTable>,
    /// the pages read again since, by the images' own [Trail]s: `held` is
    /// behind in these. (Taking the image anew each time shares every page
    /// with the writer, who then copies the page, and its block of the
    /// table, for every write after a lookup: a third of an index insert.)
    since: std::collections::HashSet<u32>,
    /// page numbers, ascending - the order the whole-file scan gave
    sets: [Vec<u32>; NKINDS],
    /// changes whenever a set's membership does; never reused
    gens: [u64; NKINDS],
    /// [owner_key] -> the first page of the set that has it, for index root
    /// and for pointer pages; None where it has to be read again
    owners: Owners,
}

type Owners = [Option<std::collections::HashMap<u64, u32>>; NKINDS];

/// Whose page this is: an index root's relation, a pointer page's relation
/// and its place among that relation's.
fn owner_key(kind: usize, page: &[u8]) -> u64 {
    match kind {
        KIND_POINTER => (crate::u16_at(page, 26) as u64) << 32 | crate::u32_at(page, 16) as u64,
        _ => crate::u16_at(page, 16) as u64,
    }
}

pub(crate) const KIND_TIP: usize = 0;
pub(crate) const KIND_POINTER: usize = 1;
/// index root pages (`pag_root`) - one per relation, found by
/// [crate::btr::find_index_root] for every index lookup
pub(crate) const KIND_ROOT: usize = 2;
const NKINDS: usize = 3;
const KIND_BYTE: [u8; NKINDS] = [
    crate::PageType::TransactionInventory as u8,
    crate::PageType::Pointer as u8,
    crate::PageType::IndexRoot as u8,
];

thread_local! {
    /// one for each of the images asked about in turn (a statement reads the
    /// file, and its own copy of it), the last asked first
    static KINDS: RefCell<Vec<KindIndex>> = const { RefCell::new(Vec::new()) };
}

fn kind_of(page: &[u8], page_size: usize) -> Option<usize> {
    // (a trailing short page is no page: `Image::pages` skips it too)
    if page.len() != page_size {
        return None;
    }
    KIND_BYTE.iter().position(|b| page.first() == Some(b))
}

/// WHICH PAGES AN IMAGE WROTE LAST, each with the stamp it took by that: what
/// was known of it at one of these stamps is known again by a look at the
/// pages after it.
#[derive(Clone, Default)]
pub(crate) struct Trail {
    from: u64,
    log: Vec<(u64, u32)>,
}

impl Trail {
    const KEPT: usize = 128;

    #[inline]
    pub(crate) fn wrote(&mut self, stamp: u64, page: u32) {
        if self.log.len() == Self::KEPT {
            self.from = self.log[Self::KEPT / 2 - 1].0;
            self.log.drain(..Self::KEPT / 2);
        }
        self.log.push((stamp, page));
    }

    /// Changed in a way that names no pages.
    pub(crate) fn cut(&mut self, stamp: u64) {
        self.from = stamp;
        self.log.clear();
    }

    /// The pages written since the image had `stamp`; None if that is too long
    /// ago, or was never so.
    fn since(&self, stamp: u64) -> Option<&[(u64, u32)]> {
        match self.log.iter().rposition(|(s, _)| *s == stamp) {
            Some(i) => Some(&self.log[i + 1..]),
            None => (self.from == stamp).then_some(&self.log[..]),
        }
    }
}

/// The page `no` is not what it was: which kind is it of now?
fn sort_page(no: u32, page: Option<&Arc<[u8]>>, ps: usize, sets: &mut [Vec<u32>; NKINDS], changed: &mut [bool; NKINDS], owners: &mut Owners) {
    // (a page the image no longer has is of no kind)
    let kind = page.and_then(|p| kind_of(p, ps));
    if let (Some(k), Some(p)) = (kind, page) {
        // (a page written to is mostly still the same one's)
        if owners[k].as_ref().is_some_and(|of| of.get(&owner_key(k, p)) != Some(&no)) {
            owners[k] = None;
        }
    }
    for k in 0..NKINDS {
        match (kind == Some(k), sets[k].binary_search(&no)) {
            (true, Err(pos)) => {
                sets[k].insert(pos, no);
                changed[k] = true;
            }
            (false, Ok(pos)) => {
                sets[k].remove(pos);
                changed[k] = true;
            }
            _ => {}
        }
    }
}

/// Bring one run of pages, numbered from `first`, up to date: what is not
/// the page last seen under its number has its type byte read.
#[allow(clippy::too_many_arguments)]
fn sync_run(
    held: &mut Option<PageTable>,
    now: &PageTable,
    first: u32,
    same_size: bool,
    ps: usize,
    sets: &mut [Vec<u32>; NKINDS],
    changed: &mut [bool; NKINDS],
    owners: &mut Owners,
    since: &std::collections::HashSet<u32>,
) {
    let was = held.take().filter(|_| same_size);
    let none = PageTable::default();
    if was.is_none() {
        // nothing known of these numbers holds
        for k in 0..NKINDS {
            let before = sets[k].len();
            sets[k].retain(|p| (*p >= crate::PRIVATE_PAGE) != (first >= crate::PRIVATE_PAGE));
            changed[k] |= sets[k].len() != before;
        }
    }
    let behind = since.iter().filter(|p| (**p >= crate::PRIVATE_PAGE) == (first >= crate::PRIVATE_PAGE)).map(|p| p - first);
    for n in now.differing(was.as_ref().unwrap_or(&none)).into_iter().chain(behind) {
        sort_page(first + n, now.get(n as usize), ps, sets, changed, owners);
    }
    *held = Some(now.clone());
}

/// How many images are kept track of.
const IMAGES: usize = 3;

/// The index brought up to `file`: the one that was of it, or of it a few
/// writes ago, else a copy of the last asked.
fn sync_kinds<'a>(all: &'a mut Vec<KindIndex>, file: &Image) -> &'a mut KindIndex {
    let of = |ix: &KindIndex| ix.stamp == file.stamp() || ix.held.is_some() && file.trail().since(ix.stamp).is_some();
    match all.iter().position(of) {
        Some(i) => all[..=i].rotate_right(1),
        None => {
            let last = all.first().cloned().unwrap_or_default();
            all.truncate(IMAGES - 1);
            all.insert(0, last);
        }
    }
    let ix = &mut all[0];
    sync_index(ix, file);
    ix
}

fn sync_index(ix: &mut KindIndex, file: &Image) {
    if ix.stamp == file.stamp() {
        return;
    }
    let ps = file.page_size();
    let same_size = ix.page_size == ps;
    let mut changed = [false; NKINDS];
    let KindIndex { stamp, held, held_private, since, sets, owners, .. } = ix;
    match file.trail().since(*stamp).filter(|_| same_size && held.is_some() && since.len() < 1 << 16) {
        Some(pages) => {
            for (_, no) in pages {
                sort_page(*no, file.page_arc(*no), ps, sets, &mut changed, owners);
                since.insert(*no);
            }
        }
        None => {
            sync_run(held, file.page_table(), 0, same_size, ps, sets, &mut changed, owners, since);
            let private: PageTable = file.private_arcs().iter().cloned().collect();
            sync_run(held_private, &private, crate::PRIVATE_PAGE, same_size, ps, sets, &mut changed, owners, since);
            since.clear();
        }
    }
    for k in 0..NKINDS {
        if changed[k] {
            ix.owners[k] = None;
            ix.gens[k] = next_stamp();
        }
    }
    ix.page_size = ps;
    ix.stamp = file.stamp();
}

fn kind_generation(file: &Image, kind: usize) -> u64 {
    KINDS.with(|ix| {
        let mut all = ix.borrow_mut();
        sync_kinds(&mut all, file).gens[kind]
    })
}

/// The numbers of the pages of `kind` ([KIND_TIP], [KIND_POINTER]) in
/// `file`, ascending - what filtering `file.pages()` on the type byte
/// finds, without reading the file.
pub(crate) fn pages_of_kind(file: &Image, kind: usize) -> Vec<u32> {
    if DEPTH.with(|d| d.get()) > 0 {
        RECS.with(|r| {
            if let Some(top) = r.borrow_mut().last_mut() {
                top.kinds[kind] = true;
            }
        });
    }
    KINDS.with(|ix| {
        let mut all = ix.borrow_mut();
        sync_kinds(&mut all, file).sets[kind].clone()
    })
}

/// The index root page of relation `rel`: the first of [KIND_ROOT] that says
/// so. Every index lookup asks, twice or more; a walk of the set read one
/// page for each relation of the database.
pub(crate) fn root_of(file: &Image, rel: u16) -> Option<u32> {
    owned_page(file, KIND_ROOT, rel as u64)
}

/// The pointer page of relation `rel` that is `sequence` among its own - asked
/// for every record fetched by its number.
pub(crate) fn pointer_of(file: &Image, rel: u16, sequence: u32) -> Option<u32> {
    owned_page(file, KIND_POINTER, (rel as u64) << 32 | sequence as u64)
}

fn owned_page(file: &Image, kind: usize, key: u64) -> Option<u32> {
    if DEPTH.with(|d| d.get()) > 0 {
        RECS.with(|r| {
            if let Some(top) = r.borrow_mut().last_mut() {
                top.kinds[kind] = true;
            }
        });
    }
    KINDS.with(|ix| {
        let mut all = ix.borrow_mut();
        let KindIndex { sets, owners, .. } = sync_kinds(&mut all, file);
        // (twice at most: a page that has changed hands since, as a page
        // given back and taken by another relation, is found out here)
        for _ in 0..2 {
            let of = owners[kind].get_or_insert_with(|| {
                let mut of = std::collections::HashMap::new();
                for n in &sets[kind] {
                    if let Some(p) = file.page_arc(*n) {
                        of.entry(owner_key(kind, p)).or_insert(*n);
                    }
                }
                of
            });
            let no = *of.get(&key)?;
            if file.page_arc(no).is_some_and(|p| owner_key(kind, p) == key) {
                return Some(no);
            }
            owners[kind] = None;
        }
        None
    })
}

/// `compute()`, or the answer it gave the last time it was asked `what`
/// about `arg` and read these same pages. `what` names the computation
/// (one name per function and result type), `arg` everything else its
/// answer depends on besides the image and the reader view.
pub fn memo<T: Clone + 'static>(file: &Image, what: &'static str, arg: &str, compute: impl FnOnce() -> T) -> T {
    if disabled() {
        return compute();
    }
    let view = crate::tra::reader_view();
    let hit = CACHE.with(|c| {
        let c = c.borrow();
        let e = c.get(what)?.get(arg)?;
        if !valid(e, file, &view) {
            return None;
        }
        let v = e.value.downcast_ref::<T>()?.clone();
        // a memo around this one depends on what this one depended on
        if DEPTH.with(|d| d.get()) > 0 {
            RECS.with(|r| {
                if let Some(top) = r.borrow_mut().last_mut() {
                    top.pages.extend(e.deps.iter().map(|(n, _)| *n));
                    top.asked.add(&e.asked);
                    top.size |= e.num_pages.is_some();
                    for k in 0..NKINDS {
                        top.kinds[k] |= e.kinds[k].is_some();
                    }
                }
            });
        }
        Some(v)
    });
    if let Some(v) = hit {
        return v;
    }
    let past = crate::past_end();
    let (value, rec) = {
        let guard = Recording::start();
        let value = compute();
        let rec = RECS.with(|r| r.borrow().last().map(|t| (t.pages.clone(), t.whole, t.kinds, t.asked.clone(), t.size)));
        drop(guard);
        (value, rec)
    };
    let Some((mut pages, whole, of_kind, asked, size)) = rec else { return value };
    // an answer from a file that ends too early is asked again, so that it
    // is refused again (see [crate::note_past_end])
    if whole || pages.is_empty() || crate::past_end() != past {
        return value;
    }
    let kinds = [0, 1, 2].map(|k| of_kind[k].then(|| kind_generation(file, k)));
    pages.sort_unstable();
    pages.dedup();
    let deps = pages.into_iter().map(|n| (n, file.page_arc(n).cloned())).collect();
    let entry = Entry { stamp: Cell::new(file.stamp()), kinds, num_pages: size.then(|| file.page_table().len()), ddl_tx: file.ddl_tx, view, asked, deps, value: Box::new(value.clone()) };
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if ENTRIES.with(|n| n.get()) >= MAX_ENTRIES {
            c.clear();
            ENTRIES.with(|n| n.set(0));
        }
        if c.entry(what).or_default().insert(arg.to_string(), entry).is_none() {
            ENTRIES.with(|n| n.set(n.get() + 1));
        }
    });
    value
}

/// `FC_NO_MEMO=1` turns the memo off - to measure it, and to rule it out.
fn disabled() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("FC_NO_MEMO").is_some_and(|v| v == "1"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image() -> Image {
        Image::from_bytes(&[0u8; 64], 16)
    }

    #[test]
    fn an_answer_is_served_until_a_page_it_read_is_written() {
        let mut img = image();
        let calls = Cell::new(0);
        let read = |img: &Image| {
            memo(img, "t-served", "a", || {
                calls.set(calls.get() + 1);
                img.page(1).map(|p| p[0])
            })
        };
        assert_eq!(read(&img), Some(0));
        assert_eq!(read(&img), Some(0));
        assert_eq!(calls.get(), 1, "the second ask is the memo's");
        // a write to a page it did NOT read costs nothing
        img.page_mut(2).unwrap()[0] = 9;
        assert_eq!(read(&img), Some(0));
        assert_eq!(calls.get(), 1);
        // a write to the page it read is a different page
        img.page_mut(1).unwrap()[0] = 7;
        assert_eq!(read(&img), Some(7));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn a_clone_shares_the_answer_and_its_own_write_does_not_reach_the_original() {
        let img = image();
        let calls = Cell::new(0);
        let read = |img: &Image| {
            memo(img, "t-clone", "a", || {
                calls.set(calls.get() + 1);
                img.page(0).map(|p| p[3])
            })
        };
        assert_eq!(read(&img), Some(0));
        let mut work = img.clone();
        assert_eq!(read(&work), Some(0));
        assert_eq!(calls.get(), 1);
        work.page_mut(0).unwrap()[3] = 5;
        assert_eq!(read(&work), Some(5));
        assert_eq!(read(&img), Some(0), "the original still reads its own page");
        assert_eq!(calls.get(), 3, "one entry per key: the original recomputes");
    }

    #[test]
    fn an_outer_memo_depends_on_what_an_inner_hit_depended_on() {
        let mut img = image();
        let inner = |img: &Image| memo(img, "t-inner", "a", || img.page(3).map(|p| p[0]));
        assert_eq!(inner(&img), Some(0)); // the inner entry exists first
        let outer = |img: &Image| memo(img, "t-outer", "a", || inner(img).map(|v| v + 1));
        assert_eq!(outer(&img), Some(1)); // computed over an inner HIT
        img.page_mut(3).unwrap()[0] = 4;
        assert_eq!(outer(&img), Some(5), "the outer answer did not outlive page 3");
    }

    #[test]
    fn growth_and_the_reader_view_are_part_of_the_question() {
        let mut img = image();
        let calls = Cell::new(0);
        let read = |img: &Image| {
            memo(img, "t-grow", "a", || {
                calls.set(calls.get() + 1);
                (img.page(0).is_some(), img.page(9).is_some())
            })
        };
        assert_eq!(read(&img), (true, false));
        img.grow(16 * 10);
        assert_eq!(read(&img), (true, true));
        assert_eq!(calls.get(), 2);
        let _g = crate::tra::ReaderViewGuard::set(Some(crate::tra::OwnTx::default()));
        read(&img);
        assert_eq!(calls.get(), 3, "another reader view is another question");
    }

    #[test]
    fn the_pages_of_a_kind_follow_the_image_without_reading_it() {
        let tip = crate::PageType::TransactionInventory as u8;
        let mut img = image();
        assert_eq!(pages_of_kind(&img, KIND_TIP), Vec::<u32>::new());
        img.page_mut(2).unwrap()[0] = tip;
        assert_eq!(pages_of_kind(&img, KIND_TIP), vec![2]);
        let snapshot = img.clone();
        img.page_mut(1).unwrap()[0] = tip;
        img.page_mut(2).unwrap()[0] = 0;
        assert_eq!(pages_of_kind(&img, KIND_TIP), vec![1]);
        assert_eq!(pages_of_kind(&snapshot, KIND_TIP), vec![2], "the snapshot's own set");
        img.grow(16 * 6);
        img.page_mut(5).unwrap()[0] = tip;
        assert_eq!(pages_of_kind(&img, KIND_TIP), vec![1, 5]);
        // and it is what the whole-file scan finds
        let scan: Vec<u32> = img.pages().enumerate().filter(|(_, p)| p[0] == tip).map(|(i, _)| i as u32).collect();
        assert_eq!(pages_of_kind(&img, KIND_TIP), scan);
    }

    /// Images written, copied and grown at random, asked in turn: always what
    /// the whole-file scan finds.
    #[test]
    fn the_pages_of_a_kind_are_right_for_any_image_in_any_order() {
        let tip = crate::PageType::TransactionInventory as u8;
        let mut x = 7u64;
        let mut rnd = |n: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (x >> 33) % n
        };
        let mut images = vec![image()];
        for _ in 0..4000 {
            let i = rnd(images.len() as u64) as usize;
            match rnd(20) {
                0 if images.len() < 6 => images.push(images[i].clone()),
                1 if images.len() > 2 => {
                    images.swap_remove(i);
                    continue;
                }
                2 => {
                    let pages = images[i].num_pages() + rnd(3) as usize;
                    if pages < 700 {
                        images[i].grow(16 * pages);
                    }
                }
                3..=5 => {
                    // more writes than a trail keeps
                    for _ in 0..rnd(300) {
                        let n = rnd(images[i].num_pages() as u64) as u32;
                        images[i].page_mut(n).unwrap()[0] = if rnd(2) == 0 { tip } else { 0 };
                    }
                }
                _ => {
                    let n = rnd(images[i].num_pages() as u64) as u32;
                    images[i].page_mut(n).unwrap()[0] = if rnd(2) == 0 { tip } else { 0 };
                }
            }
            if rnd(3) > 0 {
                let img = &images[i];
                let scan: Vec<u32> = img.pages().enumerate().filter(|(_, p)| p[0] == tip).map(|(i, _)| i as u32).collect();
                assert_eq!(pages_of_kind(img, KIND_TIP), scan);
            }
        }
    }

    #[test]
    fn an_answer_over_the_pages_of_a_kind_does_not_outlive_a_new_page_of_that_kind() {
        let tip = crate::PageType::TransactionInventory as u8;
        let mut img = image();
        img.page_mut(2).unwrap()[0] = tip;
        let calls = Cell::new(0);
        let read = |img: &Image| {
            memo(img, "t-kind", "a", || {
                calls.set(calls.get() + 1);
                pages_of_kind(img, KIND_TIP).iter().filter_map(|n| img.page(*n)).count()
            })
        };
        assert_eq!(read(&img), 1);
        img.page_mut(0).unwrap()[5] = 1; // an unrelated write
        assert_eq!(read(&img), 1);
        assert_eq!(calls.get(), 1);
        img.page_mut(3).unwrap()[0] = tip; // a page it never read BECOMES one
        assert_eq!(read(&img), 2);
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn a_whole_image_read_is_not_stored() {
        let img = image();
        let calls = Cell::new(0);
        let read = |img: &Image| {
            memo(img, "t-whole", "a", || {
                calls.set(calls.get() + 1);
                img.pages().count()
            })
        };
        assert_eq!(read(&img), 4);
        assert_eq!(read(&img), 4);
        assert_eq!(calls.get(), 2);
    }
}
