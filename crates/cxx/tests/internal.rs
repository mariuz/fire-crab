//! ENGINE-INTERNAL C++ against its Rust conversion: `src/jrd/sqz.cpp`
//! compiled from the Firebird source tree, linked with the engine's own
//! objects, and called beside `fire_crab_ods::sqz` / `tra` in one process.
//!
//! Runs only when the crate was built with FIREBIRD_BUILD naming a
//! configured and built Firebird tree (qa/fbsrc-build.sh); green and
//! skipped otherwise.
use fire_crab_cxx as cxx;
use fire_crab_udr as rust;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02X}", x)).collect()
}

/// record-shaped bytes: runs of one byte (padding, NULL fields, blanks)
/// between stretches of noise, as a data page holds them
fn records() -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = vec![
        vec![],
        vec![7],
        vec![0; 2],
        vec![0; 3],
        vec![0; 127],
        vec![0; 128],
        vec![0; 129],
        vec![b' '; 300],
        vec![0; 70000],
        (0..=255u8).collect(),
        (0..600).map(|i| (i % 251) as u8).collect(),
        [vec![1, 2, 3], vec![0; 40000], vec![9, 9]].concat(),
    ];
    let mut rng = Rng(0x2545F4914F6CDD1D);
    for _ in 0..400 {
        let mut r = Vec::new();
        for _ in 0..1 + rng.below(12) {
            let n = match rng.below(6) {
                0 => rng.below(4),
                1 => 120 + rng.below(20),
                2 => rng.below(2000),
                _ => rng.below(40),
            } as usize;
            if rng.below(2) == 0 {
                let b = [0u8, b' ', 0xFF, rng.below(256) as u8][rng.below(4) as usize];
                r.extend(std::iter::repeat(b).take(n));
            } else {
                r.extend((0..n).map(|_| rng.below(256) as u8));
            }
        }
        v.push(r);
    }
    v
}

fn text(r: Result<Option<String>, String>) -> String {
    match r {
        Ok(Some(s)) => s,
        Ok(None) => "<null>".into(),
        Err(e) => format!("ERR {}", e),
    }
}

#[test]
fn record_compression_both_ways() {
    if !cxx::internal() {
        eprintln!("skipped: built without FIREBIRD_BUILD (no engine-internal C++)");
        return;
    }
    let (mut ran, mut same_bytes, mut diffs) = (0usize, 0usize, Vec::new());
    for rec in records() {
        let h = hex(&rec);
        let cpp_packed = text(cxx::call("sqz.pack", &[Some(&h)]));
        let rust_packed = text(rust::call("sqz.pack", &[Some(&h)]));
        // each side reads what the OTHER wrote, and its own
        for (who, call, packed) in [
            ("rust unpacks the engine's bytes", rust::call as fn(&str, &[Option<&str>]) -> _, &cpp_packed),
            ("rust unpacks its own", rust::call, &rust_packed),
        ] {
            ran += 1;
            let back = text(call("sqz.unpack", &[Some(packed)]));
            if back != h {
                diffs.push(format!("{} ({} bytes): {} -> {}", who, rec.len(), &packed[..packed.len().min(60)], &back[..back.len().min(60)]));
            }
        }
        for (who, packed) in [("the engine unpacks rust's bytes", &rust_packed), ("the engine unpacks its own", &cpp_packed)] {
            ran += 1;
            let back = text(cxx::call("sqz.unpack", &[Some(packed)]));
            if back != h {
                diffs.push(format!("{} ({} bytes): {} -> {}", who, rec.len(), &packed[..packed.len().min(60)], &back[..back.len().min(60)]));
            }
        }
        // ...and they write the SAME bytes
        ran += 1;
        if rust_packed == cpp_packed {
            same_bytes += 1;
        } else {
            diffs.push(format!("{} bytes pack differently\n     c++:  {}\n     rust: {}", rec.len(), &cpp_packed[..cpp_packed.len().min(80)], &rust_packed[..rust_packed.len().min(80)]));
        }
    }
    eprintln!("record_compression_both_ways: {} cells; {} of {} records pack to the engine's exact bytes", ran, same_bytes, records().len());
    assert!(diffs.is_empty(), "{} of {} cells differ\n{}", diffs.len(), ran, diffs.join("\n"));
    assert!(ran >= 2000);
}

#[test]
fn record_differences() {
    if !cxx::internal() {
        return;
    }
    let mut rng = Rng(0x9FB21C651E98DF25);
    let (mut ran, mut made, mut diffs) = (0usize, 0usize, Vec::new());
    for rec in records().into_iter().filter(|r| !r.is_empty() && r.len() < 4000) {
        // the same record with a few fields changed, as an UPDATE leaves it
        let mut newer = rec.clone();
        for _ in 0..1 + rng.below(4) {
            let at = rng.below(newer.len() as u64) as usize;
            let n = (1 + rng.below(8) as usize).min(newer.len() - at);
            for b in &mut newer[at..at + n] {
                *b = rng.below(256) as u8;
            }
        }
        let (old_h, new_h) = (hex(&rec), hex(&newer));
        // the engine makes the differences that turn the NEWER image back into the OLDER
        let cpp_made = cxx::call("diff.make", &[Some(&new_h), Some(&old_h)]).unwrap_or_else(|e| panic!("diff.make: {}", e));
        // ...and so does the conversion, byte for byte - including WHETHER they fit
        ran += 1;
        let rust_made = rust::call("diff.make", &[Some(&new_h), Some(&old_h)]).unwrap();
        if rust_made != cpp_made {
            diffs.push(format!("{} bytes: the differences are made differently\n     c++:  {:?}\n     rust: {:?}", rec.len(), cpp_made, rust_made));
        }
        // they do not fit: the engine stores the whole record
        let Some(d) = cpp_made else { continue };
        made += 1;
        for (who, back) in [
            ("the engine applies its differences", text(cxx::call("diff.apply", &[Some(&d), Some(&new_h)]))),
            ("rust applies the engine's differences", text(rust::call("diff.apply", &[Some(&d), Some(&new_h)]))),
        ] {
            ran += 1;
            if back != old_h {
                diffs.push(format!("{} ({} bytes, {} of differences)", who, rec.len(), d.len() / 2));
            }
        }
    }
    // shapes an UPDATE of a real record seldom makes: other lengths, long
    // differing stretches (the 127-byte literal limit), a change in the
    // last two bytes, one that overflows the 1024-byte buffer
    let mut shapes: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    for n in [1usize, 2, 3, 4, 126, 127, 128, 129, 254, 255, 256, 600, 1023, 1024, 1025, 3000] {
        let a: Vec<u8> = (0..n).map(|i| (i * 7) as u8).collect();
        let mut tail = a.clone();
        *tail.last_mut().unwrap() ^= 0xFF;
        let all: Vec<u8> = a.iter().map(|b| b ^ 0x55).collect();
        let every_other: Vec<u8> = a.iter().enumerate().map(|(i, b)| if i % 2 == 0 { *b } else { b ^ 1 }).collect();
        let every_third: Vec<u8> = a.iter().enumerate().map(|(i, b)| if i % 3 == 0 { b ^ 1 } else { *b }).collect();
        let longer: Vec<u8> = a.iter().copied().chain(std::iter::repeat(9).take(n / 2 + 1)).collect();
        let shorter = a[..n / 2].to_vec();
        for b in [a.clone(), tail, all, every_other, every_third, longer, shorter] {
            shapes.push((a.clone(), b.clone()));
            shapes.push((b, a.clone()));
        }
    }
    let mut refused = 0usize;
    for (r1, r2) in &shapes {
        let (h1, h2) = (hex(r1), hex(r2));
        let cpp_made = cxx::call("diff.make", &[Some(&h1), Some(&h2)]).unwrap_or_else(|e| panic!("diff.make: {}", e));
        let rust_made = rust::call("diff.make", &[Some(&h1), Some(&h2)]).unwrap();
        ran += 1;
        refused += cpp_made.is_none() as usize;
        if rust_made != cpp_made {
            diffs.push(format!("shape {} -> {} bytes\n     c++:  {:?}\n     rust: {:?}", r1.len(), r2.len(), cpp_made, rust_made));
        }
    }
    assert!(refused >= 10, "only {} shapes overflowed the difference buffer", refused);
    eprintln!("record_differences: {} cells over {} difference records and {} shapes ({} do not fit)", ran, made, shapes.len(), refused);
    assert!(diffs.is_empty(), "{} of {} cells differ\n{}", diffs.len(), ran, diffs.join("\n"));
    assert!(made >= 100, "only {} difference records were made", made);
}

/// THE INDEX NODE CODEC: `IndexNode::writeNode` / `getNodeSize` /
/// `readNode` / `computePrefix` (btn.cpp, btn.h) against `btr::node_header`,
/// `read_node` and `compute_prefix` - every flag form, every width of the
/// record number (to 41 bits), of the page number, of prefix and length.
#[test]
fn index_nodes() {
    if !cxx::internal() {
        return;
    }
    // the layout crates/hybrid states IndexNode with
    assert_eq!(text(cxx::call("btn.layout", &[])), "0,8,10,12,16,24,40,41,48", "IndexNode's layout moved: crates/hybrid must follow");
    let recnos: Vec<i64> = vec![
        0, 1, 31, 32, 4095, 4096, 524_287, 524_288, 67_108_863, 67_108_864, 8_589_934_591, 8_589_934_592,
        (1i64 << 40) - 1, 1i64 << 40, (1i64 << 41) - 1, -1,
    ];
    let pages: Vec<i64> = vec![0, 1, 127, 128, 16_383, 16_384, 2_097_151, 2_097_152, 268_435_455, 268_435_456, 0x7FFF_FFFF, -1];
    let prefixes = [0u16, 1, 127, 128, 300, 16_383];
    let lengths = [0usize, 1, 2, 127, 128, 500];
    let (mut ran, mut diffs) = (0usize, Vec::new());
    let mut cell = |args: [String; 6]| {
        let a: Vec<Option<&str>> = args.iter().map(|s| Some(s.as_str())).collect();
        let (c, r) = (text(cxx::call("btn.node", &a)), text(rust::call("btn.node", &a)));
        ran += 1;
        if c != r && diffs.len() < 8 {
            diffs.push(format!("btn.node{:?}\n     c++:  {} ... {}\n     rust: {} ... {}", &args[..3], &c[..c.len().min(24)], c.rsplit(':').next().unwrap(), &r[..r.len().min(24)], r.rsplit(':').next().unwrap()));
        }
    };
    for leaf in [1, 0] {
        for kind in [0, 2, 1] {
            for (i, &recno) in recnos.iter().enumerate() {
                for (j, &len) in lengths.iter().enumerate() {
                    let prefix = prefixes[(i + j) % prefixes.len()];
                    let page = pages[(i * 5 + j) % pages.len()];
                    let suffix: String = (0..len).map(|k| format!("{:02X}", (k * 13 + i) as u8)).collect();
                    cell([leaf.to_string(), kind.to_string(), prefix.to_string(), suffix, recno.to_string(), page.to_string()]);
                }
            }
            for &page in &pages {
                for &prefix in &prefixes {
                    cell([leaf.to_string(), kind.to_string(), prefix.to_string(), "AB".into(), "77".into(), page.to_string()]);
                }
            }
        }
    }
    let nodes = ran;
    let mut rng = Rng(0x243F6A8885A308D3);
    for _ in 0..400 {
        let common = rng.below(40) as usize;
        let mut p: Vec<u8> = (0..common).map(|_| rng.below(4) as u8).collect();
        let mut k = p.clone();
        for _ in 0..rng.below(6) {
            p.push(rng.below(256) as u8);
        }
        for _ in 0..rng.below(6) {
            k.push(rng.below(256) as u8);
        }
        let (ph, kh) = (hex(&p), hex(&k));
        let a = [Some(ph.as_str()), Some(kh.as_str())];
        ran += 1;
        let (c, r) = (text(cxx::call("btn.prefix", &a)), text(rust::call("btn.prefix", &a)));
        if c != r && diffs.len() < 8 {
            diffs.push(format!("btn.prefix({}, {}): c++ {} rust {}", ph, kh, c, r));
        }
    }
    eprintln!("index_nodes: {} cells ({} nodes written, sized and read back; {} prefixes)", ran, nodes, ran - nodes);
    assert!(diffs.is_empty(), "cells differ\n{}", diffs.join("\n"));
    assert!(nodes >= 900);
}

/// THE COMPRESSOR'S DECISIONS, not only its bytes: the run list the
/// engine's constructor makes of each record and the length it would
/// store it at (raw when packing gains nothing) against
/// `sqz::store_runs`, and `Compressor::getUnpackedLength` against
/// `sqz::unpacked_length` over every packed stream and over streams cut
/// short at each of their first bytes.
#[test]
fn record_compression_runs() {
    if !cxx::internal() {
        return;
    }
    // m_runs (an inline array of 256 ints behind its pool), its count and
    // data pointer, m_length - what crates/hybrid reads a Compressor by
    assert_eq!(text(cxx::call("sqz.layout", &[])), "0,1032,1040,1048,1056,4", "Compressor's layout moved: crates/hybrid must follow");
    let (mut ran, mut raw, mut diffs) = (0usize, 0usize, Vec::new());
    let mut cell = |name: &str, arg: &str, what: String| {
        let a = [Some(arg)];
        let (c, r) = (text(cxx::call(name, &a)), text(rust::call(name, &a)));
        ran += 1;
        if c != r && diffs.len() < 8 {
            diffs.push(format!("{} of {}\n     c++:  {}\n     rust: {}", name, what, &c[..c.len().min(100)], &r[..r.len().min(100)]));
        }
        c
    };
    for rec in records() {
        let h = hex(&rec);
        let runs = cell("sqz.runs", &h, format!("a {}-byte record", rec.len()));
        if runs.ends_with(':') {
            raw += 1;
        }
        let packed = text(cxx::call("sqz.pack", &[Some(&h)]));
        cell("sqz.unpacked_length", &packed, format!("a {}-byte record's stream", rec.len()));
        // cut short: inside a run header, inside a literal, on a boundary
        for cut in 1..packed.len().min(2 * 12) / 2 {
            cell("sqz.unpacked_length", &packed[..cut * 2], format!("the first {} bytes of a stream", cut));
        }
    }
    eprintln!("record_compression_runs: {} cells; {} of {} records are stored raw", ran, raw, records().len());
    assert!(diffs.is_empty(), "cells differ\n{}", diffs.join("\n"));
    assert!(ran >= 3000 && raw >= 5);
}

/// The jump node codec: `IndexJumpNode::getJumpNodeSize`, `writeJumpNode`
/// and `readJumpNode` against `btr::jump_node_size`, `jump_node_header`
/// and `read_jump_node`, over every one- and two-byte form of prefix and
/// length and offsets across a 32K page.
#[test]
fn index_jump_nodes() {
    if !cxx::internal() {
        return;
    }
    // the layout crates/hybrid states IndexJumpNode with
    assert_eq!(text(cxx::call("btn.jump_layout", &[])), "0,8,10,12,16,24", "IndexJumpNode's layout moved: crates/hybrid must follow");
    let prefixes = [0u16, 1, 127, 128, 129, 300, 16_383];
    let lengths = [0usize, 1, 2, 127, 128, 129, 500, 4000];
    let offsets = [0u16, 39, 255, 256, 4095, 8191, 16_384, 32_767, 65_535];
    let (mut ran, mut diffs) = (0usize, Vec::new());
    for (i, &prefix) in prefixes.iter().enumerate() {
        for (j, &len) in lengths.iter().enumerate() {
            for &offset in &offsets {
                let data: String = (0..len).map(|k| format!("{:02X}", (k * 7 + i + j) as u8)).collect();
                let args = [prefix.to_string(), data, offset.to_string()];
                let a: Vec<Option<&str>> = args.iter().map(|s| Some(s.as_str())).collect();
                let (c, r) = (text(cxx::call("btn.jump", &a)), text(rust::call("btn.jump", &a)));
                ran += 1;
                if c != r && diffs.len() < 8 {
                    diffs.push(format!("btn.jump({}, {} bytes, {})\n     c++:  {} ... {}\n     rust: {} ... {}", prefix, len, offset, &c[..c.len().min(24)], c.rsplit(':').next().unwrap(), &r[..r.len().min(24)], r.rsplit(':').next().unwrap()));
                }
            }
        }
    }
    eprintln!("index_jump_nodes: {} jump nodes sized, written and read back", ran);
    assert!(diffs.is_empty(), "cells differ\n{}", diffs.join("\n"));
    assert!(ran >= 500);
}
