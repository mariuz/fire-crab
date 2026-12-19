# Roadmap

*Live document, rebuilt 2026-12-12. This page is the plan and the open
backlog, nothing else. The narrative of how every closed item got closed -
each slice's laws, probes and recounts - is frozen in
[`roadmap-ledger.md`](roadmap-ledger.md) (2026-08-20 to 2026-12-11) and,
before that, [`roadmap-history.md`](roadmap-history.md); the commit and the
gate named beside an item are the record. The per-phase rationale is
[`full-conversion-plan.md`](full-conversion-plan.md)
([shared doc](https://claude.ai/code/artifact/b21b5433-02ee-42ef-9918-c9d8177a2d5e)).*

The rule that produced all of it still holds: *what does the engine do
here?* - measured, then converted, then gated in both directions. Where the
answer is not known, the server REFUSES; it never guesses. Wrong answers
rank above refusals: a refusal is safe, a wrong answer is not.

## Where it stands

| | |
|---|---|
| reference engine | LI-T6.0.0.2182 (`/opt/firebird`) |
| code | 14 crates, 273k lines of Rust; `crates/wire/src/server.rs` is 165.6k of them (61%) |
| gates | 550 `qa/serve-real-*.sh` gates in the sweep, 28,829 cells (2026-12-13): 536 differential gates and fourteen batteries behind `serve-real-battery-*.sh` doors (`dsql-*-blr`, `exe-run-blr`, `blb-*`, `opt-*`, `svc-*`, ...) |
| full sweep | 2026-12-12, slice 73: **19.7 min** at one gate per core (8); 25,485 cells agree; 95 red lines in 12 gates, **all recorded** in [`qa/known-red.txt`](../qa/known-red.txt) - 86 of them in six gates that pin laws of engine 6.0.0.2196 (an open decision, see `TODO.md`) |
| BLR route | on by default; 7,629 of the sweep's 19,717 traced SELECTs (39%) are served by `dsql` → BLR → `exe`, the rest fall back to the interpreter |
| backlog | 184 open bullets re-measured 2026-12-12: 68 live, 34 narrowed, 33 stale (struck), 37 notes, 12 not probed |

Nothing below is carried over unmeasured: an item is here because it
diverged from the engine on 2026-12-12, or because it could not be probed
and says so.

## The plan, in order

**Order:** 0 → 3 → 4 → 7–9 (plus the parts of 10–13 applications hit) →
14–16 → 23–24 → 17–22.

### Phase 0 - stop depending on the C++ engine: DONE

1. ~~Create databases natively~~ - done 2026-11-20. `op_create` assembles
   the catalog itself (the `INI_format` epic, seven slices:
   `catalog_init` / `_format` / `_rows` / `_index` / `_runtime` /
   `_remaining` / `_assemble` in `crates/ods`); the engine's template files
   are deleted and the server runs with no Firebird on its PATH
   (`qa/serve-real-nativecreate.sh` 71).
2. ~~Choose one reference engine build; re-measure the backlog~~ - done
   2026-11-05: the reference is **LI-T6.0.0.2182** (`/opt/firebird`). The
   backlog was re-measured then (34 bullets) and again on 2026-12-12 (the
   whole ledger - see "Open backlog" below).

### Phase 1 - architecture (the largest risk)

3. **Move SQL execution out of `wire`** - IN PROGRESS, 73 slices.
   Target: `dsql` compiles every statement to BLR, `opt` plans it, `exe`
   runs the record sources, `wire` is protocol only. Today `server.rs` is
   still 165k lines (61% of the Rust), but a SELECT no longer has to run
   there: **the BLR route is ON by default** since slice 13 (`3356c9b`,
   2026-10-06; `FC_EXEC_SELECT=0` turns it off, `FC_EXEC_SELECT_TRACE`
   names every decline). `dsql` compiles the statement as
   `FOR <select> INTO .. DO SUSPEND`, byte-identical to what the engine
   stores for the same text, `exe` serves it from its record sources, and
   the interpreter answers every decline - so a gap is a slower path, never
   a wrong answer.

   What the route covers (slice numbers; the laws of each are in the
   ledger and in `qa/serve-real-exeselect.sh`, `qa/dsql-proc-blr.sh`,
   `qa/dsql-view-blr.sh`, `qa/exe-run-blr.sh`):

   | area | slices | state |
   |---|---|---|
   | scalar types end to end | 1-2, 5-8, 10-11, 14, 38, 40, 57, 64 | exact numerics, temporals, text in its own set and the attachment's, DOUBLE / FLOAT, BOOLEAN, INT128, DECFLOAT (arithmetic, ordering, grouping), BLOB and WITH TIME ZONE outputs, zoned and relaxed temporal literals |
   | parameters, visibility, sources | 3, 4, 9, 13 | bound `?` (declined where the move would change the value), system relations, the transaction's own uncommitted view and snapshot, index retrieval for equalities and ranges, hashed INNER-join equalities |
   | the select list | 12, 15, 17, 20, 22, 41, 58-61, 70-71 | aliases, `*`, every system function (`blr_sys_function`), pure stored functions, boolean items, DECODE, QUARTER / TIMEZONE_* parts, BIT_LENGTH, AT TIME ZONE / AT LOCAL |
   | sorting and grouping | 16, 39, 43, 67 | NULLS FIRST / LAST, the engine's sort-record tiebreak, GROUP BY aliases / calls / positions, GROUP BY a DECFLOAT |
   | aggregates | 15, 19, 32-36, 55, 63, 66, 72, 73 | FILTER (also over expressions), aggregates inside expressions and derived tables, the statistical family, LIST with WITHIN GROUP, the ordered-set percentiles, the hypothetical-set ranks |
   | windows | 18, 21-28, 37 | over an aggregate, composed with ORDER BY / functions / expressions / derived tables / COLLATE, over a join |
   | derived tables, joins | 16, 19, 44, 62 | nested rses, JOIN .. USING, joins inside derived tables |
   | UNION | 29-31, 42, 45-46, 65 | ORDER BY, branch-type unification (also DECFLOAT), UNION as a derived body, branch expressions, branch FIRST / SKIP / DISTINCT |
   | WITH RECURSIVE | 47-54 | limits, the outer select, aggregates and joins over the recursion, twin towers, the subquery allocation order |
   | decimal math | 68-69 | SQRT / POWER / EXP / LN / LOG10 / LOG over DECFLOAT and INT128 operands |

   **What still declines** (the sweep of 2026-12-12 with
   `FC_EXEC_SELECT_TRACE`, 12,088 declines by reason - the gates are
   adversarial, so this is where the edge is, not a usage profile):

   | declines | family |
   |---|---|
   | 2,123 | a collated or codepage relation / output (exe orders text by code point only) |
   | 1,930 | text in the attachment's set, non-ASCII beside NONE / OCTETS bytes |
   | 1,755 | bound parameters: a value the slot would round, a parameter type, a conversion |
   | 1,589 | the compiler: a statement `dsql` does not compile yet (`at compile`, `compile shape`) |
   | 742 | a text literal against a non-text column |
   | ~650 | CAST at execute (target type, text↔number for this value) |
   | 393 | windows outside the converted shapes |
   | 225 | generators |
   | 183 | views |
   | 153 | computed blob outputs |

   **Next on item 3, in order:**
   1. **Collations and codepages in `exe`** - the largest decline family:
      the sort key and comparison of a collated / single-byte column
      (`ods::intl` already has the tables the interpreter uses).
   2. **CAST at execute** - the remaining target types and the
      text↔number conversions, with the engine's errors.
   3. **Bound parameters the slot rounds or converts** - move the
      prepare-time MOVE into `exe` with the engine's rounding.
   4. **Text in the attachment's set** - transliteration of outputs and
      literals beside NONE / OCTETS bytes.
   5. **The compile census again** (slice 15's method): bucket the 1,589
      compile declines and convert by size.
   6. Expression keys for the hypothetical-set ranks (the cast target is
      the key expression's descriptor - refused today, slice 73).
   7. Then the families that have not started: **DML** (INSERT / UPDATE /
      DELETE / MERGE through BLR), **PSQL** bodies, and only then deleting
      interpreter code - `server.rs` has not shrunk yet, and item 3 is not
      done until it does.

4. **Concurrency** - open. The typed lock series (`jrd/lck.cpp`) for
   per-row writer conflicts, `-w` wait-for cycles, `PIO_open` file locking,
   a lock table shared across processes (Classic / SuperClassic).
5. **Page cache eviction** under memory pressure - open.
6. **Background and cooperative GC** - open (today only `gfix -sweep`
   collects).

### Phase 2 - depth in existing subsystems (wrong answers before refusals)

Every line below was re-measured against the reference engine on
2026-12-12; the per-item evidence is in "Open backlog".

7. **SQL surface.**
   - Wrong answers first: ~~an invariant that raises beside an indexable
     branch~~ (closed 2026-12-12, `qa/serve-real-condstream.sh`; views
     and derived tables left); ~~a `BEFORE UPDATE` trigger
     that moves a referenced key~~ (closed, `qa/serve-real-fktrigkey.sh`); UTF8's
     default collation pads where this server trims; the codepage-hole
     store; the signed DECFLOAT zero from a negated literal; GROUP BY a
     DECFLOAT NaN; `CURRENT_TRANSACTION` before the first write.
   - Still refused: `WHERE CURRENT OF` a DECLAREd cursor, and `RDB$DB_KEY`;
     a mixed multi-clause `ALTER TABLE`; scalar subqueries over FLOAT /
     DOUBLE / temporal / DECFLOAT; RANGE offset frames over a non-integer
     key; forward and multi-member recursive CTE shapes, a quoted CTE name;
     `TSTZ + n`; `LOCALTIME(n)`; a generator under IIF / CASE / AND-OR;
     `NEXT VALUE FOR` in PSQL; an impure call in DML.
   - `RDB$DEBUG_INFO` for routines, so errors carry line and column; and
     the bare `42000 Dynamic SQL Error` where the engine names the cause
     (-206, HY000, 23000 - see the message list).
   - Closed since the last plan: `OVERLAY`, `BIT_LENGTH`, `ASCII_CHAR`,
     `CAST AS BOOLEAN` (the engine refuses it too), `ROWS` / `ORDER BY` on
     searched UPDATE / DELETE, views over BLOB columns, referential
     actions on the parent's DML, exponent literals into DECFLOAT.
8. **Optimizer.** `cheaperThan`; merge join; RIGHT/FULL inside a chain
   without RAM; descending compound index scans; HAVING plans. **`SET
   PLAN` prints nothing here** - until it does, no plan bullet can be
   measured through isql (the plan gates read `fcopt`).
9. **Refused DDL** (all re-measured refused): USER (and `SEC$`, gsec),
   SHADOW, SCHEMA (a second user schema is unreachable), PUBLICATION,
   `ALTER DATABASE SET LINGER`, EXTERNAL CONNECTIONS POOL, `DECLARE
   FILTER`, external tables, LOCAL TEMPORARY TABLE, `CREATE VIEW .. WITH
   CHECK OPTION`, `CONSTRAINT <name> NOT NULL` inline. (Agree today:
   `ALTER DATABASE SET DEFAULT CHARACTER SET`, GTT, COLLATION, MAPPING,
   PACKAGE.)
10. **Charsets/blobs.** The codepage hole (U+0000 on a UTF8 delivery, and
    the store this server accepts where the engine raises 22018); UTF8
    default-collation padding; `isc_bpb` transliteration; blob filters;
    array slices.
11. **Services.** REPAIR, VALIDATE, PROPERTIES, the user actions,
    `GET_FB_LOG`, trace, nbackup-as-a-service answer *feature is not
    supported*; `action_db_stats` answers a MALFORMED status vector
    (new, 2026-12-12); per-action SPB grammar; gstat's data / index /
    record-version analysis; the service-manager restore of a backup
    holding a quoted lower-case domain fails outright (new).
12. **MON$.** System attachments (the engine lists 3 rows, this server
    1); `MON$IO_STATS` / `MON$RECORD_STATS` / `MON$MEMORY_USAGE` are
    empty; `MON$PARALLEL_WORKERS` is NULL.
13. **Auth.** Identity mapping, `op_cont_auth`, `Legacy_UserManager`;
    decide on Legacy_Auth.

### Phase 3 - subsystems that don't exist yet

14. System packages: `RDB$BLOB_UTIL`, `RDB$TIME_ZONE_UTIL` (both refused
    in every shape probed 2026-12-12; only `RDB$SQL.PARSE_UNQUALIFIED_NAMES`
    answers), `RDB$PROFILER` (native no-ops).
15. Batch / bulk insert API.
16. `EXECUTE STATEMENT ON EXTERNAL` (`jrd/extds`).
17. UDR, external engines, plugin loading.
18. Trace and audit (`jrd/trace`, ntrace).
19. Database encryption (CryptoManager).
20. Replication (`jrd/replication`).
21. Platform: `winnt.cpp`, XNET, raw devices, O_DIRECT.
22. External tables.

### Phase 4 - client side and tools

23. A Rust fbclient (`yvalve` + `remote/client`): ISC and OO APIs, C ABI,
    provider dispatcher.
24. Standalone isql, gbak, gfix, gsec, nbackup (today these exist only as
    server-side services; `fcstat` is the only tool).
25. gpre and qli: decide explicitly whether they are out of scope.

### Phase 5 - one engine inside the other

Every Firebird module runnable inside a Rust test beside its conversion,
and every fire-crab module loadable into the Firebird engine in place of
the C++ - module by module, with the state and next step of each:
**[cross-engine-roadmap.md](cross-engine-roadmap.md)**. Working today:
C++ snippets at four levels up to a live `thread_db` (DPM, B-tree, the
optimizer), `FC_CALL` (Rust beside the engine's code in its SQL), and the
first link-time replacement (the real engine decompressing every record
with `sqz.rs`). Next: request-level fixtures, the conversion functions,
then auth and the provider.

## Open backlog, re-measured 2026-12-12

Every bullet below was run on both servers (`qa/probe.sh`, a fresh
database per probe). `[severity, state]`: *live* = diverges as recorded,
*narrowed* = part of it closed and the rest is what is written under
*Today*. The trailing reference is where the item's history is
(`ledger:<line>` in [`roadmap-ledger.md`](roadmap-ledger.md),
`ledger:TODO` its appendix). The 33 bullets that no longer reproduce are
struck in the ledger's closing section.

**New on 2026-12-12** (found by the re-measure, not recorded before):

- **[live]** `SET PLAN ON` returns no plan text for ANY statement (the
  engine prints one) - every plan bullet below is unmeasurable through
  isql until it does.
- **[live]** `ALTER TABLE .. ALTER COLUMN .. TYPE` is refused when the
  column carries an index (performed on an un-indexed column).
- **[live]** a `SELECT *` view is unreadable after any `ALTER TABLE ..
  ADD` on its base table (wider than `ledger:7814` records).
- **[live]** the service-manager restore of an engine backup holding a
  quoted lower-case domain used by a column fails with an argument-less
  I/O error and leaves no file (`ledger:7714` recorded a silent rename).
- **[live]** `fbsvcmgr action_db_stats` on an unresolvable alias answers
  a malformed status vector (*Missing arg #1*).
- **[live]** with `SET DECFLOAT TRAPS TO`, inserting `CAST('NaN' /
  'Infinity' AS DECFLOAT)` is refused (the engine stores it).
- **[live]** a runtime error inside `INSERT .. SELECT` surfaces as a
  bare 42000 (the engine: 22012 / 22018, and the rows before the raise
  counted).
- **[live]** `WHERE E.N = 'x' OR T.ID = 1` over a LEFT join swallows the
  engine's 22018 (answers the row and ends cleanly).

- ~~a client that binds DECFLOAT natively is dropped~~ - **closed
  2026-12-12** (`qa/serve-real-dfnativebind.sh`, 82 cells, through
  fbclient with `qa/fbnative.c` - no newer node driver needed). The
  input-message parser knew neither `blr_dec64`, `blr_dec128` nor
  `blr_int128`, and an unknown dtype there drops the connection. They
  are slots now, and a DECFLOAT message compares AS A DECFLOAT whatever
  the slot was described as (the measured law: no narrowing to
  DECFLOAT(16), an Infinity is a value). The four gates that were red
  under node-firebird 2.27.0, re-run under it on the fixed binary, are
  back to their recorded state (455 cells agree; `numericwhere` keeps
  its one recorded line). Left, each pinned in the gate:
  - **[live]** a DECFLOAT message against a TEXT column compares as text
    here; the engine converts each row to DECFLOAT and raises at the
    first that does not convert.
  - **[live]** a DECFLOAT message stored into an INTEGER it does not fit
    (1e20, Infinity) is refused with a bare `Dynamic SQL Error` (the
    engine: *Decimal float invalid operation*).
  - ~~the client's OUTPUT type is ignored for a non-text column~~ -
    **closed 2026-12-12** (`qa/serve-real-outcoerce.sh`, 301 cells, with
    `qa/fbcoerce.c`). It was wider than the one case that found it: of
    56 (column type x asked type) pairs 49 differed - a broken stream,
    or a WRONG VALUE in silence where the two layouts are the same size
    (NUMERIC(9,2) 12.34 asked as a long read 1234; the engine: 12). Each
    row is now converted to the asked type as a CAST converts it, for
    the targets short / long / int64 at any scale, double, float,
    varying and text. Left:
    - **[live]** a BLOB source, and a temporal / boolean / INT128 /
      DECFLOAT target, are not converted (the column's own bytes go
      out, as before). Two BLOB cells are pinned in the gate.
  - the QA client can move to node-firebird 2.27 now; that is a full
    sweep under it and a re-measure of the DECFLOAT-through-node bullet
    below, not done yet.

### Wrong answers and wrong writes (this server is the wrong side) - fix these first

- **[HIGH, narrowed]** regression: `CREATE PROCEDURE ... select 1 from rdb$database with lock into n` was accepted. *Today:* fix holds - fire-crab refuses and RDB$PROCEDURES count is 0 on both; only the vector differs: engine `HY000 Cannot select system table "SYSTEM"."RDB$DATABASE" for update WITH LOCK`, fire-crab bare `42000 Dynamic SQL Error`. `ledger:8374`
- **[P2, live]** an unconvertible text literal as an index key in a LEFT join: the engine streams the turned-away outer row before raising 22018; and the unmeasured `WHERE E.N = 'x' OR T.ID = 1`. *Today:* `SELECT T.ID FROM T LEFT JOIN E ON T.ID = 2 AND E.N = 'x'`: engine row 1 then 22018; fire-crab 22018 with no row. `SELECT T.ID FROM T LEFT JOIN E ON E.ID = T.ID WHERE E.N = 'x' OR T.ID = 1`: engine row 1 then 22018 "x"; fire-crab answers row 1 and NEVER raises (the previously unmeasured cell: a missing error). `ledger:TODO`
- **[P2, narrowed]** charsets/blobs (codepage holes on UTF8 delivery, UTF8 default-collation padding, isc_bpb, filters, arrays), services actions, MON$ coverage, auth gaps. *Today:* codepage hole LIVE (424); UTF8 padding LIVE (405); DECLARE FILTER refused; array DDL + empty select agree (slice API not probed); isc_bpb NOT-PROBED (needs API client). Services (fbsvcmgr against a private fcwire): info_server_version / info_implementation / info_get_env answer; action_display_user_adm, action_validate, action_trace_list, action_nbak answer "feature is not supported". MON$: see 442/449. Auth gaps NOT-PROBED. `ledger:TODO`
- **[live]** a negated exact literal converted to DECFLOAT keeps its minus (-0.0) on the engine, +0 here. *Today:* `SELECT CAST(-0.0 AS DECFLOAT(16)), COALESCE(CAST(-0.0 AS DECFLOAT(16)), 1), CAST(-0.0 AS DECFLOAT(16)) * 1 ..`: engine -0.0 / -0.0 / -0.0; fire-crab 0.0 / 0.0 / 0.0. The VARCHAR cast, `|| ''`, TOTALORDER(-0.00,0) = -1 and TOTALORDER(-0,0) = 0 agree. `ledger:TODO`
- **[live]** UTF8's default collation pads with blanks on the engine ('a<TAB>' < 'a'); this server trims. *Today:* U(C VARCHAR(5) UTF8) rows 1 'a', 2 'a'||TAB, 3 'a ': `SELECT ID FROM U ORDER BY C, ID` engine 2,1,3 - fire-crab 1,3,2; `SELECT ID FROM U WHERE C < 'a'` engine 2 - fire-crab no rows. `ledger:TODO`
- **[live]** a codepage hole (WIN1252 0x81) transliterates to U+0000 on the engine, which also refuses U+0081 into WIN1252; here the hole stays at its C1 point. *Today:* stored `_WIN1252 x'81'` read as UTF8: engine hex `00`, fire-crab `C281`. `INSERT INTO W VALUES (3, _UTF8 x'C281')`: engine 22018 Cannot transliterate; fire-crab STORES the row (count 3 vs 2). `ledger:TODO`
- **[live]** a DECFLOAT column fetches through node here and does not on the engine (-804). *Today:* `SELECT ID, A, B FROM DF` (A=1.5, B=2.25): engine -804 SQLDA missing or incorrect version; fire-crab returns `{"A":"2.1","B":"2.93"}` - WRONG VALUES. isql's SQLDA is identical on both (32760 DECFLOAT(16) len 8 / 32762 DECFLOAT(34) len 16), so the difference is what is sent to a client that never negotiated DECFLOAT. `ledger:TODO`
- **[live]** a transaction has no id here before its first write. *Today:* first statements after COMMIT: `SELECT RDB$GET_CONTEXT('SYSTEM','TRANSACTION_ID') IS NOT NULL FROM RDB$DATABASE` engine true, fire-crab FALSE; `SELECT CURRENT_TRANSACTION > 0 ..` engine true, fire-crab 42000 (also `.. FROM MON$TRANSACTIONS WHERE MON$TRANSACTION_ID = CURRENT_TRANSACTION`: engine 1). `ledger:TODO`
- **[live]** MON$ATTACHMENTS lists only client attachments, not the engine's system ones. *Today:* `SELECT COUNT(*), COUNT(MON$REMOTE_ADDRESS), MAX(MON$SYSTEM_FLAG) FROM MON$ATTACHMENTS`: engine 3 / 1 / 1; fire-crab 1 / 1 / 0. `ledger:TODO`
- **[narrowed]** the MON$ surface the samples read (MON$SERVER_PID, MON$IO_STATS, MON$PARALLEL_WORKERS, MON$WIRE_CRYPT_PLUGIN). *Today:* MON$SERVER_PID > 0 and MON$WIRE_CRYPT_PLUGIN (ChaCha64) agree. Surviving: MON$PARALLEL_WORKERS engine 1, fire-crab NULL; MON$IO_STATS (also MON$RECORD_STATS, MON$MEMORY_USAGE) empty here, populated on the engine. MON$STATEMENTS / TRANSACTIONS / CALL_STACK / CONTEXT_VARIABLES / TABLE_STATS / COMPILED_STATEMENTS / DATABASE existence cells agree. `ledger:TODO`
- ~~a `BEFORE UPDATE` trigger that moves a referenced key bypasses the FK check and the ON UPDATE action~~ - **closed 2026-12-12** (`qa/serve-real-fktrigkey.sh`, 17 cells: the parent's key and the child's foreign key, no rule / CASCADE / SET NULL, multi-row). The UPDATE planner no longer narrows the partnerships by the SET list when a BEFORE trigger fires. `ledger:6612` `ledger:6541` `ledger:6866`
- **[live]** `CREATE TABLE CU (A INTEGER, B INTEGER DEFAULT 9 REFERENCES PU ON DELETE SET DEFAULT, CONSTRAINT CK_U CHECK (B < 5))` numbers `CHECK_<n>` triggers in the opposite order (catalog names). *Today:* Engine: CHECK_1 on PU (type 6, flag 4), CHECK_2/3 on CU. fire-crab: CHECK_1/2 on CU, CHECK_3 on PU. `ledger:7044`
- **[live]** A failed DDL (`CREATE TABLE PC (ID INTEGER, N NOSUCHDOMAIN)`) rewinds the name counters on fire-crab; the engine keeps the consumed numbers (catalog ids/names drift). *Today:* Next `CREATE TABLE PD (ID INTEGER, V VARCHAR(3), UNIQUE (ID))`: engine relation id 132, fields RDB$9/RDB$10; fire-crab id 131, RDB$8/RDB$9. (The failing statement's message is also a bare `Dynamic SQL Error` vs the engine's `-607 ... domain ... does not exist`.) `ledger:7146`
- **[narrowed]** Unnamed FK index named after its constraint; `DROP TABLE` leaks an identity column's generator; identity PRIMARY KEY gets an extra NOT NULL constraint row. *Today:* FK index name agrees now (`RDB$FOREIGN<n>`). Still live for `CREATE TABLE IDT (ID INTEGER GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY, V INTEGER)`: fire-crab writes `INTEG_3 NOT NULL` + `INTEG_4 PRIMARY KEY` (engine only `INTEG_3 PRIMARY KEY`), and after `DROP TABLE IDT` the flag-6 generator remains on fire-crab (count 1 vs engine 0). `ledger:7151`
- **[MEDIUM, live]** The duplicate-key-set refusal is CREATE TABLE only: `ALTER TABLE DK ADD CONSTRAINT U2 UNIQUE (B,A)` / `ADD CONSTRAINT PK2 PRIMARY KEY (A,B)` beside `U1 UNIQUE (A,B)` (over-acceptance, catalog write). *Today:* Engine refuses both (`Same set of columns cannot be used in more than one PRIMARY KEY and/or UNIQUE constraint definition`); fire-crab accepts both and stores U1, U2, PK2. `ledger:7518`
- **[live]** Counter drift after a failed DDL statement (same defect as 7146, wider trigger set). *Today:* Reproduces as in 7146: after one failed CREATE TABLE fire-crab's relation id / RDB$<n> names run one behind the engine's. `ledger:7671`
- **[MEDIUM, narrowed]** the engine's open-time evaluations behind a router. *Closed 2026-12-12 (`qa/serve-real-condstream.sh`, 56 cells):* an OR with an invariant branch beside an indexed one is the engine's ConditionalStream and its condition is evaluated AT OPEN (`WHERE ID > 0 OR 1/0 > 0` raises; it answered, UPDATED and DELETED every row), and an IN list evaluates EVERY item (`1 IN (1, 1/0)` raises). *Still diverging, recorded in section 6 of the gate:* through a VIEW or a DERIVED TABLE the retrieval's keys are not in hand and the statement still answers (`SELECT ID FROM (SELECT ID FROM T) X WHERE ID = 1 OR 1/0 > 0`: engine 22012, here the row); a bitmap OR fetches only its candidates where this server scans (`ID = 1 OR (1/0 > 0 AND A = 10)`: engine row 1, here 22012); an IN list with a NULL tested side is skipped by the engine and touched here; more than three raising items in one list keep the short-circuit; and a row the engine streams BEFORE a later row raises is not delivered here (`B = 100 OR 1 IN (1, 1/0)`: engine row 1 then 22012, here 22012). `ledger:7827` `ledger:7828`
- **[LOW, live]** `CREATE TABLE RW2 (A INTEGER, CONSTRAINT CONSTRAINT CHECK (A > 0))` is accepted (over-acceptance). *Today:* Engine: `-104 Token unknown - line 1, column 41 CONSTRAINT`; fire-crab creates RW2 with a CHECK constraint. `ledger:7546`
- **[LOW, live]** `CREATE TABLE M6 (A INTEGER DEFAULT 'abc' NOT NULL)` / `M7 (... DEFAULT 'abc' PRIMARY KEY)` accepted (over-acceptance). *Today:* Engine refuses both with `22018 conversion error from string "abc"`; fire-crab creates M6 and M7. `ledger:7548`
- **[LOW, narrowed]** A reserved word accepted as a constraint name. *Today:* `(A INTEGER CONSTRAINT REFERENCES PP)` and `(A INTEGER REFERENCES PP CONSTRAINT CONSTRAINT CHECK (A > 0))` now refused on both (fire-crab with a bare message). Only `CONSTRAINT CONSTRAINT CHECK (A > 0)` table-level survives - see 7546. `ledger:7669`
- **[LOW, narrowed]** Duplicate select-list names with ORDER BY answer rows where the engine raises 42702; `LIST()` blob ids display differently. *Today:* `SELECT ID, ID FROM TQ ORDER BY ID` and `SELECT "a" AS "A", A FROM TQ ORDER BY A` now raise the identical 42702 on both. Remaining (cosmetic): `SELECT LIST(ID) FROM TQ` shows blob id `0:1` on the engine, `0:40000001` on fire-crab; content identical. `ledger:7710`
- **[LOW, live]** fire-crab's gbak restore renames a quoted lower-case DOMAIN and SEQUENCE (`"d1"`->D1, `"s1"`->S1). *Today:* Sequence: still renamed - engine's restore keeps `s1`, fire-crab's restore has `S1`. Domain: changed shape - restoring an engine .fbk holding `CREATE DOMAIN "d1" AS INTEGER; CREATE TABLE DT (A "d1")` now FAILS on fire-crab (argument-less `I/O error during "<Missing arg #1>"...`, target file removed); upper-case D2/S2 control restores fine. `ledger:7714`
- **[LOW, live]** a recursive CTE written first in a plain join to a table takes the CTE's walk order; the engine drives the table. *Today:* `WITH RECURSIVE C ... SELECT C.ID FROM C JOIN JM ON JM.ID = C.ID` (JM stored 50,10,30,20,40): engine `50,10,20,40`, fire-crab `10,20,40,50`; `FIRST 2`: engine `50,10`, fire-crab `10,20` - a different row set. `ledger:8450`

### Refusals and over-acceptances (one side answers, the other refuses)

- **[P2, narrowed]** FLOAT/ROUND/DECFLOAT wrong answers, then the rounds 6-8 refusals (mixed multi-clause ALTER TABLE, WHERE CURRENT OF). *Today:* ~30 FLOAT/ROUND cells agree (ROUND(2.5), ROUND(1.005,2), ROUND(d,2) over DOUBLE/NUMERIC/FLOAT columns, FLOAT*3, CAST FLOAT->VARCHAR/INT, SUM/AVG(FLOAT), ROUND(DECFLOAT)). Surviving: the DECFLOAT cells (see 332/341/377) and both refusals `ledger:TODO`
- **[P2, live]** GROUP BY a DECFLOAT expression (NaN / cohort laws) is left. *Today:* `SELECT ABS(A), COUNT(*) FROM D16 GROUP BY ABS(A)` / `GROUP BY NORMALIZE_DECFLOAT(A)` / `GROUP BY -A`: engine answers, fire-crab refuses (42000 Dynamic SQL Error). The cohort law itself agrees now (see 381); the NaN law does not (377). `ledger:TODO`
- **[P2, live]** refused DDL: USER, SHADOW, ALTER DATABASE, SCHEMA, PUBLICATION, LTT, ... *Today:* CREATE/ALTER/DROP USER refused; CREATE/DROP SHADOW refused; ALTER DATABASE SET LINGER refused, ALTER DATABASE SET DEFAULT CHARACTER SET **agrees**; ALTER DATABASE ENABLE/DISABLE PUBLICATION + INCLUDE ALL TO PUBLICATION refused; CREATE/DROP SCHEMA refused; CREATE LOCAL TEMPORARY TABLE refused in all three spellings tried (bare, ON COMMIT PRESERVE ROWS, ON COMMIT DELETE ROWS) - the "LTT may be done" hint is FALSE on the wire; ALTER EXTERNAL CONNECTIONS POOL refused; DECLARE FILTER refused; CREATE TABLE .. EXTERNAL FILE refused. Agree: GTT, CREATE COLLATION, CREATE/DROP MAPPING, CREATE PACKAGE + BODY (PK.F() = 7), array-column CREATE TABLE. `ledger:TODO`
- **[live]** a multi-clause ALTER TABLE with DROP/ALTER, a CHECK over a column added in the same statement, or a COMPUTED column beside others, refuses. *Today:* all four refuse here (42000) and run on the engine: `ALTER TABLE A1 ADD X1 INT, ALTER COLUMN B TYPE BIGINT`; `DROP X3, ALTER COLUMN X2 TO X2B`; `ADD C1 INT, ADD CONSTRAINT CK1 CHECK (C1 > 0)`; `ADD D1 INT, ADD E1 COMPUTED BY (ID + 1)`. `ledger:TODO`
- **[live]** a generator in an IIF branch, a CASE WHEN condition, under AND/OR, and DISTINCT over a generator column refuse at prepare. *Today:* all six refuse here (42000), engine answers: `SELECT IIF(ID > 1, GEN_ID(SQ,1), 0) FROM T`; `CASE WHEN GEN_ID(SQ,1) > 0 ..`; `WHERE ID > 0 AND GEN_ID(SQ,1) > 0`; `WHERE ID > 5 OR GEN_ID(SQ,1) > 0`; `SELECT DISTINCT ID, NEXT VALUE FOR SQ FROM T`; `SELECT DISTINCT FZ(ID+5), GEN_ID(SQ,1) FROM T`. `ledger:TODO`
- **[live]** still refused: a window over a navigated key (6), an impure call in DML (8b), an impure call in other shapes (9b). *Today:* all four refuse here, engine answers: `SELECT FIRST 1 ID FROM TI WHERE ID > 2 AND FZ(ID) > 0 ORDER BY ID` (3); `UPDATE T SET N = 1 WHERE ID = 1 RETURNING FC()` (3); `DELETE FROM T WHERE ID < FC()` (deletes 1 row); `SELECT D.ID FROM (SELECT ID FROM T WHERE ID < FC()) D` (1, 2). `ledger:TODO`
- **[live]** GROUP BY a DECFLOAT-valued expression refuses. *Today:* `SELECT ABS(A) K, COUNT(*) FROM D16 GROUP BY ABS(A)` and `.. GROUP BY NORMALIZE_DECFLOAT(A)`: engine 4 groups each; fire-crab 42000. `ledger:TODO`
- **[live]** still refused: a mixed multi-clause ALTER TABLE, and `UPDATE .. WHERE CURRENT OF` a DECLAREd cursor (a FOR loop's cursor answers since 2026-12-19, `qa/serve-real-forrange.sh`). *Today:* `ALTER TABLE A1 ADD X1 INT, ALTER COLUMN B TYPE BIGINT` and `DROP X3, ALTER COLUMN X2 TO X2B`: engine ok, fire-crab 42000. EXECUTE BLOCK with a declared cursor + `UPDATE T SET N = 99 WHERE CURRENT OF C` (engine N=1): fire-crab 42000. `ledger:TODO`
- **[live]** RDB$DB_KEY is refused whole (select and positioned UPDATE/DELETE). *Today:* `SELECT RDB$DB_KEY, ID FROM T` (engine 8000000001000000), `UPDATE T SET N = 77 WHERE RDB$DB_KEY = x'8000000001000000'` (engine updates row 1), `DELETE FROM T WHERE RDB$DB_KEY = x'..02..'`: fire-crab 42000 on all three. `ledger:TODO`
- **[live]** CAST of a BLR blob (sub_type 2) to VARCHAR OCTETS fails "filter not found"; HEX_ENCODE over RDB$PROCEDURE_BLR. *Today:* `SELECT CAST(RDB$PROCEDURE_BLR AS VARCHAR(100) CHARACTER SET OCTETS) FROM RDB$PROCEDURES WHERE ..='PG'`: engine the bytes; fire-crab HY000 `filter not found to convert type 2 to type 1`. `SELECT HEX_ENCODE(RDB$PROCEDURE_BLR) ..`: engine a blob of hex; fire-crab 42000. `ledger:TODO`
- **[live]** a `?` as RDB$GET_CONTEXT's variable name. *Today:* `SELECT RDB$GET_CONTEXT('SYSTEM', ?) FROM RDB$DATABASE` bound 'DB_NAME' / 'ENGINE_VERSION', and `RDB$GET_CONTEXT(?, 'ISOLATION_LEVEL')`: engine answers (path / 6.0.0 / READ COMMITTED); fire-crab 335544569 Dynamic SQL Error on all three. `ledger:TODO`
- **[live]** CREATE/DROP SCHEMA; ALTER DATABASE .. PUBLICATION; CREATE/DROP SHADOW; ALTER EXTERNAL CONNECTIONS POOL. *Today:* every one still 42000 here and accepted by the engine: `CREATE SCHEMA S1` / `DROP SCHEMA S1`; `ALTER DATABASE ENABLE PUBLICATION` / `INCLUDE ALL TO PUBLICATION` / `DISABLE PUBLICATION`; `CREATE SHADOW 3 '..'` / `DROP SHADOW 3`; `ALTER EXTERNAL CONNECTIONS POOL CLEAR OLDEST`. `ledger:TODO`
- **[MEDIUM, narrowed]** `ALTER TABLE ... ADD <column>` does not take an inline REFERENCES, UNIQUE, NOT NULL or CHECK. *Today:* `ADD N INTEGER NOT NULL` now accepted. Still refused by fire-crab (`Dynamic SQL Error`), accepted by the engine: `ADD R INTEGER REFERENCES PP`, `ADD U INTEGER UNIQUE`, `ADD C INTEGER CHECK (C > 0)`. `ledger:7664`
- **[MEDIUM, live]** `CREATE TABLE NN (A INTEGER CONSTRAINT NN1 NOT NULL, B INTEGER)` is refused. *Today:* Engine creates NN with a NOT NULL constraint; fire-crab `Dynamic SQL Error`. `ledger:7665`
- **[MEDIUM, narrowed]** CREATE TABLE body splitter blind to literals and quoted identifiers. *Today:* `(A VARCHAR(20) DEFAULT 'x,y', B INTEGER)` and `("A,B" INTEGER, C INTEGER)` now accepted by both. `CREATE TABLE S1 (A VARCHAR(20) CHECK (A <> 'x)y'))` still: engine OK, fire-crab `Dynamic SQL Error`. `ledger:7667`
- **[MEDIUM, live]** `CREATE INDEX` refused on a table whose rows predate an `ALTER COLUMN ... TYPE`. *Today:* AT2(ID, V VARCHAR(5)) with 2 rows, `ALTER TABLE AT2 ALTER COLUMN V TYPE VARCHAR(10)`, `CREATE INDEX AT2X ON AT2 (V)`: engine creates AT2X; fire-crab answers `Dynamic SQL Error` and no index exists. `ledger:7700`
- **[MEDIUM, live]** a `SELECT *` view whose base later gained a column (`CREATE VIEW VSTAR AS SELECT * FROM STARB`; `ALTER TABLE STARB ADD C3`) cannot be re-planned and refuses. *Today:* engine answers the frozen 2 columns (3 rows) for `SELECT * FROM VSTAR`, the inner JOIN, `COUNT(*)` (3) and the LEFT JOIN; fire-crab answers bare `42000 Dynamic SQL Error` for all four (no zero-row wrong answer any more). `ledger:7814`
- **[MEDIUM, live]** `MERGE INTO <trigger-backed view>` refuses. *Today:* `MERGE INTO VW t USING S s ON t.ID = s.ID WHEN MATCHED THEN UPDATE ... WHEN NOT MATCHED THEN INSERT ...` (VW has BI/BU/BD triggers): engine `Records affected: 2` and writes; fire-crab bare 42000, nothing written. `UPDATE OR INSERT INTO VW` agrees. `ledger:7903`
- **[MEDIUM, live]** a scalar subquery over FLOAT, DOUBLE PRECISION, DATE, TIME, TIMESTAMP or DECFLOAT fails to prepare. *Today:* `SELECT (SELECT <col> FROM X WHERE ID = 1) FROM RDB$DATABASE`: engine answers all six (1.5, 2.5, 2026-01-02, 10:11:12, the timestamp, 1500); fire-crab bare 42000 for all six. INTEGER control agrees. `ledger:8563`
- **[LOW, live]** A delimited INDEX, DOMAIN or CONSTRAINT name with a blank is refused. *Today:* Engine accepts `CREATE INDEX "IX1 " ON SPC3 (CD)`, `CREATE DOMAIN "DM1 " AS INTEGER`, `CONSTRAINT "CN1 " CHECK (A > 0)` (stores IX1, DM1, CN1); fire-crab answers `Dynamic SQL Error` to all three. `ledger:7356`
- **[LOW, narrowed]** Inline CHECK comparing an INTEGER column to any string literal is refused. *Today:* `CHECK (A <> '7')` now accepted by both. `CREATE TABLE I01 (A INTEGER CHECK (A <> 'CONSTRAINT'))` (non-numeric literal) still: engine OK, fire-crab `Dynamic SQL Error`. `ledger:7559`
- **[LOW, live]** Relation names resolved positionally: with `CREATE VIEW S2.T` before `CREATE TABLE T`, `SELECT * FROM T` and `FROM PUBLIC.T` refuse. *Today:* Engine answers the row (7) for both; fire-crab: `Dynamic SQL Error` for `FROM T`, `-204 Table unknown "PUBLIC"."T"` for `FROM PUBLIC.T`. `ledger:7702`
- **[LOW, narrowed]** Quoted-name refusals: quoted spelling of an unquoted alias in UPDATE, doubled-quote column in a JOIN select list, quoted keyword column in a PSQL nested UPDATE at CREATE, engine-created such procedure at EXECUTE. *Today:* Agrees now: executing an engine-created procedure doing `UPDATE KW SET "ORDER" = 5`. Still refused by fire-crab, accepted by the engine: `UPDATE TQ t SET "T"."a" = 5` (-206 "T"."a"), `SELECT k."x""y" FROM TQ t JOIN J2 k ...` (-206), `CREATE PROCEDURE PK2 AS BEGIN UPDATE KW SET "ORDER" = 6 ...` (Dynamic SQL Error). `ledger:7706`
- **[LOW, narrowed]** `UPDATE ... SET col = DEFAULT`; trigger body assigning text to a NEW column; quoted alias in UPDATE/DELETE; quoted alias in a view's FROM. *Today:* Agree now: `UPDATE DF SET D = DEFAULT` (42), `NEW.LOG = 'bi:' || NEW.A` both engine-created and fire-crab-created. Still refused by fire-crab: `UPDATE TQ "t" SET "t"."a" = 7 WHERE "t".ID = 2`, `DELETE FROM TQ "t" WHERE "t".ID = 77` (Dynamic SQL Error), `CREATE VIEW VQ AS SELECT "t".ID FROM TQ "t"` (`must specify column name for view select expression`). `ledger:7709`
- **[LOW, live]** Quoted `"SELECT"` column inside a compiled body read as keyword; `CONSTRAINT "c x"` refuses; `k."x.y"` in a JOIN select list refuses. *Today:* All three still: engine accepts `CREATE PROCEDURE PS ... SELECT "SELECT" FROM KW INTO :R`, `CONSTRAINT "c x" CHECK (A > 0)`, `SELECT k."x.y" FROM TQ t JOIN J2 k ON ...` (6); fire-crab answers `Dynamic SQL Error` to each. `ledger:7712`
- **[LOW, live]** A quoted all-caps-keyword column (`"ORDER"`) named in a nested UPDATE inside CREATE PROCEDURE refuses. *Today:* `CREATE PROCEDURE PK2 AS BEGIN UPDATE KW SET "ORDER" = 6 WHERE ID = 1; END`: engine creates and runs it; fire-crab `Dynamic SQL Error`. `ledger:7713`
- **[LOW, live]** `DELETE FROM "tq" q WHERE EXISTS (SELECT 1 FROM TQ WHERE TQ.ID = 99)` refuses. *Today:* Engine executes it (0 rows, table intact); fire-crab `Dynamic SQL Error`. `ledger:7716`
- **[LOW, narrowed]** ALTER TYPE of the last column then ADD CONSTRAINT UNIQUE; gbak restore drops a named PK's name; `RETURNING OLD."a" AS x`, UPDATE OR INSERT RETURNING OLD/NEW; PSQL UPDATE RETURNING INTO; quoted CTE name; `EXECUTE BLOCK RETURNS ("a" INTEGER)`. *Today:* Agree now: restore keeps `PK1`/`UQ1`; `RETURNING OLD.A AS X`; `UPDATE OR INSERT ... RETURNING OLD.A, NEW.A`; PSQL `UPDATE ... RETURNING A INTO :R`. Still refused by fire-crab: `ALTER TABLE LT ALTER L TYPE VARCHAR(10)` + `ADD CONSTRAINT LU UNIQUE (L)`; `RETURNING OLD."a" AS X`; `WITH "c" AS (...) SELECT X FROM "c"` (-204 "c"); `EXECUTE BLOCK RETURNS ("a" INTEGER) ...`. `ledger:7718`
- **[LOW, narrowed]** Assorted quoted-name refusals: quoted lower-case generator, quoted alias in UPDATE/DELETE, quoted CTE names/columns, NATURAL JOIN/USING, trailing-blank names, non-ASCII quoted names in WHERE, `"x.y"` in a JOIN, EXECUTE BLOCK with quoted names, `SELECT ""` text, HAVING `?` describe. *Today:* Agree now: `NEXT VALUE FOR "seq"`, `GEN_ID("seq",1)`, `NATURAL JOIN`, `USING (ID, "a")`, quoted column inside an EXECUTE BLOCK body. Still diverge (fire-crab refuses): quoted alias in UPDATE/DELETE, `WITH "c"`, `WITH C ("x")`, `SELECT "b " FROM QB` (-206), `WHERE "ñu" = 4` under -ch UTF8, `k."x.y"`, `EXECUTE BLOCK RETURNS ("a" ...)`; `SELECT "" FROM RDB$DATABASE` gives -206 Column unknown "" vs the engine's -104 Zero length identifiers. HAVING `?` describe not probed (needs a bind). `ledger:7722`
- **[LOW, live]** a same-named table in a second user schema (`S2.T` beside `PUBLIC.T`) is unreachable. *Today:* `SELECT ID, A FROM S2.T` and `... JOIN S2.T y ON ...`: engine answers `2|20` / `1|20`; fire-crab `42S02 -204 Table unknown "S2"."T"`. `T` and `PUBLIC.T` agree. `ledger:7815`
- **[LOW, narrowed]** only `LEFT JOIN LATERAL ... ON TRUE` and the comma form parse; other LATERAL join spellings and aggregates over a lateral refuse. *Today:* `CROSS JOIN LATERAL` and `INNER JOIN LATERAL ... ON TRUE` now agree. Still refusing (bare 42000) where the engine answers: `LEFT JOIN LATERAL ... ON 1=1`, `JOIN LATERAL ... ON x.V > 10`, `COUNT(*), SUM(x.V)` over both the LEFT and the comma lateral (engine `2|30`). RIGHT/FULL JOIN LATERAL fail on both (engine -206 `"J"."ID"`, fire-crab bare 42000 - vector only). `ledger:7817`
- **[LOW, narrowed]** joined derived/view shapes refuse: window function in a derived side, `d.*`, `USING` with a derived side, UNION of joined-derived selects, CTE inside EXISTS. *Today:* all agree now except one: `WHERE EXISTS (WITH c AS (...) SELECT 1 FROM c WHERE c.ID = j.ID)` - engine answers row 2, fire-crab `42S22 -206 Column unknown "C"."ID"`. (A top-level WITH referenced from the EXISTS agrees.) `ledger:7818`
- **[LOW, narrowed]** DML over a joined derived source / CTE inside DML / view DML with a derived-join subquery refuses. *Today:* now agree: `MERGE ... USING (WITH ...)`, `UPDATE`/`DELETE` on a view `WHERE ID IN (SELECT ... JOIN (derived))`. Still refuse, writing nothing, where the engine writes: `MERGE INTO TG USING (SELECT ... FROM J1 j JOIN K1 k ...) s` (42000), `INSERT INTO TG WITH c AS (...) SELECT ...` (42000), `DELETE FROM TG WHERE ID IN (WITH c AS (...) SELECT ID FROM c)` (-206 Column unknown "C"). `ledger:7819`
- **[LOW, narrowed]** a list of refusals: HAVING with a constant conjunct, `IS [NOT] TRUE/FALSE/UNKNOWN`, `(1/0 > 0) IS NULL`, raising derived/CTE WHERE, booleans in select list/CASE/COALESCE, `EXISTS (SELECT DISTINCT MAX(V) ...)`, failed MERGE / INSERT...SELECT counts, per-row raising projection subquery, CAST VARCHAR(1) state, plus `?` shapes. *Today:* every non-parameter shape agrees now except the failed-DML pair: `INSERT INTO N SELECT ID, 1/(ID-3) FROM P` - engine `22012` + `Records affected: 2`, fire-crab bare `42000` + `0`; failed `MERGE ... UPDATE SET A = 1/(s.ID-2)` - same 22012 on both, count 1 engine vs 0 fire-crab. The `?` shapes (`CAST(? AS BOOLEAN)`, `1/? > 0`) were not probed (need a driver bind). `ledger:7832`
- **[LOW, narrowed]** through a trigger view the SELECT planner's gaps apply: param shapes, `WHERE ID IN (SELECT ...)` / `EXISTS (...)` over a view. *Today:* `UPDATE VW ... WHERE ID IN (SELECT ID FROM VD)` and `DELETE FROM VW WHERE ID IN (SELECT ... FROM VD ...)` now agree (2 / 1 rows). `UPDATE VW SET A = A + 1 WHERE EXISTS (SELECT 1 FROM VD WHERE VD.ID = VW.ID)` still refuses (bare 42000; engine updates 2). Param shapes not probed (driver bind). `ledger:7906`
- **[LOW, narrowed]** view-trigger bodies with COALESCE in a NEW assignment, NUMERIC arithmetic on NEW, `EXCEPTION E 'msg' || expr`, or self-recursive DML are not inlineable and refuse. *Today:* the first three agree (rows written, exception text `neg -4` with the same trigger line/col). Self-recursive DML (`VR_BI` inserting into `VR` again) still refuses: engine writes rows 5 and 105, fire-crab bare 42000, nothing written. `ledger:7913`
- **[LOW, narrowed]** recorded boundaries of the view chunk: hidden base column / base-qualified reference, `RETURNING OLD.<expr column>`, view-qualified reference in a subquery over the base, unparseable body, CHECK OPTION WHERE naming a column outside the list, RETURNING through a CHECK OPTION view. *Today:* now agree: hidden base column and `T.ID` (both -206 with position), `INSERT INTO VCO` whose CHECK OPTION WHERE names an unlisted column. Still diverge: `UPDATE VX ... RETURNING OLD.B, NEW.B` (engine `11|6`, fire-crab 42000); `UPDATE VW ... WHERE EXISTS (SELECT 1 FROM T WHERE T.ID = VW.ID AND ...)` (engine updates 1, fire-crab 42000 - row left un-updated); CTE-bodied view UPDATE (engine `cannot update read-only view "PUBLIC"."VCTE"`, fire-crab bare 42000); RETURNING through a CHECK OPTION view (engine no row / 0 affected, fire-crab `1|7` / 1 - the recorded bound line). `ledger:7927`
- **[LOW, live]** RANGE offset frames refuse unless the ORDER BY key is a scale-0 integer. *Today:* `SUM(N) OVER (ORDER BY DP RANGE BETWEEN 1 PRECEDING AND CURRENT ROW)`: engine `10|30`, fire-crab bare 42000. Integer-key RANGE control agrees. `ledger:8571`
- **[LOW, narrowed]** window functions cannot combine with GROUP BY / DISTINCT / a frame on an ORDER BY-less window. *Today:* the surviving part is unchanged: `SUM(N) OVER (ROWS BETWEEN 1 PRECEDING AND CURRENT ROW)` - engine `10|30`, fire-crab bare 42000 (the ORDER BY form agrees). GROUP BY / DISTINCT combinations not re-probed (agreed on 11-05). `ledger:8573`
- **[LOW, narrowed]** windowed LIST() and non-constant LAG/LEAD offsets are refused. *Today:* unchanged from 11-05: `LIST(N) OVER (ORDER BY ID)` - engine `0A000 feature is not supported`, fire-crab bare 42000 (vector only); `LIST(N) OVER ()` - engine `10,20`, fire-crab 42000; `LAG(N, ID) OVER (ORDER BY ID)` - engine NULLs, fire-crab 42000. Constant `LAG(N, 1)` agrees. `ledger:8574`
- **[LOW, live]** a forward reference to a CTE declared later in the same WITH list refuses. *Today:* `WITH A AS (SELECT ID FROM B WHERE ID = 1), B AS (SELECT ID FROM X) SELECT * FROM A`: engine answers 1; fire-crab bare 42000. In-order control agrees. `ledger:8577`
- **[LOW, live]** a recursive CTE with more than one recursive member refuses. *Today:* anchor + two `UNION ALL` recursive members: engine walks both (1, 11, 21, 121, 111, 101); fire-crab bare 42000. Single-member control agrees. `ledger:8579`
- **[LOW, live]** arithmetic between TIMESTAMP WITH TIME ZONE and a number refuses at prepare. *Today:* `SELECT TZ + 1 FROM X`: engine `2026-01-03 10:11:12.0000 Europe/Bucharest`; fire-crab bare 42000. `TS + 1` and plain `TZ` controls agree. `ledger:8580`
- **[LOW, live]** `LOCALTIME(n)` / `LOCALTIMESTAMP(n)` with explicit precision are rejected. *Today:* `CAST(LOCALTIME(2) AS VARCHAR(30))`, `CAST(LOCALTIMESTAMP(3) AS VARCHAR(40))`: engine answers (lengths 13 / 24); fire-crab bare 42000. Bare `LOCALTIME` control agrees. `ledger:8582`
- **[LOW, narrowed]** a bare NULL literal as a DATEDIFF operand is rejected (and the FROM/TO form used to misparse). *Today:* unchanged from 11-05: `DATEDIFF(DAY, NULL, DATE '2026-01-01')` and `DATEDIFF(DAY FROM NULL TO DATE ...)` - engine `<null>`, fire-crab clean bare 42000 (no `Table unknown`). Non-NULL control agrees. `ledger:8583`
- **[LOW, live]** an aggregate applied directly to a lateral join (`SELECT COUNT(*) FROM T a, LATERAL (...) l`) refuses. *Today:* engine answers 2; fire-crab bare 42000 (also `COUNT(*), SUM(x.V)` over `LEFT JOIN LATERAL` in a17). The non-aggregate lateral and the derived-table aggregate controls agree. `ledger:8591`

### Describe, message, vector, catalog and plan differences

- **[P2, live]** optimizer gaps: merge join, RIGHT/FULL in a chain, HAVING plans, `SET PLAN`. *Today:* `SET PLAN ON; SELECT ID FROM TI WHERE ID = 3;` engine prints `PLAN ("PUBLIC"."TI" INDEX ("PUBLIC"."RDB$PRIMARY1"))`, fire-crab prints no PLAN line (RDB$SQL.EXPLAIN is refused too), so the other plan shapes cannot be compared. ANSWERS agree for RIGHT..FULL / FULL..RIGHT chains, an expression equi-join and a HAVING mix. `ledger:TODO`
- **[live]** BOOLEAN compared with a blob: the 22018 text names "BLOB" on the engine, the content here. *Today:* `SELECT ID FROM BB WHERE TRUE = B` (and `B = TRUE`): engine `conversion error from string "BLOB"`; fire-crab `conversion error from string "abc"`. `ledger:TODO`
- **[narrowed]** a `?` compared with a blob refuses at prepare (unmeasured). *Today:* `SELECT ID FROM BB WHERE B = ?` / `? = B` bound 'abc': fire-crab no longer refuses - it answers ID 1; the ENGINE side fails in node-firebird with gds 335544384 "Internal error" (the `?` is presumably described as a BLOB there, text here). `B LIKE ?` agrees (ID 1). The describe difference was not measured further. `ledger:TODO`
- **[live]** `SET PLAN ON` prints no PLAN lines. *Today:* `SET PLAN ON; SELECT ID FROM TI WHERE ID = 3;` engine prints `PLAN ("PUBLIC"."TI" INDEX ("PUBLIC"."RDB$PRIMARY1"))`; fire-crab prints only the row. `ledger:TODO`
- **[live]** CREATE PROCEDURE / FUNCTION stores no RDB$DEBUG_INFO. *Today:* `SELECT OCTET_LENGTH(RDB$DEBUG_INFO) ..` after creating PE / FN2 through each server: engine 48 / 53; fire-crab NULL / NULL. `ledger:TODO`
- **[live]** a dsql-compiled trigger stores an empty RDB$DEBUG_INFO; a procedure made here raises without the `At procedure .. line, col` item. *Today:* trigger TG1 `OCTET_LENGTH(RDB$DEBUG_INFO)`: engine 29, fire-crab 0. `EXECUTE PROCEDURE PE(1)` (PE made by each server): engine ends `-At procedure "PUBLIC"."PE" line: 4, col: 5`; fire-crab stops at `-boom`. (An ENGINE-made PE run here does print the line.) `ledger:TODO`
- **[narrowed]** EXECUTE BLOCK duplicate output name lacks the engine's -637; an error column after a non-ASCII literal is 2 past the engine's. *Today:* `EXECUTE BLOCK RETURNS (R INT, R INT) AS ..`: engine -637 `duplicate specification of "R" - not supported`, fire-crab bare 42000 (survives). `.. BEGIN C = 'é'; R = 1 / 0; ..` under -ch UTF8: `At block line: 1, col: 72` on both (agrees now). `ledger:TODO`
- **[live]** an exception raised in a procedure lacks the `At procedure "PUBLIC"."HIRE" line: L, col: C` line. *Today:* for a procedure CREATED through fire-crab: engine `-At procedure "PUBLIC"."PE" line: 4, col: 5`, fire-crab nothing after `-boom` (no debug info stored, see 301). For an engine-created procedure the line is printed identically - so only fire-crab-compiled routines are affected. `ledger:TODO`
- **[narrowed]** Assorted statements (`ON DELETE RESTRICT`, `UPDATE ... ORDER BY/ROWS`, trigger with `ACTIVE`, `NUMERIC(9,2) DEFAULT 3.25`, `DEFAULT (3+4)`, DDL parse rejections) answer a bare `Dynamic SQL Error`. *Today:* Now agree: `UPDATE TU SET V=9 ORDER BY ID ROWS 1`, `NUMERIC(9,2) DEFAULT 3.25`, `CREATE TRIGGER ... ACTIVE BEFORE INSERT`. Still bare `Dynamic SQL Error` on fire-crab vs engine `-104 Token unknown - line/col`: `ON DELETE RESTRICT`, `DEFAULT (3+4)`, `(A INTEGER,, B INTEGER)`, `(A INTEGER FOO)`, `ALTER TABLE TU ADD`. `ledger:7098`
- **[live]** Blob-id numbering within a page differs after two plain INSERTs of a text blob. *Today:* Engine shows `81:0`, `81:1`; fire-crab `81:0`, `81:2`. Contents identical; cosmetic. `ledger:7106`
- **[MEDIUM, live]** a folded scalar subquery sizes an LPAD from the data: `LPAD(U, (SELECT MAX(ID) FROM T))`. *Today:* MAX(ID)=2 over a UTF8 VARCHAR(10): engine `448 VARYING len 65532`, fire-crab `len 8`. Rows agree. `ledger:8442`
- **[LOW, live]** `EXECUTE BLOCK AS BEGIN EXECUTE STATEMENT 'CREATE TABLE <64 x K> (A INTEGER)'; END` loses the `Name longer than database column size` text. *Today:* Engine: `-104 Name longer than database column size / At line 1, column 14 / At block line: 1, col: 24`. fire-crab: bare `Dynamic SQL Error`. Both refuse; the 63-char control succeeds on both. `ledger:7302`
- **[LOW, live]** `CREATE TABLE "<64 x U+1F600>" (A INTEGER)` refuses with a different text. *Today:* Engine: `-104 token size exceeds limit / At line 1, column 14`; fire-crab: `-104 Name longer than database column size / At line 1, column 14`. 63 emoji accepted by both. `ledger:7336`
- **[LOW, live]** A blank-only delimited name (`CREATE TABLE " " (...)`, `(" " INTEGER)`) is refused with the wrong text. *Today:* Engine: `-104 Zero length identifiers are not allowed`; fire-crab: `-104 Name longer than database column size` (same line/column). `CREATE TABLE ""`: engine same Zero-length text, fire-crab bare `Dynamic SQL Error`. `ledger:7348`
- **[LOW, live]** Duplicate constraint/index name in CREATE TABLE reported as a duplicate table. *Today:* `CREATE TABLE D2 (A INTEGER, CONSTRAINT KX UNIQUE (A))` beside index KX: engine `42S11 Index "PUBLIC"."KX" already exists`; fire-crab `42S01 Table "PUBLIC"."D2" already exists`. Both refuse. `ledger:7670`
- **[LOW, narrowed]** Service backup I/O error sent without its string arguments; `COALESCE` over a system CHAR column refuses; view VARCHAR describes 80 wide. *Today:* Still live: backup to `/nonexistent-dir/x.fbk` via fire-crab's service manager prints `I/O error during "<Missing arg #1 ...>" operation for file "<Missing arg #2 ...>"` (engine: `cannot open backup file ...`). Agree now: `SELECT COALESCE(RDB$RELATION_NAME,'x')`, and the view describe (see 7150). `ledger:7701`
- **[LOW, narrowed]** `ALTER TABLE ... DROP <column>` leaves orphan CHECK constraints (quoted form writes); `DROP TABLE <view>` succeeds; system columns describe as UNICODE_FSS. *Today:* No divergent write any more: dropping a CHECK-referenced column (unquoted and quoted) is refused by both and the catalog is identical; only the text differs (engine `ALTER TABLE ... failed / no current record for fetch operation`, fire-crab `cannot delete COLUMN ... there are 2 dependencies`). `DROP TABLE VW` refused identically; RDB$RELATION_NAME describes `charset: 4 SYSTEM.UTF8` on both. `ledger:7705`
- **[LOW, narrowed]** Aliased UPDATE/DELETE qualifying a column with the target relation name refuses generically instead of -206. *Today:* `DELETE FROM TQ t WHERE TQ."a" = 99` and `UPDATE "Order" o SET "Order"."value" = 'q'` now give the identical `-206 Column unknown` with position. Still generic on fire-crab: `UPDATE TQ t SET A = A RETURNING TQ.ID` (engine `-206 Column unknown "TQ"."ID" At line 1, column 33`). `ledger:7715`
- **[LOW, live]** a literal column of a derived join side (`JOIN (SELECT ID, V, 7 AS L FROM K1) d`, projecting `d.L`) is announced Nullable. *Today:* engine `496 LONG` (not nullable); fire-crab `496 LONG Nullable`. Rows agree. `ledger:7816`
- **[LOW, narrowed]** unknown column of a derived table/view answers generic 42000 instead of -206; runtime conversion/truncation under INSERT...SELECT raises 42000. *Today:* VIEW alias (`SELECT v.NOPE FROM VK v`) now matches the engine's `42S22 -206 "V"."NOPE"`, and truncation under INSERT...SELECT matches (`22001`, expected length 2 actual 3). Still bare 42000: `d.NOPE` over a derived table in select list / ON / WHERE / INSERT...SELECT (engine -206 `"D"."NOPE"` + position), and `INSERT INTO TG (ID, V) SELECT ID, S FROM K1` (engine `22018 conversion error from string "abc"`). `ledger:7820`
- **[LOW, live]** a failed `UPDATE ... RETURNING` omits the trailing `Records affected: 0`; blob ids after `INSERT ... SELECT` of blobs differ. *Today:* `UPDATE K1 SET V = 1/0 WHERE ID = 1 RETURNING ID` under SET COUNT ON: engine prints the `ID` header, 22012, `Records affected: 0`; fire-crab prints 22012 only. `INSERT INTO BL2 SELECT ID, B FROM BL`: second blob id `84:1` engine vs `84:2` fire-crab, contents identical. `ledger:7821`
- **[LOW, live]** a failed `UPDATE/DELETE ... WHERE ID = 1 OR 1/0 > 0` on an indexed column reports rows in the count where the engine reports 0. *Today:* `UPDATE P SET A = 9 WHERE ID = 1 OR 1/0 > 0`: both raise 22012, engine `Records affected: 0`, fire-crab `1`; `DELETE ... WHERE ID IN (1,2) OR 1/0 > 0`: engine 0, fire-crab 2. Data identical afterwards. `ledger:7831`
- **[LOW, narrowed]** through a view statement, -206 / 22001 / 22018 / 22003 all answer a bare Dynamic SQL Error; `UPDATE VJ ... WHERE NOPE = 1` gets the read-only vector. *Today:* -206 through a trigger view now matches (`UPDATE VW SET NOPE = 1`, `... WHERE NOPE = 1`). Still bare 42000: `UPDATE VW SET A = 'abc'` (engine 22018) and `SET A = 99999999999` (engine 22003). `UPDATE VJ SET A = 1 WHERE NOPE = 1` over a join view: engine -206 `"NOPE"`, fire-crab `42000 cannot update read-only view "PUBLIC"."VJ"`. fbclient -504, WIN1252 input describe and `select=N` info items not probed. `ledger:7918`
- **[LOW, live]** a NOT NULL outer column used inside a lateral's expression (`LATERAL (SELECT a.W * 2 AS Z FROM RDB$DATABASE) x`) is announced Nullable. *Today:* engine `580 INT64` (not nullable); fire-crab `580 INT64 Nullable`. Value agrees. `ledger:8453`
- **[LOW, narrowed]** a multi-row scalar subquery raises 21000 at prepare where the engine describes first and raises at fetch. *Today:* unchanged from 11-05: same `21000 multiple rows in singleton select` on both; the engine prints the output SQLDA (`496 LONG N`) and header first, fire-crab prints no SQLDA. `ledger:8568`

### Missing features (also under their phase items above)

- **[P3, narrowed]** system packages, batch API, ON EXTERNAL, UDR/plugins, trace, encryption, replication, Windows/XNET, external tables. *Today:* RDB$SQL.PARSE_UNQUALIFIED_NAMES **agrees** (the only package routine that answers). Still refused (engine answers): RDB$TIME_ZONE_UTIL.DATABASE_VERSION() and .TRANSITIONS(..), RDB$BLOB_UTIL (OPEN_BLOB/READ_DATA in EXECUTE BLOCK, IS_WRITABLE in a SELECT) - the "BLOB_UTIL / TIME_ZONE_UTIL may be done" hint is FALSE on the wire; RDB$PROFILER.START_SESSION; RDB$SQL.EXPLAIN; EXECUTE STATEMENT .. ON EXTERNAL (engine 16); UDR `CREATE FUNCTION .. EXTERNAL NAME 'udf_compat!UC_div' ENGINE UDR` (engine 3.0); external table (engine round-trips 'abcd'); ALTER DATABASE ENCRYPT (engine HY024 plugin failed to load, fire-crab bare 42000); publication DDL (216); trace service "feature is not supported". Batch API NOT-PROBED (no OO-API client at hand); Windows/XNET n/a. (Hints BIT_LENGTH / OVERLAY / ASCII_CHAR: all three agree - 24 / aXYef / A.) `ledger:TODO`
- **[MEDIUM, live]** `CREATE VIEW ... WITH CHECK OPTION` is refused. *Today:* `CREATE VIEW VC AS SELECT ID, A FROM T WHERE A < 100 WITH CHECK OPTION`: engine creates it (2 CHECK_n triggers, violating INSERT/UPDATE raise 23000); fire-crab bare `42000`, view absent (`Table unknown "VC"` after). `ledger:7898`

### Divergences kept on purpose (the engine is the questionable side; still diverging)

- **[live]** the engine's statement cache reuses a prepare-time DECFLOAT fold made under another `SET DECFLOAT ROUND` mode. *Today:* one isql session, `SET DECFLOAT ROUND CEILING; SELECT CAST(12345678901234567895 AS DECFLOAT(16)) R1 ..` then `SET DECFLOAT ROUND DOWN;` same text: engine 2182 answers ..457E+19 again (fresh text `.. R1FRESH` answers ..456E+19); fire-crab answers ..456E+19. Still reproducible on the installed engine; still nothing for fire-crab to do. `ledger:TODO`
- **[live]** watch Firebird #9158; when fixed, promote nanrow section 6 pins. *Today:* the repro still diverges on the installed 2182: `SELECT ID FROM T WHERE N IN (SELECT N FROM T)` and the correlated EXISTS over rows (1,NULL),(2,0): engine NO ROWS, fire-crab 2 (`.. OR 1 = 0` gives 2 on both). Engine not fixed here - pins must stay. `ledger:TODO`
- **[live]** GROUP BY a DECFLOAT column holding NaN: the engine merges Infinity/NaN, here every value its own group. *Today:* `SELECT A, COUNT(*) FROM DN GROUP BY A` DECFLOAT(16): engine 0.00/1/2 and `NaN 3`; fire-crab now RAISES 22000 Decimal float invalid operation (traps on or off). DECFLOAT(34): engine three groups then 22000 under default traps, `NaN 3` with `SET DECFLOAT TRAPS TO`; fire-crab 22000 with no rows both ways. `GROUP BY -A`: engine `-0.00 6`, fire-crab 42000. `ledger:TODO`
- **[MEDIUM, live]** `A > ALL (SELECT V FROM E WHERE 1 = 0)` answers 0 rows on the engine, every row on fire-crab. *Today:* unchanged: engine 0 rows, fire-crab 5 rows. Over an empty TABLE both answer 5 rows. `ledger:7829`
- **[MEDIUM, live]** nested correlated scalar inside EXISTS (`EXISTS (SELECT 1 FROM E WHERE E.TID = T.ID AND E.V = (SELECT MAX(V) FROM E e2 WHERE e2.TID = T.ID))`) - engine's hash semi-join answers one row. *Today:* engine answers `1` only; fire-crab answers `1,2,3,5` (the SQL meaning for the fixture). `ledger:7830`

### Recorded, not re-measured (needs a second attachment, a driver bind, or internals)

- **[P1, not probed]** typed lock series, `-w` cycles, PIO_open locking, multi-process lock table. *Today:* architecture work with no SQL shape; needs multi-process timing fixtures. `ledger:TODO`
- **[P1, not probed]** page cache eviction; background/cooperative GC. *Today:* no cheap differential shape (needs heavy fixtures / internals counters). `ledger:TODO`
- **[P4, not probed]** a Rust fbclient and standalone isql/gbak/gfix/gsec/nbackup; decide on gpre/qli. *Today:* target/release holds only fc* crate binaries (fcwire, fcsvc, fcdsql, ..) - no isql/gbak/gfix/client-library replacements; nothing differential to measure. `ledger:TODO`
- **[not probed]** decide the reference engine build for the engine-side pins that are red on this box. *Today:* `isql -z` = LI-T6.0.0.2182 (3e1aacb) - NOT the 6.0.0.2196 (56d656b) the neighbouring [x] bullet says the reference moved to, and /opt has no `firebird_20261003_1116.tar.gz` (tarballs: 20260505, 20260510, 20260512, 20260923). The named gates were not re-run (a sweep is running; no extra load). `ledger:TODO`
- **[not probed]** the local engine hits `pthread_mutex_trylock failed. Error code 22` under parallel sweeps. *Today:* /opt/firebird/firebird.log (206995 lines, written today) has 0 `pthread_mutex_trylock` lines; nothing reproduced (no load added). Log may postdate / differ from the box the note describes. `ledger:TODO`
- **[not probed]** serve-real-gbakverbose.sh went red in two sweeps on an engine-side intermittent gbak service failure. *Today:* intermittent under load, engine-side; not re-run (no extra load allowed). QA-hygiene note rather than a fire-crab defect. `ledger:TODO`
- **[MEDIUM, not probed]** Design hazard: the gbak-restore FK path inherits `check_partner_compatible` and could over-refuse. *Today:* No misfire shape was ever recorded; nothing concrete to measure (restores of FK shapes in g2 succeeded). `ledger:7530`
- **[MEDIUM, not probed]** `create_database_file` ignores gbak's DPB (page size, overwrite) and `gbak -r` restores into the old database. *Today:* Needs gbak -r over an existing database through the wire with DPB variations; not attempted. `ledger:7697`
- **[MEDIUM, not probed]** a SELECT over a view under SNAPSHOT TABLE STABILITY does not reserve the base table against a concurrent NO WAIT writer. *Today:* needs two concurrent attachments with one holding a transaction open; not measurable with the single-session probe helper. `ledger:7893`
- **[LOW, not probed]** Last-resort wide scan in `fk_partner_could_carry` when a deferred-drop index descriptor is unreadable may over-refuse a parent DELETE. *Today:* Needs an unreadable index-root descriptor; not reachable from SQL (the bullet itself says it was never reached). `ledger:7264`
- **[LOW, not probed]** Compiled BLR request slots leak until `op_release`. *Today:* Internal resource leak, not observable from SQL output. `ledger:7698`
- **[LOW, not probed]** An index on a quoted column is not chosen for a single quoted predicate. *Today:* Not measurable through isql: with `SET PLAN ON` fire-crab returned no PLAN line at all, even for an unquoted indexed column and a plain natural scan (engine prints `PLAN (... INDEX (QIX))`). Rows agree. `ledger:7721`

## How this is gated

A full run is `qa/sweep.sh` (one gate per core; ~20 minutes on eight).
Its last lines are the verdict: `nothing unexpected`, or the gates that
are NEW red, whose count MOVED, or that went GREEN against
[`qa/known-red.txt`](../qa/known-red.txt) - that file is the register of
every expected-red gate with its count and reason, and a line leaves it
when its gate goes green. `qa/probe.sh <tag> <port> <setup.sql>
<query.sql>` is the one-off differential probe (a fresh database on the
engine, a copy for this server, `SAME` / `DIFF`).

A slice that wires an engine mechanism in needs two gates of different
kinds: a **coverage** check that the mechanism was REACHED (the page
exists at the predicted number, the counter is non-zero, the lock was
enqueued) — because "wired in but never used" passes every behaviour
gate — and the existing behaviour gates, unchanged, as the floor. A
gate that cannot fail is not a weaker check; it is a source of false
confidence. And before believing a gate that fails is a regression,
run the OLD binary: a server that improved past a recorded refusal
reads exactly like one that broke.

**THE THIRTEEN GATES NOBODY WAS RUNNING — WIRED IN 2026-08-28.** Their
`$1` is a prepared DATABASE rather than a port, and the runner had
nothing to give them, so in every sweep each printed a usage line and
exited 1: `join`, `outerjoin`, `project`, `insert`, `syscat`,
`joinchain`, `joingroup`, `orderagg`, `groupby`, `having`, `query`,
`where` and `types` — **171 checks over the core query surface** (joins,
grouping, HAVING, projection, the system catalogue, the type matrix)
that nothing was watching. They pass, so nothing had rotted; but a gate
nobody runs is a gate that has stopped telling the truth. The runner
builds the two fixtures once (`qa/mkjoindb.sh`, `qa/mktypesdb.sh`) and
hands each gate its OWN COPY, because they write.

**AND THE SUMMARY WAS BLIND TO THEM.** It counted DIFF and FAIL LINES,
so a gate that dies without printing one was invisible — which is
exactly how thirteen gates could fail in every sweep while the summary
said 0. A non-zero `rc` is now counted and reported beside them.

**RUNNING THEM ALL: `qa/sweep.sh`.** The suite is 340 gates and was
45-60 minutes serially, which is long enough that it stops being run.
A gate is mostly WAITING — on its own `fcwire`, on the engine at 3050,
on fsync — so it is latency-bound before it is CPU-bound, and a few at
once shortens the wall clock well past the core count: **1659s at -j 4,
340 gates, 9321 checks, 0 DIFF**. What makes it safe is that a gate
already takes its port as `$1` and builds its own scratch databases, so
each gets a private one. Three things it must get right, each learned
by getting it wrong: the log keeps the SERIAL `=== gate` / `--- rc=`
format and buffers each gate whole, because every habit built around a
sweep greps for those; gates that MEASURE TIME or contention run alone
afterwards, since a parallel sweep makes a loaded box and such a gate
starts reporting the load instead of the server; and `$1` is a PORT for
327 gates but a DATABASE PATH for 13, which does not error — it fails
eleven checks with an I/O error naming a file called "20676".

Ordering the slow gates first (`qa/sweep-times.txt`, kept in the repo)
measured NO gain here — 1659s either way. At -j 4 this two-core box is
saturated, so the wall clock is total work over parallelism and no
schedule changes total work; the ordering is kept because it costs
nothing and does pay on a wider box or a filtered run. The remaining
lever is the slow gates themselves: `textcolcmp` alone is 291s of the
1659.

Those 13 database-path gates (`join`, `groupby`, `having`, `query`,
`project`, `where`, `insert`, `syscat`, `types`, `outerjoin`,
`joinchain`, `joingroup`, `orderagg`) have never run in ANY sweep,
serial or parallel. Wiring their fixtures in is real uncovered surface.

**Where a gate's time goes (measured 2026-12-12).** One trivial cell
against the engine costs 93 ms as the gates ask it - a fresh `isql` and
attach per cell - 59 ms through a bare file path, and 2.7 ms (TCP) or
1.4 ms (embedded) when one session answers every cell. The attach is
the cost, not the network: a persistent session per gate side is the
speed-up worth building, and an embedded reference changes little once
that exists. The plan and its open questions are in `TODO.md`.

The first gate moved (`psqlassign`, through `qa/session.sh`) showed the
other half: 456 s became 26.5 s, but most of it was fcwire reloading
every user function's signature on every prepare (640 ms for `SELECT 1`
on that fixture; memoised per image and transaction, 23 ms). The sweep
went from 1264 s to 1139 s with one gate moved.

Speed is measured too now (`qa/bench.sh`, the same statements under the
engine and under fcwire). The catalog memo (`ods::memo`: an answer lives
as long as the pages it was read from) took a key lookup from 8.5 ms to
1.6 and `IN (SELECT ...)` from 9.3 s to 81 ms; the engine is still 4-5x
faster on small statements and far ahead on PSQL loops. What is next is
in `TODO.md` under SPEED.
