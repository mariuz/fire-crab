# TODO

Short, actionable items only. The plan and the measured open backlog are
[`docs/roadmap.md`](docs/roadmap.md); the rationale per phase is
[`docs/full-conversion-plan.md`](docs/full-conversion-plan.md)
([shared doc](https://claude.ai/code/artifact/b21b5433-02ee-42ef-9918-c9d8177a2d5e)).
This file was cut down on 2026-12-12: what it held until then (the
slice-by-slice P1 narrative, every closed item) is kept verbatim as the
appendix of [`docs/roadmap-ledger.md`](docs/roadmap-ledger.md).

## The conversion, by phase

- [x] **P0** Create databases natively; write the catalog itself (`INI_format`, 2026-11-20); one reference
      engine build (LI-T6.0.0.2182, 2026-11-05).
- [ ] **P1** Move SQL execution out of `wire::server` into `dsql` → BLR → `exe` (roadmap item 3; 73 slices, the
      route ON by default). Next slices are listed under item 3; DML and PSQL have not started.
- [ ] **P1** Typed lock series, `-w` cycles, `PIO_open` locking, a multi-process lock table.
- [ ] **P1** Page cache eviction; background / cooperative GC.
- [ ] **P2** The wrong answers of the 2026-12-12 re-measure, in the roadmap's order - first the two that WRITE:
  - [x] a natively bound DECFLOAT / INT128 parameter RESET THE CONNECTION - `qa/serve-real-dfnativebind.sh`
        (2026-12-12);
  - [x] the client's OUTPUT type was ignored for a non-text column (a broken stream, or a wrong value in
        silence) - `qa/serve-real-outcoerce.sh` (2026-12-12);
  - [ ] ...still not converted: a BLOB source; a temporal / boolean / INT128 / DECFLOAT target;
  - [ ] move the QA client to node-firebird 2.27: a full sweep under it first;
  - [x] an invariant that raises beside an indexable branch (`WHERE ID > 0 OR 1/0 > 0`) and an IN list's
        unevaluated items (`1 IN (1, 1/0)`) - the engine's open-time laws, `qa/serve-real-condstream.sh`
        (2026-12-12). Left: the same behind a view or a derived table;
  - [x] a `BEFORE UPDATE` trigger that moves a referenced key bypassed the FK check and its action (an orphan)
        - `qa/serve-real-fktrigkey.sh` (2026-12-12);
  - [x] `GEN_ID` in a WHERE draws per row in scan order, lazily, and keeps its draws when a later row fails -
        SELECT, UPDATE and DELETE (2026-12-17, `qa/serve-real-genwhere.sh`). Left: a drawing WHERE on an INDEXED
        relation (the engine keys the index with a draw); a select / SET list
        drawing the WHERE's generator with no sort between; an aggregate over a drawing WHERE; an UPDATE whose
        later row fails NOT NULL / CHECK stops its draws at that row since 2026-12-17 (the op loop's path; a
        body's DML and EXECUTE BLOCK still keep every draw); the
        engine's "generator not defined" text for an unknown one in a SELECT / INSERT (a bare 42000 here:
        the engine's `invalid request BLR at offset N` needs its BLR's layout; SET GENERATOR / ALTER
        SEQUENCE / DROP SEQUENCE of one answer the engine's vector since 2026-12-17, ddlmeta 13);
  - [x] over-acceptances in DDL: a duplicate key set on `ALTER TABLE ADD CONSTRAINT` and a reserved word as a
        constraint's name (`CONSTRAINT CONSTRAINT CHECK`) - `qa/serve-real-ddlkeyset.sh` (2026-12-16).
        (`DEFAULT 'abc'` on an INTEGER is NOT one: the engine creates the table too.)
  - [x] a leaked generator and an extra NOT NULL row on an identity PK - a failed CREATE TABLE keeps the draws
        of the prefix the engine reached, an identity column writes no NOT NULL row, and a CHECK over an
        unknown column is the engine's -206 (2026-12-17, `qa/serve-real-createfail.sh`); an unnamed
        constraint's `INTEG_n` after a FAILED unnamed `ADD UNIQUE` is numbered past it (2026-12-17, conname
        cell 4); a constraint name that already exists is the engine's 42S11 / 23000 (2026-12-17,
        `qa/serve-real-conname.sh`). Left: a failed CREATE's security class `SQL$<n>` and CHECK_<n> trigger
        names are not kept spent (not measured);
  - [ ] UTF8's default collation pads on the engine, trims here (re-measured 2026-12-17: DISTINCT, GROUP BY,
        UNION, =, IN, joins and COUNT(DISTINCT) on both routes all agree now); the codepage HOLE transliterates
        to U+0000 on the engine and keeps its C1 point here (`qa/serve-real-codepages.sh` 3, recorded: the
        tables stay bijections for byte-carrier delivery - a transliterating decode would be a second table
        path); an introduced literal is named CONSTANT, as on the engine, since 2026-12-17 (ddlcharset 5),
        except beside an explicit `CAST(x'..')` of the same octets in one statement (both CAST there);
  - [x] DECFLOAT: the minus of a negated zero literal - `CAST(-0 AS DECFLOAT(16))` is -0 (the engine stores `-0`
        as a double literal carrying its text) - `qa/serve-real-negzero.sh` (2026-12-16). GROUP BY a NaN raises
        22000 on BOTH now (re-measured 2026-12-16);
  - [x] DECFLOAT: a special (`Inf`, a signed sNaN with a payload) is a value a row stores - VALUES, UPDATE, INSERT ..
        SELECT, a VARCHAR column, traps or none - `qa/serve-real-dfspecial.sh` (2026-12-16; it was refused at
        prepare, traps or none);
  - [x] DECFLOAT: a special into an INTEGER / DOUBLE column raises or converts under the traps, as the engine's
        assignment does - `qa/serve-real-dfstore.sh` (2026-12-16; it was a bare 42000 at prepare);
  - [x] `-(-0.0e0)` (a minus over a negated literal, any depth) is named CONSTANT - `qa/serve-real-negzero.sh` cell 4
        (2026-12-17); a minus over text (`-('4')`) is the engine's *Strings cannot be negated*, cell 5;
  - [x] `SET BLOB ALL` over `RDB$PROCEDURE_BLR` failed here ("filter not found to convert type 2 to type 1": no
        BLR-to-text filter) - the engine's BLR printer is the sub_type 2 -> 1 filter now (`blr_print.rs`),
        `qa/serve-real-blrprint.sh` (2026-12-17). Left: the other system sub_types' filters (ACL 3, format 6,
        transaction description 7, debug info 9) still refuse; a CAST of a system blob into OCTETS is its bytes and a BLR's
        into text the printer's (2026-12-17, `qa/serve-real-viewsort.sh`); `CAST(.. AS VARBINARY(n))` and
        `CHAR_LENGTH` over one answer too. Found compiling the gate's bodies here: `CREATE VIEW .. ORDER BY`
        (in since 2026-12-17), `EXCEPTION e USING (..)` and `RETURN CASE .. ELSE COALESCE(..) END` (both in
        since 2026-12-17, `qa/serve-real-bodyforms.sh`; `ELSE COALESCE(<an INTEGER parameter>, 0)` and any branch naming a
        routine's parameter or local since 2026-12-17, bodyforms 5; `HASH(<a BLR blob>)` hashes its bytes since 2026-12-17, viewsort 3); a loop's `blr_label` is its depth, as on the
        engine (2026-12-17, bodyforms cell 4);
  - [x] `HASH(<blob>)` answers; `HASH(B, CRC32)` is the engine's -104 at the comma (2026-12-17, `qa/serve-real-parsetok.sh`);
  - [x] a transaction has no id before its first write: `CURRENT_TRANSACTION` refused in every form and
        `RDB$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID')` answered NULL - a statement naming the id reserves it now
        (`prime_ctx_tx`), `qa/serve-real-curtx.sh` (2026-12-16). A READ ONLY transaction is numbered too
        (2026-12-17, curtx section 4), and `DEFAULT CURRENT_TRANSACTION` stores the writer's id (section
        5). Left: a body's use when the statement text does not name it (a trigger fired by a write - the write reserves first, so mostly
        moot); op_info_transaction's `next + 1` prediction before any id; `RDB$RECORD_VERSION` is refused in
        every form (new).
- [ ] **P2** `RDB$DB_KEY` (done 2026-12-28, `qa/serve-real-dbkey.sh`: a record's key in any query, in a
      view, in RETURNING and PSQL; `MAKE_DBKEY`; `= <key>` reads the record without a scan). Left: the key
      of a grouped, UNION, DISTINCT, FIRST or derived view; `NEW.` / `OLD.` in a trigger;
      `RDB$RECORD_VERSION` outside a compiled query; the plan text of a join on a key (`JOIN (.., "B" INDEX
      ())`), of a key OR another condition and of UPDATE / DELETE; `rdb$db_key = (SELECT ..)` scans;
      `MAKE_DBKEY('T', ?)` leaves the parameter untyped; the 42702 of a bare key over a USING join. Not
      to follow: `rdb$db_key || x'' = <shorter key>` finds nothing on the engine, though it pads any stored
      binary value with zeros there; `HEX_ENCODE(rdb$db_key)` raises 22023 on it.
- [ ] **P2** The -206 of a name over a derived table or a CTE names it and its place (done 2026-12-28).
      Left: a LATERAL item, a procedure's columns, a USING / NATURAL join; the engine's -104 texts for a
      GROUP BY that a query breaks over an expression.
- [ ] **P2** Then the refusals: a mixed multi-clause `ALTER TABLE` (done
      2026-12-17, `qa/serve-real-altermix.sh`; left: a clause naming a column an earlier clause
      renames, the engine's vector when a constraint names a dropped column, a late clause's syntax error
      is raised at execute rather than prepare);
      `ALTER COLUMN TYPE` of a column that a view, a CHECK or a computed column reads into a type whose form
      differs, of a domain used by an indexed column, of a text into another character set than UTF8 (a number, date or
      BOOLEAN into a text and indexed columns: done 2026-12-29, `qa/serve-real-coltext.sh`);
      an ALTER VIEW not yet committed is read by the old definition on the engine and by the new one here;
      a statement of isql's NO WAIT DDL that finds the table in use is *lock conflict on no wait transaction* there,
      *lock time-out on wait transaction* here; CTE shapes; scalar subqueries over non-exact types; the refused DDL list.
- [ ] **P2** `SET PLAN ON` / `SET EXPLAIN ON` print a plan for a single-table statement only (2026-12-16,
      `qa/serve-real-planline.sh`); joins, aggregates, views and the Sort node are left.
- [ ] **P2** The bare `42000` messages (list in the roadmap).
- [ ] **P2** Services: `action_db_stats` answers a malformed status vector (new); a restore of a backup holding a
      quoted lower-case domain fails (new); REPAIR / VALIDATE / PROPERTIES / users / trace / log.
- [ ] **P2** MON$: system attachments, IO / record / memory statistics.
- [ ] **P3** OLTP-EMUL (FirebirdSQL/oltp-emul, the engine project's own OLTP workload: many concurrent isql
      sessions over a business-document schema, scored in business actions per minute, with memory
      peaks from `MON$MEMORY_USAGE`; what firebirdtest.com charts per build). In order: (1) its schema and
      stored procedures BUILD on fire-crab - a DDL / PSQL surface check of its own, expected to stop on
      packages-free but trigger- and GTT-heavy code; (2) ONE session runs the workload to the end with
      the same final table contents as on the engine; (3) N sessions, which needs the lock manager and
      MVCC phases above; (4) the score beside the engine's on the same box, and both on the status page;
      (5) a scheduled workflow, as the upstream suite's plan below.
      2026-12-16: step (1) is measured, `qa/oltp-emul.sh`, weekly in `oltp-emul.yml` and on the status page.
      The engine builds all of it; here 359 statements are refused (174 in the DDL script) and the database
      ends with 39 of 57 tables, 5 of 99 views, 28 of 117 procedures, 7 of 32 functions. Ranked (`FC_SRV_TRACE=1`):
      2026-12-27, after calls and conditions in bodies (`qa/serve-real-psqlcalls.sh`): 161 statements
      refused (202 in v0.5.77), 54 of 57 tables, 58 of 99 views, 40 of 117 procedures, 16 of 32 functions.
      Of 274 routines and views replayed each into the engine's whole schema, 104 are refused (162 the same
      morning). Left, by weight: `FOR WITH .. AS` (several CTEs, recursive ones, CTEs over CTEs) and derived tables
      over derived tables in bodies; views whose FROM is a derived table over a join, a UNION with a branch
      over a join, a view over a procedure (measured: RDB$VIEW_RELATIONS context type 2, a type-5
      dependency, blr_procedure2 with a context); an aggregate over an expression of several columns of a
      join; `DELETE / UPDATE .. WHERE CURRENT OF` a FOR's cursor over a join; `gen_id(G, FN())`; a cursor
      declared over an expression; MON$ views.
- [ ] **P3** System packages, batch API, `ON EXTERNAL`, UDR / plugins, trace, encryption, replication,
      Windows / XNET, external tables.
- [ ] **P4** A Rust fbclient; standalone isql / gbak / gfix / gsec / nbackup; decide on gpre / qli.

## Formal verification (`qa/verify.sh`, docs/formal-verification.md)

In the order of what a mistake would cost.

- [x] The bytes: record compression, index and jump nodes, transaction states, difference files; the lock
      matrix (2026-12-19).
- [x] The page readers on a damaged page: `DataPage`, `PointerPage`, `IndexRootPage`, `BtreePage`, the PIP, the
      TIP; and that a new record overwrites nothing (`DataPage::room_for`) (2026-12-19).
- [x] A damaged file asks for no unbounded memory: a `-2` run's length, a page number in a difference file
      (2026-12-19; unit tests, as both allocate).
- [ ] What is left of the readers: the header page and its clumplets (`store_clumplet`), the BLR reader, and the
      places that index a page with `u16_at` / `u32_at` by a count or an offset the page gave (`ddl.rs`, `dml.rs`).
- [ ] A record that names a format its table has not is an ERROR: `Format 0 missing for relation "PUBLIC"."T"`
      (HY000, after the rows before it; `VIO_record`). Here it is a row of NULLs, counted by COUNT(*). Measured
      2026-12-19 on a data page whose `dpg_count` was set to 65535: the bytes of the records are then read as
      directory entries. The lookups are in a dozen scans of `server.rs` and `exe`; they want one function.
- [ ] `format.rs`: a record encoded is decoded as the same values, type by type.
- [x] Index keys (`btw.rs`): the order of two keys' bytes is the order of their values - doubles, dates, times,
      timestamps, descending keys and NULL proved; BIGINT and NUMERIC tested at every scale limit (2026-12-19).
- [ ] Index keys, the rest: compound keys (the marker bytes), strings through a collation, INT128 and DECFLOAT.
- [ ] Decimals: INT128 and DECFLOAT encode / decode, rounding at the ends of the range.
- [ ] The lock TABLE, not only its matrix: after any short sequence of enqueue, convert, dequeue and expire no
      two incompatible modes are granted, and nobody waits for a lock that is free.
- [ ] Careful write (`cch::careful_plan`): after a crash at ANY point of the write order, no page on the disk
      names one that was not written.
- [ ] The protocols, as a TLA+ model checked by TLC: commit and rollback against the TIP (who sees what, no lost
      update), the two-phase commit and limbo, a writer beside a sweep.

## The upstream suite (`qa/upstream-qa.sh`)

Measured 2026-12-16 by the `upstream` workflow: **fire-crab passes 927 of 2893 (32.0%)** (914, 31.6%, on this box the same day; 870 of 2897, 30.0%, the day before); **the engine 2485 of 2899 (85.7%)**, measured 2026-12-15.
(The 73.7% first written here was wrong: the plugin sent every isql / gbak / gfix to the engine's port - see
the changelog.) Most failures are a statement REFUSED, and what follows from it. `FC_SRV_TRACE=1
qa/upstream-qa.sh -o DIR; qa/upstream-refusals.py DIR` lists each test's FIRST refusal by shape; of 1196
tests that met one:

- [x] Routine HEADERS: parameters / returns / locals typed by a domain, `TYPE OF [COLUMN]`, `NOT NULL`;
      top-level `WHEN`; a function call as a statement; list-less `INSERT`, `SELECT FIRST (n) .. INTO` in
      procedures (2026-12-16, `qa/serve-real-routinedecl.sh`; refused routines 634 -> 278 over the 908 files).
- [x] Read from the 2026-12-16 run's refusal log (2026-12-17): UNLIST (411 refused SELECTs,
      `qa/serve-real-unlist.sh`), an explicit PLAN (141, `qa/serve-real-plan.sh`), a VIEW over `SELECT *`
      (~70 view DDLs, `qa/serve-real-viewstar.sh`), typed literals like `TIMESTAMP 'NOW'` (22018, ~30).
      Left from those: a PLAN naming a MISSING index (the engine's "invalid request BLR at offset N"); a
      PLAN over several streams with neither ORDER BY nor an aggregate-only list (the order is the plan's);
      a star view whose streams share a name (the engine's catalog unique-key violation, a bare 42000
      here); SET BIND for an INPUT parameter, and the type pairs beyond the measured ones (`qa/serve-real-setbind.sh`);
      views refused at "no output columns" (34) and at the SELECT's plan (39); a GROUPED view over a join or
      with DISTINCT / ORDER BY / FIRST beside it (one-stream aggregate views are in, `qa/serve-real-viewagg.sh`); hex numeric literals
      (`0x80000000`, 12; three tokenizers to teach).
- [ ] Routine BODIES, what is left (278 distinct, by where the compiler stops): `EXECUTE STATEMENT` forms
      (`WITH CALLER PRIVILEGES`, `ON EXTERNAL`, the FOR form with a transaction of its own, expressions as
      parameters; `WITH AUTONOMOUS | COMMON TRANSACTION` is in since 2026-12-16), FOR SELECT shapes (~20),
      `RDB$SET_CONTEXT` with a subselect or expression argument (13), `UPDATE OR INSERT` (6), `EXCEPTION ..
      USING (..)` (in since 2026-12-17), `SET TIME ZONE`, `LOCALTIME`, `BREAK`; `SQL SECURITY DEFINER / INVOKER` (needs the body
      to RUN as its owner, not only the flag); packages (29 tests' first refusal); UDR `EXTERNAL NAME`.
- [x] A TRIGGER's local typed by a domain / `TYPE OF` / `NOT NULL`, a function call as a statement, IN AUTONOMOUS
      TRANSACTION, CURRENT_TRANSACTION and a stored function's call in a trigger (`qa/serve-real-trigfn.sh`).
      Left: a local that starts as its domain's DEFAULT; the -607 text of a `TYPE OF COLUMN` naming no column.
- [ ] A VIEW over a derived table inside a derived table (the dsql crate's `Derived` holds a relation name where
      the engine nests a whole rse), or over UNLIST (others are done, `qa/serve-real-derivedview.sh`). A view whose
      columns repeat a name answers the engine's 23000 now (2026-12-21, `qa/serve-real-viewdupcol.sh`). UNLIST in a PSQL body over a parameter
      (`FOR SELECT * FROM UNLIST(:A_TEXT ..)`), over a blob a function returns, and with a separator a subquery of
      another type gives.
- [ ] A generator drawn over a join in more than one item (the engine evaluates the list right to left), under an
      ORDER BY (it draws for every row first), DISTINCT (twice a row), in a derived table or a view (only for the
      columns read above), or in a FOR SELECT of a PSQL body.
- [x] Stored functions in writes of a statement of its own: UPDATE, DELETE and INSERT .. SELECT of more than one row
      calling a function that reads a table, and such functions in joins, derived tables, views, UNIONs and windows
      (`qa/serve-real-fncalls.sh`).
- [ ] ...left of it, refused (the gate counts them, 107): a function that WRITES called by a write or in a join; one
      that selects from a procedure (stream verb 124 in `exe`); the write with RETURNING; into a view WITH CHECK OPTION;
      `DELETE .. WHERE EXISTS (.. F(U.ID) ..)` where F reads the table deleted from; INSERT of a UNION; a DETERMINISTIC
      function whose value changed; a VALUES list with DEFAULT beside a call; a function that returns a BLOB; one in the ON-less side of a LATERAL join.
- [ ] A client that reads only part of a cursor: the engine sends a batch ahead, and counts it in
      `isc_info_req_select_count`; this server counts what it has sent.
- [ ] A domain's rule broken by a write to an OUTPUT parameter raises without the engine's `line: N, col: M`.
- [x] The death by memory: a full scan held every record image (`core_2966`, 6 GB) - fixed 2026-12-16.
- [x] The deaths under `core_5488_running_sttm_test.py` and `gh_8661_test.py` were memory after all: a join
      collected before its COUNT, a BLR request's whole product (2026-12-18, `qa/serve-real-joinmem.sh`).
- [x] `SET STATEMENT TIMEOUT` (2026-12-18, `qa/serve-real-stmttimeout.sh`). Left: a lock wait does not poll it
      (`gh_6802`); the config's StatementTimeout and ConnectionIdleTimeout.
      `core_5488` still fails: its second half is an `EXECUTE STATEMENT .. ON EXTERNAL`.
- [ ] `SELECT COUNT(*) + :N FROM T INTO :N` in a body refuses (an aggregate beside a variable).
- [x] `ALTER SESSION RESET` (2026-12-18, `qa/serve-real-sessionreset.sh`). Left: a temporary table's rows stay
      while another attachment is on the file; an ON CONNECT trigger that raises does not shut the attachment.
- [x] `SET SESSION IDLE TIMEOUT`, `SET ROLE`, the attach's role (2026-12-18, `qa/serve-real-sessionset.sh`). Left:
      MON$IDLE_TIMER is NULL; `SET DECFLOAT TRAPS TO INEXACT / UNDERFLOW`;
      `SET BIND OF DECFLOAT TO SMALLINT`.
- [ ] `SET BIND OF DECFLOAT TO VARCHAR` refuses;
      MON$ISOLATION_MODE of READ COMMITTED is 2 here, 4 (read consistency) on the engine.
- [ ] `DELETE FROM MON$ATTACHMENTS` takes a WHERE over MON$ATTACHMENT_ID alone (`.. AND MON$SYSTEM_FLAG = 0` refuses).
- [ ] `core_6489_test.py` was listed as a death by CI's v0.2.0 run and does not die on the development box;
      `core_5658_test.py` died in an earlier run and not in that one. An UPDATE / DELETE over wide rows is 7 KB a row (144 MB for
      20,000 `VARCHAR(32000)` rows). `gh_8665` adds 320 MB that stays.
- [x] QUOTED NAMES (2026-12-27, `qa/serve-real-quotedbody.sh`): kept as written for every kind of object. Left:
      a block whose derived table returns both `"r"` and `r`; a local name declared twice (-637);
      `ALTER DOMAIN "a" TO "b"` succeeds where the engine reports a lock conflict in the same session
- [ ] NAMES OUTSIDE ASCII: a column so named under a domain's CHECK refuses its INSERTs; a procedure with such
      parameters does not run; DDL over an attachment with no character set stores such names garbled
- [x] `ALTER TABLE .. ADD CHECK` BY CREATE TABLE'S ROUTE (2026-12-27, `qa/serve-real-altercheck.sh`): every condition,
      several in a statement, a new column's own CHECK / REFERENCES / UNIQUE. Left, refused: a CHECK over a computed
      column, one comparing an integer column with a text that is no number, a bare BOOLEAN column, `ADD .. PRIMARY KEY`
      on the column; an unknown function in a CHECK refuses without the engine's -804; a NOT NULL that fails over rows
      already there spends no names here
- [x] `ALTER TABLE .. DROP <column>` takes the column's own constraints, identity generator and grants with it.
      DELIBERATE DIFFERENCE: on the engine (LI-T6.0.0.2182) a DROP of a column with a CHECK of its own removes EVERY
      CHECK of the table, silently (`beforeDeleteRelationField` in SystemTriggers.epp joins RDB$RELATION_CONSTRAINTS and
      RDB$CHECK_CONSTRAINTS without the constraint's name); here the others stay. Worth a report upstream
- [ ] A dropped index whose slot is still in use leaves its `RDB$TEMP_DEPEND_<rel>_<n>` row in RDB$INDICES until later
- [ ] CREATE INDEX over rows that its own attachment has not committed waits for the lock time-out; the engine
      refuses at once (`lock conflict on no wait transaction`)
- [x] RDB$DEPENDENCIES type 17 for literals of CHECKs, computed columns, indices and views (2026-12-27): their BLR
      carries the attachment's character set. Left: an introduced literal (`_ascii 'abc'`) of a procedure
- [x] MAX / MIN OF A TEXT THAT IGNORES CASE over joins and in HAVING (2026-12-27, `qa/serve-real-collagg.sh`).
      Left, refused: `MAX(CAST(c AS VARCHAR(n)))` with a HAVING and no GROUP BY; GROUP BY the collated
      column itself over a join with a HAVING on it
- [ ] A packaged procedure that does EXECUTE PROCEDURE of a sibling and also calls a function a plain one shares
      its name with refuses
- [x] A JOIN BY KEY of 2000 x 20000 rows reads the large side through its index (2026-12-27, `qa/serve-real-keyedjoin.sh`)
- [x] A JOIN UNDER A SELECTIVE WHERE read both tables whole and filtered the product: each relation is now read
      under the conditions on it alone, by an index where one serves, and the other side by its keys
      (2026-12-28, `qa/serve-real-joinwhere.sh`; 300,000 rows, `a.n = 5`: 2 ms from 900). FIRST over a scan, a
      join, a view or a derived table stops the reading. A comma list goes the compiled route.
- [x] SUBQUERIES beside joins, joins inside subqueries, one subquery within another, a comma list mixed with JOIN, a
      derived table whose WHERE holds a subquery: compiled to the engine's bytes (2026-12-28, `qa/dsql-proc-blr.sh`,
      `qa/serve-real-subjoin.sh`). A condition over a UNION goes to its branches, FIRST stops at the branch that has
      enough (`qa/serve-real-unionwhere.sh`).
- [ ] ...left: SINGULAR, and IN over a UNION, in the WHERE of a join; a condition (`IIF(EXISTS ..)`) among a join's
      items; a body's variable named as a table's alias (`X` beside `FROM C X`) is refused; a subquery in a derived
      table's items or beside its GROUP BY; two subqueries inside one; a FULL join under a WHERE on both sides reads
      whole; the driver of a join is chosen by table sizes and equalities, not by the engine's costs.
- [ ] WHAT THE COMPILER TAKES AND THE PLANNER REFUSES could be served, the output's types read from the compiled
      request (`expr_desc`): the refusals above are the planner's.
- [ ] A JOIN OF TWO LARGE SIDES (20000 x 20000 by key): 40 ms from 53 (2026-12-27), the engine 26. The hash is one
      map entry and one link per row now. Left: a row is an `Arc<Vec<Value>>` of its own and a binding a `Vec` of frames
      (malloc and free are a fifth); text and compound keys have no index path
- [ ] LEFT OF A RESTORE OVER THE NETWORK (3 of the upstream suite's 64 old backups refuse, 9 differ in
      dependency rows): an index over an expression with a subquery (core_1006, core_6440); indexes of the
      narrow-character collations but PXW_INTL (WIN_PTBR and the like: core_6116); rows for
      a collation named only in BLR (core_0883), and rows for computed columns that the engine leaves out
      by the order it scans the tables in (ours are extra)
- [ ] A restore's pages stay in memory until its commit, and then as the cache: 2.1 GB for a 2 GB file (it was 4 GB,
      a batch's blobs were kept beside their pages; 2026-12-29)
- [ ] Gate for the service path beside the wire: `gbak -c -se` of the same databases as `restoreall`
- [ ] A procedure with a variable of an explicit collation is stored (gbak stores its BLR) but refuses to run
- [x] 2026-12-29 `gbak -b host:db` (gbak's own requests): `qa/serve-real-netbackup.sh`, the file is the engine's byte
      for byte. Left: an attachment with a character set that reads a text through `blr_rid`/`blr_fid` is refused.
- [ ] THE SOURCE MAP (2026-12-19, `qa/serve-real-debuginfo.sh`), what is left: the entry the engine adds for a
      subquery in an expression (`SubQueryNode`, `RseBoolNode`); a compile error still cannot say `At line N,
      column M` (a bare variable in VALUES is refused generically, not as -206), though the compiler now has
      its tokens' places.
- [ ] A PARAMETER THAT IS NOT NULL or typed by a domain cannot be assigned in a stored routine: the executor has no
      rule for a message's slot (the engine: `validation error for variable "A"`).
- [ ] CREATE DOMAIN, what still refuses: (a `DATE '..'` literal in a CHECK's BETWEEN, `char varying` with
      no length, DECFLOAT and INT128 defaults past INT64 all answer since 2026-12-17,
      `qa/serve-real-unsized.sh`). (COMMENT ON PACKAGE answers since 2026-12-17, `qa/serve-real-catalognotes.sh`.) CREATE COLLATION `FROM EXTERNAL`.
- [ ] Scalar subselects in a routine: `LIST()` (measured: blr_agg_list, the value, the delimiter - a
      written `','` when omitted). An aggregate over an expression is in.
- [ ] THE PLAN, what is left (2026-12-16; 308 upstream files expect one - 141 the legacy line, 171 the
      explained tree, 57 failing outright on `detailed_plan` being None): the legacy line is answered for
      a SELECT over ONE stored table (`qa/serve-real-planline.sh`), and since v0.5.36 for joins with no
      WHERE or ORDER BY (`qa/serve-real-joinplan.sh`): nested-loop, two-table outer and two-table HASH,
      explained too. Populated chains of three or more streams follow the engine's costed join order
      (2026-12-23, `qa/join-order.sh`: findJoinOrder, formRiver, generateEquiJoin; 1,000 generated
      statements, none wrong), and since 2026-12-23 with a WHERE of unindexed filters (900 generated, 217
      answered, none wrong), and with an ORDER BY of columns no index holds, directly or through the ON
      equalities (1500 generated, 575 answered, none wrong once a sort key equal to another stream's
      indexed column is declined: that stream gets a navigation candidate, unconverted; the older probed
      path still answers some of those and was measured wrong on 1 of 500 - pre-existing). A filter on
      an indexed column is in: alone (1000 generated, 255 answered, none wrong) and, since 2026-12-23,
      beside an index on the stream's join columns - makeInversion's choice, the join index first and
      the filter's index ANDed to it when it still lowers the cost, a hashed stream read through its
      WHERE index (two 500-statement corpora over two-index tables: 1000 of 1000). That work also fixed
      the cardinality estimate (record headers of 13 and 22 bytes, not 16 and 20: RDB$SQL.EXPLAIN's
      CARDINALITY is the check) and the guess for an index with no statistics (0.1; a unique match
      min(1/card, 0.1)). Since 2026-12-23 a filter on a join column (an index match there) and
      a filter in a class joined without an index are in: under an aggregate the engine distributes
      the conjuncts twice and never deduplicates a comparison with a literal, so in a class of N
      columns each comparison counts N times on every member (13 corpora: 1,533 declined now
      answered, none wrong). Not yet: an ORDER BY navigated by the stream leading the join (since 2026-12-23
      the navigation candidates in the base costs are priced, as the engine prices them: 559 of
      1500 generated answered, none wrong), 
      A TWO-table inner join with a WHERE tries the costed search first and keeps the older band/probe
      path when it declines; the older path ANSWERS WRONG on what reaches it (measured 2026-12-23 over
      400 generated filtered joins: older path alone 275 right, 63 wrong; now 328 right, 37 wrong, 35
      refused). The costed search alone: 156 right, 1 wrong (two bounds on one column, a near tie: 13.26
      hash against 13.7 loop where the engine loops). Since the comparison copies are counted the
      costed search answers all 400 as the engine does.
      exact cost ties the engine's float sums break otherwise (one in 2000 generated; since 2026-12-24 compound
      indexes are priced - the leading segment, deeper through join equalities, the all-streams-active
      relationships, WHERE comparisons on their columns: 744 more answered over chain3 and 1000
      generated, none wrong; since 2026-12-24 also ONs of several equalities - the unmatched
      conjuncts as filters, the river's closing filter: 743 more answered, none wrong; since
      2026-12-24 two-table joins with no WHERE and first-rows mode too - 68 more as the engine; since
      2026-12-24 compound indexes matched deeper with WHERE comparisons - 245 more; since 2026-12-24
      several comparisons on one indexed column - 187 more; since 2026-12-24 a WHERE match beside
      two indexed join columns - about 160 more; since 2026-12-24 a walk on the index the
      stream's WHERE matches - 86 more, none wrong; since 2026-12-24 a join led by a navigated
      stream - every declined statement of the 18 generated sets answered, none newly wrong; since
      2026-12-24 several WHERE indexes on one stream, a unique equality among them - all 500 of 500
      generated, 354 more, none wrong; since 2026-12-24 first-rows rivers after a pending sort -
      all 318 generated FIRST n joins),
      since 2026-12-25 views among the streams (flattened; not yet grouped, DISTINCT, sorted or nested views),
      explained plans of joins with a WHERE, a sort or a GROUP BY, since 2026-12-25 outer joins in longer chains with
      their inner joins ahead of the first LEFT JOIN and no WHERE), outer chains with an inner join after an outer one
      (a LEFT turned inner planned since 2026-12-26; inner joins after an outer prefix, with an inner head too,
      since 2026-12-26 - all 300 generated chains; not yet two free streams each reaching the other, rivers no
      one class links; all 300 explained since 2026-12-26), with a WHERE on an optional side (one on
      the inner head planned since 2026-12-25, its explained tree since 2026-12-25), the explained tree of one
      whose hash join buffers a nested join (the rest explained since 2026-12-25), FULL
      joins (those a WHERE turns LEFT or INNER, and two-stream ones it leaves FULL, planned since 2026-12-26;
      a FULL pair as one stream of a costed inner join and a FULL last link since 2026-12-26 - 251 of 300
      generated; not yet a FULL link inside a longer chain, a hashed head under a FULL link, a WHERE
      comparison carried into a FULL river; explained trees of two-stream FULL joins and FULL last links since
      2026-12-26, of chains a FULL pair heads since 2026-12-26, 220 of 300 - not yet such a chain under a
      WHERE); MERGE;
      DISTINCT, subqueries, unions, INSERT / MERGE, a `?` filter.
- [ ] THE OPTIMIZER'S DIFFERENCES the plan line shows (each a `differs` cell of the same gate): no index
      for `IS NULL`, an `IN` list, `STARTING WITH` / `LIKE 'x%'`, a column qualified by its alias; never two
      indexes for one AND; the compound index that covers the whole predicate is passed over for a
      single-column one; an ORDER BY over a bounded index range sorts where the engine walks in order.
- [ ] The TRACE service (`isc_action_svc_trace_start`, 33 refused starts, 26 tests on `act.trace`).
- [x] A recursive CTE BESIDE another CTE (16 tests' first refusal): only the one-CTE WITH binds its
      accumulated rows; `plan_over_source` takes a single bound source. PARTLY DONE 2026-12-17: plain
      CTEs that name no CTE but the walk are spliced in as derived tables, a lone derived table over
      the walk plans inside-out, an unused CTE warns. A joined one too. DONE 2026-12-17 for the rest
      (two derived tables, one beside the walk, two recursive CTEs, a subquery or UNION reading the
      walk): `plan_walks_literal` respells each walk as a typed literal rowset
      (`qa/serve-real-walklit.sh`). Left: a walk whose body reads ANOTHER CTE; a UNION over the walk
      describes `name: ID` where the engine says blank and nullable.
- [x] A TOP-LEVEL UNION WHOSE BRANCH RAISES loses the rows before the error: `SELECT N, 10 / (N - 2)
      FROM (<1, 2>) UNION ALL SELECT 1, 0 ..` sends `1 -10` then 22012 on the engine and the error
      alone here (the branches are evaluated before the first fetch). A CTE read once streams.
      DONE 2026-12-17: a derived branch streams its projection (`qa/serve-real-unionstream.sh`);
      a sorted or windowed derived branch still collects first.
- [x] PRIVILEGES (2026-12-18, `qa/serve-real-privileges.sh`). Left (`SQL SECURITY` in DDL: done
      2026-12-19, `qa/serve-real-sqlsecurity.sh`): a service action by the database's owner or a role with the system
      privilege refuses (the engine asks the database); CREATE DATABASE granted in the security database;
      a list (`create view, create sequence`); `REVOKE ADMIN OPTION FOR`; GRANTED BY; GRANT / REVOKE on
      an object that is not there is a bare 42000. The engine runs a text WITHOUT caller privileges that
      the same session ran WITH them (its statement cache); here it refuses.
      `UPDATE .. WHERE EXISTS (SELECT 1 FROM T)` asks for SELECT on T here, not on the engine. The analysis is
      of the text: a new way to name a table needs a cell in the gate.
- [ ] REPORT UPSTREAM: `GRANT SELECT ON T TO PACKAGE P`, then `GRANT UPDATE (A) ON T TO U` is the engine's "bad
      ACL (293)" bugcheck (grant.cpp:2905, measured on 2182).
- [ ] REPORT UPSTREAM: the engine (2182) crashes when an `ALTER PACKAGE` has dropped the package's body and a
      function of it is then called in the same connection.
- [ ] CREATE TABLE AS (2026-12-19, `qa/serve-real-ctas.sh`), what is left: an ARRAY column; a LOCAL TEMPORARY table;
      an expression's COLLATION (`UPPER(A)` over UNICODE_CI makes a column of the set's default collation here); `WITH
      CHECK OPTION` after it is a bare refusal (the engine: -104 at CHECK).
- [ ] Met on the way (2026-12-19): a nested routine that reads or assigns a variable of the body
      around it, or is read by a FOR SELECT, is refused; `INSERT .. VALUES (1e0 / 0)` is refused
      (the engine: 22012 at execute); an undeclared variable in a body is a bare refusal (the engine: -206).
- [ ] OCTETS AND COLLATIONS (measured 2026-12-19), refused: a
      call's argument `x'FF00'` (not ASCII); RUNNING a routine whose collated slot is typed by a domain or a column,
      is an output, or meets a column, a pattern or a function (it is stored as the engine stores it);
      ALTER DOMAIN from a number to a text, or over an indexed column; a window over OCTETS keys with ties.
- [ ] BLOBS IN A ROUTINE'S INTERFACE: text that is not ASCII in a BLOB output, or a blob of it used in a body's
      expression, is refused; such routines run in the source interpreter only (the BLR executor has no blob values).
- [ ] PSQL FORMS STILL REFUSED (measured 2026-12-19): a subquery in a
      branch of a MERGE from a select; a select-list subquery of an outer
      derived column alone (`(SELECT B.V FROM RDB$DATABASE)`); a trigger run from its BLR that draws a
      generator or reads a collated column; a trigger
      that fires itself more than eight levels deep (the engine: 1000, then 54001); a join or a subquery in a branch of a view's UNION; a condition as a
      CASE's value (`THEN X > 0`); a DOUBLE or an
      INT128 beside a text in a plain SELECT's UNION; a subquery as a condition of its own that refers to the outer row, and the 22000 of one that is not BOOLEAN; a literal with a region (`TIMESTAMP '.. Europe/Paris'`) in a body; a view of a column whose name is a
      context word (`"CURRENT_DATE"`); `ALTER DOMAIN` from a zoned type to text;
      a column of `RAND()` or `GEN_UUID()` referred to twice outside its derived table or view (the engine draws
      again at each reference), a GROUP BY over one, an IN list or `MAXVALUE` of one, `GEN_UUID(?)`; a subquery
      in RETURNING, and RETURNING on a positioned UPDATE or DELETE; a recursive CTE joined to a table by USING;
      a cursor's column beside an aggregate (`INSERT .. SELECT MAX(ID), C.ID FROM T` under `AS CURSOR C`);
      a subquery inside the expression item of a
      scalar subquery, and an expression over an aggregate in an IN / ANY subquery;
      `EXECUTE STATEMENT (..) (NEW.ID) INTO NEW.X`. A range loop's compile errors (an unknown variable's -206, a
      missing DO's -104, a label used twice) are a bare 42000.
- [ ] AN OLDER CLIENT LIBRARY CANNOT ATTACH (found by CI, 2026-12-16): the GitHub runner's own
      `libfbclient.so.2` (Ubuntu 24.04's package, not this build's) fails every python-driver attach to
      fcwire with "Invalid clumplet buffer structure: path length doesn't match with clumplet", while the
      same library attaches to the engine. `ClumpletReader::getPath` is read for the server's plugin list
      and key types (`remote.cpp`): something this server sends there is one byte off for a stricter
      reader. Reproduce with that package's library and compare the accept data byte for byte.
- [ ] Service starts not framed (21): trace sessions (action 22), validate / repair, `local_backup`.
- [x] A self-referencing CTE beside another CTE (14): see the recursive-CTE line above (the plain-CTE
      half answers since 2026-12-17, the rest since 2026-12-17 through `plan_walks_literal`).
- [ ] `SELECT COUNT(*) FROM T WHERE 1 = 0`: the interpreter's planner scans the table first (0.12 s; the engine 1 ms).
- [x] An `IN` over a large subquery that the compiled route declines (`SELECT * FROM (SELECT COUNT(*) FROM T WHERE ID IN
      (SELECT ID FROM U)) D`) looks each row up in a set of the values (whole numbers; others are still walked).
- [ ] `EXCEPTION <name>` in the compiled executor (blr_abort with blr_exception*, blr_raise): a procedure that writes and
      raises is interpreted, 40 to 60 us a statement; and WHEN with a named condition (only ANY is converted).
- [x] Every EXECUTE BLOCK runs compiled first, with the views it reads expanded (2026-12-28).
- [ ] `INSERT .. SELECT .. FROM GENERATE_SERIES(..) AS G(X)` is refused.
- [ ] Refused or different, found with the conditions asked before a row is read (2026-12-28): a view over a UNION
      of a literal beside COUNT(*); `FIRST (1/0)`; `'x' = 1`; `LEFT JOIN E ON 1/0 = 1` over an empty E (the engine raises).
- [ ] An engine bug, not copied: `X > ALL (SELECT .. WHERE 1 = 0)` is FALSE on 6.0.0.2182 (ALL over no row is TRUE),
      also where the condition reads only the outer row; `<> ALL` and `NOT IN` are right.
- [ ] Loops over what their body changes, left of `qa/serve-real-loops.sh` (2026-12-28): with a SUSPEND in the loop, a
      join and an ORDER BY in index order over the table written (the plan decides what is fetched when), and rows
      the loop stored itself (their place on the page: a line of a backed-out version is used again); an explicit
      cursor sees every change at once (`csb_unstable`), the interpreter's sees none.
- [x] An error after a SUSPEND leaves the work done before it, and a handler undoes no more than the engine's
      (2026-12-28, `qa/serve-real-subqmix.sh`). Left: a procedure that writes and raises, read by another routine's loop
      (`FOR SELECT R FROM P INTO R DO SUSPEND`): the interpreter runs that, and undoes all of it.
- [ ] A derived table with an aggregate and a subquery in its own WHERE is refused by the BLR compiler (`derived_body`:
      the subquery's contexts come before the aggregate's, as in a statement's own aggregate).
- [ ] Declared cursors (positioned writes, SCROLL, WITH LOCK, every query form, rows read as they are fetched: done
      2026-12-29, `qa/serve-real-cursorforms.sh`). Left: a positioned write past the last row (the engine writes the
      last row again) and RETURNING of a record already erased, both refused; a cursor over a join, or with a
      subquery, still gives the rows as they were at OPEN when the body writes them; the source interpreter reads all
      of a cursor at OPEN; `ORDER BY` an aggregate's name or with COLLATE; the engine's -104 for a column
      without a name (a general refusal here); a variable of a join's or a grouped query's condition that changes
      while the cursor is open. Not copied: the engine's `no current record` when a sorted row's key was changed since.
- [ ] A BIGINT compared with a decimal literal (`B < 1.5`): the engine brings both to the finer scale in 64 bits and
      raises 22003 for a value past 9.2E18 / 10^scale; the comparison is answered here.
- [ ] Statements nested deep in a body: the engine has no limit for IF and WHILE (2000 here, a loop counted twice), and refuses more than 256
      contexts (`Too many Contexts of Relation/Procedure/Views`), which are taken here.
- [ ] Joins that are still collected before they are read: FULL joins, a join that feeds a sort, and one whose loop
      changes a variable the join reads (inner, LEFT and RIGHT joins under COUNT, SUM, GROUP BY, FIRST n, FOR loops and
      INSERT .. SELECT are walked a row at a time).
- [ ] `CAST(12345 AS VARCHAR(3))` and `INSERT .. VALUES (12345)` into such a column of a multi-byte set give 22018; the
      engine gives 22001 there (a number that has the bytes and not the characters), as compiled bodies do.
- [ ] A computed column that names a column declared after it is accepted here; the engine refuses it (-206).
- [ ] Assigning a computed column in CREATE PROCEDURE or CREATE TRIGGER is refused as "Dynamic SQL Error", without the
      engine's "attempted update of read-only column" and its line about the BLR (a block has the engine's text).
- [ ] A compiled write to a table with an index on an expression runs in the interpreter.
- [ ] A `MERGE` with RETURNING as a statement of its own, one into a view, and one bound a CHAR, DECFLOAT, zoned or
      INT128 value run a statement per row of the source (`merge_exec`); the others are compiled (`merge_compiled`).
- [ ] A double literal into a NUMERIC(38) variable is 10.07 for `10.075e0`, the engine's 10.08; as a procedure argument the
  other way round. `P(1e300)` and `P(CAST(7.5 AS DOUBLE PRECISION))` are refused as arguments.
- [ ] Parameters still refused: a subquery with one in HAVING; `MAX(N) + ?` with a GROUP BY and `SELECT DISTINCT ?, ? + 1`
      in an INSERT .. SELECT; `-?` in a UNION; `SUM(N * ?)`; several long texts under one `*` or `/` of mixed kinds.
- [ ] Parameters read otherwise (`qa/paramstmt.py`, OPEN): `I IN (?, ? + 1, ?)` ['1.1'] - the engine casts every item to
      the list's common type; `N38 < 10 / ?` with a text of 30 digits; `N38 = -? * 2` ['1e-400']; `IIF(DF > ?, 1, 0)`
      over a DECFLOAT with ' 3 ' or '1e400'.
- [ ] `MERGE .. USING (SELECT 1 X FROM RDB$DATABASE) .. SET I = ?` is refused at prepare. A text that is no number in a
      literal or an expression of an UPDATE into an INT128 column says "Dynamic SQL Error" and not 22018.
- [ ] `UPPER(COALESCE(?, S))` is refused. Through a view with a trigger `SET N = COALESCE(?, 0)` [' 2.5 '] stores 2.50
      into a NUMERIC(9,2), the engine 3.00; `SET SM = ..` ['1.999999999 '] raises, the engine stores 2.
- [ ] `SET F = ..` of a FLOAT column in a block is not compiled. DOUBLEs below 2.2e-308 are 0 in the engine; a literal
      `7e-300` in an INSERT .. SELECT is refused.
- [ ] An EXISTS in an UPDATE or DELETE over two keys, or with a join, OR, BETWEEN or a quoted text in it, still runs for each row
      (`corr_whole_text` takes one table and plain conjuncts).
- [ ] In a branch of a MERGE: `IIF(EXISTS (..), ..)` and `CASE WHEN EXISTS (..)` as a value, `IN (<a UNION>)` and a subquery in
      RETURNING are not compiled. A `?` of a subquery that no row asks for is converted all the same (`U.N < 'x'` raises here).
- [x] QUOTED NAMES WITH PUNCTUATION AND SPACES (2026-12-31, `qa/serve-real-namesql.sh`): of 1456 answers over 91 names 685 were not
      served, all are now, and backups of such files restore both ways. Left: a FOR SELECT cursor with such a name in a trigger that is
      interpreted; an error over a renamed table names the constraint's index (`RDB$3`) where the engine names `CHECK_2`.
- [ ] A text literal in a trigger's or a procedure's body: the engine records a dependency on the character set (`UTF8`), this server none.
- [ ] `RDB$GET_CONTEXT` under a UTF8 attachment is described as 1020 bytes, 255 on the engine. `GRANT SELECT (<column>)` is refused by
      both, here without the engine's "Token unknown".
- [ ] A `?` in a subquery over one derived table (`FROM (SELECT ..) D WHERE EXISTS (.. U.N < ?)`), and in subqueries of both the
      select list and the WHERE of a join.
- [ ] `CAST(<a BLR blob> AS BLOB SUB_TYPE 0)` gives the readable text of the BLR; the engine gives the bytes.
- [ ] `EXISTS (.. COALESCE(U.N, ?) < ? + 1)` is refused.
- [ ] `WHERE EXISTS (.. 10 / U.Z ..) AND ID > ?`: the engine asks `ID > ?` first and may not divide by zero.
- [ ] An INSERT or a DELETE of one row with its commit takes 26 ms here, 13 on the engine: one sync more.
- [ ] A server killed while a table grows can leave pages in a pointer page that `gfix` calls errors (v0.5.93 did, in the second of
      its rounds); not seen since the flush orders data pages, and not looked for in the taking of pages itself.
- [ ] Not collected at a transaction's end: tables with an expression or partial index, system tables, a savepoint undone
      inside a transaction (until it ends).
- [ ] `MERGE .. RETURNING` into a view is refused where a branch deletes or a trigger writes.
- [ ] The executor does not read `CURRENT_TRANSACTION` (blr_internal_info 2); CURRENT_CONNECTION it does.
- [ ] `UPDATE T SET ID = ID + 1` that ends in a duplicate key reports the rows of its whole pass and not those before
      the row that failed ("Records affected" after an error; the engine: 0).
- [ ] Subqueries beside aggregates: inside an aggregate (`MAX((SELECT ..))`), inside a CASE, one that is also the
      ORDER BY key, and in a UNION refuse in stored bodies.
- [ ] The product of two scalar subqueries is described BIGINT where the engine has INT128 (NUMERIC times NUMERIC
      the reverse).
- [ ] A derived table with a WHERE of its own beside an outer EXISTS refuses (42000).
- [ ] `ORDER BY A.K` where an alias K is something else and A.K is only part of an item (`SELECT A.K + 0 ID, A.ID K ..`).
- [ ] A text into a number, in a body: `'0x1F'` is 31 for the engine and 22018 here; `EXECUTE PROCEDURE P('1.5')` into an
      INTEGER parameter is 2 and an error here (`'x1'` is refused in other words).
- [ ] An error inside a stored function that a compiled block with a loop calls lacks its `At function` line.
- [ ] An EXECUTE BLOCK with a BLOB output refuses non-ASCII text, a domain as the output's type, and a FOR SELECT over a
      procedure that returns a BLOB.
- [ ] Which side of an AND / OR is asked first where one raises (`A = (<two rows>) OR B = 1`): the engine orders by cost.
- [x] Views expanded from `RDB$VIEW_BLR` on the compiled route; the select compiled as a statement (2026-12-28, `viewexec`).
      Left: `WITH` in a view, `FIRST (<expression>)`, DISTINCT beside a subquery in its list; an aggregate's expression
      (`COALESCE(MAX(K), 9)`) on an outer join's empty side where the wire's plans answer it (collated tables: `view_pad`);
      `ORDER BY ID DESC` over an ascending index with a WHERE; `MIN(ID), MAX(ID)` together; MIN / MAX with a WHERE.
      (FIRST n in an index's order, and MIN / MAX alone, read one end: 2026-12-28, `qa/serve-real-indexends.sh`.)
- [ ] `CREATE VIEW` refused at a column's BLR or at the select (~35 over `V_TEST`, `V_CHECK`, ...), and
      everything that reads the view after.
- [ ] THE ORDER A SELECT LIST'S SIDE EFFECTS RUN IN (measured 2026-12-27 on 2182): a top-level SELECT computes its items
      LAST TO FIRST, each item left to right - `select FG(1), FG(2), FG(3)` over functions drawing one generator
      answers 3, 2, 1. A body's FOR SELECT / INTO, INSERT .. VALUES and INSERT .. SELECT go first to last. Plain
      GEN_ID items already do both here; stored functions run first to last in a top-level SELECT. Also: `coalesce(A,
      gen_id(G, 1))` in a body is stored and fails when run, IIF over a draw refuses at CREATE.
- [ ] INDEX BANDS LEFT (2026-12-27; the rest are in `qa/serve-real-indexband.sh`): SIMILAR TO by its literal prefix,
      a prefix of blanks alone, a NULL inside an IN list, an equality under NUMERIC-SORT, a prefix that is not
      ASCII; an IN list beside an OR prints its index once per item. The engine's compound index under
      UNICODE_CI loses rows for `> 'abc'` (its scan finds them): recorded there, not converted.
- [ ] A CHAR column under a NO PAD collation: the engine's duplicate check counts its blanks in BYTES (cmpRecordKeys
      reads the raw field), its index keys and comparisons in characters - so a unique (CHAR(6) NO PAD ACCENT
      INSENSITIVE) holds both 'a' and 'Á' there. Here the second is a duplicate.
- [ ] `SELECT 'x' o, (SELECT LIST(S, '') FROM U) c, A FROM P` over a procedure and `INSERT INTO R SELECT LIST(S, ''), 0
      FROM (SELECT S FROM U)`: a bare 42000 here (2026-12-27).
- [ ] SPEED: a comparison over an ICU collation builds a key per row (1.7x the engine, 2026-12-27): compare
      without one.
- [ ] User collations over the narrow sets (`FROM ES_ES ..`): the catalog only; a column refuses.
- [ ] `INSERT INTO t SELECT ..` shapes refused (17): WITH / WITH RECURSIVE before the SELECT, a selectable
      procedure source and an unknown table's -204 answer since 2026-12-17 (`qa/serve-real-insertsrc.sh`);
      re-measure what is left. `SELECT 'point' msg, p.* FROM proc` (9) answers since 2026-12-17, and a
      procedure in a join (`qa/serve-real-procjoin.sh`); a call over a preceding stream's column
      (`S1 S JOIN GEN(S.ID) G`, an implicit lateral) since 2026-12-17. GROUP BY / HAVING / an aggregate
      over a LATERAL answers since 2026-12-17 (`qa/serve-real-lateral.sh`; it had silently IGNORED a GROUP
      BY). Grouping, FIRST, DISTINCT and a derived table over a lateral PROCEDURE call too
      (procjoin 4). Left: an ambiguous unqualified name is a bare 42000, not the engine's 42702.
- [ ] `CREATE OR ALTER MAPPING`.
- [ ] THE TRACE SERVICE (2026-12-21). DONE: the five actions with the engine's replies and privileges, the
      session's log read by `isc_info_svc_line` (the driver's `readline_timed`) and `isc_info_svc_to_eof`
      (fbtracemgr), the config reader, and the records TRACE_INIT / FINI, ATTACH / CREATE / DETACH /
      DROP_DATABASE, START / COMMIT / ROLLBACK (_RETAINING), EXECUTE_STATEMENT_START / FINISH (FAILED ...)
      and ERROR AT <call> with the engine's message texts (`crates/wire/src/msgtext.rs`, generated by
      `qa/gen-msgtext.py`); gate `qa/serve-real-trace.sh`. The 73 upstream trace tests: 15 pass (none
      before); the engine passes 33 of them on this machine - 37 fail there too, because this driver's
      trace lines carry no newline and the plugin joins them with none (core_3008, core_3413 fail alike
      on both). LEFT, the 24 the engine passes and fc does not:
      - 8 read-consistency tests whose setup script fc refuses, and 6 tests that trip on SQL fc refuses
        (gh_7426, gh_7558, gh_8409, test_disconnect_06, the two syspriv / services tests);
      - syspriv test_create_database expects MON$AUTH_METHOD `Srp`; the engine here answers `Srp256`
        (default AuthServer) and fails it alike - excused;
      - PREPARE_STATEMENT (FAILED ...), FREE_STATEMENT and CLOSE_CURSOR: DONE 2026-12-21 (test_883200d1
        passes; an EXECUTE IMMEDIATE's prepare is recorded as a success before it runs - one that fails to
        prepare reads PREPARE_STATEMENT where the engine reads FAILED PREPARE_STATEMENT); gh_8737 still
        fails, on the driver's joined lines as above
      - plans (print_plan, explain_plan): DONE 2026-12-21 - the plan this server describes, under its text
        in every record of the statement; where it describes none (joins, a sort's explained lengths, a
        parameterised filter over an indexed table) the record has none, and the gate shows it. Found on
        the way: an ALIASED table read by a range on its key (`FROM T A WHERE A.ID > 2`) is NATURAL here and
        INDEX (RDB$PRIMARY1) in the engine - a planner difference, not the trace's
      - statement parameters: DONE 2026-12-21 (every type the message BLR declares, NULL, the
        max_arg_length cut and max_arg_count; a cursor's finish has none, as the engine's)
      - the engine's own read-only READ COMMITTED transaction of an attachment (START, then a
        ROLLBACK with INIT_n at detach) has no counterpart here; the gate filters it. And this server
        describes a client's READ ONLY READ COMMITTED transaction as READ_CONSISTENCY, where the engine
        prints REC_VERSION for a read-only one - unmeasured on a client TPB yet
        (`param0 = smallint, "1"`, core_4094, gh_8356), the plan (`print_plan`, core_4451), page and table
        counters (core_5441), embedded attachments' records (core_4889), the sweep's (core_4135), the
        transaction number at its start (this server numbers at the first write: a read-only
        transaction is labelled with the number the header would give next), include / exclude_gds_codes.
- [ ] A SWEEP THAT LETS WRITERS IN (core_4135, measured 2026-12-21): the engine sweeps the post-delete
      database (10,000 rows of three indexed VARCHAR(500), Forced Writes) in 197 s while attachments
      come and go, an ON CONNECT trigger's INSERT included. This server holds the database for its
      sweep - 91 s, 87 of them a sync per page, until the flush synced once per level of the careful
      order (`fire_crab_cch::write_levels`, the same day): 12 s now, the attachments waiting that long
      and getting in. Left: the sweep in batches that release the write lock between them; and
      core_4135 reads the sweep's trace records (log_sweep), which the trace service does not write yet.
      core_4135's attachment count is TIMING: the engine and this server both sweep inside gfix's attach,
      before its ON CONNECT trigger (jrd.cpp TRA_sweep, then the triggers); the engine's sweep outlasts
      the test, which shuts the database down under it, while this one ends inside the test's window,
      so gfix's own trigger row is counted - 6 where 5 are planned (it passed once, at 47 s).
- [ ] Results too large for memory (2026-12-19, `qa/serve-real-cancel.sh`): a
      fold other than COUNT, a fetch and a sort over a join collect every row
      and raise HY001 at the limit, where the engine streams or spills. A
      cancel is not heard under wire compression.
      Memory held after a test (measured 2026-12-21, the upstream run's
      rss-N.txt; core_4135's part was the careful-flush graph, fixed the same
      day - its sweep now peaks at 488 MB): fcwire kept ~2 GB after core_4135 (10,000 rows of three
      indexed VARCHAR(500), deleted, swept, attachments during the sweep) for
      the rest of its slice, and core_5598's INSERT of 17,000 rows of 8,191
      characters goes on growing after the client's 30 s timeout (+1.4 GB).
      In the v0.5.15 run the two together hit the suite's 6 GB `ulimit -v`
      ("memory allocation of 11538 bytes failed", fcwire restarted; no test
      result changed). Either alone stays small.
- [ ] LOCAL TEMPORARY TABLES: `CREATE LOCAL TEMPORARY TABLE` is served since
      2026-12-19 (private pages, `qa/serve-real-localtemp.sh`), in a read-only
      database too. Left: DECLARED ones, whose definition lives in a routine's
      frame; a statement that names one through a view's ORDER BY over a join
      of MON$ and RDB$ tables (functional/ltt `object_in_use`).
- [ ] A BLOB COLUMN'S COLLATION: served since 2026-12-19 (`serve-real-blobcollate`).
      Refused still: POSITION, EXISTS over two blobs of different collations,
      a scalar subquery that answers a blob and IN over blobs as select items,
      HAVING on one, a trigger or CHECK comparing one, and COUNT(DISTINCT blob).
- [ ] COLLATE: only the UTF8 collations are known, so `WIN_CZ` and the other
      sets' own are refused; a blob column takes none (it was dropped silently
      until 2026-12-19). A catalog lookup and the tables are needed.
- [ ] `GENERATE_SERIES` (served since 2026-12-19; views and routines since 2026-12-20): an explicit
      cursor over it, arguments from another stream or from `NEW` / `OLD` in a stored object, a UNION
      in a view over it, and the "At procedure" line of a zero step under `SELECT * FROM` a procedure.
- [ ] `ALTER DATABASE ENCRYPT`; `SET BIND OF`; `ALTER CHARACTER SET`
      (measured: the new default collation reaches a CAST and a new column, so it needs collation
      resolution to read the catalog); `ALTER SESSION RESET`; `SET SESSION IDLE TIMEOUT` and `SET STATEMENT
      TIMEOUT` (refused, not answered: no timeout is enforced); `EXECUTE STATEMENT .. ON EXTERNAL` in PSQL.
      `.. SET / DROP LINGER` answers since 2026-12-17 (`qa/serve-real-catalognotes.sh`); `COMMENT ON
      PARAMETER` answered already.
- [ ] A refusal is `Dynamic SQL Error` and nothing else, where the engine names the token or the object:
      a test that EXPECTS an error fails on the text. (The unknown domain of a column, a CAST to one,
      an unknown CHARACTER SET / COLLATE / introducer answer the engine's since 2026-12-17:
      `qa/serve-real-unkdomain.sh`, `qa/serve-real-ddlcharset.sh`.) Left: a procedure parameter or
      EXECUTE BLOCK variable over an unknown domain, `TYPE OF COLUMN` of a missing column (both answer
      since 2026-12-17).
- [ ] Killed connections: the victim's transaction should end AT the kill; the affected-rows count.
- [ ] Users, what is left: the store is the PROCESS's (persist it); effect at once, not at
      commit; `SEC$DB_CREATORS`, mappings; system privileges past those privs.rs asks for
      (functional/syspriv), `SHOW GRANTS`.
      psqlwrites' "MERGE, a record matched twice, taken once" read A=1 where the engine reads 3 once
      under a -j4 sweep (2026-12-21) and passed alone on the same binary - a flake to watch.
      `EXECUTE STATEMENT ... ON EXTERNAL` runs (21 of the 25 upstream tests that use it).
      Open: a client's SELECT .. WITH LOCK, and a body's loop the BLR executor declines, take
      their rows only in the plain shape (one table, a WHERE, ORDER BY) and all at once where the
      engine locks each row as it is fetched (a compiled body's loop locks per row); a select-list `?` that is
      neither a whole item nor `CAST(? AS T)` (`? + 1`) is still refused, and so is a late
      INSERT .. SELECT with RETURNING; core_1361: a join inside a UNION branch of a
      stored body (dsql compiles single-stream branches only) and the plan text MON$EXPLAINED_PLAN
      gives for an expression index on a temporary table. An EXECUTE BLOCK with RETURNS through a
      local EXECUTE STATEMENT is refused.
      A read-only database refuses a write at the statement; the engine at the row written, so an
      UPDATE / DELETE that touches no row of a persistent table or a PRESERVE ROWS GTT passes there
      and is refused here.
      System tables take any DML: the engine's protect_system_table_* (vio.cpp) refuses INSERT,
      UPDATE and DELETE with PROTECT_SYS_TAB (335545030) but per table - RDB$TYPES rows of
      RDB$SYSTEM_FLAG 0 for CREATE_USER_TYPES - and functional/syspriv test_create_user_types
      stops on it. Measure every table's rule before turning it on: gates may write the catalog.
      MON$USER (and the other CHAR(63) MON$ names) come back unpadded; the engine's are
      blank-padded CHAR(63), so a copy into VARCHAR keeps the blanks (seen on a backup's ON
      CONNECT log: `BK_U` against the engine's `BK_U` plus 59 blanks). Upstream substitutions
      hide it; a gate comparing raw text would not.
      gstat through the service manager answers the header pages alone: data, index, record-version and
      system-relation statistics are refused (335544378) - functional/syspriv test_use_gstat_utility
      stops on it now that its privileges are checked. A service property `set_sql_dialect` other than
      1 or 3 answers 335544378 too, where the engine says *Database dialect @1 is not a valid dialect*,
      *Valid database dialects are 1 and 3*, *Database dialect not changed* (and warns on 3 -> 1).
      gstat's "Gstat execution time" line is printed in UTC; the engine prints the server's local time
      (measured 2026-12-21 on the same machine: 15:55 against 17:52).
      RDB$SYSTEM_PRIVILEGE in a view stores its number as a blr_long literal; the engine's is a blr_short
      (MAKE_system_privilege) - unmeasured whether any reader of RDB$VIEW_BLR notices.
- [ ] Service properties not converted: the SQL dialect, deny-new-attachments / -transactions, replica mode;
      `MON$PAGE_BUFFERS` where the header says 0.
- [ ] The explained plan (`isc_info_sql_explain_plan`): answered for one table, aggregates and the joins
      above; since 2026-12-24 for costed joins of any shape - nested HASH rivers, three-way chains with a
      HASH - with a WHERE, under a Sort (FIRST n refetching), led by a walked index, beside other indexes
      or not, down a descending index too (9,116 of 9,118 generated statements; the 2 wrong are opt's known
      plan misses), and with a WHERE beside a GROUP BY or a lone MIN / MAX, its sort record of fields of any width.

### The upstream suite in GitHub Actions (2026-12-16: `upstream.yml` runs - weekly, on request and for every
### tagged version; baseline `qa/upstream-passing.txt`. First run on a runner: 927 of 2893 (32.0%), 4 slices,
### no regression against this box's 912, 15 newly passing, three server deaths. Left below: 2's timing table, 6)

The sweep is in the actions (`ci.yml`, `nightly.yml`); the upstream suite is still run by hand on one box.
What it takes to make it a workflow, in the order to do it:

- [ ] 1. THE RIG ON A RUNNER. A third workflow, `upstream.yml`: `workflow_dispatch` first, a weekly cron
      once it is steady. The `engine` action as it is; then FirebirdSQL/firebird-qa cloned at a PINNED commit
      (the paper's submodule is at `fad5904`, 2026-09-15 - an input, as the engine's commit is), a venv with
      the versions measured here (`firebird-qa` 0.22.2, `pytest` 8.4.2 - 9 breaks `--forked` - and
      `pytest-timeout`), `FC_QA_SUITE` / `FC_QA_VENV` pointing at both. `qa/upstream-qa.sh` already keeps its
      rig outside the checkout; what it assumes of the box is the engine's `examples/empbuild/qa` directory,
      which on a runner is the runner's own (the engine is installed as the user the job runs as).
- [ ] 2. A FIRST RUN TO SEE WHAT A RUNNER DOES TO IT: `-j 4` on four cores and 16 GB (here: `-j 8`, 1493 s,
      a slice's server at 830 MB, three server deaths that differ from run to run). Expected: 45 to 60
      minutes, inside the 6 h a job may take; the 6 GB `ulimit -v` per slice stays.
- [ ] 3. A BASELINE, NOT A PERCENTAGE. The run cannot be red for failing 1979 tests. Commit
      `qa/upstream-passing.txt` - the ids that pass - and make the job red only for an id in it that no
      longer passes (twice in a row within the job, re-running just those: the deaths are not steady), and
      print the ids that pass and are NOT in it as the news to commit. The same shape as `qa/known-red.txt`
      for the sweep, read the other way round.
- [ ] 4. THE FIGURE WHERE IT IS READ: the job summary (`$GITHUB_STEP_SUMMARY`) carries passed / failed /
      error per directory and the delta against the baseline; the junit files, the failing ids and the
      `FC_SRV_TRACE` refusal ranking (`qa/upstream-refusals.py`) go up as an artifact, so the next thing to
      convert is chosen from the run and not from a box.
- [ ] 5. THE ENGINE'S SIDE, SELDOM: `-e` doubles the time and the engine's 85.7% moves only when the
      suite's pin or the engine's commit does - a `workflow_dispatch` input, run when either is bumped.
- [ ] 6. ON A PULL REQUEST, A SLICE: the directories that are nearly whole (pick them from step 2's
      per-directory table) as a ten-minute job beside the quick tier, with the same baseline rule.

### The actions, what they have shown (2026-12-16)

- [ ] `the_engines_executor_against_the_rust_executor_on_one_request` (crates/cxx, engine linked) FAILED ONCE
      on a runner ("the executors differ") and passed on the runs before and after it, and here. The log of
      that run kept only the test's name; `ci.yml` prints a failing test's output now. Unexplained until
      it happens again.
- [ ] THE RUN THAT BUILDS THE ENGINE (a cache miss) had the engine refuse logins at random through the
      sweep ("Your user name and password are not defined", 46 times, 80 gates red or timed out); every
      run on the cached engine since is clean. `firebird.log` is kept as an artifact for the next one.
- [ ] SPEED, WHERE THE TIME GOES NOW (2026-12-16; the runner's first figures were 5.5x the engine's time
      as a geometric mean). Found by stopping the server under gdb forty times while a client loops:
      - [x] a statement's fixed cost: `RDB$FIELDS` walked once per word of the text at every execute
            (7.9 ms of 8) - one table in the metadata cache now; 500 `SELECT 1` 4.15 s to 0.42 s
      - [x] a body's query asked `RDB$RELATIONS` for each FROM item's schema at every plan
            (`relation_schema`, two thirds of a 200-lookup loop) - held until DDL; that loop 47 ms to
            13 ms, a correlated EXISTS 140 ms to 23 ms (the engine 0.6 ms and 3.8 ms)
      - [ ] A BODY'S STATEMENT IS PLANNED AT EVERY ITERATION (`psql_plan_into`: three lint scans and
            the planner, about 65 us a turn against the engine's 3 us). It wants planning once per
            body statement, with the variables as parameters
      - [x] A SCAN DECODED EVERY FIELD OF EVERY ROW (`scan_relation`, `present_record`) - only the
            fields the request reads now (`RequestNeeds`); `COUNT(*)` 10.3 ms to 8.8. What is left of a
            scan is the row MATERIALISED: an image `Vec`, a row `Vec`, an `Arc` and a binding `Vec` per
            row, built and freed before the aggregate reads them (3.3 ms on the engine). It wants a
            streaming record source, not a collected one
      - [x] GROUP BY compared every row with every group; `COUNT(DISTINCT)` every value with every
            value seen - hashed (29 ms to 8, 21 to 12.6)
      - [x] a correlated EXISTS was PLANNED AGAIN AT EVERY PREPARE by the interpreter (it folds the
            subquery into a lookup table, so the plan was never cached), and then the route answered
            it: a plan that read rows is a template now (68 ms to 20, `IN (SELECT ..)` 18 to 2)
      - [x] a correlated EXISTS built a hash probe of the inner table per statement
            (`build_any_probe`) where the engine walks T_K - an index equality stays per row now
            (`keyed_contexts`, 2026-12-17): 20 ms to 13.3 against 3.9
      - [x] a key lookup: every prepare built the PLAN LINE (an index's name and constraint from the
            catalog) whether the client asked for it or not - only when asked now; 1.2 / 2.3 ms to
            0.7 (the engine 0.3)
      - [x] `INSERT one row + COMMIT` FAILED on fire-crab in `qa/bench.sh`: a VALUES item that draws
            inside an expression (`GEN_ID(G, 0) + (..)`) was refused - converted, 13.5 ms against 10

## Decisions waiting for an owner

- [ ] **Which engine build is the reference?** Item 2 of the roadmap says LI-T6.0.0.2182 and that is what
      `/opt/firebird` holds, but six gates pin laws of 6.0.0.2196 (DDL under a user savepoint refused 0A000,
      `SET GENERATOR` under a savepoint, a 2^63 exponent literal typed DECFLOAT(34)) and are red against 2182:
      `ddlsavepoint`, `ddltx`, `savepointtx`, `gencomp`, `gendurable`, `explit` - 86 of the sweep's ~95 red
      lines. Either install >= 2196 (the 2026-10-03 note says it once was; its tarball is not in `/opt`) or turn
      those cells back to the 2182 laws. Until then `qa/known-red.txt` lists them as `engine-build` so that a
      sweep reports only what is NEW.
- [ ] Legacy_Auth: implement or declare out of scope.
- [ ] gpre / qli: in or out of scope.

## Upstream reports

- [x] Semi-join `IN` / `EXISTS` loses a `0` match behind a `NULL` - reported 2026-10-03 on
      [#9158](https://github.com/FirebirdSQL/firebird/issues/9158); draft and repro in
      [`docs/upstream/`](docs/upstream/firebird-hashjoin-semi-null-zero.md). Still unfixed on 2182 (2026-12-12).
- [ ] Watch #9158: when fixed, promote the five pinned divergences of `qa/serve-real-nanrow.sh` section 6.
- [ ] Candidate (not filed): the engine's statement cache reuses a prepare-time fold made under another
      `SET DECFLOAT ROUND` mode (same text, one session, two modes).
- [ ] Candidate (not filed): a parent DELETE leaves a dangling child when a second partnership on the same
      parent index holds the key behind an empty CASCADE one (re-measured 2026-12-12; this server refuses).
- [ ] Candidate (not filed): `ALTER TABLE .. DROP <column a CHECK names>` answers *no current record for fetch
      operation*.
- [ ] Candidate: node-firebird could not log in as SYSDBA with one installer-made SRP verifier (salt / verifier
      padding?) - needs the old `security6.fdb` to reproduce.

## This box

- [ ] No passwordless `sudo`: gates must not need it. `serve-real-nativecreate.sh` validated with `sudo gfix`
      and lost 20 cells to *a password is required*; it validates through the engine's server now. The
      `sudo -n rm` fallbacks in other gates are harmless (a plain `rm` follows).
- [ ] The engine's `pthread_mutex_trylock failed. Error code 22` under parallel sweeps (2026-10-02 .. 10-04) did
      not recur in the two `-j 8` sweeps of 2026-12-12; `qa/sweep.sh` still probes the engine before and after.
- [ ] **PRETESTS: find bugs before the full sweep** (asked for 2026-12-27). `qa/pretest.sh` since then: the unit
      tests of the changed crates, every gate of at most 5 s, the gates the change touches or names, `restoreall`.
      - [x] embedded mode, measured: NOT faster. One `isql` with one query: 111 ms embedded, 123 through the engine's
            port, 122 through ours. The session is the cost, so judge many cells in one
      - [ ] tests for single parts (opt, burp, wire's plan and message code) over small fixture files, with `cargo test`
      - [ ] the 64 old backups in it: they need the upstream checkout's files, `restoreall` has only its own
      - [ ] keep a record of what it caught beside the sweep's, to decide what stays in it
- [ ] **SPEED OF THE TESTS** (2026-12-26): the sweep's gates add up to 14,364 s (`qa/sweep-times.txt`),
      so at `-j 8` no sweep beats ~30 min; the 52 gates over 60 s hold 45% of it. A battery that
      starts `isql` per cell pays an attachment each: `battery-dsql-proc-blr` 787 s to 31 s and
      `battery-dsql-view-blr` 83 s to 6.5 s by judging their cells in two sessions at the end, with
      forced writes off on their throwaway databases (2026-12-26). Next by size: fkaction (372 s),
      battery-exe-run-blr (315), planline (231), dmlcheck (197), battery-blb-levels (151),
      battery-opt-plans (145) - each read for its per-cell cost first.
- [ ] **SPEED, 2026-12-26 figures** (`qa/bench.sh 4699 20000`, alone, on the MONOTONIC clock - the
      wall clock steps back here, and the earlier figures read across a step were noise): an index
      range of 1% 5.4x the engine, correlated EXISTS 3.1x (1.4x since 2026-12-27), ORDER BY .. FIRST 10 / a PK join / INSERT +
      COMMIT ~2.7x, IN 2.2x, key lookups 2.1x, filtered scans / SUM / fetch 1.7-1.9x; COUNT(*) over a
      full scan 0.75x (it counts, presenting nothing - 2026-12-26), an attachment, SELECT 1 and an
      UPDATE of 1% rolled back FASTER here. Profile with perf: `perf record -e cpu-clock:u
      --call-graph dwarf --user-callchains` works at perf_event_paranoid 2. Next: a keyed scan
      fetches each hit by record number - its data page found through the pointer pages again and
      the whole record presented (25% of an index range).
      DONE 2026-12-27: ORDER BY unindexed .. FIRST 10 6.5x to 1.6-2.0x; CREATE OR ALTER PROCEDURE in OLTP-EMUL's
      schema 782 ms to 131 (the engine 53) - what is left there is RDB$FUNCTION rows read per statement
      and the parameter domains' old rows found by whole walks (`delete_catalog_rows`, `next_domain_numbers`).
      DONE 2026-12-26: keyed hits page by page; deferred packets (ptype_lazy_send) took a key
      lookup from 0.61 to 0.38 ms - most of a small statement was round trips, not CPU.
- [ ] **SPEED, beside the engine** (`qa/bench.sh`; 2026-12-12 after the catalog memo: small statements
      4-5x the engine, scans 2-5x, and these far worse):
      - [x] a PSQL expression the body grammar cannot hold is answered as `SELECT <expr> FROM RDB$DATABASE`,
            PLANNED AGAIN every evaluation with the variables substituted as text (`eval_raw_scalar_to`):
            planned once and bound now where every variable it reads is a declared integer
            (`eval_raw_scalar_bound`, `qa/serve-real-boundvalue.sh`): the 10000-step loop 358 ms to 56
            (the engine 2.5), and to 18 once the value stopped scanning RDB$DATABASE (2026-12-16;
            what is left is per step: the bound text and its key built, the cache asked, the
            column cloned to bind). Left: variables of other types (text needs its set carried, NUMERIC its
            scale), a text with a string literal, conditions (`eval_raw_cond`), and the body's QUERIES
            (the item above)
      - [ ] three divergences `qa/serve-real-boundvalue.sh` records, older than it: a DECFLOAT(34) target
            over `POWER(I + 1, 0.5)` / `MOD(I, 3) / 3.0` refuses; `MOD(I, 2) || '/' || ROUND(N * I, 0)`
            with N NUMERIC(9,2) concatenates 8.00 (the engine 8); `ABS(I) + (SELECT V FROM T WHERE ID =
            :I)` in a body refuses
      - [x] a body's `SELECT .. WHERE K = :I INTO ..` was planned per step with the value as a
            literal (60 us a step, the engine 3.6): bound and served by the BLR route's kept request
            now (`select_into_bound`), the 200-lookup loop 13 ms to 6.8 (2026-12-16). Left: what
            the executor costs per run - the request's formats and defaults read again
            (`relation_formats`, `computed_field_blr`), a fifth of a step; the interpreter's own
            `choose_index` still reads no parameter
      - [ ] correlated EXISTS is still 3.4x (13.3 ms, 2026-12-17) though it probes the index per outer row now:
            each probe re-opens the rse - the relation resolved by name, its formats and columns cloned,
            the TIP chain read, a fetch per hit - about 12 us where the engine spends 4
      - [x] a BARE `?` as a built-in function's argument is typed the way the engine's `setParams`
            callback types it (`MOD(?, 7)` LONG, `ABS(?)` DOUBLE, ..) - `qa/serve-real-funcparam.sh`
            (2026-12-16). Left: a function over such a NOT NULL slot describes its OUTPUT nullable
            here (the engine: not); a sibling this cannot type before resolution (a column, a
            call) keeps the refusal; the callbacks that leave a `?` unknown are the engine's -804
            *Data type unknown*, a bare 42000 here
      - [x] `x IN (SELECT ...)` over an invariant set is a hash probe (81 ms -> 30, engine 6). What is
            left there is the outer scan itself and a `format!` per probed key.
      - [ ] `D IN (SELECT ID ...)` (a DATE against integers): the engine raises 22018 *conversion error*,
            this server answers *Dynamic SQL Error* - a refusal where an error is owed (seen 2026-12-12,
            not checked against an older build).
      - [ ] the executor MATERIALISES every row of a stream (all fields decoded, a Vec per row) before it
            filters: full scans are 2-5x the engine. Decode only the fields the request reads
            (`sort_fields` already knows them), filter while scanning.
      - [x] the fixed cost of a small statement: `load_procedure` memoised, dropped statement handles no
            longer parked - `SELECT 1` 0.5 ms, a key lookup ~0.75 (engine 0.3). What is left is mostly the
            wire round trips (`resolve_relation` answers from a shared name index now).
      - [ ] under load from other jobs the REFERENCE engine refuses connections (*connection rejected by
            remote interface*, *the ENGINE printed no describe*): three gates went red that way in the
            sweep of 2026-12-12 and are green alone. A gate should retry the engine side as it does fcwire.
      - [x] REFUSED, not slow (found by the bench): a correlated `EXISTS` / `IN (subquery)` over more than
            4096 inner keys, or over 65 with an outer filter ANDed beside it. Answered now
            (`serve-real-corrprobe.sh`, 53 cells): the membership cap is 32768, an AND with a single-group
            side grows by addition, and the executor reads an index key from an outer row and hash-probes
            an EXISTS past its first eight outer rows.
      - [x] ...a membership the PREPARE evaluates was n ORed equalities walked per row (`ID IN (SELECT K
            FROM T)`, 20000 x 20000: 5 s, the engine 0.1) and `NOT IN` n conjuncts looked up one by one
            (10000 keys: did not return). `Predicate` answers such a run as ONE integer, text or
            exact-numeric set now (`ConjShape::Set`, `ChainStep::NotIn`), the executor probes `<> ALL`,
            and the list is de-duplicated through a set: 0.2 s both, the engine 0.2.
      - [ ] ...what is left of it: TWO large memberships ANDed (`G IN (SELECT ..) AND X IN (SELECT ..)`,
            19 x 600 keys) are a real product past the multiplicative cap and still refused (the gate's one
            RECORDED cell) - the normal form multiplies them out before any shape can see a set. A
            membership has to stay ONE term through `to_dnf` for that. The 32768-key cap is the same
            limit seen from the other side.
      - [ ] STATE THAT OUTLIVES A STATEMENT ON ONE ATTACHMENT is the class the per-cell gates could not
            see: the subquery slot registry was one (fixed 2026-12-12, found by moving `inselcond` to one
            attachment). Fourteen gates run that way now; every further one moved is another probe of it.
      - [x] `SELECT COUNT(*)` over a join was counted at prepare and again at execute (1.3 s -> 0.16, the
            engine 0.13).
      - [x] ...and with a `?` in its WHERE or ON it is answered (it was refused while the count was
            taken at prepare). `serve-real-outerhash.sh` section 4.
      - [x] the BLR executor's LEFT / RIGHT / FULL join walked every pair (only its INNER arm hashed the
            step): `T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50` 15 s -> 30 ms, the engine 6.
      - [ ] an untyped `?` in a select list (`SELECT ? FROM ..`, `SELECT COUNT(*) + ? FROM ..`) is refused
            as a bare *Dynamic SQL Error*; the engine's is -804 *Data type unknown*. Both refuse; the
            vector differs. Any FROM, single table or join.
      - [x] the sweep's serial gates took ports inside the kernel's range for outgoing connections
            (*port 60004 already in use*: `gendurable`, `settransaction`, `concurrency`); they start at
            28004 now.
      - [x] ONE ENGINE INSIDE THE OTHER (docs/cross-engine-testing.md): `crates/cxx` runs Firebird's C++
            in Rust tests (snippets, the client library, the embedded engine), `crates/udr` runs Rust
            pieces in the real engine as `FC_CALL`.
      - [x] ENGINE-INTERNAL C++ in a snippet (`cpp/internal/`, `FIREBIRD_BUILD`, `qa/fbsrc-build.sh`):
            `Jrd::Compressor` and `Jrd::Difference` run beside their conversions; `sqz::pack` is the
            engine's algorithm byte for byte since.
      - [x] a LIVE CONTEXT in a snippet (`fccxx::Live`, `Engine::linked`): DPM, the B-tree through the
            page cache and the optimizer run beside the Rust readers of the same file.
      - [x] Rust REPLACING a C++ function of the engine (`crates/hybrid`, `qa/hybrid-engine.sh`):
            `Compressor::unpack` runs in Rust for every record the real engine reads.
      - [x] `qa/exe-run-blr.sh` and thirteen other batteries are in the sweep (`qa/serve-real-battery-*.sh`,
            one door each); the two red window cells of `exe-run-blr` are fixed.
      - [ ] three scripts beside the gates are RED when run by hand and are not in the sweep (measured
            2026-12-13, engine 2182): `qa/lck-table-dump.sh` 5 DIFF (the lock table's owner `Flags:` line,
            `0x00` here where the engine's print shows `0x206 wake sgnl`), `qa/cch-crash-harness.sh` 1 FAIL
            ("workload too small - only 3 page types changed; raise n"), `qa/auth-srp.sh` 1 FAIL (its new user
            "never appeared in the security database snapshot", which this box may not let it read). And
            `qa/gate-selfcheck.sh` lists gates that assert on a shared log path and three files without +x.
            Diagnose each; a battery goes into the sweep when it is green alone or its red is recorded.
      - [x] `qa/serve-real-locktimeout.sh` went red ONCE in a sweep (2026-12-14, under `-j 8`): its
            third cell, "after actually waiting the timeout (>=1s)", read a wait under one whole second
            while the two cells beside it were OK; ten runs of the gate alone after it were green. The
            server waits by a monotonic clock (`dblocks::now_ms`); the rig (`qa/fblto.c`) measured with
            `time(0)`, the wall clock, which may step. The rig now measures with `CLOCK_MONOTONIC` and
            the gate prints what the rig said when the cell is red - so a second time will say which.
      - [x] `qa/serve-real-fkaction.sh` cells 14b/14c went red ONCE in a sweep (2026-12-14, under `-j 8`;
            green alone): they assert where the ENGINE puts `FA`'s `RDB$INDICES` row after a `DROP TABLE`
            freed a slot. In that run the dropped row was not yet collected when `FA` was stored. The
            build now reads `RDB$INDICES` naturally after the DROP, which collects the row there.
      - [x] `qa/serve-real-gtt.sh` cell `F_FRESH_ATTACHMENT_SEES_G2` went red ONCE in a sweep (2026-12-14,
            under `-j 8`): a fresh attachment read 2 rows of a PRESERVE ROWS table. `fcwire` ANSWERED
            `op_detach` and only then rolled the attachment's transactions back and purged its GTT rows -
            and the purge runs only for the last attachment out, so a client attaching again at once was
            counted before the first was done and the rows stayed. The cleanup (`end_attachment`) and the
            attachment's leaving the count now come before the answer.
      - [ ] `qa/serve-real-concurrency.sh` went red ONCE in a sweep (2026-12-14, a slow one: 1479 s): the
            ENGINE's own row-conflict cell answered `fast|222` - its writer was not held up by the holder -
            and fire-crab's correct `waited|222` was then held against that. Green three times alone. The
            probe ignored whether the holder's own UPDATE succeeded; it now says `HOLDER_DID_NOT_WRITE`
            with the error, and a fast answer carries its milliseconds. Read the next red one.
      - [ ] `qa/serve-real-sessionclock.sh` went red ONCE in a sweep (2026-12-14, sweep 34):
            `EXTRACT(MINUTE FROM LOCALTIME)`, one of 71 checks. Green three times alone right after. The
            two servers are asked a moment apart, so a minute that turns between the two answers reads
            as a difference - not looked into further; if it returns, ask again before calling it red.
      - [ ] Two more gates went red ONCE in one sweep (2026-12-15, sweep 42) and were green three
            times alone right after: `semchk` 2f (another attachment's DDL - the engine's own answer
            carried a warning line) and `numericwhere` *param double miss* (no output where an empty
            result was wanted). Both under the sweep's load; read the next red one of either.
      - [ ] `qa/serve-real-ddlmeta.sh` went red ONCE in a sweep (2026-12-15, sweep 67): cell 7
            *ALTER TABLE ADD: INT128 max ...* - "THE ENGINE ANSWERS [], not the pinned [...]": the
            REFERENCE's answer came back empty, fire-crab's was not in question. Green three times
            alone (108 checks). The machine was loaded (sweep 1497 s). Not chased; if it comes
            back, ask the reference again as `qa/svc-stats.sh` does.
      - [ ] `qa/serve-real-battery-svc-stats.sh` went red ONCE in a sweep (2026-12-15, sweep 47): *fcsvc
            text differs between servers* - the ENGINE's side of the header report read as `REFUSED: item
            64 has no length word` (the test's client took a service answer cut short). Green four times
            alone right after, 16 of 16. Under the sweep's load; read the next red one.
            The next one (sweep 50, the same day): the engine's side again, this time `REFUSED: service
            start failed, gds 335544344` (an I/O error opening the sample database); fire-crab's text was
            whole, and the gate was green six times alone. `qa/svc-stats.sh` now asks the REFERENCE again
            (up to three times, printing a NOTE) when it refuses; fire-crab's answer is never asked
            twice. Open: WHICH gate of the sweep makes the engine refuse its own employee.fdb, and
            whether the cut-short answer of sweep 47 is the test client's reading (`fcsvc`).
      - [ ] `fire-crab-cxx --test live`: ONCE (2026-12-15) cargo printed *test failed* AFTER `test
            result: ok. 1 passed` for `the_engines_executor_...` - the process ended badly after its
            tests had passed (the linked engine's shutdown, presumably; the output was filtered and the
            signal not kept). Three runs right after ended with rc=0. Keep the whole output next time.
      - [ ] a GTT's rows are still in the shared file, deleted when the LAST attachment detaches: two
            attachments at once see each other's committed PRESERVE ROWS, and a server killed mid-session
            leaves them. They want to be the attachment's own (the engine's `rel_instance_id` pages).
      - [ ] `fire_crab_exe` writes: UPDATE, DELETE and INSERT .. VALUES run against an overlay
            (`parse_writing` / `execute_writing`) over a relation with nothing beside its records, and
            `apply_changes` writes the list into the file (the engine reads it as its own, `gfix` clean).
            Every write goes where the engine puts it (`ods::dpm`: `DPM_store`, `DPM_update`, `fragment`,
            `DPM_chain`; the same layout as the engine's file in eleven workloads), so the request reads a
            relation after storing into it - while the relation holds no garbage;
            a record longer than a page goes down as `store_big_record` lays it, and one the request
            writes a second time is rewritten where it lies (`dpm::rewrite` - `VIO_update_in_place`,
            `DPM_delete`, `PAG_release_pages`). The sweep's page work is the engine's too
            (`dpm::delete_version`, `backout`, `check_swept`: 24 of 24 swept files lie as `gfix -sweep`
            leaves them). The index entries of collected versions go too (`gc::IndexGc`,
            `btw::remove_index_entry`) - for a user relation's plain indexes, with the engine's
            `garbage_collect` (a thinned index page merged into its left sibling and released, level
            after level, a root with one page under it replaced by that page). Next: the entries of
            system relations and of expression and partial indexes; index PAGES are compared by their
            entries and the inventory, not byte for byte (Rust writes a page whole, jump nodes
            regenerated, where the engine edits it); then garbage collection between two requests; a record stored WITHOUT a known place and then
            changed still goes down in its last state only; the wire server rewrites its own version too
            (`modify_first`, `erase_first`; `qa/serve-real-ownversion.sh`), and collects on the pages
            it wrote when its transaction ends (`gc::collect_pages`; the engine's undo log takes a
            savepoint's off at once); the wire server's INSERT, UPDATE and DELETE go through `ods::dpm` (`store_first`,
            `modify_first`, `erase_first` - nothing remembered between statements); DDL's catalog rows,
            the GTT purge and `gbak`-style restore still through `ods::dml`'s first-fit; plain indexes are kept by `apply_changes` (the engine's entries exactly, 22
            workloads) - unique / key / expression / partial indexes still refuse there, and the executor
            fires a relation's triggers (BEFORE / AFTER INSERT, UPDATE, DELETE, in sequence order, OLD
            and NEW, INSERTING / UPDATING / DELETING; a CHECK's system triggers run after the user's
            and raise the engine's error; a foreign key's action is its system trigger, run the
            same way (CASCADE, SET NULL and SET DEFAULT - the column's default or its domain's, a
            literal - on DELETE and on UPDATE, level under level; an error
            names the system triggers it left, as the engine's stack trace does - a USER trigger
            an error leaves is not named, it has a line and a column);
            an external one, two of one sequence on one event, one that advances a generator, a key
            referred to together with a trigger after UPDATE or DELETE refuse);
            writes a relation with a unique index, a primary key and NOT NULL columns (a duplicate key
            and a NULL are detected as each record is written and raise the engine's error, in its words,
            which a WHEN ANY answers; a key of a type `print_key` is not converted for - not a number or a
            string - refuses instead); a foreign key
            of one segment that only refuses (NO ACTION / RESTRICT) is kept on both sides - a child's key
            must be in the parent's index, a parent's key a child holds is not erased or changed - with
            the engine's two errors, keys of several segments too (a foreign key with a NULL in a
            segment is not verified, yet HOLDS a unique key with the same NULL - measured, the
            engine's) and a relation's key to itself (a tree: refused, cascading down its levels,
            letting its children go); a key
            that two foreign keys refer to refuses; `apply_changes` writes a foreign key's index
            (`a_foreign_keys_index_is_written_as_the_engine_writes_it`); a store under an
            open cursor runs (INSERT .. SELECT, FOR SELECT .. DO INSERT) unless a cursor around it
            reads the relation stored into, or calls a function - the engine fetches lazily and would
            see the new records, this executor has the rows before the first store; an UPDATE or a
            DELETE under an open cursor runs by the same rule (FOR SELECT .. DO UPDATE .. of a relation
            the cursor does not read); a cursor whose rse reads VARIABLES its loop changes is not looked
            for (the engine evaluates at each fetch); a subquery in a writing loop, and a trigger's UPDATE / DELETE
            of a relation an outer cursor reads (NOT refused - the cascade down a tree depends on it,
            and agrees) are open; a store gives a column it leaves out its DEFAULT (`makeDefaults`) and
            an identity column its generator's next value (the generators a request advanced come
            back from `execute_writing_generators`, for the caller to write with `apply_generators`
            whatever becomes of the changes); what a statement or a block undid is followed on the pages
            (`undo_to`) and replayed with the rest (`execute_writing_whole` + `apply_writing`: the file
            lies as the engine's after stores, changes and erases undone); a string given to a DATE / TIME / TIMESTAMP
            column is converted (`exe::cvt_datetime`, the server's own conversion moved under it) -
            one that names the clock ('NOW', 'TODAY', a date without its year) or a year out of
            range refuses; then a caller - the
            wire server - serving a writing procedure through this route.
      - [ ] `ods::dpm`: where a BACK VERSION goes after a backout. `find_space` (dpm.epp) skips a secondary
            page that `CCH_get_related` names for the record's own page - "avoid creating circle in
            precedence graph" - and extends the relation; `ods::dpm` keeps none of the cache's
            precedences and uses the page. Pinned in `a_new_record_goes_where_the_engine_puts_it` (`a back
            version stored after a backout, undone`: one data page more in the engine's file). To
            convert: the `CCH_precedence` calls of dpm.epp / vio.cpp on the store, update and backout
            paths, as a graph kept with the hints, and when the cache forgets them (a page written).
            Read so far (2026-12-15): `CCH_precedence(window, page)` makes `page` the HIGH one (written
            first); `CCH_get_related` gathers what must be written AFTER a page (limit 256); a back
            version's page is high of its record's (`DPM_update` popping the stack), and a deleted
            version's page is LOW of the page it was unhooked from (`DPM_delete(rpb, prior_page)` -
            `delete_record` in `VIO_backout` and `VIO_update_in_place`), which is what the next
            `find_space` then skips; a cycle is broken by WRITING the low page (`write_buffer`: its high
            pages first, each written page losing its low side and its dirty mark; a clean high page
            makes no precedence). Not simple: a `Record` carries a precedence stack of its own
            (`getPrecedence`: `find_space` pushes the page it found, `VIO_modify` merges the new
            record's into the update's), and those records are the request's buffers, living from row
            to row - so the graph depends on which buffer a statement reuses. Pointer pages and the TIP
            are only ever low / high ends and can be left out.
      - [ ] `fire_crab_exe`: the errors worded *...: the engine's 22nnn* (a negative pad length or count, a
            DATEADD out of range, MOD by zero) are caught by a handler now, but an UNHANDLED one still
            carries this executor's text, not the engine's message.
      - [ ] `fire_crab_exe`: EXTRACT is converted for DATE / TIME / TIMESTAMP (2026-12-15); open are the
            time zone parts, a value WITH a time zone, and a part the value has not (the engine's
            `isc_invalid_extractpart_date` / `_time`, which a handler would catch - a refusal here).
      - [ ] `fire_crab_exe`: `||` over a DOUBLE or a temporal refuses (integers and scaled numbers
            concatenate, 2026-12-15): the engine's text of a double and of a date / time are the
            conversions still to take. And the DESCRIPTOR of a concatenation with a number beside it
            (`arith_desc`) is still none - a SlotDesc carries no scale to size the text by - so a
            SELECT of one is the interpreter's.
      - [ ] `fire_crab_exe`: CAST to an integer type from a DECFLOAT that does not fit, and to INT128,
            still say *integer overflow* - unprobed against the engine (the integer and scaled sources
            were, `P_CAST_OVF`).
      - [ ] THE WIRE SERVER SERVING A WRITING PROCEDURE THROUGH THE EXECUTOR: a first slice is in
            (2026-12-15, `try_procedure_blr_writing`, `qa/serve-real-exeprocwrite.sh`). Its edges, in
            the order they cost answers:
            1. ~~A DEAD HEAD~~ - done 2026-12-15 (`PageOp::Clear`, `Exec::head_for_write`). Left of
               it: a dead DELETED stub in the middle of stacked dead versions and more than eight
               versions over the one read are declined; the dead versions' index entries are not taken out (the engine's
               `VIO_backout` does); the update conflict of a committed head the snapshot does not see IS answered
               (2026-12-15, `Exec::conflict`).
            2. A transaction that has written is served, its own versions of earlier statements
               included (2026-12-15, `Head::Own`). Left: an own version of an OLDER FORMAT is
               declined; the key an overwritten own version alone had stays in the index.
               Savepoints around the call are served (2026-12-15, `write_tx`); a call from INSIDE
               a body (an autonomous block, a nested procedure) never reaches this route.
            3. A body that suspends is served for EXECUTE PROCEDURE (2026-12-15, halted at its
               first row). `SELECT ... FROM` a writing procedure is served too (2026-12-15) - not one
               that raises (the rows it owes before its error are the source path's), nor under a
               row cap; generators are served (2026-12-15) - not with a generator SET pending in the
               transaction, and a request that RAISES after a draw is answered where its place is known
               (2026-12-15), else the source path's whole.
            4. What the server keeps beside the pages was NOT searched for exhaustively: record
               counters (MON$), the statement's affected-row counts for `isc_info_sql_records`.
               The sweep found no gate that minds.
            5. COST: measured 2026-12-15 on a quiet machine - `fkaction` alone 100 s, the procedure
               battery alone 300-320 s, before and after the route widened; the slow sweeps
               (61, 62, 68) were the machine's load, not this route.
            6. THE POSITION LINE (`-At procedure "P" line: L, col: C`) is read from the debug blob
               on this route (2026-12-15: `Request::order`, `statement_offsets`,
               `debug_positions`). The read-only route has it too for EXECUTE PROCEDURE (2026-12-15).
               Left: a SELECTABLE caller still takes the second run in the source interpreter
               (`runtime_with_position` - it is owed the rows before the error); functions,
               triggers and EXECUTE BLOCK are given no marks; a nested routine's frames are not
               stacked. An ACTIVE head (another writer, not ended) is still declined - the engine
               waits.
      - [ ] `fire_crab_exe`: integers carry no WIDTH; arithmetic past BIGINT and a narrowing
            ASSIGNMENT or CAST ask the node's descriptor instead (2026-12-15). Still by the value
            alone: a call's arguments, a store's and a modify's fields (`coerce_num`'s other callers);
            an INT128-TYPED value that fits BIGINT, past 2^53, assigned to a DOUBLE (declined: the
            engine's `toDouble` and a cast of the int64 may round apart, and the value is a plain
            integer here); `Int128::div`'s scaling when the dividend cannot take the whole of it.
      - [ ] `fire_crab_exe`: a number assigned to text that does NOT fit, and a double or a temporal
            assigned to text, are declined (an exact number that fits is converted, 2026-12-15): the
            engine's string truncation vector names both lengths.
      - [ ] the wire server maps the executor's *MOD by zero* text to no engine vector (it falls back
            to the interpreter); unhandled, the engine's is `isc_arith_except` + integer divide by
            zero, as `P_ARITH_ERR` shows.
      - [ ] `fire_crab_exe::apply_changes` (the writer without the page work) still writes the entries
            of the state a record ends in, not the engine's reference counts (`IndexRefs`, which
            `apply_writing` follows); and `IndexRefs` knows a trigger's savepoint but no called
            procedure's - the executor runs none that write.
      - [ ] the cross-engine roadmap (docs/cross-engine-roadmap.md), in its order: L5 request fixtures
            (an `rpb` scan - `live.records` - and a compiled request - `live.request` - are done; next
            a `Record` from descriptors, `DPM_store`; `blr_block` with WHEN ANY and the searched UPDATE /
            DELETE are converted in `fire_crab_exe` from what that fixture showed); R2 breadth (`CVT2_compare`, `CVT_get_*`, `Decimal128`,
            `Decimal128` next; `Compressor`, `Difference`, `IndexNode`, `IndexJumpNode` are done) and the upstream QA
            suite against the hybrid root; R3 auth plugin; R3 intl / external engine / trace; R4 provider.
      - [ ] the built tree is source HEAD (2183) and the installed engine 2182: rebuild the tree at the
            installed commit, or install the tree's build, so `Engine::linked` and the embedded engine
            are one build.
      - [x] a comma join took no key from its WHERE (22 s -> 0.3, `serve-real-commajoin.sh`).
      - [ ] ENGINE, for upstream: on ONE attachment, `serve-real-dmlcheck.sh` section 9 (a `RECREATE TABLE`
            refused for referencing an ON COMMIT DELETE GTT, repeated, then an INSERT) ends in *internal
            Firebird consistency check (pointer page vanished from relation list ...)*. Fresh attachments
            never show it, so that gate stays per-cell. Reduce it and report it with the *bad ACL (293)* one.
      - [ ] `INSERT ... VALUES (GEN_ID(<a system generator>, 0) + (SELECT ...), 1)` answers *Dynamic SQL
            Error* (the bench's own statement; a plain scalar-subquery INSERT works).
      - [ ] a gate helper that RETRIES must not re-run a statement that may have executed: `genrow`'s did
            after an empty answer and read every later generator cell three too high in the loaded sweep
            of 2026-12-12 (fixed there - only a refused attach is retried). `locktimeout`'s ">= 1 s"
            cell went red in the same sweep on the ENGINE's side. Both green alone.
      - [ ] more of the same in the sweep after (1061 s): `nbackup` (the ENGINE printed *time elapsed -2
            sec* - this box's clock stepping back), `concurrency` (the writer-waits cell, red on the
            ENGINE's side as well), `statagg2` (the describe read back out of step). Green alone, twice
            each. The timing cells want a tolerance; the nbackup compare should mask a negative elapsed.
      - [ ] the bench itself: isql start-up noise still zeroes a row now and then; an in-process timer
            (fbq, one session, a clock around each statement) would be exact.
- [ ] `serve-real-domainsecurity.sh`: ONE unexplained red in the full sweep of 2026-12-12 (the memo build) -
      fire-crab's `CREATE DOMAIN` answered *Unknow error* through node. Green alone (3 runs) and in two
      `-j 8` sweeps of its family afterwards; not reproduced, not explained. Watch for it.
- [ ] `serve-real-gbakverbose.sh`: an intermittent engine-side gbak service failure under load (sweeps 65, 66).
- [ ] **An embedded reference side for the sweep** (asked 2026-12-12) - first measurement taken, the network
      is not the cost. One trivial cell against the engine on this box, 40 runs each:

      | how the cell is asked                         | ms / cell |
      |-----------------------------------------------|----------:|
      | one `isql` per cell over TCP (the gates today) |        93 |
      | one `isql` per cell, bare file path (embedded) |        59 |
      | ONE `isql` session over TCP, every cell in it  |       2.7 |
      | ONE embedded `isql` session, every cell in it  |       1.4 |
      | spawning `isql` alone                          |       2.5 |

      So the ~90 ms is the ATTACH (the SRP handshake above all), paid once per cell; skipping the socket
      saves a third of it, keeping the session saves 97%. What follows:
      - [x] a PERSISTENT session per gate side: `qa/session.sh` (2026-12-12) - `sess_open` / `sess_run` /
            `sess_close_all`, a COMMIT after every cell, a dead session costs only its cell, `sess_run -f`
            for a cell that must have a fresh attach, `SESS_OFF=1` for the per-cell behaviour. A gate
            moves only when its output is byte-identical in both modes.
      - [x] `psqlassign` moved (555 cells, identical output): 456-545 s -> 26.5 s. Most of that was not the
            attach at all - see the next line.
      - [x] the `fcwire` half: it was fcwire's own cost. Every prepare reloaded every user function's
            signature, several times over; on a fixture with a few hundred routines `SELECT 1` took
            640 ms. Memoised per image and transaction (`user_function_sigs`): 23 ms in a session. A
            FRESH attach still pays the load once (about 270 ms a cell on that fixture) - which is why
            sessions and the memo are worth more together than either alone.
      - [x] `semchk` moved (628 cells, identical output): 133 s -> 26 s. Its first session run differed in
            82 lines, and both causes are the lesson: one script's `set sqlda_display on` stayed on for
            every script after it, and the sections that measure the engine's STATEMENT CACHE (an unused
            CTE warns on the first prepare of a text only) need an attachment of their own. Both keep a
            fresh attach now (`sess_run -f`).
      - [x] a persistent NODE runner: `qa/noderun.js` + `qa/noderun.sh` (ops `q`, `qtx`, `qmsg`, printing
            what the per-cell snippets printed, `CONN_ERR` included; a dead attachment is replaced for the
            next cell). `cmpparam` moved - 1894 cells, identical output, 438 s -> about 50 s.
      - [ ] the other node gates (`dblparam`, `fnwhere`, `condpattern`, `textcolcmp`) have their own
            snippets (a read-back, BLOB readers): each needs its op added and the same comparison.
      - [ ] move `textcolcmp` and the rest the same way. NOT `fkaction`: it recreates its databases and
            opens one file through both servers, which a held attachment would get in the way of.
            the node-driven ones (`cmpparam` 438 s, `dblparam`, `fnwhere`, `condpattern`) need a
            persistent node runner instead - one attach, cells over stdin.
      - [ ] make the function-signature load itself cheap (it is one catalog pass PER function), so a
            fresh attach stops paying 270 ms on a large catalog.
      - [ ] `fbq` (github.com/mariuz/fbq, C++ on fb-cpp, ~3.7 ms a cell) is an option for cells whose two
            sides are only compared with each other; its output is not isql's, so pinned cells cannot use it.
      - [ ] embedded proper (fb-cpp or fbclient with a bare path): confirm which provider really answered
            the 59 ms row while the server holds the file (Engine14 or Loopback), and what it does to the
            gates that attach over 3050 at the same time. The fixtures belong to `firebird`; `sg firebird`
            reaches them, no `sudo` needed. Cells that test the WIRE cannot move.
