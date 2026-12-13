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
    let mut out = Vec::with_capacity((input.len() * 2).min(min_len.saturating_add(64)));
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
            out.resize(out.len() + run, b);
        }
    }
    Some(out)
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
        let mut max = end - data;
        if max < MIN_COMPRESS_RUN {
            continue;
        }
        let run_start = data;
        let c = input[data];
        loop {
            if input[data] != c {
                break;
            }
            data += 1;
            max -= 1;
            if max == 0 {
                break;
            }
        }
        let count = data - run_start;
        if count < MIN_COMPRESS_RUN {
            literal(&mut runs, count as i64);
            continue;
        }
        runs.push(-(count as i64));
    }
    // Compressor::pack
    let mut out = Vec::with_capacity(input.len() / 2 + 8);
    let mut at = 0usize;
    for &length in &runs {
        if length < 0 {
            let zip = (-length) as usize;
            if zip <= 128 {
                out.push(length as i8 as u8);
            } else if zip <= u16::MAX as usize {
                out.push(-1i8 as u8);
                out.extend_from_slice(&(zip as u16).to_le_bytes());
            } else {
                out.push(-2i8 as u8);
                out.extend_from_slice(&(zip as u32).to_le_bytes());
            }
            out.push(input[at]);
            at += zip;
        } else {
            let n = length as usize;
            out.push(n as u8);
            out.extend_from_slice(&input[at..at + n]);
            at += n;
        }
    }
    out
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
mod tests {
    use super::*;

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
