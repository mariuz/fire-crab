//! B-tree WRITE: index maintenance, converted from `BTR_insert`/
//! `insert_node`/`split_and_insert` (btr.cpp) and the key transform in
//! `compress` (btr.cpp:3444) with `make_int64_key` (btr.cpp:7056).
//!
//! Key encoding, byte-exact per itype (DFW_assign_index_type,
//! dfw.epp:1236 picks the itype from the field type):
//!   - NULL: zero-length key (ascending; compress: "ASC NULLs are
//!     stored with no data")
//!   - idx_string: the value's bytes with trailing pads (spaces)
//!     stripped, a fully-padded/empty value collapsing to ONE pad byte
//!   - idx_numeric (SMALLINT/INTEGER, incl. scaled): the value as a
//!     double, big-endian bytes, negatives complemented / positives
//!     sign-flipped, trailing zero bytes chopped (min 1)
//!   - idx_numeric2 (BIGINT/INT64 numerics): INT64_KEY - the scale-
//!     normalized (int64_scale_control, btr.cpp:137) quotient by 10^4
//!     as a double plus the remainder as a SHORT; 8 BE double bytes
//!     (complement/flip as above) + 2 BE short bytes with the short's
//!     sign bit flipped; zero-chop from the tail
//!   - idx_sql_date/time/timestamp/boolean: the raw integer big-endian
//!     with the top bit flipped (two's complement order trick)
//!
//! Page maintenance re-encodes WHOLE pages canonically: nodes carry
//! prefix compression against their predecessor (btn.h writeNode's
//! exact varint layout - flags<<5 | recno low bits, 7-bit continuation
//! at shifts 5/12/19/26/33, non-leaf varint page number, 14-bit prefix
//! and length with the 0/1-length flag shortcuts), `btr_prefix_total`
//! is the sum of prefixes, and the jump table is the one the engine's
//! `generate_jump_nodes` would lay over the same nodes at the page's
//! `btr_jump_interval` (readers position the first node at BTR_SIZE +
//! btr_jump_size).
//!
//! A full page splits exactly as `split_and_insert` does: the left
//! page keeps nodes below the midpoint and ends with an END_BUCKET
//! node that IS the midpoint node; the right page starts with the
//! midpoint node prefix-0/full-key and takes the rest plus the old
//! terminator; siblings re-linked; the parent gains (midpoint key,
//! midpoint recno, right page). A root split makes a new root one
//! level up whose first node is the degenerate zero-length key to the
//! old root - and the index root page's `irt_root` is repointed.
//!
//! DELETE never touches indexes (the engine's VIO_erase does not -
//! entries outlive their records until garbage collection removes
//! both), and UPDATE only ADDS entries for changed keys (IDX_modify).

use crate::btr::{find_index_root, read_node, BtreePage, BTR_NODES_OFFSET};
use crate::format::Value;
use crate::pages::{PageHeader, PageType};
use crate::{u16_at, u32_at};

// itypes, btr.h:123-136
pub const IDX_NUMERIC: u16 = 0;
pub const IDX_STRING: u16 = 1;
/// `idx_offset_intl_range` (btr.h:141, `0x7FFF + idx_first_intl_string`):
/// an on-disk irtd itype at or above this encodes a TTYPE -
/// `itype - 32831` is `(collation << 8) | charset` (a WIN1252 default
/// collation stores 32884 = 32831 + 53, read off a live file). The
/// DEFAULT (binary) collation of a tabled single-byte charset keys
/// exactly like [IDX_METADATA] in that charset's codepage - measured off
/// a live engine index over WIN1252: 'café' keys [63,61,66,E9], 'a '
/// keys [61] (trailing 0x20 stripped), '' keys [00], '€' keys [80].
pub const IDX_OFFSET_INTL: u16 = 0x7FFF + 64;

/// The CHARACTER SET of an INTL itype whose key this crate can build:
/// the DEFAULT (binary) collation of a TABLED single-byte set. Any other
/// has its own weights ([intl_icu_ttype]).
pub fn intl_binary_charset(itype: u16) -> Option<u8> {
    if itype < IDX_OFFSET_INTL {
        return None;
    }
    let ttype = itype - IDX_OFFSET_INTL;
    let (charset, collation) = ((ttype & 0xFF) as u8, ttype >> 8);
    let own = collation == 0 || crate::coll::is_default_twin(ttype);
    if own && crate::intl::tabled(charset) {
        Some(charset)
    } else {
        None
    }
}

/// The ttype of an INTL itype whose collation is one with a rule here
/// ([crate::coll::icu_strength_of_ttype]): a built-in one, or one the
/// database declares
/// ([crate::coll::set_user_collations]).
pub fn intl_icu_ttype(itype: u16) -> Option<u16> {
    let ttype = itype.checked_sub(IDX_OFFSET_INTL)?;
    crate::coll::icu_strength_of_ttype(ttype).map(|_| ttype)
}
pub const IDX_METADATA: u16 = 4;
/// idx_byte_array - an OCTETS column's key: its raw bytes, trailing 0x00
/// (the set's pad) stripped, an empty value keyed [00] (measured on 2196
/// off an engine index: x'414200' and x'4142' both key 41 42, x'41422020'
/// keeps its blanks, x'' keys 00)
pub const IDX_BYTE_ARRAY: u16 = 3;
/// UNICODE_FSS at its default collation - idx_offset_intl + ttype 3. Its
/// bytes are UTF-8's, keyed exactly as [IDX_METADATA] keys them: 'ab' and
/// 'ab  ' both 61 62, '' 00 (measured on 2196)
pub const IDX_UNICODE_FSS: u16 = IDX_OFFSET_INTL + 3;
pub const IDX_SQL_DATE: u16 = 5;
pub const IDX_SQL_TIME: u16 = 6;
pub const IDX_TIMESTAMP: u16 = 7;
pub const IDX_NUMERIC2: u16 = 8;
pub const IDX_BOOLEAN: u16 = 9;
/// 128-bit integer keys at ODS >= 13.1 (btr.h:136, dfw.epp picks it
/// for `dtype_int128`)
pub const IDX_BCD: u16 = 13;

// irt_flags, ods.h:459-464
pub const IRT_UNIQUE: u16 = 1;
pub const IRT_DESCENDING: u16 = 2;
pub const IRT_FOREIGN: u16 = 4;
pub const IRT_PRIMARY: u16 = 8;
pub const IRT_EXPRESSION: u16 = 16;
pub const IRT_CONDITION: u16 = 32;

/// `int64_scale_control` (btr.cpp:137): normalize a scaled int64 by
/// the largest safe power of ten so equal values with different
/// declared scales map to the same key. (limit, factor, scale_change)
const INT64_SCALE_CONTROL: &[(u64, i64, i16)] = &[
    (922337203685470000, 1, 0),
    (92233720368547000, 10, 1),
    (9223372036854700, 100, 2),
    (922337203685470, 1000, 3),
    (92233720368548, 10000, 4),
    (9223372036855, 100000, 5),
    (922337203686, 1000000, 6),
    (92233720369, 10000000, 7),
    (9223372035, 100000000, 8),
    (922337204, 1000000000, 9),
    (92233721, 10000000000, 10),
    (9223373, 100000000000, 11),
    (922338, 1000000000000, 12),
    (92234, 10000000000000, 13),
    (9224, 100000000000000, 14),
    (923, 1000000000000000, 15),
    (93, 10000000000000000, 16),
    (10, 100000000000000000, 17),
    (1, 1000000000000000000, 18),
    (0, 0, 0),
];

/// `powerof10` (btr.cpp:127): index <= 0 looks up 10^-index, else
/// divides.
fn power_of_10(index: i32) -> f64 {
    if index <= 0 {
        10f64.powi(-index)
    } else {
        1.0 / 10f64.powi(index)
    }
}

/// The double-key tail of `compress` (btr.cpp:3946-3971): big-endian
/// bytes, negatives complemented (the four-SSHORT -x-1 loop is a
/// byte-wise NOT), positives sign-flipped, trailing zeros chopped down
/// to at least one byte.
fn double_key(d: f64) -> Vec<u8> {
    zero_chopped(&double_bytes(d)).to_vec()
}

/// [double_key] with its trailing zeros.
fn double_bytes(d: f64) -> [u8; 8] {
    let d = if d == 0.0 { 0.0 } else { d }; // -0 keys like +0 (CORE-3547)
    let mut k = d.to_be_bytes();
    if d < 0.0 {
        for b in k.iter_mut() {
            *b = !*b;
        }
    } else {
        k[0] ^= 0x80;
    }
    k
}

/// A key without its trailing zeros, one byte at the least.
fn zero_chopped(k: &[u8]) -> &[u8] {
    let mut n = k.len();
    while n > 1 && k[n - 1] == 0 {
        n -= 1;
    }
    &k[..n]
}

/// The integer keys (date/time/timestamp/boolean): big-endian with the
/// top bit flipped, zero-chopped.
fn flipped_int_key<const N: usize>(be: [u8; N]) -> Vec<u8> {
    zero_chopped(&top_bit_flipped(be)).to_vec()
}

fn top_bit_flipped<const N: usize>(mut be: [u8; N]) -> [u8; N] {
    be[0] ^= 0x80;
    be
}

/// `make_int64_key` (btr.cpp:7056) + the int64 emission and munging in
/// `compress`.
fn int64_key(raw: i64, scale: i16) -> Option<Vec<u8>> {
    // i64::MIN IS KEYED AS ZERO, and that is READ OFF THE ENGINE'S OWN
    // INDEX rather than derived. This used to abstain, on the reasoning
    // that `make_int64_key` NEGATES before choosing a scale factor and
    // negating i64::MIN overflows, so its choice "is not the
    // arithmetically correct one" - true, and it stopped one step too
    // early. What the engine actually WRITES was never looked at.
    //
    // Written by the engine, one value per database, dumped with
    // `fcstat index-walk`:
    //
    //     -9223372036854775808 -> 800000000000000080
    //                        0 -> 800000000000000080
    //     -9223372036854775807 -> 3cf5c91d14e3bcd76951
    //                        1 -> bf1a36e2eb1c432d80
    //                       -1 -> 40e5c91d14e3bcd280
    //
    // THE ENGINE FILES i64::MIN UNDER ZERO'S KEY. The overflow does not
    // merely perturb the scale choice - it sends the loop one bucket
    // further, and `q *= 10` on i64::MIN wraps to exactly 0 (10 * 2^63
    // is a multiple of 2^64), so both the double and the short part come
    // out zero. `0 / powerof10(scale)` is zero at every scale, which is
    // why this needs no scale of its own.
    //
    // It is a DEFECT and it is observable in the engine ALONE: equality
    // finds the row (both sides compute the same wrong key) while every
    // RANGE misses it, because the entry sits at zero's position. On the
    // engine, `A < -9223372036854775807` answers nothing though the row
    // exists, and `A+0 < -9223372036854775807` - the same predicate, no
    // index - returns it.
    //
    // Matching it is not endorsing it: a key is an ADDRESS in a shared
    // file. A row fire-crab writes under a different address is a row
    // the engine's own lookups cannot find, which is a lost record
    // rather than a slower one.
    if raw == i64::MIN {
        return int64_key(0, scale);
    }
    let mut n = 0;
    let uq = raw.unsigned_abs();
    while uq < INT64_SCALE_CONTROL[n].0 {
        n += 1;
    }
    let q = raw.wrapping_mul(INT64_SCALE_CONTROL[n].1);
    let scale = scale - INT64_SCALE_CONTROL[n].2;
    let d_part = ((q / 10000) as f64) / power_of_10(scale as i32);
    let s_part = (q % 10000) as i16;

    let mut k = Vec::with_capacity(10);
    k.extend_from_slice(&d_part.to_be_bytes());
    k.extend_from_slice(&s_part.to_be_bytes());
    if d_part < 0.0 {
        for b in k[0..8].iter_mut() {
            *b = !*b;
        }
    } else {
        k[0] ^= 0x80;
    }
    k[8] ^= 0x80; // the short part's sign flip (btr.cpp:3961)
    while k.len() > 1 && *k.last().unwrap() == 0 {
        k.pop();
    }
    Some(k)
}

/// The key of a text under an ICU collation. The engine keys a UNIQUE
/// index by the collation's EQUALITY (`INTL_KEY_UNIQUE`: 'abc' and 'ABC'
/// are one key under `UNICODE_CI`) and any other by its full SORT key
/// (`INTL_KEY_SORT`), so that the index can also give the order
/// (btr.cpp:2661, unicode_util.cpp `stringToKey`). The trailing 00s go as
/// every key's do, and an empty value is one 00.
fn icu_index_key(ttype: u16, value: &Value, unique: bool) -> Option<Vec<u8>> {
    let Value::Text(s) = value else { return None };
    let rule = if unique { crate::coll::distinct_ttype(ttype) } else { crate::coll::sort_ttype(ttype) };
    let rule = crate::coll::icu_strength_of_ttype(rule)?;
    // a character the collation's set has not has no key in it
    if rule.narrow().is_some_and(|n| n.bytes(s).is_none()) {
        return None;
    }
    // no text at all has no key (`stringToKey` answers 0 before it asks
    // ICU, whose own key of it is the bare level separators)
    let nothing = if rule.pads() { s.trim_end_matches(' ').is_empty() } else { s.is_empty() };
    let mut key = if nothing { Vec::new() } else { crate::coll::icu_key(s, rule) };
    while key.len() > 1 && key.last() == Some(&0) {
        key.pop();
    }
    if key.is_empty() {
        key.push(0);
    }
    Some(key)
}

/// The band (`lo`, `hi`) of an index's keys that holds every value EQUAL to
/// `text` under the ICU collation its one segment is keyed by - each bound
/// with whether it is in the band. The engine reads the same through
/// `INTL_KEY_PARTIAL` where the sort key says more than the equality does
/// (`TEXTTYPE_SEPARATE_UNIQUE`, Retrieval.cpp:1011); the comparison still
/// decides each row. `None`: no such band, read the relation.
#[allow(clippy::type_complexity)]
pub fn icu_equal_band(itype: u16, text: &str, descending: bool, unique: bool) -> Option<((Vec<u8>, bool), (Vec<u8>, bool))> {
    let ttype = intl_icu_ttype(itype)?;
    let st = crate::coll::icu_strength_of_ttype(ttype)?;
    // a value of blanks alone is keyed as no weights at all, and so could a
    // value of ignorable characters compare equal to it: not a band
    let mut base = st.base_key(text);
    if !(unique || st.sorts_as_it_compares()) {
        let mut base = base?;
        if descending {
            base.iter_mut().for_each(|b| *b = !*b);
            let mut lo = base.clone();
            // (the last byte is the complement of the 01)
            *lo.last_mut()? -= 1;
            return Some(((lo, false), (base, true)));
        }
        let mut hi = base.clone();
        *hi.last_mut()? += 1;
        return Some(((base, true), (hi, false)));
    }
    if st.sorts_as_it_compares() {
        base = Some(Vec::new());
    }
    base?;
    let v = Value::Text(text.to_string());
    let (k, _) = build_index_key(&[KeySeg { itype, value: &v, scale: 0, charset: 0 }], descending, unique)?;
    Some(((k.clone(), true), (k, true)))
}

/// Encode one column value as an index key for `itype` (ascending,
/// single segment). None = a value/itype pairing this conversion does
/// not cover - the caller must refuse the statement, never guess.
pub fn index_key(itype: u16, value: &Value, scale: i8, charset: u8) -> Option<Vec<u8>> {
    if matches!(value, Value::Null) {
        return Some(Vec::new()); // ASC NULL: no data
    }
    match itype {
        IDX_STRING => {
            let Value::Text(s) = value else { return None };
            // a TABLED single-byte column (WIN1252, ISO8859_1) keys its
            // CODEPAGE bytes - the bytes the write path stored, the bytes
            // the engine's own keys hold. A character with no image in
            // the set has no key: answering None SCANS, where a UTF-8
            // key would land elsewhere in the tree and silently MISS the
            // row (the LEFT-join law: a missed inner is a wrong answer).
            // A BYTE-CARRIER column (NONE/OCTETS/ASCII) keys its carrier
            // bytes - the raw stored bytes, measured off a live engine
            // index ([72,61,74,E9] for a raw-byte 'rat\u{e9}').
            let owned: Vec<u8>;
            let bytes: &[u8] = if crate::intl::byte_carrier(charset) {
                match crate::intl::carrier_encode(s) {
                    Some(v) => {
                        owned = v;
                        &owned
                    }
                    None => return None,
                }
            } else {
                match crate::intl::encode_text(charset, s) {
                    Err(_) => return None,
                    Ok(Some(v)) => {
                        owned = v;
                        &owned
                    }
                    Ok(None) => s.as_bytes(),
                }
            };
            let trimmed = bytes.trim_ascii_end_matches();
            Some(if trimmed.is_empty() { vec![b' '] } else { trimmed.to_vec() })
        }
        IDX_BYTE_ARRAY => {
            let Value::Text(s) = value else { return None };
            let bytes = crate::intl::carrier_encode(s)?;
            let mut end = bytes.len();
            while end > 0 && bytes[end - 1] == 0 {
                end -= 1;
            }
            Some(if end == 0 { vec![0] } else { bytes[..end].to_vec() })
        }
        IDX_METADATA | IDX_UNICODE_FSS => {
            // INTL_string_to_key ttype_metadata (intl.cpp:949): plain
            // bytes, trailing spaces stripped (metadata text is UTF8
            // already); compress's empty-value pad for a non-idx_string
            // itype is 0x00, not the blank (btr.cpp:3593)
            let Value::Text(s) = value else { return None };
            let trimmed = s.as_bytes().trim_ascii_end_matches();
            Some(if trimmed.is_empty() { vec![0] } else { trimmed.to_vec() })
        }
        // an INTL itype with the DEFAULT (binary) collation: the
        // codepage's bytes, trailing 0x20 stripped, empty keyed [00] -
        // IDX_METADATA's shape in the column's own character set
        // (measured off a live engine index, see IDX_FIRST_INTL)
        it if intl_binary_charset(it).is_some() => {
            let cs = intl_binary_charset(it).unwrap();
            let Value::Text(s) = value else { return None };
            let owned = match crate::intl::encode_text(cs, s) {
                Ok(Some(v)) => v,
                // an unmappable (or untabled) search key has no image in
                // the tree: None SCANS, where a UTF-8 key would MISS
                _ => return None,
            };
            let trimmed = owned.trim_ascii_end_matches();
            Some(if trimmed.is_empty() { vec![0] } else { trimmed.to_vec() })
        }
        IDX_NUMERIC => {
            // MOV_get_double of a scaled exact numeric. It DIVIDES by
            // the power of ten; multiplying by 10^-n is a DIFFERENT
            // DOUBLE in the last ulp for most raws, and a key that
            // differs in one bit is a key the engine never wrote. At
            // scale 1 the raws that disagreed were 3, 6, 7, 12, 14, 17,
            // ... - so a DECIMAL(9,1) column lost about a third of its
            // values from every index that held it, in both directions:
            // retrieval could not find them and the ENGINE could not
            // find what fire-crab wrote.
            let d = match value {
                Value::Int(v) => *v as f64,
                Value::Scaled(raw, s) if *s < 0 => {
                    *raw as f64 / 10f64.powi(-(*s as i32))
                }
                Value::Scaled(raw, s) => *raw as f64 * 10f64.powi(*s as i32),
                Value::Double(d) => *d,
                // a FLOAT column decodes to its own value form (kept
                // apart from Double for printing), and rejecting it here
                // meant every candidate from an index holding one failed
                // verification - the index returned the EMPTY SET
                Value::Float(f) => *f as f64,
                Value::Rounded(raw, s) => *raw as f64 / 10f64.powi(-(*s as i32)),
                _ => return None,
            };
            Some(double_key(d))
        }
        IDX_NUMERIC2 => {
            let (raw, s) = match value {
                Value::Int(v) => (*v, scale as i16),
                Value::Scaled(raw, s) => (*raw, *s as i16),
                _ => return None,
            };
            int64_key(raw, s)
        }
        IDX_SQL_DATE => {
            let Value::Date(d) = value else { return None };
            Some(flipped_int_key(d.to_be_bytes()))
        }
        IDX_SQL_TIME => {
            let Value::Time(t) = value else { return None };
            Some(flipped_int_key(t.to_be_bytes()))
        }
        IDX_TIMESTAMP => {
            let Value::Timestamp(d, t) = value else { return None };
            let v = *d as i64 * 86_400 * 10_000 + *t as i64;
            Some(flipped_int_key(v.to_be_bytes()))
        }
        IDX_BOOLEAN => {
            let Value::Bool(b) = value else { return None };
            Some(vec![if *b { 0x81 } else { 0x80 }])
        }
        IDX_BCD => {
            let (raw, s) = match value {
                Value::Int(v) => (*v as i128, scale),
                Value::Scaled(raw, s) => (*raw as i128, *s),
                Value::Int128(raw, s) => (*raw, *s),
                _ => return None,
            };
            Some(int128_bcd_key(raw, s as i32))
        }
        _ => None,
    }
}

/// `Int128::makeIndexKey` (Int128.cpp:656) + `Decimal128::makeBcdKey`
/// (DecFloat.cpp:1068), ported byte for byte: the value's decimal
/// digits, normalized (leading zeros shifted out with the exponent
/// compensated, trailing zeros trimmed), behind a 2-byte biased
/// sign-folded exponent; a negative value nine's-complements its
/// digits (last digit pre-decremented) and negates the exponent so
/// the whole key stays order-preserving under unsigned byte compare;
/// the digits pack 3-per-10-bits, the trailing partial byte kept only
/// when nonzero. BIAS 128 and PMAX 39 - Int128.h declares TWO Int128
/// classes and the built one uses 39 (an i128's 39 digits fill the
/// coefficient exactly; the PMAX-38 twin would not survive the live
/// engine's own 39-digit inserts, which it does). At most 19 bytes.
pub fn int128_bcd_key(v: i128, mut exp: i32) -> Vec<u8> {
    const PMAX: usize = 39;
    const BIAS: i32 = 128;
    let mut coeff = [0u8; PMAX + 2];
    let mut u = v.unsigned_abs();
    let mut c = PMAX;
    while u > 0 {
        c -= 1;
        coeff[c] = (u % 10) as u8;
        u /= 10;
    }
    // digits(): shift out leading zeros (exponent compensated by the
    // implied trailing zeros the shift creates), trim trailing zeros
    let mut dig = 0usize;
    for i in 0..PMAX {
        if coeff[i] != 0 {
            if i > 0 {
                coeff.copy_within(i..PMAX, 0);
                for z in &mut coeff[PMAX - i..PMAX] {
                    *z = 0;
                }
                exp -= i as i32;
            }
            let mut n = PMAX - i;
            while coeff[n - 1] == 0 {
                n -= 1;
            }
            dig = n;
            break;
        }
    }
    let neg = v < 0;
    let mut e = exp + (BIAS + 1);
    if dig == 0 {
        e = 0;
    }
    if neg {
        e = -e;
    }
    e += 2 * (BIAS + 1); // make it positive
    let mut out = vec![(e >> 8) as u8, (e & 0xff) as u8];
    if neg && dig > 0 {
        coeff[dig - 1] -= 1;
        for d in &mut coeff[..dig] {
            *d = 9 - *d;
        }
    }
    coeff[dig] = 0;
    coeff[dig + 1] = 0;
    // compress: 3 decimal digits (999) per 10 bits, via the shift table
    let table: [(u32, u32); 4] = [(2, 6), (4, 4), (6, 2), (8, 0)];
    let mut cur = 0u8;
    let mut t = 0usize;
    let mut p = 0usize;
    while p < dig {
        let val =
            (coeff[p] as u16) * 100 + (coeff[p + 1] as u16) * 10 + (coeff[p + 2] as u16);
        cur |= (val >> table[t].0) as u8;
        out.push(cur);
        cur = ((val as u32) << table[t].1) as u8;
        if table[t].1 == 0 {
            // The 4th group of the cycle completes a byte. Push it only
            // when it CARRIES something or when more digits follow: a
            // trailing zero byte here is one the engine's makeBcdKey
            // does not write, and a key one byte longer than the engine's
            // is a key that matches nothing. It needed a value whose last
            // 3-digit group lands at t == 3 AND is a multiple of 256 -
            // about 2 in 3000 random NUMERIC(38,6) values.
            if cur != 0 || p + 3 < dig {
                out.push(cur);
            }
            cur = 0;
            t = 0;
        } else {
            t += 1;
        }
        p += 3;
    }
    if cur != 0 {
        out.push(cur);
    }
    out
}

/// How many data bytes each compound-key group carries between the
/// segment-marker bytes (ods.h:631).
pub const STUFF_COUNT: usize = 4;

/// One segment of an index key: the value to encode, its itype, and
/// the column scale (INT64_KEY normalization needs it).
pub struct KeySeg<'a> {
    pub itype: u16,
    pub value: &'a Value,
    pub scale: i8,
    /// the column's character set (a text segment keys its CODEPAGE
    /// bytes for a tabled single-byte set; 0 = NONE keeps raw bytes)
    pub charset: u8,
}

/// Compress one segment the way `compress` (btr.cpp:3444) does for a
/// full-key build, pre-complement. Ascending NULL is zero bytes;
/// DESCENDING NULL is one 0x00 byte (btr.cpp:3463-3479 - so that the
/// post-complement 0xFF sorts NULLs apart from values). A descending
/// value whose first byte is 0x00 or 0x01 gets a 0x01 prepended
/// (btr.cpp:3603/3978: the pre-complement image of the 0xFE
/// end-value guard, which keeps values distinguishable from the NULL
/// marker after complement).
fn compress_seg(
    itype: u16,
    value: &Value,
    scale: i8,
    charset: u8,
    descending: bool,
    unique: bool,
) -> Option<Vec<u8>> {
    if matches!(value, Value::Null) {
        return Some(if descending { vec![0] } else { Vec::new() });
    }
    let mut k = match intl_icu_ttype(itype) {
        Some(ttype) => icu_index_key(ttype, value, unique)?,
        None => index_key(itype, value, scale, charset)?,
    };
    if descending && needs_escape(&k) {
        k.insert(0, 1);
        // (the trailing 00s go after the escape: an empty text's [00], its
        // pad, leaves the escape alone)
        if k == [1, 0] && (intl_icu_ttype(itype).is_some() || intl_binary_charset(itype).is_some()) {
            k.pop();
        }
    }
    Some(k)
}

/// A descending key that starts with 0 or 1 gets a 1 before it: the key
/// `[0]` is NULL's.
fn needs_escape(k: &[u8]) -> bool {
    matches!(k.first(), Some(0) | Some(1))
}

/// `BTR_key` (btr.cpp:2245) for a full key - the shape every insertion
/// builds. A single segment is the plain compressed value. A compound
/// key interleaves each segment's bytes with marker bytes: every group
/// is one marker byte - the number of segments REMAINING including the
/// current one (`idx_count - n`) - followed by up to [STUFF_COUNT]
/// data bytes, and the group left unfinished when a segment ends is
/// zero-padded to its full width before the next segment starts its
/// own group. A descending index complements the WHOLE assembled key
/// (markers and padding included - `BTR_complement_key` runs after
/// assembly). Returns the key and whether EVERY segment was NULL - the
/// engine exempts a key from unique enforcement only when it is
/// all-NULL (btr.cpp:5629 `key_all_nulls`); a partial-NULL compound
/// key still validates duplicates, as the multiseg differential
/// proved against the live engine.
///
/// `unique` is the index's own flag: a text under an ICU collation has
/// another key in a unique index ([icu_index_key]).
pub fn build_index_key(segs: &[KeySeg<'_>], descending: bool, unique: bool) -> Option<(Vec<u8>, bool)> {
    let all_null = segs.iter().all(|s| matches!(s.value, Value::Null));
    let mut out;
    if segs.len() == 1 {
        out = compress_seg(segs[0].itype, segs[0].value, segs[0].scale, segs[0].charset, descending, unique)?;
    } else {
        out = Vec::new();
        let total = segs.len();
        let mut stuff = 0usize;
        for (n, seg) in segs.iter().enumerate() {
            // complete the previous segment's group with zeros
            while stuff > 0 {
                out.push(0);
                stuff -= 1;
            }
            let temp = compress_seg(seg.itype, seg.value, seg.scale, seg.charset, descending, unique)?;
            for &b in &temp {
                if stuff == 0 {
                    out.push((total - n) as u8);
                    stuff = STUFF_COUNT;
                }
                out.push(b);
                stuff -= 1;
            }
        }
    }
    if descending {
        for b in out.iter_mut() {
            *b = !*b;
        }
    }
    Some((out, all_null))
}

/// The band of a DESCENDING COMPOUND index whose LEADING segment equals
/// `first`'s value, in key space as [btr::lookup_range] walks it: `(lo,
/// exclusive)` and `(hi, inclusive)`.
///
/// Every row `(v, x, ..)` shares the first segment's groups, the zero fill
/// that completes its last group, and the second segment's marker byte -
/// a descending NULL is `[0]`, not empty, so the trailing segments always
/// open a group, and the key of `(v, NULL)` is NOT a prefix of the others.
/// That shared prefix, complemented, is `hi`: under [key_cmp_desc] a
/// shorter key pads with 0xFF, so the prefix sorts after every key that
/// extends it. `lo` is the prefix with its last byte one less, exclusive:
/// that byte is a complemented marker (at most 15), so never 0, and no
/// key between the two is outside the band.
pub fn desc_compound_leading_band(first: &KeySeg<'_>, total: usize, unique: bool) -> Option<(Vec<u8>, Vec<u8>)> {
    if total < 2 || total > 16 {
        return None;
    }
    let temp = compress_seg(first.itype, first.value, first.scale, first.charset, true, unique)?;
    let mut out = Vec::new();
    let mut stuff = 0usize;
    for &b in &temp {
        if stuff == 0 {
            out.push(total as u8);
            stuff = STUFF_COUNT;
        }
        out.push(b);
        stuff -= 1;
    }
    while stuff > 0 {
        out.push(0);
        stuff -= 1;
    }
    out.push((total - 1) as u8);
    for b in out.iter_mut() {
        *b = !*b;
    }
    let mut lo = out.clone();
    let last = lo.last_mut()?;
    *last = last.checked_sub(1)?;
    Some((lo, out))
}

/// What the segment behind the equal ones is held to ([key_band]).
pub enum Next<'a> {
    Nothing,
    /// from, to: a bound of NULL is none. `holds`: whether each is in it,
    /// asked of an index of one segment only
    Range { itype: u16, scale: i8, charset: u8, from: &'a Value, to: &'a Value, holds: (bool, bool) },
    /// a text key's first bytes
    Starts(&'a [u8]),
}

/// A bound of a band, and whether it is in it.
pub type Bound = Option<(Vec<u8>, bool)>;

/// The band of an index's keys whose first segments equal `equal` and whose
/// next is held to `next`, as [btr::lookup_range] walks it. It may hold more:
/// behind others an exclusive bound is taken as an inclusive one, and NULLs come before a
/// range without a lower bound - the condition decides each row.
///
/// A segment's bytes stand in groups of four behind the number of segments
/// left, the last filled with zeros where another segment follows; a NULL has
/// none in an ascending key. So the keys of one value are followed by a
/// smaller number, those of a longer one by the same.
pub fn key_band(equal: &[KeySeg<'_>], next: Next<'_>, total: usize, descending: bool, unique: bool) -> Option<(Bound, Bound)> {
    if total == 0 || total > 16 || equal.len() > total || equal.len() == total && !matches!(next, Next::Nothing) {
        return None;
    }
    let n = equal.len();
    if n == total {
        let (k, _) = build_index_key(equal, descending, unique)?;
        return Some((Some((k.clone(), true)), Some((k, true))));
    }
    // one segment's groups, the last left open
    let put = |out: &mut Vec<u8>, bytes: &[u8], left: usize| {
        for group in bytes.chunks(STUFF_COUNT) {
            if total > 1 {
                out.push(left as u8);
            }
            out.extend_from_slice(group);
        }
    };
    let fill = |out: &mut Vec<u8>, bytes: &[u8]| {
        if total > 1 && bytes.len() % STUFF_COUNT != 0 {
            out.resize(out.len() + STUFF_COUNT - bytes.len() % STUFF_COUNT, 0);
        }
    };
    let mut head = Vec::new();
    for (k, s) in equal.iter().enumerate() {
        let bytes = compress_seg(s.itype, s.value, s.scale, s.charset, descending, unique)?;
        put(&mut head, &bytes, total - k);
        fill(&mut head, &bytes);
    }
    let left = total - n;
    // ascending: from `lo` on, and before `hi`
    let behind_head = (n > 0).then(|| {
        let mut h = head.clone();
        h.push(left as u8 + 1);
        h
    });
    let (mut lo, mut hi, mut lo_in, mut hi_in) = ((n > 0).then(|| head.clone()), behind_head, true, false);
    match next {
        Next::Nothing => {}
        Next::Starts(p) => {
            if p.is_empty() || descending && needs_escape(p) {
                return None;
            }
            let mut from = head.clone();
            put(&mut from, p, left);
            let mut to = from.clone();
            while to.last() == Some(&0xFF) {
                to.pop();
            }
            *to.last_mut()? += 1;
            (lo, hi) = (Some(from), Some(to));
        }
        Next::Range { itype, scale, charset, from, to, holds } => {
            let of = |value: &Value| compress_seg(itype, value, scale, charset, descending, unique);
            if !matches!(from, Value::Null) {
                let mut k = head.clone();
                put(&mut k, &of(from)?, left);
                lo = Some(k);
                lo_in = holds.0 || total > 1;
            }
            if !matches!(to, Value::Null) {
                let bytes = of(to)?;
                let mut k = head;
                put(&mut k, &bytes, left);
                if total > 1 {
                    fill(&mut k, &bytes);
                    k.push(left as u8);
                } else {
                    hi_in = holds.1;
                }
                hi = Some(k);
            }
        }
    }
    if !descending {
        return Some((lo.map(|k| (k, lo_in)), hi.map(|k| (k, hi_in))));
    }
    // the complement turns the order round; a shorter key is filled with FF
    // there ([key_cmp_desc]), which is the zeros it is filled with here
    let turned = |k: Vec<u8>| k.into_iter().map(|b| !b).collect::<Vec<u8>>();
    Some((hi.map(|k| (turned(k), hi_in)), lo.map(|k| (turned(k), lo_in))))
}

/// The selectivity the index root keeps per segment.
pub fn segment_selectivities(file: &crate::Image, page_size: usize, rel: u16, index_id: u8, count: usize) -> Option<Vec<f32>> {
    let page = crate::page_at(file, page_size, file.root_page(rel)? as u32)?;
    let desc_off = u16_at(page, 24 + index_id as usize * 24 + 16) as usize;
    (0..count).map(|i| page.get(desc_off + i * 8 + 4..desc_off + i * 8 + 8).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))).collect()
}

/// [icu_equal_band] for the LEADING segment of a compound index: every
/// key of that segment's equal values, whatever the others hold. Where the
/// sort key says more than the equality, the keys that begin with the base
/// letters; where not, those of the one key.
#[allow(clippy::type_complexity)]
pub fn icu_equal_leading_band(itype: u16, text: &str, total: usize, descending: bool, unique: bool) -> Option<((Vec<u8>, bool), (Vec<u8>, bool))> {
    let st = crate::coll::icu_strength_of_ttype(intl_icu_ttype(itype)?)?;
    if !st.sorts_as_it_compares() {
        // (an ignorable-only text has no base, and no band)
        let base = st.base_key(text)?;
        if !unique {
            return leading_prefix_band(&base, total, descending);
        }
    }
    let v = Value::Text(text.to_string());
    let seg = KeySeg { itype, value: &v, scale: 0, charset: 0 };
    if descending {
        let (lo, hi) = desc_compound_leading_band(&seg, total, unique)?;
        return Some(((lo, false), (hi, true)));
    }
    // the segment's groups and the zero fill of its last
    let mut key = Vec::new();
    for group in compress_seg(itype, &v, 0, 0, false, unique)?.chunks(STUFF_COUNT) {
        key.push(total as u8);
        key.extend_from_slice(group);
        key.resize(key.len() + STUFF_COUNT - group.len(), 0);
    }
    // (the next bytes, if any, are a later segment's marker, below `total`;
    // a longer text's go on with `total`)
    let mut hi = key.clone();
    hi.push(total as u8);
    Some(((key, true), (hi, false)))
}

/// The band of an index whose LEADING segment's key begins with `prefix`:
/// `(lo, inclusive)`, `(hi, inclusive)` as [btr::lookup_range] walks it.
/// `prefix` is ascending bytes that every key wanted begins with - a text's
/// own, a collation's primary weights - grouped here as a compound key's
/// segments are, its last group left open. `None`: no such band.
#[allow(clippy::type_complexity)]
pub fn leading_prefix_band(prefix: &[u8], total: usize, descending: bool) -> Option<((Vec<u8>, bool), (Vec<u8>, bool))> {
    // (a descending key that starts with 0 or 1 is escaped, [needs_escape])
    if prefix.is_empty() || total == 0 || total > 16 || (descending && needs_escape(prefix)) {
        return None;
    }
    let mut key = Vec::with_capacity(prefix.len() + prefix.len() / STUFF_COUNT + 1);
    for (i, &b) in prefix.iter().enumerate() {
        if total > 1 && i % STUFF_COUNT == 0 {
            key.push(total as u8);
        }
        key.push(b);
    }
    if descending {
        // under [key_cmp_desc] a key sorts before its own prefix
        for b in key.iter_mut() {
            *b = !*b;
        }
        let mut lo = key.clone();
        let last = lo.last_mut()?;
        *last = last.checked_sub(1)?;
        return Some(((lo, false), (key, true)));
    }
    let mut hi = key.clone();
    let last = hi.last_mut()?;
    *last = last.checked_add(1)?;
    Some(((key, true), (hi, false)))
}

/// The band of the entries whose LEADING segment is NULL. An ascending
/// NULL keys as nothing - the first group is a later segment's, so its
/// marker is below `total` - and a descending one as `[0]`.
#[allow(clippy::type_complexity)]
pub fn leading_null_band(itype: u16, total: usize, descending: bool) -> Option<(Option<(Vec<u8>, bool)>, (Vec<u8>, bool))> {
    let null = KeySeg { itype, value: &Value::Null, scale: 0, charset: 0 };
    match (total, descending) {
        (1, _) => {
            let (key, _) = build_index_key(&[null], descending, false)?;
            Some((Some((key.clone(), true)), (key, true)))
        }
        (_, false) => Some((None, (vec![u8::try_from(total).ok()?], false))),
        (_, true) => {
            let (lo, hi) = desc_compound_leading_band(&null, total, false)?;
            Some((Some((lo, false)), (hi, true)))
        }
    }
}

trait TrimAsciiEnd {
    fn trim_ascii_end_matches(&self) -> &[u8];
}
impl TrimAsciiEnd for [u8] {
    fn trim_ascii_end_matches(&self) -> &[u8] {
        let mut end = self.len();
        while end > 0 && self[end - 1] == b' ' {
            end -= 1;
        }
        &self[..end]
    }
}

/// A node's key. A SHORT ONE LIVES IN THE NODE: a page is decoded whole
/// for every entry put into it, and an allocation for each of its several
/// hundred keys was half the time of an insert into an indexed table.
#[derive(Clone)]
enum Key {
    Short(u8, [u8; Key::SHORT]),
    Long(Vec<u8>),
}

impl Key {
    const SHORT: usize = 22;
}

impl From<&[u8]> for Key {
    fn from(k: &[u8]) -> Key {
        if k.len() > Key::SHORT {
            return Key::Long(k.to_vec());
        }
        let mut b = [0; Key::SHORT];
        b[..k.len()].copy_from_slice(k);
        Key::Short(k.len() as u8, b)
    }
}

impl std::ops::Deref for Key {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        match self {
            Key::Short(n, b) => &b[..*n as usize],
            Key::Long(k) => k,
        }
    }
}

impl PartialEq for Key {
    fn eq(&self, o: &Key) -> bool {
        self[..] == o[..]
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self[..].fmt(f)
    }
}

/// One decoded node of a page, key fully reconstructed.
#[derive(Clone, Debug)]
struct BtNode {
    key: Key,
    recno: u64,
    page: u32,
}

enum Terminator {
    /// rightmost page of its level
    Level,
    /// non-rightmost: the node that continues on the sibling
    Bucket(BtNode),
}

struct PageContent {
    level: u8,
    /// btr_jump_interval, carried from the page this content was read
    /// from (or split off); 0 = unknown, the default is used
    jump_interval: u16,
    sibling: u32,
    left_sibling: u32,
    nodes: Vec<BtNode>,
    term: Terminator,
}

fn load_page(file: &crate::Image, page_size: usize, no: u32) -> Option<BtreePage<'_>> {
    crate::page_at(file, page_size, no).and_then(BtreePage::decode)
}

/// Decode a page's full node list (keys prefix-decompressed).
fn decode_content(bp: &BtreePage) -> Option<PageContent> {
    let leaf = bp.level == 0;
    let bytes = bp.bytes();
    let mut at = bp.first_node();
    let mut key: Vec<u8> = Vec::new();
    let mut nodes = Vec::new();
    let term = loop {
        let n = read_node(bytes, at, leaf)?;
        if n.is_end_level {
            break Terminator::Level;
        }
        key.truncate(n.prefix as usize);
        key.extend_from_slice(bytes.get(n.data_at..n.data_at + n.length as usize)?);
        if n.is_end_bucket {
            break Terminator::Bucket(BtNode {
                key: key[..].into(),
                recno: n.record_number,
                page: n.page_number,
            });
        }
        nodes.push(BtNode { key: key[..].into(), recno: n.record_number, page: n.page_number });
        at = n.next_at;
    };
    Some(PageContent {
        level: bp.level,
        jump_interval: bp.jump_interval,
        sibling: bp.sibling,
        left_sibling: bp.left_sibling,
        nodes,
        term,
    })
}

/// `IndexNode::writeNode` (btn.cpp:396): emit one node. `flags` 0 for
/// an ordinary node, 2 for END_BUCKET.
fn write_node(out: &mut Vec<u8>, leaf: bool, end_bucket: bool, prefix: usize, suffix: &[u8], recno: u64, page: u32) {
    let (head, n) = crate::btr::node_header(leaf, false, end_bucket, prefix as u16, suffix.len() as u16, recno as i64, page);
    out.extend_from_slice(&head[..n]);
    out.extend_from_slice(suffix);
}

fn common_prefix(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

/// Re-encode a page canonically: prefix compression against each
/// predecessor, END_BUCKET/END_LEVEL terminator, `btr_prefix_total`,
/// `btr_length`, and the jump table the engine would generate over
/// these nodes. Err = does not fit.
fn encode_page(
    file: &mut crate::Image,
    page_size: usize,
    page_no: u32,
    relation: u16,
    index_id: u8,
    c: &PageContent,
) -> Result<(), ()> {
    let leaf = c.level == 0;
    // a page written before the interval was kept (or an empty root made
    // without one) gets the smallest the engine uses
    let interval = if c.jump_interval == 0 { DEFAULT_JUMP_INTERVAL } else { c.jump_interval };
    let mut jumps = crate::btr::JumpTable::new(interval);
    let mut body: Vec<u8> = Vec::with_capacity(page_size);
    let mut prev: &[u8] = &[];
    let mut prefix_total: u64 = 0;
    for n in &c.nodes {
        let p = common_prefix(prev, &n.key);
        prefix_total += p as u64;
        jumps.node(body.len(), &n.key[..p]);
        write_node(&mut body, leaf, false, p, &n.key[p..], n.recno, n.page);
        prev = &n.key;
    }
    match &c.term {
        Terminator::Level => {
            // END_LEVEL: writeNode emits only the first byte
            body.push(1u8 << 5);
        }
        Terminator::Bucket(n) => {
            let p = common_prefix(prev, &n.key);
            prefix_total += p as u64;
            write_node(&mut body, leaf, true, p, &n.key[p..], n.recno, n.page);
        }
    }
    let first = BTR_NODES_OFFSET + jumps.size;
    let total = first + body.len();
    if total > page_size || jumps.entries.len() > u8::MAX as usize {
        return Err(());
    }
    let head = PageHead { level: c.level, interval, sibling: c.sibling, left_sibling: c.left_sibling, prefix_total };
    lay_page(file, page_size, page_no, relation, index_id, &head, &jumps, &body);
    Ok(())
}

/// What an index page's header says beside its nodes.
struct PageHead {
    level: u8,
    interval: u16,
    sibling: u32,
    left_sibling: u32,
    prefix_total: u64,
}

/// Lay a page out: the header, the jump table, the nodes. That it fits was
/// the caller's to check.
#[allow(clippy::too_many_arguments)]
fn lay_page(file: &mut crate::Image, page_size: usize, page_no: u32, relation: u16, index_id: u8, c: &PageHead, jumps: &crate::btr::JumpTable, body: &[u8]) {
    let first = BTR_NODES_OFFSET + jumps.size;
    let total = first + body.len();
    let page = crate::page_mut(file, page_size, page_no).expect("lay_page: page out of range");
    page.fill(0);
    page[0] = PageType::Index as u8;
    page[12..16].copy_from_slice(&page_no.to_le_bytes()); // pag_pageno
    page[16..20].copy_from_slice(&c.sibling.to_le_bytes());
    page[20..24].copy_from_slice(&c.left_sibling.to_le_bytes());
    page[24..28].copy_from_slice(&(c.prefix_total as u32).to_le_bytes());
    page[28..30].copy_from_slice(&relation.to_le_bytes());
    page[30..32].copy_from_slice(&(total as u16).to_le_bytes());
    page[32] = index_id;
    page[33] = c.level;
    // the jump table, as the engine's generate_jump_nodes lays it out:
    // interval, size in bytes, count, then the entries before the nodes
    page[34..36].copy_from_slice(&c.interval.to_le_bytes());
    page[36..38].copy_from_slice(&(jumps.size as u16).to_le_bytes());
    page[38] = jumps.entries.len() as u8;
    page[BTR_NODES_OFFSET..first].copy_from_slice(&jumps.encode(first));
    page[first..total].copy_from_slice(body);
}

/// A key looked for along one page's nodes, without building any of them.
struct Seek<'k> {
    key: &'k [u8],
    recno: u64,
    descending: bool,
    /// the node's key, rebuilt in place as the nodes pass
    node: Vec<u8>,
    /// how many first bytes `node` and `key` share
    shared: usize,
    order: std::cmp::Ordering,
}

impl<'k> Seek<'k> {
    fn new(key: &'k [u8], recno: u64, descending: bool) -> Seek<'k> {
        Seek { key, recno, descending, node: Vec::with_capacity(64), shared: 0, order: std::cmp::Ordering::Greater }
    }

    /// The walk from where the page's jump table lets it start
    /// ([BtreePage::jump_start]): every key before that node is below
    /// `key`, at a byte that node's key shares.
    fn from_jump(bp: &BtreePage, key: &'k [u8], recno: u64, descending: bool) -> (usize, Seek<'k>) {
        let mut seek = Seek::new(key, recno, descending);
        let Some((at, node)) = bp.jump_start(key) else { return (bp.first_node(), seek) };
        seek.shared = common_prefix(&node, key);
        seek.node = node;
        (at, seek)
    }

    /// Take a node on that lies past the key.
    fn pass(&mut self, bytes: &[u8], n: &crate::btr::IndexNode) -> Option<()> {
        if n.prefix as usize > self.node.len() {
            return None;
        }
        self.node.truncate(n.prefix as usize);
        self.node.extend_from_slice(bytes.get(n.data_at..n.data_at + n.length as usize)?);
        Some(())
    }

    /// Take the next node on: how `(key, recno)` compares with it.
    fn step(&mut self, bytes: &[u8], n: &crate::btr::IndexNode) -> Option<std::cmp::Ordering> {
        let prefix = n.prefix as usize;
        self.pass(bytes, n)?;
        // the byte that told them apart is one this node shares with the
        // last: the answer is the same
        if prefix > self.shared && self.shared < self.key.len() {
            return Some(self.order);
        }
        let from = self.shared.min(prefix);
        self.shared = from + common_prefix(&self.node[from..], &self.key[from..]);
        self.order = if self.descending {
            key_cmp_desc(self.key, &self.node)
        } else {
            self.key.cmp(&self.node[..])
        }
        .then(self.recno.cmp(&n.record_number));
        Some(self.order)
    }
}

/// Where a key goes on from an interior page.
enum Way {
    Sibling,
    Down(u32),
}

/// The child of an interior page to follow for `(key, recno)`: the last node
/// not greater, the first (degenerate, never compared) when all are.
fn way_down(bp: &BtreePage, key: &[u8], recno: u64, descending: bool) -> Option<Way> {
    let bytes = bp.bytes();
    let (mut at, mut seek) = Seek::from_jump(bp, key, recno, descending);
    let mut child = None;
    loop {
        let n = crate::btr::read_node(bytes, at, false)?;
        if n.is_end_level {
            return child.map(Way::Down);
        }
        let less = seek.step(bytes, &n)? == std::cmp::Ordering::Less;
        if n.is_end_bucket {
            return if less { child.map(Way::Down) } else { Some(Way::Sibling) };
        }
        if child.is_some() && less {
            return child.map(Way::Down);
        }
        child = Some(n.page_number);
        at = n.next_at;
    }
}

/// What [plan_leaf_insert] found.
enum LeafInsert {
    /// the key belongs on the next page
    Sibling,
    /// this very entry is there
    Present,
    /// the page as it will be; `None` when it has no room
    Laid { equals: Vec<u64>, page: Option<(PageHead, crate::btr::JumpTable, Vec<u8>)> },
}

/// Put `(key, recno)` among a leaf's nodes: the bytes before and after it
/// are the page's own, only the node that follows is compressed anew. The
/// page it makes is the one [encode_page] makes of the same nodes. `again`:
/// a second time where this very entry is there already.
fn plan_leaf_insert(bp: &BtreePage, page_size: usize, key: &[u8], recno: u64, descending: bool, again: bool) -> Option<LeafInsert> {
    let bytes = bp.bytes();
    let first = bp.first_node();
    let interval = if bp.jump_interval == 0 { DEFAULT_JUMP_INTERVAL } else { bp.jump_interval };
    let (mut at, mut seek) = Seek::from_jump(bp, key, recno, descending);
    let mut jumps = crate::btr::JumpTable::resume(bp, interval, at)?;
    let mut body: Vec<u8> = Vec::with_capacity(page_size + key.len() + 32);
    let mut prefix_total = u32::from_le_bytes(bytes.get(24..28)?.try_into().ok()?) as u64;
    let mut equals = Vec::new();
    let mut placed = false;
    // where the bytes not yet copied begin
    let mut from = first;
    // the key is in and the node after it is another's: nothing to compare
    let mut past = false;
    loop {
        let n = crate::btr::read_node(bytes, at, true)?;
        let before = seek.shared;
        let prefix = n.prefix as usize;
        if past && !n.is_end_level {
            seek.pass(bytes, &n)?;
        }
        let less = past || n.is_end_level || seek.step(bytes, &n)? == std::cmp::Ordering::Less;
        if n.is_end_bucket && !placed && !less {
            return Some(LeafInsert::Sibling);
        }
        let same = !past && seek.shared == key.len() && seek.node.len() == key.len();
        if same && !(n.is_end_level || n.is_end_bucket) {
            if n.record_number != recno {
                equals.push(n.record_number);
            } else if !again {
                return Some(LeafInsert::Present);
            }
        }
        if !placed && less {
            placed = true;
            body.extend_from_slice(bytes.get(from..at)?);
            jumps.node(body.len(), &key[..before]);
            write_node(&mut body, true, false, before, &key[before..], recno, 0);
            prefix_total += before as u64;
            from = at;
            if !n.is_end_level {
                let shorter = seek.shared;
                if !n.is_end_bucket {
                    jumps.node(body.len(), &seek.node[..shorter]);
                }
                write_node(&mut body, true, n.is_end_bucket, shorter, &seek.node[shorter..], n.record_number, 0);
                prefix_total = (prefix_total + shorter as u64).checked_sub(prefix as u64)?;
                from = n.next_at;
            }
        } else if !(n.is_end_level || n.is_end_bucket) {
            jumps.node(body.len() + at - from, &seek.node[..prefix]);
        }
        if n.is_end_level {
            body.extend_from_slice(bytes.get(from..at)?);
            body.push(1u8 << 5);
            break;
        }
        past = placed && !same;
        at = n.next_at;
        if n.is_end_bucket {
            body.extend_from_slice(bytes.get(from..at)?);
            break;
        }
    }
    let fits = BTR_NODES_OFFSET + jumps.size + body.len() <= page_size && jumps.entries.len() <= u8::MAX as usize;
    let head = PageHead { level: 0, interval, sibling: bp.sibling, left_sibling: bp.left_sibling, prefix_total };
    Some(LeafInsert::Laid { equals, page: fits.then_some((head, jumps, body)) })
}

/// The interval a page gets when none is known: the engine's for the
/// shortest key (`jump_interval(0)`).
const DEFAULT_JUMP_INTERVAL: u16 = 512;

/// The (key, recno) node order: keys memcmp, duplicates by record
/// number.
fn node_cmp(key: &[u8], recno: u64, n: &BtNode) -> std::cmp::Ordering {
    key.cmp(&n.key).then(recno.cmp(&n.recno))
}

/// Node order in a DESCENDING index.
///
/// A descending key is stored COMPLEMENTED, so plain byte order almost
/// works - except where one key is a byte PREFIX of another. Ordinary
/// lexicographic comparison pads the shorter key with 0x00, which puts
/// it FIRST; the engine pads it with 0xFF, which puts it LAST. Writing
/// entries in the wrong order produced an index the engine's own
/// retrieval could not read (`WHERE D = 3` found nothing on a table
/// that held it, `ORDER BY D DESC` came back out of order) and that
/// `gfix -v -full` reported as index page errors.
fn node_cmp_desc(key: &[u8], recno: u64, n: &BtNode) -> std::cmp::Ordering {
    key_cmp_desc(key, &n.key).then(recno.cmp(&n.recno))
}

/// Two DESCENDING keys in stored order - the rule above, stated ONCE
/// because the RETRIEVAL needs it as much as the write does. A band on a
/// descending index that compares its bounds with plain `memcmp` walks
/// past the rows it wants exactly where this differs: `btr::lookup_range`
/// takes it as `desc`.
pub fn key_cmp_desc(a: &[u8], b: &[u8]) -> std::cmp::Ordering {
    let len = a.len().max(b.len());
    for i in 0..len {
        // the missing bytes of the shorter key are 0xFF here, not 0x00
        let x = a.get(i).copied().unwrap_or(0xFF);
        let y = b.get(i).copied().unwrap_or(0xFF);
        if x != y {
            return x.cmp(&y);
        }
    }
    std::cmp::Ordering::Equal
}

/// Insert one (key, recno) into index `index_id` of `rel` -
/// `BTR_insert`: descend to the leaf, insert in order, split full
/// pages upward, grow a new root when the root itself splits (the
/// index root page repointed). `unique` refuses an existing equal
/// non-NULL key (isc_no_dup semantics).
#[allow(clippy::too_many_arguments)]

/// Whether the record a conflicting index entry names is still a LIVE
/// row - a primary version that is not a deleted stub. A unique-index
/// insert refuses only against a live conflict; an entry left behind
/// by a deleted (dropped, or key-changed) record is a ghost the GC has
/// not swept yet, and re-using its key is legal. Absent record, absent
/// page, a back-version or a deleted stub all read as NOT live.
fn recno_is_live(file: &crate::Image, page_size: usize, rel: u16, recno: u64) -> bool {
    let recs = crate::format::max_recs_per_dp(page_size);
    if recs == 0 {
        return false;
    }
    let seq = (recno / recs) as u32;
    let slot = (recno % recs) as u16;
    let tips = crate::tra::TipChain::read(file, page_size);
    for dp_no in crate::pointer::relation_data_pages(file, page_size, rel) {
        let Some(dp) = crate::page_at(file, page_size, dp_no)
            .and_then(crate::data::DataPage::decode)
        else {
            continue;
        };
        if dp.sequence != seq {
            continue;
        }
        // "a live row at this slot" is the MVCC question, not the flag
        // one: a version whose transaction is DEAD is no row (a
        // rolled-back DDL's catalog row, a rolled-back INSERT's key),
        // and a deleted stub over a live back version IS one. The
        // catalog walk answers both - committed and active count
        // ALWAYS THE WIDE WALK: a key is taken by any row that counts for
        // anybody - committed, or any ACTIVE transaction's (the writer's
        // own included, whatever view the request set: an autonomous
        // block's id is younger than the request's reader view)
        return dp.record(slot).is_some_and(|r| {
            if r.flags & (crate::data::flags::CHAIN | crate::data::flags::FRAGMENT | crate::data::flags::BLOB) != 0 {
                return false;
            }
            match tips.as_ref() {
                Some(t) => crate::tra::visible_version(file, page_size, &r, t, &crate::tra::OwnTx::catalog()).is_some(),
                None => r.is_primary_record(),
            }
        });
    }
    false
}

pub fn insert_index_entry(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
    key: &[u8],
    recno: u64,
    unique: bool,
    descending: bool,
) -> Result<(), String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    // no caller-supplied test: a live record's entry is taken at its
    // word, which is what this always did
    insert_index_entry_checked(
        file, page_size, rel, index_id, key, recno, unique, descending, &|_, _| true,
    )
}

/// [insert_index_entry] with the caller's own test of whether a
/// CONFLICTING entry is still real.
///
/// An index entry OUTLIVES the record version that wrote it: a row
/// whose key column is rewritten keeps its old entry until garbage
/// collection, and this file's unique check only asked whether the
/// record it names is still LIVE - which it is, under its new key. So
/// `DROP INDEX X` (a rename of the RDB$INDICES row to
/// `RDB$TEMP_DEPEND_<rel>_<n>`, the engine's own deferred drop)
/// left a "X" entry pointing at a live row that no longer spells X, and
/// `CREATE INDEX X` after it collided with that ghost FOR EVER - the
/// engine accepts it, and one engine attachment (whose GC clears the
/// entry) made fire-crab accept it too.
///
/// `still_keys(file, recno)` answers whether the record that entry
/// names STILL BUILDS THIS KEY - the engine's own duplicate scan, which
/// fetches the conflicting record and compares (idx.cpp). A caller that
/// cannot rebuild a key answers `true`, which is the conservative half:
/// a refusal, never a duplicate let through.
#[allow(clippy::too_many_arguments)]
pub fn insert_index_entry_checked(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
    key: &[u8],
    recno: u64,
    unique: bool,
    descending: bool,
    still_keys: &dyn Fn(&crate::Image, u64) -> bool,
) -> Result<(), String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    insert_entry(file, page_size, rel, index_id, key, recno, unique, descending, still_keys, false)
}

/// An entry put in AS THE ENGINE PUTS IT, a second time if it is there:
/// "btr.cpp:insert_node() allows duplicate nodes which work as an index
/// entry reference counter" (Savepoint.cpp). A record whose key goes away
/// and comes back to the key an older version of it has is in the index
/// twice under that key, and one of the two goes with the old version.
/// [insert_index_entry] keeps one; this is for the writer that follows
/// the engine's count (`fire_crab_exe::apply_writing`). No unique check:
/// the caller has made it.
pub fn insert_index_reference(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
    key: &[u8],
    recno: u64,
    descending: bool,
) -> Result<(), String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    insert_entry(file, page_size, rel, index_id, key, recno, false, descending, &|_, _| true, true)
}

#[allow(clippy::too_many_arguments)]
fn insert_entry(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
    key: &[u8],
    recno: u64,
    unique: bool,
    descending: bool,
    still_keys: &dyn Fn(&crate::Image, u64) -> bool,
    again: bool,
) -> Result<(), String> {
    // a DESCENDING index orders its (complemented) keys by a different
    // rule where one is a prefix of another - see `node_cmp_desc`
    let cmp = |k: &[u8], r: u64, n: &BtNode| {
        if descending {
            node_cmp_desc(k, r, n)
        } else {
            node_cmp(k, r, n)
        }
    };
    let root_page = {
        let irt = find_index_root(file, page_size, rel).ok_or("no index root")?;
        let e = irt.entry(index_id).ok_or("no such index")?;
        if e.root_page == 0 {
            return Err("index has no root page".into());
        }
        e.root_page
    };

    // descend, remembering the path of interior pages. THE DEGENERATE NODE
    // IS NOT COMPARED: its empty key is -infinity by position, and under the
    // DESCENDING rule an empty key compares GREATEST (0xFF padding) -
    // comparing it sent every key of a descending index down the leftmost
    // child once the root had split, and put the split keys before the
    // degenerate node in the parent (gfix: "inconsistent left sibling
    // pointer", a lookup that missed rows; 300k-row probe).
    let mut path: Vec<u32> = Vec::new();
    let mut cur = root_page;
    let (equals, page) = loop {
        let bp = load_page(file, page_size, cur).ok_or("bad btree page")?;
        if bp.level > 0 {
            match way_down(&bp, key, recno, descending).ok_or("undecodable btree page")? {
                Way::Sibling => cur = bp.sibling,
                Way::Down(child) => {
                    path.push(cur);
                    cur = child;
                }
            }
            continue;
        }
        match plan_leaf_insert(&bp, page_size, key, recno, descending, again).ok_or("undecodable btree page")? {
            LeafInsert::Sibling => cur = bp.sibling,
            // an identical (key, recno) is already ours - an entry left
            // behind by an earlier version of the same record (entries
            // outlive record versions); nothing to do
            LeafInsert::Present => return Ok(()),
            LeafInsert::Laid { equals, page } => break (equals, page),
        }
    };

    // unique violation = the same non-NULL key under a DIFFERENT,
    // STILL-LIVE record. Our own stale entries do not count, and
    // neither do a DELETED record's: an index entry outlives the
    // record version that wrote it (GC clears it later), so a dropped
    // catalog row - or an UPDATE that freed a key - leaves an entry
    // whose record is gone, and re-inserting the key must not collide
    // with that ghost. The engine checks the conflicting record's
    // state the same way (idx.cpp's duplicate scan skips deleted
    // versions); without this, no object could be dropped and created
    // again under the same name.
    if unique
        && !key.is_empty()
        && equals.iter().any(|r| recno_is_live(file, page_size, rel, *r) && still_keys(file, *r))
    {
        // the EXACT string is load-bearing: the server matches on it to
        // build the typed 23000 vector (gdscode 335544665 with the
        // constraint and key params) - a debugging enrichment of this
        // message degraded seven gates' vectors to the generic code
        return Err("duplicate key in unique index".into());
    }
    if let Some((head, jumps, body)) = page {
        lay_page(file, page_size, cur, rel, index_id, &head, &jumps, &body);
        return Ok(());
    }
    // no room: the nodes themselves, to split
    let mut content = load_page(file, page_size, cur).and_then(|bp| decode_content(&bp)).ok_or("undecodable btree page")?;
    let pos = content
        .nodes
        .iter()
        .position(|n| cmp(key, recno, n) == std::cmp::Ordering::Less)
        .unwrap_or(content.nodes.len());
    content.nodes.insert(pos, BtNode { key: key.into(), recno, page: 0 });

    // write, splitting up the path as needed
    let mut level_page = cur;
    let mut level_content = content;
    loop {
        if encode_page(file, page_size, level_page, rel, index_id, &level_content).is_ok() {
            return Ok(());
        }
        // split_and_insert: midpoint node goes right (full key) AND
        // terminates the left page as its END_BUCKET
        let m = level_content.nodes.len() / 2;
        if m == 0 || m >= level_content.nodes.len() {
            return Err("btree node too large to split".into());
        }
        let right_nodes: Vec<BtNode> = level_content.nodes.split_off(m);
        let mid = right_nodes[0].clone();

        let new_page = crate::dml::allocate_page(file, page_size)?;
        let right = PageContent {
            level: level_content.level,
            jump_interval: level_content.jump_interval,
            sibling: level_content.sibling,
            left_sibling: level_page,
            nodes: right_nodes,
            term: std::mem::replace(&mut level_content.term, Terminator::Bucket(mid.clone())),
        };
        encode_page(file, page_size, new_page, rel, index_id, &right)
            .map_err(|_| "split right half does not fit".to_string())?;
        // old right neighbor's left link
        if right.sibling != 0 {
            crate::page_mut(file, page_size, right.sibling)
                .expect("sibling page out of range")[20..24]
                .copy_from_slice(&new_page.to_le_bytes());
        }
        level_content.sibling = new_page;
        encode_page(file, page_size, level_page, rel, index_id, &level_content)
            .map_err(|_| "split left half does not fit".to_string())?;

        // propagate (mid key, mid recno, new page) into the parent
        let parent_node = BtNode { key: mid.key, recno: mid.recno, page: new_page };
        match path.pop() {
            Some(parent) => {
                let pb = load_page(file, page_size, parent).ok_or("bad parent page")?;
                let mut pc = decode_content(&pb).ok_or("undecodable parent")?;
                // the degenerate first node stays first (see the descent)
                let pos = pc
                    .nodes
                    .iter()
                    .skip(1)
                    .position(|n| {
                        cmp(&parent_node.key, parent_node.recno, n)
                            == std::cmp::Ordering::Less
                    })
                    .map_or(pc.nodes.len(), |i| i + 1);
                pc.nodes.insert(pos, parent_node);
                level_page = parent;
                level_content = pc;
            }
            None => {
                // root split: a new root one level up - degenerate
                // zero-key first node to the old (left) root
                let new_root = crate::dml::allocate_page(file, page_size)?;
                let rc = PageContent {
                    level: level_content.level + 1,
                    jump_interval: level_content.jump_interval,
                    sibling: 0,
                    left_sibling: 0,
                    nodes: vec![
                        BtNode { key: Key::from(&[][..]), recno: 0, page: level_page },
                        parent_node,
                    ],
                    term: Terminator::Level,
                };
                encode_page(file, page_size, new_root, rel, index_id, &rc)
                    .map_err(|_| "new root does not fit".to_string())?;
                // repoint irt_root (irt_rpt entry offset 24 + id*24, root @8).
                // The index root page is looked up HERE, on the root split
                // alone - a whole-file scan per insert had been the cost of
                // every index write (a 300k-row CREATE INDEX: 41 s)
                let irt_page = file
                    .root_page(rel)
                    .ok_or("no index root page")? as u32;
                let at = 24 + index_id as usize * 24 + 8; // page-local
                crate::page_mut(file, page_size, irt_page)
                    .ok_or("irt page out of range")?[at..at + 4]
                    .copy_from_slice(&new_root.to_le_bytes());
                return Ok(());
            }
        }
    }
}

/// What `delete_node` reports of the page it took a node from, which
/// decides whether the page is looked at for merging.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Contents {
    Empty,
    Single,
    BelowThreshold,
    AboveThreshold,
}

fn contents_of(file: &crate::Image, page_size: usize, page_no: u32) -> Option<Contents> {
    let bp = load_page(file, page_size, page_no)?;
    let c = decode_content(&bp)?;
    Some(match c.nodes.len() {
        0 => Contents::Empty,
        1 => Contents::Single,
        // GARBAGE_COLLECTION_BELOW_THRESHOLD: a quarter of the page
        _ if (u16_at(bp.bytes(), 30) as usize) < page_size / 4 => Contents::BelowThreshold,
        _ => Contents::AboveThreshold,
    })
}

/// `garbage_collect` (btr.cpp): a page left thin by a node taken out of
/// it is merged into its LEFT sibling and given back to the inventory -
/// its nodes appended there, its terminator the left page's now, the
/// sibling links closed over it, its node taken out of the parent.
/// Not the leftmost page of a level, not the first page of its parent
/// (the left sibling's bucket would outgrow ITS parent), and not when
/// the two together would leave less than 256 bytes of a page free.
///
/// Returns what became of the PARENT (and which page that was - the node
/// may be on a sibling of the page the descent came through), for the
/// same question to be asked one level up; `AboveThreshold` when nothing
/// was merged.
fn garbage_collect(file: &mut crate::Image, page_size: usize, rel: u16, index_id: u8, gc_no: u32, parent_no: u32) -> Result<(Contents, u32), String> {
    let stay = Ok((Contents::AboveThreshold, parent_no));
    let ours = |bp: &BtreePage, level: u8| {
        let b = bp.bytes();
        u16_at(b, 28) == rel && b[32] == index_id && bp.level == level && b[1] & BTR_RELEASED == 0
    };
    let (left_no, level) = {
        let Some(bp) = load_page(file, page_size, gc_no) else { return stay };
        (bp.left_sibling, bp.level)
    };
    if left_no == 0 {
        return stay;
    }
    // the node on the parent's level, which may have moved right
    let mut parent = parent_no;
    let (parent_content, at) = loop {
        let Some(bp) = load_page(file, page_size, parent) else { return stay };
        if !ours(&bp, level + 1) {
            return stay;
        }
        let Some(c) = decode_content(&bp) else { return stay };
        if let Some(i) = c.nodes.iter().position(|n| n.page == gc_no) {
            break (c, i);
        }
        match c.term {
            Terminator::Bucket(_) if c.sibling != 0 => parent = c.sibling,
            _ => return stay,
        }
    };
    if at == 0 {
        return stay;
    }
    // the left sibling: one page to the left, or right of that
    let mut left = left_no;
    let mut hops = 0;
    let mut left_content = loop {
        let Some(bp) = load_page(file, page_size, left) else { return stay };
        if !ours(&bp, level) {
            return stay;
        }
        if bp.sibling == gc_no {
            break match decode_content(&bp) {
                Some(c) => c,
                None => return stay,
            };
        }
        hops += 1;
        if bp.sibling == 0 || hops > 100_000 {
            return stay;
        }
        left = bp.sibling;
    };
    let (gc_content, gc_length) = {
        let Some(bp) = load_page(file, page_size, gc_no) else { return stay };
        let length = u16_at(bp.bytes(), 30) as usize;
        if length >= page_size / 4 || !ours(&bp, level) {
            return stay;
        }
        match decode_content(&bp) {
            Some(c) => (c, length),
            None => return stay,
        }
    };
    let right = gc_content.sibling;
    if right != 0 && load_page(file, page_size, right).is_none_or(|bp| bp.left_sibling != gc_no) {
        return stay;
    }
    // room: the left page, the page going (jump nodes and all), less
    // what its first node compresses against the left page's last key
    let left_length = crate::page_at(file, page_size, left).map(|p| u16_at(p, 30) as usize).ok_or("left page vanished")?;
    let last_key: &[u8] = left_content.nodes.last().map_or(&[], |n| &n.key);
    let first_key: &[u8] = match (gc_content.nodes.first(), &gc_content.term) {
        (Some(n), _) => &n.key,
        (None, Terminator::Bucket(t)) => &t.key,
        (None, Terminator::Level) => &[],
    };
    let prefix = common_prefix(last_key, first_key);
    if left_length + (gc_length - BTR_NODES_OFFSET) - prefix > page_size - 256 {
        return stay;
    }
    left_content.nodes.extend(gc_content.nodes);
    left_content.term = gc_content.term;
    left_content.sibling = right;
    if encode_page(file, page_size, left, rel, index_id, &left_content).is_err() {
        return stay; // (it had not been touched)
    }
    // the parent's node, the right sibling's way back, and the page itself
    let mut pc = parent_content;
    pc.nodes.remove(at);
    encode_page(file, page_size, parent, rel, index_id, &pc).map_err(|_| "a parent page does not fit without a node it held".to_string())?;
    if right != 0 {
        crate::page_mut(file, page_size, right).ok_or("right sibling vanished")?[20..24].copy_from_slice(&left.to_le_bytes());
    }
    crate::page_mut(file, page_size, gc_no).ok_or("page vanished")?[1] |= BTR_RELEASED;
    crate::dpm::release_page(file, page_size, gc_no)?;
    Ok((contents_of(file, page_size, parent).unwrap_or(Contents::AboveThreshold), parent))
}

/// `btr_released` (ods.h): the page was taken out of its tree.
const BTR_RELEASED: u8 = 32;

/// `BTR_remove`: the node (key, recno) taken out of its leaf, and the
/// tree drawn together behind it - a page left thin merged into its left
/// sibling ([garbage_collect]), level after level while each parent is
/// left thin in turn, and a root left with a single page under it (above
/// the first level) replaced by that page. `Ok(false)` when the index
/// holds no such node - nothing is inconsistent about that here (an
/// entry is written once for a key several versions share).
///
/// The page is written again without the node, as [insert_index_entry]
/// writes one with it.
///
/// Duplicates of a key are in record-number order except where the
/// index is unique (`insert_node` puts a unique key's duplicate FIRST):
/// the node is looked for where (key, recno) belongs, and failing that
/// from the first node with the key onward.
pub fn remove_index_entry(file: &mut crate::Image, page_size: usize, rel: u16, index_id: u8, key: &[u8], recno: u64, descending: bool) -> Result<bool, String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    use std::cmp::Ordering;
    let cmp = |k: &[u8], r: u64, n: &BtNode| if descending { node_cmp_desc(k, r, n) } else { node_cmp(k, r, n) };
    let root_page = {
        let irt = find_index_root(file, page_size, rel).ok_or("no index root")?;
        let e = irt.entry(index_id).ok_or("no such index")?;
        if e.root_page == 0 {
            return Ok(false);
        }
        e.root_page
    };
    for from in [recno, 0] {
        // the leaf where (key, from) belongs, and the pages the way down
        // went through
        let mut path: Vec<u32> = Vec::new();
        let mut cur = root_page;
        let mut hops = 0usize;
        loop {
            hops += 1;
            if cur == 0 || hops > 1_000_000 {
                return Err("index inconsistent (204)".into());
            }
            let bp = load_page(file, page_size, cur).ok_or("bad btree page")?;
            let c = decode_content(&bp).ok_or("undecodable btree page")?;
            if let Terminator::Bucket(t) = &c.term {
                if cmp(key, from, t) != Ordering::Less {
                    cur = c.sibling;
                    continue;
                }
            }
            if c.level == 0 {
                break;
            }
            let mut child = c.nodes.first().ok_or("empty interior page")?.page;
            for n in c.nodes.iter().skip(1) {
                if cmp(key, from, n) == Ordering::Less {
                    break;
                }
                child = n.page;
            }
            path.push(cur);
            cur = child;
        }
        // ...and from there on while the key lasts
        loop {
            let bp = load_page(file, page_size, cur).ok_or("bad leaf page")?;
            let mut c = decode_content(&bp).ok_or("undecodable leaf")?;
            if let Some(i) = c.nodes.iter().position(|n| n.recno == recno && n.key[..] == *key) {
                c.nodes.remove(i);
                encode_page(file, page_size, cur, rel, index_id, &c).map_err(|_| "a leaf does not fit without a node it held".to_string())?;
                // the tree drawn together, as far up as pages are left thin
                let root_level = path.len();
                let (mut page, mut state) = (cur, contents_of(file, page_size, cur).unwrap_or(Contents::AboveThreshold));
                let mut reached_root = path.is_empty();
                while state != Contents::AboveThreshold {
                    let Some(parent) = path.pop() else { break };
                    (state, page) = garbage_collect(file, page_size, rel, index_id, page, parent)?;
                    reached_root = path.is_empty() && page == root_page;
                }
                if reached_root && state == Contents::Single && root_level > 1 {
                    let only = load_page(file, page_size, root_page).and_then(|bp| decode_content(&bp)).filter(|c| c.nodes.len() == 1 && matches!(c.term, Terminator::Level)).map(|c| c.nodes[0].page);
                    if let Some(child) = only {
                        let irt_page = file.root_page(rel).ok_or("no index root page")? as u32;
                        let at = 24 + index_id as usize * 24 + 8;
                        crate::page_mut(file, page_size, irt_page).ok_or("irt page out of range")?[at..at + 4].copy_from_slice(&child.to_le_bytes());
                        crate::page_mut(file, page_size, root_page).ok_or("root page out of range")?[1] |= BTR_RELEASED;
                        crate::dpm::release_page(file, page_size, root_page)?;
                    }
                }
                return Ok(true);
            }
            // a node past the key: it is not further on
            if c.nodes.iter().any(|n| n.key[..] != *key && cmp(key, u64::MAX, n) == Ordering::Less) {
                break;
            }
            match &c.term {
                Terminator::Bucket(t) if t.key[..] == *key || cmp(key, u64::MAX, t) != Ordering::Less => {
                    hops += 1;
                    if c.sibling == 0 || hops > 1_000_000 {
                        break;
                    }
                    cur = c.sibling;
                }
                _ => break,
            }
        }
        if from == 0 {
            break;
        }
    }
    Ok(false)
}

/// Build index `index_id` of `rel` WHOLE from `sorted` (key, recno) pairs
/// already in the tree's order - the engine's `fast_load` (btr.cpp): the
/// leaves are filled in sequence, each closed with the next page's first
/// node as its END_BUCKET and linked to it, then every level above from
/// the (first key, recno, page) of the pages below - the leftmost page of
/// each upper level opening with the degenerate empty-key node - until
/// one page remains, which is written INTO the index's existing root page
/// (`irt_root` untouched). The tree is what a sequence of
/// [insert_index_entry] calls would have grown, without each insert
/// decoding and re-encoding a page (a 300k-row CREATE INDEX: 41 s as
/// inserts, ~1 s here).
///
/// `unique` refuses two consecutive equal keys (the rows are all live -
/// a build keys committed primary rows); a NULL key (`all_null`) is
/// exempt unless the index is a primary key, the rule [insert_index_entry]
/// is given per key.
pub fn build_index_bulk(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
    sorted: &[(Vec<u8>, u64, bool)],
    unique: bool,
    primary: bool,
) -> Result<(), String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    let root_page = {
        let irt = find_index_root(file, page_size, rel).ok_or("no index root")?;
        let e = irt.entry(index_id).ok_or("no such index")?;
        if e.root_page == 0 {
            return Err("index has no root page".into());
        }
        e.root_page
    };
    // nothing to key: the empty root the index was created with stands
    if sorted.is_empty() {
        return Ok(());
    }
    // every page of the tree keeps the interval the empty root was given
    let interval = match load_page(file, page_size, root_page).map(|p| p.jump_interval) {
        Some(i) if i != 0 => i,
        _ => DEFAULT_JUMP_INTERVAL,
    };
    if unique || primary {
        for w in sorted.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            let dup_counts = (unique && !a.0.is_empty() && !a.2 && !b.2) || primary;
            if dup_counts && a.0 == b.0 && a.1 != b.1 {
                // the record the build met SECOND - the first collision in
                // the index's own order, which is the key the engine's
                // message names (measured: duplicates of 5 and of 3 name
                // 3 ascending, 5 descending)
                return Err(format!("duplicate key in unique index at record {}", b.1));
            }
        }
    }
    // one level: the pages written, each remembered by its first node
    // (key, recno) and number, for the level above
    fn write_level(
        file: &mut crate::Image,
        page_size: usize,
        rel: u16,
        index_id: u8,
        level: u8,
        nodes: &[BtNode],
        root_page: u32,
        interval: u16,
    ) -> Result<Vec<BtNode>, String> {
        let leaf = level == 0;
        let mut jumps = crate::btr::JumpTable::new(interval);
        let cap = page_size - BTR_NODES_OFFSET - 1; // the END_LEVEL byte
        let mut pages: Vec<(u32, PageContent)> = Vec::new();
        let mut cur: Vec<BtNode> = Vec::new();
        let mut body = 0usize;
        let mut prev: &[u8] = &[];
        let mut scratch = Vec::new();
        let mut next_buf = Vec::new();
        for (i, n) in nodes.iter().enumerate() {
            let mut p = common_prefix(prev, &n.key);
            scratch.clear();
            write_node(&mut scratch, leaf, false, p, &n.key[p..], n.recno, n.page);
            // the node, room for the END_BUCKET that closes the page if
            // this node is its last - the NEXT node, prefixed against this
            // one, which is what the page is then closed with (reserving
            // this node's own size again overflowed where the next key
            // shares less of its prefix: two-column random keys, core_0203)
            // - and for the jump node it may add to the table
            let term_len = match nodes.get(i + 1) {
                Some(m) => {
                    let q = common_prefix(&n.key, &m.key);
                    next_buf.clear();
                    write_node(&mut next_buf, leaf, false, q, &m.key[q..], m.recno, m.page);
                    next_buf.len()
                }
                None => 0,
            };
            let jump = jumps.would_add(body, &n.key[..p]).map_or(0, |(_, bytes)| bytes);
            if !cur.is_empty() && body + scratch.len() + term_len.max(scratch.len()) + 2 + jumps.size + jump > cap {
                let page_no = crate::dml::allocate_page(file, page_size)?;
                pages.push((
                    page_no,
                    PageContent { level, jump_interval: interval, sibling: 0, left_sibling: 0, nodes: std::mem::take(&mut cur), term: Terminator::Bucket(n.clone()) },
                ));
                jumps = crate::btr::JumpTable::new(interval);
                body = 0;
                prev = &[];
                p = common_prefix(prev, &n.key);
                scratch.clear();
                write_node(&mut scratch, leaf, false, p, &n.key[p..], n.recno, n.page);
            }
            jumps.node(body, &n.key[..p]);
            body += scratch.len();
            cur.push(n.clone());
            prev = &n.key;
        }
        // the rightmost page of the level: the root page when it is alone
        let last_no = if pages.is_empty() { root_page } else { crate::dml::allocate_page(file, page_size)? };
        pages.push((last_no, PageContent { level, jump_interval: interval, sibling: 0, left_sibling: 0, nodes: cur, term: Terminator::Level }));
        // link and write
        let numbers: Vec<u32> = pages.iter().map(|(no, _)| *no).collect();
        let mut firsts = Vec::with_capacity(pages.len());
        for (i, (no, mut c)) in pages.into_iter().enumerate() {
            c.sibling = numbers.get(i + 1).copied().unwrap_or(0);
            c.left_sibling = if i == 0 { 0 } else { numbers[i - 1] };
            let first = c.nodes.first().ok_or("empty index page in a bulk build")?;
            // a level's leftmost page above the leaves opens with the
            // degenerate node: its pointer key is -infinity by position
            let key = if i == 0 && level > 0 { Key::from(&[][..]) } else { first.key.clone() };
            firsts.push(BtNode { key, recno: if i == 0 && level > 0 { 0 } else { first.recno }, page: no });
            encode_page(file, page_size, no, rel, index_id, &c).map_err(|_| "bulk-built index page does not fit".to_string())?;
        }
        Ok(firsts)
    }
    let mut level_nodes: Vec<BtNode> = sorted.iter().map(|(k, r, _)| BtNode { key: k[..].into(), recno: *r, page: 0 }).collect();
    let mut level = 0u8;
    loop {
        let firsts = write_level(file, page_size, rel, index_id, level, &level_nodes, root_page, interval)?;
        if firsts.len() == 1 {
            return Ok(());
        }
        // the degenerate node of a level's first page keeps the empty key;
        // every other pointer is the page's first (key, recno)
        let mut up = firsts;
        if let Some(first) = up.first_mut() {
            first.key = Key::from(&[][..]);
            first.recno = 0;
        }
        level_nodes = up;
        level += 1;
    }
}

/// Write an EMPTY leaf bucket - what a freshly created index's root
/// looks like (probe: 40 bytes of content = BTR_SIZE 39 + the single
/// END_LEVEL marker byte). The engine reads and fills it like any
/// bucket of its own. `jump_interval` is what every page of the tree
/// will carry ([crate::btr::jump_interval]); 0 takes the default.
pub fn write_empty_root(
    file: &mut crate::Image,
    page_size: usize,
    page_no: u32,
    relation: u16,
    index_id: u8,
    jump_interval: u16,
) -> Result<(), String> {
    let mut own = crate::PagesOf::relation(file, relation);
    let file: &mut crate::Image = &mut own;
    let c = PageContent {
        level: 0,
        jump_interval,
        sibling: 0,
        left_sibling: 0,
        nodes: Vec::new(),
        term: Terminator::Level,
    };
    encode_page(file, page_size, page_no, relation, index_id, &c)
        .map_err(|_| "empty root does not fit".to_string())
}

/// The single-segment descriptor of an index: (field id, itype), read
/// from the irtd array the root entry points at (ods.h:437-447).
pub fn index_segment(
    file: &crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
) -> Option<(u16, u16, u16)> {
    let irt_page = file
        .root_page(rel)? as u32;
    let page = crate::page_at(file, page_size, irt_page)?;
    PageHeader::decode(page)?;
    let entry_at = 24 + index_id as usize * 24;
    let desc_off = u16_at(page, entry_at + 16) as usize; // irt_desc @16
    let flags = u16_at(page, entry_at + 18);
    let field = u16_at(page, desc_off); // irtd_field @0
    let itype = u16_at(page, desc_off + 2); // irtd_itype @2
    let _ = u32_at(page, desc_off + 4); // selectivity, unused
    Some((field, itype, flags))
}

/// Every segment descriptor of an index: (field id, itype) per segment
/// in key order, plus the irt_flags. `count` is the root entry's
/// irt_keys; the irtd array (8 bytes per entry - field u16, itype u16,
/// selectivity f32; ods.h:437-447) sits at the entry's irt_desc offset,
/// page-relative.
pub fn index_segments(
    file: &crate::Image,
    page_size: usize,
    rel: u16,
    index_id: u8,
    count: usize,
) -> Option<(Vec<(u16, u16)>, u16)> {
    let irt_page = file
        .root_page(rel)? as u32;
    let page = crate::page_at(file, page_size, irt_page)?;
    PageHeader::decode(page)?;
    let entry_at = 24 + index_id as usize * 24;
    let desc_off = u16_at(page, entry_at + 16) as usize; // irt_desc @16
    let flags = u16_at(page, entry_at + 18);
    let mut segs = Vec::with_capacity(count);
    for i in 0..count {
        let at = desc_off + i * 8;
        if at + 8 > page.len() {
            return None;
        }
        segs.push((u16_at(page, at), u16_at(page, at + 2)));
    }
    Some((segs, flags))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [key_band] over the keys of every combination of a few values: it has
    /// those the condition takes, and of the others only what its comment
    /// says.
    #[test]
    fn a_band_has_the_keys_of_its_condition() {
        let ints = [Value::Null, Value::Int(-300), Value::Int(-1), Value::Int(0), Value::Int(1), Value::Int(2), Value::Int(255), Value::Int(70000)];
        let texts = [Value::Null, Value::Text("".into()), Value::Text("a".into()), Value::Text("ab".into()), Value::Text("abcd".into()), Value::Text("abcde".into()), Value::Text("b".into())];
        fn int(value: &Value) -> KeySeg<'_> {
            KeySeg { itype: IDX_NUMERIC, value, scale: 0, charset: 0 }
        }
        fn text(value: &Value) -> KeySeg<'_> {
            KeySeg { itype: IDX_STRING, value, scale: 0, charset: 0 }
        }
        let mut rows = Vec::new();
        for x in &texts {
            for y in &ints {
                rows.extend(texts.iter().map(|z| (x, y, z)));
            }
        }
        let within = |k: &[u8], (lo, hi): &(Bound, Bound), desc: bool| {
            let cmp = |a: &[u8], b: &[u8]| if desc { key_cmp_desc(a, b) } else { a.cmp(b) };
            lo.as_ref().is_none_or(|(b, i)| cmp(k, b).is_gt() || *i && cmp(k, b).is_eq()) && hi.as_ref().is_none_or(|(b, i)| cmp(k, b).is_lt() || *i && cmp(k, b).is_eq())
        };
        let n = |v: &Value| match v {
            Value::Int(n) => Some(*n),
            _ => None,
        };
        let s = |v: &Value| match v {
            Value::Text(t) => Some(t.clone()),
            _ => None,
        };
        let same = |a: &Value, b: &Value| n(a) == n(b) && s(a) == s(b);
        for desc in [false, true] {
            let key = |a: &Value, b: &Value, c: &Value| build_index_key(&[text(a), int(b), text(c)], desc, false).unwrap().0;
            for a in &texts {
                for lo in &ints {
                    // (a, b) equal, then b in a range, then c starting
                    let one = key_band(&[text(a)], Next::Nothing, 3, desc, false).unwrap();
                    let two = key_band(&[text(a), int(lo)], Next::Nothing, 3, desc, false).unwrap();
                    let starts = key_band(&[text(a), int(lo)], Next::Starts(b"ab"), 3, desc, false).unwrap();
                    for &(x, y, z) in &rows {
                        let k = key(x, y, z);
                        let first = same(x, a);
                        assert!(within(&k, &one, desc) || !same(x, a), "{x:?} {y:?} {z:?} / {a:?} desc {desc}");
                        assert!(!within(&k, &one, desc) || first, "{x:?} {y:?} {z:?} / {a:?} desc {desc}");
                        assert!(within(&k, &two, desc) || !(same(x, a) && same(y, lo)));
                        assert!(!within(&k, &two, desc) || first && same(y, lo), "{x:?} {y:?} {z:?} / {a:?} {lo:?} desc {desc}");
                        let ab = s(z).is_some_and(|t| t.starts_with("ab"));
                        assert_eq!(within(&k, &starts, desc), first && same(y, lo) && ab, "{x:?} {y:?} {z:?} / {a:?} {lo:?} desc {desc}");
                        for hi in &ints {
                            let range = key_band(&[text(a)], Next::Range { itype: IDX_NUMERIC, scale: 0, charset: 0, from: lo, to: hi, holds: (true, true) }, 3, desc, false).unwrap();
                            let holds = n(y).map_or(n(lo).is_none(), |y| n(lo).is_none_or(|l| y >= l) && n(hi).is_none_or(|h| y <= h));
                            assert!(within(&k, &range, desc) || !(same(x, a) && n(y).is_some() && holds), "{x:?} {y:?} / {a:?} {lo:?}..{hi:?} desc {desc}");
                            assert!(!within(&k, &range, desc) || first && holds, "{x:?} {y:?} / {a:?} {lo:?}..{hi:?} desc {desc}");
                        }
                    }
                }
            }
            for lo in &ints {
                for hi in &ints {
                    let range = key_band(&[], Next::Range { itype: IDX_NUMERIC, scale: 0, charset: 0, from: lo, to: hi, holds: (true, true) }, 1, desc, false).unwrap();
                    for y in &ints {
                        let k = build_index_key(&[int(y)], desc, false).unwrap().0;
                        let holds = n(y).map_or(n(lo).is_none(), |y| n(lo).is_none_or(|l| y >= l) && n(hi).is_none_or(|h| y <= h));
                        assert_eq!(within(&k, &range, desc), holds, "{y:?} {lo:?}..{hi:?} desc {desc}");
                        let open = key_band(&[], Next::Range { itype: IDX_NUMERIC, scale: 0, charset: 0, from: lo, to: hi, holds: (false, false) }, 1, desc, false).unwrap();
                        let ends = n(y).is_some() && (n(y) == n(lo) || n(y) == n(hi));
                        assert_eq!(within(&k, &open, desc), holds && !ends, "{y:?} {lo:?}..{hi:?} open, desc {desc}");
                    }
                }
            }
        }
    }

    /// The leaf laid out in one pass is, byte for byte, the leaf decoded,
    /// inserted into and encoded - through splits, both directions, keys
    /// that repeat and keys that are prefixes of others.
    #[test]
    fn a_leaf_insert_in_place_is_the_page_encoded_whole() {
        let page_size = 1024usize;
        let mut seed = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        for round in 0..60 {
            let descending = round % 2 == 1;
            let cmp = |k: &[u8], r: u64, n: &BtNode| if descending { node_cmp_desc(k, r, n) } else { node_cmp(k, r, n) };
            let mut file = crate::Image::from_bytes(&vec![0u8; page_size * 2], page_size);
            let term_key = vec![if descending { 0xFF } else { 0xE0 }; 3];
            let mut content = PageContent {
                level: 0,
                jump_interval: 128,
                sibling: 7,
                left_sibling: 9,
                nodes: Vec::new(),
                term: if round % 3 == 0 { Terminator::Level } else { Terminator::Bucket(BtNode { key: term_key[..].into(), recno: 1 << 30, page: 0 }) },
            };
            encode_page(&mut file, page_size, 1, 128, 3, &content).unwrap();
            let mut full = false;
            while !full {
                let letters = [0u8, 1, 0x41, 0x42, 0xDF];
                let key: Vec<u8> = (0..next(9)).map(|_| letters[next(5) as usize]).collect();
                let recno = next(if round % 5 == 0 { 6 } else { 300_000 });
                let bp = load_page(&file, page_size, 1).unwrap();
                let known = content.nodes.iter().any(|n| n.recno == recno && n.key[..] == key[..]);
                let mut same: Vec<u64> = content.nodes.iter().filter(|n| n.key[..] == key[..]).map(|n| n.recno).collect();
                match plan_leaf_insert(&bp, page_size, &key, recno, descending, false).unwrap() {
                    LeafInsert::Present => {
                        assert!(known);
                        continue;
                    }
                    LeafInsert::Sibling => {
                        assert!(matches!(&content.term, Terminator::Bucket(b) if cmp(&key, recno, b) != std::cmp::Ordering::Less));
                        continue;
                    }
                    LeafInsert::Laid { mut equals, page } => {
                        assert!(!known);
                        same.sort_unstable();
                        equals.sort_unstable();
                        assert_eq!(equals, same);
                        let pos = content.nodes.iter().position(|n| cmp(&key, recno, n) == std::cmp::Ordering::Less).unwrap_or(content.nodes.len());
                        content.nodes.insert(pos, BtNode { key: key[..].into(), recno, page: 0 });
                        let mut whole = crate::Image::from_bytes(&vec![0u8; page_size * 2], page_size);
                        let fits = encode_page(&mut whole, page_size, 1, 128, 3, &content).is_ok();
                        assert_eq!(fits, page.is_some());
                        match page {
                            Some((head, jumps, body)) => {
                                lay_page(&mut file, page_size, 1, 128, 3, &head, &jumps, &body);
                                assert_eq!(crate::page_at(&file, page_size, 1), crate::page_at(&whole, page_size, 1));
                            }
                            None => full = true,
                        }
                    }
                }
            }
            assert!(content.nodes.len() > 30);
        }
    }

    /// Every key of a text that begins with the prefix is in its band, the
    /// NULLs in theirs, and none of a neighbour's - in each shape of index.
    #[test]
    fn a_leading_prefix_band_holds_its_texts_and_no_others() {
        let texts = ["", "a", "ab", "abc", "abcd", "abcde", "abcdefghij", "abd", "ac", "b", "aa~", "A", "~~"];
        for descending in [false, true] {
            for total in [1usize, 2, 3] {
                let cmp = |a: &[u8], b: &[u8]| if descending { key_cmp_desc(a, b) } else { a.cmp(b) };
                let held = |k: &[u8], lo: &Option<(Vec<u8>, bool)>, hi: &(Vec<u8>, bool)| {
                    lo.as_ref().is_none_or(|(l, i)| cmp(k, l).is_gt() || (*i && cmp(k, l).is_eq())) && (cmp(k, &hi.0).is_lt() || (hi.1 && cmp(k, &hi.0).is_eq()))
                };
                let nulls = leading_null_band(IDX_STRING, total, descending).unwrap();
                let mut values: Vec<Value> = texts.iter().map(|t| Value::Text(t.to_string())).collect();
                values.push(Value::Null);
                for v in &values {
                    for rest in [Value::Null, Value::Int(0), Value::Int(-7), Value::Int(1 << 40)] {
                        let mut segs = vec![KeySeg { itype: IDX_STRING, value: v, scale: 0, charset: 0 }];
                        for _ in 1..total {
                            segs.push(KeySeg { itype: IDX_NUMERIC, value: &rest, scale: 0, charset: 0 });
                        }
                        let (key, _) = build_index_key(&segs, descending, false).unwrap();
                        let null = matches!(v, Value::Null);
                        assert_eq!(held(&key, &nulls.0, &nulls.1), null, "{v:?} {rest:?} null band, {total} segments, desc {descending}");
                        for p in ["a", "ab", "abc", "abcd", "abcde", "abcdef", "b", "~", "q"] {
                            let (lo, hi) = leading_prefix_band(p.as_bytes(), total, descending).unwrap();
                            let begins = matches!(v, Value::Text(t) if t.starts_with(p));
                            assert_eq!(held(&key, &Some(lo), &hi), begins, "{v:?} {rest:?} in {p:?}, {total} segments, desc {descending}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn an_empty_text_under_an_icu_collation_is_keyed_as_nothing() {
        // measured on 2182: ascending 00, descending ~01, whatever the rule
        let itype = |tt: u16| (0x7FFF + 64) + tt;
        for tt in [0x0204, 0x0304, 0x0404] {
            for unique in [false, true] {
                for text in ["", "   "] {
                    let v = Value::Text(text.into());
                    let seg = [KeySeg { itype: itype(tt), value: &v, scale: 0, charset: 4 }];
                    assert_eq!(build_index_key(&seg, false, unique).unwrap().0, [0]);
                    assert_eq!(build_index_key(&seg, true, unique).unwrap().0, [0xFE]);
                }
            }
        }
    }

    /// [desc_compound_leading_band] admits EXACTLY the keys whose leading
    /// segment is the value: every (a, b) over integers, NULLs and texts -
    /// a leading 0/1 byte escaped, a value whose groups end exactly, two
    /// and three segments - sorted by the walk's own rule and filtered by
    /// the band, against the values themselves.
    #[test]
    fn the_descending_compound_band_is_exactly_the_leading_value() {
        let ints: Vec<Value> = [0i64, 1, 2, 5, -1, 255, 256, 65535, 1 << 40, -(1 << 40)]
            .iter()
            .map(|&n| Value::Int(n))
            .chain(std::iter::once(Value::Null))
            .collect();
        let texts: Vec<Value> = ["", "A", "AB", "ABCD", "ABCDE", "ABCDEFGH", "\u{1}", "\u{0}x", "B"]
            .iter()
            .map(|s| Value::Text(s.to_string()))
            .chain(std::iter::once(Value::Null))
            .collect();
        for (itype, vals) in [(IDX_NUMERIC, &ints), (IDX_STRING, &texts)] {
            for total in [2usize, 3] {
                let mut keys: Vec<(Vec<u8>, usize)> = Vec::new();
                for (i, a) in vals.iter().enumerate() {
                    for b in vals.iter() {
                        let segs: Vec<KeySeg<'_>> = (0..total)
                            .map(|k| KeySeg { itype, value: if k == 0 { a } else { b }, scale: 0, charset: 0 })
                            .collect();
                        let (k, _) = build_index_key(&segs, true, false).unwrap();
                        keys.push((k, i));
                    }
                }
                keys.sort_by(|x, y| key_cmp_desc(&x.0, &y.0));
                for (i, v) in vals.iter().enumerate() {
                    if matches!(v, Value::Null) {
                        continue;
                    }
                    let seg = KeySeg { itype, value: v, scale: 0, charset: 0 };
                    let (lo, hi) = desc_compound_leading_band(&seg, total, false).unwrap();
                    for (k, owner) in &keys {
                        let inside = key_cmp_desc(k, &lo) == std::cmp::Ordering::Greater
                            && key_cmp_desc(k, &hi) != std::cmp::Ordering::Greater;
                        assert_eq!(inside, *owner == i, "itype {itype} total {total} value {v:?} key {k:02x?}");
                    }
                }
            }
        }
    }

    /// The DESCENDING order rule, which decides where an entry is
    /// WRITTEN. A descending key is stored complemented, so plain byte
    /// order almost works - and fails on exactly one shape: where one
    /// key is a byte PREFIX of another. Ordinary comparison pads the
    /// shorter with 0x00 and puts it FIRST; the engine pads it with
    /// 0xFF and puts it LAST. Getting it wrong wrote entries into the
    /// wrong place, which fire-crab could still read back (it reads
    /// what it wrote) and the ENGINE could not - gfix called it index
    /// page errors.
    /// An entry goes out of its leaf and nothing else does - found where
    /// (key, recno) belongs, or, a unique index keeping its duplicates
    /// in the order they came, from the first node with the key onward.
    #[test]
    fn a_key_is_its_bytes_wherever_it_is_kept() {
        for n in [0, 1, 8, Key::SHORT - 1, Key::SHORT, Key::SHORT + 1, 300] {
            let bytes: Vec<u8> = (0..n).map(|i| i as u8 ^ 0x5A).collect();
            let k = Key::from(&bytes[..]);
            assert_eq!(k[..], bytes[..]);
            assert_eq!(matches!(k, Key::Short(..)), n <= Key::SHORT);
            assert_eq!(k.clone(), k);
            // one that only differs in length, or in its last byte, is another
            let mut longer = bytes.clone();
            longer.push(0);
            assert_ne!(Key::from(&longer[..]), k);
            *longer.last_mut().unwrap() = 1;
            assert_ne!(Key::from(&longer[..]), k);
        }
    }

    #[test]
    fn an_entry_is_taken_out_of_its_leaf() {
        const PS: usize = 4096;
        let mut bytes = vec![0u8; PS * 3];
        bytes[PS] = PageType::IndexRoot as u8;
        bytes[PS + 16..PS + 18].copy_from_slice(&42u16.to_le_bytes()); // irt_relation
        bytes[PS + 18..PS + 20].copy_from_slice(&1u16.to_le_bytes()); // irt_count
        bytes[PS + 24 + 8..PS + 24 + 12].copy_from_slice(&2u32.to_le_bytes()); // irt_page_num
        bytes[PS + 24 + 20] = crate::btr::IRT_NORMAL;
        let mut f = crate::Image::from_bytes(&bytes, PS);
        write_empty_root(&mut f, PS, 2, 42, 0, 0).unwrap();
        for (k, r) in [(b"aa", 5u64), (b"ab", 9), (b"ab", 3), (b"ab", 7), (b"ac", 1)] {
            insert_index_entry(&mut f, PS, 42, 0, k, r, false, false).unwrap();
        }
        let entries = |f: &crate::Image| crate::btr::walk_index_leaves(f, PS, 42, 0).unwrap();
        assert_eq!(entries(&f).len(), 5);
        assert_eq!(remove_index_entry(&mut f, PS, 42, 0, b"ab", 7, false), Ok(true));
        assert_eq!(entries(&f), vec![(b"aa".to_vec(), 5), (b"ab".to_vec(), 3), (b"ab".to_vec(), 9), (b"ac".to_vec(), 1)]);
        // not there: not the record, not the key
        assert_eq!(remove_index_entry(&mut f, PS, 42, 0, b"ab", 7, false), Ok(false));
        assert_eq!(remove_index_entry(&mut f, PS, 42, 0, b"a", 5, false), Ok(false));
        assert_eq!(entries(&f).len(), 4);
        // duplicates out of record-number order, as a unique index has them
        let bp = load_page(&f, PS, 2).unwrap();
        let mut c = decode_content(&bp).unwrap();
        c.nodes.swap(1, 2);
        encode_page(&mut f, PS, 2, 42, 0, &c).unwrap();
        assert_eq!(remove_index_entry(&mut f, PS, 42, 0, b"ab", 3, false), Ok(true));
        assert_eq!(entries(&f), vec![(b"aa".to_vec(), 5), (b"ab".to_vec(), 9), (b"ac".to_vec(), 1)]);
        // the last ones: the leaf stays, its terminator alone on it
        for (k, r) in [(b"aa", 5u64), (b"ab", 9), (b"ac", 1)] {
            assert_eq!(remove_index_entry(&mut f, PS, 42, 0, k, r, false), Ok(true));
        }
        assert!(entries(&f).is_empty());
    }

    #[test]
    fn a_descending_prefix_sorts_after_the_key_it_prefixes() {
        let node = |k: &[u8]| BtNode { key: k.into(), recno: 0, page: 0 };
        use std::cmp::Ordering;
        // the prefix is GREATER under the descending rule ...
        assert_eq!(node_cmp_desc(&[0xC0], 0, &node(&[0xC0, 0x10])), Ordering::Greater);
        // ... and LESS under the ordinary one, which is the whole bug
        assert_eq!(node_cmp(&[0xC0], 0, &node(&[0xC0, 0x10])), Ordering::Less);
        // where neither is a prefix the two agree
        assert_eq!(node_cmp_desc(&[0xC0, 0x10], 0, &node(&[0xC0, 0x20])), Ordering::Less);
        assert_eq!(node_cmp(&[0xC0, 0x10], 0, &node(&[0xC0, 0x20])), Ordering::Less);
        // equal keys fall through to the record number, both ways
        assert_eq!(node_cmp_desc(&[0xC0], 5, &node(&[0xC0])), Ordering::Greater);
        assert_eq!(node_cmp_desc(&[0xC0], 0, &node(&[0xC0])), Ordering::Equal);
        // an empty key (a NULL) is the extreme case of a prefix
        assert_eq!(node_cmp_desc(&[], 0, &node(&[0xC0])), Ordering::Greater);
    }

    /// THE ORDER OF THE KEYS IS THE ORDER OF THE VALUES, for BIGINT and
    /// NUMERIC: at every limit of the scale table and 300 either side of
    /// it, at the powers of two and ten, and over 200,000 values spread
    /// across all magnitudes. (Its key divides doubles, which is past a
    /// model checker.) i64::MIN is the engine's own exception, below.
    #[test]
    fn int64_keys_keep_the_order_of_their_values() {
        let mut v: Vec<i64> = Vec::new();
        let centres = INT64_SCALE_CONTROL.iter().map(|c| c.0 as i64)
            .chain((0..63).map(|b| 1i64 << b))
            .chain((0..19).map(|e| 10i64.pow(e)))
            .chain([0, i64::MAX]);
        for c in centres {
            for d in -300i64..=300 {
                if let Some(x) = c.checked_add(d) {
                    v.extend([x, -x]);
                }
            }
        }
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        for i in 0..200_000u32 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            v.push((seed as i64) >> (i % 63));
        }
        v.retain(|x| *x != i64::MIN);
        v.sort_unstable();
        v.dedup();
        for scale in [0i16, -2, -9, -18] {
            let mut last = int64_key(v[0], scale).unwrap();
            for w in v.windows(2) {
                let k = int64_key(w[1], scale).unwrap();
                assert!(last < k, "{} and {} at scale {scale}: {last:02x?} {k:02x?}", w[0], w[1]);
                last = k;
            }
        }
        // one value, one key, whatever scale it is written in
        for x in v.iter().filter(|x| x.unsigned_abs() < 1 << 59) {
            assert_eq!(int64_key(*x, -2), int64_key(x * 10, -3), "{x}");
        }
    }

    /// THE ENGINE'S OWN BYTES, read back off indexes it wrote itself -
    /// one value per database, `fcstat index-walk`. i64::MIN is filed
    /// under ZERO'S KEY, which is a defect in the engine (equality finds
    /// such a row, every RANGE misses it) and is nonetheless the address
    /// a shared file agrees on. Writing our own bytes there would make
    /// the row invisible to the engine's lookups.
    #[test]
    fn i64_min_is_keyed_where_the_engine_files_it() {
        let hex = |v: &[u8]| v.iter().map(|b| format!("{:02x}", b)).collect::<String>();
        let key = |n: i64| int64_key(n, 0).expect("every int64 has a key");
        assert_eq!(hex(&key(i64::MIN)), "800000000000000080");
        assert_eq!(hex(&key(0)), "800000000000000080");
        // its neighbour is NOT special - the collision is i64::MIN alone
        assert_eq!(hex(&key(-9223372036854775807)), "3cf5c91d14e3bcd76951");
        assert_eq!(hex(&key(1)), "bf1a36e2eb1c432d80");
        assert_eq!(hex(&key(-1)), "40e5c91d14e3bcd280");
        // zero's key carries no scale, so neither does this one
        assert_eq!(int64_key(i64::MIN, -2), int64_key(0, -2));
    }

    #[test]
    fn compound_keys_stuff_like_btr_key() {
        let seg = |itype, value, scale| KeySeg { itype, value, scale, charset: 0 };
        let ab = Value::Text("AB".into());
        let abcde = Value::Text("ABCDE".into());
        let one = Value::Int(1);
        // two short segments: marker(=segments remaining incl. current),
        // data, zero-pad to the group width, next marker, data
        let (k, n) = build_index_key(
            &[seg(IDX_STRING, &ab, 0), seg(IDX_NUMERIC, &one, 0)],
            false,
            false,
        )
        .unwrap();
        assert_eq!(k, vec![2, b'A', b'B', 0, 0, 1, 0xBF, 0xF0]);
        assert!(!n);
        // a segment longer than STUFF_COUNT repeats its marker per group
        let (k, _) = build_index_key(
            &[seg(IDX_STRING, &abcde, 0), seg(IDX_NUMERIC, &one, 0)],
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            k,
            vec![2, b'A', b'B', b'C', b'D', 2, b'E', 0, 0, 0, 1, 0xBF, 0xF0]
        );
        // an ascending NULL segment contributes nothing - not even its
        // marker - and a PARTIAL-null key is NOT unique-exempt (the
        // engine only exempts all-NULL keys, btr.cpp:5629; the live
        // engine refused a duplicate (NULL,2) into UNIQUE(X,Y))
        let (k, n) = build_index_key(
            &[seg(IDX_STRING, &Value::Null, 0), seg(IDX_NUMERIC, &one, 0)],
            false,
            false,
        )
        .unwrap();
        assert_eq!(k, vec![1, 0xBF, 0xF0]);
        assert!(!n);
        // only every-segment-NULL flags the exemption
        let (k, n) = build_index_key(
            &[seg(IDX_STRING, &Value::Null, 0), seg(IDX_NUMERIC, &Value::Null, 0)],
            false,
            false,
        )
        .unwrap();
        assert_eq!(k, Vec::<u8>::new());
        assert!(n);
        // single segment: no stuffing at all
        let (k, _) = build_index_key(&[seg(IDX_STRING, &ab, 0)], false, false).unwrap();
        assert_eq!(k, b"AB".to_vec());
    }

    #[test]
    fn descending_keys_complement_like_btr() {
        let seg = |itype, value, scale| KeySeg { itype, value, scale, charset: 0 };
        let ab = Value::Text("AB".into());
        // single descending segment = complemented ascending bytes
        let (k, _) = build_index_key(&[seg(IDX_STRING, &ab, 0)], true, false).unwrap();
        assert_eq!(k, vec![!b'A', !b'B']);
        // descending NULL is one pre-complement 0x00 byte -> 0xFF
        let (k, n) = build_index_key(&[seg(IDX_STRING, &Value::Null, 0)], true, false).unwrap();
        assert_eq!(k, vec![0xFF]);
        assert!(n);
        // a value whose pre-complement image starts with 0x00/0x01 gets
        // the 0x01 end-value guard prepended before the complement
        // (btr.cpp:3978): a near-minimum double's munged bytes start 0x00
        let neg = Value::Double(-1.7e308);
        let asc = index_key(IDX_NUMERIC, &neg, 0, 0).unwrap();
        assert_eq!(asc[0], 0x00);
        let (k, _) = build_index_key(&[seg(IDX_NUMERIC, &neg, 0)], true, false).unwrap();
        assert_eq!(k[0], !0x01u8); // the guard byte, complemented
        assert_eq!(k[1..], asc.iter().map(|b| !b).collect::<Vec<u8>>()[..]);
        // compound descending: markers and pad complement too
        let one = Value::Int(1);
        let (k, _) = build_index_key(
            &[seg(IDX_STRING, &ab, 0), seg(IDX_NUMERIC, &one, 0)],
            true,
            false,
        )
        .unwrap();
        assert_eq!(
            k,
            vec![!2u8, !b'A', !b'B', !0u8, !0u8, !1u8, !0xBFu8, !0xF0u8]
        );
    }

    #[test]
    fn keys_encode_like_compress() {
        // NULL: no data
        assert_eq!(index_key(IDX_STRING, &Value::Null, 0, 0), Some(vec![]));
        // strings: trailing pads stripped, empty collapses to one pad
        assert_eq!(
            index_key(IDX_STRING, &Value::Text("abc  ".into()), 0, 0),
            Some(b"abc".to_vec())
        );
        assert_eq!(index_key(IDX_STRING, &Value::Text("".into()), 0, 0), Some(vec![b' ']));
        assert_eq!(index_key(IDX_STRING, &Value::Text("   ".into()), 0, 0), Some(vec![b' ']));
        // idx_numeric doubles: 1.0 -> BE 3FF0.. -> flip sign bit, chop
        assert_eq!(index_key(IDX_NUMERIC, &Value::Int(1), 0, 0), Some(vec![0xBF, 0xF0]));
        assert_eq!(index_key(IDX_NUMERIC, &Value::Int(0), 0, 0), Some(vec![0x80]));
        // negative: complement of BE(-1.0 = BFF0..) = 400F FF..FF chopped? no -
        // complement keeps FFs: ~BF=0x40, ~F0=0x0F, ~00=FF x6 -> no zero chop
        assert_eq!(
            index_key(IDX_NUMERIC, &Value::Int(-1), 0, 0),
            Some(vec![0x40, 0x0F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF])
        );
        // scaled: NUMERIC(9,2) raw 150 scale -2 = 1.5
        assert_eq!(
            index_key(IDX_NUMERIC, &Value::Scaled(150, -2), 0, 0),
            index_key(IDX_NUMERIC, &Value::Double(1.5), 0, 0)
        );
        // ordering sanity across the encoding
        let k = |v: i64| index_key(IDX_NUMERIC, &Value::Int(v), 0, 0).unwrap();
        assert!(k(-5) < k(-1));
        assert!(k(-1) < k(0));
        assert!(k(0) < k(1));
        assert!(k(1) < k(2));
        assert!(k(2) < k(100));
        // int64 keys order too, incl. the short part
        let k64 = |v: i64| index_key(IDX_NUMERIC2, &Value::Int(v), 0, 0).unwrap();
        assert!(k64(-2) < k64(-1));
        assert!(k64(-1) < k64(0));
        assert!(k64(0) < k64(1));
        assert!(k64(9999) < k64(10000));
        assert!(k64(10000) < k64(10001));
        // booleans
        assert_eq!(index_key(IDX_BOOLEAN, &Value::Bool(false), 0, 0), Some(vec![0x80]));
        assert_eq!(index_key(IDX_BOOLEAN, &Value::Bool(true), 0, 0), Some(vec![0x81]));
    }

    #[test]
    fn node_roundtrip_through_read_node() {
        // write_node's bytes must decode through the btn.h readNode port
        let mut out = Vec::new();
        write_node(&mut out, true, false, 3, b"suffix", 0x12345, 0);
        let n = read_node(&out, 0, true).unwrap();
        assert_eq!(n.prefix, 3);
        assert_eq!(n.length, 6);
        assert_eq!(n.record_number, 0x12345);
        assert!(!n.is_end_bucket && !n.is_end_level);
        assert_eq!(&out[n.data_at..n.next_at], b"suffix");
        // non-leaf with page number and the 0/1-length shortcuts
        let mut out = Vec::new();
        write_node(&mut out, false, false, 0, b"", 7, 0xABCD);
        let n = read_node(&out, 0, false).unwrap();
        assert_eq!((n.prefix, n.length, n.record_number, n.page_number), (0, 0, 7, 0xABCD));
        let mut out = Vec::new();
        write_node(&mut out, true, true, 2, b"x", 99, 0);
        let n = read_node(&out, 0, true).unwrap();
        assert!(n.is_end_bucket);
        assert_eq!((n.prefix, n.length, n.record_number), (2, 1, 99));
    }

    #[test]
    fn int128_bcd_keys_are_order_preserving() {
        // zero: no digits, just the folded exponent 2*(BIAS+1) = 258
        assert_eq!(int128_bcd_key(0, 0), vec![1, 2]);
        // equal VALUES at different declared scales share one key -
        // the normalization makeIndexKey performs (5 = 5.0 = 5.00)
        assert_eq!(int128_bcd_key(5, 0), int128_bcd_key(50, -1));
        assert_eq!(int128_bcd_key(5, 0), int128_bcd_key(500, -2));
        // strictly increasing values give strictly increasing keys
        // under the tree's unsigned byte compare - negatives (nine's
        // complement + negated exponent), scale boundaries, extremes
        let samples: [i128; 15] = [
            i128::MIN,
            -1_000_000_000_000_000_000_000_000_000_000,
            -5_000_000_000,
            -11,
            -10,
            -3,
            -1,
            0,
            1,
            2,
            9,
            10,
            5_000_000_000,
            1_000_000_000_000_000_000_000_000_000_000,
            i128::MAX,
        ];
        let keys: Vec<Vec<u8>> = samples.iter().map(|v| int128_bcd_key(*v, 0)).collect();
        for w in keys.windows(2) {
            assert!(w[0] < w[1], "{:?} !< {:?}", w[0], w[1]);
        }
        // never past the engine's 19-byte cap (getIndexKeyLength)
        for k in &keys {
            assert!(k.len() <= 19, "key too long: {}", k.len());
        }
    }
}

/// Proofs, for every input within the stated bound (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;
    use std::cmp::Ordering;

    /// Every pair of doubles: their keys compare as they do, and equal
    /// ones (-0 and +0 too) share a key.
    #[kani::proof]
    #[kani::unwind(10)]
    fn double_keys_keep_the_order() {
        let (a, b): (f64, f64) = (kani::any(), kani::any());
        kani::assume(!a.is_nan() && !b.is_nan());
        let (ka, kb) = (double_bytes(a), double_bytes(b));
        assert_eq!(zero_chopped(&ka).cmp(zero_chopped(&kb)), a.partial_cmp(&b).unwrap());
    }

    /// Every pair of dates (and times: the same four bytes).
    #[kani::proof]
    #[kani::unwind(10)]
    fn date_keys_keep_the_order() {
        let (a, b): (i32, i32) = (kani::any(), kani::any());
        let (ka, kb) = (top_bit_flipped(a.to_be_bytes()), top_bit_flipped(b.to_be_bytes()));
        assert_eq!(zero_chopped(&ka).cmp(zero_chopped(&kb)), a.cmp(&b));
    }

    /// Every pair of timestamps, as the one number they are keyed by.
    #[kani::proof]
    #[kani::unwind(10)]
    fn timestamp_keys_keep_the_order() {
        let (a, b): (i64, i64) = (kani::any(), kani::any());
        let (ka, kb) = (top_bit_flipped(a.to_be_bytes()), top_bit_flipped(b.to_be_bytes()));
        assert_eq!(zero_chopped(&ka).cmp(zero_chopped(&kb)), a.cmp(&b));
    }

    /// The descending form of a key of one to four bytes, as
    /// [compress_seg] and [build_index_key] make it.
    fn descending(k: &[u8], out: &mut [u8; 5]) -> usize {
        let e = needs_escape(k) as usize;
        out[0] = 1;
        let mut i = 0;
        while i < k.len() {
            out[e + i] = k[i];
            i += 1;
        }
        for b in out.iter_mut() {
            *b = !*b;
        }
        e + k.len()
    }

    /// A DESCENDING index holds the same keys the other way round, with
    /// NULL after all of them: every pair of chopped keys of up to four
    /// bytes.
    #[kani::proof]
    #[kani::unwind(7)]
    fn descending_keys_turn_the_order_round() {
        let (a, b): ([u8; 4], [u8; 4]) = (kani::any(), kani::any());
        let (a, b) = (zero_chopped(&a), zero_chopped(&b));
        let (mut da, mut db) = ([0u8; 5], [0u8; 5]);
        let (na, nb) = (descending(a, &mut da), descending(b, &mut db));
        assert_eq!(key_cmp_desc(&da[..na], &db[..nb]), b.cmp(a));
        assert_eq!(key_cmp_desc(&da[..na], &[!0u8]), Ordering::Less); // NULL's
    }
}
