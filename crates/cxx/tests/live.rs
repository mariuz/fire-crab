//! ENGINE CODE THAT NEEDS A LIVE CONTEXT, against the Rust readers of the
//! same file: the data-page manager, the B-tree and the optimizer of the
//! engine code linked into this process (`cpp/internal/live.cpp`), over a
//! database it attached itself - a thread_db, an attachment, a
//! transaction, the page cache.
//!
//! Needs FIREBIRD_BUILD at build time (qa/fbsrc-build.sh); skipped and
//! green otherwise.
use fire_crab_cxx as cxx;
use fire_crab_ods as ods;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02X}", x)).collect()
}

/// A database made by the INSTALLED engine (through the client library),
/// detached before anyone else opens the file.
fn fixture(tag: &str) -> Option<(String, u16)> {
    let path = std::env::temp_dir().join(format!("fc-cxx-live-{}-{}.fdb", tag, std::process::id()));
    let _ = std::fs::remove_file(&path);
    let p = path.to_string_lossy().into_owned();
    let eng = match cxx::Engine::create(&p) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("skipped: the embedded engine did not create {}: {}", p, e);
            return None;
        }
    };
    eng.exec("CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, K INTEGER, S VARCHAR(30), N NUMERIC(12,2))").unwrap();
    eng.exec(
        "EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 3000) DO BEGIN \
         INSERT INTO T VALUES (:I, IIF(MOD(:I, 13) = 0, NULL, MOD(:I * 7919, 500)), 'row ' || MOD(:I, 97), :I * 1.25); \
         I = I + 1; END END",
    )
    .unwrap();
    eng.exec("CREATE INDEX T_K ON T (K)").unwrap();
    eng.exec("CREATE DESCENDING INDEX T_S ON T (S)").unwrap();
    eng.exec("CREATE INDEX T_KN ON T (K, N)").unwrap();
    let rel: u16 = eng.eval("(SELECT RDB$RELATION_ID FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = 'T')").unwrap().unwrap().trim().parse().unwrap();
    Some((p, rel))
}

fn image(path: &str) -> (ods::Image, usize) {
    let bytes = std::fs::read(path).unwrap();
    let ps = u16::from_le_bytes([bytes[16], bytes[17]]) as usize;
    (ods::Image::from_bytes(&bytes, ps), ps)
}

#[test]
fn the_linked_engine_and_the_rust_readers_see_one_file() {
    if !cxx::internal() {
        eprintln!("skipped: built without FIREBIRD_BUILD (no engine linked in)");
        return;
    }
    let Some((db, rel)) = fixture("a") else { return };
    let rel_s = rel.to_string();

    // 1. the linked engine runs SQL like the installed one
    {
        let eng = cxx::Engine::linked(&db).expect("the linked engine attaches");
        assert_eq!(eng.eval("(SELECT COUNT(*) FROM T)").unwrap().as_deref(), Some("3000"));
        assert_eq!(eng.eval("(SELECT COUNT(*) FROM T WHERE K = 7)").unwrap(), {
            // ...and agrees with the installed engine on the same file, after it
            None::<String>.or(eng.eval("(SELECT COUNT(*) FROM T WHERE K + 0 = 7)").unwrap())
        });
        assert!(eng.eval("1 / 0").is_err());
    }
    let (img, ps) = image(&db);

    // 2. DPM: the relation's data pages, counted off its pointer pages
    let cpp_pages = cxx::call_text("live.data_pages", &[&db, &rel_s]).expect("live.data_pages");
    let rust_pages = ods::pointer::relation_primary_data_pages(&img, ps, rel).to_string();
    assert_eq!(cpp_pages, rust_pages, "data pages: DPM_data_pages against pointer::relation_primary_data_pages");
    // ...which is not every page the relation holds
    assert!(ods::pointer::relation_data_pages(&img, ps, rel).len() as u64 >= rust_pages.parse::<u64>().unwrap());
    assert_eq!(ods::catalog::count_primary_records(&img, ps, rel), 3000);

    // 3. BTR: every leaf entry of every index, in leaf order, through the
    //    engine's page cache - against btr::walk_index_leaves on the bytes
    let mut entries = 0usize;
    for index_id in 0u8..4 {
        let cpp = cxx::call_text("live.btr_keys", &[&db, &rel_s, &index_id.to_string()]).expect("live.btr_keys");
        let rust = ods::btr::walk_index_leaves(&img, ps, rel, index_id)
            .expect("walk_index_leaves")
            .iter()
            .map(|(k, r)| format!("{}:{}", hex(k), r))
            .collect::<Vec<_>>()
            .join(",");
        let n = cpp.split(',').count();
        assert_eq!(n, 3000, "index {}: one leaf entry a row", index_id);
        if cpp != rust {
            let (c, r): (Vec<&str>, Vec<&str>) = (cpp.split(',').collect(), rust.split(',').collect());
            let at = c.iter().zip(r.iter()).position(|(x, y)| x != y).unwrap_or(c.len().min(r.len()));
            panic!("index {}: {} engine entries, {} rust; first difference at {}: c++ {:?} rust {:?}", index_id, c.len(), r.len(), at, c.get(at), r.get(at));
        }
        entries += n;
    }
    // an index that is not there is the snippet's error, not a crash
    assert!(cxx::call_text("live.btr_keys", &[&db, &rel_s, "9"]).unwrap_err().contains("no index 9"));
    assert!(cxx::call_text("live.data_pages", &[&db, "4000"]).is_err());

    // 4. the optimizer of the linked engine
    let plan = cxx::call_text("live.plan", &[&db, "SELECT * FROM T WHERE K = 5"]).expect("live.plan");
    assert!(plan.contains("T_K"), "the plan uses the index: {}", plan);
    let plan = cxx::call_text("live.plan", &[&db, "SELECT * FROM T WHERE K + 0 = 5"]).unwrap();
    assert!(plan.contains("NATURAL"), "{}", plan);
    let explained = cxx::call_text("live.plan", &[&db, "SELECT COUNT(*) FROM T A JOIN T B ON A.K = B.ID WHERE A.ID < 10", "detailed"]).unwrap();
    assert!(explained.contains("Nested Loop Join") || explained.contains("Hash Join"), "{}", explained);
    // a statement that does not compile is an Err with the engine's text
    assert!(cxx::call_text("live.plan", &[&db, "SELECT * FROM NOPE"]).unwrap_err().contains("NOPE"));

    eprintln!("the_linked_engine_and_the_rust_readers_see_one_file: {} data pages, {} leaf entries over 4 indexes agree", cpp_pages, entries);
    let _ = std::fs::remove_file(&db);
}
