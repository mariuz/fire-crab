# TODO

What is open, and only that: a closed item leaves this file, and the [changelog](CHANGELOG.md) says what was
done. The plan is [`docs/roadmap.md`](docs/roadmap.md); the statements known to differ from the engine are a list
that can be run, [`qa/backlog.txt`](qa/backlog.txt) (`qa/backlog.sh`). Dates say when an item was last measured.

## The conversion, by phase

- [x] **P0** Databases created natively, the catalog included; one reference engine build (LI-T6.0.0.2182).
- [ ] **P1** SQL execution moved out of `wire::server` into `dsql`, `opt` and `exe`; queries, writes, MERGE and
      routines run compiled where the compiler takes them, the older interpreter answers the rest.
- [ ] **P1** Locks: the rest of the typed series (`jrd/lck.cpp`); a lock table shared between processes.
- [ ] **P1** Page cache eviction under memory pressure; garbage collection in the background.
- [ ] **P2** SQL: the wrong answers and refusals of the backlog.
- [ ] **P2** The optimizer: cost by the engine's numbers everywhere, merge joins, the plan line of every shape.
- [ ] **P2** Refused DDL: SCHEMA, SHADOW, PUBLICATION, MAPPING, DECLARE FILTER, external tables, ENCRYPT.
- [ ] **P2** Services and monitoring: repair, validate, properties; MON$ statistics and system attachments.
- [ ] **P3** System packages (`RDB$BLOB_UTIL`, `RDB$PROFILER`, the rest of `RDB$TIME_ZONE_UTIL` and `RDB$SQL`).
- [ ] **P3** The batch API, UDR and plugins, encryption, replication, Windows and XNET.
- [ ] **P3** OLTP-EMUL: its schema built whole, one session run to the end, many sessions, the score.
- [ ] **P4** A client library in Rust; `isql`, `gbak`, `gfix`, `gsec` and `nbackup` of our own.

## SQL, left of what is done

- [ ] **Left by the compiled selects** (v0.5.100): a recursion or a `LIST` in a scalar subquery; `GEN_UUID()` in `exe` (a
      select the compiler alone describes prepares and then fails); UNION beside UNION ALL, NATURAL joins of derived tables
      and LATERAL in views; `EXISTS (SELECT .. FROM P())` under OR; an INT128 identity column; non-ASCII literals of a DDL
      through a NONE attachment (stored encoded twice); updating a view's computed column names the column where the engine
      prints `<unknown>`; a column set twice beside a computed one in WHERE; `COMPUTED BY .. DEFAULT` is a bare refusal;
      upstream `gh_8203`: a `pthread_mutex_lock` error of Firebird's library seen twice, unexplained.
- [ ] Value lists in the older interpreter (`qa/serve-real-listtypes.sh`, 32 answers differ, 1,277 refused, 2026-12-31):
      the scale of a subquery without a row, a stored function, a timestamp difference, ROUND / TRUNC with two
      arguments; `INSERT .. SELECT DECODE(..)` into a text column takes the list's scale; HY004 is given only for a
      list that stands bare in a SELECT, 42000 inside a CAST, a `||` or an INSERT.
- [ ] A computed column of a declared type (`qa/serve-real-computedtypes.sh`: 78 refused, 52 differ), left: in a body a
      double assigned to a narrower text; a DECFLOAT column over a double literal (engine `2.500000000000000`, here
      `2.5`); a date's text to a TIME gives 22018, not 22009; a double or a text of a fraction cast to an exact type.
- [ ] MAXVALUE / MINVALUE over CHARs whose result is UTF8 raise 22001 on 2182, `MINVALUE(B)` alone too: an engine bug,
      not followed here.
- [ ] A column sent in the type the client asks for (`qa/serve-real-outcoerce.sh`), left: a BLOB source; a
      temporal / boolean / INT128 / DECFLOAT target;
- [ ] A condition with no column that raises beside an indexed one (`WHERE ID = 1 OR 1/0 > 0`) through a derived
      table: the engine raises before the first row, here after it.
- [ ] `GEN_ID` in a WHERE draws per row in scan order, lazily, and keeps its draws when a later row fails -
      left: a drawing WHERE on an INDEXED relation (the engine keys the index with a draw); a select / SET
      list drawing the WHERE's generator with no sort between; an aggregate over a drawing WHERE; an UPDATE
      whose later row fails NOT NULL / CHECK stops its draws at that row since 2026-12-17 (the op loop's path;
      a body's DML and EXECUTE BLOCK still keep every draw); the engine's "generator not defined" text for an
      unknown one in a SELECT / INSERT (a bare 42000 here: the engine's `invalid request BLR at offset N`
      needs its BLR's layout; SET GENERATOR / ALTER SEQUENCE / DROP SEQUENCE of one answer the engine's vector
      since 2026-12-17, ddlmeta 13);
- [ ] A failed CREATE TABLE: the numbers it had used (`SQL$<n>`, `CHECK_<n>`, relation ids) are not kept spent.
- [ ] UTF8's default collation pads with blanks on the engine and trims here: `'a<TAB>'` sorts before `'a'`
      there. The byte 0x81 of WIN1252, which is no character, reads as U+0000 there and U+0081 here
      (`qa/serve-real-codepages.sh`).
- [ ] Blob filters of the other system sub_types (ACL 3, format 6, transaction description 7, debug info 9).
- [ ] A transaction's id before its first write: a trigger that reads it where the statement does not name it;
      op_info_transaction's `next + 1` before any id.
- [ ] `RDB$DB_KEY` (done 2026-12-28, `qa/serve-real-dbkey.sh`: a record's key in any query, in a
      view, in RETURNING and PSQL; `MAKE_DBKEY`; `= <key>` reads the record without a scan). Left: the key
      of a grouped, UNION, DISTINCT, FIRST or derived view; `NEW.` / `OLD.` in a trigger;
      `RDB$RECORD_VERSION` outside a compiled query; the plan text of a join on a key (`JOIN (.., "B" INDEX
      ())`), of a key OR another condition and of UPDATE / DELETE; `rdb$db_key = (SELECT ..)` scans;
      `MAKE_DBKEY('T', ?)` leaves the parameter untyped; the 42702 of a bare key over a USING join. Not
      to follow: `rdb$db_key || x'' = <shorter key>` finds nothing on the engine, though it pads any stored
      binary value with zeros there; `HEX_ENCODE(rdb$db_key)` raises 22023 on it.
- [ ] The -206 of a name over a derived table or a CTE names it and its place (done 2026-12-28).
      Left: a LATERAL item, a procedure's columns, a USING / NATURAL join; the engine's -104 texts for a
      GROUP BY that a query breaks over an expression.
- [ ] A mixed multi-clause `ALTER TABLE` (done 2026-12-17, `qa/serve-real-altermix.sh`; left: a clause naming a
      column an earlier clause renames, the engine's vector when a constraint names a dropped column, a late
      clause's syntax error is raised at execute rather than prepare); `ALTER COLUMN TYPE` of a column that a
      view, a CHECK or a computed column reads into a type whose form differs, of a domain used by an indexed
      column, of a text into another character set than UTF8 (a number, date or BOOLEAN into a text and indexed
      columns: done 2026-12-29, `qa/serve-real-coltext.sh`); an ALTER VIEW not yet committed is read by the old
      definition on the engine and by the new one here; a statement of isql's NO WAIT DDL that finds the table
      in use is *lock conflict on no wait transaction* there, *lock time-out on wait transaction* here.

## The upstream suite (`qa/upstream-qa.sh`)

fire-crab passes 1,426 of 2,892 tests (49.3%, v0.5.97, 2026-12-31), the engine 2,485 of 2,899 (85.7%, 2026-12-15).
Most failures are a statement refused, and what follows from it. `FC_SRV_TRACE=1 qa/upstream-qa.sh -o DIR;
qa/upstream-refusals.py DIR` lists each test's first refusal by its shape.

- [ ] Read from the 2026-12-16 run's refusal log - left: a PLAN naming a MISSING index (the engine's "invalid
      request BLR at offset N"); a PLAN over several streams with neither ORDER BY nor an aggregate-only list
      (the order is the plan's); a star view whose streams share a name (the engine's catalog unique-key
      violation, a bare 42000 here); SET BIND for an INPUT parameter, and the type pairs beyond the measured
      ones (`qa/serve-real-setbind.sh`); views refused at "no output columns" (34) and at the SELECT's plan
      (39); a GROUPED view over a join or with DISTINCT / ORDER BY / FIRST beside it (one-stream aggregate views
      are in, `qa/serve-real-viewagg.sh`); hex numeric literals (`0x80000000`, 12; three tokenizers to teach).
- [ ] Routine BODIES, what is left (278 distinct, by where the compiler stops): `EXECUTE STATEMENT` forms (`WITH
      CALLER PRIVILEGES`, `ON EXTERNAL`, the FOR form with a transaction of its own, expressions as parameters;
      `WITH AUTONOMOUS | COMMON TRANSACTION` is in since 2026-12-16), FOR SELECT shapes (~20), `RDB$SET_CONTEXT`
      with a subselect or expression argument (13), `UPDATE OR INSERT` (6), `EXCEPTION .. USING (..)` (in since
      2026-12-17), `SET TIME ZONE`, `LOCALTIME`, `BREAK`; `SQL SECURITY DEFINER / INVOKER` (needs the body to
      RUN as its owner, not only the flag); packages (29 tests' first refusal); UDR `EXTERNAL NAME`.
- [ ] A TRIGGER's local typed by a domain / `TYPE OF` / `NOT NULL`, a function call as a statement, IN
      AUTONOMOUS .. - left: the -607 text of a `TYPE OF COLUMN` naming no column.
- [ ] CAST to a domain with a CHECK or NOT NULL in a statement of its own (`SELECT CAST(X AS DM_POS) FROM T`) is
      refused; in a stored body it is compiled and checked (`qa/serve-real-nestedrows.sh`).
- [ ] A PROCEDURE DECLARED IN A ROUTINE, read as rows - left: one that writes; a declared cursor over it (`DECLARE D
      CURSOR FOR (SELECT M FROM A)`); the rows it sent before an error; the text for one without SUSPEND (the
      engine's `Procedure "A" is not selectable` comes at the run, here the CREATE is refused).
- [ ] Next in routine bodies (the upstream suite, 2027-01-01): arguments by name and DEFAULT in `FROM P(A_5 => -9)`;
      UPDATE OR INSERT with a subquery among its values; names in `""`; temporary tables of a package; `COMMIT` in a
      body (the engine's error); `EXTERNAL NAME .. ENGINE UDR`.
- [ ] DDL triggers - left: the events of `CREATE / ALTER / DROP USER`, `SCHEMA`, `FILTER` (a statement of these is
      refused when the database has a DDL trigger); a BEFORE DROP trigger fires for a RECREATE of a name that is
      not there, and the engine's does not.
- [ ] A numeric literal of more than 18 digits in a stored body or a parameter's default (`= 12345678901234567890.12`).
- [ ] REPORT UPSTREAM: the engine (2182) keeps what it knows of a routine's parameter or variable from one call to
      the next (VLU_checked is never cleared): once a parameter with a CHECK was given NULL, `F(-1)` is not checked
      any more in that attachment; a NOT NULL local read before it is assigned raises only until one call assigned
      it. Here every call is checked (`qa/serve-real-domainvars.sh` asks in an order that avoids it).
- [ ] A routine of a package WITHOUT A BODY, called: the engine's 2F000 `Cannot execute function "F" of the
      unimplemented package ..` (isc 335544995, 335544996); here "Function unknown" or a bare refusal.
- [ ] TABLES and CONSTANTS of a package, in its header or its body (Firebird 6), are not read.
- [ ] REPORT UPSTREAM: two functions of a package that call each other answer 07000 "Statement format outdated" at
      the first call (2182, `H4.FA` and `H4.FB`); a call after DROP PACKAGE BODY in the attachment that called
      before answers the same, and sometimes takes the server down (signal 11 in libEngine14).
- [ ] An error in a procedure read by a subquery of an UPDATE or DELETE has no `At procedure` line; a UNION whose
      second branch raises gives no rows of the first.
- [ ] A VIEW over a derived table inside a derived table (the dsql crate's `Derived` holds a relation name where
      the engine nests a whole rse), or over UNLIST (others are done, `qa/serve-real-derivedview.sh`). A view
      whose columns repeat a name answers the engine's 23000 now (2026-12-21, `qa/serve-real-viewdupcol.sh`).
      UNLIST in a PSQL body over a parameter (`FOR SELECT * FROM UNLIST(:A_TEXT ..)`), over a blob a function
      returns, and with a separator a subquery of another type gives.
- [ ] A generator drawn over a join in more than one item (the engine evaluates the list right to left), under
      an ORDER BY (it draws for every row first), DISTINCT (twice a row), in a derived table or a view (only for
      the columns read above), or in a FOR SELECT of a PSQL body.
- [ ] ...left of it, refused (the gate counts them): a function that WRITES called by a write or in a join; the
      write with RETURNING; into a view WITH CHECK OPTION; `DELETE .. WHERE EXISTS (.. F(U.ID) ..)` where F
      reads the table deleted from; INSERT of a UNION; a DETERMINISTIC function whose value changed; a VALUES
      list with DEFAULT beside a call; a function that returns a BLOB; one in the ON-less side of a LATERAL
      join.
- [ ] ...left of it, refused (the gate counts them, 47): a
      procedure that writes, read inside another statement (verb 15); a package's function in compiled code; an
      error past a procedure's first row; a derived table over a UNION of procedures; `P.RDB$DB_KEY`; a `?` as
      the argument inside a write's subquery; the interpreter reads the subqueries of a FOR's list as the tables
      are, not as the loop began.
- [ ] Refused: `IN` lists of dates in a routine; arithmetic in the IN list of a subquery in a SELECT list. An IN
      list of text beside a number is cast to UTF8 where the engine, under a NONE attachment, casts to NONE.
- [ ] Error texts: CREATE VIEW over an unknown column (-206 with its place); DROP PROCEDURE with dependents (the
      engine names the parameter's DOMAIN); DROP INDEX of one already dropped.
- [ ] A client that reads only part of a cursor: the engine sends a batch ahead, and counts it in
      `isc_info_req_select_count`; this server counts what it has sent.
- [ ] `SET STATEMENT TIMEOUT` - left: a lock wait does not poll it (`gh_6802`); the config's StatementTimeout
      and ConnectionIdleTimeout. `core_5488` still fails: its second half is an `EXECUTE STATEMENT .. ON
      EXTERNAL`.
- [ ] `SELECT COUNT(*) + :N FROM T INTO :N` in a body refuses (an aggregate beside a variable).
- [ ] `ALTER SESSION RESET` - left: a temporary table's rows stay while another attachment is on the file; an ON
      CONNECT trigger that raises does not shut the attachment.
- [ ] `SET SESSION IDLE TIMEOUT`, `SET ROLE`, the attach's role - left: MON$IDLE_TIMER is NULL; `SET DECFLOAT
      TRAPS TO INEXACT / UNDERFLOW`; `SET BIND OF DECFLOAT TO SMALLINT`.
- [ ] `SET BIND OF DECFLOAT TO VARCHAR` refuses;
      MON$ISOLATION_MODE of READ COMMITTED is 2 here, 4 (read consistency) on the engine.
- [ ] `DELETE FROM MON$ATTACHMENTS` takes a WHERE over MON$ATTACHMENT_ID alone (`.. AND MON$SYSTEM_FLAG = 0`
      refuses).
- [ ] `core_6489_test.py` was listed as a death by CI's v0.2.0 run and does not die on the development box;
      `core_5658_test.py` died in an earlier run and not in that one. An UPDATE / DELETE over wide rows is 7 KB
      a row (144 MB for 20,000 `VARCHAR(32000)` rows). `gh_8665` adds 320 MB that stays.
- [ ] QUOTED NAMES - left: a block whose derived table returns both `"r"` and `r`; a local name declared twice
      (-637); `ALTER DOMAIN "a" TO "b"` succeeds where the engine reports a lock conflict in the same session
- [ ] NAMES OUTSIDE ASCII: a column so named under a domain's CHECK refuses its INSERTs; a procedure with such
      parameters does not run; DDL over an attachment with no character set stores such names garbled
- [ ] `ALTER TABLE .. ADD CHECK` BY CREATE TABLE'S ROUTE - left: a CHECK over a computed column, one comparing
      an integer column with a text that is no number, a bare BOOLEAN column, `ADD .. PRIMARY KEY` on the
      column; an unknown function in a CHECK refuses without the engine's -804; a NOT NULL that fails over rows
      already there spends no names here
- [ ] A dropped index whose slot is still in use leaves its `RDB$TEMP_DEPEND_<rel>_<n>` row in RDB$INDICES until
      later
- [ ] CREATE INDEX over rows that its own attachment has not committed waits for the lock time-out; the engine
      refuses at once (`lock conflict on no wait transaction`)
- [ ] RDB$DEPENDENCIES type 17 for literals of CHECKs, computed columns, indices and views - left: an introduced
      literal (`_ascii 'abc'`) of a procedure
- [ ] MAX / MIN OF A TEXT THAT IGNORES CASE over joins and in HAVING. Left, refused - left: `MAX(CAST(c AS
      VARCHAR(n)))` with a HAVING and no GROUP BY; GROUP BY the collated column itself over a join with a HAVING
      on it
- [ ] A packaged procedure that does EXECUTE PROCEDURE of a sibling and also calls a function a plain one shares
      its name with refuses
- [ ] ...left: SINGULAR, and IN over a UNION, in the WHERE of a join; a condition (`IIF(EXISTS ..)`) among a
      join's items; a body's variable named as a table's alias (`X` beside `FROM C X`) is refused; a subquery in
      a derived table's items or beside its GROUP BY; two subqueries inside one; a FULL join under a WHERE on
      both sides reads whole; the driver of a join is chosen by table sizes and equalities, not by the engine's
      costs.
- [ ] WHAT THE COMPILER TAKES AND THE PLANNER REFUSES could be served, the output's types read from the compiled
      request (`expr_desc`): the refusals above are the planner's.
- [ ] A JOIN OF TWO LARGE SIDES (20000 x 20000 by key): 40 ms from 53 (2026-12-27), the engine 26. The hash is
      one map entry and one link per row now. Left: a row is an `Arc<Vec<Value>>` of its own and a binding a
      `Vec` of frames (malloc and free are a fifth); text and compound keys have no index path
- [ ] LEFT OF A RESTORE OVER THE NETWORK (3 of the upstream suite's 64 old backups refuse, 9 differ in
      dependency rows): an index over an expression with a subquery (core_1006, core_6440); rows for
      a collation named only in BLR (core_0883), and rows for computed columns that the engine leaves out
      by the order it scans the tables in (ours are extra)
- [ ] A restore's pages stay in memory until its commit, and then as the cache: 2.1 GB for a 2 GB file (it was 4
      GB, a batch's blobs were kept beside their pages; 2026-12-29)
- [ ] Gate for the service path beside the wire: `gbak -c -se` of the same databases as `restoreall`
- [ ] A procedure with a variable of an explicit collation is stored (gbak stores its BLR) but refuses to run
- [ ] 2026-12-29 `gbak -b host:db` (gbak's own requests) - left: an attachment with a character set that reads a
      text through `blr_rid`/`blr_fid` is refused.
- [ ] THE SOURCE MAP (2026-12-19, `qa/serve-real-debuginfo.sh`), what is left: the entry the engine adds for a
      subquery in an expression (`SubQueryNode`, `RseBoolNode`); a compile error still cannot say `At line N,
      column M` (a bare variable in VALUES is refused generically, not as -206), though the compiler now has
      its tokens' places.
- [ ] CREATE DOMAIN, what still refuses: (a `DATE '..'` literal in a CHECK's BETWEEN, `char varying` with no
      length, DECFLOAT and INT128 defaults past INT64 all answer since 2026-12-17, `qa/serve-real-unsized.sh`).
      (COMMENT ON PACKAGE answers since 2026-12-17, `qa/serve-real-catalognotes.sh`.) CREATE COLLATION `FROM
      EXTERNAL`.
- [ ] Scalar subselects in a routine: `LIST()` (measured: blr_agg_list, the value, the delimiter - a
      written `','` when omitted). An aggregate over an expression is in.
- [ ] THE PLAN, what is left (2026-12-16; 308 upstream files expect one - 141 the legacy line, 171 the explained
      tree, 57 failing outright on `detailed_plan` being None): the legacy line is answered for a SELECT over
      ONE stored table (`qa/serve-real-planline.sh`), and since v0.5.36 for joins with no WHERE or ORDER BY
      (`qa/serve-real-joinplan.sh`): nested-loop, two-table outer and two-table HASH, explained too. Populated
      chains of three or more streams follow the engine's costed join order (2026-12-23, `qa/join-order.sh`:
      findJoinOrder, formRiver, generateEquiJoin; 1,000 generated statements, none wrong), and since 2026-12-23
      with a WHERE of unindexed filters (900 generated, 217 answered, none wrong), and with an ORDER BY of
      columns no index holds, directly or through the ON equalities (1500 generated, 575 answered, none wrong
      once a sort key equal to another stream's indexed column is declined: that stream gets a navigation
      candidate, unconverted; the older probed path still answers some of those and was measured wrong on 1 of
      500 - pre-existing). A filter on an indexed column is in: alone (1000 generated, 255 answered, none wrong)
      and, since 2026-12-23, beside an index on the stream's join columns - makeInversion's choice, the join
      index first and the filter's index ANDed to it when it still lowers the cost, a hashed stream read through
      its WHERE index (two 500-statement corpora over two-index tables: 1000 of 1000). That work also fixed the
      cardinality estimate (record headers of 13 and 22 bytes, not 16 and 20: RDB$SQL.EXPLAIN's CARDINALITY is
      the check) and the guess for an index with no statistics (0.1; a unique match min(1/card, 0.1)). Since
      2026-12-23 a filter on a join column (an index match there) and a filter in a class joined without an
      index are in: under an aggregate the engine distributes the conjuncts twice and never deduplicates a
      comparison with a literal, so in a class of N columns each comparison counts N times on every member (13
      corpora: 1,533 declined now answered, none wrong). Not yet: an ORDER BY navigated by the stream leading
      the join (since 2026-12-23 the navigation candidates in the base costs are priced, as the engine prices
      them: 559 of 1500 generated answered, none wrong), A TWO-table inner join with a WHERE tries the costed
      search first and keeps the older band/probe path when it declines; the older path ANSWERS WRONG on what
      reaches it (measured 2026-12-23 over 400 generated filtered joins: older path alone 275 right, 63 wrong;
      now 328 right, 37 wrong, 35 refused). The costed search alone: 156 right, 1 wrong (two bounds on one
      column, a near tie: 13.26 hash against 13.7 loop where the engine loops). Since the comparison copies are
      counted the costed search answers all 400 as the engine does. exact cost ties the engine's float sums
      break otherwise (one in 2000 generated; since 2026-12-24 compound indexes are priced - the leading
      segment, deeper through join equalities, the all-streams-active relationships, WHERE comparisons on their
      columns: 744 more answered over chain3 and 1000 generated, none wrong; since 2026-12-24 also ONs of
      several equalities - the unmatched conjuncts as filters, the river's closing filter: 743 more answered,
      none wrong; since 2026-12-24 two-table joins with no WHERE and first-rows mode too - 68 more as the
      engine; since 2026-12-24 compound indexes matched deeper with WHERE comparisons - 245 more; since
      2026-12-24 several comparisons on one indexed column - 187 more; since 2026-12-24 a WHERE match beside two
      indexed join columns - about 160 more; since 2026-12-24 a walk on the index the stream's WHERE matches -
      86 more, none wrong; since 2026-12-24 a join led by a navigated stream - every declined statement of the
      18 generated sets answered, none newly wrong; since 2026-12-24 several WHERE indexes on one stream, a
      unique equality among them - all 500 of 500 generated, 354 more, none wrong; since 2026-12-24 first-rows
      rivers after a pending sort - all 318 generated FIRST n joins), since 2026-12-25 views among the streams
      (flattened; not yet grouped, DISTINCT, sorted or nested views), explained plans of joins with a WHERE, a
      sort or a GROUP BY, since 2026-12-25 outer joins in longer chains with their inner joins ahead of the
      first LEFT JOIN and no WHERE), outer chains with an inner join after an outer one (a LEFT turned inner
      planned since 2026-12-26; inner joins after an outer prefix, with an inner head too, since 2026-12-26 -
      all 300 generated chains; not yet two free streams each reaching the other, rivers no one class links; all
      300 explained since 2026-12-26), with a WHERE on an optional side (one on the inner head planned since
      2026-12-25, its explained tree since 2026-12-25), the explained tree of one whose hash join buffers a
      nested join (the rest explained since 2026-12-25), FULL joins (those a WHERE turns LEFT or INNER, and
      two-stream ones it leaves FULL, planned since 2026-12-26; a FULL pair as one stream of a costed inner join
      and a FULL last link since 2026-12-26 - 251 of 300 generated; not yet a FULL link inside a longer chain, a
      hashed head under a FULL link, a WHERE comparison carried into a FULL river; explained trees of two-stream
      FULL joins and FULL last links since 2026-12-26, of chains a FULL pair heads since 2026-12-26, 220 of 300
      - not yet such a chain under a WHERE); MERGE; DISTINCT, subqueries, unions, INSERT / MERGE, a `?` filter.
- [ ] THE PLAN LINES since v0.5.105 (`qa/serve-real-planlines.sh`): one table's and those of a join of
      tables (`crates/opt/src/rivers.rs`) are the engine's. Left: a join with views, derived tables or subqueries among its
      streams (`joins.py .. views` and `.. queries` make such), NATURAL and USING; an explained plan from the same rivers,
      with its sorts and aggregates (left unanswered where the line was corrected); a tree of joins without a chain; the plan
      of an EXECUTE BLOCK and of `INSERT .. RETURNING (subquery)`; an aggregate DISTINCT over an index.
- [ ] THE INDEXES THE EXECUTOR READS (`crates/exe/src/bands.rs`): not those under an ICU collation, of FLOAT and DECFLOAT,
      of zoned times, nor partial ones; never two for one AND; a join's inner side is looked up by one number only
      (`open_by_keys`).
- [ ] The engine loses rows in a semi-join it hashes (`EXISTS (.. WHERE T.A = U.A AND T.F < ?)`, measured on 2182: nine
      outer rows of eleven); ours are all there. Gates write such a test as a value, not a condition.
- [ ] The TRACE service (`isc_action_svc_trace_start`, 33 refused starts, 26 tests on `act.trace`).
- [ ] A recursive CTE BESIDE another CTE (16 tests' first refusal) - left: a walk whose body reads ANOTHER CTE;
      a UNION over the walk describes `name: ID` where the engine says blank and nullable.
- [ ] PRIVILEGES. Left (`SQL SECURITY` in DDL - left: a service action by the database's owner or a role with
      the system privilege refuses (the engine asks the database); CREATE DATABASE granted in the security
      database; a list (`create view, create sequence`); `REVOKE ADMIN OPTION FOR`; GRANTED BY; GRANT / REVOKE
      on an object that is not there is a bare 42000. The engine runs a text WITHOUT caller privileges that the
      same session ran WITH them (its statement cache); here it refuses. `UPDATE .. WHERE EXISTS (SELECT 1 FROM
      T)` asks for SELECT on T here, not on the engine. The analysis is of the text: a new way to name a table
      needs a cell in the gate.
- [ ] REPORT UPSTREAM: `GRANT SELECT ON T TO PACKAGE P`, then `GRANT UPDATE (A) ON T TO U` is the engine's "bad
      ACL (293)" bugcheck (grant.cpp:2905, measured on 2182).
- [ ] REPORT UPSTREAM: the engine (2182) crashes when an `ALTER PACKAGE` has dropped the package's body and a
      function of it is then called in the same connection.
- [ ] CREATE TABLE AS (2026-12-19, `qa/serve-real-ctas.sh`), what is left: an ARRAY column; a LOCAL TEMPORARY
      table; an expression's COLLATION (`UPPER(A)` over UNICODE_CI makes a column of the set's default collation
      here); `WITH CHECK OPTION` after it is a bare refusal (the engine: -104 at CHECK).
- [ ] Met on the way (2026-12-19): a nested routine that reads or assigns a variable of the body
      around it, or is read by a FOR SELECT, is refused; `INSERT .. VALUES (1e0 / 0)` is refused
      (the engine: 22012 at execute); an undeclared variable in a body is a bare refusal (the engine: -206).
- [ ] OCTETS AND COLLATIONS (measured 2026-12-19), refused: a call's argument `x'FF00'` (not ASCII); RUNNING a
      routine whose collated slot is typed by a domain or a column, is an output, or meets a column, a pattern
      or a function (it is stored as the engine stores it); ALTER DOMAIN from a number to a text, or over an
      indexed column; a window over OCTETS keys with ties.
- [ ] BLOBS IN A ROUTINE'S INTERFACE: text that is not ASCII in a BLOB output, or a blob of it used in a body's
      expression, is refused; such routines run in the source interpreter only (the BLR executor has no blob
      values).
- [ ] PSQL FORMS STILL REFUSED (measured 2026-12-19): a subquery in a branch of a MERGE from a select; a
      select-list subquery of an outer derived column alone (`(SELECT B.V FROM RDB$DATABASE)`); a trigger run
      from its BLR that draws a generator or reads a collated column; a trigger that fires itself more than
      eight levels deep (the engine: 1000, then 54001); a join or a subquery in a branch of a view's UNION; a
      condition as a CASE's value (`THEN X > 0`); a DOUBLE or an INT128 beside a text in a plain SELECT's UNION;
      a subquery as a condition of its own that refers to the outer row, and the 22000 of one that is not
      BOOLEAN; a literal with a region (`TIMESTAMP '.. Europe/Paris'`) in a body; a view of a column whose name
      is a context word (`"CURRENT_DATE"`); `ALTER DOMAIN` from a zoned type to text; a column of `RAND()` or
      `GEN_UUID()` referred to twice outside its derived table or view (the engine draws again at each
      reference), a GROUP BY over one, an IN list or `MAXVALUE` of one, `GEN_UUID(?)`; a subquery in RETURNING,
      and RETURNING on a positioned UPDATE or DELETE; a recursive CTE joined to a table by USING; a cursor's
      column beside an aggregate (`INSERT .. SELECT MAX(ID), C.ID FROM T` under `AS CURSOR C`); a subquery
      inside the expression item of a scalar subquery, and an expression over an aggregate in an IN / ANY
      subquery; `EXECUTE STATEMENT (..) (NEW.ID) INTO NEW.X`. A range loop's compile errors (an unknown
      variable's -206, a missing DO's -104, a label used twice) are a bare 42000.
- [ ] AN OLDER CLIENT LIBRARY CANNOT ATTACH (found by CI, 2026-12-16): the GitHub runner's own
      `libfbclient.so.2` (Ubuntu 24.04's package, not this build's) fails every python-driver attach to
      fcwire with "Invalid clumplet buffer structure: path length doesn't match with clumplet", while the
      same library attaches to the engine. `ClumpletReader::getPath` is read for the server's plugin list
      and key types (`remote.cpp`): something this server sends there is one byte off for a stricter
      reader. Reproduce with that package's library and compare the accept data byte for byte.
- [ ] Service starts not framed (21): trace sessions (action 22), validate / repair, `local_backup`.
- [ ] `SELECT COUNT(*) FROM T WHERE 1 = 0`: the interpreter's planner scans the table first (0.12 s; the engine
      1 ms).
- [ ] `EXCEPTION <name>` in the compiled executor (blr_abort with blr_exception*, blr_raise): a procedure that
      writes and raises is interpreted, 40 to 60 us a statement; and WHEN with a named condition (only ANY is
      converted).
- [ ] `INSERT .. SELECT .. FROM GENERATE_SERIES(..) AS G(X)` is refused.
- [ ] Refused or different, found with the conditions asked before a row is read (2026-12-28): a view over a
      UNION of a literal beside COUNT(*); `FIRST (1/0)`; `'x' = 1`; `LEFT JOIN E ON 1/0 = 1` over an empty E
      (the engine raises).
- [ ] An engine bug, not copied: `X > ALL (SELECT .. WHERE 1 = 0)` is FALSE on 6.0.0.2182 (ALL over no row is
      TRUE), also where the condition reads only the outer row; `<> ALL` and `NOT IN` are right.
- [ ] Loops over what their body changes, left of `qa/serve-real-loops.sh` (2026-12-28): with a SUSPEND in the
      loop, a join and an ORDER BY in index order over the table written (the plan decides what is fetched
      when), and rows the loop stored itself (their place on the page: a line of a backed-out version is used
      again); an explicit cursor sees every change at once (`csb_unstable`), the interpreter's sees none.
- [ ] An error after a SUSPEND leaves the work done before it, and a handler undoes no more than the engine's -
      left: a procedure that writes and raises, read by another routine's loop (`FOR SELECT R FROM P INTO R DO
      SUSPEND`): the interpreter runs that, and undoes all of it.
- [ ] A derived table with an aggregate and a subquery in its own WHERE is refused by the BLR compiler
      (`derived_body`: the subquery's contexts come before the aggregate's, as in a statement's own aggregate).
- [ ] Declared cursors (positioned writes, SCROLL, WITH LOCK, every query form, rows read as they are fetched:
      done 2026-12-29, `qa/serve-real-cursorforms.sh`). Left: a positioned write past the last row (the engine
      writes the last row again) and RETURNING of a record already erased, both refused; a cursor over a join,
      or with a subquery, still gives the rows as they were at OPEN when the body writes them; the source
      interpreter reads all of a cursor at OPEN; `ORDER BY` an aggregate's name or with COLLATE; the engine's
      -104 for a column without a name (a general refusal here); a variable of a join's or a grouped query's
      condition that changes while the cursor is open. Not copied: the engine's `no current record` when a
      sorted row's key was changed since.
- [ ] A BIGINT compared with a decimal literal (`B < 1.5`): the engine brings both to the finer scale in 64 bits
      and raises 22003 for a value past 9.2E18 / 10^scale; the comparison is answered here.
- [ ] Statements nested deep in a body: the engine has no limit for IF and WHILE (2000 here, a loop counted
      twice), and refuses more than 256 contexts (`Too many Contexts of Relation/Procedure/Views`), which are
      taken here.
- [ ] Joins that are still collected before they are read: FULL joins, a join that feeds a sort, and one whose
      loop changes a variable the join reads (inner, LEFT and RIGHT joins under COUNT, SUM, GROUP BY, FIRST n,
      FOR loops and INSERT .. SELECT are walked a row at a time).
- [ ] `CAST(12345 AS VARCHAR(3))` and `INSERT .. VALUES (12345)` into such a column of a multi-byte set give
      22018; the engine gives 22001 there (a number that has the bytes and not the characters), as compiled
      bodies do.
- [ ] A computed column that names a column declared after it is accepted here; the engine refuses it (-206).
- [ ] Assigning a computed column in CREATE PROCEDURE or CREATE TRIGGER is refused as "Dynamic SQL Error",
      without the engine's "attempted update of read-only column" and its line about the BLR (a block has the
      engine's text).
- [ ] A compiled write to a table with an index on an expression runs in the interpreter.
- [ ] A `MERGE` with RETURNING as a statement of its own, one into a view, and one bound a CHAR, DECFLOAT, zoned
      or INT128 value run a statement per row of the source (`merge_exec`); the others are compiled
      (`merge_compiled`).
- [ ] A double literal into a NUMERIC(38) variable is 10.07 for `10.075e0`, the engine's 10.08; as a procedure
      argument the other way round. `P(1e300)` and `P(CAST(7.5 AS DOUBLE PRECISION))` are refused as arguments.
- [ ] Parameters still refused: a subquery with one in HAVING; `MAX(N) + ?` with a GROUP BY and `SELECT DISTINCT
      ?, ? + 1` in an INSERT .. SELECT; `-?` in a UNION; `SUM(N * ?)`; several long texts under one `*` or `/`
      of mixed kinds.
- [ ] Parameters read otherwise (`qa/paramstmt.py`, OPEN): `I IN (?, ? + 1, ?)` ['1.1'] - the engine casts every
      item to the list's common type; `N38 < 10 / ?` with a text of 30 digits; `N38 = -? * 2` ['1e-400'];
      `IIF(DF > ?, 1, 0)` over a DECFLOAT with ' 3 ' or '1e400'.
- [ ] `MERGE .. USING (SELECT 1 X FROM RDB$DATABASE) .. SET I = ?` is refused at prepare. A text that is no
      number in a literal or an expression of an UPDATE into an INT128 column says "Dynamic SQL Error" and not
      22018.
- [ ] `UPPER(COALESCE(?, S))` is refused. Through a view with a trigger `SET N = COALESCE(?, 0)` [' 2.5 ']
      stores 2.50 into a NUMERIC(9,2), the engine 3.00; `SET SM = ..` ['1.999999999 '] raises, the engine stores
      2.
- [ ] `SET F = ..` of a FLOAT column in a block is not compiled. DOUBLEs below 2.2e-308 are 0 in the engine; a
      literal `7e-300` in an INSERT .. SELECT is refused.
- [ ] An EXISTS in an UPDATE or DELETE over two keys, or with a join, OR, BETWEEN or a quoted text in it, still
      runs for each row (`corr_whole_text` takes one table and plain conjuncts).
- [ ] In a branch of a MERGE: `IIF(EXISTS (..), ..)` and `CASE WHEN EXISTS (..)` as a value, `IN (<a UNION>)`
      and a subquery in RETURNING are not compiled. A `?` of a subquery that no row asks for is converted all
      the same (`U.N < 'x'` raises here).
- [ ] QUOTED NAMES WITH PUNCTUATION AND SPACES - left: a FOR SELECT cursor with such a name in a trigger that is
      interpreted; an error over a renamed table names the constraint's index (`RDB$3`) where the engine names
      `CHECK_2`.
- [ ] A text literal in a trigger's or a procedure's body: the engine records a dependency on the character set
      (`UTF8`), this server none.
- [ ] `RDB$GET_CONTEXT` under a UTF8 attachment is described as 1020 bytes, 255 on the engine. `GRANT SELECT
      (<column>)` is refused by both, here without the engine's "Token unknown".
- [ ] A `?` in a subquery over one derived table (`FROM (SELECT ..) D WHERE EXISTS (.. U.N < ?)`), and in
      subqueries of both the select list and the WHERE of a join.
- [ ] `CAST(<a BLR blob> AS BLOB SUB_TYPE 0)` gives the readable text of the BLR; the engine gives the bytes.
- [ ] `EXISTS (.. COALESCE(U.N, ?) < ? + 1)` is refused.
- [ ] `WHERE EXISTS (.. 10 / U.Z ..) AND ID > ?`: the engine asks `ID > ?` first and may not divide by zero.
- [ ] An INSERT or a DELETE of one row with its commit takes 26 ms here, 13 on the engine: one sync more.
- [ ] A server killed while a table grows can leave pages in a pointer page that `gfix` calls errors (v0.5.93
      did, in the second of its rounds); not seen since the flush orders data pages, and not looked for in the
      taking of pages itself.
- [ ] Not collected at a transaction's end: tables with an expression or partial index, system tables, a
      savepoint undone inside a transaction (until it ends).
- [ ] `MERGE .. RETURNING` into a view is refused where a branch deletes or a trigger writes.
- [ ] The executor does not read `CURRENT_TRANSACTION` (blr_internal_info 2); CURRENT_CONNECTION it does.
- [ ] `UPDATE T SET ID = ID + 1` that ends in a duplicate key reports the rows of its whole pass and not those
      before the row that failed ("Records affected" after an error; the engine: 0).
- [ ] Subqueries beside aggregates: inside an aggregate (`MAX((SELECT ..))`), inside a CASE, one that is also
      the ORDER BY key, and in a UNION refuse in stored bodies.
- [ ] The product of two scalar subqueries is described BIGINT where the engine has INT128 (NUMERIC times
      NUMERIC the reverse).
- [ ] A derived table with a WHERE of its own beside an outer EXISTS refuses (42000).
- [ ] `ORDER BY A.K` where an alias K is something else and A.K is only part of an item (`SELECT A.K + 0 ID,
      A.ID K ..`).
- [ ] A text into a number, in a body: `'0x1F'` is 31 for the engine and 22018 here; `EXECUTE PROCEDURE
      P('1.5')` into an INTEGER parameter is 2 and an error here (`'x1'` is refused in other words).
- [ ] An error inside a stored function that a compiled block with a loop calls lacks its `At function` line.
- [ ] An EXECUTE BLOCK with a BLOB output refuses non-ASCII text, a domain as the output's type, and a FOR
      SELECT over a procedure that returns a BLOB.
- [ ] Which side of an AND / OR is asked first where one raises (`A = (<two rows>) OR B = 1`): the engine orders
      by cost.
- [ ] Views expanded from `RDB$VIEW_BLR` on the compiled route - left: `WITH` in a view, `FIRST (<expression>)`,
      DISTINCT beside a subquery in its list; an aggregate's expression (`COALESCE(MAX(K), 9)`) on an outer
      join's empty side where the wire's plans answer it (collated tables: `view_pad`); `ORDER BY ID DESC` over
      an ascending index with a WHERE; `MIN(ID), MAX(ID)` together; MIN / MAX with a WHERE. (FIRST n in an
      index's order, and MIN / MAX alone, read one end: 2026-12-28, `qa/serve-real-indexends.sh`.)
- [ ] `CREATE VIEW` refused at a column's BLR or at the select (~35 over `V_TEST`, `V_CHECK`, ...), and
      everything that reads the view after.
- [ ] THE ORDER A SELECT LIST'S SIDE EFFECTS RUN IN (measured 2026-12-27 on 2182): a top-level SELECT computes
      its items LAST TO FIRST, each item left to right - `select FG(1), FG(2), FG(3)` over functions drawing one
      generator answers 3, 2, 1. A body's FOR SELECT / INTO, INSERT .. VALUES and INSERT .. SELECT go first to
      last. Plain GEN_ID items already do both here; stored functions run first to last in a top-level SELECT.
      Also: `coalesce(A, gen_id(G, 1))` in a body is stored and fails when run, IIF over a draw refuses at
      CREATE.
- [ ] INDEX BANDS LEFT (2026-12-27; the rest are in `qa/serve-real-indexband.sh`): SIMILAR TO by its literal
      prefix, a prefix of blanks alone, a NULL inside an IN list, an equality under NUMERIC-SORT, a prefix that
      is not ASCII; an IN list beside an OR prints its index once per item. The engine's compound index under
      UNICODE_CI loses rows for `> 'abc'` (its scan finds them): recorded there, not converted.
- [ ] A CHAR column under a NO PAD collation: the engine's duplicate check counts its blanks in BYTES
      (cmpRecordKeys reads the raw field), its index keys and comparisons in characters - so a unique (CHAR(6)
      NO PAD ACCENT INSENSITIVE) holds both 'a' and 'Á' there. Here the second is a duplicate.
- [ ] `SELECT 'x' o, (SELECT LIST(S, '') FROM U) c, A FROM P` over a procedure and `INSERT INTO R SELECT LIST(S,
      ''), 0 FROM (SELECT S FROM U)`: a bare 42000 here (2026-12-27).
- [ ] SPEED: a comparison over an ICU collation builds a key per row (1.7x the engine, 2026-12-27): compare
      without one.
- [ ] Collations, refused: `_ISO8859_1 'a' COLLATE X LIKE ..` in a view; a UNION in a view with a collated column
      beside a literal or an expression (`unify_union` in `dsql`); `X COLLATE C IN (SELECT <collated column> ..)`; a variable of a collated column's type in EXECUTE BLOCK;
      as the first base over another set's `<CS>_UNICODE` by `FROM SYSTEM.<name>` the engine's -204 is a plain
      refusal here. A domain column with its own COLLATE reads as its domain's in every query (the engine's way); a
      COALESCE over one is typed by the domain too, where the engine casts to the column's.
- [ ] `ALTER COLUMN .. TYPE <domain>` of a domain that is NOT NULL or has a CHECK refuses (the rows are to be checked).
- [ ] `MERGE` / `UPDATE OR INSERT .. VALUES (DECODE(..)) .. RETURNING V || '|'`: the engine returns the value in the width of
      the DECODE's type, this server as it is stored.
- [ ] Left by text outside ASCII in compiled bodies (v0.5.104): a request where several character sets meet (the executor
      carries text without its set: two of the upstream `dtt` tests, and NONE or ISO8859_1 bodies); `RDB$ERROR(MESSAGE)` in
      a trigger; `RDB$ERROR` outside a body is -206, the engine's is -104 at the word; an error through a trigger of the
      system's that a user's trigger raised under it (ON DELETE CASCADE) is the source path's.
- [ ] Left by the declared temporary tables (v0.5.103): `RDB$DB_KEY` as an output; the plans of a block's own selects
      (`SET PLAN` over EXECUTE BLOCK); an autonomous transaction under a handler, over the database's tables, or where
      transactions have triggers; `PUBLIC.T` beside a declared `T`; a second table of the routine around in one nested
      body (the engine 2182 ends on it); more than 1024 tables (2182 stores a body it cannot run, later builds say so);
      outer variables and parameters in nested bodies.
- [ ] Left by the national collations (v0.5.101): MULTI-LEVEL=1 with CASE INSENSITIVE (stored, a column of it
      refuses: its sort key says more than its equality); SIMILAR TO under one that folds; a DISTINCT whose
      WHERE reads another column (which spelling survives); CONTAINING over a NEXT or DOS437 column of letters
      without a capital in the set (22018 on the engine, answered here); under the ICU ones an empty string beside one of characters that
      weigh nothing (U+0080): equal, and apart in a sort, a DISTINCT, a join and a unique index.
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
- [ ] COLLATE: a blob column of a narrow set takes none (it was dropped silently until 2026-12-19).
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
- [ ] The explained plan (`isc_info_sql_explain_plan`): answered for one table, aggregates and the joins above;
      since 2026-12-24 for costed joins of any shape - nested HASH rivers, three-way chains with a HASH - with a
      WHERE, under a Sort (FIRST n refetching), led by a walked index, beside other indexes or not, down a
      descending index too (9,116 of 9,118 generated statements; the 2 wrong are opt's known plan misses), and
      with a WHERE beside a GROUP BY or a lone MIN / MAX, its sort record of fields of any width.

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
      - [ ] A BODY'S STATEMENT IS PLANNED AT EVERY ITERATION (`psql_plan_into`: three lint scans and
            the planner, about 65 us a turn against the engine's 3 us). It wants planning once per
            body statement, with the variables as parameters
      - [ ] A SCAN DECODED EVERY FIELD OF EVERY ROW (`scan_relation`, `present_record`) - left: the row
            MATERIALISED: an image `Vec`, a row `Vec`, an `Arc` and a binding `Vec` per row, built and freed
            before the aggregate reads them (3.3 ms on the engine). It wants a streaming record source, not a
            collected one

## The executor and the page writer (`exe`, `ods::dpm`), left

Measured 2026-12-13 to 2026-12-15 where no other date is given.

- [ ] `apply_changes`: entries of system relations and of expression and partial indexes after a collection;
      unique, key, expression and partial indexes of the plain writer; two triggers of one sequence on one
      event, a key two foreign keys refer to.
- [ ] A string with a clock word ('NOW', 'TODAY') or a year out of range given to a date column refuses in
      compiled code.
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
- [ ] A writing procedure served by the executor (`qa/serve-real-exeprocwrite.sh`), left: an own version of an
      older format; a dead deleted stub among stacked dead versions, and more than eight versions over the one
      read; a procedure that raises, read by a SELECT; a generator SET pending in the transaction; the place of
      an error in a function, a trigger or a nested routine; a row another writer holds (the engine waits, here
      the route declines).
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
- [ ] three divergences `qa/serve-real-boundvalue.sh` records, older than it: a DECFLOAT(34) target
      over `POWER(I + 1, 0.5)` / `MOD(I, 3) / 3.0` refuses; `MOD(I, 2) || '/' || ROUND(N * I, 0)`
      with N NUMERIC(9,2) concatenates 8.00 (the engine 8); `ABS(I) + (SELECT V FROM T WHERE ID =
      :I)` in a body refuses
- [ ] A bare `?` as a function's argument (`qa/serve-real-funcparam.sh`), left: the output over a NOT NULL slot
      described nullable; the engine's -804 *Data type unknown* where its callbacks leave a `?` untyped, and for
      `SELECT ?`.
- [ ] Two large memberships ANDed (`G IN (SELECT ..) AND X IN (SELECT ..)`, 19 x 600 keys) pass the cap of the
      condition's normal form and are refused.
- [ ] A temporary table's rows are in the shared file and deleted when the last attachment leaves: two
      attachments see each other's committed PRESERVE ROWS.
- [ ] The cross-engine roadmap ([docs/cross-engine-roadmap.md](docs/cross-engine-roadmap.md)) in its order:
      request fixtures, the conversion functions, then the auth plugin and the provider.

## Speed (`qa/bench.sh`)

Beside the engine on 20,000 rows: whole-table counts, attachments and small rolled-back updates are faster here,
index ranges and key lookups about 1.5 to 2 times slower. Read ratios from a quiet machine only.

- [ ] A stream's rows are built whole before they are filtered: a full scan with a WHERE costs 1.7 to 1.9 times
      the engine's. Decode what the condition reads, filter, then the rest.
- [ ] A correlated subquery's cost per run: the relation resolved, its formats and columns cloned, the TIP read
      again.
- [ ] A loop over a cursor in a routine, 1.4 times the engine; a call of a stored function, twice.
- [ ] A one-row INSERT or DELETE with its commit makes one sync more than the engine (26 ms against 13).
- [ ] What the interpreter still runs per step: variables other than integers in an expression it plans again
      (`eval_raw_scalar_to`), conditions (`eval_raw_cond`).
- [ ] CREATE OR ALTER PROCEDURE in a large schema (131 ms, the engine 53): RDB$FUNCTIONS read per statement, the
      old parameter domains found by whole walks.
- [ ] The first use of a user's functions in an attachment loads every signature, one catalog pass per function.
- [ ] A timer inside the process for `qa/bench.sh`: `isql`'s start-up noise spoils a row now and then.

## OLTP-EMUL (`qa/oltp-emul.sh`)

The engine project's own workload, https://github.com/FirebirdSQL/oltp-emul: many sessions over a business schema.
Weekly in `oltp-emul.yml` and on the status page. The engine builds all of the schema. Here, measured 2026-12-27:
161 statements refused, 54 of 57 tables, 58 of 99 views, 40 of 117 procedures, 16 of 32 functions.

- [ ] Its schema built whole. Left, by weight: `FOR WITH .. AS` (several CTEs, recursive ones, CTEs over CTEs)
      and derived tables over derived tables in bodies; views whose FROM is a derived table over a join, a UNION
      with a branch over a join, a view over a procedure (measured: RDB$VIEW_RELATIONS context type 2, a type-5
      dependency, blr_procedure2 with a context); an aggregate over an expression of several columns of a join;
      `DELETE / UPDATE .. WHERE CURRENT OF` a FOR's cursor over a join; `gen_id(G, FN())`; a cursor declared
      over an expression; MON$ views.
- [ ] One session runs the workload to the end with the engine's table contents.
- [ ] Many sessions, then the score beside the engine's.

## Formal verification (`qa/verify.sh`, docs/formal-verification.md)

In the order of what a mistake would cost.

- [ ] What is left of the readers: the header page and its clumplets (`store_clumplet`), the BLR reader, and the
      places that index a page with `u16_at` / `u32_at` by a count or an offset the page gave (`ddl.rs`,
      `dml.rs`).
- [ ] A record that names a format its table has not is an ERROR: `Format 0 missing for relation "PUBLIC"."T"`
      (HY000, after the rows before it; `VIO_record`). Here it is a row of NULLs, counted by COUNT(*). Measured
      2026-12-19 on a data page whose `dpg_count` was set to 65535: the bytes of the records are then read as
      directory entries. The lookups are in a dozen scans of `server.rs` and `exe`; they want one function.
- [ ] `format.rs`: a record encoded is decoded as the same values, type by type.
- [ ] Index keys, the rest: compound keys (the marker bytes), strings through a collation, INT128 and DECFLOAT.
- [ ] Decimals: INT128 and DECFLOAT encode / decode, rounding at the ends of the range.
- [ ] The lock TABLE, not only its matrix: after any short sequence of enqueue, convert, dequeue and expire no
      two incompatible modes are granted, and nobody waits for a lock that is free.
- [ ] Careful write (`cch::careful_plan`): after a crash at ANY point of the write order, no page on the disk
      names one that was not written.
- [ ] The protocols, as a TLA+ model checked by TLC: commit and rollback against the TIP (who sees what, no lost
      update), the two-phase commit and limbo, a writer beside a sweep.

## Decisions waiting for an owner

- [ ] **Six gates pin laws of a newer engine build** (6.0.0.2196) than the reference (6.0.0.2182):
      `ddlsavepoint`, `ddltx`, `savepointtx`, `gencomp`, `gendurable`, `explit`. Install that build, or turn the
      cells back. Until then `qa/known-red.txt` lists them as `engine-build`.
- [ ] Legacy_Auth: implement or declare out of scope.
- [ ] gpre / qli: in or out of scope.

## Upstream reports

- [ ] Watch #9158: when fixed, promote the five pinned divergences of `qa/serve-real-nanrow.sh` section 6.
- [ ] Candidate (not filed): the engine's statement cache reuses a prepare-time fold made under another
      `SET DECFLOAT ROUND` mode (same text, one session, two modes).
- [ ] Candidate (not filed): a parent DELETE leaves a dangling child when a second partnership on the same
      parent index holds the key behind an empty CASCADE one (re-measured 2026-12-12; this server refuses).
- [ ] Candidate (not filed): `ALTER TABLE .. DROP <column a CHECK names>` answers *no current record for fetch
      operation*.
- [ ] Candidate: node-firebird could not log in as SYSDBA with one installer-made SRP verifier (salt / verifier
      padding?) - needs the old `security6.fdb` to reproduce.
- [ ] Candidates (not filed, met 2026-12-28 to 2026-12-31): a hash join loses key 0 and rows where a SMALLINT
      meets a BIGINT; a join over grouped derived tables ends in *no current record for fetch operation*; the
      names of `CREATE VIEW V (A, B) AS SELECT * .. WITH CHECK OPTION` reversed; a MERGE's double match depends
      on the join order.

## Tests and tools

- [ ] The sweep's gates add up to about four hours of work (`qa/sweep-times.txt`), so at `-j 8` no sweep beats
      half an hour. The cost of a cell is its attachment (93 ms with an `isql` of its own, 2.7 in a shared
      session): next to judge many cells in one session are `fkaction`, `battery-exe-run-blr`, `planline`,
      `dmlcheck`.
- [ ] `qa/pretest.sh`: tests of single parts (opt, burp, the plan and message code) over small files with `cargo
      test`; the 64 old backups; a record of what it caught beside the sweep's.
- [ ] Scripts beside the gates that are red by hand (2026-12-13): `qa/lck-table-dump.sh`,
      `qa/cch-crash-harness.sh`, `qa/auth-srp.sh`. Diagnose each, then take it into the sweep.
- [ ] The QA client moved to node-firebird 2.27, with a full sweep under it first.
- [ ] A gate should try the engine again when a loaded engine refuses a connection, but never run again a
      statement that may have been executed.
