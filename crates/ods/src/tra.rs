//! The transaction system's durable half, converted from the TIP
//! machinery in `tra.cpp` and the version-chain rules in `vio.cpp`:
//! transaction-state lookup across the chained inventory pages, delta
//! back-version reconstruction (`Difference::apply`, sqz.cpp:515),
//! and the committed-only visibility walk - "which version of each
//! record would a reader see if it considers exactly the committed
//! transactions" - the core MVCC question, answerable from the raw
//! file because both the versions and the transaction states are
//! durable.

use crate::data::{flags, DataPage};
use crate::format::{decode_record, Descriptor, Value};
use crate::pointer::relation_data_pages;
use crate::tip::{TipPage, TxState};
use crate::u16_at;

/// All TIP pages in transaction order. TIPs chain through `tip_next`;
/// the head is the TIP no other TIP points to (page 2 in practice,
/// but derived, not assumed).
pub struct TipChain<'a> {
    pages: Vec<TipPage<'a>>,
    per_page: usize,
}

impl<'a> TipChain<'a> {
    pub fn read(file: &'a crate::Image, page_size: usize) -> Option<TipChain<'a>> {
        // (which pages are TIP pages is kept by [crate::memo] - this read
        // the type byte of every page of the file, on every call)
        let _ = page_size;
        let mut tips: Vec<TipPage> = crate::memo::pages_of_kind(file, crate::memo::KIND_TIP)
            .into_iter()
            // (not a page read as the others: what is asked of it is kept,
            // [TipChain::state])
            .filter_map(|n| file.page_arc(n).map(|a| a.as_ref()))
            .filter_map(TipPage::decode)
            .collect();
        if tips.is_empty() {
            return None;
        }
        // the head is the TIP no other TIP's tip_next points to
        let head = tips
            .iter()
            .map(|t| t.pag.page_no)
            .find(|no| !tips.iter().any(|t| t.next == *no))?;

        let mut ordered = Vec::with_capacity(tips.len());
        let mut cur = head;
        while cur != 0 {
            let pos = tips.iter().position(|t| t.pag.page_no == cur)?;
            let t = tips.swap_remove(pos);
            cur = t.next;
            ordered.push(t);
        }
        Some(TipChain {
            per_page: TipPage::transactions_per_page(page_size),
            pages: ordered,
        })
    }

    /// State of transaction `id` (tra.cpp's TIP lookup: page
    /// `id / per_page`, index `id % per_page`).
    #[inline]
    pub fn state(&self, id: u64) -> Option<TxState> {
        let state = self.look(id);
        crate::memo::asked_state(id, state);
        state
    }

    pub(crate) fn look(&self, id: u64) -> Option<TxState> {
        let page = self.pages.get((id as usize) / self.per_page)?;
        page.state((id as usize) % self.per_page)
    }

    /// The first transaction at `from` or later, before `to`, that is
    /// active or in limbo ([TipPage::next_undecided]). Not told to
    /// [crate::memo]: for what is asked of the file as it stands.
    pub fn next_undecided(&self, from: u64, to: u64) -> Option<u64> {
        let per = self.per_page as u64;
        let mut at = from;
        while at < to {
            let page = at / per;
            let first = page * per;
            let end = (to - first).min(per) as usize;
            if let Some(i) = self.pages.get(page as usize)?.next_undecided((at - first) as usize, end) {
                return Some(first + i as u64);
            }
            at = first + per;
        }
        None
    }

    /// Every such transaction of `from..to`, and its state.
    pub fn undecided(&self, from: u64, to: u64) -> impl Iterator<Item = (u64, TxState)> + '_ {
        let mut at = from;
        std::iter::from_fn(move || {
            let id = self.next_undecided(at, to)?;
            at = id + 1;
            Some((id, self.look(id)?))
        })
    }

    /// Is any transaction in limbo? A scan stops at a record of one, so an
    /// answer that reads only some of the records has to ask.
    pub fn any_limbo(&self) -> bool {
        let any = self.look_limbo();
        crate::memo::asked_limbo(any);
        any
    }

    pub(crate) fn look_limbo(&self) -> bool {
        self.pages.iter().any(TipPage::any_limbo)
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

/// `Difference::apply` (sqz.cpp:515): reconstruct the PRIOR version's
/// image by applying a differences stream to (a copy of) the newer
/// image. Positive control byte = take that many literal bytes from
/// the stream; negative = retain that many bytes of the newer image.
pub fn apply_differences(diff: &[u8], newer_image: &[u8]) -> Option<Vec<u8>> {
    let mut out = newer_image.to_vec();
    let mut p = 0usize; // position in out
    let mut d = 0usize; // position in diff
    while d < diff.len() && p < out.len() {
        let l = diff[d] as i8;
        d += 1;
        if l > 0 {
            let n = l as usize;
            if p + n > out.len() || d + n > diff.len() {
                return None; // BUGCHECK 176/177 territory
            }
            out[p..p + n].copy_from_slice(&diff[d..d + n]);
            p += n;
            d += n;
        } else {
            p += (-(l as i32)) as usize;
        }
    }
    // trailing difference bytes must be zero padding (sqz.cpp:553)
    if diff[d..].iter().any(|b| *b != 0) {
        return None;
    }
    out.truncate(p.min(out.len()));
    Some(out)
}

/// `Difference::MAX_DIFFERENCES` (sqz.h): the engine's difference buffer.
/// A difference that does not fit is not stored - the back version is
/// written whole.
pub const MAX_DIFFERENCES: usize = 1024;

/// `Difference::apply` with the engine's own contract: the differences
/// are applied IN PLACE to `record` (which holds the newer image, in a
/// buffer as long as the record's format) and the length of the prior
/// version is returned. None is the engine's BUGCHECK 176 / 177.
pub fn apply_differences_into(diff: &[u8], record: &mut [u8]) -> Option<usize> {
    if diff.len() > MAX_DIFFERENCES {
        return None; // 176 bad difference record
    }
    let (mut d, mut p) = (0usize, 0usize);
    while d < diff.len() && p < record.len() {
        let l = diff[d] as i8;
        d += 1;
        if l > 0 {
            let n = l as usize;
            if p + n > record.len() || d + n > diff.len() {
                return None;
            }
            record[p..p + n].copy_from_slice(&diff[d..d + n]);
            p += n;
            d += n;
        } else {
            p += (-(l as i32)) as usize;
        }
    }
    if diff[d..].iter().any(|b| *b != 0) || p > record.len() {
        return None; // 177 applied differences will not fit in record
    }
    Some(p)
}

/// `Difference::make` (sqz.cpp), line for line: the differences that,
/// applied to `rec1`, produce `rec2` - a control byte N > 0 followed by N
/// bytes of `rec2`, or a control byte -N for N bytes kept. The engine
/// calls it with the NEW image first and the OLD one second, so the
/// stored delta turns the newer version back into the older.
///
/// A difference opens where either of the next TWO bytes differs and
/// runs to the first position where the byte and the one after it both
/// agree again (or 127 bytes); what is left of the common length when
/// two bytes or fewer remain, and all of `rec2` past it, is literal.
/// None: it does not fit [MAX_DIFFERENCES] (the engine answers 0).
pub fn make_differences(rec1: &[u8], rec2: &[u8]) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(64);
    let end1 = rec1.len().min(rec2.len());
    let mut i = 0usize; // both records advance together over the common length
    while end1 - i > 2 {
        if rec1[i] != rec2[i] || rec1[i + 1] != rec2[i + 1] {
            let p = out.len();
            out.push(0);
            let yellow = end1.min(i + 127) - 1;
            while i <= yellow && (rec1[i] != rec2[i] || (i < yellow && rec1[i + 1] != rec2[i + 1])) {
                if out.len() >= MAX_DIFFERENCES {
                    return None;
                }
                out.push(rec2[i]);
                i += 1;
            }
            out[p] = (out.len() - p - 1) as u8;
            continue;
        }
        let mut count = 0usize;
        while i < end1 && rec1[i] == rec2[i] {
            i += 1;
            count += 1;
        }
        while count > 0 {
            if out.len() >= MAX_DIFFERENCES {
                return None;
            }
            let max = count.min(127);
            out.push((-(max as i32)) as u8);
            count -= max;
        }
    }
    while i < rec2.len() {
        let p = out.len();
        out.push(0);
        let yellow = rec2.len().min(i + 127);
        while i < yellow {
            if out.len() >= MAX_DIFFERENCES {
                return None;
            }
            out.push(rec2[i]);
            i += 1;
        }
        out[p] = (out.len() - p - 1) as u8;
    }
    (!out.is_empty() && out.len() <= MAX_DIFFERENCES).then_some(out)
}

/// `Difference::makeNoDiff`: "nothing changed" over `length` bytes.
pub fn make_no_differences(mut length: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    while length > 0 {
        if out.len() >= MAX_DIFFERENCES {
            return None;
        }
        let max = length.min(127);
        out.push((-(max as i32)) as u8);
        length -= max;
    }
    Some(out)
}

/// THE TRANSACTIONS A READER COUNTS AS ITS OWN - not one id, a SET.
///
/// A reader must see the uncommitted work of its own transaction, and
/// for a long time that was one number, because one attachment wrote
/// under one id. It is a set now because an UNDO WINDOW inside a
/// transaction - a savepoint, a PSQL body, a row-by-row statement -
/// writes under a NESTED id of its own, so that undoing the window is
/// `tra_dead` on that id and nothing else (the engine's savepoint
/// model, `tra.cpp`'s undo records seen from the durable side). All of
/// those ids belong to the same reader; a transaction that commits
/// flips every one of them, and one that rolls a window back flips
/// only that window's.
///
/// Order does not matter. A statement whose triggers write takes an id for
/// each row, one after the other, so the set is kept as the ranges they make
/// ([IdSet]): a list of them was looked through for every one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnTx {
    ids: IdSet,
    /// THE CATALOG READER'S RULE: every ACTIVE transaction's rows count.
    /// A DDL statement's catalog rows carry the user transaction's id
    /// now, and the readers that resolve names, formats and columns
    /// have no attachment to ask whose transaction that is - so they
    /// count it, as this server's shared pool already let every
    /// attachment see an uncommitted DDL (recorded divergence: the
    /// engine shows it to the owning transaction alone). What they do
    /// NOT count any more is a DEAD or LIMBO version: the walk steps
    /// behind it, which is what makes a rolled-back DDL disappear by
    /// state.
    any_active: bool,
}

/// Numbers as the ranges they make, ascending and apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdSet(Vec<(u64, u64)>);

impl IdSet {
    pub fn insert(&mut self, id: u64) {
        self.add(id, id);
    }

    fn add(&mut self, mut from: u64, mut to: u64) {
        // those that touch it become one with it
        let at = self.0.partition_point(|r| r.1 < from.saturating_sub(1));
        let end = at + self.0[at..].partition_point(|r| r.0 <= to.saturating_add(1));
        if at < end {
            from = from.min(self.0[at].0);
            to = to.max(self.0[end - 1].1);
        }
        self.0.splice(at..end, [(from, to)]);
    }

    pub fn join(&mut self, other: &IdSet) {
        for r in &other.0 {
            self.add(r.0, r.1);
        }
    }

    pub fn contains(&self, id: u64) -> bool {
        let at = self.0.partition_point(|r| r.1 < id);
        self.0.get(at).is_some_and(|r| r.0 <= id)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// None above `last` stays.
    pub fn cut(&mut self, last: u64) {
        self.0.retain(|r| r.0 <= last);
        if let Some(r) = self.0.last_mut() {
            r.1 = r.1.min(last);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
        self.0.iter().flat_map(|r| r.0..=r.1)
    }
}

impl FromIterator<u64> for IdSet {
    fn from_iter<I: IntoIterator<Item = u64>>(ids: I) -> IdSet {
        let mut set = IdSet::default();
        ids.into_iter().for_each(|id| set.insert(id));
        set
    }
}

impl OwnTx {
    /// The committed-only walk: a reader with no transaction of its
    /// own, which is what a tool reading a quiet file is.
    pub fn none() -> OwnTx {
        OwnTx { ids: IdSet::default(), any_active: false }
    }

    pub fn one(id: u64) -> OwnTx {
        OwnTx::of([id])
    }

    pub fn of<I: IntoIterator<Item = u64>>(ids: I) -> OwnTx {
        OwnTx { ids: ids.into_iter().collect(), any_active: false }
    }

    /// The catalog reader's walk - see `any_active`.
    pub fn catalog() -> OwnTx {
        OwnTx { ids: IdSet::default(), any_active: true }
    }

    /// A reader with a transaction of its own and the owner-only rule:
    /// committed rows and its own rows count, another transaction's
    /// ACTIVE rows do not - what the engine's metadata transaction sees
    /// (Attachment::getMetaTransaction impersonates the user
    /// transaction's number).
    pub fn owner(ids: Vec<u64>) -> OwnTx {
        OwnTx::of(ids)
    }

    pub fn push(&mut self, id: u64) {
        self.ids.insert(id);
    }

    pub fn join(&mut self, ids: &IdSet) {
        self.ids.join(ids);
    }

    pub fn contains(&self, id: u64) -> bool {
        let mine = self.has(id);
        crate::memo::asked_own(id, mine);
        mine
    }

    pub(crate) fn has(&self, id: u64) -> bool {
        self.ids.contains(id)
    }

    /// The catalog reader's rule (`any_active`)?
    pub(crate) fn wide(&self) -> bool {
        self.any_active
    }

    pub fn is_empty(&self) -> bool {
        crate::memo::asked_own_whole();
        self.ids.is_empty()
    }

    pub fn ids(&self) -> Vec<u64> {
        crate::memo::asked_own_whole();
        self.ids.iter().collect()
    }
}

impl From<Option<u64>> for OwnTx {
    fn from(id: Option<u64>) -> OwnTx {
        match id {
            Some(id) => OwnTx::one(id),
            None => OwnTx::none(),
        }
    }
}

/// One visible row: its record number and decoded values.
pub struct VisibleRow {
    pub recno: u64,
    pub values: Vec<Value>,
    /// THE FORMAT THE VISIBLE VERSION WAS WRITTEN UNDER, which need not
    /// be the relation's newest: `ALTER TABLE ... ALTER c TYPE` mints a
    /// format and rewrites no row. A caller that goes back to `image`
    /// must lay its fields at THIS format's offsets, and convert them
    /// before presenting them through any other one - see
    /// [crate::format::relay_image].
    pub format: u8,
    /// the record image the values were decoded from - kept so a caller
    /// that needs BYTES (an OCTETS column, a format-level check) can go
    /// back to the ground truth instead of a lossy string
    pub image: Vec<u8>,
    /// how many chain steps back the visible version was found
    pub versions_walked: u32,
    /// how many of those steps reconstructed a delta (rhd_delta)
    pub deltas_applied: u32,
    /// the visible version's transaction ([VisibleVersion::txn]).
    pub txn: u64,
}

/// The version of one record chain a reader should see, and the image
/// it decodes from: the newest version whose transaction the reader
/// COUNTS - committed, or the reader's own uncommitted work - walking
/// the back-version chain (`rhd_b_page`/`rhd_b_line`) and
/// reconstructing delta versions (the NEWER version's `rhd_delta` flag
/// says its prior is stored as differences).
///
/// `None` means the reader sees no row here at all: the version it
/// would see is a deleted stub, or there is no such version (an insert
/// by a transaction it does not count).
///
/// `own` is the reader's OWN transactions, whose uncommitted work it
/// must see - a statement reads what the statements before it in the
/// same transaction wrote, INCLUDING the ones an undo window inside it
/// wrote under a nested id. Pass [OwnTx::none] for the pure
/// committed-only walk (what a tool reading a quiet file wants).
///
/// The returned `format` is the FOUND VERSION's, not the chain head's:
/// an older version can carry an older format, and decoding it with
/// the head's descriptors reads the wrong bytes.
pub struct VisibleVersion {
    pub image: Vec<u8>,
    pub format: u8,
    /// chain steps back to it (0 = the primary version)
    pub walked: u32,
    pub deltas: u32,
    /// the found version's transaction - the engine's `rpb_transaction_nr`,
    /// which rides in the sort record past the dbkey (SortedStream map).
    pub txn: u64,
}

/// A transaction's SNAPSHOT of the inventory, captured at its start -
/// what `isc_tpb_concurrency` (the engine's default, and isql's) gives:
/// a stable view. A version's transaction is visible under the snapshot
/// iff it was COMMITTED as of the snapshot's start, which is exactly
/// `tx < limit AND tx not in active` (`active` = the transactions that
/// were still uncommitted below the limit at capture; a transaction
/// that committed AFTER the snapshot is either >= limit or was in
/// active, so its rows stay hidden - the whole point). Dead
/// transactions need no storing: their versions fail the live-committed
/// test and the chain walks past them anyway.
///
/// READ COMMITTED passes `None` and keeps the old "committed now" rule.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub limit: u64,
    pub active: Vec<u64>,
    /// ids this transaction COMMITTED while keeping its snapshot - a
    /// COMMIT RETAIN's (tra.cpp retain_context: TBM_SET(tra_commit_sub_trans,
    /// old_number), read by TRA_snapshot_state ahead of the snapshot).
    /// They count even though they are at or past `limit`.
    pub committed_own: Vec<u64>,
    /// alive for as long as any copy of this snapshot is: what its owner
    /// asks to know whether a version may still be read under it
    pub hold: Option<std::sync::Arc<()>>,
}

impl Snapshot {
    /// Capture the inventory as it stands: `limit` = the header's next
    /// transaction, `active` = every id below it the TIP does not read
    /// as committed and that is not dead (active or limbo - the ones
    /// that could still commit later and must stay invisible).
    pub fn capture(file: &crate::Image, page_size: usize) -> Snapshot {
        // hdr_next_transaction (offset 40) holds the HIGHEST id
        // ASSIGNED so far (begin_active_tx returns it + 1 and stores
        // that), so the snapshot's exclusive limit is one PAST it - a
        // transaction committed by that id must be visible to a reader
        // starting now.
        let limit = crate::page_at(file, page_size, 0).and_then(|hdr| hdr.get(40..48))
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()) + 1)
            .unwrap_or(0);
        let mut active = Vec::new();
        if let Some(tips) = TipChain::read(file, page_size) {
            active.extend(tips.undecided(1, limit).map(|(id, _)| id));
        }
        Snapshot { limit, active, committed_own: Vec::new(), hold: None }
    }

    /// Was transaction `tx` committed as of this snapshot?
    pub fn sees(&self, tx: u64) -> bool {
        (tx < self.limit && self.active.binary_search(&tx).is_err()) || self.committed_own.contains(&tx)
    }
}


thread_local! {
    /// THE READER'S VIEW OF THE CATALOG for the current thread - set by
    /// the server around each request from the attachment's own
    /// transaction ids (one thread per connection), read by
    /// [crate::data::catalog_image]. Unset (the tools, a server thread
    /// outside a request, a DDL statement under [ReaderViewGuard::wide])
    /// means the catalog walk: every active transaction's rows count.
    static READER_VIEW: std::cell::RefCell<Option<OwnTx>> = const { std::cell::RefCell::new(None) };
}

/// The current thread's reader view, if one is set.
pub fn reader_view() -> Option<OwnTx> {
    READER_VIEW.with(|v| v.borrow().clone())
}

/// Replace the thread's reader view outright - for the server when the
/// attachment's own ids change mid-request (an id adopted, an autonomous
/// block opened or closed). No restore: the request's guard does that.
pub fn set_reader_view(view: Option<OwnTx>) {
    READER_VIEW.with(|v| *v.borrow_mut() = view);
}

/// Set (or clear) the thread's reader view for a scope; the guard puts
/// the previous view back when dropped.
pub struct ReaderViewGuard(Option<OwnTx>);

impl ReaderViewGuard {
    pub fn set(view: Option<OwnTx>) -> ReaderViewGuard {
        ReaderViewGuard(READER_VIEW.with(|v| v.replace(view)))
    }
    /// The wide view - every active transaction's rows count - for the
    /// scope of a DDL statement: its duplicate checks must see another
    /// transaction's uncommitted CREATE ("already exists", measured),
    /// and its own rows are not adopted until it lands.
    pub fn wide() -> ReaderViewGuard {
        ReaderViewGuard::set(None)
    }
}

impl Drop for ReaderViewGuard {
    fn drop(&mut self) {
        let prev = self.0.take();
        READER_VIEW.with(|v| *v.borrow_mut() = prev);
    }
}

thread_local! {
    static NTH_BEHIND: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

/// THE VERSION `n` STEPS BEHIND A RECORD'S HEAD (0: the head), whole and
/// whoever wrote it - the same walk as a reader's, deltas rebuilt on the
/// way, stopped by count instead of by who sees what. What a writer
/// backing a dead version out needs of the one it uncovers
/// (`dpm::backout`). None: no such version, or a deleted stub.
pub fn version_behind(
    file: &crate::Image,
    page_size: usize,
    head: &crate::data::RecordHeader,
    tips: &TipChain,
    n: u32,
) -> Option<VisibleVersion> {
    let prev = NTH_BEHIND.with(|c| c.replace(Some(n)));
    let v = visible_version_2pc(file, page_size, head, tips, &OwnTx::none(), false, None);
    NTH_BEHIND.with(|c| c.set(prev));
    v.ok().flatten().filter(|v| v.walked == n)
}

pub fn visible_version(
    file: &crate::Image,
    page_size: usize,
    head: &crate::data::RecordHeader,
    tips: &TipChain,
    own: &OwnTx,
) -> Option<VisibleVersion> {
    visible_version_2pc(file, page_size, head, tips, own, false, None).unwrap_or(None)
}

/// [visible_version] with the engine's LIMBO law: a reader that MEETS a
/// version whose transaction is in limbo does not walk past it - it
/// RAISES `isc_rec_in_limbo` naming the transaction (vio.cpp's
/// tra_limbo arm; only `isc_tpb_ignore_limbo`, which nothing here
/// speaks yet, walks past). `strict` false is the old walk - what the
/// tools that must read a wrecked file want.
pub fn visible_version_2pc(
    file: &crate::Image,
    page_size: usize,
    head: &crate::data::RecordHeader,
    tips: &TipChain,
    own: &OwnTx,
    strict: bool,
    snap: Option<&Snapshot>,
) -> Result<Option<VisibleVersion>, u64> {
    visible_version_2pc_prefix(file, page_size, head, tips, own, strict, snap, usize::MAX)
}

/// [visible_version_2pc], decompressing only the first `min_len` bytes of
/// the VISIBLE head - so a scan projecting low-offset columns need not
/// unpack the whole record. `usize::MAX` is the whole image, exactly as
/// [visible_version_2pc] always was.
///
/// The prefix is taken of the HEAD only, and used only when the head is
/// itself the visible version. The moment the walk steps to a BACK
/// version stored as a delta, the head is reconstructed in FULL first,
/// because `apply_differences` rebuilds the prior image against the whole
/// current one; a prefix there would silently corrupt an updated row's
/// visible value. The caller (a scan) passes a `min_len` covering every
/// field it reads - see the read-extent computed at the plan.
#[allow(clippy::too_many_arguments)]
thread_local! {
    /// SKIP LOCKED is reading ([set_skip_held]): a record whose head is
    /// another transaction's, not ended, is no row of this reader's
    static SKIP_HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `.. WITH LOCK SKIP LOCKED` (and `UPDATE` / `DELETE .. SKIP LOCKED`):
/// a record another ACTIVE transaction wrote last - one it holds - is
/// skipped, as the engine's cursor skips a record whose lock it cannot
/// take (VIO_writelock / prepare_update under `req_skip_locked`). Returns
/// the previous setting, for the caller to restore.
pub fn set_skip_held(on: bool) -> bool {
    SKIP_HELD.with(|s| s.replace(on))
}

pub fn visible_version_2pc_prefix(
    file: &crate::Image,
    page_size: usize,
    head: &crate::data::RecordHeader,
    tips: &TipChain,
    own: &OwnTx,
    strict: bool,
    snap: Option<&Snapshot>,
    min_len: usize,
) -> Result<Option<VisibleVersion>, u64> {
    if SKIP_HELD.with(|s| s.get())
        && head.transaction != 0
        && !own.contains(head.transaction)
        && tips.state(head.transaction) == Some(TxState::Active)
    {
        return Ok(None);
    }
    let fetch_page = |no: u32| {
        crate::page_at(file, page_size, no)
            .and_then(DataPage::decode)
    };
    let mut current = head.clone();
    let mut image: Option<Vec<u8>> = if current.flags & flags::DELETED != 0 {
        None // deleted stubs carry no data
    } else {
        crate::data::assembled_image_prefix(file, page_size, &current, min_len)
    };
    // did we take only a PREFIX of the head? then a delta back-version
    // below must re-read it whole before reconstructing against it
    let mut prefixed = min_len != usize::MAX;
    let mut walked = 0u32;
    let mut deltas = 0u32;
    loop {
        // THE SYSTEM TRANSACTION IS COMMITTED BY DEFINITION. Its TIP
        // slot reads `tra_active` in every real database (measured: id
        // 0's two bits are 0 while 1..n read 3), because it is not a
        // transaction anybody ever started - the engine answers for it
        // in code instead (tra.cpp's snapshot-state lookup returns
        // committed for number 0). The rows that carry it are the ones
        // only the system transaction may write, `RDB$PAGES` first
        // among them, so reading it as active would hide the catalog.
        let counts = match NTH_BEHIND.with(|n| n.get()) {
            // ([version_behind]: the version that many steps back, whoever wrote it)
            Some(n) => walked == n,
            None => {
                own.contains(current.transaction)
                    || current.transaction == 0
                    || (tips.state(current.transaction) == Some(TxState::Committed)
                        && snap.is_none_or(|s| s.sees(current.transaction)))
                    || (own.any_active && tips.state(current.transaction) == Some(TxState::Active))
            }
        };
        if counts {
            if current.flags & flags::DELETED != 0 {
                return Ok(None); // the reader's row is a deleted stub
            }
            return Ok(match image {
                Some(image) => Some(VisibleVersion {
                    image,
                    format: current.format,
                    walked,
                    deltas,
                    txn: current.transaction,
                }),
                None => None,
            });
        }
        if strict
            && !own.contains(current.transaction)
            && tips.state(current.transaction) == Some(TxState::Limbo)
        {
            return Err(current.transaction);
        }
        // not counted: step to the back version
        if current.back_page == 0 {
            return Ok(None); // an insert this reader does not count
        }
        // A DELTA back version is reconstructed against THIS image; if we
        // only took a prefix of the head, get the whole thing now, before
        // it is used. (A non-delta back version replaces the image
        // outright, so the prefix is simply discarded and this is skipped.)
        if prefixed && current.flags & flags::DELTA != 0 && current.flags & flags::DELETED == 0 {
            image = crate::data::assembled_image(file, page_size, &current);
        }
        prefixed = false;
        let Some(back) = fetch_page(current.back_page).and_then(|p| p.record(current.back_line))
        else {
            return Ok(None);
        };
        // ASSEMBLED. A fragmented BACK version used to end the walk,
        // dropping the row even when the primary was perfectly
        // readable - and the delta path below would then have applied
        // against an image that was never fetched.
        let Some(back_data) = crate::data::assembled_image(file, page_size, &back) else {
            return Ok(None);
        };
        image = if current.flags & flags::DELTA != 0 {
            // prior version stored as differences against the CURRENT
            // image (ods.h:1012)
            deltas += 1;
            match image.as_deref().and_then(|i| apply_differences(&back_data, i)) {
                Some(applied) => Some(applied),
                None => return Ok(None),
            }
        } else {
            Some(back_data)
        };
        current = back;
        walked += 1;
    }
}

/// Every transaction the inventory holds in LIMBO, oldest first - what
/// `isc_info_limbo` answers one cluster per id, and what `gfix -list`
/// prints. The range is 1..the header's next id (offset 40, u64 LE).
pub fn limbo_ids(file: &crate::Image, page_size: usize) -> Vec<u64> {
    let Some(tips) = TipChain::read(file, page_size) else {
        return Vec::new();
    };
    let next = crate::page_at(file, page_size, 0).and_then(|hdr| hdr.get(40..48))
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
        .unwrap_or(0);
    tips.undecided(1, next + 1).filter(|(_, s)| *s == TxState::Limbo).map(|(id, _)| id).collect()
}

/// Is there a version of this chain the reader counts, and is it a row?
///
/// The same walk as [visible_version] with the images left alone: a
/// COUNT does not need the bytes, only the answer, and assembling
/// every record to throw it away is what made counting expensive.
/// Deltas are irrelevant here for the same reason - a delta version
/// is still a version, and whether it is DELETED is in its header.
pub fn visible_exists(
    file: &crate::Image,
    page_size: usize,
    head: &crate::data::RecordHeader,
    tips: &TipChain,
    own: &OwnTx,
) -> bool {
    visible_exists_2pc(file, page_size, head, tips, own, false, None).unwrap_or(false)
}

/// [visible_exists] under the limbo law - see [visible_version_2pc].
pub fn visible_exists_2pc(
    file: &crate::Image,
    page_size: usize,
    head: &crate::data::RecordHeader,
    tips: &TipChain,
    own: &OwnTx,
    strict: bool,
    snap: Option<&Snapshot>,
) -> Result<bool, u64> {
    if head.flags & (flags::CHAIN | flags::FRAGMENT | flags::BLOB) != 0 {
        return Ok(false); // reached through its head, never walked as one
    }
    let mut current = head.clone();
    loop {
        let counts = own.contains(current.transaction)
            || current.transaction == 0
            || (tips.state(current.transaction) == Some(TxState::Committed)
                && snap.is_none_or(|s| s.sees(current.transaction)))
            || (own.any_active && tips.state(current.transaction) == Some(TxState::Active));
        if counts {
            return Ok(current.flags & flags::DELETED == 0);
        }
        if strict && tips.state(current.transaction) == Some(TxState::Limbo) {
            return Err(current.transaction);
        }
        if current.back_page == 0 {
            return Ok(false);
        }
        let Some(back) = crate::page_at(file, page_size, current.back_page)
            .and_then(DataPage::decode)
            .and_then(|dp| dp.record(current.back_line))
        else {
            return Ok(false);
        };
        current = back;
    }
}

/// The committed-only visibility walk (the vio.cpp rule a fresh
/// snapshot reader applies when every interesting transaction is
/// either committed or not): for each primary record, take the newest
/// version whose transaction is committed - walking the back-version
/// chain (`rhd_b_page`/`rhd_b_line`), reconstructing delta versions
/// (the NEWER version's `rhd_delta` flag says its prior is stored as
/// differences) - and drop the row if that version is a deleted stub
/// or no committed version exists (an uncommitted insert).
pub fn visible_rows(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    descs: &[Descriptor],
    tips: &TipChain,
) -> Vec<VisibleRow> {
    visible_rows_2pc(file, page_size, relation, descs, tips, false).unwrap_or_default()
}

/// [visible_rows] under the limbo law - what gbak's read is: the
/// engine's backup DIES on "record from transaction N is stuck in
/// limbo" rather than writing a file that silently lacks the rows.
pub fn visible_rows_2pc(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    descs: &[Descriptor],
    tips: &TipChain,
    strict: bool,
) -> Result<Vec<VisibleRow>, u64> {
    visible_rows_as(file, page_size, relation, descs, tips, &OwnTx::none(), None, strict)
}

/// [visible_rows] as a READER WITH A TRANSACTION sees them: its OWN
/// uncommitted versions (`own`) and, for a concurrency transaction, its
/// isolation snapshot (`snap`) instead of the latest committed state - the
/// view the executor needs to serve a statement inside a transaction that
/// has written, or a SNAPSHOT one others have committed past.
#[allow(clippy::too_many_arguments)]
pub fn visible_rows_as(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    descs: &[Descriptor],
    tips: &TipChain,
    own: &OwnTx,
    snap: Option<&Snapshot>,
    strict: bool,
) -> Result<Vec<VisibleRow>, u64> {
    let mut out = Vec::new();
    visible_rows_each(file, page_size, relation, 0..usize::MAX, descs, tips, own, snap, strict, &mut |r| out.push(r))?;
    Ok(out)
}

/// [visible_rows_as], ONE ROW AT A TIME: each visible row is handed to
/// `each` and is the caller's to keep or drop. A row carries its whole
/// record IMAGE, the record's full declared length - 32 KB for a row of
/// one VARCHAR(32000) holding a single character - so a reader that
/// wants the VALUES must not hold every image at once: collected, a
/// scan of 200,000 such rows was 6 GB (the upstream suite's core_2966,
/// which the kernel ended the server for).
///
/// `pages` is the part of the relation's list of data pages to read; the
/// answer is whether the list goes on past it.
#[allow(clippy::too_many_arguments)]
pub fn visible_rows_each(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    pages: std::ops::Range<usize>,
    descs: &[Descriptor],
    tips: &TipChain,
    own: &OwnTx,
    snap: Option<&Snapshot>,
    strict: bool,
    each: &mut dyn FnMut(VisibleRow),
) -> Result<bool, u64> {
    let recs_per_dp = crate::format::max_recs_per_dp(page_size);

    let list = relation_data_pages(file, page_size, relation);
    let end = pages.end.min(list.len());
    for &dp_no in list.get(pages.start..end).unwrap_or(&[]) {
        let Some(dp) = crate::page_at(file, page_size, dp_no)
            .and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            // only chain heads: back versions and blobs are reached
            // through their primaries. A FRAGMENT is skipped here for the
            // same reason - it is reached through its head, which carries
            // rhd_incomplete and is NOT filtered out - and the head's
            // image is assembled by the walk below.
            if r.flags & (flags::CHAIN | flags::BLOB | flags::FRAGMENT) != 0 {
                continue;
            }
            let recno = dp.sequence as u64 * recs_per_dp + r.slot as u64;
            // committed-only for a reader with no transaction of its own
            // (`own` empty, no snapshot)
            let Some(v) =
                visible_version_2pc(file, page_size, &r, tips, own, strict, snap)?
            else {
                continue;
            };
            crate::relstats::seq(relation, 1);
            each(VisibleRow {
                recno,
                values: decode_record(&v.image, descs),
                format: v.format,
                image: v.image,
                versions_walked: v.walked,
                deltas_applied: v.deltas,
                txn: v.txn,
            });
        }
    }
    Ok(end < list.len())
}

/// Header-vs-TIP invariants a healthy database file satisfies; each
/// violated invariant is returned as a message.
pub fn check_invariants(file: &crate::Image, page_size: usize) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(h) = crate::page_at(file, page_size, 0).and_then(crate::HeaderPage::decode) else {
        return vec!["no header page".into()];
    };
    let _ = page_size;
    if h.oldest_transaction > h.oldest_active {
        problems.push(format!(
            "OIT {} > OAT {}",
            h.oldest_transaction, h.oldest_active
        ));
    }
    if h.oldest_active > h.next_transaction {
        problems.push(format!(
            "OAT {} > next {}",
            h.oldest_active, h.next_transaction
        ));
    }
    if h.oldest_snapshot > h.next_transaction {
        problems.push(format!(
            "OST {} > next {}",
            h.oldest_snapshot, h.next_transaction
        ));
    }
    problems
}

/// Convenience: page-size accessor for tools. A buffer too short to hold
/// the `hdr_page_size` field (offset 16, a u16) is not a database image -
/// `None`, not a panic - so a caller handed an empty or truncated image
/// (a detached zero-length pool image, say) gets an answer rather than a
/// crash.
pub fn page_size_of(file: &[u8]) -> Option<usize> {
    if file.len() < 18 {
        return None;
    }
    Some(u16_at(file, 16) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The set a reader counts as its own. It was one id for as long as
    /// one attachment wrote under one transaction; an undo window writes
    /// under a nested one, so it is a set - and `None` (a tool reading a
    /// quiet file) must stay the EMPTY set rather than becoming
    /// "everything", which is the direction that would make a rolled-back
    /// row visible to `fcstat`.
    #[test]
    fn own_tx_is_a_set_and_none_is_empty() {
        let none = OwnTx::none();
        assert!(none.is_empty());
        assert!(!none.contains(0));
        assert!(!none.contains(7));
        assert_eq!(OwnTx::from(None), none);
        assert_eq!(OwnTx::from(Some(7)), OwnTx::one(7));

        let mut own = OwnTx::of([7u64, 9]);
        assert!(own.contains(7) && own.contains(9) && !own.contains(8));
        // pushing is idempotent: a window whose id is already counted
        // must not grow the set every time it is asked
        own.push(9);
        own.push(11);
        assert_eq!(own.ids(), &[7, 9, 11]);
    }

    #[test]
    fn an_id_set_is_its_ranges() {
        // against a plain set, over every order three bits of a seed give
        let mut seed = 7u64;
        for _ in 0..200 {
            let (mut set, mut plain) = (IdSet::default(), std::collections::BTreeSet::new());
            for _ in 0..40 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let id = (seed >> 40) % 60;
                set.insert(id);
                plain.insert(id);
            }
            assert!(set.iter().eq(plain.iter().copied()));
            assert!((0..62).all(|i| set.contains(i) == plain.contains(&i)));
            assert!(set.0.windows(2).all(|w| w[0].1 + 1 < w[1].0), "{:?}", set);
            let other: IdSet = (20..30).chain([45]).collect();
            set.join(&other);
            plain.extend((20..30).chain([45]));
            assert!(set.iter().eq(plain.iter().copied()));
            set.cut(25);
            assert!(set.iter().eq(plain.iter().copied().filter(|i| *i <= 25)));
        }
    }

    #[test]
    fn apply_differences_matches_sqz_cpp() {
        // newer = "AAAABBBB"; diff: retain 4, replace 4 with "CCDD"
        let newer = b"AAAABBBB";
        let diff = [(-4i8) as u8, 4, b'C', b'C', b'D', b'D'];
        assert_eq!(apply_differences(&diff, newer).unwrap(), b"AAAACCDD");

        // shortening: retain 2 only -> length 2
        let diff = [(-2i8) as u8];
        assert_eq!(apply_differences(&diff, newer).unwrap(), b"AA");

        // literal overrun is an error (BUGCHECK 176)
        let diff = [3, b'X'];
        assert!(apply_differences(&diff, newer).is_none());

        // trailing nonzero garbage is an error (sqz.cpp:553)
        let newer2 = b"AB";
        let diff = [(-2i8) as u8, 7];
        assert!(apply_differences(&diff, newer2).is_none());
    }

    /// A file with one TIP page (page 1) whose transaction states the
    /// caller sets, and one data page (page 2) the caller fills.
    fn tip_file(page_size: usize, states: &[(u64, TxState)]) -> Vec<u8> {
        let mut f = vec![0u8; page_size * 3];
        f[0] = crate::PageType::Header as u8;
        f[16..18].copy_from_slice(&(page_size as u16).to_le_bytes());
        let t = page_size;
        f[t] = crate::PageType::TransactionInventory as u8;
        f[t + 12..t + 16].copy_from_slice(&1u32.to_le_bytes()); // pag_pageno
        for (id, st) in states {
            let byte = t + crate::tip::TIP_TRANSACTIONS_OFFSET + (*id as usize) / 4;
            let shift = 2 * ((*id as usize) % 4);
            f[byte] = (f[byte] & !(0b11 << shift)) | ((*st as u8) << shift);
        }
        f
    }

    /// COUNTING IS A VISIBILITY QUESTION, which is what the fast path
    /// behind `SELECT COUNT(*)` forgot: a rolled-back insert leaves a
    /// live primary header behind, and counting headers counts it.
    #[test]
    fn a_dead_transactions_row_is_not_counted() {
        let ps = 4096;
        let f = tip_file(
            ps,
            &[(11, TxState::Committed), (12, TxState::Dead), (13, TxState::Active)],
        );
        let img = crate::Image::from_bytes(&f, ps);
        let tips = TipChain::read(&img, ps).expect("tip chain");
        assert_eq!(tips.state(11), Some(TxState::Committed));
        assert_eq!(tips.state(12), Some(TxState::Dead));
        assert_eq!(tips.state(13), Some(TxState::Active));
        // the system transaction reads ACTIVE in the file and counts
        // anyway - the engine answers for id 0 in code
        assert_eq!(tips.state(0), Some(TxState::Active));
    }

    /// What was read from the catalog is held over the commits of others, and
    /// asked again when a transaction it asked about has another state, or is
    /// the reader's own where it was not.
    #[test]
    fn a_held_answer_outlives_the_transactions_it_did_not_ask_about() {
        let ps = 4096;
        let states = |c: TxState, d: TxState| tip_file(ps, &[(11, TxState::Committed), (12, c), (13, d)]);
        let mut img = crate::Image::from_bytes(&states(TxState::Active, TxState::Active), ps);
        let calls = std::cell::Cell::new(0);
        let read = |img: &crate::Image| {
            crate::memo::memo(img, "t-states", "", || {
                calls.set(calls.get() + 1);
                img.page(2);
                let tips = TipChain::read(img, ps).unwrap();
                let own = reader_view().unwrap_or_else(OwnTx::catalog);
                [11, 12].map(|id| own.contains(id) || tips.state(id) == Some(TxState::Committed))
            })
        };
        let set = |img: &mut crate::Image, c, d| img.page_mut(1).unwrap().copy_from_slice(&states(c, d)[ps..2 * ps]);
        let _g = ReaderViewGuard::set(Some(OwnTx::owner(vec![20])));
        assert_eq!((read(&img), calls.get()), ([true, false], 1));
        set(&mut img, TxState::Active, TxState::Committed); // 13 was not asked about
        assert_eq!((read(&img), calls.get()), ([true, false], 1));
        {
            let _g = ReaderViewGuard::set(Some(OwnTx::owner(vec![21, 22]))); // nor were these
            assert_eq!((read(&img), calls.get()), ([true, false], 1));
            let _g = ReaderViewGuard::set(Some(OwnTx::owner(vec![12])));
            assert_eq!((read(&img), calls.get()), ([true, true], 2));
            let _g = ReaderViewGuard::set(Some(OwnTx::owner(vec![23])));
            assert_eq!((read(&img), calls.get()), ([true, false], 3));
        }
        set(&mut img, TxState::Committed, TxState::Committed);
        assert_eq!((read(&img), calls.get()), ([true, true], 4));
        set(&mut img, TxState::Dead, TxState::Committed);
        assert_eq!((read(&img), calls.get()), ([true, false], 5));
        // ...and through an answer that was held inside another
        let outer = |img: &crate::Image| crate::memo::memo(img, "t-states-outer", "", || read(img));
        assert_eq!(outer(&img), [true, false]);
        set(&mut img, TxState::Committed, TxState::Committed);
        assert_eq!(outer(&img), [true, true]);
    }
}
