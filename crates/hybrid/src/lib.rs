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

/// (mangled C++ symbol, what it is, the Rust that replaces it)
#[no_mangle]
pub static FC_HYBRID_REPLACED: &str = "\
_ZN3Jrd10Compressor6unpackEjPKhjPh|Jrd::Compressor::unpack (sqz.cpp)|fire_crab_ods::sqz::unpack_into\n";

static CALLS: AtomicU64 = AtomicU64::new(0);
static FELL_BACK: AtomicU64 = AtomicU64::new(0);

fn off() -> bool {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OFF.get_or_init(|| std::env::var("FC_HYBRID").is_ok_and(|v| v == "off"))
}

/// The proof a statement ran on Rust: with `FC_HYBRID_LOG=<file>` in the
/// engine's environment the call counts are written there as they grow.
fn count() {
    let n = CALLS.fetch_add(1, Ordering::Relaxed) + 1;
    if n == 1 || n % 256 == 0 {
        if let Ok(f) = std::env::var("FC_HYBRID_LOG") {
            let _ = std::fs::write(
                f,
                format!("Compressor::unpack calls={} fell_back={}\n", n, FELL_BACK.load(Ordering::Relaxed)),
            );
        }
    }
}

extern "C" {
    #[link_name = "__real__ZN3Jrd10Compressor6unpackEjPKhjPh"]
    fn real_unpack(in_len: u32, input: *const u8, out_len: u32, output: *mut u8) -> *mut u8;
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
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fire_crab_ods::sqz::unpack_into(src, dst))) {
        Ok(Some(n)) => {
            count();
            output.add(n)
        }
        // a stream this side does not take - truncated, or longer than the
        // buffer - is the engine's to judge: its own BUGCHECK 179
        _ => {
            FELL_BACK.fetch_add(1, Ordering::Relaxed);
            count();
            real_unpack(in_len, input, out_len, output)
        }
    }
}
