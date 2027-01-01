//! # fire-crab-ods
//!
//! Rust decoding of Firebird's on-disk structure (ODS 14, Firebird 6),
//! converted from `src/jrd/ods.h` in the Firebird source tree. This is
//! fire-crab's first conversion slice: the storage layer, bottom-up,
//! chosen because every byte it produces can be checked against the
//! C++ engine's own files and tools (`gstat`) - differential testing
//! from day one.
//!
//! ## Conversion notes (methodology in `docs/methodology.md`)
//!
//! - Every struct here mirrors a C++ struct whose layout is pinned by
//!   `static_assert`s in `ods.h`; the same offsets are pinned by unit
//!   tests below. The C++ engine reads pages by casting buffers to
//!   `struct pag*`; the Rust conversion reads fields with explicit
//!   little-endian accessors instead - no `unsafe`, no alignment or
//!   endianness assumptions. (Firebird databases are little-endian on
//!   all supported platforms; big-endian hosts got a converted format
//!   historically, which fire-crab does not support, matching modern
//!   Firebird.)
//! - C++ `USHORT/ULONG/FB_UINT64` become `u16/u32/u64`. Transaction
//!   ids are `u64` (48-bit on disk since ODS 12+ widened markers).
//! - Record compression is converted from `src/jrd/sqz.cpp` including
//!   the Firebird 4+ extended run lengths (control bytes -1/-2).

pub mod delta;

/// THE ATTACHMENT'S RECORD COUNTERS PER RELATION - what the engine's
/// `isc_info_read_seq_count` / `isc_info_read_idx_count` answer
/// (inf.cpp getRelationCounts). A record is counted once it is found
/// VISIBLE: by a natural walk (VIO_next_record's SEQ_READS) or fetched by
/// number from an index's candidates (VIO_get's IDX_READS). Kept per
/// THREAD, and each attachment is served on its own thread; reset when
/// one attaches.
pub mod relstats {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    thread_local! {
        static COUNTS: RefCell<BTreeMap<u16, [u64; 2]>> = const { RefCell::new(BTreeMap::new()) };
    }
    fn bump(rel: u16, at: usize, n: u64) {
        if n > 0 {
            COUNTS.with(|c| c.borrow_mut().entry(rel).or_insert([0, 0])[at] += n);
        }
    }
    /// `n` records of `rel` read by a natural walk
    pub fn seq(rel: u16, n: u64) {
        bump(rel, 0, n);
    }
    /// `n` records of `rel` fetched through an index
    pub fn idx(rel: u16, n: u64) {
        bump(rel, 1, n);
    }
    /// (relation, sequential, indexed), in relation order
    pub fn snapshot() -> Vec<(u16, u64, u64)> {
        COUNTS.with(|c| c.borrow().iter().map(|(r, [s, i])| (*r, *s, *i)).collect())
    }
    pub fn reset() {
        COUNTS.with(|c| c.borrow_mut().clear());
    }
    /// THE COUNTERS AS THEY ARE, put back when the guard drops: what a
    /// prepare reads (planning walks an index to cost or pre-read a
    /// retrieval) is not a read the engine's statistics see - only the
    /// execute's is
    pub struct Freeze(Option<BTreeMap<u16, [u64; 2]>>);
    pub fn freeze() -> Freeze {
        Freeze(Some(COUNTS.with(|c| c.borrow().clone())))
    }
    impl Freeze {
        /// Keep what was counted since the freeze: the reads were the
        /// statement's after all (a route that served it)
        pub fn keep(mut self) {
            self.0 = None;
        }
    }
    impl Drop for Freeze {
        fn drop(&mut self) {
            if let Some(saved) = self.0.take() {
                COUNTS.with(|c| *c.borrow_mut() = saved);
            }
        }
    }
}
pub mod memo;
pub mod names;
pub mod blr;
pub mod btr;
pub mod btw;
pub mod catalog;
pub mod catalog_assemble;
pub mod catalog_format;
pub mod catalog_index;
pub mod catalog_index_def;
pub mod catalog_init;
pub mod catalog_remaining;
pub mod catalog_rows;
pub mod catalog_runtime;
pub mod coll;
pub mod icucoll;
pub mod narrow;
pub mod data;
pub mod ddl;
pub mod decfloat;
pub mod decmath;
pub mod dml;
pub mod dpm;
pub mod expr;
pub mod format;
pub mod gc;
pub mod gen;
pub mod header;
pub mod intl;
pub mod pages;
pub mod pip;
pub mod pointer;
pub mod sqz;
pub mod sortrec;
pub mod keywords;
pub mod config;
mod table;
pub mod sysfmt;
pub mod tip;
pub mod tra;
pub mod val;
pub mod tz;

pub use blr::{decode as decode_blr, BlrDecode};
pub use btr::{walk_index_leaves, BtreePage, IndexRootPage};
pub use catalog::{
    count_primary_records, list_relations, relation_columns, resolve_relation, RelationColumn,
};
pub use data::{DataPage, RecordHeader};
pub use dml::{allocate_page, begin_active_tx, begin_committed_tx, delete_records, delete_records_under, insert_blob_any, insert_blob_slot, insert_record, insert_record_under, set_tx_state, update_record_under, update_records, DmlOutcome, InsertOutcome};
pub use header::{header_report, variable_header, HeaderClumplet};
pub use format::{
    decode_record, field_bytes, read_blob_content, relation_format_defaults, relation_formats,
    Descriptor, Value,
};
pub use gc::{analyze as gc_analyze, version_count, GcReport};
pub use header::HeaderPage;
pub use pages::{census, PageType};
pub use pip::PipPage;
pub use sysfmt::system_relation_formats;
pub use pointer::{relation_data_pages, relation_primary_data_pages, PointerPage};
pub use tip::{TipPage, TxState};
pub use tra::{visible_rows, Snapshot, TipChain};

/// The number of an attachment's first private page. A file of 8 KB pages
/// would have to reach 8 TB to hold a page with this number, and it still
/// fits the signed RDB$PAGE_NUMBER.
pub const PRIVATE_PAGE: u32 = 1 << 30;

/// A database image addressed by PAGE rather than by absolute byte
/// offset. The pages live in a table of `Arc<[u8]>` ([table]), so a reader shares them
/// by cloning `Arc`s and a writer copies only the one page it touches
/// (copy-on-write in [`Image::page_mut`]). That is what lets the buffer
/// pool publish - and a write make its work copy - in O(pages) rather
/// than O(file): the point of per-page fetch. The preparation slices
/// routed every whole-image access through `page_at`/`page_mut`, so this
/// representation change touches only their bodies and the type threaded
/// through the readers.
#[derive(Clone)]
pub struct Image {
    pages: table::PageTable,
    /// THE ATTACHMENT'S OWN PAGES, numbered from [PRIVATE_PAGE]: what its
    /// LOCAL TEMPORARY tables are made of. The file never holds them and
    /// no other attachment sees them, so everything that speaks of the
    /// file - [Image::pages], `num_pages`, `to_bytes`, `changed_pages` -
    /// leaves them out; what looks a page up by its number, or finds a
    /// relation's pages by their kind, finds these too.
    private: Vec<std::sync::Arc<[u8]>>,
    /// WHERE A WRITE GOES: while this is set new pages are private, and a
    /// record is placed on private pages only; while it is not, on the
    /// file's only. So what an attachment stores in its own tables and
    /// their definitions never lands on a page others read, nor an
    /// ordinary row of a catalog relation on a page they do not.
    pub private_writes: bool,
    page_size: usize,
    /// WHICH BYTES THESE ARE: a number no two different contents share.
    /// A clone keeps it (same pages), every write takes a new one - so
    /// "the image I answered about" is one comparison ([memo]).
    stamp: u64,
    /// the pages it wrote last, for [memo]
    trail: memo::Trail,
    /// THE TRANSACTION A DDL STATEMENT WRITES UNDER. While set, every
    /// catalog row and back version the `ddl` module writes carries this
    /// id instead of a freshly minted committed one (`dml::
    /// allocate_committed_tx` answers it), so a ROLLBACK takes the
    /// statement back by transaction state - the engine's own way
    /// (DdlNodes.epp STOREs under the user transaction). `None` is the
    /// settled write: the tools, and a server that has no transaction.
    pub ddl_tx: Option<u64>,
    /// What a DDL statement under `ddl_tx` wrote that NO transaction
    /// state can take back - the residue a ROLLBACK must undo by hand.
    pub ddl_residue: Vec<DdlResidue>,
    /// What a DDL statement under `ddl_tx` must NOT do until COMMIT -
    /// the engine's deferred work (dfw.epp): a dropped relation's pages
    /// are released when the drop is final, not when it is said.
    pub ddl_deferred: Vec<DdlDeferred>,
}

/// A settled side effect of a DDL statement (see [Image::ddl_residue]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DdlResidue {
    /// an `RDB$PAGES` row - a system-transaction (tx 0) record the
    /// engine refuses under any other id (dpm.epp get_header); undone
    /// by blanking its directory slot, the post-sweep shape
    SysPagesRow { page: u32, slot: u16 },
    /// a page allocated for the new object - released back to its PIP
    Page(u32),
    /// a relation this transaction CREATED: every page it owns by the
    /// time of the rollback - its pointer and root pages, and the data
    /// pages the transaction's own INSERTs gave it - goes back, and its
    /// `RDB$PAGES` rows with them (dpm.epp's MRK_rollback resolution:
    /// DPM_delete_relation when the creator is dead)
    CreatedRelation { rel: u16 },
    /// an index this transaction CREATED: every bucket of the tree
    /// (found by `btr_relation`/`btr_id`, so the pages later inserts
    /// split into count too) released, the root slot zeroed
    IndexTree { irt_page: u32, rel: u16, slot: usize },
}
// NOTE deliberately ABSENT: a rolled-back DDL's own minted blobs are
// NOT freed as residue. The dead row versions that name them stay on
// the pages, and the ENGINE's version GC (a gbak attach's cooperative
// purge, gfix, sweep) frees a dead version's blobs BY ID - if this
// server had freed the slot and re-minted into it, the engine would
// free the NEW occupant (measured: gbak freed a table's live
// RDB$RUNTIME and then failed on it). Blob and referencing version
// must always go TOGETHER; at rollback that means both stay.

/// Deferred work of a DDL statement (see [Image::ddl_deferred]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DdlDeferred {
    /// release every page relation `rel` owns and wipe its `RDB$PAGES`
    /// rows - dfw.epp delete_relation, at commit
    DropRelation { rel: u16 },
    /// an index root slot's state goes `irt_drop` - ods.h:456's
    /// irt_commit -> irt_drop step, taken when the drop is final
    DropIndexSlot { irt_page: u32, slot: usize },
    /// the tree an expression or partial index had before `ALTER INDEX ..
    /// ACTIVE` built it a new one: no catalog row names it any more, so no
    /// writer could say which rows belong in it
    RemoveIndexTree { irt_page: u32, rel: u16, slot: usize },
    /// a catalog blob a patch SUPERSEDED (the old RDB$RUNTIME, an ALTER
    /// DOMAIN's replaced validation pair, a re-granted ACL): freed when
    /// the change is final. The engine's shape differs only in timing -
    /// a user-transaction catalog update leaves the old blob to the
    /// version GC (vio.cpp:1694 purge -> BLB_garbage_collect:5649);
    /// fire-crab's sweep skips blob-bearing relations, so commit is the
    /// one moment this server can free it (guarded: not while another
    /// transaction is active - a snapshot may still read the old row
    /// version that names this blob)
    FreeBlob { rel: u16, recno: u64 },
    /// PURGE a patched catalog row's back-version chain when the patch
    /// is final: the freed blobs above are named by those back
    /// versions, and the engine's version GC frees a collected
    /// version's blobs BY ID - a stale reference plus a recycled slot
    /// makes it free the new occupant. The engine's own purge
    /// (vio.cpp:6977) removes chain and blob references together; so
    /// does this, at the same no-other-actives moment the frees run
    PurgeRowChain { rel: u16, page: u32, slot: u16 },
    /// GIVE A RELATION ITS STORAGE - the conversion of the engine's
    /// `dfw_create_relation`. A client that stores straight into
    /// `RDB$RELATIONS` writes a row and nothing else, and its COLUMN
    /// rows arrive after, so the format cannot be laid out at store
    /// time. Only at commit does the catalog describe the table it
    /// names. See [crate::ddl::create_relation_storage].
    /// Named rather than numbered because the id is not known yet: a
    /// client storing into `RDB$RELATIONS` leaves `RDB$RELATION_ID`
    /// NULL for the engine to assign, exactly as it leaves `RDB$FORMAT`.
    CreateRelationStorage { name: String },
    /// BUILD AN INDEX that arrived as catalog rows - the sibling of
    /// [DdlDeferred::CreateRelationStorage], deferred for the same
    /// reason: the index's SEGMENT rows arrive after its own, and the
    /// b-tree cannot be built until they have.
    /// See [crate::ddl::create_index_storage].
    CreateIndexStorage { name: String },
    /// rebuild a relation's RDB$RUNTIME summary at commit - posted when a
    /// row that the summary carries lands after the relation's own
    /// storage did (a trigger stored later: the engine loads a table's
    /// triggers from the summary's RSR_trigger_name entries, so a summary
    /// without them is a table whose triggers never fire)
    RefreshRuntime { name: String },
    /// a domain's row was MODIFIED after tables were built on it (gbak
    /// stores RDB$COMPUTED_BLR / RDB$VALIDATION_BLR only once every
    /// relation exists - restore.epp `update_global_field`): every table
    /// using the domain re-derives its format from the catalog, taking a
    /// new version when the layout changed (a column that became
    /// COMPUTED), and its summary
    FieldChanged { name: String },
    /// an RDB$USER_PRIVILEGES row landed for (object, type): the object's
    /// security class ACL is (re)compiled from the privileges at commit -
    /// vio.cpp `rel_priv` -> `dfw_grant` -> `GRANT_privileges`. A class
    /// the object names but whose row does not exist yet is CREATED (a
    /// gbak restore stores the object rows naming classes the backup
    /// never carried); a relation without a default class gets one.
    /// Applied once per (name, type) however many rows posted it.
    GrantPrivileges { name: String, object_type: i64 },
    /// a procedure (5), trigger (2) or view (1) row landed: its
    /// RDB$DEPENDENCIES rows are derived at commit from the BLR the row
    /// carries - the engine compiles it with `csb_get_dependencies`
    /// (dfw create_procedure / get_trigger_dependencies / the view's
    /// RDB$VIEW_BLR in MET_scan_relation) and stores what it met
    StoreDependencies { kind: i64, name: String },
    /// a RDB$VIEW_RELATIONS row landed without its RDB$CONTEXT_TYPE (a
    /// backup older than Firebird 3): what the context reads is asked at
    /// commit, when the relation's own row is there whichever came first
    /// (dfw.epp store_view_context_type)
    ViewContextType { view: String, relation: String },
    /// a DROP (or the drop half of a RECREATE) of an exception (7) or a
    /// sequence (14): whether anything still uses it is the COMMIT's
    /// question, not the statement's - dfw.epp `check_dependencies` runs
    /// in the deferred work. Measured on 2182 under AUTODDL OFF: `DROP
    /// EXCEPTION EX1` with a procedure raising it passes, `COMMIT` then
    /// fails "cannot delete / EXCEPTION @1 / there are 1 dependencies"
    /// and leaves the transaction ACTIVE (EX1 still invisible to it),
    /// and a `DROP PROCEDURE` of the user before that commit lets it
    /// pass. Not work: the server asks [crate::ddl::refused_drop] before
    /// a commit and [crate::dml::apply_ddl_deferred] skips it.
    CheckDependents { name: String, on_type: i64 },
    /// what a catalog row asked for could not be done: said at COMMIT,
    /// where the engine does the work, and not to the statement - gbak's
    /// request for a deferred index ends in a handler that takes the
    /// statement's error and says nothing
    Refuse { message: String },
}

/// The relation ids of an attachment's own tables: the last 1024 there are,
/// as many as the engine lets a connection have.
pub const PRIVATE_RELATIONS: std::ops::RangeInclusive<u16> = 31744..=32767;

/// Writes for ONE RELATION go where its pages are: on an attachment's own
/// table they are private, on any other user table they are not, whoever
/// asks. A catalog relation has both kinds, and there the statement says
/// ([Image::private_writes]). Put back when this is dropped.
pub struct PagesOf<'a> {
    file: &'a mut Image,
    before: bool,
}

impl<'a> PagesOf<'a> {
    pub fn relation(file: &'a mut Image, rel: u16) -> Self {
        let before = file.private_writes;
        if rel >= 128 {
            file.private_writes = file.is_private_relation(rel);
        }
        PagesOf { file, before }
    }

    pub(crate) fn kind(file: &'a mut Image, private: bool) -> Self {
        let before = file.private_writes;
        file.private_writes = private;
        PagesOf { file, before }
    }

    /// For a new version of a record THAT IS THERE: beside it, so a catalog
    /// row of an attachment's own stays off the file whoever rewrites it.
    pub fn record(file: &'a mut Image, page: u32) -> Self {
        let before = file.private_writes;
        file.private_writes = page >= PRIVATE_PAGE;
        PagesOf { file, before }
    }
}

impl Drop for PagesOf<'_> {
    fn drop(&mut self) {
        self.file.private_writes = self.before;
    }
}

impl std::ops::Deref for PagesOf<'_> {
    type Target = Image;
    fn deref(&self) -> &Image {
        self.file
    }
}

impl std::ops::DerefMut for PagesOf<'_> {
    fn deref_mut(&mut self) -> &mut Image {
        self.file
    }
}

impl Image {
    /// Is this one of the attachment's own tables? By its pointer page, not
    /// its number alone: a file may hold a table with a number as high.
    pub fn is_private_relation(&self, rel: u16) -> bool {
        PRIVATE_RELATIONS.contains(&rel)
            && self.private.iter().any(|p| p[0] == PageType::Pointer as u8 && u16_at(p, 26) == rel)
    }

    /// Split a contiguous file image into pages. A trailing partial page
    /// (a file length not a whole multiple of `page_size`) is kept as its
    /// own short page so `to_bytes` round-trips it.
    pub fn from_bytes(bytes: &[u8], page_size: usize) -> Image {
        let pages = if page_size == 0 {
            table::PageTable::default()
        } else {
            bytes.chunks(page_size).map(std::sync::Arc::from).collect()
        };
        Image {
            pages,
            private: Vec::new(),
            private_writes: false,
            page_size,
            stamp: memo::next_stamp(),
            trail: memo::Trail::default(),
            ddl_tx: None,
            ddl_residue: Vec::new(),
            ddl_deferred: Vec::new(),
        }
    }

    /// The whole image as one contiguous vector - for a whole-file write
    /// or a caller that still needs a flat buffer.
    pub fn to_bytes(&self) -> Vec<u8> {
        memo::touch_all();
        let mut out = Vec::with_capacity(self.byte_len());
        for p in self.pages.iter() {
            out.extend_from_slice(p);
        }
        out
    }

    #[inline]
    pub fn page_size(&self) -> usize {
        self.page_size
    }

    /// Number of pages in the image.
    #[inline]
    pub fn num_pages(&self) -> usize {
        memo::touch_size();
        self.pages.len()
    }

    /// The image's length in bytes - what `file.len()` used to answer.
    #[inline]
    pub fn byte_len(&self) -> usize {
        memo::touch_size();
        self.pages.byte_len()
    }

    /// The file's major version. Its header is written again as every
    /// transaction starts, and this is the same as long as the file is: what
    /// is computed from it ([memo]) does not depend on that page.
    pub(crate) fn ods_major(&self) -> Option<u16> {
        self.page_arc(0).and_then(|p| HeaderPage::decode(p)).map(|h| h.ods_major())
    }

    /// The bytes of page `page`, `None` when there is no such page.
    #[inline]
    pub fn page(&self, page: u32) -> Option<&[u8]> {
        memo::touch(page);
        let got = self.page_arc(page).map(|a| a.as_ref());
        if got.is_none() {
            note_past_end();
        }
        got
    }

    /// The shared page itself - its identity is what [memo] compares.
    #[inline]
    pub(crate) fn page_arc(&self, page: u32) -> Option<&std::sync::Arc<[u8]>> {
        match page.checked_sub(PRIVATE_PAGE) {
            None => self.pages.get(page as usize),
            Some(n) => self.private.get(n as usize),
        }
    }

    pub(crate) fn private_arcs(&self) -> &[std::sync::Arc<[u8]>] {
        &self.private
    }

    /// A zeroed page of the attachment's own, by number.
    pub fn push_private(&mut self) -> u32 {
        self.changed();
        self.private.push(std::sync::Arc::from(vec![0u8; self.page_size]));
        PRIVATE_PAGE + (self.private.len() - 1) as u32
    }

    /// Is this a page a write may place a record on now?
    pub(crate) fn writable(&self, page: u32) -> bool {
        (page >= PRIVATE_PAGE) == self.private_writes
    }

    pub fn has_private(&self) -> bool {
        !self.private.is_empty()
    }

    /// Take the private pages out: what is left is the file's, and may be
    /// published and written.
    pub fn take_private(&mut self) -> Vec<std::sync::Arc<[u8]>> {
        self.private_writes = false;
        if !self.private.is_empty() {
            self.changed();
        }
        std::mem::take(&mut self.private)
    }

    /// This image with an attachment's private pages over it.
    pub fn with_private(&self, private: &[std::sync::Arc<[u8]>]) -> Image {
        let mut i = self.clone();
        i.private = private.to_vec();
        i.changed();
        i
    }

    /// Every whole page with its number, the private ones last - for a
    /// search that asks WHERE a page is and not what the file holds.
    pub fn numbered_pages(&self) -> impl Iterator<Item = (usize, &[u8])> {
        let private = self.private.iter().enumerate().map(|(i, p)| (PRIVATE_PAGE as usize + i, p.as_ref()));
        self.pages().enumerate().chain(private)
    }

    /// The number of the first page that answers `want`.
    pub fn find_page(&self, mut want: impl FnMut(&[u8]) -> bool) -> Option<usize> {
        self.numbered_pages().find(|(_, p)| want(p)).map(|(n, _)| n)
    }

    /// The number of a relation's index root page - what [Image::find_page]
    /// finds, without reading the file.
    pub(crate) fn root_page(&self, rel: u16) -> Option<usize> {
        // (read here as well, so that what is computed from it depends on it)
        memo::root_of(self, rel).filter(|n| self.page(*n).is_some()).map(|n| n as usize)
    }

    /// Other bytes from here on, and not only of a page or two.
    fn changed(&mut self) {
        self.stamp = memo::next_stamp();
        self.trail.cut(self.stamp);
    }

    pub(crate) fn trail(&self) -> &memo::Trail {
        &self.trail
    }

    #[inline]
    pub fn stamp(&self) -> u64 {
        self.stamp
    }

    #[inline]
    pub(crate) fn page_table(&self) -> &table::PageTable {
        &self.pages
    }

    /// The MUTABLE bytes of page `page`, copying that one page out of any
    /// sharing first (copy-on-write) so a writer never disturbs a reader's
    /// snapshot. `None` when there is no such page.
    #[inline]
    pub fn page_mut(&mut self, page: u32) -> Option<&mut [u8]> {
        self.stamp = memo::next_stamp();
        self.trail.wrote(self.stamp, page);
        let arc = match page.checked_sub(PRIVATE_PAGE) {
            None => self.pages.get_mut(page as usize)?,
            Some(n) => self.private.get_mut(n as usize)?,
        };
        if std::sync::Arc::get_mut(arc).is_none() {
            let owned: std::sync::Arc<[u8]> = std::sync::Arc::from(&**arc);
            *arc = owned;
        }
        std::sync::Arc::get_mut(arc)
    }

    /// Iterate the pages as slices - what `file.pages()`
    /// used to produce (a trailing short page is skipped, as chunks_exact
    /// dropped a partial final chunk).
    pub fn pages(&self) -> impl Iterator<Item = &[u8]> {
        memo::touch_all();
        let ps = self.page_size;
        self.pages
            .iter()
            .map(|a| a.as_ref())
            .filter(move |p| p.len() == ps)
    }

    /// Grow the image to cover at least `bytes` bytes by appending zeroed
    /// whole pages - what `file.resize(bytes, 0)` did for a file that only
    /// ever grows by whole pages.
    pub fn grow(&mut self, bytes: usize) {
        if self.page_size == 0 {
            return self.changed();
        }
        let want = bytes.div_ceil(self.page_size);
        if self.pages.len() + 1 == want {
            self.stamp = memo::next_stamp();
            self.trail.wrote(self.stamp, self.pages.len() as u32);
        } else {
            self.changed();
        }
        while self.pages.len() < want {
            self.pages
                .push(std::sync::Arc::from(vec![0u8; self.page_size]));
        }
    }

    /// The page numbers whose bytes differ from `base` - by `Arc` IDENTITY
    /// (O(1) per page, no byte compare), exact because a writer only ever
    /// replaces a page's `Arc` through `page_mut`. A page present on one
    /// side and not the other counts as changed.
    pub fn changed_pages(&self, base: &Image) -> Vec<u32> {
        memo::touch_all();
        self.pages.differing(&base.pages)
    }
}

/// Page `page`'s bytes, or `None`. Free-function twin of [`Image::page`],
/// kept at the historical three-argument shape - the `page_size` argument
/// is redundant now (the image carries it) but every call site passes it,
/// so keeping it means the representation change did not have to touch
/// them.
#[inline]
pub fn page_at(file: &Image, _page_size: usize, page: u32) -> Option<&[u8]> {
    file.page(page)
}

thread_local! {
    static PAST_END: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// A page was asked for that the file does not hold. On a whole database
/// that is a caller's probe and means nothing; on one that has lost its end
/// ([pip::allocated_past]) the answer being built is short of rows, and the
/// server refuses it - the engine's read fails there.
#[cold]
pub fn note_past_end() {
    PAST_END.with(|c| c.set(c.get() + 1));
}

/// How often this thread has asked for a page past the end.
pub fn past_end() -> u64 {
    PAST_END.with(|c| c.get())
}

/// The mutable twin - see [`page_at`] and [`Image::page_mut`].
#[inline]
pub fn page_mut(file: &mut Image, _page_size: usize, page: u32) -> Option<&mut [u8]> {
    file.page_mut(page)
}

/// Read a `u16` at `offset`, little-endian, like the engine's
/// in-memory access to an aligned USHORT field on x86/ARM.
#[inline]
pub(crate) fn u16_at(buf: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([buf[offset], buf[offset + 1]])
}

#[inline]
pub(crate) fn u32_at(buf: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        buf[offset],
        buf[offset + 1],
        buf[offset + 2],
        buf[offset + 3],
    ])
}

#[inline]
pub(crate) fn u64_at(buf: &[u8], offset: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&buf[offset..offset + 8]);
    u64::from_le_bytes(b)
}

#[cfg(test)]
mod private_tests {
    use super::*;
    const PS: usize = 4096;

    fn page(kind: PageType, rel: u16) -> Vec<u8> {
        let mut p = vec![0u8; PS];
        p[0] = kind as u8;
        p[if kind as u8 == PageType::Pointer as u8 { 26 } else { 16 }..][..2].copy_from_slice(&rel.to_le_bytes());
        p
    }

    /// A shared image with one relation, 128.
    fn shared() -> Image {
        let mut f = vec![0u8; 2 * PS];
        f.extend(page(PageType::Pointer, 128));
        f.extend(page(PageType::IndexRoot, 128));
        Image::from_bytes(&f, PS)
    }

    #[test]
    fn private_pages_are_found_and_are_not_the_files() {
        let base = shared();
        let mut own = base.clone();
        own.private_writes = true;
        let pp = dml::allocate_page(&mut own, PS).unwrap();
        let first = dpm::allocate_pages(&mut own, PS, 8, true, &mut Default::default()).unwrap();
        assert_eq!((pp, first), (PRIVATE_PAGE, PRIVATE_PAGE + 1));
        own.page_mut(pp).unwrap().copy_from_slice(&page(PageType::Pointer, 900));
        own.page_mut(first).unwrap().copy_from_slice(&page(PageType::IndexRoot, 900));

        // found by kind and by number, beside the file's
        assert_eq!(memo::pages_of_kind(&own, memo::KIND_POINTER), [2, pp]);
        assert_eq!(memo::pages_of_kind(&own, memo::KIND_ROOT), [3, first]);
        assert_eq!(own.find_page(|p| p[0] == PageType::Pointer as u8 && u16_at(p, 26) == 900), Some(pp as usize));
        assert!(own.page(first + 8).is_none());
        // and no part of the file
        assert!(own.changed_pages(&base).is_empty());
        assert_eq!((own.num_pages(), own.byte_len()), (4, 4 * PS));
        assert!(own.to_bytes() == base.to_bytes());

        // taken out, they are gone; laid over, they are back
        let mut file = own.clone();
        let mine = file.take_private();
        assert_eq!(mine.len(), 9);
        assert!(!file.private_writes && file.page(pp).is_none());
        assert_eq!(memo::pages_of_kind(&file, memo::KIND_POINTER), [2]);
        let again = base.with_private(&mine);
        assert_eq!(memo::pages_of_kind(&again, memo::KIND_POINTER), [2, pp]);

        // a released one is of no kind, and touches no inventory
        let mut gone = again.clone();
        dml::release_page(&mut gone, PS, pp).unwrap();
        assert_eq!(memo::pages_of_kind(&gone, memo::KIND_POINTER), [2]);
        assert_eq!(again.page(pp).unwrap()[0], PageType::Pointer as u8);
    }

    /// What the memo answered over one attachment's pages is not served
    /// over another's.
    #[test]
    fn the_memo_tells_private_pages_apart() {
        let base = shared();
        let own = |rel: u16| base.with_private(&[std::sync::Arc::from(page(PageType::Pointer, rel))]);
        let (a, b) = (own(900), own(901));
        let rel = |f: &Image| {
            memo::memo(f, "private-test", "", || {
                f.page(PRIVATE_PAGE).map(|p| u16_at(p, 26))
            })
        };
        for _ in 0..2 {
            assert_eq!(rel(&a), Some(900));
            assert_eq!(rel(&b), Some(901));
            assert_eq!(rel(&base), None);
        }
    }
}
