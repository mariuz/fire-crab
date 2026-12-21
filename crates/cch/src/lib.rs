//! The page cache and its careful-write precedence graph - the
//! conversion of `src/jrd/cch.cpp` (CCH_precedence / check_precedence,
//! write_buffer's recursive drain, clear_precedence) that the paper's
//! careful-writes chapter opens up.
//!
//! Firebird has no write-ahead log. Crash safety is the ORDER of page
//! writes: if the referenced page (PIP, child bucket, fresh data page)
//! always reaches disk before the page that references it, a crash
//! between two writes leaves a file that existed at some real earlier
//! instant - never an inconsistent one. The precedence graph is that
//! order made load-bearing: an in-memory dependency graph over dirty
//! buffers, built edge-by-edge by every code path touching related
//! pages, drained recursively before every physical write.
//!
//! THE ORACLE IS THE ENGINE'S OWN VALIDATOR AND READER. The crash
//! harness (`fccch crash-matrix`) takes a real multi-page operation
//! (a batch of inserts through `fire_crab_ods::dml` that grows the
//! relation - header, TIP, PIP, pointer and data pages all move),
//! sequences the changed pages through this cache's flush, and
//! materializes EVERY crash prefix - the file as it would exist had
//! the process died after write k. `gfix -v -full` must find nothing
//! wrong with ANY prefix, and `isql` must read exactly the rows that
//! were committed before the operation began (all of them, none of the
//! interrupted work). The same matrix in NAIVE order (the exact
//! reverse) must break at some prefix - proving the gate can tell
//! careful from careless, not merely that the workload is harmless.

use std::collections::{BTreeMap, BTreeSet};

/// The buffer pool: one image per FILE per process, shared by every
/// attachment to it, with the writers over it serialized. See
/// [`pool`] for why a private image per attachment was not a cache at
/// all.
pub mod pool;

/// `related()`'s bounded search depth (cch.cpp caps the transitive
/// walk; past the limit it assumes a relationship exists and forces
/// the write - "force it now when in doubt")
const RELATED_LIMIT: usize = 1000;

/// One cached page - `BufferDesc` reduced to what a single-attachment,
/// synchronous flush needs: the working bytes and the dirty flag.
struct Buffer {
    data: Vec<u8>,
    dirty: bool,
}

/// The cache: an in-memory "disk" image, the buffers over it, and the
/// precedence graph (`bdb_higher` / `bdb_lower` as adjacency sets -
/// `higher[p]` holds the pages that must be written BEFORE `p`).
pub struct Cache {
    pub page_size: usize,
    image: Vec<u8>,
    buffers: BTreeMap<u32, Buffer>,
    higher: BTreeMap<u32, BTreeSet<u32>>,
    lower: BTreeMap<u32, BTreeSet<u32>>,
    /// every physical write, in the order it hit the image - what the
    /// crash harness slices into prefixes
    writes: Vec<u32>,
    /// only the ORDER is asked for ([careful_plan_paged]): no page's bytes
    /// are kept, and no image is grown to the highest page written - that
    /// was megabytes allocated, cleared and dropped on every commit
    order_only: bool,
}

impl Cache {
    /// Attach over a file image.
    pub fn attach(image: Vec<u8>, page_size: usize) -> Cache {
        Cache {
            page_size,
            image,
            buffers: BTreeMap::new(),
            higher: BTreeMap::new(),
            lower: BTreeMap::new(),
            writes: Vec::new(),
            order_only: false,
        }
    }

    /// A cache that answers the write order and holds no bytes.
    fn order_only(page_size: usize) -> Cache {
        Cache { order_only: true, ..Cache::attach(Vec::new(), page_size) }
    }

    /// CCH_fetch: read a page into its buffer (zeros past EOF - a
    /// fresh page being allocated). Returns the buffered bytes.
    pub fn fetch(&mut self, page: u32) -> &[u8] {
        let ps = self.page_size;
        let start = page as usize * ps;
        let image = &self.image;
        let held = if self.order_only { 0 } else { ps };
        let entry = self.buffers.entry(page).or_insert_with(|| {
            let mut data = vec![0u8; held];
            if let Some(src) = image.get(start..) {
                let n = src.len().min(held);
                data[..n].copy_from_slice(&src[..n]);
            }
            Buffer { data, dirty: false }
        });
        &entry.data
    }

    /// CCH_mark after a write access: replace the buffer's bytes and
    /// flag it dirty. (The harness works at whole-page granularity;
    /// the engine's in-place mutation collapses to the same thing.)
    pub fn mark(&mut self, page: u32, bytes: Vec<u8>) {
        assert!(self.order_only || bytes.len() == self.page_size, "a page is a page");
        self.fetch(page);
        let b = self.buffers.get_mut(&page).expect("just fetched");
        b.data = bytes;
        b.dirty = true;
    }

    /// CCH_precedence / check_precedence: `first` must reach disk
    /// before `window` ("given a window accessed for write and a page
    /// number, establish a precedence relationship such that the
    /// specified page will always be written before the page
    /// associated with the window"). If `window` already precedes
    /// `first` transitively, the edge would close a cycle - the engine
    /// breaks the tie by WRITING the window page immediately instead
    /// of creating the relationship, and so does this.
    pub fn precedence(&mut self, window: u32, first: u32) {
        if window == first {
            return;
        }
        // already recorded, or `first` is not even dirty - nothing to
        // order (clear_precedence drops edges as pages clean up)
        if !self.buffers.get(&first).map(|b| b.dirty).unwrap_or(false) {
            return;
        }
        if self.higher.get(&window).is_some_and(|s| s.contains(&first)) {
            return;
        }
        if self.related(first, window, RELATED_LIMIT) {
            // window transitively precedes first: adding the edge
            // would deadlock the graph - write window NOW
            self.write_buffer(window);
            return;
        }
        self.higher.entry(window).or_default().insert(first);
        self.lower.entry(first).or_default().insert(window);
    }

    /// `related()`: is `to` reachable from `from` along the
    /// must-write-first edges? Bounded depth-first search; past the
    /// limit, assume it is (and let the caller force the write).
    fn related(&self, from: u32, to: u32, mut budget: usize) -> bool {
        let mut stack = vec![from];
        let mut seen = BTreeSet::new();
        while let Some(p) = stack.pop() {
            if budget == 0 {
                return true;
            }
            budget -= 1;
            if p == to {
                return true;
            }
            if !seen.insert(p) {
                continue;
            }
            if let Some(next) = self.higher.get(&p) {
                stack.extend(next.iter().copied());
            }
        }
        false
    }

    /// write_buffer: before this page's own bytes go to disk, drain
    /// its higher-precedence queue - recursively writing every page
    /// that must precede it - then write the page itself. This is what
    /// makes the graph load-bearing rather than advisory: whichever
    /// path flushes a page first is forced through the same order,
    /// because the order lives on the buffer, not in the caller.
    pub fn write_buffer(&mut self, page: u32) {
        loop {
            let Some(&first) = self.higher.get(&page).and_then(|s| s.iter().next())
            else {
                break;
            };
            self.write_buffer(first);
        }
        if self.buffers.get(&page).map(|b| b.dirty).unwrap_or(false) {
            self.write_page(page);
        }
    }

    /// The physical write: buffer bytes into the image (extending the
    /// file exactly as far as this page requires - how a real disk
    /// file grows mid-sequence), dirty flag off, edges cleared.
    fn write_page(&mut self, page: u32) {
        let ps = self.page_size;
        let start = page as usize * ps;
        let b = self.buffers.get_mut(&page).expect("writing an unfetched page");
        if !self.order_only {
            if self.image.len() < start + ps {
                self.image.resize(start + ps, 0);
            }
            self.image[start..start + ps].copy_from_slice(&b.data);
        }
        b.dirty = false;
        self.writes.push(page);
        self.clear_precedence(page);
    }

    /// clear_precedence: the page is on disk - every edge that named
    /// it as "must go first" is satisfied and comes down.
    fn clear_precedence(&mut self, page: u32) {
        if let Some(lows) = self.lower.remove(&page) {
            for low in lows {
                if let Some(s) = self.higher.get_mut(&low) {
                    s.remove(&page);
                    if s.is_empty() {
                        self.higher.remove(&low);
                    }
                }
            }
        }
    }

    /// CCH_flush: write every dirty buffer, lowest page number first -
    /// each write draining its own precedence chain ahead of itself.
    pub fn flush(&mut self) {
        let dirty: Vec<u32> = self
            .buffers
            .iter()
            .filter(|(_, b)| b.dirty)
            .map(|(p, _)| *p)
            .collect();
        for p in dirty {
            self.write_buffer(p);
        }
    }

    /// The physical write order the flush produced.
    pub fn write_order(&self) -> &[u32] {
        &self.writes
    }

    pub fn into_image(self) -> Vec<u8> {
        self.image
    }
}

// ------------------------------------------------------ the harness

/// The pages on which `before` and `after` differ (after may be
/// longer - freshly allocated pages diff against zeros).
pub fn changed_pages(before: &[u8], after: &[u8], page_size: usize) -> Vec<u32> {
    let pages = after.len().div_ceil(page_size);
    let mut out = Vec::new();
    for p in 0..pages {
        let start = p * page_size;
        let a = after.get(start..(start + page_size).min(after.len())).unwrap_or(&[]);
        let b = before
            .get(start..(start + page_size).min(before.len()))
            .unwrap_or(&[]);
        let same = a.len() == b.len() && a == b
            || (b.is_empty() && a.iter().all(|&x| x == 0));
        if !same {
            out.push(p as u32);
        }
    }
    out
}

/// A page's type byte (`pag_type` at offset 0).
pub fn page_type(image: &[u8], page_size: usize, page: u32) -> u8 {
    image
        .get(page as usize * page_size)
        .copied()
        .unwrap_or(0)
}

/// Build the careful-write plan for a before→after file transition:
/// mark every changed page, then establish the precedence edges the
/// engine's call sites would have established while making the same
/// change, and flush. Each rule mirrors a documented call-site
/// invariant (careful-writes-and-crash-safety.md, "what gets ordered,
/// concretely"):
///
///  - a fresh or changed DATA page precedes the POINTER page that
///    names it (dpm.epp: never point into space)
///  - a changed B-TREE page precedes the INDEX-ROOT page (btr.cpp:
///    "so that the root page doesn't point into space")
///  - a changed BLOB page precedes the DATA pages whose records
///    reference it
///  - the HEADER page (transaction high-water) precedes every page
///    that names a transaction (CCH_tra_precedence's invariant)
///  - the TIP write goes LAST: the commit flip is the atomic
///    visibility switch, and TRA_set_state forces it only after the
///    work it commits is on disk
///
/// PIP placement is the engine's deallocation chain read backwards
/// (dpm.epp: "pip → pp → deallocated page → prior_page" is the
/// must-be-written-AFTER order for freeing): for ALLOCATION the
/// inverse holds - the fresh page's content and the pointer to it are
/// written before the PIP bit is (an interrupted sequence leaks
/// nothing and frees nothing early).
pub fn careful_plan(before: &[u8], after: &[u8], page_size: usize) -> Cache {
    let changed = changed_pages(before, after, page_size);
    let cache = Cache::attach(before.to_vec(), page_size);
    build_plan(
        cache,
        &changed,
        page_size,
        |p| page_type(after, page_size, p),
        |p| {
            let start = p as usize * page_size;
            after
                .get(start..(start + page_size).min(after.len()))
                .unwrap_or(&[])
                .to_vec()
        },
    )
}

/// [`careful_plan`] given a changed set found by ARC IDENTITY. The
/// per-page-fetch flush compares the work image's page `Arc`s against the
/// on-disk baseline's - O(pages), not a whole-file byte diff - and hands
/// the set here. The precedence graph and the write order are identical
/// to [`careful_plan`]'s; only how the changed set was found differs.
///
/// A write always copies its page out ([`fire_crab_ods::Image::page_mut`]
/// is copy-on-write), so a written page has a new `Arc` and is caught. A
/// page written back to the bytes it already held is caught too - the
/// set is a SUPERSET of the byte diff - and re-writing an unchanged page
/// leaves the file identical, so it costs a page write and nothing else.
pub fn careful_plan_paged(after: &fire_crab_ods::Image, changed: &[u32]) -> Cache {
    let page_size = after.page_size();
    // the write order needs the precedence rules, not the base image, so
    // this Cache holds no bytes at all; the flush reads each page's from
    // `after` directly.
    let mut cache = Cache::order_only(page_size);
    cache.writes = drain_by_type(changed, |p| after.page(p).and_then(|b| b.first().copied()).unwrap_or(0));
    cache
}

/// The pages of these TYPES a page of type `t` waits for - [build_plan]'s
/// edges, which join every changed page of one type to every changed page
/// of another, read as rules between the types: the header before any
/// other page, a blob before the data page holding its id, a data page
/// before the B-tree page, PIP and pointer page that name it, a B-tree
/// page before its root, a PIP before the pointer page. The TIP waits for
/// every other type ([drain_by_type]).
fn waits_for(t: u8) -> &'static [u8] {
    match t {
        1 => &[],
        2 => &[1, 5],    // PIP: the data it allocates
        4 => &[1, 5, 2], // pointer: the data it names, the PIP bits
        5 => &[1, 8],    // data: the blobs it names
        6 => &[1, 7],    // root: its B-tree pages
        7 => &[1, 5],    // B-tree: the records its entries name
        _ => &[1],
    }
}

/// [build_plan]'s flush without its graph: the same recursive drain (each
/// dirty page in page order, after the lowest-numbered dirty page it waits
/// for, recursively), with the waits read off the page TYPES instead of
/// one edge per pair of pages. [build_plan] builds those edges - every
/// pointer page with every data page, every B-tree page with every data
/// page - and searches up to [RELATED_LIMIT] steps before each: a sweep
/// changing ~30,000 pages (six wide indexes, 10,000 rows deleted) spent
/// 68 s and ~1.6 GB there (measured, core_4135's workload). And past the
/// search budget `precedence` writes the window AT ONCE, which for the TIP
/// rule let the commit flip go out before pages joined to it later. Where
/// the budget never runs out the two orders are the same
/// (`the_order_alone_is_the_order_with_the_bytes`); here there is none.
fn drain_by_type(changed: &[u32], type_of: impl Fn(u32) -> u8) -> Vec<u32> {
    let mut dirty_of: BTreeMap<u8, BTreeSet<u32>> = BTreeMap::new();
    let mut type_at: BTreeMap<u32, u8> = BTreeMap::new();
    for &p in changed {
        let t = type_of(p);
        dirty_of.entry(t).or_default().insert(p);
        type_at.insert(p, t);
    }
    let others_than_tip: Vec<u8> = dirty_of.keys().copied().filter(|x| *x != 3).collect();
    // the lowest-numbered dirty page a page of type `t` waits for
    let next_wait = |dirty_of: &BTreeMap<u8, BTreeSet<u32>>, t: u8| -> Option<u32> {
        let waits: &[u8] = if t == 3 { &others_than_tip } else { waits_for(t) };
        waits.iter().filter_map(|w| dirty_of.get(w).and_then(|s| s.first().copied())).min()
    };
    let mut out = Vec::with_capacity(type_at.len());
    let pages: Vec<u32> = type_at.keys().copied().collect();
    for p in pages {
        // the recursion as an explicit stack: the page on top is written
        // once nothing it waits for is dirty
        let mut stack = vec![p];
        while let Some(&top) = stack.last() {
            let t = type_at[&top];
            if !dirty_of.get(&t).is_some_and(|s| s.contains(&top)) {
                stack.pop();
                continue;
            }
            match next_wait(&dirty_of, t) {
                Some(w) => stack.push(w),
                None => {
                    if let Some(s) = dirty_of.get_mut(&t) {
                        s.remove(&top);
                    }
                    out.push(top);
                    stack.pop();
                }
            }
        }
    }
    out
}

/// A careful write order split into LEVELS whose pages wait for none of
/// their own level - the batches a Forced Writes flush can sync once each.
///
/// [drain_by_type] writes a page of type `t` only once no dirty page of a
/// type it waits for is left, so the rules are between TYPES: a type's
/// level is one past the highest level of the types it waits for that
/// are present, the TIP one past every other. Every page of a level then
/// follows every page it waits for, wherever it sat in the drain, and the
/// pages inside a level are free among themselves: any subset of a level
/// on top of the levels before it is the prefix of an order that keeps
/// every rule - which is what a crash between syncs can leave. Each level
/// keeps the order's own sequence.
pub fn write_levels(order: &[u32], type_of: impl Fn(u32) -> u8) -> Vec<Vec<u32>> {
    let types: Vec<u8> = order.iter().map(|p| type_of(*p)).collect();
    let present: BTreeSet<u8> = types.iter().copied().collect();
    let mut level: BTreeMap<u8, usize> = BTreeMap::new();
    // the rules have no cycle: settle the levels by repeated passes
    loop {
        let mut moved = false;
        for &t in &present {
            if t == 3 {
                continue;
            }
            let l = waits_for(t).iter().filter(|w| present.contains(w) && **w != t).map(|w| level.get(w).map_or(1, |l| l + 1)).max().unwrap_or(0);
            if level.get(&t) != Some(&l) {
                level.insert(t, l);
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    if present.contains(&3) {
        let l = level.values().map(|l| l + 1).max().unwrap_or(0);
        level.insert(3, l);
    }
    let top = level.values().copied().max().unwrap_or(0);
    let mut out: Vec<Vec<u32>> = vec![Vec::new(); top + 1];
    for (p, t) in order.iter().zip(&types) {
        out[level[t]].push(*p);
    }
    out.retain(|l| !l.is_empty());
    out
}

/// The careful-write precedence graph, built from the changed pages and
/// their TYPES (not their bytes). Shared by [`careful_plan`] and
/// [`careful_plan_paged`]: `type_of` gives a page's `pag_type`, and
/// `page_bytes` its `page_size` bytes.
fn build_plan(
    mut cache: Cache,
    changed: &[u32],
    page_size: usize,
    type_of: impl Fn(u32) -> u8,
    page_bytes: impl Fn(u32) -> Vec<u8>,
) -> Cache {
    let mut by_type: BTreeMap<u8, Vec<u32>> = BTreeMap::new();
    for &p in changed {
        let mut page = page_bytes(p);
        if !cache.order_only {
            page.resize(page_size, 0);
        }
        cache.mark(p, page);
        by_type.entry(type_of(p)).or_default().push(p);
    }
    let of = |t: u8, m: &BTreeMap<u8, Vec<u32>>| m.get(&t).cloned().unwrap_or_default();
    let header = of(1, &by_type);
    let pip = of(2, &by_type);
    let tip = of(3, &by_type);
    let pointer = of(4, &by_type);
    let data = of(5, &by_type);
    let root = of(6, &by_type);
    let btree = of(7, &by_type);
    let blob = of(8, &by_type);
    // content before reference
    for &pp in &pointer {
        for &d in &data {
            cache.precedence(pp, d);
        }
    }
    for &r in &root {
        for &b in &btree {
            cache.precedence(r, b);
        }
    }
    // an index entry names a record NUMBER: the data page holding
    // the record precedes the btree page holding the entry (the
    // slice-1 matrix passed this by page-number luck; the edge makes
    // it law)
    for &b in &btree {
        for &d in &data {
            cache.precedence(b, d);
        }
    }
    for &d in &data {
        for &b in &blob {
            cache.precedence(d, b);
        }
    }
    // allocation bits between the content and the pointer: the PIP
    // bit goes out after the page it allocates exists (an interrupted
    // sequence leaks nothing) but BEFORE the pointer that names the
    // page - gfix itself proved the pointer half: a pointer-page
    // prefix written ahead of its PIP validated with page errors
    for &ip in &pip {
        for &d in &data {
            cache.precedence(ip, d);
        }
    }
    for &pp in &pointer {
        for &ip in &pip {
            cache.precedence(pp, ip);
        }
    }
    // the header's transaction high-water before any page naming one
    for &h in &header {
        for &p in changed {
            if type_of(p) != 1 {
                cache.precedence(p, h);
            }
        }
    }
    // the commit flip last
    for &t in &tip {
        for &p in changed {
            if type_of(p) != 3 {
                cache.precedence(t, p);
            }
        }
    }
    cache.flush();
    cache
}

/// The file as it exists after the first `k` writes of `order` - the
/// crash prefix the harness validates. The image grows exactly as far
/// as the written pages require, like a real file mid-sequence.
pub fn crash_prefix(
    before: &[u8],
    after: &[u8],
    page_size: usize,
    order: &[u32],
    k: usize,
) -> Vec<u8> {
    let mut out = before.to_vec();
    for &p in &order[..k] {
        let start = p as usize * page_size;
        if out.len() < start + page_size {
            out.resize(start + page_size, 0);
        }
        let src = &after[start..(start + page_size).min(after.len())];
        out[start..start + src.len()].copy_from_slice(src);
        for b in out[start + src.len()..start + page_size].iter_mut() {
            *b = 0;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache_with(pages: &[u32]) -> Cache {
        let ps = 32;
        let mut c = Cache::attach(vec![0u8; ps * 8], ps);
        for &p in pages {
            c.mark(p, vec![p as u8 + 1; ps]);
        }
        c
    }

    #[test]
    fn the_order_alone_is_the_order_with_the_bytes() {
        // every page type the graph knows, in mixes of up to 40 pages
        let ps = 1024;
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        for round in 0..400 {
            let n = 4 + next(37) as usize;
            let mut after = vec![0u8; n * ps];
            for p in 0..n {
                after[p * ps] = if p == 0 { 1 } else { 2 + next(8) as u8 };
                after[p * ps + 100] = 1; // so that it differs when changed
            }
            let mut before = after.clone();
            for p in 0..n {
                if next(3) > 0 {
                    before[p * ps + 100] = 0;
                }
            }
            let changed = changed_pages(&before, &after, ps);
            let whole = careful_plan(&before, &after, ps);
            let img = fire_crab_ods::Image::from_bytes(&after, ps);
            let order = careful_plan_paged(&img, &changed);
            assert_eq!(order.write_order(), whole.write_order(), "round {round}");
            assert_eq!(order.write_order().len() >= changed.len(), true);
            assert!(order.into_image().is_empty());
            assert_eq!(whole.into_image(), after);
        }
    }

    #[test]
    fn the_levels_keep_every_rule_inside_and_between() {
        // the large flush's mix: every rule holds BETWEEN levels (a page's
        // wait types sit in strictly earlier ones), none INSIDE a level,
        // the TIP alone at the end, each page once and in its order
        let ps = 64;
        let n = 30_000usize;
        let kind = |p: usize| -> u8 {
            match p {
                0 => 1,
                1 => 2,
                2 => 3,
                _ if p % 97 == 0 => 4,
                _ if p % 89 == 0 => 6,
                _ if p % 61 == 0 => 9,
                _ if p % 7 == 0 => 8,
                _ if p % 2 == 0 => 7,
                _ => 5,
            }
        };
        let mut after = vec![0u8; n * ps];
        for p in 0..n {
            after[p * ps] = kind(p);
        }
        let img = fire_crab_ods::Image::from_bytes(&after, ps);
        let changed: Vec<u32> = (0..n as u32).collect();
        let order = careful_plan_paged(&img, &changed).write_order().to_vec();
        let levels = write_levels(&order, |p| kind(p as usize));
        assert_eq!(levels.iter().map(Vec::len).sum::<usize>(), n);
        let lv = |t: u8| levels.iter().position(|l| l.iter().any(|p| kind(*p as usize) == t)).unwrap();
        for (i, l) in levels.iter().enumerate() {
            for p in l {
                let t = kind(*p as usize);
                assert_eq!(lv(t), i, "type {t} split over levels");
                for w in waits_for(t) {
                    assert!(lv(*w) < i, "type {t} beside or before type {w}");
                }
            }
            // each level in the order's own sequence
            let at: Vec<usize> = l.iter().map(|p| order.iter().position(|q| q == p).unwrap()).collect();
            assert!(at.windows(2).all(|w| w[0] < w[1]));
            if i + 1 < levels.len() {
                assert!(l.iter().all(|p| kind(*p as usize) != 3), "the TIP before the last level");
            }
        }
        assert_eq!(levels.last().unwrap(), &vec![2u32]);
        // the header alone first; six levels in all, not a sync per page
        assert_eq!(levels[0], vec![0u32]);
        assert!(levels.len() <= 7, "{}", levels.len());
        // and a flush of data pages alone is one level
        assert_eq!(write_levels(&[5, 9, 12], |_| 5), vec![vec![5, 9, 12]]);
        assert!(write_levels(&[], |_| 5).is_empty());
    }

    #[test]
    fn a_large_flush_keeps_every_rule_and_the_tip_last() {
        // ~30,000 pages, the mix of a sweep over six wide indexes: the
        // graph took 68 s and ~1.6 GB on this; every rule holds, the TIP
        // goes out last, each page once
        let ps = 64;
        let n = 30_000usize;
        let kind = |p: usize| -> u8 {
            match p {
                0 => 1,
                1 => 2,
                2 => 3,
                _ if p % 97 == 0 => 4,
                _ if p % 89 == 0 => 6,
                _ if p % 7 == 0 => 8,
                _ if p % 2 == 0 => 7,
                _ => 5,
            }
        };
        let mut after = vec![0u8; n * ps];
        for p in 0..n {
            after[p * ps] = kind(p);
        }
        let img = fire_crab_ods::Image::from_bytes(&after, ps);
        let changed: Vec<u32> = (0..n as u32).collect();
        let t0 = std::time::Instant::now();
        let order = careful_plan_paged(&img, &changed).write_order().to_vec();
        assert!(t0.elapsed().as_secs() < 5, "{:?}", t0.elapsed());
        assert_eq!(order.len(), n);
        let mut at = vec![usize::MAX; n];
        for (i, p) in order.iter().enumerate() {
            assert_eq!(at[*p as usize], usize::MAX, "page {p} written twice");
            at[*p as usize] = i;
        }
        let last_of = |t: u8| (0..n).filter(|p| kind(*p) == t).map(|p| at[p]).max().unwrap();
        let first_of = |t: u8| (0..n).filter(|p| kind(*p) == t).map(|p| at[p]).min().unwrap();
        for (later, earlier) in [(4u8, 5u8), (4, 2), (2, 5), (7, 5), (6, 7), (5, 8)] {
            assert!(first_of(later) > last_of(earlier), "type {later} before type {earlier}");
        }
        for t in [2u8, 4, 5, 6, 7, 8] {
            assert!(first_of(t) > at[0], "type {t} before the header");
        }
        assert_eq!(order.last(), Some(&2), "the TIP last");
    }

    #[test]
    fn flush_respects_precedence_chains() {
        let mut c = cache_with(&[1, 2, 3]);
        // 3 before 2 before 1 - the flush starts at page 1 and the
        // recursive drain must invert it
        c.precedence(1, 2);
        c.precedence(2, 3);
        c.flush();
        assert_eq!(c.write_order(), &[3, 2, 1]);
    }

    #[test]
    fn cycle_breaks_by_writing_the_window_now() {
        let mut c = cache_with(&[1, 2]);
        c.precedence(1, 2); // 2 first
        c.precedence(2, 1); // would close the cycle -> writes 2 NOW
        assert_eq!(c.write_order(), &[2]);
        c.flush();
        assert_eq!(c.write_order(), &[2, 1]);
    }

    #[test]
    fn clean_pages_impose_no_order() {
        let mut c = cache_with(&[1]);
        c.fetch(5); // fetched, never marked
        c.precedence(1, 5); // 5 is clean - no edge
        c.flush();
        assert_eq!(c.write_order(), &[1]);
    }

    #[test]
    fn crash_prefixes_grow_the_file_like_a_disk() {
        let ps = 32;
        let before = vec![1u8; ps * 2];
        let mut after = vec![1u8; ps * 2];
        after.extend(vec![7u8; ps]); // a freshly allocated page 2
        let order = [2u32];
        let p0 = crash_prefix(&before, &after, ps, &order, 0);
        assert_eq!(p0.len(), ps * 2); // untouched: no growth
        let p1 = crash_prefix(&before, &after, ps, &order, 1);
        assert_eq!(p1.len(), ps * 3);
        assert_eq!(&p1[ps * 2..], &[7u8; 32]);
    }
}
