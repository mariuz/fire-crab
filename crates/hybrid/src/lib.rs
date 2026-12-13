//! RUST REPLACING PARTS OF THE C++ ENGINE.
//!
//! Each function here carries the name `__wrap_<mangled C++ symbol>`.
//! `qa/hybrid-engine.sh` relinks `libEngine14.so` from the engine's own
//! objects with `-Wl,--wrap=<symbol>` for every entry of [REPLACED], so
//! every call the engine makes to that C++ function lands in the Rust
//! one. The C++ body stays in the library as `__real_<symbol>`: a
//! replacement hands it what it does not take (a damaged stream goes to
//! the engine's own BUGCHECK), and the hybrid engine with `FC_HYBRID=off`
//! in its environment runs the C++ throughout - the control.
//!
//! The result is an ordinary engine plugin: put under a Firebird root's
//! `plugins/` it serves isql, the drivers, gbak, the whole QA suite - and
//! every row any of them reads has been decompressed by `sqz.rs`.
//!
//! # Adding a replacement
//! The C++ function must be CALLED ACROSS OBJECT FILES (`--wrap` redirects
//! undefined references; a call inside its own translation unit is bound
//! at compile time) and have a C-expressible signature - a free function,
//! a static member, or a member whose object layout the Rust side can
//! state. Add the wrapper, its `__real_` declaration, and its line in
//! [REPLACED] (the script reads the symbols out of the built library).

use std::sync::atomic::{AtomicU64, Ordering};

/// (mangled C++ symbol | what it is | the Rust that replaces it) - one a
/// line; `qa/hybrid-engine.sh` reads the symbols out of the built library.
#[no_mangle]
pub static FC_HYBRID_REPLACED: &str = "\
_ZN3Jrd10Compressor6unpackEjPKhjPh|Jrd::Compressor::unpack (sqz.cpp)|fire_crab_ods::sqz::unpack_into
_ZN3Jrd10Difference5applyEjjPh|Jrd::Difference::apply (sqz.cpp)|fire_crab_ods::tra::apply_differences_into
_ZN3Jrd10Difference4makeEjPKhjS2_|Jrd::Difference::make (sqz.cpp)|fire_crab_ods::tra::make_differences
_ZN3Jrd10Difference10makeNoDiffEj|Jrd::Difference::makeNoDiff (sqz.cpp)|fire_crab_ods::tra::make_no_differences
_ZN3Jrd9IndexNode9writeNodeEPhbb|Jrd::IndexNode::writeNode (btn.cpp)|fire_crab_ods::btr::node_header
_ZNK3Jrd9IndexNode11getNodeSizeEb|Jrd::IndexNode::getNodeSize (btn.cpp)|fire_crab_ods::btr::node_header
_ZN3Jrd9IndexNode13computePrefixEPKhtS2_t|Jrd::IndexNode::computePrefix (btn.cpp)|fire_crab_ods::btr::compute_prefix
_ZN3Jrd13IndexJumpNode12readJumpNodeEPh|Jrd::IndexJumpNode::readJumpNode (btn.cpp)|fire_crab_ods::btr::read_jump_node
_ZN3Jrd13IndexJumpNode13writeJumpNodeEPh|Jrd::IndexJumpNode::writeJumpNode (btn.cpp)|fire_crab_ods::btr::jump_node_header
_ZNK3Jrd13IndexJumpNode15getJumpNodeSizeEv|Jrd::IndexJumpNode::getJumpNodeSize (btn.cpp)|fire_crab_ods::btr::jump_node_size
_ZNK3Jrd10Compressor4packEPKhPh|Jrd::Compressor::pack (sqz.cpp)|fire_crab_ods::sqz::store_runs + encode_runs
_ZN3Jrd10Compressor17getUnpackedLengthEjPKh|Jrd::Compressor::getUnpackedLength (sqz.cpp)|fire_crab_ods::sqz::unpacked_length
";

const N: usize = 12;
const NAMES: [&str; N] = [
    "Compressor::unpack",
    "Difference::apply",
    "Difference::make",
    "Difference::makeNoDiff",
    "IndexNode::writeNode",
    "IndexNode::getNodeSize",
    "IndexNode::computePrefix",
    "IndexJumpNode::readJumpNode",
    "IndexJumpNode::writeJumpNode",
    "IndexJumpNode::getJumpNodeSize",
    "Compressor::pack",
    "Compressor::getUnpackedLength",
];
#[allow(clippy::declare_interior_mutable_const)]
const ZERO: AtomicU64 = AtomicU64::new(0);
static CALLS: [AtomicU64; N] = [ZERO; N];
static FELL_BACK: [AtomicU64; N] = [ZERO; N];

fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("FC_HYBRID").is_ok_and(|v| v == "off"))
}

/// The proof a statement ran on Rust: with `FC_HYBRID_LOG=<file>` in the
/// engine's environment the call counts are written there as they grow -
/// one line a function, `<name> calls=<n> fell_back=<n>`. (Every one of a
/// function's first 64 calls, then every 256th: a count read after the
/// engine has gone is at most 255 behind.)
fn count(which: usize, fell_back: bool) {
    static LOG: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    if fell_back {
        FELL_BACK[which].fetch_add(1, Ordering::Relaxed);
    }
    let n = CALLS[which].fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 64 || n % 256 == 0 || fell_back {
        if let Some(f) = LOG.get_or_init(|| std::env::var("FC_HYBRID_LOG").ok()) {
            let text: String = (0..NAMES.len())
                .map(|i| format!("{} calls={} fell_back={}\n", NAMES[i], CALLS[i].load(Ordering::Relaxed), FELL_BACK[i].load(Ordering::Relaxed)))
                .collect();
            let _ = std::fs::write(f, text);
        }
    }
}

fn guarded<T>(f: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok().flatten()
}

extern "C" {
    #[link_name = "__real__ZN3Jrd10Compressor6unpackEjPKhjPh"]
    fn real_unpack(in_len: u32, input: *const u8, out_len: u32, output: *mut u8) -> *mut u8;
    #[link_name = "__real__ZN3Jrd10Difference5applyEjjPh"]
    fn real_diff_apply(this: *mut u8, diff_len: u32, out_len: u32, output: *mut u8) -> u32;
    #[link_name = "__real__ZN3Jrd10Difference4makeEjPKhjS2_"]
    fn real_diff_make(this: *mut u8, len1: u32, rec1: *const u8, len2: u32, rec2: *const u8) -> u32;
    #[link_name = "__real__ZN3Jrd10Difference10makeNoDiffEj"]
    fn real_diff_make_no_diff(this: *mut u8, length: u32) -> u32;
}

/// `static UCHAR* Compressor::unpack(ULONG inLength, const UCHAR* input,
/// ULONG outLength, UCHAR* output)` - decompress a record into `output`
/// and return the address past its last byte.
///
/// # Safety
/// The engine's contract: `input` is `in_len` readable bytes, `output`
/// `out_len` writable ones.
#[export_name = "__wrap__ZN3Jrd10Compressor6unpackEjPKhjPh"]
pub unsafe extern "C" fn unpack(in_len: u32, input: *const u8, out_len: u32, output: *mut u8) -> *mut u8 {
    if off() {
        return real_unpack(in_len, input, out_len, output);
    }
    let src = std::slice::from_raw_parts(input, in_len as usize);
    let dst = std::slice::from_raw_parts_mut(output, out_len as usize);
    match guarded(|| fire_crab_ods::sqz::unpack_into(src, dst)) {
        Some(n) => {
            count(0, false);
            output.add(n)
        }
        // a stream this side does not take - truncated, or longer than the
        // buffer - is the engine's to judge: its own BUGCHECK 179
        None => {
            count(0, true);
            real_unpack(in_len, input, out_len, output)
        }
    }
}

// `class Difference { UCHAR m_differences[1024]; }` (sqz.h): the object IS
// its buffer, so `this` is the address of the differences.
use fire_crab_ods::tra::MAX_DIFFERENCES;

/// `ULONG Difference::apply(ULONG diffLength, ULONG outLength, UCHAR* output)`
/// - turn the record in `output` into its prior version, in place.
///
/// # Safety
/// `this` is a `Jrd::Difference`; `output` is `out_len` writable bytes.
#[export_name = "__wrap__ZN3Jrd10Difference5applyEjjPh"]
pub unsafe extern "C" fn diff_apply(this: *mut u8, diff_len: u32, out_len: u32, output: *mut u8) -> u32 {
    if off() || diff_len as usize > MAX_DIFFERENCES {
        return real_diff_apply(this, diff_len, out_len, output);
    }
    // a copy: the Rust side must not have written anything when it hands
    // the record back to the C++ (which raises the BUGCHECK)
    let diff = std::slice::from_raw_parts(this, diff_len as usize);
    let rec = std::slice::from_raw_parts_mut(output, out_len as usize);
    let mut work = rec.to_vec();
    match guarded(|| fire_crab_ods::tra::apply_differences_into(diff, &mut work)) {
        Some(n) => {
            rec.copy_from_slice(&work);
            count(1, false);
            n as u32
        }
        None => {
            count(1, true);
            real_diff_apply(this, diff_len, out_len, output)
        }
    }
}

/// `ULONG Difference::make(ULONG length1, const UCHAR* rec1, ULONG length2,
/// const UCHAR* rec2)` - 0 when the differences do not fit the object.
///
/// # Safety
/// `this` is a `Jrd::Difference`; the records are readable for their lengths.
#[export_name = "__wrap__ZN3Jrd10Difference4makeEjPKhjS2_"]
pub unsafe extern "C" fn diff_make(this: *mut u8, len1: u32, rec1: *const u8, len2: u32, rec2: *const u8) -> u32 {
    if off() {
        return real_diff_make(this, len1, rec1, len2, rec2);
    }
    let (r1, r2) = (std::slice::from_raw_parts(rec1, len1 as usize), std::slice::from_raw_parts(rec2, len2 as usize));
    match std::panic::catch_unwind(|| fire_crab_ods::tra::make_differences(r1, r2)) {
        Ok(made) => {
            count(2, false);
            match made {
                Some(d) => {
                    std::ptr::copy_nonoverlapping(d.as_ptr(), this, d.len());
                    d.len() as u32
                }
                None => 0,
            }
        }
        Err(_) => {
            count(2, true);
            real_diff_make(this, len1, rec1, len2, rec2)
        }
    }
}

/// `ULONG Difference::makeNoDiff(ULONG length)`.
///
/// # Safety
/// `this` is a `Jrd::Difference`.
#[export_name = "__wrap__ZN3Jrd10Difference10makeNoDiffEj"]
pub unsafe extern "C" fn diff_make_no_diff(this: *mut u8, length: u32) -> u32 {
    if off() {
        return real_diff_make_no_diff(this, length);
    }
    count(3, false);
    match fire_crab_ods::tra::make_no_differences(length as usize) {
        Some(d) => {
            std::ptr::copy_nonoverlapping(d.as_ptr(), this, d.len());
            d.len() as u32
        }
        None => 0,
    }
}

/// `struct IndexNode` (btn.h) as the engine's compiler lays it out; the
/// offsets are held by `btn.layout` in crates/cxx/tests/internal.rs.
#[repr(C)]
pub struct IndexNode {
    node_pointer: *mut u8,
    prefix: u16,
    length: u16,
    page_number: u32,
    data: *mut u8,
    record_number: i64,
    record_number_valid: bool,
    _pad: [u8; 7], // RecordNumber is { SINT64 value; bool valid; }: 16 bytes
    is_end_bucket: bool,
    is_end_level: bool,
}
const _: () = assert!(
    std::mem::offset_of!(IndexNode, data) == 16
        && std::mem::offset_of!(IndexNode, record_number) == 24
        && std::mem::offset_of!(IndexNode, is_end_bucket) == 40
        && std::mem::offset_of!(IndexNode, is_end_level) == 41
        && std::mem::size_of::<IndexNode>() == 48
);

extern "C" {
    #[link_name = "__real__ZN3Jrd9IndexNode9writeNodeEPhbb"]
    fn real_write_node(this: *mut IndexNode, page_pointer: *mut u8, leaf: bool, with_data: bool) -> *mut u8;
    #[link_name = "__real__ZNK3Jrd9IndexNode11getNodeSizeEb"]
    fn real_node_size(this: *const IndexNode, leaf: bool) -> u16;
    #[link_name = "__real__ZN3Jrd9IndexNode13computePrefixEPKhtS2_t"]
    fn real_compute_prefix(prev: *const u8, prev_len: u16, key: *const u8, len: u16) -> u16;
}

/// The two-byte forms hold 14 bits; past that the engine's own code is
/// the judge (its size and its writer disagree there).
fn header_of(n: &IndexNode, leaf: bool) -> Option<([u8; 16], usize)> {
    (n.prefix < 0x4000 && n.length < 0x4000).then(|| {
        fire_crab_ods::btr::node_header(leaf, n.is_end_level, n.is_end_bucket, n.prefix, n.length, n.record_number, n.page_number)
    })
}

/// `UCHAR* IndexNode::writeNode(UCHAR* pagePointer, bool leafNode, bool
/// withData)` - lay the node down and answer the address past it. With
/// `withData` false the key bytes are already on the page, possibly
/// where the header goes: they are moved first.
///
/// # Safety
/// `this` is a `Jrd::IndexNode`; the page has room for the node.
#[export_name = "__wrap__ZN3Jrd9IndexNode9writeNodeEPhbb"]
pub unsafe extern "C" fn write_node(this: *mut IndexNode, page_pointer: *mut u8, leaf: bool, with_data: bool) -> *mut u8 {
    let head = if off() { None } else { header_of(&*this, leaf) };
    let Some((head, n)) = head else {
        if !off() {
            count(4, true);
        }
        return real_write_node(this, page_pointer, leaf, with_data);
    };
    count(4, false);
    let node = &mut *this;
    node.node_pointer = page_pointer;
    let length = node.length as usize;
    if !with_data {
        std::ptr::copy(node.data, page_pointer.add(n), length);
    }
    std::ptr::copy_nonoverlapping(head.as_ptr(), page_pointer, n);
    if node.is_end_level {
        return page_pointer.add(n);
    }
    if with_data {
        std::ptr::copy_nonoverlapping(node.data, page_pointer.add(n), length);
    }
    page_pointer.add(n + length)
}

/// `USHORT IndexNode::getNodeSize(bool leafNode) const`.
///
/// # Safety
/// `this` is a `Jrd::IndexNode`.
#[export_name = "__wrap__ZNK3Jrd9IndexNode11getNodeSizeEb"]
pub unsafe extern "C" fn node_size(this: *const IndexNode, leaf: bool) -> u16 {
    let head = if off() { None } else { header_of(&*this, leaf) };
    match head {
        Some((_, n)) => {
            count(5, false);
            // an end-of-level marker is its one byte; `length` is not read
            if (*this).is_end_level { n as u16 } else { n as u16 + (*this).length }
        }
        None => {
            if !off() {
                count(5, true);
            }
            real_node_size(this, leaf)
        }
    }
}

/// `static USHORT IndexNode::computePrefix(const UCHAR* prevString, USHORT
/// prevLength, const UCHAR* string, USHORT length)`.
///
/// # Safety
/// Both strings are readable for their lengths.
#[export_name = "__wrap__ZN3Jrd9IndexNode13computePrefixEPKhtS2_t"]
pub unsafe extern "C" fn compute_prefix(prev: *const u8, prev_len: u16, key: *const u8, len: u16) -> u16 {
    if off() {
        return real_compute_prefix(prev, prev_len, key, len);
    }
    count(6, false);
    if prev_len == 0 || len == 0 {
        return 0;
    }
    fire_crab_ods::btr::compute_prefix(std::slice::from_raw_parts(prev, prev_len as usize), std::slice::from_raw_parts(key, len as usize)) as u16
}

/// `struct IndexJumpNode` (btn.h); the offsets are held by
/// `btn.jump_layout` in crates/cxx/tests/internal.rs.
#[repr(C)]
pub struct IndexJumpNode {
    node_pointer: *mut u8,
    prefix: u16,
    length: u16,
    offset: u16,
    data: *mut u8,
}
const _: () = assert!(
    std::mem::offset_of!(IndexJumpNode, offset) == 12
        && std::mem::offset_of!(IndexJumpNode, data) == 16
        && std::mem::size_of::<IndexJumpNode>() == 24
);

extern "C" {
    #[link_name = "__real__ZN3Jrd13IndexJumpNode12readJumpNodeEPh"]
    fn real_read_jump_node(this: *mut IndexJumpNode, page_pointer: *mut u8) -> *mut u8;
    #[link_name = "__real__ZN3Jrd13IndexJumpNode13writeJumpNodeEPh"]
    fn real_write_jump_node(this: *mut IndexJumpNode, page_pointer: *mut u8) -> *mut u8;
    #[link_name = "__real__ZNK3Jrd13IndexJumpNode15getJumpNodeSizeEv"]
    fn real_jump_node_size(this: *const IndexJumpNode) -> u16;
}

/// `UCHAR* IndexJumpNode::readJumpNode(UCHAR* pagePointer)` - read the
/// jump node there into `this` and answer the address past it.
///
/// # Safety
/// `this` is a `Jrd::IndexJumpNode`; `pagePointer` is a jump node on an
/// index page (at most six header bytes are read before its data).
#[export_name = "__wrap__ZN3Jrd13IndexJumpNode12readJumpNodeEPh"]
pub unsafe extern "C" fn read_jump_node(this: *mut IndexJumpNode, page_pointer: *mut u8) -> *mut u8 {
    if off() {
        return real_read_jump_node(this, page_pointer);
    }
    // the header is one to six bytes; read only as far as its own
    // continuation bits say, never past it
    let mut head = [0u8; 6];
    let mut n = 0;
    for _ in 0..2 {
        head[n] = *page_pointer.add(n);
        n += 1;
        if head[n - 1] & 0x80 != 0 {
            head[n] = *page_pointer.add(n);
            n += 1;
        }
    }
    head[n] = *page_pointer.add(n);
    head[n + 1] = *page_pointer.add(n + 1);
    // the data is not read here: a slice of the header alone decodes it
    let prefix_len = fire_crab_ods::btr::read_jump_header(&head);
    count(7, false);
    let node = &mut *this;
    node.node_pointer = page_pointer;
    node.prefix = prefix_len.0;
    node.length = prefix_len.1;
    node.offset = prefix_len.2;
    node.data = page_pointer.add(n + 2);
    node.data.add(node.length as usize)
}

/// `UCHAR* IndexJumpNode::writeJumpNode(UCHAR* pagePointer)`.
///
/// # Safety
/// `this` is a `Jrd::IndexJumpNode`; the page has room for the node.
#[export_name = "__wrap__ZN3Jrd13IndexJumpNode13writeJumpNodeEPh"]
pub unsafe extern "C" fn write_jump_node(this: *mut IndexJumpNode, page_pointer: *mut u8) -> *mut u8 {
    let node = &mut *this;
    // past 14 bits the engine's writer drops bits its size counted: its
    // own code is the judge there
    if off() || node.prefix >= 0x4000 || node.length >= 0x4000 {
        if !off() {
            count(8, true);
        }
        return real_write_jump_node(this, page_pointer);
    }
    count(8, false);
    let (head, n) = fire_crab_ods::btr::jump_node_header(node.prefix, node.length, node.offset);
    node.node_pointer = page_pointer;
    let length = node.length as usize;
    // header first, then the engine's memmove of the data, in its order
    std::ptr::copy_nonoverlapping(head.as_ptr(), page_pointer, n);
    std::ptr::copy(node.data, page_pointer.add(n), length);
    page_pointer.add(n + length)
}

/// `USHORT IndexJumpNode::getJumpNodeSize() const`.
///
/// # Safety
/// `this` is a `Jrd::IndexJumpNode`.
#[export_name = "__wrap__ZNK3Jrd13IndexJumpNode15getJumpNodeSizeEv"]
pub unsafe extern "C" fn jump_node_size(this: *const IndexJumpNode) -> u16 {
    if off() {
        return real_jump_node_size(this);
    }
    count(9, false);
    fire_crab_ods::btr::jump_node_size((*this).prefix, (*this).length) as u16
}

// `class Compressor` (sqz.h): `HalfStaticArray<int, 256> m_runs` - the
// pool, 256 inline ints, count, capacity, data - then `m_length`. The
// offsets are held by `sqz.layout` in crates/cxx/tests/internal.rs.
const COMPRESSOR_RUN_COUNT: usize = 1032;
const COMPRESSOR_RUN_DATA: usize = 1040;
const COMPRESSOR_LENGTH: usize = 1048;

extern "C" {
    #[link_name = "__real__ZNK3Jrd10Compressor4packEPKhPh"]
    fn real_pack(this: *const u8, input: *const u8, output: *mut u8);
    #[link_name = "__real__ZN3Jrd10Compressor17getUnpackedLengthEjPKh"]
    fn real_unpacked_length(in_len: u32, input: *const u8) -> u32;
}

/// `void Compressor::pack(const UCHAR* input, UCHAR* output) const` -
/// write the record the compressor was made for.
///
/// The object holds the C++ constructor's run list. Rust makes its own
/// decision for the same bytes (`sqz::store_runs`) and, when that is the
/// list the object holds, writes the record from it. When it is not,
/// the record is written from the object's list all the same and the
/// call is counted as fallen back: that is a compressor the engine
/// truncated to fill a page with a fragment (its list no longer covers
/// the whole record), or a disagreement.
///
/// # Safety
/// `this` is a `Jrd::Compressor`; `input` is the record it was made for
/// (or the part its truncated runs cover); `output` has
/// `getPackedLength()` bytes.
#[export_name = "__wrap__ZNK3Jrd10Compressor4packEPKhPh"]
pub unsafe extern "C" fn pack(this: *const u8, input: *const u8, output: *mut u8) {
    if off() {
        return real_pack(this, input, output);
    }
    let count = (this.add(COMPRESSOR_RUN_COUNT) as *const u32).read() as usize;
    let length = (this.add(COMPRESSOR_LENGTH) as *const u32).read() as usize;
    if count == 0 {
        // stored raw; nothing here says how long the record was to check
        // that decision (the constructor is compared in tests/internal.rs)
        std::ptr::copy_nonoverlapping(input, output, length);
        self::count(10, false);
        return;
    }
    let data = (this.add(COMPRESSOR_RUN_DATA) as *const *const i32).read();
    let theirs: Vec<i64> = std::slice::from_raw_parts(data, count).iter().map(|&r| r as i64).collect();
    let covered: usize = theirs.iter().map(|r| r.unsigned_abs() as usize).sum();
    let record = std::slice::from_raw_parts(input, covered);
    let out = std::slice::from_raw_parts_mut(output, length);
    let (ours_len, ours) = fire_crab_ods::sqz::store_runs(record);
    let agreed = ours_len == length && ours == theirs;
    match fire_crab_ods::sqz::encode_runs(&theirs, record, out) {
        Some(n) if n == length => self::count(10, !agreed),
        // a list that does not fill its own length: the engine's to write
        _ => {
            self::count(10, true);
            real_pack(this, input, output)
        }
    }
}

/// `static ULONG Compressor::getUnpackedLength(ULONG inLength, const
/// UCHAR* input)` - validation's question of every record.
///
/// # Safety
/// `input` is `in_len` readable bytes.
#[export_name = "__wrap__ZN3Jrd10Compressor17getUnpackedLengthEjPKh"]
pub unsafe extern "C" fn unpacked_length(in_len: u32, input: *const u8) -> u32 {
    if off() {
        return real_unpacked_length(in_len, input);
    }
    count(11, false);
    fire_crab_ods::sqz::unpacked_length(std::slice::from_raw_parts(input, in_len as usize))
}
