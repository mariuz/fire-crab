//! THE SAME QUESTION, ASKED OF BOTH ENGINES IN ONE PROCESS.
//!
//! The C++ side is Firebird's own code (a snippet over the client
//! library, or the embedded engine evaluating SQL); the Rust side is the
//! registry of pieces in `fire-crab-udr`. Every cell is a pair of calls
//! and their answers must be the same text.
//!
//! Skipped (and green) when the crate was built without Firebird.
use fire_crab_cxx as cxx;
use fire_crab_udr as rust;

/// xorshift: the corpora are the same on every run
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

fn show(r: &Result<Option<String>, String>) -> String {
    match r {
        Ok(Some(s)) => s.clone(),
        Ok(None) => "<null>".into(),
        Err(e) => format!("ERR {}", e),
    }
}

/// Collects the cells that differ, and fails the test with all of them.
#[derive(Default)]
struct Diffs {
    ran: usize,
    lines: Vec<String>,
}
impl Diffs {
    /// both answered: the texts must be equal. Both raised: agreed (the
    /// messages are each side's own). One raised: a difference.
    fn cell(&mut self, what: &str, cpp: Result<Option<String>, String>, rs: Result<Option<String>, String>) {
        self.ran += 1;
        let same = match (&cpp, &rs) {
            (Ok(a), Ok(b)) => a == b,
            (Err(_), Err(_)) => true,
            _ => false,
        };
        if !same {
            self.lines.push(format!("{}\n     c++:  {}\n     rust: {}", what, show(&cpp), show(&rs)));
        }
    }
    fn done(self, name: &str, at_least: usize) {
        assert!(self.ran >= at_least, "{}: only {} cells ran, {} were measured", name, self.ran, at_least);
        assert!(self.lines.is_empty(), "{}: {} of {} cells differ\n{}", name, self.lines.len(), self.ran, self.lines.join("\n"));
        eprintln!("{}: {} cells agree", name, self.ran);
    }
}

#[test]
fn the_snippets_are_registered() {
    if !cxx::available() {
        eprintln!("skipped: built without Firebird");
        return;
    }
    let n = cxx::names();
    for want in ["date.render", "date.encode", "time.render", "dec34.canon", "dec16.canon", "int128.render", "client.version"] {
        assert!(n.iter().any(|x| x == want), "snippet {} is missing from {:?}", want, n);
    }
    assert!(cxx::call("no.such", &[]).unwrap_err().contains("no C++ snippet"));
    // a snippet's own complaint arrives as an Err
    assert!(cxx::call("date.render", &[None]).is_err());
    // ...and the engine's status vector arrives with its gds code and text
    let e = cxx::call("dec34.canon", &[Some("not a number")]).unwrap_err();
    assert!(e.starts_with('['), "{}", e);
}

#[test]
fn dates_and_times() {
    if !cxx::available() {
        return;
    }
    let mut d = Diffs::default();
    let mut rng = Rng(0x9E3779B97F4A7C15);
    // 0001-01-01 .. 9999-12-31 in days since 1858-11-17, the edges first
    let mut days: Vec<i64> = vec![-678575, -678574, -1, 0, 1, 40587, 51544, 2973482, 2973483];
    for _ in 0..600 {
        days.push(rng.below(2973483 + 678575 + 1) as i64 - 678575);
    }
    for n in days {
        let s = n.to_string();
        d.cell(&format!("date {}", n), cxx::call("date.render", &[Some(&s)]), rust::call("date.render", &[Some(&s)]));
    }
    let mut units: Vec<u64> = vec![0, 1, 9999, 10000, 863_999_999, 432_000_000];
    for _ in 0..600 {
        units.push(rng.below(864_000_000));
    }
    for n in units {
        let s = n.to_string();
        d.cell(&format!("time {}", n), cxx::call("time.render", &[Some(&s)]), rust::call("time.render", &[Some(&s)]));
    }
    d.done("dates_and_times", 1200);
}

fn dec_corpus() -> Vec<String> {
    let mut v: Vec<String> = [
        "0", "-0", "1", "-1", "1.0", "1.10", "0.1", "0.000001", "1E+3", "1E-3", "12345678901234567890123456789012345",
        "9.999999999999999999999999999999999E+6144", "1E-6176", "1E-6143", "123.4500", "-7.50", "1E+10", "100", "1000000",
        "0.00", "0E+5", "5E-7", "1.5E-7", "123456789012345678901234567890.1234", "NaN", "Infinity", "-Infinity", "sNaN",
        "+12", ".5", "5.", "1e5", "0001.2300",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut rng = Rng(0xD1B54A32D192ED03);
    for _ in 0..400 {
        let digits = 1 + rng.below(36) as usize;
        let mut s = String::new();
        if rng.below(3) == 0 {
            s.push('-');
        }
        for i in 0..digits {
            if i > 0 && rng.below(12) == 0 && !s.contains('.') {
                s.push('.');
            }
            s.push((b'0' + rng.below(10) as u8) as char);
        }
        if rng.below(3) == 0 {
            s.push_str(&format!("E{}", rng.below(600) as i64 - 300));
        }
        v.push(s);
    }
    v
}

#[test]
fn decfloat_text() {
    if !cxx::available() {
        return;
    }
    let mut d = Diffs::default();
    for s in dec_corpus() {
        d.cell(&format!("dec34 '{}'", s), cxx::call("dec34.canon", &[Some(&s)]), rust::call("dec34.canon", &[Some(&s)]));
    }
    d.done("decfloat_text", 400);
}

#[test]
fn int128_text() {
    if !cxx::available() {
        return;
    }
    let mut d = Diffs::default();
    let mut rng = Rng(0xA0761D6478BD642F);
    let mut vals: Vec<i128> = vec![0, 1, -1, 5, -5, 10, 100, 12345, -12345, i64::MAX as i128, i64::MIN as i128, i128::MAX, i128::MIN + 1];
    for _ in 0..300 {
        let v = ((rng.next() as i128) << 64 | rng.next() as i128) >> rng.below(120);
        vals.push(v);
    }
    for v in vals {
        for scale in [0i32, -1, -2, -5, -18, -37, 2] {
            let (vs, ss) = (v.to_string(), scale.to_string());
            d.cell(
                &format!("int128 {} scale {}", v, scale),
                cxx::call("int128.render", &[Some(&vs), Some(&ss)]),
                rust::call("int128.render", &[Some(&vs), Some(&ss)]),
            );
        }
    }
    d.done("int128_text", 2000);
}

/// The embedded C++ engine evaluates the SQL; the Rust piece answers the
/// same operation.
#[test]
fn the_embedded_engine_against_the_pieces() {
    if !cxx::available() {
        return;
    }
    let eng = match cxx::Engine::scratch() {
        Ok(e) => e,
        Err(e) => {
            // an embedded attach needs the engine's lock directory: no
            // finding about a piece when this user may not write there
            eprintln!("skipped: the embedded engine did not attach: {}", e);
            return;
        }
    };
    // the engine answers at all, and a statement's effect is kept
    assert_eq!(eng.eval("1 + 1").unwrap().as_deref(), Some("2"));
    eng.exec("CREATE TABLE T (ID INTEGER, S VARCHAR(40))").unwrap();
    eng.exec("INSERT INTO T VALUES (1, 'straße')").unwrap();
    assert_eq!(eng.query("SELECT ID, S, NULL FROM T").unwrap().lines(), vec!["1|straße|<null>".to_string()]);
    assert!(eng.eval("1 / 0").unwrap_err().contains("335544321"), "the gds code of a division by zero");

    let mut d = Diffs::default();
    let q = |s: &str| s.replace('\'', "''");
    for s in ["abc", "Straße", "éàü ÿ", "ǆ ǅ ǈ", "ΑΒΓ αβγ ς", "İstanbul ıi", "ﬁ ﬂ", "", "MiXeD 123", "ёЁ жЖ"] {
        d.cell(&format!("UPPER('{}')", s), eng.eval(&format!("UPPER('{}')", q(s))), rust::call("upper", &[Some(s)]));
        d.cell(&format!("LOWER('{}')", s), eng.eval(&format!("LOWER('{}')", q(s))), rust::call("lower", &[Some(s)]));
    }
    let df = |s: &str| format!("CAST('{}' AS DECFLOAT(34))", s);
    let nums = ["0", "1", "-1", "2", "3", "0.1", "1.10", "7.50", "1E+10", "123456789.123456789", "9.99E+30", "-4.5E-20", "100", "0.000001"];
    for a in nums {
        for b in nums {
            for (op, piece) in [("+", "df.add"), ("-", "df.sub"), ("*", "df.mul"), ("/", "df.div")] {
                if op == "/" && b == "0" {
                    continue; // the engine raises; the piece answers a special value
                }
                d.cell(
                    &format!("{} {} {}", a, op, b),
                    eng.eval(&format!("{} {} {}", df(a), op, df(b))),
                    rust::call(piece, &[Some(a), Some(b)]),
                );
            }
        }
        for (f, piece) in [("SQRT", "df.sqrt"), ("LN", "df.ln"), ("EXP", "df.exp"), ("LOG10", "df.log10")] {
            if a == "0" && (f == "LN" || f == "LOG10") {
                // the engine's FUNCTION refuses a zero argument before any
                // arithmetic ("Argument for LN must be positive"); the piece
                // is the arithmetic under it and answers -Infinity
                continue;
            }
            d.cell(&format!("{}({})", f, a), eng.eval(&format!("{}({})", f, df(a))), rust::call(piece, &[Some(a)]));
        }
    }
    for (a, b) in [("2", "10"), ("2", "0.5"), ("10", "-3"), ("1.5", "2.5"), ("0", "0"), ("-8", "3"), ("-8", "0.5"), ("7", "0")] {
        d.cell(&format!("POWER({}, {})", a, b), eng.eval(&format!("POWER({}, {})", df(a), df(b))), rust::call("df.pow", &[Some(a), Some(b)]));
    }
    for s in ["0.1", "1", "1e10", "123456.789", "1e-7", "3.0e22", "0.30000000000000004", "-2.5", "1e300", "1e-300"] {
        d.cell(&format!("DOUBLE {}", s), eng.eval(&format!("CAST('{}' AS DOUBLE PRECISION)", s)), rust::call("double.render", &[Some(s)]));
    }
    for z in ["Europe/Bucharest", "UTC", "America/Sao_Paulo", "Asia/Kolkata"] {
        d.cell(
            &format!("zone {}", z),
            eng.eval(&format!("(SELECT RDB$TIME_ZONE_ID FROM RDB$TIME_ZONES WHERE RDB$TIME_ZONE_NAME = '{}')", z)),
            rust::call("tz.id", &[Some(z)]),
        );
    }
    d.done("the_embedded_engine_against_the_pieces", 860);
}
