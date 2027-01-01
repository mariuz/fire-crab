//! Record run-length compression, converted from `src/jrd/sqz.cpp`.
//!
//! Every record version on a data page is stored RLE-compressed. The
//! scheme is a stream of signed control bytes:
//!
//! - `n > 0`: the next `n` bytes are literal data.
//! - `n in -128..=-3`: the next ONE byte repeats `-n` times.
//! - `n == -1` (Firebird 4+): a little-endian `u16` length follows,
//!   then the byte to repeat - long runs without chaining -128s.
//! - `n == -2` (Firebird 4+): same with a `u32` length.
//!
//! The decompressor accepts all forms (like `Compressor::unpack`); the
//! compressor here emits the classic forms plus `-1` for long runs -
//! enough for byte-exact round trips and for compressing test data the
//! C++ engine would accept.

/// The most [unpack] produces: twice the engine's MAX_RECORD_SIZE (val.h:54,
/// 1 MB). Seven bytes of a damaged record can ask for 4 GB.
pub const MAX_UNPACKED: usize = 2 << 20;

/// Decompress `input` into a Vec. Returns None on a malformed stream
/// (truncated run), mirroring unpack's "decompression error" path.
pub fn unpack(input: &[u8]) -> Option<Vec<u8>> {
    unpack_prefix(input, usize::MAX)
}

/// [unpack], stopping once at least `min_len` bytes have been produced -
/// the PREFIX a reader that needs only the first N bytes of a record's
/// image wants, so a scan projecting a low-offset column need not
/// decompress the whole row. The returned image is `>= min_len` bytes
/// (or the whole record when it is shorter), and a field whose bytes fall
/// PAST the prefix reads out of bounds - which is why the caller must
/// pass a `min_len` covering every field it decodes (see the column-read
/// mask at the scan). `usize::MAX` decompresses the whole record, exactly
/// as [unpack] always did.
///
/// NOTE: stopping early does not validate the rest of the stream, so a
/// record whose TAIL is corrupt still yields a prefix here where full
/// [unpack] would answer None. That only diverges on a corrupt file, and
/// the prefix it returns is the same bytes the full unpack would have put
/// there.
pub fn unpack_prefix(input: &[u8], min_len: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(unpacked_len(input).min(min_len.saturating_add(128)));
    let mut i = 0usize;
    while i < input.len() {
        if out.len() >= min_len {
            break;
        }
        let control = input[i] as i8;
        i += 1;
        if control >= 0 {
            let n = control as usize;
            if i + n > input.len() {
                return None;
            }
            out.extend_from_slice(&input[i..i + n]);
            i += n;
        } else {
            let run: usize = match control {
                -1 => {
                    if i + 2 > input.len() {
                        return None;
                    }
                    let n = u16::from_le_bytes([input[i], input[i + 1]]) as usize;
                    i += 2;
                    n
                }
                -2 => {
                    if i + 4 > input.len() {
                        return None;
                    }
                    let n = u32::from_le_bytes([input[i], input[i + 1], input[i + 2], input[i + 3]])
                        as usize;
                    i += 4;
                    n
                }
                _ => (-(control as i32)) as usize,
            };
            if i >= input.len() {
                return None;
            }
            let b = input[i];
            i += 1;
            if run > MAX_UNPACKED.saturating_sub(out.len()) {
                return None;
            }
            out.resize(out.len() + run, b);
        }
    }
    Some(out)
}

/// How long the record is, by its control bytes alone: a system row is
/// mostly runs, and its buffer grew five or six times. A wrong stream's
/// answer is only a first capacity, and no more than a page's record takes.
fn unpacked_len(input: &[u8]) -> usize {
    let (mut i, mut len) = (0usize, 0usize);
    while let Some(c) = input.get(i) {
        let c = *c as i8;
        let (run, step) = match c {
            0.. => (c as usize, 1 + c as usize),
            -1 => (input.get(i + 1..i + 3).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize), 4),
            -2 => (input.get(i + 1..i + 5).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize), 6),
            _ => (-(c as i32) as usize, 2),
        };
        len = len.saturating_add(run);
        i += step;
    }
    len.min(65_536)
}

/// `Compressor::unpack` (sqz.cpp:462) with the engine's own contract:
/// decompress `input` INTO a buffer the caller owns and answer how many
/// bytes were written - no allocation. None is the engine's BUGCHECK 179,
/// "decompression overran buffer": a truncated stream, or one that holds
/// more than `out`. This is the function `fire-crab-hybrid` puts in the
/// engine in place of the C++ one.
pub fn unpack_into(input: &[u8], out: &mut [u8]) -> Option<usize> {
    let (mut i, mut o) = (0usize, 0usize);
    while i < input.len() {
        let control = input[i] as i8;
        i += 1;
        if control < 0 {
            let run = match control {
                -1 => {
                    let n = u16::from_le_bytes(input.get(i..i + 2)?.try_into().ok()?) as usize;
                    i += 2;
                    n
                }
                -2 => {
                    let n = u32::from_le_bytes(input.get(i..i + 4)?.try_into().ok()?) as usize;
                    i += 4;
                    n
                }
                _ => (-(control as i32)) as usize,
            };
            let b = *input.get(i)?;
            i += 1;
            out.get_mut(o..o.checked_add(run)?)?.fill(b);
            o += run;
        } else {
            let n = control as usize;
            out.get_mut(o..o + n)?.copy_from_slice(input.get(i..i + n)?);
            o += n;
            i += n;
        }
    }
    Some(o)
}

/// Compress `input` EXACTLY AS THE ENGINE DOES: `Compressor::Compressor`
/// (sqz.cpp:104, long runs allowed, never "unpacked") followed by
/// `Compressor::pack` (sqz.cpp:330), byte for byte.
///
/// The rules that make the bytes the engine's and not merely a valid
/// stream (all measured against `src/jrd/sqz.cpp` itself, compiled into
/// this crate's tests' process by `fire-crab-cxx`, 2026-12-13 - before
/// that this was a simplification that compressed runs of 3 and never
/// wrote the `-2` form):
/// - a run is compressed only from `MIN_COMPRESS_RUN` = 8 equal bytes;
///   a shorter one is literal data ("this badly affects decompression
///   speed");
/// - the scan for a run looks for THREE equal bytes and stops two short
///   of the end, so the last bytes of a stretch are always literal;
/// - literal stretches are cut at 127 and a short one is merged into the
///   literal run before it when that still has room;
/// - a run of up to 128 is one control byte, up to 65535 the `-1` form
///   with a `u16`, anything longer the `-2` form with a `u32`.
///
/// Whether the record is then stored packed at all (the engine stores it
/// raw, `rhd_not_packed`, when packing gains nothing) is the caller's
/// decision, as it is `Compressor`'s caller's.
pub fn pack(input: &[u8]) -> Vec<u8> {
    let runs = runs(input);
    let mut out = vec![0u8; packed_length(&runs)];
    encode_runs(&runs, input, &mut out);
    out
}

/// The bytes a run list packs to - `Compressor`'s `m_length` of a
/// record it compresses.
pub fn packed_length(runs: &[i64]) -> usize {
    runs.iter()
        .map(|&r| match r {
            r if r >= 0 => 1 + r as usize,
            r if -r <= 128 => 2,
            r if -r <= u16::MAX as i64 => 4,
            _ => 6,
        })
        .sum()
}

/// What the engine STORES of a record: (length on the page, run list).
/// An empty list means raw - when packing would not make the record
/// shorter the constructor drops its runs and the record goes down as it
/// is (`rhd_not_packed`).
pub fn store_runs(input: &[u8]) -> (usize, Vec<i64>) {
    let runs = runs(input);
    let packed = packed_length(&runs);
    if packed >= input.len() {
        (input.len(), Vec::new())
    } else {
        (packed, runs)
    }
}

/// `Compressor::truncate` (sqz.cpp): keep of a record what packs into
/// `out_length` bytes - `runs` is what [store_runs] gave (empty = raw)
/// and is cut down to the leading part. Returns (the leading input bytes
/// that fit, the bytes they are stored in); the runs come back empty
/// when that leading part is no shorter packed than raw.
pub fn truncate(runs: &mut Vec<i64>, out_length: usize) -> (usize, usize) {
    if runs.is_empty() {
        return (out_length, out_length);
    }
    let mut space = out_length as i64;
    let (mut in_length, mut keep, mut length_out) = (0usize, 0usize, 0usize);
    for length in runs.iter_mut() {
        space -= 1;
        if space <= 0 {
            break;
        }
        if *length < 0 {
            let zip = (-*length) as usize;
            let run = 1 + if zip <= 128 { 0 } else if zip <= u16::MAX as usize { 2 } else { 4 };
            space -= run as i64;
            if space < 0 {
                break;
            }
            length_out += run + 1;
            in_length += zip;
        } else {
            space -= *length;
            if space < 0 {
                *length += space; // how many bytes fit
                length_out += *length as usize + 1;
                in_length += *length as usize;
                keep += 1;
                break;
            }
            length_out += *length as usize + 1;
            in_length += *length as usize;
        }
        keep += 1;
    }
    // is the leading part still worth packing
    if length_out >= in_length {
        runs.clear();
        return (out_length, out_length);
    }
    runs.truncate(keep);
    (in_length, length_out)
}

/// `Compressor::truncateTail` (sqz.cpp): take off the END of a record
/// what packs into `out_length` bytes. `runs` / `length` are what
/// [store_runs] gave (empty runs = raw) and come back describing the
/// leading part that is left; the runs come back empty when that part
/// is no shorter packed than raw. Returns the trailing input bytes taken.
pub fn truncate_tail(runs: &mut Vec<i64>, length: &mut usize, out_length: usize) -> usize {
    if runs.is_empty() {
        *length -= out_length;
        return out_length;
    }
    let mut space = out_length as i64;
    let mut in_length = 0usize;
    while let Some(&last) = runs.last() {
        space -= 1;
        if space <= 0 {
            break;
        }
        if last < 0 {
            let zip = (-last) as usize;
            let run = 1 + if zip <= 128 { 0 } else if zip <= u16::MAX as usize { 2 } else { 4 };
            space -= run as i64;
            if space < 0 {
                break;
            }
            *length -= run + 1;
            in_length += zip;
        } else {
            space -= last;
            if space < 0 {
                let fit = (last + space) as usize; // how many bytes fit
                *runs.last_mut().unwrap() -= fit as i64;
                *length -= fit;
                in_length += fit;
                break;
            }
            *length -= last as usize + 1;
            in_length += last as usize;
        }
        runs.pop();
    }
    // is what is left still worth packing
    let org: usize = runs.iter().map(|r| r.unsigned_abs() as usize).sum();
    if *length >= org {
        runs.clear();
        *length = org;
    }
    in_length
}

/// `Compressor::pack` (sqz.cpp): lay a record down by a run list - a
/// positive run is that many literal bytes behind their count, a
/// negative one a repeated byte behind its length (one control byte up
/// to 128, the `-1` form with a `u16` up to 65535, the `-2` form with a
/// `u32` beyond). Returns the bytes written, None when `input` or `out`
/// is too short for the runs.
pub fn encode_runs(runs: &[i64], input: &[u8], out: &mut [u8]) -> Option<usize> {
    let (mut at, mut o) = (0usize, 0usize);
    for &length in runs {
        if length < 0 {
            let zip = (-length) as usize;
            if zip <= 128 {
                *out.get_mut(o)? = length as i8 as u8;
                o += 1;
            } else if zip <= u16::MAX as usize {
                *out.get_mut(o)? = -1i8 as u8;
                out.get_mut(o + 1..o + 3)?.copy_from_slice(&(zip as u16).to_le_bytes());
                o += 3;
            } else {
                *out.get_mut(o)? = -2i8 as u8;
                out.get_mut(o + 1..o + 5)?.copy_from_slice(&(zip as u32).to_le_bytes());
                o += 5;
            }
            *out.get_mut(o)? = *input.get(at)?;
            o += 1;
            at += zip;
        } else {
            let n = length as usize;
            *out.get_mut(o)? = n as u8;
            out.get_mut(o + 1..o + 1 + n)?.copy_from_slice(input.get(at..at + n)?);
            o += 1 + n;
            at += n;
        }
    }
    Some(o)
}

/// `Compressor::getUnpackedLength` (sqz.cpp): the record length a
/// compressed stream unpacks to, 0 for a stream that ends inside a
/// repeat run's header.
pub fn unpacked_length(input: &[u8]) -> u32 {
    let end = input.len();
    let (mut at, mut result) = (0usize, 0u32);
    while at < end {
        let length = input[at] as i8 as i32;
        at += 1;
        if length < 0 {
            let mut zip = (-length) as u32;
            if length == -1 {
                // past the end here the engine reads on and then answers 0
                let Some(b) = input.get(at..at + 2) else { return 0 };
                zip = u16::from_le_bytes([b[0], b[1]]) as u32;
                at += 2;
            } else if length == -2 {
                let Some(b) = input.get(at..at + 4) else { return 0 };
                zip = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                at += 4;
            }
            if at >= end {
                return 0;
            }
            at += 1;
            result = result.wrapping_add(zip);
        } else {
            result = result.wrapping_add(length as u32);
            at += length as usize;
        }
    }
    result
}

/// How many bytes at the start of `input` equal its first one. Sixteen at a
/// time: the blanks of a VARCHAR(32000) are most of what storing a row costs.
fn repeated(input: &[u8]) -> usize {
    let Some(&c) = input.first() else { return 0 };
    let same = [c; 16];
    let whole = input.chunks_exact(16).take_while(|w| **w == same).count() * 16;
    whole + input[whole..].iter().take_while(|b| **b == c).count()
}

/// The run list `Compressor`'s constructor makes of a record (sqz.cpp):
/// positive = literal bytes, negative = a repeated byte. See [pack].
pub fn runs(input: &[u8]) -> Vec<i64> {
    const MIN_COMPRESS_RUN: usize = 8;
    const MAX_NONCOMP_RUN: i64 = 127;
    let end = input.len();
    let mut runs: Vec<i64> = Vec::new();
    // Compressor::nonCompressableRun
    fn literal(runs: &mut Vec<i64>, mut length: i64) {
        if let Some(last) = runs.last_mut() {
            if *last > 0 && *last < MAX_NONCOMP_RUN {
                let m = (MAX_NONCOMP_RUN - *last).min(length);
                length -= m;
                *last += m;
            }
        }
        if length > 0 {
            runs.push(length);
        }
    }
    let mut data = 0usize;
    while data < end {
        let mut count = end - data;
        let start = data;
        // the length of the stretch that does not compress
        if count >= MIN_COMPRESS_RUN {
            let mut max = count - 1;
            loop {
                if input[data] == input[data + 1] && input[data] == input[data + 2] {
                    count = data - start;
                    break;
                }
                data += 1;
                max -= 1;
                if max <= 1 {
                    break;
                }
            }
        }
        data = start + count;
        let mut left = count as i64;
        while left > 0 {
            let m = left.min(MAX_NONCOMP_RUN);
            literal(&mut runs, m);
            left -= m;
        }
        // a run that is long enough
        if end - data < MIN_COMPRESS_RUN {
            continue;
        }
        let count = repeated(&input[data..]);
        data += count;
        if count < MIN_COMPRESS_RUN {
            literal(&mut runs, count as i64);
            continue;
        }
        runs.push(-(count as i64));
    }
    runs
}

/// The run-length stream `gbak` writes into a backup (burp's own
/// compressor, not `Compressor`): runs of 3+ identical bytes become
/// repeat runs, everything else is literal, long runs use the -1 form.
/// Kept apart from [pack] because a backup's bytes are compared with the
/// engine's gbak, not with a data page.
pub fn pack_rle3(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(input.len() + input.len() / 127 + 1);
    let mut i = 0usize;
    let mut literal_start = 0usize;

    let flush_literals = |out: &mut Vec<u8>, from: usize, to: usize, input: &[u8]| {
        let mut s = from;
        while s < to {
            let n = (to - s).min(127);
            out.push(n as u8);
            out.extend_from_slice(&input[s..s + n]);
            s += n;
        }
    };

    while i < input.len() {
        let b = input[i];
        let mut run = 1usize;
        while i + run < input.len() && input[i + run] == b {
            run += 1;
        }
        if run >= 3 {
            flush_literals(&mut out, literal_start, i, input);
            let mut left = run;
            while left >= 3 {
                if left > 128 {
                    let n = left.min(u16::MAX as usize);
                    out.push(-1i8 as u8);
                    out.extend_from_slice(&(n as u16).to_le_bytes());
                    out.push(b);
                    left -= n;
                } else {
                    out.push((-(left as i32)) as i8 as u8);
                    out.push(b);
                    left = 0;
                }
            }
            i += run - left;
            // a residual run < 3 goes back to literals
            literal_start = i;
            i += left;
        } else {
            i += run;
        }
    }
    flush_literals(&mut out, literal_start, input.len(), input);
    out
}

#[cfg(test)]
mod truncate_tests {
    use super::*;

    #[test]
    fn the_leading_part_that_fits() {
        // 40 literals, 300 of one byte, 40 literals, 20 of one byte
        let mut input: Vec<u8> = (1..=40).collect();
        input.extend([7u8; 300]);
        input.extend(50..90u8);
        input.extend([0u8; 20]);
        let (len, runs) = store_runs(&input);
        assert_eq!((len, runs.clone()), (41 + 4 + 41 + 2, vec![40, -300, 40, -20]));
        for out in 2..len {
            let mut r = runs.clone();
            let (kept, size) = truncate(&mut r, out);
            assert!(size <= out && kept <= input.len(), "out {}: {} bytes in {}", out, kept, size);
            if r.is_empty() {
                // not worth packing: the bytes themselves
                assert_eq!((kept, size), (out, out));
            } else {
                let mut buf = vec![0u8; size];
                assert_eq!(encode_runs(&r, &input, &mut buf), Some(size));
                assert_eq!(unpack(&buf).unwrap(), &input[..kept]);
            }
        }
        // a cut inside the first literal run keeps what fits of it - no
        // shorter packed than raw, so it goes raw; past the long run it packs
        let mut r = runs.clone();
        assert_eq!(truncate(&mut r, 20), (20, 20));
        assert!(r.is_empty());
        let mut r = runs.clone();
        assert_eq!(truncate(&mut r, 60), (354, 60));
        assert_eq!(r, vec![40, -300, 14]);
    }

    #[test]
    fn the_trailing_part_that_fits_comes_off() {
        let mut input: Vec<u8> = (1..=40).collect();
        input.extend([7u8; 300]);
        input.extend(50..90u8);
        input.extend([0u8; 20]);
        let (len, runs) = store_runs(&input);
        for out in 2..len {
            let (mut r, mut l) = (runs.clone(), len);
            let taken = truncate_tail(&mut r, &mut l, out);
            let left = input.len() - taken;
            // the tail packs (afresh) into the room it was measured for
            let (tail_len, _) = store_runs(&input[left..]);
            assert!(tail_len <= out, "out {}: a tail of {} bytes packs to {}", out, taken, tail_len);
            // what is left is described: raw, or runs that pack to `l`
            if r.is_empty() {
                assert_eq!(l, left);
            } else {
                let mut buf = vec![0u8; l];
                assert_eq!(encode_runs(&r, &input, &mut buf), Some(l));
                assert_eq!(unpack(&buf).unwrap(), &input[..left]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_damaged_run_length_asks_for_no_memory() {
        let run = |n: u32| [&[0xFEu8][..], &n.to_le_bytes(), b"x"].concat();
        assert_eq!(unpack(&run(u32::MAX)), None);
        assert_eq!(unpack_prefix(&run(u32::MAX), 1), None);
        assert_eq!(unpack(&[run(MAX_UNPACKED as u32), vec![0xF8, 0]].concat()), None);
        // the longest record the engine stores
        assert_eq!(unpack(&run(1 << 20)).unwrap().len(), 1 << 20);
    }

    /// EVERY record up to 16 bytes, by way of two byte values. [runs]
    /// decides by one question, whether a byte equals the one before it
    /// (its look two ahead is asked only where the next is equal, and its
    /// comparison with the run's first byte only inside the run), so a
    /// record packs like the two-valued one with the same changes. A model
    /// checker did not get through the growing run list; this is the same
    /// claim by enumeration.
    #[test]
    fn a_repeated_byte_is_counted_as_one_at_a_time() {
        assert_eq!(repeated(&[]), 0);
        // every length about the block's, ended by another byte or by the
        // end, from every alignment
        for lead in 0..17 {
            for n in 1..70 {
                for tail in 0..20 {
                    let mut v = vec![9u8; lead];
                    v.extend(std::iter::repeat_n(7u8, n));
                    v.extend((0..tail).map(|i| if i % 3 == 0 { 8 } else { 7 }));
                    let s = &v[lead..];
                    assert_eq!(repeated(s), s.iter().take_while(|b| **b == s[0]).count(), "{lead} {n} {tail}");
                }
            }
        }
    }

    #[test]
    fn every_short_record_packs_and_unpacks() {
        for len in 0..=16usize {
            for bits in 0..1u32 << len {
                let record: Vec<u8> = (0..len).map(|i| if bits >> i & 1 == 1 { 0x41 } else { 0 }).collect();
                let runs = runs(&record);
                assert_eq!(runs.iter().map(|r| r.unsigned_abs() as usize).sum::<usize>(), len);
                assert!(runs.iter().all(|r| (1..=127).contains(r) || *r <= -8), "{runs:?}");
                let packed = pack(&record);
                assert_eq!(packed.len(), packed_length(&runs));
                let mut back = vec![0xFF; len];
                assert_eq!(unpack_into(&packed, &mut back), Some(len));
                assert_eq!(back, record);
                assert_eq!(unpack(&packed).as_deref(), Some(&record[..]));
            }
        }
    }

    #[test]
    fn unpack_into_is_unpack_and_refuses_what_does_not_fit() {
        for case in [&b""[..], &b"abc"[..], &[0u8; 1000][..], &[7u8; 70000][..], &b"abcaaaaaaaaaaaaadef"[..]] {
            let packed = pack(case);
            let mut buf = vec![0xEEu8; case.len() + 3];
            assert_eq!(unpack_into(&packed, &mut buf), Some(case.len()));
            assert_eq!(&buf[..case.len()], case);
            if !case.is_empty() {
                assert_eq!(unpack_into(&packed, &mut buf[..case.len() - 1]), None, "one byte short");
                assert_eq!(unpack_into(&packed[..packed.len() - 1], &mut buf), None, "truncated");
            }
        }
    }

    #[test]
    fn roundtrip_simple() {
        for case in [
            &b""[..],
            &b"a"[..],
            &b"abc"[..],
            &b"aaaa"[..],
            &b"abcaaaaaaaaaadef"[..],
            &[0u8; 1000][..],
        ] {
            assert_eq!(unpack(&pack(case)).unwrap(), case, "case {:?}", case);
        }
    }

    #[test]
    fn unpack_prefix_stops_at_min_len_and_matches_the_whole() {
        // a mix of a literal run and a repeat run, so stopping lands in
        // the middle of both cases
        let data: Vec<u8> = b"abcdef".iter().copied().chain(std::iter::repeat(b'z').take(50)).collect();
        let packed = pack(&data);
        let whole = unpack(&packed).unwrap();
        assert_eq!(whole, data);
        // every prefix length: >= min_len bytes, and a byte-prefix of the whole
        for min in [0usize, 1, 3, 6, 7, 20, 56, 1000] {
            let p = unpack_prefix(&packed, min).unwrap();
            assert!(p.len() >= min.min(data.len()), "min {min}: got {}", p.len());
            assert_eq!(&whole[..p.len()], &p[..], "min {min}: prefix must match the whole");
        }
        // MAX is exactly the whole record
        assert_eq!(unpack_prefix(&packed, usize::MAX).unwrap(), data);
    }

    #[test]
    fn roundtrip_long_runs_use_extended_form() {
        let data = vec![7u8; 100_000];
        let packed = pack(&data);
        // the -1 form makes this tiny: ~7 bytes per 64K run
        assert!(packed.len() < 32, "packed to {} bytes", packed.len());
        assert_eq!(unpack(&packed).unwrap(), data);
    }

    #[test]
    fn unpack_classic_engine_stream() {
        // 3 literals, then 'x' repeated 5 times, then 2 literals -
        // the exact byte stream sqz.cpp's classic compressor emits
        let stream = [3, b'a', b'b', b'c', (-5i8) as u8, b'x', 2, b'd', b'e'];
        assert_eq!(unpack(&stream).unwrap(), b"abcxxxxxde");
    }

    #[test]
    fn unpack_extended_forms() {
        // -1: u16 length; -2: u32 length (Firebird 4+, sqz.cpp:434-443)
        let mut stream = vec![(-1i8) as u8];
        stream.extend_from_slice(&300u16.to_le_bytes());
        stream.push(b'z');
        assert_eq!(unpack(&stream).unwrap(), vec![b'z'; 300]);

        let mut stream = vec![(-2i8) as u8];
        stream.extend_from_slice(&70_000u32.to_le_bytes());
        stream.push(b'q');
        assert_eq!(unpack(&stream).unwrap(), vec![b'q'; 70_000]);
    }

    #[test]
    fn truncated_streams_error() {
        assert!(unpack(&[5, b'a']).is_none()); // promised 5 literals
        assert!(unpack(&[(-4i8) as u8]).is_none()); // run with no byte
        assert!(unpack(&[(-1i8) as u8, 0x01]).is_none()); // half a u16
    }

    /// Random-ish data survives round trips (deterministic xorshift,
    /// no external crates).
    #[test]
    fn roundtrip_pseudorandom() {
        let mut x: u32 = 0x1234_5678;
        let data: Vec<u8> = (0..50_000)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x & 0xff) as u8
            })
            .collect();
        assert_eq!(unpack(&pack(&data)).unwrap(), data);
    }
}

/// Proofs, for every input within the stated bound (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;

    /// Every run length the compressor may write, 3 to 2^32-1, is read
    /// back as itself, whichever of the three forms it takes, and takes
    /// the bytes [packed_length] said it would. (1 and 2 cannot be
    /// written: their control bytes name the long forms.)
    #[kani::proof]
    #[kani::unwind(8)]
    fn a_run_length_survives_its_form() {
        let n: u32 = kani::any();
        kani::assume(n >= 3);
        let runs = [-(n as i64)];
        let mut out = [0u8; 6];
        let k = encode_runs(&runs, &[kani::any()], &mut out).unwrap();
        assert_eq!(k, packed_length(&runs));
        assert_eq!(unpacked_length(&out[..k]), n);
    }

    /// No stream makes the decompressor panic or write past the buffer,
    /// and what it accepts has the length [unpacked_length] answers.
    #[kani::proof]
    #[kani::unwind(9)]
    fn unpack_into_is_total() {
        let bytes: [u8; 6] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= bytes.len());
        let mut out = [0u8; 8];
        if let Some(n) = unpack_into(&bytes[..len], &mut out) {
            assert!(n <= out.len());
            assert_eq!(unpacked_length(&bytes[..len]) as usize, n);
        }
    }

    /// The part of a record [truncate] keeps fits the room it was given.
    #[kani::proof]
    #[kani::unwind(4)]
    fn a_truncated_record_fits() {
        let run = || {
            let r: i64 = kani::any();
            kani::assume((r >= 1 && r <= 127) || (r <= -8 && r >= -(u16::MAX as i64) - 9));
            r
        };
        let mut runs = vec![run(), run()];
        let room: usize = kani::any();
        kani::assume(room >= 1 && room < packed_length(&runs));
        let total: usize = runs.iter().map(|r| r.unsigned_abs() as usize).sum();
        let (taken, stored) = truncate(&mut runs, room);
        assert!(stored <= room);
        if !runs.is_empty() {
            assert!(taken <= total);
            assert!(stored < taken);
            assert_eq!(stored, packed_length(&runs));
        }
    }
}
