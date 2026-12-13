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
