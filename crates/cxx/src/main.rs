//! fccxx - ask the C++ side, the Rust side, or both, from a shell.
//!
//!   fccxx names                       the C++ snippets and the Rust pieces
//!   fccxx call <snippet> [arg..]      a C++ snippet (an argument `NULL` is NULL)
//!   fccxx piece <piece> [arg..]       a Rust piece (the UDR's registry)
//!   fccxx pair <name> [arg..]         both under one name, and whether they agree
//!   fccxx eval <expr>..               SQL expressions, on the embedded C++ engine
//!   fccxx sql <database> <statement>..  statements on a database file, embedded
use fire_crab_cxx as cxx;
use fire_crab_udr as rust;

fn show(r: &Result<Option<String>, String>) -> String {
    match r {
        Ok(Some(s)) => s.clone(),
        Ok(None) => "<null>".into(),
        Err(e) => format!("ERR {}", e),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let args = |from: usize| -> Vec<Option<&str>> {
        a.iter().skip(from).map(|s| if s == "NULL" { None } else { Some(s.as_str()) }).collect()
    };
    let mut bad = false;
    match a.first().map(|s| s.as_str()) {
        Some("names") => {
            println!("C++ snippets ({}):", if cxx::available() { "linked" } else { "NOT BUILT - no Firebird on this box" });
            for n in cxx::names() {
                println!("  {}", n);
            }
            println!("Rust pieces:");
            for p in rust::PIECES {
                println!("  {:14} ({})  {}", p.0, p.1, p.2);
            }
        }
        Some("call") if a.len() >= 2 => {
            let r = cxx::call(&a[1], &args(2));
            bad = r.is_err();
            println!("{}", show(&r));
        }
        Some("piece") if a.len() >= 2 => {
            let r = rust::call(&a[1], &args(2));
            bad = r.is_err();
            println!("{}", show(&r));
        }
        Some("pair") if a.len() >= 2 => {
            let (c, r) = (cxx::call(&a[1], &args(2)), rust::call(&a[1], &args(2)));
            let same = match (&c, &r) {
                (Ok(x), Ok(y)) => x == y,
                (Err(_), Err(_)) => true,
                _ => false,
            };
            println!("c++:  {}\nrust: {}\n{}", show(&c), show(&r), if same { "SAME" } else { "DIFF" });
            bad = !same;
        }
        Some("eval") if a.len() >= 2 => match cxx::Engine::scratch() {
            Ok(e) => {
                for x in &a[1..] {
                    let r = e.eval(x);
                    bad |= r.is_err();
                    println!("{}", show(&r));
                }
            }
            Err(e) => {
                eprintln!("the embedded engine did not attach: {}", e);
                bad = true;
            }
        },
        Some("sql") if a.len() >= 3 => {
            let e = if std::path::Path::new(&a[1]).exists() { cxx::Engine::attach(&a[1]) } else { cxx::Engine::create(&a[1]) };
            match e {
                Ok(e) => {
                    for x in &a[2..] {
                        match e.query(x) {
                            Ok(r) => {
                                if !r.columns.is_empty() {
                                    println!("{}", r.columns.join("|"));
                                }
                                for l in r.lines() {
                                    println!("{}", l);
                                }
                            }
                            Err(m) => {
                                println!("ERR {}", m);
                                bad = true;
                            }
                        }
                    }
                }
                Err(m) => {
                    eprintln!("{}: {}", a[1], m);
                    bad = true;
                }
            }
        }
        _ => {
            eprintln!("usage: fccxx names | call <snippet> [arg..] | piece <piece> [arg..] | pair <name> [arg..] | eval <expr>.. | sql <database> <statement>..");
            bad = true;
        }
    }
    std::process::exit(bad as i32);
}
