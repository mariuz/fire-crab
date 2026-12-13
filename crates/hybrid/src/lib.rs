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
";

const NAMES: [&str; 4] = ["Compressor::unpack", "Difference::apply", "Difference::make", "Difference::makeNoDiff"];
static CALLS: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];
static FELL_BACK: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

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
