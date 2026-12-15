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

/// The messages a request sends, as `live.request` prints them, from
/// fire-crab's executor: `<message>:` and the (value, null flag) pairs,
/// a trailing unpaired field (the cursor's EOF) as itself.
thread_local! {
    /// the changes the writing requests of this thread made (rust_request)
    static CHANGES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn rust_request(img: &ods::Image, ps: usize, blr: &[u8], args: &[&str]) -> Result<String, String> {
    let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    // a request that writes runs against an overlay: what it sends is
    // compared here, what it changed is counted by the caller
    let sends = match fire_crab_exe::parse(blr) {
        Ok(request) => fire_crab_exe::execute(img, ps, &request, &args)?,
        Err(_) => {
            let request = fire_crab_exe::parse_writing(blr)?;
            let (sends, changes, _) = fire_crab_exe::execute_writing_generators(img, ps, &request, &args)?;
            CHANGES.with(|c| c.set(c.get() + changes.len()));
            sends
        }
    };
    let mut out = String::new();
    for (msg, buf) in sends {
        let mut cells = Vec::new();
        let mut i = 0;
        while i < buf.len() {
            let null = matches!(buf.get(i + 1), Some(ods::Value::Int(f)) if *f != 0) && i + 1 < buf.len();
            cells.push(if null || matches!(buf[i], ods::Value::Null) { "<null>".to_string() } else { buf[i].render() });
            i += 2;
        }
        out.push_str(&format!("{}:{}\n", msg, cells.join("|")));
    }
    Ok(out)
}

/// THE ENGINE'S EXECUTOR against fire-crab's, on the same BLR bytes.
/// Each procedure is created by the engine; its `RDB$PROCEDURE_BLR` is
/// read off the file by Rust and handed to both: `live.request` compiles
/// it in the linked engine (`CMP_compile`) and drives `EXE_start` /
/// `EXE_send` / `EXE_receive`; `fire_crab_exe` parses and loops it. The
/// messages each sends are compared whole - every row, its NULL flags,
/// and the end-of-cursor message.
#[test]
fn the_engines_executor_against_the_rust_executor_on_one_request() {
    if !cxx::internal() {
        eprintln!("skipped: built without FIREBIRD_BUILD (no engine linked in)");
        return;
    }
    let path = std::env::temp_dir().join(format!("fc-cxx-live-req-{}.fdb", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let db = path.to_string_lossy().into_owned();
    let Ok(eng) = cxx::Engine::create(&db) else {
        eprintln!("skipped: the embedded engine did not create {}", db);
        return;
    };
    eng.exec("CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, K INTEGER, S VARCHAR(30), N NUMERIC(12,2))").unwrap();
    eng.exec("CREATE TABLE W (ID INTEGER, K INTEGER, S VARCHAR(20), N NUMERIC(9,2))").unwrap();
    // a unique index that is no constraint's, over two segments; a unique CHAR
    eng.exec("CREATE TABLE U (A INTEGER, S VARCHAR(20), C CHAR(8))").unwrap();
    eng.exec("CREATE UNIQUE INDEX U_AS ON U (A, S)").unwrap();
    eng.exec("ALTER TABLE U ADD CONSTRAINT U_C UNIQUE (C)").unwrap();
    eng.exec("INSERT INTO U VALUES (1, 'one', 'uno')").unwrap();
    eng.exec("INSERT INTO U VALUES (2, NULL, 'two')").unwrap();
    eng.exec("INSERT INTO U VALUES (NULL, NULL, NULL)").unwrap();
    // a table with CHECK constraints - a column's, a table's over two columns that takes NULL - and a
    // BEFORE trigger of the user's that changes what they then judge
    eng.exec("CREATE TABLE CK (ID INTEGER, V INTEGER CHECK (V > 0), W INTEGER, CONSTRAINT CK_W CHECK (W IS NULL OR W < V))").unwrap();
    eng.exec("CREATE TRIGGER CK_BI FOR CK BEFORE INSERT AS BEGIN IF (NEW.V = -100) THEN NEW.V = 1; IF (NEW.V = 77) THEN NEW.V = 0; END").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 20) DO BEGIN INSERT INTO CK (ID, V, W) VALUES (:I, :I * 10, IIF(MOD(:I, 3) = 0, NULL, :I)); I = I + 1; END END").unwrap();
    // foreign keys that ACT: children that follow their parent's key or go with it (CASCADE), a
    // grandchild under a cascading child, a great-grandchild that does not act (so what it holds may
    // not go, however far up the erase began), children left without a parent (SET NULL), a trigger of
    // the user's after DELETE that sees what the action left. One foreign key to a key: the engine
    // asks only the first of several (TODO.md, upstream candidates), and which is first is its catalog's
    eng.exec("CREATE TABLE AP (ID INTEGER NOT NULL PRIMARY KEY, N INTEGER)").unwrap();
    eng.exec("CREATE TABLE AC1 (ID INTEGER NOT NULL PRIMARY KEY, P INTEGER, CONSTRAINT AC1_P FOREIGN KEY (P) REFERENCES AP (ID) ON DELETE CASCADE ON UPDATE CASCADE)").unwrap();
    eng.exec("CREATE TABLE AG (ID INTEGER NOT NULL PRIMARY KEY, C INTEGER, CONSTRAINT AG_C FOREIGN KEY (C) REFERENCES AC1 (ID) ON DELETE CASCADE)").unwrap();
    eng.exec("CREATE TABLE AH (ID INTEGER, G INTEGER, CONSTRAINT AH_G FOREIGN KEY (G) REFERENCES AG (ID))").unwrap();
    eng.exec("CREATE TABLE AQ (ID INTEGER NOT NULL PRIMARY KEY, N INTEGER)").unwrap();
    eng.exec("CREATE TABLE AC2 (ID INTEGER, P INTEGER, CONSTRAINT AC2_P FOREIGN KEY (P) REFERENCES AQ (ID) ON DELETE SET NULL ON UPDATE SET NULL)").unwrap();
    eng.exec("CREATE TABLE ALOG (ID INTEGER, LEFT_C1 INTEGER)").unwrap();
    // SET DEFAULT: children given their column's default (a literal; a domain's; none, which is NULL)
    eng.exec("CREATE DOMAIN D_FOUR AS INTEGER DEFAULT 4").unwrap();
    eng.exec("CREATE TABLE AR (ID INTEGER NOT NULL PRIMARY KEY)").unwrap();
    eng.exec("CREATE TABLE AD (ID INTEGER, P INTEGER DEFAULT 1, CONSTRAINT AD_P FOREIGN KEY (P) REFERENCES AR (ID) ON DELETE SET DEFAULT ON UPDATE SET DEFAULT)").unwrap();
    eng.exec("CREATE TABLE AS1 (ID INTEGER NOT NULL PRIMARY KEY)").unwrap();
    eng.exec("CREATE TABLE AD1 (ID INTEGER, P D_FOUR, CONSTRAINT AD1_P FOREIGN KEY (P) REFERENCES AS1 (ID) ON DELETE SET DEFAULT)").unwrap();
    eng.exec("CREATE TABLE AS2 (ID INTEGER NOT NULL PRIMARY KEY)").unwrap();
    eng.exec("CREATE TABLE AD2 (ID INTEGER, P INTEGER, CONSTRAINT AD2_P FOREIGN KEY (P) REFERENCES AS2 (ID) ON DELETE SET DEFAULT)").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 6) DO BEGIN INSERT INTO AR VALUES (:I); INSERT INTO AS1 VALUES (:I); INSERT INTO AS2 VALUES (:I); INSERT INTO AD VALUES (:I, :I); INSERT INTO AD VALUES (:I + 10, :I); INSERT INTO AD1 VALUES (:I, :I); INSERT INTO AD2 VALUES (:I, :I); I = I + 1; END END").unwrap();
    eng.exec("CREATE TRIGGER AP_AD FOR AP AFTER DELETE AS DECLARE N INTEGER; BEGIN SELECT COUNT(*) FROM AC1 WHERE P = OLD.ID INTO :N; INSERT INTO ALOG (ID, LEFT_C1) VALUES (OLD.ID, :N); END").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 12) DO BEGIN INSERT INTO AP (ID, N) VALUES (:I, :I * 100); INSERT INTO AQ (ID, N) VALUES (:I, :I * 100); I = I + 1; END I = 1; WHILE (I <= 60) DO BEGIN INSERT INTO AC1 (ID, P) VALUES (:I, IIF(MOD(:I, 7) = 0, NULL, MOD(:I, 10) + 1)); INSERT INTO AC2 (ID, P) VALUES (:I, MOD(:I, 10) + 1); INSERT INTO AG (ID, C) VALUES (:I, :I); INSERT INTO AG (ID, C) VALUES (:I + 100, :I); I = I + 1; END INSERT INTO AH (ID, G) VALUES (1, 110); END").unwrap();
    // columns with a DEFAULT: of several types, a domain's, one over a domain's, one NOT NULL, and a
    // BEFORE trigger that reads what the default gave
    eng.exec("CREATE TABLE DF (ID INTEGER, A INTEGER DEFAULT 7, S VARCHAR(10) DEFAULT 'dflt', D D_FOUR, D2 D_FOUR DEFAULT 44, N NUMERIC(9,2) DEFAULT 1.5, C CHAR(5) DEFAULT 'x', NN INTEGER DEFAULT 3 NOT NULL, B BOOLEAN DEFAULT TRUE, F DOUBLE PRECISION DEFAULT 2.5e0, Z INTEGER)").unwrap();
    eng.exec("CREATE TRIGGER DF_BI FOR DF BEFORE INSERT AS BEGIN NEW.Z = COALESCE(NEW.A, -1) * 10 + COALESCE(NEW.D, -1); END").unwrap();
    // foreign keys of two segments: one that only refuses, one that acts, one to a unique key that takes
    // NULL (a key with a NULL in it refers to nothing and nothing refers to it)
    eng.exec("CREATE TABLE MP (A INTEGER NOT NULL, B VARCHAR(5) NOT NULL, N INTEGER, CONSTRAINT MP_PK PRIMARY KEY (A, B))").unwrap();
    eng.exec("CREATE TABLE MC (ID INTEGER, A INTEGER, B VARCHAR(5), CONSTRAINT MC_AB FOREIGN KEY (A, B) REFERENCES MP (A, B))").unwrap();
    eng.exec("CREATE TABLE MQ (A INTEGER NOT NULL, B VARCHAR(5) NOT NULL, CONSTRAINT MQ_PK PRIMARY KEY (A, B))").unwrap();
    eng.exec("CREATE TABLE MD (ID INTEGER, A INTEGER, B VARCHAR(5), CONSTRAINT MD_AB FOREIGN KEY (A, B) REFERENCES MQ (A, B) ON DELETE CASCADE ON UPDATE CASCADE)").unwrap();
    eng.exec("CREATE TABLE MU (A INTEGER, B INTEGER, CONSTRAINT MU_AB UNIQUE (A, B))").unwrap();
    eng.exec("CREATE TABLE ME (ID INTEGER, A INTEGER, B INTEGER, CONSTRAINT ME_AB FOREIGN KEY (A, B) REFERENCES MU (A, B))").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 8) DO BEGIN INSERT INTO MP VALUES (:I, 'x', :I); INSERT INTO MP VALUES (:I, 'y', :I); INSERT INTO MQ VALUES (:I, 'x'); INSERT INTO MQ VALUES (:I, 'y'); INSERT INTO MD VALUES (:I, :I, 'x'); INSERT INTO MD VALUES (:I + 10, :I, IIF(MOD(:I, 2) = 0, 'y', NULL)); INSERT INTO MU VALUES (:I, IIF(:I < 4, NULL, :I)); INSERT INTO ME VALUES (:I, :I, IIF(:I < 6, NULL, :I)); I = I + 1; END INSERT INTO MC VALUES (1, 2, 'x'); INSERT INTO MC VALUES (2, 3, NULL); INSERT INTO MC VALUES (3, NULL, 'y'); INSERT INTO MU VALUES (NULL, NULL); INSERT INTO MU VALUES (NULL, 50); INSERT INTO ME VALUES (20, NULL, NULL); INSERT INTO ME VALUES (21, NULL, 50); END").unwrap();
    // relations that refer to themselves: a tree that only refuses, one that cascades, one that lets go
    eng.exec("CREATE TABLE TR (ID INTEGER NOT NULL PRIMARY KEY, UP INTEGER, CONSTRAINT TR_UP FOREIGN KEY (UP) REFERENCES TR (ID))").unwrap();
    eng.exec("CREATE TABLE TC (ID INTEGER NOT NULL PRIMARY KEY, UP INTEGER, CONSTRAINT TC_UP FOREIGN KEY (UP) REFERENCES TC (ID) ON DELETE CASCADE ON UPDATE CASCADE)").unwrap();
    eng.exec("CREATE TABLE TN (ID INTEGER NOT NULL PRIMARY KEY, UP INTEGER, CONSTRAINT TN_UP FOREIGN KEY (UP) REFERENCES TN (ID) ON DELETE SET NULL ON UPDATE SET NULL)").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 40) DO BEGIN INSERT INTO TR VALUES (:I, NULLIF(:I / 3, 0)); INSERT INTO TC VALUES (:I, NULLIF(:I / 3, 0)); INSERT INTO TN VALUES (:I, NULLIF(:I / 3, 0)); I = I + 1; END INSERT INTO TR VALUES (100, 100); INSERT INTO TC VALUES (100, 100); END").unwrap();
    // identity columns: BY DEFAULT with a start and a step, ALWAYS; the engine's generators keep what
    // every run gave them and the image Rust reads does not, so the procedure sets them first
    eng.exec("CREATE TABLE IDT (ID INTEGER GENERATED BY DEFAULT AS IDENTITY (START WITH 10 INCREMENT 3), S VARCHAR(10))").unwrap();
    eng.exec("CREATE TABLE IDA (ID BIGINT GENERATED ALWAYS AS IDENTITY, S VARCHAR(10), CONSTRAINT IDA_PK PRIMARY KEY (ID))").unwrap();
    // stores under an open cursor: a source, a target with a unique key and a trigger that logs
    eng.exec("CREATE TABLE XA (ID INTEGER, V INTEGER)").unwrap();
    eng.exec("CREATE TABLE XB (ID INTEGER, V INTEGER, S VARCHAR(5) DEFAULT 'dflt', CONSTRAINT XB_ID UNIQUE (ID))").unwrap();
    eng.exec("CREATE TABLE XL (ID INTEGER, N INTEGER)").unwrap();
    eng.exec("CREATE TRIGGER XB_AI FOR XB AFTER INSERT AS DECLARE N INTEGER; BEGIN SELECT COUNT(*) FROM XB INTO :N; INSERT INTO XL (ID, N) VALUES (NEW.ID, :N); END").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 30) DO BEGIN INSERT INTO XA VALUES (:I, :I * 7); I = I + 1; END END").unwrap();
    // ...and a wide one, a few records to a page, for what an undone statement leaves of the pages
    eng.exec("CREATE TABLE XW (ID INTEGER, PAD VARCHAR(1500), CONSTRAINT XW_ID UNIQUE (ID))").unwrap();
    // ...and one with records already there, changed and erased by what is then undone
    eng.exec("CREATE TABLE XV (ID INTEGER, PAD VARCHAR(1500), CONSTRAINT XV_ID UNIQUE (ID))").unwrap();
    // ...and one for what a loop stored when an error ends it
    eng.exec("CREATE TABLE XF (ID INTEGER, PAD VARCHAR(900))").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 24) DO BEGIN INSERT INTO XV VALUES (:I, RPAD('v', 500 + MOD(:I, 5) * 150, 'v')); I = I + 1; END END").unwrap();
    // strings into temporals: by a default and by the statement
    eng.exec("CREATE TABLE TM (ID INTEGER, D DATE DEFAULT '2020-01-02', T TIME DEFAULT '12:34:56.7', TS TIMESTAMP DEFAULT '4-MAR-2021 05:06')").unwrap();
    // a table with triggers: BEFORE ones that fill and change NEW, AFTER ones that write a log, one for
    // two events that asks which, two on one event in sequence order, one that fails for one key
    eng.exec("CREATE TABLE TT (ID INTEGER, K INTEGER, S VARCHAR(20))").unwrap();
    eng.exec("CREATE TABLE LOGT (ID INTEGER, WHAT VARCHAR(10), K INTEGER)").unwrap();
    for t in [
        "CREATE TRIGGER TT_BI FOR TT BEFORE INSERT POSITION 1 AS BEGIN IF (NEW.K IS NULL) THEN NEW.K = NEW.ID * 2; END",
        "CREATE TRIGGER TT_BI2 FOR TT BEFORE INSERT POSITION 2 AS BEGIN NEW.K = NEW.K + 1; NEW.S = NEW.S || '+'; END",
        "CREATE TRIGGER TT_AI FOR TT AFTER INSERT AS DECLARE N INTEGER; BEGIN SELECT COUNT(*) FROM TT INTO :N; INSERT INTO LOGT (ID, WHAT, K) VALUES (NEW.ID, 'ins', :N); END",
        "CREATE TRIGGER TT_BU FOR TT BEFORE UPDATE POSITION 5 AS BEGIN IF (NEW.K IS DISTINCT FROM OLD.K) THEN NEW.S = OLD.S || '!'; NEW.K = NEW.K / (NEW.K - 13); NEW.K = OLD.K + 100; END",
        "CREATE TRIGGER TT_AU FOR TT AFTER UPDATE AS BEGIN IF (NEW.K <> OLD.K) THEN INSERT INTO LOGT (ID, WHAT, K) VALUES (OLD.ID, 'upd', NEW.K - OLD.K); END",
        "CREATE TRIGGER TT_AD FOR TT AFTER DELETE AS BEGIN INSERT INTO LOGT (ID, WHAT, K) VALUES (OLD.ID, 'del', OLD.K); END",
        "CREATE TRIGGER TT_BIU FOR TT BEFORE INSERT OR UPDATE POSITION 9 AS BEGIN IF (INSERTING) THEN NEW.S = COALESCE(NEW.S, '') || 'i'; ELSE NEW.S = NEW.S || 'u'; END",
        "CREATE TRIGGER TT_OFF FOR TT INACTIVE BEFORE INSERT POSITION 0 AS BEGIN NEW.K = -1; END",
    ] {
        eng.exec(t).unwrap();
    }
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 30) DO BEGIN INSERT INTO TT VALUES (:I, IIF(MOD(:I, 4) = 0, NULL, :I), 's' || :I); I = I + 1; END END").unwrap();
    // a parent and a child whose foreign key does nothing but refuse
    eng.exec("CREATE TABLE FP (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER)").unwrap();
    eng.exec("CREATE TABLE FC (X INTEGER, P INTEGER, CONSTRAINT FC_P FOREIGN KEY (P) REFERENCES FP)").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 40) DO BEGIN INSERT INTO FP VALUES (:I, :I * 10); I = I + 1; END END").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 60) DO BEGIN INSERT INTO FC VALUES (:I, IIF(MOD(:I, 7) = 0, NULL, MOD(:I, 20) + 1)); I = I + 1; END END").unwrap();
    eng.exec(
        "EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 200) DO BEGIN \
         INSERT INTO W VALUES (:I, IIF(MOD(:I, 11) = 0, NULL, MOD(:I * 7919, 50)), 'w' || MOD(:I, 31), :I * 0.75); \
         I = I + 1; END END",
    )
    .unwrap();
    eng.exec(
        "EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 400) DO BEGIN \
         INSERT INTO T VALUES (:I, IIF(MOD(:I, 13) = 0, NULL, MOD(:I * 7919, 50)), 'row ' || MOD(:I, 97), :I * 1.25); \
         I = I + 1; END END",
    )
    .unwrap();
    // (name, body after the name, argument lists to run it with)
    let procs: Vec<(&str, &str, Vec<Vec<&str>>)> = vec![
        ("P_ALL", "RETURNS (ID INTEGER, K INTEGER, S VARCHAR(30)) AS BEGIN FOR SELECT ID, K, S FROM T INTO :ID, :K, :S DO SUSPEND; END", vec![vec![]]),
        ("P_KEY", "(A INTEGER) RETURNS (ID INTEGER, S VARCHAR(30)) AS BEGIN FOR SELECT ID, S FROM T WHERE K = :A ORDER BY ID INTO :ID, :S DO SUSPEND; END", vec![vec!["7"], vec!["49"], vec!["1000"]]),
        ("P_RANGE", "(LO INTEGER, HI INTEGER) RETURNS (N INTEGER, TOTAL BIGINT) AS BEGIN SELECT COUNT(*), SUM(ID) FROM T WHERE ID BETWEEN :LO AND :HI INTO :N, :TOTAL; SUSPEND; END", vec![vec!["1", "400"], vec!["100", "110"], vec!["500", "600"]]),
        ("P_LOOP", "(N INTEGER) RETURNS (I INTEGER, SQ INTEGER) AS BEGIN I = 1; WHILE (I <= N) DO BEGIN SQ = I * I; SUSPEND; I = I + 1; END END", vec![vec!["0"], vec!["1"], vec!["25"]]),
        ("P_TEXT", "(P VARCHAR(10)) RETURNS (S VARCHAR(30), L INTEGER) AS BEGIN FOR SELECT DISTINCT S, CHAR_LENGTH(S) FROM T WHERE S STARTING WITH :P ORDER BY 1 INTO :S, :L DO SUSPEND; END", vec![vec!["row 1"], vec!["row 9"], vec!["x"]]),
        ("P_NULLS", "RETURNS (ID INTEGER, K INTEGER) AS BEGIN FOR SELECT ID, K FROM T WHERE K IS NULL ORDER BY ID DESC INTO :ID, :K DO SUSPEND; END", vec![vec![]]),
        ("P_GROUP", "RETURNS (K INTEGER, C INTEGER, HI INTEGER) AS BEGIN FOR SELECT K, COUNT(*), MAX(ID) FROM T GROUP BY K INTO :K, :C, :HI DO SUSPEND; END", vec![vec![]]),
        ("P_IF", "(A INTEGER) RETURNS (R VARCHAR(10)) AS BEGIN IF (A IS NULL) THEN R = 'null'; ELSE IF (A > 10) THEN R = 'big'; ELSE R = 'small'; SUSPEND; END", vec![vec!["3"], vec!["30"]]),
        ("P_NUM", "(A INTEGER) RETURNS (ID INTEGER, N NUMERIC(12,2)) AS BEGIN FOR SELECT ID, N FROM T WHERE ID <= :A ORDER BY ID INTO :ID, :N DO SUSPEND; END", vec![vec!["12"]]),
        ("P_TYPES", "(A INTEGER) RETURNS (D DATE, TS TIMESTAMP, F DOUBLE PRECISION, B BOOLEAN, BI BIGINT, C CHAR(6)) AS BEGIN D = DATEADD(A DAY TO DATE '2024-02-27'); TS = DATEADD(A HOUR TO TIMESTAMP '2023-12-31 22:30:15.1234'); F = A / 8.0e0; B = (A > 2); BI = A * 4000000000; C = 'ab'; SUSPEND; END", vec![vec!["1"], vec!["3"], vec!["-400"]]),
        ("P_CASE", "RETURNS (ID INTEGER, W VARCHAR(12), U VARCHAR(40)) AS BEGIN FOR SELECT ID, CASE WHEN K IS NULL THEN 'none' WHEN K < 10 THEN 'low' WHEN K < 40 THEN 'mid' ELSE 'high' END, UPPER(S) || '/' || COALESCE(K, -1) FROM T WHERE ID <= 60 ORDER BY ID INTO :ID, :W, :U DO SUSPEND; END", vec![vec![]]),
        ("P_SUB", "(A INTEGER) RETURNS (ID INTEGER, C INTEGER) AS BEGIN FOR SELECT ID, (SELECT COUNT(*) FROM T B WHERE B.K = T.K) FROM T WHERE ID <= :A AND EXISTS (SELECT 1 FROM T C WHERE C.K = T.K AND C.ID <> T.ID) ORDER BY ID INTO :ID, :C DO SUSPEND; END", vec![vec!["30"]]),
        ("P_DML", "(A INTEGER) RETURNS (BEFORE_N INTEGER, AFTER_N INTEGER, CHANGED INTEGER) AS BEGIN SELECT COUNT(*) FROM T WHERE K = :A INTO :BEFORE_N; UPDATE T SET K = K + 1000 WHERE K = :A; CHANGED = ROW_COUNT; DELETE FROM T WHERE ID > 390; SELECT COUNT(*) FROM T INTO :AFTER_N; SUSPEND; END", vec![vec!["7"]]),
        // W is a table with nothing beside its records - no key, no NOT
        // NULL, no trigger - which is what the executor writes
        ("P_W_UPD", "(A INTEGER) RETURNS (BEFORE_N INTEGER, CHANGED INTEGER, AFTER_N INTEGER, SUMK BIGINT) AS BEGIN SELECT COUNT(*) FROM W WHERE K = :A INTO :BEFORE_N; UPDATE W SET K = K + 1000, S = S || '!' WHERE K = :A; CHANGED = ROW_COUNT; SELECT COUNT(*), SUM(K) FROM W WHERE K >= 1000 INTO :AFTER_N, :SUMK; SUSPEND; END", vec![vec!["7"], vec!["49"], vec!["-3"]]),
        ("P_W_DEL", "(A INTEGER) RETURNS (GONE INTEGER, LEFT_N INTEGER, TOP_ID INTEGER) AS BEGIN DELETE FROM W WHERE ID > :A; GONE = ROW_COUNT; SELECT COUNT(*), MAX(ID) FROM W INTO :LEFT_N, :TOP_ID; SUSPEND; END", vec![vec!["150"], vec!["0"], vec!["999"]]),
        ("P_W_ROWS", "(A INTEGER) RETURNS (ID INTEGER, K INTEGER, S VARCHAR(20), N NUMERIC(9,2)) AS BEGIN UPDATE W SET N = N * 2, K = NULL WHERE MOD(ID, :A) = 0; DELETE FROM W WHERE K IS NULL AND ID > 20; UPDATE W SET S = 'x' || ID, N = N / 3 WHERE ID BETWEEN 5 AND 15; FOR SELECT ID, K, S, N FROM W WHERE ID <= 45 ORDER BY ID INTO :ID, :K, :S, :N DO SUSPEND; END", vec![vec!["3"], vec!["7"]]),
        ("P_W_ERR", "(A INTEGER) RETURNS (ERR INTEGER, SUMK BIGINT, RC INTEGER) AS BEGIN ERR = 0; UPDATE W SET K = 5 WHERE ID = 1; BEGIN UPDATE W SET K = 100 / (ID - :A) WHERE ID <= 10; WHEN ANY DO ERR = 1; END SELECT SUM(K) FROM W WHERE ID <= 10 INTO :SUMK; RC = ROW_COUNT; SUSPEND; END", vec![vec!["0"], vec!["5"], vec!["1"]]),
        ("P_W_RC", "RETURNS (A INTEGER, B INTEGER, C INTEGER, D INTEGER) AS DECLARE X INTEGER; BEGIN SELECT COUNT(*) FROM W INTO :X; A = ROW_COUNT; FOR SELECT ID FROM W WHERE ID <= 7 INTO :X DO X = X + 1; B = ROW_COUNT; UPDATE W SET K = 1 WHERE ID < 0; C = ROW_COUNT; DELETE FROM W WHERE ID IN (3, 4, 5); D = ROW_COUNT; SUSPEND; END", vec![vec![]]),
        ("P_W_INS", "(A INTEGER) RETURNS (RC1 INTEGER, RC2 INTEGER, RC3 INTEGER, RC4 INTEGER) AS BEGIN INSERT INTO W (ID, K, S, N) VALUES (1000 + :A, :A, 'new', :A / 4.0); RC1 = ROW_COUNT; INSERT INTO W (ID) VALUES (1001 + :A); INSERT INTO W (ID, S) VALUES (5000, 'far'); UPDATE W SET K = COALESCE(K, 0) + 1 WHERE ID >= 1000; RC2 = ROW_COUNT; DELETE FROM W WHERE ID = 1001 + :A; RC3 = ROW_COUNT; DELETE FROM W WHERE ID > 190; RC4 = ROW_COUNT; SUSPEND; END", vec![vec!["1"], vec!["77"]]),
        ("P_W_INS_ERR", "(A INTEGER) RETURNS (ERR INTEGER, KEPT INTEGER) AS BEGIN ERR = 0; BEGIN INSERT INTO W (ID, K) VALUES (3000, 1); INSERT INTO W (ID, K) VALUES (3001, 100 / :A); INSERT INTO W (ID, K) VALUES (3002, 3); WHEN ANY DO ERR = 1; END DELETE FROM W WHERE ID >= 3000; KEPT = ROW_COUNT; SUSPEND; END", vec![vec!["4"], vec!["0"]]),
        ("P_W_INS_READ", "(A INTEGER) RETURNS (ID INTEGER, K INTEGER, S VARCHAR(20), C INTEGER) AS DECLARE I INTEGER = 0; BEGIN WHILE (I < :A) DO BEGIN INSERT INTO W (ID, K, S, N) VALUES (7000 + :I, MOD(:I, 9), 'r' || :I, :I / 8.0); I = I + 1; END SELECT COUNT(*) FROM W INTO :C; FOR SELECT ID, K, S FROM W INTO :ID, :K, :S DO SUSPEND; FOR SELECT K, COUNT(*) FROM W WHERE ID >= 7000 GROUP BY K INTO :K, :C DO SUSPEND; END", vec![vec!["1"], vec!["40"], vec!["900"]]),
        ("P_W_INS_THEN", "(A INTEGER) RETURNS (ID INTEGER, K INTEGER) AS BEGIN INSERT INTO W (ID, K) VALUES (8000, 1); INSERT INTO W (ID, K) VALUES (8001, 2); FOR SELECT ID, K FROM W WHERE ID >= 8000 INTO :ID, :K DO SUSPEND; UPDATE W SET K = K + :A WHERE ID >= 8000; FOR SELECT ID, K FROM W WHERE ID >= 8000 INTO :ID, :K DO SUSPEND; DELETE FROM W WHERE ID = 8000; FOR SELECT FIRST 3 SKIP 198 ID, K FROM W INTO :ID, :K DO SUSPEND; END", vec![vec!["5"]]),
        ("P_W_MIX_READ", "(A INTEGER) RETURNS (ID INTEGER, K INTEGER, S VARCHAR(20)) AS DECLARE I INTEGER = 0; BEGIN UPDATE W SET K = K + 1, S = S || '-upd' WHERE MOD(ID, :A) = 0; DELETE FROM W WHERE MOD(ID, :A) = 1; WHILE (I < 150) DO BEGIN INSERT INTO W (ID, K, S, N) VALUES (9000 + :I, :I, 'after ' || :I, :I); I = I + 1; END FOR SELECT ID, K, S FROM W INTO :ID, :K, :S DO SUSPEND; END", vec![vec!["2"], vec!["5"], vec!["1"]]),
        ("P_T_KEYS", "(A INTEGER) RETURNS (ID INTEGER, K INTEGER) AS BEGIN UPDATE T SET ID = ID + 100000 WHERE K = :A; INSERT INTO T (ID, K, S, N) VALUES (900000 + :A, :A, 'new', 1.5); DELETE FROM T WHERE ID = 3; INSERT INTO T (ID, K) VALUES (3, -3); UPDATE T SET ID = 4 WHERE ID = 4; FOR SELECT ID, K FROM T INTO :ID, :K DO SUSPEND; END", vec![vec!["7"], vec!["0"]]),
        ("P_T_DUP", "(A INTEGER) AS BEGIN INSERT INTO T (ID, K) VALUES (:A, 1); END", vec![vec!["5"]]),
        ("P_T_NULL", "(A INTEGER) AS BEGIN INSERT INTO T (K) VALUES (:A); END", vec![vec!["5"]]),
        ("P_T_SHIFT", "(A INTEGER) AS BEGIN UPDATE T SET ID = ID + :A; END", vec![vec!["1"]]),
        // a violation under a handler: caught, what the statement wrote undone, the request goes on
        ("P_T_CATCH", "(A INTEGER) RETURNS (R INTEGER, N INTEGER) AS BEGIN R = 0; BEGIN INSERT INTO T (ID, K) VALUES (:A, 1); R = 1; WHEN ANY DO R = -1; END BEGIN UPDATE T SET ID = ID + :A WHERE ID < 20; R = R + 10; WHEN ANY DO R = R - 10; END BEGIN INSERT INTO T (K) VALUES (:A); WHEN ANY DO R = R * 3; END SELECT COUNT(*) FROM T INTO :N; SUSPEND; END", vec![vec!["5"], vec!["5000"], vec!["1"]]),
        ("P_U_DUP", "(A INTEGER, S VARCHAR(20)) AS BEGIN INSERT INTO U (A, S, C) VALUES (:A, :S, :S); END", vec![vec!["1", "one"], vec!["2", "two"], vec!["3", "x"]]),
        // a foreign key: a child stored under a parent there (and one the request itself stored), with no parent
        // (NULL), moved to another parent; a parent without children erased, one freed of them erased, its key changed
        ("P_F_OK", "(A INTEGER) RETURNS (X INTEGER, P INTEGER) AS BEGIN INSERT INTO FC VALUES (1000, :A); INSERT INTO FP VALUES (500, 0); INSERT INTO FC VALUES (1001, 500); INSERT INTO FC VALUES (1002, NULL); UPDATE FC SET P = 30 WHERE P = :A; DELETE FROM FP WHERE ID = 35; DELETE FROM FC WHERE P = 2; DELETE FROM FP WHERE ID = 2; UPDATE FP SET ID = ID + 1000 WHERE ID > 30 AND ID < 500; UPDATE FP SET V = V + 1; FOR SELECT X, P FROM FC INTO :X, :P DO SUSPEND; FOR SELECT ID, V FROM FP INTO :X, :P DO SUSPEND; END", vec![vec!["3"], vec!["20"]]),
        ("P_F_NOTARGET", "(A INTEGER) AS BEGIN INSERT INTO FC VALUES (1, :A); END", vec![vec!["41"], vec!["40"]]),
        ("P_F_MOVE", "(A INTEGER) AS BEGIN UPDATE FC SET P = P + :A WHERE X < 30; END", vec![vec!["100"], vec!["1"]]),
        ("P_F_PRESENT", "(A INTEGER) AS BEGIN DELETE FROM FP WHERE ID = :A; END", vec![vec!["5"], vec!["39"]]),
        ("P_F_REKEY", "(A INTEGER) AS BEGIN UPDATE FP SET ID = ID + 100 WHERE ID >= :A; END", vec![vec!["22"], vec!["20"]]),
        ("P_F_CATCH", "(A INTEGER) RETURNS (R INTEGER, NC INTEGER, NP INTEGER) AS BEGIN R = 0; BEGIN INSERT INTO FC VALUES (1, 4000); R = 1; WHEN ANY DO R = -1; END BEGIN DELETE FROM FP WHERE ID <= :A; R = R + 10; WHEN ANY DO R = R - 10; END BEGIN UPDATE FP SET ID = -ID; R = R + 100; WHEN ANY DO R = R - 100; END DELETE FROM FC; DELETE FROM FP WHERE ID <= :A; SELECT COUNT(*) FROM FC INTO :NC; SELECT COUNT(*) FROM FP INTO :NP; SUSPEND; END", vec![vec!["5"], vec!["0"]]),
        // triggers: fired by INSERT, UPDATE and DELETE, the log they write read after
        ("P_TR", "(A INTEGER) RETURNS (ID INTEGER, K INTEGER, S VARCHAR(20)) AS BEGIN INSERT INTO TT (ID, K, S) VALUES (100 + :A, NULL, 'x'); INSERT INTO TT (ID, K) VALUES (200 + :A, 5); UPDATE TT SET K = K + 1 WHERE ID < :A; UPDATE TT SET S = 'same' WHERE ID = 29; DELETE FROM TT WHERE MOD(ID, 5) = 0 AND ID >= :A AND ID < 29; FOR SELECT ID, K, S FROM TT INTO :ID, :K, :S DO SUSPEND; FOR SELECT ID, K, WHAT FROM LOGT INTO :ID, :K, :S DO SUSPEND; END", vec![vec!["10"], vec!["0"], vec!["5"]]),
        // CHECK constraints: met, not met on a store and on a change (the error names the constraint), NULL
        // taken, judged after the user's BEFORE trigger, caught with the statement's rows undone
        ("P_CK_OK", "(A INTEGER) RETURNS (ID INTEGER, V INTEGER, W INTEGER) AS BEGIN INSERT INTO CK (ID, V, W) VALUES (100 + :A, :A, :A - 1); INSERT INTO CK (ID, V, W) VALUES (200 + :A, NULL, 5); INSERT INTO CK (ID, V, W) VALUES (300 + :A, -100, NULL); UPDATE CK SET V = V + :A WHERE ID <= 10; UPDATE CK SET W = V - 1 WHERE ID > 15 AND ID <= 20; FOR SELECT ID, V, W FROM CK ORDER BY ID INTO :ID, :V, :W DO SUSPEND; END", vec![vec!["3"], vec!["50"]]),
        ("P_CK_INS", "(A INTEGER, B INTEGER) AS BEGIN INSERT INTO CK (ID, V, W) VALUES (500, :A, :B); END", vec![vec!["5", "4"], vec!["0", "-1"], vec!["5", "5"], vec!["77", "-1"], vec!["-100", "0"], vec!["-100", "1"]]),
        ("P_CK_UPD", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN UPDATE CK SET V = V - :A WHERE ID <= 5; SELECT SUM(V) FROM CK INTO :N; SUSPEND; END", vec![vec!["5"], vec!["30"], vec!["10"]]),
        ("P_CK_CATCH", "(A INTEGER) RETURNS (R INTEGER, N INTEGER) AS BEGIN R = 0; BEGIN UPDATE CK SET W = W + :A WHERE W IS NOT NULL; R = 1; WHEN ANY DO R = -1; END SELECT SUM(W) FROM CK INTO :N; SUSPEND; END", vec![vec!["1"], vec!["9"], vec!["500"]]),
        // foreign keys that act: a parent erased (its children gone, theirs with them), re-keyed (children
        // following), changed without its key; children left with NULL when theirs goes or is re-keyed;
        // a record three levels down that a key which does not act still holds - refused after the
        // actions above it ran, and caught with them undone
        ("P_A_DEL", "(A INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN DELETE FROM AP WHERE ID = :A; R = ROW_COUNT; SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["3"], vec!["12"], vec!["99"]]),
        ("P_A_DELS", "(A INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN DELETE FROM AP WHERE ID <= :A; R = ROW_COUNT; SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["4"]]),
        ("P_A_KEY", "(A INTEGER, B INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN UPDATE AP SET ID = :B WHERE ID = :A; R = ROW_COUNT; SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["3", "300"], vec!["12", "120"], vec!["3", "3"]]),
        ("P_A_KEYS", "(A INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN UPDATE AP SET ID = ID + 1000, N = N + 1 WHERE ID <= :A; R = ROW_COUNT; SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["5"]]),
        ("P_A_N", "(A INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN UPDATE AP SET N = N + :A; R = ROW_COUNT; SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["1"]]),
        ("P_A_NULL", "(A INTEGER, B INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN DELETE FROM AQ WHERE ID = :A; UPDATE AQ SET ID = ID + 100 WHERE ID = :B; UPDATE AQ SET N = 0 WHERE ID = 7; R = ROW_COUNT; SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["3", "4"], vec!["99", "5"]]),
        ("P_A_HELD", "(A INTEGER) AS BEGIN DELETE FROM AP WHERE ID = :A; END", vec![vec!["1"], vec!["2"]]),
        // ...and children given their column's default: where that parent is, where it is the one going
        // (the child then refers to nothing: refused), a domain's default, none
        ("P_A_DFLT", "(A INTEGER, B INTEGER) RETURNS (S INTEGER, K INTEGER, S1 INTEGER, S2 INTEGER, K2 INTEGER) AS BEGIN DELETE FROM AR WHERE ID = :A; UPDATE AR SET ID = ID + 100 WHERE ID = :B; DELETE FROM AS1 WHERE ID = :A; DELETE FROM AS2 WHERE ID >= :A; SELECT SUM(P), COUNT(P) FROM AD INTO :S, :K; SELECT SUM(P) FROM AD1 INTO :S1; SELECT SUM(P), COUNT(P) FROM AD2 INTO :S2, :K2; SUSPEND; END", vec![vec!["2", "3"], vec!["5", "99"]]),
        ("P_A_DFLT1", "(A INTEGER) AS BEGIN DELETE FROM AR WHERE ID = :A; END", vec![vec!["1"]]),
        ("P_A_DFLT4", "(A INTEGER) AS BEGIN DELETE FROM AS1 WHERE ID = :A; END", vec![vec!["4"]]),
        ("P_A_CATCH", "(A INTEGER) RETURNS (R INTEGER, NP INTEGER, SP INTEGER, N1 INTEGER, S1 INTEGER, K1 INTEGER, N2 INTEGER, S2 INTEGER, K2 INTEGER, NG INTEGER, SG INTEGER, NL INTEGER, SL INTEGER) AS BEGIN R = 0; BEGIN DELETE FROM AP WHERE ID >= :A; R = 1; WHEN ANY DO R = -1; END SELECT COUNT(*), SUM(ID) FROM AP INTO :NP, :SP; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC1 INTO :N1, :S1, :K1; SELECT COUNT(*), SUM(P), COUNT(P) FROM AC2 INTO :N2, :S2, :K2; SELECT COUNT(*), SUM(C) FROM AG INTO :NG, :SG; SELECT COUNT(*), SUM(LEFT_C1) FROM ALOG INTO :NL, :SL; SUSPEND; END", vec![vec!["9"], vec!["1"]]),
        // defaults: every column left out, some given, some given NULL (which stays NULL - and fails
        // where the column takes none)
        ("P_DF", "(A INTEGER) RETURNS (ID INTEGER, XA INTEGER, S VARCHAR(10), D INTEGER, D2 INTEGER, N NUMERIC(9,2), C CHAR(5), NN INTEGER, B BOOLEAN, F DOUBLE PRECISION, Z INTEGER) AS BEGIN INSERT INTO DF (ID) VALUES (:A); INSERT INTO DF (ID, A, S, D) VALUES (:A + 1, NULL, 'given', NULL); INSERT INTO DF (ID, A, D2, N, C, NN, B, F) VALUES (:A + 2, :A, :A, :A / 3.0, 'cc', :A, FALSE, :A); FOR SELECT ID, A, S, D, D2, N, C, NN, B, F, Z FROM DF ORDER BY ID INTO :ID, :XA, :S, :D, :D2, :N, :C, :NN, :B, :F, :Z DO SUSPEND; END", vec![vec!["10"]]),
        ("P_DF_NN", "(A INTEGER) AS BEGIN INSERT INTO DF (ID, NN) VALUES (:A, NULL); END", vec![vec!["1"]]),
        // keys of two segments: a child stored under a parent, under none, with a NULL in its key (not
        // verified); a parent held by one segment pair erased or re-keyed, one not held; the same that act;
        // a unique key with a NULL in it, which a child's key with the same NULL does not hold
        ("P_M_INS", "(A INTEGER, B VARCHAR(5)) RETURNS (N INTEGER) AS BEGIN INSERT INTO MC (ID, A, B) VALUES (9, NULLIF(:A, -1), NULLIF(:B, '-')); SELECT COUNT(*) FROM MC INTO :N; SUSPEND; END", vec![vec!["4", "y"], vec!["4", "z"], vec!["9", "x"], vec!["-1", "z"], vec!["77", "-"], vec!["-1", "-"]]),
        ("P_M_DEL", "(A INTEGER, B VARCHAR(5)) RETURNS (N INTEGER) AS BEGIN DELETE FROM MP WHERE A = :A AND B = :B; SELECT COUNT(*) FROM MP INTO :N; SUSPEND; END", vec![vec!["2", "x"], vec!["2", "y"], vec!["3", "x"], vec!["3", "y"]]),
        ("P_M_KEY", "(A INTEGER, B VARCHAR(5)) RETURNS (N INTEGER) AS BEGIN UPDATE MP SET B = B || '2', N = N + 1 WHERE A = :A AND B = :B; UPDATE MP SET N = 0 WHERE A = 2; SELECT SUM(N) FROM MP INTO :N; SUSPEND; END", vec![vec!["2", "x"], vec!["2", "y"]]),
        ("P_M_CASC", "(A INTEGER) RETURNS (N INTEGER, SA INTEGER, KB INTEGER, NY INTEGER) AS BEGIN DELETE FROM MQ WHERE A = :A AND B = 'y'; UPDATE MQ SET A = A + 100 WHERE A = :A + 1; UPDATE MQ SET B = 'w' WHERE A = :A + 2 AND B = 'x'; SELECT COUNT(*), SUM(A), COUNT(B) FROM MD INTO :N, :SA, :KB; SELECT COUNT(*) FROM MD WHERE B = 'w' OR A > 100 INTO :NY; SUSPEND; END", vec![vec!["2"], vec!["5"]]),
        ("P_M_U", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN DELETE FROM MU WHERE A = :A; SELECT COUNT(*) FROM MU INTO :N; SUSPEND; END", vec![vec!["2"], vec!["5"], vec!["7"]]),
        ("P_M_UN", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN DELETE FROM MU WHERE A IS NULL AND B IS NOT DISTINCT FROM NULLIF(:A, -1); SELECT COUNT(*) FROM MU INTO :N; SUSPEND; END", vec![vec!["-1"], vec!["50"]]),
        // trees: a node stored under one that is there, under none, under itself; a leaf and a node with
        // children erased and re-keyed - refused, cascading down the levels, letting the children go
        ("P_S_INS", "(A INTEGER, B INTEGER) RETURNS (N INTEGER) AS BEGIN INSERT INTO TR (ID, UP) VALUES (:A, :B); SELECT COUNT(*) FROM TR INTO :N; SUSPEND; END", vec![vec!["50", "7"], vec!["50", "51"], vec!["50", "50"]]),
        ("P_S_TWO", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN INSERT INTO TR (ID, UP) VALUES (:A, NULL); INSERT INTO TR (ID, UP) VALUES (:A + 1, :A); UPDATE TR SET UP = :A + 1 WHERE ID = :A; SELECT COUNT(*) FROM TR INTO :N; SUSPEND; END", vec![vec!["60"]]),
        ("P_S_DEL", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN DELETE FROM TR WHERE ID = :A; SELECT COUNT(*) FROM TR INTO :N; SUSPEND; END", vec![vec!["40"], vec!["2"], vec!["100"]]),
        ("P_S_KEY", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN UPDATE TR SET ID = ID + 200 WHERE ID = :A; SELECT SUM(ID) FROM TR INTO :N; SUSPEND; END", vec![vec!["40"], vec!["2"], vec!["100"]]),
        ("P_S_CASC", "(A INTEGER, B INTEGER) RETURNS (N INTEGER, S INTEGER, SU INTEGER) AS BEGIN DELETE FROM TC WHERE ID = :A; UPDATE TC SET ID = ID + 200 WHERE ID = :B; SELECT COUNT(*), SUM(ID), SUM(UP) FROM TC INTO :N, :S, :SU; SUSPEND; END", vec![vec!["2", "3"], vec!["1", "100"], vec!["100", "1"], vec!["40", "13"]]),
        ("P_S_CASCS", "(A INTEGER) RETURNS (N INTEGER, S INTEGER, SU INTEGER) AS BEGIN DELETE FROM TC WHERE ID >= :A AND ID < 100; SELECT COUNT(*), SUM(ID), SUM(UP) FROM TC INTO :N, :S, :SU; SUSPEND; END", vec![vec!["2"], vec!["1"]]),
        ("P_S_NULL", "(A INTEGER, B INTEGER) RETURNS (N INTEGER, S INTEGER, SU INTEGER, K INTEGER) AS BEGIN DELETE FROM TN WHERE ID = :A; UPDATE TN SET ID = ID + 200 WHERE ID = :B; DELETE FROM TN WHERE ID BETWEEN 10 AND 12; SELECT COUNT(*), SUM(ID), SUM(UP), COUNT(UP) FROM TN INTO :N, :S, :SU, :K; SUSPEND; END", vec![vec!["2", "3"], vec!["1", "4"]]),
        // identity: a row given its number, one that brings its own, a statement undone (the numbers
        // it took are gone all the same)
        ("P_ID", "(A INTEGER, B INTEGER) RETURNS (T VARCHAR(3), ID BIGINT, S VARCHAR(10)) AS DECLARE X BIGINT; BEGIN X = GEN_ID(RDB$1, :B - GEN_ID(RDB$1, 0)); X = GEN_ID(RDB$2, :B - GEN_ID(RDB$2, 0)); INSERT INTO IDT (S) VALUES ('a'); INSERT INTO IDT (ID, S) VALUES (:A, 'b'); INSERT INTO IDT (S) VALUES ('c'); INSERT INTO IDA (S) VALUES ('x'); BEGIN INSERT INTO IDA (S) VALUES ('y'); INSERT INTO IDT (S) VALUES ('gone'); X = 1 / (:A - 5); WHEN ANY DO X = 0; END INSERT INTO IDA (S) VALUES ('z'); INSERT INTO IDT (S) VALUES ('d'); FOR SELECT 'IDT', ID, S FROM IDT UNION ALL SELECT 'IDA', ID, S FROM IDA ORDER BY 1, 2 INTO :T, :ID, :S DO SUSPEND; END", vec![vec!["5", "7"], vec!["6", "100"]]),
        // stores under a cursor: INSERT .. SELECT (plain, over a join's aggregate, with a subquery on
        // another relation), a FOR SELECT whose body stores once or twice a row, a duplicate half way
        // caught with the rows before it undone - and one whose cursor reads what it stores, refused
        ("P_X_IS", "(A INTEGER) RETURNS (R INTEGER, N INTEGER, SI INTEGER, SV INTEGER, KS INTEGER, NL INTEGER, SL INTEGER) AS BEGIN INSERT INTO XB (ID, V) SELECT ID, V * 2 FROM XA WHERE ID <= :A; R = ROW_COUNT; SELECT COUNT(*), SUM(ID), SUM(V), COUNT(S) FROM XB INTO :N, :SI, :SV, :KS; SELECT COUNT(*), SUM(N) FROM XL INTO :NL, :SL; SUSPEND; END", vec![vec!["12"], vec!["0"]]),
        ("P_X_AGG", "(A INTEGER) RETURNS (R INTEGER, N INTEGER, SI INTEGER, SV INTEGER, KS INTEGER, NL INTEGER, SL INTEGER) AS BEGIN INSERT INTO XB (ID, V, S) SELECT MOD(X.ID, :A), COUNT(*), 'agg' FROM XA X JOIN T ON T.ID = X.ID WHERE X.V > (SELECT MIN(K) FROM TT) GROUP BY 1; R = ROW_COUNT; SELECT COUNT(*), SUM(ID), SUM(V), COUNT(S) FROM XB INTO :N, :SI, :SV, :KS; SELECT COUNT(*), SUM(N) FROM XL INTO :NL, :SL; SUSPEND; END", vec![vec!["5"]]),
        ("P_X_FOR", "(A INTEGER) RETURNS (R INTEGER, N INTEGER, SI INTEGER, SV INTEGER, KS INTEGER, NL INTEGER, SL INTEGER) AS DECLARE I INTEGER; DECLARE V INTEGER; BEGIN R = 0; FOR SELECT ID, V FROM XA WHERE ID <= :A ORDER BY ID DESC INTO :I, :V DO BEGIN INSERT INTO XB (ID, V, S) VALUES (:I, :V, 'f'); IF (MOD(I, 2) = 0) THEN INSERT INTO XB (ID, V) VALUES (-:I, 0); R = R + ROW_COUNT; END SELECT COUNT(*), SUM(ID), SUM(V), COUNT(S) FROM XB INTO :N, :SI, :SV, :KS; SELECT COUNT(*), SUM(N) FROM XL INTO :NL, :SL; SUSPEND; END", vec![vec!["9"]]),
        ("P_X_DUP", "(A INTEGER) RETURNS (R INTEGER, N INTEGER, SI INTEGER, SV INTEGER, KS INTEGER, NL INTEGER, SL INTEGER) AS BEGIN INSERT INTO XB (ID, V) VALUES (:A, -1); R = 0; BEGIN INSERT INTO XB (ID, V) SELECT ID, V FROM XA WHERE ID <= 10; R = 1; WHEN ANY DO R = -1; END SELECT COUNT(*), SUM(ID), SUM(V), COUNT(S) FROM XB INTO :N, :SI, :SV, :KS; SELECT COUNT(*), SUM(N) FROM XL INTO :NL, :SL; SUSPEND; END", vec![vec!["7"], vec!["70"]]),
        // a statement undone half way, and where the records stored AFTER it lie: read back in the
        // order of the pages
        ("P_X_UNDO", "(A INTEGER, B INTEGER) RETURNS (ID INTEGER) AS BEGIN INSERT INTO XW (ID, PAD) SELECT ID, RPAD('w', 1200 + ID, 'w') FROM XA WHERE ID <= 7; INSERT INTO XW (ID, PAD) VALUES (:A, 'dup'); BEGIN INSERT INTO XW (ID, PAD) SELECT ID, RPAD('u', 1400, 'u') FROM XA WHERE ID > 7; WHEN ANY DO ID = -1; END INSERT INTO XW (ID, PAD) SELECT ID + 100, RPAD('x', 900 + ID * 20, 'x') FROM XA WHERE ID <= :B; BEGIN INSERT INTO XW (ID, PAD) VALUES (200, 'a'); INSERT INTO XW (ID, PAD) VALUES (201, RPAD('b', 1300, 'b')); INSERT INTO XW (ID, PAD) VALUES (:A, 'dup again'); WHEN ANY DO ID = -2; END INSERT INTO XW (ID, PAD) VALUES (300, RPAD('c', 700, 'c')); FOR SELECT ID FROM XW INTO :ID DO SUSPEND; END", vec![vec!["25", "12"], vec!["9", "20"], vec!["500", "5"]]),
        // the same with records that were there: some changed before the block, then inside it records
        // grown, shrunk, erased, changed a second time, stored and changed, and a key stored twice. An
        // error a block handles undoes the failing statement alone (BlockNode::execute), so the block's
        // handler fails as well - and ALL the block wrote is undone, by the block around it. (The run
        // with no duplicate undoes nothing.) Then new records are stored
        ("P_X_UNDO2", "(A INTEGER, B INTEGER) RETURNS (ID INTEGER, L INTEGER) AS BEGIN UPDATE XV SET PAD = RPAD('p', 900, 'p') WHERE ID IN (2, 3, 20); INSERT INTO XV (ID, PAD) VALUES (50, RPAD('n', 800, 'n')); DELETE FROM XV WHERE ID = 21; BEGIN BEGIN UPDATE XV SET PAD = PAD || RPAD('g', 300, 'g') WHERE ID <= :B; UPDATE XV SET PAD = 's' WHERE ID BETWEEN 12 AND 14; DELETE FROM XV WHERE ID BETWEEN 15 AND 17; DELETE FROM XV WHERE ID = 50; INSERT INTO XV (ID, PAD) VALUES (60, RPAD('i', 1000, 'i')); UPDATE XV SET PAD = 'short' WHERE ID = 60; UPDATE XV SET PAD = RPAD('t', 1400, 't') WHERE ID = 20; INSERT INTO XV (ID, PAD) VALUES (:A, 'dup'); WHEN ANY DO L = 1 / (:B - :B); END WHEN ANY DO ID = -1; END INSERT INTO XV (ID, PAD) SELECT ID + 100, RPAD('x', 700 + ID * 25, 'x') FROM XA WHERE ID <= 9; FOR SELECT ID, CHAR_LENGTH(PAD) FROM XV INTO :ID, :L DO SUSPEND; END", vec![vec!["5", "8"], vec!["24", "3"], vec!["999", "6"]]),
        // A LOOP'S SAVEPOINT. The engine opens one for a cursor's loop only when the savepoint under
        // it already has changes (ForNode::execute, `hasChanges`); each turn of a FOR SELECT is a
        // block of its own. So when an error ends the loop and the block around handles it, the rows
        // of the turns BEFORE the failing one stay if nothing was written before the loop (A = 0: they
        // went straight under the handling block) and go if something was (A = 1: they are under the
        // loop's savepoint, which is above the block's). Measured: 2 rows left, and 1
        ("P_X_FORSP", "(A INTEGER) RETURNS (ID INTEGER) AS DECLARE I INTEGER; DECLARE K INTEGER; BEGIN BEGIN IF (A = 1) THEN INSERT INTO XF VALUES (100, RPAD('f', 700, 'f')); FOR SELECT ID FROM XA WHERE ID <= 20 ORDER BY ID INTO :I DO BEGIN INSERT INTO XF VALUES (:I, RPAD('l', 500 + :I * 10, 'l')); IF (I = 13) THEN K = 1 / (I - 13); END WHEN ANY DO K = 0; END INSERT INTO XF (ID, PAD) SELECT ID + 200, RPAD('a', 300 + ID * 20, 'a') FROM XA WHERE ID <= 12; FOR SELECT ID FROM XF INTO :ID DO SUSPEND; END", vec![vec!["0"], vec!["1"]]),
        // the same loop with the handler INSIDE each turn: nothing but the failing statement is undone,
        // and that one wrote nothing; and with the error in a statement that had written (the second
        // INSERT of a turn divides by zero on its second row)
        ("P_X_FORSP2", "(A INTEGER) RETURNS (ID INTEGER) AS DECLARE I INTEGER; DECLARE K INTEGER; BEGIN IF (A = 1) THEN INSERT INTO XF VALUES (100, RPAD('f', 700, 'f')); FOR SELECT ID FROM XA WHERE ID <= 20 ORDER BY ID INTO :I DO BEGIN INSERT INTO XF VALUES (:I, RPAD('l', 500 + :I * 10, 'l')); INSERT INTO XF (ID, PAD) SELECT ID + 1000 / (:I - 13 + ID - ID), 'second' FROM XA WHERE ID <= 2; WHEN ANY DO K = 0; END FOR SELECT ID FROM XF INTO :ID DO SUSPEND; END", vec![vec!["0"], vec!["1"]]),
        // AN UPDATE AND A DELETE UNDER AN OPEN CURSOR: FOR SELECT .. DO UPDATE .. of another relation
        // than the cursor reads - records changed, grown, erased and stored turn by turn, a statement
        // that fails in one turn under a handler, and the tables read back in the order of their pages
        ("P_X_CUR", "(A INTEGER) RETURNS (ID INTEGER, L INTEGER) AS DECLARE I INTEGER; DECLARE V INTEGER; DECLARE K INTEGER; BEGIN FOR SELECT ID, V FROM XA WHERE ID <= :A ORDER BY V DESC INTO :I, :V DO BEGIN UPDATE XV SET PAD = PAD || RPAD('c', :I * 20, 'c') WHERE ID = :I OR ID = :I + 12; IF (MOD(I, 4) = 0) THEN DELETE FROM XV WHERE ID = :I - 1; INSERT INTO XF VALUES (:V, RPAD('f', 300 + :I * 30, 'f')); IF (MOD(I, 3) = 0) THEN UPDATE XF SET PAD = 'short' WHERE ID < :V + 20; BEGIN UPDATE XV SET PAD = RPAD('z', 200 + 0 * (1000 / (:I - 5)), 'z') WHERE ID >= 20; WHEN ANY DO K = 0; END END FOR SELECT ID, CHAR_LENGTH(PAD) FROM XV INTO :ID, :L DO SUSPEND; FOR SELECT ID, CHAR_LENGTH(PAD) FROM XF INTO :ID, :L DO SUSPEND; END", vec![vec!["3"], vec!["12"]]),
        // ...and a loop in a loop, the write two cursors down
        ("P_X_CUR2", "(A INTEGER) RETURNS (ID INTEGER, L INTEGER) AS DECLARE I INTEGER; DECLARE J INTEGER; BEGIN FOR SELECT ID FROM XA WHERE ID <= :A INTO :I DO FOR SELECT ID FROM XA WHERE ID BETWEEN :I AND :I + 1 INTO :J DO BEGIN UPDATE XV SET PAD = PAD || 'ab' WHERE ID = :J; DELETE FROM XF WHERE ID = :J; INSERT INTO XF VALUES (:J + 1, 'n'); END FOR SELECT ID, CHAR_LENGTH(PAD) FROM XV INTO :ID, :L DO SUSPEND; FOR SELECT ID, CHAR_LENGTH(PAD) FROM XF INTO :ID, :L DO SUSPEND; END", vec![vec!["6"]]),
        // the cursor that READS what its loop writes is refused: the engine's fetch would see it
        ("P_X_CURSELF", "(A INTEGER) RETURNS (N INTEGER) AS DECLARE I INTEGER; BEGIN FOR SELECT ID FROM XV WHERE ID <= :A INTO :I DO UPDATE XV SET ID = ID + 100 WHERE ID = :I + 1; SELECT COUNT(*) FROM XV WHERE ID > 100 INTO :N; SUSPEND; END", vec![vec!["6"]]),
        ("P_X_SELF", "(A INTEGER) RETURNS (N INTEGER) AS BEGIN INSERT INTO XA (ID, V) SELECT ID + 100, V FROM XA WHERE ID <= :A; SELECT COUNT(*) FROM XA INTO :N; SUSPEND; END", vec![vec!["3"]]),
        // strings into a DATE, a TIME, a TIMESTAMP: the defaults, the engine's spellings, what is no date
        ("P_TM", "(A VARCHAR(30), B VARCHAR(30), C VARCHAR(30)) RETURNS (ID INTEGER, D DATE, T TIME, TS TIMESTAMP) AS BEGIN INSERT INTO TM (ID) VALUES (1); INSERT INTO TM (ID, D, T, TS) VALUES (2, :A, :B, :C); UPDATE TM SET TS = :A WHERE ID = 1; FOR SELECT ID, D, T, TS FROM TM ORDER BY ID INTO :ID, :D, :T, :TS DO SUSPEND; END",
            vec![vec!["2024-02-29", "23:59:59.9999", "2024-02-29 01:02:03.5"], vec!["15.01.1999", "7:08", "1/2/2003 4:05:06"], vec![" 3-feb-2001 ", "00:00", "2001-02-03"], vec!["2023-02-29", "1:00", "2001-01-01"], vec!["2001-01-01", "25:00", "2001-01-01"], vec!["2001-01-01 10:00", "1:00", "2001-01-01"], vec!["2001-01-01", "1:00", "nonsense"], vec!["", "1:00", "2001-01-01"]]),
        // a trigger that fails: the statement's, caught by the procedure's handler with its rows undone
        ("P_TR_ERR", "(A INTEGER) RETURNS (R INTEGER, N INTEGER, L INTEGER) AS BEGIN R = 0; BEGIN UPDATE TT SET K = K + 1 WHERE ID <= :A; R = 1; WHEN ANY DO R = -1; END SELECT SUM(K) FROM TT INTO :N; SELECT COUNT(*) FROM LOGT WHERE WHAT = 'upd' INTO :L; SUSPEND; END", vec![vec!["11"], vec!["30"]]),
        ("P_EXC", "(A INTEGER) RETURNS (R INTEGER) AS BEGIN R = 100 / A; SUSPEND; WHEN ANY DO BEGIN R = -1; SUSPEND; END END", vec![vec!["4"], vec!["0"]]),
        ("P_EXC_ROWS", "(A INTEGER) RETURNS (I INTEGER, R INTEGER) AS BEGIN I = 3; WHILE (I >= -1) DO BEGIN R = A / I; SUSPEND; I = I - 1; END WHEN ANY DO BEGIN R = -99; SUSPEND; END END", vec![vec!["12"]]),
        ("P_EXC_NEST", "(A INTEGER) RETURNS (R VARCHAR(20)) AS BEGIN BEGIN R = 'inner ' || MOD(7, A); SUSPEND; WHEN ANY DO BEGIN R = 'caught inside'; SUSPEND; END END R = 'after ' || (10 / A); SUSPEND; WHEN ANY DO BEGIN R = 'caught outside'; SUSPEND; END END", vec![vec!["2"], vec!["0"]]),
        ("P_EXC_FOR", "RETURNS (ID INTEGER, Q INTEGER) AS BEGIN FOR SELECT ID FROM T WHERE ID <= 6 ORDER BY ID INTO :ID DO BEGIN Q = 100 / (ID - 4); SUSPEND; WHEN ANY DO BEGIN Q = NULL; SUSPEND; END END END", vec![vec![]]),
        ("P_EXC_DBL", "(A INTEGER) RETURNS (F DOUBLE PRECISION) AS BEGIN F = 1.0e0 / A; SUSPEND; WHEN ANY DO BEGIN F = -1; SUSPEND; END END", vec![vec!["4"], vec!["0"]]),
        ("P_EXC_DBLU", "(A INTEGER) RETURNS (F DOUBLE PRECISION) AS BEGIN F = 2.5e0 / A; SUSPEND; END", vec![vec!["4"], vec!["0"]]),
        ("P_EXC_OVF", "(A INTEGER) RETURNS (R INTEGER) AS BEGIN R = 2147483647 + A; SUSPEND; WHEN ANY DO BEGIN R = -11; SUSPEND; END END", vec![vec!["0"], vec!["1"]]),
        // what a built-in function refuses of its arguments is an error a handler catches: a pad to a
        // negative length, a negative count, a date past the calendar
        ("P_EXC_FN", "(A INTEGER) RETURNS (R INTEGER) AS BEGIN BEGIN R = CHAR_LENGTH(RPAD('z', :A, 'z')); SUSPEND; WHEN ANY DO BEGIN R = -1; SUSPEND; END END BEGIN R = CHAR_LENGTH(LPAD('z', :A * 2, 'yz')); SUSPEND; WHEN ANY DO BEGIN R = -2; SUSPEND; END END BEGIN R = CHAR_LENGTH(LEFT('abcdef', :A)); SUSPEND; WHEN ANY DO BEGIN R = -3; SUSPEND; END END BEGIN R = CHAR_LENGTH(RIGHT('abcdef', :A + 1)); SUSPEND; WHEN ANY DO BEGIN R = -4; SUSPEND; END END BEGIN R = DATEDIFF(DAY FROM DATE '2000-01-01' TO DATEADD(:A * 4000 YEAR TO DATE '2000-01-01')); SUSPEND; WHEN ANY DO BEGIN R = -5; SUSPEND; END END BEGIN R = MOD(7, :A - 3); SUSPEND; WHEN ANY DO BEGIN R = -6; SUSPEND; END END END", vec![vec!["3"], vec!["-2"], vec!["0"]]),
        // EXTRACT: every part of a DATE, a TIME and a TIMESTAMP - year ends where the ISO week is the
        // other year's, a leap day, the first day of the engine's calendar - and the scaled ones in sums
        ("P_EXTRACT", "(D DATE, T TIME, S TIMESTAMP) RETURNS (K VARCHAR(12), A INTEGER, B INTEGER, C NUMERIC(18, 4)) AS DECLARE DD DATE; DECLARE TT TIME; DECLARE SS TIMESTAMP; BEGIN DD = D; TT = T; SS = S; K = 'year'; A = EXTRACT(YEAR FROM DD); B = EXTRACT(YEAR FROM SS); C = A + B; SUSPEND; K = 'month'; A = EXTRACT(MONTH FROM DD); B = EXTRACT(MONTH FROM SS); C = A + B; SUSPEND; K = 'day'; A = EXTRACT(DAY FROM DD); B = EXTRACT(DAY FROM SS); C = A + B; SUSPEND; K = 'quarter'; A = EXTRACT(QUARTER FROM DD); B = EXTRACT(QUARTER FROM SS); C = A + B; SUSPEND; K = 'weekday'; A = EXTRACT(WEEKDAY FROM DD); B = EXTRACT(WEEKDAY FROM SS); C = A + B; SUSPEND; K = 'yearday'; A = EXTRACT(YEARDAY FROM DD); B = EXTRACT(YEARDAY FROM SS); C = A + B; SUSPEND; K = 'week'; A = EXTRACT(WEEK FROM DD); B = EXTRACT(WEEK FROM SS); C = A + B; SUSPEND; K = 'hour'; A = EXTRACT(HOUR FROM TT); B = EXTRACT(HOUR FROM SS); C = A + B; SUSPEND; K = 'minute'; A = EXTRACT(MINUTE FROM TT); B = EXTRACT(MINUTE FROM SS); C = A + B; SUSPEND; K = 'second'; C = EXTRACT(SECOND FROM TT); A = EXTRACT(SECOND FROM SS); B = EXTRACT(SECOND FROM SS) * 10000; SUSPEND; K = 'millisecond'; C = EXTRACT(MILLISECOND FROM TT); A = EXTRACT(MILLISECOND FROM SS); B = EXTRACT(MILLISECOND FROM SS) * 10; SUSPEND; K = 'sums'; C = EXTRACT(SECOND FROM TT) + EXTRACT(MILLISECOND FROM SS) + EXTRACT(DAY FROM DD); A = EXTRACT(YEAR FROM DD) * 100 + EXTRACT(MONTH FROM DD); B = EXTRACT(HOUR FROM SS) * 3600 + EXTRACT(MINUTE FROM SS) * 60; SUSPEND; END",
            vec![vec!["2024-02-29", "23:59:59.9999", "1999-01-01 00:00:00.0001"], vec!["2021-01-03", "00:00:00", "2020-12-31 12:34:56.7891"], vec!["0001-01-01", "07:08:09.0050", "9999-12-31 23:59:59.9999"], vec!["2026-12-28", "12:00:00.5", "2027-01-01 01:02:03.04"]]),
        // || over exact numbers: an integer, a scaled one (below one, negative, a whole), a NUMERIC
        // variable, a product, a quotient, and a scale above nought there is no way to write in SQL
        ("P_CONCAT", "(A INTEGER, T TIME) RETURNS (V VARCHAR(60)) AS DECLARE N NUMERIC(9, 3); DECLARE B NUMERIC(18, 6); DECLARE TT TIME; BEGIN TT = T; N = A / 8.000; B = -N / 1000; V = A || '|' || N || '|' || B; SUSPEND; V = EXTRACT(SECOND FROM TT) || '/' || EXTRACT(MILLISECOND FROM TT) || '/' || EXTRACT(HOUR FROM TT); SUSPEND; V = (N * B) || ':' || (N - A) || ':' || (A * 1.50) || ':' || (0.00 * A); SUSPEND; V = 'x' || CAST(A AS NUMERIC(4, 1)) || 'y' || (N / 3) || 'z' || (-0.05) || (B * 0); SUSPEND; END",
            vec![vec!["5", "00:00:00.0050"], vec!["-3", "23:59:59.9999"], vec!["0", "12:30:07.5"], vec!["900", "01:02:03"]]),
        // a CAST its target cannot hold: the error's own words, unhandled - a narrower integer, a
        // NUMERIC of fewer digits, a scaled value, a BIGINT scaled up past its range
        ("P_CAST_OVF", "(A BIGINT, W INTEGER) RETURNS (R BIGINT) AS DECLARE N NUMERIC(18, 2); BEGIN N = A / 4.00; IF (W = 1) THEN R = CAST(A AS SMALLINT); IF (W = 2) THEN R = CAST(A AS NUMERIC(4, 1)) * 10; IF (W = 3) THEN R = CAST(A AS INTEGER); IF (W = 4) THEN R = CAST(N AS SMALLINT); IF (W = 5) THEN R = CAST(N AS NUMERIC(9, 4)); IF (W = 6) THEN R = CAST(A AS NUMERIC(18, 6)); SUSPEND; END",
            vec![vec!["12", "1"], vec!["40000", "1"], vec!["-40000", "1"], vec!["1000000", "2"], vec!["3000000000", "3"], vec!["1000000", "4"], vec!["9000000000", "5"], vec!["9000000000000000", "6"], vec!["90000", "6"], vec!["10", "4"], vec!["-10", "4"], vec!["6", "4"], vec!["-6", "4"], vec!["7", "5"], vec!["-130000", "4"], vec!["131070", "4"]]),
        // temporal INPUT parameters looked at as what they are, with no variable between
        ("P_EXTRACT_ARG", "(D DATE, T TIME, S TIMESTAMP) RETURNS (A INTEGER, B INTEGER, C NUMERIC(9, 4)) AS BEGIN A = EXTRACT(YEAR FROM D) * 10 + EXTRACT(WEEKDAY FROM D); B = EXTRACT(HOUR FROM T) * 100 + EXTRACT(DAY FROM S); C = EXTRACT(SECOND FROM T) + EXTRACT(SECOND FROM S); SUSPEND; END",
            vec![vec!["2024-02-29", "23:59:59.9999", "1999-01-01 00:00:00.0001"], vec!["1.1.2001", "7:08", "31.12.2020 12:34:56.7891"]]),
        // arithmetic's own errors with no handler around: a division by nought, a BIGINT product and
        // sum past its range, a sum an INTEGER variable cannot hold, MOD by nought
        ("P_ARITH_ERR", "(A BIGINT, W INTEGER) RETURNS (R BIGINT) AS DECLARE I INTEGER; BEGIN IF (W = 1) THEN R = 10 / A; IF (W = 2) THEN R = A * 4000000000; IF (W = 3) THEN R = A + 9223372036854775807; IF (W = 4) THEN BEGIN I = A + 2147483647; R = I; END IF (W = 5) THEN R = MOD(7, A); IF (W = 6) THEN R = -A - 2; SUSPEND; END",
            vec![vec!["0", "1"], vec!["5", "1"], vec!["4000000000", "2"], vec!["3", "2"], vec!["1", "3"], vec!["-1", "3"], vec!["1", "4"], vec!["0", "4"], vec!["0", "5"], vec!["9223372036854775807", "6"]]),
        // a BIGINT product is an INT128: past BIGINT's range it is no error until something narrows it
        ("P_MUL_WIDE", "(A BIGINT, B INTEGER, W INTEGER) RETURNS (D DOUBLE PRECISION, R BIGINT) AS DECLARE I INTEGER; BEGIN IF (W = 1) THEN D = A * 4000000000; IF (W = 2) THEN R = (A * 4000000000) / 8000000000; IF (W = 3) THEN R = A * B * B; IF (W = 4) THEN R = A * B; IF (W = 5) THEN BEGIN I = A * B; R = I; END IF (W = 6) THEN R = (A * B + A) / 3; IF (W = 7) THEN R = (A * 1 - B - B - B - B - B) / 2; SUSPEND; END",
            vec![vec!["4000000000", "2000000000", "1"], vec!["4000000000", "2000000000", "2"], vec!["4000000000", "2000000000", "3"], vec!["4000000000", "2000000000", "4"], vec!["6000000000", "2000000000", "4"], vec!["100000", "100000", "5"], vec!["100000", "10000", "5"], vec!["9223372036854775807", "2", "6"], vec!["-9223372036854775807", "-2000000000", "7"], vec!["-5", "7", "3"]]),
        // a number assigned to text: a VARCHAR, a CHAR that pads, an output parameter, a scaled one
        ("P_NUM_TEXT", "(A BIGINT) RETURNS (V VARCHAR(20), C CHAR(12), L INTEGER) AS DECLARE N NUMERIC(9, 3); DECLARE S VARCHAR(8); BEGIN N = A / 8.000; V = A; C = N; S = A * 2; L = CHAR_LENGTH(S || '|' || C || '|'); SUSPEND; V = N; C = -A; S = N / 1; L = CHAR_LENGTH(S); SUSPEND; END",
            vec![vec!["5"], vec!["-3"], vec!["0"], vec!["123456"], vec!["9223372036854775807"]]),
        // a CAST of an INT128-typed value - a product with a BIGINT factor, a quotient of one - that
        // its target holds, that leaves INTEGER or SMALLINT only, that leaves BIGINT; and of text
        ("P_CAST_WIDE", "(A BIGINT, B INTEGER, W INTEGER) RETURNS (R BIGINT) AS DECLARE S SMALLINT; BEGIN IF (W = 1) THEN R = CAST(A * B AS INTEGER); IF (W = 2) THEN R = CAST(A * B AS SMALLINT); IF (W = 3) THEN R = CAST(A * B AS BIGINT); IF (W = 4) THEN R = CAST(A * B / 7.00 AS NUMERIC(9, 2)) * 100; IF (W = 5) THEN R = CAST(A * B * B AS NUMERIC(18, 3)); IF (W = 6) THEN R = CAST('40000' AS SMALLINT); IF (W = 7) THEN R = CAST(A + B AS INTEGER); IF (W = 8) THEN BEGIN S = A * B; R = S; END SUSPEND; END",
            vec![vec!["1000", "1000", "1"], vec!["100000", "100000", "1"], vec!["100", "100", "2"], vec!["1000", "1000", "2"], vec!["6000000000", "2000000000", "3"], vec!["3000000000", "3", "3"], vec!["700", "3", "4"], vec!["700000000", "300", "4"], vec!["4000000", "2000000", "5"], vec!["5", "3", "5"], vec!["0", "0", "6"], vec!["2147483647", "1", "7"], vec!["5", "6", "7"], vec!["100000", "100000", "2"], vec!["200", "300", "8"], vec!["100000", "100000", "8"], vec!["100", "100", "8"]]),
        // an INT128 into a DOUBLE: the engine sums its words in doubles (Int128::toDouble) - products
        // past BIGINT, past 2^53 with low bits set, negative, scaled
        ("P_WIDE_DBL", "(A BIGINT, B BIGINT) RETURNS (D DOUBLE PRECISION, E DOUBLE PRECISION, F DOUBLE PRECISION) AS BEGIN D = A * B; E = A * B * 3 + 1; F = (A * B) / 7.000; SUSPEND; D = -A * B - 1; E = A * B * B; F = A * 1.25 * B; SUSPEND; END",
            vec![vec!["4000000000", "4000000000"], vec!["9223372036854775807", "9223372036854775807"], vec!["9007199254740993", "3"], vec!["-123456789012345678", "987654321098765"], vec!["3", "5"], vec!["4611686018427387905", "4"]]),
        ("P_EXC_CONV", "(S VARCHAR(10)) RETURNS (R INTEGER) AS BEGIN R = CAST(S AS INTEGER); SUSPEND; WHEN ANY DO BEGIN R = -12; SUSPEND; END END", vec![vec!["42"], vec!["4x"]]),
        ("P_JOIN", "(A INTEGER) RETURNS (X INTEGER, Y INTEGER) AS BEGIN FOR SELECT A.ID, B.ID FROM T A JOIN T B ON B.K = A.K AND B.ID > A.ID WHERE A.ID <= :A ORDER BY 1, 2 INTO :X, :Y DO SUSPEND; END", vec![vec!["5"]]),
    ];
    for (name, body, _) in &procs {
        eng.exec(&format!("CREATE PROCEDURE {} {}", name, body)).unwrap();
    }
    drop(eng);
    let (img, ps) = image(&db);
    // fire-crab's COMPILER too: the BLR it makes of the same CREATE
    // PROCEDURE text, run by the engine, against the engine's run of its own
    fire_crab_dsql::set_catalog_typed(vec![(
        "T".to_string(),
        [("ID", "INTEGER"), ("K", "INTEGER"), ("S", "VARCHAR(30)"), ("N", "NUMERIC(12,2)")]
            .iter()
            .map(|(c, t)| (c.to_string(), fire_crab_dsql::type_spec_of(t)))
            .collect(),
    )]);
    let (mut compiled, mut same_bytes, mut compiled_runs) = (0usize, 0usize, 0usize);
    let mut not_compiled: Vec<&str> = Vec::new();
    let (mut requests, mut messages, mut diffs) = (0usize, 0usize, Vec::new());
    let mut refused: Vec<String> = Vec::new();
    let mut raised: Vec<String> = Vec::new();
    for (name, _, runs) in &procs {
        let blr = fire_crab_exe::procedure_blr(&img, ps, name).unwrap_or_else(|e| panic!("{}: its BLR is not read: {}", name, e));
        let blr_hex = hex(&blr);
        let body = procs.iter().find(|p| p.0 == *name).unwrap().1;
        let ours = fire_crab_dsql::compile_procedure(&format!("CREATE PROCEDURE {} {}", name, body));
        match &ours {
            Some(o) => {
                compiled += 1;
                same_bytes += (*o == blr) as usize;
            }
            None => not_compiled.push(name),
        }
        for args in runs {
            if let Some(o) = &ours {
                let ours_hex = hex(o);
                let mut a: Vec<&str> = vec![&db, &ours_hex];
                a.extend(args.iter());
                let from_ours = cxx::call_text("live.request", &a).unwrap_or_else(|e| format!("ERR {}", e));
                let mut b: Vec<&str> = vec![&db, &blr_hex];
                b.extend(args.iter());
                let from_engines = cxx::call_text("live.request", &b).unwrap_or_else(|e| format!("ERR {}", e));
                compiled_runs += 1;
                if from_ours != from_engines {
                    diffs.push(format!("{}{:?}: the engine runs fire-crab's BLR to {:?}, its own to {:?}", name, args, from_ours.lines().next(), from_engines.lines().next()));
                }
            }
            let mut a: Vec<&str> = vec![&db, &blr_hex];
            a.extend(args.iter());
            let cpp = cxx::call_text("live.request", &a).unwrap_or_else(|e| format!("ERR {}", e));
            let rust = rust_request(&img, ps, &blr, args).unwrap_or_else(|e| format!("ERR {}", e));
            // the executor names the conversion's overflow by its second line; the server puts the
            // engine's first line before it (isc_arith_except), and so does this comparison
            let rust = match rust.as_str() {
                "ERR numeric value is out of range" => String::from("ERR arithmetic exception, numeric overflow, or string truncation -numeric value is out of range"),
                // (a sum's or a difference's: the bare isc_exception_integer_overflow)
                "ERR integer overflow" => String::from("ERR Integer overflow.  The result of an integer operation caused the most significant bit of the result to carry."),
                // (an INT128 its target cannot hold: Int128::overflow)
                "ERR integer overflow of an INT128 narrowed" => {
                    String::from("ERR arithmetic exception, numeric overflow, or string truncation -Integer overflow.  The result of an integer operation caused the most significant bit of the result to carry.")
                }
                "ERR integer divide by zero" | "ERR MOD by zero: the engine's 22012" => {
                    String::from("ERR arithmetic exception, numeric overflow, or string truncation -Integer divide by zero.  The code attempted to divide an integer value by an integer divisor of zero.")
                }
                _ => rust,
            };
            requests += 1;
            messages += cpp.lines().count();
            // what fire-crab's executor does not run yet it REFUSES, and
            // the engine's answer stands alone: counted, not compared
            if rust.starts_with("ERR ") && rust.ends_with("unconverted") {
                // (where the engine raises an error of its own, the refusal
                // is of that error: fire-crab does not make it)
                refused.push(format!("{}{:?}: {}{}", name, args, &rust[4..], if cpp.starts_with("ERR ") { " [the engine raises]" } else { "" }));
                continue;
            }
            if cpp == rust && cpp.starts_with("ERR ") {
                raised.push(format!("{}{:?}: {}", name, args, &cpp[4..]));
            }
            if cpp != rust {
                let (c, r): (Vec<&str>, Vec<&str>) = (cpp.lines().collect(), rust.lines().collect());
                let at = c.iter().zip(r.iter()).position(|(x, y)| x != y).unwrap_or(c.len().min(r.len()));
                diffs.push(format!("{}{:?}: {} messages from the engine, {} from rust; first difference at {}: c++ {:?} rust {:?}", name, args, c.len(), r.len(), at, c.get(at), r.get(at)));
            }
        }
    }
    eprintln!("the_engines_executor_against_the_rust_executor_on_one_request: {} requests, {} messages; {} agree, {} the rust executor refuses", requests, messages, requests - refused.len(), refused.len());
    eprintln!("  fire-crab's compiler: {} of {} procedures compile ({} to the engine's exact bytes), {} runs of its BLR in the engine agree; not compiled: {:?}", compiled, procs.len(), same_bytes, compiled_runs, not_compiled);
    for r in &refused {
        eprintln!("  refused: {}", r);
    }
    assert!(diffs.is_empty(), "the executors differ\n{}", diffs.join("\n"));
    for r in &raised {
        eprintln!("  both raise: {}", r);
    }
    // the two refusals known: an INSERT .. SELECT from the relation it
    // stores into, and an UPDATE under a cursor over the relation it
    // changes (the engine's cursor is lazy, this one is not). And an
    // INT128-typed product that fits BIGINT, past 2^53, assigned to a
    // DOUBLE (the value does not say its type), and a number longer than the
    // text it is assigned to (the engine's string truncation). A new one
    // is a regression
    assert_eq!(refused.len(), 4, "{:?}", refused);
    // and the writes that break a constraint leave BOTH with the engine's
    // error, word for word: a duplicate primary key stored, a NULL for
    // the key, an UPDATE colliding on its way, a duplicate in a unique
    // index of two segments, a duplicate CHAR under a named constraint;
    // a child stored or moved under no parent, a parent with children
    // erased or re-keyed; a CHECK not met by a store, by a change, and
    // by what the user's BEFORE trigger made of the record; a record a
    // key that does not act holds, two cascades down (the triggers the
    // error left named after it)
    // named after it); a child whose default is the parent going; a
    // NULL given where the default would have done; five strings that
    // are no date, no time, or a date with a time
    // ...and seven of keys of two segments, four of a tree's; a double
    // divided by zero; and eight CASTs their target cannot hold
    // ...and five of arithmetic with no handler around
    // ...and five of an INT128 value its target cannot hold
    // ...and ten CASTs of P_CAST_WIDE
    // ...and two products past INT128 itself
    assert_eq!(raised.len(), 67, "{:?}", raised);
    assert_eq!(raised.iter().filter(|r| r.starts_with("P_CAST_WIDE[") && r.contains("-Integer overflow.")).count(), 6);
    assert_eq!(raised.iter().filter(|r| r.starts_with("P_CAST_WIDE[") && r.ends_with("-numeric value is out of range")).count(), 4);
    assert_eq!(raised.iter().filter(|r| r.starts_with("P_ARITH_ERR[")).count(), 6);
    assert_eq!(raised.iter().filter(|r| r.contains("truncation -Integer overflow.")).count(), 13, "{:?}", raised);
    assert_eq!(raised.iter().filter(|r| r.starts_with("P_CAST_OVF[") && r.ends_with("-numeric value is out of range")).count(), 8);
    assert_eq!(raised.iter().filter(|r| r.starts_with("P_TM[") && r.contains("conversion error from string")).count(), 5);
    assert_eq!(raised.iter().filter(|r| r.contains("\"AH_G\"") && r.ends_with("-At trigger \"PUBLIC\".\"CHECK_7\"\nAt trigger \"PUBLIC\".\"CHECK_6\"")).count(), 2, "{:?}", raised);
    assert_eq!(raised.iter().filter(|r| r.contains("Operation violates CHECK constraint")).count(), 6);
    assert_eq!(raised.iter().filter(|r| r.contains("Foreign key reference target does not exist")).count(), 5);
    assert_eq!(raised.iter().filter(|r| r.contains("Foreign key references are present")).count(), 14);
    assert!(compiled >= 20 && same_bytes >= 15 && compiled_runs >= 38, "{} compiled, {} byte-exact, {} runs", compiled, same_bytes, compiled_runs);
    assert!(refused.iter().all(|r| r.starts_with("P_X_SELF[") || r.starts_with("P_X_CURSELF[") || r.starts_with("P_WIDE_DBL[") || r.starts_with("P_NUM_TEXT[")), "{:?}", refused);
    assert!(requests >= 270 && messages >= 5430);
    // the writing requests ran, against the overlay: every change they
    // made came back in the list (P_W_DEL alone erases 50 + 200 + 0 rows)
    let changes = CHANGES.with(|c| c.get());
    eprintln!("  the writing requests made {} changes, none of them in the file", changes);
    assert!(changes >= 300, "{} changes", changes);
    // a request the engine refuses is the snippet's error with its text
    assert!(cxx::call_text("live.request", &[&db, "05020400FF4C"]).is_err());
    let _ = std::fs::remove_file(&db);
}

/// THE ENGINE READS WHAT RUST WROTE. One procedure - UPDATEs, DELETEs and
/// INSERTs over a table - runs twice from the same starting file: the
/// engine executes it and commits; `fire_crab_exe` executes its BLR
/// against an overlay and `apply_changes` writes the change list into
/// the other copy through `ods::dml`. The engine then reads both files,
/// and the table must be the same in each - and the Rust-written file
/// must pass the engine's own validation of every page it holds.
#[test]
fn the_engine_reads_the_changes_rust_applied() {
    if !cxx::available() {
        eprintln!("skipped: no engine on this box");
        return;
    }
    let base = std::env::temp_dir().join(format!("fc-cxx-apply-{}", std::process::id()));
    let path = |tag: &str| format!("{}-{}.fdb", base.to_string_lossy(), tag);
    let (seed, by_engine, by_rust) = (path("seed"), path("engine"), path("rust"));
    for p in [&seed, &by_engine, &by_rust] {
        let _ = std::fs::remove_file(p);
    }
    let Ok(eng) = cxx::Engine::create(&seed) else {
        eprintln!("skipped: the embedded engine did not create {}", seed);
        return;
    };
    eng.exec("CREATE TABLE W (ID INTEGER, K INTEGER, S VARCHAR(20), N NUMERIC(9,2), D DATE, F DOUBLE PRECISION, C CHAR(6), B BOOLEAN, BI BIGINT)").unwrap();
    eng.exec(
        "EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 600) DO BEGIN \
         INSERT INTO W VALUES (:I, IIF(MOD(:I, 11) = 0, NULL, MOD(:I * 7919, 50)), 'w' || MOD(:I, 31), :I * 0.75, \
         DATEADD(:I DAY TO DATE '2024-01-01'), :I / 8.0e0, 'c' || MOD(:I, 7), MOD(:I, 3) = 0, :I * 3000000000); \
         I = I + 1; END END",
    )
    .unwrap();
    let procs: Vec<(&str, &str, Vec<&str>)> = vec![
        ("P_A", "(A INTEGER) AS BEGIN UPDATE W SET K = K + 1000, S = S || '!', F = F * 2, B = NOT B WHERE MOD(ID, :A) = 0; DELETE FROM W WHERE K IS NULL; UPDATE W SET N = N / 3, D = DATE '2030-02-28', C = 'zz', BI = BI - 1 WHERE ID BETWEEN 100 AND 250; DELETE FROM W WHERE ID > 550; END", vec!["3"]),
        ("P_B", "(A INTEGER) AS DECLARE I INTEGER = 0; BEGIN WHILE (I < :A) DO BEGIN INSERT INTO W (ID, K, S, N, D, F, C, B, BI) VALUES (1000 + :I, :I, 'new ' || :I, :I * 1.5, DATE '2025-06-30', :I / 4.0e0, 'n', TRUE, :I * 5000000000); INSERT INTO W (ID, S) VALUES (2000 + :I, NULL); I = I + 1; END UPDATE W SET K = -1 WHERE ID < 5; END", vec!["120"]),
        ("P_C", "AS BEGIN UPDATE W SET K = 7 WHERE ID <= 50; UPDATE W SET S = 'twice' WHERE ID <= 40; DELETE FROM W WHERE ID <= 20; END", vec![]),
    ];
    for (name, body, _) in &procs {
        eng.exec(&format!("CREATE PROCEDURE {} {}", name, body)).unwrap();
    }
    drop(eng);
    std::fs::copy(&seed, &by_engine).unwrap();
    std::fs::copy(&seed, &by_rust).unwrap();

    // the engine's run, committed statement by statement
    let eng = cxx::Engine::attach(&by_engine).unwrap();
    for (name, _, args) in &procs {
        eng.exec(&format!("EXECUTE PROCEDURE {}{}", name, if args.is_empty() { String::new() } else { format!("({})", args.join(", ")) })).unwrap();
    }
    drop(eng);

    // fire-crab's: each request against the file as the one before left it
    let mut applied = 0usize;
    for (name, _, args) in &procs {
        let (mut img, ps) = image(&by_rust);
        let blr = fire_crab_exe::procedure_blr(&img, ps, name).unwrap();
        let request = fire_crab_exe::parse_writing(&blr).unwrap_or_else(|e| panic!("{}: {}", name, e));
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let (_, changes) = fire_crab_exe::execute_writing(&img, ps, &request, &args).unwrap_or_else(|e| panic!("{}: {}", name, e));
        applied += changes.len();
        let tx = fire_crab_exe::apply_changes(&mut img, ps, &changes).unwrap_or_else(|e| panic!("{}: {}", name, e));
        assert!(tx > 0, "{}: no transaction for {} changes", name, changes.len());
        std::fs::write(&by_rust, img.to_bytes()).unwrap();
    }

    let read = |db: &str, sql: &str| cxx::Engine::attach(db).unwrap().query(sql).unwrap_or_else(|e| panic!("{}: {}", db, e)).lines();
    let all = "SELECT ID, K, S, N, D, F, C, B, BI FROM W ORDER BY ID";
    let (theirs, ours) = (read(&by_engine, all), read(&by_rust, all));
    let at = theirs.iter().zip(ours.iter()).position(|(a, b)| a != b);
    assert!(theirs == ours, "{} rows from the engine's file, {} from rust's; first difference {:?}: {:?} / {:?}", theirs.len(), ours.len(), at, at.map(|i| &theirs[i]), at.map(|i| &ours[i]));
    let sums = "SELECT COUNT(*), COUNT(K), SUM(K), SUM(N), SUM(BI), MIN(S), MAX(S) FROM W";
    assert_eq!(read(&by_engine, sums), read(&by_rust, sums));
    // the order the records lie in: a new record takes the first page
    // with room in both writers
    let lie = "SELECT ID FROM W";
    let same_order = read(&by_engine, lie) == read(&by_rust, lie);
    eprintln!("the_engine_reads_the_changes_rust_applied: {} changes applied, {} rows read back alike; natural order {}", applied, ours.len(), if same_order { "alike" } else { "DIFFERS" });
    assert!(applied >= 600 && ours.len() >= 500);
    // ...and the Rust-written file is sound to the engine's validation
    if let Ok(out) = std::process::Command::new("gfix").args(["-v", "-full", &by_rust]).env("ISC_USER", "SYSDBA").output() {
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success() && text.trim().is_empty(), "gfix -v -full: {}", text);
        eprintln!("  gfix -v -full: clean");
    } else {
        eprintln!("  gfix not on PATH: validation skipped");
    }
    for p in [&seed, &by_engine, &by_rust] {
        let _ = std::fs::remove_file(p);
    }
}

/// A REQUEST'S WORK UNDER A TRANSACTION OF THE CALLER'S. The same
/// procedure - updates, deletes, inserts, a block undone, over a table
/// with a plain and a unique index - is written by
/// `apply_writing_under` into three copies, under a transaction this
/// test began and then left ACTIVE (a writer that died), made DEAD (a
/// rollback), or COMMITTED. The engine reads each: the first two must
/// show the table as it was - the versions are nobody's, and the engine
/// backs them out - and the third what the engine's own run of the
/// procedure left. All three pass its validation.
#[test]
fn a_request_written_under_a_transaction_of_the_callers() {
    if !cxx::available() {
        eprintln!("skipped: no engine on this box");
        return;
    }
    let base = std::env::temp_dir().join(format!("fc-cxx-under-{}", std::process::id()));
    let path = |tag: &str| format!("{}-{}.fdb", base.to_string_lossy(), tag);
    let (seed, by_engine) = (path("seed"), path("engine"));
    let copies = [("active", None), ("dead", Some(ods::tip::TxState::Dead)), ("committed", Some(ods::tip::TxState::Committed))];
    for p in [seed.clone(), by_engine.clone()].iter().chain(copies.iter().map(|(t, _)| path(t)).collect::<Vec<_>>().iter()) {
        let _ = std::fs::remove_file(p);
    }
    let Ok(eng) = cxx::Engine::create(&seed) else {
        eprintln!("skipped: the embedded engine did not create {}", seed);
        return;
    };
    eng.exec("CREATE TABLE W (ID INTEGER, K INTEGER, S VARCHAR(40))").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 400) DO BEGIN INSERT INTO W VALUES (:I, MOD(:I * 7919, 50), RPAD('w', MOD(:I, 30) + 1, 'w')); I = I + 1; END END").unwrap();
    eng.exec("CREATE INDEX W_K ON W (K)").unwrap();
    eng.exec("CREATE UNIQUE INDEX W_ID ON W (ID)").unwrap();
    eng.exec(
        "CREATE PROCEDURE P_W (A INTEGER) AS DECLARE I INTEGER = 0; DECLARE L INTEGER; BEGIN \
         UPDATE W SET K = K + 100, S = S || 'grown longer' WHERE MOD(ID, :A) = 0; \
         DELETE FROM W WHERE K < 5; \
         WHILE (I < 40) DO BEGIN INSERT INTO W VALUES (1000 + :I, :I, 'new'); I = I + 1; END \
         BEGIN BEGIN UPDATE W SET K = -1 WHERE ID BETWEEN 100 AND 160; INSERT INTO W VALUES (5000, 1, 'gone'); L = 1 / (:A - :A); \
         WHEN ANY DO L = 1 / (:A - :A); END WHEN ANY DO L = 0; END \
         UPDATE W SET S = 'last' WHERE ID > 1030; END",
    )
    .unwrap();
    drop(eng);
    std::fs::copy(&seed, &by_engine).unwrap();
    cxx::Engine::attach(&by_engine).unwrap().exec("EXECUTE PROCEDURE P_W(3)").unwrap();

    let read = |db: &str, sql: &str| cxx::Engine::attach(db).unwrap().query(sql).unwrap_or_else(|e| panic!("{}: {}", db, e)).lines();
    let all = "SELECT ID, K, S FROM W ORDER BY ID";
    // by the index too: a key the request moved, a key it brought in
    let by_key = "SELECT COUNT(*), MIN(ID), MAX(ID) FROM W WHERE K BETWEEN 100 AND 200 UNION ALL SELECT COUNT(*), MIN(ID), MAX(ID) FROM W WHERE K = -1 UNION ALL SELECT COUNT(*), MIN(K), MAX(K) FROM W WHERE ID >= 1000";
    let (before, before_keys) = (read(&seed, all), read(&seed, by_key));
    let (after, after_keys) = (read(&by_engine, all), read(&by_engine, by_key));
    assert!(before != after && before_keys != after_keys);

    for (tag, state) in copies {
        let db = path(tag);
        std::fs::copy(&seed, &db).unwrap();
        let (mut img, ps) = image(&db);
        let blr = fire_crab_exe::procedure_blr(&img, ps, "P_W").unwrap();
        let request = fire_crab_exe::parse_writing(&blr).unwrap();
        let written = fire_crab_exe::execute_writing_whole(&img, ps, &request, &["3".to_string()]).unwrap_or_else(|e| panic!("{}: {}", tag, e));
        let page_ops = written.pages.as_ref().expect("the page work was not followed").len();
        assert!(page_ops > written.changes.len(), "nothing was undone");
        // the caller's transaction: begun active, as a writer's is
        let tx = ods::dml::begin_active_tx(&mut img, ps).unwrap();
        fire_crab_exe::apply_writing_under(&mut img, ps, &written, u32::try_from(tx).unwrap()).unwrap_or_else(|e| panic!("{}: {}", tag, e));
        if let Some(state) = state {
            ods::dml::set_tx_state(&mut img, ps, tx, state).unwrap();
        }
        std::fs::write(&db, img.to_bytes()).unwrap();

        let (expect, expect_keys) = if tag == "committed" { (&after, &after_keys) } else { (&before, &before_keys) };
        let got = read(&db, all);
        let at = expect.iter().zip(got.iter()).position(|(a, b)| a != b);
        assert!(*expect == got, "{}: {} rows expected, {} read; first difference {:?}: {:?} / {:?}", tag, expect.len(), got.len(), at, at.map(|i| &expect[i]), at.map(|i| &got[i]));
        assert_eq!(*expect_keys, read(&db, by_key), "{}: by the index", tag);
        let out = std::process::Command::new("gfix").args(["-v", "-full", &db]).env("ISC_USER", "SYSDBA").output().expect("gfix");
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success() && text.trim().is_empty(), "{}: gfix -v -full: {}", tag, text);
        // ...and read again after the validation (and whatever it collected)
        assert_eq!(*expect, read(&db, all), "{}: after the validation", tag);
        eprintln!("a_request_written_under_a_transaction_of_the_callers: {} - transaction {}, {} page operations for {} changes, {} rows read as {}, gfix clean", tag, tx, page_ops, written.changes.len(), got.len(), if tag == "committed" { "the engine's own run left them" } else { "before the request" });
    }
    for p in [seed, by_engine].iter().chain(copies.iter().map(|(t, _)| path(t)).collect::<Vec<_>>().iter()) {
        let _ = std::fs::remove_file(p);
    }
}

/// How a relation lies in a file: its pointer pages (slots, per-slot
/// bits, `ppg_min_space`), each data page (flags, every line's offset and
/// length, the record behind it without its transaction number), and the
/// page inventory's marks.
fn layout(path: &str, rel: u16) -> Vec<String> {
    let (img, ps) = image(path);
    let (u16_at, u32_at) = (|p: &[u8], a: usize| u16::from_le_bytes([p[a], p[a + 1]]), |p: &[u8], a: usize| u32::from_le_bytes([p[a], p[a + 1], p[a + 2], p[a + 3]]));
    let cap = ods::format::data_pages_per_pp(ps) as usize;
    let mut out = Vec::new();
    let mut pps: Vec<(u32, u32)> = img.pages().enumerate().filter(|(_, p)| p[0] == 4 && u16_at(p, 26) == rel).map(|(i, p)| (u32_at(p, 16), i as u32)).collect();
    pps.sort();
    for (seq, n) in pps {
        let p = img.page(n).unwrap();
        let count = u16_at(p, 24) as usize;
        out.push(format!("pp {} page {} flags {} count {} min_space {} next {}", seq, n, p[1], count, u16_at(p, 28), u32_at(p, 20)));
        for s in 0..count {
            let dp = u32_at(p, 32 + s * 4);
            out.push(format!(" slot {} -> {} bits {:#04x}", s, dp, p[32 + cap * 4 + s]));
            let Some(d) = img.page(dp).filter(|_| dp != 0) else { continue };
            let lines = u16_at(d, 22) as usize;
            out.push(format!("  dp {} type {} flags {:#04x} seq {} lines {}", dp, d[0], d[1], u32_at(d, 16), lines));
            for l in 0..lines {
                let (off, len) = (u16_at(d, 24 + l * 4) as usize, u16_at(d, 26 + l * 4) as usize);
                let body: String = if off == 0 { String::new() } else { d[off + 4..off + len].iter().map(|b| format!("{:02x}", b)).collect() };
                out.push(format!("   line {} at {} len {} {}", l, off, len, body));
                // a record in pieces: every piece it continues in, to the end
                let (mut page, mut at) = (d, off);
                while off != 0 && u16_at(page, at + 10) & 8 != 0 {
                    let (fp, fl) = (u32_at(page, at + 16), u16_at(page, at + 20) as usize);
                    let Some(f) = img.page(fp) else { break };
                    let (fo, fn_) = (u16_at(f, 24 + fl * 4) as usize, u16_at(f, 26 + fl * 4) as usize);
                    let bytes: String = f[fo + 4..fo + fn_].iter().map(|b| format!("{:02x}", b)).collect();
                    out.push(format!("    piece on {} flags {:#04x} line {} at {} len {} {}", fp, f[1], fl, fo, fn_, bytes));
                    (page, at) = (f, fo);
                }
            }
        }
    }
    let pip = img.page(1).unwrap();
    out.push(format!("pip min {} extent {} used {}", u32_at(pip, 16), u32_at(pip, 20), u32_at(pip, 24)));
    out
}

/// WHAT A SWEEP LEAVES. The engine makes garbage in a table - old
/// versions behind changed records, stubs of deleted ones - in
/// transactions of its own; the file is copied, `gfix -sweep` runs over
/// one copy and `ods::gc::sweep` over the other, and the relation must
/// lie the same in both: the same lines given up, the same pages gone
/// from the pointer page and back in the inventory.
#[test]
fn a_sweep_leaves_what_the_engines_sweep_leaves() {
    if !cxx::available() {
        eprintln!("skipped: no engine on this box");
        return;
    }
    let base = std::env::temp_dir().join(format!("fc-cxx-sweep-{}", std::process::id()));
    let path = |tag: &str| format!("{}-{}.fdb", base.to_string_lossy(), tag);
    let cases: Vec<(&str, Vec<&str>)> = vec![
        ("every row changed once", vec!["UPDATE W SET K = K + 1"]),
        ("a third deleted", vec!["DELETE FROM W WHERE MOD(ID, 3) = 0"]),
        ("changed, then changed again", vec!["UPDATE W SET K = K + 1", "UPDATE W SET S = S || 'more' WHERE MOD(ID, 2) = 0"]),
        ("changed, then some deleted", vec!["UPDATE W SET S = S || 'grown by this'", "DELETE FROM W WHERE MOD(ID, 4) = 0"]),
        ("all deleted", vec!["DELETE FROM W"]),
        ("the first pages emptied", vec!["DELETE FROM W WHERE ID <= 350"]),
        ("every row grown", vec!["UPDATE W SET S = S || RPAD('g', 50, 'g')"]),
        ("an insert rolled back", vec!["ROLLED BACK: INSERT INTO W (ID, K, S) SELECT ID + 1000, K, S FROM W WHERE ID <= 200"]),
        ("an update rolled back", vec!["ROLLED BACK: UPDATE W SET K = K + 1"]),
        ("a delete rolled back", vec!["ROLLED BACK: DELETE FROM W WHERE MOD(ID, 3) = 0"]),
        ("a growing update rolled back", vec!["ROLLED BACK: UPDATE W SET S = S || RPAD('g', 50, 'g')"]),
        ("changed, then a change rolled back", vec!["UPDATE W SET K = K + 1", "ROLLED BACK: UPDATE W SET S = S || 'x' WHERE MOD(ID, 2) = 0"]),
    ];
    // a transaction that leaves its versions behind when it rolls back
    // (NO AUTO UNDO: the rollback only marks it dead), through isql
    let rolled_back = |db: &str, sql: &str| {
        use std::io::Write;
        let mut child = std::process::Command::new("isql").args(["-q", "-user", "SYSDBA", db]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().expect("isql");
        child.stdin.take().unwrap().write_all(format!("COMMIT;\nSET TRANSACTION NO AUTO UNDO;\n{};\nROLLBACK;\n", sql).as_bytes()).unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success() && out.stderr.is_empty(), "isql: {}", String::from_utf8_lossy(&out.stderr));
    };
    let mut alike = 0;
    let (mut left_by_engine, mut left_by_rust) = (0usize, 0usize);
    let runs: Vec<(String, &Vec<&str>, bool)> = cases.iter().map(|(n, g)| (n.to_string(), g, false)).chain(cases.iter().map(|(n, g)| (format!("{}, indexed", n), g, true))).collect();
    for (name, garbage, indexed) in &runs {
        let (name, indexed) = (name.as_str(), *indexed);
        let (seed, by_engine, by_rust) = (path("seed"), path("engine"), path("rust"));
        for p in [&seed, &by_engine, &by_rust] {
            let _ = std::fs::remove_file(p);
        }
        let Ok(eng) = cxx::Engine::create(&seed) else {
            eprintln!("skipped: the embedded engine did not create {}", seed);
            return;
        };
        eng.exec("CREATE TABLE W (ID INTEGER, K INTEGER, S VARCHAR(200))").unwrap();
        eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 700) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 150), 'y')); I = I + 1; END END").unwrap();
        let rel: u16 = eng.query("SELECT RDB$RELATION_ID FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = 'W'").unwrap().lines()[0].trim().parse().unwrap();
        if indexed {
            eng.exec("CREATE UNIQUE INDEX W_ID ON W (ID)").unwrap();
            eng.exec("CREATE INDEX W_K ON W (K)").unwrap();
            eng.exec("CREATE DESCENDING INDEX W_S ON W (S)").unwrap();
        }
        let mut eng = Some(eng);
        for g in garbage.iter() {
            match g.strip_prefix("ROLLED BACK: ") {
                Some(sql) => {
                    eng = None; // the file is isql's now
                    rolled_back(&seed, sql);
                }
                None => eng.as_ref().expect("the engine's statements come first").exec(g).unwrap(),
            }
        }
        drop(eng);
        std::fs::copy(&seed, &by_engine).unwrap();
        std::fs::copy(&seed, &by_rust).unwrap();
        let before = layout(&seed, rel).len();

        let out = std::process::Command::new("gfix").args(["-sweep", &by_engine]).env("ISC_USER", "SYSDBA").output().expect("gfix");
        assert!(out.status.success(), "gfix -sweep: {}", String::from_utf8_lossy(&out.stderr));
        let (mut img, ps) = image(&by_rust);
        let swept = ods::gc::sweep(&mut img, ps, &|_| false).unwrap_or_else(|e| panic!("{}: {}", name, e));
        eprintln!("  {}: rust's sweep: {:?}", name, swept);
        std::fs::write(&by_rust, img.to_bytes()).unwrap();

        if std::env::var("FC_LAYOUT_DUMP").is_ok() {
            let counters = |db: &str| {
                let (img, _) = image(db);
                let h = img.page(0).unwrap();
                let q = |a: usize| u64::from_le_bytes(h[a..a + 8].try_into().unwrap());
                format!("next {} oldest {} active {} snapshot {}", q(40), q(48), q(56), q(64))
            };
            let (img, _) = image(&seed);
            let mut txs: Vec<u32> = img.pages().filter(|p| p[0] == 5 && u16::from_le_bytes([p[20], p[21]]) == rel).flat_map(|p| (0..u16::from_le_bytes([p[22], p[23]]) as usize).filter_map(|l| { let o = u16::from_le_bytes([p[24 + l * 4], p[25 + l * 4]]) as usize; (o != 0).then(|| u32::from_le_bytes(p[o..o + 4].try_into().unwrap())) }).collect::<Vec<_>>()).collect();
            txs.sort_unstable();
            txs.dedup();
            let behind = |db: &str| {
                let (img, _) = image(db);
                let n: usize = img.pages().filter(|p| p[0] == 5 && u16::from_le_bytes([p[20], p[21]]) == rel).map(|p| (0..u16::from_le_bytes([p[22], p[23]]) as usize).filter(|l| { let o = u16::from_le_bytes([p[24 + l * 4], p[25 + l * 4]]) as usize; o != 0 && u32::from_le_bytes(p[o + 4..o + 8].try_into().unwrap()) != 0 }).count()).sum();
                n
            };
            eprintln!("  {}: seed: {}; the engine's swept: {}; rust's: {}; record transactions {:?}; versions with one behind: {} before, {} engine, {} rust", name, counters(&seed), counters(&by_engine), counters(&by_rust), txs, behind(&seed), behind(&by_engine), behind(&by_rust));
        }
        let (theirs, ours) = (layout(&by_engine, rel), layout(&by_rust, rel));
        let at = theirs.iter().zip(ours.iter()).position(|(a, b)| a != b);
        let same = theirs == ours;
        eprintln!("  {}: {} lines of layout before, {} after the engine's sweep, {} after rust's - {}", name, before, theirs.len(), ours.len(), if same { "the same".to_string() } else { format!("DIFFERENT at {:?}", at) });
        if !same {
            if let Ok(dir) = std::env::var("FC_LAYOUT_DUMP") {
                let tag: String = name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
                let _ = std::fs::write(format!("{}/sweep_{}.engine", dir, tag), theirs.join("\n"));
                let _ = std::fs::write(format!("{}/sweep_{}.rust", dir, tag), ours.join("\n"));
            }
            if let Some(i) = at {
                for j in i.saturating_sub(2)..(i + 4).min(theirs.len()).min(ours.len()) {
                    eprintln!("    engine: {}\n    rust:   {}", &theirs[j][..theirs[j].len().min(110)], &ours[j][..ours[j].len().min(110)]);
                }
            }
        }
        alike += same as usize;
        if indexed {
            // THE INDEX ENTRIES of the versions collected go with them
            // (`IDX_garbage_collect`): the keys no version left still
            // has, the same in both files
            let (a, pa) = image(&by_engine);
            let (b, pb) = image(&by_rust);
            for id in 0..3u8 {
                let (x, y) = (ods::btr::walk_index_leaves(&a, pa, rel, id).expect("the engine's index"), ods::btr::walk_index_leaves(&b, pb, rel, id).expect("rust's index"));
                let d = x.iter().zip(y.iter()).position(|(p, q)| p != q);
                assert!(x == y, "{}: index {} holds {} entries in the engine's file, {} in rust's; first difference at {:?}: {:?} / {:?}", name, id, x.len(), y.len(), d, d.map(|i| &x[i]), d.map(|i| &y[i]));
                left_by_engine += x.len();
                left_by_rust += y.len();
            }
            for by in ["ID", "K", "S"] {
                let read = |db: &str| cxx::Engine::attach(db).unwrap().query(&format!("SELECT ID, K, S FROM W ORDER BY {}", by)).unwrap().lines();
                assert_eq!(read(&by_engine), read(&by_rust), "{}: the rows by {}", name, by);
            }
            let found = |db: &str| cxx::Engine::attach(db).unwrap().query("SELECT COUNT(*) FROM W WHERE ID BETWEEN 100 AND 400 UNION ALL SELECT COUNT(*) FROM W WHERE K = 101 UNION ALL SELECT COUNT(*) FROM W WHERE S STARTING WITH 'xy'").unwrap().lines();
            assert_eq!(found(&by_engine), found(&by_rust), "{}: what the indexes find", name);
        }
        let read = |db: &str| cxx::Engine::attach(db).unwrap().query("SELECT ID, K, S FROM W").unwrap().lines();
        assert_eq!(read(&by_engine), read(&by_rust), "{}: the rows", name);
        let out = std::process::Command::new("gfix").args(["-v", "-full", &by_rust]).env("ISC_USER", "SYSDBA").output().expect("gfix");
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        assert!(out.status.success() && text.trim().is_empty(), "{}: gfix -v -full: {}", name, text);
        for p in [&seed, &by_engine, &by_rust] {
            let _ = std::fs::remove_file(p);
        }
    }
    eprintln!("a_sweep_leaves_what_the_engines_sweep_leaves: {} of {} lie the same; index entries left: {} by the engine, {} by rust", alike, runs.len(), left_by_engine, left_by_rust);
    assert_eq!(alike, runs.len());
}

/// A FOREIGN KEY'S INDEX, WRITTEN. A parent and a child; one procedure
/// stores, moves and erases children and parents the ways the key allows,
/// through the engine and through `fire_crab_exe` + `apply_changes` from
/// the same file. Both relations must then lie the same, the primary
/// key's index and the foreign key's hold the same entries, and the
/// engine's validation finds nothing wrong with the file Rust wrote.
#[test]
fn a_foreign_keys_index_is_written_as_the_engine_writes_it() {
    if !cxx::available() {
        eprintln!("skipped: no engine on this box");
        return;
    }
    let base = std::env::temp_dir().join(format!("fc-cxx-fk-{}", std::process::id()));
    let path = |tag: &str| format!("{}-{}.fdb", base.to_string_lossy(), tag);
    let (seed, by_engine, by_rust) = (path("seed"), path("engine"), path("rust"));
    for p in [&seed, &by_engine, &by_rust] {
        let _ = std::fs::remove_file(p);
    }
    let Ok(eng) = cxx::Engine::create(&seed) else {
        eprintln!("skipped: the embedded engine did not create {}", seed);
        return;
    };
    eng.exec("CREATE TABLE FP (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER)").unwrap();
    eng.exec("CREATE TABLE FC (X INTEGER, P INTEGER, CONSTRAINT FC_P FOREIGN KEY (P) REFERENCES FP)").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 400) DO BEGIN INSERT INTO FP VALUES (:I, :I * 10); I = I + 1; END END").unwrap();
    eng.exec("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 900) DO BEGIN INSERT INTO FC VALUES (:I, IIF(MOD(:I, 7) = 0, NULL, MOD(:I * 31, 200) + 1)); I = I + 1; END END").unwrap();
    eng.exec(
        "CREATE PROCEDURE P_F (A INTEGER) AS DECLARE I INTEGER = 0; BEGIN \
         WHILE (I < :A) DO BEGIN INSERT INTO FP (ID, V) VALUES (1000 + :I, :I); INSERT INTO FC (X, P) VALUES (5000 + :I, 1000 + :I); INSERT INTO FC (X, P) VALUES (6000 + :I, MOD(:I, 400) + 1); I = I + 1; END \
         UPDATE FC SET P = P + 200 WHERE P <= 100; \
         UPDATE FC SET P = NULL WHERE MOD(X, 11) = 0; \
         DELETE FROM FC WHERE P BETWEEN 301 AND 350; \
         DELETE FROM FP WHERE ID BETWEEN 301 AND 350; \
         DELETE FROM FC WHERE P > 1000 + :A / 2; \
         UPDATE FP SET ID = ID + 10000 WHERE ID > 1000 + :A / 2; \
         END",
    )
    .unwrap();
    let rel_of = |t: &str| -> u16 {
        eng.query(&format!("SELECT RDB$RELATION_ID FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = '{}'", t)).unwrap().lines()[0].trim().parse().unwrap()
    };
    let (fp, fc) = (rel_of("FP"), rel_of("FC"));
    drop(eng);
    std::fs::copy(&seed, &by_engine).unwrap();
    std::fs::copy(&seed, &by_rust).unwrap();
    let n = "300";
    cxx::Engine::attach(&by_engine).unwrap().exec(&format!("EXECUTE PROCEDURE P_F({})", n)).unwrap();

    let (mut img, ps) = image(&by_rust);
    let blr = fire_crab_exe::procedure_blr(&img, ps, "P_F").unwrap();
    let request = fire_crab_exe::parse_writing(&blr).unwrap();
    let (_, changes) = fire_crab_exe::execute_writing(&img, ps, &request, &[n.to_string()]).unwrap();
    fire_crab_exe::apply_changes(&mut img, ps, &changes).unwrap();
    std::fs::write(&by_rust, img.to_bytes()).unwrap();

    let (a, pa) = image(&by_engine);
    let (b, pb) = image(&by_rust);
    let mut entries = 0;
    for (what, rel) in [("the primary key's", fp), ("the foreign key's", fc)] {
        let (x, y) = (ods::btr::walk_index_leaves(&a, pa, rel, 0).expect("the engine's index"), ods::btr::walk_index_leaves(&b, pb, rel, 0).expect("rust's index"));
        let d = x.iter().zip(y.iter()).position(|(p, q)| p != q);
        assert!(x == y, "{} index holds {} entries in the engine's file, {} in rust's; first difference at {:?}: {:?} / {:?}", what, x.len(), y.len(), d, d.map(|i| &x[i]), d.map(|i| &y[i]));
        entries += y.len();
    }
    // the rows, as the engine reads each file - in its natural order
    for q in ["SELECT X, P FROM FC", "SELECT ID, V FROM FP", "SELECT COUNT(*) FROM FC C JOIN FP P ON P.ID = C.P"] {
        let read = |db: &str| cxx::Engine::attach(db).unwrap().query(q).unwrap().lines();
        assert_eq!(read(&by_engine), read(&by_rust), "{}", q);
    }
    let out = std::process::Command::new("gfix").args(["-v", "-full", &by_rust]).env("ISC_USER", "SYSDBA").output().expect("gfix");
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && text.trim().is_empty(), "gfix -v -full: {}", text);
    eprintln!("a_foreign_keys_index_is_written_as_the_engine_writes_it: {} changes, {} index entries alike, the rows read alike in natural order; gfix -v -full: clean", changes.len(), entries);
    assert!(changes.len() >= 1000 && entries >= 1500, "{} changes, {} entries", changes.len(), entries);
    for p in [&seed, &by_engine, &by_rust] {
        let _ = std::fs::remove_file(p);
    }
}

/// WHERE A RECORD GOES. `ods::dpm` is dpm.epp's store and update paths
/// converted; here each of several workloads of INSERTs, UPDATEs and
/// DELETEs runs from one starting file
/// through the engine and through `fire_crab_exe` + `apply_writing` (the
/// request's page work replayed in order, what was undone with it), and
/// the relation must then LIE the same in both files: the same data pages
/// in the same pointer slots with the same bits, every record on the same
/// line at the same offset with the same compressed bytes.
#[test]
fn a_new_record_goes_where_the_engine_puts_it() {
    if !cxx::available() {
        eprintln!("skipped: no engine on this box");
        return;
    }
    let base = std::env::temp_dir().join(format!("fc-cxx-place-{}", std::process::id()));
    let path = |tag: &str| format!("{}-{}.fdb", base.to_string_lossy(), tag);
    // (name, rows the engine seeds, what it then deletes and lets go, the inserting procedure, its argument)
    let wide = "INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y'));";
    let cases: Vec<(&str, u32, &str, String, &str)> = vec![
        ("empty table", 0, "", format!("{}", wide), "700"),
        ("after 300 rows", 300, "", format!("{}", wide), "900"),
        ("narrow rows", 50, "", "INSERT INTO W (ID) VALUES (:I);".to_string(), "5000"),
        ("holes swept", 400, "DELETE FROM W WHERE MOD(ID, 3) = 0", format!("{}", wide), "600"),
        ("pages emptied", 600, "DELETE FROM W WHERE ID BETWEEN 100 AND 450", format!("{}", wide), "800"),
    ];
    let looped = |stmt: &str| format!("DECLARE I INTEGER = 10001; BEGIN WHILE (I <= 10000 + :A) DO BEGIN {} I = I + 1; END END", stmt);
    let mut cases: Vec<(&str, u32, &str, String, &str)> = cases.into_iter().map(|(n, s, d, i, a)| (n, s, d, looped(&i), a)).collect();
    // the old version of a changed or an erased record goes behind it
    cases.extend([
        ("update, short differences", 500, "", "BEGIN UPDATE W SET K = K + :A; END".to_string(), "7"),
        ("update, every row longer", 500, "", "BEGIN UPDATE W SET S = S || 'longer by this much' WHERE CHAR_LENGTH(S) < 150; END".to_string(), "0"),
        ("update, rows shorter", 500, "", "BEGIN UPDATE W SET S = 'z' WHERE MOD(ID, :A) = 0; END".to_string(), "2"),
        ("delete a third", 500, "", "BEGIN DELETE FROM W WHERE MOD(ID, :A) = 0; END".to_string(), "3"),
        ("delete all", 500, "", "BEGIN DELETE FROM W; END".to_string(), "0"),
        // a record longer than a page: its end on pages of its own
        ("long records", 100, "", looped("INSERT INTO W (ID, K, L) VALUES (:I, :I, RPAD(_ASCII '', MOD(:I * 7919, 15000), _ASCII 'abcdefghijklmnopqrstuvwxyz0123456789') || RPAD(_ASCII '', MOD(:I * 613, 15000), _ASCII 'ZYXWVUTSRQPONMLKJIHGFEDCBA'));"), "60"),
        ("long records, squeezable", 100, "", looped("INSERT INTO W (ID, K, L) VALUES (:I, :I, RPAD(RPAD(_ASCII '', MOD(:I * 613, 9000), _ASCII 'abcdefghijklmnopqrstuvwxyz'), 9000 + MOD(:I * 7919, 7000), _ASCII 'x') || RPAD(_ASCII '', MOD(:I * 31, 14000), _ASCII 'q'));"), "60"),
        ("update to long", 300, "", "BEGIN UPDATE W SET L = RPAD(_ASCII '', 9000 + ID * 20, _ASCII '0123456789abcdefghijklmnopqrstuvwxyz') || RPAD(_ASCII '', ID * 40, _ASCII 'k') WHERE MOD(ID, :A) = 0; END".to_string(), "25"),
        // A RECORD WRITTEN TWICE by one transaction: its own version rewritten in place
        ("update twice", 500, "", "BEGIN UPDATE W SET K = K + :A; UPDATE W SET K = K * 2 WHERE MOD(ID, 3) = 0; UPDATE W SET S = S || 'and longer' WHERE MOD(ID, 4) = 0 AND CHAR_LENGTH(S) < 150; END".to_string(), "7"),
        ("update, longer then shorter", 500, "", "BEGIN UPDATE W SET S = S || 'longer by this much' WHERE MOD(ID, :A) = 0 AND CHAR_LENGTH(S) < 150; UPDATE W SET S = 'z' WHERE MOD(ID, 4) = 0; END".to_string(), "2"),
        ("update then delete", 500, "", "BEGIN UPDATE W SET K = K + 1, S = S || 'x' WHERE CHAR_LENGTH(S) < 150; DELETE FROM W WHERE MOD(ID, :A) = 0; END".to_string(), "3"),
        ("insert then update", 300, "", "DECLARE I INTEGER = 10001; BEGIN WHILE (I <= 10000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END UPDATE W SET S = S || 'grown' WHERE ID > 10000 AND MOD(ID, 2) = 0 AND CHAR_LENGTH(S) < 150; UPDATE W SET S = 'cut' WHERE ID > 10000 AND MOD(ID, 5) = 0; END".to_string(), "400"),
        ("insert then delete", 300, "", "DECLARE I INTEGER = 10001; BEGIN WHILE (I <= 10000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END DELETE FROM W WHERE ID > 10000 AND MOD(ID, 3) = 0; INSERT INTO W (ID, K, S) VALUES (20001, 1, 'after'); END".to_string(), "400"),
        ("update then delete then insert", 500, "", format!("DECLARE I INTEGER = 10001; BEGIN UPDATE W SET K = -K WHERE ID < 200; DELETE FROM W WHERE ID > 400; WHILE (I <= 10000 + :A) DO BEGIN {} I = I + 1; END END", wide), "300"),
    ]);
    // WHAT WAS UNDONE leaves its marks: records stored and taken off their pages again, records
    // changed and erased and put back - and the records stored afterwards lie where those marks
    // put them. An error a block handles undoes the statement that failed, alone; a block whose
    // handler fails as well is undone whole (BlockNode::execute)
    cases.extend([
        ("a store undone, statement by statement", 300, "", "DECLARE I INTEGER; DECLARE K INTEGER; BEGIN I = 10001; WHILE (I <= 10100) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END BEGIN BEGIN I = 10101; WHILE (I <= 10400) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END K = 1 / (:A - :A); WHEN ANY DO K = 1 / (:A - :A); END WHEN ANY DO K = 0; END I = 30001; WHILE (I <= 30000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END END".to_string(), "250"),
        ("an update undone half way", 500, "", "DECLARE I INTEGER; DECLARE K INTEGER; BEGIN BEGIN UPDATE W SET K = 1000 / (300 - ID), S = S || :A WHERE CHAR_LENGTH(S) < 150; WHEN ANY DO K = 0; END I = 30001; WHILE (I <= 30000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END END".to_string(), "200"),
        ("a block of changes and erases undone", 500, "", "DECLARE I INTEGER; DECLARE K INTEGER; BEGIN BEGIN BEGIN UPDATE W SET S = S || 'grown by the block' WHERE MOD(ID, 3) = 0 AND CHAR_LENGTH(S) < 150; DELETE FROM W WHERE MOD(ID, 7) = 0; UPDATE W SET S = 'z' WHERE MOD(ID, 4) = 0; K = 1 / (:A - :A); WHEN ANY DO K = 1 / (:A - :A); END WHEN ANY DO K = 0; END I = 30001; WHILE (I <= 30000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END END".to_string(), "300"),
        ("written before, written again, undone", 500, "", "DECLARE I INTEGER; DECLARE K INTEGER; BEGIN UPDATE W SET K = -K, S = S || 'before' WHERE MOD(ID, 5) = 0 AND CHAR_LENGTH(S) < 150; DELETE FROM W WHERE MOD(ID, 11) = 0; I = 10001; WHILE (I <= 10080) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END BEGIN BEGIN UPDATE W SET S = S || 'grown by the block' WHERE MOD(ID, 3) = 0 AND CHAR_LENGTH(S) < 150; DELETE FROM W WHERE MOD(ID, 7) = 0; UPDATE W SET S = 'z' WHERE MOD(ID, 4) = 0; I = 10081; WHILE (I <= 10150) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END DELETE FROM W WHERE ID BETWEEN 10040 AND 10100; K = 1 / (:A - :A); WHEN ANY DO K = 1 / (:A - :A); END WHEN ANY DO K = 0; END I = 30001; WHILE (I <= 30000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END END".to_string(), "300"),
        // THE INDEX COUNTS REFERENCES: a key that goes away and comes back to the one the committed
        // version has is in the index twice (`IndexRefs`)
        ("a key that comes back", 400, "", "BEGIN UPDATE W SET K = K + :A WHERE ID < 100; UPDATE W SET K = K - :A WHERE ID < 50; END".to_string(), "1"),
        ("keys back and forth", 400, "", "BEGIN UPDATE W SET K = K + :A WHERE ID < 100; UPDATE W SET K = K - :A WHERE ID < 50; UPDATE W SET K = K + 7 WHERE ID < 25; UPDATE W SET K = K - 7 WHERE ID BETWEEN 10 AND 80; UPDATE W SET K = K + 7 WHERE ID BETWEEN 60 AND 90; DELETE FROM W WHERE ID BETWEEN 40 AND 45 OR ID BETWEEN 15 AND 18; END".to_string(), "1"),
        ("keys back and forth under a handler", 400, "", "DECLARE I INTEGER; DECLARE J INTEGER; BEGIN BEGIN I = 10001; WHILE (I <= 10060) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END UPDATE W SET K = K + :A WHERE ID < 100 OR ID > 10030; UPDATE W SET K = K - :A WHERE ID < 50 OR ID > 10040; I = 20; WHILE (I <= 70) DO BEGIN UPDATE W SET K = K + 3 WHERE ID = :I; UPDATE W SET K = K - 3 WHERE ID = :I + 1; I = I + 1; END DELETE FROM W WHERE ID BETWEEN 30 AND 35 OR ID > 10055; WHEN ANY DO J = 0; END UPDATE W SET K = K + :A WHERE ID BETWEEN 45 AND 55; END".to_string(), "1"),
        ("keys back and forth, undone", 400, "", "DECLARE I INTEGER; DECLARE J INTEGER; BEGIN UPDATE W SET K = K + :A WHERE ID < 100; BEGIN BEGIN UPDATE W SET K = K - :A WHERE ID < 50; UPDATE W SET K = K + 3 WHERE ID < 30; UPDATE W SET K = K - 3 WHERE ID < 20; DELETE FROM W WHERE ID < 10; I = 10001; WHILE (I <= 10040) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END UPDATE W SET K = K + 1 WHERE ID > 10020; J = 1 / (:A - :A); WHEN ANY DO J = 1 / (:A - :A); END WHEN ANY DO J = 0; END UPDATE W SET K = K - :A WHERE ID BETWEEN 60 AND 70; BEGIN BEGIN UPDATE W SET K = K + :A WHERE ID BETWEEN 65 AND 99; J = 1 / (:A - :A); WHEN ANY DO J = 1 / (:A - :A); END WHEN ANY DO J = 0; END BEGIN UPDATE W SET K = 1000 / (80 - ID) WHERE ID > 50; WHEN ANY DO J = 0; END END".to_string(), "1"),
        // PINNED, a difference in where a BACK VERSION goes: after a backout the engine will not put
        // one on a secondary page that the record's own page has to be written before (`find_space`
        // skips what `CCH_get_related` names - "avoid creating circle in precedence graph") and takes
        // a new page; `ods::dpm` does not keep the cache's precedences. The indexes are the same
        ("a back version stored after a backout, undone", 400, "", "DECLARE I INTEGER; DECLARE J INTEGER; BEGIN UPDATE W SET K = K + :A WHERE ID < 100; BEGIN BEGIN UPDATE W SET K = K - :A WHERE ID < 50; UPDATE W SET K = K + 3 WHERE ID < 30; UPDATE W SET K = K - 3 WHERE ID < 20; DELETE FROM W WHERE ID < 10; I = 10001; WHILE (I <= 10040) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END UPDATE W SET K = K + 1 WHERE ID > 10020; J = 1 / (:A - :A); WHEN ANY DO J = 1 / (:A - :A); END WHEN ANY DO J = 0; END BEGIN BEGIN UPDATE W SET K = K + :A WHERE ID BETWEEN 65 AND 120; J = 1 / (:A - :A); WHEN ANY DO J = 1 / (:A - :A); END WHEN ANY DO J = 0; END BEGIN UPDATE W SET K = 1000 / (80 - ID) WHERE ID > 50; WHEN ANY DO J = 0; END END".to_string(), "1"),
        ("undone twice", 400, "", "DECLARE I INTEGER; DECLARE K INTEGER; BEGIN I = 10001; WHILE (I <= 10050) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END UPDATE W SET K = K + 1 WHERE ID < 100; BEGIN BEGIN UPDATE W SET S = S || 'again and longer' WHERE ID < 200 AND CHAR_LENGTH(S) < 150; DELETE FROM W WHERE ID > 10020; DELETE FROM W WHERE ID BETWEEN 250 AND 300; I = 10051; WHILE (I <= 10200) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END UPDATE W SET K = 0 WHERE ID > 10100; K = 1 / (:A - :A); WHEN ANY DO K = 1 / (:A - :A); END WHEN ANY DO K = 0; END BEGIN BEGIN I = 10051; WHILE (I <= 10120) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END DELETE FROM W WHERE ID < 50; K = 1 / (:A - :A); WHEN ANY DO K = 1 / (:A - :A); END WHEN ANY DO K = 0; END BEGIN UPDATE W SET K = 1000 / (350 - ID); WHEN ANY DO K = 0; END I = 30001; WHILE (I <= 30000 + :A) DO BEGIN INSERT INTO W (ID, K, S) VALUES (:I, :I, RPAD('x', MOD(:I * 37, 180), 'y')); I = I + 1; END END".to_string(), "200"),
    ]);
    let mut alike = 0;
    let mut pinned = 0;
    let mut entries = 0;
    // every workload twice: over the bare table, and with four indexes
    // on it - whose entries must then be the same in both files too
    // (FC_ONLY=<part of a name> runs the workloads so named alone)
    let only = std::env::var("FC_ONLY").ok();
    let runs: Vec<(bool, &(&str, u32, &str, String, &str))> =
        cases.iter().map(|c| (false, c)).chain(cases.iter().map(|c| (true, c))).filter(|(_, c)| only.as_ref().is_none_or(|o| c.0.contains(o.as_str()))).collect();
    for (indexed, (name, seeded, delete, insert, n)) in &runs {
        let name = &format!("{}{}", name, if *indexed { ", indexed" } else { "" });
        let (seed, by_engine, by_rust) = (path("seed"), path("engine"), path("rust"));
        for p in [&seed, &by_engine, &by_rust] {
            let _ = std::fs::remove_file(p);
        }
        let Ok(eng) = cxx::Engine::create(&seed) else {
            eprintln!("skipped: the embedded engine did not create {}", seed);
            return;
        };
        eng.exec("CREATE TABLE W (ID INTEGER, K INTEGER, S VARCHAR(200), L VARCHAR(30000))").unwrap();
        if *seeded > 0 {
            eng.exec(&format!("EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= {}) DO BEGIN {} I = I + 1; END END", seeded, wide)).unwrap();
        }
        eng.exec(&format!("CREATE PROCEDURE P_INS (A INTEGER) AS {}", insert)).unwrap();
        if *indexed {
            eng.exec("CREATE INDEX W_K ON W (K)").unwrap();
            eng.exec("CREATE DESCENDING INDEX W_S ON W (S)").unwrap();
            eng.exec("CREATE INDEX W_K_ID ON W (K, ID)").unwrap();
            eng.exec("CREATE UNIQUE INDEX W_ID ON W (ID)").unwrap();
        }
        let rel: u16 = eng.query("SELECT RDB$RELATION_ID FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = 'W'").unwrap().lines()[0].trim().parse().unwrap();
        drop(eng);
        if !delete.is_empty() {
            // the rows go, and a sweep takes what they left
            cxx::Engine::attach(&seed).unwrap().exec(delete).unwrap();
            let out = std::process::Command::new("gfix").args(["-sweep", &seed]).env("ISC_USER", "SYSDBA").output().expect("gfix");
            assert!(out.status.success(), "gfix -sweep: {}", String::from_utf8_lossy(&out.stderr));
        }
        std::fs::copy(&seed, &by_engine).unwrap();
        std::fs::copy(&seed, &by_rust).unwrap();

        cxx::Engine::attach(&by_engine).unwrap().exec(&format!("EXECUTE PROCEDURE P_INS({})", n)).unwrap();

        let (mut img, ps) = image(&by_rust);
        let blr = fire_crab_exe::procedure_blr(&img, ps, "P_INS").unwrap();
        let request = fire_crab_exe::parse_writing(&blr).unwrap();
        let written = fire_crab_exe::execute_writing_whole(&img, ps, &request, &[n.to_string()]).unwrap_or_else(|e| panic!("{}: {}", name, e));
        assert!(written.pages.is_some(), "{}: the page work was not followed", name);
        fire_crab_exe::apply_writing(&mut img, ps, &written).unwrap_or_else(|e| panic!("{}: {}", name, e));
        let changes = &written.changes;
        // a workload that undoes did undo: more was done to the pages than is left to show
        let page_ops = written.pages.as_ref().map_or(0, |p| p.len());
        assert!(!name.contains("undone") || page_ops > changes.len(), "{}: nothing was undone ({} page operations, {} changes)", name, page_ops, changes.len());
        std::fs::write(&by_rust, img.to_bytes()).unwrap();

        let (mut theirs, mut ours) = (layout(&by_engine, rel), layout(&by_rust, rel));
        if *indexed {
            // the B-tree's pages are taken from the same inventory as the
            // table's, and not in the same moments by the two writers: the
            // table is compared by sequence and line, without page numbers
            let blind = |v: &mut Vec<String>| {
                v.retain(|l| !l.starts_with("pip "));
                for l in v.iter_mut() {
                    if let Some(rest) = l.strip_prefix("  dp ") {
                        *l = format!("  dp{}", &rest[rest.find(' ').unwrap_or(0)..]);
                    } else if l.starts_with(" slot ") {
                        *l = format!("{}{}", &l[..l.find("->").unwrap_or(l.len())], &l[l.find("bits").unwrap_or(l.len())..]);
                    } else if l.contains(" len ") {
                        // a back pointer names a page too
                        let at = l.find(" len ").unwrap();
                        let hex = l[at + 5..].find(' ').map(|i| at + 5 + i + 1).unwrap_or(l.len());
                        if l.len() >= hex + 8 {
                            l.replace_range(hex..hex + 8, "........");
                        }
                    }
                }
            };
            blind(&mut theirs);
            blind(&mut ours);
            let (a, pa) = image(&by_engine);
            let (b, pb) = image(&by_rust);
            for id in 0..4u8 {
                let (x, y) = (ods::btr::walk_index_leaves(&a, pa, rel, id).expect("the engine's index"), ods::btr::walk_index_leaves(&b, pb, rel, id).expect("rust's index"));
                let d = x.iter().zip(y.iter()).position(|(p, q)| p != q);
                assert!(x == y, "{}: index {} holds {} entries in the engine's file, {} in rust's; first difference at {:?}: {:?} / {:?}", name, id, x.len(), y.len(), d, d.map(|i| &x[i]), d.map(|i| &y[i]));
                entries += y.len();
            }
            let out = std::process::Command::new("gfix").args(["-v", "-full", &by_rust]).env("ISC_USER", "SYSDBA").output().expect("gfix");
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert!(out.status.success() && text.trim().is_empty(), "{}: gfix -v -full: {}", name, text);
        }
        let at = theirs.iter().zip(ours.iter()).position(|(a, b)| a != b);
        let mut same = theirs == ours;
        if name.starts_with("a back version stored after a backout") {
            // the pinned difference: one data page more in the engine's file, and nothing else known
            let pages = |v: &[String]| v.iter().filter(|l| l.starts_with("  dp")).count();
            assert!(!same && pages(&theirs) == pages(&ours) + 1, "{}: the pinned difference changed ({} data pages in the engine's file, {} in rust's)", name, pages(&theirs), pages(&ours));
            pinned += 1;
            same = true;
        }
        let pinned_now = name.starts_with("a back version stored after a backout");
        eprintln!("  {}: {} changes of {} page operations, {} lines of layout, {}", name, changes.len(), page_ops, ours.len(), if pinned_now { "PINNED: the engine's file has one data page more".to_string() } else if same { "the same in both files".to_string() } else { format!("DIFFERENT at {:?}", at) });
        if !same {
            if let Ok(dir) = std::env::var("FC_LAYOUT_DUMP") {
                let tag: String = name.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
                let _ = std::fs::write(format!("{}/{}.engine", dir, tag), theirs.join("\n"));
                let _ = std::fs::write(format!("{}/{}.rust", dir, tag), ours.join("\n"));
            }
        }
        if let Some(i) = at.filter(|_| !same) {
            for j in i.saturating_sub(3)..(i + 4).min(theirs.len()).min(ours.len()) {
                eprintln!("    engine: {}\n    rust:   {}", &theirs[j][..theirs[j].len().min(110)], &ours[j][..ours[j].len().min(110)]);
            }
        }
        alike += same as usize;
        // the engine reads the file Rust wrote in the same natural order
        let lie = "SELECT ID FROM W";
        let read = |db: &str| cxx::Engine::attach(db).unwrap().query(lie).unwrap().lines();
        assert_eq!(read(&by_engine), read(&by_rust), "{}: natural order", name);
        for p in [&seed, &by_engine, &by_rust] {
            let _ = std::fs::remove_file(p);
        }
    }
    eprintln!("a_new_record_goes_where_the_engine_puts_it: {} of {} workloads lie the same, {} with a pinned difference; {} index entries alike", alike - pinned, runs.len(), pinned, entries);
    assert_eq!(alike, runs.len());
}
