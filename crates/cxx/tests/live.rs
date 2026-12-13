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

    // 5. the jump tables the engine left on its index pages: each one
    //    says about its nodes what btr::check_jump_table expects of a table
    let (mut tables, mut jumps) = (0usize, 0usize);
    for (no, page) in img.pages().enumerate() {
        let Some(bp) = ods::btr::BtreePage::decode(page) else { continue };
        if bp.relation != rel {
            continue;
        }
        jumps += ods::btr::check_jump_table(&bp).unwrap_or_else(|e| panic!("page {} (index {}, level {}): {}", no, bp.index_id, bp.level, e));
        tables += 1;
    }
    assert!(tables >= 12 && jumps >= 100, "{} index pages, {} jump nodes", tables, jumps);
    // ...at the interval btr::jump_interval gives the same key
    let interval = |index_id: u8| {
        img.pages().filter_map(ods::btr::BtreePage::decode).find(|bp| bp.relation == rel && bp.index_id == index_id).unwrap().jump_interval
    };
    let want = |segs: &[(u16, u16)], desc: bool| ods::btr::jump_interval(ods::btr::build_key_length(segs, desc));
    assert_eq!(interval(0), want(&[(0, 4)], false), "INTEGER primary key");
    assert_eq!(interval(1), want(&[(0, 4)], false), "INTEGER");
    assert_eq!(interval(2), want(&[(1, 30)], true), "VARCHAR(30) descending");
    assert_eq!(interval(3), want(&[(0, 4), (8, 8)], false), "INTEGER, NUMERIC(12,2)");

    eprintln!("the_linked_engine_and_the_rust_readers_see_one_file: {} data pages, {} leaf entries over 4 indexes agree; {} jump nodes on {} index pages hold", cpp_pages, entries, jumps, tables);
    let _ = std::fs::remove_file(&db);
}

/// THE ENGINE'S TABLE SCAN against `tra::visible_rows`: `live.records` is
/// FullTableScan's loop - `VIO_next_record`, that is `DPM_next`, the
/// version chase and `VIO_data` - over a `record_param` the snippet built.
/// The table has a history: three formats, updated rows (back versions
/// stored as differences), deleted rows, rows too long for a page
/// (fragments), and a rolled-back change.
#[test]
fn the_engines_table_scan_against_visible_rows() {
    if !cxx::internal() {
        eprintln!("skipped: built without FIREBIRD_BUILD (no engine linked in)");
        return;
    }
    let path = std::env::temp_dir().join(format!("fc-cxx-live-scan-{}.fdb", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let db = path.to_string_lossy().into_owned();
    let rel: u16 = {
        let Ok(eng) = cxx::Engine::create(&db) else {
            eprintln!("skipped: the embedded engine did not create {}", db);
            return;
        };
        let x = |sql: &str| eng.exec(sql).unwrap_or_else(|e| panic!("{}: {}", sql, e));
        x("CREATE TABLE H (ID INTEGER NOT NULL, S VARCHAR(200), N NUMERIC(12,2), L VARCHAR(8000) CHARACTER SET OCTETS)");
        x("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 1500) DO BEGIN \
           INSERT INTO H VALUES (:I, RPAD('row ' || :I, MOD(:I, 150) + 5, 'x'), :I * 1.25, \
             IIF(MOD(:I, 100) = 0, GEN_UUID() || GEN_UUID() || RPAD(CAST(GEN_UUID() AS VARCHAR(16) CHARACTER SET OCTETS), 6000, GEN_UUID()), NULL)); \
           I = I + 1; END END");
        x("ALTER TABLE H ADD D DATE DEFAULT '2026-12-13'");
        x("UPDATE H SET S = S || '!', D = '2001-02-03' WHERE MOD(ID, 3) = 0");
        x("INSERT INTO H (ID, S) SELECT ID + 10000, 'second format ' || ID FROM H WHERE ID <= 200");
        x("ALTER TABLE H ADD B BIGINT, ALTER COLUMN S TYPE VARCHAR(300)");
        x("UPDATE H SET N = N + 1, B = ID * 1000000007 WHERE MOD(ID, 5) = 0");
        x("UPDATE H SET S = 'twice' WHERE MOD(ID, 15) = 0");
        x("DELETE FROM H WHERE MOD(ID, 7) = 0");
        x("INSERT INTO H (ID, S, B) VALUES (-1, 'third format', -5)");
        // a change that is undone: its versions are on the pages, dead
        assert!(eng
            .exec("EXECUTE BLOCK AS DECLARE Z INTEGER; BEGIN UPDATE H SET S = 'undone' WHERE ID BETWEEN 100 AND 140; \
                   DELETE FROM H WHERE ID BETWEEN 150 AND 160; Z = 1 / 0; END")
            .is_err());
        eng.eval("(SELECT RDB$RELATION_ID FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = 'H')").unwrap().unwrap().trim().parse().unwrap()
    };
    let scan = cxx::call_text("live.records", &[&db, &rel.to_string()]).expect("live.records");
    let (img, ps) = image(&db);
    let formats = ods::format::relation_formats(&img, ps, rel);
    assert!(formats.len() >= 3, "{} formats", formats.len());
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).unwrap();
    let tips = ods::TipChain::read(&img, ps).unwrap();
    let rust: Vec<String> = ods::visible_rows(&img, ps, rel, descs, &tips)
        .iter()
        .map(|r| format!("{}:{}:{}:{}", r.recno, r.txn, r.format, hex(&r.image)))
        .collect();
    let cpp: Vec<&str> = scan.lines().collect();
    let by_format = |f: &str| cpp.iter().filter(|l| l.split(':').nth(2) == Some(f)).count();
    eprintln!(
        "the_engines_table_scan_against_visible_rows: {} records (engine) / {} (rust); formats 1:{} 2:{} 3:{}",
        cpp.len(), rust.len(), by_format("1"), by_format("2"), by_format("3")
    );
    assert!(cpp.len() > 1000);
    let mut diffs = Vec::new();
    for (i, (c, r)) in cpp.iter().zip(rust.iter()).enumerate() {
        if *c != r.as_str() && diffs.len() < 5 {
            diffs.push(format!("row {}:\n   c++:  {}\n   rust: {}", i, &c[..c.len().min(160)], &r[..r.len().min(160)]));
        }
    }
    assert!(diffs.is_empty() && cpp.len() == rust.len(), "{} vs {} records\n{}", cpp.len(), rust.len(), diffs.join("\n"));
    for f in ["1", "2", "3"] {
        assert!(by_format(f) > 0, "no record of format {} was scanned", f);
    }
    let _ = std::fs::remove_file(&db);
}

/// THE ENGINE'S JUMP TABLE GENERATOR against `btr::JumpTable`.
/// `generate_jump_nodes` is static in btr.cpp, so it is reached through
/// what calls it: a key inserted beyond the last jump node plus one
/// interval makes `insert_node` regenerate the whole table. Rows keyed in
/// rising order do that at every interval, and nothing later disturbs
/// the table - so on a leaf that has not split yet, the bytes on the page
/// are that function's output over the page's nodes.
#[test]
fn the_engines_jump_tables_against_the_rust_generator() {
    if !cxx::internal() {
        eprintln!("skipped: built without FIREBIRD_BUILD (no engine linked in)");
        return;
    }
    let path = std::env::temp_dir().join(format!("fc-cxx-live-jump-{}.fdb", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let db = path.to_string_lossy().into_owned();
    let Ok(eng) = cxx::Engine::create(&db) else {
        eprintln!("skipped: the embedded engine did not create {}", db);
        return;
    };
    // (key expression of the row number I, column type, rows)
    let shapes: [(&str, &str, u32); 8] = [
        (":I", "INTEGER", 1100),
        (":I * 37", "BIGINT", 450),
        ("'key ' || LPAD(:I, 7, '0')", "VARCHAR(40)", 500),
        ("LPAD(:I, 5, '0') || ' and a longer tail that repeats'", "VARCHAR(60)", 110),
        ("DATEADD(:I MINUTE TO TIMESTAMP '2020-01-01 00:00:00')", "TIMESTAMP", 1100),
        (":I / 7", "INTEGER", 1400),
        (":I * 1.5", "DOUBLE PRECISION", 800),
        ("LPAD(:I / 3, 4, '0')", "CHAR(12)", 700),
    ];
    for (t, (expr, ty, rows)) in shapes.iter().enumerate() {
        eng.exec(&format!("CREATE TABLE J{} (K {})", t, ty)).unwrap();
        eng.exec(&format!("CREATE INDEX J{}_K ON J{} (K)", t, t)).unwrap();
        eng.exec(&format!(
            "EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= {}) DO BEGIN INSERT INTO J{} VALUES ({}); I = I + 1; END END",
            rows, t, expr
        ))
        .unwrap();
    }
    let first: u16 = eng.eval("(SELECT RDB$RELATION_ID FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = 'J0')").unwrap().unwrap().trim().parse().unwrap();
    drop(eng);
    let (img, _ps) = image(&db);
    let (mut pages, mut jumps, mut split, mut differ) = (0usize, 0usize, 0usize, Vec::new());
    for (no, page) in img.pages().enumerate() {
        let Some(bp) = ods::btr::BtreePage::decode(page) else { continue };
        if bp.relation < first || bp.relation >= first + shapes.len() as u16 {
            continue;
        }
        ods::btr::check_jump_table(&bp).unwrap_or_else(|e| panic!("page {}: {}", no, e));
        if bp.level != 0 || bp.sibling != 0 || bp.left_sibling != 0 {
            split += 1; // a split lays its tables out its own way
            continue;
        }
        let (on_page, regenerated, count) = ods::btr::regenerate_jump_table(&bp).expect("an index page decodes");
        pages += 1;
        jumps += count;
        if on_page != regenerated || count != bp.jump_count as usize {
            differ.push(format!(
                "page {} (table J{}, interval {}, {} bytes used): {} jump nodes on the page ({}), {} regenerated ({})",
                no, bp.relation - first, bp.jump_interval, bp.length, bp.jump_count, hex(&on_page), count, hex(&regenerated)
            ));
        }
    }
    eprintln!("the_engines_jump_tables_against_the_rust_generator: {} unsplit leaves, {} jump nodes byte-identical ({} pages of split trees left out)", pages, jumps, split);
    assert!(differ.is_empty(), "jump tables differ\n{}", differ.join("\n"));
    assert_eq!(pages, shapes.len(), "every index was meant to stay on one page");
    assert!(jumps >= 40);
    let _ = std::fs::remove_file(&db);
}
