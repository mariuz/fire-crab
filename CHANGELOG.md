# Changelog

The unit of progress is the **increment**: one converted piece with its
differential gate against the live C++ engine, one commit each. This
file groups those increments by day and theme, newest first. A
**version** is a tag over a verified state of them - the first is
v0.1.0 (2026-12-16), which takes in every entry below its heading; v0.2.0
(2026-12-17) takes in those between the two, v0.2.1 (2026-12-18) the fixes
after it, v0.3.0 (2026-12-18) the session statements and crates.io, v0.4.0 (2026-12-19)
privileges, v0.4.1 (2026-12-19) routines, and a fix for tables they damaged, v0.4.2
(2026-12-19) a fix for queries that ended the server, v0.4.3 (2026-12-19) damaged
pages and the first proofs, v0.4.4 (2026-12-19) a fix for blobs read past released pages,
v0.5.0 (2026-12-19) local temporary tables and a faster restore,
v0.5.1 (2026-12-19) a blob column's collation,
v0.5.2 (2026-12-20) comparisons with text blobs,
v0.5.3 (2026-12-20) faster commits and index inserts,
v0.5.4 (2026-12-20) DECFLOAT(16), zoned times, joined derived tables,
v0.5.5 (2026-12-20) subqueries in writes, views over GENERATE_SERIES,
v0.5.6 (2026-12-20) writes in stored bodies, IN lists of text,
v0.5.7 (2026-12-20) writes in triggers and functions,
v0.5.8 (2026-12-20) views over a UNION, views read by stored bodies,
v0.5.9 (2026-12-20) prepared statements read the clock at each execution,
v0.5.10 (2026-12-20) the clock in stored bodies, parameters with a time zone,
v0.5.11 (2026-12-20) aggregates of expressions inside larger ones, the clock as an argument,
v0.5.12 (2026-12-20) RAND() and GEN_UUID() over a table, expressions over a derived table's aggregates,
v0.5.13 (2026-12-20) triggers and stored functions, transaction triggers for statements,
v0.5.14 (2026-12-21) a generator drawn over a join, three spellings the engine reads,
v0.5.15 (2026-12-21) views over a derived table,
v0.5.16 (2026-12-21) a large flush without the graph,
v0.5.17 (2026-12-21) plan lines for aggregates,
v0.5.18 (2026-12-21) the trace service,
v0.5.19 (2026-12-21) the trace's prepare, parameters and plans,
v0.5.20 (2026-12-21) system privileges,
v0.5.21 (2026-12-21) the services' privileges, GRANTED BY,
v0.5.22 (2026-12-21) global mappings, a backup's own attachment,
v0.5.23 (2026-12-22) EXECUTE STATEMENT .. ON EXTERNAL,
v0.5.24 (2026-12-22) ON EXTERNAL calls that recurse, procedures checked when created,
v0.5.25 (2026-12-22) SELECT .. WITH LOCK takes its rows,
v0.5.26 (2026-12-22) WITH LOCK in stored bodies, SKIP LOCKED,
v0.5.27 (2026-12-22) computed columns typed as the engine types them,
v0.5.28 (2026-12-22) declared-type computed columns; gh_7810,
v0.5.29 (2026-12-22) computed columns through joins, views, indexes and ALTER,
v0.5.30 (2026-12-22) expression indexes find rows,
v0.5.31 (2026-12-22) conditions as computed columns, INT128 expression indexes,
v0.5.32 (2026-12-23) index plans for aliases, text ranges and DESC compound indexes,
v0.5.33 (2026-12-23) DATE/TIME/TIMESTAMP indexes and their ORDER, read counters,
v0.5.34 (2026-12-23) navigation like the engine, explained plans for navigated and sorted reads,
v0.5.35 (2026-12-23) MIN / MAX over a join by navigation, aggregate plans and explained plans,
v0.5.36 (2026-12-23) plan lines and explained plans for joins,
v0.5.37 (2026-12-23) the engine's costed join order,
v0.5.38 (2026-12-23) join order with a WHERE,
v0.5.39 (2026-12-23) ORDER BY and indexed filters in costed joins,
v0.5.40 (2026-12-23) WHERE indexes beside join indexes, the engine's table size estimate,
v0.5.41 (2026-12-23) filters on join columns, a comparison's copies over its class,
v0.5.42 (2026-12-23) ORDER BY navigation candidates in costed joins,
v0.5.43 (2026-12-24) compound indexes in costed joins,
v0.5.44 (2026-12-24) ONs of several equalities in costed joins,
v0.5.45 (2026-12-24) two-table joins and FIRST n in costed joins,
v0.5.46 (2026-12-24) compound indexes matched deeper with WHERE comparisons,
v0.5.47 (2026-12-24) several comparisons on one indexed column in costed joins,
v0.5.48 (2026-12-24) a WHERE match beside two indexed join columns,
v0.5.49 (2026-12-24) an ORDER BY walk on the index the WHERE matches,
v0.5.50 (2026-12-24) joins led by a navigated stream,
v0.5.51 (2026-12-24) several WHERE indexes on one stream,
v0.5.52 (2026-12-24) first-rows rivers after a pending sort,
v0.5.53 (2026-12-24) plans of joins with a WHERE or an ORDER BY,
v0.5.54 (2026-12-24) explained plans of sorted joins,
v0.5.55 (2026-12-25) explained plans of FIRST n and of walks beside indexes,
v0.5.56 (2026-12-25) descending indexes in joins,
v0.5.57 (2026-12-25) grouped joins with a WHERE,
v0.5.58 (2026-12-25) sorts of fields of every width,
v0.5.59 (2026-12-25) views among a join's streams,
v0.5.60 (2026-12-25) outer joins in longer chains,
v0.5.61 (2026-12-25) a long text into a DOUBLE refuses as the engine's does,
v0.5.62 (2026-12-25) RDB$CONFIG reads this server's firebird.conf; sNaN cells promoted,
v0.5.63 (2026-12-25) explained plans of outer joins in longer chains,
v0.5.64 (2026-12-25) explained plans of outer chains led by a hash join,
v0.5.65 (2026-12-25) outer chains with a WHERE on their inner head,
v0.5.66 (2026-12-25) explained plans of outer chains with a WHERE on their head,
v0.5.67 (2026-12-25) explained plans of outer chains led by an inner join,
v0.5.68 (2026-12-26) outer chains with an inner join after a LEFT one,
v0.5.69 (2026-12-26) several inner joins after an outer river,
v0.5.70 (2026-12-26) explained trees of the hashes in outer chains,
v0.5.71 (2026-12-26) an outer river read by an index, hashed,
v0.5.72 (2026-12-26) an inner head in an outer river,
v0.5.73 (2026-12-26) every generated outer chain explained,
v0.5.74 (2026-12-26) FULL joins,
v0.5.75 (2026-12-26) deferred packets and faster tests,
v0.5.76 (2026-12-27) a database's own collations,
v0.5.77 (2026-12-27) more of a WHERE by index, faster index inserts,
v0.5.78 (2026-12-27) stored functions and conditions anywhere in a routine, faster DDL,
v0.5.79 (2026-12-27) restores over the network keep everything, and are faster,
v0.5.80 (2026-12-27) quoted names kept, triggers in the engine's order, faster index lookups,
v0.5.81 (2026-12-28) joins under a WHERE as fast as the engine's, FIRST that stops, RDB$DB_KEY,
v0.5.82 (2026-12-28) procedures and blocks that write by key, EXCEPTION compiled, loops that see what they change as the engine's do,
v0.5.83 (2026-12-28) every EXECUTE BLOCK compiled, MIN, MAX and FIRST from one end of an index, subqueries in loops as the engine's,
v0.5.84 (2026-12-29) columns that become texts, faster lookups through views and joins without an index,
v0.5.85 (2026-12-29) backups over the network, connections that outlast 32,764 statements, faster restores of blobs,
v0.5.86 (2026-12-29) procedures that call procedures, handlers of one error and explicit cursors on the compiled route,
v0.5.87 (2026-12-29) declared cursors as the engine has them, totals folded as they are read,
v0.5.88 (2026-12-29) joins added up a row at a time, subqueries beside aggregates,
v0.5.89 (2026-12-29) loops over joins a row at a time, CROSS JOIN and computed columns in stored bodies,
v0.5.90 (2026-12-30) INSERT .. SELECT three times faster, checks that read other rows, WITH CHECK OPTION,
v0.5.91 (2026-12-30) MERGE compiled and its wrong writes fixed, CREATE DATABASE keeps the file that is there,
v0.5.92 (2026-12-30) numbers read as the operator reads them, DOUBLE beside NUMERIC a hundred times faster,
v0.5.93 (2026-12-30) parameters under arithmetic wherever they stand, subqueries run per row twice as fast,
v0.5.94 (2026-12-30) old versions go when their transaction ends, a sweep keeps what a snapshot reads,
v0.5.95 (2026-12-31) functions see the writes before them, parameters kept across a UNION, MERGE with subqueries in one pass,
v0.5.96 (2026-12-31) quoted names of any characters, a transaction starts without walking the old ones,
v0.5.97 (2026-12-31) functions that read tables called from any statement, SELECT reports its row count. The full per-increment record is the git
history (each commit message carries the differential's numbers); the
deep narrative lives in [docs/qa-and-benchmarks.md](docs/qa-and-benchmarks.md)
and [docs/methodology.md](docs/methodology.md).

Format inspired by [Keep a Changelog](https://keepachangelog.com/); the
categories are the project's own: **Converted** (a new engine behavior,
differential-gated), **Fixed** (a divergence from the engine, and how it
was caught), **Guarded** (a wrong-answer path closed by refusal).

## v0.5.20 — 2026-12-21

System privileges: a role's, RDB$ROLE_IN_USE and RDB$SYSTEM_PRIVILEGE, REVOKE DEFAULT,
no_db_triggers, CREATE DATABASE by an administrator, MON$AUTH_METHOD; a DDL failure inside EXECUTE STATEMENT is
catchable. The full sweep: 644 gates, 30,879 checks the same as the engine.
The upstream suite: 1131 of 2893.

## v0.5.27 — 2026-12-22

Computed columns typed by describing their expression, at any
position and beside domains; parenthesised columns. The full sweep: 644 gates, 30,876 checks the same as the engine.
The upstream suite: 1191 of 2893.

## v0.5.28 — 2026-12-22

Declared-type computed columns, created and read through their field;
a computed text read in its stored set by any attachment (gh_7810). The full sweep: 644 gates, 30,887 checks the same as the engine.
The upstream suite: 1197 of 2893.

## v0.5.32 — 2026-12-23

More queries read an index as the engine does, CREATE INDEX waits for
a table's unfinished writers, and an index expression that fails names itself. The full sweep: 650 gates, 30,966 checks the same as the engine. The sweep's one new result, the concurrency gate's writer-wait check failing on the
engine and fc alike under the full load, passed twice when the gate ran alone.
The upstream suite: 1218 of 2893.

## v0.5.44 — 2026-12-24

A join whose ON holds several equalities is planned, with the filters the
engine applies to the conjuncts no index matches. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## v0.5.45 — 2026-12-24

Two-table joins with no WHERE take the costed search, and FIRST n follows
the engine's first-rows mode. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1265 of 2893.

## v0.5.46 — 2026-12-24

A compound index whose later segments a WHERE comparison reaches is priced
in costed joins. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## v0.5.51 — 2026-12-24

Several WHERE indexes on one stream, a unique equality among them, are
planned in costed joins as makeInversion chooses. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1265 of 2893.

## v0.5.52 — 2026-12-24

FIRST n joins with a sort pending price every river after the first in
full first-rows mode, as formRiver leaves them. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## v0.5.54 — 2026-12-24

Joins under a sort, led by a walked index, or with a hash join buffered
inside another get the engine's explained tree. The full sweep: 659 gates, 31,370 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-26 — explained trees of chains a FULL pair heads (`crates/wire`)

- A three-stream chain a FULL pair heads, with no WHERE, explains as the
  same chain with the pair a LEFT join, the LEFT pair's subtree replaced
  by the pair's `Full Outer Join` - where the two are one plan (the FULL
  chain's line with the pair written as its LEFT half is the LEFT
  chain's).
- A FULL last link over a FULL pair: the reversed half reads the pair's
  `Full Outer Join` under a `Filter` (the ON) however T reaches it, every
  read of the driving stream by the ON's index - its leaf a `Filter` over
  the lookup where it drives, the lookup under the `Filter` already there
  where it is the optional side.
- Over the 300 generated FULL joins, 220 explained trees are the engine's
  (186 before), none otherwise. The join-order gate explains 2181 (floor
  2181).

## 2026-12-26 — explained trees of FULL joins (`crates/wire`)

- A two-stream FULL join explains as the engine does: `Full Outer Join`
  over the trees of its two LEFT halves (`A LEFT JOIN B`, `B LEFT JOIN
  A`), each as that join explains alone, under a `Filter` for a WHERE that
  keeps it FULL.
- A two-stream LEFT join under a WHERE gets the outer chain's head-WHERE
  rendering (the preserved stream's `Filter`, a range carried through the
  ON a second one), which before declined every LEFT pair with a WHERE.
- A FULL last link of a three-stream chain explains as `Full Outer Join`
  over the head LEFT JOIN T and the reversed half: T's scan, then the
  head's tree with the ON's index reaching its driving stream - that
  leaf a `Filter` over the lookup - or, with no index, a `Filter` over the
  whole head. A swapped one (RIGHT) is the reversed half alone, T's scan
  under the WHERE's `Filter`. Declined: a WHERE other than IS NULL tests
  over a kept FULL, one on the ON's own column of T over a swapped one
  (the engine carries it into the head), a FULL head.
- Over the 300 generated FULL joins, 186 explained trees are the engine's
  (62 before), none otherwise. The join-order gate explains 2177 (floor
  2177).

## v0.5.97 — 2026-12-31

A write, a join or a view may call a stored function that reads tables. A SELECT
reports how many rows it sent.
The full sweep: 709 gates, 31,879 checks the same as the engine.
The upstream suite: 1426 of 2892.

## 2026-12-31 — functions that read tables, called anywhere (`exe`, `wire`)

**Converted**
- A plain `UPDATE`, `DELETE`, `INSERT .. SELECT` or `UPDATE OR INSERT` that calls a stored function which reads
  tables. It is compiled and run row by row, so the function sees what the statement has written so far. A write
  through a view whose text is all there is to it (no CHECK OPTION, no trigger) is compiled over its base table.
- A loop that writes is refused for the functions in its query only where one of them reads a table the loop writes
  and the order of the reads is not known; it was refused for a function that reads any table.
- Such functions in joins, derived tables, views, UNIONs, windows and correlated subqueries: 182 of 304 queries
  refused, 2 now. A function, or a subquery, that answers BOOLEAN is a condition: `IIF(F(ID), 1, 0)`.
- `isc_info_req_select_count`, 0 until now: the rows sent of a query, the rows the loop of a write read, the rows of
  a block's loops. An EXECUTE BLOCK reports its writes. The four counters come in the engine's order.

**Fixed**
- `FOR SELECT F(..) FROM T .. DO UPDATE T ..`, interpreted, called F for every row before the body ran for the first:
  the engine calls it at each row, after the updates of the rows before. Refused where F reads what the body writes.
- An EXECUTE BLOCK that holds an UPDATE with such a function was refused at its prepare.

**Faster**
- The value of a function that only reads is kept for the same arguments while the tables it reads stay as they are
  (`steady_function`): 100,000 calls over 10 different arguments 1190 -> 126 ms, the engine 310. A table's description,
  its columns' and its defaults are read once, not at each call.

- Gate `fncalls`.

## v0.5.96 — 2026-12-31

A quoted name may hold any characters. A transaction starts without looking at every
older one.
The full sweep: 708 gates, 31,867 checks the same as the engine.
Three checks of `semchk` were recorded as differences and agree now: names of CTEs in quotes. They are pinned, and
the gate passes.
The upstream suite: 1426 of 2892.

## 2026-12-31 — quoted names of any characters (`ods`, `dsql`, `wire`)

- A QUOTED NAME MAY HOLD ANYTHING: a dot, a comma, a bracket, a colon, a quote, a space, a leading blank. `SELECT "a.b"`,
  `INSERT INTO T("a,b")`, `ALTER TABLE .. ADD "Price (EUR)"` were refused or read as something else: of 1456 answers over 91 names 685
  were not the engine's. The many scans of a statement's text took such characters for syntax. A name of that kind now travels inside
  the process with its ASCII characters written as private-use ones (`names.rs`), which no scan stops at; it is bare again in the file,
  in BLR, in every answer and in a position an error names. The gate `namesql` also looks for the inner form in the files.
- A panic on slicing a statement inside a character of several bytes, in two places: any name outside ASCII could reach them.
- An index, a CHECK or a view over such a name restores from a backup, in both directions. A role named `"r.d"` is found when the
  attachment asks for it, and `RDB$ROLE_IN_USE` knows it.
- THE START OF A TRANSACTION LOOKED AT EVERY TRANSACTION SINCE THE FILE WAS MADE, one by one. The inventory is passed 32 at a time
  (`TipPage::next_undecided`): with 130,000 of them behind, a one-row read with its commit takes 1.0 ms, 3.3 before.

## v0.5.95 — 2026-12-31

A stored function sees what its caller wrote before it. Parameters of a UNION's branches
and of derived tables are kept. A MERGE whose branches hold subqueries runs in one pass.
The full sweep: 707 gates, 31,865 checks the same as the engine.
The upstream suite: 1425 of 2892.

## 2026-12-31 — subqueries in a MERGE, functions that see the writes before them (`dsql`, `exe`, `wire`)

- A STORED FUNCTION THAT READS TABLES DID NOT SEE WHAT ITS CALLER HAD WRITTEN: in a block, a procedure or a MERGE, `I = CNT()`
  after an UPDATE counted the rows of before it. A function is a routine of the calling request now (`call_stored`), and its
  conditions are asked row by row as the engine asks them. A DETERMINISTIC one keeps the answers the engine keeps.
- PARAMETERS LOST IN A UNION AND IN A DERIVED TABLE: `SELECT ID FROM S WHERE N < ? UNION ALL SELECT S.ID FROM S WHERE S.ID < ?`
  was described with one parameter. A branch, a derived table or a CTE with a qualified name, a subquery in its list or a
  modifier is planned again, and the parameters before it went. They stay (`plan_query_inner_at_body`, `given`).
- `MERGE .. WHEN MATCHED AND EXISTS (..)`, and subqueries in SET, INSERT values and ON, are compiled in the engine's own order of
  contexts (218 of 225 stored shapes have the engine's BLR to the byte, the others are refused) and run in the one pass: 3000 rows
  0.55 to 7.5 s before, 0.04 to 0.17 s now, the engine 0.02 to 0.2. They see each table as the MERGE found it.
- A `?` in a subquery of a MERGE, of a join's WHERE and of one over a derived table is answered; it was refused. A derived table
  joined to another lost its alias for the subqueries beside it.
- A function called from a query is prepared once: `SELECT SUM(F(ID))` over 3000 rows 155 ms to 17, `R = R + F(I)` in a loop 110 to 10.
- `CREATE TABLE "a(b"` and every name with an open bracket was refused, and lines after it with it. Upstream's gh_8203 draws names at
  random and failed on them now and then.
- Gates `mergesub`, `callseen` and `oddnames`.

## v0.5.94 — 2026-12-30

`gfix -sweep` took rows from an open snapshot, and does not. The file no longer grows
with every UPDATE and rollback. `UPDATE` and `DELETE .. WHERE EXISTS` with a parameter
read the inner table once.
The full sweep: 704 gates, 31,852 checks the same as the engine.
One gate had news there: `createover` allows two CREATE DATABASE three seconds, and the engine took longer beside
the other gates. It allows nine now, and passes.
The upstream suite: 1425 of 2892.

## 2026-12-30 — old versions go when their transaction ends (`ods`, `wire`)

- `gfix -sweep` TOOK ROWS FROM AN OPEN SNAPSHOT: 500 rows it read before were 200 after the sweep. Versions a living
  snapshot reads stay now (`gc::sweep_beside`, `DbGate::live_snapshots`).
- THE FILE GREW WITH EVERY UPDATE AND EVERY ROLLBACK, and each scan of the table with it: 60 rounds over 3000 rows went
  from 314 pages to 1849 and an UPDATE beside an EXISTS from 0.1 s to 1.4 s. A transaction's end collects on the pages
  it wrote (`gc::collect_pages`, the sweep's own page work): a rollback's versions, and those behind a committed
  version that every living snapshot sees. A few pages wait for more, for 32 transactions at most, and pages a snapshot
  holds for a later one. Left to the sweep as before: tables with an expression or partial index, system tables, temporary
  ones.
- `UPDATE` / `DELETE .. WHERE EXISTS (.. U.ID = T.ID AND U.N < ? + 1)` read the inner table by a request for each row. After as many rows
  as it has pages it is read once for its keys (`corr_exists_held`): 0.44 s to 0.04 over 20,000 rows, the engine 0.02.
- A flush writes the pages of old versions before the records that point at them, and a collection's the other way round:
  the records, the pointer page, the page given up, the inventory. A server killed 40 times amid updates and rollbacks of
  4000 rows lost none, and `gfix` finds warnings only.
- Gate `garbage`: 157 answers beside the engine's, then readers and writers at once with every snapshot read twice over,
  and the engine's `gfix` over the files.

## v0.5.93 — 2026-12-30

`WHERE D > ? * 2` over any numeric column, and a `?` under an operator in a
subquery, an IN list or an INSERT .. SELECT, are answered. A subquery run for each
row is planned once.
The full sweep: 703 gates, 31,846 checks the same as the engine.
The upstream suite: 1423 of 2892.

## 2026-12-30 — parameters under arithmetic, wherever they stand (`wire`, `exe`, `ods`)

- `WHERE D > ? * 2` OVER A DOUBLE, FLOAT, DECFLOAT OR INT128 COLUMN was refused; so was a `?` under an operator in a
  subquery's body, in an IN list and in the select list of an INSERT .. SELECT. They are answered, and a `?` beside a
  FLOAT is described FLOAT.
- A subquery's `?` stays a parameter where its body reads it under an operator, and is bound for each run
  (`Expr::CorrSub`'s `args`); a subquery inside it numbers its own (`plan_body`).
- `SET I = COALESCE(?, 0)` ['4.999999999999'] raises 22003 as on the engine: a value position takes the text's digits
  at the slot's width, an operand does not.
- `IIF(N38 > ?, 1, 0)` ['0.9999999999999999'] raised over a NUMERIC(38); the two are aligned in sixteen bytes.
- A text is read into a DOUBLE the engine's way, its digits first and one power of ten after (`cvt_text_to_double`):
  the last digit could differ.
- A SUBQUERY RUN FOR EACH ROW BY THE INTERPRETER WAS PLANNED ANEW FOR EACH OUTER VALUE. Where those are whole numbers
  they are bound to one compiled request (`corr_rows_bound`).
- What a request's tree says of its loops and fields is worked out by its first run and kept with it (`TreeFacts`); it
  was printed and searched at every execution, a fifth of a short statement's time.
- `COALESCE(?, S)`, `IIF`, `NULLIF` AND `CASE` OF TEXTS IN A SELECT took a text longer than `S`; it is 22001 now. The
  column was described 32,765 bytes wide, and has its own width; a UTF8 column beside a NONE one counts characters.
- `UPDATE T SET I = ?` ['2.00000000000'] failed where the engine stores 2, and a text that does not fit says so (22003,
  22001 past the engine's buffer, 22018) and not "Dynamic SQL Error"; only when a row is updated.
- `'0e999'` is 0 in a number column, not out of range; `CAST('5e-1' AS INT128)` and any other text with an exponent
  raised, and is read.
- Zeros at the end of a text's fraction never count, however many ('2.' and 40 zeros); blanks after them do.
- An UPDATE of a view with a trigger reads `COALESCE(?, 0e0)` at the width of the conditional.
- A DOUBLE carried through a statement's text keeps its last bit (`double_spelling`); 309 of them are copied from table
  to table in the gate.
- Gate `paramstmt`: 17,222 answers and descriptions, 157 refused. Some 330 cells of `cmpparam`, `dblparam` and
  `nanparam` recorded as different are the engine's now.

## v0.5.92 — 2026-12-30

A text or double bound under arithmetic is read as the operator reads it, not at
the column's scale. A DOUBLE goes into a NUMERIC(38), and one beside a NUMERIC
is compiled.
The full sweep: 702 gates, 31,832 checks the same as the engine.
One gate had news there: `coalescesib` still recorded three parameter descriptions as different, and they
now match. They are checks now, and the gate passes.
The upstream suite: 1422 of 2892.

## 2026-12-30 — how an operator reads a number (`wire`, `exe`)

- A TEXT OR DOUBLE BOUND UNDER ARITHMETIC WAS READ AT THE COLUMN'S SCALE. It has none of its own and the operator
  decides (`addDialect3`, `multiplyDialect3`, `divideDialect3`): `SET N = 10 / ?` ['1.25'] stored 8.00, the engine's
  10.00; `SET I = N + ?` 13 for 14. `operator_reads` sizes both sides; an exact value keeps its scale and shifts the
  other's. Trigger views go the same way, without a cast of their own spelling.
- A `?` in a CASE, IIF or NULLIF under an assignment has the union of the column's type and the other values'.
- A DOUBLE or FLOAT is stored in a NUMERIC(38) or INT128 column (it was refused but as a CAST), past 2^53 too; and ABS, CEIL, ROUND and
  the like read their `?` as a DOUBLE there: `SET H = CEIL(?)` [2.1] stored 2, the engine's 3.
- The executor assigns a DOUBLE to an exact variable or column, and computes a DOUBLE beside a NUMERIC, a BIGINT past
  2^53 or an INT128. Such a routine ran in the source interpreter: 300,000 passes took 16 s, now 0.15 s.
- An error in the values of an UPDATE or INSERT through a view with triggers keeps its text.
- The text of a whole DOUBLE of 16 digits keeps its point (`1234567890123456.`) in LIST, `||` and compiled routines.
- Gate `operandread`; 59 cells of `cmpparam` recorded as differences are now checks.

## v0.5.91 — 2026-12-30

MERGE into a table without a primary key could write a row several times, and
CREATE DATABASE deleted a file that was no database: both fixed. MERGE is
compiled, with parameters, RETURNING and BY SOURCE in stored bodies.
The full sweep: 701 gates, 31,826 checks the same as the engine.
One gate had news there: `bodychecks` measured a scan at -296 ms, because the machine's clock had stepped back.
It now times with a clock that does not, and passes.
The upstream suite: 1421 of 2892.

## 2026-12-30 — a scaled value multiplied keeps its decimals (`wire`)

- `SET NM = ? * 2` INTO A SCALED COLUMN STORED 2.00 FOR AN EXACT 1.25 (as the Python driver sends it), where the engine
  stores 2.50: only a double and a text are read there as whole numbers. In UPDATE, INSERT, MERGE and views alike.
- A MERGE into a view its triggers write gave the rows of a pair to every pair; each now writes its own.

## 2026-12-30 — CREATE DATABASE where a file already is (`wire`)

- `CREATE DATABASE` OVER A FILE THAT IS NO DATABASE DELETED IT; over a database it opened the old one. Both are now
  "File exists", as on the engine, and the file stays.
- `isc_dpb_overwrite` replaces what is there, where the user may drop it.
- A create over a database, and DROP DATABASE, are refused while others are attached.
- Gate `createover`.

## 2026-12-30 — MERGE compiled, and written by record (`dsql`, `exe`, `wire`)

- A `MERGE` INTO A TABLE WITHOUT A PRIMARY KEY could write a row several times: where one row of the source matched
  several of the target, each pair wrote all of them (`SET V = V + 1` over four such rows added four to each). A pair
  now writes its own record, in every table.
- `MERGE` is compiled and run by the BLR executor, with parameters too: 3,000 rows took 3.7 s.
- A parameter compared with the source's column, and typed ones in the source (`USING (SELECT CAST(? AS INTEGER) ..)`).
- A `NOT MATCHED` branch sees the source alone, one `BY SOURCE` the target alone: a bare name both have is that side's,
  and one of the other side (which stored NULL) is -206 with its place, as is a name neither has.
- `CURRENT_CONNECTION` in compiled bodies.
- In stored bodies: RETURNING .. INTO in every branch, `BY TARGET`, `BY SOURCE` (over a derived source too), `INSERT
  VALUES` without a list, DEFAULT, several branches of a kind with no condition - the engine's bytes.
- RETURNING's rows come in the join's order and `NEW.<col>` is named as the engine names it. A bare name both sides have
  is 42702. After an error `Records affected` tells the rows written before it, for `INSERT .. SELECT` too.
- A target matched twice where no branch inserts: the engine tests the second pair against the row the first one wrote,
  skips it after a DELETE, and may pass, by its join order; here it is always "Multiple source records cannot match the
  same target".
- Gate `mergewalk` (`merge-random.py`: 600 random statements); 21 cells in `dsql-proc-blr`.

## v0.5.90 — 2026-12-30

A CHECK that reads other rows asks them for each row: until now rows that
break it could be stored. INSERT .. SELECT is three times faster, LEFT and
RIGHT joins are read a row at a time, CREATE VIEW takes WITH CHECK OPTION.
The full sweep: 699 gates, 31,798 checks the same as the engine.
The upstream suite: 1420 of 2892.

## 2026-12-30 — CREATE VIEW .. WITH CHECK OPTION, conditions as values (`dsql`, `exe`, `ods`, `wire`)

- `CREATE`, `ALTER`, `RECREATE` and `CREATE OR ALTER VIEW` take `WITH CHECK OPTION`: the two `CHECK_<n>` triggers are
  written as the engine writes them, byte for byte, and the engine fires them in a file made here. The four forms it
  does not take are its own errors. One departure: over `SELECT *` with a list of names the engine 2182 pairs the names
  with the columns the wrong way round, and its triggers compare the wrong ones; those written here pair them in order.
- Through such a view an INSERT leaves the columns it does not show NULL for the condition, whatever default the table
  gives them; the view's condition is tested before the table's CHECKs and before its BEFORE triggers change the row.
  It was tested after both.
- A condition is a value wherever the grammar has one in a stored body: `VALUES (:I, :I > 2)`, `SET B = ID = 3`, the
  branches of IIF, CASE, COALESCE and NULLIF.
- A bound DECFLOAT that no integer column holds is refused with the engine's own words (gate `dfnativebind`).
- Gate `viewoption`; four cells in `dsql-proc-blr`.

## 2026-12-30 — INSERT .. SELECT three times faster, outer joins a row at a time, checks that read other rows (`exe`, `wire`)

- `LEFT` and `RIGHT` joins that feed a total, a loop or an INSERT .. SELECT are read a row at a time, as inner joins
  are since 0.5.89. FULL joins, and joins that feed a sort, are still collected.
- `INSERT .. SELECT` in the wire server keeps its row's plan and stores up to 256 rows in one working copy, where no
  row can see the ones before it. 200,000 rows from a join: 1.05 s, it was 3.4 s.
- **A CHECK that reads other rows was worked out once and remembered**, so INSERT .. SELECT, UPDATE and procedures could
  store rows that break it: `check ((select count(*) from t) < 5)` let 700 rows in. Each row now asks it anew, and sees
  the rows before it. A domain's CHECK with a subquery, refused until now, works the same way.
- `INSERT .. SELECT` of a BLOB into a column of text, a number or a date converts it; text that is not ASCII goes into a
  text BLOB.
- Gate `insertrows`; `joinwalk` has 1,000 more joins, most of them LEFT and RIGHT.

## v0.5.89 — 2026-12-29

A loop over a join no longer collects the joined rows first. CROSS JOIN,
writes to tables with computed columns, and arithmetic of dates compile in
stored bodies. The full sweep: 697 gates, 31,780 checks the same as the engine.
One gate had news there: `indexends` measured a scan at -25 ms, because the machine's clock had stepped back.
It now times with a clock that does not, and passes.
The upstream suite: 1413 of 2892.

## 2026-12-29 — joins that feed loops are read a row at a time, CROSS JOIN in bodies, compiled writes beside computed columns (`dsql`, `exe`, `ods`, `wire`)

An inner join under a FOR loop or an `INSERT .. SELECT` is walked a row at a time, as one under a total is since v0.5.88:
a loop over a join of 3 million rows takes 0.92 s and 135 MB (the engine 0.98 s), where it did not end in five minutes.
A loop whose body changes what the join reads still collects it first.

`CROSS JOIN` compiles in stored bodies, declared cursors and derived tables: a join node with neither a type nor a
condition. So does an IN list that holds a column of a grouped derived table.

Writes to a table with computed columns are compiled: the record has no place for the column, nothing may be assigned to
it, and triggers, RETURNING and cursors read it as any other. 60,000 such inserts from 3.6 s to 0.9 (the engine 0.4 to
1.2). Assigning one in a block is the engine's "attempted update of read-only column".

A date beside a timestamp is its midnight, in comparisons and as the key of a hashed join; sums and differences of dates,
times and timestamps are computed in bodies (days rounded to whole ones, seconds within the day, nine decimals for
timestamps, measured). A number too long for a text variable is the engine's error: a conversion error (22018) where it
passes the variable's bytes, and 22001 with both lengths where it passes only its characters (UTF8).

In RETURNING the written table's own name or alias is the record stored or modified. An alias or a cursor with the name
of a parameter or a variable no longer refuses the body; a bare variable in a statement still does.

Gates: `qa/serve-real-computedwrite.sh` (450 random writing blocks, and the file as the engine reads it),
`qa/serve-real-datestamp.sh` (136 comparisons, 500 random sums), 800 joins that feed loops and INSERTs in `joinwalk`,
18 cells in `dsql-proc-blr`.

## v0.5.88 — 2026-12-29

Totals over a join no longer keep the joined rows, which could use up the
machine's memory. Subqueries beside aggregates compile. A count can be
cancelled. Loops in procedures take about a third less time. The full sweep: 695 gates, 31,748 checks the same as the engine.
One gate had news there: `stmttimeout` waits for a count over a join of 655 million rows to pass its
time limit, and the count is now done before it. With counts that need every row the gate passes.
The upstream suite: 1412 of 2892.

## 2026-12-29 — joins added up a row at a time, subqueries beside aggregates, loops with less work for each value (`dsql`, `exe`, `wire`)

Inner joins under `COUNT`, `SUM`, `GROUP BY` and `FIRST n` are walked a row at a time (`crates/exe/src/joins.rs`): the
sides are held, the joined rows are not. A count over three copies of `RDB$TYPES` (26 million rows) goes from 15.7 s and
520 MB to 9 ms and 22 MB, since the last side is counted and not visited; `SUM` over the same join, which ran out of
6 GB, takes 4.3 s (the engine 7.4).

Subqueries beside aggregates in a select list (`SUM(X) - (SELECT ..)`) compile, in stored bodies too, with the engine's
bytes; they are numbered after those of WHERE and before those of ORDER BY and HAVING.

A key written qualified is the column, though an alias has its name: `SELECT A.K ID, COUNT(*) K .. GROUP BY A.K` was
refused, and `ORDER BY A.K` where it is an item.

A cancel is seen behind the fetch a client sends with its execute, so a count can be cancelled while it runs.

In a body, a value that already is what its variable holds is moved and not converted, a column's number is found without
copying its table's name, and whole numbers are added as such: a FOR loop over 200,000 rows from 242 ms to 154, the same
with a cursor from 301 to 203 (the engine 111 and 135).

Gates: `qa/serve-real-joinwalk.sh` (2,000 random joins; over 4,000 the only two differences were joins the engine ends in
"no current record for fetch operation", which the gate leaves out and counts), more cells in `cancel`, `groupalias`,
`aggwindow` and `dsql-proc-blr`.

## v0.5.87 — 2026-12-29

Declared cursors: WHERE CURRENT OF, SCROLL, every form of query, and rows read
as they are fetched, which was a wrong answer. Deeply nested
bodies no longer end the server. Totals over a whole table are
about four times faster. The full sweep: 694 gates, 31,722 checks the same as the engine.
Three gates had news there. `users` differs in the name of a constraint of the private
engine's own user database. `indexends` had a table too small for the faster totals and
passes with a larger one. In `cancel` the isql client dumped core once after the right
answer; 280 repeats did not show it again, and the cause is not known.
Upstream's core_5229 needs IPv6, which the private engine did not offer in the full run;
it passes in a run of its own.
The upstream suite: 1412 of 2892.

## 2026-12-29 — declared cursors as the engine has them, totals folded as they are read (`dsql`, `exe`, `wire`)

`UPDATE` and `DELETE .. WHERE CURRENT OF` a declared cursor, with `RETURNING`; `SCROLL` with every direction of
`FETCH` and any expression as its offset; cursors over `UNION`, `GROUP BY`, `WITH`, derived tables, computed columns,
`FIRST` and `ROWS`, and `WITH LOCK`. An unsorted cursor over one table reads its rows as they are fetched, and sees
what is written under it, which was a wrong answer. `FETCH ABSOLUTE NULL` finds no row, and is no error.

`COUNT`, `SUM`, `AVG`, `MIN` and `MAX` of whole-number columns over one table are added up record by record, with no
row made of any of them: `SUM` over 200,000 rows from 130 ms to 31.

`RDB$CONFIG` and the service manager report the folder that `FIREBIRD` names, not always `/opt/firebird`.

A body of deeply nested statements ended the server, and every connection with it: a stack overflowed (upstream's
`core_4884`, 511 `BEGIN .. END`, on v0.5.86; IF and WHILE at some depth before it too). More than 512 blocks are now
refused as the engine refuses them, more than 2000 statements in one another, a loop counted twice, by this server's own limit.

Gates: `qa/serve-real-cursorforms.sh`, `qa/serve-real-totals.sh`, `qa/serve-real-nesting.sh`.

## v0.5.86 — 2026-12-29

EXECUTE PROCEDURE, handlers of GDSCODE, SQLCODE and SQLSTATE, and explicit
cursors in a body run compiled. A loop in the order of an index judges each row
as it comes to it, which was a wrong answer. The full sweep: 691 gates, 31,752 checks the same as the engine.
The upstream suite: 1400 of 2892.

## 2026-12-29 — procedures that call procedures, handlers of one error, aggregates read once (`exe`, `wire`)

- **`EXECUTE PROCEDURE` in a body runs on the compiled route**, recursion, packages and a nested routine's calls
  included. The server adds the procedures a request calls to it as routines of its own; an error names the whole
  `At procedure` stack. 100,000 calls 1.49 s, now 0.21 to 0.23 s, the engine 0.13 to 0.23 s. A packaged procedure called
  from a body, and a call from a nested routine, were refused.
- **`WHEN GDSCODE`, `SQLCODE` and `SQLSTATE`** and the variables of those names, on the compiled route. The keys in use of an index stay counted
  through an undo: 2,000 duplicate keys caught in a loop 0.87 s, now 0.29 s.
- **A lone aggregate read its table twice**: at prepare, to learn whether its shape is one the server does, and at
  fetch. Where no row can raise, prepare reads nothing.
- `MIN` and `MAX` of indexed columns asked for together read one row each.
- A date, a time or a timestamp assigned to a text, a date to a timestamp and back, and any of them or a BOOLEAN in
  `||`, in a compiled body.
- `WHEN ANY` around a `SELECT INTO` of several rows did not catch it on the compiled route.
- **Explicit cursors on the compiled route**: `OPEN`, `FETCH`, `CLOSE`, `ROW_COUNT`, and a column of the row a cursor
  stands on (`C.ID`). A cursor with a variable in its `WHERE` was refused. The rows are those of the `OPEN`; a query that
  an index walks is judged row by row, by the variables of the `FETCH`.
- `C.ID` in a `SELECT`, `INSERT`, `UPDATE` or `DELETE` of the body, `IF (..) THEN FETCH C`, a column of an aggregating
  cursor and a column alias without `AS` were refused at `CREATE`; the BLR stored is the engine's.
- **A wrong answer**: `FOR SELECT .. WHERE ID > :V ORDER BY ID` whose body changes `V` returned rows that no longer pass,
  where an index gives the order. Now each row is judged when the loop comes to it.
- A selectable procedure that raises is no longer run a second time to find the line and the rows before the error.
- Gates: `callproc`, `whencode`, `bodycursor`.

## v0.5.85 — 2026-12-29

gbak -b works over the network, and its file is the engine's byte for byte. A
connection no longer ends after 32,764 statements. Restoring many small blobs is
about as fast as the engine. The full sweep: 689 gates, 31,750 checks the same as the engine. One
more check, in `fromloc`, failed in that run: the reference server's `isql` printed
nothing for one statement. The gate passes in three reruns, and the statement
answered in 3,200 repeats; the cause was not found.
The upstream suite: 1399 of 2892.

## 2026-12-29 — backups over the network, connections that last, loads of many blobs (`wire`, `ods`, `blb`)

- **`gbak -b host:db`** works, `-par n` too. gbak reads a table with a request it builds itself, by relation and field number;
  `rowdump.rs` takes that request, walks the table a page at a time and sends each field as the bytes it is
  stored in. The file is the engine's byte for byte, but for the server's name and the clock.
- **A connection was lost after 32,764 statements** (a client sends an object's number as a signed short, and ours only
  climbed), and after 25,767 blobs written. A number given back is given out again.
- **A restore of many small blobs** walked every blob of the transaction for each row: 200,000 rows with 333,000
  blobs 214.6 s, now 2.6 to 4.2 s, the engine 2.3 s. A batch's blobs are given back when it has run: a 2 GB file
  is restored in 2.1 GB of memory, it was 4.0 GB.
- **Every write statement**: the page table is shared in two levels of 64 (a page written to copied 512 counts), the SCN page is
  written only when it changes, the pointer page's slot is computed.
- An empty segment at the end of a blob was not read (`''` is one).
- `isc_database_info` answers the sweep interval, forced writes, reserved space, page buffers and the four
  transaction markers.
- Gate: `netbackup`.

## v0.5.84 — 2026-12-29

ALTER COLUMN TYPE turns a number, a date or a BOOLEAN into a text, and takes
indexed columns. Lookups by key are faster, most of all through a view, and so
are joins whose other side has no index. The full sweep: 688 gates, 31,747 checks the same as the engine.
The upstream suite: 1397 of 2892.

## 2026-12-29 — a column that becomes a text, joins by the keys of the other side (`ods`, `exe`, `wire`)

- **`ALTER TABLE .. ALTER .. TYPE VARCHAR(n)` of a number, a date, a time or a BOOLEAN** was refused. Rows stored
  before read as their text (`present_field`); the catalog has the character set (NONE for what was no text, the
  column's own for a text), no precision, and the engine's DYN 207, 208 and 89 where it refuses. The same of a domain.
- **An indexed column** is retyped, and its index built again; the tree it replaces goes at the commit
  (`RemoveIndexTree`). Before, INTEGER to DOUBLE over an index was refused.
- A text retyped to a longer one kept a wrong RDB$FIELD_LENGTH where its character set was not the database's.
- An UPDATE of a row stored before a retype lays the retyped columns out as they are read.
- **A whole-number function beside a decimal** (`CHAR_LENGTH(V) * 1.5`, `EXTRACT(YEAR FROM D) / 2.0`, `N / MOD(X, 4)`)
  was refused.
- **Speed.** Every number in a statement was asked for as if it named a view, reading RDB$RELATIONS and leaving an entry in
  memory until the next DDL. A view's definition is held between statements. A join side without an index keeps
  only the rows that match the other side's keys as it is scanned (`Exec::keys_to_keep`). Measured per statement
  (v0.5.83, now, the engine): a SELECT by key 1.04, 0.76, 0.75 ms; by key through a view 3.5, 0.95, 0.90 ms;
  a join of one row to 40,000 27.8, 8.5, 11.7 ms.
- Gates: `coltext`, `joinkeys`, `intscale`; ddlref cell 6 promoted.

## v0.5.83 — 2026-12-28

Every EXECUTE BLOCK runs compiled, also over views. MIN, MAX and FIRST read one
end of an index. A subquery gives the engine's value inside a loop, and an error
after a SUSPEND leaves the work done before it. The full sweep: 685 gates, 31,736 checks the same as the engine.
The upstream suite: 1390 of 2892.

## 2026-12-28 — one end of an index, subqueries in loops (`exe`, `wire`, `dsql`)

- **MIN and MAX of an indexed column** read one entry of the index: 4 ms from 131 over 100,000 rows. So does
  `FIRST n .. ORDER BY` an indexed column of a view or a derived table (300,000 rows: 2 to 9 ms from 200).
- **`WHERE ID = (SELECT MAX(ID) FROM T)`** works its subquery out once and finds the row by key: 0.05 s over 100,000
  rows, from more than 200. The subquery was worked out for each row.
- **`IN` over a subquery that is asked for each row** looks the row up in a set of the values: 0.25 s for 100,000 rows
  against 40,000 values, from more than 40.
- **A body that writes one row reads one key.** The check of a PRIMARY KEY, UNIQUE or FOREIGN KEY read every key of the
  table before the first write of each call; it looks the key up in the index, and holds all keys only after two
  hundred checks. An UPDATE that leaves the key alone checks nothing. What a write asks of the catalog is read by
  the table's name.
- **What is read from the catalog is held over commits.** It was read again after every one, since a commit writes the
  transaction inventory and a new transaction the header page. What is held now remembers which transactions it asked
  about and their states, and is read again when one of those changes. A block of two writes: 1.2 ms from 6.9 (the
  engine 1.1), and with a commit after each 4.6 ms of processor time from 10 to 15.
- **Every EXECUTE BLOCK runs compiled first**, and compiled bodies read views. An aggregate over a derived table with a
  subquery compiles to the engine's bytes.
- **A subquery inside a FOR SELECT** has the engine's value: one that reads no outer column is worked out once for the
  loop, one over a UNION for each row, over the tables as they were when the loop began or at the last SUSPEND.
- **An error after a SUSPEND** leaves the work done before it where the client fetches the rows, as in the engine;
  `INSERT .. SELECT FROM P` undoes all of it. A handler undoes what the engine's does. All was undone.
- **A subquery in the select list** that finds two rows raises when its row is fetched, after the rows before it, and
  keeps its type beside a correlated one and with FIRST. `X.K IN (SELECT ..)` over a derived table X is answered.
- **A row that refers to itself**: in a table whose foreign key names the table itself, a stored row counts as its own
  target, and as the target of rows stored after it, in EXECUTE BLOCK as well.
- **An EXECUTE BLOCK with a loop that returns a BLOB** made of text sent it empty (0.5.82).
- **A BOOLEAN variable took any text**: `X = 'x1'` is the engine's conversion error, `X = ' true '` is TRUE.
- Gates: `subqmix` (random subqueries in statements, blocks and loops), `indexends`, `bodychecks` (1,000 random blocks
  that write three tables with keys).

## v0.5.82 — 2026-12-28

Procedures and EXECUTE BLOCKs that write row by row find their rows by key, and
are compiled with EXCEPTION and with loops: up to a hundred times as fast. A loop
whose body changes what it reads gives the engine's rows. The full sweep: 682 gates, 31,697 checks the same as the engine.
The upstream suite: 1383 of 2892.

## 2026-12-28 — procedures that find rows by key, large subqueries (`exe`, `wire`)

- **A loop in a procedure that finds rows by a key** - `UPDATE`, `DELETE`, `SELECT .. INTO`, `EXISTS` with an indexed
  column equal to a variable or an expression - reads them through the index, also after the procedure has changed
  the table: the index's records are taken as the request has them now, with those it gave the key itself. Each
  was a scan of the table: 2,000 updates 71 ms from 2,520, 2,000 lookups 10 from 1,960.
- **A subquery of more than 32,768 values** (`ID IN (SELECT ..)`, `EXISTS`, `= ANY`) was refused; it is asked for each
  row and goes the compiled route: 0.08 to 0.15 s for 40,000 rows, about the engine's time or better.
- **An EXECUTE BLOCK that writes in a loop is compiled**: its statements are planned once and not for each row.
  40,000 inserts into a table with two indexes 1.6 s from 4.9 (the engine 1.9), 20,000 updates by key 1.6 from 2.7.
- **`EXCEPTION <name>` on the compiled route**, with a message or `USING`, alone in a handler, and `WHEN EXCEPTION
  <name>`: a procedure that raises writes as fast as one that does not. A constraint's error leaves such a procedure
  directly; the body was run a second time for its words, and refused where the interpreter could not read it.
- **Several handlers of one block**: after the first that matches, every `WHEN ANY` behind it runs too, as in the
  engine. A `WHEN ANY` was taken before the named handlers, and only the last one ran.
- **A FOR SELECT loop whose body changes what it reads** gives the engine's rows. A record is judged when the loop
  comes to it, by the variables of then (`WHERE K > :X` with X changed in the body, `:X + K` as a running total), and
  seen as it was when the loop began or at the last SUSPEND after that. All rows were taken before the first turn:
  after a SUSPEND, erased rows came back and changed ones showed their old values. Every EXECUTE BLOCK with a loop
  runs compiled for it, and so do bodies that write under a join or a subquery over the table written.
- **A bare `EXCEPTION;`** names both places in the error, and rows sent before a loop's own condition fails arrive.
- **Index writes in a transaction's own pages**: what finds a table's index root and pointer pages kept a hold of every
  page, and each write after a lookup copied the page and its block of the page table. It follows the pages an image
  wrote instead: 20,000 updates by key 1.0 s from 1.7, a loop of deletes 0.2 from 0.5.
- Gates: `bodykeys` (200 random procedures against the engine, loops of 20,000 keys), `bigsubq`, `raise`, `loops`
  (800 random loops).
- **A block that writes wide rows keeps them packed** until it ends, and one that
  writes over 512 MB of text runs in the source interpreter. 200,000 rows of a
  `VARCHAR(32000)` need 6.4 GB unpacked, and ended the server once blocks ran
  compiled (upstream's `core_2966`). Gate `widerows`.
- **A running statement ends when its attachment is deleted from
  `MON$ATTACHMENTS`**, or its database is shut down: a query, and a loop on the
  compiled route, too. Only the source interpreter's loops asked. Gate
  `stmttimeout`, which now deletes it once the statement runs.

## v0.5.81 — 2026-12-28

A join under a selective WHERE takes the engine's time: milliseconds, where it
took up to a minute. FIRST stops the reading, `RDB$DB_KEY` works, `ALTER TABLE
ADD` takes checks and constraints. The full sweep: 677 gates, 31,668 checks the same as the engine. Four
gates (`fkaction`, `psqlgram`, `window`, `errvec`) lost their connection in that run when the
reference server aborted and restarted; run again alone, all four pass.
The upstream suite: 1382 of 2892.

## 2026-12-28 — joins under a WHERE, FIRST that stops, `RDB$DB_KEY`, checks added later (`ods`, `dsql`, `exe`, `opt`, `wire`)

- **A join reads each table under the conditions on it alone.** `A JOIN B ON B.ID = A.ID WHERE A.N = 5` read
  both tables whole, joined them and filtered the product. The conditions of a WHERE and of an ON that one table
  answers alone now go to that table - for an outer join, only where a row that fails them cannot show - and an
  index serves them; the other side is read by the keys of the rows found, also inside a chain of joins. On
  300,000 rows: 2 ms from 900, the engine 1.
- **A comma list** (`FROM A, B WHERE ..`) goes the compiled route, and a table that no equality joins to those
  before it waits for one that is: 2 ms from 73 seconds.
- **Subqueries and joins together** are compiled to the engine's bytes: a subquery in the WHERE, an ON or the
  items of a join, joins inside a subquery, one subquery within another, a comma list mixed with JOIN, a derived
  table whose WHERE holds a subquery. They were refused in stored bodies, and queries read them row by row.
- **A condition over a UNION** in a derived table goes to each branch, which an index can then answer, and
  FIRST stops at the branch that has enough rows. A branch without rows has its say in the columns' types.
- **FIRST stops the reading** under a derived table and a join: 1 ms from 170 to 900.
- **A view is expanded into the query that reads it**, from `RDB$VIEW_BLR` as the engine does, so all of the above
  holds through a view: its conditions reach an index, FIRST stops. On 300,000 rows: 2 to 8 ms from 450 to 1,400.
- **A side of a join is read by the other's keys wherever its table stands**: under a view's or a derived table's
  own WHERE, in a join inside it, in a UNION's branch, in a GROUP BY of the key. 5 to 10 ms from 300 to 950.
- **A view's expression on the empty side of an outer join** is worked out over the NULLs below it, as the engine
  does: `COALESCE(S, 'none')` reads `none` there, and it read NULL. A WHERE that a NULL column would fail makes the
  join a plain one.
- **`CREATE VIEW`** takes FIRST / SKIP / ROWS, windows, DISTINCT and aggregates over joins and expressions; bodies
  and queries take DISTINCT over a join and beside an aggregate. The stored BLR is the engine's.
- **A condition that reads no table is asked once, before any row is read**, as the engine does (PreFilteredStream):
  `WHERE 1 = 0`, a subquery whose condition reads only the outer row, the branches of a UNION that a literal column
  rules out. 3 ms from 860 for a UNION of 600,000 rows. `WHERE 1/0 = 1` raises over an empty table too.
- `COALESCE` over texts, a negated column and a number written as text (`ID = '7'`) go the compiled route.
- **An index retrieval no longer decodes every data page** of the table to learn where its records lie: the
  pointer page says it. A single-row UPDATE in a table of 26 MB takes 0.50 ms of the server's time, from 0.78.
- **A recursive CTE plans its recursive member once**, not for each row, and it is checked when no row starts it.
- A join of two large sides makes one allocation less for each row.
- **`RDB$DB_KEY`**: the key of a record in any query, in a view (a join's: its tables' keys), in RETURNING and in
  bodies; `MAKE_DBKEY`; `WHERE RDB$DB_KEY = <key>` reads the record directly, `PLAN (T INDEX ())` as the engine
  says. Binary values of 0x80 and above that a subselect gives are compared as their bytes: they matched the
  wrong rows.
- **A binary literal as a procedure's argument** (`EXECUTE PROCEDURE P(x'80')`), and binary values in RETURNING .. INTO.
- **`ALTER TABLE .. ADD`** takes a CHECK, and a column with its own CHECK, UNIQUE, PRIMARY KEY or REFERENCES;
  `DROP` of a column takes its constraints with it. (The engine then loses every CHECK of the table; here the others stay.)
- **A column that a derived table or a CTE does not have** is told as the engine tells it, -206 with its name,
  line and column, and one that two of them have as 42702.
- `qa/pretest.sh`: the unit tests of what changed and the short gates, before a sweep.
- Gates: `altercheck`, `dbkey`, `derivedname`, `joinwhere`, `subjoin`, `unionwhere`, `viewexec`.

## v0.5.80 — 2026-12-27

Quoted names are stored as written, triggers of one position fire in the
engine's order, and a packaged procedure calls its own package's functions.
MAX / MIN of collated text over joins. Index lookups are faster. The full sweep: 670 gates, 31,530 checks the same as the engine.
The upstream suite: 1341 of 2892.

## 2026-12-27 — quoted names, collated extremes, the order triggers fire in (`ods`, `dsql`, `exe`, `wire`)

**Fixed** (each a wrong result, in v0.5.79 and before)
- `CREATE SEQUENCE "low"` made LOW: a quoted name of a sequence, exception, domain, role, procedure,
  function, trigger or package was stored in upper case. Names are now folded once, by the parser, and
  compared exactly after it.
- Triggers of one table, event and POSITION fired in another order than the engine's. It sorts them by
  position and then by name, but compares the sort record as 32-bit words, so the order is not the
  alphabet's; CHECK constraints go by the same rule (40 of 40 random tables the same).
- A procedure of a package that calls a function of its package, where a function outside has the same
  name, called the one outside.
- Of two names that differ only in case (`"sq"` beside SQ), draws, `WHEN EXCEPTION`, CREATE TRIGGER and the
  kept results of functions could take the other one.
- `EXECUTE PROCEDURE` of a packaged or quoted selectable procedure answered NULL for its outputs.

**Converted**
- MAX / MIN of a text whose column ignores case or accents: over joins, inside IIF and in HAVING.
- Quoted functions, packages and their members called from statements, bodies and other packages;
  quoted and packaged functions in a WHERE; packaged procedures run from their BLR; a domain's CHECK on a quoted column.
- `CREATE OR ALTER SEQUENCE` and `IF [NOT] EXISTS` with a quoted sequence.

**Faster**
- A correlated EXISTS over an index (2000 probes of 20000 rows): 6.5 ms from 18.3, the engine 4.7. A
  search of an index page skips entries by their shared length and builds no key; the index root and
  the pointer page of a table are looked up, not searched for; a request reads a table's columns and
  formats once.
- A join whose ON equals an indexed number column opens its smaller side first and reads the larger one by
  those keys: 2000 x 20000 rows 8.0 ms from 29, the engine 7.2; a LEFT JOIN 9.7 from 31.

Gates: `quotedbody`, `collagg`, `nametwins`, `keyedjoin` (new), `trigorder` (extended: the engine also runs over this server's file).

## v0.5.79 — 2026-12-27

Fixes data lost by restores over the network and wrong index keys after
ALTER TABLE (found in v0.5.77 and v0.5.78; take earlier versions as affected).
Restores are 2.5 times faster. The full sweep: 666 gates, 31,510 checks the same as the engine.
The upstream suite: 1336 of 2892.

## 2026-12-27 — databases restored over the network are whole, and restored faster (`ods`, `blb`, `exe`, `opt`, `wire`)

**Data written by an earlier version may be damaged; see the first two
entries.** Both were confirmed in v0.5.77 and v0.5.78, and the code they are
in is as old as v0.1.0.

- **A blob restored by `gbak -c host:db` could lose its end, with no error.**
  gbak sends a blob in pieces, and a piece that met a full buffer goes on
  under a header without an id; what followed it was dropped. In a real
  database of 1.9 GB, 8,459 blobs were cut (one column 314 MB instead of
  1,032). Restore again from the backup. A restore by the service
  (`-se`) or by the engine is not concerned.
- **An index made over rows older than an ALTER TABLE had wrong keys**
  (CREATE INDEX, ALTER INDEX .. ACTIVE, a constraint added later): the key
  was read at the newest format's offsets, so a lookup by the index missed
  rows, in this server and in the engine, and `gfix` could call the file
  clean. ALTER INDEX .. INACTIVE and ACTIVE makes such an index anew.
- **What a restore over the network lost or refused, and no longer does**: a
  collation given to a column and not its domain; names, messages and
  descriptions outside ASCII, and the value of a sequence with such a name;
  schema names in a backup older than Firebird 6; the security class of a
  role; dependencies of functions, packages and computed columns; the state
  (`-i`), WHERE and expression of an index. Backups with collations, roles
  with system privileges, packages, mappings, filters or publications were
  refused, and so was any with a CHAR of UTF8 shorter than its bytes. Of the
  upstream suite's 64 old backups, 61 restore, 52 of them equal to the
  engine's in every catalog row, 9 but for rows of RDB$DEPENDENCIES; 3 are
  refused with an error (an index over EXISTS, WIN1250-family narrow
  collations).
- **Code compiled before schemas runs after a restore.** It gets a header
  from the restore, Firebird's own too, that some readers here did not
  take: a call that left out an argument with a default was refused. A
  computed column written in GDML (`first_name | ' ' | last_name`) is
  evaluated; a join with its table was refused.
- An index over `PXW_INTL`, the usual collation of WIN1252, can be made.
- **A table whose index over a user collation was made by the engine takes
  INSERTs**; it refused them all since v0.5.76.
- **A file cut short is an error**, the engine's own, at the attach or the
  read. COUNT(*) answered with the rows that were left.
- Sources, BLR and descriptions longer than a page are stored (blobs of
  levels 1 and 2 in the catalog); so is a table of 600 columns.
- UNIQUE indexes of an expression keep their rule and the engine's message;
  an expression index may have a WHERE; what an index reads is a dependency,
  and ALTER TABLE .. DROP refuses it.
- Blanks past a CHAR's or VARCHAR's length are cut, as the engine cuts them.
- Parameters of the four time-zone types are taken in their own layouts; a
  SELECT executed for its one row, without a cursor, answers it.
- A SELECT list that begins with a short quoted name outside ASCII closed
  the connection (a panic); quoted names are read as UTF-8 over an
  attachment with no character set; `EXCEPTION "low"` in a body raises the
  exception of that very name.
- **A restore is faster**: the 1.9 GB database takes 130 s, from 330 (the
  engine 20 with the file cached), and 45 s of the server's time, from 330.
  Each blob listed every page of its table and tried them from the first;
  each page a table grew by, and each new page, read the type of every page
  of the file. The position of the last search is kept, and checked before
  it is used. An image's page table is shared in blocks of 512, so a
  statement's copy of it, the comparison after it and the page index cost
  what changed and not what there is. Index builds sort once, in bulk.
- Two tests of the upstream suite that passed do not now (`dbp_4391`, both).
  They compare grouped texts of a database whose texts ignore case. The
  restore lost that, and they were compared by bytes; now it is kept, and
  MAX of such a column in a HAVING over a join is refused.
- Gates: `serve-real-restoreall` (every kind of object, names outside ASCII,
  blobs of many lengths, older row formats, five old backups),
  `serve-real-indexlife`, `serve-real-shortfile`, `serve-real-bigmeta`.

## v0.5.78 — 2026-12-27

Routines call stored functions in every expression, and a condition is a
value; CREATE and ALTER of a routine in a large schema are several times faster. The full sweep: 662 gates, 31,415 checks the same as the engine.
The upstream suite: 1319 of 2892.

## 2026-12-27 — conditions and stored functions anywhere in a routine, faster DDL (`ods`, `dsql`, `exe`, `wire`)

- **A routine's body calls stored functions wherever it has an expression**:
  in an INSERT's or UPDATE's values, a WHERE, a loop's condition, an
  argument, an exception's message, a cursor's query, a view's column. Such
  a CREATE was refused unless the whole body ran as BLR. The stored BLR is
  the engine's.
- **A condition is a value**: `return A > B`, `X = (A is null)`, a boolean
  function alone as a WHERE or an IF, in bodies and in views.
- Also taken in a body: `UPDATE T A SET A.COL = ..`, `RDB$DB_KEY`, FIRST /
  ROWS / ORDER BY in a subselect used as a value, FIRST / SKIP / ROWS /
  FETCH over a join, `AS CURSOR` over a join, any expression as an
  exception's message or as an argument of EXECUTE PROCEDURE and EXECUTE
  STATEMENT, a call without arguments where every input has a default.
- **A generator drawn inside a larger expression or a condition of a body
  runs**: `return A * 1000 + gen_id(G, 1)`, `if (gen_id(G, 1) > 5)`. Such a
  routine was stored and failed when it was called; only a draw that was the
  whole right-hand side ran.
- A view over a derived table numbered the streams after it one too low in
  its stored BLR.
- **CREATE and ALTER of a routine in a large schema are faster.** Every
  parameter of every stored function read all of RDB$FIELDS, several times
  a statement. The rows are read once for the pages they stand on. In the
  OLTP-EMUL schema (117 procedures, 32 functions), a CREATE OR ALTER
  PROCEDURE: 782 ms to 131 (the engine 53).
- **ORDER BY .. FIRST n keeps n rows**, and lets go of a row that sorts
  behind the n-th before reading its other columns. FIRST 10 of 20,000 by an
  unindexed column: 6.5 times the engine's time to 1.6 - 2.0.
- OLTP-EMUL's build: 161 statements refused, from 202; 58 of 99 views (31),
  40 of 117 procedures (31), 16 of 32 functions (12).
- Gate `serve-real-psqlcalls`: the routines' stored BLR beside the engine's,
  39 bodies run on both, with the tables they write, and the file read by
  the engine.

## v0.5.77 — 2026-12-27

STARTING, LIKE 'x%', IS NULL, IN lists, IS NOT DISTINCT FROM and more
ranges read an index; a load into a table of four indexes is 1.8x faster. The full sweep: 661 gates, 31,409 checks the same as the engine.
The upstream suite: 1309 of 2893.

## 2026-12-27 — more of a WHERE read through the index, faster index inserts (`ods`, `opt`, `wire`)

- **STARTING WITH, `LIKE 'x%'`, IS NULL, an IN list and IS NOT DISTINCT
  FROM read an index**, over plain text, numbers and the ICU collations,
  one-segment and compound, ascending and descending. They read the whole
  table. So do ranges on a compound index's first column and text ranges on
  a descending index. The PLAN and the explained plan are the engine's.
  300 statements over 30,000 rows, median of five runs: STARTING 8.9 s to
  0.41 s (the engine 0.51), LIKE 12.7 to 0.51 (0.74), IN 9.5 to 0.55
  (0.66), IS NULL 4.6 to 0.32 (0.43).
- **An index insert writes its entry into the leaf in one pass**, where the
  leaf was decoded entry by entry and encoded again, and starts from the
  page's jump table; the page is the same, byte for byte (unit test over
  random leaves). 30,000 rows into a table of four indexes: 13.4 s to 7.4 s
  (the engine 5.9 s).
- Of two indexes that could serve a WHERE, the one an equality fixes is read
  before one a range bounds, `X = 4000 AND Y >= 0`.
- Recorded: `> 'abc'` through the engine's compound index under UNICODE_CI
  leaves out 'abcd', which its own table scan finds. This server answers
  every row.
- Gate `serve-real-indexband`: 1,117 predicates and 56 explained plans over
  twin files, each server over the other's too.

## v0.5.76 — 2026-12-27

A database's own collations in columns, comparisons, keys and indexes,
keyed by ICU 74.2's tables, and in backups; DROP COLLATION of one in use
and an index key too long refuse; text FOREIGN KEYs by index. The full sweep: 660 gates, 31,398 checks the same as the engine. One
more, a check of `concurrency` against a two-second timer, failed in that
run and in none of seventeen reruns; the gate now waits for the statement itself,
and passes.
The upstream suite: 1307 of 2893.

## 2026-12-27 — a database's own collations in columns, keys and indexes (`ods`, `burp`, `opt`, `wire`)

- **A collation made by CREATE COLLATION is used**: in a column's and a
  domain's COLLATE, in comparisons, ORDER BY, GROUP BY, DISTINCT, joins,
  LIKE / STARTING / CONTAINING / SIMILAR TO, POSITION, REPLACE, and in a
  CAST. The keys are ICU 74.2's own, made without ICU from its tables
  (`crates/ods/icu74`, read by icu4x): CASE and ACCENT INSENSITIVE, NO PAD,
  NUMERIC-SORT, LOCALE, DISABLE-COMPRESSIONS. A collation of another ICU
  version refuses.
- **Indexes over every UTF8 ICU collation**, the built-in three included
  (they refused). A unique index is keyed by the collation's equality, any
  other by its sort key, as the engine keys them: `gfix -v -full` finds
  nothing in the indexes written here, and each server answers from the
  other's file. An equality or a range on such a column reads the index
  (a NUMERIC-SORT one still scans), an ORDER BY walks it.
- **FOREIGN KEYs over text look the parent up in its index**, plain text
  included: each child row had read the whole parent table.
  1,000 lookups by a collated key over 30,000 rows: 45.7 s to 0.8 s (the
  engine 0.84 s).
- **A backup carries the database's collations.** gbak's record 35 was not
  written: the restored database had lost them, silently.
- `DROP COLLATION` of one a column, a parameter or a domain uses is refused
  in the engine's words (it was dropped). An index whose key could pass a
  quarter of the page is refused too, with the engine's two messages; there
  was no such check.
- `CREATE DOMAIN .. NOT NULL CHECK (..) COLLATE x` kept the collation and
  LOST THE NOT NULL. COLLATE is read where the grammar puts it, after the
  DEFAULT and the constraints, in a table's columns too (it refused).
- `[[:UPPER:]]` and the other classes of SIMILAR TO are ASCII's under every
  character set, as RE2's are.
- Gate `serve-real-usercoll`: 15 collations, 1,500 statements over twin
  databases, each file read by the other server, gfix, and a backup and
  restore by either.

## 2026-12-26 — CREATE COLLATION takes a specific-attributes string (`ods`, `wire`)

- `CREATE COLLATION .. FROM UNICODE CASE INSENSITIVE 'LOCALE=en_US'`
  and `'NUMERIC-SORT=1'`, `'DISABLE-COMPRESSIONS=1;SPECIALS-FIRST=1'`:
  the string is merged with the base collation's, ordered by key and
  escaped as the engine stores it (measured on 2182:
  `COLL-VERSION=153.121;ICU-VERSION=74.2;LOCALE=en_US`, `'A=1;A=2'`
  keeps `A=2`, `de@collation=phonebook` stores `collation\=phonebook`).
  The traced upstream run met this shape first in 25 tests.
- It is checked as the engine checks it: over an ICU base a LOCALE ICU
  74.2 lists (case-sensitive), NUMERIC-SORT / DISABLE-COMPRESSIONS 0 or
  1, ICU-VERSION / COLL-VERSION only the base's; over ES_ES only
  DISABLE-COMPRESSIONS / SPECIALS-FIRST; over a base without attributes
  nothing. A LOCALE outside ICU's list that ICU might still open without
  falling back (`fr_ca`, `de@collation=phonebook`) refuses: this server
  has no ICU to ask. The list is ICU's own (`uloc_getAvailable`).
- An unwritten clause now takes the base's attribute: `FROM ES_ES_CI_AI`
  stores 7, `.. NO PAD` 6 (it was PAD alone).

## v0.5.75 — 2026-12-26

Speed: deferred packets (ptype_lazy_send) take a small statement 1.6-1.8x
faster, a bare COUNT(*) counts, keyed hits fetch page by page, and the
sweep's two slowest batteries run 25x and 13x faster; explained trees of
FULL joins; the bench on the monotonic clock. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1275 of 2894.

## 2026-12-26 — deferred packets: a small statement 1.6-1.8x faster (`wire`)

- The server grants `ptype_lazy_send` when the client offers it, as the
  engine does: the client stops waiting on the packets whose answers it
  can take later - a statement's allocation rides with its prepare, a
  SELECT's execute with its first fetch (the prepare answer's object
  carries STMT_DEFER_EXECUTE for a SELECT), a free with the next packet,
  a blob's open with its info. The object the client has not heard the
  handle of travels as INVALID_OBJECT - an XDR short, so -1 on the wire -
  and names the last handle handed out. strace counted six round trips
  per small statement; server CPU was a fifth of its wall time. 2000 key
  lookups: 0.61 to 0.38 ms each (the engine 0.30-0.55); an index range
  of 201 rows 1.0 to 0.57 ms. `FC_WIRE_LAZY=0` keeps batch sending.
- A fetch after a deferred execute that FAILED answers an error, as the
  engine's `checkCursor()` does: the client reads the execute's error only
  while it waits on that fetch, and raises it when the fetch ends in an
  error too. Answered as an empty end of rows, the error was never shown.
  An execute-time error now prints after the column header, as the
  engine's does (`ddlref`: `DELETE .. ROWS 0 TO 2 RETURNING` is now the
  engine's output exactly - promoted to a pin).
- ...but a SELECT whose PSQL body this server compiles at EXECUTE - an
  EXECUTE BLOCK, a selectable procedure - or that is already known to
  refuse keeps its execute up front: the engine compiles such a body at
  PREPARE and its errors print before any header, and deferred, this
  server's printed after the header it caused (psqlflow, boundvalue).

## 2026-12-26 — keyed hits fetched page by page; bench on the monotonic clock (`exe`, `qa`)

- An index lookup's hits come sorted by record number, so a range runs
  page by page: each data page is now found through its pointer page and
  decoded once per run of hits, not once per hit, and each record
  presents only the fields the request reads (as a scan does). 2000
  `COUNT(*) .. WHERE K BETWEEN` statements: 1.07 to 0.99 ms each.
- `qa/bench.sh` times on the monotonic clock. The wall clock steps back
  on this box, and a difference read across a step came out negative
  (clamped to 0.00) or ten times too large - "an index range 10.6x"
  was such a figure. Remeasured: an index range 5.4x the engine,
  correlated EXISTS 3.1x, COUNT(*) over a full scan 0.75x.

## 2026-12-26 — a bare COUNT(*) counts, 2.8x faster (`exe`)

- `SELECT COUNT(*) FROM T` with no group, filter or limit, over a relation
  the request has not written, counts the visible records without
  presenting them. perf (a flat `cpu-clock:u` profile of fcwire) put 40%
  of the general path in malloc and free: every row presented into
  values, framed and dropped for a number no column feeds. 300 runs over
  20000 rows: 4092 ms to 1451 ms.

## 2026-12-26 — the two slowest batteries 25x and 13x faster (`qa`)

- `battery-dsql-proc-blr`, the sweep's slowest gate (787 s), started
  `isql` twice per cell, about 2600 attachments to the engine. Its cells
  are recorded now and judged at the end: the engine creates every
  procedure in one session and hands every stored BLR back in a second,
  and its throwaway database runs with forced writes off (each commit's
  sync was most of what was left). 31 s alone, the same 1607 verdicts in
  the same order.
- `battery-dsql-view-blr` the same way: 83 s to 6.5 s alone, its output
  byte for byte the old one's (241 cells).
- Ranked by `FC_SRV_TRACE` over the 1620 upstream tests that fail: the
  first refusal a test meets is a COLLATION in 137 (a user collation -
  `CREATE COLLATION .. FROM UNICODE CASE INSENSITIVE`, the domains and
  columns typed by one - or a single-byte set's built-in one), CREATE OR
  ALTER in 98, a subquery shape in 80, a system table query in 75,
  EXECUTE BLOCK in 40, a window function in 39, `RDB$DB_KEY` in 34.

## v0.5.74 — 2026-12-26

FULL joins: turned by the WHERE as the engine turns them, a FULL river
before inner joins, a FULL last link. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1273 of 2893.

## 2026-12-26 — FULL joins in chains (`crates/opt`, `crates/wire`)

- A FULL join of the first two streams followed by inner joins is an
  outer river (`plan_outer_river`). It is priced as its two LEFT halves'
  cardinalities summed (FullOuterJoin.cpp:49) and joined to the streams
  after it as after a LEFT prefix, looped where an index reaches them and
  hashed where not. A WHERE comparison carried into the river (the
  engine pushes it into both halves) is declined.
- A FULL join as a chain's last link (`plan_full_tail`): `JOIN (JOIN
  (<head>, T <by the ON's index>), JOIN (T NATURAL, <head>))`, the second
  head with the ON's index reaching its driving stream in every read of
  it (both halves of a FULL head). A WHERE on T alone swaps it, written
  as a RIGHT last link: the second half alone. Declined are a hashed
  head, an ON on a stream the head does not drive with, and an inner
  head whose own ON names that column (the engine relates T through the
  class and hashes).
- Over the 300 generated FULL joins, opt plans 251 as the engine does
  (218 before) and the server 251 (182 before), none otherwise. A chain
  still holding a FULL join gets no explained tree yet (62 explained).
- The join-order gate checks 10 FULL chains more through the server (478).

## 2026-12-26 — FULL joins a WHERE turns (`crates/opt`, `crates/wire`)

- `fire_crab_opt::convert_outer_joins` turns outer joins as
  `RseNode::pass1Source` does. If a boolean above the join (the WHERE, or
  the ON of an inner join compiled as an RSE of its own) rejects the left
  side's NULLs, a FULL join becomes LEFT. If one rejects the right side's
  NULLs, a LEFT join becomes INNER and a FULL join swaps its sides and
  becomes LEFT. "Rejects NULLs" is the engine's `ignoreNulls`: never for
  IS NULL or IS [NOT] DISTINCT FROM, both branches for an OR. opt plans
  every join as turned, and the server's older LEFT-to-INNER rewrite now
  calls it, so two-stream LEFT joins and FULL joins are turned too.
- A WHERE over a FULL join that stays FULL no longer reaches either
  half's retrieval: `a0.id IS NULL` leaves A0 NATURAL in both, as in the
  engine.
- The server answers a two-stream FULL or LEFT join under a WHERE with
  opt's two-stream plan.
- Over 300 generated FULL joins (two and three streams, with and without
  a WHERE), opt plans 218 as the engine does (203 before the WHERE fix),
  and the server plans 182 (30 before) and explains 62 (none before),
  none otherwise.
- The join-order gate checks 8 more statements through the server: 468,
  and all 2175 explained (floor 2175).

## v0.5.73 — 2026-12-26

Every generated outer chain is planned and explained as the engine plans
and explains it. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1274 of 2893.

## 2026-12-26 — every generated outer chain explained (`crates/wire`)

- A hash above an outer river whose inner head has a WHERE gets the
  engine's explained tree: the head, planned with the WHERE as a query
  of its own, is found as the innermost leading node of a loop under the
  hash (`PLAN HASH (.., JOIN (JOIN (<head>, ..`) as well as at the top of
  the chain.
- All 300 generated outer chains are planned and explained as the engine
  plans and explains them (297 explained before), none otherwise.
- The join-order gate explains all 2167 of its statements (floor 2167).
- `serve-real-concurrency`'s two wait probes decide "waited" by order -
  the second writer's statement came back only after the holder began to
  commit - not by a wall-clock reading: the clock here steps back by
  seconds now and then, and twice made the ENGINE's two-second wait read
  as fast (once as -39 ms) and failed the release sweep.

## v0.5.72 — 2026-12-26

Outer chains with an inner head, LEFT joins and an inner join after them
plan as the engine plans them: all 300 generated outer chains. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1273 of 2893.

## 2026-12-26 — an inner head in an outer river (`crates/opt`, `crates/wire`)

- Outer chains with an inner head, LEFT joins after it and an inner join
  after those (`a0 JOIN a1 .. LEFT JOIN a2 .. JOIN a3 ..`) plan as the
  engine plans them: the head and its LEFT joins are one outer river,
  and the inner join joins it in a loop where an index reaches it, else
  hashes with it. The river is priced as the record sources compute it
  (measured on 2182): the head's streams' reads multiplied - a hash once
  more by 0.001 a key (`3131 x 1089 x 0.001`) - times the LEFT joins'
  reads. Their explained trees too, a hash's river walked with its head.
- Every one of the 300 generated outer chains plans as the engine does
  (291 before); 297 are explained as it explains them, none otherwise -
  not yet a hash over an inner head with a WHERE.
- The join-order gate checks the 9 through the server: 1707 plans
  through fcopt, 460 through the server, 2164 of 2167 explained (floor
  2164).

## v0.5.71 — 2026-12-26

An outer river an index reads under the WHERE is priced for its hash as
Retrieval.cpp prices the read. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1274 of 2893.

## 2026-12-26 — an outer river read by an index, hashed (`crates/opt`)

- An outer river whose preserved stream an index reads under the WHERE
  (`a0.id < 50`, `a0.v = 3`) is priced for its hash as Retrieval.cpp
  prices the read (measured on 2182): the table's cardinality times the
  matched segment's selectivity - `s` for an equality (a unique one's
  default `1/card`), `s + (1 - s) * 0.05` for `<` or `>`, `s + (1 - s) *
  0.0025` for BETWEEN; 1.45 rows of `t10n` on `id < 50`, 1.4286 of
  `t10v` on `v = 3`, as the engine's EXPLAIN gives them. A WHERE of one
  comparison, carried to the index's leading column.
- Over the 300 generated outer chains, 291 plan and are explained as the
  engine does (282 before), none otherwise.
- The join-order gate checks the 9 through the server: 1707 plans
  through fcopt, 451 through the server, 2158 of 2158 explained (floor
  2158).

## v0.5.70 — 2026-12-26

Every hash in an outer chain gets the engine's explained tree, a buffered
river's record laid out as BufferedStream lays out several streams. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1273 of 2893.

## 2026-12-26 — explained trees of the hashes in outer chains (`crates/wire`)

- Every hash in an outer chain gets the engine's explained tree
  (HashJoin.cpp, BufferedStream.cpp, measured on 2182): `Filter` over
  `Hash Join (inner) (keys: 1, total key length: K)`, the leader's tree,
  then each other input under a `Record Buffer (record length: R)` - a
  river input walked as a plan of its own, its first stream read as a
  head; a table input `Full Scan`, under a `Filter` where the WHERE
  carries a range to it. K is the leader's column in the one class that
  links every input. R is BufferedStream's format for SEVERAL streams:
  every buffered stream's referenced fields in stream order, each
  aligned by its type, then each stream's transaction and record number
  (int64 each), then each one's dbkey-valid byte, after the flag bytes -
  67 for arno's buffered river of three ID columns, 25 for one table.
- arno's test_opt_mixed_joins_03 and test_opt_mixed_joins_06 pass
  upstream (they had no plan two versions ago).
- Over the 300 generated chains: all 282 that plan as the engine does
  are explained as it explains them (264 before), none otherwise.
- The join-order gate explains all 2149 of its statements (floor 2149).

## v0.5.69 — 2026-12-26

Several inner joins after an outer river get the engine's plan: loops
where an index reaches the river, the rest hashed with it. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-26 — several inner joins after an outer river (`crates/opt`, `crates/wire`)

- opt's plan_outer_river plans INNER joins after an outer prefix as
  Optimizer::compile does (measured on 2182, its estimates read through
  RDB$SQL.EXPLAIN): the outer join is a river compiled first; round by
  round the inner streams an index reaches from the active streams -
  through the equivalence classes of the inner joins' ONs and the WHERE
  - join it in loops, the round's streams grouped by the classes they
  share, each group read smallest first (`JOIN (R, A2, A3)` for two
  unrelated streams, `JOIN (R, JOIN (A3, A2))` for two on one key); the
  streams no index reaches are free rivers (one, or two one reaches the
  other of by an index), and the outer river and the free ones HASH, the
  greatest first and the free ones smallest first, when one class links
  them all. It replaces the one-stream case of the version before.
- The cardinalities behind that order as the engine's record sources
  compute them: a lookup is its table's times the index's selectivity,
  unique or not (`t1000u` 1.0891, not one row), DEFAULT_SELECTIVITY over
  an empty table's index; the WHERE's literal comparisons are carried to
  every member of their column's class and filter the preserved stream
  and the free ones - twice each under an aggregate (`a0.id < 50` with
  `a3.v = a0.id` under count(*): 0.05 x sqrt(0.05) on both). Priced only
  where a hash needs it; a free stream a carried comparison reads by an
  index range is declined.
- The explained tree of the river's hash gives the buffered stream the
  range the WHERE carries to it as a `Filter` of its own.
- Over the 300 generated chains: 282 plan as the engine does (256
  before) and 264 are explained as it explains them (253), none
  otherwise. Still declined: an inner join after a LEFT join that
  follows an inner one, two free streams each reaching the other, rivers
  no one class links, the explained trees of the nested loops' groups.
- The join-order gate checks the 26 through the server: 1707 plans
  through fcopt, 442 through the server, 2131 of 2149 explained (floor
  2131).

## v0.5.68 — 2026-12-26

An inner join after a LEFT one gets the engine's plan: the LEFT turned
inner where the engine turns it, else the outer river joined or hashed. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1268 of 2893.

## 2026-12-26 — an outer river and the inner join after it (`crates/opt`, `crates/wire`)

- An inner join after a prefix of LEFT joins the engine keeps outer gets
  the engine's plan (Optimizer::compile, measured on 2182): the outer
  join is a river compiled first; the stream after it joins it in a
  loop where its index reaches the river's columns (joinDependentStreams)
  - opt's plan_outer_chain already said so - and is otherwise a river of
  its own, the two HASHED with the one of greater cardinality first
  (generateEquiJoin swaps it to the front; a tie keeps the outer river
  first). opt prices the outer river as the engine's record sources do:
  an outer nested loop is its outer's cardinality times its inner's, an
  optional stream one row by a unique index, its cardinality times the
  index's selectivity by another, and times the ON's equality as a
  filter (0.001, floored at one row) when read whole.
- The explained tree of that hash where the river leads: the two-stream
  hash join's lines for the river stream the ON names and the stream -
  its `Filter`, `Hash Join (inner)` and the stream's `Record Buffer` -
  with the river's nested loops in place of the leader's scan. An ON
  in parentheses is read without them. arno's test_opt_mixed_joins_02
  (`table_1000 LEFT JOIN table_100 .. JOIN table_10 ON (..)`) passes
  upstream - it had no plan before.
- Over the 300 generated chains: 256 plan as the engine does (216
  before) and 253 are explained as it explains them (216), none
  otherwise. Still declined: two inner joins or more after the outer
  prefix, a WHERE with a hashed stream, the explained tree of a hash that
  BUFFERS the outer river (its record holds several streams).
- The join-order gate checks the 40 through the server: 1707 plans
  through fcopt, 416 through the server, 2120 of 2123 explained (floor
  2120).

## 2026-12-26 — a LEFT join the engine turns INNER (`crates/wire`)

- The server turns a LEFT join INNER where the engine does
  (RseNode::pass1Source): an inner join's ON is on the stack of
  booleans the engine checks only when that inner join is compiled as an
  RSE of its own - when a LEFT join follows it; one folded into the
  statement's own inner join has its children compiled first and its ON
  never pushed. The statement's WHERE is always on the stack. A LEFT join
  whose optional stream one of them names in a comparison becomes INNER,
  and the chain is then an inner head and the LEFT joins after it, which
  the server plans and explains. A boolean naming the optional stream
  through an OR, IS [NOT] DISTINCT or a function is declined.
- Over the 300 generated chains: 216 plan and are explained as the
  engine does (206 before), none otherwise. The 84 left are LEFT pairs
  the engine keeps outer as one stream of a costed inner join.
- The join-order gate checks the 10 through the server: 1707 plans
  through fcopt, 376 through the server, 2083 explained (floor 2083).

## v0.5.67 — 2026-12-25

An outer chain led by an inner join gets the engine's explained tree;
every outer chain that plans as the engine does is explained as it is. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — explained plans of outer chains led by an inner join (`crates/wire`)

- An outer chain whose first streams are an INNER join gets the engine's
  explained tree under a WHERE on its first stream, and with no WHERE
  when that inner head is three streams or more (measured on 2182): the
  head reads as the inner join would alone - `SELECT <the head columns
  the statement uses> FROM <the head> WHERE <the WHERE>`, explained by
  the server's own join rendering, whatever node it is (`Nested Loop
  Join (inner)` reordered, a `Filter` over a `Hash Join` and its Record
  Buffer), the range the WHERE gives carried into the head's index scans
  - and its plan line is checked as the chain's innermost leading node.
  The streams the LEFT joins attach follow as before.
- Over the 300 generated chains: all 206 that plan as the engine does
  are explained as the engine explains them (171 before), none
  otherwise.
- The join-order gate: 1707 plans through fcopt, 366 through the
  server, all 2073 explained (floor 2073).

## v0.5.66 — 2026-12-25

An outer chain whose first stream a LEFT JOIN follows gets the engine's
explained tree under a WHERE on that stream. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1269 of 2893.

## 2026-12-25 — explained plans of outer chains with a WHERE on their head (`crates/wire`)

- An outer chain whose first stream a LEFT JOIN follows gets the engine's
  explained tree under a WHERE on that stream alone (measured on 2182):
  the head stream reads as it would alone - `Filter` over its `Full Scan`
  or its bounded index (`Range Scan (upper bound: 1/1)`, `(full match)`,
  `Unique Scan`), taken from the server's own one-table reading of
  `SELECT .. FROM <head> WHERE <the WHERE>` and checked against the
  chain's plan line - and a later stream read whole whose ON equates it
  with a head column the WHERE bounds shows the range the engine derives
  through that equality as a second `Filter`; an indexed one shows its
  lookup alone, and the range is not carried further down the chain.
- Over the 300 generated chains: 171 explained as the engine explains
  them (106 before), none otherwise. Still declined: a chain whose head
  is an inner join (the engine reorders it, bounds the inner streams'
  indexes by the derived range and filters above a hash), a WHERE on an
  optional side.
- The join-order gate: 1707 plans through fcopt, 366 through the
  server, 2038 explained (floor 2038).

## v0.5.65 — 2026-12-25

An outer chain with a WHERE on its inner head gets the engine's plan
line; a LEFT pair's preserved side takes its own WHERE's retrieval. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — outer chains with a WHERE on their inner head (`crates/opt`, `crates/wire`)

- An outer join in a longer chain gets the engine's plan line under a
  WHERE whose every column is qualified by a stream of the chain's inner
  head (the streams ahead of the first LEFT JOIN): opt's
  plan_outer_chain hands the WHERE to the head's own plan. The server
  declined every such chain - its plan is not the costed search's.
- opt: a LEFT pair's PRESERVED side takes the retrieval its own WHERE
  gives it as one table - `SELECT * FROM <table> <alias> WHERE <the
  conjuncts that name only it>` planned as opt plans one table - where
  it read only an equality, and nothing at all when the optional side
  had no usable join index (measured: `a0.id < 50` and `a0.v = 3` take
  the index; 22 of 97 planned NATURAL before).
- Over the 300 generated chains: 206 plan as the engine does (109
  before), none otherwise. Still declined: a WHERE naming an optional
  side, an unqualified column or an OR; their explained trees.
- The join-order gate checks the 97 through the server: 1707 plans
  through fcopt, 366 through the server, 1973 explained.

## v0.5.64 — 2026-12-25

An outer chain whose inner head is a hash join gets the engine's
explained tree too. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1270 of 2893.

## 2026-12-25 — explained plans of outer chains led by a hash join (`crates/wire`)

- An outer chain whose inner head the engine joins by HASH gets the
  engine's explained tree: the head is the two-stream hash join's own
  lines - `Filter` over `Hash Join (inner) (keys: .., total key length:
  ..)` over the leader's Full Scan and a `Record Buffer (record length:
  ..)` of the other's - nested under the chain's `Nested Loop Join
  (outer)`. The buffer's length counts the fields the WHOLE statement
  references, a later LEFT join's ON among them.
- Still declined: a hash join whose buffered side is itself a nested
  join (3 of the 109).
- The join-order gate explains 1973 of its 1976 statements as the engine
  does (the new floor; 1962 before), none otherwise.

## v0.5.63 — 2026-12-25

An outer join in a chain of three or more streams gets the engine's
explained tree, its joins nested as the plan line nests them. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — explained plans of outer joins in longer chains (`crates/wire`)

- An outer join in a chain of three or more streams - the shape the
  server plans since v0.5.60 - gets the engine's explained tree: its
  plan's nodes nest as the plan line does, each a `Nested Loop Join`,
  `(outer)` where its last input is a stream a LEFT join attached,
  `(inner)` otherwise, the streams below as in a pair. The keyword
  before a JOIN ends the previous piece of the FROM, after its ON
  condition, so it marks the NEXT stream.
- A stream read whole after the first is `Filter` over its `Full Scan`
  (its join condition the filter) - measured on the optional side of a
  LEFT join with no index; it was declined in pairs too.
- Still declined: a chain whose inner head is a HASH join (`Filter` over
  `Hash Join (inner)` and its Record Buffer, 14 of the 109).
- The join-order gate explains 1962 of its 1976 statements as the engine
  does (the new floor; 1867 before), none otherwise.

## v0.5.62 — 2026-12-25

RDB$CONFIG reports what this server's firebird.conf sets; every gate a
sweep expects red is now an engine-build difference. The full sweep: 659 gates, 31,380 checks the same as the engine.
The upstream suite: 1270 of 2893.

## 2026-12-25 — RDB$CONFIG reads this server's firebird.conf; sNaN cells promoted (`crates/wire`, `qa`)

- RDB$CONFIG reports what the server's firebird.conf sets, as the engine
  does: each `Name = value` line of `$FIREBIRD/firebird.conf` (else
  /opt/firebird), read once per process, overlays its row - the value as
  Config::valueAsString prints it (a boolean `true` / `false` by
  asBoolean, an integer by asInteger's K / M / G multipliers, a string
  as written), IS_SET true, source `firebird.conf`. The rows were the
  reference engine's defaults only, so a configured server (here
  `ExternalFileAccess = Restrict /tmp/fbhandson`) answered differently.
  Not read: `include` directives and a database's block in
  databases.conf.
- `dffuncs` section 5: TOTALORDER and COMPARE_DECFLOAT over a signalling
  or a negative NaN were BOUNDARY cells this server had to refuse; it
  now answers them, every one the engine's (IEEE totalOrder: sNaN below
  NaN, -NaN below -sNaN), so they are ordinary cells, with three more.
- `qa/known-red.txt`: `dffuncs` and `virtualrel` leave it; `exeselect`
  and `widenum` move from open to engine-build - REGR_INTERCEPT is one
  fused multiply-add on 2196 and two roundings on the installed 2182.
  Every gate a sweep expects red is now an engine-build difference.

## v0.5.61 — 2026-12-25

A text past 130 bytes cast to DOUBLE PRECISION raises the engine's
string right truncation on the compiled SELECT path too. The full sweep: 659 gates, 31,373 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — a long text into a DOUBLE refuses as the engine's does (`crates/exe`)

- `CAST('<130 blanks>2' AS DOUBLE PRECISION)` answered 2 on the compiled
  SELECT path, where the engine raises *string right truncation -
  expected length 130, actual 131*: CVT_get_double converts through a
  130-byte buffer, padding included. The interpreter's DOUBLE arm now
  refuses a text past 130 bytes to the server's own cast, which raises
  it - as its integer arm already did past 22. FLOAT refused already.
- `textcolcmp` leaves `qa/known-red.txt`: every cell the engine's.

## v0.5.60 — 2026-12-25

An outer join in a chain of three or more streams gets the engine's
plan line when its inner joins come ahead of the first LEFT JOIN. The full sweep: 659 gates, 31,371 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — outer joins in longer chains (`crates/wire`)

- An outer join in a chain of three or more streams gets the engine's
  plan line when its inner joins all come ahead of the first LEFT JOIN and
  there is no WHERE or ORDER BY: the inner head planned, each LEFT JOIN
  wrapping what precedes it - `JOIN (JOIN (A0 .., A1 ..), A2 ..)` -
  which opt's plan_outer_chain already built; the server declined every
  such chain. Over 300 generated chains all 109 of that shape are the
  engine's.
- Still declined, measured: an inner join AFTER an outer one - the engine
  plans the outer pair as one stream of a costed inner join, hashing and
  reordering around it, or turns the LEFT JOIN into an inner one when the
  later join's condition rejects its NULLs (23 of 94 such chains planned
  differently) - and a WHERE or ORDER BY beside the chain, RIGHT and FULL.
  The explained tree of an outer chain is not laid out yet.
- The join-order gate checks the 109 through the server: 1707 plans
  through fcopt, 269 through the server, 1867 explained trees.

## v0.5.59 — 2026-12-25

A join with a view among its streams gets the engine's plan line and
explained tree: the view flattened into its base tables. The full sweep: 659 gates, 31,371 checks the same as the engine.
The upstream suite: 1270 of 2893.

## 2026-12-25 — views among a join's streams (`crates/wire`)

- A join with a VIEW among its streams gets the engine's plan line and
  explained tree; the server declined it. The engine flattens the view:
  its base tables are the join's streams, each named `"<alias>" "<its
  alias in the view>"`, or `"<alias>" "<schema>"."<table>"` where the view
  names it bare, and the view's ON conditions and WHERE join the
  statement's own. fcwire rewrites the statement that way before
  planning it - each base table under a made-up name it turns back into
  the engine's in both answers, each `<alias>.<column>` of the view
  mapped to its base column.
- Flattened: views over plain columns of an inner join of tables, with a
  WHERE or not. Still declined: a grouped, DISTINCT, sorted or FIRST view,
  one over an expression, an outer join or another view, a quoted name.
- The join-order gate checks 96 joins over three views - one table, one
  with a WHERE, a join of two - through the server: 1707 plans through
  fcopt, 160 grouped and view statements through the server, 1867
  explained trees, all the engine's (the new floor).

## v0.5.58 — 2026-12-25

A sorted join's record of fields of any width - SMALLINT to TIMESTAMP,
CHAR, VARCHAR - is laid out as the engine lays it out. The full sweep: 659 gates, 31,371 checks the same as the engine.
The upstream suite: 1270 of 2894.

## 2026-12-25 — sorts of fields of every width (`crates/wire`)

- A sorted join whose record carries fields of mixed alignment - SMALLINT,
  BIGINT, DOUBLE PRECISION, DATE, TIME, TIMESTAMP, CHAR, VARCHAR - gets
  the engine's `Sort (record length: R, ...)`; the server declined every
  sort with a field not 4-byte aligned. generateSort lays the data fields
  out past one flag byte each, stream by stream in FROM order - the
  stream numbers, not the plan's order - each stream's in field-id order,
  every field from its type's alignment (none for CHAR, below
  dtype_aligned). With only 4-byte fields the stream order never showed;
  with a BIGINT it moves the record by 8.
- The join-order gate adds 78 statements over the T tables, whose columns
  are of every width: 1707 plans through fcopt, 64 through the server,
  1771 explained trees, all the engine's (the new floor).

## v0.5.57 — 2026-12-25

Joins with a WHERE beside a GROUP BY or a lone MIN / MAX get the
engine's plan line and explained tree. The full sweep: 659 gates, 31,371 checks the same as the engine.
The upstream suite: 1270 of 2893.

## 2026-12-25 — joins with a WHERE beside a GROUP BY or a lone MIN / MAX (`crates/wire`)

- A join with a WHERE beside a GROUP BY (with a HAVING, or not) or a lone
  MIN / MAX gets the engine's plan line and explained tree; the server
  declined both. Its translation for opt - the grouping's sort, or the
  FIRST 1 a MIN / MAX navigates for - now keeps an aggregate in its list:
  under one the engine copies each literal comparison once per
  distributeEqualities pass onto every member of its class, and opt does
  so only when it sees the aggregate (AGGREGATED). Without it 7 of 64
  generated statements planned differently; passing the statement as
  written lost the navigation a MIN takes.
- Explained: a GROUP BY is an `Aggregate` over its `Sort` (keys the
  grouping columns, laid out as an ORDER BY's), with no Sort where a
  walked index delivers the groups, and under a `Filter` for its HAVING.
- The join-order gate checks 64 such statements through the server - plan
  line and explained tree - since their plan is fcwire's translation, not
  `fcopt plan`'s: 1629 plans through fcopt, 64 through the server, 1693
  explained trees, all the engine's (the new floor).

## v0.5.56 — 2026-12-25

Joins over a descending index get the engine's plan line and explained
tree, and ties between indexes go to the one leaving fewer segments unmatched. The full sweep: 659 gates, 31,370 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — descending indexes in joins (`crates/opt`, `crates/wire`)

- A walk down a DESCENDING index matches the WHERE as an ascending index
  would: its range is the walk's, not a second index's (the walk refused
  every descending index, so a range on its column took an ascending
  index beside it, `ORDER X_VD INDEX (X_VI)` where the engine prints
  `ORDER X_VD`). The explained scan swaps its bounds: `v < 50` down a
  descending index is `Range Scan (lower bound: 1/1)`.
- Of two candidate indexes within 2% in cost, the one leaving fewer
  segments unmatched wins, as betterInversion decides - for the join's
  own index as for a WHERE's (the join's took the more selective, then the
  oldest; a WHERE's the deeper, then the oldest). Both count the depth
  the walk reaches: a range ends the match, so `V < 80 AND ID = 4` matches
  one segment of (V, ID), not two.
- The join-order gate adds 80 statements over E200R, whose descending (V)
  sits beside an ascending (V, ID) of the same selectivity; v0.5.55 printed
  another plan line for 59 of them (measured on the same statements
  over a copy of a corpus database). 1629 of 1629 plans and explained
  trees are the engine's, the new floor; the 20 generated corpora are
  unchanged.

## v0.5.55 — 2026-12-25

FIRST n under a sort (with its Refetch) and walks beside other indexes
get the engine's explained tree: every join of the join-order gate now does. The full sweep: 659 gates, 31,370 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-25 — explained plans of FIRST n under a sort and of walks beside indexes (`crates/opt`, `crates/wire`)

- FIRST n over a sorted join is explained as the engine explains it:
  `First N Records` over a `Refetch` over the `Sort`. In first-rows mode
  the sort record keeps only the keys and each stream's record number -
  no data field - and the Refetch reads the rows again after the sort;
  the record length drops to match (44 where the full record is 60).
  With no data field to drop there is no Refetch.
- Since the refetched record carries no fields, a sort under FIRST n is
  laid out even where a field is not 4-byte aligned.
- A walked index beside other indexes is explained too: the walk's
  `Index ... Range Scan` (or `Full Scan`) with the other indexes'
  `Bitmap` - or `Bitmap And` - nested under it, as the engine filters
  the walked records by them. The scans are read off the retrieval
  before navigation, which leaves its own to the walk.
- Over the 20 generated corpora 9,116 of the 9,118 explained trees are
  now the engine's (8,812 in v0.5.54): the 2 that differ are opt's two
  known plan misses. The join-order gate explains all 1549 of its
  statements, its new floor.

## 2026-12-24 — explained plans of sorted joins (`crates/opt`, `crates/wire`)

- A join under an ORDER BY no index walk delivers is explained too: `Sort
  (record length: R, key length: K)` over the join's tree
  (Optimizer::generateSort). Each key is a NULL flag byte then its value,
  every piece from a 4-byte boundary, the key length that rounded up to
  4; the record then holds a flag byte per data field - each stream's
  referenced fields that are not themselves plain keys - and those
  fields, rounded up to 8, then per stream its record number and
  transaction (8 bytes each) and its dbkey-valid byte, rounded up to 4.
  Laid out where every data field is 4-byte aligned; a FIRST n under a
  sort (the engine refetches) is not yet.
- A join led by a stream that walks its index for the sort is explained:
  `Table .. Access By ID` over `Index .. <scan>` with no `Bitmap` - the
  navigation - named by the walk's own bounds (`Full Scan` with none,
  `upper bound: 1/2` for a copied `< 4`). A walk beside other indexes, or
  down a descending index, is not laid out yet.
- A hash join buffered inside another is one `Record Buffer` of all its
  streams, as a buffered loop is.
- The equalities distributeEqualities injects now come in the engine's
  order: the written ones read off the conjunct stack, each class a stack
  (merged where classes share a member), and every class of three or more
  pushing its pairs from the top down. generateEquiJoin's class rows
  depend on that order - it decides which conjuncts extend the first row -
  and with it the key count of a hash join between rivers (2 of the
  generated statements had one key too few).
- Over the 20 generated corpora 8,812 of the 9,118 explained trees are
  now the engine's (7,033 in v0.5.53); the 2 that differ are the
  statements whose plan lines are opt's two known misses, and the rest
  are FIRST n under a sort. The join-order gate explains 1498 of its
  1549 statements, its new floor.

## v0.5.53 — 2026-12-24

Joins with a WHERE or an ORDER BY get the engine's plan line, and joins
with no sort its explained tree, nested HASH rivers included. The full sweep: 659 gates, 31,370 checks the same as the engine.
The upstream suite: 1271 of 2893.

## 2026-12-24 — plans of joins with a WHERE or an ORDER BY (`crates/opt`, `crates/wire`)

- The server now prints the plan line of an inner join with a WHERE or an
  ORDER BY. It had declined both since the first join plans, from before
  opt's costed search planned them; it now asks that search. Under a
  WHERE an aggregate over the join is planned as itself, not as its rows,
  so opt copies its literal comparisons as the engine's second
  distributeEqualities pass does. A WHERE beside a GROUP BY or a lone
  MIN / MAX is still declined, and so is a join the costed search
  declines (`Plan::costed`): opt's older two-stream rule reads neither
  an IS NULL nor a LIKE as the engine does (arno's inner_join_04, 05).
- The explained tree of such a join is answered too: the WHERE's `Filter`
  over each stream it reaches, with the copies distributeEqualities makes
  onto other streams; the stream's indexes as its `Bitmap`, several
  ANDed as `Bitmap And` in the order makeInversion takes them, each scan
  named as printInversion names it - the segments an equality fixes,
  then a range's `lower bound: a/n` and `upper bound: b/n`; and a
  buffered river of several streams as one `Record Buffer` over its loop,
  each stream's referenced fields in one record, then each stream's
  record number, transaction and dbkey slot. A sort and a walked lead
  stream are not laid out yet, and the older renderings no longer answer
  a statement with a WHERE.
- Over the 20 generated corpora (9,118 statements) the server's plan line
  is now the engine's for 9,116 (it printed one for a few hundred); the
  2 others are opt's known misses. 7,033 explained trees are the engine's
  (1,234 before) and none differs. The join-order gate's floor rises to
  913 explained trees of its 1549 statements.

## 2026-12-24 — explained plans of costed joins (`crates/opt`, `crates/wire`)

- The explained plan (`SET EXPLAIN`, `isc_info_sql_explain_plan`) of a
  join of three or more streams, and of nested HASH rivers, is answered
  when the statement has no WHERE and no sort. opt now returns the
  skeleton of the record sources formRiver and generateEquiJoin build
  (`Plan::explain`, `XNode`), and the server lays out its byte lengths.
- `Nested Loop Join (inner)` over each stream's `Full Scan` or its
  `Bitmap` of the join index - `Unique Scan` for a unique match, `Range
  Scan (full match)` or `(partial match: k/n)`. A `Filter` sits wherever
  applyBoolean puts one: over a stream a conjunct reaches from the streams
  before it, or whose ON makes two of its own columns equal
  (distributeEqualities' copy between them), over a river after an
  in-river hash join, and over every hash join between rivers.
- `Hash Join (inner) (keys: N, total key length: K)` over its leader and a
  `Record Buffer` of each other input. Inside a river the keys are the
  conjuncts the hashed stream's join index matched against the streams
  before it, each written ON its own key even when repeated, at most
  eight (MAX_EQUI_MATCHES); between rivers, the equivalence classes that
  span the joined rivers, the largest river leading. `First N Records`
  heads a FIRST n.
- Over the 20 generated corpora (9,118 statements), 1,234 explained trees
  are now the engine's and none differs; the rest - a WHERE, an ORDER BY -
  are left unanswered as before. The join-order gate compares them too:
  224 of its 1549 statements, none wrong, with that as its floor.

## 2026-12-24 — first-rows rivers after a pending sort (`crates/opt`)

- A FIRST n statement with an ORDER BY no index walks is priced as the
  engine prices it. The search's first river still sees the sort, so it
  looks at a single row only for a navigated lead; but formRiver clears
  the sort once that river is formed, and every later river is priced in
  full first-rows mode, each stream at one row. Such a river now loops
  through an index where fcopt had hashed (InnerJoin::estimateCost,
  formRiver).
- All 318 of the generated FIRST n versions of the chain ORDER BYs are
  now answered as the engine plans them (5 had been wrong); every chain
  corpus and the 500 W-table joins are unchanged. The join-order gate
  grows to 1549 statements, 50 of them FIRST 3 chains.

## 2026-12-24 — several WHERE indexes on one stream (`crates/opt`)

- A stream whose WHERE compares several indexed columns - a unique one
  fixed by equality (a primary key, say) or not - beside an index on its
  join column now reaches the costed search; it had been declined.
- Every index the WHERE matches is a candidate of makeInversion beside
  the join index. The best by betterInversion is taken first: a unique
  full equality beats any non-unique index, then the index naming more
  streams, then the cheaper. Each next one, its selectivity backed off by
  a square root per index already taken, is ANDed in while it lowers the
  cost - every one on a table of five rows or fewer - and a unique one
  ends it: a unique WHERE equality leaves the join index unused and the
  stream unrelated, its ON equalities filters. A unique join match,
  returned at once, still wins.
- An ORDER BY walk on one of them is left out of that choice and starts
  its totals, as one index used. The inversion's selectivity is then its
  first index's own - or with more, the running total, the walk's already
  in it - times the walk's again; declined, the walk's index is ANDed to
  the retrieval. A hashed stream is read without the sort, and a walk
  with matches counts among a stream's base indexes.
- Over 500 generated joins on the W tables' primary keys, every one now
  comes out as the engine plans it (146 did before); none is newly wrong,
  and the 18 earlier sets are unchanged.
- `qa/join-order.sh`: 195 more statements (1499).

## v0.5.50 — 2026-12-24

A join led by a stream walking its ORDER BY index is planned in costed
joins, with no SORT above it. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## 2026-12-24 — a join led by a navigated stream (`crates/opt`)

- A join whose best order starts with a stream walking its ORDER BY index
  now takes the costed search's plan; it had been declined.
- When the search's first river holds every stream, formRiver hands it
  the sort: the lead is read `ORDER <index>` (with the WHERE's own index
  beside it as `INDEX (...)`) and no SORT is left above the join. With
  the sort used, a hash join no longer swaps its sides so that the
  smaller is hashed, and first-rows mode hashes nothing onto the walk; a
  navigated lead also counts as no sort pending in first-rows pricing.
- Over the 18 generated sets nothing is declined any more; none is newly
  wrong. Over 318 FIRST n joins, 18 more come out as the engine plans
  them (among them the two-table one TODO listed), none newly wrong.
- `qa/join-order.sh`: 25 more statements (1304).

## v0.5.49 — 2026-12-24

A join sorted by an index its stream's WHERE also matches is planned in
costed joins. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## 2026-12-24 — an ORDER BY walk on the index the WHERE matches (`crates/opt`)

- A join sorted by an index that the stream's own WHERE also matches now
  reaches the costed search; it had been declined, the engine sometimes
  leaving that stream a river of its own for a cause not then found.
- The cause: that walk's candidate has matches, so makeInversion leaves it
  out and, with no other index taken, returns nothing. getInversion builds
  on an empty candidate, multiplying the walk's selectivity in but never
  adding its index scan cost, so a walk the external sort beats costs the
  record fetches alone - often cheap enough that the stream is hashed. A
  walk taken adds a leaf page per record; a table that looks empty walks
  at its full scan cost.
- Over the 18 generated sets, 86 statements declined now come out as the
  engine plans them; none is newly wrong. A walk beside another index the
  retrieval takes is still declined.
- `qa/join-order.sh`: 86 more statements (1279).

## v0.5.48 — 2026-12-24

A stream with two indexed join columns, one compared in the WHERE, is planned
in costed joins. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## 2026-12-24 — a WHERE match beside two indexed join columns (`crates/opt`)

- A stream with two indexed join columns, one of them compared in the
  WHERE, now reaches the costed search; it had been declined as
  makeInversion's choice between two candidates that can both depend on
  other streams.
- With the segment walk of each index (the streams in play, the WHERE's
  comparisons matches of the segments they reach) that choice is the one
  the search already makes: the join index naming the most streams, the
  WHERE index ANDed in when it lowers the cost.
- Over the 18 generated sets, about 150 statements declined and 13 plans
  wrong now come out as the engine plans them (140 newly right in
  chain13-chain16 alone); none is newly wrong.
- `qa/join-order.sh`: 36 more statements (1193).

## v0.5.47 — 2026-12-24

Several WHERE comparisons on one indexed column are that index's matches in
costed joins. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1267 of 2893.

## 2026-12-24 — several comparisons on one indexed column in costed joins (`crates/opt`)

- A stream whose indexed column the WHERE compares more than once - an
  equality beside a bound, two bounds of a side, often one written on
  another column of its class and carried by distributeEqualities - now
  reaches the costed search; it had been declined.
- Every comparison is one of the segment's matches
  (Retrieval::matchBoolean): an equality wins the scan type, a lower and
  an upper bound make a between scan, a further bound of a side changes
  nothing but the match count. Left out of the access, each is a filter
  at its own factor.
- Over the 18 generated sets, 187 statements v0.5.46 declined or planned
  otherwise now come out as the engine plans them - chain4 and chain5
  whole, the last wrong plans of chain9 and chain10 - none newly wrong.
- `qa/join-order.sh`: 37 more statements (1157).

## 2026-12-24 — compound indexes matched deeper with WHERE comparisons (`crates/opt`)

- A compound index whose later segments a WHERE comparison reaches - an
  equality, or a bound behind the matched segments - is now priced in
  the costed join search; it had been declined.
- One segment walk per index and lookup (Retrieval::getInversionCandidates):
  a segment a join equality with an active stream or a WHERE equality
  matches is perfect, the WHERE's other comparisons on it more of its
  matches; a segment only bounds reach is the last, its selectivity moved
  from the previous one's toward its own by the REDUCE factor (between
  0.0025, less / greater 0.05). A conjunct on a later segment that no
  match reaches - the segments before it unmatched with the active
  streams - stays a filter.
- The WHERE-matched index led by a column is the one whose segments take
  more of the WHERE, the oldest among equals.
- Over chain13-chain17, 245 statements v0.5.45 declined or planned
  otherwise now come out as the engine plans them. One is newly
  different: two river orders whose costs tie to the last bit in fcopt,
  where the engine's own sums break the tie the other way.
- `qa/join-order.sh`: 74 more statements (1120).

## 2026-12-24 — two-table joins and FIRST n in the costed search (`crates/opt`)

- A two-table inner join with no WHERE now tries the costed search too;
  the older band/probe path stays for a decline. Over the 2000 generated
  joins of chain13-chain17, 36 that fcopt planned wrong and 32 it
  declined now come out as the engine plans them; none is lost.
- FIRST n puts the engine in first-rows mode (favorFirstRows), which the
  costed search now follows:
  - Retrieval::applyNavigation walks a stream that has no filtering of
    its own without weighing the sort, and prices a filtered stream's
    walk as reading up to its first matching row
    (`DEFAULT_INDEX_COST + pages / (selectivity * cardinality)`);
  - InnerJoin::estimateCost reads every stream as one row when no sort
    is pending.
  The lone MIN / MAX a join plans as `FIRST 1 ... ORDER BY` needs it.
- `qa/join-order.sh`: 80 more statements (1046), 76 two-table joins and
  four FIRST n.

## 2026-12-24 — ONs of several equalities in costed joins (`crates/opt`)

- A join whose ON holds SEVERAL equalities now reaches the costed
  search; it had been declined since the search was converted (with it
  lifted, 31 of chain3's 78 such joins were planned wrong).
- The cause was not the multi-key hash, which generateEquiJoin already
  builds, but two filters the engine applies and fcopt did not:
  - every computable conjunct naming a stream that its index does not
    match is a filter on the stream's selectivity
    (Retrieval::getInversion, applyFilters) - with an index match or a
    WHERE match all of them, with none only the stream's own;
  - a river holding a hash join closes with a filter of the conjuncts no
    retrieval took - a hashed stream's with the streams before it, which
    its retrieval runs without (InnerJoin::formRiver,
    applyLocalBoolean). Its selectivity is estimated afresh, so floored
    at 1/cardinality: a river under one row comes out at one, and that
    decides which river generateEquiJoin puts first.
- The conjuncts are the written ON equalities, a repeated one twice, then
  the pairs of a class distributeEqualities adds; a pair within one stream
  is that stream's own filter.
- Over chain3 and three new corpora of 500 (ONs of one or two equalities,
  compound indexes, WHERE filters, ORDER BY keys): 743 statements fcopt
  declined are now planned as the engine plans them and 23 that were
  wrong are now right; none is newly wrong, and the 14 other corpora are
  unchanged.
- The `battery-join-order` gate grows to 966 statements.

## v0.5.43 — 2026-12-24

A join among tables with compound indexes is planned: an index matched
on its leading segment or deeper, as the engine prices it. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1266 of 2894.

## 2026-12-24 — compound indexes in costed joins (`crates/opt`)

- A join among tables with a COMPOUND index now reaches the costed
  search, which declined every one. An index matched on its leading
  segment alone is priced with that segment's selectivity
  (`RDB$INDEX_SEGMENTS`), and is never a unique match: the engine counts
  one only when every segment is equal
  (Retrieval::getInversionCandidates), so a unique (ID, V) index matched
  on ID is priced as a plain one.
- Over chain3 (300 joins over (ID, V) indexes): 98 declined statements
  now answered, none wrong. Over 1000 new generated joins with compound
  indexes, WHERE filters and ORDER BY keys: 347 more answered and 15 that
  were wrong now right, none wrong. `qa/join-order.sh` takes 60 more
  (786).
- A compound index matched DEEPER than its leading segment through the
  join equalities: each segment matches while its column's class holds an
  active stream and takes its own statistic (with none, a tenth of the
  previous selectivity, floored at 1/cardinality); every segment equal on a
  unique index is a unique match. betterInversion prefers the index naming
  more streams, and with every stream active the match relates each stream
  it names to the tested one (InnerJoin::calculateStreamInfo) - usable once
  all of them are active - so none of them is independent any more: the
  two plans whose hashed rivers came out in the engine's other order are
  right now.
- A WHERE comparison on a compound index's leading column is that
  index's match, like a single-column one's; on a later column, with
  nothing reaching the segments before it, a filter - the index is no
  candidate without its leading segment (Retrieval::matchBoolean).
- With both: chain3 44 more, the 1000 generated 255 more and 11 that were
  wrong now right, none wrong. The gate takes 60 more (846).
- Declined: a deeper match a WHERE comparison takes part in, and an ON of
  several equalities (with it lifted, 17 wrong of 57: the multi-key hash
  is not converted).

## v0.5.42 — 2026-12-23

A join sorted by a column an index can deliver is planned: each stream's
navigation candidate is priced into its base cost, as the engine does. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1266 of 2893.

## 2026-12-23 — ORDER BY navigation candidates in costed joins (`crates/opt`)

- A join sorted by a column an index can deliver is now planned. The
  engine gives every stream's base retrieval the sort
  (InnerJoin::calculateStreamInfo), and the first river's first position
  too; analyzeNavigation finds an index whose segments match the sort keys
  in order - each key or a column the conjuncts make equal to it, in the
  index's direction - and applyNavigation adds the walk's cost unless the
  external sort is cheaper (a table that looks empty always walks). That
  base cost orders the streams and prices hashing them.
- Over the three 500-statement ORDER BY corpora: 464 declined statements
  now answered as the engine plans them, none wrong. `qa/join-order.sh`
  takes 60 more (686).
- A sort key that is an indexed column of its own stream reaches the
  costed search too (it kept the older path): 95 more answered, one that
  was wrong now right, none wrong; the gate takes 40 more (726).
- Declined: a join the navigated stream would lead (an ORDER walk with no
  SORT), a walk on the index the stream's WHERE matches (every one in the
  corpora is also the stream's join index, and 3 of 60 were wrong with it
  priced: the engine leaves that stream a river of its own, cause not
  found), two candidates on one stream, a NULLS placement.

## v0.5.41 — 2026-12-23

A filter on a join column is planned, and a filter in a class joined
without an index: the engine counts a comparison once per class member
under an aggregate. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1266 of 2893.

## 2026-12-23 — filters on join columns, a filter's copies over its class (`crates/opt`)

- A WHERE comparison on a JOIN column - written, or carried there by
  distributeEqualities from another column of its class - is now planned:
  on an indexed join column it is one more match of the join index's
  segment (Retrieval::matchBoolean), not a filter. Declined: such a
  match on a stream with more than one indexed join column.
- The engine counts a comparison against a literal more than once. Under
  an aggregate (`count(*)`, `GROUP BY`) the statement's conjuncts reach
  Optimizer::compile twice - once more as the inner rse's parent
  conjuncts - and distributeEqualities copies each onto every other column
  of its class in both passes; its augmentStack drops a duplicate only by
  node identity or as a field equality, never one against a literal. In a
  class of N columns each comparison is N factors in every member's
  selectivity and N matches of its index; without an aggregate, one.
  Measured through RDB$SQL.EXPLAIN's per-stream cardinality (classes of 2,
  3 and 4 columns, equalities and ranges, one comparison or two).
- That was the cause, "not found" until now, of the filtered streams the
  engine sizes far smaller than their conjuncts give: the decline of a
  filter in a class joined without an index is gone.
- Over the generated corpora: 1,533 statements fcopt declined now answered
  as the engine plans them and none wrong, and 87 it planned wrong now
  right - the 400 two-table filtered joins 400 of 400 (36 wrong before).
  `qa/join-order.sh` takes 120 more statements (626).

## v0.5.40 — 2026-12-23

A WHERE index beside a join index is ANDed to it as the engine does, and
the table size estimate uses the engine's record header sizes. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1264 of 2893.

## 2026-12-23 — join order with a WHERE index beside a join index (`crates/opt`)

- A stream with an index on its join column and a WHERE filter on another
  indexed column is now planned as the engine plans it
  (Retrieval::makeInversion): the join index is taken first - a unique one
  alone, at once - and the filter's index is ANDed to it, printed
  `INDEX (J, F)`, when its selectivity backed off to a square root still
  lowers the scan's cost and the join index alone is not down to one row;
  left out, its conjuncts are filters. A unique WHERE equality beside a
  join index is declined: it beats the join index and leaves the stream
  unrelated.
- A hashed stream is read through its own WHERE index, as the engine
  reads it, and a table that looks empty is still hashed when that
  retrieval uses an index (InnerJoin::estimateCost's `baseIndexes`).
- An index with no statistics (built on an empty table) is priced by the
  engine's guess: 0.1, and min(1/cardinality, 0.1) for a unique equal match.
- The cardinality estimate used record headers of 16 and 20 bytes; the
  engine subtracts `offsetof(rhd, rhd_data)`, 13, and reserves
  `offsetof(rhdf, rhdf_data)`, 22, rounded. RDB$SQL.EXPLAIN reports the
  engine's own figure (2178.1 for 2000 rows of three integers, 2042 for one
  or two), and fcopt now gives the same.
- Measured on two corpora of 500 generated joins over tables with an index
  on the join column and on the filtered ones: 1000 of 1000 plans as the
  engine's (the build before answered 141 and refused 282 of the first
  500). The earlier corpora are unchanged, and the two-table corpus has one
  more right (36 wrong of 400, all on the older path).
  `battery-join-order` grows to 506 statements.

## v0.5.39 — 2026-12-23

Costed joins take an ORDER BY of unindexed columns, and a filter on an
indexed column becomes the index scan the engine plans. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1264 of 2893.

## 2026-12-23 — join order with an ORDER BY (`crates/opt`)

- **An ORDER BY in a costed join**: a join planned by the costed search
  may now carry an ORDER BY of columns no index holds, in their own
  stream or, through the ON equalities, in another. No stream then has a
  navigation candidate, the sort changes no cost, and the plan is the
  unsorted one under a SORT. A sort key equal to an indexed column keeps
  the older path (that stream's navigation candidate changes its base
  cost: measured, 4 of 500 such statements loop where the unsorted plan
  hashes).
- Measured over 1,500 generated statements: 575 answered, none wrong.
  `battery-join-order` carries 60 of them.
- **A WHERE filter on an indexed column** no ON joins on, in a stream
  with no index on its join columns, is that stream's one inversion
  candidate, so the engine uses it whatever it costs (makeInversion takes
  the first). Its cost and selectivity follow Retrieval's index scratch:
  an equality at the segment's selectivity, one bound moving it toward 1
  by 0.05, two bounds a between scan at 0.0025, a unique equality the
  fixed 4. Measured over 1,000 generated statements: 255 answered, none
  wrong; `battery-join-order` carries 60 (446 statements).

## v0.5.38 — 2026-12-23

Joins with a WHERE of unindexed filters follow the engine's costed
join order; two-table joins with a WHERE print fewer wrong plans. The full sweep: 659 gates, 31,368 checks the same as the engine.
The upstream suite: 1267 of 2893.

## 2026-12-23 — join order for chains with a WHERE (`crates/opt`)

- **A WHERE of filters in a costed chain**: a chain of three or more
  streams with a WHERE of one stream's unindexed columns compared with
  literals is planned as the engine plans it. Each filter scales its
  stream's retrieval cost and cardinality (Retrieval::getInversion's
  applyFilters, the backoff starting past every conjunct the index
  matches), is copied onto each column its equalities make equal
  (distributeEqualities), and a BETWEEN counts as the `>=` and `<=` the
  optimizer splits it into. A filter on an indexed column, or in an
  equality class joined without an index, keeps the refusal.
- Measured over 900 generated statements: 217 answered, every one the
  engine's plan. `battery-join-order` carries 100 of them.
- **Two-table joins with a WHERE** try the same costed search first and
  keep the older path when it declines. Over 400 generated filtered
  two-table joins that path alone printed 63 plans the engine does not;
  now 37, with 328 right instead of 275 and none of the 275 lost. The 26
  fixed ones join `battery-join-order` (326 statements).

## v0.5.37 — 2026-12-23

Populated joins of three or more tables follow the engine's costed
join order, and table sizes come from the engine's page count. The full sweep: 659 gates, 31,369 checks the same as the engine.
The upstream suite: 1265 of 2893.

## 2026-12-23 — the engine's costed join order for populated chains; cardinality from the engine's page count (`crates/opt`, `crates/ods`)

- **Join order for populated chains**: a chain of three or more streams
  joined by plain equalities, with no WHERE and no ORDER BY, is planned
  as the engine plans it instead of refused once a table holds rows -
  InnerJoin's calculateStreamInfo, findJoinOrder / findBestOrder and
  estimateCost, formRiver's HASH onto a loop, and generateEquiJoin's
  hashing of the remaining rivers, quirks included (its class rows
  compare with the first row only; conjuncts walked from the last ON).
  An ON of several equalities and a compound index keep the probed path.
- **Cardinality counts pages as DPM_data_pages does**: a slot whose page
  is empty (allocated with its extent) or secondary is not counted. Every
  allocated page was: 16 for 1500 rows where the engine counts 12.
- Measured over 1,000 generated chains and stars of three to five
  streams: every answered plan the engine's, none wrong. New gate
  `battery-join-order` (200 of them). test_opt_inner_join_02, _03 and
  _10 pass.

## v0.5.36 — 2026-12-23

Joins answer plan lines and explained plans as the engine prints
them: nested-loop, two-table outer and hash joins. The full sweep: 658 gates, 31,368 checks the same as the engine.
The upstream suite: 1260 of 2893.

## 2026-12-23 — join plan lines; explained plans for nested-loop, outer and HASH joins (`crates/wire`, `crates/opt`)

- **Plan lines for joins**, as opt plans them: an unfiltered, unordered
  join (two or more streams, an aggregate over it, a lone MIN / MAX
  through its translation) answers `PLAN JOIN (..)` or `PLAN HASH (..)`;
  a sorted join renders `PLAN SORT (JOIN (..))`. A view among the streams
  and an outer join in a longer chain print no line - opt plans a view as
  a table, and the engine HASHes around an outer pair - measured over
  every arno join statement: 29 lines the engine's, none wrong.
- **An ON in parentheses** (`.. JOIN T10 ON (T10.ID = T100.ID)`, arno's
  spelling) is the same condition bare; opt had planned its inner stream
  NATURAL.
- **Explained plans for nested-loop joins**: `Nested Loop Join (inner)`
  over the driver's Full Scan (or its index walk for a MIN / MAX) and
  each inner stream's Filter / Access By ID / Bitmap of its join index,
  under an Aggregate for an ungrouped aggregate (test_opt_inner_join_01).
- **Two-stream outer joins**: opt no longer refuses a LEFT pair in the
  hash-against-loop cost band - the preserved side drives, whatever the
  costs - and the wire answers `Nested Loop Join (outer)`
  (test_opt_left_join_04).
- **Explained plans for two-stream HASH joins**: `Filter` over `Hash Join
  (inner) (keys: 1, total key length: K)` over the leader's Full Scan and
  a `Record Buffer (record length: R)`, R laid out as BufferedStream lays
  out its format (test_opt_inner_join_merge_01, _04). Over every arno
  join statement 27 explained plans equal the engine's, none wrong.
- Gate `joinplan` grows to 32 cases.

## v0.5.35 — 2026-12-23

MIN / MAX over a join reads a record of each side instead of the
whole product, and aggregate plans follow the engine's weighing. The full sweep: 657 gates, 31,335 checks the same as the engine. The sweep's one news was fromloc, where the engine answered nothing for one
cell under load (the sweep ran 2,160 s); alone it passed twice.
The upstream suite: 1260 of 2893.

## 2026-12-23 — MIN / MAX over a join by navigation; aggregate plans weighed like the engine's; explained plans for aggregates and compound indexes (`crates/wire`, `crates/opt`, `crates/exe`, `crates/ods`)

- **MIN / MAX over a join reads a record of each side** (core_4798).
  With no GROUP BY, every join INNER and every aggregate MIN of one
  driver column (or every one MAX), the driver's index is walked in its
  order and the first record the join and the WHERE keep answers - the
  engine's `T1 ORDER .., T2 INDEX ..`. A three-way self-join over 100,000
  rows of 123 values (~6.6e10 joined rows) killed the server; it answers
  in seconds. An INNER join step pairs each record its index band
  fetches as it reads it, so a FIRST or this walk stops the inner side
  too; a one-group MIN / MAX that cannot navigate streams, keeping only
  its winners; the BLR route refuses a join past 2,000,000 bindings, and
  a declined BLR attempt's reads are no longer counted. New `joinminmax`
  gate; `tablestats` gains the self-join's counts.
- **Aggregate plans the engine weighs by the data**. A lone MIN / MAX is
  a first-rows sort on its argument and a GROUP BY a sort on its keys
  (AggregateSourceNode::compile), so their plan lines are opt's answer
  for `SELECT FIRST 1 <arg> .. ORDER BY <arg>` and `SELECT <keys> ..
  ORDER BY <keys>`: `ORDER T_ID INDEX (T_G)`, `ORDER T_G INDEX (T_ID)`,
  a bounded walk of a descending index, a unique lookup that does not
  navigate. In opt, a conjunct the navigation index matches rides it
  (`.. WHERE ID < 50 ORDER BY ID DESC` is `ORDER T_ID_D` alone).
- **Explained plans** for an aggregate over an index walk (`Aggregate`
  over the walk, a HAVING's `Filter` above), aliased tables included,
  and for a bitmap retrieval through a compound index (`Unique Scan`,
  `full match`, `partial match: k/n`). Between two indexes that bound a
  retrieval the engine's tie-break decides: a unique full match, then
  more matched segments, then fewer left unmatched (`WHERE F1 = 5` takes
  I_F1, not the (F1, F2, F3) index). `aggplan` gains 38 cases; the arno
  optimizer and indices tests go from 37 to 44 of 106.

## v0.5.34 — 2026-12-23

An ORDER BY walks an index exactly when the engine's does, and the
explained plan answers navigated and sorted reads. The full sweep: 656 gates, 31,271 checks the same as the engine. The sweep's news was four exeselect cells, one fnwhere cell and one errvec
cell whose expectations navigation and the date-literal error moved; promoted,
the three gates pass.
The upstream suite: 1247 of 2893.

## 2026-12-23 — navigating like the engine; explained plans for navigated and sorted reads; date-literal conversion errors (`crates/wire`, `crates/opt`)

- **Navigation follows the engine's rules** (test_opt_sort_by_index_*,
  core_1550). A non-unique or nullable index navigates the ORDER BY:
  ties come in the index's key-then-record order, the engine's walk,
  where a sort put them in another order. A descending index serves
  DESC, NULLS FIRST / LAST on the walk's side change nothing, a prefix
  of a compound index navigates, and a leading segment an equality fixes
  goes unnamed (`WHERE ID1 = 1 ORDER BY ID2`), in the wire and in opt;
  opt parses NULLS FIRST / LAST. The walk navigates only when opt's plan
  does, and exe_select leaves a navigated retrieval to the index walk.
  New `navexplain` gate; two `planline` cells promoted.
- **Explained plans** for a navigated read (`Table .. Access By ID` over
  `Index .. Full Scan` / `Range Scan`, `partial match: k/n`), FIRST and
  SKIP (`First N Records` / `Skip N Records`), and a sorted read: `Sort
  (record length: N, key length: M)` with the lengths laid out as
  Optimizer::generateSort lays them, text keys in internal text types
  included, and the `Refetch` FIRST adds over a sort. New `sortexplain`
  gate; a `planline` cell promoted.
- **An unreadable date/time literal** compared with a temporal column
  (`D = 'yesterday-ish'`) is the engine's 22018 `conversion error from
  string` at prepare, over an empty table and inside an OR; it was a
  bare Dynamic SQL Error. New `dateconv` gate.
- The QA virtualenv now runs the `extern/firebird-qa` submodule's own
  plugin, which adds the `replace_leading` helper 161 upstream tests
  import; upstream totals from here on are not comparable with earlier
  ones.

## v0.5.33 — 2026-12-23

DATE, TIME and TIMESTAMP indexes bound and order a retrieval as the
engine's do, and the per-relation read counters answer. The full sweep: 653 gates, 31,010 checks the same as the engine. The sweep's one new result, the concurrency gate's writer-wait check failing on the
engine and fc alike under the full load, passed twice when the gate ran alone.
The upstream suite: 1223 of 2893.

## 2026-12-23 — DATE/TIME/TIMESTAMP indexes and their ORDER; per-relation read counters (`crates/wire`, `crates/exe`, `crates/ods`)

- **Temporal indexes drive retrievals** (core_2073). A one-segment
  index over a DATE, TIME or TIMESTAMP column is keyed from a typed
  literal or from a string the comparison converts by CAST's rules
  (`D >= '01.03.2008'`, the literal on either side), ascending or
  descending, for SELECT, UPDATE and DELETE. fc read the table. New
  `temporalidx` gate.
- **The index's ORDER** (test_timestamps_01, CORE-1550). A temporal key
  that bounds the walk and is also the ORDER BY's column is navigated -
  the engine's one `ORDER` access - and so is a term-less ORDER BY over
  one. The legacy plan line prints `ORDER idx` for a bounded navigated
  walk and the read's line under a non-DISTINCT FIRST / SKIP; it
  answered nothing for both. New `navorder` gate; a `planline` cell
  promoted.
- **Per-relation read counters** (`isc_info_read_seq_count`,
  `isc_info_read_idx_count`; the driver's `get_table_access_stats`).
  A record found visible by a natural walk counts as sequential, one
  fetched through an index as indexed, for SELECT, UPDATE and DELETE,
  per attachment; a prepare's own reads do not count. Items 25-30
  answer the empty list. fc answered an error response.
  upper_lower_bounds_01/02 pass, so all of arno/indices does. New
  `tablestats` gate.

## 2026-12-23 — index plans for aliases, text ranges and DESC compound indexes; CREATE INDEX protects its table; index expression errors (`crates/opt`, `crates/wire`, `crates/exe`, `crates/ods`)

- **Index plans.** Nine upstream index tests printed NATURAL where the
  engine reads an index; six now pass. The optimizer plans an aliased
  single-table FROM (`FROM TEST T WHERE T.F1 = 2`) and a statement
  spread over lines as it plans the bare one-line statement - it refused
  both. A range over an ASCII literal (`V < 'AAAB'`) is read through a
  one-segment ascending text index, in the wire and in exe, with the
  engine's band (both ends the literal's key: a stored `'AAAB' ||
  ASCII_CHAR(1)` is outside every indexed range, measured). A
  DESCENDING compound index bounds an equality on its leading segment,
  with a unit test that its band holds exactly that value's keys. New
  `textrange` gate; `index` and `planline` cells promoted.
- **CREATE INDEX protects its table.** Over a table another transaction
  has written and not ended it now fails as the engine's
  StoreIndexNode::create does - "lock conflict on no wait transaction"
  or "lock time-out on wait transaction", then "object TABLE .. is in
  use" - from another attachment or another transaction of the same
  one. A GTT, a reader, the writer itself and a committed writer do not
  block. fc created the index every time. New `idxprotect` gate.
- **An expression index that cannot key a row says so** (core_4075):
  `isc_expression_eval_index`, naming the index and its table, ahead of
  the evaluation's error, at INSERT and UPDATE; it was the generic
  Dynamic SQL Error. A column qualified by its own table (`TEST.BIT`)
  in an index expression is read without the qualifier. New
  `indexevalerr` gate.

## v0.5.31 — 2026-12-22

A condition is a computed column, and an INT128 expression index is
created, kept and read. The full sweep: 647 gates, 30,929 checks the same as the engine.
The upstream suite: 1204 of 2893.

## 2026-12-22 — conditions as computed columns, INT128 expression indexes (`crates/dsql`, `crates/wire`)

- A condition is a computed column: `COMPUTED BY (N > 1)`, `(NOT B)`,
  `(B AND C)`, `(B IS NULL)`, `(N BETWEEN 1 AND 9)`, and a CASE whose
  branches are TRUE / FALSE are created, by CREATE TABLE and ALTER TABLE
  .. ADD, and read as the engine reads them. The stored BLR is the
  engine's: blr_bool_as_value over the condition, a BOOLEAN column
  standing alone read as `B = TRUE`, and a negated comparison with a
  boolean literal keeping `=` with the literal flipped (`NOT B` is `B =
  FALSE`). An expression index over one, `COMPUTED BY (NOT B)`, is
  created and the engine reads through fc's keys. All were refused. The
  new `computedbool` gate checks rows, WHERE, ALTER, BLR and the index.
- An expression index whose value is INT128 - `COMPUTED BY (N * 2)` over a
  BIGINT N - is created, kept and read through, with the 128-bit integer
  key. fire-crab refused the CREATE, and a table carrying one made by the
  engine refused every INSERT, UPDATE and DELETE. `exprretrieve` gains
  five cells for it.

## v0.5.30 — 2026-12-22

An expression index is read to find rows, for SELECT, UPDATE and
DELETE, as the engine reads it. The full sweep: 646 gates, 30,916 checks the same as the engine.
The upstream suite: 1204 of 2893.

## 2026-12-22 — expression indexes drive retrievals (`crates/wire`)

- An expression index is read to find rows. `CREATE INDEX .. COMPUTED BY
  (UPPER(S))` was kept up to date on every write but never read: `WHERE
  UPPER(S) = 'AB'` walked the table where the engine reads the index. A
  comparison of the same expression with a constant (either way round),
  `STARTING WITH '<prefix>'` and `IS NULL` now key a band of the index,
  ascending or descending, for SELECT, UPDATE and DELETE, and print the
  engine's `PLAN (T INDEX (..))`. Only exact expressions are keyed (a
  DOUBLE's key is its bits), and every edge is inclusive: each row is
  re-tested. The new `exprretrieve` gate compares 21 statements' rows and
  plans with 2182; the previous binary fails 20 of them.
- Not yet: two expression indexes ANDed into one bitmap (fire-crab reads
  one: the same rows, a different plan line), a non-ASCII text constant,
  and an expression index over a BIGINT product or a boolean (refused at
  CREATE INDEX).

## v0.5.29 — 2026-12-22

Computed columns read through joins and views, indexed by expressions,
ADDed typed and ALTERed by ALTER TABLE; a view's PLAN; a bulk index fix. The full sweep: 645 gates, 30,892 checks the same as the engine. The sweep's one new result, the concurrency gate's writer-wait check failing on the
engine and fc alike under the full load, passed twice when the gate ran alone.
The upstream suite: 1201 of 2893.

## 2026-12-22 — computed columns through joins, views, indexes and ALTER (`crates/wire`, `crates/ods`, `crates/dsql`, `crates/exe`)

- A computed column is read through a join side: the side's rows come
  from the table's own plan, and a side an outer join left without a row
  reads it NULL, a `COMPUTED BY (1)` too, as the engine's DerivedExprNode
  does; the BLR executor reads it so as well. It was refused.
- A view over a table with computed columns is created: a bare computed
  column is stored as the base field it is (core_1036). A view's
  single-stream `PLAN (t NATURAL | INDEX (..) | ORDER i)` is compiled into
  its BLR (core_0203). Both were refused.
- An expression index may read a computed column (`COMPUTED BY (T)` over
  `T COMPUTED BY (S)`): built, kept, and read by the engine through fc's
  keys (core_4707, core_4673, core_5118). It was refused.
- `ALTER TABLE .. ADD <name> <type> COMPUTED BY (..)` and any expression the
  integer law did not type (a CASE over a TIMESTAMP, text, NUMERIC, a
  computed column over a computed one) are typed as CREATE TABLE types
  them (core_4937). `ALTER <computed> COMPUTED BY (..)` retypes the field
  in place with a new format, as the engine does; a stored column is DYN
  249 (core_6351). All were refused.

### Fixed

- A CREATE INDEX over rows already there could fail with "bulk-built
  index page does not fit": the room kept for a leaf's END_BUCKET was the
  last node's size, not the next node's. Random two-column keys hit it
  about one run in five (core_0203); the new `bulkindex` gate holds rows
  that hit it every time.

## 2026-12-22 — declared-type computed columns; gh_7810 (`crates/wire`)

- `<name> <type> COMPUTED BY (<expr>)` is created: the field keeps the
  declared type (a computed integer or DECFLOAT stores its type's
  precision), the BLR is the expression's own, as on the engine. It was
  refused.
- A computed column is read through its declared field, as the engine's
  blr_cast to the field format: a text one takes the field's width, pad,
  set and the 22001 truncation; DECFLOAT and temporal fields too.
- A text computed by literals is stored in the set the CREATE ran under,
  and read in that set by any attachment: gh_7810 passes.
- RETURNING an expression over a computed column (`RETURNING CC + 0`,
  `RETURNING E03 COLLATE UNICODE_CI`) answers; it was refused.
- `SUBSTRING(BLOB_APPEND(..))` is a blob, so a BLOB_APPEND over it works;
  a user-sub_type blob's IS NULL in a join (RDB$COMPUTED_BLR) answers.
- `SIGN(x)` in arithmetic is a SMALLINT of scale 0.

## 2026-12-22 — computed columns typed as the engine types them (`crates/wire`, `crates/dsql`)

- A computed column the planner's own kind system did not type (a DECFLOAT
  operand, SQRT, BLOB_APPEND, a CASE over them) is typed as the engine
  types it: its expression is described over typed NULLs of the columns
  before it, and its BLR comes from dsql over the new table's typed
  catalog. A computed DECFLOAT stores precision 0. gh_7810's numeric and
  zoned tables match the engine.
- Computed columns at any position, before table constraints, beside
  domain-typed columns (NOT NULL / CHECK / DEFAULT domains too), and with
  a subquery correlated to their own table.
- dsql types SysFunction results inside a CASE by the engine's laws:
  makeDblDecResult (EXP LN LOG LOG10 POWER SQRT), makeDoubleResult (the
  trigonometric functions), makeShortResult (SIGN ASCII_VAL
  COMPARE_DECFLOAT TOTALORDER).
- A select item that is a parenthesised column - `(EMP_NO)`, `((X))` - is
  that column; it was refused.
- Five recorded refusals in dmlcheck, ddlref and qshape now answer and
  are compared with the engine.

## v0.5.26 — 2026-12-22

WITH LOCK in stored bodies, taken per row by the BLR executor;
SKIP LOCKED for SELECT, UPDATE and DELETE. The full sweep: 644 gates, 30,880 checks the same as the engine.
The upstream suite: 1182 of 2893.

## 2026-12-22 — WITH LOCK in stored bodies, SKIP LOCKED (`crates/wire`, `crates/dsql`, `crates/exe`, `crates/ods`)

**Converted:**
- A stored body's `FOR SELECT .. [ORDER BY ..] [FOR UPDATE] WITH LOCK [AS CURSOR C]` compiles - WITH LOCK beside ORDER BY, FIRST and SKIP, where the engine's `GEN_rse` puts `blr_writelock` (right after the streams); the stored BLR of four procedures is the engine's byte for byte. The BLR executor takes each row its loop fetches, as `VIO_writelock` does: the conflict check a write takes, the record written back unchanged, no trigger fired. A row the lock took can be deleted `WHERE CURRENT OF` it. A block the executor declines (`EXECUTE STATEMENT`, `GDSCODE`) runs in the interpreter, which takes the plain shape's rows before the first fetch, ORDER BY included.
- `SELECT .. WITH LOCK SKIP LOCKED` skips the rows another transaction holds and takes the rest; every isolation level answers the engine's rows, and SERIALIZABLE its relation-lock error at the first fetch.
- `UPDATE` / `DELETE .. [ORDER BY ..] [ROWS ..] SKIP LOCKED [RETURNING ..]`: the held rows leave the stream before ORDER BY / ROWS counts it, as the engine's (`ROWS 5 TO 8` over 1..12 with 1 5 7 9 held is 8 10 11 12).
- core_4561 and test_skip_locked_basic pass.

**Fixed:**
- The wire-level WITH LOCK check no longer reads an `EXECUTE BLOCK` text as a query (it refused a block whose loop locked rows).
- A locked row is written back whole: a lock taken by a query naming no column (`SELECT 1 FROM T WITH LOCK` in a block) wrote the rows back empty - caught by core_2633 before it was committed.

## v0.5.25 — 2026-12-22

SELECT .. WITH LOCK takes its rows: another transaction's
update waits or conflicts; GDSCODE, SQLCODE and SQLSTATE in compiled bodies. The full sweep: 644 gates, 30,881 checks the same as the engine.
The upstream suite: 1180 of 2893.

## 2026-12-22 — SELECT .. WITH LOCK takes its rows, error codes in compiled bodies (`crates/wire`, `crates/dsql`)

**Converted:**
- `SELECT .. WITH LOCK` (and `FOR UPDATE WITH LOCK`) takes the rows it selects, as the engine's writelock does: a new version of each, its data unchanged, owned by the locker, with no trigger fired. A row another transaction holds makes the locker wait, or under NO WAIT is the update conflict, raised at the first fetch as the engine raises it. `SELECT .. WITH LOCK INTO` in a stored body takes its row too, and the body's `WHEN` sees the conflict. The clause was stripped before and locked nothing. Only the plain shape is taken - one table and an optional WHERE; the engine locks each row as it is fetched, where this takes every row the condition selects.
- `GDSCODE`, `SQLCODE` and `SQLSTATE` in a compiled PSQL body: the stored BLR and the result are the engine's byte for byte.
- `INSERT .. SELECT GEN_ID(..) .. ROWS n` draws one value per row inserted, and a `CAST(? AS T)` item is typed by its CAST.
- core_5555, core_3736 and core_1606 pass.

## v0.5.24 — 2026-12-22

EXECUTE STATEMENT .. ON EXTERNAL that recurses, in the caller's kind of transaction;
INSERT .. SELECT with parameters; procedure calls checked at CREATE; 21 of the 25 upstream tests that use ON EXTERNAL. The full sweep: 644 gates, 30,878 checks the same as the engine.
The upstream suite: 1175 of 2893.

## 2026-12-22 — ON EXTERNAL calls that recurse, procedures checked when created (`crates/wire`, `crates/dsql`, `crates/ods`)

**Converted:**
- `EXECUTE STATEMENT` whose text is an `EXECUTE BLOCK` (without RETURNS) runs it as a block; every such text was refused. An external attachment carries `isc_dpb_ext_call_depth`, and one 50 calls deep refuses a further ON EXTERNAL call with the engine's "Too many recursion levels of EXECUTE STATEMENT" - which is what ends core_2731's block that runs itself again through the data source.
- The external transaction starts as the caller's does, as the engine's `generateTPB`: its isolation, read or write access, wait mode and lock timeout. It was always a waiting snapshot.
- `EXECUTE STATEMENT (<value>) (<inputs>)` takes any value as its text in a stored body, not only a literal, and `WITH AUTONOMOUS TRANSACTION` compiles beside `ON EXTERNAL .. AS USER ..`; the stored BLR is the engine's byte for byte.
- `INSERT INTO T (..) SELECT ?, X FROM ..`: a bare `?` item takes its target column's type, as the engine describes it, and the statement runs with the bound values.
- A procedure that calls another with too many inputs, a missing input without a default, or a different count of outputs is refused at CREATE / ALTER with the engine's error; a parameter that another routine uses cannot be dropped. A bare procedure name in FROM is a call with no inputs.
- A read-only database takes writes to an ON COMMIT DELETE ROWS temporary table.
- 25 upstream tests that use `ON EXTERNAL`: 21 pass, from 16.

**Fixed:**
- `CREATE ROLE`, `GRANT`, `REVOKE` and `DROP ROLE` keep a quoted role name whole, its spaces included (`"FOR CVC"`).
- A value of character set NONE stored into a UNICODE_FSS variable was "Malformed string": UNICODE_FSS is UTF-8 and is now read as UTF8 is.
- An external call no longer times out after 10 seconds; the engine sets no limit on one.
- The upstream baseline had a stray `::` line, which the upstream workflow reported as a regression (v0.5.23's only one).

## v0.5.23 — 2026-12-22

EXECUTE STATEMENT .. ON EXTERNAL: an attachment of its own over the wire, in the caller's
character set, ending with the caller's transaction; 16 of the 25 upstream tests that use it. The full sweep: 644 gates, 30,879 checks the same as the engine.
The upstream suite: 1166 of 2894.

## 2026-12-21 — EXECUTE STATEMENT .. ON EXTERNAL (`crates/wire`)

**Converted:**
- `EXECUTE STATEMENT .. ON EXTERNAL [DATA SOURCE] .. AS USER .. PASSWORD .. ROLE`: the server opens an attachment of its own over the wire (`crates/wire/src/extconn.rs`), in the caller's connection character set, and keeps it per user, role and data source for the session. Its transaction ends with the caller's, by op_commit / op_rollback or a DSQL COMMIT / ROLLBACK; WITH AUTONOMOUS TRANSACTION commits each statement at once. Errors carry the engine's wrapper: the stage (`attach`, `isc_dsql_prepare`, `isc_dsql_execute2`, `isc_dsql_fetch`, ..), the remote status as text, the statement and the data source. Blobs are read back; named parameters, user, password and role are taken as the engine takes them (trimmed both ends). 25 upstream tests that use it: 16 pass, from 5.
- `TYPE OF COLUMN` on a MON$ or SEC$ relation, in a declaration and in an EXECUTE BLOCK's RETURNS.
- `SELECT .. WITH LOCK` checks UPDATE on the relation it locks, as the engine does; inside PSQL its lock clauses are taken as in DSQL.

**Fixed:**
- A bare `:name` in a DSQL statement is a column the engine does not know (-206), not a generic refusal.
- An all-ASCII EXECUTE BLOCK may return an explicit character set over a NONE attachment.
- A PSQL UPDATE whose value the store parser does not read (`SET Y = -Y`) runs as written; it refused the whole body.
- The user-management messages (GSEC) are in the message table, so an external error shows their text.

## v0.5.22 — 2026-12-21

Raw page reads, global mappings, a service backup that attaches as its user and fires ON CONNECT,
gbak -se by a non-administrator; syspriv 16 of 21. The full sweep: 644 gates, 30,879 checks the same as the engine.
The upstream suite: 1144 of 2893.

## 2026-12-21 — raw page reads, global mappings, a backup's own attachment (`crates/wire`)

**Converted:**
- `fb_info_page_contents` (database info item 113): a page's raw bytes, for a holder of READ_RAW_PAGES; otherwise the engine's `isc_info_error` with isc_adm_task_denied.
- `CREATE | ALTER | CREATE OR ALTER | DROP GLOBAL MAPPING`, read back by SEC$GLOBAL_AUTH_MAPPING. The server process keeps them, as it keeps its users. Only SYSDBA or a security administrator may change one. The engine's two-line failure vectors are kept; a holder of CHANGE_MAPPING_RULES in the database alone is refused.
- `CREATE OR ALTER MAPPING` for a local mapping. A mapping's unquoted names are upper-cased, as the engine keeps them.
- A service backup attaches as its user and the service attach's role, as gbak does: the database's ON CONNECT and ON DISCONNECT run (unless isc_spb_bkp_no_triggers is set), and MON$ATTACHMENTS lists the attachment while they do.

**Fixed:**
- `gbak -se` sends its database in the command line, not the start SPB. A non-administrator's backup was refused with USE_GBAK_UTILITY missing, because the privilege check found no database to ask.
- RDB$ROLE_IN_USE read a DEFAULT role as not in use inside ON CONNECT, which runs before any statement primed the session's roles.

**QA:**
- `qa/upstream-qa.sh` sends a tool's `-se localhost:service_mgr` (25 tests) to the server under test; it went to the engine on the default port.
- `qa/svc-stats.sh` drops the engine's isc_info_svc_timeout marker, which ended its answer once in CI.

## v0.5.21 — 2026-12-21

The services' system privileges, GRANTED BY, GRANT .. ON SCHEMA, ALTER EXTERNAL CONNECTIONS POOL,
ALTER CHARACTER SET, the SQL dialect property; syspriv 13 of 21. The full sweep: 644 gates, 30,879 checks the same as the engine.
The upstream suite: 1139 of 2893.

## 2026-12-21 — granted DDL rights in a schema, GRANTED BY, the services' privileges (`crates/wire`, `crates/ods`, `crates/dsql`)

- **Converted** `GRANT <ddl right> ON SCHEMA <s>`, which was refused: the row's RDB$RELATION_SCHEMA_NAME and the
  `SQL$D<type><schema>` class are that schema's, and a duplicate check, REVOKE and REVOKE ALL match that schema's
  row alone (measured: `ON SCHEMA SYSTEM` beside the PUBLIC row, both listed).
- **Converted** `GRANT | REVOKE .. GRANTED BY | AS [USER] <name>`: only a holder of USE_GRANTED_BY_CLAUSE may name a
  grantor, itself included (`GRANT failed / Only SYSDBA or user with privilege USE_GRANTED_BY_CLAUSE can use GRANTED
  BY clause`); the grant-option check stays the session user's; the name is stored unchecked; a REVOKE takes the
  named grantor's rows.
- **Fixed** a GRANT or REVOKE on a missing table, procedure or function answered a bare `Dynamic SQL Error`; it is
  the engine's `GRANT failed / Table "PUBLIC"."T" does not exist` (and the procedure's and function's).
- **Converted** `ALTER CHARACTER SET <cs> SET DEFAULT COLLATION <coll>` with the engine's unknown-set (2C000) and
  foreign-collation (22021) errors; `ALTER DOMAIN` with several clauses (`TYPE .. SET DEFAULT .. SET NOT NULL ADD
  CHECK ..`), run in turn as one statement; `-9223372036854775808` in a PSQL routine.
- **Converted** `ALTER EXTERNAL CONNECTIONS POOL SET SIZE | SET LIFETIME | CLEAR ALL | CLEAR OLDEST`: the process's
  settings, set at once (a rollback keeps them), read back by RDB$GET_CONTEXT, with the engine's range errors;
  the statement needs MODIFY_EXT_CONN_POOL, not ALTER DATABASE.
- **Converted** the services' system privileges: an action's are asked in the database it names, for its user
  with the role of the service attach - gbak USE_GBAK_UTILITY, gstat USE_GSTAT_UTILITY and IGNORE_DB_TRIGGERS,
  gfix USE_GFIX_UTILITY and IGNORE_DB_TRIGGERS plus CHANGE_HEADER_SETTINGS or CHANGE_SHUTDOWN_MODE as the property
  needs, nbackup USE_NBACKUP_UTILITY (they were refused for every non-administrator). `ALTER DATABASE BEGIN | END
  BACKUP` alone needs only USE_NBACKUP_UTILITY.
- **Converted** the service property `set_sql_dialect 1 | 3`; **Fixed** MON$SQL_DIALECT, which said 3 for every
  database, reads the header.
- **Fixed** CREATE PACKAGE BODY of a missing package by a user without the right said *not found*; it is *No
  permission for CREATE PACKAGE operation*, as the engine checks first.
- Upstream: the syspriv tests went from 8 to 13 of 21 (test_grant_revoke_any_ddl_right,
  test_use_granted_by_clause, test_modify_ext_conn_pool, test_use_nbackup_utility, test_change_header_settings).

## 2026-12-21 — a role's system privileges (`crates/wire/src/server.rs`, `crates/ods`)

- `CREATE ROLE <r> SET SYSTEM PRIVILEGES TO <p>, ..`, `ALTER ROLE <r> SET SYSTEM PRIVILEGES TO ..` and
  `ALTER ROLE <r> DROP SYSTEM PRIVILEGES`, which were refused: RDB$ROLES.RDB$SYSTEM_PRIVILEGES holds the
  engine's eight bytes (privilege n is bit n % 8 of byte n / 8, numbered as RDB$TYPES numbers them;
  measured `C000000000000000` for TRACE_ANY_ATTACHMENT and MONITOR_ANY_ATTACHMENT, `0010000000000000`
  for USE_GSTAT_UTILITY, zeros after a DROP), and an unknown name fails as the engine's does
  (`ALTER ROLE R1 failed / System privilege NO_SUCH_PRIV does not exist`, 0A000). What the bits
  ALLOW is not enforced yet. Upstream: test_trace_any_attachment and test_access_shutdown_database pass
  (2 of the 21 syspriv tests; none did).

## 2026-12-21 — RDB$ROLE_IN_USE, RDB$SYSTEM_PRIVILEGE and REVOKE DEFAULT (`crates/wire/src/server.rs`, `crates/ods`, `crates/dsql`)

- `RDB$ROLE_IN_USE(<name>)` and `RDB$SYSTEM_PRIVILEGE(<privilege>)`, which were refused, in a query and in a
  view: the session's roles in use are its role, the roles granted to it by DEFAULT and what they bring
  (scl.epp `findGrantedRoles`), and one above the checks has RDB$ADMIN in use and every privilege (measured:
  SYSDBA's `RDB$ROLE_IN_USE('RDB$ADMIN')` is TRUE, other roles FALSE). The privilege keyword is its number,
  as parse.y's `MAKE_system_privilege` makes it; a view stores it as a blr_long literal where the engine
  stores a blr_short.
- A view whose expression column names a column bare over two tables (`UPPER(MON$DATABASE_NAME)` over
  MON$DATABASE cross-joined to RDB$ROLES), which was refused: the column BLR is compiled with the
  catalog, as the UNION path already was, and stores the engine's bytes (measured).
- isc_dpb_no_db_triggers, which was ignored: the attachment fires no database trigger, and asks for
  the IGNORE_DB_TRIGGERS system privilege first - without it the attach is refused with the engine's
  `Unable to perform operation / System privilege IGNORE_DB_TRIGGERS is missing` (jrd.cpp
  `validateAccess`).
- CREATE DATABASE by a user the security store marks ADMIN (`ALTER USER .. GRANT ADMIN ROLE`), which was
  refused: such a user's trusted role is RDB$ADMIN, whose create is assumed (DbCreators.cpp).
- MON$AUTH_METHOD, which was NULL: the plugin the handshake settled on - `Srp256`, as the engine's default
  AuthServer gives isql and the Python driver alike (measured), or `Legacy_Auth`. Upstream
  test_create_database expects `Srp` and fails on the engine here the same way.
- A DDL statement that fails inside PSQL's EXECUTE STATEMENT raises the status the client would have been
  answered, so WHEN catches it (`WHEN ANY` round `EXECUTE STATEMENT 'DROP ROLE <none>'`, which escaped as
  a bare Dynamic SQL Error); the reply builder writes into a sink, the stream or a capture.
- `DROP ROLE` of a role that does not exist: `unsuccessful metadata update / DROP ROLE R failed / Role R
  not found` (measured), where it was a bare Dynamic SQL Error.
- `REVOKE DEFAULT <role> FROM USER <u>`, which was refused, takes the DEFAULT away and leaves the grant:
  RDB$USER_PRIVILEGES.RDB$FIELD_NAME 'D' becomes NULL (measured).

## 2026-12-21 — isql's AUTOTERM probe is not traced (`crates/wire/src/server.rs`)

- A text isql sends with PREPARE_REQUIRE_SEMICOLON that ends before its `;` fails with "Unexpected end of
  command", which only asks isql for more; the engine traces neither that FAILED PREPARE_STATEMENT nor its
  ERROR AT (dsql.cpp `avoidTrace`, jrd.cpp's filter), and now neither does this server. Upstream: gh_8409
  passes.

## v0.5.19 — 2026-12-21

The trace's prepare and free records, statement parameters and plans; an explained plan for a plain
aggregate; fcsvc reads past a TIMEOUT. The full sweep: 644 gates, 30,879 checks the same as the engine.
The upstream suite: 1118 of 2893.

## 2026-12-21 — the trace's prepare and free records (`qa/serve-real-trace.sh`)

- PREPARE_STATEMENT with its milliseconds (FAILED PREPARE_STATEMENT before the ERROR AT JStatement::prepare),
  FREE_STATEMENT for a drop and CLOSE_CURSOR for a close - of a statement that prepared; one that failed
  is not the log's - and an EXECUTE IMMEDIATE's own prepare and free around its run. A statement's id is
  new at each prepare and kept for its runs; the type the prepare's describe answers decides whether it has
  one. The script the engine logs and this server's are the same record for record; the gate now turns
  prepare and free on (295 lines the same). Upstream: test_883200d1 passes.
- A statement's parameters, as `appendParams` prints them: `param<i> = <type>, "<value>"` for each, the
  type the client's message declares (`integer(*, -2)` for a NUMERIC(9,2), `char(6)` for a text the driver
  sends, `blob` with its id), the value as the engine writes it (`%.15g` / `%.7g`, a date's and a time's
  fields, `<true>`, `<NULL>`, a NONE text's high bytes as `?`), a string cut at `max_arg_length` with `...`,
  past `max_arg_count` the skipped count; in a statement's start and in the finish of one without a cursor.
  The gate runs a python driver for them when there is one (`FCPY`): 546 lines the same.
- Plans in the records (`print_plan`, `explain_plan`): a statement's plan under a rule of `^` after its
  text, in each of its records, as `register_sql_statement` keeps it. Two plans the server described as
  nothing now read as the engine's: a plain aggregate's EXPLAINED plan (`Select Expression`, `-> Aggregate`,
  the scan's own lines one level deeper; measured over five scans), and a parameterised filter over a table
  with no index, which is NATURAL whatever the values (a SELECT's, an UPDATE's). The gate prints plans: 624
  lines the same; the 41 plan gates unchanged.
- `fcsvc` read a service's output short when the engine, under load, answered a poll with an empty line
  and the TIMEOUT marker while its action was still writing (`battery-svc-stats` red in two nightlies):
  the decoder reads TIMEOUT as the bare marker it is, and such a reply is not the end. Binary and OCTETS
  parameters print as hex, as `descToUTF8` writes them.

## v0.5.18 — 2026-12-21

The trace service: sessions, their live log and the engine's records; Forced Writes synced once per
level; three gates restored that later gates had overwritten. The full sweep: 644 gates, 30,877 checks the same as the engine. (The trace gate, red in the sweep under load because the
engine drops unread log text at a stop, now waits for the whole log: 5 of 5 rerun alone.)
The upstream suite: 1115 of 2893.

## 2026-12-21 — the trace service (`crates/wire/src/trace.rs`, `qa/serve-real-trace.sh`, new)

- `isc_action_svc_trace_start` was refused at its SPB, so every upstream test that traces failed at its start.
  The five trace actions now answer as TraceService.cpp does (started / stopped / paused / resumed / not found,
  the -LIST entry, the owner-or-administrator rule), and a session's log streams to the service that started
  it: line by line under `isc_info_svc_timeout` (the driver's `readline_timed`) or to EOF (fbtracemgr). The
  config reader is TraceConfiguration.cpp's, its errors written into the log for the database that matches.
  The records are TracePluginImpl's, byte for byte: TRACE_INIT / FINI, attach / create / detach / drop,
  transactions (`TRA_n`, isolation, wait, access), statements (`Statement N:` only where the engine has a
  request, the dashes, the text, `N records fetched`, the elapsed time) and ERROR AT <call> with the
  engine's message texts - generated from its message headers into `msgtext.rs` (`qa/gen-msgtext.py`).
  Upstream: 15 of the 73 trace tests pass, from none; the gate compares fbtracemgr's whole session on
  both servers (182 lines the same).

## 2026-12-21 — the aggregate / window planner gate restored (`qa/serve-real-aggwindow.sh`)

- The plan-line commit of v0.5.17 called `qa/serve-real-aggplan.sh` a new gate, but a gate of that name already
  existed: the aggregate / window planner's shapes (windows over groups, joins, views and limits, delivery order,
  the frame grammar, the GROUP BY alias law), 338 checks with a floor of 338. The new file replaced it, the
  sweep's count of matching checks fell although a gate had been added, and neither the commit nor this file said
  so. The old script is back unchanged as `qa/serve-real-aggwindow.sh` (its fixture files renamed to match):
  338 of 338. `serve-real-aggplan.sh` stays the plan-line gate (36 cases).
- The same check over every gate's history (a commit that deleted most of an existing gate) found two more, both
  from 2026-08-22: `53abac5` wrote the dynamic EXECUTE STATEMENT operand gate over `serve-real-execstmt.sh` (the
  contract around a dynamic statement: ROW_COUNT, its transaction, its errors), and `d320f55` wrote the selectable
  EXECUTE BLOCK gate over `serve-real-execblock.sh` (a block writes, rolls back, fails with the engine's error).
  Both are back as `qa/serve-real-execstmtrules.sh` (33 checks) and `qa/serve-real-execblockrun.sh` (13). Three of
  their cells asserted that fc REFUSED a form it serves now - the parameter head of EXECUTE STATEMENT, text into a
  numeric output, EXECUTE BLOCK RETURNS - and are compared with the engine instead: the same answers.

## 2026-12-21 — Forced Writes syncs once per level, not per page (`crates/cch`, `qa/serve-real-asyncwrite.sh`)

- A flush under Forced Writes opened the file O_DSYNC, a sync per page: a sweep's 28,740 pages took 87 s, holding
  the database while an attachment's ON CONNECT trigger waited (core_4135). The careful order's rules are between
  page TYPES, so its pages fall into LEVELS that wait for none of their own (`fire_crab_cch::write_levels`): each
  level is written and synced once - the grown tail first, the TIP's level (the commit) last, before the commit
  answers. Every state a crash can leave is one the per-page order could leave. That sweep: 7.3 s and 4 syncs;
  an ordinary commit three to five syncs, whatever it wrote.

## v0.5.17 — 2026-12-21

Plan lines for aggregates over one table; an unaliased UNLIST, a view naming a column twice and a
qualified star over a LATERAL side answered as the engine does. The full sweep: 640 gates, 30,486 checks the same as the engine.
The upstream suite: 1104 of 2893.

## 2026-12-21 — the plan line of a grouped aggregate, of several, of an expression over them (`qa/serve-real-aggplan.sh`, new)

- `SELECT COUNT(*) FROM T GROUP BY S` (HAVING alike), `MIN(N), COUNT(*)`, `COUNT(*) + 1`, `MAX(ID) + 1`, a lone
  `MIN` / `MAX` under a WHERE (Fixed): no PLAN line where the engine prints one. Measured on 2182 over two rows
  and over 20,000: the scan the WHERE implies; a GROUP BY sorts it (`PLAN SORT ("PUBLIC"."T" NATURAL)`); a lone
  MIN / MAX keeps its index walk only with no WHERE, under one that reads NATURAL it is NATURAL. Where the engine
  weighs by the data - a grouped column leading an index (ORDER over 20,000 rows, SORT over two), a lone MIN / MAX
  under an indexed WHERE with an index on its column, ORDER BY - this server still prints no line. 36 cases.

## 2026-12-21 — a view naming a column twice (`qa/serve-real-viewdupcol.sh`, new)

- `CREATE VIEW V AS SELECT A, B, A FROM T`, `(X, X)`, `T.A, U.A`, `B AS A`, `X.*, U.B` over a derived table (Fixed):
  the engine's second RDB$RELATION_FIELDS row violates RDB$INDEX_72 at execute - 23000, under the statement's
  own verb (CREATE, RECREATE, CREATE OR ALTER VIEW), key value and all - and nothing is written. This server
  answered a bare "Dynamic SQL Error" (42000). 12 cases.

## 2026-12-21 — a qualified star over a LATERAL side (`qa/serve-real-unlistform.sh`)

- `SELECT U.* FROM T CROSS JOIN UNLIST(T.S, ',') U`, `.. LATERAL (SELECT ..) U`, `T.*` beside it, under LEFT JOIN
  LATERAL (Converted): refused, the join parser not reading a LATERAL FROM; written out now as a bare `*` over the
  same FROM reads the side (the base's columns first). Six cases added to the gate, 48 in all.

## 2026-12-21 — UNLIST without an alias (`qa/serve-real-unlistform.sh`)

- `SELECT * FROM UNLIST('a;b', ';')` with no alias (Fixed): the engine does not read the call as a table at all - it
  answers -204 Procedure unknown "UNLIST", at the word, whatever the arguments (measured on 2182: a literal, a CAST,
  a function, a subquery, a concatenation; after FROM, a comma or JOIN). This server answered its rows. Eleven
  cases added to the gate, 42 in all.

## 2026-12-21 — the plan line of an aggregate over one table

- `SET PLAN ON` over an aggregate of one table (Converted): `SELECT COUNT(*) ..`, `SUM`, `AVG`, `COUNT(DISTINCT ..)`
  printed no plan, the aggregate being worked out at prepare. The line is now the scan its WHERE implies, as the
  engine prints it (`PLAN ("PUBLIC"."T" NATURAL)`, `.. INDEX ("PUBLIC"."RDB$PRIMARY1")`, an alias alone), and a lone
  `MIN(c)` / `MAX(c)` with no WHERE walks the index whose first segment is `c` in its direction (`.. ORDER
  "PUBLIC"."T_ND"`), NATURAL without one. Measured on 2182: 16 of 20 shapes; MIN / MAX with a WHERE or beside
  other aggregates, GROUP BY and an expression around an aggregate still print nothing. Upstream: core_1215.

## v0.5.16 — 2026-12-21

A large flush without the graph: a sweep over wide indexes no longer takes minutes and gigabytes to
order its writes. The full sweep: 639 gates, 30,760 checks the same as the engine. One gate had news: `battery-svc-stats` again, the engine refusing its statistics service once under load and
writing its header once more after answering; the gate now reads both servers again once the file is quiet
(`qa/svc-stats.sh`), clean under a parallel load.
The upstream suite: 1101 of 2893.

## 2026-12-21 — a large flush without the graph (`crates/cch`)

- The careful write order of a large flush (Fixed): the order every commit's pages go to disk in was worked out
  by joining every changed page of one type to every changed page of another (each pointer page to each data page,
  each B-tree page to each data page) and searching up to 1,000 steps before each join. A sweep that changed
  ~30,000 pages (core_4135's workload: six wide indexes over 10,000 deleted rows) spent 68 s and ~1.6 GB there,
  and the memory stayed with the server; in the v0.5.15 upstream run it took fcwire past the suite's 6 GB limit.
  The order is now read off the page types (header first, blobs, data, then B-tree, PIP and pointer pages, roots,
  the TIP last), the same recursive drain without the graph: that sweep's flush takes 0.07 s and peaks at 488 MB
  (717 MB with Forced Writes, whose synchronous page writes are the rest). The two orders are the same wherever
  the search budget never ran out (400 random flushes); past it, the old graph could write the TIP before pages
  joined to it later, and now cannot.

## v0.5.15 — 2026-12-21

Views over a derived table: alone, joined, without an alias, under an aggregate. The full sweep: 639 gates,
30,760 checks the same as the engine. One gate had news: `battery-svc-stats`, where the engine refused its statistics service once under load and
the retry raised the header's generation; it was clean twice in a row run alone.
The upstream suite: 1103 of 2893.

## 2026-12-21 — views over a derived table (`qa/serve-real-derivedview.sh`)

- `CREATE VIEW V AS SELECT .. FROM (SELECT ..) X` (Converted): the derived table is folded into the view's own
  record source, as the engine stores it. RDB$VIEW_BLR is the dsql crate's, the RDB$VIEW_RELATIONS rows are read off
  that BLR (a derived table's tables named down its chain of aliases, `"X" "PUBLIC"."T"`; a UNION inside takes a
  context that no row records), and every column a derived table yields is an expression column with computed BLR,
  even a plain `X.A`; a stored table's column beside it keeps its base field. The gate makes twenty-eight views on the
  engine and on fcwire, then has the engine read both files: catalog rows, BLR and the rows each view answers are
  the same. Covered: a derived table alone, joined to a table, with a join, a UNION, GROUP BY, FIRST, DISTINCT or a
  WHERE inside, over RDB$DATABASE, with expressions, with a column list, two derived tables side by side, a
  derived table joined (or LEFT JOINed) to a table or another derived table, and a bare `*` over all of them, written
  out item by item. They were all refused.
- A derived table without an alias in a view (Converted): its tables named for themselves (`"PUBLIC"."T"`, or the
  inner alias alone, `"TT"`), as upstream scripts write it (`SELECT MAX(I) FROM (SELECT GEN_ID(..) I FROM ..)`).
  A qualified column over it still refuses, as the engine has no name for it to resolve.
- An aggregate over a derived table in a view (Converted): the aggregate's rse with the derived stream inside,
  GROUP BY and HAVING included.
- Still refused: a derived table inside a derived table.

## v0.5.14 — 2026-12-21

A generator drawn over a join, the table-filling INSERT of the upstream suite, a star beside GROUP BY, a
derived table right after FROM, and IN UNLIST. The full sweep: 638 gates, 30,733 checks the same as the engine.
The upstream suite: 1103 of 2893.

## 2026-12-21 — three spellings the engine reads (`qa/serve-real-unlistform.sh`)

- `*` and `T.*` beside a GROUP BY (Converted): expanded into the columns they stand for, as the engine does when it
  parses, so `SELECT * FROM T GROUP BY 1` and `SELECT U.* FROM UNLIST(..) AS U(X) GROUP BY 1` answer their groups.
  They were refused over every table.
- A derived table straight after FROM or JOIN (Fixed): `FROM(SELECT ..) W`, with no space, was refused, as the
  name bound in its place ran into the keyword (`FROMW`). Upstream scripts write it this way.
- `<value> [NOT] IN UNLIST(..)` (Converted): the short form, its items of the value's type unless a RETURNING says
  otherwise, with the engine's 22018 and 22001 for an item that does not convert or does not fit.

## 2026-12-21 — a generator drawn over a join (`qa/serve-real-joindraw.sh`)

- GEN_ID and NEXT VALUE FOR over a join (Converted): `SELECT GEN_ID(G, 1) FROM A, B ROWS 3`, and the same list as
  an INSERT's source, draw once for each row read, as the engine does; FIRST, SKIP and ROWS draw for the rows they
  keep. One drawing item, with no ORDER BY, grouping or DISTINCT, and not inside a derived table or a view: the
  engine draws there in other counts (twice a row under DISTINCT, for every row before an ORDER BY, not at all
  for a column `COUNT(*)` does not read), which stay refused.
- An INSERT whose source names one table twice without aliases (Converted): `INSERT INTO T SELECT .. FROM
  RDB$TYPES, RDB$TYPES ROWS 1000`, the upstream suite's way to fill a table, was refused where the same SELECT
  answered.

## v0.5.13 — 2026-12-20

Triggers and stored functions; three wrong answers about triggers fixed. The full sweep: 636 gates, 30,687
checks the same as the engine.One gate had news: `trigloop` read its log table without an ORDER BY after a DELETE, and the engine reused freed
space in another order under load; it was clean twice in a row run alone. The upstream suite: 1094 of 2893.

## 2026-12-20 — triggers and stored functions (`qa/serve-real-trigfn.sh`)

- Database and DDL triggers (Fixed): whether a file had any was read once, at the attach, so a trigger created
  later - in the same session or by another connection - did not fire until the next attach. It is read again
  whenever a definition changes.
- ON TRANSACTION START / COMMIT / ROLLBACK (Fixed): they fired only for the protocol's own start and commit, not
  for `SET TRANSACTION` and `COMMIT` sent as statements, which is how isql does it; isql counted half the firings
  the engine does. A START trigger that raises rolls its transaction back.
- Trigger variables (Fixed): one typed `TYPE OF COLUMN` or by a domain was not converted to that type
  (a NUMERIC(9,2) held 1.005 where the engine holds 1.01) and its domain's CHECK was not checked; now both are,
  with the engine's 22003 / 22001 errors. Only a trigger the engine created could reach this; fire-crab refused
  to create one.
- In triggers (Converted): IN AUTONOMOUS TRANSACTION in a table's trigger (it was accepted and every write that
  fired it refused), CURRENT_TRANSACTION (the transaction is numbered before a statement that may run a body
  naming it), OLD of an INSERT and NEW of a DELETE as NULL, `RDB$SET_CONTEXT(..);` as a statement, and a
  stored function's call, in values and conditions.
- Stored functions (Converted): `INSERT .. VALUES` and `INSERT .. SELECT` call them (a VALUES list is planned as
  the one row of a SELECT; more than one row takes pure functions only), also in bodies and with RETURNING; a
  function's body may `RETURN NEXT VALUE FOR` and `INSERT INTO T VALUES (..)` without a column list; a body's
  condition calls one.
- A subquery as a condition by itself (Converted): `WHERE (SELECT B FROM T ..)` over a BOOLEAN.

## v0.5.12 — 2026-12-20

RAND() and GEN_UUID() over a table, and expressions over the aggregates of a derived table or a join. The full
sweep: 635 gates, 30,638 checks the same as the engine. Four gates had news in it, none of it a wrong answer: `widenum`
recorded as refused what now answers, and in `key`, `slottype` and `battery-svc-stats` the fault was the test's client.
All four were clean in reruns. The upstream suite: 1091 of 2893.

- Test clients (Fixed): `dbtrigger` waits for its detach, since it read a sequence before the ON DISCONNECT trigger
  that draws from it had run, once, in CI. `key` no longer sends a CREATE again when its client printed nothing, and
  `slottype` reports how such a client ended; why one prints nothing is not known. `svc-stats` reads fire-crab's
  text again when the engine had to be asked again.

## 2026-12-20 — RAND() and GEN_UUID() over a table (`qa/serve-real-random.sh`)

- `RAND()` and `GEN_UUID([4 | 7])` in a statement over a table (Converted): a value for each row and each call, in a
  select list, a derived table, a view, INSERT .. SELECT, UPDATE, MERGE, a condition, ORDER BY, an aggregate. Only a
  SELECT of no table had them. `WHERE RAND() BETWEEN A AND B` draws for each bound, as the engine does.
- What the engine draws more than once (Guarded): a column of them referred to twice outside its derived table or
  view is two values there, so `WHERE X < 0.5` tests another than the one selected, and a GROUP BY over one splits
  four values into hundreds of groups. A row is made once here: refused. An IN list or `MAXVALUE` of one, which the
  engine draws once and this server's rewriting would copy, too.

## 2026-12-20 — Expressions over aggregates of a derived table or a join (`qa/serve-real-aggtyped.sh`)

- `SELECT MAX(X) + 1 FROM (SELECT ..)`, `IIF(COUNT(*) > 1, ..)` over a join, a view or a CTE (Converted): without a
  GROUP BY, only an aggregate standing alone made these an aggregate query; with one, or over a table, they answered.
- A subquery's date, time, timestamp, double, float or DECFLOAT as a value in a select list (Converted):
  `SELECT (SELECT MAX(D) FROM T) FROM U`. Integers, numerics and texts had it.

## v0.5.11 — 2026-12-20

MIN and MAX of any expression inside a larger one, and the clock as an argument. The full sweep:
634 gates, 30,606 checks the same as the engine. Three gates were red in it by their own
fault - a clock set back (`requestclock`), a fixed pause (`settransaction`), most likely a statement sent twice (`domain`) - and are
corrected, each clean in three reruns. The upstream suite: 1076 of 2893.

## 2026-12-20 — Aggregates of expressions inside larger ones (`qa/serve-real-aggtyped.sh`)

- `MAX(UPPER(N)) || '!'`, `MAX(A + 1) - MIN(A)`, `MIN(F * 2) * 3` (Converted): a MIN or a MAX of an expression, used
  within an expression or in HAVING, was typed for integers and exact numerics alone. Now for a text, a double, a
  float, a boolean, a date and a time, zoned or not. `HAVING MAX(<any>) IS NULL` too, and a
  boolean one as a condition: `HAVING MAX(B)`, `IIF(MAX(ID > 5), ..)`.
- An aggregate over a context word (Converted): `MAX(CURRENT_DATE)`, `COUNT(CURRENT_TIMESTAMP)`, `MAX(USER)`, which
  the engine pads to 63 characters. The word was read as a column's name.
- `CURRENT_USER` and `CURRENT_ROLE` are described NOT NULL, and `USER || 'x'` by its own width and UTF8 (Fixed); the
  second was announced as 32765 bytes of NONE.
- The `preparedagain` gate compares stored instants as a set: a system clock that steps back made a later one the
  smaller, on either server.

## 2026-12-20 — The clock and dates as a procedure's arguments (`qa/serve-real-bodyclock.sh`)

- A clock keyword as an argument (Converted): `SELECT .. FROM P(CURRENT_TIMESTAMP)` and `EXECUTE PROCEDURE
  P(LOCALTIMESTAMP)`, read again at each execution of a prepared statement (`preparedagain`).
- A date, a time, a timestamp or a boolean into a text parameter (Converted) is its text, and the engine's
  22001 where it is longer than the parameter.

## v0.5.10 — 2026-12-20

The clock keywords in triggers and routines, and parameters with a time zone. The full sweep:
633 gates, 30,585 checks the same as the engine. The upstream suite: 1074 of 2893.

## 2026-12-20 — The clock in a body, and types with a time zone (`qa/serve-real-bodyclock.sh`)

- THE CLOCK KEYWORDS IN A BODY (Converted): `NEW.C = CURRENT_TIMESTAMP` in a trigger, the same into a variable, an
  output or a RETURN, compared or computed with, beside a sequence too. The trigger was created and each write to
  its table then refused, or the CREATE was. The executor runs the seven clock verbs (blr 160-162, 168, 169, 214,
  215), and the compiler writes the last four: `LOCALTIME`, `LOCALTIMESTAMP` and any precision, `CURRENT_TIME(3)`.
  The stored BLR is the engine's.
- `LOCALTIME(n)` and `LOCALTIMESTAMP(n)` in a statement, and the clock keywords as columns of a view (Converted).
- `TIMESTAMP WITH TIME ZONE` and `TIME WITH TIME ZONE` (Converted) as a parameter or a result of a procedure or a
  function, as a domain's type and as a view's computed column. A function of them was "Function unknown".

## v0.5.9 — 2026-12-20

A fix for prepared statements, which could store or answer the time of their prepare. The full sweep:
632 gates, 30,566 checks the same as the engine; `concurrency` was red in it once, where the engine's own wait was
963 ms, and clean in three reruns. The upstream suite: 1071 of 2893.

## 2026-12-20 — Prepared once, executed again (`qa/serve-real-preparedagain.sh`)

- A FROZEN CLOCK (Fixed): a statement prepared once and executed many times used the time of the PREPARE in each
  execution, with no error: `INSERT .. VALUES (CURRENT_TIMESTAMP)` stored one instant in every row, and an
  `UPDATE`, a view or a `WHERE` the same. So did a folded subquery in a write: `UPDATE .. SET X = (SELECT MAX(..)
  ..)` stored the first maximum. v0.5.8 and before have this. Such a plan is built again for each execution,
  unless it read rows alone and nothing has changed. Each message of a batch is an execution too.

## 2026-12-20 — One request, one instant (`qa/serve-real-requestclock.sh`)

- `CURRENT_TIMESTAMP` and its kin are one instant within a statement and the routines it calls (Fixed), as on
  the engine; two of them could differ by a millisecond or more. `CAST('now' AS ..)` is the clock itself, and
  `EXECUTE STATEMENT` a request with an instant of its own. Found by the `tzarith` gate.

## v0.5.8 — 2026-12-20

Views over a UNION, and a wrong answer from stored bodies that read a view. The full sweep: 630 gates,
30,505 checks the same as the engine; `tzarith` was red in it once, by a millisecond between two readings of the
clock, and clean in three reruns. The upstream suite: 1069 of 2893.

## 2026-12-20 — Views and virtual relations read by a stored body (`qa/serve-real-bodyviews.sh`)

- A VIEW READ AS EMPTY (Fixed): a procedure or a function stored by the ENGINE that reads a view answered no
  rows, with no error: `SELECT COUNT(*) FROM V INTO :N` gave 0. So did one over `RDB$TIME_ZONES`,
  `RDB$CONFIG`, `RDB$KEYWORDS` or `SEC$USERS`, and a function over `MON$DATABASE`. Their BLR was run as if the
  relation were a table, and it has no pages. The executor now refuses a relation without a pointer page, and
  the source interpreter runs the body. v0.5.7 and before have this. Nine shapes of view and six virtual
  relations are compared, in procedures, functions, a trigger and a body that writes.
- `-D` over a `DOUBLE PRECISION` and an `INT128` cast to a text, in a body run from its BLR (Added).
- `MOD(D, 2)` in a stored body over a `DOUBLE PRECISION` of -2^63 raises the engine's "numeric value is out of
  range" (Fixed); it raised "Integer overflow".

## 2026-12-20 — A cancel that comes as a call ends (`qa/serve-real-pendingcancel.sh`)

- An `op_cancel` that arrives during a call which ends without taking it raises in the next call (Fixed), as
  on the engine; it was dropped. This follows the engine's source (`ATT_cancel_raise`): a race, so no gate
  compares it. One that finds the attachment idle is dropped by both: 32 orders of raise, disable and enable
  are compared.
- Upstream's `core_6458` can miss under load on either server. With Ctrl-C sent at 220 delays spread over the
  first 150 ms, isql ended with no message 64 times on the engine and 39 times here.

## 2026-12-20 — Views over a UNION (`qa/serve-real-unionview.sh`)

- `CREATE VIEW V AS SELECT .. UNION [ALL] SELECT ..` (Added), one table a branch. It was refused. The BLR,
  the rows of `RDB$VIEW_RELATIONS` (the branches are contexts 2 and up) and each column's domain are the
  engine's. A branch with a join or a subquery is still refused.

## 2026-12-20 — Computed numbers in a UNION's columns (`qa/serve-real-unionview.sh`)

- Doubles, `ABS`, `MOD`, the length functions, dates and `INT128` beside any other column in a stored body's
  `UNION` (Added); they were refused. 206 pairs of columns store the engine's bytes.
- The engine's `NUMERIC` mark (Fixed): `N / N` and `ABS(N)` beside `N` are cast though type and scale agree,
  as is an `INTEGER` beside `MOD(N, 2)`. The rows were the same, the stored BLR was not.

## 2026-12-20 — A text beside a number in a CASE (`qa/serve-real-casetypes.sh`)

- `CASE WHEN .. THEN ID ELSE 'none' END` in a stored body (Added): the branches are cast to a `VARCHAR`
  as wide as the widest of them, each type by its display width. It was refused. 105 pairs of a number,
  a moment or a boolean with a text store the engine's bytes.

## v0.5.7 — 2026-12-20

Writes in triggers and functions, and a wrong answer from products in a CASE. The full sweep: 627 gates,
30,379 checks the same as the engine; two gates that measure time (`concurrency`, `idxcost`) were red in it and
clean three times when run alone. The upstream suite: 1063 of 2893.

## 2026-12-20 — The type of a computed value in a CASE (`qa/serve-real-casetypes.sh`)

- A PRODUCT'S DECIMALS (Fixed): in a stored body, `CASE .. THEN COALESCE(N * N, 0) ELSE 0 END` over a
  `NUMERIC(9,2)` was cast to two decimals and answered 1.56 for the engine's 1.5625, with no error. A
  product and a quotient add their scales, and are `INT128` as soon as one side is a `BIGINT`. The rule was
  shared with the columns of a `UNION`. Found by comparing the stored BLR of 357 computed branches.
- COMPUTED BRANCHES of `CASE`, `IIF` and `NULLIF` (Added): arithmetic, negation, `ABS`, `MOD`, the length
  functions, `EXTRACT`, dates and `DECFLOAT`. They were refused in a stored body, so `CASE WHEN EXISTS (..)
  THEN -ID ELSE ID END` among the items of an `INSERT .. SELECT` was too.
- Text beside a number in one `CASE` is still refused.

## 2026-12-20 — Writes in a trigger's and a function's body (`qa/serve-real-trigwrites.sh`)

- A TRIGGER RUNS FROM ITS BLR (Converted) where the source interpreter does not read its body:
  `MERGE`, `UPDATE OR INSERT`, `INSERT .. SELECT` from any select, `RETURNING`, writes with
  subqueries. The statement that fired it was refused. What the body writes stands and is undone
  with that statement; an error names the trigger and its line.
- A FUNCTION THAT WRITES runs from its BLR first, as a procedure does (Converted).
- `NEW.X` and `OLD.X` beside an aggregate (`INSERT .. SELECT MAX(ID) + 1, NEW.X FROM T`), and in the
  `RETURNING` of an `UPDATE` or a `DELETE`, where they are the written record's (Added).
- `UPDATE OR INSERT .. VALUES (NEW.ID + 1, ..)` in a trigger (Added).
- `INSERT INTO T SELECT .. FROM T` in a body the BLR runs (Converted): the loop does not meet the
  rows it stores, as on the engine.
- A TRIGGER THAT WRITES THE TABLE IT FIRES FOR (Converted), and so fires itself: up to eight levels
  deep, refused beyond (the engine goes to 1000 and raises 54001).
- A subquery among the values of an INSERT in a trigger (Added): for a loop, every row's values are
  worked out before the first is stored, which is what the engine's cursor sees.
- `qa/serve-real-asyncwrite.sh` ended its server by the name `fcwire` and waited for ever under an
  `FCWIRE` called anything else (Fixed).

## v0.5.6 — 2026-12-20

Writes in stored bodies, and a wrong answer from IN lists of text. The full sweep: 625 gates,
30,277 checks the same as the engine, nothing unexpected; the upstream suite: 1059 of 2893.

## 2026-12-20 — A derived table's constant on the missing side of a join (`qa/serve-real-qshape.sh`)

- A SELECT AS A SIDE OF AN OUTER JOIN runs in the BLR executor (Converted). In `A LEFT JOIN (SELECT
  ID, 5 V FROM B) ..` the column `V` is NULL where the join found no row, and so is whatever else the
  derived table computes (a `COALESCE`, a `CASE`, a variable): the BLR names the streams such a value
  is of (`blr_derived_expr`). The first version read past them and answered 5; the full sweep caught
  it before a release had it (v0.5.5 refuses the form in the executor).

## 2026-12-20 — INSERT .. SELECT and UPDATE OR INSERT in a stored body (`qa/serve-real-psqlwrites.sh`)

- ANY SELECT AS AN `INSERT`'S SOURCE (Added): aggregates (`SELECT MAX(ID) + 1, ..`), `GROUP BY`,
  joins, `ORDER BY`, `FIRST`, `DISTINCT`, unions, windows and derived tables. It took one table
  and a `WHERE`.
- `UPDATE OR INSERT .. RETURNING .. INTO` (Added), and subqueries among its values.
- `MERGE .. USING (SELECT ..) S` (Added), unions among them.
- A COMPUTED `MATCHING` VALUE is kept in a variable and computed once for the match and the
  insert, as the engine does; the stored BLR differed from the engine's (Fixed).
- MERGE RUNS FROM ITS BLR (Converted): a target record matched twice is 21000 *Multiple source
  records cannot match the same target during MERGE*, what it inserts is not met again by its own
  loop. A procedure with a MERGE from a table was refused when it ran.
- A RECURSIVE CTE AS A SIDE OF A JOIN (Added) in a stored body.

## 2026-12-20 — The forms of a write in a stored body (`qa/serve-real-writeforms.sh`)

- `RETURNING` takes any value (Added): `RETURNING ID + X, S || '!' INTO ..`, and an UPDATE's `OLD.X`
  and `NEW.X`. It took plain columns.
- `INSERT .. SELECT .. RETURNING .. INTO` (Added): one record, or the singleton error.
- `ORDER BY .. ROWS n [TO m]` on an UPDATE or a DELETE (Added).
- `DEFAULT` as a value in an INSERT's list or an UPDATE's SET (Added).
- `UPDATE OR INSERT` WITHOUT `MATCHING` (Added): by the table's primary key, compound ones too.

## 2026-12-20 — IN lists of text (`qa/serve-real-inlist.sh`)

- WRONG ANSWER (Fixed): `C IN ('abcd', 'c')` over a `CHAR(3)` in a stored body cast `'abcd'` to
  three characters, where the engine casts the whole list to the widest of the items and the left
  side. A list now has that common type, and an item that has it already is not cast.
- A `VARCHAR` column without a character set was typed two characters too wide in what a body
  stores (Fixed): the descriptor's length counts the length word.
- `NULL`, a column, an expression or a variable among the items, an expression on the left, text
  compared with a number, and the columns of a derived table (Added).

## v0.5.5 — 2026-12-20

Wrong values from subqueries in MERGE and UPDATE, and refused statements. The full sweep: 622 gates,
30,141 checks the same as the engine, nothing unexpected; the upstream suite: 1055 of 2893.

## 2026-12-20 — views and routines over GENERATE_SERIES (`qa/serve-real-seriesview.sh`)

- A VIEW OVER `GENERATE_SERIES` (Added): stored as the engine stores it, byte for byte, and
  read by the engine from this server's file.
- PROCEDURES, FUNCTIONS AND BLOCKS OVER IT (Added), compiled and run.
- `CROSS JOIN` IN A VIEW (Added, it was refused over any table).
- Any write to such a view is the engine's "cannot update read-only view".

## 2026-12-20 — four statement forms (`qa/serve-real-stmtforms.sh`)

- `(SELECT ..) ORDER BY / ROWS / OFFSET / FETCH` as a statement (Added).
- A SCALAR SUBQUERY WHOSE ITEM IS AN EXPRESSION in a stored body (Added):
  `INSERT INTO T (ID) VALUES ((SELECT MAX(ID) + 1 FROM T))`, `(SELECT COALESCE(X, 0) FROM ..)`.
- NESTED ROUTINES WITH PARAMETER DEFAULTS (Added), functions and procedures.
- `FOR SELECT COALESCE(X, 0) .. GROUP BY 1` in a stored body (Added), and the same for system
  functions, `CASE`, `NULLIF` and `DECODE`.

## 2026-12-20 — a statement's own subqueries (`qa/serve-real-stmtview.sh`)

- WRONG VALUES (Fixed): a correlated subquery in a `MERGE`'s `SET` read the rows the `MERGE` had
  already changed, and one in an `UPDATE`'s `SET` read what the table's triggers had done between
  two rows. Both read the tables as they stood before the statement, as on the engine.
- `UPDATE` AND `DELETE` WITH SUBQUERIES IN A STORED BODY (Added): they were stored and then refused
  when run, or refused at `CREATE` with one in `SET` and another in `WHERE`.
- `IF ((SELECT ..) > 2) THEN A = 1` (Fixed): refused, `A` being taken for a column of the subquery.

## v0.5.4 — 2026-12-20

Wrong answers over DECFLOAT(16) and zoned times, and refused statements. The full sweep: 619 gates,
29,993 checks the same as the engine, nothing unexpected; the upstream suite: 1052 of 2893.

## 2026-12-20 — joined derived tables (`qa/serve-real-joinedderived.sh`)

- A DERIVED TABLE THAT IS ITSELF A JOIN CAN BE A SIDE OF A JOIN (Fixed, it was refused),
  and with it a GENERATE_SERIES of more than a hundred rows.
- `INSERT .. VALUES (1 / 0)` RAISES THE ENGINE'S ERROR (Fixed, a bare refusal), at execute.
- ALTER DOMAIN .. TYPE TAKES WHAT ALTER TABLE TAKES (Added): CHAR to VARCHAR and back, and
  wider numerics, where no index and no compiled expression reads a column of the domain.

## 2026-12-20 — arithmetic over a DECFLOAT(16) and over dates (`qa/serve-real-tzarith.sh`)

- A DECFLOAT(16) WITH ANY OTHER NUMBER IS COMPUTED TO 34 DIGITS (Fixed, a wrong answer):
  `D / 3` was rounded to 16, and so was all that was computed from a quotient of two.
- A WITH TIME ZONE VALUE PLUS OR MINUS A NUMBER (Added): it moves on its UTC instant and
  keeps its zone. `COALESCE(TZ + 1, TZ)` had answered a date in 1858.
- A DATE, TIME OR TIMESTAMP MOVED BY A DOUBLE OR A DECFLOAT (Added); beside a NULL literal
  the sum is refused, as the engine refuses it, where it had answered NULL.

## 2026-12-20 — the crash harness in the sweep

- THE SWEEP CUTS COMMITS AFTER EVERY PAGE (Added, `qa/serve-real-crashorder.sh`): it runs
  `qa/cch-crash-harness.sh`, which was run by hand only and had stopped checking anything
  without a word.

## v0.5.3 — 2026-12-20

Commits and inserts into indexed tables are faster. The full sweep: 616 gates,
29,827 checks the same as the engine, nothing unexpected; the upstream suite: 1041 of 2893.

## 2026-12-20 — faster commits and index inserts

- A COMMIT'S WRITE ORDER IS WORKED OUT WITHOUT AN IMAGE OF THE FILE (Fixed): the planner
  grew an image to the highest page written, on every commit, and dropped it. The order is
  the same: a test compares it with the full planner's over 400 mixes of page types.
- AN INDEX KEY OF UP TO 22 BYTES IS KEPT IN ITS NODE (Fixed): an index page is decoded
  whole for every entry put into it, with an allocation for each of its keys, and the leaf
  was decoded twice. Upstream core_3549 (32,769 autonomous transactions, each a row into an
  indexed table) does its work in 13 s; it took 28.
- THE CRASH HARNESS RUNS ITS INSERT WORKLOAD AGAIN (Fixed, `qa/cch-crash-harness.sh`): 120
  rows had come to fit pages the file already had, so it stopped before cutting anything.

## v0.5.2 — 2026-12-20

Comparisons with text blobs that v0.5.1 answered wrongly. The full sweep: 616 gates,
29,827 checks the same as the engine, nothing unexpected; the upstream suite: 1041 of 2893.
Upstream core_3549 (32,769 autonomous transactions) ran past its 30 seconds here; it takes
28 s in v0.4.4 and in this version alike.

## 2026-12-19 — a blob decides the comparison it stands in

- A COMPARISON WITH A TEXT BLOB TAKES THE BLOB'S COLLATION (Fixed, `qa/serve-real-blobcollate.sh`,
  68 checks): the engine puts the blob first (`CVT2_blob_compare`), so a blob without a
  collation compares bytes against a UNICODE_CI column too, and of two blobs the left one
  decides. Here the collated side decided whichever it was: 'ab' in a plain blob equalled
  'AB' in a UNICODE_CI VARCHAR in a join, `=`, IN, NULLIF and IIF. All twelve pairings of
  a plain and a collated VARCHAR and blob that hold a blob are compared with the engine.
- IN, `= ANY`, `<> ALL`, `=` AND EXISTS OVER A SUBQUERY OF BLOBS (Converted): its values
  are compared as the text they hold; the statement was refused. So is a scalar subquery
  asked per row, on either side of the comparison or under LIKE, IN, BETWEEN and UPPER.
- STORING A LONG VARCHAR IS FASTER (Fixed): the compressor counted a repeated byte one
  at a time, and since v0.4.4 the compiler had made that loop a third slower, which put
  upstream core_2966 past its 30 seconds. Sixteen bytes at a time now: 100,000 rows of
  a VARCHAR(32000) take 7.2 s of CPU, 11.4 s before it and 9.7 s in v0.4.4.
- EXISTS OVER TWO BLOBS OF DIFFERENT COLLATIONS is refused (Guarded): the correlation
  split does not keep which of them was written on the left.

## v0.5.1 — 2026-12-19

Wrong answers over blobs and over collated columns, and a collation a restore
lost. The full sweep: 616 gates, 29,803 checks the same as the engine, nothing
unexpected; the upstream suite: 1042 of 2893.

## 2026-12-19 — a blob column's collation

- A BLOB COLUMN DECLARED WITH A `COLLATE` (Converted, `qa/serve-real-blobcollate.sh`,
  44 checks): the collation is kept in RDB$COLLATION_ID and in the high byte of the
  format's `dsc_flags`, where the engine has it, and decides `=`, `<`, IN, BETWEEN,
  LIKE, CONTAINING, STARTING WITH, joins and GROUP BY over the column, also through
  a domain, a view or a derived table. A restore keeps it in the record format, so
  the engine compares with it in the restored file too.
- GROUP BY OVER ANY BLOB: rows are sorted by the blob's id and neighbours of equal
  content are one group, as on the engine; each row was its own group before. Ids
  compare as numbers (as text, 80:10 came before 80:2), and RANK and the other
  window functions tie two blobs by content.
- A CURSOR'S RECORD KEEPS ITS COLUMNS' COLLATIONS: `IF (C.A = 'AB')` in a body, over a
  collated VARCHAR or blob column, compared bytes and took the wrong branch. Inside a
  concatenation such a field refuses.
- A CORRELATED SET OF BLOBS: `V = ANY (SELECT <blob> ..)` and `V IN (..)` compared the
  blobs' ids, so nothing matched and `<> ALL` always held. Their contents are compared.
- Refused, not answered wrongly: over such a column POSITION, SIMILAR TO, IN over a
  subquery, a correlated comparison of two, HAVING on it, and a trigger or CHECK
  that compares it.

## v0.5.0 — 2026-12-19

Tables only their attachment sees, in a read-only database too; a restore in
half the time. The full sweep: 615 gates, 29,758 checks the same as the engine;
its one surprise was a statement of `ddlref` recorded as refused that is now
answered as the engine does (promoted, and that gate run again: 215 of 215).
The upstream suite: 1038 of 2893.

Two tests that passed do not any more, `core_3427` and `gh_7243`, and are out of
the baseline: both create a blob column with a COLLATE, which is refused now.
Such a column was accepted before and its collation forgotten, so 8 of 11
scripts over one answered differently from the engine's.

**Known, and not new:** a blob column with a collation that is already there (the
engine made it, or a restore did) is still compared and grouped without it.
A restore through fire-crab also leaves the collation out of the record format,
and the engine then compares without it in the restored file.

## 2026-12-19 — local temporary tables

- **`CREATE LOCAL TEMPORARY TABLE`.** A table only its attachment sees, the
  definition included. Its catalog rows, records, blobs and indexes are on
  private pages laid over the shared image, so no other attachment and no file
  has them. ON COMMIT DELETE and PRESERVE ROWS, `RECREATE`, `.. AS <query>`,
  indexes, ALTER, DROP, rollback and savepoints, the engine's refusals,
  MON$LOCAL_TEMPORARY_TABLES and _COLUMNS. A table another transaction of the
  attachment has used is "in use" for DDL, and there may be 1024 of them.
- **In a read-only database too**: everything such an attachment writes stays
  with it, and the file does not change by a byte (`qa/serve-real-localtemp.sh`,
  58 checks).
- **`GENERATE_SERIES` in a FROM**, with the engine's types and refusals, over
  another table's columns as well (`qa/serve-real-genseries.sh`). Refused still:
  in a view, and more than a hundred rows of it inside a join.
- `RELEASE SAVEPOINT .. ONLY`; `REAL` and `LONG FLOAT` columns, domains and
  variables; `ALTER TABLE .. DROP COLUMN <name>` with the word COLUMN.
- A `COLLATE` on a blob column was dropped without a word, and comparisons then
  answered differently from the engine's. It is refused now.

## 2026-12-19 — a restore in half the time

- **A RESTORE'S COMMITS NO LONGER DECODE THE WHOLE CATALOG PER FIELD.** For every
  field of every table stored, the server walked RDB$RELATION_FIELDS and
  RDB$FIELDS to ask whether the field is an array. It remembers which domains
  are arrays now, and the walks that look for one name decode that name before
  the rest of the row. The 231 KB backup of firebird-qa's `core_3733`, the three
  servers in turn, three rounds: 19 to 23 seconds where v0.4.4 took 38 to 42.
  The engine took 3.5 to 6, so this is not finished; that test had been running
  into the suite's 30 second limit.

## v0.4.4 — 2026-12-19

A fix release: the entry below. In every version before it a blob could be
answered with another row's. Where it stands, measured on Firebird 6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 613 gates, 29,685 checks the
  same as the engine; the same 12 gates recorded red;
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 1032 of 2893
  tests pass (35.7%) on the development box.

## 2026-12-19 — a blob past a hole

- **A BLOB IS FOUND BY ITS PAGE'S OWN NUMBER.** A blob id names its data page by
  sequence, and the reader took the sequence'th page that is there. Once pages
  were released from the middle of a table - old rows deleted, then a sweep -
  the blobs after them were "invalid BLOB ID": 199 of 299 in the first file
  tried. After the hole was filled again, 102 rows of 499 answered ANOTHER
  ROW'S blob without an error. The stored data was never wrong. In every
  version before this one; `gc.rs` had met the same trap and been the only
  place cured of it (`qa/serve-real-blobhole.sh`).

## v0.4.3 — 2026-12-19

The two entries below: the first proofs, and what they found in the readers of
damaged pages. Where it stands, measured on Firebird 6.0.0.2182:

- **the proofs** (`qa/verify.sh`): 26, all holding;
- **the differential sweep** (`qa/sweep.sh`): 612 gates, 29,672 checks the
  same as the engine; the same 12 gates recorded red;
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 1033 of 2893
  tests pass (35.7%) on the development box. One more than for v0.4.2 failed,
  `core_6248`, which passes when run alone: its tools name no port and so reach
  the engine, which was refused the test's file.

## 2026-12-19 — damaged pages

- **A DAMAGED PAGE IS READ WITHOUT A PANIC.** The proofs begun today were
  written for the page readers next, and failed on all six: `PointerPage` and
  `DataPage` followed the count the page gives past the page's end, a record
  header marked as a long or a fragmented one was read before its length was
  checked, and the others failed on pages cut short. All six now hold
  (`qa/verify.sh read_safely`). On a live database one damaged count ended the
  connection; now the table's rows are answered. After a damaged count on a
  DATA page they are followed by rows of NULLs, where the engine raises
  `Format 0 missing`: open, in TODO.md.
- **A damaged length asks for no memory.** Seven bytes of a compressed record
  could ask for 4 GB; more than twice the engine's largest record is now a
  damaged record. A page number in a difference file could ask for far more:
  the image now grows only to pages its inventory has allocated.
- **A damaged difference file refuses the database.** The error was dropped,
  and the attachment read the file with part of its changes.
- Where a new record goes on a page is decided in one place (`room_for`, it was
  written twice), with a proof that it overwrites nothing.

## 2026-12-19 — the first proofs

- **FORMAL VERIFICATION BEGUN** (`qa/verify.sh`, `docs/formal-verification.md`).
  Twenty-six proofs by the Kani model checker, each for EVERY input within its
  bound: the lock matrix, and that the highest granted mode answers for all
  that are granted; that ending a transaction changes no other's state; that
  every index node header the format can hold is read back as written; that no
  bytes make the readers of nodes, compressed records and difference files
  panic or run off their buffer; that the index keys of doubles, dates and
  times sort as their values do, ascending and descending (BIGINT and NUMERIC
  by test). The first fifteen found no fault, and caught each of six put in by
  hand; the page readers' are the entry above. They run in CI (`verify.yml`); what
  comes next is in TODO.md.

## v0.4.2 — 2026-12-19

A fix release: the entry below. In every version before it, one query with a
result too large for memory ends the server and every connection to it. Where
it stands, measured on Firebird 6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 612 gates, 29,670 checks the
  same as the engine; the same 12 gates recorded red. One timed cell of
  `concurrency` missed its time on both servers during the sweep; the gate
  passed three times out of three run alone;
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 1034 of 2893
  tests pass (35.7%) on the development box.

## 2026-12-19 — a running statement can be ended

- **ONE QUERY COULD END THE SERVER** (Bug, in every release so far,
  `qa/serve-real-cancel.sh`). A result too large to collect ran until the
  allocator aborted the process, and every other connection went with it
  (upstream `core_6458` took the test after it down). A statement that meets
  the limit raises the engine's own "unable to allocate memory from operating
  system" (HY001) and the server carries on. The limit is three quarters of
  the machine's memory, or of the address space the process is held to;
  `FC_MEMORY_LIMIT` (megabytes) sets another, 0 none. The engine spills to
  disk where this server collects, so it answers some queries this one now
  refuses.
- **A CANCEL IS HEARD WHILE THE STATEMENT RUNS** (Converted, the same gate):
  Ctrl-C in isql and `fb_cancel_operation` end it with HY008 "operation was
  cancelled", past any WHEN ANY, and `fb_cancel_disable` is kept. The packet
  was read only when the statement was over. Not under wire compression.
- **A COUNT OVER A DERIVED TABLE OR A CTE KEEPS NO ROW** (Fixed,
  `qa/serve-real-joinmem.sh`), as one over a join already did: five catalog
  relations multiplied count in 19 MB. Nor does COUNT(*) compute the columns
  of the query below it, so one that would raise does not.
- **COUNT(*) OVER A JOIN TAKES AN ORDER BY** (Converted): it was refused.
- **MON$SQL_TEXT KEEPS THE STATEMENT'S COMMENTS** (Bug,
  `qa/serve-real-monitoring.sh`): they were blanked out, and a tool that marks
  its statement with one did not find it.

## v0.4.1 — 2026-12-19

Move to this one from every version before it: altering or dropping a routine
could delete the domain of a table's column. A backup made by an earlier
version may have lost character sets, collations and segment lengths. Where it
stands, measured on Firebird 6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 611 gates, 29,652 checks the
  same as the engine; the same 12 gates recorded red;
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 1032 of 2893
  tests pass (35.7%) on the development box.

## 2026-12-19 — what the upstream suite was refused

- **OCTETS TEXT IN A ROUTINE** (Bug, in every release so far,
  `qa/serve-real-binarytypes.sh`). A `CHAR(n) CHARACTER SET OCTETS` variable,
  parameter or return value was filled with blanks, the engine's is filled
  with zero octets; and a routine compared, joined, grouped and ordered OCTETS
  text ignoring trailing blanks, not trailing zero octets.
- **BINARY, VARBINARY AND EVERY OTHER SPELLING OF A TEXT TYPE** (Converted,
  same gate) in a table, a domain, a parameter, a variable, a block and a
  CAST: `BINARY VARYING`, `NCHAR`, `NATIONAL CHARACTER VARYING`, a type with
  no length. The catalog keeps the word (RDB$FIELD_SUB_TYPE 1), through gbak
  and CREATE TABLE AS too. `x'4142'` is a call's argument where it is ASCII.
- **COLLATE IN A ROUTINE'S TYPES** (Converted, `qa/serve-real-collatetypes.sh`):
  a parameter, a variable, what a function returns, after a domain and after
  `TYPE OF COLUMN` too. The catalog and the BLR are the engine's, a name that
  is not there is refused in its words, and `=`, `<`, IN, BETWEEN and a simple
  CASE compare by it. `IN` with a parameter or variable on its left is
  compiled for text of any set (it was refused).
- **BLOBS IN A ROUTINE'S INTERFACE** (Converted, `qa/serve-real-blobparams.sh`):
  a parameter, a result and an output of a function, a procedure and a package,
  given a blob, a text or a column of a joined table; a BLOB variable in an
  expression, a condition and a statement. A block's text in a BLOB output was
  delivered as an empty blob (Bug, in every release so far).
- **BINARY TEXT COMPARED WITH BLANKS** (Bug, in every release so far,
  `qa/serve-real-binarytypes.sh`). `x'4100' = 'A'` was false and `x'4120' =
  'A'` true, in a query and through NULLIF; so was an OCTETS variable in a body
  the source interpreter runs. That interpreter also compares a DATE, TIME,
  TIMESTAMP or INTEGER variable with text now, where it refused.
- **A BACKUP KEEPS EVERY TYPE FACT, AND SO DOES A RESTORE** (Bug, in every
  release so far, `qa/serve-real-backuptypes.sh`). The file carried some
  domains and invented the rest: character sets, collations, segment lengths
  and a parameter's `TYPE OF` were lost or changed on the way. Every
  RDB$FIELDS row is written now, as gbak writes it; DECFLOAT, INT128 and the
  zoned times travel as data, identity columns keep their generator, and a
  routine or view with a BLOB is no longer refused. A view restored by the
  engine, whose field ids are not in column order, read the wrong columns.
- **WHAT A FUNCTION RETURNS, IN THE CATALOG** (Bug): `RETURNS DECIMAL(9,2)`
  was stored as NUMERIC with precision 0, and no function argument had its
  precision. A text parameter has RDB$COLLATION_ID 0, not NULL; a column
  given another type loses its own RDB$COLLATION_ID.
- **DROPPING A ROUTINE DAMAGED A TABLE** (Bug, in every release so far,
  `qa/serve-real-paramdomain.sh`). ALTER and DROP of a procedure, a function
  or a package deleted the domain of every parameter - the table column's own
  for `TYPE OF COLUMN T.C`, and for a procedure a domain somebody had named.
  Only the domains made for the parameters go now.
- **A ROUTINE THAT ONLY READS DID NOT SEE ITS OWN TRANSACTION** (Bug, in
  v0.4.0 and before, `qa/serve-real-routineview.sh`). Run by the BLR executor
  it read what was committed: rows inserted, changed or deleted and not yet
  committed were missed, and a snapshot transaction's routine read past its
  snapshot. Found beside it: what an autonomous block commits is seen by the
  NEXT statement of a READ COMMITTED transaction.
- **NESTED ROUTINES RUN** (Converted, `qa/serve-real-subroutine.sh`): DECLARE
  PROCEDURE / FUNCTION in a procedure, a function and a block - recursion and
  calls of one another, writes, generators and savepoints, and the stack
  `-At sub function "G" line .. At procedure ..`.
- **A PACKAGE'S PARAMETERS TYPED BY THE CATALOG** (Converted,
  `qa/serve-real-packagetypes.sh`): a domain, TYPE OF, TYPE OF COLUMN, and
  [NOT] DETERMINISTIC, in the header and the body.
- **SQL SECURITY, ALTER PACKAGE, and an ALTER that keeps what the object had**
  (Converted, `qa/serve-real-sqlsecurity.sh`, `qa/serve-real-alter-keeps.sh`).
  `SQL SECURITY DEFINER | INVOKER` in CREATE and ALTER; `ALTER / CREATE OR
  ALTER / RECREATE PACKAGE [BODY]`, `DROP PACKAGE BODY`. An ALTER was a drop
  and a create: the owner, the comments and everybody's grants went with it.
- **LOOPS AND THEIR CURSORS** (Converted, `qa/serve-real-forrange.sh`): `FOR
  <var> = <a> TO | DOWNTO <b> [BY <c>]`; `FOR EXECUTE STATEMENT` with
  parameters; a loop over a UNION, or opening with WITH; `<cursor>.<column>`
  in a stored routine; `AS CURSOR` after an ORDER BY; `UPDATE | DELETE ..
  WHERE CURRENT OF` a loop's cursor, run in a stored routine and in an
  EXECUTE BLOCK. The stored BLR is the engine's, byte for byte.
- **A TRIGGER'S LOCALS HAVE THEIR TYPES** (Bug) in the DSQL compiler, and its
  own table is in the compiler's catalog whether or not the body names it.
- **AN ERROR SAYS WHERE IT WAS RAISED** (Converted,
  `qa/serve-real-debuginfo.sh`). RDB$DEBUG_INFO of a procedure, a function, a
  packaged routine and every trigger is the engine's, byte for byte: an error
  in a routine stored here ends in `-At procedure .. line: L, col: C`, on the
  engine too when it opens the file. gbak carries a procedure's.
- **AN INPUT PARAMETER MAY BE ASSIGNED** (Converted): `A = A + 1`, `INTO A`,
  `RETURNING_VALUES A` in a stored routine.
- **CREATE TABLE .. AS <query>** (Converted, `qa/serve-real-ctas.sh`), with
  names of its own, `WITH [NO] DATA`, GLOBAL TEMPORARY, IF NOT EXISTS and
  RECREATE. A column keeps its source's exact type and named domain; what the
  query cannot answer NULL for is NOT NULL; a fill that fails takes the table
  with it.
- **SET AUTOTERM ON** (Converted, `qa/serve-real-autoterm.sh`): a PSQL body
  cut off at a `;` is answered "Unexpected end of command", which is how isql
  knows to send more. It was refused at its first declaration.
- **AN INSERT .. SELECT RAISES ITS SOURCE'S ERROR** (Bug): a divide by zero or
  a bad CAST in the SELECT was a bare "Dynamic SQL Error".
- **A COMPUTED COLUMN IS DESCRIBED NULLABLE** (Bug), whatever it computes.

## v0.4.0 — 2026-12-19

Privileges are enforced: users who could do anything before may be refused
now, and the objects made through earlier versions are all SYSDBA's. Where it
stands, measured on Firebird 6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 597 gates, 29,526 checks the
  same as the engine, nothing unexpected; the same 12 gates recorded red;
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 999 of 2893
  tests pass (34.5%) on the development box. Seven others, which
  pass in CI, fail there on the engine too.

## 2026-12-18 — privileges

- **PRIVILEGES ARE ENFORCED** (Converted). Every user could read, change and
  drop everything; GRANT was recorded and asked by nobody. A user who is not
  SYSDBA, the server's own user, the database's owner or RDB$ADMIN now has
  what was granted to them, to PUBLIC and to the roles in force (a role
  taken, the DEFAULT ones, and what was granted to those), with the engine's
  refusals (`crates/wire/src/privs.rs`, `qa/serve-real-privileges.sh`):
  - tables and single columns, read and written, including what a write
    reads, RETURNING, MERGE, and a BLR request's and an array slice's table;
    views, for their owner; a blob, by an id this session was sent;
  - EXECUTE and USAGE; a body runs with the grants of its routine, trigger
    or package and, SQL SECURITY DEFINER, for its owner; `EXECUTE STATEMENT
    .. WITH CALLER PRIVILEGES` (the clause refused before);
  - DDL: one's own objects, and `GRANT CREATE / ALTER ANY / DROP ANY`, whose
    `SQL$D..` classes are written now; REFERENCES; COMMENT; who may GRANT,
    and that a REVOKE takes one's own grants only;
  - user statements, gfix through an attach, the service manager, CREATE and
    DROP DATABASE; an ordinary user sees their own rows of SEC$USERS and the
    MON$ tables.
- **WHO MAKES AN OBJECT OWNS IT** (Bug). RDB$OWNER_NAME and RDB$GRANTOR were
  SYSDBA whoever asked, and CURRENT_USER of RDB$GET_CONTEXT too. The objects
  in databases that earlier versions wrote stay SYSDBA's.
- **THE ENGINE HONOURS OUR COLUMN GRANTS** (Bug). It takes a column's class
  from the relation's RDB$RUNTIME, where GRANT did not write it, and refused
  the very column that was granted.
- **A NEW PROCEDURE'S OWNER MAY RUN IT** (Bug). The class CREATE stored was a
  sequence's - usage, not execute - until the first GRANT compiled it again.
- **GRANT, the rest of it** (Converted). Grantees of every kind (a routine, a
  trigger, a view, a package), `ON PACKAGE`, `GRANT DEFAULT <role>`, a grant
  per grantor, and the warning for a REVOKE of what was not granted.
- Measured on the way, on the engine alone: a table granted to a PACKAGE and
  then a column of it to anybody is `internal Firebird consistency check
  (bad ACL (293), file: grant.cpp)`. Not reproduced here.

## v0.3.0 — 2026-12-18

The entries from here down to v0.2.1: the statements that set up a session,
and the first version on crates.io. Where it stands, measured on Firebird
6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 596 gates, 29,476 checks the
  same as the engine, nothing unexpected; the same 12 gates recorded red.
  It ran on the commit before this version's, which changes no server code;
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 976 of
  2893 tests pass (33.7%), measured on v0.2.1; this tag's `upstream` run
  measures this one.

## 2026-12-18 — the crates on crates.io

- **FOURTEEN CRATES CAN BE PUBLISHED**, `cargo install fire-crab-wire` being
  the server. They take the release's version from now on (they had stayed
  0.1.0) and ask for exactly that version of each other. `cxx`, `udr` and
  `hybrid` need a Firebird source tree and this repository's scripts, and
  are not published. `qa/publish-crates.sh` does it, from the tag.
- **THE ENGINE-LINKED TESTS WAIT OUT A LOCK** (test only). The engine's
  flock on a database outlives its detach for as long as a child process of
  another test, between fork and exec, holds a copy of the descriptor; the
  next attach then failed with `Database already opened`, once in CI.

## 2026-12-18 — roles of a session, the idle timeout

- **A SESSION HAS A ROLE** (Converted). The role an attach named was
  ignored and CURRENT_ROLE answered NONE always. It is taken when granted
  to the user or to PUBLIC, and dropped otherwise, as the engine does;
  `SET ROLE` and `SET TRUSTED ROLE` with the engine's 0P000 refusals;
  CURRENT_ROLE in queries, defaults and bodies, MON$ROLE. What the role
  may DO is not consulted yet (`qa/serve-real-sessionset.sh`).
- **`SET SESSION IDLE TIMEOUT`** (Converted). The attachment ends when its
  time is up: its transactions roll back then and their locks go, and the
  client's next call is told `Idle timeout expired`.
- **A SHUT-DOWN ATTACHMENT'S COMMIT IS REFUSED** (Bug). One deleted from
  MON$ATTACHMENTS, or under a forced shutdown, could still commit.

## 2026-12-18 — SET STATEMENT TIMEOUT

- **A STATEMENT PAST ITS TIME IS CANCELLED** (Converted). `SET STATEMENT
  TIMEOUT <n> [HOUR | MINUTE | SECOND | MILLISECOND]` was refused. The
  deadline is set at the execute, from the statement's own limit (the
  client API's, read off the wire and dropped until now) or else the
  attachment's, and runs on over the cursor's fetches; the scans, the
  joins, the PSQL loops and the BLR executor poll it, and the statement
  ends in the engine's HY008 pair and is undone. STATEMENT_TIMEOUT of the
  SYSTEM context and MON$ATTACHMENTS name it. Not polled: a wait for a lock.
  No WHEN block answers it, and the rows a body suspended before it are
  delivered first (`qa/serve-real-stmttimeout.sh`).
- **`ALTER SESSION RESET`** (Converted): the transaction rolled back, with
  the engine's warning when it had written, and one with the same options
  in its place; context variables, time zone, DECFLOAT settings, SET BIND
  rules, timeout and temporary rows as the attach left them; refused
  with other transactions open (`qa/serve-real-sessionreset.sh`).
- **A SQL `COMMIT` FREES ITS TRANSACTION** (Bug). The handle was answered
  as gone and kept: a session committing by SQL held one dead transaction
  more each time, and MON$TRANSACTIONS listed them.
- **A BODY'S LOOP IS NOT BOUNDED** (Bug). The source interpreter refused
  any body past 1,000,000 steps with a bare 42000. It runs on now; a
  runaway ends by its timeout, or with its attachment (deleted from
  MON$ATTACHMENTS, or the database shut down). Rows suspended are still
  held to 1,000,000.

## v0.2.1 — 2026-12-18

A fix release: the entry below. v0.1.0 and v0.2.0 both rewrite the live
database file in place when a commit grows it; move to this one. Where it
stands, measured on Firebird 6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 593 gates, 29,442 checks
  the same as the engine; the same 12 gates recorded red (95 lines: six
  need an engine build this box lacks, six are open);
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 973 of
  2893 tests pass (33.6%), measured on v0.2.0; its tag's `upstream` run
  measures this one.

## 2026-12-18 — what the upstream run of v0.2.0 found

The `upstream` workflow measured v0.2.0 at 973 of 2893 (33.6%): 47 ids
newly passing, one lost, three server deaths.

- **A COMMIT THAT GREW THE FILE REWROTE IT WHOLE, IN PLACE** (Fixed). The
  live file was opened O_TRUNC and the image written back, with no sync
  even under Forced Writes: until that write finished, the only copy of
  the database was in this process's memory. The new pages are written
  first now - nothing on the disk names them yet - and the old ones after
  them in the careful order. Found by counting the system calls of the
  next item; no upstream test sees it.
- **FORCED WRITES OFF MEANS NO SYNC AT COMMIT** (Fixed). `gfix -write
  async` still paid an fsync per commit here; the engine's CCH_flush syncs
  such a database only when MaxUnflushedWrites / MaxUnflushedWriteTime say
  so, and both are -1 outside Windows. It is how the upstream suite runs
  its databases, and why `gh_7188` (10,000 two-phase commits) passed its
  30 seconds. Both: `qa/serve-real-asyncwrite.sh`, over strace, 9 cells.
- **A COUNT OVER A JOIN KEEPS NO ROW** (Fixed). `SELECT COUNT(*) FROM
  rdb$types, rdb$types, rdb$types` collected the product before folding it
  and died of memory (`core_5488`, which now fails only for want of SET
  STATEMENT TIMEOUT). One group of COUNTs streams; a GROUP BY and the other
  folds over a join still collect.
- **SHOW DEPENDENCIES ANSWERS** (Fixed). isql asks it as a BLR request over
  four catalog relations, and every combination of their rows was built
  before the boolean was asked anything (`gh_8661`, a death). Each conjunct
  is tested at the first stream that can decide it, and an equality hashes
  the stream. The order a table's dependents come in is the engine's access
  path and differs. Both: `qa/serve-real-joinmem.sh`, 12 cells, the server
  under a 1.5 GB address space.

## v0.2.0 — 2026-12-17

The second tagged version: everything above v0.1.0's heading. Where it
stands, measured on Firebird 6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 591 gates, 29,421 checks
  the same as the engine; the same 12 gates recorded red (95 lines: six
  need an engine build this box lacks, six are open);
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 927 of
  2893 tests pass (32.0%) on the `upstream` workflow's last run
  (2026-12-16), before most of this version. Since then it adds UNLIST
  (411 refused statements in that run), explicit PLANs (141), views over
  `SELECT *` and aggregates, and SET BIND (over 200 uses); the suite
  has not been re-measured over them;
- what is refused is refused, not answered wrongly: a statement outside
  the converted surface is an error, and `TODO.md` lists what is left.

## 2026-12-17 — a WHERE that draws

- **`GEN_ID` IN A WHERE DRAWS PER ROW.** It was refused - a bare 42000 -
  in SELECT, UPDATE and DELETE alike. The engine evaluates the boolean
  once per scanned row, lazily, and every evaluation draws; the draws
  are not transactional, so a ROLLBACK keeps them and so does a
  statement that raises on a later row. The draw is now the evaluator's
  ([Expr::GenDraw]): the AND/OR/CASE laziness, the scan order and an
  indexed conjunct's narrowing come from the evaluation itself, and the
  op loop persists what was drawn. Answered over the natural walk only:
  on an INDEXED relation the engine keys the index with one draw and
  re-tests the row with another (`DELETE FROM TP WHERE ID = GEN_ID(G, 1)`
  over a primary key draws 2 and deletes nothing, where a walk deletes
  every row), so that refuses, as do a select list or SET list drawing
  the WHERE's own generator (the engine interleaves the two per row) and
  an aggregate over a drawing WHERE (`qa/serve-real-genwhere.sh`, 12
  cells; `serve-real-genwrite.sh`'s AND / OR / buried-expression cells
  now compared with the engine's counts instead of pinned as refusals).
- **...AND SO DOES `NEXT VALUE FOR`.** The phrase lexes whole in a WHERE
  now (a column named NEXT stays a column) and draws by the sequence's
  own increment (`qa/serve-real-genwhere.sh` section 1, 14 cells).
- **A RECURSIVE CTE BESIDE PLAIN ONES ANSWERS.** Only the one-CTE WITH binds
  a walk's accumulated rows, so a `WITH RECURSIVE` that also declared a
  plain CTE refused. When the self-referencing CTE is the only one, names
  no other CTE, every CTE is read, and the others name none of the list,
  the others are spliced into the main query as derived tables and the
  walk plans as before: joined, LEFT JOINed to a grouped CTE, cross-joined
  (`qa/serve-real-recursive.sh`, 4 new cells and a closed gap, plus one
  recorded join-driver divergence like its table twin). An unused plain
  CTE beside the walk warns as the engine does, or refuses with the warning
  when it cannot stand (`qa/serve-real-parsetok.sh` 5).
- **A DERIVED TABLE OVER THE WALK, AND A CTE OVER IT.** The walk's rows bind
  the final query's own FROM only, so `SELECT .. FROM (SELECT N * 2 M FROM
  R) S` refused, and so did `S AS (SELECT .. FROM R)` (spliced, the same
  shape). The final query over one derived table that reads the walk plans
  the inner query over the walk's rows, materialises it, and plans the
  outer over those rows under the alias: SUM 30, 3/4/5, a column list,
  GROUP BY inside and FIRST/SKIP outside, all the engine's
  (`qa/serve-real-recursive.sh`, 5 cells; `qa/serve-real-qshape.sh` 15,
  four refusals promoted). Such a derived table as one SIDE of a join
  binds the same way, the walk's own place in a join: joined, LEFT JOINed
  from a table, a column list aggregated over the join (3 cells). Two
  derived tables over the walk, or one beside the walk itself, refuse
  (2 recorded gaps): they had been the 42S02 the engine does not raise.
- **RECURSIVE AFTER A COMMA IS THE PARSER'S -104.** `WITH X AS (..),
  RECURSIVE R AS (..)` answered a bare 42000; the engine's grammar takes
  RECURSIVE only after WITH (Token unknown at the word, column measured).
  The verdict now names a whole word token, not its first character
  (`qa/serve-real-parsetok.sh` 4).
- **SET BIND OF <type> TO <type>.** The session's coercion rules for
  output messages (jrd/Coercion.cpp): DECFLOAT, INT128, BIGINT,
  NUMERIC / DECIMAL(p[, s]), BOOLEAN and the zoned types, to LEGACY,
  NATIVE, CHAR, CHAR(n), VARCHAR(n), DOUBLE PRECISION, NUMERIC /
  DECIMAL(18[, s]), or a zoned value to plain TIMESTAMP / TIME in the
  session zone. The newest rule naming a column wins; TIMESTAMP WITH
  TIME ZONE and TIME WITH TIME ZONE each name only their own type, `TIME
  ZONE` both; CHAR's width is the engine's text width with the scale
  zeroed first. The describe changes and the row follows through the
  output-coercion path. Before, every SET BIND was refused (over 200
  uses in the upstream suite). Output only for now
  (`qa/serve-real-setbind.sh`).
- **A GROUPED OR AGGREGATE VIEW.** `CREATE VIEW V AS SELECT COUNT(*) C,
  X FROM T GROUP BY X` and its kin are created as on the engine:
  COUNT / SUM / MIN / MAX / AVG / COUNT(DISTINCT), an expression over
  aggregates, WHERE, HAVING, and GROUP BY an expression. RDB$VIEW_BLR is
  blr_aggregate over the inner rse with its group-by and map. Every
  column, a plain group key too, is a computed column over the
  aggregate context. Byte for byte, and so are the column types and
  the describe. Before, every one was refused, even `SELECT COUNT(*)`.
  The statement compiler's singular SELECT builds the rse and map; the
  view path emits them (`compile_view_aggregate`,
  `qa/serve-real-viewagg.sh`). One stream only for now.
- **A VIEW OVER SELECT \*.** `CREATE VIEW V AS SELECT * FROM T` (also
  `X.*` in a join, `DISTINCT *`, and a column list over a star) is
  created as on the engine. RDB$VIEW_BLR and RDB$RELATION_FIELDS match
  it byte for byte. The column-BLR compiler takes no star, so it is
  written out as the FROM items' columns (`view_stars_written_out`); the
  stored source keeps the star. Before, every star view was refused
  (`qa/serve-real-viewstar.sh`).
- **AN EXPLICIT PLAN.** A SELECT's `PLAN (..)` is checked as the engine
  checks it. An unknown stream is 42S02 "no alias or table named". A
  FROM stream the plan leaves out is "not referenced in plan". An index
  of another table, with no predicate to serve, or an ORDER item
  without ORDER BY is "cannot be used in the specified plan". PLAN
  after ORDER BY, or before WHERE, is Token unknown. A valid plan is
  dropped where the rows cannot differ: a single stream, or several
  under an ORDER BY or an aggregate-only list. Before, every PLAN was
  refused (141 statements upstream) (`honour_plan_clause`,
  `qa/serve-real-plan.sh`).
- **A TYPED LITERAL ITS TEXT IS NO VALUE OF.** `DATE '2020-13-45'`,
  `TIMESTAMP 'NOW'`, `DATE 'TODAY'` and the like raise the engine's 22018
  "conversion error from string" at prepare. A CAST takes the special
  words; a literal does not. Before, they got a bare 42000
  (`typed_literal_verdict`, `qa/serve-real-dfliteral.sh` 4).
- **UNLIST.** Firebird 6's table-valued function answers as on the
  engine: `SELECT * FROM UNLIST('a,b,,c' [, sep] [RETURNING type]) AS
  A(X)` gives one row per non-empty item. The column is VARCHAR(32)
  unless RETURNING names a type, and it describes as a field named by
  the alias list (else UNLIST). A conversion error raises before the
  first row. Over another stream's column (`FROM S1 S, UNLIST(S.V)`) it
  is an implicit LATERAL. The call is respelled as the derived table of
  its rows (`rewrite_unlist`). It was the most frequent refused SELECT in
  the upstream suite (411) (`qa/serve-real-unlist.sh`).
- **GROUPING, FIRST, DISTINCT OR A DERIVED TABLE OVER A LATERAL PROCEDURE
  CALL.** `SELECT S.ID, SUM(G.K) FROM S1 S JOIN GEN(S.ID) G ON 1 = 1
  GROUP BY S.ID`, `FIRST 2 .. FROM S1 S, GEN(S.ID) G` and the like now
  answer as on the engine. At the fetch, a LATERAL nested under the
  plan has its per-row call run with the session
  (`materialise_nested_lateral_procs`); before, these were refused
  (`qa/serve-real-procjoin.sh` 4).
- **GROUP BY, HAVING OR AN AGGREGATE OVER A LATERAL.** `SELECT A.ID,
  COUNT(*) FROM T A, LATERAL (..) X GROUP BY A.ID` answers as on the
  engine, values and describe. It is planned as the grouping over a
  derived wrapper of the join (`lateral_group_wrap`). A name both sides
  carry is projected under a prefix and keeps its own header. Before, an
  aggregate was refused, and a GROUP BY without one was silently ignored
  (the rows came back ungrouped) (`qa/serve-real-lateral.sh`,
  `qa/serve-real-derived.sh`).
- **AN INTRODUCED LITERAL IS NAMED CONSTANT.** `SELECT _UTF8 'abc'`
  describes as CONSTANT (name and alias), as on the engine, not as the
  CAST it is respelled into. `_OCTETS 'ab'` in a query is the binary
  literal 6162; it was refused (`qa/serve-real-ddlcharset.sh` 5).
- **HASH / CRYPT_HASH OF A SYSTEM-SUBTYPE BLOB** (a BLR, an ACL) hashes
  its stored bytes, as on the engine; before it was refused
  (`qa/serve-real-viewsort.sh` 3). The first try answered wrong hashes,
  because the OCTETS characters were hashed as UTF-8, so the charset is
  stamped where the special case builds the call.
- **A CASE / IIF BRANCH NAMING A ROUTINE'S PARAMETER OR LOCAL.** It is
  typed by the declared type, so `RETURN CASE WHEN X > 5 THEN 1 ELSE X
  END`, `.. ELSE COALESCE(X, 0)`, a local in the COALESCE and an IIF
  over one now compile. The stored BLR is byte-identical to the
  engine's, and before the routine was refused. IIF types its branches
  as the CASE it is (`qa/serve-real-bodyforms.sh` 5).
- **SET GENERATOR / ALTER SEQUENCE OF A SEQUENCE THAT IS NOT THERE.**
  These now answer the engine's vector, "unsuccessful metadata update /
  SET GENERATOR | ALTER SEQUENCE "PUBLIC"."G" failed / Sequence
  "PUBLIC"."G" not found" (DYN 214), where they answered a bare Dynamic
  SQL Error (`qa/serve-real-ddlmeta.sh` 13).
- **ALTER DATABASE SET LINGER TO n / DROP LINGER.** Writes
  RDB$DATABASE.RDB$LINGER. DROP stores 0, and a ROLLBACK leaves the
  value as the engine does (`qa/serve-real-catalognotes.sh` section 2).
- **COMMENT ON PACKAGE.** Writes the RDB$PACKAGES row's description,
  which the header and body share; IS NULL clears it, and a system
  package takes one too. A name that is not there gets the engine's DYN
  256, "COMMENT ON "PUBLIC"."X" failed / Package "PUBLIC"."X" not found".
  It was refused (`qa/serve-real-catalognotes.sh`, new).
- **A TEXT TYPE WITHOUT A LENGTH.** `VARCHAR`, `CHAR VARYING`, `CHARACTER
  VARYING`, `NCHAR VARYING` and `NATIONAL CHAR VARYING` written without a
  length are 255 characters, as on the engine, in a domain, a table
  column and a CAST; `CAST(.. AS CHAR)` is CHAR(1). Before, all were
  refused. An unsized `VARCHAR` domain had answered *Token unknown*
  since the CREATE DOMAIN check earlier the same day; a built-in type
  word is now never that error (`qa/serve-real-unsized.sh`, new).
- **A UNION ALL BRANCH OVER A DERIVED TABLE DELIVERS THE ROWS BEFORE A
  RAISER.** The branch's record source materialises, and its projection
  now runs per row as each is delivered, as the engine's does.
  `SELECT N, 10 / (N - 2) FROM (<1, 2>) UNION ALL ..` sends `1 -10` and
  then 22012; before, the error came alone. This also covers a CTE or a
  recursive walk read so (`qa/serve-real-unionstream.sh`, new).
- **A PROCEDURE CALL OVER A PRECEDING STREAM'S COLUMN.** `S1 S JOIN
  GEN(S.ID) G ON ..`, `S1 S, GEN(S.ID) G` and `S1 S LEFT JOIN GEN(S.ID -
  1) G ON ..` are an implicit LATERAL on the engine and now answer. They
  are respelled as the LATERAL this server plans (`splice_lateral_call`).
  An explicit `CROSS JOIN LATERAL (SELECT .. FROM GEN(S.ID))` answers
  too: the per-row call runs with the session
  (`materialise_lateral_procs`). `CAST(NULL AS t)` is taken as a NULL
  call argument, which the describe stand-in needed. GROUP BY and FIRST
  over the lateral stay refused (`qa/serve-real-procjoin.sh` sections 3
  and 4).
- **`TYPE OF COLUMN`.** `CAST(x AS TYPE OF COLUMN T.C)` now reads (the
  column's domain, as a TYPE OF); before, it was refused. A CAST, routine
  parameter or local naming no such column, or no such table, answers
  the engine's DYN 176 *column @1 does not exist in table/view @2*
  (42S22). `TYPE OF` where a table column or a domain is defined is the
  engine's -104 *Token unknown* at the word its grammar stops on
  (`qa/serve-real-unkdomain.sh` section 5).
- **A ROUTINE'S PARAMETER OR LOCAL OVER A DOMAIN THAT DOES NOT EXIST.**
  CREATE [OR ALTER] / RECREATE / ALTER PROCEDURE and FUNCTION, and
  EXECUTE BLOCK, now answer the engine's -607 *Specified domain or source
  column @1 does not exist* for an input, an output, a function's RETURNS
  or a `DECLARE` local, plain or `TYPE OF`. Before, they answered a bare
  42000. A parameter fails as the statement compiles; a local fails as
  it runs, under *unsuccessful metadata update*. Cursor declarations are
  not read as types. (`qa/serve-real-unkdomain.sh` section 4, and two
  COLLATE / CHARACTER SET cells promoted to `both`.)
- **A RECURSIVE CTE WHERE ITS BOUND ROWS DID NOT REACH.** Two recursive
  CTEs, two derived tables over one walk, a derived table beside the walk
  itself, a scalar, IN or EXISTS subquery reading it, a UNION with it,
  and a plain CTE over it read in an IN list now answer. Before, the
  walk's rows bound only the one FROM they were planned for. Each walk is
  materialised alone, respelled as a typed literal rowset in walk order
  and the statement planned again (`plan_walks_literal`). A column read
  straight through keeps the walk's describe. The plan is not cached
  because it read rows (`qa/serve-real-walklit.sh`, new, 10 cells plus
  gfix; the previous binary refuses all ten; two `recursive` cells
  promoted).
- **A CHARACTER SET OR COLLATION THAT IS NOT THERE, AND A NAMED INLINE
  NOT NULL.** A CREATE TABLE, ALTER TABLE ADD or CREATE DOMAIN over an
  unknown CHARACTER SET, a COLLATE on a type that is no text, or a
  collation not of the column's set now answers the engine's -204
  vectors (HY004 / 22021) inside the verb's wrapper. A failed CREATE
  TABLE leaves spent what the columns before it drew. An introducer
  naming no set is the engine's -504 (2C000). `A INTEGER CONSTRAINT N1
  NOT NULL` (CREATE TABLE and ALTER TABLE ADD) names the NOT NULL row,
  where it was refused before (`qa/serve-real-ddlcharset.sh`, new, 10
  cells plus gfix; the previous binary differs in eight).
- **A DOMAIN THAT DOES NOT EXIST, AND A DOMAIN BUILT ON NO DATA TYPE.**
  A column over an unknown domain (CREATE TABLE, ALTER TABLE ADD, ALTER
  .. TYPE) and a CAST to one now answer the engine's -607 *Specified
  domain or source column @1 does not exist*, inside the verb's wrapper
  where there is one. A failed CREATE TABLE leaves the earlier columns'
  draws spent, as the engine's does. `CREATE DOMAIN D AS <no type>` (an
  unknown name, an existing domain, no AS) is the engine's -104 *Token
  unknown* at the word. Before this, this server CREATED such a domain,
  with RDB$FIELD_TYPE 0 (`qa/serve-real-unkdomain.sh`, new, 12 cells
  plus gfix; the previous binary differs in five).
- **A SELECTABLE PROCEDURE BESIDE OTHER ITEMS, AND AMONG OTHER FROM
  ITEMS.** `SELECT 'point' MSG, P.* FROM P1 P` (a qualified star over a
  procedure is its output parameters) and a procedure as a JOIN side or
  comma-list item, with or without arguments, now answer. The procedure
  is read as a derived table over the call (`splice_procedure_refs`,
  `splice_procedure_calls_text`). A procedure on the RIGHT of a join was
  never run before the fetch: `materialise_procedures` and
  `plan_has_procselect` walked only the join's base, so the hand-written
  derived-table spelling failed too. A call over a preceding stream's
  column (`JOIN GEN(S.ID)`) stays refused (`qa/serve-real-procjoin.sh`,
  new, 11 cells plus gfix; the previous binary differs in ten).
- **THE SOURCES AN `INSERT .. SELECT` READS.**
  - `INSERT INTO t WITH <ctes> SELECT ..` (WITH RECURSIVE too) answers;
    the head split had found the CTE's SELECT first and refused it.
  - A selectable procedure as the source inserts its rows. Its body runs
    first, as a SELECT's does (`materialise_procedures` in
    `insert_select`), and a body that raises answers its own vector.
  - An unknown table in the source is the engine's -204 placed in the
    WHOLE statement (`STMT_OUTER`; the source alone gave column 22 where
    the engine says 37). One in a subquery or a CTE is the same -204,
    where it had been a bare 42000.
  - `qa/serve-real-insertsrc.sh`, new, 9 cells plus gfix; the previous
    binary differs in eight.
- **A FAILED CREATE TABLE LEAVES SPENT WHAT THE ENGINE'S DID.** The
  engine works the clauses in text order (`CreateRelationNode::execute`).
  Each column stores its domain, its identity sequence and its row, then
  names its inline constraints. A table-level CHECK compiles where it
  stands, and table-level constraints are named at the end. Every name
  and id comes off a non-transactional generator (RDB$FIELD_NAME,
  RDB$GENERATOR_NAME, the MASTER id, RDB$CONSTRAINT_NAME,
  RDB$INDEX_NAME), so a failure leaves its draws spent: a duplicate
  column after everything before it plus its own domain and sequence,
  and a CHECK after the columns before it. This server draws a table's
  names in bulk. A failure now draws the prefix the engine reached again,
  on a scratch image (`create_prefix` / `burn_create_prefix`), and keeps
  those counters.
- **A CHECK OVER A COLUMN THE TABLE DOES NOT HAVE IS REFUSED.**
  `CONSTRAINT C CHECK (NOSUCH > 0)` was compiled into the table here. It
  is now the engine's -206 *Column unknown* at the name, line and column
  placed in the statement as sent, inside the CREATE TABLE wrapper. An
  inline CHECK over a later column gets the same answer, where it had
  been a bare 42000.
- **AN IDENTITY COLUMN WRITES NO NOT NULL CONSTRAINT ROW.** Whatever
  implies the NOT NULL (its own clause, a PRIMARY KEY, an ADD), the engine
  sets NULL_FLAG and writes no INTEG_<n>. This server wrote one, which
  shifted every later name (`qa/serve-real-createfail.sh`, new, 11
  cells; the previous binary differs in six).
- **ALTER TABLE OF A MISSING COLUMN OR CONSTRAINT NAMES IT.** The
  engine wraps these in *unsuccessful metadata update / ALTER TABLE @1
  failed* and names the miss: DYN 176 *column @1 does not exist in
  table/view @2* (42S22) for a DROP, a retype, a SET DEFAULT and a
  POSITION, with the column quoted, and bare for SET/DROP NOT NULL; DYN
  130 *CONSTRAINT @1 does not exist.* (42000) for a DROP CONSTRAINT.
  This server answered each with a bare 42000. The executor's text now
  maps to those vectors in `respond_ddl_meta`. A mixed statement's
  failing step reaches the same answer through `SEQ_FAILED_STEP`
  (`qa/serve-real-altermix.sh` 2 and 4, five cells; the previous binary
  fails all five).
- **A WRITE THAT RAISES STOPS THE WHERE'S DRAWS AT ITS ROW.** The engine
  tests and writes row by row. An UPDATE whose NOT NULL fails at the
  second kept row leaves a WHERE's generator at 2 draws, not 3, and one
  failing at its first kept row leaves 1. This server compared every row
  first and then wrote, so the draws for rows after the failing one
  stood. Each kept row's draws are now recorded on both routes (the
  collecting walk's `GEN_FILTER_TRAIL`, the evaluator's
  `GEN_RUN_TRAIL`), and a raise in the write walk puts the WHERE's
  generators back to that row's. A raise in the WHERE itself, or after
  the walk, keeps every draw (`qa/serve-real-genwhere.sh` 3, three
  cells; the previous binary differs in two).
- **ONE ALTER TABLE, ANY MIX OF CLAUSES, ONE FORMAT.** Only ADD clauses
  went together; `ADD D, DROP C`, an ADD beside `ALTER .. TYPE` / `TO` /
  `SET DEFAULT`, a DROP beside a constraint clause each refused with a
  bare 42000 where the engine answers under ONE new format (five such
  statements take a table from format 1 to 6), positions keeping a
  DROP's gaps. Each clause now plans as its own single-clause statement
  and runs in order on one image, the constraint clauses after the
  column ones. A failing step puts the image back, and its own vector
  answers (the 22006 of a NOT NULL over a row). Then the format versions
  the steps made collapse into one (`ods::ddl::squash_formats`: deleted
  as catalog stubs, the newest descriptor re-stored as `base + 1`,
  `RDB$RELATIONS.RDB$FORMAT` patched). A constraint naming a column the
  same statement drops is the engine's error and refuses here
  (`qa/serve-real-altermix.sh`, 15 cells and gfix;
  `qa/serve-real-altermulti.sh` 4 promoted). A clause over a column an
  EARLIER clause adds - `ADD H, ADD CONSTRAINT CK5 CHECK (H > 0)`, `ADD
  K, ADD L COMPUTED BY (K + 1)` - is planned when it runs, against the
  image the steps before it made (`Plan::AlterTableLate`; altermulti 4,
  two recorded refusals promoted, catalog and gfix compared).
- **A CHARACTER A COLUMN'S SET CANNOT HOLD IS THE ENGINE'S 22018.** 'Ā' or
  '₹' into a WIN1252 column, Cyrillic into ISO8859_2, 'Ω' into KOI8R: the
  engine raises *Cannot transliterate character between character sets*
  on every write path (INSERT VALUES, INSERT .. SELECT, a concatenation,
  UPDATE - measured), and this server refused with a bare 42000. The text
  fit now names the reason (`TextFit::Translit`) and every DML site's
  error carries it (`qa/serve-real-xlit.sh` 3, four cells tightened or
  new; `qa/serve-real-codepages.sh` 3 promoted).
- **`_OCTETS x'..'` IS THE BINARY LITERAL.** It read `_OCTETS` as a column
  (-206); the introducer over a hex literal is that literal, a CHAR of
  OCTETS named CONSTANT (`qa/serve-real-xlit.sh`). `_OCTETS '..'` keeps
  its blob-writer reading.
- **COUNT(DISTINCT) OVER UTF8 TEXT ON THE BLR ROUTE.** fire-crab-exe keyed
  every text by its trimmed value, so 'a', 'a ' and 'a  ' were one; the
  engine's aggregate-distinct sort keys a UTF8 text under the set's own
  collation by its exact bytes (4 values over 'a', 'a ', 'a  ', 'ab'; 2
  under NONE, WIN1252 and COLLATE UNICODE) - the law the interpreter
  already kept. A text whose collation the executor cannot derive fails
  the run (the interpreter answers) (`qa/serve-real-exeselect.sh` 74).

## 2026-12-17 — a failed constraint keeps its number

### Fixed
- **A FAILED UNNAMED CONSTRAINT STILL DREW ITS NAME.** The engine numbers
  `INTEG_<n>` and the backing index's `RDB$<n>` off two system generators
  (RDB$CONSTRAINT_NAME, RDB$INDEX_NAME), and generators are not
  transactional: after `ALTER TABLE T ADD UNIQUE (V)` fails over duplicate
  values - or a CREATE TABLE fails after its NOT NULL drew - the next
  unnamed constraint is numbered past it. This server discarded the
  failed statement's work image and the draws with it, so it reused the
  numbers (INTEG_2 / RDB$1 where the engine says INTEG_3 / RDB$2).
  `keep_constraint_name_draw`; `qa/serve-real-conname.sh` cell 4.
- **THE PARSER'S REFUSAL COMES FIRST.** `HASH(B, CRC32)` is -104 *Token
  unknown* at the comma on the engine - HASH takes one operand or `USING`
  an algorithm - and this server resolved `CRC32` as a column, -206. The
  HASH comma joins `token_unknown_verdict`, and a refusal planned at
  prepare yields to the parser's (`qa/serve-real-parsetok.sh`, 3 cells).
- **A READ ONLY TRANSACTION HAS AN ID.** `SET TRANSACTION READ ONLY` then
  `CURRENT_TRANSACTION` refused and `TRANSACTION_ID` was NULL: the id is
  reserved by its first use (`prime_ctx_tx`), and that path took the
  write side a read-only transaction refuses. Its id is reserved like any
  other's; its writes are still the engine's 25006 (`qa/serve-real-curtx.sh`
  section 4, MON$TRANSACTIONS' read-only row included).
- **`CAST(.. AS VARBINARY(n) | BINARY(n))` IS SERVED.** The grammar's
  binary types (CHAR / VARCHAR in OCTETS) were no cast target here, so
  every such statement refused; they describe and answer as the engine's
  (sqltype 448 / 452, charset OCTETS). And `CHAR_LENGTH` over a system
  sub_type is its octet count, as on the engine (`qa/serve-real-viewsort.sh`
  cell 3).
- **`DEFAULT CURRENT_TRANSACTION` STORES THE WRITER'S ID.** It stored the
  file header's next id plus one - the law of a server whose every row
  committed under a transaction of its own - so a row never matched the
  `CURRENT_TRANSACTION` of the transaction that wrote it. It stores the
  id the row is written under (`qa/serve-real-curtx.sh` section 5).

## 2026-12-17 — a BLR blob reads as text

### Converted
- **THE BLR PRETTY PRINTER IS THE SUB_TYPE 2 -> 1 BLOB FILTER.** isql's
  `SET BLOB ALL` over `RDB$PROCEDURE_BLR` (or any BLR column: trigger,
  view, function, computed, default, validation) opens the blob with a
  bpb asking for TEXT; the engine answers through `filter_blr`
  (filters.cpp), which reads the BLR in one segment and runs
  `fb_print_blr` (gds.cpp) over it, each printed line one segment. This
  server had no such filter and answered `filter not found to convert
  type 2 to type 1`. `fire_crab_blb::blr_print` ports the printer
  table-driven as the engine has it: `blp.h`'s verb table, the per-verb
  op-code formats and one interpreter (`blr_print_verb`), the condition,
  data type, join and sub-code printers, the engine's integer widths
  (a byte read back as SCHAR, a word as SSHORT), and its error lines
  (`*** blr operator N is undefined ***`, a missing `blr_eoc`) with the
  lines printed before the fault kept. `qa/serve-real-blrprint.sh`
  (22 cells: procedures, triggers, CHECK constraints, views, functions,
  computed / default / validation BLR, the engine's own bytes and bodies
  compiled on each side; the previous binary differs in 20).

### Fixed
- **A MINUS OVER TEXT IS THE DIALECT-3 REFUSAL.** `-('4')`, `-'4'`,
  `-('a' || 'b')`, a minus over a CAST to a character type, anywhere in a
  select item, answered a bare 42000; the engine refuses at prepare with
  *expression evaluation not supported / Strings cannot be negated
  (applied the minus operator) in dialect 3* (`raw_negates_text`;
  `qa/serve-real-negzero.sh` cell 5, the previous binary differs).
- **A VIEW KEEPS ITS ORDER BY.** `CREATE VIEW v AS SELECT .. ORDER BY ..`
  was refused (a bare 42000); the engine stores the sort in the view's rse.
  `compile_view_select` emits it as the engine does: blr_sort after the
  boolean and before DISTINCT's projection, a position naming its select
  item, NULLS FIRST / LAST as B2 / B4 before the direction. Six shapes,
  each created on each side, store the same RDB$VIEW_BLR byte for byte,
  and read back in the engine's order (`qa/serve-real-viewsort.sh`;
  `qa/dsql-view-blr.sh`'s ORDER BY refusal flipped to two checks).
- **A SYSTEM BLOB READS THROUGH CAST.** `CAST(RDB$VIEW_BLR AS VARCHAR(n)
  CHARACTER SET OCTETS)` is the stored BLR on the engine and `RDB$ACL`
  the stored ACL; into any other set a BLR blob goes through its filter
  to TEXT, the pretty printer's lines run together. This server refused
  both with isc_nofilter(2, 1) / (3, 1). The other system sub_types still
  refuse into text, as on the engine.
- **`EXCEPTION .. USING (..)` COMPILES.** A routine raising an exception
  with parameters was refused (a bare 42000); it is blr_abort with
  blr_exception_params - the name, a word count, the values - and the
  raise fills @1, @2 .. (`*** null ***` for a NULL), which the runtime
  already did for a body the engine compiled.
- **A FUNCTION CALL IN A SEARCHED CASE'S BRANCH COMPILES.** `RETURN CASE
  WHEN .. THEN 'pos' ELSE COALESCE(NULL, 'neg') END` (or UPPER, or a
  concatenation, in any branch) was refused in a routine: the branch was
  typed by the narrow CASE typer. It is typed by the union column laws
  now, as the engine's MAKE_desc_from_list does. `qa/serve-real-bodyforms.sh`
  (4 cells: the stored BLR of every body byte for byte, the raises and
  the answers; the previous binary differs in all 4). Left: a COALESCE
  over an integer parameter in a branch (`ELSE COALESCE(A, 0)`) refuses.
- **A LOOP'S LABEL IS ITS DEPTH.** The engine numbers `blr_label` by the
  loop level (`dsqlScratch->loopLevel`, StmtNodes.cpp), so sibling loops
  share label 1 and only a nested loop takes 2; this compiler counted
  every loop, so a WHILE after a FOR SELECT stored `blr_label 2` / `blr_leave
  2`. The stored bytes differed; what ran did not. `qa/serve-real-bodyforms.sh`
  cell 4 (four shapes, a labelled LEAVE across nested loops included).
- **A CONSTRAINT NAME THAT IS TAKEN IS REFUSED WITH THE ENGINE'S REASON.**
  A PRIMARY KEY / UNIQUE constraint named like an existing index answered
  a bare 42000 under ALTER TABLE and, under CREATE TABLE, *Table @1
  already exists* - naming the table it was creating. It is the engine's
  *Index @2 already exists* (DYN 251, 42S11) under the statement's own
  wrapper now; a CHECK named like an existing constraint is the 23000 on
  RDB$RELATION_CONSTRAINTS' key (`RDB$INDEX_69`, the schema and the name).
  `qa/serve-real-conname.sh` (4 cells; the previous binary differs in 3).

## 2026-12-16 — the transaction's own id

### Fixed
- **A TRANSACTION HAS AN ID BEFORE ITS FIRST WRITE.** The engine numbers
  a transaction when it starts; this server reserves the number at the
  first write, so `CURRENT_TRANSACTION` refused in every form (after an
  INSERT too) and `RDB$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID')` answered
  NULL - a wrong answer. A statement that names the id now reserves it if
  no write has (`prime_ctx_tx`, at prepare and at execute): the number the
  first write would have taken, the one the transaction then writes and
  commits under, listed in `MON$TRANSACTIONS` at once. `CURRENT_TRANSACTION`
  is a value in a select list, a WHERE, an INSERT's VALUES (evaluated at
  execute, never folded into a cached plan) and a PSQL body; inside an
  autonomous block it is the block's own id. `qa/serve-real-curtx.sh`
  (11 cells; the previous binary differs in all 11) compares what the id
  equals - the two servers number differently. getcontext's TRANSACTION_ID
  NULL cell moved there.
- **A DECFLOAT SPECIAL STORED INTO A NUMERIC COLUMN IS CONVERTED, OR
  RAISES.** An Infinity or a NaN into an INTEGER / BIGINT / NUMERIC /
  DOUBLE / FLOAT column was refused at prepare (a bare 42000: the INSERT's
  constant fold had no error carrier, UPDATE's SET answered "does not
  fit"). The engine converts it under the session's traps: into an exact
  column 22000 under the Invalid trap and 0 without; into a DOUBLE an
  Infinity is the bare 22003 under the Overflow trap and the signed
  infinity without, a NaN 22000 / NaN (`df_special_store`). The INSERT
  carries the raise to execute as a subquery's raise is carried.
  `qa/serve-real-dfstore.sh` (15 cells; the previous binary differs in 13).

### Faster
- **AN INDEXED EXISTS IS PROBED THROUGH THE INDEX.** A correlated `EXISTS
  (SELECT .. FROM R WHERE R.K = <outer>)` read and hashed all of R after
  its first eight openings, even when R had an index on K. The executor
  remembers the stream contexts an index equality has served
  (`keyed_contexts`) and keeps such an EXISTS per row; an unindexed R is
  still hashed. Each per-row lookup also stopped paying for two things:
  the index root page was found by walking every page of the file
  (`find_index_root` now asks the memo's page-kind index, which knows the
  `pag_root` pages as it knows the TIP and pointer pages), and the
  relation's format defaults were re-read for every fetched record (now
  once per run). `qa/bench.sh`: correlated EXISTS 20 ms to 13.3 (the
  engine 3.9).

### Fixed
- **A MINUS OVER A NEGATED LITERAL IS STILL A LITERAL.** `-(-1)`,
  `-(-(3))`, `-(-0.0e0)` were described with no name; the engine's parser
  folds every minus into the literal under it and names it CONSTANT
  (`neg_chain_literal`; `qa/serve-real-negzero.sh` cell 4).
- **A `SELECT *` VIEW KEEPS THE COLUMNS IT WAS CREATED WITH.** After an
  `ALTER TABLE .. ADD` on its base, every read of the view refused: it was
  re-read from its source text, where the star named the base's columns
  as they are now, and the count no longer agreed with the view's own
  fields. The engine expanded the star once, at CREATE. The star is
  spelled as the view's base fields (`RDB$BASE_FIELD`) when the counts
  differ (`star_as_view_bases`). `qa/serve-real-viewstar.sh` (8 cells; the
  previous binary differs in 6).
- **A RETYPE THE ENGINE REFUSES IS REFUSED WITH ITS REASON.** `ALTER
  TABLE .. ALTER c TYPE t` that the engine refuses answered a bare 42000.
  The engine's dtype checks (AlterDomainNode::checkUpdate) are ported
  case for case (`engine_retype_dtype_refusal`), giving DYN 209 *Conversion
  from base type INTEGER to SMALLINT is not supported* with the engine's
  type names and DYN 210 *from a character type to a non-character type*.
  A primary-key column's JRD 218 *Cannot update index segment used by an
  Integrity Constraint* now goes out under the ALTER TABLE wrapper as well.
  `qa/serve-real-retype.sh` (7 cells; the previous binary differs in 6);
  a ddlref cell is promoted.

## 2026-12-16 — a compiled request is kept

### Added
- **THE BLR ROUTE KEEPS ITS COMPILED REQUEST.** `exe_select` built the
  synthetic `FC$SELECT` procedure, compiled it to BLR, read the catalog,
  decoded and parsed the request and ran a dozen shape checks at EVERY
  execution - 70% of a `SELECT 1 FROM RDB$DATABASE`'s CPU. The request
  (or the reason it declined) is now kept per (database, schema
  generation, attachment set, text, described types); only the limbo
  check, the binding and the run happen per execution. Server CPU per
  statement: `SELECT 1` 156 us to 80, a primary-key lookup 210 to 160,
  an indexed `COUNT(*)` 356 to 126.
- The thread-local caches now name their DATABASE as well as its
  generation (`db_cache_id`): a connection thread is pooled across
  sessions and files, and a generation count alone could let one file's
  entry answer another's.
- **A BODY'S `SELECT .. INTO` IS BOUND, AND THE BLR ROUTE ANSWERS IT.**
  It was planned at every step with each variable written in as a
  literal. Where every variable it reads is a declared integer (the
  texts the bound scalars take), it is planned once per text with the
  variables as `CAST(? AS <type>)` and run by the kept compiled request
  (`select_into_bound`); a step the route declines is the literal
  route's, as before. Three things it needed in the executor and the
  ods: a CAST of a parameter keys an index (`keyed_scan`); a row an
  index found is fetched by its pointer page's slot (`fetch_by_recno`
  built a map of EVERY data page of the relation, each decoded, for one
  row); and the B-tree descent and leaf walk start from the page's
  JUMP TABLE where the bound allows (`BtreePage::jump_start` - the walk
  read every node of every page on the way). `qa/bench.sh`: 200 lookups
  in a body 13 ms to 6.8, a join on a primary key 30 to 13.5, a
  correlated EXISTS 20 to 13.4, an UPDATE by key + COMMIT 10 to 1.8.
  `qa/serve-real-boundinto.sh` (13 cells, the INTO contract and the
  indexes of each kind; a guard - the previous binary passes it too).
- **A BARE `?` AS A BUILT-IN FUNCTION'S ARGUMENT** is typed by the
  function, the way the engine's `setParams` callback types an unknown
  argument (SysFunction.cpp): DOUBLE for the trigonometric functions,
  DOUBLE or DECFLOAT(34) by the siblings for ABS / CEILING / EXP / LN /
  LOG / POWER / SIGN / SQRT, LONG for ASCII_CHAR, BIN_SHL, ROUND's scale
  and LPAD's length, the widest exact sibling for BIN_AND and MOD,
  DECFLOAT(16|34) for QUANTIZE and its kin - each slot NOT nullable but
  MOD's, as measured. `SELECT MOD(?, 7)` answers 3 for [10] and a bound
  9.5 is rounded into its LONG slot first; every one of them was refused
  here but COALESCE's. `MOD(CAST(? AS INTEGER), 7)` describes LONG now
  (was INT64). `qa/serve-real-funcparam.sh` (33 cells; the previous
  binary differs in 29).
- RDB$FORMATS is read once per relation while its pages stand
  (`format::scan_formats` memoised, [ods::memo]): every execution of a
  compiled request walked every RDB$FORMATS data page and read a blob per
  format - 12% of a body's lookup step, 3% now.
- **A BODY'S BOUND VALUE READS NO ROW IT DOES NOT NEED.** A PSQL value
  the body grammar cannot hold is answered as `SELECT <value> FROM
  RDB$DATABASE`; bound, it still scanned RDB$DATABASE at every step (the
  relation resolved, its row fetched and decoded, the virtual tables asked
  whether it was one of them) and cloned the whole plan to bind one
  column. A one-column projection over RDB$DATABASE that reads none of its
  fields is now evaluated over no row, its column alone bound
  (`rdb_database_const`). `qa/bench.sh`: the 10000-step loop 61 ms to 18,
  the 200-lookup loop 6.8 to 4.8.

### Fixed
- **TWO DDL OVER-ACCEPTANCES** of the 2026-12-12 re-measure, each of
  which left a schema the engine never writes. `ALTER TABLE .. ADD
  CONSTRAINT .. UNIQUE|PRIMARY KEY` over a set of columns another key of
  the table already keys is DYN 126 on the engine (the set, not the
  order; a multi-clause ALTER fails whole) - CREATE TABLE refused it,
  ALTER wrote the second constraint and its index. And `CONSTRAINT
  <reserved word>` is the parser's -104 at that word: `CONSTRAINT
  CONSTRAINT CHECK (..)` was created here. `qa/serve-real-ddlkeyset.sh`
  (14 cells; the previous binary differs in 10).
- **A NEGATED ZERO LITERAL KEEPS ITS SIGN.** The engine stores `-0` as a
  double literal carrying its text (`blr_literal blr_double "-0"`,
  "-0.00" for `-0.00`), so `CAST(-0 AS DECFLOAT(16))` is -0 and
  `CAST(-0.00 AS DECFLOAT(34))` -0.00; this server folded the minus into
  the integer and answered 0 - on the interpreter, the BLR route and in
  a stored routine. The literal is typed by WHERE IT STANDS: only on a
  DECFLOAT spine (a DECFLOAT cast, a minus, arithmetic, COALESCE, a
  conditional's branch, up to the item or the assignment) does it convert
  as its text; under a VARCHAR cast, a `||` or a comparison it is the
  exact zero ('0', where a computed -0 renders '-0'). dsql emits the
  engine's literal on the spine (a procedure's BLR is the engine's
  length) and the exact zero off it; the interpreter resolves the same
  way. `qa/serve-real-negzero.sh` (12 cells; the previous binary differs
  in 7), and serve-real-dftraps.sh's recorded cell 4 is promoted.
- **A DECFLOAT SPECIAL IS A VALUE A ROW STORES.** `INSERT .. VALUES
  (CAST('Inf' AS DECFLOAT(34)))`, a `-sNaN12` into a DECFLOAT(16), an
  UPDATE's SET of a -Infinity, an INSERT .. SELECT of one, a special into
  a VARCHAR: the engine stores each as written, with `SET DECFLOAT TRAPS`
  armed or not; this server refused all of them at prepare. Three
  refusals went - the constant's wire form, the encoder's signed/
  signalling NaN arm (written before `Dec::Nan` carried sign, signal and
  payload) and the INSERT .. SELECT literal writer (a CAST over the
  special's text reads back). `qa/serve-real-dfspecial.sh` (8 cells; the
  previous binary differs in 6).

## 2026-12-16 — a plan is answered

### Added
- **A STATUS PAGE** (`site/`, GitHub Pages, https://mariuz.github.io/fire-crab/),
  rebuilt by the actions after every run: the verdict of the last run,
  cells and gates agreeing with the engine, unit and engine-in-engine
  tests, the roadmap's phases, the upstream suite's figure, the known
  differences with their reasons, and every gate, searchable.
  `qa/site-data.py` reads a sweep log into the page's data;
  `qa/site-build.sh` carries the other tier and the history over from
  the live page.
- **THE UPSTREAM SUITE AS A WORKFLOW** (`upstream.yml`, weekly and on
  request): FirebirdSQL/firebird-qa at a pinned commit against fire-crab,
  held to a baseline of the ids known to pass (`qa/upstream-passing.txt`,
  912) - red only for a baseline id that fails twice; what passes newly
  is listed. `qa/upstream-report.py` writes the summary and the page's data.
- **OLTP-EMUL, STEP ONE** (`qa/oltp-emul.sh`, `oltp-emul.yml` weekly):
  the workload's database built on both servers. Measured: the engine
  refuses nothing; fire-crab refuses 359 statements and builds 39 of 57
  tables, 5 of 99 views, 28 of 117 procedures.
- **A STATEMENT'S FIXED COST, 8 ms to 0.4 ms.** The first figures on the
  page pointed at it: a prepared `SELECT 1 FROM RDB$DATABASE` took 7.9 ms
  an execute (the engine 0.03 ms). The dsql compiler's catalog walked
  `RDB$FIELDS` once per WORD of the text on every compile; it is one table
  now, held in the metadata cache until DDL (`domain_type_table`). 500
  statements through isql: 4.15 s to 0.42 s (the engine 0.23 s). And the
  wire reads ahead: one `recv` for what arrived, not one per 4-byte field.
- A BODY'S QUERY no longer asks `RDB$RELATIONS` for each FROM item's
  schema at every plan (`relation_schema`, held until DDL): a 200-lookup
  EXECUTE BLOCK loop 47 ms to 13 ms, a correlated EXISTS 140 ms to 23 ms.
- **A SCAN DECODES WHAT THE REQUEST READS.** The executor decoded every
  field of every row it scanned and freed them - two thirds of a
  `COUNT(*)`. Each request tree now names, per stream, the fields its
  expressions read (the engine's csb_fields); a scan decodes those, and a
  MODIFY's or ERASE's stream, a COMPUTED BY column and a trigger's own
  tree keep the whole record (`RequestNeeds`, `FC_EXE_DECODE_ALL=1` turns
  it off). `COUNT(*)` over 20,000 rows 10.3 ms to 8.8.
- GROUP BY finds a row's group by its keys' hash, not by comparing with
  every group (while each key position holds one kind of value): 100
  groups over 20,000 rows 29 ms to 8 (the engine 12). `COUNT(DISTINCT)`
  the same way: 21 ms to 12.6.
- **A PLAN THAT READ ROWS IS KEPT AS A TEMPLATE.** The interpreter folds a
  correlated EXISTS or an `IN (SELECT ..)` into a lookup table at prepare,
  so such a plan was never cached and was made again at every prepare -
  and then the BLR route answered the statement reading the rows itself.
  A later prepare of the same text under the same schema takes the first
  plan for its describe; where the route declines, the plan is made again
  before the interpreter reads it (`plan_or_template`, `replan_template`).
  Correlated EXISTS 68 ms to 20, `IN (SELECT ..)` 18 ms to 2.
  `qa/serve-real-plantemplate.sh` (6 cells: the rows changed between two
  prepares of one text, the route serving and declining; with the re-plan
  removed the two declining cells answer the first prepare's rows).
- THE PLAN LINE is built only for a request that asks for it
  (`isc_info_sql_get_plan` / `_explain_plan`): every prepare walked
  `RDB$INDICES` and the constraints for the index names it prints - a
  third of a key lookup. Primary key lookup 1.2 ms to 0.7, a secondary
  index lookup 2.3 to 0.7 (the engine 0.3).
- **A HASH KEY IS THE VALUE, NOT A STRING.** The executor's semi-join,
  `= ANY` probe, outer-join probe, GROUP BY index and COUNT(DISTINCT)
  set keyed every value as a formatted string (`n42e0`) - an allocation
  and a format per row, a third of a correlated EXISTS's time. The key
  is now an enum of the canonical value (`HKey`), each kind its own
  variant, so no two kinds meet: correlated EXISTS 19.6 ms to 16.3, the
  answers unchanged.
- A body value that keeps the literal route is remembered as such:
  `eval_raw_scalar_bound` no longer plans a refused text again at every
  step.
- **A BODY'S VALUE IS PLANNED ONCE, ITS VARIABLES BOUND.** A PSQL value
  the body's arithmetic cannot hold (a built-in function, a CASE) was
  planned as text at every evaluation with the variables written in as
  literals. Where every variable it reads is a declared SMALLINT /
  INTEGER / BIGINT it is spelled `CAST(? AS <type>)`, planned once per
  text and bound per step (`eval_raw_scalar_bound`): a 10000-step
  `A = A + MOD(I, 7)` loop 358 ms to 56 (the engine 2.5).
- A built-in function whose argument is `CAST(? AS <type>)` - `SELECT
  MOD(CAST(? AS INTEGER), 7) ..`, `SUBSTRING(.. FROM CAST(? AS INTEGER))`,
  `ROUND(CAST(? AS NUMERIC(9,3)), 1)` - was refused at prepare; the cast
  types the slot and the function keeps its own law.
  `qa/serve-real-boundvalue.sh` (20 cells; the previous binary differs
  in 7 of section 2; three older divergences recorded).
- **AN INSERT VALUES ITEM THAT DRAWS INSIDE AN EXPRESSION** -
  `GEN_ID(G, 1) + 10`, `NEXT VALUE FOR S * 2`, two draws in one item, a
  draw beside a subquery - was refused at prepare (only a bare draw was
  converted; `qa/bench.sh`'s INSERT line failed on it). Its draws take
  value slots in the select list's order and laziness rules and the tree
  is evaluated over them at execute (`InsVal::GenExpr`); beside a bare
  draw or an identity column it still refuses (the order of the two kinds
  is unprobed). `qa/serve-real-genexprinsert.sh` (11 cells, the generators
  pinned after each - a duplicate key, an out-of-range value and a
  rollback keep the draw, as the engine does).
- **SPEED ON THE PAGE**: `qa/bench.sh` run three times on the runner
  after every push and every night (the median of each cell), the ratio
  fire-crab / engine per statement and its geometric mean run by run
  (`qa/bench-data.py`).
- Every TAGGED VERSION (`v*`) runs the whole sweep, the upstream suite,
  OLTP-EMUL and the benchmark, and publishes them.
- CI: the ENGINE-IN-ENGINE tests run (the UDR module, the hybrid engine,
  `crates/cxx` with the engine linked - a skip fails the run), and the
  cached engine no longer dies on a symlink into its build tree.
- **THE LEGACY PLAN LINE** (`isc_info_sql_get_plan`, what `SET PLAN ON`
  and `SET PLANONLY` print). Every statement was answered an empty
  string; 308 files of the upstream suite have a plan in their expected
  output. A SELECT over one stored table now says what this server
  does - `PLAN ("PUBLIC"."T" NATURAL)`, `INDEX ("PUBLIC"."I1", ..)`,
  `ORDER "PUBLIC"."I"`, `PLAN SORT (..)` - in the engine's spelling
  (an alias alone when one is written, `"SYSTEM"` for a system table).
  Every other shape still answers nothing.
- The same line for a searched UPDATE and DELETE (the read before the
  write; an aliased target is its alias).
- **THE EXPLAINED PLAN** (`isc_info_sql_explain_plan`, `SET EXPLAIN ON`,
  the driver's `.detailed_plan`, which 57 upstream tests fail on for
  being None) for the part of it with no sort node: `Select Expression`,
  `Filter`, `Table .. Full Scan` or `Access By ID` over a `Bitmap` /
  `Bitmap Or` of `Index .. Unique Scan | Range Scan (full match | lower
  bound: 1/1 ..)`. Unanswered where the tree has a Sort (the engine's
  record and key lengths) or a compound index.
- `qa/serve-real-planline.sh` (57 cells): 31 statements whose line is the
  engine's, 13 whose explained tree is, and 13 RECORDED where the two optimizers choose differently
  - which is the list the line was worth having for: this server uses
  no index for `IS NULL`, an `IN` list, `STARTING WITH` / `LIKE 'x%'`,
  a column qualified by its alias, never two indexes at once, prefers
  the single-column index to the compound one that covers the whole
  predicate, and sorts where the engine walks a bounded index in order.

## 2026-12-16 — the sweep on every push; EXECUTE STATEMENT with its own transaction

### Added
- **CI** (`.github/workflows`): every push and pull request builds, runs
  the workspace's tests and the QUICK TIER of the sweep (the 480 gates
  whose last full run took under 30 s - ten minutes on a four-core
  runner); every night, and on request, the whole sweep. A run is red
  only when the sweep reports news. The reference engine is BUILT FROM
  SOURCE at the commit LI-T6.0.0.2182 was cut from (FirebirdSQL/firebird
  `3e1aacb`) and kept in the Actions cache: no engine binary is
  published or fetched, and the build reports the version the gates
  were measured on.
- What the first runs found, none of it the server's on this client:
  the runner image carries an OLDER `libfbclient` that the python driver
  picked up, and that library cannot attach to fcwire at all (recorded
  in `TODO.md` - a real finding about older clients); one gate reads
  the engine's `src/lock/lock.cpp`; and `svcprops` asked the engine for
  a second shutdown while its service was still "busy" answering the
  first with an error - the gate asks again now.

### Converted
- **`EXECUTE STATEMENT .. WITH AUTONOMOUS TRANSACTION`** and `WITH
  COMMON TRANSACTION` in a routine, with and without parameters and
  `INTO`: `blr_exec_stmt_tran_clone` 1 | 2 after the text, byte for byte
  (a fourth section of `qa/serve-real-routinedecl.sh`). Some fifteen
  refused routines of the upstream suite were this one clause.

- **`CREATE DOMAIN` the way a dump writes it**: `AS` and the type on
  separate lines, each clause on its own. The word `AS` was only read
  before a space, so 75 of the routine files' domains were refused
  outright. **`COMMENT ON [PROCEDURE | FUNCTION] PARAMETER r.p`** (23):
  the parameter's catalog row, procedures before functions when no kind
  is written, and the engine's three "not found" answers. **`1.`** - a
  point with no digit after it - is blr_long in a routine and an exact
  numeric of scale 0 in a select list (`7./2` describes INT128). All in
  `qa/serve-real-ddltail.sh`.

- **DDL privileges**: `GRANT | REVOKE {CREATE | ALTER ANY | DROP ANY |
  ALL} <kind> TO | FROM <users, roles> [WITH GRANT OPTION]` and `ALTER |
  DROP DATABASE` - the statement was refused whole. The
  `RDB$USER_PRIVILEGES` rows are the engine's (letter, `SQL$` name,
  object type, schema; a bare grantee is a role when one exists). The
  rows only: no ACL is written and nothing is enforced - see `TODO.md`.
- **`COMPUTED BY` over exact numerics with a scale**: `(new_salary /
  old_salary) * 100` - the employee script's SALARY_HISTORY, whose
  refusal failed the setup of 18 upstream tests. Scale (the smaller for
  `+ -`, the sum for `* /`), storage (INT128 once a `*` or `/` meets 64
  bits), sub type and precision as measured over a 21-expression
  matrix; the values read the same.
- **An aggregate over an expression in a routine's scalar subselect**
  (`return (select sum(a / b) from t);`), stored BLR the engine's - a
  fifth section of `qa/serve-real-routinedecl.sh`.

### Measured
- The upstream suite, whole, after the above: **914 of 2893 tests that
  ran pass (31.6%)**, from 870 of 2897 (30.0%) a day earlier. The server
  died under three files (`core_5488_running_sttm`, `core_6458`,
  `gh_8673`) and was restarted each time.

### Fixed
- A BARE VARIABLE IN AN INSERT'S VALUES COMPILED: `values (rpad(s, 3))`
  with `s` a local is the engine's -206 "Column unknown". Refused now
  (not yet in the engine's words - the compiler keeps no positions).

### Guarded
- `WITH CALLER PRIVILEGES`, and the FOR form with a transaction of its
  own, stay refused: the first is not what this server does, the second
  its interpreter does not run.

## v0.1.0 — 2026-12-16

The first tagged version: everything converted so far, as the crates'
`0.1.0` has said all along. Where it stands, measured on Firebird
6.0.0.2182:

- **the differential sweep** (`qa/sweep.sh`): 557 gates, 28,950 checks
  the same as the engine; 12 gates recorded red (95 lines: six need an
  engine build this box lacks, six are open);
- **the upstream suite** (`qa/upstream-qa.sh` over firebird-qa): 870 of
  2897 tests pass (30.0%) where the engine passes 2485 of 2899 (85.7%),
  before this version's last entry, which adds seventeen;
- what is refused is refused, not answered wrongly: a statement outside
  the converted surface is an error, and `TODO.md` lists what is left.

## 2026-12-16 — how a routine's declarations are written; a scan that held every record image

The largest group of first refusals in the upstream suite was routine
bodies. A rerun of the 908 failing files that define one, with the
compiler now saying where it stopped (`[dsql] routine refused; the last
statement begun: ..` under `FC_SRV_TRACE`), found 634 distinct refused
routines - 299 of them before any statement: the header.

### Converted
- **A parameter, a return value or a local typed by the catalog**: a
  DOMAIN's name (`P D_DATE`), `TYPE OF <domain>`, `TYPE OF COLUMN
  <rel>.<col>`, and `NOT NULL` on any of them - in procedures, functions
  and EXECUTE BLOCK. The BLR keeps the writing where the engine's does
  (`blr_domain_name` full / type-of, `blr_column_name`,
  `blr_not_nullable`; such an input is read once on entry so that it is
  checked, such a variable starts with `blr_init_variable`), and so does
  the catalog: `RDB$FIELD_SOURCE` the domain or the column's own source
  and no invented `RDB$n`, `RDB$PARAMETER_MECHANISM` /
  `RDB$ARGUMENT_MECHANISM` 1 for `TYPE OF`, `RDB$RELATION_NAME` /
  `RDB$FIELD_NAME` for a column, `RDB$NULL_FLAG`. A domain's NOT NULL
  and CHECK hold the argument as it arrives ("validation error for
  variable "X", value "-3"" at the routine's frame) and every write to
  an output of that domain.
- **`WHEN .. DO` closing the routine's own block** (a procedure's, a
  function's, a trigger's): the handled block in the plain begin's
  place.
- **A function called as a statement** in a routine
  (`RDB$SET_CONTEXT('USER_SESSION', 'K', 1);`): parse.y's
  `exec_function`, an assignment to `blr_null`.
- **`INSERT INTO T VALUES (..)` with no column list** in a procedure
  (triggers had it), and **`SELECT FIRST (n) [SKIP (m)] .. INTO`** - the
  singular select with a row limit, and a parenthesised literal limit.
- `qa/serve-real-routinedecl.sh`: three sections, each a differential
  probe of results and catalog rows, and then THE ENGINE READS BOTH
  FILES' stored BLR - 18 routines, byte for byte.

### Fixed
- **A full scan held every record's image at once.** A row comes off
  the page as its whole declared length - 32 KB for a row of one
  `VARCHAR(32000)` holding a single character - and the executor's scan
  collected all of them before turning any into values: `SELECT
  COUNT(*)` over 20,000 such rows peaked at 644 MB, and the suite's
  `core_2966` (200,000 rows) at 6 GB, where the kernel ended the
  server. The scan now takes one row at a time
  (`tra::visible_rows_each`) and drops the image as soon as the row is
  presented: 22 MB. This is the death the last entry put on
  `core_5647` and `gh_6825` - those were only the tests running when
  the server went; run alone they peak at 51 MB. The runner now records
  what the server holds as each file begins (`rss-<slice>.txt`), which
  is how the real one was found.

### Guarded
- A TRIGGER's local typed by the catalog or declared NOT NULL stays
  refused: the compiler emits the engine's bytes for it, but a trigger's
  frame carries no variable rules and no domain defaults yet, so the
  body would run unvalidated.

### Measured
- Of the 908 files, the distinct routines the compiler refuses fell
  from 634 to 278, and those refused before any statement from 299 to
  one. Seventeen more of their tests pass; most of the rest now reach
  their NEXT refusal (a long tail: `EXECUTE STATEMENT` forms, FOR SELECT
  shapes, `UPDATE OR INSERT`, `SQL SECURITY`, packages).

## 2026-12-15 — the upstream suite, measured honestly; connect triggers, killed connections

### Corrected
- **The first upstream numbers were not fire-crab's.** The suite's plugin
  builds the address it hands the command-line tools (`isql`, `gbak`,
  `gfix`, `gstat`, `fbsvcmgr`) as `<host>:<path>` and never adds the
  port, so with the port set apart in the driver's configuration every
  tool went to the default port - the ENGINE's - and a test driven
  through isql passed on the engine whichever server it was meant for.
  "2133 of 2894 (73.7%)", "392 fail here only" and "41 of them pass
  now", in the two entries below and in commit 4c5efa9, measured that
  mixture. `qa/upstream-qa.sh` puts the port in the host now, and the
  whole suite run again says: **fire-crab passes 870 of 2897 tests that
  ran (30.0%)**. The engine's 2485 of 2899 (85.7%) stands.
- Two tests ran the server out of memory (`core_5647`: DDL by EXECUTE
  STATEMENT in a loop of autonomous transactions, 7 GB; `gh_6825`,
  14 GB) and the kernel killed it - and with it every file behind them
  in their slices, 426 of them. The runner starts a slice's server
  again when it is gone, names the test it died under, and caps its
  address space. Both are open.
- The rig ran its sessions side by side over two things the plugin
  keeps for one: every session removed and re-made the `qa` directory
  under the others, and the cache of empty databases was written with a
  plain copy that a neighbour could read half of ("File size is less
  than expected"). The rig's conftest leaves the directory alone and
  writes the cache beside and renames it.

### Converted
- **A database trigger's body** may hold `IN AUTONOMOUS TRANSACTION DO`,
  `EXECUTE STATEMENT`, `INSERT .. DEFAULT VALUES` and `INSERT .. SELECT`
  (nothing holds a working copy where these fire). An ON CONNECT trigger
  that logs the session - the suite's usual one - REFUSED EVERY ATTACH
  to its database. And such a trigger can be CREATED here: compiled by
  the DSQL compiler (`compile_db_trigger`: no OLD/NEW contexts, the
  first stream is context 0), its BLR the engine's byte for byte.
- `INSERT INTO <t> DEFAULT VALUES` in PSQL, interpreted and compiled
  (`blr_store` with an empty statement).
- **`DELETE FROM MON$ATTACHMENTS`** kills: no WHERE, the attachment id
  compared with `CURRENT_CONNECTION` or a number, the system flag. The
  killed connection's next request answers `isc_att_shutdown` /
  `isc_att_shut_killed`; its row is gone at once. Recorded: the count
  of an unqualified DELETE is two short of the engine's, which counts
  its two system attachments; the killed connection's transaction ends
  when its client next speaks, not at the kill.
- A COLUMN's key or reference naming its index (`ID INT PRIMARY KEY
  USING INDEX T_PK`, `.. REFERENCES P USING DESC INDEX T_FK`): 115
  refusals in the run. A QUOTED domain as a column's type (`P
  "position"`).

### Tests
- `qa/serve-real-kill.sh` (21 checks, three connections of the python
  driver against both servers); `qa/serve-real-suiteddl.sh` (the DDL
  spellings, catalog compared).
- `qa/upstream-refusals.py`: for each test of a traced run, the FIRST
  statement refused, grouped by shape - the list to work from.

## 2026-12-15 — the service manager the suite's plugin drives

### Fixed
- The framing table of the two gbak actions was a subset of the
  engine's, with `include_data` at tag 9 - which is `isc_spb_res_
  buffers`, an int (the string is 19) - and none of the restore's own
  tags. The firebird-driver sends `isc_spb_res_access_mode` with EVERY
  restore, so every restore through it was refused *action 2 has no
  framing for tag 12* (41 refusals in one pass of the upstream suite).
  The table is the engine's now (`ClumpletReader.cpp:309-340`); a
  restore honours read-write and no-replica and refuses, by name, what
  would change the file it makes (page size, buffers, read-only, data
  left out).

### Converted
- `isc_action_svc_get_fb_log`: the server's log as a stream that ends
  (empty: the server logs nothing yet).
- `isc_action_svc_properties`: the shutdown ladder (`shutdown_mode`
  with `force` / `attachments` / `transactions_shutdown`, the old
  `shutdown_db`, `online_mode`, the `db_online` option) through
  `Database::apply_shutdown_dpb`, and page buffers, sweep interval,
  reserve space and access mode through `apply_header_dpb` - the DPB
  route's own functions, so `gfix` asks the same thing either way.

- A restore asked READ-ONLY sets the header's mode on the file it made.

### Tests
- `qa/serve-real-svcprops.sh` (27 checks): one python script - backup,
  restore (over a file, REPLACE, read-only), the shutdown ladder with
  its refusals, online, buffers / sweep / reserve / write mode / access
  mode and what MON$DATABASE says after - against the engine's server
  and fcwire, compared line by line.
- Measured on the 392 tests that failed here only: 41 pass after this
  batch; the refused service starts fell from 123 to 35.
- `FCPY` is set by the box's env file, so the python-driven gates
  (`pydriver`, `services`) RUN in a sweep here; they had been skipping.
  `pydriver` carried a self-expiring record (a mixed UNION chain fc
  refused) that had expired unseen - it is an ordinary cell now.
- `qa/upstream-qa.sh -E` runs the engine side alone into a directory
  that already holds fcwire's results; the rig's conftest lets the
  plugin's removal of the engine's root-made `qa` directory be refused.

## 2026-12-15 — the upstream suite as the measure; users

### Measured
- `qa/upstream-qa.sh` runs FirebirdSQL/firebird-qa (the paper repo's
  `extern/firebird-qa`) against `fcwire`: one pytest per test file, in
  parallel slices each with its own server, a table per test directory
  and the failing ids in a file. First whole run (3111 files, 20 min at
  `-j 6`): **2133 of the 2894 tests that ran pass (73.7%)**; 584 fail,
  177 error, 177 are skipped by the suite. The engine side (`-e`) needs
  a root-made `qa` directory beside the engine's `employee.fdb`; with
  it, **the engine passes 2485 of 2899 (85.7%)** on this box and 392
  tests fail on fire-crab only - the backlog.
- The failures by first cause: the suite's `user` fixture (`CREATE
  USER` - 123 tests), `detailed_plan` answered nothing (113), services
  the plugin calls that are not framed (the server log 22, shutdown,
  backup/restore through the service, trace 28), replication (25).

### Converted
- **Users.** `CREATE / ALTER / CREATE OR ALTER / RECREATE / DROP USER`
  (names, ACTIVE / INACTIVE, TAGS, GRANT / REVOKE ADMIN ROLE, USING
  PLUGIN, IF [NOT] EXISTS, ALTER CURRENT USER), `SEC$USERS` and
  `SEC$USER_ATTRIBUTES` as computed relations, and a LOGIN as the user
  made - SRP against the stored salt and verifier, Legacy_Auth against
  the stored credential. The errors are the engine's vectors. A name
  nobody has is no longer a dropped connection: the exchange runs and
  fails as a wrong password does (`isc_login`).
- `REVOKE ALL ON ALL FROM <grantees>` (`ods::ddl::revoke_all_on_all`):
  each row the grantee holds goes through its own object's REVOKE, so
  the ACLs are recomputed.

### Recorded, not converted
- The security store is the server PROCESS's: nothing is written, a
  restart has only the user the server was started with. Who may run
  the user statements is not checked. A user statement takes effect at
  once, not at commit. The engine's WARNING for a revoke from a grantee
  who holds nothing is not sent (warnings travel with a prepare only).

### Tests
- `qa/serve-real-users.sh` (32 checks, each cell through the engine's
  server and fcwire): the statements and their errors, the two SEC$
  relations, eight logins (right, wrong, replaced, inactive, dropped,
  nobody), REVOKE ALL ON ALL over a table, a column, a procedure, a
  sequence and a role, and `gfix -v -full` on the file after.
- `qa/sweep.sh -x SECS`, the quick tier: leaves out the gates whose
  last full sweep took longer. `-x 30` keeps 496 of 552 gates and 46%
  of the gate time.

## 2026-12-15 — the read-only route's error has its place too

### Converted
- `proc_blr_run` (a procedure that writes nothing, `EXECUTE PROCEDURE`
  from the client): the request keeps its place by the debug blob's
  offsets (`fire_crab_exe::bind_and_execute_marked`) and its error is
  answered `At procedure ... line, col` at once - the second run in the
  source interpreter that recovered the position is not made, and a
  body that interpreter does not run has its position all the same.
  A selectable caller keeps the second run (it is owed the rows
  suspended before the error), as does a call from inside a body.

### Tests
- `qa/serve-real-exeprocwrite.sh` (38 checks): a reading body that
  raises on a line of its own. The existing position gates
  (`psqlerrors`, `callproc`) go through the new path and agree.

## 2026-12-15 — an error's place, from the debug blob

### Converted
- THE `At procedure ... line: L, col: C` OF AN ERROR THE BLR EXECUTOR
  RAISES, without running the body again. The parser keeps every
  statement's BLR offset in the order it met them (`Request::order`);
  `statement_offsets` lays that order over a walk of the tree - checked
  statement by statement, and no position at all where it does not
  hold - so each statement is known by its address; a server's request
  is given the offsets the procedure's `RDB$DEBUG_INFO` maps to source
  (`fb_dbg_map_src2blr`, `debug_positions`) and keeps the last one it
  began (`Failed::at`), which is the engine's `req_src_line` /
  `req_src_column`. `try_procedure_blr_writing` answers
  `EvalErr::AtProcedure` with that place.
- With a place known, a request that raises AFTER ADVANCING A GENERATOR
  is answered here too, its generators made to stand first (the edge of
  the entry below). Without one it is still the source path's whole.

### Tests
- `qa/serve-real-exeprocwrite.sh` (37 checks): the update conflict is
  compared WHOLE now, position line included (it was compared without);
  an error after a sequence's and an identity column's draw - the
  engine's lines, and the next session finds the generators where the
  engine's are. Teeth: not declined.

## 2026-12-15 — generators in a writing procedure

### Converted
- `try_procedure_blr_writing` serves a body that advances generators -
  named (`GEN_ID`, `NEXT VALUE FOR`) and an identity column's: each
  value goes to its page in the statement's copy and is told to the
  innermost window (`exe_generators_stand` -> `burn_generator`), so it
  stands through a rollback and a savepoint undone, as the engine's
  does. Declined: a generator SET pending in the transaction (its draws
  are answered from the transaction's cache, and the request reads the
  page).
- `fire_crab_exe::execute_writing_values` answers a `Failed` on error:
  the error and the generators advanced by then.

### Fixed
- A request that RAISED after an identity column's draw was answered
  with the error and the draw lost (the route asked only whether the
  body NAMES a generator). Such a request is declined whole now - the
  caller recovers an error's position by running the body again in the
  source interpreter, which would draw twice; the source path runs it
  once and draws for itself.

### Tests
- `qa/serve-real-exeprocwrite.sh` (35 checks): a sequence drawn two
  ways and an identity column, rolled back - they stand; committed, and
  under a savepoint undone. Teeth: three served. Edge pinned: a request
  that raises after a draw.

## 2026-12-15 — SELECT from a writing procedure

### Converted
- `SELECT ... FROM` a procedure that writes goes through the executor
  (`try_procedure_blr_writing` with `first_only` false, from the
  selectable site after the read-only route declines): the body is run
  out, every suspended row is the answer, all its writes are written.
  A body that RAISES is left to the source path, which owes the client
  the rows suspended before the error; a row cap (FIRST / ROWS) skips
  the route as it skips the read-only one.

### Tests
- `qa/serve-real-exeprocwrite.sh` (31 checks): `SELECT *`, an ordered
  projection and an aggregate over writing procedures, rolled back and
  committed. Teeth: three served.

## 2026-12-15 — a writing procedure under a savepoint

### Converted
- `try_procedure_blr_writing` serves a call with SAVEPOINTS open
  around it. This server writes a savepoint's records under an id of
  its own, so the request is told the id its work goes under
  (`write_tx` of `execute_writing_values`): a head of THAT id is
  rewritten in place, a head of another id of the attachment's - a
  record written outside the savepoint - gets a new version over it,
  which undoing the savepoint takes away again.
- `tra::version_behind`: the version n steps behind a record's head,
  whole, whoever wrote it. Backing dead versions out no longer declines
  one dead id appearing twice over the version read (a savepoint
  released into its transaction, written over again, all rolled back).

### Tests
- `qa/serve-real-exeprocwrite.sh` (29 checks): procedures under a
  savepoint over writes made outside it, undone to the savepoint and
  carried on; savepoints nested, one released, one undone, the whole
  rolled back; and over what that left. Teeth: twelve calls served.

## 2026-12-15 — the transaction's own version, written again

### Converted
- A server's request writing a record whose head is THE TRANSACTION'S
  OWN version of an earlier statement (`Head::Own`) rewrites it in
  place (`PageOp::Rewrite` - the engine's `VIO_update_in_place`), as it
  does a record it wrote itself; a block of the body undone writes the
  earlier statement's version back (`PageOp::Restore`), not a backout.
  The index entries follow as for any change over the version read;
  the key an overwritten own version alone had is left in the index
  (the engine takes it out when the statement's savepoint is released
  into the transaction's).

### Tests
- `qa/serve-real-exeprocwrite.sh` (25 checks): the same procedure twice
  in one transaction, then procedures over the client's own UPDATE,
  DELETE and INSERT - with a block undone over those records -
  committed; the same rolled back; and again over what the rollback
  left. Teeth: nine calls served.

## 2026-12-15 — a writing procedure that suspends, executed

### Converted
- `EXECUTE PROCEDURE` of a writing body that SUSPENDS is the executor's
  too: `execute_writing_values` takes `halt_at_stall`, the request
  stops at its first output as the engine's does, that row is the
  answer, and what was written up to it is what is written - the
  statements after the first SUSPEND never run.

### Tests
- `qa/serve-real-exeprocwrite.sh` (22 checks): a body with writes on
  both sides of its first SUSPEND; the first row out of a loop inside a
  block with a handler, rolled back and committed. Teeth: three calls
  served.

## 2026-12-15 — the update conflict of a writing procedure

### Converted
- A server's writing request raises the engine's UPDATE CONFLICT where
  the engine does - at the write (`Exec::conflict`, before the change
  is made): over the version the request read lies one committed after
  the reader's snapshot began. It is a runtime error of the request
  (`fire_crab_exe::UPDATE_CONFLICT`), so a `WHEN ANY` of the body
  catches it and the body goes on; uncaught, the server answers
  `isc_deadlock` / `isc_update_conflict` / `isc_concurrent_transaction`
  with the number of the committed transaction. Until now the call was
  declined to the source interpreter.

### Tests
- `qa/serve-real-exeprocwrite.sh` (19 checks): two sessions at once on
  each file - a snapshot that has read, a commit under it, then the
  procedure: uncaught (the conflict's three lines) and caught by the
  body's handler (-7, and the work before the block kept). The engine's
  side goes through the engine's server: an embedded isql holds its
  file alone, and the first version of this cell compared against a
  commit that had silently not happened.

### Harness
- Five gates (`ctxdefault`, `excmsg`, `funcdefault`, `procdefault`,
  `statagg2`) wrote one scratch script, `/tmp/fbhandson/m.sql`, and a
  sweep runs them side by side: sweep 64 had `ctxdefault` run another
  gate's script against one of its two servers (one DIFF, "got" and
  "want" from different scripts). Each has its own file name now; the
  five run together are green.

### Recorded
- The engine's `-At procedure ... line, col` line is missing from the
  uncaught conflict: the position is recovered by re-running the body
  in the source interpreter, which does not run this one. The gate
  compares without that line and says so (TODO: BLR offset -> the
  debug blob's `fb_dbg_map_src2blr`).

## 2026-12-15 — a writing procedure in a transaction that has written

### Converted
- `try_procedure_blr_writing` no longer asks for a transaction that has
  written nothing: the request reads as the transaction (the reader's
  view carries its id) and its page work is replayed under the same
  id. What it still declines there is a record whose HEAD is the
  transaction's own, of an earlier statement (`head_for_write`): the
  engine rewrites such a version in place and the undo of it is the
  earlier statement's, which the request does not know yet. A
  savepoint or a block open around the call is declined as before.

### Tests
- `qa/serve-real-exeprocwrite.sh`, 18 checks: a client's own INSERT and
  UPDATE, then two procedure calls, in one transaction - committed, and
  rolled back; teeth: all four calls served. Edge pinned: the same
  procedure twice in one transaction.

## 2026-12-15 — a dead version backed out before a write

### Converted
- `PageOp::Clear`: at a record's first write, a server's request looks
  at what is at its head (`Exec::head_for_write`). The versions of DEAD
  transactions over the version it read - a rollback's, a failed
  statement's, and one over another where this server's source path
  wrote over a dead version - are backed out first, one by one
  (`dpm::backout`), as the engine does on meeting `tra_dead`
  (`VIO_chase_record_version` -> `VIO_backout`). The index bookkeeping
  (`IndexRefs`) and a savepoint's undo take the version backed out TO
  as the one behind the record. The dead versions' index entries stay,
  as a rollback leaves them.
- With that the relation-wide condition of the first slice (every head
  committed) is gone: a table that has seen a rollback is served.

### Fixed
- A HOLE IN THE FIRST SLICE (6728db8): a SNAPSHOT transaction that had
  read, a record another session then committed a change to, and the
  procedure writing that record - the request read its snapshot's older
  version and would have written over the newer one (the engine raises
  an update conflict). `head_for_write` declines a committed head the
  reader does not see; the gate pins it with two sessions.

### Tests
- `qa/serve-real-exeprocwrite.sh`, 15 checks now: after the rollback,
  a store alone, updates and deletes over the dead versions, a block
  undone over them and rolled back again, and once more over those -
  each the engine's answer. Teeth: nine calls served, two or more
  backing dead versions out. The engine reads fire-crab's file;
  `gfix -v -full` clean.

## 2026-12-15 — the wire server serves a writing procedure through the executor

### Converted
- `fcwire`: `EXECUTE PROCEDURE` of a body that WRITES runs through
  `fire_crab_exe` (`try_procedure_blr_writing`), after the read-only
  route declines and before the source interpreter: the request runs
  against the image under the attachment's reader view
  (`execute_writing_values`), its page work is replayed into the
  statement's working copy under the transaction the statement reserves
  (`apply_writing_under`), and the copy is installed - as every writing
  statement of the server does with its own work. Bodies the source
  interpreter refuses whole (*outside this server's PSQL surface* - a
  loop of INSERTs, ROW_COUNT, nested handlers) are answered now.
- A FIRST SLICE, and its edges are refusals, not guesses - anything
  outside is the source path's as before, with nothing written:
  the transaction has written nothing yet and no savepoint or block is
  open; the body neither suspends nor draws a generator; every page
  operation was followed; and every record of the relations written
  HEADS in a committed version (`dpm::heads_committed`).
- `fire_crab_exe::execute_writing_values`: the typed-argument entry. Its
  page work is followed over a relation as it lies - old versions behind
  the records, stubs of deletes - where the tools' entries still ask for
  a relation with nothing to collect (their files are compared with the
  engine's page for page).

### Tests
- `qa/serve-real-exeprocwrite.sh` (13 checks): two files from one
  script, the same sessions on the engine and through fire-crab -
  committed; read back inside the transaction; a block undone under a
  handler; a second procedure over what the others left; ROLLED BACK;
  an unhandled error. Teeth: the log shows the executor served the five
  calls that write. Both edges pinned. Then the engine reads the file
  fire-crab wrote, and `gfix -v -full` is clean on it.

### Fixed before it shipped
- Sweep 59 caught the route answering a call it had written NOTHING
  for (`serve-real-dblparam`, three cells): a body that only stores,
  over a relation whose page work is not followed, yields a change with
  no page operation and no "lost" mark (`Exec::place` returns None
  there by design - the tools apply such a store another way). The
  route declines a `Writing` with any store that was not placed; the
  new gate pins it by name (cell 7 and its teeth).

### Recorded
- The largest edge: a relation holding the versions of a DEAD
  transaction at the head of its records is declined - and this
  server's own undo of a failed statement leaves exactly those, as a
  rollback does. The engine backs such a version out before it writes
  (TODO).

## 2026-12-15 — a request's work under the caller's transaction

### Added
- `fire_crab_exe::apply_writing_under(file, page_size, writing, tx)`:
  what a request did, written under a transaction the CALLER began and
  will end - `apply_writing` is it under a committed transaction of its
  own. The first piece of the wire server serving a writing procedure
  through the executor: a server's statement runs inside its client's
  transaction, which may yet roll back.

### Tests
- `a_request_written_under_a_transaction_of_the_callers` (live): one
  procedure - updates, deletes, inserts, a block undone, over a table
  with a plain and a unique index - written into three copies under a
  transaction left ACTIVE, made DEAD, and COMMITTED. The engine reads
  the first two as the table was (and by the index), the third as its
  own run of the procedure left it; `gfix -v -full` is clean on all
  three, and each reads the same again after it.

## 2026-12-15 — an INT128 into a DOUBLE, and past INT128

### Converted
- `fire_crab_exe`: an INT128-backed value assigned to a DOUBLE is
  `Int128::toDouble` - its four 32-bit words summed in doubles from the
  top (signed) one down, each step rounding - with the scale divided
  out after (`CVT_get_double`). It was declined.

### Fixed
- `fire_crab_exe`: a sum, a difference or a product past INT128 ITSELF
  raised the bare *integer overflow*; `Int128::overflow` raises it
  under `isc_arith_except`.

### Tests
- `P_WIDE_DBL` (six runs): 270 requests, 266 agree, 4 refused, 67 in
  the error both raise.

## 2026-12-15 — a CAST narrows by the type of what it casts

### Converted
- `fire_crab_exe`: CAST to SMALLINT / INTEGER / BIGINT / a NUMERIC of an
  INT128-backed value (it was *cast to integer unconverted*), and the
  error of any exact value its target cannot hold chosen as an
  assignment's is: of an INT128-TYPED value the integer overflow under
  `isc_arith_except`, of an INT64 one or a text *numeric value is out of
  range*.
- Into a SMALLINT - cast or assigned - an INT128 goes by its INTEGER
  first (`CVT_get_short` over `CVT_get_long`, `Int128::toInteger`): one
  that fits the INTEGER and not the SMALLINT is the conversion's error
  again. The first run of `P_CAST_WIDE` showed it.

### Tests
- `P_CAST_WIDE` - seventeen runs, ten of them errors of the two kinds:
  264 requests, 260 agree, 4 refused, 65 in the error both raise.

## 2026-12-15 — INT128 arithmetic by the node's type

### Converted
- `fire_crab_exe`: arithmetic past BIGINT asks the node's TYPE (its
  descriptor, derived only when an i64 operation overflows): an INT128
  node - a BIGINT factor (`DSC_multiply_result`), an INT128 term - holds
  the value, as the engine's `Int128` does; an INT64 one is the bare
  integer overflow. The product past BIGINT, declined since this
  morning, is computed.
- An assignment that narrows asks the same: an INT128-TYPED value its
  integer target cannot hold - past BIGINT, or `I = A * B` of a BIGINT
  and an INTEGER that merely leaves INTEGER - is `isc_arith_except` +
  integer overflow (`Int128::toInt64` / `toInteger`), a new runtime
  class (`INT128_NARROWED`) a handler catches and the wire server maps
  to the vector it already had (`EvalErr::IntegerOverflowArith`); an
  INT64-typed one stays *numeric value is out of range*.

### Corrected
- The "unexplained" *numeric value is out of range* of a BIGINT *
  INTEGER product recorded this morning was the TEST's: its second
  argument did not fit the INTEGER parameter. The engine's source and
  its answers agree.

### Tests
- `P_MUL_WIDE` (eleven runs: products held and divided back, sums and
  differences over them, narrowed into BIGINT and into INTEGER),
  `P_ARITH_ERR`, `P_NUM_TEXT`: 247 requests, 243 agree, 4 refused, 55
  in the error both raise.

## 2026-12-15 — a number assigned to text

### Converted
- `fire_crab_exe`: an integer or a scaled number assigned to a VARCHAR
  or CHAR variable or output is its text (`integer_to_text`; a CHAR
  pads), where it fits. It was refused - in words the live comparison
  read as an error. One that does not fit (the engine's string
  truncation) is declined, and says *unconverted*.

### Fixed
- `fire_crab_exe`: a value past BIGINT (INT128-backed) narrowed into an
  integer variable raised *numeric value is out of range*; the engine's
  `Int128::toInteger` / `toInt64` raise the integer overflow under
  `isc_arith_except` - and not in every case seen. Declined, like the
  product past BIGINT.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_NUM_TEXT` - 243 requests, 234 agree, 9 refused.

## 2026-12-15 — a product past BIGINT is not an overflow

### Fixed
- `fire_crab_exe`: `A * B` of two integers whose product leaves BIGINT
  raised *integer overflow*. The engine raises nothing there: a BIGINT
  factor makes the multiplication an INT128 one
  (`ArithmeticNode::multiply2`, `FLAG_INT128`), and the product is a
  value - `1.6e19` assigned to a DOUBLE, `2000000000` once divided back
  - until something narrows it, and that is another error
  (`Int128::toInt64`). This executor's integers carry no width, so it
  DECLINES the product now and the typed interpreter answers. Found by
  `P_MUL_WIDE`; the sum and the difference past BIGINT are the engine's
  bare *Integer overflow*, as they were.
- `fire_crab_exe::execute` (the text-argument entry of the CLI and the
  tests; the server binds values): a DATE, TIME or TIMESTAMP argument
  was bound as its text. It is bound as the temporal the string names.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_EXTRACT_ARG` (temporal parameters used directly), `P_ARITH_ERR`
  (division and MOD by nought, a sum and a difference past BIGINT, a sum
  an INTEGER cannot hold - UNHANDLED, the engine's words compared),
  `P_MUL_WIDE`: 238 requests, 231 agree, 7 refused (five of them the
  products), 50 in the error both raise.

## 2026-12-15 — a number beside text, and a CAST that rounds or overflows

### Converted
- `fire_crab_exe`: `||` over a SCALED number - its text is cvt.cpp's
  `integer_to_text` (`0.0050`, `-0.625000`, the point where the scale
  puts it). It ended the request with an error of the executor's own
  wording; a double or a temporal beside text still does not
  concatenate, and says *unconverted* now - a refusal, not an error.
- `fire_crab_exe`: CAST of a scaled value to SMALLINT / INTEGER /
  BIGINT / a NUMERIC of another scale - rounded half away from nought.
  It was *cast to integer unconverted for this value*.

### Fixed
- `fire_crab_exe`: a CAST its integer target cannot hold raised
  *integer overflow* (arithmetic's error); the engine raises the
  conversion's - *arithmetic exception, numeric overflow, or string
  truncation - numeric value is out of range*. Found by `P_CAST_OVF`.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_CONCAT` (integers, scaled values below one, negative, products and
  quotients, EXTRACT's scaled parts beside text) and `P_CAST_OVF`
  (sixteen runs: eight overflow in the engine's words, the others
  round): 220 requests, 218 agree, 45 of them in the error both raise.

## 2026-12-15 — EXTRACT in the executor

### Converted
- `fire_crab_exe`: `blr_extract` (`ExtractNode`) - YEAR, MONTH, DAY,
  QUARTER, WEEKDAY, YEARDAY, WEEK (ISO 8601), HOUR, MINUTE as SMALLINT,
  SECOND as an INTEGER scaled by four and MILLISECOND scaled by one, of
  a DATE, a TIME or a TIMESTAMP; NULL of NULL. A request with EXTRACT
  refused whole before (*value verb 159*). The time zone parts, a value
  with a time zone, and a part its value has not (HOUR of a DATE - the
  engine's error) still refuse.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_EXTRACT` - every part, of a leap day, of year ends whose ISO week
  is the other year's, of 0001-01-01 and 9999-12-31, and the scaled
  parts in sums: 200 requests, 198 agree.
- `qa/serve-real-exeselect.sh`, section 59: the four `EXTRACT(QUARTER
  ..)` cells said the BLR path DECLINES; it serves them now, to the
  engine's answers, and the cells say so. The sweep found it - and that
  `EXTRACT(TIMEZONE_NAME FROM NULL)` was served too: the time zone parts
  refuse at the parse now, before a NULL can answer for them.

### Recorded
- The executor's `||` over a SCALED number (an integer is converted)
  ends the request with an error of its own wording where the engine
  concatenates; and the live test's
  temporal INPUT parameters reach the executor as text (TODO).

## 2026-12-15 — a handler catches what a built-in function refuses

### Fixed
- `fire_crab_exe::is_runtime_error`: an argument a built-in function
  answers with a data exception (a pad to a negative length, a negative
  LEFT / RIGHT count, a DATEADD out of range - the errors this executor
  words as *the engine's 22...*) ended the request past any `WHEN ANY`
  around it, where the engine's handler catches it. It is a runtime
  error now; the text an unhandled one carries is still this
  executor's, not the engine's.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_EXC_FN` - six functions each under a handler, with arguments that
  are fine, negative and zero: 196 requests, 194 agree.
- `qa/svc-stats.sh`: the reference engine refused its statistics
  service in two sweeps of four (both under load, the gate green alone);
  it is asked again, with a NOTE, where it refuses. fire-crab's answer is
  not retried.

## 2026-12-15 — an UPDATE and a DELETE under an open cursor

### Converted
- `fire_crab_exe`: `FOR SELECT .. DO UPDATE ..` / `DELETE ..` - a
  writing loop under another open cursor - runs where no cursor around
  it reads the relation written (named in its rse, or a function
  called there): the engine fetches the outer rows one at a time and
  this executor has them before the first write, which is the same
  unless they read what is written. The rule a store under a cursor
  goes by; where it does not hold the request refuses, as before.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_X_CUR` (a loop that changes, grows, erases and stores in two other
  tables turn by turn, one statement failing under a handler in some
  turns; both tables read back in page order), `P_X_CUR2` (a loop in a
  loop), `P_X_CURSELF` (the cursor reads what is written: refused, the
  second known refusal): 193 requests, 191 agree.

### Recorded
- What was read of the cache's precedence graph for the pinned
  back-version difference (TODO): it is not only pages - a `Record`
  carries a precedence stack from row to row.
- `RPAD` to a negative length is refused with a text of this
  executor's, not raised as the engine's error for a handler (TODO).

## 2026-12-15 — the index counts references

### Converted
- `fire_crab_exe::IndexRefs`: the index entries a request leaves, as the
  engine comes to them. Its index holds an entry twice when a key was
  written twice ("btr.cpp:insert_node() allows duplicate nodes which
  work as an index entry reference counter"), so what is left is what
  was put in (`IDX_store`, `IDX_modify`) less what was taken out: the
  key of a version written over, when the savepoint holding it as undo
  data is released into one that had the record
  (`VerbAction::mergeTo`, `garbageCollectIdxLite` - or at once, on a
  second write under one savepoint, `verb_post`), and the key of each
  version a rollback discards that no staying version has
  (`VerbAction::undo`). `apply_writing` follows the request's page
  work and savepoints (`PageOp::Save`) through it.
- `ods::btw::insert_index_reference`: an entry put in a second time if
  it is there, as `insert_node` does. `insert_index_entry` keeps one,
  and the server's writers go on using it.

### Fixed
- The difference pinned two entries below is gone: a record whose key
  goes away and comes back to its committed version's key is in the
  index twice in Rust's file too.

### Tests
- `a_new_record_goes_where_the_engine_puts_it`: twenty-nine workloads,
  each bare and indexed. New: a key that comes back; keys back and
  forth over five statements and a DELETE; the same under a handler
  with stores and a loop; keys back and forth in blocks that are
  undone; and `undone twice` has its key-returning statement back.
  91097 index entries alike, the engine's duplicates among them.
- PINNED, found by one of these: where a BACK VERSION goes after a
  backout. The engine's `find_space` will not put one on a secondary
  page that would close a circle in the cache's precedence graph
  (`CCH_get_related`), and takes a new page; `ods::dpm` keeps no
  precedences. `a back version stored after a backout, undone` asserts
  the difference (one data page more in the engine's file; the indexes
  the same) until that is converted.
- `FC_ONLY=<part of a name>` runs the workloads so named alone.

## 2026-12-15 — the engine's savepoints, as a request holds them

### Fixed
- A cursor's loop under a block that handles its error kept the rows
  of the turns before the failing one, always. The engine keeps them
  only when nothing had been written before the loop: `ForNode::execute`
  opens a savepoint for the loop when the one under it has changes
  (`Savepoint::hasChanges`), and the handling block rolls back every
  savepoint above its own. Measured with isql (2 rows left, and 1), and
  in the comparison: `P_X_FORSP["1"]` sent 26 messages where the engine
  sends 14.

### Converted
- `fire_crab_exe`: the savepoints the engine opens in a request, kept
  as a stack (`Save`, `SaveKind`) - a `blr_block`'s, a
  `blr_start_savepoint` statement's, a loop's when there are changes
  under it, a trigger's request's (`EXE_start`). One that ends well is
  released into the one under it; the block that handles an error rolls
  back those above its own, a failing trigger its own. An error that
  leaves a block no longer undoes there: the savepoint stays open for
  whoever handles it, as the engine's does.
- The state a savepoint goes back to is no longer a copy of the overlay
  and the change list taken at every block and statement, but a journal
  of what each write replaced.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_X_FORSP` (a loop ended by an error, with and without a write
  before it) and `P_X_FORSP2` (the handler inside each turn, the error
  in a statement that had written): 189 requests, 188 agree.

## 2026-12-15 — the page work of a request, replayed with what it undid

### Converted
- `fire_crab_exe::PageOp`, `Writing`, `execute_writing_whole`,
  `apply_writing`: the executor keeps what it did to the pages in order
  - `DPM_store`, `VIO_modify`, `VIO_erase`, `VIO_update_in_place`, and
  the undoing (`VIO_backout` of a stored record, of a changed one, the
  undo data written back) - and `apply_writing` replays that into the
  file under one transaction. `apply_changes` wrote the records as the
  request left them, so a file it wrote after an undo did not lie as
  the engine's: records stored and taken off their pages again leave
  the next ones elsewhere.

### Corrected
- The entry below said `P_X_UNDO2` undid a block of changes, erases and
  stores. It did not: an error a block HANDLES undoes the statement
  that failed, alone (`BlockNode::execute` rolls back the savepoints
  above the block's own) - both engines agreed on that, and so the
  undo of a change and of an erase had not been compared at all. The
  procedure's block now has a handler that fails too, which undoes the
  block whole, and still agrees; and the layout test below compares
  those paths byte for byte.

### Tests
- `a_new_record_goes_where_the_engine_puts_it` writes through
  `apply_writing`, with six workloads more (each bare and indexed, 50
  runs in all, every one lying the same in both files): a store undone
  statement by statement, an UPDATE undone half way, a block of changes
  and erases undone, records written before the block and again in it,
  two blocks and a statement undone in one request (2179 page
  operations for the 349 changes left). A workload named as undoing
  must have done more to the pages than it leaves.
- PINNED, a difference found by this: the engine's index holds
  duplicate nodes as a count of references
  (`VerbAction::garbageCollectIdxLite`), so a record whose key goes
  away and comes back to its committed version's key has two nodes of
  it; `apply_writing` and `apply_changes` write one. The workload
  `a key that comes back` asserts exactly that difference (forty-nine
  nodes, in the two indexes the column is in) until it is converted.
  It does not need an undo, and was there before this entry.

## 2026-12-15 — an undone change and an undone erase are followed too

### Converted
- `fire_crab_exe::undo_to`, the rest of `VerbAction::undo`: a record
  the request had written before the savepoint is rewritten as it was
  then (the savepoint's undo data, `VIO_update_in_place` -
  `dpm::rewrite`); one first changed or erased since goes back to the
  version behind it (`VIO_backout` - `dpm::backout`, given the old
  version's data from the image the request started on,
  `dpm::whole_image`). With the stores of the entry below, every undo
  is followed, record by record in record-number order.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_X_UNDO2` - a table of twenty-four records over several pages;
  some changed, one stored and one erased before a block in which
  records are grown, shrunk, erased, changed a second time, stored and
  changed; nine more stored; the table read in page order:
  185 requests, 184 agree. (As committed this undid the block's last
  statement alone - see the correction in the entry above.)

## 2026-12-15 — an undone store is followed on the pages

### Converted
- `fire_crab_exe::undo_to`: a statement or a block undone used to end
  what the executor knew of where records lie (the engine takes an
  undone record off its page - `VIO_backout`, `delete_record`). Where
  everything undone is a record stored since the savepoint, each is now
  deleted from the executor's private copy of the pages
  (`dpm::delete_version`, in record-number order), and the records
  stored afterwards go where the engine puts them.

### Fixed
- After an undo every relation the request had stored into - placed or
  not - was marked as one whose scan order is unknown, and refused to be
  read. Only the unplaced are.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_X_UNDO` - a wide table (a few records to a page), an INSERT ..
  SELECT undone half way, more stores, a failing statement undone, and the table
  read back in the order of its pages: 182 requests, 181 agree.

## 2026-12-15 — a double divided by zero raises the engine's error

### Converted
- `fire_crab_exe`: a DOUBLE / FLOAT division by zero raises *arithmetic
  exception, numeric overflow, or string truncation - Floating-point
  divide by zero* (`isc_exception_float_divide_by_zero`), a runtime
  error a WHEN ANY handler answers. It was the executor's oldest
  refusal in the live comparison.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  `P_EXC_DBL` (caught) agrees, `P_EXC_DBLU` (not caught) raises the
  same words: 179 requests, 177 agree, 2 refuse (both of the store
  under a cursor); thirty-seven errors raised alike.
- `qa/exe-run-blr.sh`: the caught double division by zero was pinned as
  a REFUSAL; it is now a check against the engine's answer (-1).

## 2026-12-15 — a store under an open cursor

### Converted
- `fire_crab_exe`: `INSERT .. SELECT` (a `blr_for` with `blr_marks`
  whose statement is a `blr_store`) and a store in the body of a
  `FOR SELECT` run. The engine fetches a row at a time and this
  executor has the rows before the first store - the same thing unless
  a cursor open around the store reads the relation stored into, which
  still refuses (as does a cursor that calls a function, which may read
  anything). A store that is the cursor's own statement keeps the
  counters (`StoreNode::store`: cleared unless the parent is a ForNode),
  so ROW_COUNT after INSERT .. SELECT is the engine's.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  a source, a target with a unique key, a default and a logging
  trigger, five procedures (plain, over a join's aggregate with a
  subquery, FOR SELECT storing once or twice a row, a duplicate half
  way caught, the self-insert): 177 requests, 174 agree, 3 refuse.

## 2026-12-14 — a store fills an identity column

### Converted
- `fire_crab_exe`: an identity column the statement does not assign
  takes its generator's next value (`StoreNode::makeDefaults`,
  `RDB$RELATION_FIELDS.RDB$GENERATOR_NAME`, the generator's own
  increment); BY DEFAULT with a value given keeps the value.
- `execute_writing_generators` returns, with the sends and the changes,
  the generators the request advanced and where each stands;
  `apply_generators` writes them. They are no part of the transaction:
  a statement undone keeps the numbers it took (measured: the engine's
  next row carries on after them, and so does this). `execute_writing`
  refuses a request that advanced one without having said so.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  two identity tables (BY DEFAULT with START and INCREMENT, ALWAYS
  under a primary key) and a procedure that stores into both, around a
  block that fails: 170 requests, 169 agree.

## 2026-12-14 — a relation that refers to itself

### Converted
- `fire_crab_exe`: a foreign key from a relation to its own key is kept
  on both its sides - the key is at once one of the relation's foreign
  keys and one referred to. A node is stored under one that is there
  (or under itself), a node with children is not erased or re-keyed, a
  cascade goes down the tree's levels through the relation's own
  system trigger, SET NULL lets the children go.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  three trees (NO ACTION, CASCADE, SET NULL; a node that is its own
  parent) and seven procedures: 168 requests, 167 agree; thirty-six
  errors raised alike.

## 2026-12-14 — foreign keys of several segments

### Converted
- `fire_crab_exe`: a foreign key of several segments is kept on both
  its sides, acting or not. A child's key with a NULL in ANY segment is
  not verified (idx.cpp, `key_nulls == 0`). Measured against the
  engine, and matched: a unique key with a NULL in one segment is
  nevertheless HELD by a child's key with the same NULL (the parent may
  not go), and one that is all NULL by none.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  three pairs of tables keyed by two segments (one that refuses, one
  that cascades, one to a unique key that takes NULL) and six
  procedures: 150 requests, 149 agree; thirty-two errors raised alike.

## 2026-12-14 — a string assigned to a DATE, a TIME, a TIMESTAMP

### Converted
- `fire_crab_exe::cvt_datetime`: `CVT_string_to_datetime` as the wire
  server already had it (with `civil_of` / `days_of_civil`), moved
  below the server so the executor can use it; the server imports it.
- `coerce_temporal`: a string assigned to a temporal column or variable
  is converted - the engine's spellings, its `conversion error from
  string "..."` for what is none. A string whose meaning depends on the
  clock ('NOW', 'TODAY', a date without its year - found by reading it
  under two clocks) and a year out of range still refuse.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  table TM (three temporal defaults given as strings) and eight runs of
  strings stored and assigned: 131 requests, 130 agree; twenty-five
  errors raised alike, five of them conversion errors.
- `exe::tests::a_string_is_assigned_to_a_temporal`.

## 2026-12-14 — a store gives a column its DEFAULT

### Converted
- `fire_crab_exe`: `StoreNode::makeDefaults` - a column the statement
  does not assign takes its default (the column's own
  `RDB$DEFAULT_VALUE`, else its domain's), converted to the column as
  an assignment is; one it assigns NULL keeps NULL. The defaults are
  there before the BEFORE triggers run. A table with a DEFAULT was
  refused for every store until now. Still refused: an identity or
  generator column, a default this executor does not evaluate, and a
  string given to a DATE / TIME / TIMESTAMP column (the default
  `'2020-01-02'` among them - the string conversion is not made here).
- `parse_default_expr` takes a default only whole (to `blr_eoc`) and
  without a generator or a subquery.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  table DF (ten defaults: INTEGER, VARCHAR, CHAR, NUMERIC, BOOLEAN,
  DOUBLE, a domain's, one over a domain's, one NOT NULL, a trigger
  reading them): 123 requests, 122 agree; twenty errors raised alike.

## 2026-12-14 — a foreign key that sets a DEFAULT

### Converted
- `fire_crab_exe`: ON DELETE / ON UPDATE SET DEFAULT. Its trigger
  declares two variables `blr_column_name` (one `blr_domain_type_of`,
  one `blr_domain_full`) and gives the full one the column's default
  with `blr_init_variable` (`InitVariableNode::execute`): the default
  is read when the relation's triggers are loaded - the column's own
  `RDB$DEFAULT_VALUE`, else its domain's - and evaluated when the
  trigger runs; a column of no default gives NULL. A child given the
  key of the very parent that is going is refused by the engine
  ("Foreign key references are present") and here.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  three SET DEFAULT pairs (a literal default, a domain's, none) and
  three procedures: 121 requests, 120 agree (the one refusal is the
  double division by zero); nineteen errors raised alike.

## 2026-12-14 — foreign keys that act

### Converted
- `fire_crab_exe`: a table whose key a CASCADE or SET NULL foreign key
  refers to is written. The action is a trigger of the system's on the
  table referred to (`RDB$SYSTEM_FLAG` 4, AFTER UPDATE / AFTER DELETE):
  one statement with no `blr_begin` around it, a `blr_for` without
  `blr_marks` over the children with `blr_modify` or `blr_erase` under
  it. It runs as any trigger does, after the user's
  (`RelationNode::makeVersion` lists the user's by sequence, then the
  system's), and the children it writes fire their own - a cascade goes
  down as many levels as there are.
- The keys referred to are verified AFTER the post triggers
  (`Exec::referred_check`; `EraseNode::erase` calls `IDX_erase` there,
  `ModifyNode::modify` `IDX_modify_check_constraints`), which is what
  lets an action take the children away first - and lifts the refusal
  of a referred key together with a user's AFTER UPDATE / DELETE trigger.
- An error that leaves a system trigger carries the engine's stack
  trace: ` -At trigger "S"."CHECK_n"`, and each trigger around it on a
  line of its own.
- Still refused: SET DEFAULT (its trigger declares a variable by the
  column's name), a key several foreign keys refer to (the engine asks
  the first only - an upstream candidate in TODO.md), keys of several
  segments, a relation referring to itself.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  seven tables (parent, cascading child, cascading grandchild, a
  great-grandchild that does not act, a SET NULL pair, a SET DEFAULT
  pair) and nine procedures: 118 requests, 116 agree, 2 refuse
  (the double division by zero and SET DEFAULT); seventeen errors
  raised alike, two of them from two cascades down with both triggers
  named.

## 2026-12-14 — CHECK constraints in the executor

### Converted
- `fire_crab_exe`: a table with CHECK constraints is written. A CHECK is
  two triggers of the system's (`RDB$SYSTEM_FLAG` 3, BEFORE INSERT and
  BEFORE UPDATE) whose BLR tests the negated condition over the NEW
  record and ends in `blr_abort blr_gds_code "check_constraint"`; they
  are loaded with the table's own triggers, named from
  `RDB$CHECK_CONSTRAINTS`, and fired AFTER the user's BEFORE triggers
  whatever their sequence - the first test run had them first, and
  raised for a record the user's trigger was about to put right.
  The error is the engine's: `Operation violates CHECK constraint "C"
  on view or table "S"."T" -At trigger "S"."CHECK_n"`, a runtime error
  a WHEN ANY catches. A foreign key's action triggers still refuse.

### Tests
- `the_engines_executor_against_the_rust_executor_on_one_request`:
  table CK (a column's CHECK, a table's over two columns that takes
  NULL, a BEFORE trigger changing what they judge) and four procedures,
  fourteen runs: 102 requests, 101 agree; fifteen errors raised by both
  executors in the same words, six of them a CHECK's.

## 2026-12-14 — a thinned index page is merged and given back

### Converted
- `garbage_collect` (btr.cpp) in `ods::btw::remove_index_entry`: a page
  a removal leaves empty, with one node, or under a quarter full is
  merged into its left sibling - unless it is the leftmost of its
  level, the first of its parent, or the two would leave less than 256
  bytes free - its node taken out of the parent, the sibling links
  closed over it, the page marked `btr_released` and returned to the
  inventory; then the same asked of the parent. A root left with one
  page under it, above the first level, is replaced by that page
  (`BTR_remove`).

### Tests
- `a_sweep_leaves_what_the_engines_sweep_leaves`: the indexed runs
  compare the page inventory too (they could not before - the engine
  gave index pages back and Rust did not): 24 of 24.

## 2026-12-14 — the server rewrites a transaction's own version

### Changed
- `fcwire`'s UPDATE and DELETE of a record whose newest version is the
  transaction's own (an update: in the same format) write it again
  where it lies - `dpm::modify_first` and `erase_first` go to
  `dpm::rewrite`, as `VIO_modify` and `VIO_erase` go to
  `VIO_update_in_place`. A version per statement was made before: one
  row updated ten times by a block left ten old versions, the engine
  one.

### Tests
- `qa/serve-real-ownversion.sh` (new gate, ten cells): one transaction
  through the engine and through fcwire, then what a reader sees and
  what `gstat -r` counts in the closed file. Eight of the ten were red
  on the count before the change. A rollback and a savepoint undone are
  compared as seen only: fcwire leaves their versions to the collector.
- `dpm::tests::a_writer_without_memory_rewrites_its_own_version_too`.

## 2026-12-14 — a sweep takes the index entries of what it collects

### Converted
- `ods::btw::remove_index_entry` - `BTR_remove` as far as the node: the
  entry (key, record number) out of its leaf, looked for where it
  belongs and, a unique index keeping duplicates in the order they
  came, from the first node with the key onward. `garbage_collect`
  (a thinned page merged into its sibling and released) is not
  converted: the page stays in the tree.
- `ods::gc::IndexGc` - `IDX_garbage_collect` for the sweep: the keys of
  the versions going (a rolled-back insert, an expunged record, the
  versions behind a purged one, a backed-out newest version) less the
  keys of the versions staying, per index, taken out before the page
  work. User relations' plain indexes in their settled state; anything
  that cannot be read or keyed leaves its entries.

### Tests
- `a_sweep_leaves_what_the_engines_sweep_leaves`: the indexed runs now
  require the same entries in all three indexes - 20826 left by either
  sweep (Rust's left 29300 before).
- `btw::tests::an_entry_is_taken_out_of_its_leaf`.

## 2026-12-14 — the sweep's page work is the engine's

### Converted
- `ods::dpm::delete_version` (`delete_record`: `DPM_delete`, then
  `delete_tail`), `backout` (`VIO_backout`'s page work - `DPM_backout`
  where the old version lies whole on the record's page, the old
  version brought forward by `DPM_update` and its copy deleted where it
  does not) and `check_swept`.
- `ods::gc::sweep` decides what goes as before and takes it with these:
  a page's count comes down, its full mark goes at a quarter free, an
  emptied page leaves the relation and returns to the inventory, a page
  left with clean primary versions is marked swept. It used to zero the
  line and leave the rest, and to restore a rolled-back version with
  `ods::dml`'s own placement.
- A purged record no longer keeps `rhd_delta`; a fragmented record's
  old versions are collected (they were skipped).

### Fixed
- A data page marked swept stayed marked when `ods::dml` or a catalog
  patch wrote to it - only `ods::dpm` said otherwise. The engine's sweep
  passes a swept page by, so old versions there were never collected
  and a dead transaction's could outlive the oldest interesting
  transaction moving past them. `dpm::unsweep` runs over the changed
  pages of every image the server installs (the sweep's own excepted).

### Tests
- `a_sweep_leaves_what_the_engines_sweep_leaves`: twelve kinds of
  garbage, four of them rolled back, bare and under three indexes; one
  copy swept by `gfix -sweep`, one by `ods::gc::sweep`: 24 of 24 lie
  the same. Index entries left: 20826 by the engine, 29300 by Rust -
  `IDX_garbage_collect` is not converted, and the test says so.
- `dpm::tests::a_sweep_takes_versions_as_the_engine_takes_them`.

## 2026-12-14 — a detach is answered when the attachment is gone

### Fixed
- `fcwire` answered `op_detach` first and settled the attachment after:
  its open transactions rolled back, its temporary tables' rows purged,
  itself taken off the file's count. A client with its answer could
  attach again before that, be counted as a second attachment, and - the
  purge running only for the last one out - read the PRESERVE ROWS of
  the attachment before it, which then stayed. `end_attachment` and the
  drop of the attachment now come before the answer. Found by the `gtt`
  gate going red once in a loaded sweep.

## 2026-12-14 — a record written twice: `VIO_update_in_place`, `DPM_delete`

### Converted
- `ods::dpm::rewrite` - `VIO_update_in_place`'s page work. A transaction
  writing again a record whose newest version is its own makes no new
  version: the data (or, erasing, a stub) replaces the old on the line
  (`replace_record`), the pieces the old data continued in are given up
  (`delete_tail`), and where the version behind was differences FROM the
  data now going it is stored again whole, beside the record if it can,
  and the differences deleted.
- `DPM_delete` (`delete_line`): the page's count down to its last line
  in use; a page a quarter free no longer full; an empty page out of the
  relation - an orphan straight to the inventory, a named one alone or
  as the last of its extent of eight (until then marked empty).
- `PAG_release_pages`.
- `fire_crab_exe`: a record a request changes a second time, or stores
  and then changes or erases, is followed (`Exec::follow`) instead of
  losing track of where later records go; `apply_changes` does the page
  work change by change, in order.

### Tests
- `a_new_record_goes_where_the_engine_puts_it`: five more workloads -
  updated twice, grown and then cut, updated and then deleted, stored and
  then updated, stored and then deleted - bare and indexed: 38 of 38 lie
  the same, 66448 index entries alike. The first run of "update then
  delete" showed the whole back version going beside the DIFFERENCES it
  replaces where the engine puts it beside the RECORD (`locate_space`
  goes by the record's number).
- `dpm::tests::a_version_of_ones_own_is_rewritten_where_it_lies`.

## 2026-12-14 — triggers fire

### Converted
- `fire_crab_exe`: `EXE_execute_triggers`. A relation's own triggers are
  read from `RDB$TRIGGERS` and parsed (`parse_trigger`: `blr_begin`,
  the declares, the body; context 0 the OLD record, context 1 the NEW,
  `blr_internal_info` 6 the action) and fire around every record a
  request stores, changes or erases, in `RDB$TRIGGER_SEQUENCE` order:
  the BEFORE ones first, whose assignments to NEW are what is then
  validated and written, the AFTER ones once the record is there for
  them to read. Each runs as a request of its own - its variables, its
  contexts, its ROW_COUNT - and what it writes goes through the same
  writes (and fires their triggers). An error in one is the statement's.
  Refused: a system trigger (a CHECK, a foreign key that acts), an
  external one, two of one sequence on one event, one that advances a
  generator, a store into a relation an outer loop is reading, a key
  referred to on a relation with a trigger after UPDATE or DELETE (the
  engine checks it after them).

### Tests
- The request comparison: 87 of 88 agree; `P_TR` and `P_TR_ERR` run
  over a table with seven triggers and read it and its log back.

## 2026-12-14 — a foreign key's index, written; keys of a record stored and changed

### Fixed
- `apply_changes` left an index entry for the key a record was STORED
  with when the same request went on to change it, and every entry of a
  record it went on to erase. The engine has neither: it takes the
  entries no staying version holds away when the later statement's
  savepoint merges into the earlier (`VerbAction::mergeTo`,
  `garbageCollectIdxLite`). Measured: the engine's primary key index
  held 700 entries where Rust's held 849.

### Changed
- `apply_changes` writes a relation with a foreign key's index.

### Tests
- `a_foreign_keys_index_is_written_as_the_engine_writes_it`: 1859
  changes over a parent and a child, 2486 index entries the same as the
  engine's, rows alike in natural order, `gfix -v -full` clean.

## 2026-12-14 — a foreign key, on both its sides

### Converted
- `fire_crab_exe`: `check_foreign_key` / `check_partner_index` (idx.cpp)
  for a foreign key of one segment whose rules do nothing but refuse.
  A child's key stored or changed must be in the index it refers to (a
  NULL is no key), among the records the request sees - a parent the
  request itself stored counts, one it erased does not; a parent's key
  erased or changed must be one no child holds. Both raise the engine's
  error (`violation of FOREIGN KEY constraint "C" on table "S"."CHILD"`
  with `Foreign key reference target does not exist` or `Foreign key
  references are present for the record`, and the key), which a `WHEN
  ANY` answers. Refused: a key that acts (CASCADE, SET NULL, SET
  DEFAULT), of several segments, to its own relation, and a key two
  foreign keys refer to - the engine asks only one of them
  (`idx_foreign_dep`).

### Tests
- The request comparison: 82 of 83 agree, nine in the error both raise.
  `P_F_OK` stores, moves and erases children and parents the allowed
  ways; `P_F_NOTARGET`, `P_F_MOVE`, `P_F_PRESENT`, `P_F_REKEY` each
  once allowed and once refused; `P_F_CATCH` under handlers.
- `qa/serve-real-fkaction.sh` 14b reads `RDB$INDICES` after its DROP so
  the engine has collected the dropped row (red once in a sweep).

## 2026-12-14 — a constraint's error, in the engine's words

### Converted
- `fire_crab_exe`: a duplicate key and a NULL for a NOT NULL column are
  the engine's errors now, not refusals - `ERR_duplicate_error` and
  `print_key` (btr.cpp): `violation of PRIMARY or UNIQUE KEY constraint
  "C" on table "S"."T"` for an index a constraint owns, `attempt to
  store duplicate value ... in unique index "S"."I"` for one it does
  not, each with `Problematic key value is ("COL" = v, ...)` (a number
  plain, a string quoted, a CHAR without its pad, NULL); `validation
  error for column "S"."T"."COL", value "*** null ***"`. They are
  runtime errors (`is_runtime_error`): a `WHEN ANY` answers them, the
  failing statement's writes undone as its savepoint undoes them. A key
  of another type refuses, as before.

### Tests
- The request comparison: 70 of 71 agree, five of them in the error both
  sides raise, compared word for word; `P_T_CATCH` catches a duplicate,
  a colliding UPDATE and a NULL in turn and reads the table after.
- `qa/fblto.c` measures its wait with `CLOCK_MONOTONIC` (the
  `locktimeout` gate's one red cell in a sweep; see TODO.md).

## 2026-12-14 — the executor writes a table with a primary key

### Converted
- `fire_crab_exe`: a relation with a UNIQUE index, a PRIMARY KEY or NOT
  NULL columns is no longer refused outright. Each record written is
  checked as the engine checks it, one at a time: no NULL for a NOT NULL
  column, no key there twice among the records the request sees through
  its own changes (an all-NULL key never counts; a key an earlier
  statement of the request freed is free). A violation is detected and
  the request REFUSES - the engine's error, with the constraint's name,
  is not made here, so no handler is run for it. A foreign key, or a key
  a foreign key refers to, still refuses the write.
- `apply_changes` keeps unique indexes and primary keys (their entries
  are written; the uniqueness is the executor's to have seen to).

### Tests
- The request comparison: 61 of 65 agree. `P_DML` (the UPDATE and DELETE
  over the keyed table that was the standing refusal) and `P_T_KEYS`
  (keys moved, a key freed by a DELETE and stored again, a read after)
  send the engine's messages; `P_T_DUP`, `P_T_NULL` and `P_T_SHIFT` are
  refused exactly where the engine raises its constraint error.
- The placement workloads carry a fourth, unique index: 53209 index
  entries the same as the engine's.

## 2026-12-14 — `store_big_record`: a record longer than a page

### Converted
- `ods::dpm`: `store_big_record` - the END of the record is cut off, a
  page's worth at a time (`Compressor::truncateTail`, `sqz::truncate_tail`),
  onto pages of its own that no pointer page names (`dpg_orphan |
  dpg_full`), each piece compressed afresh and pointing at the one after
  it; the head that is left is stored like any record, `rhd_large` on it
  and `dpg_large` on its page. The tail `fragment` sends on goes the same
  way when it is itself longer than a page. `store_first` and
  `modify_first` no longer fall back to `ods::dml` for such records - the
  server's INSERT and UPDATE of a long record lay it as the engine does.

### Tests
- `a_new_record_goes_where_the_engine_puts_it`: three more workloads -
  records of up to 30000 bytes stored new, incompressible and partly
  compressible, and short records UPDATEd to that length - bare and
  indexed; the comparison now follows every record through all its
  pieces. 28 of 28 lie the same, 40423 index entries alike.
- `sqz::truncate_tail` against `store_runs` / `unpack` at every cut.

## 2026-12-14 — the server's UPDATE and DELETE lay their versions as the engine does

### Changed
- `fcwire`'s UPDATE goes through `ods::dpm::modify_first` and its DELETE
  through `erase_first` instead of `dml::update_record_under` /
  `delete_records_under`: the old version beside its record while the
  reserved room lasts and then on the pages kept for old versions, a new
  version the page cannot take split with its head on the line, an erase
  that fits copying nothing. A version too long for a page whole still
  goes the fragmenting way of `ods::dml`.

## 2026-12-14 — the server's INSERT puts a record where the engine would

### Changed
- `fcwire`'s INSERT stores through `ods::dpm::store_first` instead of
  `dml::insert_record_under`'s first page with a gap: room is kept on a
  page for a back version of each record, a relation of eight pages
  grows by aligned extents of eight, the file is extended ahead of need
  as `ensureDiskSpace` does. A record too long for a page still goes the
  fragmenting way of `ods::dml`.

### Fixed
- `stamp_page_scns` stamped the pages the file was only extended by
  (type 0, no page number): the engine's level-1 `nbackup` carried them
  and the restore laid them at page 0, over the header. Found by the
  `growth` gate.
- `dpm::mark_full` followed the engine one byte past a pointer page
  whose every slot is in use (a panic here; the engine reads whatever
  lies behind its buffer). Found by the `growth` gate.

### Tests
- `qa/serve-real-growth.sh`: the "PIP 0 is spent" cell expected no free
  page left after the PIP boundary is crossed - true of first-fit, not of
  the engine, which given the same rows leaves 187 odd pages between its
  extents (measured). The cell now asks for the last bit taken and fewer
  than 400 pages free.

## 2026-12-14 — `apply_changes` keeps a relation's indexes

### Converted
- `fire_crab_exe::apply_changes`: a relation with indexes no longer
  refuses. A stored record gets an entry in every index (`IDX_store`), a
  changed one a new entry where its key changed (`IDX_modify` - the old
  entry stays for the old version), an erased one none. Plain indexes
  over stored fields - ascending, descending, compound; a unique, a
  key's, an expression or a partial index still refuses, and so does one
  whose CREATE has not committed.

### Tests
- `a_new_record_goes_where_the_engine_puts_it` runs its eleven workloads
  a second time over the table with three indexes: the table lies the
  same by sequence and line, the 38563 index entries of the two files are
  the same keys naming the same record numbers, `gfix -v -full` is clean
  on each file Rust wrote.

## 2026-12-14 — `DPM_update`, `fragment`, `DPM_chain`: a changed and an erased record lie as the engine leaves them

### Converted
- `ods::dpm::modify` / `erase` - the page work of `VIO_modify` and
  `VIO_erase`: the old version stored behind its record
  (`prepare_update`'s `DPM_store` of a `DPM_secondary` record - on the
  record's own page while the room reserved for it lasts, then on pages
  kept for such versions), the new one on the record's line
  (`DPM_update`); `fragment` when the page cannot take the new version
  whole - the head keeps the line with all the room there is, the tail
  goes to a later page; `DPM_chain` for an erase that fits - nothing is
  copied, the old bytes get a new line and the record's line a stub.
- `sqz::truncate` - `Compressor::truncate`, the leading part of a record
  that packs into a given room.
- `fire_crab_exe`: UPDATEs and DELETEs are done in the private copy too,
  so a record INSERTed after them is still placed and the relation can
  be read. `apply_changes` writes through `dpm::modify` / `erase`, and a
  record changed twice once, at its first change, as it ended.

### Tests
- `tests/live.rs`, `a_new_record_goes_where_the_engine_puts_it`: eleven
  workloads now (six new: three UPDATEs - short differences, every row
  outgrowing its page, rows shrinking - two DELETEs, and UPDATE + DELETE
  + 300 INSERTs in one procedure); the relation lies the same in the
  engine's file and in Rust's in all of them.
- The request comparison: 58 of 60 agree; three new requests read a
  table after an UPDATE and a DELETE of half of it and 150 INSERTs.
- Unit tests: an old version behind its record as differences, an
  erase's stub and re-lined old bytes, a fragmented new version read
  back whole; `truncate` against `unpack` at every cut.

## 2026-12-14 — `DPM_store` converted: a new record goes where the engine puts it

### Converted
- **`ods::dpm`** - dpm.epp's store path, function for function, for a
  primary record that fits a page: `DPM_store`, `locate_space` (the page
  of the last store, then the pointer pages from `ppg_min_space` past
  every slot marked full, then a new page), `find_space` (the room
  reserved for a back version of each primary record - `SPACE_FUDGE`; the
  first empty line that is not line 0), `compress`, `mark_full`,
  `extend_relation` (one page, or an extent of eight once the relation
  holds eight) over pag.cpp's `PAG_allocate_pages` and `ensureDiskSpace`.
  What the engine remembers between two stores is `dpm::Hints`.
- `fire_crab_exe`: a request READS a relation after an INSERT into it.
  The record is stored into a private copy of the image and has its
  record number from there (`Change::placed`); `apply_changes` stores
  through `ods::dpm` and fails if a record does not land where the
  request read it. Known while the request has only stored and the
  relation holds nothing a garbage collector could take; otherwise a
  read after the INSERT refuses as before.

### Fixed
- `format::encode_record` left the unused bits of the last NULL-flag
  byte clear; `Record::nullify` sets the whole flag area and a field's bit
  is cleared as it gets a value. Found by comparing record bytes.

### Tests
- `tests/live.rs`, `a_new_record_goes_where_the_engine_puts_it`: five
  INSERT workloads (an empty table, after 300 rows, 5000 narrow rows,
  holes a sweep left, emptied pages) through the engine and through
  `apply_changes`; the relation lies the same in both files - pointer
  slots and bits, every line's offset, length and bytes, the PIP's marks.
- The request comparison: 55 of 57 agree, six new ones reading after up
  to 900 INSERTs (natural order, an aggregate, UPDATE and DELETE of the
  new records).
- `ods::dpm` unit tests: pages fill with the reserve kept and the
  relation grows by aligned extents; an empty line is reused, never line
  0; a scattered page is squeezed with its records intact.

## 2026-12-13 — INSERT in the BLR executor, and its changes written into the file

### Converted
- `fire_crab_exe`: **`blr_store`** - `INSERT .. VALUES` - under
  `parse_writing` / `execute_writing`. The new record joins the change
  list with no record number; ROW_COUNT after it is 1 (StoreNode clears
  the counters outside a cursor's loop). A later UPDATE or DELETE of the
  request finds the records it stored (a writing loop changes each row
  from its own values, so the order they come in decides nothing) and the
  list then holds the record as it ended. Any OTHER read of a relation
  the request stored into refuses: where a new record lies among the
  others is the data page manager's choice. Also refused: a store under
  an open cursor (INSERT .. SELECT), a subquery among the values, a
  relation with a DEFAULT or an identity column.
- **`fire_crab_exe::apply_changes`**: a request's change list written
  into a database image under one committed transaction, through
  `ods::dml` - the new version in place with the old one behind it, the
  erased record's stub, the new record on the first page with room. A
  record changed several times gets its last state alone. A relation
  with an index refuses (the index is not written).
- `ods::format::encode_record`: a record image from its values,
  `decode_record` the other way, for the exact numerics, DOUBLE, CHAR,
  VARCHAR, DATE, TIME, TIMESTAMP and BOOLEAN; `None` for anything else or
  anything that does not fit.

### Tests
- `tests/live.rs`, `the_engine_reads_the_changes_rust_applied`: three
  procedures (UPDATEs and DELETEs over nine column types, 240 INSERTs, a
  record changed twice and erased) run from one file by the engine,
  committed, and by `execute_writing` + `apply_changes` on a copy. The
  engine reads both: the same 721 rows, the same aggregates, and `gfix -v
  -full` is clean on the file Rust wrote. The NATURAL order of the two
  files differs - the reason a read after an INSERT refuses.
- The request comparison: 51 of 53 requests agree with the engine's
  executor, sixteen of them writing (531 changes), among them an INSERT
  that fails inside a handled block after another that stays.

## 2026-12-13 — UPDATE and DELETE in the BLR executor, statement savepoints in the compiler, the batteries in the sweep

### Converted
- `fire_crab_exe`: the searched **UPDATE and DELETE** - `blr_for` under
  `blr_marks` over `blr_modify` / `blr_erase` - and **ROW_COUNT**
  (`blr_internal_info` 5). `parse_writing` admits them and
  `execute_writing` runs them against an OVERLAY: the request's later
  statements read what its earlier ones changed, the changes come back as
  a list (relation, record number, new values or erased), and the file is
  not written. `parse` and `execute` refuse them as before, so no caller
  that serves answers meets a request whose writes it would have to keep.
  - ROW_COUNT is the engine's `AffectedRows`: a cursor opening clears it,
    each fetch counts, a modify or erase raises the write flag and counts
    its records (ForNode / Cursor::fetchNext / ModifyNode / EraseNode).
  - **`blr_start_savepoint`**: what the statement wrote is undone when it
    ends in an error - and ONLY that. A block with a handler rolls back
    the savepoints above its own (BlockNode::execute), so the statements
    that finished before the failing one keep their changes.
  - What refuses: a relation with a trigger or CHECK, a unique or foreign
    key, a NOT NULL, validated or computed column, a view, a temporary,
    external or system table (the write would be more than the record);
    a subquery in the loop's source or assignments, and a write under
    another open cursor (the engine fetches one row at a time and sees
    its own changes); a sort, limit or plan on the loop; `blr_store`; an
    index plan or a tied sort over rows the request wrote.
- Against the engine's executor on the same bytes (`live.request`): 47
  of 49 requests agree, twelve of them writing ones - 501 changes, none
  in the file.

### Fixed
- `fire_crab_dsql` left out the **statement savepoint**. In a block with
  error handlers the engine encloses every statement that writes - and
  EXCEPTION, and EXECUTE STATEMENT - in `begin, blr_start_savepoint, ..,
  blr_end_savepoint, end` (`SavepointEncloseNode::make`), in the action
  and in the handlers. Without it a handler undoes nothing: the engine
  ran the unwrapped BLR of `BEGIN UPDATE .. WHEN ANY DO .. END`, failing
  on its fifth row, to a sum of -53 where its own BLR gave 231. Caught by
  running both BLRs in the engine (`tests/live.rs`), which no byte
  battery cell covered.
- ...and two more the new cells showed: a plain `BEGIN .. END` inside a
  handled block stays a `blr_block` (BlockNode::dsqlPass makes a compound
  statement of it only while no handler is in scope) - it was `begin
  begin`, also as a WHILE's body; and an INSERT whose VALUES hold a
  subquery is enclosed in a savepoint in any PSQL block (CORE-5337).
- `fire_crab_exe`, a window with no PARTITION and no ORDER: its rows keep
  arrival order (WindowedStream gives it a WindowStream straight over the
  buffered source). Breaking the all-rows "tie" by the record moved a row
  with a NULL field to the end - `VAR_SAMP(AMT) OVER ()` sent 1 2 4 5 3.
- `fire_crab_exe`, a sort above a window column of a derived table with
  tied keys refused ("a sort key outside the converted descriptors"): the
  window's frames now carry their map's descriptors.

### Guarded
- `fire_crab_dsql`: `UPDATE OR INSERT` with a subquery among its VALUES
  refuses - the engine compiles the value list twice and the modify's
  copy of the subquery takes contexts of its own.

### Tests
- **The batteries run in the sweep.** `qa/sweep.sh` runs
  `serve-real-*.sh` and nothing else; fourteen batteries beside them were
  run by hand or not at all, and `qa/exe-run-blr.sh` had two red cells
  nobody saw. Each has a door now, `qa/serve-real-battery-<name>.sh`:
  the four `dsql-*-blr` byte batteries, `exe-run-blr`, `blb-gc`,
  `blb-levels`, `evt-semantics`, `lck-reserving-matrix`, `opt-plans`,
  `opt-stale`, `pio-layout`, `svc-info`, `svc-stats`. Three others are
  red alone and stay out, recorded in `TODO.md`.
- `qa/dsql-proc-blr.sh` +23 cells (savepoints, nested blocks, the forced
  savepoint, one refusal), `qa/dsql-trig-blr.sh` +2, `qa/exe-run-blr.sh`
  +7 (ties above a window column, unsorted windows).

## 2026-12-13 — error handlers in the BLR executor

### Converted
- `fire_crab_exe`: **`blr_block`** with `blr_error_handler` - `BEGIN ...
  WHEN ANY DO ... END`. An error the block's statement raises goes to
  the handler and the block is done; rows it sent before the error stay
  sent. Only errors this executor raises as the engine does are caught
  (`is_runtime_error`: integer division and MOD by zero, integer
  overflow, numeric out of range, a string that does not convert -
  every class the wire server surfaces as the engine's own error); a refusal
  ("... unconverted") passes through every handler, so "not converted"
  cannot become a handler's answer. Conditions other than `WHEN ANY`
  refuse.
- Against the engine's executor on the same bytes (`live.request`): 35
  of 37 requests agree, among them a handler at the procedure's top, rows
  sent before the error, a handler inside another's block, and a handler
  inside a FOR loop's body. The two refusals left are a procedure that
  writes and a double division by zero under a handler.
- `qa/exe-run-blr.sh`: six cells for it.

### Fixed before it shipped
- The first cut caught only division and MOD by zero. The sweep's
  `psqlerrors` gate then went red: an integer overflow under `WHEN ANY`
  passed through the handler and the server reported 22003 where the
  engine answers the handler's value. The caught classes are now exactly
  the ones the server surfaces, and the executor comparison has overflow
  and conversion-error procedures.

## 2026-12-13 — a compiled BLR request in the engine, beside fire-crab's executor

### Added
- Snippet `live.request` (`cpp/internal/request.cpp`): database, request
  BLR, parameters -> every message the request sends. `CMP_compile`
  through `JAttachment::compileRequest`, then `EXE_start`, `EXE_send`,
  `EXE_receive` on the engine's `Request`, the message layouts read from
  the compiled `MessageNode`'s `Format` and the values turned to text by
  `MOV_make_string2`.
- `tests/live.rs`
  `the_engines_executor_against_the_rust_executor_on_one_request`:
  fifteen procedures the engine created, their `RDB$PROCEDURE_BLR` read
  off the file by Rust and run by both executors - 27 requests, 711
  messages. 24 requests agree message for message (scans, an index
  lookup, aggregates, GROUP BY, a join, subqueries, CASE, loops, dates,
  doubles, booleans, NULL flags, the end-of-cursor message).
- The same test hands the engine the BLR **fire-crab's compiler** makes
  of each CREATE PROCEDURE text: 14 of 15 compile, 11 to the engine's
  exact bytes, and all 25 runs of fire-crab's BLR in the engine send what
  the engine's own BLR sends.

### Found
- `fire_crab_exe` refuses three of the requests, and says so: a
  procedure that writes (UPDATE / DELETE: "for source is not blr_rse")
  and one with `WHEN ANY DO` (`blr_block`, verb 129); `fire_crab_dsql`
  does not compile the latter either. The test holds the list at exactly
  these, so converting them shortens it.

## 2026-12-13 — the record compressor's write side inside the engine

### Added
- `ods::sqz::runs`, `store_runs`, `packed_length`, `encode_runs` (`pack`
  split into the constructor's decision and `Compressor::pack`'s
  writing) and `unpacked_length` (`Compressor::getUnpackedLength`).
  Snippets `sqz.runs`, `sqz.unpacked_length`, `sqz.layout` and pieces;
  `tests/internal.rs` `record_compression_runs`: 4973 cells - the run
  list and stored length of 412 records (66 stored raw), and the
  unpacked length of each stream whole and cut short.
- **The hybrid engine runs twelve Rust functions**: `Compressor::pack`
  (Rust computes its own run list and compares it with the object's
  before writing - 16612 records on the gate's workload, all agreeing)
  and `Compressor::getUnpackedLength` (7866 calls from `gfix -v -full`).
  Gate: 18 cells.

## 2026-12-13 — index pages carry the engine's jump table

### Converted
- **`generate_jump_nodes`** (btr.cpp) as `ods::btr::JumpTable`, and the
  jump node codec (`IndexJumpNode::getJumpNodeSize`, `writeJumpNode`,
  `readJumpNode`) as `btr::jump_node_size`, `jump_node_header`,
  `read_jump_node`. `btw::encode_page` now writes the table over every
  page it writes - insert, split and bulk build - at the page's
  `btr_jump_interval`, which a new index gets from
  `btr::jump_interval(build_key_length(..))` (`format_first_leaf`,
  `BTR_key_length`, idx.cpp's rounding).
- Compared: `tests/internal.rs` `index_jump_nodes` (504 jump nodes sized,
  written and read back on both sides); `tests/live.rs`
  `the_engines_jump_tables_against_the_rust_generator` (eight indexes the
  engine filled in rising key order: the tables on its pages are
  byte-identical to the regenerated ones) and, in the first live test,
  `btr::check_jump_table` over all sixteen index pages of the engine's
  database plus the intervals of four indexes against `jump_interval`.
- **The hybrid engine runs ten Rust functions**: the three
  `IndexJumpNode` functions joined. Gate: 16 cells.

### Fixed
- Every index page fire-crab wrote had `btr_jump_interval` 0 and an
  empty jump table. The engine read such a page, but its `insert_node`
  takes the interval from the page: with 0 the condition that asks for a
  whole regeneration (`nodeOffset >= BTR_SIZE + size + (count + 1) *
  interval`) holds on every insert, and `generate_jump_nodes` then makes
  a jump node for every node after the first (read off the source;
  the cost was not measured). Pages now carry the
  interval the engine's own build would have chosen; a page read with
  interval 0 (an older file) is rewritten with 512.

## 2026-12-13 — the index node codec against the engine's, and inside it

### Added
- `ods::btr::node_header`, `compute_prefix` - `IndexNode::writeNode` (to
  the key bytes) and `computePrefix`; `btw`'s writer now goes through it.
  Snippets `btn.node`, `btn.prefix`, `btn.layout` and pieces of the same
  names; `tests/internal.rs` `index_nodes`: 1008 nodes written, sized and
  read back on both sides (every flag form, record numbers to 41 bits,
  page numbers to 32, prefix and length to 14) and 400 prefixes.
- **The hybrid engine runs seven Rust functions**: `IndexNode::writeNode`,
  `getNodeSize` and `computePrefix` joined - every index entry the real
  engine writes. Gate: 13 cells.

### Fixed
- `btr::read_node` lost bit 40 of a record number: the fifth byte of the
  number carries 8 bits, not 7 ("allow 41 bit", btn.h). A record number
  of 2^40 read back as 0. Found by `index_nodes`; no gate reached it (a
  table needs about 2^40 record slots first).
- `btw`'s node writer wrote a sixth byte for such a number where the
  engine stops at five.

## 2026-12-13 — record differences converted, written by UPDATE, and running inside the engine; the engine's table scan in a snippet

### Added
- `ods::tra::make_differences`, `make_no_differences`,
  `apply_differences_into` - `Difference::make` / `makeNoDiff` / `apply`
  (sqz.cpp), line for line. `tests/internal.rs`: 392 updated records and
  224 shapes (lengths around the 127-byte literal limit, every-other-byte
  changes, records of other lengths, 27 that overflow the 1024-byte
  buffer) make the engine's exact bytes; piece `diff.make` in `FC_CALL`.
- **The hybrid engine runs four Rust functions**: `Difference::make`,
  `makeNoDiff` and `apply` beside `Compressor::unpack`. The gate's
  workload gained a snapshot that reads versions from before two
  autonomous updates; 10 cells, per-function call counts, no fallback.
- `live.records`: the engine's own table scan (`VIO_next_record`) over a
  `record_param` built in the snippet - against `tra::visible_rows` over
  three formats, deltas, fragments, deletes and an undone statement:
  1458 records, the same number, transaction, format and bytes.

### Changed
- **UPDATE stores the old version as differences** when they are shorter
  than it (`prepare_update`'s rule), with `rhd_delta` on the new version -
  it stored a full copy before. Kept whole: an erase's back version, a
  fragmented one, one of another format or length.
- `gc::purge_row_chain_keeping` no longer holds a purge back for a chain
  with deltas: a chain that goes entirely just goes, and versions KEPT
  for a snapshot are stored again as full images (differences are only
  good against the version they were made from). Without it every
  catalog UPDATE under isql's standing snapshot leaked its old blobs
  (`blobgc`: 5 cells red, measured, before this).

## 2026-12-13 — a live engine context in a snippet; Rust REPLACING a C++ function of the engine; the cross-engine roadmap

### Added
- **Engine code that needs a `thread_db` runs in a snippet**
  (`cpp/fc_cxx_engine.h`, `fccxx::Live`): the engine code linked into the
  test process attaches the database itself through `JProvider`, starts a
  transaction, and `with(...)` binds the thread as `EngineContextHolder`
  does. `Engine::linked(path)` is the same attachment behind `query` /
  `eval`. Snippets: `live.data_pages` (`DPM_data_pages`), `live.btr_keys`
  (every leaf entry, through `CCH` and `IndexNode`), `live.plan` (the
  optimizer). `tests/live.rs`: 12000 leaf entries over four indexes agree
  with `btr::walk_index_leaves` entry for entry.
- **`crates/hybrid` (`fire-crab-hybrid`): Rust in place of a C++ function
  of the real engine.** `qa/hybrid-engine.sh` relinks `libEngine14.so`
  from the engine's own objects with `-Wl,--wrap` per replaced symbol;
  the C++ body stays as fallback and control (`FC_HYBRID=off`). First
  replacement: `Jrd::Compressor::unpack` by `sqz::unpack_into` - every
  record the engine reads. `qa/serve-real-hybrid.sh` (8 cells): same
  bytes with Rust and with C++, 47 000-odd Rust calls and no fallback,
  `gfix` clean, cross-reads, backup on one and restore on the other.
- `docs/cross-engine-roadmap.md`: every Firebird module against its
  fire-crab crate, with how its C++ runs in Rust tests (levels L1-L5) and
  how the Rust gets loaded into the engine to replace it (routes R1 UDR,
  R2 link-time, R3 plugin, R4 provider), state and next step of each.
- `ods::pointer::relation_primary_data_pages` - `DPM_data_pages`: the
  engine's count leaves out secondary and empty pages (30 where the slots
  list 32); `ods::sqz::unpack_into` - `Compressor::unpack`'s own contract
  (a caller's buffer, no allocation).

## 2026-12-13 — engine-internal C++ in Rust tests; record compression is the engine's, byte for byte

### Added
- **A C++ snippet can include ENGINE-INTERNAL source** (`src/jrd/sqz.h`,
  anything in the tree) - the limitation the entry below recorded.
  `qa/fbsrc-build.sh` configures and builds a copy of the Firebird source
  outside its checkout and archives the engine's own objects; with
  `FIREBIRD_BUILD` naming it, `crates/cxx/cpp/internal/*.cpp` is compiled
  as the engine is and linked with them. Engine exceptions and BUGCHECKs
  (wrapped at link time - they need a database to mark) arrive as
  ordinary errors. First snippets: `Jrd::Compressor` (`sqz.pack`,
  `sqz.pack.classic`, `sqz.store`, `sqz.unpack`) and `Jrd::Difference`
  (`diff.make`, `diff.apply`). `tests/internal.rs`: 2060 and 784 cells.

### Fixed
- **`sqz::pack` was not the engine's compressor.** It compressed runs
  from 3 equal bytes and never wrote the 32-bit (`-2`) run form; the
  engine compresses only from `MIN_COMPRESS_RUN` = 8, merges short
  literal stretches, and writes `-2` past 65535. Every stream was valid
  (each side read the other's), but 112 of 412 record-shaped inputs
  packed to other bytes than `Jrd::Compressor`'s, so a record could take
  another size on its data page than the engine would give it. Converted
  line for line from `Compressor::Compressor` / `Compressor::pack`; all
  412 are byte-identical. gbak's own stream keeps its algorithm
  (`sqz::pack_rle3`).

## 2026-12-13 — one engine inside the other; an outer join meets its bucket; a join COUNT(*) takes a `?`

### Fixed
- **PERFORMANCE: the BLR executor's LEFT, RIGHT and FULL joins walked
  every pair of their two sides** - only the INNER arm hashed its step.
  `T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50` over 20000 x 2000 rows:
  15 s, the engine 6 ms. An equality conjunct of the ON that crosses the
  step keys a hash of the side that is not driving now (the left side
  for a RIGHT join), each driving row meets its bucket, and the whole ON
  still decides every candidate pair; a key that does not hash, or is of
  another kind than the bucket keys, walks the side as before. 30 ms.
- **`SELECT COUNT(*) FROM a JOIN b ON .. WHERE x > ?` was refused**
  (*Dynamic SQL Error*) - the count was taken at prepare, before any
  value was bound. It folds at fetch since the entry below, so the `?`
  is answered: in the WHERE, in the ON, over inner, outer and comma
  joins, with the engine's own conversion error for a bad value.

- **`Value::Int128` at a POSITIVE scale multiplied in `i128`**: `i128::MAX`
  at scale 2 overflowed - a panic in a debug build, a wrapped number in a
  release one. The digits and then the zeros, as text, which is what the
  engine's `Int128::toString` gives (`000` for zero at scale 2). Found by
  the first run of `fire-crab-cxx`'s cells, below.
- **The sweep's serial gates took ports from 60004 up - inside the
  kernel's range for outgoing connections** (32768-60999), where any
  client socket can be holding the number: `gendurable`,
  `settransaction` and `concurrency` each lost a sweep to *port 60004
  already in use* and were green alone. They start at 28004 now.

### Added
- **One engine tested INSIDE the other** (docs/cross-engine-testing.md):
  - `crates/cxx` (`fire-crab-cxx`), C++ inside Rust: C++ snippets dropped
    in `cpp/snippets/` and called by name, the client library's own date,
    time, DECFLOAT and INT128 code, and the EMBEDDED engine attached in
    the test process (`Engine::eval("...")`). `cargo test -p
    fire-crab-cxx`: 4705 cells against the Rust pieces, in 3 s. Builds to
    stubs on a box with no Firebird. `fccxx` is its command line.
  - `crates/udr` (`fire-crab-udr`), Rust inside C++: a registry of pieces
    of fire-crab behind ONE UDR function, `FC_CALL(name, a1, a2, a3)`,
    that the real engine runs in its own SQL beside its own code.
    `qa/udr-build.sh` builds `libfcudr.so` and a private Firebird root
    that loads it without root access; `qa/serve-real-udr.sh` (30 cells)
    has the engine count the rows where it and the Rust piece differ, and
    uses a Rust piece in a computed column, a CHECK and an expression
    index.
- `nullsafe`: the two cells recorded as refused (`a JOIN ON ... IS NOT
  DISTINCT FROM ?`, `...a join WHERE`) are answered and pinned.
- `serve-real-outerhash.sh` (62 cells): every outer kind with a residual
  ON term on either side, NULL, text and mixed-scale keys, keys that do
  not hash together, chains, raising residuals, the padded rows
  themselves - and twenty-one parameterised join counts.

## 2026-12-13 — a comma join uses the key its WHERE carries

### Fixed
- **PERFORMANCE: `FROM T A, U B WHERE A.K = B.ID` formed every pair.** A
  comma step has no ON, so its access was built from nothing and the
  WHERE discarded the product afterwards: 22 s over 20000 x 2000 rows,
  where `JOIN .. ON` took 0.3 and the engine 0.1; three tables did not
  return. The WHERE's plain column-to-column equalities across a step's
  boundary are that step's key now - an index probe or a hash, by the
  ON's own rules - and the WHERE stays whole above the join. 0.3 s.
  `serve-real-commajoin.sh` (53 cells: every key kind, NULLs, residuals,
  the shapes that must not be keyed, three and four tables, outer joins
  beside the comma, grouped and ordered): 9 minutes on the binary before
  with four cells timing out, 36 s and 53 OK now.

- **PERFORMANCE: `SELECT COUNT(*)` over a join was counted at PREPARE** -
  every joined row materialised to read its number - and where the BLR
  path then served the statement the join ran twice. The count is the
  join's own fold at fetch now, as the grouped shapes always were: `T A
  JOIN T B ON A.ID = B.ID` over 20000 rows 1262 ms -> 163 (engine 120-
  158), `T A JOIN U B ON A.K = B.ID` 420 -> 98 (engine 89). A count
  taken at prepare was also the count of then, not of the execute.

### Guarded
- `cmpparam`'s one cell binding `'0X2'` to an IN-list element binds
  `'1 2'`: capital-X hex is uninitialised memory in the engine and its
  answer moved in a loaded sweep.

## 2026-12-12 — a second statement on the SAME attachment; eight more gates on one

### Fixed
- **A DML statement's subquery parameter slots outlived it on the
  attachment.** Only a query's plan emptied the registry of slots a
  subquery's own `?` claims; a DML plan publishes its claims and leaves
  them. So `UPDATE U SET TAG = ? WHERE ID = (SELECT .. > ?)` followed ON
  THE SAME ATTACHMENT by `INSERT INTO U VALUES ((SELECT .. > ?), 'n')`
  described TWO inputs for the INSERT and the driver refused to execute
  it. Every gate attached per cell, so none could see it; it surfaced
  the moment `serve-real-inselcond.sh` ran on one attachment (six cells).
  The registry is emptied at every statement the client sends.

### Guarded
- `textcolcmp`, `inselcond`, `tmplike`, `dfnflit`, `i128like`,
  `patternfam`, `numpattern` and `boollike` ask their cells through one
  node attachment and one isql per side: 111 s -> 11, 78 -> 11, 70 -> 6,
  62 -> 4, 62 -> 4, 61 -> 4, 51 -> 4, 27 -> 3, each output byte-identical
  to its per-cell run in the sweep before (twice). `qa/noderun.js` gains
  `qj` (rows as JSON, the message's first line; `fresh` reads back on a
  new attachment) and `qok`; a statement holding a CR, 0x1e or 0x1f
  travels base64 (`textcolcmp`'s control-byte literals).
- NOT moved: `dmlcheck`. On one held attachment the ENGINE itself
  bugchecks (*pointer page vanished from relation list*) a few cells
  after a refused `RECREATE TABLE` over a GTT reference - see TODO.

## 2026-12-12 — four more gates on one attachment a side

### Fixed
- **PERFORMANCE: `resolve_relation` copied the whole relation list to
  find one name**, for every relation of every statement - half the time
  of a small one. The list and a name index are memoised together and
  shared. A 10000-step PSQL loop whose expression is planned per step:
  660 ms -> 364.

### Guarded
- `dblparam`, `fnwhere`, `condpattern` and `textprefix` - four of the six
  slowest gates - ask their cells through ONE node attachment and ONE
  isql per side (`qa/noderun.js` gains `qn`, `qtxn`, `qrb`, `gds`):
  178 s -> 17, 114 -> 18, 102 -> 21, 93 -> 5, each output byte-identical
  to its per-cell run in the sweep before.

Sweep: 532 gates in 1061 s, 26011 OK, the 95 recorded red lines; three
gates red under load only (`nbackup`, `concurrency`, `statagg2` - the
first two on the engine's side), green alone twice each.

## 2026-12-12 — a large IN / NOT IN list is a set

### Fixed
- **PERFORMANCE: `x IN (SELECT ...)` the prepare evaluates was walked key
  by key for every row.** It arrives as one ORed equality per key; a
  conjunct whose every alternative is `col = <key>` is answered from one
  integer, text or exact-numeric set (`ConjShape::Set`), and a filter
  multiplied into every alternative is read once (`ConjShape::Same`).
  `ID IN (SELECT K FROM T)`, 20000 rows over 20000 keys: 5.3 s -> 0.2
  (the engine 0.15).
- **`x NOT IN (SELECT ...)` over 10000 keys did not return.** It is one
  conjunct per key: the row walk searched the group for each one (10^8
  steps a row), the parser copied the growing group per key, and the
  executor walked `<> ALL` row by row. A single conjunction is walked in
  order with its `<>` runs as sets (`ChainStep::NotIn`), grown in place,
  and `<> ALL` over an invariant set is the hash probe `= ANY` has:
  0.2 s, the engine 0.2 - and a text `NOT IN` 0.24 s where the engine
  takes 6.
- the IN list's own de-duplication searched what it had kept linearly -
  two thirds of the time left; it is a set.

### Guarded
- `serve-real-corrprobe.sh` grows to 75 cells: section 5, memberships of
  thousands of integer, scaled and text keys, NOT IN, `<> ALL`, NULLs in
  the column and in the set, trailing blanks, mixed scales.

## 2026-12-12 — a correlated subquery over a large inner set

### Fixed
- **`EXISTS (SELECT 1 FROM T WHERE T.K = U.ID)` was REFUSED** (*Dynamic
  SQL Error*) once T held more than 4096 distinct keys, and so was
  `U.ID IN (SELECT K FROM T)`; with an outer filter ANDed beside it the
  refusal began at 65 keys. Two size caps of the prepare's normal form:
  the additive one is 32768 now, and a product with a single group on
  either side is counted as the addition it is.
- **PERFORMANCE: the executor opened the inner relation whole for every
  outer row.** An index key may be read from an outer stream's field or
  expression (`T.K = U.ID`, `T.ID = U.ID + 19000`: 26 s -> 0.1), and past
  its first eight outer rows an `EXISTS` over a filtered relation is a
  hash probe by the equality's inner side, the whole filter still
  deciding each candidate (an unindexed text key, 2000 over 20000:
  29 s -> under 1).

### Guarded
- `serve-real-corrprobe.sh` (53 cells): keys indexed, unindexed, scaled,
  text, built from an expression; NULL on either side; NOT; residual
  filters; fewer outer rows than the probe waits for; IN / ANY / ALL.
  One cell RECORDS what is still refused - two large memberships ANDed.
- `genrow`'s helper no longer re-runs a statement after an empty answer
  (it advanced the generator twice under load).

Sweep: 532 gates, 25983 OK, the 95 recorded red lines; two gates red
under load only (`genrow` by that retry, `locktimeout` on the engine's
side), both green alone.

## 2026-12-12 — how fast, beside the engine

`qa/bench.sh` asks the question the gates do not: the same statements on
one fixture (20000 rows) under the engine and under fcwire, ms each, the
session cost cancelled. The first run said: a key lookup 8.5 ms (engine
0.3), `G IN (SELECT ...)` 9.3 s (6 ms), a 10000-step PSQL loop 8.5 s.

### Fixed
- **PERFORMANCE: the catalog was re-read for every question, and in an
  executor for every ROW.** `ods::memo` holds the answer of a catalog
  read for exactly as long as the pages it read: a page is an `Arc` a
  writer replaces, so validity is a pointer comparison and nothing is
  invalidated by hand (a commit rewrites a TIP page, DDL a catalog page).
  On it: `relation_columns` of a user table, `list_relations`, the
  executor's `catalog_lookup`, the optimizer's `indexes_of`.
- **PERFORMANCE: the TIP chain and a relation's pointer pages were found
  by reading the type byte of every page of the file, per call.** The
  set of pages of each kind is kept per thread and brought up to an image
  by page identity (an image carries a stamp: same stamp, same bytes).
- **PERFORMANCE: `view_of` walked RDB$RELATIONS for every relation of
  every plan** (17 of 28 samples of a PSQL loop) - held until DDL now.
- **PERFORMANCE: `K BETWEEN a AND b` kept the full scan** where its
  `>= AND <=` spelling used the index (19 ms against 2).
- **PERFORMANCE: a quantified subquery was re-opened - after a deep copy
  of its tree - for every outer row.** One whose stream cannot differ
  between rows is opened once per execution; no query tree is built at
  run time any more (`Exec::open_stream`).
- **PERFORMANCE: a row was deep-copied onto the evaluation stack for
  every row judged** and every scanned row was decoded twice; a field
  read built an owned (relation, name) key. Frames share their row, the
  second decode is gone, the lookup borrows.

Measured after (best of three, a busy box - read the ratio's size, not
its digits): key lookup 1.6 ms, index range 1.8, `IN` subquery 81,
COUNT(*) 12, the PSQL loop 660, 200 lookups in a block 7.4. Sweep: 531
gates, nothing unexpected, 1076 s.

- **PERFORMANCE: every prepare walked all of RDB$PROCEDURES** to learn
  that a table is not a selectable procedure (24 of 60 samples of a key
  lookup). `load_procedure` is held by `db_memo` - the page memo, keyed
  by what the attachment counts as visible.
- **PERFORMANCE: a dropped statement handle was parked forever.** The
  handle just dropped is still current when the next is switched to, and
  its emptied slot was kept - one per statement of the session, walked
  and sorted on every request for `MON$STATEMENTS`. `SELECT 1` after
  4000 statements: 1.2 ms -> 0.5 (engine 0.3).

- **PERFORMANCE: `x IN (SELECT ...)` walked the set for every outer
  row.** An invariant set is hashed once by its side of the equality
  (the join step's key) and probed; the comparison still decides each
  candidate, and a key the hash does not hold keeps the walk. 20000 rows
  over a 19-row set: 81 ms -> 30; over 2000 rows: 346 -> 129.

### Added
- `qa/bench.sh`; `qa/noderun.js` + `qa/noderun.sh` (one node attachment
  per gate side; `cmpparam` 438 s -> ~50 s, output identical).

## 2026-12-12 — a statement on a large catalog; one session per gate side

### Fixed
- **PERFORMANCE: every prepare reloaded every user function.**
  `user_function_sigs` loads each user function with its own pass over
  the catalog, and a prepare asked for it half a dozen times. On a
  database holding a few hundred routines `SELECT 1 FROM RDB$DATABASE`
  took 640 ms (the engine: 10 ms). The answer is memoised per published
  image and transaction - an image is never edited in place, so any
  write, commit or DDL misses - and the same statement takes 23 ms.

### Added
- `qa/session.sh`: one `isql` per gate side instead of one per cell.
  `qa/serve-real-psqlassign.sh` is the first gate on it - 555 cells,
  output byte-identical in both modes, 456-545 s down to 26.5 s.

## 2026-12-12 — the type a client asks a column in

### Fixed
- **WRONG RESULT / BROKEN STREAM: the client's output type was
  ignored.** A client may ask for a column in another type than the
  one described (the legacy XSQLDA coercion: `COUNT(*)` read into a
  long, a date read as VARCHAR); the engine converts each row to it.
  This server sent the column's own bytes regardless: *Error reading
  data from the connection* when the sizes differ, and a wrong value
  in silence when they do not - NUMERIC(9,2) 12.34 asked as a long was
  1234 (the engine: 12), a DATE asked as a long its day number (the
  engine: a conversion error). Of 56 (column type x asked type) pairs,
  49 differed. Each row is now converted as a CAST converts it
  (`out_coercion`), for short / long / int64 at any scale, double,
  float, varying and text targets - rounding, range checks, the text
  spellings and the error messages included.

### Added
- `qa/serve-real-outcoerce.sh` (301 cells) and `qa/fbcoerce.c`, a rig
  that fetches a column in a type of the caller's choosing.

## 2026-12-12 — a parameter bound in its own type

### Fixed
- **A natively bound DECFLOAT or INT128 parameter dropped the
  connection.** The input-message parser knew neither `blr_dec64`,
  `blr_dec128` nor `blr_int128`; an unknown dtype there is a dropped
  connection, because the message length is unknowable. A client that
  binds the described type (fbclient always, node-firebird from 2.27)
  got `ECONNRESET` on `WHERE D34 = ?`. The three are slots now.
- **A DECFLOAT message compares as a DECFLOAT**, whatever the slot was
  described as - the engine's law, measured: `D16 = ?` bound the
  decimal128 12345678901234565 finds no row (its TEXT is narrowed to 16
  digits and finds one), `D16 < ?` bound Infinity answers every finite
  row (the text is a conversion error), `N = ?` bound 9.5 finds nothing
  and `N > ?` orders.
- **A value past INT64 against a NUMERIC(38,s) column** - `W = ?`
  bound `'12345678901234567890.1234'`, as text or as an INT128 - was
  *numeric value is out of range*; it compares exactly now.
- **A native exact value with a fraction against an INTEGER column**
  (95 scale -1) was *Dynamic SQL Error*; it compares exactly now.

### Added
- `qa/serve-real-dfnativebind.sh` (82 cells) and `qa/fbnative.c`, a
  rig that binds one parameter as SQL_DEC34 / SQL_DEC16 / SQL_INT128
  through fbclient, its bytes taken from the reference engine.

## 2026-12-12 — a trigger that moves a key

### Fixed
- **WRONG WRITE: a `BEFORE UPDATE` trigger that moves a referenced
  key made an orphan.** The UPDATE planner narrowed a table's
  foreign-key partnerships to those whose key columns the SET list
  names; a trigger assigning `NEW.<key>` is no part of that list, so
  `UPDATE TP SET Z = 9` under `NEW.ID = 55` moved the parent with a
  child still holding the old key - no check, no ON UPDATE action
  (the engine refuses 23000, or cascades). Under any BEFORE trigger
  every partnership is kept now; the row checks already compare the
  old key with the patched row, so nothing else moves. The same hole
  on the child side (`NEW.PID = 99` to a parent that does not exist)
  closes with it. Recorded in 2026-09 with "nothing in any gate holds
  it"; `qa/serve-real-fktrigkey.sh` (17 cells) holds it.

## 2026-12-12 — what the engine evaluates at open

### Fixed
- **WRONG WRITE: an invariant that raises beside an indexed branch.**
  `WHERE ID > 0 OR 1/0 > 0` on a primary key is 22012 on the engine;
  here the row walk short-circuited at `ID > 0` for every row and the
  statement answered - and UPDATED and DELETED - all of them. The law
  is the engine's ConditionalStream (`Optimizer::generateRetrieval`,
  `Retrieval::matchBoolean`): a conjunct whose alternatives are all
  either indexed or row-independent is retrieved as `PLAN (T NATURAL,
  T INDEX (..))` and the invariant part is evaluated once, AT OPEN, to
  choose - so it raises before any row. Followed exactly, from the
  source and 60 probes: no index under the other branch means no
  inversion and a per-row OR; an unconditional inversion beside it
  wins and the conditional one is dropped; of two conditional
  conjuncts the first written is kept; the condition stops at its
  first TRUE (`Predicate::conditional_open`).
- **WRONG ANSWER: an IN list is evaluated whole.** `1 IN (1, 1/0)`,
  `B IN (100, 1/0)` and `ID IN (1, 1/Z)` raise on the engine
  (`InListBoolNode::execute` builds its lookup from every item); the
  OR this server desugars the list into stopped at the first match.
  Both condition grammars now touch every item that can raise, and
  `exe`'s `blr_in_list` evaluates all of them.
- **The BLR route declines an OR or IN list that no row reached**
  (`exe::run_tracking_or_in`): `exe` evaluates both operands per row,
  so any row raises what the engine raises, but over an EMPTY table
  nothing evaluated and the route answered no rows where the engine
  raises at open.

### Guarded / recorded
- Behind a view or a derived table the retrieval's keys are not in
  hand: `SELECT ID FROM (SELECT ID FROM T) X WHERE ID = 1 OR 1/0 > 0`
  still answers (engine 22012). Recorded in the gate's section 6 with
  the bitmap-OR candidate law.

### QA
- `qa/serve-real-condstream.sh`, 56 cells, with `raises` / `answers`
  checks that fail when the ENGINE's side is not what the cell is
  about - a cell whose point is a raise cannot pass because both
  sides answered. 31 of its cells fail on the previous binary.

## 2026-12-12 — the hypothetical-set ranks in exe; the sweep halved; the roadmap rebuilt

### Converted
- **RANK / DENSE_RANK / PERCENT_RANK / CUME_DIST (..) WITHIN GROUP on
  the BLR path** (`crates/exe`, slice 73): the engine's `RANK_AGG` /
  `DENSE_RANK_AGG` / `PERCENT_RANK_AGG` / `CUME_DIST_AGG` verbs fold the
  group's key tuples and place the hypothetical row among them — the
  rank is 1 + the rows before it, the dense rank 1 + the distinct
  tuples before it, PERCENT_RANK (rank-1)/n, CUME_DIST (rows not after
  it + 1)/(n+1); an empty group answers 1 / 1 / 0 / 1 without ever
  evaluating its arguments; a NULL key is a peer of the zero value
  under the default placement and sits at its end otherwise. RANK and
  DENSE_RANK describe BIGINT, the two fractions DOUBLE.

### Fixed
- **WRONG ANSWER, both executors: the hypothetical argument is CAST to
  its key's type** before it is placed. `CUME_DIST(19.6) WITHIN GROUP
  (ORDER BY B)` over a BIGINT places 20 on the engine (0.8333); here
  it was compared as 19.6 (0.5). Measured laws followed now: a finer
  value rounds half away from zero, a value past the key raises 22003,
  a text longer than the key 22001, a text converts (`RANK('20')` over
  a BIGINT, `RANK('2024-02-10')` over a DATE), a FLOAT key narrows the
  argument to single. The interpreter wraps the argument in the
  server's own CAST to the column's descriptor; `exe` serves only where
  that cast provably changes nothing and declines the rest. Found by
  the first served probe of slice 73 (`qa/serve-real-hypoagg.sh` 5,
  `qa/serve-real-exeselect.sh` 73).
- **An empty group raised its argument's error** in the interpreter
  (`RANK(1/0) WITHIN GROUP (ORDER BY K) FROM T WHERE 1 = 0` is 1 on
  the engine).

### Guarded
- An expression key (`ORDER BY B / 2`, `ORDER BY CAST(F AS FLOAT)`)
  with an argument of another type is refused: the cast target is the
  key expression's descriptor, which is not derived there yet.

### QA
- **`qa/sweep.sh` runs one gate per core** (was a fixed 4): 527 gates
  in 1181 s at `-j 8` on the 8-core box, against ~2500 s at
  `-j 4` — the suite is CPU-bound there, not latency-bound.
- **`qa/known-red.txt`**: the gates a sweep is expected to find red,
  with the count and the reason of each; the sweep's last lines say
  `nothing unexpected` or name what is NEW, MOVED or NOW GREEN, and
  only that sets its exit code. Before, every sweep ended "13 red" and
  a 14th would have been one more line among 115.
- `serve-real-cmpparam.sh` and `serve-real-psqlassign.sh` probe the
  engine and this server CONCURRENTLY (the two sides never share a
  file): 811 s → 340 s and 624 s → 428 s alone, output byte-identical.
  cmpparam no longer brushes the sweep's 900 s per-gate timeout.
- `serve-real-nativecreate.sh` validated this server's files with
  `sudo gfix` and lost 20 cells to *a password is required* on a box
  without passwordless sudo; it validates through the engine's server
  now (71 of 71).
- The sweep appends each gate's block to its log under a lock: at eight
  jobs two gates finishing together interleaved their headers and one
  gate's FAILs were read as another's.
- `qa/probe.sh`: the ad-hoc differential probe (fresh database on the
  engine, a copy for this server, one script on both, `SAME` / `DIFF`)
  as a tool in the repository instead of a scratch file.

### Docs
- **`docs/roadmap.md` rebuilt**: 1.5 MB of slice narrative became
  `docs/roadmap-ledger.md` (frozen, line numbers kept), and the roadmap
  is the plan plus the open backlog, every bullet RE-MEASURED against
  the engine on 2026-12-12: of 184 open bullets 68 are live, 34
  narrowed, 33 were stale (struck in the ledger's closing section), 37
  were notes, 12 could not be probed. `TODO.md` went from 451 lines to
  the actionable list.

## 2026-12-11 — the ordered-set percentiles in exe

### Converted
- **PERCENTILE_CONT / PERCENTILE_DISC on the BLR path** (`crates/exe`):
  CONT interpolates the fused rank `1 + frac*(n-1)` in DOUBLE by the
  interpreter's `mul_add` law (bit-exact: 0.9 over {10,20,30,40,100} is
  75.99999999999997); DISC picks `ceil(frac*n)` keeping its type. NULLs
  drop out and an empty set answers NULL before any fraction check —
  the engine validates once a row is folded, so an out-of-range
  fraction over an empty set is NULL where the interpreter raises.
  Text sorts trimmed with ties by the raw bytes ascending in BOTH
  directions (a directed sort, not sort-then-reverse); a NULLS
  FIRST/LAST byte parses and is ignored (the placement is a no-op once
  NULLs drop).
- **The compiler splits the slice-55 flag** (`crates/dsql`):
  `saw_hypo_agg` now marks only the hypothetical-set verbs (still
  route-declined); the new `saw_percentile` marks the ordered-set pair
  so the server serves the route and stores a routine exe can run. No
  byte change — the proc/view batteries are byte-identical.

### Fixed
- The interpreter's percentile parser takes NULLS FIRST/LAST too,
  fixing its prepare-refusal on a shape the engine serves.

### Gated
- Refusals, all for the interpreter: an out-of-range or non-numeric
  fraction, CONT over a non-numeric order, INT128/DECFLOAT orders and
  NaN sets.
- `qa/serve-real-exeselect.sh` §72 (twelve new cells) plus six flipped
  §55 cells; `qa/exe-run-blr.sh` +11/+5 to 373; one new dsql unit test
  (the flag split) and one new exe unit test (the finish laws).
- Full-sweep recount: 527/527 gates, 25307 OK, 224 DIFF/FAIL lines in
  16 red gates with zero percentile failures; every red triaged to a
  recorded gap, a pre-existing DECFLOAT-param shape, one RDB$CONFIG
  row-count drift, 20 sudo-blocked gfix checks, or sweep load (the one
  timeout reruns 1894/0 solo).

## 2026-08-20 — the sort streams, the build side spills

### Converted
- **`RowStore`** (`extsort.rs`): the hash-join build side kept to the
  budget in RAM and past it in an unlinked file, rows fetched by
  offset - the engine's RecordBuffer over a TempSpace. The hash table
  keeps offsets only; a key the hash cannot serve still falls back to
  the materialised scan.
- **`SortedCursor`**: an ORDER BY fetch over a scan drains into the
  external sort at open and pulls each batch from the merge - the
  result is never a Vec. The `Sort` row source pulls its merge too and
  honours `Flow::Stop`, so FIRST n after a sort ends the delivery.

### Fixed
- The spilling sort's key prefix dropped the key's COLLATION, so a
  collated ORDER BY compared raw once every ordered fetch went through
  the sorted cursor - caught by `serve-real-collate` in the full sweep
  before the commit; the prefix carries `coll` now.

### Gated
- `serve-real-bigsort` coverage counts the sorted cursor's runs; the
  join/sort gate family (join, outerjoin, joinchain, joingroup,
  leftjoinindex, viewjoin, subqindex, fetchbatch, modifiers, window,
  union, recursive, cte, derived ...) green on the new paths.

## 2026-08-20 — the external sort

### Converted
- **`crates/wire/src/extsort.rs`** - sort.cpp's shape: rows buffered to
  `FC_SORT_MEMORY` (64 MiB), the buffer sorted stably by the existing
  comparator and written as a run under `FC_TEMP_DIR` (unlinked on
  creation, TempFile's rule), the runs merged with ties broken by run
  then position. ORDER BY (the `Sort` row source), GROUP BY and
  DISTINCT spill now; DISTINCT's quadratic seen-list is gone. The
  engine's tie order past one run is a merge artefact (measured:
  780-row chunks per tie group) that no gate pins; this sort promises
  the comparator's order with ties in record order, spilled or not.

### Gated
- `qa/serve-real-bigsort.sh` (new, 12): 300,000 rows, a 2 MB budget so
  every query spills; ORDER BY / GROUP BY / DISTINCT / aggregates /
  FIRST+SKIP compared to the engine by digest; fc's tie rule checked
  small vs large; coverage by the trace's run counts and an empty temp
  directory afterwards.

## 2026-08-20 — MERGE

### Converted
- **MERGE** (`Plan::Merge`, StmtNodes.cpp MergeNode): table or derived
  source, ON, MATCHED UPDATE/DELETE and NOT MATCHED INSERT branches with
  AND conditions - the first of the row's kind whose condition holds,
  in declaration order, or nothing; `isc_merge_dup_update` (21000,
  -811) when two source rows reach one target, the statement undone.
  Desugared per source row at execute into the UPDATE / DELETE / INSERT
  planners (the pairs read first against the starting state, the
  engine's one-cursor law); NOT MATCHED renders as `INSERT ... SELECT
  ... FROM RDB$DATABASE [WHERE cond]` so expressions evaluate.

### Fixed
- **An UPDATE over a rolled-back DELETE's stub corrupted the file for
  the engine**: the stub was chained in as a back version - a
  zero-length "full image" the engine took for a record and
  BUGCHECKED on ("wrong record length (183)", vio.cpp:1902). The new
  head links past the stub now (the engine purges the dead version
  before writing). Introduced with the dead-head rule in the DDL
  slice; found by the MERGE probes, pinned as the merge gate's first
  cell.

### Gated
- `qa/serve-real-merge.sh` (new, 17): thirteen `both` cells against
  the engine, the engine reading fc's merged table, gfix, gbak,
  coverage by the trace.

## 2026-08-20 — blob writes over the wire, and RETAIN

### Converted
- **Blob writes**: `op_create_blob(2)`, `op_put_segment`,
  `op_batch_segments`, `op_cancel_blob`; a `blr_quad` parameter binds;
  the temp blob (relation 0, blb.cpp `BLB_temporary`) is materialised
  into the relation's pages at the store (`blb::move`) through
  `crates/blb` (levels 0-2). A temp id opens before the store; an
  all-zero quad is the empty blob; a blob never stored dies with the
  transaction. Before: a blr_quad parameter dropped the connection.
- **COMMIT RETAIN / ROLLBACK RETAIN** as SQL and as ops 50/86
  (tra.cpp retain_context): the handle, the snapshot - now counting the
  retained commits (`Snapshot::committed_own`, TRA_snapshot_state's
  tra_commit_sub_trans) -, cursors, statements, the generator cache and
  the temp blobs stay; every savepoint dies; a retain without work
  burns no id (the tra.cpp:457 fast path, for free from `touched`).
- `isc_invalid_savepoint` (3B000) for a ROLLBACK TO / RELEASE of a mark
  that is not there.

### Gated
- `qa/serve-real-blobwrite.sh` (new, 8): the same node script against
  both servers, then the engine reads fc's blobs (lengths, content, the
  level-1 tail, the binary bytes), gfix and gbak.
- `qa/serve-real-retain.sh` (new, 8): SQL cells on both, the
  two-attachment snapshot law through node's commitRetaining /
  rollbackRetaining, Next advancing only for retains with work.

## 2026-08-20 — first updater wins, and a schema is its transaction's

### Converted
- **First-updater-wins on a relation** (CacheVector.h `newVersion` →
  `isAvailable` OCCUPIED): an ALTER or DROP of a relation another
  ACTIVE transaction holds an uncommitted version of refuses at once -
  no wait, even under WAIT - with the engine's vector
  (`unsuccessful metadata update` / `ALTER TABLE @1 failed` /
  `newVersion: table N is used by transaction M`; a DROP says `table
  id=N busy in another thread`). DML, reads and index DDL beside it
  are unaffected, as measured. The write side is no longer held for a
  DDL transaction's life.
- **Per-transaction schema visibility**: a thread-local reader view
  (`tra::ReaderViewGuard`) set from the attachment's own ids makes the
  catalog readers owner-only - another transaction's uncommitted
  CREATE TABLE is unknown to name resolution - while DDL statements and
  the unique-key check read wide (the second CREATE says "already
  exists"). The shared metadata cache is bypassed by an attachment
  with uncommitted DDL and invalidated at its commit.

### Gated
- `qa/serve-real-ddltx.sh` 22 → 32: nine two-transaction cells driven
  identically against the engine (a background holder, a foreground
  second transaction, ids normalised), the recorded visibility
  boundary now an equality, coverage by the trace's refusals.

## 2026-08-20 — OIT is one below the first interesting id

### Fixed
- **Rolled-back rows came back after the engine's sweep.** fire-crab
  wrote `hdr_oldest_transaction` AT the first non-committed id; the
  engine's `transaction_start` writes it one BELOW (`--oldest`,
  tra.cpp). With a dead final writer D and OIT = D the engine's sweep
  skipped D's versions, advanced OIT past D, and everything below OIT
  is assumed committed - 200 rolled-back rows resurrected. Measured
  with the header patched by hand: OIT = D - 1 and the sweep collects.
  Pre-existing, bisected against the previous commit; found by the
  full sweep (`serve-real-undo`). `update_oldest` applies the rule,
  monotonic like the engine's.
- The recorded "one display slot apart" convention claim was wrong:
  `hdr_next_transaction` is the highest id assigned on both sides.

### Gated
- `serve-real-undo` 16/16 again; `serve-real-oldesttx` rewritten to
  one shared `last = Next` definition - fc and the engine answer the
  same (1 0 0) triple on the committed and dead-final-writer
  scenarios; the dead-mid-writer divergence (engine undoes and marks
  committed, fc leaves `tra_dead`) re-pinned at (2 0 0) vs (1 0 0).

## 2026-08-20 — DDL is the transaction's

### Converted
- **A DDL statement's catalog rows carry the user transaction's id**
  (`Image::ddl_tx`), so ROLLBACK / ROLLBACK TO SAVEPOINT / a failing
  autonomous block undo DDL by transaction state, as the engine does
  (DdlNodes.epp STOREs under the user transaction). The catalog
  readers step past DEAD and LIMBO versions (`catalog_image`); the
  unique-key liveness test is MVCC-aware. The settled residue a
  rollback must undo by hand is journaled per undo window
  (`DdlResidue`: a created relation's storage, a created index's tree
  and root slot, tx-0 `RDB$PAGES` rows) and COMMIT's work is deferred
  (`DdlDeferred`: a dropped relation's pages, a dropped index's
  `irt_drop`) - dfw.epp's shape. Gone: the whole-image undo of DDL,
  the savepoint's write-side hold, the autonomous-over-DDL refusal,
  the `op_prepare`-over-DDL refusal (kept only for a pending DROP).

### Fixed
- **A second DROP after a rolled-back DROP failed** ("target is not a
  live primary record version"): a DELETED head whose transaction is
  dead is now chained over like any version (VIO_modify leaves dead
  versions to the collector).
- **Deferred DDL work lost at COMMIT**: the window stack was
  reset ahead of `commit_tx`; the deferred DDL work is stashed across
  the reset now.

### Gated
- `qa/serve-real-ddltx.sh` (new, 22): same scripts against the engine
  and fire-crab on twin databases, fc's file validated by `gfix -v
  -full` after every section, written into and swept by the engine;
  coverage by the server's own trace.

## 2026-08-20 — the file grows the engine's way

### Converted
- **The page allocator crosses its walls** (`ods::dml::allocate_page`,
  `extend_relation`, `ensure_tip_for`): a relation's SECOND POINTER
  PAGE (`ppg_eof` moved, `ppg_next` linked, the `RDB$PAGES` row
  `DPM_scan_pages` needs), the SECOND PIP at `n·pagesPerPIP − 1`
  minted all-free, the SCN INVENTORY PAGE reserved at every
  `pagesPerSCN·N` and every page's era stamped in ITS slot on the SCN
  page that owns it, and the SECOND TIP minted by the first id of its
  range with its `RDB$PAGES (0, pag_transactions, seq, page)` row.
  Before: "pointer page full" at ~13 MB per table, page 2041 handed
  out as DATA at ~16 MB (an engine `nbackup -B 1` reads the SCN slots
  and would have MISSED fc's late pages), "transaction id beyond the
  TIP chain" at 32,688 ids, "first PIP exhausted" at ~510 MB.
- **`pip_used` is a high-water mark** (`PAG_last_page` sizes the file
  by it; `PAG_release_page` never lowers it) — fc decremented it on a
  release.

### Fixed
- **`DECLARE I INTEGER = 0;` dropped its initialiser** — a `WHILE (I <
  N)` body ran zero times and reported success (found probing the
  growth gate). Initialisers now run as the assignments they are
  (`declared_var_inits`); one outside the surface refuses the body.

### Gated
- `qa/serve-real-growth.sh` (new, 32): fc crosses each wall and the
  ENGINE reads the result (count, `gfix -v -full`, a write of its own
  on the new structure, a level-1 nbackup chain over fc's late pages,
  restored and counted); the engine-grown twin read and extended by
  fc; coverage checks read the page types at the predicted numbers.
- `docs/roadmap.md` rewritten from the survey of what the engine still
  has that fire-crab does not; the old narrative is
  `docs/roadmap-history.md`, with fifteen stale "still to do" claims
  retired in the new file.

## 2026-08-08 — an aggregate says its source's type

### Converted
- **MIN and MAX describe their SOURCE column's type** — over an
  INTEGER they announce 496 LONG, over a SMALLINT 500 SHORT — where
  every `Plan::Scalar` used to announce the fold's own BIGINT (581).
  Measured shape by shape: SUM and AVG genuinely widen to INT64;
  **COUNT is INT64 and the one aggregate the engine announces NOT
  NULLABLE** (580 even); an aggregate inside arithmetic widens. The
  plan carries a `ScalarTy` now, the describe builds from it, and
  **the announced type decides the wire slot** — a MAX that said LONG
  travels in XDR's 4-byte slot, because saying one thing and sending
  another desyncs every driver.

### Gated
- `qa/serve-real-aggdescribe.sh` (new, 8): the SQLDA_DISPLAY lines and
  the fetched rows compared together, per shape.

## 2026-08-09 — no waiting

### Converted
- **TPB NO WAIT** — the last of W4. A WAIT transaction that meets a row
  another ACTIVE transaction holds blocks until that one ends (the lock
  manager, unchanged); a NO WAIT transaction does not block — the
  engine raises the update-conflict AT ONCE, naming the blocker, the
  SAME `deadlock / update conflicts with concurrent update / concurrent
  transaction number is @1` vector as a committed conflict, and the
  same under BOTH isolations (measured). `isc_tpb_nowait` is read from
  the TPB at op_transaction onto the connection's `wait` flag, and
  `with_conflict_wait` short-circuits to `EvalErr::UpdateConflict` when
  it is set instead of dropping the write side and waiting.

### Boundaries recorded
- `isc_tpb_lock_timeout` (wait N seconds, then the conflict) is still
  read as plain WAIT — its own slice.

### Gated
- `qa/serve-real-nowait.sh` (new, 3): NO WAIT under both isolations,
  differential against the engine through a rig that holds one
  transaction's write open while another (NO WAIT) hits the row.

## 2026-08-09 — the write that came too late

### Converted
- **UPDATE conflict under snapshot** — the write half of snapshot
  isolation. A snapshot transaction reads a stable view (the increment
  before), and it may NOT write over a row another transaction
  committed AFTER its snapshot began: the engine answers `deadlock /
  update conflicts with concurrent update / concurrent transaction
  number is @1`, and fire-crab emits the same three-item vector now.
  The rule is uniform — measured across UPDATE-over-update,
  DELETE-over-update and UPDATE-over-a-committed-delete, all the same
  vector — so the check is one place: in the DML target walks, once a
  row matches the filter through the snapshot view, its PRIMARY chain
  head is inspected, and if that head's transaction is committed, not
  the reader's own, and outside the snapshot, the write is refused. An
  ACTIVE (uncommitted) head is the WAIT case still, left to the lock
  manager; READ COMMITTED never conflicts.

### Gated
- `qa/serve-real-updateconflict.sh` (new, 5): the three conflict shapes
  differential against the engine (the concurrent-transaction number
  normalized, since ids differ per server) and the read-committed
  no-conflict; the full sweep proves the DML write path did not move.

## 2026-08-09 — a stable view

### Converted
- **SNAPSHOT isolation** — the engine's default, and isql's, and the
  one fire-crab never had: a transaction sees the database as of its
  START, not the latest committed. Every read before this answered
  read-committed ("what is committed WHEN I read"); now a transaction
  opened with `isc_tpb_concurrency` captures a snapshot at
  op_transaction and holds it — a row another transaction commits
  afterwards stays invisible until a FRESH transaction. `isc_tpb_read_committed`
  keeps the old rule. Measured against the engine with a two-attachment
  rig: SNAPSHOT answers 2 / 2 / 3 (start, after a concurrent commit, a
  fresh transaction), READ COMMITTED 2 / 3 / 3 — fire-crab now matches
  both.
- The snapshot is `(limit, active)` captured from the inventory:
  `limit = hdr_next_transaction + 1` (the field holds the highest id
  ASSIGNED, since `begin_active_tx` hands back that + 1 — an off-by-one
  a fresh transaction's blindness to the last commit caught), `active`
  = the ids still uncommitted below it. A version is visible iff it is
  the reader's own, or committed AND `tx < limit AND tx ∉ active`.
  Threaded through the two visibility walks and carried on the
  connection's `Database`, so every client read inherits it;
  constraint checks stay read-committed (uniqueness sees all committed
  rows, not the snapshot — the engine's rule).

### Boundaries recorded
- A read INSIDE a PSQL body still answers read-committed (the
  autonomous-block-visibility check in serve-real-autonomous.sh holds:
  engine 0, fire-crab 1) — the body path does not yet carry the
  transaction's snapshot, its own slice. Concurrent WRITE conflicts
  (update-conflict, table stability) are unconverted too.

### Gated
- `qa/serve-real-snapshot.sh` (new, 4): both isolations, differential
  against the engine through the rig; the whole 216-gate sweep is the
  proof the shared visibility path did not move (0 DIFF).

## 2026-08-09 — the drop that names what is missing

### Converted
- **The no-meta-update wrapper for a missing DROP** — the irregular
  half the duplicate-CREATE wrapper left generic, and now the whole
  family, all four object types. Each reason is its own shape: an
  EXCEPTION's carries NO name ("Exception not found"), a SEQUENCE's is
  the generator's "@1 is not defined" (isc_gennotdef), a PROCEDURE's
  names it ("Procedure @1 not found", dyn_proc_not_found — the dyn_dup
  formula again), and a TABLE's is a NESTED chain: isc_sqlerr(-607)
  "SQL error code = -607", isc_dsql_command_err "Invalid command",
  then isc_dsql_table_not_found "Table @1 does not exist" (which
  carries the SQLSTATE 42S02 isql prints). All four match the engine's
  full `unsuccessful metadata update / -DROP <VERB> "PUBLIC"."NAME"
  failed / -<reason>` vector. Routed by Plan variant, so a dependency
  refusal ("there are N dependencies") never misfires — it says
  neither "already exists", "not found" nor "is not defined".

### Gated
- `qa/serve-real-metaupdate.sh` 5 → 8 (four duplicate creates, four
  missing drops).

## 2026-08-09 — unsuccessful metadata update

### Converted
- **The no-meta-update wrapper for a duplicate CREATE** — the DDL-error
  family CREATE PROCEDURE and DROP had each hit as a boundary. A
  duplicate is the one reason shape uniform across every object type:
  the engine answers `unsuccessful metadata update / -<VERB>
  "PUBLIC"."NAME" failed / -<Object> "PUBLIC"."NAME" already exists`,
  and fire-crab emits the same three gds items now for TABLE,
  EXCEPTION, SEQUENCE and PROCEDURE. isql renders identical text AND
  the same SQLSTATE (42S01 for a table, 42000 otherwise), because the
  SQLSTATE follows the reason code — the dyn_dup_* family, whose codes
  follow the probed `dyn_dup_table + (dyn# − 132)`, checked against
  `dyn_dup_index`.

### Boundaries recorded
- DROP of a missing name still refuses with fire-crab's generic vector:
  the drop reasons are irregular per type (a table "does not exist"
  behind -607, a sequence "is not defined", an exception/procedure
  "not found"), unlike the uniform duplicate — their own slice.
- The engine executing an fc-AUTHORED procedure still crashes its
  loader; investigated further this round (the catalog is byte-identical
  bar RDB$DEBUG_INFO, and a non-null debug blob did not settle it —
  fc-authored triggers already execute on the engine, so the debug
  format is not the cause), and it remains a deeper slice.

### Gated
- `qa/serve-real-metaupdate.sh` (new, 5).

## 2026-08-09 — drop, then create again

### Converted
- **`DROP PROCEDURE`**, and the systemic fix it uncovered. The drop
  itself mirrors the engine — the RDB$PROCEDURES row, the parameter
  rows, each parameter's invented RDB$n domain, the security class and
  the owner grant, and a fail-closed refusal for a name any
  RDB$DEPENDENCIES row still depends on.
- **A dropped catalog object can be CREATEd again under the same name
  — for EVERY object type.** fire-crab could re-create none of them:
  "duplicate key in unique index", because a delete leaves its index
  entry for the GC to clear (the engine works the same way) and the
  unique-index INSERT refused against that ghost without asking whether
  its record was still live. `btw::recno_is_live` now answers that —
  the engine's own duplicate scan skips deleted versions — so a
  conflict counts only against a live row. A genuine duplicate still
  refuses.

### Boundaries recorded
- `DROP PROCEDURE` of a missing name, and a duplicate CREATE, refuse
  on both servers but with fire-crab's generic vector where the engine
  ships its no-meta-update wrapper — the same DDL-vector family no
  statement carries yet.

### Gated
- `qa/serve-real-dropcreate.sh` (new, 8): drop-and-recreate cycles for
  exception, sequence, table and procedure, the re-created objects
  taking rows and running, and the live-duplicate refusal that proves
  the fix did not open the door.

## 2026-08-09 — CREATE PROCEDURE

### Converted
- **`CREATE PROCEDURE`**, the roadmap's standing "not supported at all"
  — every PSQL gate before this built its procedures with the engine.
  The hard half already existed: `dsql::compile_procedure`, the DSQL
  BLR oracle, was never wired to DDL. Exposed as
  `compile_procedure_full` (the BLR plus the catalog metadata, None
  exactly when the compiler refuses, so the DDL surface and the oracle
  cannot drift), it now feeds `ods::create_procedure`, which writes the
  RDB$PROCEDURES / RDB$PROCEDURE_PARAMETERS / RDB$FIELDS rows an
  engine-created procedure leaves — id from the RDB$PROCEDURES
  generator, an invented RDB$n domain per parameter, PROCEDURE_TYPE 1
  when a SUSPEND makes it selectable.
- **The stored `RDB$PROCEDURE_BLR` is BYTE-IDENTICAL to the engine's**
  for the same DDL, checked in the gate through the blob reader; the
  gate spans FOR-SELECT, input/output, expression-body and
  text-returning procedures, all creating and running with rows equal
  to the engine's.

### Boundaries recorded
- The ENGINE executing an fc-AUTHORED procedure crashes its own
  metadata loader — the BLR is identical and fire-crab runs the
  procedure, but the engine's executor wants more of the catalog than
  this writes (an undiagnosed field beyond RDB$FIELD_PRECISION, which
  matching did not settle); a deeper metadata-fidelity slice of its
  own. A duplicate `CREATE PROCEDURE` refuses on both, but fire-crab's
  vector is generic where the engine ships its no-meta-update wrapper —
  the same wrapper no DDL failure carries yet.

### Fixed
- A unit test asserting a text CHECK refuses (`CHECK (A > 'x')`) —
  stale since the CHECK-surface increment lifted exactly that, and
  masked at the time by a summary that summed the failure line's
  passed-count; it asserts the compile now, with a cross-class
  comparison still refusing.

### Gated
- `qa/serve-real-createproc.sh` (new, 10).

## 2026-08-09 — the check learns three more words

### Converted
- **CHECK constraints take TEXT, NULL and BIGINT comparisons** — and
  the INLINE column-level form, which turned out to be the real wall:
  the first text probes looked like a type refusal and were a PARSE
  gap (`V VARCHAR(5) CHECK (...)` never split the clause off the
  column; it desugars to the table-level constraint now, parens
  balanced so a type's own don't fool the split). The stored text
  literal is GOLD-PINNED from an engine-created CHECK — `blr_literal
  blr_text2, charset u16 LE, length u16 LE, bytes` — replacing the
  guessed blr_text shape that had rightly stayed guarded; blr_int64's
  scale-plus-8LE emission is engine-gold-confirmed on the way. The
  compile gate types comparisons by class (Int/Text/Null, Null pairing
  with anything); enforcement already ran through the ordinary
  predicate machinery.

### Gated
- `qa/serve-real-checktext.sh` (new, 13), ending on the strongest
  oracle this suite has: **the ENGINE enforcing fire-crab's stored
  trigger** — rejecting a violating INSERT with its own 23000 vector,
  through fire-crab's file.

## 2026-08-09 — the comment inside the statement

### Converted
- **Comments INSIDE a statement** — the between-statements walk
  learned comments long ago (a body-ending comment refused everything
  once), and this is the same disease at the next depth: the text
  between semicolons went verbatim to sub-parsers that do not know
  comments, so `A = 1 /* one */ + 1` refused the whole body. One
  literal-aware stripper now runs at the statement slice and at the
  IF/WHILE condition slice — a quoted `--` or `/*` stays data.

### Gated
- `qa/serve-real-psqltext.sh` 19 → 24.

## 2026-08-09 — a number bigger than the lexer

### Converted
- **BIGINT literals in PSQL** — `A = 3000000000` refused the whole
  body, because `ETok::Num` was an i32. The lexer reads i64 now, and
  the parser picks THE NARROWEST LITERAL THAT HOLDS THE VALUE:
  everything in i32 range stays `IntLiteral` — every stored shape
  keeps its exact BLR bytes — and only an out-of-range value takes
  `Int64Literal`, whose `blr_literal blr_int64` emission is the very
  shape the BLR executor already decodes out of engine-written bodies
  (scale byte, then 8 LE bytes — pinned by symmetry). Assignment,
  comparison, arithmetic, negatives, embedded-DML WHERE and the DSQL
  path all match the engine; the CHECK-constraint surface still
  refuses a big literal, as it refused before (its own recorded
  family, alongside text and NULL comparisons).

### Gated
- `qa/serve-real-psqltext.sh` 16 → 19.

## 2026-08-08 — the grouped half, and the subquery's flag

### Converted
- **The other half of the aggregate-describe entry.** Grouped MIN/MAX
  carry their source column's type (the grouped select-item arm typed
  every int source as INT64 where a text source already used
  `wire_for` — the int arm does now too); grouped COUNT drops the
  Nullable flag exactly as the lone form does. And a WHOLE-ITEM
  scalar subquery lends the outer column its announced type — the
  fold-to-literal kept the value and lost the type, so the fname
  patch loop carries the sub-plan's `ScalarTy` across the re-plan —
  with one measured refinement: **a subquery result is ALWAYS
  nullable, even COUNT**, because no row answers NULL.

### Gated
- `qa/serve-real-aggdescribe.sh` 8 → 16: the grouped four, HAVING,
  and the three subquery-in-projection shapes.

## 2026-08-08 — an argument in its own words

### Converted
- **Text arguments to procedures**, lifting the previous increment's
  boundary. The obstacle was never the types — it was the SPLIT:
  `PT('a,b')` carries a comma INSIDE the literal, and both call sites
  read arguments with a naive `split(',')`. A quote-aware tokenizer
  (`parse_call_args`) now serves both shapes: NULL, integers, 'text'
  with the doubled-quote escape, and `?` where placeholders are legal.
- **The binding is shared by BOTH executor paths** (`bind_proc_args`,
  used by the stored-BLR runner and the source interpreter — or the
  two would disagree about one call), and it keeps the measured laws:
  a CHAR parameter PADS its argument to declared width; an overlong
  one raises the LOCATIONLESS 22001 truncation vector naming expected
  and actual lengths; NULL passes into any type; a CROSS-TYPE argument
  refuses where the engine would convert ('12' into an INTEGER
  parameter) — a conversion this surface has not measured.
- **A selectable body's error is ANNOUNCED, then RAISED AT FETCH** —
  the engine runs those bodies lazily, so the column header goes out
  before the vector (measured with the truncation raise). The execute
  arm defers a typed body error into the cursor
  (`Plan::RefusedEval` now raises its OWN vector at the fetch instead
  of collapsing to a generic conversion error); `EXECUTE PROCEDURE`
  raises immediately, as the engine does — no cursor, no deferral.

### Gated
- `qa/serve-real-procdescribe.sh` 7 → 13: the input-refusal boundary
  FLIPPED to a binding check, plus the comma-in-literal, escape,
  CHAR-pad (raw bytes), both truncation shapes, and the cross-type
  refusal boundary.

## 2026-08-08 — a procedure says what it declared

### Converted
- **Procedure output parameters describe their DECLARED types.** Every
  output was announced as BIGINT (581/8): the values agreed, the
  widths a client renders did not — visible the moment a procedure has
  two output columns. `proc_out_col` now rides `wire_for`, the same
  descriptor-to-wire mapping every table column uses, for both the
  `SELECT * FROM P` projection and the `EXECUTE PROCEDURE` describe —
  isql output is byte-identical to the engine's, underlines included.
- **TEXT output parameters ride now** — the interpreter's variables
  have been Value slots all along, and the loader's int-only check
  predates the text increments. Text INPUTS stay refused: the call
  sites parse integer literals and NULL, and a silently coerced text
  argument would be a wrong answer (recorded boundary).

### Fixed
- RDB$FIELD_LENGTH is the PAYLOAD; a record descriptor's VARYING
  length carries the 2-byte count word on top, and the describe
  subtracts it back — without the normalization in `domain_desc` a
  VARCHAR(7) output announced as 5 and isql drew the column a width
  short. Caught by the first differential render.

### Gated
- `qa/serve-real-procdescribe.sh` (new, 7): mixed-type outputs
  byte-identical through both call shapes, projections and aliases
  keeping their columns' types, the text-output round trip, and the
  text-input refusal.

## 2026-08-08 — NULL is a value the keyword can say

### Converted
- **`B = NULL` — assigning the NULL keyword** — the gap the text
  increment recorded. `Expr::NullLiteral`, whose BLR is the one
  already-probed byte (`blr_null`, 45 — the same byte the engine's own
  DECLARE null-init assignments carry, which this emitter has written
  since triggers were converted). Assignment to text and integer
  variables, comparison with the keyword (UNKNOWN — the IF skips), and
  propagation through arithmetic all match the engine; the CHECK
  surface keeps refusing NULL comparisons by rank, as it always did.

### Gated
- `qa/serve-real-psqltext.sh` 12 → 16.

## 2026-08-08 — text meets the condition

### Converted
- **Text comparisons in PSQL conditions** — `IF (B = 'x')` and its
  family, found refused by the SELECT INTO gate's first draft. `Expr`
  gained its first non-arithmetic node (`TextLiteral`), the condition
  evaluator compares text the way the engine does — **PAD SPACE**,
  measured: `'x' = 'x '` is TRUE, both sides space-padded to the
  longer and the bytes decide; case-sensitive under NONE; ordering is
  the same padded byte order; a NULL operand is UNKNOWN. Variables
  against literals, variables against variables, mixed freely with
  integer conditions, and an embedded UPDATE's WHERE takes text too
  (it renders through the ordinary planner).

### Guarded
- **A text literal has no probed BLR**, so a body carrying one is
  INTERPRETED, never stored: `body_has_uninterpretable_blr` now
  inspects conditions and assignment/store expressions, and the CHECK
  constraint surface stays int-only by rank — a `CHECK (V = 'x')`
  refuses exactly as it always did. (The re-routing this caused —
  `B = 'x'` now parses as a plain assignment instead of the AssignText
  special case — runs through the same interpreter arm either way; all
  seven PSQL gates held.) Found and recorded: `B = NULL` — assigning
  the NULL keyword — is still outside the surface, its own slice.

### Gated
- `qa/serve-real-psqltext.sh` (new, 12): the seven comparison laws,
  the quote escape, the mixed-condition and embedded-UPDATE shapes,
  and the CHECK boundary.

## 2026-08-08 — the static singleton

### Converted
- **`SELECT ... INTO :v[, :v];` inside a body** — the dynamic form
  (`EXECUTE STATEMENT ... INTO`) had the fetch contract already; the
  static form was outside the surface, and its laws are NOT the
  dynamic form's, each measured first. A match assigns every value,
  NULLs included; no match leaves the slots alone; several rows raise
  21000. The divergences: **the static form SETS `ROW_COUNT`** (1 on a
  match, 0 on none) where the dynamic form leaves it at the last
  static statement's count, and **an arity mismatch is the -313
  "count of column list and variable list do not match" vector**
  (SQLSTATE 07002), not the dynamic 42000 — judged against the PLAN's
  projection, so an empty result still refuses a mismatched list. The
  engine raises the -313 at PREPARE of the block; this server's source
  interpreter raises the same LOCATIONLESS vector when the statement
  runs — the moment is the recorded difference, never the message.
- Parsed in the statement walk: the INTO clause is last in the
  engine's grammar and illegal inside a subquery, so the split point
  is the last paren-depth-0 INTO of the literal-masked text; the query
  goes down the ORDINARY planner, so joins and expressions come free.

### Gated
- `qa/serve-real-selectinto.sh` (new, 8): all five laws differential
  via EXECUTE BLOCK, the variables observed through conditional
  exception raises (blocks with RETURNS and `:var` in INSERT VALUES
  are outside the block surface — and a TEXT comparison in an IF
  condition turned out to be too, found by this gate's first draft).

## 2026-08-08 — every reader meets the limbo law

### Converted
- **The paths Inc429 recorded as boundaries, closed.** COUNT(*) (both
  the header-count fast path and the filtered fold), MIN/MAX/SUM, the
  UPDATE/DELETE target walks (measured: even an UPDATE of a SETTLED
  row raises when its scan walks into a limbo record, and a DELETE
  that matches nothing raises the same way), and the INDEX-driven
  retrieval - where the law has a finer grain, measured both ways:
  **the index narrows what is READ, and limbo raises only when a named
  record is read.** A probe away from the limbo key answers normally;
  a probe at it, or a range crossing it, raises. That is exactly W1's
  sentence ("an index narrows what is READ and never what is
  ANSWERED") meeting the two-phase law.
- The scalar fold ships the TYPED vector through a new [ScalarErr]:
  a lone aggregate computed at fetch raises `isc_rec_in_limbo` naming
  the transaction instead of answering NULL or falling back.

### Gated
- `qa/serve-real-limbo.sh` 13 → 20: COUNT / MAX / UPDATE-of-settled /
  no-match-DELETE compared against the engine verbatim (ids
  normalized), and the three index shapes - away, at, crossing.

## 2026-08-08 — a transaction that survives its own death

### Converted
- **Two-phase commit, and the LIMBO it leaves.** `op_prepare` (32) /
  `op_prepare2` (51 — the form the client always sends, the TDR
  message set aside like a privilege record): every id the transaction
  wrote under goes to `tra_limbo` ON THE DISK, and the detach cleanup
  now leaves a prepared transaction alone — surviving exactly that
  death is what the first phase promises. A no-write prepare reserves
  an id and goes to limbo too (measured). `op_reconnect` (33) picks a
  limbo id back up — the id rides VAX/LE in the TPB slot — and the
  commit or rollback that follows IS the resolution, which is how
  `gfix -commit`/`-rollback` work unchanged; `gfix -list` reads
  `isc_info_limbo` (16), one cluster per id.
- **A reader that MEETS a limbo record RAISES** `isc_rec_in_limbo`
  naming the transaction — the row is neither there nor not-there
  until somebody resolves it, and walking past would be a silent wrong
  answer. The strict walk lives in `ods::tra` (`visible_*_2pc`); the
  scan paths (row-source TableScan and the legacy emit walkers) stop
  on the hit and ship the typed vector; settled rows BEFORE the limbo
  record still arrive, exactly as the engine delivers them. gbak dies
  on the same law (`SpecialErr::Limbo`), and a statement under a
  PREPARED transaction refuses with "no transaction for request",
  the limbo surviving the refusal.

### Guarded
- Reconnecting an id that is NOT in limbo answers the engine's own
  pair: "transaction is not in limbo" + "transaction @1 is in an
  ill-defined state". A DDL transaction's prepare refuses — its undo
  is an image in this process's memory, which cannot survive the death
  limbo promises to survive. Recorded boundaries: the COUNT(*) fold
  and an INDEX-driven scan do not detect limbo yet (natural scans do),
  and the TDR description is not stored (gfix -list shows the bare
  line).

### Gated
- `qa/serve-real-limbo.sh` (new, 13): isql cannot speak 2PC, so the
  gate compiles its own client (`qa/fb2pc.c`, libfbclient) and runs it
  against BOTH servers — prepare-and-die, gfix -list, info clusters,
  the reader raise (byte-compared modulo the id), the gbak death, the
  statement refusal, resolve by commit and by gfix -rollback, and the
  bad-reconnect pair. Skips when no cc/libfbclient.

## 2026-08-08 — the commentary is part of the protocol

### Converted
- **gbak's VERBOSE stream, both directions and both transports.** With
  `-v` (a bare `isc_spb_verbose` after the action byte on the -se
  route, the tagged clumplet on fbsvcmgr's) the service streams gbak's
  own lines through `isc_info_svc_line` polls — the machinery the
  nbackup gate already proved, fed by commentary the cores now
  produce, phrased from live captures. The framing carries a trailing
  space per line (fbsvcmgr trims it, the gbak client prints it) and
  the LAST line needs its newline too, or its framing space vanishes.
- **The commentary taught two laws of the FILE, and the writer now
  matches both**: data blocks ride in REVERSE creation order (a
  3-table probe: metadata A,B,C — data C,B,A; burp prepends each
  relation to its list and the data pass walks it head-first), and
  table constraints ride in CATALOG ROW ORDER with their REAL names —
  the NOT NULL's column read from RDB$CHECK_CONSTRAINTS' trigger-name
  slot — where the writer had invented INTEG_n names and put the
  PRIMARY KEY first.
- The category headers are UNCONDITIONAL, as the engine's are
  ("writing functions" prints over an empty set) — honest here because
  the surface check refuses any database where those sets are NOT
  empty. Phase markers print unconditionally too ("adding missing
  privileges" rides even a privilege-free restore); per-record lines
  print per record.

### Gated
- `qa/serve-real-gbakverbose.sh` (new, 14): backup streams byte-equal
  on the same source (privilege lines filtered — fire-crab writes no
  privilege records — and the closing byte-count normalized); restore
  streams on the engine's fbk byte-equal (per-privilege lines
  filtered, set aside and counted); restore streams on FIRE-CRAB's fbk
  **byte-identical with nothing filtered**; fbsvcmgr's tagged route
  line-for-line; no `-v` stays silent; `verbint` refuses. The two
  standing gates' recorded boundaries FLIPPED again: "a VERBOSE backup
  is refused" became "a VERBOSE backup streams gbak's closing line".

## 2026-08-08 — gbak -se: the command line in the attach SPB

### Converted
- **`gbak -se`'s command-line protocol.** The oldest of the three gbak
  transports sends no dbname/bkp_file tags at all: the WHOLE COMMAND
  LINE rides the attach SPB as `isc_spb_command_line`, every argument
  wrapped in 0xFF (internal 0xFFs doubled — `addStringWithSvcTrmntr`,
  UtilSvc.h:159) with a space after each, and `op_service_start`
  carries a BARE ACTION BYTE. That attach SPB is **version 3**, which
  widens every clumplet length to u32 LE — the version exists because a
  command line is longer than a byte can say. `SpbAttach` grew the
  version-3 arm, `parse_command_line` undoes the 0xFF wrapping
  (paths-with-spaces intact), and the argv maps onto the same backup /
  restore cores the tagged protocol calls.
- The argv mapping knows the trap in the positionals: a backup is
  `<database> <file>`, a restore is `<file> <database>` — REVERSED — and
  `-c*` / `-rep*` are matched by gbak's own prefix-abbreviation rule.

### Guarded
- Unknown switches refuse the whole action — a dropped switch is a
  backup that means something else. `-r`/`-recreate` stays refused BY
  NAME: its overwrite-ness depends on a following bare `o[verwrite]`
  token, and guessing it either way silently changes whether a database
  is replaced. `-v` refuses (verbose streaming is its own slice), and
  stdout/stdin names refuse as before.

### Gated
- `qa/serve-real-gbakse.sh` (new, 12): `-b`/`-c`/`-rep` through `-se`
  against both servers, cross-restored; the exists-without-`-rep` vector
  byte-compared against the engine's; the `-v`, stdout and `-r`
  refusals. `serve-real-gbak.sh`'s recorded boundary FLIPPED: "gbak -se
  is refused" became "gbak -se backs up too".

## 2026-08-08 — blobs ride the file

### Converted
- **Blob columns in the burp format, both directions.** Three laws the
  reference file taught, each one a silent wrong answer if guessed: **a
  table with blobs reorders itself** — the field records arrive
  BLOBS-FIRST with att 13 carrying the true position, the data rows lead
  with the blob quads and the null flags keep that same order, so the
  restore re-sorts by position while decoding in file order; **for a
  blob the scale slot (att 9) carries the SUB_TYPE**, since scale means
  nothing to a quad; and the quad itself is XDR's view of the on-disk id
  — two big-endian longs of the two little-endian words `blob_id_bytes`
  lays down (relation at 0, recno high byte at 3, low word at 4).
- **`rec_blob` follows its row**: field number (att 3, matching the
  field record's att 22), max segment, segment count, type (segmented /
  stream), then a BARE `att_blob_data` tag and u16-LE-framed segments —
  no att_end on the record at all. A NULL blob writes NO record
  ("It will be restored as null", backup.epp's own comment) — the quad
  is zeros and the flag rides the row. A non-null EMPTY blob is a
  rec_blob with zero segments.
- The writer reads segments faithfully through `blb::read_blob` (a
  stream blob's raw bytes carry no frames, so it ships as one chunk —
  the engine rechunks streams itself and says so); the restore writes
  through `blb::create_blob`, which grades to level 1 and 2 as the
  payload grows — the first build used `dml::insert_blob`, the INLINE
  level-0 form, and a 30 KB blob refused with "blob header larger than
  a data-page slot".

### Fixed
- **The null bitmap is bit-per-descriptor in CREATION order, and the
  emitted column order is not that.** With blobs sorted first, reading
  the bitmap by emitted index made a NULL blob look live — quad 0:0,
  "blob 0:0 unreadable" — and would have flagged the wrong columns null
  on any mixed row. Each column carries its descriptor index now, and
  every null test goes through it.
- `subtype_carried` gained 261: a restored text blob's sub_type lands in
  RDB$FIELDS, where it had silently stayed NULL.

### Gated
- `qa/serve-real-gbakrestore.sh` 26 → 29: the BT fixture — text and
  binary blobs; null, empty, short and a 30000-byte multi-segment blob —
  with a per-blob digest (length, head, tail) compared across all four
  restore combinations.

## 2026-08-08 — keys and indexes ride the file

### Converted
- **`rec_index` and the PRIMARY KEY `rel_constraint`**, both directions —
  lifting the boundary both gbak gates held. The grammar, pinned from a
  real PK-plus-two-indexes file: name(1), segment count(2), inactive(3),
  unique(4), ONE att 5 PER SEGMENT in key order, index type(7 — 1 is
  descending); the indexes sit inside relation_data BEFORE the data
  (burp.h:146's own order), and the PRIMARY KEY constraint names its
  index through att 6.
- **The writer reads the real catalog**: user indexes from RDB$INDICES +
  RDB$INDEX_SEGMENTS (segments ordered by position), PK constraints from
  RDB$RELATION_CONSTRAINTS — all columns resolved by name. The
  constraint check is TYPED now: NOT NULL and PRIMARY KEY ride the file;
  UNIQUE, FOREIGN KEY and CHECK constraints refuse the whole backup (an
  FK needs cross-table restore ordering; a UNIQUE constraint is more
  than its index — dropping either silently changes what the schema
  means). An FK-backing or INACTIVE index refuses too.
- **The reader's BUILD ORDER is part of the law**: rows first, indexes
  after, BACKFILLED — and here the machinery forces what the engine's
  restore chooses, because `dml::insert_record` does no index
  maintenance: an index created before the rows would be EMPTY over a
  full table, which reads as rows silently missing through any indexed
  access. The PK arrives through `alter_table_add_key` (uniqueness and
  NOT NULL enforced as it backfills), the rest through `create_index`.
- Verified beyond row equality: the engine's own planner USES an index
  fire-crab's restore built (`PLAN (T INDEX (IDX_V))` on the restored
  database), and a duplicate key refuses in all four restore
  combinations.

### Gated
- `qa/serve-real-gbakrestore.sh` 22 → 26 checks: the KEYED fixture (PK +
  plain index + two-segment unique index) through the four-way matrix,
  with the duplicate-key refusal and the index list asserted in every
  result; the fail-closed representative is a FOREIGN-KEY fbk now.
  `qa/serve-real-gbak.sh` 19 → 21: the index refusal became three
  constraint refusals (UNIQUE, FK, CHECK), each against the engine's
  success.

## 2026-08-08 — the logical restore: fire-crab reads a .fbk

### Converted
- **`isc_action_svc_restore`** — the read side of `crates/burp`, closing
  the differential the writer opened. With both sides able to back up
  AND restore, the four combinations (engine.fbk × fc-restore, fc.fbk ×
  engine-restore, and each side round-tripping itself) all produce
  databases the ENGINE reads the same rows from — an encoding bug would
  show in one diagonal, a decoding bug in the other. The restore goes
  through fire-crab's OWN machinery: `read_backup` decodes the stream,
  `ddl::create_table` lays the tables into a fresh shell, and every row
  goes through `dml::insert_record` exactly as an INSERT's would, so
  `gfix -v -full` on the result checks that machinery, not a copied
  file.
- **The reader is TOLERANT OF ATTRIBUTES and STRICT ABOUT RECORDS.** An
  unknown attribute skips by its own length — the self-describing
  grammar, and how the engine's restore survives newer files. An unknown
  RECORD refuses the whole restore: some records are bare and some carry
  raw payloads, so mis-stepping the walk turns everything after it into
  nonsense. Privileges are the deliberate exception — parsed, counted,
  set aside (access metadata, not data), the count in the trace rather
  than silent.
- **NOT NULL rides the file both ways now** — the writer emits att 38 on
  the field record plus the INTEG `rel_constraint`/`chk_constraint`
  pair (read from RDB$RELATION_FIELDS null flags), the reader folds the
  pair back onto the columns — so all four restored databases refuse a
  NULL, and the writer gate's recorded boundary flipped to the equality
  it promised to become. The writer also gained a missing surface check:
  a USER DOMAIN refuses (this writer invents its column sources, so a
  named domain would restore as a plain type — data right, schema
  silently changed).
- The create/replace law, measured: a fresh target restores silently; an
  existing one without `res_replace` fails with gbak's own vector —
  `isc_gbak_db_exists` naming the file, then "Exiting before completion
  due to errors" — and with `res_replace` (0x1000) it overwrites. A
  refused or failed restore leaves NO half-restored database behind.

### Fixed
- **A probe that misreads its own pipeline pins the wrong law.** The
  first already-exists probe took `rc=$?` after a `| head`, read 0, and
  the restore was built to STREAM the message as output — the gate
  caught the mismatch against the engine's real rc=1 immediately. The
  same bug the sweep runner had, in a new place; the rc must come from
  fbsvcmgr itself.

### Gated
- **`qa/serve-real-gbakrestore.sh`** (22 checks): the four-way
  cross-restore matrix with the engine as the reader of record;
  `gfix -v -full` on fc's restores; NOT NULL enforced in all four; the
  exists/replace laws byte-compared; the PRIMARY-KEY and garbage-file
  refusals with no half-restored file left; and the privilege omission
  visible in the trace, not silent.

## 2026-08-08 — the logical backup, first slice: a .fbk the real gbak restores

### Converted
- **`isc_action_svc_backup`** — fbsvcmgr's `action_backup` — writing the
  burp format: `crates/burp` (fire-crab-burp), a new subsystem crate
  mirroring `src/burp/`. The format was PINNED BEFORE THE WRITER EXISTED:
  a real FB6 `.fbk` parsed byte by byte — major records (burp.h:84) each
  carrying `[att byte][u8 length][data]` attribute lists ("low byte
  first, as in VAX", backup.epp:put_int32), `rec_relation_end` and
  `rec_end` bare, the order of battle as burp.h:133 documents it. Data
  rows ride `rec_data` in the TRANSPORTABLE encoding: the message
  XDR-canonicalized — numbers big-endian, a VARCHAR as a 4-byte length +
  bytes padded to 4 (a NULL row is SHORTER, not zero-padded — XDR is
  self-describing), one 4-byte null indicator per field TRAILING the
  values — then RLE-compressed with the positive-literal /
  negative-repeat scheme `fire_crab_ods::sqz` already emits.
- **The first fbk restored on the first try** — `gbak -c` accepted the
  writer's output whole, NULLs included — which is what pinning a format
  from an annotated real file buys over guessing from source.
- Verified across SMALLINT / INTEGER / BIGINT / CHAR / VARCHAR, extreme
  values (i64::MIN), NULL rows, multiple tables, and an empty table.
  Domain names are INVENTED (RDB$1, RDB$2, ...): gbak restore binds
  columns to domains by name WITHIN the file, so consistency is all that
  matters.

### Guarded
- **The surface is fail-closed, and that is most of the point.** A backup
  missing tables — or carrying a table where a view was — is worse than
  no backup: the client holds a file it believes is its data. A database
  holding a sequence, view, index (a restored table silently missing its
  PRIMARY KEY is a meaning change), trigger, procedure, exception,
  function or role refuses the WHOLE backup. Each check resolves its
  system relation and its RDB$SYSTEM_FLAG column BY NAME — relation ids
  and field positions are ODS facts to read, not guess (RDB$GENERATORS
  is relation 20, not the 10 a first guess said; and a system relation's
  formats come from the sysfmt bootstrap, not RDB$FORMATS — both caught
  by the probe loop).
- A VERBOSE request refuses rather than answering silence — the gfix -v
  lesson (a report that cannot fail) applied before the failure mode
  ships rather than after. skip_data/include_data likewise.

### Found
- **An existing target is OVERWRITTEN — the opposite of nbackup's law.**
  The engine's action_backup replaces an existing `.fbk` silently where
  its action_nbak refuses one; a converter copying either tool's rule
  onto the other ships it as a bug. Both gates assert their own.
- **`gbak -se` speaks an OLDER protocol**: its whole command line rides
  the version-3 ATTACH SPB as `isc_spb_command_line` with 0xff
  separators, and `op_service_start` carries a BARE ACTION BYTE. That
  protocol (and the stdout-streaming backup it enables) is its own
  slice; until then the shape arrives with no dbname and refuses,
  asserted in the gate.

### Named, not converted
- NOT NULL is not carried (the constraint records rec_rel_constraint +
  rec_chk_constraint are their own slice): a column restored from
  fire-crab's backup accepts NULL where the engine's restore refuses it
  — asserted from both ends, with the data rows agreeing. The RESTORE
  half (fire-crab reading a .fbk) is the front's next slice.

### Gated
- **`qa/serve-real-gbak.sh`** (19 checks): both servers back up THE SAME
  database and the real `gbak -c` restores both, the engine reading the
  same rows from both results; `gfix -v -full` on the restored file;
  point-in-time teeth; five fail-closed refusals each asserted against
  the engine's success; the NOT NULL boundary both ways; the -se and
  VERBOSE refusals; and the overwrite law with the overwritten backup
  carrying the current rows.

## 2026-08-07 — the physical backup: nbackup as a service

### Converted
- **`isc_action_svc_nbak` / `isc_action_svc_nrest`, level 0** — the
  service actions behind `fbsvcmgr action_nbak`/`action_nrest`, and for
  fire-crab they are not a convenience: direct `nbackup -B` refuses a
  remote path ("nbackup needs local access to database file") and a bare
  path attaches the EMBEDDED engine, so the service is the only road a
  physical backup can reach any server by.
- **The consistency the engine engineers, this architecture has by
  construction.** The engine's backup needs BEGIN/END BACKUP around its
  copy because the file changes underneath — the mode diverts writes to a
  `.delta`, the copy reads a frozen file, END BACKUP merges. What that
  buys is a consistent point-in-time image, and fire-crab's buffer pool
  already IS one: a published image is never edited in place, so the
  `Arc` the action takes cannot change however many writers commit while
  the copy runs. The backup is one read of an `Arc`.
- **Measured shape of a level-0 `.nbk`**: the database with
  `hdr_backup_mode` STALLED inside it (the engine's own `.nbk` differs
  from the live file in exactly that byte plus the counters END BACKUP
  advanced afterwards) — **plus the backup GUID clumplet
  (`HDR_backup_guid`, tag 7), which is not decoration: `nbackup -R`
  REFUSES a level-0 file without one** ("Cannot get backup guid clumplet
  from L0 backup"), because the GUID is how a level-1 file later names
  the backup it increments. Found the hard way — the first build's backup
  restored only on databases the engine had already backed up once.
- **Restore is a fixup copy**: `hdr_backup_mode` cleared and a FRESH
  database GUID (the engine writes one on every restore — the restored
  database is a NEW database that happens to hold the same rows).
  `nrest` streams NO output; `nbak` streams the three stat lines,
  byte-identical including the counts.
- **The client polls with `isc_info_svc_line` + `isc_info_svc_stdin`
  together** — and stdin must answer numeric 0 ("no input wanted",
  svc.cpp:1337-1348) rather than being refused: the first build's actions
  succeeded and then reported "feature is not supported", because the
  info query after them died on the stdin item.

### Named, not converted
- **The incremental chain — one feature, not three.** A level > 0 backup
  (or `-B <GUID>`) needs SCN tracking, a backup GUID in the MAIN header
  and an `RDB$BACKUP_HISTORY` row — bookkeeping the engine writes even
  for a level-0 backup. fire-crab refuses level > 0 and leaves the main
  file UNTOUCHED by its own backup (the GUID goes into the copy alone);
  the gate asserts both halves of the difference: after the engine's
  nbak the main file gains a history row, after fire-crab's it gains
  nothing.

### Gated
- **`qa/serve-real-nbackup.sh`** (15 checks): the service output
  byte-identical (elapsed time normalized); the CROSS-RESTORES both ways
  — the REAL `nbackup -R` restores fire-crab's backup and fire-crab's
  `nrest` restores the engine's, with the engine reading the rows from
  both results and `gfix -v -full` accepting them; the fresh-GUID law;
  point-in-time teeth (a row written after the backup is not in it);
  refusals onto existing files compared; the incremental boundary; and
  the live database clean after its own backups.

## 2026-08-07 — validation, and what its silence means: gfix -v

### Converted
- **`gfix -v [-full] [-n]`** — `isc_dpb_verify` (tag 9) — as a page walk
  that counts what is broken into the sixteen categories gfix reads back
  through `isc_database_info` (alice/exe.cpp's `val_errors` list, items
  54–60 and 115–123), printing one line per non-zero counter. **A clean
  database is SILENCE — which is what made the unconverted server
  dangerous: fcwire skipped info items it did not know, gfix printed the
  same silence a genuinely clean file gets, and `gfix -v` against
  fire-crab was a validation that could not fail.** The counters are only
  answered when THIS attachment ran a walk: a counter of 0 and no counter
  at all read the same to gfix, but only one of them is a claim.
- **The taxonomy was measured, one corruption at a time**, and held
  byte-identical on the SAME corrupted file (`-n` never writes, so both
  servers can validate one copy): a data page with a zeroed type byte is
  1 "database page error" and NO warning, under `-full` and plain `-v`
  alike; an absurd record directory is 1 "data page error" — per page,
  not per entry; a broken pointer or btree page is 1 error + 1 warning
  (the orphaned subtree is the warning); a record's back pointer aimed
  PAST THE FILE under `-full` is not a count at all — the attach fails
  with `I/O error / File size is less than expected`, because the engine
  reads the page the pointer names — while plain `-v` walks no records
  and stays silent.
- **A broken TIP fails the attach with the corruption vector, naming the
  page and both type names** — `database file appears corrupt / -wrong
  page type / -page 287 is of wrong type (expected transaction
  inventory, found purposely undefined)` — with the page found the way
  the engine finds it: **RDB$PAGES declares the TIP pages**, and the walk
  reads that map STATE-BLIND (chain heads as they stand), because the
  transaction states are exactly what the wreck took away. The type
  names come from the engine's own `pagtype()` table (jrd/ods.cpp:130).
- **The walk takes the catalog route for the same reason**: a pointer
  page whose type byte is gone is invisible to a scan for pointer pages
  — the corruption hides itself from the scan that would report it — so
  relations and their pages come from RDB$PAGES.
- `isc_info_db_read_only` (63) now answers the header's real flag — it
  had been a hardcoded 0 since before the mode existed.

### Named, not converted
- **The SCN cascade**: page 2 zeroed makes the engine fail every
  SCN-consulted check too (296 errors on a 313-page fixture) where
  fire-crab counts the broken page itself: exactly 1. Asserted as a
  boundary with both numbers. And the warning taxonomy is per-relation in
  ways the probes only sampled: a SYSTEM relation's broken data page
  drew a warning where T's did not — the gate corrupts deterministic
  targets (T's own pages, found through RDB$PAGES) for exactly that
  reason. `walk_index_leaves` descends the leftmost path and the leaf
  level, so an interior page off the leftmost path of a deep tree is not
  visited — stated in the code, and every fixture this project can build
  has depth <= 1.

### Gated
- **`qa/serve-real-validate.sh`** (12 checks): the byte-equal cases
  above, the SCN boundary, and teeth that the walk actually RAN (the
  trace line), because the old failure mode — silence that means nothing
  — is precisely what this gate exists to prevent.

## 2026-08-07 — the sweep performed: gfix -sweep

### Converted
- **`gfix -sweep`** — `isc_dpb_sweep` (tag 10) — as the WRITE half of the
  garbage collection `crates/ods/src/gc.rs` has predicted since it was
  converted (`qa/diff-sweep.sh` holds the prediction; the new gate holds
  the performance). `gc::sweep` walks every relation off the pointer
  pages, catalog-free, and per chain: a rolled-back INSERT vanishes whole
  (the slot's directory entry zeroed — the bytes stay, as the engine's
  own lazily-compacted pages do); a rolled-back UPDATE is **backed out by
  PROMOTION** — the back version's image (reconstructed through
  `apply_differences` when the dead head carries `rhd_delta`) is repacked
  under dml's own RLE coin (packed when it shrinks, raw + NOT_PACKED when
  it does not) and rewritten into the head's slot, then the back slot is
  freed, then the NEW head is judged afresh (a stack of dead versions
  unwinds one promotion at a time); a committed DELETED stub is expunged
  with its whole chain; and a live head's history is collected, its back
  pointer cut. One liberty, stated: this server has no snapshots, so the
  oldest-snapshot threshold that gates the engine's collection is always
  "everything" here.
- **An ACTIVE transaction is judged by its LOCK.** `gfix -sweep` skips a
  version whose transaction somebody still holds and backs out one whose
  owner is gone — the engine's own probe is the transaction lock, so
  `DbLocks::transaction_is_held` asks the same table the real waits
  arbitrate on (a no-wait SharedRead probe against the holder's
  Exclusive, dropped either way), not a second bookkeeping that could
  drift. A stale active is marked DEAD in the TIP on the way.
- **Measured laws the shape comes from** (a fire-crab-written file with
  real `tra_dead` entries, swept by the LIVE engine): versions collapse
  to the live count with rows unchanged; **the TIP's dead entries STAY
  dead** — a sweep advances `hdr_oldest_transaction` PAST them rather
  than rewriting history; OAT and OST land at next-transaction. fire-crab
  burns no id, so its postcondition is OIT = OAT = OST = next.
- The read-only refusal is the engine's own pair, measured: "Unable to
  run sweep / -Database in read only state" (`isc_sweep_unable_to_run` +
  `isc_sweep_read_only`).

### Guarded
- **Fail-closed per chain, and the ORDER is the guarantee**: a promotion
  is rewritten into the head slot BEFORE the back slot is freed, so a
  page with no room refuses with nothing half-done. A chain with a
  fragmented member, a LIMBO transaction, a 64-bit id (the 32-bit header
  slot would truncate it), or an unreconstructable delta is left whole
  and counted. A relation whose pages carry BLOB records is left whole
  too — freeing a version without freeing its blobs leaks them, and the
  blob walk is its own slice; the gate asserts the difference against the
  engine, which does collect them.

### Gated
- **`qa/serve-real-gfixsweep.sh`** (13 checks): each server builds the
  same history through ITSELF and sweeps its own file — the BEFORE counts
  legitimately differ (the engine backs a rollback out at ROLLBACK time
  through its undo log; fire-crab's rollback is two TIP bits and its
  garbage waits for the sweep), the AFTER counts must be equal and the
  rows must read identically THROUGH THE ENGINE. Plus the header law read
  offline before any engine attach can move it, dead TIP entries
  surviving, `gfix -v -full` on the swept file, a held transaction's row
  surviving the sweep and committing after it on BOTH servers, the
  read-only pair, idempotence, and the blob boundary.
- Unit tests in `gc.rs` build the four shapes on a synthetic four-page
  file and check the promotion BY BYTES (the rolled-back update reads its
  prior value again), plus idempotence — a second sweep finds nothing.

## 2026-08-07 — the mode ladder: gfix -shut and -online

### Converted
- **`gfix -shut [multi|single|full] -force|-attach|-tran N` and
  `gfix -online [normal|multi|single]`** — `isc_dpb_shutdown` (50, one
  byte: flag bits 0x2/0x4/0x8, mode bits 0x70) + `isc_dpb_shutdown_delay`
  (52) and `isc_dpb_online` (51), over `hdr_shutdown_mode`, the byte at
  offset 25 (none 0, multi 1, single 2, full 3).
- **THE LADDER IS STRICT IN BOTH DIRECTIONS, and the same mode again is
  REFUSED** — measured, and it beats the source: shut.cpp's `same_mode`
  reads as if it silently succeeds ("gbak relies on that"), but this
  build's `IGNORE_SAME_MODE` is compiled false and `gfix -shut multi
  -force 0` twice answers `Target shutdown mode is invalid for database
  "<file>"` the second time. `-shut` must tighten, `-online` must loosen,
  the refusal is `isc_bad_shutdown_mode` with the quotes living in the
  message template, and the header is untouched.
- **The bare spellings differ per direction.** A `-shut` with no mode
  word is MULTI (the legacy `gfix -shut -force 0`); a bare `-online` is
  NORMAL — and it arrives as mode bits 0x00, which jrd.cpp:7187
  normalizes at DPB-parse time rather than refusing. Found the hard way:
  the first build refused plain `gfix -online`, because SHUT_online's own
  switch would too — the normalization lives in the DPB parser, one file
  away from the validation.
- **What each mode refuses at ATTACH.** FULL refuses every attach
  (`isc_shutdown` naming the file) including a non-mode gfix like
  `-buffers` — EXCEPT an attach carrying `-shut`/`-online`, which is how
  the database ever comes back. SINGLE holds ONE attachment: the second
  is refused with the same vector, and even `gfix -online` is that second
  attach while the slot is held (measured — the ladder never gets to
  run). The maintenance attachment can WRITE, because maintenance is what
  the mode is for.
- **THE FORCE KICK.** `-shut <mode> -force 0` succeeds immediately with
  attachments present; each of their NEXT statements answers SQLSTATE
  08003 — `connection shutdown` / `-Database is shutdown.`
  (`isc_att_shutdown` + `isc_att_shut_db_down`) — and the kicked
  attachment stops occupying the single-user slot. Implemented as a
  GENERATION NUMBER on the per-file gate (`DbGate::kick_gen`), because
  "kicked" is relative: an attachment made after the shutdown is governed
  by the header instead, and a second shutdown kicks the survivors of the
  first. The checks sit AFTER each op's payload reads — answering before
  consuming the arguments desyncs the stream (the Inc411 lesson, the
  other way round).
- **`-attach N` / `-tran N` with a stayer fail** with `isc_shutfail`
  ("database shutdown unsuccessful") and write nothing; the successful
  forms kick the stragglers exactly as the engine's closing force-notify
  does. `-tran` waits on the gate's count of OPEN TRANSACTIONS, fed by
  the transaction bookkeeping (`note_tx_begun` at the first adopt,
  released at end).

### Gated
- **`qa/serve-real-shutdown.sh`** (42 checks): the full ladder in both
  directions with every refusal's text compared (file names normalized to
  `<db>` since each server has its own), the offline `gstat -h`
  Attributes line as the header oracle, fifo-held attachments on BOTH
  sides for the single-slot and kick halves, the kicked attachment's own
  next-statement output compared engine-vs-fc, and shutfail leaving the
  header untouched.

### Named, not converted
- The locksmith half (`CHANGE_SHUTDOWN_MODE`, `isc_no_priv`) is vacuous
  here: fcwire authenticates exactly one configured user, so there is
  nobody unprivileged to refuse. The engine also counts READ transactions
  in `-tran`'s wait; fire-crab reserves transaction ids only at the first
  write, so a pure reader does not hold that wait.

## 2026-08-07 — a read-only database, and the switch that makes one

### Converted
- **`gfix -mode read_only|read_write`** — `isc_dpb_set_db_readonly` (tag
  64, a byte) → `hdr_read_only` (0x20) in the header page. The bit was
  never the work; the REFUSAL PATH is, and it is why this switch was left
  for last while the other four header switches landed.
- **THE MODE SWITCH TAKES THE DATABASE EXCLUSIVELY, and it is the only
  gfix switch that does** (`CCH_exclusive`, jrd.cpp:2181). Measured both
  ways against the live engine with an attachment held open: `-write`,
  `-buffers` and `-housekeeping` change the header regardless, `-mode`
  answers `isc_lock_timeout` + `isc_obj_in_use` naming the FILE — and
  answers it **immediately**, not after a wait. New `attachments_for`
  registry, keyed like the buffer pool and the lock table, incremented by
  `load_database` and decremented by `impl Drop for Database` so no error
  path can leave the count too high.
- **...and the check comes BEFORE deciding whether anything would
  change.** `gfix -mode read_only` on a database that is ALREADY
  read-only still refuses while somebody is attached — which is exactly
  the opposite of this server's own "a no-op gfix writes no page" rule,
  and had to be measured rather than assumed.
- **A read-only database refuses every write, in the engine's two vector
  shapes.** The bare `isc_read_only_database` for DML, an identity draw, a
  `NEXT VALUE FOR` and an `EXECUTE BLOCK` that writes (the block adds its
  own `At block line: 1, col: 24` item, which this server's wrapper
  already produced); `isc_dsql_error` in front of it for the DDL the
  engine refuses at prepare — `CREATE TABLE`, `COMMENT ON`, `GRANT`,
  `SET GENERATOR`, `ALTER SEQUENCE ... RESTART`. A `SELECT` still answers,
  and so does `GEN_ID(g, 0)`, the zero-increment READ.
- **`Database::work_copy` is the floor under all of it.** Every write in
  this server goes through that one funnel — records, catalog rows,
  generators, index pages, the header's own clumplets — so refusing there
  means a path added later cannot forget the mode. The typed refusals sit
  in front of it for the two families whose error text the engine
  specifies; `-mode read_write` takes `work_copy_unchecked`, being the one
  write a read-only file must still allow.

### Found
- **The exclusivity this converts is PER PROCESS.** `attachments_for`
  counts the attachments *this server* has; the engine's `CCH_exclusive`
  goes through the lock manager, so it sees attachments in other
  processes too. For fire-crab, whose attachments are all threads of one
  server, the two agree — until a second fire-crab process opens the same
  file, which nothing else in this server is safe for either (the buffer
  pool and the lock table are per process as well). Named so it is not
  mistaken for finished; the converted lock manager is where the
  cross-process version would go.

### Fixed
- **THE CAREFUL FLUSH TOOK ITS OPEN MODE FROM THE IMAGE IT WAS ABOUT TO
  WRITE, so `gfix -mode read_only` refused the very page that says "read
  only".** `plan_for_header` was handed the AFTER image's flags — right
  for forced writes, whose new promise governs this write too, and wrong
  for read-only, which decides whether the process may write the file at
  all. Taking it from the image on disk would have broken the mirror case
  (`-mode read_write` on a file that is still read-only). The rule is the
  TRANSITION: a flush that CHANGES the bit is the switch itself and opens
  read-write; a flush that leaves it set is an ordinary write to a
  read-only file and must not be happening.
- **An attach that could not do what its DPB asked was answering OK.**
  `apply_header_dpb`'s error was traced and dropped — and gfix's exit
  status IS its attach's status, so a refused switch reported success
  (rc=0) while changing nothing. The attach now answers the refusal's own
  status vector and detaches, which is what makes rc=1 mean something.

### Gated
- **`qa/serve-real-readonly.sh`** (34 checks): every law above, with
  `gstat -h`'s Attributes line as the oracle for the bit itself and gfix's
  own rc+output compared side by side; an attachment held open through a
  fifo-fed isql on BOTH servers for the exclusivity half; and teeth that
  the same statements are accepted once the mode is off.
- **Recorded boundaries, asserted:** `ALTER TABLE` and `DROP TABLE` are
  refused INSIDE the engine's metadata machinery and come wrapped in
  `isc_no_meta_update` + "<statement> failed" — and DROP carries the
  Dynamic SQL Error inside that wrapper where ALTER does not. This server
  has no `no_meta_update` wrapper for ANY DDL failure yet, so both shapes
  are held as differences with the engine's exact text in the gate.
  `CREATE VIEW` is outside this server's DDL surface altogether, so its
  refusal is the generic one either way — asserted, so the day CREATE VIEW
  lands, the gate says the read-only vector has to come with it.

## 2026-08-07 — a savepoint is a transaction

### Converted
- **AN UNDO WINDOW IS A TRANSACTION.** Every window that installs its
  writes as it goes — a `SAVEPOINT`, a PSQL body, a row-by-row statement
  (`INSERT ... SELECT`), an `IN AUTONOMOUS TRANSACTION` block — now
  reserves a **nested transaction id** at its first record write, and
  undoing the window is `tra_dead` on that id and nothing else. A reader
  walks past a version whose transaction it does not count to the one
  behind it, which is precisely the pre-savepoint value of the row. That
  is the engine's savepoint model (`tra.cpp`'s undo records,
  `VIO_verb_cleanup`) reached through the one mechanism this server has,
  rather than the record-level surgery the engine's own undo needs.
- **Visibility is a SET of own transactions, not one id.**
  `fire_crab_ods::tra::OwnTx` replaces the `Option<u64>` that
  `visible_version` and `visible_exists` took: a reader counts the
  transaction's own id plus one per undo window that wrote. All of them
  are flipped **in one work copy and one flush** at COMMIT, so no other
  attachment can read a transaction half committed.
- **A block inside a block, and a body that had already written**, both
  of which the autonomous slice refused a day ago. The refusals existed
  because the enclosing undo put an IMAGE back and the page carve-out
  that keeps an autonomous commit would have carried the body's own rows
  forward with it. With a nested id the body's writes are killed by two
  bits and the block's are untouched, so both shapes are answered.
- **`ROLLBACK TO SAVEPOINT` is real** rather than an image restore.
  Which is not only cheaper: an image restore is taken before the
  window's first write, so another attachment committing inside the
  window would be undone by putting it back. Two bits belonging to this
  transaction cannot do that.

### Guarded
- **The image is the FALLBACK, not the rule.** A DDL statement's catalog
  rows are settled as they are written here — no transaction state can
  take them back — so a window that contains one still undoes by
  restoring its base image (`Database::ddl_undo`, kept apart from
  `image_undo`, which now says only "hold the write side, because that
  image may still be put back"). The one shape still refused is an
  autonomous block inside a body that has written **while the
  transaction is on the image path**.

### Fixed
- **A writer must count the transaction's WHOLE set of ids**, not the
  one it is writing under. Caught by asking what the uniqueness check
  reads: a row inserted BEFORE a mark carries the transaction's id and
  the mark's rows carry a nested one, so a check that consulted only the
  statement's id could not see the earlier row — and would have accepted
  a duplicate primary key. The index-maintenance path now builds its
  view from `own_tx()` plus the id this statement reserved.
- **Two bugs the gate caught within a minute of each other**, both of
  the same family — a nested id that nobody flips: window 0 IS the
  transaction (its records carry `Database::tx`, not a nested id, or
  every statement burns one), and the ids have to live somewhere the
  window stack's reset at COMMIT cannot take with it
  (`Database::nested_tx`) — `reset_gen_windows` ran BEFORE
  `end_transaction`, so a committed batch of 200 rows read back as 2.

### Found
- **A writing window burns a transaction id the engine does not.** The
  engine's savepoint has no id of its own, so `hdr_next_transaction`
  advances further here than there for the same work. Nothing a client
  reads through SQL depends on it — fire-crab's `CURRENT_TRANSACTION` was
  already the header's next id rather than a transaction-long constant —
  but `gstat -h` counts differently, and the TIP chain (which this server
  cannot grow) is reached sooner. It fails closed when it is:
  `tip_bits_at` answers "transaction id beyond the TIP chain" rather than
  writing past it. Some 32,000 ids on an 8 KB page.

### Gated
- **`qa/serve-real-savepointtx.sh`** (30 checks): the work before a mark
  against the work after it, for INSERT, UPDATE and DELETE; **a
  statement after the undo reading the RESTORED value** (`SET V = V + 1`
  answers 6, not the rolled-back 21 — a writer that reads the chain head
  instead of the visible version gets this wrong silently); a key
  re-inserted after its window died, and a duplicate of a pre-mark row
  still refused; nested marks, `RELEASE`, a second undo to the same
  mark, a full `ROLLBACK` over them; **a body inside a mark**, whose own
  window's id folds into the mark's (undone with it, committed when it is
  released); DDL inside a mark falling back to the image; log teeth that
  the undo was **state and not an image**; and `gfix -v -full` on the file
  the nested ids were written into.
- **`qa/serve-real-autonomous.sh`** 22 → 30 checks: the two recorded
  boundaries became ordinary differential checks, each with the DIVISION
  it turns on — a body that writes, a block that commits, then a body
  that fails, where the body's UPDATE must go back and the block's INSERT
  must stay; and an inner block that commits while the outer one dies.

## 2026-08-07 — the carrying: event delivery over the auxiliary connection

### Converted
- **The auxiliary connection, end to end.** `op_connect_request` opens a
  listener and answers its sockaddr; the client connects on a SECOND
  socket; `op_que_events` registers an interest from an EPB;
  `op_cancel_events` takes it down; and every delivery is an `op_event`
  frame pushed on that second socket. The frame's event buffer is the
  shape a client parses by hand — a version byte, then per event a name
  length, the name, and the counter as a **little-endian** 32-bit value,
  little-endian inside a protocol that is big-endian everywhere else
  because the engine builds those four bytes itself (event.cpp:885-888).
- **A delivery is written by whichever attachment's COMMIT moved the
  counter** — another connection, on another thread — so the sockets
  live in a per-database registry beside the event table rather than on
  the connection that made them.
- **`EXECUTE BLOCK AS ... BEGIN ... END`**, because the paper's own
  event client posts with one and this server had none. It is the PSQL
  interpreter's surface with the DDL taken away: the block's text IS the
  body, it has no catalog row, and it runs at execute because it may
  write. Its errors carry the engine's own `At block line: L, col: C`
  item — computed from the WHOLE statement text, which a block has in
  hand where a procedure must recover it from `RDB$DEBUG_INFO`.

### Fixed
- **A delivery carries `evnt_count + 1`, not the counter.** `const SLONG
  count = event->evnt_count + 1;` (event.cpp:884). A subscriber to an
  event nobody has posted is told **1**, and the paper's client prints
  `baseline counter = 1` and then `counter=4` after three posts. The
  converted table shipped the raw counter, so it would have printed 0
  and 3 — agreeing on the DELTA, which is exactly what hid it, and
  disagreeing on every absolute number a client sees.
- **A post to a name nobody has ever listened for is DROPPED.**
  `postEvent` looks the name up and does nothing when there is no event
  block (`if (event)`, event.cpp:376); the block is made by a
  SUBSCRIPTION. Measured live: two posts before anybody subscribed left
  the next subscriber's baseline at 1, not 3.
- The fire test is `rint_count <= evnt_count` (event.cpp:303, 388), not
  `<`. That is why a fresh interest at 0 over a counter at 0 fires at
  once, which is what gives a subscriber its baseline.

### Found
- The two counter laws were invisible for as long as they were, because
  the only gate that could see them had to compare **deltas** —
  `qa/evt-semantics.sh` says so in its own header: "absolute counters
  depend on the database's history". The delivery path is what makes the
  absolute number observable, and it disagreed immediately.
- `serve-real-events.sh` was asserting fire-crab's own invention: it
  required the counter to move for posts NO ONE was listening to. It
  now asserts the engine's law instead, and the delivery gate is where
  a moving counter is checked.

### Gated
- **`qa/serve-real-eventdelivery.sh`** (10 checks): the paper's own
  `samples/nodejs/events.js` run against the live engine and against
  fire-crab, output required to match **line for line** — a stronger
  statement than any assertion the gate could write itself, because the
  client was not written for it. Plus the individual laws, so a shared
  failure cannot read as agreement, and log teeth for the whole dance.
- **`qa/serve-real-execblock.sh`** (11 checks): a block that writes and
  whose write the transaction owns, locals and loops, a failure inside
  it carrying the engine's error and its `At block` position, and the
  parameterised and `RETURNS` forms refused as recorded boundaries.

## 2026-08-07 — a transaction inside a transaction

### Converted
- **`IN AUTONOMOUS TRANSACTION DO <stmt>`** — the block runs under a
  transaction of its OWN: a fresh id reserved ACTIVE in the TIP, flipped
  to committed when the block finishes and to dead when it raises, and
  flushed either way. `EXECUTE STATEMENT ... WITH AUTONOMOUS
  TRANSACTION` is the same requirement in the engine's other syntax and
  is parsed into the same block.
- **What the block committed SURVIVES the failure of the body around
  it** — the point of the feature, and the hard part here, because every
  undo in this server is "put an image back". The pages the block
  committed are kept as a carve-out and written FORWARD over whatever
  the enclosing undo restores, exactly as the generator windows write
  their settled values forward.
- **The block cannot see the outer transaction's uncommitted rows.**
  That one came free: this server's visibility rule is "committed, or my
  own", so running the block's reads under the block's id is the whole
  of it.
- **An error inside the block rolls the block back and then escapes**,
  so the caller may catch it and nothing the block wrote remains.
- **Comments in a PSQL body** — `/* ... */` and `--` — are skipped
  between statements. See below for how that was found.

### Found
- **THE CARVE-OUT'S BASELINE HAS TO PREDATE THE ID RESERVATION, and
  getting it wrong is silent.** Reserving the transaction writes the
  HEADER (`hdr_next_transaction`) and a TIP page; a carve-out captured
  after them keeps the block's ROWS while letting the header go back, so
  the next autonomous block reserves the SAME id, marks it dead when it
  fails, and the row that was committed quietly stops counting. Measured
  exactly that way — the trace showed one id opened twice.
- **A COMMENT REFUSED THE BODY THAT EXPLAINED IT.** This gate's own
  `/* duplicate key */` note made its procedure unparseable: the
  statement walk skipped whitespace and not comments, so the cursor
  landed on `/` and the block parse gave up. It had been invisible
  because a body of nothing but ASSIGNMENTS is answered by the BLR
  executor, which never consults the source parser — only a body that
  also WRITES reaches it. A comment INSIDE a statement is still outside
  the surface, and that is now written down rather than assumed.

### Guarded
- **A body that has already written REFUSES the block.** The enclosing
  undo would put back an image without the body's writes, and the page
  carve-out would carry them straight back in — a failed statement's own
  rows, still visible to its transaction. Undoing those needs them to
  have a transaction of their own to kill (the engine's savepoint
  model), which this server does not have; until it does, the block is
  refused rather than answered. A block inside a block is the same
  problem with the outer block as the writer.

### Gated
- **`qa/serve-real-autonomous.sh`** (22 checks): the commit, the
  survival of the body's failure, the error inside the block caught and
  uncaught with nothing left behind, several statements committing
  together, DDL and assignment inside the block, and the `EXECUTE
  STATEMENT` syntax for the same thing.
- It is the **only serve-real gate that holds each server's database
  apart**, and it says why: every other one runs both servers over the
  same file because a rollback puts the file back, and an autonomous
  commit is precisely what a rollback does not put back — the engine's
  run would seed fire-crab's, and every later check would meet a
  duplicate key.
- Three recorded boundaries as assertions: the body-wrote-first refusal,
  the nested block, and **the outer transaction reading what the block
  committed** — the engine answers 0 because its transaction took a
  snapshot before the block existed, and this server answers 1 because a
  reader counts what is committed when it reads. That is the isolation
  model rather than this slice, written down where it first shows.
- `qa/serve-real-execstmt.sh`'s `WITH AUTONOMOUS TRANSACTION` boundary
  failed the day this landed, as a boundary written as an assertion
  should, and is an ordinary check now.

## 2026-08-07 — the statement a body builds at runtime

### Converted
- **`EXECUTE STATEMENT`**, in all three shapes: a bare one (DML and
  DDL), `... INTO :v[, ...]` for a singleton, and `FOR EXECUTE
  STATEMENT ... INTO ... DO <stmt>` for the loop, `LEAVE` included. It
  is `isc_dsql_execute_immediate` seen from the inside, so the text goes
  down the SAME plan chain a client's statement does (`plan_immediate`,
  extracted from the `op_exec_immediate` handler rather than copied) and
  a query goes down the ordinary planner — which is why a dynamic
  `CREATE TABLE`, then an `INSERT` into it, then a `SELECT` from it all
  work in one body.
- **A text operand that is actually built.** `Expr` is arithmetic — it
  has no string literal — so `S = 'SELECT ...'` refused the whole body,
  and with it the canonical way this feature is written. A TEXT
  ASSIGNMENT now stands beside the arithmetic one: literals, variables
  and `||` between them, the same surface the `EXECUTE STATEMENT`
  operand takes. An integer variable renders as its digits and a CHAR
  variable's blank padding is dropped, both probed.
- **A body's DML failure carries the engine's own error.** A duplicate
  key, a NOT NULL, a CHECK — the write path already builds the typed
  vector and the interpreter threw it away for a generic Dynamic SQL
  Error, which no handler can catch. Now `WHEN ANY` and `WHEN SQLSTATE
  '23000'` catch it and an uncaught one names the constraint, the table
  and the offending key exactly as the engine does. This is what makes
  "catch what the dynamic statement raised" possible at all.
- **`ROW_COUNT` starts at 0, not NULL** (probed: a body whose first
  statement tests `ROW_COUNT IS NULL` answers 0).
- Two new error identities, both read off the engine's own message
  table: `isc_eds_output_prm_mismatch` ("Output parameters mismatch")
  and the `isc_dsql_error` + `isc_sqlerr`(-104) + `isc_command_end_err2`
  vector an empty statement text prepares to.

### Found
- **`EXECUTE STATEMENT` DOES NOT TOUCH `ROW_COUNT`** — measured, and it
  is the rule a converter gets wrong for free. A body that updates two
  rows, then runs a dynamic update that changes one, then reads
  `ROW_COUNT`, answers **2**: the count belongs to the last STATIC
  statement.
- **The INTO contract is three separate rules, each of which would
  silently answer wrongly if guessed.** A singleton that matched nothing
  LEAVES THE SLOTS ALONE (as a FETCH past the end does); one that
  matched more than one row RAISES `isc_sing_select_err` rather than
  taking the first; and the slot count must equal the projected column
  count exactly — **including a query with no INTO at all**, which is
  the same "Output parameters mismatch", not a discarded row.
- **A NULL or empty statement text is not a no-op**: the engine prepares
  it like any other and its parser hits the end at once, -104
  "Unexpected end of command - line 1, column 1". A NULL variable and a
  literal `''` give the identical vector.
- **A statement's terminating semicolon must be found OUTSIDE its string
  literals.** A body's statement rarely carries a literal, which is why
  a plain scan served until now — but an `EXECUTE STATEMENT`'s operand
  is nothing but a literal, and `'INSERT ...; '` would be cut in half.
- **`SELECT ... INTO :v` (the STATIC singleton) is outside the PSQL
  surface** — found while gating, pre-existing and unrelated: the
  dynamic form works and the static one refuses.
- **A WRONG ANSWER, found by asking what the new text surface could
  reach.** `N = '5'` into an INTEGER output is a conversion the ENGINE
  performs — and the row encoder renders a text value into a 4-byte
  integer slot as **0**, so the client was told 5 is 0. It came from
  the BLR executor, which runs BEFORE the source interpreter and
  decodes string literals faithfully, so it predates this slice
  entirely; the text assignment is what made it reachable from the
  source side too.

### Guarded
- **Text in a non-text output parameter now REFUSES rather than
  answers.** Both paths carry the check — the source interpreter before
  it builds its row, and the BLR executor, which falls back to the
  interpreter (and its refusal) rather than shipping the value. The
  engine's CVT is what closes this properly; until it is converted, a
  refusal is the honest answer, and it is gated as a boundary so the
  day CVT lands the gate says so.

### Gated
- **`qa/serve-real-execstmt.sh`** (33 checks): the three shapes, the
  text built from a variable and by concatenation, ROW_COUNT untouched
  by a dynamic DML and 0 before anything ran, all four INTO rules, the
  NULL and empty texts, the dynamic statement seeing this transaction's
  uncommitted rows, DDL through it, its write dying with the body that
  failed, `EXECUTE PROCEDURE` through a dynamic string, what it raises
  caught and uncaught, and the static DML-failure identities that
  enable those.
- **The sweep caught a recorded boundary moving, again.**
  `serve-real-nofallback` asserted that a body holding an `EXECUTE
  STATEMENT` must RAISE rather than answer — an assertion, not a
  comment — so it failed the moment the feature landed. Its body moved
  to the far side of the same statement (`ON EXTERNAL DATA SOURCE`,
  which needs a whole external-connection subsystem) rather than the
  check being dropped.
- Four **recorded boundaries, written as ASSERTIONS** so the gate fails
  rather than quietly agrees when one moves: a parameter list after the
  text, `WITH AUTONOMOUS TRANSACTION`, a string assigned to a numeric
  output, and a dynamic statement that fails to PREPARE — the last because this server cannot yet tell "your
  column does not exist" (the engine's -206) from "this shape is outside
  my surface", and a refusal it cannot justify must stay generic.

## 2026-08-07 — a body calling a body, and what ROW_COUNT means

### Converted
- **`EXECUTE PROCEDURE` inside PSQL**, with arguments and
  `RETURNING_VALUES`. The callee gets its OWN frame — variables,
  cursors, ROW_COUNT — and its writes are this transaction's writes, so
  a callee that INSERTs and a caller that fails leave nothing behind.
  Arguments may be expressions over the caller's variables, and BARE
  names resolve there (unlike an embedded INSERT's VALUES, where the
  engine demands the `:`).
- **What the callee raises, the caller may catch** — `WHEN ANY` and the
  callee's own SQLSTATE both catch a division by zero raised one frame
  down, because the call returns a raise rather than a refusal.
- **`ROW_COUNT` after DML**: the rows an INSERT, UPDATE or DELETE
  touched, and **0 for one that matched nothing** rather than the
  previous statement's count. It is the same frame slot a FETCH sets.
- **A depth ceiling on nested calls.** This interpreter recurses on the
  Rust stack, so a self-calling body would take the server down rather
  than fail one statement; past 48 frames it refuses.

### Found
- **Raise points join differently from FRAMES, and the difference is
  visible in the bytes.** Two raise points in one body travel as TWO
  `isc_stack_trace` items — a client prints each with its own leading
  dash — but a nested call's outer frame is APPENDED TO THE CALLEE'S
  LAST ITEM with a newline, so the engine's two-frame output has no
  dash on its second line. Measured against the engine and reproduced;
  a converter guessing either rule prints the wrong shape for the other.
- **String literals are outside the embedded-DML surface** — an
  `UPDATE ... SET S = 'z'` inside a body is refused where the numeric
  form is not. Pre-existing, unrelated to this slice, found because the
  first ROW_COUNT probe used one. The gate uses numeric DML and says so.

### Gated
- **`qa/serve-real-callproc.sh`** (15 checks): the call with arguments
  and returned values, expression arguments, a call in a loop, the
  callee's error caught two ways and uncaught naming both frames, a
  callee's write dying with the caller's failure, and ROW_COUNT after
  each kind of DML including the one that matched nothing.

## 2026-08-07 — explicit cursors, and the loop they are for

### Converted
- **`DECLARE ... CURSOR FOR (...)`, `OPEN`, `FETCH ... INTO`, `CLOSE`**
  — the declared cursor, which was refused whole, taking every body
  that drives one with it. The cursor's query goes through the ORDINARY
  planner, exactly as a `FOR SELECT`'s does, so a cursor sees joins,
  filters and expressions for free.
- **`ROW_COUNT`, `LEAVE` and `EXIT`**, because the canonical cursor
  loop needs all three: fetch, ask whether anything came, get out.
  `ROW_COUNT` is not a declared variable but reads exactly like one, so
  it takes a slot at the end of the body's name list and the ordinary
  resolution turns it into that slot — a body that never mentions it
  never pays for it.
- **A FETCH past the end LEAVES THE VARIABLES ALONE** — probed: a
  variable holding 1 still holds 1 after a fetch that found nothing,
  and `ROW_COUNT` is how the body tells the two apart. Nulling them
  would be a wrong answer that only shows up at the end of a loop.
- **`LEAVE` ends the innermost loop only**, in `WHILE` and in
  `FOR SELECT`; **`EXIT` ends the body** from any depth, and a
  selectable procedure keeps the rows it has already SUSPENDed. A
  `LEAVE` that escapes every loop is refused, which is what the engine
  rejects at compile time.

### Found
- **Inside `DECLARE ... CURSOR FOR (...)`, an expression in the select
  list MUST BE ALIASED.** `SELECT A.ID * B.W AS P FROM ...` compiles;
  the identical statement without `AS P` is *Invalid command*, though it
  runs standalone. Found by writing the gate, and it is why the first
  version of the join check would not create.
- **A procedure with two output columns reveals a divergence that has
  nothing to do with cursors**: fire-crab announces every output
  parameter as BIGINT, so a client pads the columns differently from
  the engine's INTEGER. The values agree, the widths do not. Named in
  the gate so it is not read as a cursor bug, and split into
  single-column procedures so the cursor semantics stay strictly gated.

### Gated
- **`qa/serve-real-cursors.sh`** (14 checks): the three statements, the
  canonical loop, past-the-end behaviour and its ROW_COUNT, a cursor
  over a join with a filter and an expression, what `LEAVE` and `EXIT`
  each end, a selectable procedure driven by a cursor, and one that
  EXITs midway keeping its suspended rows.

## 2026-08-07 — runtime errors have an identity, and can be caught

### Converted
- **Every error the interpreter raises now carries a gdscode, a SQLCODE
  and a SQLSTATE**, which is what the three remaining handler forms
  compare against. `WHEN SQLCODE`, `WHEN GDSCODE` and `WHEN SQLSTATE`
  work; `WHEN SQLSTATE` is new to the parser as well.
- **A division by zero inside a body is an ERROR, not a refusal.** It
  used to stop the body with "this server does not interpret", which no
  handler can catch and which tells a client nothing.
- **An arithmetic overflow was answering NULL** — the one thing a
  converted engine may never do. It raises `isc_exception_integer_
  overflow` (SQLSTATE 22003) and is catchable.
- **`crates/wire/src/gdscodes.rs` regenerated with the whole identity**:
  1543 codes with gdscode, SQLCODE and SQLSTATE, from the engine's own
  `msg/*.h`, the gdscode computed its way
  (`0x14000000 | facility << 16 | number`).
- **`sqlstate_of` ports `fb_sqlstate`** (gds.cpp:2464): skip
  `isc_random`/`isc_sqlerr`, ignore `00000`, and keep scanning past the
  general `22000`/`42000`/`HY000` for something specific.
- **An error's identity is read back out of the status vector the
  server would send**, not listed a second time — so a `WHEN GDSCODE`
  can never catch something the client was not told about.

### Found
- **The two condition forms see different depths of the same error, in
  opposite directions.** `WHEN GDSCODE` matches the FIRST code and no
  other, so `arith_except` catches a division by zero and
  `exception_integer_divide_by_zero` does not. `WHEN SQLSTATE` matches
  the state derived from the WHOLE vector, so `'22012'` catches it and
  `'22000'` — the first code's own state — does not. A server that gave
  each error one identity would get exactly one of the two right.
- **Appending to a terminated status vector kills the connection.** The
  `At procedure` wrapper wrote the inner error with
  `eval_status_vector`, which ends with `isc_arg_end`, then added its
  items after it. The client read the error correctly, stopped at the
  terminator, and took the leftovers as the next message: right text,
  dead connection, and a hang that showed up several ops later and
  pointed nowhere near the cause. Split into `eval_status_items` (no
  terminator) and `eval_status_vector` (items + terminator).
- **A wrong diagnosis, recorded because it cost a cycle**: the hang was
  first blamed on a `continue` that short-circuits the `op_execute2`
  loop, and separately on a write-side deadlock in the re-run that
  recovers a raise position. Both were tested and neither was the
  cause; the re-run works fine now that the vector is well formed.
- **A BIGINT literal is outside the PSQL surface** — `Expr::IntLiteral`
  is an `i32`. Widening it changes BLR encoding and type ranking, so it
  is its own increment; the gate reaches an overflow by multiplying up
  from small literals instead, and says why.

### Gated
- **`qa/serve-real-psqlerrors.sh`** (15 checks): each condition form
  catching a division by zero, both non-matches above, a user
  exception's identity in all three forms, the uncaught error's text and
  position, a bare `EXCEPTION;` re-raising a runtime error with both
  positions, and an overflow caught by SQLSTATE and by `WHEN ANY`.

## 2026-08-06 — exceptions: catching them, and what reaches the client

### Converted
- **`WHEN EXCEPTION <name> DO`** — a handler with a condition used to be
  refused outright, so `WHEN ANY` was the whole of PSQL exception
  handling. The condition is matched against the raise's identity now.
- **A bare `EXCEPTION;` re-raises**, identity intact: the client sees
  the original exception, not a new one. The handler's body runs with
  what it caught in scope, saved and restored around nested handlers.
  It is interpreted-only — its BLR shape has not been probed — so
  `CREATE TRIGGER` refuses a body holding one rather than store BLR
  that silently drops a statement its own source contains.
- **An uncaught exception reaches the client as the ENGINE'S ERROR**,
  not as a generic Dynamic SQL Error: `isc_except` + the exception's
  catalog NUMBER, `isc_random` + its quoted name, `isc_random` + its
  message, then one `isc_stack_trace` per raise point
  (StmtNodes.cpp:5958). That distinction is the point of the slice — a
  driver cannot tell "your data raised E_MINE" from "this server could
  not run that procedure" when both arrive as -104.
- **The identity is read AT RAISE TIME**, as `MET_lookup_exception`
  does, so an `ALTER EXCEPTION` is visible to the very next raise
  rather than frozen when the body was parsed. Gated both ways.

### Found
- **`At procedure ... line: L, col: C` counts the DDL statement, and
  the catalog stores only the body.** The identical body reports line 2
  under a one-line header, line 6 under a five-line one, and line 1 col
  59 when the whole `CREATE PROCEDURE` was one line. fire-crab recovers
  the difference from the procedure's own `RDB$DEBUG_INFO` — the format
  it already writes for its own triggers — by reading where the body's
  BEGIN sat in the DDL. Version 1 of that blob packed line and column
  into 16 bits and version 2 widened both to 32; a reader assuming one
  width walks off the item boundary on the other.
- **A re-raise reports BOTH raise points**, in order — one stack item
  per raise, not one per exception.
- **Which handler runs is not what the engine's own loop suggests.**
  `StmtNodes.cpp:604` walks a block's handlers and takes the first
  whose conditions match; measured, `WHEN EXCEPTION E_M ... WHEN ANY
  ...` answers from the ANY, though the named one is first and matches.
  So the list that loop walks is not the source-order one. What the
  engine does, in each shape that distinguishes a rule: a `WHEN ANY`
  beats a named handler from either side, the LAST of several `WHEN
  ANY` wins, and with no `WHEN ANY` the first matching named handler
  wins — including one in the middle. All five are gated.
- **`INSERT ... VALUES` without a column list is outside the PSQL
  surface** — found while writing the gate, unrelated to exceptions,
  and noted where the gate works around it.

### Gated
- **`qa/serve-real-exceptions.sh`** (19 checks): every handler form and
  precedence shape, uncaught and re-raised error text compared line for
  line, nesting in both directions, the three DDL shapes, the ALTER
  EXCEPTION visibility, and that a body which wrote before raising
  leaves nothing behind.

## 2026-08-06 — the rest of gfix's header switches, and `hdr_end`

### Converted
- **`-use full|reserve`, `-buffers N`, `-housekeeping N`** — the other
  three header items a gfix attach can carry: `isc_dpb_no_reserve` (27)
  → `hdr_no_reserve` (0x8), `isc_dpb_set_page_buffers` (61) →
  `hdr_page_buffers` at offset 32, `isc_dpb_sweep_interval` (22) → a
  CLUMPLET in the variable header. Read back with `gstat -h` against
  the engine's own database after the same commands.
- **`store_clumplet`** in `fire-crab-ods` — `storeClump`
  (pag.cpp:213-266) with its three cases kept in the engine's order:
  same length overwrites in place, a different length is removed and
  re-appended (so a resized entry migrates to the end), absent is
  appended. It refuses with `isc_hdr_overflow` rather than writing past
  the page, and `find` keeps the LAST match as the engine's does.
- **A no-op gfix writes no page.** What would change is decided before
  the work copy is taken, so a switch asking for what is already true
  costs no image copy, no flush and no write side.

### Found
- **`hdr_end` (offset 36) is a field only a WRITER needs, and getting
  it wrong is silent corruption rather than a wrong answer.** Nothing
  that reads the variable header uses it — `variable_header` walks to
  the terminator — but the engine APPENDS AT IT
  (`HeaderClumplet::add`, pag.cpp:150). A clumplet added without moving
  `hdr_end` is overwritten by the engine's next header write. The gate
  makes the engine perform exactly that write (`ALTER DATABASE ADD
  DIFFERENCE FILE`, which inserts at the front and memmoves the rest by
  `hdr_end`, pag.cpp:425) against a database fire-crab wrote, and
  requires both entries to survive. **Checked by breaking it**: with
  the update removed, that entry reads `Sweep interval: 0` — the check
  can fail.
- **`store_clumplet` refuses a header that disagrees with itself** —
  `hdr_end` not naming the terminator the walk found. That is the only
  safe answer: picking either one corrupts the other.
- **gfix sends ONE item per run, and not the one you would guess.**
  `buildDpb` (exe.cpp:207-344) is a single else-if chain, so several
  switches on one command line collapse to whichever comes first IN THE
  CHAIN — not in argv — and the rest are dropped silently with rc=0.
  Measured: `gfix -buffers 700 -housekeeping 999` sets the sweep
  interval and leaves the buffers alone, from either order; `-use full
  -buffers 700` sets the buffers and leaves the attribute alone. **This
  gate caught its own premise**: it was written asserting that three
  switches are one header write, and the engine said otherwise.
- The dpb itself has no such rule, so the parser reads all four items
  and one attach applies them in one write. No gfix command line can
  produce that, so it is a unit test rather than a gate.

### Gated
- **`qa/serve-real-gfixheader.sh`** (23 checks): each switch against
  both servers with `gstat -h` as the oracle, the else-if chain's
  precedence in both argv orders, the `hdr_end` teeth above, coverage
  that every attach carried exactly one item and that the repeat wrote
  nothing, then `gfix -v -full`.

## 2026-08-06 — `gfix -write` is not a service (W6, first slice)

### Converted
- **`isc_dpb_force_write` is honoured at attach**, which is what
  `gfix -write sync|async` actually sends. The roadmap had gfix filed
  under "gbak/gfix/nbackup as services" and that was a guess: gfix does
  not open the service manager for this switch at all — it ATTACHES
  with DPB tag 24 (consts_pub.h:59) carrying 0 or 1, and detaches. A
  server that answered only the service manager would have left the
  switch looking like it worked while changing nothing.
- **One bit, and most of it was already there.** The switch asks for
  `hdr_force_write` (ods.h:724) in the header page, which
  `fire_crab_pio::plan_for_header` has read since it was converted — it
  is what decides whether a flush opens the file with SYNC. What was
  missing was only the ability to change it: decode the flag, flip it
  in a work copy, flush the header carefully, and the very next flush
  already obeys the new mode.
- **`qa/serve-real-forcewrite.sh`** (9 checks) runs the engine's own
  tool against both servers and reads the result with the engine's
  other tool: `gstat -h` prints `Attributes force write` when the bit
  is on and nothing when it is off. async then sync, both directions,
  both servers, plus `gfix -v -full` on the database afterwards; the
  coverage check requires the server log to show a flush in *each*
  mode, since the behaviour checks alone would pass against a server
  that wrote the bit and went on flushing the way it always had.

### Found
- **Before writing a service, check whether the tool uses one.** The
  same question is now open for gfix's other switches
  (`-housekeeping`, `-sweep interval`, `-mode read_only`), which look
  like the same shape — DPB or header, not SPB.

## 2026-08-06 — POST_EVENT is a statement now (W5, first slice)

### Converted
- **`POST_EVENT` joined the PSQL surface**, and `fire_crab_evt` is on
  the path with it. A procedure containing one used to be refused
  whole — *body is outside this server's PSQL surface* — which took the
  procedure's other statements down with it; it parses, emits
  `blr_post` (blr.h:128) when compiled, and posts when interpreted.
- **The engine's law, end to end**: a post changes nothing on its own,
  the COMMIT moves the counter, a ROLLBACK swallows it, and several
  posts of one name in one transaction move the counter by that many.
  Measured through the server: 1, then 3, then a rolled-back post
  leaving it at 3.
- **The event table is per database**, keyed the way the buffer pool,
  the lock table and the caches are — a poster in one attachment moves
  the counter a listener in another is watching. A transaction that
  only posts writes no records and so reserves no transaction id, so
  posts are filed under the attachment's own key, kept far above any
  real transaction number.
- **`qa/serve-real-events.sh`** (7 checks): both servers run the same
  posting procedure and must answer the same, on commit and on
  rollback; fire-crab's counter is then read out of its own log and
  must move by the posts and not at all on a rollback.
- **What is NOT here, named rather than assumed: DELIVERY.** A client
  learns about an event over an AUXILIARY connection —
  `op_connect_request`, a second socket, `op_que_events`, `op_event` —
  and this server speaks none of it. The counter is what a delivery
  would carry, and it is right; the carrying is the next slice.

## 2026-08-06 — What per-page fetch is actually worth, and what blocks it

### Measured
- **Two costs scale with the database, not one.** One INSERT, timed
  with `FC_SRV_TIME=1`: at 6MB the work copy is 259us and the careful
  flush 2449us; **at 33MB they are 6550us and 13660us of a 32ms
  statement**. The second one is the flush's DIFF — `changed_pages`
  compares the work image against the file page by page over the whole
  file to find the handful that moved.
- **The shortcuts do not work, and knowing why is the useful part.** A
  private per-transaction working image would copy once per transaction
  rather than once per statement — but that is exactly what the buffer
  pool removed: two transactions each publishing a whole image at
  commit lose each other's rows unless the write side is held for the
  whole transaction, which is what W4 stopped doing so two writers
  could work at once. `Arc::make_mut` cannot win while the pool holds a
  reference of its own.
- **The blocker is the shape of the `ods` API**: a database is one
  contiguous `&[u8]` addressed by absolute offsets. Pages cannot be
  stored, shared or copied one at a time until that changes — so the
  work is a page-addressed image (`Vec<Arc<[u8]>>` behind a
  `pages(n) -> &[u8]`), its readers and writers converted, and a pool
  that publishes the pages that changed (which hands the flush its
  changed set and ends the diff). The roadmap carries the plan and the
  number it is worth: ~20ms of a 32ms statement at 33MB.

## 2026-08-06 — A cached plan is adopted, not copied

### Converted
- **The statement cache hands back a reference.** It stored
  `Arc<(Plan, Vec<Descriptor>)>` and CLONED both out on every hit; it
  keeps `(Rc<Plan>, Rc<Vec<Descriptor>>)` now and the connection adopts
  them — `Rc` and not `Arc` because a `Plan` holds `Rc`s and belongs to
  one connection anyway. The live statement, the parked statement slots
  and the switch between them all carry `Rc`s.
- **What that is worth, measured rather than assumed: 3.3us per prepare
  on a bulky plan** (five indexes, three checks, a default) **and 0.2us
  on a small one — against 0.0us after.** That is 0.03% of a 9ms
  statement. **The earlier claim that "the clone is the cached path's
  cost" was wrong**, and wrong in an instructive way: it came from
  comparing averages that a single cache MISS dominated. Timing the
  warm path directly says a hit was already ~0.2us and is now
  unmeasurable.
- **What is worth having is the shape, not the microseconds.** A hit is
  constant-time whatever the plan's size, and the two places that patch
  a live plan in place — the deferred index, the `Rows` cursor — go
  through `Rc::make_mut`, so a plan shared with the cache is copied
  before it is changed rather than mutated underneath it.
- **The statement itself, all hits**: a repeated SELECT is 0.26ms
  against 1.34ms with `FC_NO_STMTCACHE=1`.

## 2026-08-06 — What to compute, not what was computed

### Converted
- **The two prepare-time folds moved to fetch, and the statement cache
  went in whole.** A lone aggregate (`SELECT COUNT(*)`, `MAX(ID)`, ...)
  was COMPUTED by the planner and carried in `Plan::Scalar`, and so was
  a `GEN_ID(g, 0)` read. `Plan::Scalar` now holds a **`ScalarVal`** —
  `Fixed` for a value that genuinely is constant, `GenRead(name)` for a
  generator, `Agg(AggPlan)` for an aggregate — and one `scalar_value`
  works it out at fetch, which is where the engine works it out too.
- **The probe stays at prepare and the value does not.** Asking
  `aggregate` is how that branch learns whether the shape is one it can
  do at all — the shapes it declines fall through to the group
  machinery, which types and computes them at fetch — so the call is
  still made and its ANSWER thrown away.
- **SELECT plans are cached now**: `plan(select)` 984us → 291us and the
  statement 1.22ms → 0.50ms, with the same rows before and after
  (`FC_NO_STMTCACHE=1` to compare). Together with the DML side, a
  repeated statement no longer re-plans at all.
- **`qa/serve-real-metadata.sh` gained the check that would have caught
  it**: the same text twice with a write in between — `COUNT(*)` and a
  `GEN_ID` read — and both servers must move. It is the check that
  turns "the cache is sound" from an argument into a measurement.

## 2026-08-06 — The statement cache, wired where it is sound

### Converted
- **DML plans are cached now**, and the asymmetry is the finding: **a
  DML plan is a pure function of (schema, text)** — its defaults are
  kept as `CurrentTimestamp`/`User` variants and evaluated at execute,
  its checks, foreign keys, index operations and formats are catalog —
  while a SELECT plan is not, because an unfiltered `COUNT(*)` and a
  `GEN_ID` read are folded to constants at prepare. So the DML side
  goes in and the SELECT side waits for those folds to move to execute.
  `qa/serve-real-defaultcurrent.sh` (20 checks) is what says the
  defaults still happen per row.
- **Measured on a repeated parameterised INSERT** — the shape a cache
  is for, since a client that inlines its literals sends a new text
  every time: `plan(dml)` 645us → 514us, the statement 3.08ms → 3.00ms.
  The saving is smaller than the planning it skips because a hit CLONES
  the plan out of the cache and a DML plan is not small; handing back an
  `Arc` is the next thing to do there.

## 2026-08-06 — The statement cache, and why it is not wired

### Converted
- **`crates/wire/stmc.rs`**: the plan a statement resolves to, kept per
  attachment, keyed by the SAME generation the metadata cache uses so
  one DDL drops both — bounded at 256 entries (a client that inlines
  its literals makes a new entry per statement, and a cache without a
  ceiling inside a long-lived server is a leak with good manners), and
  refusals deliberately not remembered. Four unit tests; `FC_NO_STMTCACHE`
  to turn it off.
- **NOT WIRED, and the reason is worth more than the cache.** Wiring it
  made a statement answer wrongly: **a plan is not a pure function of
  (schema, text)**. An unfiltered `SELECT COUNT(*)` is FOLDED TO A
  CONSTANT at prepare time — the planner counts the records and answers
  `Plan::Scalar(n)` — so a cached plan freezes the count. Measured with
  the cache on: one row, insert a row, ask again, one. The same query
  WITH a filter, which is not folded, answered two.
- **What it would buy, measured before it was taken out again**:
  `plan(select)` 1104us → 299us, the statement 1.40ms → 0.50ms.
- **The next step is precise**: move the unfiltered COUNT(*) fold from
  prepare to execute — it should plan to the aggregate the filtered one
  already plans to — and the cache goes in unchanged. `Plan` and the
  DDL payload types gained `Clone` on the way, which is what a cache
  needs of them.

## 2026-08-06 — Where a statement's time goes

### Converted
- **The phase timer reaches inside the write**, with a scope form
  (`TimeSpan`) as well as the call form, so a phase can be timed
  without wrapping the code in a closure that swallows its errors.
  Measured on an indexed table, an INSERT of 3.6ms: the careful flush
  2234us, the SELECT plan 1003us (of which `choose_index` 544us), the
  DML plan 420us, executing the write 118us — **the record write itself
  2us and the index maintenance 6us** — and the image copy 84us.
- **What that says about the next items.** The flush is the disk:
  Forced Writes is a synchronous write per page and the engine is in
  the same regime, with the commit already batching a transaction's
  statements into one. `choose_index` calls the optimizer per
  statement, which re-derives its plan from the SQL and the index
  metadata every time — a STATEMENT CACHE, which the engine has and
  fire-crab does not, and which the roadmap now names as the next item.

## 2026-08-06 — The last whole-file write

### Converted
- **A generator draw stopped rewriting the database.** It was the last
  `fs::write` of the whole image left in the write path, and it showed:
  measured, one `GEN_ID` cost **5.5ms on a 2MB database and 26.4ms on a
  5MB one** — the shape of an image write and nothing else. Draws now
  install into the pool like every other write and the commit flushes
  them: **2.12ms and 3.68ms** on the same two files.
- **And so did putting an image back.** `restore_db` wrote the whole
  file to undo a few pages; it goes through the careful flush now,
  which compares against the disk and writes what differs.
- **A committed draw survives `kill -9`**, and `gfix -v -full` finds
  nothing wrong with the file afterwards.

### Fixed
- **The image-path rollback owns a flush too.** A generator is not
  transactional: a rolled-back transaction's DRAW survives, which the
  generator windows implement by writing the settled value FORWARD over
  the restored image. With the flush deferred to commit, nothing then
  carried it to the disk — and `qa/serve-real-gendurable.sh` said so
  precisely, the engine answering 51 where fire-crab answered 50. The
  same lesson as the DDL commit, one path further along: every route
  out of a transaction has to know whether it owns a flush.

## 2026-08-06 — The commit is what writes

### Converted
- **A statement's write stops at the pool.** Its pages are installed
  for every attachment to see and left DIRTY; the COMMIT is the one
  careful flush that puts them on the disk, carrying the transaction's
  own two bits with them. That is what a page cache is for, and the
  measurement said so: an autocommit INSERT was paying TWO flushes,
  ~866us each of a 2.78ms statement — one for the statement and one for
  the commit. A transaction with many statements now pays one.
- **It is also the right durability.** Pages no commit has reached are
  pages a crash is entitled to lose: killing the server mid-transaction
  now leaves the file with exactly the committed rows and `gfix -v
  -full` finding nothing wrong, where before the uncommitted rows were
  already on disk (invisible, but there). And what must never be
  reordered — the data before the TIP bits that make it real — is the
  careful flush's own business, which now sees the whole set at once
  rather than one statement at a time: `qa/serve-real-carefulflush.sh`
  is unchanged and green, largest flush 5 pages.
- **A transaction id is not what makes a commit** — the bug the gates
  caught the moment the flush moved. `commit_tx` returned early when
  the transaction had reserved no id, which is exactly what a DDL-only
  transaction looks like: its catalog rows are settled as they are
  written, so it never needs one. Its PAGES were dirty in the pool all
  the same, and nothing put them on the disk — `qa/serve-real-alterdefault.sh`,
  `alterdomaintype` and `altercomputed` said so in the plainest way
  available, the engine reading the file and answering *Table unknown*.
  The commit now flushes whatever the transaction dirtied, id or no id,
  and skips the work entirely when it wrote nothing at all.
- **INSERT 2.78ms → 2.52ms.** `qa/serve-real-undo.sh`'s coverage check
  was re-pinned: a rollback's flush now carries what the transaction
  dirtied as well as its two bits, so the number is a handful of pages —
  bounded by the work, not by the database — rather than exactly one.

## 2026-08-05 — The metadata cache

### Converted
- **The catalog is read once per schema, not once per statement.**
  Measured first, with a new `FC_SRV_TIME=1` switch that times a
  statement's phases: an INSERT cost 8.2ms, of which **5.6ms was
  building the plan** — the work copy 111us and the careful flush
  957us. Planning was that expensive because every plan re-derived the
  table from the FILE: `RDB$RELATIONS` for the id,
  `RDB$RELATION_FIELDS` + `RDB$FIELDS` for the columns, `RDB$FORMATS`
  for the descriptors, then `RDB$INDICES` and its segments for the
  index operations, the NOT NULL fields, the identity column, the
  qualified name — each a walk of a system relation, for an answer only
  DDL can change.
- **So `crates/wire/mdc.rs` holds them**, per database, keyed by a
  GENERATION that only DDL advances — the engine's own metadata-cache
  rule, since a million inserts do not change what a table's columns
  are. It also follows the buffer pool's EPOCH: a file the pool
  re-read is a different database, and everything derived from the old
  one goes.
- **Measured after the first pass: plan 4857us → 1809us, and the
  INSERT 7.4ms → 4.3ms**, on the same two-row table.
- **And then the rest of the plan, measured phase by phase.** With the
  first cache in, `plan(dml)` was 1852us: `plan:defaults` **1277us**,
  checks 207us, FKs 195us, NOT NULL 24us, index operations 0 (cached).
  The defaults walk the whole of `RDB$RELATION_FIELDS` — a row per
  column of every relation in the database — and read a blob per
  default, for an answer that depends on the TABLE, not the statement;
  only which columns the statement NAMED is per statement. Split in
  two: `table_defaults` is cached, with a per-column "there is a
  default here and it cannot be evaluated" marker so a statement that
  omits that column still refuses and one that supplies it still does
  not care. The FK partnerships and the check predicates followed (the
  latter keyed by the guard as well as the table, since an UPDATE's
  answer depends on which columns it sets).
- **Plan 5498us → 402us, and the INSERT 8.2ms → 3.06ms.**
- **The SELECT planner had the same problem**, and the timer said so:
  `plan(select)` was 902us of a 1.20ms SELECT. Its own id and columns
  read, the formats it decodes with (`select_formats` — the system
  relations' bootstrap walk when `RDB$FORMATS` has nothing) and the
  computed-column sources now come from the same cache. Left uncached
  deliberately: `choose_index`, 232us, which depends on the
  statement's filter and ORDER BY and not only on the schema.
- **Where the session's statements ended up**, timers off:
  **SELECT 1.24ms → 0.94ms, INSERT ~7.9ms → 2.78ms.** And the timing
  switch itself reads its environment variable ONCE, in a `OnceLock` —
  it wraps hot paths, and `env::var` per call would have made the
  instrument part of what it measures.
- **`qa/serve-real-metadata.sh`** (5 checks) runs a DDL-then-DML script
  — add a column and write it, create an index and write through it,
  add a foreign key and write across it — three ways: through the
  engine, through fire-crab, and through fire-crab with `FC_NO_MDC=1`.
  All three must agree, which is what says the cache changed no
  answers; and the pool's counters (`mdc: hits 19 misses 27
  invalidations 12`, read at the connection's END rather than its
  start) say it was used and that DDL really dropped it.

## 2026-08-05 — The lock manager, participating

### Converted
- **W4 is done: `lck` is wired, and the write side is one statement
  long.** The database's write side used to be held from a
  transaction's first write to its commit, because a rollback put an
  image back; now that a rollback is two bits, it covers the
  read-modify-write of ONE statement and is released between requests.
  Two transactions can be open and writing at once — and what
  arbitrates a row they both want is the lock table.
- **The engine's own mechanism, not a lock per record.** Firebird does
  not lock records: a writer that meets a version belonging to another
  transaction reads that transaction's STATE, and if it is still active
  it waits — on a lock the transaction holds over its own id
  (`LCK_tra`, series 4) for as long as it lives. `crates/wire/dblocks.rs`
  is that, in two calls: `hold_transaction` at a transaction's first
  write, `wait_for_transaction` by a writer that met one. When the
  holder ends, the waiter wakes, **re-reads the row and applies its
  write to what it now finds** — the engine's WAIT and re-read, in
  `with_conflict_wait`, which is also where the write side is dropped
  before waiting (the transaction being waited for needs it to commit,
  and that deadlock is not one the lock table could see).
- **And the deadlock scan answers.** Two transactions each waiting on
  the other close a cycle in the wait-for graph, and `fire_crab_lck`
  denies the second rather than letting it hang — reported with the
  engine's own `isc_deadlock` (335544336), so a driver reads SQLSTATE
  40001 and retries; a wait that runs out of time gets
  `isc_lock_conflict` (335544345). The table's deadline machinery
  (`enqueue_deadline` + `expire`) is what bounds the wait, converted
  long ago with nothing calling it.
- **Measured, against the engine, on every probe**
  (`qa/serve-real-concurrency.sh`, 20 checks — all of them now the
  engine's answers rather than recorded divergences):

  | probe | engine | fire-crab |
  |---|---|---|
  | an uncommitted row, from another attachment | invisible | invisible |
  | a writer wanting an UNRELATED row | not held up | not held up |
  | a writer wanting a row another transaction holds | waits, then writes | waits, then writes |
  | two transactions waiting on each other | exactly one denied | exactly one denied |
  | the deadlock's status code | 335544336 | 335544336 |

  Plus the coverage half, read out of the server log: `locks: holds 10
  waits 3 grants 2 deadlocks 1` — the lock table was on the path, and
  the wait-for scan really denied a cycle.
- **A snapshot taken when it is needed, not at transaction start.** A
  transaction whose undo is an image (DDL, an open savepoint) keeps the
  write side, and the image it would put back is refreshed at every
  statement boundary until then — restoring the transaction's opening
  image would otherwise undo another connection's commits that landed
  in between. It costs a refcount bump, which is the other reason
  snapshots stopped being copies.

### Fixed
- **"Has this transaction written?" stopped meaning "does it hold the
  write side".** They were the same question while the side was held
  from a transaction's first write to its end; once it became one
  statement long, a transaction that wrote and then answered a SELECT
  held nothing — and its ROLLBACK concluded there was nothing to undo,
  so the GENERATOR COMPENSATIONS never ran and a rolled-back
  `SET GENERATOR` kept its value. `qa/serve-real-genwrite.sh` and
  `qa/serve-real-gendurable.sh` caught it (17 checks between them). The
  transaction now carries the answer itself.

## 2026-08-05 — A rollback is two bits

### Converted
- **Undo by transaction STATE, not by image.** A transaction that wrote
  only records is rolled back by marking it `tra_dead` — two bits in
  the TIP — where it used to be undone by putting back the whole
  database image the transaction started from. The rows stay on the
  pages, the index entries naming them stay in the trees, the pages it
  allocated stay allocated, and none of it counts, because every reader
  walks past a version whose transaction it does not count. **That is
  what the engine leaves behind too.**
- **The engine's own garbage collector takes them.** New gate
  `qa/serve-real-undo.sh` (16 checks + one observation): after fire-crab
  rolls back 200 inserts, all 202 versions are still on the pages
  (counted before the engine is let near the file), the engine reads 2
  rows, `gfix -v -full` finds nothing wrong, and `gfix -sweep` collects
  every rolled-back version — the engine treats a transaction fire-crab
  marked dead exactly as it treats its own, which is a stronger
  statement than "the rows are hidden". A plain SELECT usually collects
  them too (202 → 34: Firebird's COOPERATIVE GC, a read taking dead
  versions with it), but **whether a given read collects is the
  engine's own scheduling** — it was seen collecting nothing — so the
  gate reports that number and asserts the sweep.
- **Measured**: a rollback flushes ONE page instead of the database (the
  gate asserts it from the careful-flush trace), and 200 rolled-back
  inserts on a 20MB database cost 32ms before and 11ms now — the
  remainder being the whole-image copy every write still makes, which is
  what W2's per-page fetch removes.
- **Snapshots are free now.** A published image is never edited in
  place, so a transaction that may need to put the file back keeps a
  REFERENCE (`Arc<Vec<u8>>`) rather than a copy: `snapshot_db` costs a
  refcount bump where it used to copy the whole database, once per
  transaction and once per savepoint.
- **The carve-out is measured, not assumed.** An image is still what
  undoes a DDL statement — this server's catalog rows are settled as
  they are written — and a `ROLLBACK TO` a mark, which asks a
  transaction to undo part of itself; those transactions carry
  `Database::image_undo` and take the old path. The gate holds both
  against the engine.

### Fixed
- **`SELECT COUNT(*)` counted record HEADERS, not rows.** With no
  filter it took a decode-free fast path over live primary headers,
  which was right only while every transaction in the file was
  committed. The moment a rollback stopped rewriting the database, the
  rows it left behind were still headers — and a refused
  `INSERT ... RETURNING` whose transaction the driver rolled back came
  back as `COUNT(*) = 1` against the engine's 0.
  `qa/serve-real-outblr.sh` caught it. The fast path now walks the
  version chain through `tra::visible_exists` — the same walk the
  decoding path does, with the images left alone, because a count needs
  the answer and not the bytes — and `qa/serve-real-undo.sh` asks
  fire-crab for the count itself rather than only asking the engine.

## 2026-08-05 — A transaction that has not committed

### Converted
- **Real transaction state.** A transaction now reserves ONE id at its
  first record write and leaves it `tra_active` in the TIP; every
  record it writes carries that id; **COMMIT is the two bits** that flip
  it to `tra_committed`. A rollback still restores the image snapshot,
  and when there is none to restore the transaction is marked
  `tra_dead` — the other way the engine ends one it will not honour.
  New in `ods::dml`: `begin_active_tx`, `set_tx_state`,
  `insert_record_under`, `delete_records_under` (the TIP slot
  arithmetic the committed path already had, deduplicated into
  `tip_bits_at`).
- **Every record walk reads through the version chain**, which wires
  `fire_crab_ods::tra` — converted and gated since the MVCC increment,
  never called by the server. `ReadView` asks
  `tra::visible_version` for the newest version whose transaction this
  attachment counts (committed, its own, or the system transaction) and
  decodes it with THAT version's format, not the chain head's. It
  replaces `is_primary_record()` in the full-relation walks, the
  record-number fetch, the index-candidate fetch, the DML target
  collectors and the uniqueness check — a write reads what its own
  transaction sees, so it neither updates nor duplicate-refuses against
  rows nobody has committed.
- **The system transaction is committed by definition.** Measured: id
  0's two bits read `tra_active` in every real database, because it is
  not a transaction anybody started — the engine answers for it in code
  (tra.cpp's snapshot-state lookup). Reading it as active would have
  hidden `RDB$PAGES` and with it the catalog.
- **Result** (`qa/serve-real-concurrency.sh`): an uncommitted row is now
  **invisible** to other attachments, the engine's own answer, where the
  previous increment had exposed it as this server's one remaining
  isolation divergence. What is left is blocking GRANULARITY — the
  engine blocks a second writer only on a conflicting row; this still
  holds one write side per database — which is what `lck` is for.

- **A connection that vanishes mid-transaction leaves it DEAD, not
  open.** The engine ends an uncommitted transaction when its
  attachment goes; the connection loop now marks one `tra_dead` on the
  way out, so its rows count for nobody and the engine's own sweep can
  collect them. Left active, they would be a transaction that never
  ends.
- **Cost: none measurable.** The transaction id is reserved inside the
  statement's own working copy rather than an install of its own, so a
  write still clones the image once — 300 inserts, five alternating
  rounds against the pre-change binary: 8.55ms/row against 8.65ms;
  point queries and scans unchanged. It also means a statement that
  FAILS burns no transaction: its copy is dropped, the header still
  reads what it read, and the next write reserves the same number.
- **The engine is the oracle for all of it.** `qa/serve-real-concurrency.sh`
  (14 checks) holds a transaction open in fire-crab and asks ISQL what
  is in the file: the row is already on the pages — every statement
  flushes — so the only thing hiding it is the TIP entry, read by the
  engine's own code. It does not see the row, and sees it the moment
  fire-crab commits.

### Fixed
- **A careful flush must diff against the FILE, not the last thing
  published.** Found by `qa/serve-real-update.sh` the moment a
  transaction id was reserved in an install of its own: the header and
  TIP pages it changed were equal in both halves of the next
  statement's comparison, so the flush found nothing changed and **they
  never reached the disk** — leaving records whose transaction id was
  above the file's `hdr_next_transaction`, 16 record-level errors from
  `gfix -v -full`, and a sweep that collected nothing. The pool now
  keeps the image as it stands ON DISK (`SharedImage::flushed`) and
  every flush diffs against that.

## 2026-08-05 — One file, one image

### Converted
- **The buffer pool** (`fire_crab_cch::pool`) — the shared resource the
  concurrency oracle found missing the day before. The pages of a
  database now live **once per file per process** instead of once per
  attachment: `load_database` goes through the pool rather than
  `std::fs::read`, readers take a reference-counted snapshot of the
  image (so a writer installing a new one never changes it under a read
  in progress), and **writers are serialized per database** — the write
  side is taken at a transaction's FIRST write and held until it commits
  or rolls back, because this server undoes a rollback by restoring a
  whole-image snapshot and must not be able to restore over another
  connection's committed rows. A connection that never wrote no longer
  "restores" anything. The pool re-reads a file that changed underneath
  it (every gate deletes and re-creates its scratch database against a
  running server) and forgets a dropped one.
- **Both divergences the oracle recorded are gone**, measured by the
  same probes with the engine's half asserted alongside: an attachment
  opened BEFORE another's commit now sees it (was: frozen at attach, for
  the life of the connection), and 20 concurrent inserts across two
  attachments now leave **all 20 rows** (was: 10, one image landing
  whole over the top of the other) — with `gfix -v -full` still finding
  nothing wrong with the file. `qa/serve-real-concurrency.sh` was
  rewritten around what is left, and gained a COVERAGE section that
  reads the pool's own counters out of the server log: attachments that
  found the image resident, and writers that queued behind another.
  Both non-zero is what makes the behaviour checks evidence about the
  pool rather than about a process that happened to be alone.
- **What is still different, and now measured rather than assumed.**
  The serialization is DATABASE-wide where the engine's is row-wide (a
  second writer waits even for an unrelated row), and an uncommitted row
  is VISIBLE to other attachments — fire-crab marks a write's
  transaction committed in the TIP as it writes it, so there is no
  in-flight state for a reader to skip. While the image was private
  neither could be seen from outside. The first is what W4 (`lck`) makes
  row-granular; the second wants real transaction state, not more
  locking. **W4 is unblocked**: there is a shared resource to arbitrate.

## 2026-08-05 — Two attachments are two databases

### Guarded
- **The concurrency oracle, and what it found.** Every gate in this
  suite compared ONE session's answers, so nothing had ever asked what
  two attachments do to each other — which is exactly the question W4
  exists to answer. `qa/serve-real-concurrency.sh` opens two and
  measures both servers. The engine BLOCKS a second writer (default
  WAIT). fire-crab does not, and the reason is not a missing lock
  manager: `load_database` does `std::fs::read(path)` into an owned
  `Vec<u8>` once per connection thread, so **every attachment holds a
  private full-file copy**. An attachment opened before another's commit
  never sees it (the write is durable and on disk — one opened after
  sees it, and so does the engine); two attachments inserting 10 rows
  each end with 10 rows, one image having overwritten the other; and
  `gfix -v -full` calls the result perfectly valid, because it is one
  writer's *consistent* image, whole, over the top of the other's.
  **W4 therefore cannot be started** — a lock manager arbitrates a
  shared resource and there is not one yet. Its prerequisite is W2's
  read path, which the roadmap had listed as an independent item.

## 2026-08-05 — The key the engine files in the wrong place

### Converted
- **DESCENDING indexes are keyed now**, and the arithmetic was READ off
  the engine's own index rather than derived. An ascending and a
  descending index over the same values: `1 → bff0 / 400f`,
  `2 → c0 / 3f`, `'ab' → 6162 / 9e9d`, `'abc' → 616263 / 9e9d9c` — the
  descending key is the bitwise COMPLEMENT of the ascending one, taken
  after the ascending zero-chop and not re-chopped, which is exactly
  what the write side already produced. Two things follow: the BOUNDS
  SWAP (a larger value is a smaller key), and the comparison is not
  `memcmp` — a shorter key pads with **0xFF**, so a key that is a byte
  PREFIX of another sorts AFTER it. That second rule is both recorded
  misses, and it explains why the integer one looked unrelated to the
  text one: a zero-chopped key like 2's `c0` IS a prefix of 3's `c008`.
  The rule is `btw::key_cmp_desc` — the write side had it, and
  `lookup_range` asks for it rather than restating it, which also closed
  a latent flaw in `lookup_key`, where a UNIQUE or FK descending index
  compared its bounds with plain `memcmp`. Compound descending indexes
  still scan.
- **Scaled NUMERIC/DECIMAL columns are keyed now.** A `NUMERIC(9,2)` is
  a LONG at scale -2 whose key is the DOUBLE 12.5; a `NUMERIC(18,2)` is
  an INT64 taking the `INT64_KEY` form. The encoder always handled both
  — what was missing was carrying the LITERAL to the column's own scale
  before asking for a key, so `pick_for_terms` refused every scaled
  column and the engine indexed `WHERE N92 = 1.50` where fire-crab
  scanned. A literal that does not land on the column's scale EXACTLY
  still scans: `N > 12.505` has no key at scale -2, and rounding one out
  moves the band's edge, which drops rows no filter above can recover.
  FLOAT/DOUBLE columns keep scanning — their key is the value's own
  bits. `qa/serve-real-index.sh` 359 → 387 checks, 14 DIFF against the
  previous commit, all of them coverage and none of them answers.

### Fixed
- **`i64::MIN` can be written now, and it is keyed where the ENGINE
  files it.** Two halves the roadmap had said to do together or not at
  all. The literal parse read a digit run WITHOUT its sign (a leading
  `-` is a separate unary node), so `9223372036854775808` overflowed
  `i64` and the statement was REFUSED though the value is
  representable — measured, the engine folds the sign in before typing:
  `-<digits>`, `- <digits>` and `-(<digits>)` all describe INT64, the
  bare magnitude is INT128, past 2¹²⁷ it is DECFLOAT(34). And the write
  key, which the entry had guessed at: read off indexes the engine wrote
  itself, `-9223372036854775808` and `0` share the key
  `800000000000000080`. **The engine files `i64::MIN` under zero's
  key** — the overflow sends the scale loop one bucket on, and `q *= 10`
  on `i64::MIN` wraps to exactly 0. It is a defect and it is the
  engine's alone: equality finds such a row, every RANGE misses it
  (`A < -9223372036854775807` answers nothing though the row exists;
  the same predicate with `A+0` returns it). fire-crab matches it,
  because a key is an ADDRESS in a shared file and a row written
  elsewhere is one the engine cannot find. Gated by writing the row with
  fire-crab and reading it back with the engine, plus `gfix -v -full`.
- **`Expr::Neg` wrapped silently** where `+` and `-` beside it have
  always raised. Nothing could reach it until the literal became
  spellable; the engine describes `- -9223372036854775808` as INT64 and
  raises 22003 at the row, which that arm now does.

## 2026-08-05 — A modifier that dropped the select list, and a set that is a sort

Two wrong answers under `FIRST`/`SKIP`/`DISTINCT`, both found by asking
a question the gate had been phrased to avoid, and one queued roadmap
item retired as an artefact of the measurement rather than a divergence.

### Fixed
- **A modifier must still run the SELECT LIST.** The modifier's own
  columns are POSITIONAL over rows the inner plan has already projected
  (`field_id: i, expr: None`); one path fed them BASE RECORDS instead,
  so every select-list EXPRESSION was dropped and column *i* of the
  TABLE answered in its place. `SELECT FIRST 2 CAST(S AS INTEGER) FROM
  TE` returned the ID column — 1 and 2 — where the engine returns 10 and
  20, and `SELECT DISTINCT CAST(S AS INTEGER) FROM TE` returned four
  rows where the engine raises. **It hid behind the batch fetch**, which
  materialises the cursor through `branch_rows` first and only falls
  through to this path when THAT returns `None` — which happens exactly
  when some row RAISES. So one unconvertible row silently corrupted the
  answer for every good one, and a fixture without a raiser could never
  see it. The inner `Project`'s own `cols` now turn each record into a
  projected row before the modifier's positional columns read it.
- **`SKIP` without `FIRST` streams too** — there is no stop, but no
  reason to materialise: the engine delivers row 2 of `SKIP 1 <raiser>`
  before it raises on row 3.
- **`DISTINCT` is a SORT, not a filter.** The engine does not remove
  duplicates in place, it sorts and drops equal neighbours — `PLAN SORT
  (TD NATURAL)`, with or without an index available — so the set arrives
  ASCENDING over every output column left to right, NULLs first. `UNION`
  is the same node; `UNION ALL` does not sort. fire-crab kept scan
  order. **Not cosmetic: a modifier SLICES that sequence**, so `SELECT
  FIRST 2 DISTINCT A FROM T` answered 30 and 10 where the engine answers
  NULL and 10 — a different ROW SET out of a difference in row ORDER.
  An explicit `ORDER BY` REPLACES that sort rather than sitting under it
  (there is one sort in the engine's plan and those are its keys); the
  first attempt at this re-sorted after de-duplicating and broke exactly
  that case, which the gate caught.
- **Why no gate saw either.** Every `DISTINCT` check in
  `qa/serve-real-modifiers.sh` pinned the order with `ORDER BY 1`, which
  the file's own header states as a deliberate choice — and it is the
  right one for `FIRST`/`SKIP`, where "the first two" is undefined
  without it. For `DISTINCT` it removed the question instead of
  answering it. The gate is 48 → 66 checks; 18 DIFF against the pre-fix
  binary.

### Guarded
- **A differential must hold the TRANSPORT fixed** — the fourth time
  this suite has measured its own environment (after `NODE_PATH` drift,
  isql `AUTODDL` and `FORCE_COLOR`). The roadmap's queued R8 item said
  the engine raises a blocking node's error at OPEN where this server
  announces the result set and raises at the first FETCH. Asked over the
  same transport, it does not: a bare FILE PATH attaches the EMBEDDED
  engine (`MON$REMOTE_PROTOCOL` NULL), which raises at open, while the
  SAME engine on the SAME file over `localhost/3050:` announces and
  raises at fetch, exactly as fire-crab does. The item is retired and
  the gate now reaches both servers over TCP.

## 2026-08-02 — Three refutations, three laws re-probed

Three adversarially-confirmed divergences, each re-probed against the
live engine before the fix: expression describe widths over multibyte
charsets, the bind-time invariant pass raising into OR-groups the
engine never reaches, and the literal bad-escape LIKE raising where the
engine's lenient-prefix pre-filter answers.

### Fixed
- **Text expression widths are CHARACTER counts, scaled at emission**
  (out-blr refutation): `SUBSTRING(U6 FROM 1 FOR 3)` over a VARCHAR(6)
  UTF8 column described 3 bytes where the engine describes 12, so both
  node-firebird generations got a spurious per-row truncation raise;
  `U6 || 'x'` described 100 vs the engine's 28. Probed the full
  {SUBSTRING FOR/LPAD/RPAD/LEFT/UPPER/TRIM/`||`/COALESCE} x {NONE col,
  UTF8 col, WIN1252 col, literal} matrix under UTF8, WIN1252 AND NONE
  attachments (SQLDA_DISPLAY): the algebra is charset-independent in
  characters; the announced charset is the ATTACHMENT's whenever it
  names a real one, the operand's own under a NONE attachment (NONE
  and OCTETS operands keep theirs); of two different real charsets the
  FIRST operand's wins; a FOR count past the source caps at the
  source's width. text_form now runs in characters, real-charset
  expressions ride a second negative sub_type sentinel (enc_real_cs)
  resolved beside ATT_SUBTYPE at describe emission, and cs_join
  carries the probed join. Six new outblr pins (32 checks).
- **The invariant pass walks CONJUNCTS, not DNF groups** (tri-state
  refutation, a regression): `(1=1 OR 1/0=1) AND ID>0` and
  `ID>0 OR 1/0=1` raised at bind where the engine answers every row.
  Probed model: every fully row-independent TOP-LEVEL conjunct
  evaluates ONCE at open - even over an EMPTY table (`WHERE 1/0=1`
  and `? LIKE ?bad` both raise with zero rows; `1=0 AND 1/0=1` does
  not; `ID/0=1 AND 1=0` answers no rows - the FALSE invariant kills
  the scan the row-dependent division never reaches) - while a
  conjunct with any row-dependent part evaluates whole, per row, in
  written order under the engine's short-circuit (OR stops at TRUE,
  AND at FALSE, UNKNOWN at neither). The DNF now carries per-term
  conjunct provenance (parse_predicate tags, kept 1:1 through
  resolution and bind), Predicate::matches evaluates conjunct by
  conjunct, and the bind pass raises/drops/strips by conjunct. The
  distributed spelling `1=1 AND ID>3 OR 1/0=1 AND ID>3` still raises
  per row exactly as the engine does - same DNF, different provenance,
  different answer, both probed.
- **Literal bad-escape LIKE gates on the LENIENT PREFIX** (tri-state
  refutation): `NAME LIKE 'a!bc' ESCAPE '!'` answers [] when no row
  starts with 'abc' (the bad escape processed as if it escaped the
  next character; prefix stops at an unescaped wildcard or trailing
  escape; per-byte case-sensitive starts_with - probed 'abcd' raises,
  'abX' answers), raises 22025 on the first reached prefix-hit row.
  The gate is the engine's DSQL-time rewrite of a LITERAL pattern
  only: a BOUND pattern (`NAME LIKE ?`), NOT LIKE, and a non-text
  side (`N LIKE '1!2'`) all raise ungated, and a `?`/expression text
  side gates the same (`? LIKE 'a!bc'` bound 'zz' answers [], bound
  'abc' raises even over zero rows - the conjunct is invariant).
  Term::BadLike / Term::BadExprLike carry the prefix; the select-list
  value path (IIF) keeps its ungated value-gated raise. Twelve new
  intlike pins (40 checks), five new paramshapes pins (114).

### Recorded
- DNF flattening tags only TOP-LEVEL conjuncts, so a parenthesized
  invariant OR nested BELOW another OR still shows DNF raise-order:
  `((1=1 OR 1/0=1) AND ID>3) OR ID=1` raises on the first row failing
  ID>3 where the engine short-circuits the inner OR once and answers
  (probed both ways). Exact fidelity needs tree-shaped evaluation,
  its own slice.
- `LPAD(U6, ?, 'x')`-style NON-literal counts still describe the
  32765 NONE catch-all where the engine announces 32764 in the
  attachment charset - describe-only, no raise flip observed.
- The engine's OCTETS-expression law is pinned only where probed
  (UPPER/`||` over OCTETS keep OCTETS under a UTF8 attachment);
  OCTETS joined with a real charset is unprobed and keeps cs_join's
  first-real answer.

## 2026-08-02 — W1 reaches the subquery

The subquery surface never consulted the optimizer: all three inner
evaluators walked their tables with full scans. The engine, probed,
drives the inner table's index whenever the subquery's OWN WHERE names
an indexed column - and does NOT for the plain correlated semi-join
(it hash-joins over an inner NATURAL scan, exactly fire-crab's fold
model), so the fold stays; the slice is the inner residual WHERE only.

### Converted
- render_toks renders the de-aliased, de-correlated residual WHERE
  back to SQL for fcopt's gatekeeper (unrenderable tokens = scan,
  never a guess - fcopt refuses aliased FROM, which is why the text
  is reconstructed); eval_subquery's two walks and
  build_correlated_lookup's one became for_each_candidate with the
  chosen index; group_output takes the index through leaf_source.
  The candidates-not-answers law is inherited from records_for - the
  closures' predicates are byte-identical, and the recno dedup is
  what keeps a scalar subquery ALIVE after a key UPDATE (a stale
  double-return would refuse as multi-row where the engine answers).
- New qa/serve-real-subqindex.sh (54 checks): band-edge behavior vs
  the engine, coverage via the new "[srv] subq index:" trace
  (deliberately NOT containing the "index scan:" substring the index
  gate's zero-assertion greps), natural-shape non-coverage, DML
  stale-entry probes, FC_NO_INDEX twin three-way equality.

### Fixed
- qa/opt-plans.sh was red at clean HEAD: fcopt no longer refuses two
  populated-join statements and matches the engine's plans - the
  stale prefuse expectations became pcheck equalities.

### Recorded
- The OUTER query of a folded subquery still scans (plan_query_inner
  hands the ORIGINAL text to choose_index; fcopt refuses subqueries) -
  the adjacent follow-up, answers already engine-identical.
- fcopt's aliased-FROM refusal: converting it would delete the
  reconstruction.

## 2026-08-02 — Three truth values, in written order

The engine evaluates INVARIANT conjuncts - parameters-only,
literals-only - BEFORE the scan, in written order, with FALSE beating
error beating UNKNOWN (probed: `1=0 AND 1/0=1` answers no rows where
`1=NULL AND 1/0=1` raises). fire-crab's two-valued Term::matches could
not express that law; it is tri-state now.

### Fixed
- Term::matches answers Result<Option<bool>> - UNKNOWN is distinct
  from FALSE, and Term::Never split into invariant-dead vs per-row
  Unknown (they answered alike and the engine does not treat them
  alike). The invariant pass in Predicate::bind walks row-independent
  terms in written order; a dead group is dropped, a fully-TRUE
  invariant OR-group suppresses later groups' errors (`1=1 OR bad`
  never raises - probed).
- The literal bad-escape bug: `NAME LIKE 'a!bc' ESCAPE '!'` had been
  ANSWERING wrong rows; invalid_escape now raises value-gated in the
  Like eval arms, and the wire says 22025/335544702 instead of a
  generic error. The pre-existing `ID=99 AND 1/0=1` twin gap closed
  free.
- `N LIKE ?` and the literal `N LIKE '1%'` family on INTEGER columns;
  scaled NUMERIC/INT128 columns under STARTING/LIKE, literal and
  param (fc's Value::Scaled render matches the engine's CAST matrix -
  probed before trusting); `UPPER(NAME) LIKE ?` via the same arm.

### Converted
- paramshapes grew to 109 checks (constant-law section: five
  raise-on-both, five answer-on-both pairs); new
  qa/serve-real-intlike.sh (28 checks) for the literal shapes.

### Recorded
- Text literals against numeric columns (`N BETWEEN '1' AND '3'`,
  `N = '2'`...) - engine answers, probes attached, unblocked by this
  machinery but its own slice.

## 2026-08-02 — The client's declaration is the contract

fire-crab had been reading and discarding the client's declared output
message BLR - answering full values where the engine, honoring the
client's own too-narrow declaration, raises per-row truncation.

### Converted
- `isc_dpb_lc_ctype` parsed at attach (absent = NONE); the out-BLR
  parsed at op_fetch/op_execute2 (mirroring parse_param_blr); the row
  encode enforces the engine's probed capacity rule: transliterate
  path exempt entirely, silent trailing-blank trim delivering
  padded-to-cap, else the exact status vector with the UNTRIMMED
  actual (a CHAR(5) 'ab' raises expected 1, actual 5). Rows before the
  failing row still ship; INSERT..RETURNING raises and does not
  persist, on both sides.
- Expression describes gained the charset dimension the probe table
  demanded: UPPER(V6) stays NONE while V6||'x' announces UTF8 at 4
  bytes per char - the live describe path is answer_prepare, not the
  test-only build_describe the spec first anchored.
- New qa/serve-real-outblr.sh (26 checks) running the SAME statements
  through the stock 2.11.0 driver (must get the same error at the
  same row) and the patched 2.14.1 (must get the same rows).

### Found, not fixed (recorded in the roadmap)
- EXECUTE PROCEDURE on an ENGINE-created FB6 procedure fails "no such
  procedure" - likely PUBLIC-schema lookup.
- qa/auth-srp.sh harness bugs ($0-relative NF path, dead default
  port, short security-db wait).

## 2026-08-02 — What the second refuters found

An adversarial pass over the day's two implementation increments
refuted both; three findings fixed, one boundary priced and recorded.

### Fixed
- **Invalid ESCAPE sequences matched as literals where the engine
  raises 22025.** The engine validates a LIKE pattern's escapes at
  EXECUTE — the escape must precede `%`, `_` or itself, and may not
  end the pattern — and only against a non-NULL tested value (a NULL
  bind answers no rows on both sides, which is why the check lives in
  the bind, not the parse). `invalid_escape` + the ParamLike bind arm.
- **Item 33 was decided by a bare `RDB$` name-prefix**: `SEC$USERS`
  answered PUBLIC where the engine says SYSTEM. The prefix set is now
  RDB$/MON$/SEC$; the true discriminator is the relation's SYSTEM
  FLAG, so a USER table quoted into an `RDB$` name still answers
  SYSTEM here and PUBLIC there — a recorded boundary.
- **A derived side's RENAME hid the base field name in JOINs** — the
  residual recorded since the fname increment, now closed for free by
  the machinery this slice added: `JoinSide` carries per-column
  `fnames` from its inner plan, and the named-col, star and grouped-key
  producers let the inner symbol shine through (probed:
  `(SELECT X AS C FROM T) D` joined answers field X).

### Recorded (fail-closed, its own slice)
- **DOUBLE binds refuse where the engine answers** on every
  param-tested shape (`? BETWEEN 1 AND 3` bound 1.5 — engine: all
  rows; fc: refuses at execute) — and the root is pre-existing in the
  mirrored comparison leaves (`? >= 1.5` bound 1.5 refuses too, so the
  previous increment's "already answered every mirrored comparison"
  overclaimed: it held for text and integer binds only). Matching the
  engine needs its double-to-text/exact-compare rendering rules — the
  known minefield — so the refusal stands, priced: a JS client binding
  a fractional number gets an error, never a wrong row.

## 2026-08-02 — The describe names its sources

Items 17 (relation), 18 (owner), 25 (relation_alias) and 33 (schema)
join the describe — and the plan's own item numbers were wrong: the
relation alias is 25, not 34. fire-crab's 34 arm was dead code no
client ever requests, and the engine answers item 25 for every query
(empty payload when no alias) while fire-crab omitted it entirely —
invisible to a field+alias comparison.

### Fixed
- `ProjCol` carries `relation`/`rel_alias` (None = "", the fname
  precedent); ~14 producer categories stamp the probed engine answers:
  the single-table path, RETURNING, all four JoinSide constructors
  (per-column relations mapped back through the combined offsets),
  views (stamped on EVERY column — an expression view column still
  carries the view), derived tables and CTEs (base relation shines
  through under the OUTERMOST binding alias; a CTE's name IS an alias
  where a view's name is NOT), unions (first branch's relation+alias
  under the existing all-plain predicate), procedures, group keys
  (plain keys only), the subquery fold (an inner FROM alias ESCAPES),
  and correlated lookups.
- Owner derives at emission: SYSDBA exactly when a relation is
  answered, RDB$ tables included (a non-SYSDBA-owned relation is a
  recorded boundary).
- Item 33 was wrong in BOTH directions — SYSTEM tables answered
  PUBLIC, expressions answered PUBLIC instead of "" — and now follows
  the same relation knowledge.
- A law the probe table itself got wrong, refuted live during
  implementation: a BINDING ALIAS does not require a relation —
  `(SELECT X+1 AS C FROM T) V` answers relation "", relationAlias V.

### Converted
- `qa/serve-real-describe.sh` grew to 107 checks comparing all SIX
  describe strings (field, alias, relation, relationAlias, owner —
  spliced into node-firebird's request, its parser already handles
  it — and relationSchema).

## 2026-08-01 — The parameter takes the stand

`WHERE ? IS NULL`, `? LIKE 'o%'`, `? BETWEEN 1 AND 3`, `? IN (1,2)` —
the four shapes the roadmap carried as "the engine answers all of them
and this parser covers none" — answer now, plus `? STARTING WITH`,
`? LIKE ?`, `? STARTING WITH ?`, and the refuter's `N STARTING WITH ?`.

### Converted
- The load-bearing probe discovery: fire-crab already answered every
  MIRRORED comparison (`? = 1`, `? >= 1.5`) with engine-identical rows,
  so BETWEEN and IN are a parse-time DESUGAR into those leaves —
  `lo <= ? AND hi >= ?`, an OR of equalities — all referencing the ONE
  slot (claimed before the bounds, so `? LIKE ?` numbers its two slots
  in textual order). Only IS NULL / LIKE / STARTING needed new terms,
  each ROW-INDEPENDENT and decided at bind.
- Engine laws probed and pinned: `? IS NULL` describes as SQL_NULL
  (32766, length 0 — the engine's makeNullString describe, now a real
  dtype::UNKNOWN arm in wire_for) and the bind is TYPE-BLIND (a text
  value answers "not null", no error); `? IS UNKNOWN` is the same
  predicate; NULL binds are UNKNOWN under both polarities everywhere;
  `? BETWEEN 1 AND 3` takes '2.5' with the fraction kept; text items
  are pad-insensitive in the mirrored compare; `? NOT IN (1, NULL)` is
  never true.
- `N STARTING WITH ?` (INTEGER column): the engine describes the SLOT
  as text and renders the COLUMN per row — '1' matches N=1 and N=10,
  '' matches every non-NULL N, ' 1' matches none, and a blr_long 1
  binds as '1'. param_or_typed_term routes the Int-column case into a
  bind-time ExprStarting.
- New `qa/serve-real-paramshapes.sh`, 83 checks, including error
  parity ('x' into an int-anchored BETWEEN raises at EXECUTE on both
  sides) and the refusal pins.

### Guarded
- Refused deliberately, engine answers recorded: `? IN (?, 2)` (the
  engine types the inner ? from the list — asymmetric with BETWEEN,
  which refuses -804 even with one typed bound), `? IN (1, 'a')`
  (per-bind conversion semantics), `? BETWEEN 1 AND 'x'`,
  `? IS DISTINCT FROM 5`, `N LIKE ?`.

## 2026-08-01 — Sixteen DIFFs, one stale path

The "environment drift" recorded yesterday — serve-real-index 346/13,
viewjoin 33/3, engine-side errors labelled "numeric overflow on the
BIGINT-family keys" — is diagnosed, and the label was a red herring.

### Fixed
- All 16 DIFFs were ONE defect, selected by what each check PROJECTS
  (a ≥2-character NONE VARCHAR), not what it filters on. A stock
  node-firebird 2.11.0 declares its output slot at the column's BYTE
  length; `blr_varying` carries no charset; the engine resolves the
  slot to the ATTACHMENT charset (UTF8, 4 bytes/char) and its capacity
  check raises "string right truncation" per row. The green baselines
  ran on the patched 2.14.1 checkout with the node-firebird#422 fix;
  a NODE_PATH note went stale and selected the published 2.11.0. The
  engine build never changed (LI-T6.0.0.2076, verified). Both gates
  now pin `encoding:"NONE"` — driver-proof — and answer 359/0 and
  36/0 under either driver.

### Found, not fixed (recorded in the roadmap)
- fire-crab IGNORES the client's declared output message BLR (op_fetch
  reads and discards it), so for a stock 2.11.0 client the ENGINE
  refuses — correctly, per the client's own declaration — what
  fire-crab answers. Honoring the declared format (charset-aware
  per-row truncation with the engine's status vector) is its own
  slice.

## 2026-08-01 — What the refuters found

An adversarial pass over the day's three increments: one confirmed
clean (STARTING WITH — ~60 probes including a column named STARTING
used as a table alias, quote/wildcard prefixes, high bytes, and
Halloween-style updates), two refuted. All three findings fixed and
pinned.

### Fixed
- **ORDER BY reaching a generator through an ORDINAL or ALIAS answered
  wrong rows and diverged the stored sequence.** The spelled form
  (`ORDER BY NEXT VALUE FOR S`) refused at resolution, but `ORDER BY
  1` / `ORDER BY A` reach the key through the ProjCol — a synthetic
  field_id, or an `Expr::GenVal` inside a cloned expression — and the
  sort ran over slots the advance had not filled: every key NULL, scan
  order kept, values numbered afterwards, stored value 3 where the
  engine's was 6. Refused now (`expr_contains_genval` + the synthetic
  field check), pinned in the genrow gate.
- **The union FIELD name is empty only when some branch's item is an
  EXPRESSION** — an all-plain-column union keeps the FIRST branch's
  column name (probed: `X UNION ALL Y` is field X; `X+1 UNION ALL X`
  is ""). The increment had blanked every union column from the one
  shape the gate probed — a regression against pre-increment behavior,
  which had been right for plain columns by accident.
- **The union ALIAS blanks too when the first branch's item is an
  unaliased expression** (probed: `X+1 UNION ALL X` describes ""/"");
  a pre-existing divergence the new union checks exposed. "Unaliased"
  is approximated as name == symbolic name.
- **A folded whole-item EXISTS described as CONSTANT** — the fold
  rewrites to `TRUE AS BOOL` and the literal named itself; the
  position-patch now recognizes the `EXISTS <marker>` item and stamps
  BOOL.

### Recorded (refuter observations, deliberate boundaries)
- `N STARTING WITH ?` (a parameter prefix against an INTEGER column)
  refuses where the literal form answers — param_or_typed_term
  requires a text column; a future slice.
- A gen-bearing union branch refuses with a conversion-error message
  rather than a clean unsupported error — cosmetic.
- `raw_contains_gen` ignores generator advances inside CONDITIONS
  (IIF/CASE tests); resolution still refuses them, so no wrong answer
  — but the routing is by luck, worth tightening when conditions learn
  generators.

## 2026-08-01 — A generator is an expression leaf

`(NEXT VALUE FOR S) + 100` and its kin, refused since the select-list
parser was built, are answered now — with the engine's evaluation-order
law, which took a probe to find.

### Converted
- `RawExpr::Gen`, on the `RawExpr::Agg` pattern: a leaf not resolvable
  on its own; the planner assigns it a synthetic slot that the per-row
  advance fills, and the expression evaluates against the filled row.
  Arithmetic, concat, CAST, function arguments and COALESCE heads all
  take one; `GEN_ID(S, n)` with a literal step likewise.
- **The order law**: select-list ITEMS evaluate RIGHT-TO-LEFT (probed:
  two bare `NEXT VALUE` items on a fresh sequence answer A=2, B=1 — the
  LEFT item gets the HIGHER value), leaves within one item evaluate
  left-to-right (probed: `(NEXT VALUE FOR S)*1000 + (NEXT VALUE FOR S)`
  at 61 answers 62063). The `gen_cols` vector's ORDER now carries that
  law — which also fixed a pre-existing wrong VALUE: two bare items had
  been numbered ascending left-to-right.
- `qa/serve-real-genrow.sh` grew from 14 to 25 checks: the expression
  forms agree value-for-value including a 2500-row digest that spans
  fetch batches, the two-item twins are compared as TWO ITEMS (a concat
  twin would evaluate left-to-right and mis-pin the law), and all four
  generators' stored values stay in engine lockstep.

### Fixed
- **`SELECT FIRST 2 NEXT VALUE FOR SEQ` had been ANSWERING — every
  value NULL, and the sequence never moved.** `branch_rows`
  destructures `Plan::Project` with `..` and knows nothing of
  `gen_cols`; `Plan::Modified` materialised through it. It now refuses
  a gen-bearing Project outright (prepare-time refusal at the Modified
  constructor, plus the `branch_rows` backstop for every other caller:
  union branches, FOR SELECT, INSERT ... SELECT, recursive CTE levels).
- The batch fetch materialises a gen-bearing Project in RECORD
  coordinates — slots filled by the advance, ORIGINAL columns kept, so
  a gen-bearing expression evaluates against the filled slot at encode
  time. The old positional patch (which could only fix WHOLE-item
  columns, after projection) is gone.

### Guarded
- The LAZY positions refuse rather than over-bump: the engine does not
  advance in an untaken CASE branch (probed), bumps per matching row in
  WHERE, per compared row in ORDER BY, only for emitted rows under
  FIRST, and 19-times-for-5-rows under GROUP BY (measured). CASE, IIF,
  NULLIF, COALESCE tails, conditions, WHERE, ORDER BY clauses, GROUP
  BY/HAVING and FIRST/SKIP/DISTINCT all refuse, each pinned in the
  gate.

## 2026-08-01 — The describe's two names

The engine's describe carries a FIELD name (item 16, the symbolic or
source name) and an ALIAS (item 19, the client's column key), and its
rule is one line of `DsqlAliasNode::setParameterName`: every expression
sets BOTH names to its symbol; the user's `AS` overwrites only the
alias. fire-crab had answered the alias in both fields for every
aliased column since the describe writer was built.

### Fixed
- `ProjCol` carries `fname` beside `name`; `None` means "same as name",
  so an unconverted construction site stays byte-identical. The live
  describe writer (`answer_prepare`) emits them separately; ~20
  producer sites set the symbol the engine was probed to answer:
  `X AS Z` is `X`/`Z`, `X + 1 AS Y` is `ADD`/`Y`, `COUNT(*) AS N` is
  `COUNT`/`N`, a computed column is its own name, a view column hides
  the base where a derived table lets it shine through, a UNION column
  is EMPTY, a grouped key keeps its bare column name under an alias.
- `NULLIF` describes as `CASE` — it compiles into one; fire-crab
  answered `NULLIF`, a DIFF visible without any alias.
- `NEXT VALUE FOR G1 FROM RDB$DATABASE` describes as `NEXT_VALUE`; the
  GenIdIncrement path had said `GEN_ID` for both spellings.
- A selectable procedure's `SELECT R AS RR FROM P` DROPPED the alias
  entirely — wrong for every client keying rows by it.
- A folded scalar subquery lost its inner symbol (`(SELECT MAX(X) ...)`
  described as `CONSTANT`): the fold rewrites SQL text, which cannot
  carry the name, so the fold now remembers each whole-item subquery's
  position and patches the re-planned column.

### Converted
- New `qa/serve-real-describe.sh`, 63 checks, comparing BOTH fields via
  `newStatement` (prepare only, so generator probes advance nothing) —
  including the engine's surprises: unary minus is EMPTY/EMPTY, a
  scalar subquery delegates naming to its inner item, `DECODE` keeps
  its own name although it desugars to CASE (which is why the symbol
  travels from parse time in `SelItem::Expr`).

### Found, not fixed (recorded in the roadmap)
- Items 17/18 (relation/owner) still answer `""` where the engine names
  the table/view/procedure — a separate slice.
- A derived table as a JOIN side loses base-name propagation — the
  synthetic `RelationColumn` is an ods catalog type and should not grow
  a wire concern.
- `serve-real-viewjoin.sh` carries 3 engine-side errors of the same
  environment-drift class the index gate showed.

## 2026-08-01 — STARTING [WITH] joins the predicate parser

The roadmap had carried "STARTING WITH is not in the predicate parser"
since the fragment gate was built. It is one leaf beside LIKE now — and
because STARTING is **not a reserved word** (probed: `CREATE TABLE T2
(STARTING INT)` succeeds), it is recognized by identifier text, the
`IS [NOT] DISTINCT FROM` precedent, so a column named STARTING still
parses everywhere else.

### Converted
- `<col> [NOT] STARTING [WITH] <prefix>` in WHERE, HAVING, join
  filters, `UPDATE`/`DELETE ... WHERE`, and with a `?` prefix bound at
  execute. Semantics probed row by row against the engine: a per-BYTE
  prefix on the STORED value with **no trimming on either side**
  (CHAR(5) `'ab'` stores `'ab   '` and matches prefix `'ab '`; VARCHAR
  `'ab'` does NOT), the empty prefix takes every non-NULL row, a NULL
  prefix or value is UNKNOWN under both polarities, and an INTEGER
  column coerces to its decimal text per row (1 and 10 both match
  `'1'`). New `qa/serve-real-starting.sh`, 36 checks, every row set
  diffed against the engine and against an `FC_NO_INDEX` twin — the
  optimizer answers INDEX for a prefix test but no band-builder exists,
  so the statement SCANS, never a partial answer.

### Guarded
- Refusals kept, each with the engine's answer recorded for its future
  slice: a column prefix (`V STARTING WITH C` — the CHAR pad makes the
  prefix `'ab   '`), an expression prefix (`'a'||'b'`), a numeric
  prefix literal.

### Found, not fixed (recorded in the roadmap)
- The BLR path's `BBool::Starting` (isql SHOW plumbing) trims trailing
  blanks on BOTH sides; the engine does not. Wrong in general, right
  for the padded metadata columns SHOW reads — not copied into the new
  term.
- The engine converts a NONE column into the ATTACHMENT charset on the
  way out and that conversion drops a VARCHAR's trailing blank on a
  UTF8 attachment; fire-crab passes stored bytes through. Measured on
  plain ASCII — the transliteration gap bites before any high byte.
- `qa/serve-real-index.sh` is 346/13 at HEAD on this box and the 13 are
  environment drift (the ENGINE side now errors with numeric overflow
  on the BIGINT-family key checks) — identical at clean HEAD, so the
  floor still attests this slice; the gate's premises need re-probing
  against the current driver.

## 2026-08-01 — Patch the head, leave the tail alone

`dml::patch_head_in_place`. A record too large for a page is stored as a
head plus continuation fragments, and the catalogue patch sites refused
such a record outright — costing 88 `COMMENT ON TABLE` and 92
`DROP INDEX` statements on an ordinary `gbak`-restored database that the
engine performs without complaint.

### The guard is the design
Every poked range must end within the head's unpacked length, or the
function refuses and the caller fails exactly as before. That is not
caution for its own sake: it is what makes the change small enough to be
safe. Measured on a restored 220-table schema, the head's own bytes are a
**byte prefix of the assembled image in 266 of 266** fragmented rows, and
every field these sites poke lands inside it — **88 of 88 and 178 of
178**. The change never reaches the tail, so the tail never has to move.

A poke that ran past the head would need an `rhdf` writer, packed-stream
truncation, tail teardown and page compaction. Those four are
deliberately NOT built: each is a new way to write into a user's
database, and nothing in the 184 statements needs one.

Two further refusals, both because the alternative is worse: an
unfragmented record is sent to the ordinary update path, and a repack
that would grow past its slot is rejected rather than relocated, because
moving the body would strand a tail that points at this page.

Never touched: the transaction id, the back pointer, the format byte,
`rhdf_f_page`/`rhdf_f_line`, and every fragment after the head. This is a
byte edit inside one record's payload, not a record rewrite — which is
why it does not push a back version either, matching what the engine does
for catalogue patches.

### What it fixes, and what it does not
`COMMENT ON TABLE` now succeeds on every table of the restored fixture
(it was 48 of 60, refusing exactly the fragmented ones). Of the 184
fragmentation-caused refusals measured on the 220-table schema, this
slice addresses 179. The remaining five are indexes that own a fragmented
`RDB$INDEX_SEGMENTS` row, deleted through the same rejecting path — a
separate increment, with its own honest number.

### The gate learned to check the bytes, not just the survival
`gfix` clean and "the engine still opens it" prove the page structure
survived; neither proves the value went where it was meant to.
`serve-real-restored.sh` now reads the new descriptions back **through
the engine** and asserts that a field of the same rows which should NOT
have changed is intact. A mis-split shows there first.

Four unit tests, and the ones that matter are the refusals: a poke past
the head, an unfragmented record, and an over-long repack each leave the
record byte-identical.

392 unit tests; restored gate 8/8.

**Adversarial verification is in flight** — three lenses (MVCC, the bytes,
what else reaches the code) attacking this specifically, because it
writes into real databases and a prototype someone else validated is not
the same as this implementation being correct.

## 2026-08-01 — A write that relabelled the row it wrote

A fleet asked to design fragmented-record rewriting found, on the way, a
corruption reachable **today, on ordinary unfragmented rows**.

### Fixed
- **`patch_sys_row` poked at the wrong format's offsets and then
  relabelled the record.** It took `formats.iter().max_by_key(…)` — the
  relation's NEWEST format — and used that format's field offsets to poke
  an image it had decoded at *the record's own* format, then stamped the
  record with the newest format number.

  On a row written under an older format that lands the write on the
  wrong bytes AND relabels the row, so every later read decodes the whole
  thing at offsets it was never written with. **`gfix -v -full` calls the
  result clean** — the page structure is intact and only the values are
  wrong, which is the worst kind of damage this project can do.

  It needs a system relation carrying more than one format to fire, so it
  has been latent rather than absent. It has nothing to do with
  fragmentation; that is simply what the fleet was looking at when it
  saw it.

- **One gate could not be run at all.** `serve-real-comment.sh` sat at
  mode 644. Nothing failed: a runner counting DIFF lines sees a clean
  result, because "Permission denied" contains none, and a runner
  checking exit codes sees rc=126 with no explanation. Both readings are
  wrong in the safe-looking direction, which is the same class as a
  squatted port or an empty fixture. `qa/gate-selfcheck.sh` grows a
  seventh check for it; the gate itself passes 20/20 now that it can run.

### Recorded: the head-in-place rewrite is sound, and the count was not
The fleet's proposal — poke a fragmented record's HEAD in place, refuse
when the field lives in the tail — **survived its refutation on the
mechanism and failed on the arithmetic**, which is the useful outcome.

Verified independently by the refuter: the head is a byte-prefix of the
assembled image in 266/266 cases, every poke is head-resident (88/88 and
178/178), 155 index rows fit their existing slot with none needing
relocation, and a full column-by-column differential of all 650
`RDB$INDICES` rows against an untouched baseline is byte-identical
including tail-resident `RDB$SCHEMA_NAME`, with `gfix` clean. It also
completed the `COMMENT ON` half the original never validated end to end:
88 rows poked, comment text readable **through the engine**.

But "fixes all 180" is wrong twice over. The real total is **184**
fragmentation-caused refusals — 88 `COMMENT ON`, 92 `DROP INDEX`, and 4
more the original's model could not see — and the slice fixes **179**.
Five indexes each own a fragmented `RDB$INDEX_SEGMENTS` row, deleted
through the same rejecting path. That is the next increment, and it now
has an honest number attached.

388 unit tests; alter, comment, comment2, restored, syscat gates clean;
gate-selfcheck 7/7.

## 2026-08-01 — The same disease at the next call site

`catalog::relation_columns` is now memoised for system relations, the way
`system_relation_formats` was. After the format cache landed, a fleet's
profile put this function at **60.9% of the server's remaining CPU** —
an uncached full walk of `RDB$RELATION_FIELDS`, with 120 call sites and
`sqz::unpack` and `catalog::cstr` beneath it.

**The safety argument is the same one, and it was checked rather than
assumed to transfer.** Only system relations are cached. Every cached
call site asks for `RDB$RELATION_FIELDS`, `RDB$FIELDS`, `RDB$INDICES`,
`RDB$INDEX_SEGMENTS` or `RDB$DEPENDENCIES`, and what is cached is those
tables' OWN column definitions — rows written at database creation that
no DDL rewrites. A user relation's columns change under `ALTER TABLE`, so
the DDL call site that passes a user name (`ddl.rs:354`) bypasses the
cache entirely. The key carries the ODS major and the page size so two
attachments to different databases cannot share an entry.

**No speedup is quoted here.** This box has one core and a fleet was
running two investigations on it; a stopwatch reading under that load is
the error this project spent a day correcting, and the last figure taken
that way turned out to be half a stray process. What is verified is
correctness: 388 unit tests, and `serve-real-restored.sh`,
`serve-real-syscat.sh` and `serve-real-alter.sh` all at zero DIFFs — the
three gates that read catalogues and then write to them.

For the record, the measurement that motivated it was taken properly, by
the fleet, on a verified-quiet machine: 2.92 ms per statement at HEAD
against the engine's 0.95 ms, down from 19.6 ms before the format cache,
with server CPU at 730 ms per 200 statements against 3,810 ms.

## 2026-08-01 — The guard was standing on a false premise, and it was mine

Three edits to `opt`, and a cache. The stale-statistics grid goes from
**4 exact / 165 refused to 169/169 with zero refusals**; the fresh grid
stays 169/169.

### Fixed
- **A zero index statistic is the engine's SUBSTITUTION case, not a
  refusal.** fcopt returned *"stale index statistics … the engine's
  costing then depends on state this crate has not converted"*. That
  premise was false, and it was mine. The state is one constant:
  `Retrieval.cpp:1019-1026` substitutes
  `MAX(scratch.selectivity * DEFAULT_SELECTIVITY, minSelectivity)` with
  `DEFAULT_SELECTIVITY = 0.1`.

  It is per matched segment and geometric — `scratch.selectivity` is the
  running compound figure, so two matched segments give 0.1 then 0.01,
  not 0.1 twice. And for the LEADING segment the `MAX` is **dead code**:
  `scratch.selectivity` is still 1.0 there, so the expression is
  `MAX(0.1, MIN(1/cardinality, 0.1))` whose right operand cannot exceed
  0.1 by construction. The substituted leading figure is exactly 0.1 at
  every cardinality, and since this crate only ever matches segment 0,
  that is the entire conversion — one line.

- **The index-page term is restored, reversing a decision recorded two
  increments ago.** I had written it off as "under 0.1%, and it needs
  `irtd_itype` plumbing `ods` does not have". Both halves were wrong in
  the way that matters:

  * 0.13% is exactly what decides the cell at **(28, 500)**. A term being
    *small* is not a term being *inert*.
  * the `MAX(…, MINIMUM_CARDINALITY)` **floors it at 1.0** on every table
    measured, so the key length never reaches the answer — identical
    scores at key lengths 4, 8 and 12. The plumbing was never a
    prerequisite.

  Worth 9 of the 11 cells that otherwise missed.

- **The tie-break direction.** `InnerJoin.cpp:236` is
  `if (hashCost <= loopCost && …)`; fcopt had `<`. Ties are not rare —
  (5,8), (10,20), (15,40), (9,18), (12,28) are all exact — so the
  direction decides real cells. Worth the last 2.

### Fixed: 105,412 field decodes to answer `SELECT 1`
`system_relation_formats` is called **five times per statement** and was
uncached, each call scanning *two entire catalogues* and decoding every
field of every row.

The numbers here are a **fleet's measurement, not mine**, and are quoted
as such: a uprobe counted 105,412 field decodes for one `SELECT 1 FROM
RDB$DATABASE`, perf attributed 77% of server CPU to the function, a
micro-benchmark linking the crate put it at 2.9 ms per call, and an
A/B/A on a quieted machine took 200 statements from 3,926 ms to 569 ms
with server CPU down 81%. Four instruments, and they agree. I have NOT
re-measured independently: this box has one core and was running a fleet
throughout, and taking a timing figure under that load is the exact
mistake corrected below. The correctness of the cache does not depend on
the figure — that is 388 unit tests and 169/169 on both plan grids — but
the speedup is on their authority until I re-run it quiet.

**Only system relations are cached, and that is the whole safety
argument.** A user relation's format changes under `ALTER TABLE`, and two
call sites do pass a user name — caching those would serve a stale layout
and decode every later row at the wrong offsets. A system relation's
layout is fixed by the ODS for the life of the database, so a cached
answer cannot go stale. The key carries the ODS major and the page size
so two attachments to different databases cannot share an entry.

### Corrected: every timing number this session was taken on a stolen core
The box has **one core**, and a `cargo test` binary left running on
Jul 31 had been spinning at 100% for **14 hours 41 minutes**. It halved
every measurement taken since. It was mine; it is killed.

That retracts a claim made earlier today — "a second ~44 ms
per-statement stall remains, and it is not the socket". The waiting half
was **runqueue wait caused by that process**, not anything in fire-crab.
The real engine barely noticed the contention (337 ms against 161 ms)
because it needs 0.8 ms of CPU per statement, which is exactly why the
starvation looked fire-crab-specific. Syscalls, disk and the wire were
ruled out by measurement: 1,045 syscalls totalling 1.85 ms of 391 ms
wall, and two `openat` for the entire run.

### The gate lost a leniency
`qa/opt-plans.sh`'s stale phase passed on "zero wrong" however many cells
were REFUSED. That was the right rule while the crate declined to cost a
zero statistic and the wrong one now. The stale grid is held to the same
standard as the fresh one: every cell exact, nothing refused.

One property to keep in any future test matrix: the substitution's effect
is **not monotone in staleness**. Ten cells are HASH with one side stale
but a keyed loop with both stale, because the hashed side's selectivity
also prices the probe. One-sided staleness has to be in the matrix.

## 2026-08-01 — Sixty-three tables that did not exist

The fleet sent to plan fragment assembly refuted the assembly I had just
committed, and the correction found something far worse than the
optimizer symptom that started it.

### Fixed
- **Each piece is decoded with its OWN flags.** My first version joined
  the compressed bytes and unpacked once. `vio.cpp:1849` unpacks the
  head, then `:1861-1865` loops `while (rpb_incomplete) {
  DPM_fetch_fragment(); unpack(rpb, ...) }`, and `unpack`
  (vio.cpp:575-602) tests `rpb_not_packed` **on every call**. So
  NOT_PACKED is a property of the PIECE, not the record, and a chain can
  mix a raw head with a compressed tail. Joining first gives the same
  answer whenever every piece happens to be packed — which is what the
  one fixture I had contained — and on a mixed chain it refused the
  record and lost the row.

- **63 of 220 tables were unqueryable after an ordinary `gbak` backup and
  restore.** `catalog.rs` is where names are resolved, so a fragmented
  `RDB$RELATIONS` row means the table **does not exist** as far as
  fire-crab is concerned: `SELECT ... FROM <table>` answered *Dynamic SQL
  Error* on a database the engine reads perfectly. Measured before: 220
  tables, 157 queryable, 63 failed. After: **220 queryable, 0 failed.**

  The trap, and it is a good one: `SELECT COUNT(*) FROM RDB$RELATIONS`
  answered **220 correctly** the whole time. A gate that only diffs
  catalogue queries passes while a quarter of the schema is unreachable.
  The gate has to name a table in a `FROM` clause.

- **`CREATE INDEX` silently omitted fragmented rows** (`backfill_index`),
  writing an index the **real engine** then reads and finds nothing in —
  durable wrong state, not a bad plan. Also converted: `column_has_nulls`
  (so `SET NOT NULL` cannot succeed over a NULL hiding in a fragmented
  row) and `index_selectivity`.

- **A fragmented BACK version dropped the row entirely.** `tra.rs`'s MVCC
  walk did `let Some(back_data) = back.image() else { break }`, so a
  fragmented prior version broke the loop even when the primary was
  perfectly readable — and the delta path would then have applied against
  an image never fetched.

### The gate
New `qa/serve-real-fragment.sh` (12 checks). Making a record fragment on
purpose is most of the work, and two earlier attempts failed:

  1. **`LPAD('', 4000, 'x')` compresses away.** The record RLE collapses a
     run of equal bytes and the row fits after all. The payload is now
     `RPAD('', n, 'ab')` — "abab…" — which the codec cannot touch.
  2. **`PAGE_SIZE 4096` is not 4096.** Firebird 6 clamps silently to
     MIN_PAGE_SIZE (ods.h:228 = 8192), so an "8 KB row in a 4 KB page"
     experiment produces no fragments whatsoever. That one cost an hour
     of believing rows simply would not fragment.

The threshold is `page_size - 28 - 13` (dpm.epp:2383-2392), and the gate
asserts its own fixture fragments — 16 records — before it measures
anything, because a fragment gate whose fixture does not fragment is a
green run that proves nothing.

One boundary is asserted rather than fixed: fire-crab **refuses** to
write a row that would fragment, instead of half-writing one. That is a
cross-page store it does not do, and the gate pins the refusal so it
cannot quietly become a bad write.

388 unit tests.

## 2026-08-01 — The row that was nine bytes to the left

Fragment assembly. A record too large for one page is stored as a head
carrying `rhd_incomplete` plus continuation fragments, and fire-crab
could read none of them — which cost **seventeen of sixty-nine indexes**
on a 99-relation database, silently.

### Fixed
- **A fragmented record's payload was read from the wrong offset.**
  `rhdf` (ods.h:940-964) is nine bytes longer than `rhd`: it carries
  `rhdf_tra_high` @14 and a forward pointer, `rhdf_f_page` @16 and
  `rhdf_f_line` @20, so its data starts at **22**. fire-crab chose 13 or
  16 on `LONG_TRANUM` alone and never considered the third layout, so
  every fragment's payload began *on the pointer itself*. Measured on the
  live file: what fire-crab called payload started `81 81 81 | 27 10 00
  00 | 06 00` — padding, then page 4135, then line 6.

  It did not corrupt data, and the earlier record of this said otherwise:
  the RLE decoder *rejects* those bytes, so the row was dropped rather
  than mis-valued. Missing rows, not wrong ones.

- **`assembled_image` follows the chain.** Head and fragments are each
  RLE-compressed and their compressed forms **concatenate** — measured, a
  head unpacking to 828 bytes and its fragment to 754 give exactly 1582
  when joined and unpacked once, because the codec is a byte stream with
  no header of its own. So assembly joins first and unpacks last: one
  pass, and no chance of mis-splitting a run.

  The proof it recovers the right bytes: the first row it assembled
  decoded to `PK_BS2P_500` on table `BS2P_500` — the first entry on the
  list of seventeen missing indexes. After wiring it into `opt`'s four
  catalogue readers and the server's four record readers, all **69 of 69
  indexes are visible, 0 disagreements** with the engine.

- **A fabricated transaction id, caught by the fleet in code twenty
  minutes old.** My first version read `rhdf_tra_high` unconditionally
  for fragmented records. `Ods::getTraNum` (ods.cpp:157-169) reads it
  ONLY inside `if (rhd_flags & rhd_long_tranum)`, and picks the rhdf or
  rhde field by `rhd_incomplete` *inside* that test. On this fixture the
  bytes at 14 are `0x8181`, so every fragmented row would have claimed a
  transaction id 2^32 times too large — and MVCC visibility is decided on
  that number. A unit test now pins both halves of the rule.

### The design choice
`image()` now returns `None` for a fragmented record **deliberately**.
There are 41 callers; converting them all at once would be a flag day,
and handing back the head's piece would give every unconverted one a
short image whose later fields decode as missing or wrong — silently.
`None` preserves exactly what those callers did before (the mis-offset
payload happened to fail to unpack), so conversion is incremental and the
unconverted path is the safe one. Eight call sites are converted; the
rest keep skipping.

Six unit tests pin the layout, including that a chain pointing at
something without `rhd_fragment` is **refused** rather than splicing
another row's bytes onto this one.

386 unit tests.

## 2026-08-01 — A gate that read another run's log

`serve-real-index.sh` reported 33 DIFFs immediately after an optimizer
commit, where the same gate had reported 0 an hour earlier. Deciding
whether that was the commit took longer than the commit did.

It was not. The gate proves a statement did or did not use an index by
counting `"index scan:"` lines in the server's trace — at a **fixed
path**, `/tmp/fc-serve-index.log`. Two concurrent runs of the gate write
to the same file, and each then reads the other's index scans as its own,
so every negative assertion fires at once. The tell was in the output all
along:

```
DIFF a table with no index at all drove an index it has no business driving
```

which is not a thing that can happen.

The cause was mine — the gate was running concurrently with itself, and
earlier alongside a 338-statement optimizer gate and a fleet of twenty
agents. Cleanly, alone: **0 DIFFs, 359 OKs.**

### Fixed
- **`serve-real-index.sh` and `serve-real-carefulflush.sh` key their logs
  to the port.** Of 197 gates these are the only two that make assertions
  from a server log rather than merely redirecting it somewhere. The port
  already distinguishes concurrent runs; now the log follows it.

- **`qa/gate-selfcheck.sh` gained a sixth check** for the whole class: any
  gate that greps a `/tmp` log for an assertion must have every log path
  it assigns vary with the port. Teeth proven — reverting one gate makes
  it print `DIFF … serve-real-index.sh:LOG`, naming the file and the
  variable rather than just failing.

### What exonerated the commit
Three independent things, none of which needed a quiet machine:
- single-relation plans are **byte-identical** across the change (10
  statements, compared against a `HEAD~1` build of the optimizer);
- `loop_cost` and `hash_cost` have exactly two call sites, both inside
  the two-stream join block, and `choose_index` discards any plan that is
  not a one-element stream;
- the failing assertions were all *negative* ones, and one of them was
  impossible rather than merely wrong.

The third is the one worth keeping. **An impossible failure is evidence
about the instrument, not the subject** — and it was visible before any
of the rebuilding.

## 2026-08-01 — The grid had a hole in it

Four edits to `opt`'s join cost model, shipped as one increment because
each of them alone regresses a measured fixture — which is exactly why
four independent investigations of this had contradicted each other, each
having isolated one term and validated it on its own row counts.

### Fixed
- **`loop_cost` charged the row term twice.** The engine charges two
  terms and they are *not the same quantity*: `Retrieval.cpp:385` is
  `DEFAULT_INDEX_COST + selectivity * scratch.cardinality`, an index
  **page** count, and `Retrieval.cpp:1145` adds `cardinality *
  selectivity` against the **table's**. Reading both as the table's
  doubled a keyed loop's price and pushed the HASH/loop crossover out by
  a factor of two. The page term is dropped rather than converted — for a
  4-byte key at 8 KB pages it is `card/1359`, a coefficient of 1.0007
  against 1.0, and converting it needs `irtd_itype` plumbing `ods` does
  not have. That is in the roadmap, with the arithmetic.

- **The driver was free.** `InnerJoin.cpp:323` seeds `findBestOrder(0,
  ..., 0.0, 1.0)`, which *looks* like a zero — but `:377` calls
  `estimateCost(position = 0, ...)` under no guard and `:192` charges
  `loopCost = candidate->cost * cardinality` with `cardinality == 1.0`,
  and a bare natural scan's candidate cost is the stream's own row count.
  Comparing inner-side costs only cancels the driver's price: harmless
  when the sides are similar, wrong when they differ hundredfold — which
  is the shape a keyed join exists for.

- **Only one hash arrangement was priced.** fcopt costed "larger drives,
  smaller hashed" and nothing else. The engine reaches both through its
  two starting streams (`InnerJoin.cpp:318-323`), pricing the stream at
  `position` as the hashed one against the priors probing. `formRiver`'s
  swap (`:575-581`) is **post-decision** — it sits behind
  `equiMatches.hasData()`, which `:269-270` fills only after `hashCost <=
  loopCost` has already passed — so it renormalises the printed sides
  rather than restricting what gets costed.

- **A unique hashed side was over-charged.** `InnerJoin.cpp:210-211`
  caps `currentCardinality` at `MINIMUM_CARDINALITY` when the candidate
  is unique, so a unique hashed side contributes one row per probe
  however large the table is. Without it, hashing a large unique inner
  looked enormously expensive and fcopt preferred a loop where the engine
  hashes.

### The gate is the finding
`qa/opt-plans.sh`'s cost grid ran over table sizes `{0, 1, 5, 50, 500,
3000}` — and **that set has a hole from 5 to 50 that straddles the
engine's crossover**. A model can score 36/36 on it while being wrong at
every cardinality in between, and one did: against a widened set of
thirteen sizes `{0, 1, 2, 5, 8, 20, 30, 50, 120, 500, 900, 3000, 5000}`,
169 cells, the model this increment replaces scores **153/169 — and all
sixteen of its errors are in the 2-120 band the narrow set skipped**.

After the four edits: **169/169, zero refusals.** The grid in the gate is
now the widened one, in both its fresh and stale phases.

A grid that cannot fail is not a grid. Two claims about this cost model
were previously asserted twice and refuted twice, both times because the
evidence was a full score on a set too narrow to disagree.

### Not done, deliberately
- **The `DEFAULT_SELECTIVITY = 0.1` substitution is NOT in this
  increment**, though it is read, understood and quoted
  (`Retrieval.cpp:1019-1026`: a **value** test `selectivity <= 0`, per
  matched segment, and for the leading segment the `minSelectivity` floor
  is provably inert so the answer is exactly 0.1). Adding it to
  `index_selectivity` would make the stale-statistics guard *unreachable*
  as a side effect — which is the very step that was asserted twice and
  refuted twice. It goes in with the guard's removal, judged against the
  widened stale grid, as its own increment.

  That grid now exists as ground truth: on the 169 stale cells the engine
  answers every one, and fcopt today answers 4 and **refuses 165, with
  zero wrong**. The guard is load-bearing and measurably so.

- **None of this changes an executed plan.** A fleet established the
  mechanism by reading the code: `server.rs` discards any plan that is
  not a one-element `Access::Index | Access::Order` stream,
  `plan_join_bound` pushes a `TableScan` for every base side without
  calling `choose_index`, and there is no hash-join row source. This is
  plan-text fidelity — the crate's stated purpose, and a prerequisite for
  the keyed join — and the commit says so rather than implying otherwise.

## 2026-08-01 — Two ways of being slow, both measured

A fleet sent to settle three recorded gaps in `opt`'s cost model came
back having reordered its own list. Its relevance lens — an agent whose
only job was to ask "grant this finding is true; does it change any plan
fire-crab would execute differently?" — answered *no* for all three, and
then found something none of the four investigations had been looking
for. Both items below are live and user-visible; the cost-model work is
plan-text fidelity only, and is now scheduled behind them.

### Fixed
- **Taking the index cost more than ignoring it.** `records_at_in` built
  the relation's whole `sequence -> page` map — a walk of the file and a
  decode of every data page — and `records_for` called it with a
  **one-element slice per accepted record**. O(rows × pages), paid inside
  the loop. Measured on a 200,000-row / 26 MB database, the same
  statement with the index path against `FC_NO_INDEX=1`:

  | rows returned | index | scan |
  |---|---|---|
  | 99 | 100 ms | 157 ms |
  | 499 | 184 ms | 185 ms |
  | 999 | 283 ms | 149 ms |
  | 4999 | **1132 ms** | 152 ms |

  fire-crab was executing the retrieval it and the engine both chose and
  paying **7.4× the cost of ignoring it**. After hoisting the map to once
  per retrieval — the shape `dml_targets_at` already used — and replacing
  `records_for`'s linearly-scanned `Vec` dedup with a `HashSet`: 4999
  rows in **111 ms against 166 ms**, the index now faster at every size.
  A slower plan, never a wrong answer, and all three index gates stay at
  zero DIFFs.

- **Nagle was never turned off.** `grep set_nodelay crates/` returned
  nothing. The wire protocol is strictly request/response and a response
  is written in several pieces, so the kernel held each response tail
  waiting to coalesce while the client — with nothing to send until it
  had the whole answer — held its ACK under delayed-ACK. Neither side
  blocked on anything either could see; both waited on a timer. Measured:
  **200 sequential `SELECT 1 FROM RDB$DATABASE` took 17,092 ms through
  fire-crab against 293 ms through the real engine.** The engine sets
  `TCP_NODELAY` (`remote/inet.cpp:1039`); so does this now.

### Corrected
- **An earlier conclusion of this project's was right for the wrong
  reason.** "600 inserts in 38.4s with Forced Writes on vs 38.3s off —
  the sync was never the cost" still holds, but both numbers were
  dominated by ~85 ms per statement of delayed-ACK, not by the work
  either measurement was about. Every end-to-end timing this project has
  ever taken had that floor under it.

### Measured, not fixed
- **A second per-statement stall remains, and it is not the socket.**
  After `TCP_NODELAY` the same 200 statements take 8,689 ms — still 37×
  the engine. About 3.8 s of that is server CPU and the rest is waiting;
  forcing the *client* socket to `noDelay` changes nothing, and the cost
  barely scales with database size (2.3 MB → 8.9 s, 25 MB → 11.1 s), so
  it is a fixed ~44 ms per statement of something else. Named here rather
  than left as a good number.

New `qa/serve-real-idxcost.sh` (5 checks). It builds its own 200,000-row
database, because every existing gate runs on ~2.5 MB fixtures where this
pathology is invisible — they would have stayed green through all of it.
It asserts a **ratio** rather than a millisecond budget, so a loaded
machine cannot make it flaky; the defect it exists to catch was 7.4× and
the bound is 1.5×. And it uses the same three-way oracle as the rest of
the index work: the binary with the feature on, **the same binary** with
`FC_NO_INDEX=1`, and the real engine — so a row-set difference is the
index path's fault by construction, and here the comparison is a time as
well as a row set.

381 unit tests, 91 plan checks.

## 2026-08-01 — The batching swallowed the generators

A full sweep of all 191 gates — run to check the character-set work —
turned up one failure that predated it. `qa/serve-real-genrow.sh` had
been failing on seven of its eight checks, and a worktree build of HEAD
confirmed it: not a regression from that day's work, a regression from
the fetch-batching increment before it.

### Fixed
- **`NEXT VALUE FOR` in a select list answered NULL and advanced
  nothing.** When `op_fetch` began materialising every cursor through
  `branch_rows` — to bound the batch, which a 2300-row deadlock required
  — `branch_rows`'s `Plan::Project` arm destructured with `..` and
  dropped `gen_cols` on the floor. The streaming path that did the
  advance was simply never reached again.

  What made it hide: the special case for `SELECT NEXT VALUE FOR <seq>
  FROM RDB$DATABASE` has its own code path and went on working
  perfectly, so the feature looked alive from the outside.

  The advance now lives in one function, `advance_generators`, called
  from both paths. It previously existed as one copy and one omission,
  which is exactly the shape that broke. The two callers write into
  different coordinate systems — the streaming path into a decoded
  record at the synthetic `value_index`, the materialising path into an
  already-projected row at the column's output position — so the slot is
  a parameter, and that is the whole reason the function takes one.

- **The advance was persisted by a code path the fetch no longer
  reaches.** The batch path returns to the client before the single
  persistence site at the bottom of the handler, so even a correct
  advance would not have survived. `persist_generators` is now called
  from both, and writes the whole set atomically — a statement that
  advanced two sequences never persists one of them.

- **Both generator spellings were announced wrongly.** Probed with `SET
  SQLDA_DISPLAY ON`: `NEXT VALUE FOR S` describes as **NEXT_VALUE**,
  sqltype 580; `GEN_ID(S, 1)` describes as **GEN_ID**, sqltype 581 — the
  nullable form. fire-crab said GEN_ID/581 for both. A generator can
  never yield NULL either way; the engine simply announces the two
  differently, and the announcement is what a client builds its message
  from.

`qa/serve-real-genrow.sh` grows 8 → 14 checks. The new ones are the two
halves the old fixture could not reach: a **2500-row** generator SELECT,
past the ~2300 where a fetch must be split, which pins that the advance
happens at materialisation and happens ONCE rather than once per batch;
and a direct comparison of the **declared column**, which every existing
check was blind to because they compare values positionally and a wrong
name is invisible to them.

### Stated rather than hidden
- **A generator inside an EXPRESSION is still refused.** The engine
  answers `SELECT (NEXT VALUE FOR S) + 100` and `(NEXT VALUE FOR S) ||
  'x'`; fire-crab's select-list parser recognises the generator only as a
  whole item. An outage, not a wrong answer, and the gate asserts the
  refusal so it cannot quietly become one.

- **`name` and `alias` are two fields and fire-crab sets both to the
  alias.** Found while probing the above, and it is not
  generator-specific: for `SELECT X + 1 AS Y` the engine answers `name:
  ADD alias: Y`, for `UPPER('a') AS U` it answers `name: UPPER alias: U`,
  and for a plain `X AS Z` it answers `name: X alias: Z`. fire-crab
  answers the alias in both fields, for every aliased column. That is a
  projection-wide slice of its own; it is in the roadmap.

381 unit tests, 91 plan checks, 14 generator checks.

## 2026-08-01 — A CHAR(5) was twenty characters wide

A database created `DEFAULT CHARACTER SET UTF8` — the ordinary case —
stores a `CHAR(5)` in twenty bytes. fire-crab read only the byte half of
a text descriptor, and the comment where that assumption lived said so
out loud: *"byte length == character length here: charset NONE."* It was
true of every fixture and false of every real database.

### Fixed
- **A `CHAR` came back padded to its BYTE length.** `SELECT C5` returned
  twenty characters where the engine returns five — `'abc'` as `"abc"`
  plus seventeen blanks — and `OCTET_LENGTH` and `CHAR_LENGTH` answered
  `20`/`20` against the engine's `5`/`5`. On rows the **engine** had
  written. Every `CHAR` value in a UTF8 database was wrong on the wire.

- **The describe announced charset 0 for every text column.** The
  on-disk `sub_type` *is* the ttype — the character set in the low byte,
  the collation in the high one, probed: `CHAR(5) CHARACTER SET UTF8
  COLLATE UNICODE_CI` reads `772 = 0x0304`. Announcing zero told every
  client the column was `CHARACTER SET NONE`; node-firebird then widened
  the declared length four-fold, its own compensation for exactly that
  claim, and the value arrived at twenty characters.

- **An over-long text parameter was stored, and the engine could not
  read the row back.** Eleven characters fit in a `VARCHAR(10)`'s forty
  bytes, so the byte check passed. The engine refuses that parameter —
  *string right truncation, expected length 10, actual 11* — and when
  fire-crab wrote the row anyway, `SELECT` through the engine's own isql
  failed on the way **out**. A row the reference implementation cannot
  read is worse than any missing feature; the declared **character**
  width is now the first bound, with the byte bound kept behind it.

New `crates/ods/src/intl.rs` holds the character-set half of a
descriptor: the ttype split, the bytes-per-character table, the declared
character length, and the `CHAR` fit. The table is a claim about the
engine, so `qa/serve-real-charset.sh` checks it against
`RDB$CHARACTER_SETS` row by row — all 52 — before it checks anything
else, then compares reads, writes and accept/refuse across four sets
chosen for their widths (UTF8 4, UNICODE_FSS 3, WIN1252 and NONE 1), and
finishes by opening fire-crab's own database with the engine's isql and
with `gfix -v -full`.

### Guarded
- **The engine's silent 4× truncation is deliberately not copied.** A
  text value of exactly four times the declared character length is
  accepted and quietly cut down — `CHAR(5)` ← 20 characters stores
  `"abcde"`, reproducible at every width and independent of content. It
  is an engine buffer-sizing bug, and reproducing it would mean silently
  storing a value nobody asked for. fire-crab refuses, and the gate
  **asserts the divergence** rather than leaving it unsaid.

### Converted
- **A bare `?` as a whole predicate.** `WHERE ?`, `WHERE ? AND ID > 1`,
  `WHERE NOT (? OR ?)`. The engine describes it as `SQL_BOOLEAN` and
  answers it as ordinary three-valued logic, so it is exactly `TRUE = ?`
  with the `TRUE =` elided — a leaf the parser already built, with its
  describe, bind and NULL-is-UNKNOWN behaviour already probed. One
  `else` branch; nothing downstream needed to learn anything.
  `WHERE ? IS NULL`, `WHERE ? LIKE 'o%'`, `WHERE ? BETWEEN 1 AND 3` and
  `WHERE ? IN (1,2)` are different shapes the engine also answers and
  this parser covers none of — they keep refusing rather than being
  mis-read.

- **A number written as text, into every numeric column and every
  numeric filter.** The largest single hole in the parameter surface.
  Probed exhaustively — 54 spellings × 9 column types — and three of the
  rules are not what a hand-written parser would do:

  * `'1.999999'` goes into an `INTEGER` as 2 and is **refused** by a
    `SMALLINT`. The rounded result fits both; the *mantissa* (1999999) is
    range-checked before the rescale, and only the SMALLINT is too narrow
    for it. Same string, same rounded result, different answer per column.
  * a hex string is sized by its **digit count**, not its value.
    `'0x0000000000000001'` is one, and an `INTEGER` refuses it because
    sixteen digits is a BIGINT-shaped literal. The digits are then read
    as a **signed** integer at the *target's* width, so `'0xFFFF'` is −1
    in a SMALLINT and 65535 in an INTEGER.
  * the store side and the filter side **disagree with each other**.
    `'1.999999'` into a SMALLINT column is a conversion error, but
    `WHERE N_SM = ?` with the same string returns *no rows* — a filter
    asks a question, and "none" is an answer. And hex, which the store
    side takes, is a conversion error on the filter side.

  The filter comparison is **exact, not through a double**: the two
  BIGINTs `9223372036854775806` and `…807` are one single `f64`, and the
  engine picks a different row for each of those strings.

  Also reaching the filter side: text → `BOOLEAN` by the engine's name
  match (`'true'`, `'FALSE'`, `' True '`; `'t'` and `'1'` are errors),
  and text → `FLOAT`/`DOUBLE`.

### Stated rather than hidden
- **The engine's string→double is not correctly rounded.** It answers
  `100000000000000020` for `'99999999999999999'` where the nearest double
  is `100000000000000000` — one ulp high, and again for twenty nines.
  fire-crab is correctly rounded and therefore *more* accurate; copying a
  one-ulp error to match would make it less so. `qa/serve-real-textnum.sh`
  splits the check in two: twin agreement up to sixteen significant
  digits (the measured boundary — seventeen digits of `'12345678901234567'`
  agree, seventeen *nines* do not), and beyond it fire-crab is measured
  against the true nearest double instead of against the engine.

- **A non-text parameter against a TEXT column still refuses.** The
  engine does not render the value as text — it coerces the **column** to
  a number, per row: `WHERE S_VC = 5` matches `'5'`, `' 5'`, `'5.0'` and
  `'05'` alike, and *raises mid-scan* if any row holds a non-numeric
  string (adding one `'TRUE'` row makes the whole statement fail). That
  is a comparison rule rather than a conversion, it is in the roadmap,
  and the gate asserts the refusal so it cannot quietly become a wrong
  answer.

- **Transliteration is not implemented.** The engine converts a WIN1252
  column's bytes into the connection's character set on the way out;
  fire-crab passes the stored bytes through. Identical for ASCII content
  — which is what every fixture uses — and not for a high byte. It is a
  codepage-table job and `crates/ods/src/intl.rs` says so rather than
  pretending otherwise.

Two stale unit-test assertions were corrected rather than worked around:
both encoded fire-crab's *refusal* of a text parameter into a numeric
column as if it were the engine's behaviour. It never was.

381 unit tests, 91 plan checks, and two new behaviour gates —
`qa/serve-real-charset.sh` (18) and `qa/serve-real-textnum.sh` (6 over
~650 cases). `qa/gate-selfcheck.sh` caught a defect in the first of them
before any of this was committed: its second server start had no
liveness assertion, so a lost port would have produced a green run that
measured nothing.

## 2026-08-01 — The optimizer was reading the wrong selectivity

A fleet sent to teach `opt` to key an indexed inner join reported, first,
that it **already does** once statistics are fresh — correcting a premise
an earlier fleet had left me with and I had repeated. Then it found what
is actually wrong.

### Fixed
- **`index_selectivity` returned the WHOLE-INDEX figure where the engine
  uses the MATCHED SEGMENT's.** `RDB$INDICES.RDB$STATISTICS` is the
  statistic for the whole key; the engine costs a retrieval with
  `idx_rpt[j].idx_selectivity`, the figure for the segments the predicate
  actually matched. On `INDEX (K, B)` over 5000 rows with 10 distinct K
  those are **0.0002 and 0.1 — five hundred times apart**.

  It produced a plan the engine does not choose, today, with no
  contrivance:

  ```
  SELECT O.ID, I.ID FROM OUTR O JOIN INNR I ON I.K = O.K
  engine:  PLAN HASH ("I" NATURAL, "O" NATURAL)
  fcopt:   PLAN JOIN ("O" NATURAL, "I" INDEX (INNR_KB))
  ```

  A predicate is only ever matched against an index's leading segment
  here, so segment 0's figure is the one to read;
  `RDB$INDEX_SEGMENTS.RDB$STATISTICS` holds it per position, and the
  whole-index column stays as the fallback for an index whose segments
  carry nothing.

`qa/opt-plans.sh` grows to 91 checks with a fixture nothing else in it
had: 5000 rows and a **skewed** leading column, which is the only shape
that can tell the two readings apart. Four of them are the join plans
either side of the crossover.

### Also fixed: my own gate
`serve-real-carefulflush.sh` named `$srv2` in a trap it could reach
before the variable existed — under `set -u` that is a gate failing for
its own reasons. And a stray server from an interrupted run held the
port the async check needed, which the liveness assertion correctly
refused to measure around.

372 unit tests, 91 plan checks, 8 behaviour gates.

## 2026-08-01 — One cap was doing two jobs

`SELECT ... WHERE ID IN (SELECT ...)` refused as soon as the subquery
returned **65 distinct values**, on a statement the engine answers. A
fleet bisected it to exactly 64/65 and named the cause: not the
subquery, and not its desugaring into a literal list — the DNF group cap.

### Fixed
- **`DNF_MAX_GROUPS = 64` was bounding two different quantities.**
  `cross_dnf` is MULTIPLICATIVE — `(a OR b) AND (c OR d)` is a product,
  and a chain of them squares and cubes, so 64 is where that must stop.
  `concat_dnf` is ADDITIVE: `x IN (v1..vn)` grows by ONE per value, and
  65 values is an ordinary list rather than an explosion. They have
  separate bounds now, 64 and 4096.
- **The product is checked BEFORE it is built.** With a larger additive
  cap a branch can be thousands of groups wide, and multiplying first to
  refuse afterwards would allocate exactly the explosion the cap exists
  to prevent.

A 4000-value `IN` subquery answers in 0.15s — the union-of-bands
retrieval takes it in its stride. Whether it drives an index is `opt`'s
call, and `opt` refuses parenthesised predicates, so a literal `IN` list
scans; the gate asserts the answer rather than the path.

`qa/serve-real-index.sh` is 359 checks. 372 unit tests and 10 gates.

## 2026-08-01 — W3: platform I/O, and a rule my flush had got wrong

### Converted
- **The careful flush writes through `fire-crab-pio`.**
  `crates/wire` depends on it now, leaving `-lck` and `-evt` as the only
  subsystems the server never calls.

### Fixed by wiring it
- **Forced Writes is an OPEN MODE, not an fsync per write.** My flush
  synced every page unconditionally, which is *stricter* than the engine:
  `PIO_open` adds SYNC to the open mode when the header's Forced Writes
  flag is set, and does nothing per write when it is not. `pio` has held
  that rule — with the offset arithmetic and the retry count — since it
  was converted, with nothing calling it. The flush now opens with
  `plan_for_header(<the header's flags>)` and flushes at the end only
  when Forced Writes is off, which is what the engine leaves to the
  operating system.

### Measured
600 inserts in 38.4s with Forced Writes on and 38.3s with it off — the
sync was never the cost. The whole-file copy each statement makes is,
and that is a different slice. Recording it because the obvious
expectation (a per-page fsync is expensive) turned out not to be where
the time goes.

`qa/serve-real-carefulflush.sh` grows to 21 checks: the trace names which
open mode each flush ran in, a copy of the database has Forced Writes
turned off with `gfix -write async` and is written again, and `gfix`
validates both files. 372 unit tests and 11 gates.

## 2026-08-01 — Four conversions the engine makes and fire-crab refused

A fleet probing around the boolean parameter found four statements the
engine accepts and fire-crab rejected. Refusing what the engine takes is
the outage direction, so each was probed against the engine for the value
it STORES, not just for acceptance.

### Fixed
| parameter | column | the engine stores |
|---|---|---|
| `'true'` / `'FALSE'` / `' True '` | BOOLEAN | TRUE / FALSE — a NAME match, case-insensitive, blanks ignored |
| `'t'`, `'1'`, `'yes'`, `''` | BOOLEAN | **refused** — it is not a truthiness test |
| a boolean | VARCHAR / CHAR | `'1'` or `'0'`, not the word |
| an integer | VARCHAR / CHAR | its decimal digits, and **refused** rather than truncated when too long |

- `CAST(<boolean> AS VARCHAR)` renders **`TRUE`**, in capitals, while
  isql DISPLAYS the same column as `<true>`. Two renderings of one value,
  and only the cast's is a value the SQL surface can be asked about — so
  `Value::render`, which the dumpers share, keeps the lower-case form and
  the cast overrides it.

### Still refused, and now recorded rather than assumed
A bare boolean parameter as a whole predicate — `SELECT ... WHERE ?` —
which the engine answers. That is the predicate parser rather than a
conversion, and it is in the roadmap.

### A second gate with the same expired premise
`qa/serve-real-boolean.sh` also asserted "a boolean PARAMETER is refused
by both — this driver cannot encode one". Same driver update, same
expiry. It now asserts that the two servers AGREE, which is what it was
always for, and carries the seven conversions above.

372 unit tests and 11 gates.

## 2026-08-01 — A SELECT returning 2400 rows hung forever

Not a roadmap item. A fleet sent to design the index-driven join
measured the current one first, and reported that it could not: the
server stopped answering above about 2300 rows.

### Fixed
- **The fetch ignored the client's row count and answered every
  `op_fetch` with the WHOLE result.** Below ~2300 rows that is invisible —
  it all fits in the socket. Above it the server's write BLOCKS; the
  client, having read the batch it asked for, stops reading to send its
  next `op_fetch`; and neither side ever moves again.
- **A batch also has to be TERMINATED**, which is why bounding it alone
  was not enough — the first fix made *every* size hang. The client's
  decode loop runs while `count && status != 100`, so it needs one of the
  two to stop reading:

  | | |
  |---|---|
  | end of BATCH, rows still to come | `count = 0`, ordinary status |
  | end of CURSOR | `status = 100` |

- The cursor is materialised once and drained in batches. `Plan::Rows`
  was already "a materialised cursor, consumed by its fetch"; that is the
  general rule now rather than a special case.

### Two mistakes made fixing it, both caught by gates
- Materialised rows come back ALREADY PROJECTED, so their columns must
  be re-indexed positionally. Keeping the original field ids made every
  column read a record it no longer had, and **every value came back
  NULL** — eight gates said so at once.
- Materialising ran the retrieval *before* a parameterised statement's
  bands were built, so `WHERE ID = ?` quietly went back to scanning. The
  answers stayed right and only the coverage assertion noticed, which is
  exactly what it is for.

New `qa/serve-real-fetchbatch.sh` (17 checks) over a 6000-row fixture:
every shape that materialises differently, the rows either side of the
old cliff, and exact multiples of the batch size. It compares **digests**
— the first version pasted 6000 rows into a shell variable and reported
DIFFs that were its own truncation.

372 unit tests and 20 gates confirm nothing moved.

## 2026-08-01 — A gate's premise expired, and I reported it as a defect

`qa/serve-real-params.sh` asserted that a boolean PARAMETER is refused,
"as the engine refuses this driver's encoding". I found it failing, saw
fire-crab accepting where the gate expected a refusal, and recorded a
defect: *fire-crab accepts what the engine rejects*.

**That was inferred from the gate, not from the engine.** Asked directly,
the engine accepts it too, and the two databases come out byte-identical
— node-firebird 2.14.1 made boolean encoding metadata-directed, so a
BOOLEAN target now receives a real `blr_bool`. The premise was true when
it was written and had expired since.

Four failures, every one of them pointing at fire-crab, and none of them
fire-crab's. The gate now asks the engine rather than remembering what it
once answered, and its literal mirror script carries the row the
parameterised statement writes.

## 2026-08-01 — W2: the careful write order, called at last

`fire-crab-cch` has modelled the engine's precedence graph — content
before the reference to it — since it was converted, and
`qa/cch-crash-harness.sh` has gated it that whole time. **Nothing called
it.** The server flushed a modified database with one `fs::write` of the
whole file, which is correct when it completes and arbitrary when it does
not: a crash part-way through leaves whatever the operating system
happened to flush, in whatever order it chose.

### Converted
- **The DML flush writes PAGES, in precedence order.** `careful_plan`
  builds the graph from the before/after images, `flush` drains it, and
  each page is written at its offset and `sync_data`'d before the page
  that references it — an ordering that exists only in memory is not an
  ordering.
- `crates/wire` depends on `fire-crab-cch` for the first time. That
  leaves `-lck`, `-evt` and `-pio` as the subsystems the server still
  never calls.
- A file that GREW is still written whole: extending a file is its own
  careful-write question, and answering it by guessing would be worse
  than not answering it.

### Measured, not assumed
Five pages per statement instead of the whole file, and 1200 inserts in
74.1s against 79.1s before — so the per-page `sync_data` very nearly
cancels the smaller writes. **This slice does not buy speed.** It buys
the property the harness has been checking all along: every prefix of the
write sequence is a database the engine can open.

New `qa/serve-real-carefulflush.sh` (17 checks): the flush is ordered,
it touches only the pages that changed, the engine opens the result,
`gfix` validates it — and `FC_NO_CAREFUL` turns the ordering off so the
assertions can be seen to fail, the same trick `FC_NO_INDEX` earns its
keep with. 372 unit tests and 11 gates, including the ones that run
`gfix` and `gbak` over the written file.

## 2026-08-01 — W1p: a parameter's value arrives after the plan

### Converted
- **`WHERE ID = ?` reaches an index.** It could not before: a band needs
  a value, and the plan is built while the value is still a `?`. The plan
  now carries the two things `choose_index` cannot recover from a bound
  predicate — the table's name and the statement text `opt` reads — and
  the bands are built at EXECUTE, from the filter in which binding has
  already turned each `?` into a literal. Same function, same rules, one
  moment later.
- It matters because that is how a prepared-statement client asks almost
  everything. Equalities, ranges, two bounds from two parameters, and an
  `OR` of parameters all retrieve now; a parameter on an unindexed
  column still scans, and so does a NULL one.

### Found while widening the sweep, and NOT caused by this work
`qa/serve-real-params.sh` fails, and has been failing since before the
index programme began — bisected to R7 and earlier. fire-crab **accepts a
boolean parameter INSERT that the engine rejects**, so its table gains a
row the engine's has not, and the two counts diverge. It is in the
roadmap with the reproducer. The gate was never in any sweep here: I had
been running `serve-real-typedparams.sh` and assumed it covered the same
ground.

`qa/serve-real-index.sh` is 356 checks. 372 unit tests and 7 gates
confirm nothing moved.

## 2026-08-01 — W1o: the check that could not tell the difference

### Fixed
- **An INT128 key could be one byte too long.** The BCD compressor
  pushes the 4th byte of each cycle unconditionally; when the last
  3-digit group lands there and is a multiple of 256, that byte is a
  trailing `0x00` the engine's `makeBcdKey` does not write. About 2 in
  3000 random `NUMERIC(38,6)` values — which is why it took random
  full-range data to find, and why repeating digit patterns never did.

### Contained — the more important half
`entry_is_current` **cannot tell "this entry is stale" from "my encoder
disagrees with the engine"**, and it treated both as staleness. Every
encoder difference it met therefore became a MISSED ROW rather than a
wasted fetch: a scaled `DECIMAL`, a `FLOAT` segment, `i64::MIN`, and now
an INT128 one byte too long — four separate bugs, one failure mode.

The check has exactly two jobs: stop a moved row coming back twice, and
stop it appearing at its old key's position in a navigated walk. **The
first is already done by the record-number dedup.** So the check now runs
only when the walk IS the order. Outside navigation a differing key costs
a fetch and the ordinary predicate decides — the same contract the index
has everywhere else.

That does not excuse the encoder bugs, and all four are fixed. It means
the next one is a performance bug instead of a data-loss bug.

`qa/serve-real-index.sh` is 338 checks. 372 unit tests and 8 gates
confirm nothing moved.

## 2026-08-01 — W1n: three keys the engine never wrote

The fleet's full report named root causes my previous fix had only
softened. Two of these were corrupting the WRITE path as well.

### Fixed
- **A scaled value's key MULTIPLIED where the engine DIVIDES.**
  `MOV_get_double` divides by the power of ten; `raw * 10^-n` is a
  different double in the last ulp for about a third of the raws — 0.3,
  0.6, 0.7, 1.2, 1.4, 1.7 among them. So a `DECIMAL`/`NUMERIC` column
  produced keys the engine never wrote, and every row carrying such a
  value fell out of the index that held it — **in both directions**: our
  retrieval could not find them, and the engine could not find what
  fire-crab wrote.
- **A `FLOAT` column's value form was not accepted at all**, so
  `key_for` returned None for every candidate from an index holding one
  and the index answered the **empty set**. (`Value::Float` is kept
  apart from `Double` for printing; the key encoder only knew `Double`.)
  A single-segment FLOAT index scans, so this needed a compound index to
  surface.
- **`i64::MIN` now ABSTAINS at the source.** `int64_key` returns None for
  it, which makes the search key unbuildable (so the retrieval scans) and
  the candidate unjudgeable (so it is kept). The previous guard covered
  only the search key, so a row that merely *contained* `i64::MIN` in an
  indexed segment was still rejected by verification.

### Gated
The index gate carries the raws where multiply and divide disagree, a
compound index with a FLOAT segment, and a column holding `i64::MIN`.
The write gate — the one that asks the ENGINE — now writes scaled
DECIMAL keys through fire-crab and has the engine find them through its
own index, with `gfix` after.

`qa/serve-real-index.sh` is 332 checks, `qa/serve-real-descwrite.sh` 36.
372 unit tests and 7 gates confirm nothing moved.

## 2026-08-01 — W1m: fire-crab was corrupting descending indexes

The worst defect the fleets have found, and it has nothing to do with
retrieval — it is the WRITE path, and it predates every index slice.

### Fixed
- **A descending key is stored COMPLEMENTED, so plain byte order almost
  works.** It fails on exactly one shape: where one key is a byte PREFIX
  of another. Ordinary lexicographic comparison pads the shorter key
  with `0x00` and puts it FIRST; the engine pads it with `0xFF` and puts
  it LAST. `insert_index_entry` used the ordinary one, so every entry
  whose key prefixed or was prefixed by another went into the wrong
  place in the tree.

  fire-crab could not see the damage — it reads back what it wrote. The
  engine could:

  ```
  SELECT COUNT(*) FROM T WHERE D = 3    -> 0, on a table that holds it
  SELECT D FROM T ORDER BY D DESC       -> 2, 256, 257, 17, 16, 5, ...
  gfix -v -full                         -> Number of index page errors: 2
  ```

- `insert_index_entry` takes the index's direction now, and
  `node_cmp_desc` implements the engine's rule.

New `qa/serve-real-descwrite.sh` (29 checks). It asks fire-crab nothing:
fire-crab does the WRITING — over the value pairs where one encoded key
prefixes another, 16/256 and 17/257 — then the server stops and **the
engine** reads, with `SET PLAN ON` so the PLAN line proves an index was
used, and `gfix` finishes, since gfix is what named the corruption.

372 unit tests and 6 gates confirm nothing moved.

## 2026-07-31 — W1l: an entry the server cannot judge is not a stale one

The fleet's first hunter came back with four failures against the new
union-of-bands surface. Three of them were one mistake.

### Fixed
- **A key that cannot be rebuilt was read as "the entry is stale", which
  DROPS the row.** A candidate survives only if the fetched record still
  carries the entry's key — and that means rebuilding the key from the
  record. When the rebuild fails, the check has nothing to say, and it
  must therefore say nothing.

  It said plenty. A **FLOAT** column anywhere in an index made every
  retrieval over that index return the **empty set**. A scaled
  **DECIMAL** lost most of its values. And **`i64::MIN` came back**
  through this door after the search-key guard had closed the other one.
  The predicate above still decides and the record-number dedup still
  collapses duplicates, so keeping an unjudgeable candidate costs a
  comparison; dropping one costs a row.
- **Row order without an `ORDER BY` is not arbitrary — it is the
  engine's.** Its non-navigational retrieval ORs the branches into a
  record-number bitmap and returns rows in RECORD order; ours came back
  in band order, then key order within a band. With no `ORDER BY` that is
  an unordered result either way, until `FIRST 2` makes it a different
  **set of rows**. Candidates are sorted by record number now unless the
  walk *is* the order.
- **Navigation is restricted to key families the server can rebuild
  exactly.** Trusting a walk's order means trusting that its entries can
  be judged.

### And a regression I introduced fixing them
Deduplicating candidates when they are COLLECTED rather than when they
are ACCEPTED let a stale entry shadow the valid one: a record named first
by its stale entry was skipped as a duplicate when its current entry
arrived, and the row vanished. The moved-key checks caught it
immediately, which is what they are for.

`qa/serve-real-index.sh` grows to 322 checks. 371 unit tests and 7 gates
confirm nothing moved.

## 2026-07-31 — W1k: OR is a union of bands, and so is IN

### Converted
- **A disjunction retrieves through one band per branch.**
  `A = 1 OR A = 2` is two bands of one index; `A = 1 OR B = 2` is one
  band of each of two. `IN (...)` desugars to exactly that at parse
  time, which is where most of the value is.
- New `IndexAccess` — the access path for a retrieval is a *set* of
  bands, and the plan carries it. `choose_index` splits into a
  per-branch `pick_for_terms`.

### Guarded
Two rules, both of which decide correctness rather than speed:
- **Every branch must be servable, or the whole statement scans.** A
  partial union is a *missing set of rows*, not a slower answer. One
  branch on an unindexed column, or one shape no band can express, and
  the retrieval declines entirely.
- **Candidates are deduplicated ACROSS bands.** A row can satisfy two
  branches — most obviously when the branches use different indexes —
  and would otherwise be returned twice. The gate asks for it directly:
  the same branch twice, and `ID = 1 OR DEPT_ID = 1` where one row
  answers both.
- Navigation belongs to the single-band case only: a union of bands has
  no single order to inherit.

`qa/serve-real-index.sh` grows to 306 checks. 371 unit tests and the
write-path gates confirm nothing moved.

## 2026-07-31 — W1j: the wrong record, not the missing one

The adversarial fleet's full report arrived after the previous fix, and
corrected it. The deleted-row failure was real but the cause was not the
one I fixed.

### Fixed
- **`records().nth(slot)` is not the record at slot `n`.**
  `DataPage::records()` filters out RELEASED slots, so once a deleted
  row's version is garbage-collected — which any ordinary read does —
  the iterator shifts and every entry after the hole fetches **someone
  else's record**. That is worse than a missed row: a wrong record can
  satisfy the predicate and be returned, or written. `record(slot)`
  indexes the slot directly.
- The sequence→page mapping fixed in the previous increment was also
  wrong, and both were needed; only this one produced wrong ROWS.

### Gated where it could not be gated before
Both remaining reproducers need **the engine** to do the writing —
fire-crab performing the same statements does not produce either. So the
fixture now mutates through `isql` before any server starts: a delete
followed by a read that collects the dead version and releases its slot,
and a key that leaves and returns inside one engine transaction (which
leaves two live entries with the same key and record — what a stored
procedure touching a column twice produces).

`qa/serve-real-index.sh` grows to 306 checks. 371 unit tests and the
write-path gates confirm nothing moved.

### On the fleet
Six agents, ~17,000 statements, one report that named a root cause I had
guessed wrong. The three-way oracle is what did it: the second server is
the same binary with `FC_NO_INDEX=1`, so "index bug or SQL-surface
difference" was never a question anyone had to argue about.

## 2026-07-31 — W1i: four more the fleet found, and one capability withdrawn

### Fixed
- **A deleted row moved every later row out of reach.** A record number
  names its page by SEQUENCE, and the sequence is not the page's
  POSITION in the relation's page list — a freed page leaves a gap. The
  lookup read the wrong page, failed its own sanity check, and dropped
  the row: **one deleted row hid every key stored after it**. The mapping
  is a lookup now, not an index.
- **A key that leaves and comes back was returned twice.** The writer
  skips an entry it already holds, but only within the leaf page it
  descended to — so `K 20 → 25 → 20` can leave two identical entries in
  different pages, **both of them current**. Verification cannot separate
  those: same key, same record. One row per record, however many entries
  name it.

### Withdrawn
- **A DESCENDING index is no longer keyed at all**, and that is measured
  rather than cautious. Complementing the key reverses byte order, which
  the bounds could swap for — but it also destroys the PREFIX
  relationship variable-length keys rely on: with `'ab'` and `'abc'` in
  one descending text index, equality on `'ab'` found **nothing**, and
  equality on a descending integer index missed rows too. Two measured
  misses in one piece of arithmetic is enough. It scans until the layout
  has been read back off the engine's own index.

### How they were found
An adversarial fleet of six agents, each with its own strategy, ran
~17,000 statements through a three-way oracle: fire-crab with index
retrieval, **the same binary with `FC_NO_INDEX=1`**, and the real engine.
That middle server is what makes the method sharp — a difference between
it and the first is an index bug by construction, with no argument about
whether the SQL surface agrees with Firebird. Every failure above needed
a shape no fixture in this gate had: a page boundary, a freed page, a key
that returns, a value that extends another.

`qa/serve-real-index.sh` grows to 291 checks. 12 gates and 371 unit tests
confirm nothing moved.

## 2026-07-31 — i64::MIN: a key the engine builds through an overflow

### Fixed
- **`WHERE A = -9223372036854775808` returned nothing** where the engine
  returns its rows. With the index path switched off the same server
  answered correctly, which localised it immediately: the key, not the
  comparison. The engine's `make_int64_key` negates the value before
  choosing a scale factor, and negating `i64::MIN` overflows — so its
  scale-control choice differs from the arithmetically correct one and
  our key lands elsewhere in the tree.
- Retrieval refuses to key that one value and scans instead, which is the
  standing rule: a key that cannot be built exactly must not be used,
  because the failure is a missed row rather than a refusal.

### Named, not fixed
The WRITE path still stores our key for `i64::MIN`, so a row fire-crab
inserts with exactly that value carries an index entry the engine's own
lookups may not find. Closing it means reading the engine's actual key
bytes for that value. It is in the roadmap with the reproducer.

`qa/serve-real-index.sh` grows to 275 checks, with both BIGINT extremes
in the fixture — the largest keyed, the smallest asserted to scan.

## 2026-07-31 — W1h: a duplicate run that spans leaf pages lost 2306 of 2310 rows

Found by an adversarial fleet, not by a gate — and no gate here could
have found it.

### Fixed
- **The B-tree descent landed on the LAST interior node with the target
  key, not the first.** A non-leaf node's key is the LOWEST key of its
  child page, so when one value's duplicates span several leaf pages,
  *several* non-leaf nodes carry that same key. Advancing while
  `key <= target` walks past every earlier page that also holds it. The
  child that can contain the first occurrence is the last one whose key
  is **strictly less** than the target.

  ```
  2310 rows, all A = 1, PAGE_SIZE 4096:
  SELECT COUNT(*), MIN(ID) FROM H2310 WHERE A = 1
      -->  4 | 2307        the engine:  2310 | 1
  ```

  The rows were not filtered out — they never became candidates, so the
  predicate above never saw them. Aggregates, `FIRST`, `GROUP BY` and
  the DML target walk all inherited it.

### Why no gate caught it
Every fixture in `qa/serve-real-index.sh` was a handful of rows, and a
handful of rows is **one leaf page** — the page-boundary behaviour was
untestable by construction. The gate now carries a 6000-identical-key
run and asks eight questions across it. The same reasoning killed a
planned unit test: building such a tree in memory means letting the
writer split, which needs a page-inventory page, and a hand-built one
produced a tree the writer walked forever. The comment in `btr.rs` says
so, so the next person does not re-attempt it blindly.

`qa/serve-real-index.sh` grows to 271 checks. 9 gates and 371 unit tests
confirm nothing moved.

## 2026-07-31 — W1g: a compound index's leading segment, and text keys

### Converted
- **An equality on the LEADING SEGMENT of an ascending compound index.**
  A compound key stuffs its segments together, so `A = 1` on an `(A, B)`
  index names a contiguous BAND: the lower bound is the key of
  `(1, NULL, ...)` — which is exactly what the engine writes for that row,
  so it cannot miss the NULL-tailed ones — and the upper bound is that
  prefix's **exclusive successor** (`prefix_successor`: increment the
  last byte, dropping trailing `0xFF`s and carrying left).
- **Text equality**, on `VARCHAR` and `CHAR`, with an ASCII literal. The
  encoder strips trailing blanks on both sides, which is the same
  pad-insensitivity the comparison has, so a CHAR value and a VARCHAR
  literal meet at the same key.

### Guarded
- **The upper bound is the whole slice.** An INCLUSIVE bound at the
  prefix itself admits only the all-NULL-tail key and silently drops
  every row with a value in its trailing segments. Every compound check
  in the gate has rows on both sides of that line.
- A **range** on a compound leading segment still scans: `<= v` ends at
  the successor of v's band while `< v` ends at the band's start, and two
  rules for two adjacent operators is how a missed row ships.
- A **descending** compound index still scans: the complement covers the
  markers and the padding, so the successor would have to be computed
  before it, with the bounds swapped.
- A **non-ASCII** literal still scans: above `0x7F` a charset or
  collation decides the bytes, and a key that differs from the stored one
  does not refuse — it misses.

`qa/serve-real-index.sh` grows to 247 checks. 27 gates and 371 unit tests
confirm nothing moved.

## 2026-07-31 — W1f: a row that moved was returned twice

### Fixed
- **An index entry outlives the version that wrote it, and that is not
  merely a wasted fetch.** An UPDATE adds the new key and leaves the old
  one for garbage collection, so a record whose key changed is named by
  **both** entries. A range covering both fetched it twice — and the
  predicate cannot catch that, because the row genuinely matches. In a
  navigating retrieval it was worse: the row also appeared at the OLD
  key's position, so the order was wrong too.

  ```
  UPDATE T SET ID = 20 WHERE ID = 1;
  SELECT ID FROM T ORDER BY ID;   -- [20, 2, 20]   engine: [2, 20]
  ```

  This was live for two increments — ranges, then navigation — and no
  gate caught it, because none of them changed a key column and then
  asked a question whose range spanned both keys.
- **The fix is the engine's own rule**: `btr::lookup_range` returns
  `(key, record number)` pairs now, and a candidate is kept only when the
  fetched record STILL CARRIES that key (`IndexPick::entry_is_current`,
  which rebuilds the key from the record with the same encoder). That
  makes the earlier claim true rather than approximately true.

### Converted
- **`UPDATE`/`DELETE ... WHERE` retrieve through the index.** A write
  reads before it writes, and `collect_dml_targets` had been walking
  every page — it never appeared in any count of retrieval sites because
  it has its own scan rather than calling `for_each_record`.

`qa/serve-real-index.sh` grows to 200 checks, with a section that moves a
key to the far end of the tree and asks every question whose range spans
both places. 28 gates and 370 unit tests confirm nothing else moved.

## 2026-07-31 — A UTF8 database could not be written to at all

### Fixed
- **A text index on a UTF8 column is stamped `idx_metadata` (itype 4),
  not `idx_string`**, and `resolve_index_ops` did not list itype 4. It
  returns None for the WHOLE RELATION when any index carries an itype the
  write path cannot key, and the INSERT planner takes that with `?` — so
  on a UTF8 database, **the default character set in this project's own
  hands-on samples**, a table with a text index accepted no INSERT and no
  UPDATE whatsoever. The engine took both. Reads worked, which is exactly
  why it went unnoticed: every gate here builds its scratch database in
  the default NONE charset.
- `btw::index_key` had encoded itype 4 correctly all along
  (`INTL_string_to_key` for `ttype_metadata`: plain bytes, trailing
  spaces stripped, an empty value padding to `0x00` rather than the blank
  `idx_string` uses). The conversion was right; the accept-list was one
  name short.

New `qa/serve-real-utf8index.sh` (20 checks). Its decisive check is not
that fire-crab accepts the write: the server is stopped and **the engine
reads the file back through its own index**, with `SET PLAN ON` so the
PLAN line proves an index was used rather than a scan — a key written
differently from the engine's would find nothing there — and `gfix -v
-full` then validates the pages.

## 2026-07-31 — W1e: the foreign-key check stops scanning

### Converted
- **`fk_partner_has` drives the parent's own index.** "Does a parent row
  with this key exist" is an EXISTENCE test, and the referenced side
  always carries a unique index because SQL requires one. It had been
  answered by scanning the whole referenced relation **once per written
  row** — its own comment already said *the engine compares partner
  index keys*.
- **The whole key is known here, so a COMPOUND index is a point lookup**
  rather than a prefix range. This is the one place where a
  multi-segment key is the easy case, and the write path's encoder
  already stuffs compound keys byte-exactly.
- Same safety rule as every other retrieval: the index names candidates
  and the same pad-insensitive comparison still decides. A text key
  cannot be built byte-exactly yet, so it **scans** — and the gate
  asserts that it scans.

### Fixed
- **The roadmap's "30 `for_each_record` sites" was a remembered number,
  not a measurement.** There are 21, and most are catalog walks that are
  not query retrieval at all. The sites that matter are four, and two
  had never been named: this one, and `collect_dml_targets` — which
  walks every page for `UPDATE`/`DELETE ... WHERE` and never appeared in
  the count because it has its own scan rather than calling
  `for_each_record`.

`qa/serve-real-index.sh` grows to 186 checks, with an `fk lookup:` trace
line and assertions in both directions. A `both_refuse` helper joins it:
fire-crab has no constraint-violation TEXT of its own (a generic error
where the engine names the constraint and the offending key), which is a
pre-existing gap, so those checks assert that both sides refuse rather
than pretending the wording matches.

21 gates and 369 unit tests confirm nothing moved.

## 2026-07-31 — W1d: the sort an index makes unnecessary

`Access::Order` — the engine's navigation. An index walk already
delivers its rows in key order, so the sort above it re-establishes an
order that is already there.

### Converted
- **A navigating retrieval drops the `Sort`.** `ORDER BY <primary key>`
  walks the index and streams; `WHERE ID > 2 ORDER BY ID` bounds the
  same walk; `FIRST 3 ... ORDER BY ID` reads three rows' worth of the
  tree instead of sorting the relation.
- **An ORDER BY alone is now reason enough to use an index** — until
  now a predicate was required, so the commonest ordered query in the
  language could not reach one.
- **BOUNDS BEAT NAVIGATION.** When the predicate's index and the order's
  index differ, the bounded retrieval wins and the sort runs: reading a
  few records beats walking the whole relation to save a sort. When they
  are the *same* index you get both. That is opt's rule too.

### Guarded
Row order is part of the answer, and a sort dropped wrongly does not
lose rows — it returns the right rows in an order the engine did not
choose. So navigation is taken only where the index's order is **total
and identical** to the clause: one ascending key, no explicit NULLS
placement, a plain field, an ascending single-segment index that is
**unique**, and a **NOT NULL** column. Each exclusion is gated:

- a DESCENDING order (the walk goes the other way);
- a NON-UNIQUE index — duplicates come back in record-number order, which
  the engine has never promised;
- a **unique index on a NULLABLE column**, because an all-NULL key is
  exempt from uniqueness, so two rows can share the empty key and tie;
- two keys where the index has one; an explicit `NULLS LAST`; a column
  with no index.

The index-vs-scan-vs-engine equivalence checks now compare *sequences*
over navigated orders, which is what makes those exclusions checkable
rather than argued.

`qa/serve-real-index.sh` grows to 171 checks. 33 gates and 369 unit
tests confirm nothing moved.

## 2026-07-31 — W1c: the fold reads through a retrieval too

### Converted
- **A grouped query's leaf is chosen the same way** as a projection's.
  `Plan::Group` carries the access path, and both trees that build a
  fold (`branch_rows` and the emit) take it — so `GROUP BY` over an
  indexed `WHERE` looks up instead of scanning.
- **The prepare-time aggregate walk** — the fast path a lone `COUNT`,
  `SUM`, `MIN` or `MAX` takes — reads its candidates through the same
  leaf. It was the one retrieval site the previous slice named and left
  scanning, with the gate saying so.
- One function, `leaf_source`, now states "index or scan" for every site
  that builds a tree.

### Fixed
- **The aggregate's choice was made and never logged**, so the coverage
  check could not see it: the gate reported a scan for a statement that
  was using an index. A coverage assertion is only as good as what it
  can read, and an unlogged decision is invisible to it in exactly the
  same way as a decision never made.

### Guarded
- **A `HAVING` clause makes the whole statement scan**, because `opt`
  does not parse one and declines it — even though the `WHERE` beside it
  is the same indexable predicate that drives an index without the
  HAVING. That is the right way round: a component that cannot read the
  statement must not be asked to bless it. The retrieval inherits the
  optimizer's limits, and the gate asserts the scan so the day opt
  learns HAVING, the check notices.

`qa/serve-real-index.sh` grows to 146 checks. 29 gates and 369 unit
tests confirm nothing moved.

## 2026-07-31 — W1b: ranges, and the bound that was never asked for

### Converted
- **`btr::lookup_range`** — one descent, then a forward walk to the
  upper bound. Each bound is optional and carries its own inclusivity,
  so `>`, `>=`, `<`, `<=` and `BETWEEN` are one code path. `lookup_key`
  is now the degenerate case where both bounds are the same key,
  inclusive: the descent and the stop condition are the part that is
  easy to get subtly wrong, and there is one of each.
- **A conjunction NARROWS**, so several comparisons on one column
  combine into a single range: `ID >= 2 AND ID >= 4` starts at 4, and an
  equality beside a range collapses to a point.
- **A DESCENDING index is served by swapping the bounds.** Its keys are
  complemented, so the tree's byte order is the reverse of the value
  order — and `key_for` has already complemented the bytes, which makes
  the swap the whole adjustment.

### Fixed
- **Every range on a primary key was still scanning.** `opt` answers
  `Access::Order` — not `Access::Index` — when an index NAVIGATES the
  `ORDER BY`, and `SELECT ... WHERE ID > 3 ORDER BY ID` is exactly that.
  So the shape that most obviously wants an index was the one shape
  refusing it, while `WHERE DEPT_ID > 3 ORDER BY ID` used one, purely
  because its ORDER BY named a different index. Both answers mean "an
  index serves this"; the retrieval half is taken and the sort still
  runs above it.

### Guarded
- A column with NULLs under an upper-bounded range: NULLs are stored as
  a **zero-length key**, which sorts before every value, so the range
  sweeps them up as candidates and the predicate throws them out. A
  wasted fetch, never a wrong row — the same property the whole slice
  rests on, gated explicitly.

`qa/serve-real-index.sh` grows to 125 checks (17 of them ranges, plus
the index-vs-scan-vs-engine equivalence over a range, a range with NULLs
below it, and an empty one). 48 gates and 369 unit tests confirm nothing
moved.

## 2026-07-31 — W1: the first index-driven retrieval

Programme W begins. Every query here was a full scan; a converted
optimizer chose access paths that nothing executed. Both of those are
now less true.

### Converted
- **`btr::lookup_key`** — the retrieval half of `BTR_lookup`: descend to
  a key, collect the record numbers of the entries that equal it,
  following the sibling chain while duplicates continue. `ods` could
  walk a whole leaf level before this; it can now find a key.
- **The server asks `fire-crab-opt` for the access path.**
  `crates/wire/Cargo.toml` depends on it for the first time, and
  `plan_query` — the same converted cost model whose PLAN output is
  gated against the live engine — decides. When it answers NATURAL, this
  scans, whatever the predicate looks like.
- **`RowSource::IndexScan`**, a leaf beside `TableScan`. The tree above
  it is identical either way: the same `Filter`, the same `Sort`. An
  index narrows what is READ and never what is ANSWERED, which is what
  makes "the answers do not move" a property of the shape.
- The choice is made at PREPARE and carried on `Plan::Project`, which is
  where the engine makes it too.

### Fixed
- **Re-inserting a deleted key was refused**, against an engine that
  accepts it. Uniqueness was read from the index ENTRIES, and entries
  outlive their records — an UPDATE adds the new key and leaves the old,
  a DELETE removes nothing. The conflicting records are fetched and
  their keys recomputed now; only a live record that still carries the
  key is a duplicate. The cheap entry-level check still runs first and
  only its REJECTION is re-examined, so a duplicate this cannot disprove
  is still a duplicate.

### Guarded
- The mechanics are deliberately narrow — single-segment integer indexes
  at scale 0, against an integer literal — because a key this cannot
  build byte-exactly is not a refusal but a **missed row**, the one
  failure the predicate above cannot catch. Scaled numerics, text (a
  collation makes the key a collation key), compound prefixes, ranges,
  `IS NULL`, `OR` and parameters all scan.

New `qa/serve-real-index.sh` (90 checks) is gated twice: the answers
against the engine, and **the access path itself**, read from the
server's own log — because "wired in but never used" passes every
behaviour gate. It asserts an index for the shapes that have one and a
scan for the shapes that do not, runs a second server with the index
path switched off (`FC_NO_INDEX`) to prove the coverage checks can fail,
and interleaves DML so a stale entry has to be survived rather than
assumed away. 45 gates and 368 unit tests confirm nothing moved.

## 2026-07-31 — R7: the textual rewriting is gone

The end of Programme R. A view was answered by **rewriting the query
against its base table**; it is a **row source** now, like everything
else the tree reaches.

### Converted
- **A VIEW is planned, not expanded.** Its stored SELECT is planned on
  its own; the outer query resolves against that plan's DESCRIBE; its
  declared column names are laid over the body's, positionally. In a
  join it is a SIDE, which is R5a serving a second caller.
- **~870 lines deleted**: `expand_view`, `expand_view_join`,
  `qualify_idents`, `replace_qualified_col`, `mentions_bare`,
  `replace_table_ref`, `replace_idents` — and with them the laws they
  implemented by hand. The view's own WHERE going into a join step's ON
  when the side can be NULL-padded, and into the outer WHERE when it
  cannot, was an emulation of *the filter sits inside the inner plan,
  below the padding*. The tree gets that by construction.
- **The derived-table planner and the CTE planner became ONE
  function** (`plan_over_source`): a query over a bound name, whose
  source is either materialised rows or an inner plan. R6's recursive
  CTE, R4's derived table and R7's view all enter through it.
- **Three shapes the rewriting could not express now answer**: a view
  whose own body JOINs (there was no single table to rewrite to), a view
  under a RIGHT or FULL join, and a bare renamed column in a join.
- **GROUP BY over a derived table** — a refusal R4 recorded — answers:
  the fold above a materialised base is what a grouped join with no
  parts already is.
- **A derived table may name its own columns**: `(SELECT ...) X (A, B)`,
  probed against the engine. That is also how a renaming CTE keeps its
  names now, instead of the rewriting refusing it.
- Every CTE is materialised as a derived table; the INLINING pass is
  gone. A chain of CTEs is spliced into the next body in declaration
  order, so each inner query names only real relations.

### Fixed
- **`qa/serve-real-alias.sh` could not pass.** Its second-phase liveness
  check tested `$srv` — the first server's pid, cleared two lines
  earlier — so the gate exited 1 before phase 2 ever ran. Twelve checks
  had never executed. The mirror of a gate that cannot fail is a gate
  that cannot pass, and both report something untrue.
- **`ident_ok` accepts `3`**, so a derived table's column list would have
  taken a numeric literal as a column name. An unquoted identifier starts
  with a LETTER; a delimited one may be anything, and the callers that
  have already stripped the quotes cannot tell the two apart. New
  `bare_ident_ok` for the unquoted case. (The central fix breaks `"3"`,
  which the engine accepts — the trap is worth stating rather than
  papering over.)

44 gates and 366 unit tests are the safety net; four gates promoted
refusals to comparisons.

## 2026-07-31 — R6: WITH RECURSIVE, a fixpoint over the tree

The capability the whole row-source programme was built toward: the one
CTE shape that **cannot** be answered by rewriting text, because the name
it must resolve is its own.

### Converted
- **`WITH RECURSIVE` evaluates as a FIXPOINT.** The seed runs once; the
  recursive branch is then evaluated against the last level's rows until
  a round produces nothing; the accumulated rows are the CTE. The loop is
  a dozen lines — R5a is what made it expressible.
- **The hierarchy walk goes to the ORDINARY join planner.** `FROM ORG O
  JOIN C ON O.PARENT = C.ID` binds `C` to the rows in hand as a join
  side (`RowSource::Rows`), and nothing else about the join changes: not
  the ON, not the outer padding, not the qualifiers, not a grouping above
  it. The same binding serves the final query, so the CTE joined to a
  real table — and to *itself* — needed nothing of their own.
- **Aggregating the accumulated rows reuses the grouped join.**
  `SELECT COUNT(*) FROM C` is a fold over a materialised base, which is a
  `Plan::JoinGroup` with no parts; GROUP BY, HAVING and every aggregate
  arrived together.
- **A CTE may name its own columns** — `WITH RECURSIVE C(X, Y) AS ...` —
  where the seed supplies only the values.
- **`Plan::Scalar` is a row source** in `branch_rows`: a lone aggregate
  plans to a scalar, and `SELECT MIN(ID) FROM T` is an ordinary seed.
- `WITH RECURSIVE` on a body that never names itself is an **ordinary
  CTE** and takes the ordinary path — the keyword is a declaration, not a
  fact.

### Guarded
- **Two self-references answered.** `FROM C C1 JOIN C C2` is a fixpoint
  over a product; the engine rejects it, and binding both sides to the
  same rows produced a plausible answer instead. Now counted: exactly one
  reference in the recursive branch, which is the engine's rule.
- **`ORDER BY` inside a branch answered.** A union branch carries no sort
  of its own; the engine rejects it and this sorted the branch.
- Non-termination is bounded at **1024 levels**, the engine's own limit,
  so a runaway fixpoint raises rather than hangs.

Both wrong answers were found by PROBING, not by reasoning — each looked
entirely reasonable. The new gate therefore asserts the refusal *and*
asserts that the engine rejects the same statement, so it cannot drift
into enforcing a refusal the engine does not share.

New `qa/serve-real-recursive.sh` (43 checks). `qa/serve-real-cte.sh`
grows to 35 with its `WITH RECURSIVE` refusal promoted to a comparison.
23 planner gates and 365 unit tests confirm nothing moved.

## 2026-07-31 — R5a: a derived table as a side of a join

The prerequisite R6 turned out to need, and the refusal both R4 and R5
had recorded.

### Converted
- **A join side may now be a DERIVED TABLE.** `JoinSide`, `JoinPart` and
  `Plan::Join` carried a relation id and its formats; they carry a **row
  source** now, so a side is either a scan or an inner plan. On the left,
  on the right, on both, under an outer join, with the join grouped above
  it.
- **The execution half needed nothing.** `RowSource::NestedLoopJoin`
  already took a `RowSource` per side and never cared where the rows came
  from — that was R3's shape paying for itself. The work was all in
  planning: a derived side's columns and descriptors come from the inner
  plan's DESCRIBE rather than from a relation.
- **A materialised CTE can be a join side**, which was R5's stated
  refusal: the CTE's name is spliced in that position like any other,
  with the splices applied in descending offset order so an earlier one
  cannot move a later one.
- New `RowSource::PlanRows` — an inner plan as a leaf, evaluated when the
  tree is pulled rather than when it is built, so a plan is still a plan
  at prepare time.

### Fixed
- **`FROM (SELECT A, B FROM T) X JOIN ...` was read as a COMMA JOIN
  LIST.** `parse_from` tested `from_s.contains(',')` — and a derived
  table's own select list has commas in it. The depth-aware split was
  already there and already used two lines later; only the TEST was
  naive. It is the third clause-splitting bug this programme has found in
  the same shape: a keyword or separator inside a nested query is not
  this query's.
- `parse_table_ref` and the JOIN scan are paren-aware for the same
  reason.

`qa/serve-real-derived.sh` grows to 41 checks and `qa/serve-real-cte.sh`
to 35, with the CTE refusal promoted to three comparisons. 13 join and
subquery gates plus 363 unit tests confirm nothing moved.

## 2026-07-31 — R5: the materialised CTE

### Converted
- **A CTE body the inlining cannot rewrite is MATERIALISED** — because a
  CTE whose body cannot be inlined **is a derived table by another
  name**. `FROM C` becomes `FROM (<body>) C`, and R4's machinery plans it
  properly: inner query planned on its own, columns from its describe,
  rows as a leaf.
- So a CTE body that **GROUPS**, **stars**, or **JOINS** now answers.
  Those three were refusals one increment ago, and the fix is a rewrite
  of one FROM item — because the hard part was already built.
- **A grouped PLAN became a row source.** It could not be one before the
  fold was a node: materialising a grouped query meant repeating
  scan-filter-aggregate-sort by hand, so nothing did, and a grouped CTE
  or derived table had nowhere to get its rows. `branch_rows` now builds
  the same `TableScan → Filter → Aggregate → Sort` the emit path does.

### Guarded
- A CTE with an explicit **renaming** column list AND an unexpandable
  body refuses: a derived table carries the body's own names, so
  answering under the renamed ones would be wrong. The list is detected
  as explicit by DIFFERING from what the body itself names, which is the
  only signal available at that point.
- A materialised CTE as one **side of a join** still refuses — that needs
  derived tables in joins, a later slice, and it must keep refusing
  rather than half-work.

**The bug worth recording**: the rewrite spliced the body in by searching
for the CTE's name with `cur.find(table_s)` — and for a CTE named `C`
that found the **C inside `SELECT`**, producing `SELE(SELECT ...) CT
COUNT(*)`. The position has to come from the slice itself
(`table_s.as_ptr() - cur.as_ptr()`), since `split_query` returns
subslices of the text. A one-letter identifier is not an unusual name for
a CTE, and a text search for one is never safe.

`qa/serve-real-cte.sh` grows from 29 checks to 33; three of its refusals
become comparisons. 17 gates and 363 unit tests confirm nothing moved.

## 2026-07-31 — R4: derived tables

**The first capability the row-source tree unlocks**, and the reason it
could not be reached before is worth stating: every earlier "query over a
query" here worked by SUBSTITUTING A NAME. A view has a catalog entry; a
CTE has one written in the statement. Both could be expanded into the
FROM and re-planned. **A derived table has neither** — its columns exist
only because the inner query ANNOUNCES them, and its rows exist only
because something RAN it.

### Converted
- **`SELECT ... FROM (SELECT ...) X`**, with the outer projection, WHERE
  and ORDER BY resolved against a synthetic view built from the inner
  plan's **describe** — the same move the join makes with its combined
  row and the group makes with its folded one. The describe is the right
  source: if the outer query and the CLIENT disagree about a column's
  type, one of them is wrong.
- The inner plan's rows become a materialised leaf, with the outer WHERE
  and ORDER BY as nodes above it: `Rows → Filter → Sort`.
- Renamed and computed inner columns work, because they are exactly what
  an announcement is for; so do nested derived tables, FIRST/SKIP/
  DISTINCT above one, and a derived table as a row source for
  `INSERT ... SELECT`.

### Fixed
- **The clause splitter was not paren-aware.** It found the first
  `WHERE`/`GROUP BY`/`HAVING`/`ORDER BY` keyword ANYWHERE in the text, and
  a derived table puts one inside parentheses — so the outer statement
  was torn in half at the inner query's WHERE. `FROM` had been found at
  paren depth 0 since `SUBSTRING(S FROM 2)` needed it; now every clause
  keyword is. That change touches EVERY statement, which is why the new
  gate ends with subquery, grouped and `SUBSTRING` checks that have
  nothing to do with derived tables.

### Guarded
- A column the inner query did not project refuses rather than answering
  NULL; `GROUP BY` over a derived table refuses (the fold has to run
  above the leaf — a later slice); and a derived table with no alias
  refuses, because SQL requires the name.

`qa/serve-real-derived.sh` is new, 32 checks. 38 behaviour gates and 363
unit tests confirm nothing else moved.

## 2026-07-31 — R3: NestedLoopJoin is a node

### Converted
- **`RowSource::NestedLoopJoin`** — every left row against every right
  row, kept when the ON answers TRUE, with the KIND deciding what
  happens to a row that finds no partner. `join_rows` no longer folds:
  it **builds a left-deep tree** and pulls it.
- **Left-deep is the point.** `A JOIN B ... JOIN C ...` is `(A ⋈ B) ⋈ C`,
  so the second ON may name A or B and each step's kind applies to
  everything accumulated so far. The fold expressed that by carrying an
  accumulated width; the tree makes it **true by construction**, and the
  width is just where the right side's fields begin.
- **The WHERE is a `Filter` above the whole join, not inside a step** —
  a predicate pushed into a step would see a row before its outer
  padding existed. That was already true and is now structural.
- `TableScan` gained the stream's record **width**: a join side's rows
  are padded so the combined row's field offsets are the same for every
  row, matched or padded. The single-relation scans pass `None`.

The node's unit test decides the ON with a constant rather than
resolving one, because what has no analogue elsewhere is the KIND: with
a false ON an INNER join drops the row and a LEFT keeps it **padded to
the combined width** — which is the check that gives the width field a
reason to exist.

11 join gates green, 363 unit tests, no behaviour change.

## 2026-07-31 — R2: Aggregate is a node

### Converted
- **`RowSource::Aggregate`** — the engine's aggregated stream as a tree
  node: `input` folded into one row per distinct key, with HAVING
  filtering the FOLDED rows rather than the input ones. A query with no
  GROUP BY is the single global group, which is the same node with no
  keys.
- `group_output` now *builds* `TableScan → Filter → Aggregate` rather
  than spelling those three out, and both grouped emit paths build the
  full `… → Sort` above it. **The fold itself (`group_rows`) has exactly
  one caller now — the node.** Before this it had three.
- The grouped JOIN path composes the same nodes over a materialised
  leaf: `Rows(joined) → Aggregate → Sort`. That is the first place the
  tree is seen STACKING rather than replacing a single loop, and it is
  why the `Rows` leaf earned its place in R1.

**Where Sort sits is a claim, not a detail.** It goes ABOVE the
Aggregate, because a grouped query's ORDER BY keys are OUTPUT indexes
and the folded rows are aligned with `gitems`/`cols` — while a plain
projection's ORDER BY indexes the RECORD's fields, so there the Sort
goes BELOW the projection. Both facts were already true and each was
explained where it happened; the tree makes them structural.

No behaviour change, again the whole claim: 20 grouping-and-aggregate
gates and 363 unit tests, with the node's own unit test now folding
`Rows → Aggregate → Sort` over a fixture whose two keys have different
row counts.

## 2026-07-31 — R1: the row-source tree exists

The first increment of a PROGRAMME rather than a feature — see the new
[docs/roadmap.md](docs/roadmap.md), which says plainly where the project
stands: nine subsystems are converted, and **five of them
(`opt`, `cch`, `lck`, `evt`, `pio`) are not linked by the server at
all**. The optimizer picks access paths nothing executes; the lock
manager decodes a table it never enqueues into; every query is answered
by a full scan. Alongside that, the SQL layer answers views, CTEs and
constant subqueries by **rewriting SQL text**, where the engine builds a
tree of record sources.

### Converted
- **`RowSource`** — the engine's execution shape (`RecordSource`/rsb in
  `src/jrd/`) as a real tree: `TableScan`, `Filter`, `Sort`, and a
  materialised `Rows` leaf. The node set is deliberately the engine's,
  not a convenient one.
- The two places that hand-rolled scan-filter-sort — the ordinary fetch
  and `branch_rows` — now build a tree and pull it. **No behaviour
  change: that is the whole claim**, and 38 gates plus 363 unit tests are
  the proof.
- The sort stays INSIDE the tree, below the projection, because ORDER BY
  indexes the record's fields rather than the projection's. Both call
  sites had that right and each said so in its own words; now the tree
  says it once.

What is deliberately NOT here, named so the shape is not mistaken for
finished: `Aggregate`, `NestedLoopJoin`, `Union`, and an `IndexScan`
leaf — the last being what makes `fire-crab-opt`'s choices executable
instead of advisory.

The `Rows` leaf is not decoration: a derived table, a materialised CTE
and a recursive one all stand on it, and it is what lets the tree be
unit-tested without a database behind it — which is how the sort's
"orders by the key, not by the row order" check is written over a
fixture whose two fields disagree on every pair.

## 2026-07-31 — a `?` on the left of a comparison

### Converted
- **`WHERE ? < SALARY`.** A parameter bound on the LEFT of a comparison
  refused; only `SALARY > ?` worked. The engine describes the parameter
  from the OTHER side whichever way round it is written, so the leaf is
  now read from that side too: the sides SWAP and **the operator
  MIRRORS**.
- The mirroring is the whole point. Moving the operator instead of
  mirroring it — reading `? < S` as `S < ?` — answers a different set of
  rows and does it quietly, so the gate checks every ordering operator in
  both spellings, over a fixture where the two answers DIFFER.
- **A `?` is POSITIONAL**: its number is its place in the TEXT, not its
  place in the rewritten leaf. The slot is registered before the right
  side is parsed, so `WHERE ? < DP AND DP < ?` binds the client's two
  values in the order they were written.

`qa/serve-real-typedparams.sh` grows from 26 checks to 39, including a
left-side parameter beside a right-side one, two left-side ones, a text
column, and one in a DML WHERE with the table compared afterwards.

Probed and NOT converted, so it is not mistaken for covered: a `?` inside
an arithmetic operand (`WHERE SALARY > ? + 100`) and inside a CASE
condition still refuse — the expression parser has no parameter counter
to register a slot with, which is a different change from this one. A
lone `?` in a select list errors on BOTH servers, so that is agreement
rather than a gap.

## 2026-07-31 — one statement of "which side is which"

### Converted
- **A correlated `EXISTS` whose INNER table is aliased** — the refusal
  the previous increment named. `SELECT COUNT(*) FROM EMP E WHERE EXISTS
  (SELECT 1 FROM DEPT D WHERE D.ID = E.DEPT_ID)` is how the shape is
  normally written, and it refused while the SAME correlation worked
  through `IN`, through a scalar comparison and in the select list.

**The cause is worth more than the fix.** The EXISTS arm recovers the
outer column with a helper that carried its **own copy** of the
"which side of this equality is the inner one" rule — and that copy
compared a qualifier against the inner table's NAME only, never its
alias. The rule had been written three times: once in `eval_subquery`,
once in that helper, and once (extracted two increments ago) in
`split_correlation`. Two of the three learned about aliases; the third
did not, and it was the one that failed last.

The helper is now four lines that call `split_correlation`. A rule
stated twice is a rule that drifts; a rule stated three times drifts
twice, and the copies fail at different times, which is what makes the
symptom look like a different bug each time.

### Fixed
- `qa/gate-selfcheck.sh`'s squatter check conflated "the gate failed for
  the RIGHT reason" with "the gate failed" — a transient scratch-database
  failure inside the squatted gate read as the guard not firing. It now
  retries the setup once and reports the two cases differently.

`qa/serve-real-subqalias.sh` grows from 29 checks to 32; its two
refusals become comparisons, including the negated form and the shape
with an inner residual beside the correlation.

## 2026-07-31 — subqueries whose tables carry aliases

### Fixed
- **A rewrite reached into a nested query's SCOPE.** The pass that
  strips a table's qualifiers rewrote the WHOLE statement, including the
  text inside a subquery — and `(SELECT 1 FROM DEPT D WHERE D.ID =
  EMP.DEPT_ID)` names the OUTER table there on purpose. Stripping that
  qualifier left a bare `DEPT_ID`, which the inner table does not have
  (and in other shapes DOES have, meaning something else). A nested query
  is a different scope; the rewrite now copies such a span verbatim.
- **A subquery's own clauses may qualify by the INNER table's name or
  alias** (`SELECT D.ID FROM DEPT D WHERE D.ID > 1`) and its resolver
  looked those up unqualified. They come off AFTER the correlation split,
  which needs them to tell the two sides apart — an ordering the code now
  states, because reversing it silently changes which column the
  correlation names.
- Together these fix `IN`, `NOT IN`, a scalar subquery on the right of a
  comparison, and a subquery in the select list, in every combination of
  aliased and unaliased tables. That is how most people write them.

- **`NOT EXISTS` dropped the row whose key is NULL.** This one is a wrong
  answer, found by the new gate and PRE-EXISTING — unrelated to aliases,
  which is why both spellings failed. `NOT EXISTS` is a **two-valued**
  test on rows ("no inner row matches"), while the `NOT IN` it rewrites
  to is three-valued and answers UNKNOWN for a NULL left side. An outer
  key that is NULL matches nothing and therefore SATISFIES `NOT EXISTS`;
  fire-crab answered 0 where the engine answers 1. The rewrite now emits
  `(<key> IS NULL OR <key> NOT IN (...))`.
  - The code already handled the mirror case — inner NULLs are filtered
    out of the list — so half of the classic NOT IN / NOT EXISTS
    divergence was closed and the other half was not. A literal
    `NOT IN (SELECT ...)` still poisons on NULL, correctly, and the gate
    checks that too.

### Guarded
- A correlated `EXISTS` whose INNER table is aliased still refuses: the
  correlation split reads the alias, but something later in that one path
  resolves against the inner table's own name. It refuses rather than
  answering, the same correlation works through `IN`, through a scalar
  comparison and in the select list, and the gate names it as the next
  slice rather than leaving it to be rediscovered.

`qa/serve-real-subqalias.sh` is new, 29 checks, each shape run in its
unaliased spelling too — the aliases are the variable under test, so
everything else has to be identical.

## 2026-07-31 — the declared width of a numeric function

### Fixed
- **The engine announces a width PER FUNCTION, not BIGINT for every
  integer result.** fire-crab announced BIGINT throughout, so isql laid
  out a 20-wide column where the engine lays out 6. Probed with
  `SET SQLDA_DISPLAY ON`:
  - `SIGN` is **SHORT**, whatever its argument.
  - `CHAR_LENGTH`, `OCTET_LENGTH`, `POSITION` are **LONG**, always.
  - `MOD` keeps the **first operand's** own width.
  - `ABS` is **one step wider** than its source (SMALLINT→INTEGER,
    INTEGER→BIGINT).

### Corrected
- **The "standing deviation" the previous increment recorded was not
  one.** That gate softened a numeric check and blamed fire-crab's
  integer arithmetic for announcing BIGINT where the engine announces
  INTEGER. Probing it directly says otherwise: `ID + 1`, `S + S`,
  `ID * 2` and `ID + BG` all announce **INT64** on the engine too. The
  widening fire-crab does for arithmetic is exactly the engine's; the
  divergence was only ever in the FUNCTIONS. The softened check is
  restored in full.

`qa/serve-real-funcwidth.sh` grows from 32 checks to 48 and its fixture
gains SMALLINT and BIGINT columns, so a function's declared width can be
varied by its source.

**A note on how nearly this shipped unverified.** The new unit test did
not compile — `Wire` derived neither `Debug` nor `PartialEq`, which
`assert_eq!` needs — and `cargo build --release` still succeeded, because
the test module is `cfg(test)`. The greps that summarise "N tests passed"
matched nothing and printed an empty count, which reads like a pass at a
glance. This is the same silent-skip shape the playbook already records
for gates, in the unit-test path: a summary that can be EMPTY as well as
ZERO needs to distinguish the two.

## 2026-07-31 — the width of a text FUNCTION's result

### Fixed
- **A text function's result has a derived width, and fire-crab declared
  the catch-all 32765 for all of them.** The values agreed, so no driver
  twin could see it — but isql lays its columns out FROM THE DESCRIBE, so
  `SELECT UPPER(V) FROM T` printed a **32765-wide column** where the
  engine prints a 6-wide one, in the engine's own client.
- The rules, each probed with `SET SQLDA_DISPLAY ON`:
  - `UPPER`/`LOWER` keep the argument's FORM and width — so
    `UPPER(<CHAR(6)>)` is CHAR(6) and pads.
  - `TRIM` is VARYING at the argument's width.
  - `LEFT`/`RIGHT`/`REVERSE` take the **source's** width, not the count:
    `LEFT(V, 3)` over a VARCHAR(6) is VARYING(6).
  - `SUBSTRING` takes its literal FOR length, or the source's width when
    there is no FOR.
  - `LPAD`/`RPAD` take their pad length.
  - `a || b` is VARYING at the **sum** of the two widths.
- `REPLACE` is deliberately left unsized: its bound is some function of
  the search and replacement lengths, and one probe is not a law. It
  keeps the catch-all declaration and the gate says so.

`qa/serve-real-funcwidth.sh` is new, 32 checks, and it is the first gate
here to compare **isql's rendered output verbatim** — header and
separator included, because those lines ARE the width. A declared width
is not a value, so the usual driver twin cannot see it; the engine's own
tool can.

It also names a standing deviation rather than hiding it: fire-crab
computes integer arithmetic at full i64 and announces BIGINT where the
engine announces INTEGER, so an arithmetic column's isql layout differs
even though every value matches. That predates this increment, and the
gate's numeric check is a plain column with a comment explaining why.

## 2026-07-31 — the width and form of a text result

### Fixed
- **A conditional's text result is CHAR of its WIDEST branch, and is
  PADDED to it.** `CASE WHEN ... THEN 'other' ELSE 'isnull' END` answers
  `'other '`; fire-crab announced VARCHAR(32765) for every text
  expression and padded nothing, so it answered `'other'`. A wrong VALUE,
  not just a wrong describe. The previous increment found this and said
  so rather than encoding around it; this is the fix.
- The rules, probed with `SET SQLDA_DISPLAY ON`: a LITERAL is `CHAR(n)`;
  a conditional's WIDTH is the maximum over its branches; its FORM is
  VARYING if ANY branch is varying, else CHAR — and only a CHAR result
  pads. `COALESCE(NAME, 'zzzzzzzzzz')` is VARYING(10);
  `COALESCE('ab', 'cdef')` is CHAR(4).
- **The padding applies wherever the value is used, not only in a select
  list**: `CASE WHEN 1=1 THEN 'ab' ELSE 'abcdef' END || 'X'` answers
  `'ab    X'`. So it is applied where the node is RESOLVED, and the
  padded value then flows into concatenations, comparisons and sort keys
  by itself. The gate found that — the first attempt padded only the
  top-level projection.
- It is applied by wrapping in the CAST that already implements padding
  (`CAST(x AS CHAR(n))`), rather than by a second implementation of the
  same law.

**Three unit tests had encoded the old, unpadded values** —
`CASE ... 'pos'/'neg'/'zero'` asserting `"neg"`, `IIF(..., 'long',
'short')` asserting `"long"`. They were the bug, written down and
protected. Each is now the engine's own answer, with a note saying why.

`qa/serve-real-textwidth2.sh` is new, 30 checks, every one over branches
of DIFFERENT widths so the padding is visible in the string itself. The
shapes this driver cannot decode from the engine (a CHAR column, several
text columns in one row) are compared against isql instead.

## 2026-07-31 — DECODE, and EXISTS as a value

### Converted
- **`DECODE(<subject>, <search>, <result>, ..., [<default>])`** — it IS a
  simple CASE (the engine compiles it to the same node), so it desugars
  to the searched form the parser already builds, one `=` comparison per
  pair. An ODD number of arguments after the subject ends with a
  DEFAULT; an even number has none, and no match answers NULL.
- **`EXISTS(SELECT ...)` as a select-list value**, folded to TRUE or
  FALSE at prepare through the same subquery lifting the select list
  already uses — it asks only whether a row survives.

**The law worth probing**, because it is the one a converter inherits
wrongly: **Firebird's DECODE does not match a NULL subject to a NULL
search value.** Oracle's does. Here the comparison is `=` and `NULL =
NULL` is UNKNOWN, so a NULL subject matches nothing and takes the
default — which the simple-CASE desugar gives for free, and which a
desugar written to Oracle's semantics would have got wrong.

**The other law is about names, not values**: DECODE compiles to a CASE
and is still described as **DECODE**, while a simple CASE is described as
CASE. The gate puts both in one select list, which is the only place the
difference shows — and the naming applies only when the whole item is the
call, since `DECODE(...) + 1` is an ADD like any other expression.

### Found, not fixed
- **A conditional's TEXT result takes the width of its WIDEST branch and
  is padded to it.** `CASE WHEN ... THEN 'other' ELSE 'isnull' END`
  describes as `CHAR(6)` (sqltype 452, len 6 — confirmed with
  `SET SQLDA_DISPLAY`) and answers `'other '`; fire-crab announces a
  VARCHAR and does not pad. This is **pre-existing** and belongs to plain
  CASE as much as to DECODE — both differ identically — so the new gate
  uses branches of EQUAL width and says why, rather than quietly encoding
  a known-wrong expectation. It is the next slice.

### Guarded
- DECODE inside a WHERE refuses: the predicate tokenizer spans a CASE by
  its balancing END and has no rule for a DECODE call, so the desugar the
  select list gets never reaches it. Named rather than left unexplained.

`qa/serve-real-decode.sh` is new, 29 checks.

## 2026-07-31 — WITH: a view that lives in the statement

### Converted
- **Common table expressions** — `WITH C AS (SELECT ...) SELECT ... FROM
  C`. A CTE is a VIEW that lives in the STATEMENT rather than the
  catalog: the same source text, the same column names, the same
  substitution into the FROM. So it is not a new mechanism — it is the
  view expansion with a different place to look the name up, and
  everything that expansion learned over several increments arrives with
  it at once: an alias on the FROM item, RENAMED columns, the CTE's own
  WHERE ANDed into the outer one, and a CTE as a side of a JOIN.
- Two things are specific to CTEs and are parsed here: the **column
  list** (`WITH C (A, B) AS ...`) renames positionally, which is what a
  view does through `RDB$RELATION_FIELDS` but written very differently;
  and a CTE **shadows** a table of the same name for its statement.
- `FIRST`, `SKIP` and `DISTINCT` sit BETWEEN `SELECT` and the select
  list, so the expansion cannot read the projection past them. They come
  off before the rewrite and go back on after, in the engine's own order.

### Guarded
- **A CTE name left in the FROM refuses.** If a CTE's body is one the
  view expansion cannot rewrite (a GROUP BY inside, a `SELECT *`, a join),
  its name stays in the FROM — where it names no relation at all, so
  falling through would reach the fixed-answer fallback and reply 4242 to
  a query over real tables. `WITH RECURSIVE` refuses too: it is a
  fixpoint, not a substitution.

`qa/serve-real-cte.sh` is new, 29 checks. Each has a view-shaped twin
that already passed — which is the point of the framing, and the reason
this cost one function rather than a subsystem.

## 2026-07-31 — a correlated subquery in the select list

### Converted
- **`SELECT D.ID, (SELECT COUNT(*) FROM EMP E WHERE E.DEPT_ID = D.ID)
  FROM DEPT D`** — the refusal the previous increment recorded. A
  correlated subquery has no single value to fold into the text: it has
  one per outer row. So it is not folded, it is **precomputed as a
  LOOKUP TABLE** — the inner table is scanned once at prepare, its rows
  bucketed by the correlation column, each bucket folded into the one
  value that key answers, and each outer row then looks its own key up.
  A correlated aggregate IS a group keyed by the correlation column, so
  the fold is the same `compute_group` a GROUP BY runs.
- Covered: COUNT/MIN/MAX/SUM/AVG and a bare column; the inner table by
  name or alias; the equality either way round; a residual inner filter
  beside the correlation; several correlated items in one select list;
  an outer WHERE, an alias, and ORDER BY over the looked-up column.

**The law this turns on**: a key with NO matching inner rows is **not
always NULL**. `COUNT` answers 0 there and every other function answers
NULL — and both appear in the SAME ROW of one query, which is how the
fixture pins it: department 9 has no employees and answers `0` and
`<null>` side by side. A lookup defaulting to NULL is right for three of
the four functions and wrong for the one people use most.

### Fixed
- **The inner table's ALIAS is its qualifier.** `FROM EMP E ... WHERE
  E.DEPT_ID = D.ID` correlates through `E`, and the correlation split
  compared only the table NAME — so it found no correlation at all and
  every aliased correlated subquery refused, which is nearly all of them
  as people write them. This also widens the correlated EXISTS/IN path,
  which shares the split.
- **`SUM(E.SALARY)` parses as an EXPRESSION target**, not a column one —
  the dot stops it looking like an identifier — so the qualified
  spelling took a different path from `SUM(SALARY)` and refused while the
  bare one worked.

### Guarded
- A **non-equality** correlation (`WHERE E.SALARY > D.BUDGET`) refuses: a
  keyed table cannot express it, and the engine answers it by re-running
  the subquery per row. So does a GROUP BY inside the subquery.

`qa/serve-real-corrsubq.sh` is new, 27 checks. The two correlated
refusals `qa/serve-real-selectsubq.sh` recorded one increment ago are
promoted there from refusals to comparisons.

## 2026-07-31 — a subquery in the select list

### Converted
- **`SELECT ID, (SELECT COUNT(*) FROM D) FROM T`.** The WHERE clause has
  taken subqueries for many increments — lifted out of the text,
  evaluated, folded back in as ordinary tokens. The select list could not
  hold one at all. The conversion reuses that lifting: a subquery naming
  no outer column is a CONSTANT for the whole statement, so it is
  evaluated once and folded back into the query TEXT as the literal it
  computed, and the statement re-planned. Every select-list shape then
  works over it for free — an alias, arithmetic around it, a CASE, a
  CAST, COALESCE, a grouped query, ORDER BY, FIRST.
- Three laws, probed first: **no rows answers NULL**; **more than one row
  raises** "multiple rows in singleton select" (SQLSTATE 21000, the
  engine's own message, byte for byte); and the output column is named by
  the **subquery's own select item** — `(SELECT COUNT(*) ...)` describes
  as COUNT, `(SELECT ID ...)` as ID — not by the literal it folded to.

### Fixed
- **`SELECT 3 FROM T` refused.** An unquoted SQL identifier cannot start
  with a digit, but `ident_ok` accepted `"3"`, so a numeric literal in
  the select list was read as a COLUMN NAMED 3 and never found. `SELECT
  NULL` and `SELECT 'x'` worked, which is exactly what kept it hidden for
  so long — and a folded subquery lands precisely there, so the fold
  could not work until this did.
- **`SELECT -3` described as blank**; the engine names a negated LITERAL
  `CONSTANT` and only a negated column blank (probed). 

### Guarded
- A **correlated** subquery in the select list refuses. Its value differs
  per outer row, so folding it once for the statement would put one row's
  answer in every row — a wrong answer where a refusal is honest.

`qa/serve-real-selectsubq.sh` is new, 34 checks, comparing whole JSON
objects because half this increment is a naming law. The text-column case
is compared against isql rather than the twin: node-firebird cannot
decode the ENGINE's own answer for it.

## 2026-07-31 — an aggregate inside an expression

### Converted
- **`SUM(A) + 1`, `MAX(A) - MIN(A)`, `COUNT(*) * 2`, `CAST(SUM(A) AS
  VARCHAR(10))`, `CASE WHEN COUNT(*) > 2 THEN ...`.** The select list
  could hold an aggregate or an expression but never one INSIDE the
  other: an aggregate was a select-list ITEM while an expression is a
  TREE, and the tree had no leaf for a fold. Every such shape refused.
- The conversion is one idea: **an aggregate is a leaf with no value for
  a ROW, only for a GROUP.** Each one becomes a SLOT of the group row,
  and the surrounding expression is then an ordinary expression over that
  row — the same trick the join uses to run the ordinary expression
  resolver over a combined row. With no GROUP BY the query is the single
  global group, which is what makes `SELECT SUM(A) + 1 FROM T` one row.
- Two aggregates in one expression need two slots, and the second is a
  HIDDEN one appended past the output columns, so the group row is wider
  than the select list. A grouped KEY inside the expression
  (`DEPT_ID + SUM(SALARY)`) gets a slot too, though no output column
  selects it.

### Fixed
- **`ORDER BY` a COMPUTED output column** — by alias or by ordinal — used
  to refuse. A computed column has no field of its own to sort by, so its
  `field_id` is a placeholder and sorting by it would be wrong; the
  refusal was right *while nothing evaluated expression sort keys*, and
  wrong the moment the previous increment made `sort_rows` live. The key
  is now the column's OWN expression, on all three paths.
- A grouped `ORDER BY` reached its keys by pairing output columns with
  group-row slots, which cannot see a slot past the last output column —
  exactly the hidden slots this increment introduces. It indexes the
  group row directly now.

### Guarded
- `COUNT(DISTINCT c)` and an EXPRESSION argument (`SUM(A + 1)`) inside a
  folded aggregate refuse: their result type is not derived here, and a
  guessed type decodes as the wrong number rather than failing.

`qa/serve-real-aggexpr2.sh` is new, 45 checks. Its department 2 has one
employee, so `MAX - MIN` over it is 0 — the value a fold reading the
wrong slot is least likely to produce by accident — and its salaries do
not divide evenly by the row count, so `SUM/COUNT` shows the dialect-3
truncation (650/4 is 162, not 163).

**The bug worth naming**: a synthetic descriptor built for an aggregate's
slot defaulted its `offset` to 0, and `is_computed_fid` reads
`offset == 0 && length != 0` as "this is a COMPUTED column" — so every
expression naming that slot refused. It was invisible for MIN and MAX,
which clone the SOURCE column's descriptor and inherit its real offset,
and failed for SUM, AVG and COUNT, which build a fresh one. A field whose
zero value means something else is a field you cannot default.

## 2026-07-31 — the rest of the SELECT, over a join

### Converted
- **EXPRESSIONS in a join's select list.** The join had projections, a
  WHERE, ON predicates, chains, GROUP BY and aggregates — and a select
  list that took BARE COLUMNS AND NOTHING ELSE. `SELECT E.SALARY + 1
  FROM ... JOIN ...` refused, and so did every CASE, CAST, function,
  COALESCE, IIF and condition-as-value. The combined view (a join's rows
  seen as one synthetic relation) already existed for the ON resolver, so
  the ordinary `build_expr_col` runs over it unchanged.
- **`DISTINCT`, `FIRST`, `SKIP` and `ROWS` over a join**, including over
  a grouped join and a join through a view. `branch_rows` is what
  materialises rows for those wrappers and it knew Project, Union and
  ProcRows; teaching it Join and JoinGroup gave `INSERT ... SELECT` and
  `FOR SELECT` the same sources at the same time.
- **`ORDER BY <expression>` over a join** — arithmetic, a CASE, a
  function, an expression spanning both sides, alone or beside a column
  key, and composing with FIRST and DISTINCT.

### Fixed
- **An expression sort key was accepted and then IGNORED.** `sort_rows`
  — the sort that EVALUATES a key's expression — existed in this file
  with NO CALLERS. `Plan::Join`, `Plan::JoinGroup` and `Plan::Group` all
  sorted with `order_cmp`, which reads a key's FIELD and ignores its
  expression, so the moment the join accepted `ORDER BY E.SALARY + 0` it
  sorted by field 0 instead. Wiring the ORDER BY parser up without this
  would have turned a refusal into a wrong answer, which is the worse of
  the two.

None of these are join FEATURES: each is a capability the single-relation
path has had for increments and the join path never learned. That is the
failure shape this project keeps meeting, and it is why
`qa/serve-real-joinexpr.sh` (new, 46 checks) is organised by CAPABILITY
rather than by join shape — every check has a single-table twin, and
those twins are re-run in the same file so a fix on one path cannot
quietly break the other.

The fixture's lowest salary belongs to its highest id, so every
expression sort puts that row where the natural row order never would —
a sort that ignored the expression answers the id order, visibly.

## 2026-07-31 — a view's columns keep the view's names

### Fixed
- **A view with RENAMED columns answered under the BASE table's names.**
  `SELECT EID FROM VREN` returned the right value in a column called ID.
  Every value was right and every NAME was wrong — and a driver builds
  its row objects from those names, so `row.EID` was undefined. The
  sharpest case is a view that SWAPS two names (`SELECT NAME AS ID, ID AS
  NAME`): the values then land on each other's names, so `row.ID` is a
  number on one server and a string on the other. Rewriting a view's
  column to its base's is only half the job; the select list has to alias
  the view's name back on, because that name is the whole contract.
- **`SELECT E.ID FROM EMP E` refused.** The join resolver has always
  understood qualified names — it must, since that is the only way to say
  which side you mean — but the single-relation path never did. So
  qualifying a column in a one-table query, which is ordinary SQL and
  also what the view rewrite produces, was an error: in the select list,
  the WHERE, GROUP BY, HAVING and ORDER BY alike. A qualifier naming
  THIS relation is now stripped and the statement re-planned; one naming
  anything else is left alone, since a correlated subquery names its
  outer table that way.
- **An ALIAS on a joined column was dropped**, and that was not only a
  wrong name: `SELECT E.ID AS EMPID, D.ID AS DEPTID` produced two output
  columns both called ID, and a driver keying its rows by name kept one
  of them. Two columns asked for, one column delivered.
- **A grouped key now answers to BOTH names.** `SELECT DEPT_ID AS D2 ...
  GROUP BY DEPT_ID ORDER BY DEPT_ID` sorts by the key, which the engine
  allows. It looks exotic written by hand and is exactly what a renamed
  view produces once expanded.

### Converted
- **A view with renamed columns may now be a SIDE OF A JOIN** — the
  refusal `qa/serve-real-viewjoin.sh` recorded one increment ago. The
  reference is rewritten under its QUALIFIER (`V.DID` → `V.DEPT_ID`),
  which is what keeps two sides apart, and the select list aliases the
  view's name back on.

### Guarded
- **A BARE reference to a renamed view column inside a join refuses.**
  With more than one side in scope the same word can be this view's
  renamed column and another table's real one, and only the qualifier
  says which. The engine resolves it; guessing a side would be a wrong
  answer, so this is a refusal with a reason rather than a gap.

`qa/serve-real-viewrename.sh` is new, 46 checks. It compares the whole
JSON — KEYS included — because every bug in this increment was visible
only in the keys: the values were right throughout.

## 2026-07-31 — the gates that measured nothing

### Fixed
- **Eleven gates defaulted to port 3050 — the real engine's own.** Every
  differential here starts `fcwire` on a port, waits for the port to
  answer with `nc -z`, then runs its checks. But `nc` answers "SOMETHING
  is listening", which is not the question: when the port was already
  taken, fcwire exited at bind with `Address already in use` and `nc`
  succeeded anyway — against the OTHER server. Since the other server on
  a machine running these gates is the engine, a twin gate then compared
  **the engine with itself** and passed. Perfectly, every time.
- That is the worst failure a differential has — not a wrong answer but a
  green run that measured nothing — and it had already produced a wrong
  conclusion: yesterday's slice reported a "pre-existing VARCHAR
  length-metadata bug" in `qa/serve-real-{project,join}.sh`. There is no
  such bug. Both gates were talking to the engine, and the truncation was
  node-firebird mis-decoding the ENGINE's own answer, a limit this
  project had already documented. Run on their own ports, both are green.
- Each of the eleven now has its own default port, and **every one of the
  149 gates that starts a server now asserts the server is running**
  (`kill -0 $srv`) after the readiness probe, so a failed bind is fatal
  instead of invisible.
- **Five gates carried a `#!/bin/sh` shebang while using bash-only
  syntax**, so running them the way their own headers say failed at
  parse. Same lost coverage by another route.

### Converted
- **`qa/mktypesdb.sh`** builds the wiretypes scratch database, and
  `qa/serve-real-types.sh` runs for the first time — 10 checks green. It
  is the gate for the one thing only a typed client can see: that
  fire-crab describes and encodes each type in the engine's own wire form
  (SMALLINT natively rather than widened, scaled numerics as raw integers
  with the scale in the DESCRIBE, IEEE floats, raw temporal units,
  BOOLEAN as an XDR int slot). Like the join gates before `qa/mkjoindb.sh`,
  it had been unrunnable for want of a database that lived nowhere. Its
  values are picked against the canonicalisation rules the two sides
  force: SMALLINT at both extremes (a widened type still round-trips, so
  only the extremes prove the describe), BIGINT inside 2^53 (or the gate
  measures the driver), no scaled value ending in a zero decimal digit,
  floats exactly representable in binary, DATE including **1858-11-17**
  (the MJD epoch — the value an off-by-one in the day conversion cannot
  hide in), and no midnight time or 1970-01-01 timestamp, both of which
  the gate's formatter reads as type sentinels.

### Guarded
- **`qa/gate-selfcheck.sh`** is new: the gate that checks the gates. Five
  properties — no gate's own server defaults to the engine's port, every
  server start is guarded, default ports are distinct, every gate parses
  under its own shebang, and the one with teeth: it starts a squatter on
  a gate's port, runs that gate for real, and requires a non-zero exit
  with a spoken reason. A guard that is present and does not work looks
  exactly like a guard that works, until the day it matters.

## 2026-07-30 — a view as a side of a join

### Converted
- **A VIEW may now stand on either side of a JOIN** — the last gap in
  the FROM clause. A view standing alone was already expanded (its name
  swapped for its base table, its own WHERE ANDed into the outer one);
  with a second table present that rewrite is wrong twice over, and both
  corrections are the increment:
  - **Where the view's predicate goes depends on whether that side can be
    NULL-PADDED.** `DEPT D LEFT JOIN VEMP V ON V.DEPT_ID = D.ID` must keep
    every department. Push the view's `SALARY > 150` into the outer WHERE
    and the padded row — whose SALARY is NULL — is thrown away, and the
    LEFT join has quietly become an inner one. The predicate belongs in
    that step's ON, which filters the view's rows BEFORE the padding.
  - **An unaliased view still owns its name as a qualifier**: in
    `FROM VEMP JOIN DEPT ON VEMP.DEPT_ID = DEPT.ID` the ON says VEMP, so
    the base table takes the VIEW's name as its alias and the
    substitution happens in TABLE POSITION ONLY (`replace_table_ref`). A
    rewrite that also renamed the qualifier produced `EMP VEMP.DEPT_ID`.
- Both sides may be views, a view may appear in a three-table chain, in
  a CROSS join and in a comma list, and the rewritten query flows on into
  WHERE, GROUP BY, HAVING, ORDER BY and the aggregates unchanged.

### Guarded
- **A view the server cannot expand answered ZERO ROWS instead of
  refusing** whenever it was not the FIRST table of the FROM. A view is a
  relation with a relation id and no records of its own, so an
  unexpanded one scans its empty storage: `DEPT D RIGHT JOIN VEMP V`
  answered `COUNT = 0` where the engine answers 3, and a FULL join
  answered 4. The refusal guard checked only the base table; it now
  checks every side. This is the failure shape the project keeps
  meeting — the wrong answer that looks like a legitimate empty result.
- Three shapes refuse for stated reasons rather than by omission: a view
  with RENAMED columns (every reference would need rewriting, not the
  table name), a view over a JOIN (no single base table to become), and
  a RIGHT or FULL join with any view (it makes an EARLIER side nullable,
  so which side a predicate belongs to stops being a local question).

`qa/serve-real-viewjoin.sh` is new, 32 checks. Its fixture is built so
that department 3's only employee is BELOW the view's threshold — that
row is what tells the two predicate placements apart, and a fixture
where every department either qualifies or is empty would have passed
either way.

## 2026-07-30 — the values an UPDATE could compute but not store

### Fixed
- **`UPDATE T SET FLAG = (A > 5)` answered "expression type cannot be
  stored".** The SET path evaluates its expression per row and then maps
  the result to a wire value — and that mapping was a list of value
  shapes written before the expression surface learned booleans, the
  temporal types and INT128. Everything computed correctly and then had
  nowhere to go.
- A condition IS a value in Firebird, so filling a boolean column from
  one is the ordinary way to write it: `SET FLAG = (A > 5)`,
  `SET FLAG = NOT FLAG`, `SET FLAG = (A IS NULL)`, `SET FLAG = (S LIKE
  'a%')`. Dates and timestamps store from arithmetic and from a CAST the
  same way.

`qa/serve-real-setexpr.sh` grew from 26 checks to 35, and its fixture
gained a BOOLEAN and a DATE column — the two families it could not
exercise before. It compares the TABLE after every statement, read back
by the engine, which is what makes a wrongly encoded value visible at
all.

## 2026-07-30 — NATURAL JOIN: a condition made of names

### Converted
- **`NATURAL [LEFT|RIGHT|FULL [OUTER]] JOIN`** — the last shape the FROM
  clause refused. It has no ON: the condition is DERIVED from the column
  names the two sides share, one equality per shared name. Sharing
  nothing makes it a cross join (probed).
- **The shared columns become ONE column.** A bare `K` after a natural
  join is not ambiguous — it means the merged column — while `NR.K`
  still reaches the other side's copy, which is what the engine allows.
  `SELECT *` emits the pair once.
- **In an OUTER natural join the merged column shows whichever side has
  a value.** `NATURAL RIGHT JOIN` preserves the right, so a padded left
  would show NULL for a column the right has a value for; the engine
  shows the value, so the star projection builds those columns as a
  COALESCE of the two sources.

The FROM clause now answers every join shape the engine has except a
join over a VIEW: inner and the three outer kinds, chains of any length,
CROSS, comma lists, and NATURAL — with the ON generalised to a predicate
two increments ago.

`qa/serve-real-joinchain.sh` grew from 24 checks to 33, and
`qa/mkjoindb.sh` gained two tables built for this: they share K and G by
name, only one pair agrees on both, and a row whose shared columns are
NULL never joins — because NULL = NULL is UNKNOWN, which is the rule a
derived condition inherits rather than restates.

## 2026-07-30 — CROSS JOIN, comma lists, and where an item's ON can look

### Converted
- **`CROSS JOIN`** and **`FROM a, b, c`** — the two spellings of the same
  thing, and with the chain in place both are just a step whose ON keeps
  every pair. `FROM a, b WHERE a.k = b.k` is then the old-style join it
  has always been, computed the same way as the ON form.
- Either spelling composes with the rest of a chain: a CROSS before an
  ON-join, after one, and a comma item that is itself a join.

### Guarded
- **An item's ON may only name tables within that item.** `FROM A, B
  JOIN C ON C.x = A.x` is an error on the engine — the join binds
  tighter than the comma, so A is not in scope — and fire-crab answered
  it, having flattened the list into one chain where every later ON saw
  everything. Each step now carries the index of the first side visible
  to it, and a comma item's steps start at that item's own base.
- **`NATURAL JOIN` refuses.** It joins on every SHARED COLUMN NAME and
  then collapses those columns into one — a rule about names rather than
  a condition, and not one this server answers.

`qa/serve-real-joinchain.sh` grew from 15 checks to 24. One more of
`qa/serve-real-outerjoin.sh`'s checks changed verdict: its CROSS JOIN
case has now been a fixed scalar, then a refusal, and now a comparison —
the property it defends (never wrong rows) has not moved once.

## 2026-07-30 — a CHAIN of joins: three tables and more

### Converted
- **`FROM a JOIN b ON ... JOIN c ON ...`** — the FROM clause refused a
  second JOIN outright. It parses into one step per join now, and the
  rows are FOLDED: each step joins everything accumulated so far with
  the next table.
- **A step's ON may name any earlier table.** `A JOIN B ON ... JOIN C ON
  B.Y = C.Y` resolves the second condition against A, B and C together,
  which is what makes a chain different from two independent joins.
- **Each step's KIND applies to the accumulation**, so `LEFT JOIN` in
  the middle of a chain pads what came before it — and the padded rows'
  columns are NULL, so an INNER step after a LEFT one drops them again.
  Every kind combination has a different row count and the gate compares
  all of them.
- Projections, WHERE, GROUP BY/HAVING, ORDER BY and the aggregates all
  work over a chain, because they were already written against the
  combined row.

### Fixed
- **A side's offset in the combined row was the FIRST side's width**,
  not the sum of every previous one. Right for two tables and silently
  wrong for three: the third table's columns landed on top of the
  second's, so every three-table inner join returned no rows while the
  outer variants quietly padded.

`qa/serve-real-joinchain.sh` (15 checks) and `qa/mkjoindb.sh` gained a
REGION table whose row 50 no department references, so the chain's
second step has something of its own to drop. The gate's centre is a
table of row COUNTS: INNER/INNER, INNER/LEFT, LEFT/INNER, LEFT/LEFT and
a RIGHT second step all differ, and a mis-folded chain lands on the
wrong one.

## 2026-07-30 — the ON clause is a predicate, not a list of pairs

### Converted
- **`ON` beyond equality**: `ON A.K > C.K` (a theta join), `<>`, `>=`,
  an `AND` mixing operators, and an `OR` in the ON. All refused before.
- **`ON` over any column family** — NUMERIC, DATE, DOUBLE, BOOLEAN —
  where it accepted only INTEGER and TEXT keys.
- The ON is now resolved by the SAME code the WHERE clause uses and
  evaluated over the concatenated row, instead of being a list of
  `(left index, right index)` equality pairs. NULL semantics come out
  unchanged for free: a comparison with NULL is UNKNOWN, `matches`
  answers false, and an unmatched row is padded by an outer join exactly
  as before.

### Fixed
- **A join's evaluation errors were collected and dropped.** `join_rows`
  accumulated an error from the WHERE into a local and returned the rows
  it had computed anyway — a wrong answer with no error attached. It
  returns a `Result` now, and the ON's errors travel the same way.

### Guarded
- A `?` in an ON refuses: the parameter would have to bind before the
  join runs, and this server has no path for that.

`qa/serve-real-jointypes.sh` grew from 20 checks to 28, with the new
operators alongside the equi-join they generalise, and both halves of
the NULL-key rule — an inner join drops the row, an outer join pads it.

## 2026-07-30 — the other half of the condition/value duality

### Converted
- **`LIKE` as a VALUE** — `SELECT NAME LIKE 'a%'`, `NOT LIKE`, with
  `ESCAPE`, inside a `CASE` condition and under `AND`/`NOT`. It was the
  one predicate form the condition-as-a-value slice left out, because
  `RawCond`/`Cond2` had no LIKE leaf to put it in.
- **A CONDITION as a comparison SIDE** — `WHERE (ID > 2) = TRUE`,
  `(B = TRUE) = TRUE`, `(NAME LIKE 'a%') = TRUE`. If a predicate is a
  value, a comparison between two of them is just a comparison. The
  predicate tokenizer now looks past a parenthesised group: followed by
  a comparison operator it is an OPERAND and lexes as one expression;
  followed by anything else it stays the sub-predicate it always was.

### Fixed
- **`SELECT CASE ... ELSE LOWER(S) END` refused.** The bare trailing
  alias added two increments ago split it at the last space and read
  `END` as the alias, leaving a CASE with no END. The rule guarded
  keywords at the end of the HEAD (`NOT B`, `B AND C`) but not the TAIL,
  which is where this one is. Caught by an existing gate.

### Guarded
- `qa/serve-real-boolvalue.sh` now COUNTS the checks it ran and fails if
  fewer than expected. Adding this slice's checks with a mistyped helper
  name made eight of them vanish — a shell "command not found" does not
  touch the failure flag, so the gate reported success while doing less
  work than it claimed. A gate that can silently skip is a gate that can
  silently pass.

`qa/serve-real-boolvalue.sh` grew from 33 checks to 51.

## 2026-07-30 — aggregates and GROUP BY over a JOIN

### Converted
- **`SELECT SUM(E.SALARY) FROM EMP E JOIN DEPT D ON ...`** and the
  grouped form — `GROUP BY`, `HAVING`, `ORDER BY` over the groups, on an
  INNER or an OUTER join. Only a lone `COUNT(*)` worked before; every
  other aggregate shape refused.
- The fold is the SAME machinery a single relation's grouping uses.
  `group_output` split into a scan and a `group_rows` fold, and the
  select-list item rules (a bare column must be a group key, an
  expression item must BE one of the expression keys, an aggregate's
  output type follows its function and source) came out as
  `build_group_items`. Only the INPUT differs: `join_rows` produces what
  the scan produced there.
- **The combined view now carries QUALIFIED names too.** That is what
  lets a grouped join name `D.ID` when BOTH sides have an ID — the bare
  name is ambiguous and dropped, so only the qualified spelling can mean
  one of them. A qualified key describes by its column name with the
  qualifier dropped, as the engine does.
- Along the way: `GROUP BY D.ID` (a qualified key, which the group
  parser read as an expression), and `SUM(E.SALARY)` (a qualified
  aggregate argument, which the item parser read as an expression
  argument because a dotted name is not an identifier).

`qa/serve-real-joingroup.sh` (18 checks) runs against the same scratch
database, where the three employees with no department and the
department with no employees are what tell an inner fold from an outer
one: `GROUP BY D.ID` over a LEFT join has a NULL group of exactly those
three, and `COUNT(D.ID)` over it counts 97 where `COUNT(*)` counts 100.

Five of the gate's own first-draft checks were wrong rather than the
server: two selected two columns both titled COUNT (this driver keys a
row by name, so one clobbered the other), one grouped by a name that is
a column of BOTH tables, and two ordered the reference query by
something other than the key the data was grouped on. Worth recording
because each looked exactly like a server bug until read closely.

## 2026-07-30 — the join gates, restored and what they found

### Fixed
- **Five gates had no database to run against.** `qa/serve-real-{join,
  outerjoin,project,insert,syscat}.sh` were written against a "join
  scratch db" that existed in one workspace and nowhere else, so they had
  been failing for want of it. `qa/mkjoindb.sh` builds it from a script -
  DEPT with a department no employee references, EMP with NULL and
  DANGLING department keys, and CHAR/VARCHAR key tables with duplicates
  and NULLs - and gbak-restores the clean copy the gates want. A gate
  nobody can run is a gate that stops telling the truth.

### Converted
Everything below was found by those gates within minutes of their
running again.

- **`FROM EMP AS E`** — the keyword form of a table alias, which the FROM
  parser accepted only as `FROM EMP E`.
- **`ORDER BY E.ID`** — a QUALIFIED name as a sort key. The parser
  classified anything containing a dot as an expression, and a join's
  expression resolver is `|_| None`, so every aliased join with an
  ordered result refused.
- **A join whose WHERE names a NUMERIC, DATE, DOUBLE or BOOLEAN column.**
  The single-table resolver learned those families over several
  increments; the join resolver still classified its columns through
  `col_kind`, which answers Int or Text and nothing else. So a join was
  not "broken for NUMERIC columns" but broken for any QUERY whose WHERE
  mentioned one — and a NUMERIC salary in the new fixture hid a
  perfectly working join until the column was made an INTEGER to match
  what the gates expected.
- The same for a QUALIFIED such column (`WHERE A.D > DATE'2020-01-01'`),
  whose literal makes the term an expression comparison and so takes a
  different branch — one that resolves against a combined view holding
  only BARE names.

### Guarded
- `qa/serve-real-outerjoin.sh` asserted that a CROSS JOIN answers the
  fixed scalar 4242. A later increment made unplannable queries RAISE
  instead, on the grounds that a made-up row is worse than an error, so
  the check now asserts the refusal. Same property, different expression.

`qa/serve-real-jointypes.sh` (20 checks, twin servers) covers the typed
columns directly, deliberately dully: each check is a join that works
with a WHERE naming one column of one family, bare and qualified, so
what it measures is the ROUTING and not the comparison rules, which have
their own gates.

## 2026-07-30 — column aliases in the select list

### Converted
- **`SELECT NAME AS X`** and the bare form **`SELECT NAME X`**, on a
  plain column, an expression, an aggregate and a grouped column. A
  quoted alias keeps its case; an unquoted one folds up, the way every
  unquoted identifier does.
- **`ORDER BY <alias>`** and **`GROUP BY <alias>`** — the engine
  resolves an alias in both, and a real column of that name wins over
  one, which is what makes a shadowing alias harmless.
- Two items over the SAME column with different aliases are TWO output
  columns.

### Fixed
- **The alias was dropped for the item type where it is most often
  written.** A plain column described as its own name — the parser even
  said so in a comment — `SELECT NAME X` refused outright, and
  `SELECT COUNT(*) AS N` refused because the alias was split off AFTER
  the aggregate parser had already failed on the whole text. Expressions
  honoured their aliases, which is what made the gap easy to miss: the
  shape people reach for first was the shape that worked.

`qa/serve-real-colalias.sh` (30 checks, twin servers). Nothing in it
compares values — every check compares the KEYS of the returned objects,
which is what a driver builds from the describe.

Two traps, both caught by existing gates rather than the new one. A bare
trailing alias must not swallow an OPERAND: `NOT B` is one item whose
last token only looks like a name, and so is `B AND C`; the rule now
refuses to split when the head ends in an operator keyword. And
`TRUE`/`FALSE`/`UNKNOWN`/`NULL` look like identifiers but are LITERALS,
so they must not take the column path — aliased or not.

## 2026-07-30 — a CONDITION used as a VALUE

### Converted
- **`SELECT B AND C`, `SELECT ID > 2`** — in Firebird every predicate is
  also an expression of type BOOLEAN, so the two grammars this server
  keeps apart (the WHERE parser and the select-list expression parser)
  meet in the select list. Comparisons, `AND`/`OR`/`NOT`, `IS [NOT]
  NULL`, `BETWEEN`, `IN`, parenthesised and nested — as select-list
  items, as `ORDER BY` and `GROUP BY` keys, and anywhere else an
  expression goes.
- **The fold is Kleene's, and only a VALUE can show it.** `FALSE AND
  UNKNOWN` is FALSE and `TRUE OR UNKNOWN` is TRUE — a decided dominant
  value wins over the unknown one. A WHERE clause collapses false and
  unknown into "row excluded", so none of that is visible until the
  condition is a value; every check in the new gate reads the value.
- **`BETWEEN` and `IN` in the condition grammar**, desugared into
  comparisons the way the predicate grammar already does — so `CASE WHEN
  ID BETWEEN 2 AND 3` and `IIF(ID IN (1, 4), ...)` work now too.
- **A bare boolean column is a condition** there as well: `CASE WHEN B
  THEN ...`, `IIF(B, ...)`.
- Every boolean-valued expression describes as **BOOL** — `B AND C`,
  `ID > 2`, `NOT B`, `B IS NULL`, `ID BETWEEN 1 AND 2`, `ID IN (1, 2)`
  (probed). A bare column keeps its own name, which it does by never
  becoming a condition in the select list.

### Fixed
- **`CASE WHEN NAME THEN ...` answered 0 for every row.** The condition
  resolver built the comparison without the side typing the predicate
  resolver applies, so a Text-against-Bool comparison fell to
  `value_cmp`'s rendered-text last resort and quietly compared `"aa"`
  with `"true"`. The engine raises `Invalid usage of boolean
  expression`; both resolvers now run the same `cmp_sides` check, which
  also gives `CASE`/`IIF` conditions the temporal and approximate typing
  rules the WHERE clause already had.

`qa/serve-real-boolvalue.sh` (33 checks, twin servers). Its fixture has
one `(NULL, FALSE)` row and one `(TRUE, NULL)` row, one for each half of
the Kleene rule: an implementation that answered NULL whenever an operand
was NULL fails the first, and one that answered FALSE fails the second.

## 2026-07-30 — BOOLEAN, the type that is also a predicate

### Converted
- **Boolean literals as VALUES**: `INSERT ... VALUES (TRUE)`, `UPDATE
  SET B = FALSE`, `SELECT TRUE`. This was the gap keeping
  `qa/serve-real-params.sh` red for dozens of increments — the LITERAL,
  not the parameter.
- **Boolean columns as PREDICATES.** `WHERE B` is a complete WHERE
  clause; so are `WHERE B AND C`, `WHERE NOT B` and `WHERE (B OR C) AND
  ID > 1`. A bare column means `B = TRUE`, which is why the NULL rows
  drop — and drop under `NOT` as well.
- **`IS [NOT] TRUE|FALSE|UNKNOWN`.** `IS TRUE` and `IS FALSE` are
  TWO-valued (a NULL is simply not true), so they desugar to `=`. Their
  negations are NOT the negated comparison: `B IS NOT TRUE` RETURNS the
  NULL rows where `B <> TRUE` and `NOT (B = TRUE)` both drop them, so it
  desugars to the explicit `IS NULL OR <>`, exactly as `IS DISTINCT
  FROM` does. `IS UNKNOWN` is `IS NULL` by another name.
- Comparison against another boolean column, `IN`, a boolean answer from
  a subquery, `ORDER BY`, `GROUP BY`, and `MIN`/`MAX`/`COUNT` over one.

### Guarded
- **A number is not a boolean.** `B = 1` raises a conversion error on
  the engine, so it refuses here rather than answering. A string DOES
  convert (`B = 'TRUE'`, case-insensitively).
- A bare non-boolean column is not a predicate: `WHERE NAME` refuses on
  both servers.

### Fixed
- **Two gates that had been red for dozens of increments**, both for the
  same reason and neither of them fire-crab's fault beyond the missing
  literal. `qa/serve-real-params.sh` and `qa/serve-real-ddl.sh` each sent
  a JS `true` as a BOOLEAN parameter — an encoding node-firebird cannot
  produce, and one the REAL ENGINE rejects with `Conversion error from
  string "1"`. Their expectations asked fire-crab to out-do the engine.
  Both now pass a boolean LITERAL where the value is needed and assert
  the parameter's refusal on BOTH servers, which is what that fact
  actually is.

`qa/serve-real-boolean.sh` (46 checks, twin servers). Its centre is the
run of predicates that differ only on the NULL row — `IS TRUE`, `IS NOT
TRUE`, `<> TRUE`, `NOT (= TRUE)` — kept side by side so the difference
shows as a row count rather than an error.

## 2026-07-30 — `?` parameters over the temporal and approximate families

### Converted
- **A `?` against a DATE, TIME, TIMESTAMP, FLOAT or DOUBLE side.**
  `WHERE D = ?`, `WHERE DP > ?`, `BETWEEN ? AND ?`, a parameter against
  approximate arithmetic (`WHERE DP * 2 > ?`) and against an expression
  (`WHERE D + 1 > ?`), in a SELECT and in a DML.
- Two halves had to agree. The **describe** now announces the slot's own
  type — SQL_DATE, SQL_TIME, TIMESTAMP, DOUBLE — because the client
  builds its encoder from it, so a wrong announcement does not produce a
  wrong answer but a wrongly ENCODED message. The **bind** turns the
  arrived value into a literal EXPRESSION rather than one of the exact
  `Rhs` shapes, which a DATE or a DOUBLE is not; the bound term is then
  the same three-valued comparison a written-out literal produces, and
  the gate checks the two select the same rows.
- An exact value arriving for an approximate slot converts (a driver may
  send `1` where a DOUBLE was announced), and a NULL parameter is
  UNKNOWN rather than an error, as before.

### Guarded
- **A TIMESTAMP value for a TIME slot refuses.** The input BLR is
  VALUE-derived, not descriptor-derived: node-firebird sends any JS Date
  as `blr_timestamp` whatever the describe said. Against a DATE column
  that is harmless — a DATE reads as midnight against a TIMESTAMP — but
  against a TIME column the engine promotes the TIME with the CURRENT
  DATE (probed: every stored row then sorts above a 1970 timestamp), and
  reading the timestamp's time half instead would answer a different set
  of rows with no error anywhere. A driver that honours the announced
  descriptor and sends a real TIME binds normally.

`qa/serve-real-typedparams.sh` (26 checks, twin servers on identical
databases), which also runs each parameter form beside its written-out
literal on the same server: a bind that lands the value in the wrong
shape shows up there even when both servers agree with each other.

## 2026-07-30 — approximate ARITHMETIC, and the literal that makes one

### Converted
- **Arithmetic over FLOAT and DOUBLE**: `DP * 2`, `DP / 3`, `DP + N`,
  `I / DP`, nested and parenthesised, in a WHERE, under an aggregate, as
  a GROUP BY key, in ORDER BY, in a subquery's value and on the right of
  a SET. `Expr::Bin` had arms for integers, exact numerics and the
  temporal types and nothing for this family.
- **ONE approximate operand makes the whole result approximate** — the
  engine's descriptor promotion. `DP + N` is a DOUBLE, not a
  NUMERIC(9,2), and there is no scale to carry.
- **An EXPONENT makes a literal approximate**, whatever the digits look
  like: `1e3` is a DOUBLE 1000, not the integer, and `1.5e0` is a DOUBLE
  where a bare `1.5` is an exact NUMERIC. Both lexers learned it — the
  select list's character parser and the predicate tokenizer — because
  either one alone would make the same literal mean two things.

### Guarded
- **The engine RAISES on float division by zero and on overflow.** It
  does not answer an IEEE infinity or a NaN, so a value there would be a
  wrong answer rather than a lenient one: new `EvalErr::FloatDivideByZero`
  (`isc_exception_float_divide_by_zero`) and `EvalErr::FloatOverflow`
  (`isc_exception_float_overflow`), each with its own gds code. The
  integer divide-by-zero shares SQLSTATE 22012 but is a different code
  with different text, and the gate checks the two do not collapse into
  one.
- A NULL operand is still NULL, never a division error — the NULL check
  runs before the divisor is looked at.

`qa/serve-real-approxmath.sh` (39 checks, twin servers). Every arithmetic
result is concatenated into TEXT before comparing, so the check sees the
engine's own rendering: an exact 11.75 and an approximate
11.75000000000000 are the same number to a driver that decodes both into
a JS number, and the promotion is only visible in the digits.

## 2026-07-30 — CAST's target list, and how an approximate number PRINTS

### Converted
- **`CAST(<expr> AS <type>)` across the whole target list**: `NUMERIC(p,
  s)` / `DECIMAL(p, s)` (including a precision past 18, which stores and
  announces as INT128), `FLOAT` / `DOUBLE PRECISION`, `DATE`, `TIME` and
  `TIMESTAMP` — alongside the integer and CHAR/VARCHAR targets that were
  already there. Conversions in every direction the engine allows,
  nested, in a WHERE, and inside an aggregate.
- The rounding is the engine's: **HALF AWAY FROM ZERO**, at the declared
  scale. `CAST(12.55 AS NUMERIC(9,1))` is 12.6 and `-12.55` is `-12.6`;
  `CAST(2.5 AS INTEGER)` is 3 and `CAST(-2.5 AS INTEGER)` is -3.
  Truncation and banker's rounding each answer one of those differently
  and neither raises.

### Fixed
- **An approximate value printed as the wrong STRING.** The engine
  renders a DOUBLE at 16 significant digits and a FLOAT at 8, trailing
  zeros kept, scientific outside the fixed range — C's `%#.16g` /
  `%#.8g`. Rust's default float formatting prints the shortest
  round-tripping form, `1.5` where the engine writes
  `1.500000000000000`: the same number, a different string, and this
  text is what `CAST ... AS VARCHAR` and `||` both produce.
- **FLOAT needed its own `Value` variant to say so.** 1.5 is exactly
  representable at either width, so nothing about the NUMBER says which
  one stored it — only the column does. `Value::Float(f32)` now decodes
  from REAL; every arithmetic path asks `approx_of` for the f64 behind
  it, and only `render` cares which it was.

### Guarded
- A TIME does not CAST to a DATE or a TIMESTAMP: the engine fills the
  date from the CURRENT DATE, which this server does not do — the same
  reason the two do not compare.
- An unknown target (`CAST(I AS BLOB)`) refuses rather than falling back
  to another conversion.

`qa/serve-real-cast.sh` (53 checks, twin servers). Every check runs over
all three rows, one of which is the negative of another, because a
rounding rule that is right for the positive and wrong for the negative
is exactly what half-away-from-zero distinguishes.

`qa/diff-rows.sh` stopped SKIPPING float and double columns. It compares
the raw file's decoded text against isql's own — no wire protocol in
between — which makes it a second, independent oracle for the rendering
above, and it was the run that caught the FLOAT/DOUBLE digit difference
in the first place.

`qa/serve-real-approx.sh` lost its `CAST AS DOUBLE PRECISION` refusal
and gained two comparisons — the third refusal-list entry promoted this
way in four slices.

## 2026-07-30 — the wire server: FLOAT and DOUBLE PRECISION as operands

### Converted
- **Approximate numerics in a predicate**: every operator against an
  exact literal, against another column (exact or approximate),
  `IS [NOT] NULL`, `BETWEEN`, `IN`, unary minus and `ABS` — in a SELECT
  and in a DML.
- **Aggregates over them**: `SUM`/`AVG`/`MIN`/`MAX` over `DOUBLE
  PRECISION` and over `FLOAT`, global and grouped, in `HAVING`, and as a
  subquery's value. All describe as DOUBLE, which is what the engine
  announces for a FLOAT source too (probed).
- A new `ExprType::Approx` keeps the family apart from `Numeric`, which
  is EXACT and folds in i128. The two answer differently and must:
  `AVG(N)` truncates at the source's scale, `AVG(DP)` is 1.875.

### Fixed
- **Mixed comparisons fell to the RENDERED-TEXT last resort.** An
  approximate value has no exact `(raw, scale)` decomposition, so
  `num_cmp` declined every mixed pair and `value_cmp` compared the two
  by their printed form. Text ordering is not numeric ordering — `"1.5"`
  sorts after `"10"` — so the comparisons that looked right were right
  by luck. `value_cmp` now promotes the exact side to f64, the engine's
  own conversion.

### Guarded
- A string literal against an approximate side is CONVERTED at prepare
  (`DP > '1.25'`), and one that does not parse refuses — where the
  engine raises SQLSTATE 22018. Neither returns rows.
- `CAST(... AS DOUBLE PRECISION)` still refuses: the CAST target list
  holds only integer and text types, a separate surface.
- An approximate branch may not share a `CASE`/`COALESCE` describe with
  another family yet, and there is no approximate `?` parameter path.

`qa/serve-real-approx.sh` (46 checks, twin servers on identical
databases). Its values are chosen so text ordering and numeric ordering
DISAGREE — `DP < 10` with a 1.5 row in the table is the check that a
text compare cannot pass. `qa/serve-real-subqagg.sh` lost its
approximate-source REFUSAL pair and gained two comparisons instead: both
positions answer now, and the property being defended (a subquery and a
select list treat one expression the same way) is unchanged.

## 2026-07-30 — the wire server: a DATE/TIME/TIMESTAMP column in a WHERE

### Converted
- **Temporal columns in a predicate.** Every operator against a typed
  literal (`WHERE D > DATE'2021-01-01'`), `IS [NOT] NULL`, `BETWEEN`,
  `IN`, `LIKE`, in a SELECT and in a DML alike. Until now a temporal
  column refused the whole statement — `WHERE D IS NULL` included.
- The comparison RULES were already one layer down: the expression path
  compares `Value`s and `value_cmp` reads a DATE as MIDNIGHT against a
  TIMESTAMP, the engine's own conversion. What was missing was the ROUTE
  to them (the predicate resolver classified columns through `col_kind`,
  which answers Int or Text and nothing else) and the lexer's temporal
  literal: `DATE'...'` was two tokens, so the keyword became a column
  name and the WHERE refused. Both are now one token — as are the clock
  keywords `CURRENT_DATE`, `LOCALTIME`, `LOCALTIMESTAMP`.
- **A temporal answer from a subquery** — `WHERE D = (SELECT MAX(D) FROM
  T)`. A lifted subquery folds its value back into the token stream, and
  a DATE now folds back as a temporal LITERAL rather than not at all.

### Fixed
- **A string literal against a temporal column is CONVERTED, not
  text-compared.** `value_cmp`'s last resort compares two values by
  rendered text, and ISO date text happens to order like dates — so
  `D > '2021-01-01'` was right by accident while `D = '2021-6-15'` (which
  the engine accepts as the same date) compared unequal. The literal is
  now parsed at prepare, per the column's kind.

### Guarded
- `D > 'garbage'` and `D > 20200101` refuse at prepare where the engine
  raises SQLSTATE 22018 at run time. Both are an error to the client;
  what neither may do — and what the text fallback DID — is return a row
  set.
- **TIME against DATE or TIMESTAMP is refused.** The engine promotes a
  TIME to a TIMESTAMP using the CURRENT DATE; this server does not do
  that yet, and a render-compare of the two would have answered every
  row confidently and wrongly.

`qa/serve-real-temporalwhere.sh` (47 checks, twin servers on identical
databases). The fixture's row 1 carries a TIMESTAMP of 08:30 on its own
DATE, so `TS > D` returns it and `D = TS` does not — the case that
separates a real conversion from a text compare. `qa/serve-real-datemath.sh`
lost a refusal and gained two comparisons: `WHERE DATEADD(1 DAY TO D) >
DATE '2024-01-01'` was on its refusal list and is a comparison now.

## 2026-07-30 — the wire server: an aggregate inside a scalar subquery

### Converted
- **`WHERE AMT > (SELECT AVG(AMT) FROM T)`** — an aggregate as the value
  of a scalar subquery, in a SELECT and in a DML alike. AVG, and with it
  MIN/MAX over TEXT, `COUNT(DISTINCT col)`, `AVG(<expression>)` and any
  NUMERIC source's SCALE.
- The subquery no longer folds through the prepare-time integer helper
  (`Option<Option<i64>>`, which refused AVG outright and would have
  flattened `AVG(NUM)` from 11.30 to 11). It builds a **one-item,
  no-key GROUP** and runs the group machinery — because a scalar
  aggregate *is* one group of one item, this is the same code
  `SELECT AVG(NUM) FROM T` already ran, and the argument forms arrived
  with it rather than one at a time.

### Fixed
- **SUM/AVG silently DROPPED approximate values.** The exact fold asked
  `numeric_parts` for `(raw, scale)` and skipped anything that answered
  None — so a DOUBLE column contributed nothing and `AVG(D)` folded to
  NULL over a table full of numbers. The fold now promotes: one
  approximate input makes the whole fold approximate (carrying the exact
  rows that arrived before it), the way the engine's descriptor
  arithmetic does.

### Guarded
- An approximate source is refused in the SUBQUERY as well, because the
  top-level `SELECT AVG(D) FROM T` is refused: one expression cannot be
  legal in one position and illegal in the other. The gate checks both
  positions in a single case.
- `AVG(DISTINCT ...)` and `SUM(<text>)` refuse rather than fold.

The gate (`qa/serve-real-subqagg.sh`, 30 checks) is built around one
property: a subquery's value is a number nobody ever sees, so a wrong
average is not an error — it is a different SET OF ROWS. Each fixture
row is placed so the engine's answer and a plausible wrong one select
different rows: `AVG(AMT)` is 32/4 = 8 with the NULL row ignored and
32/5 = 6 with it counted, and a row sits between them; the average of 10
and 11 is 10 truncated and 11 rounded, and a row sits between those too.
`COUNT(*)` over a system relation is in the gate as well, since routing
subqueries through the group machinery must not lose the record-header
count those relations depend on.

## 2026-07-30 — the wire server: subqueries in a DML WHERE

### Converted
- **`UPDATE`/`DELETE ... WHERE <col> IN (SELECT ...)`**, `NOT IN`, and a
  scalar subquery on the right of a comparison
  (`WHERE ID = (SELECT MIN(UID) FROM U)`,
  `WHERE AMT < (SELECT MAX(N) FROM U)`).
- The predicate was never the missing piece - the SELECT path has
  answered these shapes for slices. What the DML planners lacked was the
  LIFTING pass in front of the parser: each subquery is evaluated once
  and folded back into the token stream as ordinary values before the
  predicate parser ever sees it. Both DML planners now run the same pass
  the SELECT path runs, which is why `IN`, `NOT IN` and the scalar forms
  all arrived together.

The gate (`qa/serve-real-dmlsubq.sh`, 17 checks) is mostly TABLE
comparisons on purpose: a DML returns no rows, so a subquery filter that
selects the wrong rows deletes the wrong rows and nothing in the reply
shows it. Every statement runs against both servers on identical
databases, and after each one both tables are compared - including the
subquery's own table, to prove it was only read.

## 2026-07-30 — the wire server: where NULL sits, and ORDER BY expressions

### Converted
- **`ORDER BY ... NULLS FIRST | LAST`.** The DEFAULT placement was
  already right and is worth naming: it is not "first" or "last" but
  LOW - NULLs sort below every value, so they come FIRST ascending and
  LAST descending. An explicit `NULLS FIRST`/`NULLS LAST` states a
  POSITION instead, and that position does NOT flip with the direction,
  so the four combinations are four different orders. A converter that
  reads the clause as "reverse the default" gets two of them wrong.
  Every ORDER BY key carries its own placement, including a UNION's
  ordinal form.
- **`IS [NOT] DISTINCT FROM`**, the null-safe comparison, desugared at
  parse time the way `BETWEEN` and `IN` already are, so every later
  stage sees shapes it knows:

  ```text
  A IS NOT DISTINCT FROM NULL  ==  A IS NULL
  A IS NOT DISTINCT FROM v     ==  A = v                    (v not null)
  A IS DISTINCT FROM v         ==  A IS NULL OR A <> v
  A IS NOT DISTINCT FROM B     ==  A = B OR (A IS NULL AND B IS NULL)
  ```

  The third line is the one worth stating: `NOT (A = v)` is a DIFFERENT
  predicate, because a NULL A makes the comparison UNKNOWN and drops the
  row - while the engine returns it. The gate keeps `<>` and `NOT (=)`
  beside the new operator to show the three apart.

### Converted (same slice, second half)
- **`ORDER BY <expression>`**: `ORDER BY AMT + 1`,
  `ORDER BY CASE WHEN AMT IS NULL THEN 1 ELSE 0 END`,
  `ORDER BY UPPER(NAME) NULLS LAST` - the key is computed per row, by the
  same parser and resolver the select list uses, so an expression that
  can be projected can also be sorted by. It carries the same direction
  and NULLS clauses a column key does.
- Every key's value is computed ONCE per row (a decorate-sort pass), not
  inside the comparator: an expression that raises mid-sort must fail the
  fetch the way it would fail a projection, and a comparator has nowhere
  to report that.

### Fixed
- The ORDER BY item parser matched on TOKEN COUNTS, which cannot work
  once items may be expressions: `AMT + 1` is three tokens and looks
  exactly like `ID NULLS LAST` to a shape match. It now strips the
  trailing `[ASC|DESC]` and `[NULLS FIRST|LAST]` clauses first and then
  decides what the head is - a bare identifier, an ordinal, or an
  expression. An expression it cannot resolve refuses the statement
  rather than sorting by something else.

The gate (`qa/serve-real-nulls.sh`, 25 checks) runs every statement
through the SAME driver against TWO servers - fire-crab and the live
engine - on identical databases: the two default orders, all four
explicit combinations, a second key with its own placement, a text
column, the ordinal form, both directions of the comparison against
values, NULLs and other columns, and a refusal for a NULLS position that
is neither FIRST nor LAST.

## 2026-07-30 — the wire server: DML with RETURNING

### Converted
- **`INSERT` / `UPDATE` / `DELETE ... RETURNING <columns>` over the
  wire.** The statement plans WITHOUT its clause - so every default,
  NOT NULL, CHECK, FK and index path stays exactly the one an unadorned
  write takes - and the clause wraps the result.
- **It is a CURSOR, not a singleton.** In Firebird 5 an UPDATE that
  touches three rows returns three; the statement is therefore typed
  `isc_info_sql_stmt_select` and its rows are fetched. That type is not
  cosmetic: node-firebird dispatches on it, fetching all rows for a
  select and exactly one for an exec_procedure, so announcing the DML
  type instead makes a client fetch nothing.
- **Which row each statement gives back** (probed): an INSERT returns
  the row as stored (defaults filled in), an UPDATE the row as it
  stands AFTER the update, a DELETE the row as it WAS.
- The DML runs at op_execute like every other write, and the rows it
  touched become the cursor the next fetch drains - once. A
  materialised cursor that re-emits its rows turns a driver's
  fetch-until-empty loop into duplicates.

### Guarded
- **`NEW.`/`OLD.` qualifiers are refused, because the engine refuses
  them.** They are the PSQL trigger contexts and do not exist in DSQL:
  `RETURNING NEW.ID` answers `Column unknown, "NEW"."ID"`. fire-crab
  accepted them at first - and so returned rows for a statement the
  engine rejects AND wrote a row the engine never wrote. The gate
  caught it because it compares the TABLE afterwards, not just the
  rows. A qualifier naming the target table (`RETURNING T.ID`) is fine
  and works on both.
- An expression in the list (`RETURNING AMT * 2`) is refused at PREPARE,
  so the write does not happen: running the DML and handing back an
  empty cursor is the worst possible outcome for this clause.

The gate (`qa/serve-real-returning.sh`, 14 checks) runs every statement
through the SAME driver against TWO servers - fire-crab and the live
engine - on two identical databases, and compares both the rows and the
resulting table.

## 2026-07-30 — fire-crab-opt slice 9: a unique lookup costs a fixed four

### Converted
- **The retrieval-cost law that decides join orders.**
  `Retrieval::getInversion` (Retrieval.cpp:371-384) prices a UNIQUE
  equality retrieval at a FIXED `DEFAULT_INDEX_COST * indexes + 1` = 4,
  with the comment "independent from a possibly outdated statistics",
  and a non-unique one at `index scan + cardinality * selectivity`.
  `IndexInfo` therefore grew a `unique` flag (`RDB$UNIQUE_FLAG`), and
  both the two-stream cost model and the chain's arrangement search now
  use it.
- **The consequence is counter-intuitive and it is the engine's**: on a
  database whose statistics are zero a unique lookup (4) costs MORE than
  a non-unique one (3), so the engine drives the stream whose inner
  lookup is NON-unique. Probed: with `A.BX` indexed and `B.ID` a primary
  key it plans `JOIN (B NATURAL, A INDEX (A_BX))` in BOTH SQL orders,
  while two symmetric indexes keep the SQL order - because
  `findJoinOrder` replaces its best arrangement only on a STRICTLY
  smaller cost (InnerJoin.cpp:366).
- **A chain drives from its FAR end** for the same reason: two
  non-unique lookups (3 + 3) beat two unique ones (4 + 4). Reaching that
  arrangement also needed the placement search fixed - it demanded the
  remaining streams in index order, which threw away every arrangement
  that reaches its neighbours in the opposite direction.

### Fixed
- **The refusal added in slice 8 is lifted**: a two-stream join with both
  keys indexed is planned again, now by cost rather than by keeping the
  SQL order. The refusal was the honest placeholder for exactly one
  slice.
- A shape from the probed cardinality BANDS no longer overrides the
  per-arrangement costing when it merely says "keep the SQL order". The
  bands were probed on databases with symmetric indexes, where that was
  always right; a real cost decision still wins, as it should.

### Guarded
- The stale-statistics refusal is untouched: a zero selectivity on a
  POPULATED index still refuses, because there the engine keeps costing
  with state this crate has not converted.

The gate grew a FIFTH database whose join sides are indexed
ASYMMETRICALLY - a primary key against a plain index - which is the shape
none of the other four had, and the one that exposed both of slice 8's
wrong answers and this slice's law. 87 checks.

## 2026-07-30 — fire-crab-opt slice 8: outer joins, and two wrong answers they exposed

### Converted
- **Outer joins in chains**, the frontier item this row named. An inner
  join can be reordered, so a chain of them FLATTENS into one
  `JOIN (a, b, c)` list; an outer join cannot, so it makes a plan NODE
  and the chain NESTS:
  `JOIN (JOIN (A NATURAL, B INDEX ...), C INDEX ...)`. The plan model
  grew a `PlanNode` for exactly that shape.
- Inside such a chain the INNER join at the head is still free to swap
  before the outer join wraps it - probed:
  `A JOIN B ON A.BX=B.ID LEFT JOIN C ON B.CX=C.ID` plans
  `JOIN (JOIN (B NATURAL, A INDEX (A_BX)), C INDEX (PK_C))`.

### Fixed
- **RIGHT JOIN was answered as if it were LEFT.** It is LEFT with the
  sides exchanged: the PRESERVED side drives, so `A RIGHT JOIN B ON
  A.BX = B.ID` plans `JOIN (B NATURAL, A INDEX (A_BX))` and fire-crab
  printed `JOIN (A NATURAL, B INDEX (PK_B))`. The ON clause needs no
  rewriting - `A.BX = B.ID` means the same either way round - which is
  what makes the engine's own parser-level rewrite sound.
- **FULL JOIN was answered as a single nested loop.** It is BOTH
  directions, and the engine prints both:
  `JOIN (JOIN (A NATURAL, B INDEX ...), JOIN (B NATURAL, A INDEX ...))`.
  A plan showing one half answers a different question.

### Guarded
- **A two-stream join whose BOTH keys are indexed is now REFUSED**
  instead of answered by keeping the SQL order. Probed: with `A.BX`
  indexed and `B.ID` a primary key the engine drives B in BOTH SQL
  orders - the choice is a property of the streams, decided by
  `StreamInfo::cheaperThan` (independence, then previousExpectedStreams,
  then baseCost; Optimizer.h:895) and by which arrangement costs less.
  That ordering is not converted, so the old answer was right only by
  accident. The refusal names the two indexes and the reason.
- RIGHT and FULL joins INSIDE a chain refuse: the nesting is converted,
  the direction-swap within a chain is not.

The gate grew from 68 to 78 checks: LEFT chains in three shapes,
inner-then-outer and outer-then-inner, RIGHT in both SQL orders, FULL in
two, an outer chain with a driving filter, and the two new refusals.

## 2026-07-30 — fire-crab-lck slice 5: the whole dump, and three offsets that hid in empty queues

### Converted
- **The rest of `fb_lock_print`.** Slice 4 matched the header and owner
  sections; this one adds `-l` (lock blocks with their keys), `-r` (the
  request blocks inside each owner) and `-h` (the history rings), so
  every switch - and `-a`, 1990 lines on a contended table - is
  byte-identical to the engine's tool on the same snapshot.
- **A lock's KEY is where its bytes become meaning**, and its shape
  depends on the SERIES: a page lock prints `space:page` (with the stored
  order reversed - the key holds the page number first), a relation lock
  `relation:instance`, a transaction or attachment lock one 64-bit
  number, a record-GC lock `page:line` packed in one key, an index-rescan
  lock `relation:index` packed in four bytes, and anything else either a
  plain number, `<none>`, or printable bytes with `<NNN>` escapes.
- **Two history rings, not one**: `lhb_history` under the title `History`
  and `shb_history` under `Event log` (print.cpp:885-886). The rings are
  circular and pre-allocated - operation 0 is an unused slot, skipped but
  still advancing the walk, and the walk ends when a next pointer returns
  to the head rather than at a null.

### Fixed
- **Three queue-field offsets from slice 4 were wrong, and every check
  passed anyway.** `offsetof(lrq, lrq_lbl_requests)`, `lrq_own_blocks`
  and `lrq_own_pending` were each shifted by one field - invisible
  because those queues (`Free requests`, `Blocks`, `Pending`) are EMPTY
  on a server with no contention, and an empty queue prints `*empty*`,
  which has no offset in it to be wrong about. Making the server contend
  - a second transaction taking `WAIT RESERVING ... FOR PROTECTED WRITE`
  while the first holds it - filled the pending queue and the dump
  disagreed by exactly eight bytes (91216 against 91224). The gate now
  creates that contention before comparing, so the offsets are held by
  something. Second slice in a row where a field that is usually empty
  turned out to be a field whose offset was never tested.
- **A series enum transcribed from a numbered listing was off by one**
  past `LCK_attachment`. `lck_t` starts at `LCK_database = 1`, so a
  series' value is its position - and every single-number key printed
  correctly regardless, so the error showed up on exactly ONE line in
  636: series 22's four-byte key, which the engine splits as `0004:0000`
  and fire-crab printed as `262144`.
- **A quirk reproduced rather than corrected**: `prt_request` writes
  `"AST: 0x%p"` and glibc's `%p` already emits `0x`, so the engine's real
  output is `AST: 0x0xeb781933e044`. fire-crab prints the double prefix
  too - the differential is the tool's text, not the text it meant.

### Guarded
- The AST line prints pointers into the server's address space. They are
  meaningless outside that process and match only because both readers
  read the same snapshot; the docs say so rather than implying otherwise.
- `-w` (the wait-for cycles) and `lbl_counts[LCK_max]` stay unconverted,
  and so does writing to the table.

## 2026-07-30 — fire-crab-lck slice 4: the shared lock table, in fb_lock_print's words

### Converted
- **The lock manager's other half.** Slices 1-3 converted the POLICY (the
  compatibility matrix, the queues, the verdicts) as an in-process model.
  This one converts the BYTES several processes share: the file the
  server maps as its lock table (`/tmp/firebird/fb_lock_<id>`), decoded
  from `src/lock/lock_proto.h` and printed in `fb_lock_print`'s own text
  (`src/lock/print.cpp`). `fclck dump <file> [-o]` produces the
  `LOCK_HEADER BLOCK` with its counters, the hash-length distribution,
  the four queues and an `OWNER BLOCK` per owner - **byte-identical to
  the engine's tool on the same snapshot**, tabs and column widths
  included.
- **Self-relative queues, and the offset the tool does not print.**
  Every pointer is a byte offset from the start of the table (`SRQ_PTR`,
  que.h:108) because each process maps the region elsewhere. A queue
  node sits INSIDE its block, so `prt_que` prints
  `srq_forward - offsetof(own, own_lhb_owners)` - the BLOCK. On a live
  table the queue held 78408 and the tool printed 78392: sixteen bytes,
  and without them a dump refers to nothing.
- Owner blocks with their three queues (granted, blocking, pending), the
  process block behind each owner, and the `Alive`/`Dead` check - the
  engine's `kill(pid, 0)` becomes a `/proc/<pid>` lookup, which answers
  the same question for the only processes this table can hold.

### Fixed
- **The counter run hid three wrong offsets behind zeros.** `lhb` has
  eleven `FB_UINT64` counters, then `lhb_operations[LCK_MAX_SERIES]`,
  then seven more. My first guesses for `Rejects`, `Blocks`,
  `Deadlock scans` and `Deadlocks` were all four wrong, and three still
  printed a plausible `0` on a quiet server. Only `Deadlock scans` -
  whose wrong offset read into the hash table - printed garbage and gave
  it away. A field that is usually zero is a field whose offset is
  usually untested.
- **A near-miss in a statistic is a real failure.** `lhb_hash` sits after
  `srq lhb_data[LCK_MAX_SERIES]`; with its offset wrong the distribution
  came out *nearly* right - 53 chains of length one where the engine
  counted 52 - with a maximum chain length of 131072, which is not a
  plausible bucket. Nobody reading the dump would have noticed the 53.

### Guarded
- The comparison is made on a SNAPSHOT (`cp` the file, then
  `fb_lock_print -f`), because reading live shared memory twice gives two
  different tables - `Enqs` and `Acquires` move between the readings.
- Queue walks are bounded by the table's own size and stop on a
  self-pointing node: a snapshot of live memory can catch a queue
  mid-update, and a dump must still terminate.
- `own_flags`'s offset depends on libc (`event_t` embeds a
  `pthread_mutex_t` and a `pthread_cond_t`), so a lock table is not
  portable across builds. `shm::EVENT_T_SIZE` is that assumption, alone
  and labelled.
- Lock blocks, request details, the history ring and the wait-for cycles
  (`-l`, `-r`, `-h`, `-w`) stay unconverted; writing to the table stays
  out entirely.

## 2026-07-30 — fire-crab-svc slice 2: gstat asks fire-crab for statistics

### Converted
- **A service ACTION, end to end.** `isc_action_svc_db_stats` with
  `isc_spb_sts_hdr_pages`: the engine's own `gstat`, pointed at
  fire-crab's service manager, now prints a database's header
  statistics that fire-crab computed from the file and streamed back —
  and the gate requires that text to be IDENTICAL to what the same
  `gstat` prints when it reads the file itself.
- **`gstat -h`'s report text** (`fire_crab_ods::header_report`, the
  conversion of `PPG_print_header`, ppg.cpp:56-287), which needed three
  details a converter can easily get backwards:
  - **`Flags` is the PAGE's flags** (`hdr_header.pag_flags`, usually 0),
    not `hdr_flags`. The interesting bits come out below as
    `Attributes`. Printing `hdr_flags` there gives 18 where gstat gives 0.
  - **The `Attributes` label is unconditional, its value is not**: the
    label goes out with no newline and only an existing attribute adds
    text and the line break, so a database with none leaves the line
    dangling. The gate keeps a `gfix -w async` database to cover exactly
    that.
  - **`Database dialect 1` means "no dialect information in the
    header"** — the absence IS the answer (ppg.cpp:81-87).
- **The header fields that report needs**, new in the ODS decoder: the
  implementation triple (`hdr_db_impl` through `DbImplementation`'s
  hardware/OS/compiler NAME TABLES — an index into a list, so the tables
  are part of the format), the creation date, the shadow count, the
  crypt plugin name, and the **variable header clumplets** after the
  fixed part (`hdr_data` at offset 148, `<type><length><data>` until
  `HDR_end`) where the sweep interval, the backup difference file and
  the replication sequence live.
- **The output stream, and the strangest law in this subsystem.**
  `isc_info_svc_line` returns the bytes up to and including the newline
  with **the newline replaced by a space** (svc.cpp:2404, comment and
  all), so a blank line arrives as a single space — `3e 01 00 20 01` —
  and "nothing" is reserved: a ZERO-length item is end-of-stream.
  `isc_info_svc_to_eof` returns the raw bytes, newlines intact. Both
  conventions were read off the live engine's wire with
  `fcsvc stats --raw` BEFORE being implemented, and the gate compares
  the engine's bytes with fire-crab's for the same poll.
- **The real `SpbStart` grammar**: a per-(action, tag) framing table
  (`ClumpletReader::getClumpletType`), because a start SPB mixes
  2-byte-length strings with bare 4-byte integers and nothing in the
  bytes says which is which. An unknown pair is refused rather than
  guessed — guessing a length turns the next tag into data.
- A service session is **stateful**: start, then poll until the stream
  ends. The server now holds that output per connection.

### Guarded
- **The engine's own validation, with the engine's own code.** `-h`
  combined with any other analysis is refused — *"option -h is
  incompatible with options -a, -d, -i, -r, -schema, -s and -t"*, gstat
  message 38, arriving as gds **336920614** (facility-coded, not an
  `isc_*` number). fire-crab converts the rule and refuses the same
  combinations with the same code; the check runs BEFORE fire-crab's own
  capability check, so a malformed request gets the engine's answer
  rather than "fire-crab cannot do that".
- Statistics fire-crab cannot compute (data pages, index pages, record
  versions, encryption, the log) are refused with `isc_wish_list`, and
  the gate requires the REAL server to PERFORM the same request — so the
  refusal is provably ours and not the request's. An empty section would
  have read as "this database has no data pages".
- The service timestamps fire-crab prints are UTC where the engine
  prints the server's local time. Stated in the code and in the docs
  rather than faked; the gate compares the report, not gstat's own
  timestamp lines.

## 2026-07-29 — fire-crab-pio slice 1: the floor, and the last planned row

### Converted
- **A NEW CRATE for `src/jrd/os/posix/unix.cpp`** — the `PIO_*` layer
  every page read and write passes through. Very little code, and
  everything above it assumes all of it:
  - `offset = page * page_size` (`seek_file`), ABSOLUTE, with no
    rebasing — because **Firebird 6 has no multi-file databases**.
    `jrd_file` is one descriptor: no chain, no `fil_min_page`, no
    `fil_max_page`, and `PageSpace` holds a single file. A converter
    carrying an older engine's file chain would subtract a base that no
    longer exists and place every page in the wrong spot. Converting the
    current engine means converting its absence.
  - `PIO_get_number_of_pages` = `file_size / page_size`, INTEGER
    division: a trailing partial page is invisible, not rounded up and
    not an error. Which is why a healthy database's length is a whole
    number of pages — a check fire-crab adds, since the division alone
    hides a truncation.
  - `openFile`'s three flags, and the finding that **Forced Writes is an
    OPEN MODE**: `SYNC` in the open flags, decided from
    `hdr_force_write` (header offset 22), not an fsync after each write.
    That is why changing it at runtime reopens the file, and why
    `PIO_force_write` FLUSHES FIRST when switching it on — the pages
    already in the OS cache were written under the old promise.
  - `PIO_extend`'s fallocate arithmetic, and `PIO_init_data`'s floor: it
    never writes below PAGE 8, which holds the header, the first PIP and
    the first pointer page. fire-crab refuses such a request instead of
    silently returning zero.
- **The lock law, which explains this project's own foundations.**
  `lockDatabaseFile` flocks the whole file — `LOCK_EX` when
  `getServerMode() == MODE_SUPER` — and reports a busy lock as
  `isc_already_opened`, the *"Database already opened with engine
  instance"* error this repository has now hit twice. fire-crab's readers
  take NO lock, which is exactly what lets every differential here read a
  database the server holds open; the gate proves both halves at once
  (BUSY while attached, and a successful read at the same moment).

### Guarded
- A page past the end of the file is an ERROR, never a zero-filled
  buffer. Zeros for a page that does not exist are indistinguishable,
  one layer up, from a page that legitimately holds zeros.
- O_DIRECT is reported but not applied: it requires every buffer, offset
  and length aligned to the device block size, which this reader does not
  guarantee. Stating the law without obeying it beats pretending.
- Shadowing, nbackup difference files, raw-device page counts (an ioctl,
  not `stat`) and the Windows half of the layer stay unconverted.

### Fixed (in the gate, before it could lie)
- The growth phase inserted its rows with a 4000-level recursive CTE.
  Firebird caps recursion at 1024, so the insert failed silently and the
  gate then "verified" a page count that had not moved — three identical
  checks wearing different labels. Now the generator cross-joins a
  500-level recursion, and the gate ASSERTS that the file grew
  (313 → 401 pages for 12 000 rows) before trusting the comparisons.

### Milestone
- With this row, **every subsystem in `docs/subsystem-map.md` has a
  converted first slice with a live differential**. That is breadth, not
  completeness: what remains is depth inside each row, and the frontier
  paragraph on each row says what.

## 2026-07-29 — fire-crab-svc slice 1: the engine's own fbsvcmgr, on both sides

### Converted
- **A NEW CRATE for `src/jrd/svc.cpp`** — the Services API, which is a
  second protocol living inside the first: a client attaches to the name
  `service_mgr` instead of a database, and from then on every request
  and every answer is a byte buffer of tagged items. No statements, no
  BLR, no rows. `gbak`, `gfix`, `gstat`, `nbackup`, `fbsvcmgr` and every
  driver's service class are all this one interface, so converting the
  buffers converts the tools.
- **The four grammars the same-looking bytes follow**
  (`ClumpletReader`'s kinds, ClumpletReader.cpp:262-310): the attach SPB
  is TAGGED with 1-byte lengths, the query's "send" items carry 2-byte
  lengths except the control codes which stand alone, the "receive"
  items are bare tags with no lengths and no terminator, and a start SPB
  is a state machine keyed by its action byte. Read a send buffer as an
  attach buffer and a length becomes a tag.
- **The two answer shapes, chosen per item.** Strings go through
  `INF_put_item` (`[tag][u16 LE len][bytes]`), numerics through
  `ADD_SPB_NUMERIC` (`[tag][4 bytes LE]`, no length at all). NOTHING in
  the bytes says which, so `item_is_numeric` carries that knowledge,
  read off which macro svc.cpp uses at each site.
- **The `isc_info_svc_svr_db_info` cluster**: a BARE opening tag
  (svc.cpp:1163 writes `*info++ = item`), then `isc_spb_num_att` and
  `isc_spb_num_db` as numerics, then a `isc_spb_dbname` string per
  database, closed by `isc_info_flag_end`. The old hand-rolled responder
  did not answer this item at all; `fbsvcmgr -info_svr_db_info` now
  works against fire-crab.
- **fire-crab's own service client** (`fcsvc`): op_connect with SRP
  (through `fire-crab-auth`), `op_crypt` Arc4, then op_service_attach /
  op_service_info / op_service_detach against a live server. A client
  that declares the wire-crypt stance ENABLED and then sends plaintext
  is refused by the default server with `isc_miss_wirecrypt` (335545065)
  — the declaration is a promise.

### Fixed
- **The truncation boundary was off by one, and the engine said so.**
  `INF_put_item`'s room test is `ptr + length + 4 >= end` — a `>=`, so
  the last byte of the client's buffer is never used and an n-byte
  answer needs n + 5. The first implementation used `>` and fit an
  answer the engine would have truncated. Caught by asking the LIVE
  server for its 35-byte version banner with a 39-byte buffer (it
  answers `isc_info_truncated`, `isc_info_end`) and a 40-byte one (it
  answers the string). The numeric path's `ck_space_for_numeric` really
  does use a strict `>`, one byte apart from the string path's; both are
  converted as written rather than unified.

### Guarded
- **A service ACTION is refused, where it used to be acknowledged.**
  `op_service_start` answered a clean `op_response` with the comment
  "acknowledge so the client does not desync" — but a clean response to
  a backup request means "done": the client then polls an empty output
  stream and reports a successful backup that never happened. Now
  `fbsvcmgr` prints *"feature is not supported"* (`isc_wish_list`) for
  `action_db_stats` against fire-crab and the real statistics against
  the engine, and the gate requires exactly that pair.
- **An unimplemented info item refuses the whole query**, because that
  is what the engine does: `query2`'s `default:` arm is
  `status << Arg::Gds(isc_wish_list)`, not a marker and not silence.
  Both servers refuse `isc_info_svc_get_license` with the same
  335544378. Skipping the item would be worse than either — the client
  would read the NEXT item's bytes as this item's answer.
- The actions themselves (gbak/gfix/gstat behind an SPB) and the
  `isc_info_svc_line`/`to_eof` output stream stay unconverted, as
  constants only.

### Fixed (the auth gate, from re-running it)
- `qa/auth-srp.sh` read the security database by copying the file and
  waiting for the user it had just written to APPEAR. Existence is not
  freshness: on a re-run the name already existed, so the copy returned
  the PREVIOUS run's row and the gate reported a verifier mismatch that
  was really a race (the engine writes the data page before it flips the
  TIP, and the security database is written by an attachment the engine
  caches). Now every user carries the run's pid, so existence does imply
  freshness, and after an ALTER the gate waits for the SALT to change -
  a signal that is not the answer being checked. Waiting for "the
  verifier matches" would have been a gate that agrees with itself.

## 2026-07-29 — fire-crab-auth slice 1: the engine's own verifiers as the oracle

### Converted
- **A NEW CRATE for `src/auth/SecureRemotePassword`** — and the split is
  the engine's own: `src/remote/` never authenticates, it CARRIES
  opaque blobs to a named plugin (`Srp256`, `Srp`, `Legacy_Auth`) and
  asks whether it is satisfied. So SRP and the from-scratch
  SHA-1/SHA-256/bignum/Arc4 under it moved out of `fire-crab-wire`
  into `fire-crab-auth`, where one implementation now serves four
  roles: CLIENT (fire-crab logs in to the engine), SERVER (`fcwire
  serve` accepts node-firebird, isql and the OO drivers), USER MANAGER
  (the verifier `CREATE USER` stores — new in this slice), and ORACLE
  (`fcauth`).
- **Both plugin variants.** `Algo::{Srp, Srp256}` parameterizes exactly
  what the engine parameterizes — the proof hash and nothing else
  (`RemotePasswordImpl<SHA>::makeProof`, srp.h:134). The scramble u,
  the user hash x and the session key K = SHA1(S) are SHA-1 in both
  (srp.h:91), so Arc4 is keyed by 20 bytes either way.
- **The verifier half.** `compute_verifier` is
  `RemotePassword::computeVerifier` (srp.cpp:103) — v = g^x mod N, the
  bytes `CREATE USER` writes into `plg$srp.plg$srp` beside a random
  salt — and `SrpVerifier::from_stored` is the engine's server path,
  which holds only `(salt, v)` and never a password.
- **The differential is the ENGINE'S OWN STORED BYTES.** The engine
  computed those verifiers; fire-crab recomputes them from the same
  password and must reproduce them exactly, through `ALTER USER`
  re-salting and all. Reading them needs no SQL and cannot use it:
  `databases.conf` ships the `security.db` alias with
  `RemoteAccess = false`, and a direct attach collides with the running
  server — so `fcauth stored` reads the security database with
  fire-crab's own ODS decoder, as BYTES (`OCTETS` columns, via the new
  `fire_crab_ods::field_bytes`).
- **The live handshake, alone.** `fcauth login` does op_connect →
  op_cond_accept → op_cont_auth against the real server and stops
  before attaching, so an `AUTH OK` means one thing only: the engine's
  own plugin recomputed our proof from its stored verifier and agreed.

### Fixed
- **Every number travels as `BigInteger::getText`, not as padded hex.**
  Our A was 256 hex digits where the engine's client (srp.cpp:110,
  `getText`) sends 255 — no leading zero. The number was right and the
  login worked, but the bytes were not what a real client sends. A, B
  and M are now all `hex_text`. Caught by the cross-implementation
  vectors: node-firebird's independent SRP agreed on the VALUE and
  disagreed on the digits.

### Guarded
- **The one-in-sixteen salt is hunted, not hoped for.** The salt is
  stored as 32 raw bytes and sent as `getText` (SrpServer.cpp:325), so
  one user in sixteen has a 63-character salt. The gate ALTERs a user
  until the engine hands out such a salt (9–11 tries in practice) and
  then shows that only the minimal form reproduces the stored verifier
  — the padded 64-character form and the raw bytes do not — and that a
  live login as that user still succeeds. Without the hunt the law is
  untested by construction.
- **The engine's refusals are recorded, not papered over.** A default
  `firebird.conf` serves `AuthServer = Srp256` only, so offering just
  `Srp` cannot reach a proof: the gate asserts the engine's own
  `isc_login_error` (335545106) at op_connect and pins the SHA-1
  variant's arithmetic by loopback and vectors instead. Editing the
  server's configuration to make the check pass would be a gate testing
  itself.
- Legacy_Auth (DES over an 8-character password), the ChaCha wire-crypt
  plugins, cleartext `isc_dpb_password` attach and identity MAPPING stay
  unconverted — the first would add a weak path for no differential
  value, the rest are separate subsystems.

## 2026-07-29 — fire-crab-evt slice 1: an event is a counter

### Converted
- **A NEW CRATE for `src/jrd/event.cpp`** — and the insight the whole
  surface follows from: an event is not a message but a COUNTER
  (`evnt_count`, event.h:105), while a client's interest carries the
  count it has already seen (`rint_count`). From that alone:
  delivery is COMMIT-TIME; ROLLBACK swallows posts because they were
  never counted; several posts of one name COALESCE into ONE delivery
  carrying the new counter (a client learns "it happened, and the
  counter is now N", never "here are three messages"); a fired
  interest comes DOWN until the client re-queues; and a fresh
  interest below the current count fires AT ONCE, which is exactly
  how a subscribing client learns its baseline.
- **The differential is SEMANTIC, and it uses the paper's own
  sample**: `samples/nodejs/events.js` prints those facts against a
  real server over a real auxiliary connection, `fcevt replay` prints
  them from the converted table, and the gate asserts they agree —
  matching on the counter DELTA, the invariant that survives a
  database's own history where absolute counters do not.

### Guarded
- The shared-memory arena (self-relative queues, process and session
  blocks, the watcher thread) and the wire delivery path (the
  auxiliary connection carrying op_event) are transport and stay
  unconverted; cross-process posting and the AST callback are named
  for later. Gate: `qa/evt-semantics.sh` (4 checks); 6 unit tests;
  287 workspace tests.

## 2026-07-29 — fire-crab-opt slice 7: the cost model closes, on fresh statistics

### The experiment that cracked it
- Slice 6 left a refusing band and a puzzle: the 6×6 grid's shape
  looked arbitrary. Running `SET STATISTICS` on every index and
  re-probing changed the WHOLE grid — and the new one is exactly what
  the engine's formulas predict. The bands were never the law; they
  were the formulas' behaviour on STALE statistics.

### Converted
- **Index selectivity from the catalog** (`RDB$INDICES.RDB$STATISTICS`
  — the number `SET STATISTICS` refreshes, 1/distinct-keys).
- **The cost arithmetic itself**: an indexed retrieval costs
  `DEFAULT_INDEX_COST` (3) plus `selectivity × cardinality` for the
  index scan and the same again for fetching the records
  (Retrieval.cpp:1147 and :384); a nested loop pays that per outer
  row (InnerJoin.cpp:192); a hash pays the inner's unfiltered scan,
  the hashing at MEMCOPY + HASHING (0.5 each), and per outer row a
  probe plus match copies (InnerJoin.cpp:229). The engine takes the
  cheapest of {loop either way, hash} — and `avoidHashJoin`
  (InnerJoin.cpp:217) removes the hash entirely when a side looks
  empty or single-rowed at prepare time, because the engine
  distrusts its own cardinality there.
- **With fresh statistics the model is EXACT: all 36 grid cells**,
  including the diagonal's hashes, both swap directions, and the
  tie-break where an EMPTY index looks cheaper than a one-row one.

### Guarded
- A ZERO selectivity on a POPULATED index means the statistics were
  never computed for the data present; the engine keeps costing with
  internal state this crate has not converted, so fcopt refuses and
  says so — `SET STATISTICS makes it plannable`. Gate phase 4 is the
  same grid left stale: 4 exact, 32 refused, ZERO wrong. Gate:
  `qa/opt-plans.sh` 67 → 68 checks across four databases; 281
  workspace tests.

## 2026-07-29 — fire-crab-opt slice 6: the cost model, as far as the engine's own formulas take it

### Converted
- **The engine's CARDINALITY ESTIMATE** — `DPM_cardinality`
  (dpm.epp:262), line for line: count the relation's data pages;
  walk to the first non-secondary page holding primaries and take
  its record count and compressed length; with exactly ONE data page
  the count is EXACT ("too imprecise to be useful, therefore rely on
  the record count"); otherwise
  `dataPages * (page_size - DPG_SIZE) / recordSize`, where
  recordSize rounds the average compressed record plus its header to
  ODS alignment and adds the slot and SPACE_FUDGE. Never below
  MINIMUM_CARDINALITY. It reproduces the engine's imprecision
  faithfully — 500 rows estimate as 628, 3000 as 3770 — which is the
  point: cost decisions are made on THESE numbers, not on true
  counts.
- **The join decision's cardinality BANDS**, mapped by probing a
  6×6 grid of table sizes against the live optimizer: a TINY driver
  (≤ 1) keeps SQL order — the engine is deliberately pessimistic
  about a relation that "looks empty during preparation"
  (InnerJoin.cpp:217) — a TINY inner side makes it SWAP, and once
  BOTH sides are large the HASH wins. **And hash joins have an order
  too**: the LARGER stream is listed first because it PROBES while
  the smaller is hashed into the table (probed — the plan text swaps
  with the sizes).
- **The band in between refuses**, naming both cardinalities: that is
  where `hashCost <= loopCost` turns on index retrieval costs from
  `Retrieval.cpp`, which this slice does not convert.

### Guarded
- Gate phase 3 is the whole 6×6 GRID, and its assertion is the
  property that matters for a partly-converted cost model: **29 of
  36 cells planned exactly, 7 refused, ZERO wrong**. Exactness where
  it knows, silence where it does not. Gate: `qa/opt-plans.sh` 66 →
  67 checks across three databases; 281 workspace tests.

## 2026-07-29 — fire-crab-opt slice 5: the cost boundary, measured and enforced

### The finding
- Slices 1-4 verified their rules on EMPTY tables, and the rules are
  right there. On a POPULATED database they are not: with 3000 rows
  against 5, the engine drives the SMALLER stream regardless of SQL
  order; with 3000 against 50 it abandons the nested loop for a HASH
  JOIN even though BOTH sides are indexed (3000 x 600 and 3000 x
  2500 likewise). fcopt would have printed a confident nested-loop
  plan where the engine hashes — a wrong answer the gate could not
  see, because every table in it was empty.

### Converted
- **The boundary is now MEASURED, not assumed.** `row_count` reads
  each joined stream's committed rows through
  `ods::count_primary_records`, and a join whose streams hold ANY
  rows is REFUSED with its cardinality in the message: the decision
  there belongs to a cost model this crate has not converted.
  Single-table access paths stay unconditional — verified structural
  at three thousand rows, including a predicate on a column with one
  distinct value still taking its index.
- **The gate grew a second phase on a populated database**: the
  single-table plans that must still match with data, and the
  populated joins where fcopt refuses — each refusal RECORDING the
  engine's own plan beside it, so the frontier is documented with
  evidence rather than asserted.

### Guarded
- Cost/selectivity arithmetic (cardinality-driven driver choice,
  hash-versus-loop) remains the crate's named frontier — now with
  probe data attached. Gate: `qa/opt-plans.sh` 58 → 66 checks across
  two databases; 281 workspace tests.

## 2026-07-29 — fire-crab-opt slice 4: equivalence classes

### Converted
- **The reordering slice 3 refused.** Every equi-join predicate
  feeds an EQUIVALENCE CLASS — `D.Z = B.UID` and `A.ID = B.UID` put
  A.ID, B.UID and D.Z in one class — and a stream is reachable when
  it has an index on a column of a class it SHARES WITH AN
  ALREADY-PLACED stream. The engine tries drivers in SQL order and
  keeps the rest in SQL order, which is exactly why an unindexable
  link ends up DRIVING: no arrangement starting anywhere else
  completes. Four probed shapes, all four now planned identically.
- **The order transfers through the class too**: `ORDER BY B.UID`
  navigates A's index on A.ID, because the class proves them equal.
- **One planner for all inner joins.** The two-stream swap turned
  out to be the same rule with n = 2, so plan_join now delegates to
  the general planner and keeps only what is genuinely its own: the
  HASH fallback (the general planner's "no arrangement" answer) and
  the OUTER-join case, whose preserved side cannot be reordered.
- Type families gate CLASS MEMBERSHIP now, not just the two-stream
  key: an equality across families proves nothing an index can use,
  so the VARCHAR = INTEGER join still hashes.

### Guarded
- Outer joins in chains, unions, subqueries, cost/selectivity.
  Gate: `qa/opt-plans.sh` 54 → 58 checks (the slice-3 refusal became
  five checks); 281 workspace tests.

## 2026-07-29 — fire-crab-opt slice 3: compound indexes and three-stream chains

### Converted
- **Compound-index matching, by the LEADING-SEGMENT rule**: an
  `(X, Y)` index serves a predicate on X (alone or with anything
  else) but NOT one on Y alone — probed, and the same prefix rule
  governs navigation: `ORDER BY X` and `ORDER BY X, Y` both ride
  the index, while `ORDER BY X, Z` and `ORDER BY Y` sort. Multi-
  column ORDER BY is therefore no longer refused outright — it is
  navigable exactly when it is an index PREFIX with matching
  directions.
- **Chains of three or more streams**: every stream after the first
  reaches its rows through an index on ITS side of ITS OWN ON
  clause, the driver keeping its filter/order access.

### Guarded — with the reason named
- The engine REORDERS a chain whose link is unindexed by deriving a
  new equality through an EQUIVALENCE CLASS (`D.Z = B.UID` and
  `A.ID = B.UID` give `D.Z = A.ID`, and it drove from D). This
  slice refuses that shape rather than guessing at a derivation it
  has not converted — the gate pins the refusal beside the engine's
  plan so the frontier is documented rather than implied. Outer
  joins inside chains likewise. Gate: `qa/opt-plans.sh` 42 → 54
  checks; 281 workspace tests.

## 2026-07-29 — fire-crab-opt slice 2: join plans, the swap, and the hash

### Converted
- **Two-stream join plans** — `PLAN JOIN (<driver>, <inner> INDEX
  (...))`, streams named by their ALIAS when the query gives one.
  The decision the engine makes and this slice now makes: the inner
  stream must reach its rows through the join key's index, so the
  optimizer **SWAPS the SQL order** when only the FIRST stream's key
  is indexed (`T A JOIN U B ON A.ID = B.UA` plans as
  `JOIN ("B" NATURAL, "A" INDEX (IDX_T_ID))`).
- **The hash fallback** (FB5+): when NEITHER key is indexed the
  engine hashes — `PLAN HASH ("A" NATURAL, "B" NATURAL)` — but an
  OUTER join keeps its nested loop, because the preserved side must
  drive and cannot be swapped away. Both probed, both converted.
- **Type families gate index use**: a `VARCHAR = INTEGER` join
  hashes even though one side is indexed. The bug this caught in
  passing is worth the note: catalog `RDB$FIELD_TYPE` codes and ODS
  DESCRIPTOR dtypes are DIFFERENT NUMBERINGS (37 means VARCHAR in
  one and nothing in the other), and mixing them made a VARCHAR look
  numeric.
- **The driving stream keeps its own access**: a WHERE filter gives
  it INDEX, a navigable ORDER BY gives it ORDER (and cancels the
  SORT), else NATURAL. A conjunct with BOTH sides qualified is the
  JOIN KEY, not a filter — the comma-join form carries its join
  predicate in the WHERE.

### Guarded
- Three-plus-stream chains, ORDER BY on the non-driving stream
  (which the engine answers through equivalence-class reasoning),
  unions and subqueries. Gate: `qa/opt-plans.sh` 31 → 42 checks;
  280 workspace tests.

## 2026-07-29 — fire-crab-opt slice 1: the optimizer's access paths, and oracle number five

### Converted
- **A NEW CRATE for the optimizer** — and with it, ORACLE NUMBER
  FIVE. `SET PLANONLY ON` makes the engine PREPARE a statement and
  print the plan it chose, without executing anything: a complete,
  textual, side-effect-free statement of the optimizer's decision.
  `fcopt plan <db> "<sql>"` prints the same line for the same
  statement, and the gate diffs them.
- **The rules, every one probe-found**: NATURAL when nothing is
  index-matchable — including the OR law (one unmatchable branch
  spoils the whole clause, while an AND keeps its matchable half);
  INDEX (a, b, ...) in INDEX-ID order for matchable conjuncts
  (`=`, ranges, BETWEEN, IS NULL, STARTING WITH, prefix LIKE — but
  not `<>`, IS NOT NULL or a leading-wildcard LIKE); ORDER \<idx\>
  — navigation instead of a sort — only when the ORDER BY column's
  index DIRECTION MATCHES (the engine took the descending twin for
  DESC and fell to a sort when none existed) and any predicate
  rides that same index; SORT (...) wrapping otherwise. The select
  list provably does not influence the plan.
- One parse law the gate taught immediately: **BETWEEN's `AND` is
  not a conjunction** — the naive split cut a predicate in half.

### Guarded
- Joins, unions, subqueries, multi-table FROMs, multi-column ORDER
  BY, compound-index matching — and COST/SELECTIVITY arithmetic
  explicitly: where the engine's choice depends on statistics
  rather than structure, this slice refuses rather than guesses.
  Gate: `qa/opt-plans.sh` (31 checks); 4 unit tests; 280 workspace
  tests.

## 2026-07-29 — fire-crab-exe slice 16: blr_recurse — the executor runs the recursions

### Converted
- **`blr_recurse`**, one slice after the compiler learned to emit
  it: the context, the secondary recursive-context byte, the ANCHOR
  branch (a real rse + map) and the STREAM-LESS recursive branch
  whose boolean and map read the recursion's own output by fid.
- **The fixpoint**: the anchor seeds the output, then each wave's
  rows are bound at the recursion's own context and fed through the
  recursive branch, breadth-first, until a wave yields nothing —
  with the engine's depth cap (1024) as an ERROR rather than a
  hang. Multi-column recursions work by construction (the maps are
  positional), and the recursion tower's framing law had to be
  learned the hard way: it is TWO rses deep and the inner one
  DOES close with its own end, unlike the union and window towers.
- **Over the wire**: recursive procedures now serve BLR-first —
  `SELECT * FROM <recursive proc>` and a multi-column recursion
  both node-verified against the engine (the source interpreter
  never learned WITH RECURSIVE at all).

### Guarded
- Gates: `qa/exe-run-blr.sh` 111 → 115, `qa/serve-real-exeproc.sh`
  10 → 12; psql 55, nofallback 54; 276 workspace tests.

## 2026-07-29 — fire-crab-dsql slice 47: multi-column recursive ctes

### Converted
- **Multi-column recursive ctes** (flip seventy-one — the slice-45
  refusal): per-column anchor and recursive item lists, the outer
  select reading each column's fid, and column references
  resolving to their DECLARED POSITION in the cte's list rather
  than a fixed slot.
- **The unification law, refined by the probe: it is PER COLUMN.**
  A two-column recursion where one column steps (`N.ID + 1`) and
  the other rides plain (`N.AMT`) stores `cast(int64)` on the FIRST
  anchor item only — the sibling stays bare, both inside one map.
  Four appearances now (CASE, unions, single-column recursion, and
  here), each narrowing the rule: the promotion belongs to the
  COLUMN whose own branches disagree, not to the union.

### Guarded
- Outer ORDER BY over a recursion, undeclared cte columns. Gates:
  proc 274 → 278 (mixed stepping columns and a no-arithmetic
  two-column recursion pinned), view 128, exe 111, trig 48, field
  39; 74 dsql tests; 396 pins; 276 workspace tests.

## 2026-07-29 — fire-crab-blb slice 4: stream blobs, and a one-way differential

### Converted
- **Stream-blob creation** (`create_stream_blob`, `fcblb write ...
  0`): content rides RAW — no `[u16 length]` frames at all — with
  `rhd_stream_blob` set, `blh_count` 1 and `blh_max_segment` the
  whole length (a stream blob is "one segment" by bookkeeping).
  Level selection, page chunking and the record's bid are the
  shared path; only the framing differs.
- **A one-way differential, named as such.** Stream blobs arrive
  from the API's BPB (`isc_bpb_type_stream`), never from SQL — the
  probe confirmed the engine stores an SQL literal blob SEGMENTED
  (stream flag 0), so the engine cannot be made to WRITE one
  through isql. The gate therefore runs the direction that exists:
  fire-crab writes, the ENGINE reads every byte back (25 B, 8500 B
  and 120 KB, level 0 and level 1) — and the unframed content must
  not be mistaken for frames, which a segmented reader would turn
  into garbage. gfix and gbak still bless the file.

### Guarded
- The BPB parameter surface (requested type/charset
  transliteration) remains the crate's only named item. Gate:
  `qa/blb-levels.sh` 17 → 20 checks; blb-gc 5; 274 workspace tests.

## 2026-07-29 — fire-crab-exe slice 15: GEN_ID, with the persistence boundary drawn

### Converted
- **GEN_ID / NEXT VALUE FOR** (`blr_gen_id` 101 with a step
  expression, `blr_gen_id2` 210 with the sequence's own increment
  from RDB$GENERATORS): read-and-advance through an IN-MEMORY
  overlay — consecutive reads in one execution see each other's
  steps, the file is never written. The persistence boundary is
  drawn explicitly, in three places: fcexe documents itself as a
  non-persisting harness; the parsed Request carries a
  `uses_generators` flag; and the WIRE server excludes
  generator-writing requests from the BLR path, letting its
  persisting interpreter (the GenIdIncrement machinery) serve them
  — correctness over adoption.
- **The restart-paired gate protocol**: a generator-advancing body
  cannot use the standard check (each side's run steps the
  sequence), so the gate RESTARTS the sequence before each side —
  engine rows, restart, fcexe rows — and both count 2, 4, 6, 8, 10
  in lockstep.

### Guarded
- Gate: `qa/exe-run-blr.sh` → 111 checks (the GEN_ID refusal
  flipped to two restart-paired checks); serve-real exeproc 10,
  psql 55, genstep 11 intact; 274 workspace tests.

## 2026-07-29 — fire-crab-lck slice 3: knock events and lock timeouts

### Converted
- **Blocking-AST knocks as events**: a freshly parked request posts
  a knock to every owner standing in its way — deduplicated per
  (owner, lock), carrying the wanted mode — and `take_knocks`
  drains an owner's queue. The classic protocol is unit-pinned:
  holder reads the knock, downgrades, the waiter grants on the
  regrant sweep. The decision half of the AST is now consumable
  data; delivery remains transport.
- **Lock timeouts**: pending requests may carry a DEADLINE tick
  (`enqueue_deadline`), and `expire(now)` brings every overdue
  parked request down — leaving no trace, like a NO WAIT reject —
  returning who timed out where. The live differential is gate
  phase 5: A holds PW, B waits with `SET TRANSACTION WAIT LOCK
  TIMEOUT 2`, and the ENGINE expires the wait with "lock time-out
  on wait transaction" while A still holds — the same expiry the
  crate's unit test pins, deadline-less waiters unaffected.

### Guarded
- Series semantics and the cross-process dump differential remain.
  Gate: 5 phases; 13 unit tests; 272 workspace tests.

## 2026-07-29 — fire-crab-dsql slice 46: the unification law converted, PLAN ORDER

### Converted
- **Union type-unification** (flip sixty-nine — the law the gate
  found in slice 44, converted): one arithmetic branch (`+`/`-`/`*`
  with an integer literal) types the union int64 — dialect-3
  integer arithmetic is width-independent, so the typing is
  CATALOG-FREE — and every PLAIN branch wraps in `cast(int64)`.
  The slice-44 named refusal flipped to a live check; a three-way
  union mixing `+ 5`, a plain column and `- 1` (with a parameter in
  a branch WHERE) pins the general shape.
- **PLAN (tbl ORDER idx)** (flip seventy): `blr_navigational`
  (0x8F) + ONE counted index name — no count byte, unlike
  blr_indices — and a probe-found engine rule: the plan is only
  legal beside a MATCHING ORDER BY ("index cannot be used in the
  specified plan" without it).

### Guarded
- DIVISION in union branches (scale-rule promotion), field-by-field
  branch arithmetic. Gates: proc 271 → 274, view 128, exe 110, trig
  48, field 39; 72 dsql tests; 395 pins; 272 workspace tests.

## 2026-07-29 — fire-crab-blb slice 3: blob GC and the blob crash workload

### Converted
- **The blob GC differential** (`qa/blb-gc.sh`): fcblb writes a
  level-0 and three level-1 blobs with their records; the ENGINE
  deletes two rows, commits, and runs its own garbage collector
  (`gfix -sweep`) over the fire-crab-written file. The dead rows'
  blobs die with them: validation silent, the survivors read in
  full through BOTH readers — and the TEETH count PIP free BITS,
  which rose by exactly the dead blobs' fifty pages. (A sweep that
  "worked" but freed nothing would pass a validity-only check; and
  the pip_used counter proved unreliable for this — the BITMAP is
  the allocation truth.)
- **The blob crash workload** (`fccch crash-matrix ... blob`): rows
  referencing fresh level-1 blobs written through fire-crab-blb's
  own path. Fourteen writes — header, NINE blob pages, data, pip,
  pointer, tip — with the blob-before-data edge finally carrying
  real weight: a record's bid never names a blob whose pages are
  not on disk. All fifteen careful prefixes engine-valid; the
  naive order breaks at twelve.

### Guarded
- Stream-blob creation and the bpb surface remain named. Crash
  harness now FOUR workloads; 270 workspace tests.

## 2026-07-29 — fire-crab-exe slice 14: EXECUTE PROCEDURE adopted, runtime errors surfaced

### Converted
- **EXECUTE PROCEDURE, BLR-first** — at BOTH wire sites: the
  OP_EXECUTE arm isql drives and the op_execute2 arm the OO clients
  drive (the second was found the honest way: the first gate run's
  node call died on it). Semantics are the engine's: a selectable
  body answers its FIRST suspended row, a non-suspending one its
  final output state — the executor runs the whole (read-only) body
  and the wire layer picks the row, observationally identical.
- **Runtime errors surface as SQL errors.** The BLR path now
  distinguishes three outcomes: OUTSIDE the surface (silent
  fallback to the interpreter, as before), ROWS, and RUNTIME error
  — divide-by-zero and overflow ship the engine's own vectors to
  the client instead of falling back. A body that fails must FAIL:
  an interpreter that answered rows there would mask the engine's
  behavior. The gate holds `SELECT * FROM PW8` (a divide-by-zero
  body) erroring on BOTH sides.
- Gate helper fix with a lesson attached: node-firebird returns an
  OBJECT for EXECUTE PROCEDURE, an array for SELECT — the gate's
  row printer assumed arrays and manufactured CONN_ERR.

### Guarded
- Gate: `qa/serve-real-exeproc.sh` 7 → 10 checks; regressions psql
  55, modifiers 41, nofallback 54; 270 workspace tests.

## 2026-07-29 — fire-crab-exe slice 13: the wire adoption

### Converted
- **The two paths meet.** `SELECT FROM <procedure>` over the wire
  now serves BLR-FIRST: the server reads the stored
  RDB$PROCEDURE_BLR — the same bytes fcdsql matches byte-for-byte
  and the engine itself executes — parses it in fire-crab-exe's
  surface, and takes the suspended rows straight from the
  message-1 sends. Anything outside the surface falls back to the
  source interpreter unchanged.
- **The payoff**: procedure bodies the interpreter NEVER learned
  now serve over the wire — running-SUM windows, RANK/DENSE_RANK,
  LAG, ROWS BETWEEN frames, correlated EXISTS, FULL JOINs,
  parameterized procedures — each answer node-fetched from fcwire
  and equal to the engine running the same procedure
  (`qa/serve-real-exeproc.sh`, 7 checks, green first run).
- exe's `execute` split into a value-typed core
  (`bind_and_execute` — what the server binds) and the CLI's
  string-parsing wrapper; `procedure_blr` moved to the library.

### Guarded
- EXECUTE PROCEDURE (ProcInvoke) stays on the interpreter — its
  first-suspended-row semantics ride a later slice. Regressions:
  psql 55, modifiers 41, nofallback 54, selectexpr 88, exe gate
  110; 270 workspace tests.

## 2026-07-29 — fire-crab-lck slice 2: teardown, lock data, the blocking set

### Converted
- **Owner teardown** (`purge_owner`): the engine's purge on detach —
  every granted and pending request comes down, each affected lock
  regranting FIFO. Live-verified (gate phase 4): A holds PW, B's
  WAIT reservation parks, A DETACHES WITHOUT COMMITTING — and B
  proceeds the moment the engine's purge fires, the same
  release-all-and-regrant the crate's unit test pins.
- **Lock data words** (`write_data`/`read_data`): `lbl_data` — the
  writer must HOLD the lock, anyone reads, an absent lock reads
  zero. The probe caught the mechanism live: a transaction lock
  carrying `Data: 134` in fb_lock_print on this very box.
- **The blocking set** (`blockers`): the owners whose granted,
  incompatible requests park a waiter — exactly who would receive
  the blocking AST; the decision is now data, the delivery stays
  transport.
- **A SuperServer finding re-scoped the roadmap**: fb_lock_print
  shows NO relation locks — relation arbitration is in-process, the
  shared table carries only cross-process series. The structural
  dump differential is bounded accordingly; reservations remain the
  relation-lock oracle.

### Guarded
- AST delivery, timeouts, series semantics. Gate grew phase 4
  (teardown-unblock); 11 unit tests; 267 workspace tests.

## 2026-07-29 — fire-crab-cch slice 2: the matrix learns indexes and deletes

### Converted
- **The indexed workload**: the crash matrix's inserts now maintain
  T's B-tree per row (the same `btw::insert_index_entry` path the
  wire server drives), so btree pages join the careful-write
  ensemble. The slice-1 matrix had ordered btree-after-data by
  PAGE-NUMBER LUCK; the edge is now law — an index entry names a
  record NUMBER, so the data page holding the record precedes the
  btree page holding the entry. Order: header → data → pip →
  pointer → btree → tip, every prefix engine-valid.
- **The delete workload**: version-chain stubs over the same pages —
  header → data → tip, three writes, and the TIP-last law shows its
  other face: every interrupted prefix answers the ORIGINAL rows,
  the full sequence zero, and the naive order makes rows VANISH
  EARLY (a premature commit flip). The file is never wrong, only
  ever behind — in both directions.
- **The gate caught a workload invalidity**: with an index on the
  table, the plain (un-indexed) insert workload's own END state is
  inconsistent — gfix flagged missing index entries at the full
  prefix. The gate now runs two scratch databases, and the finding
  is documented in it: an insert that skips index maintenance is
  not a valid operation on an indexed table.

### Guarded
- Page DEALLOCATION (the pip-freed-last chain) waits for a
  fire-crab operation that frees pages (sweep). Gate:
  `qa/cch-crash-harness.sh` — 3 workloads × (all-prefixes-valid +
  naive teeth); 267 workspace tests.

## 2026-07-29 — fire-crab-dsql slice 45: recursive ctes

### Converted
- **WITH RECURSIVE** (flip sixty-eight — the transcript banked in
  slice 42, cashed at last): `blr_recurse` carries the context, the
  SECONDARY recursive-context byte (GEN_stuff_context emits both
  when CTX_recursive — the secondary claims the slot BELOW the
  recursion's), and the branch count; the ANCHOR branch is a real
  rse + map with the cte name riding the relation2 alias exactly
  like every inlined cte; the RECURSIVE branch is an rse with ZERO
  streams whose boolean and map read `fid(recurse ctx, 0)`; no
  terminator of its own — the wrapper rse's END closes it. Context
  law: secondary, recursion, anchor claim consecutive slots.
- **The unification law, third appearance**: a `+ 1` recursive item
  types int64 (dialect-3 integer ADD — width-independent, so
  CATALOG-FREE), and the anchor's bare field wraps in
  `cast(int64)`; the no-arithmetic recursion carries no casts. Both
  shapes pinned. Multiplication refuses — its promotion rule
  depends on operand rank.

### Guarded
- Multi-column recursive ctes, a plain cte beside a recursive one,
  outer WHERE over the recursion, `*` in the recursive item. Gate:
  `qa/dsql-proc-blr.sh` 267 → 271 (the slice-42 named refusal
  flipped); 70 dsql tests; 393 pins; 267 workspace tests.

## 2026-07-29 — fire-crab-dsql slice 44: unions as quantified subqueries

### Converted
- **UNION ALL as a quantified subquery's stream** (flip sixty-seven
  — the banked transcript cashed): the union claims the subquery's
  reserved context slot (the slice-38 lookahead law in subquery
  clothing — the reservation must land before any branch stream
  numbers), branches carry rse + positional map at the following
  slots, and the comparison reads `fid(union ctx, 0)`. NOT IN
  negates to ansi_all + neq as everywhere; parameters ride branch
  WHEREs; three-branch unions hold.
- **A law the gate's own battery found**: expression branch items
  UNIFY the union's type — a `* 2` branch promotes to int64 and the
  engine wraps every plain branch in `cast(int64, ...)` — the
  CASE-unification law in union clothing. Named as a refusal with
  the transcript in the gate comment; the same catalog-typing
  boundary as NULLIF applies to FIELD-typed branches, so the
  convertible slice is literal/param-typed unification.

### Guarded
- The DISTINCT union form, EXISTS over a union, derived branches,
  expression branch items (above). Gate: `qa/dsql-proc-blr.sh`
  262 → 267; 68 dsql tests; 391 pins; 265 workspace tests.

## 2026-07-29 — fire-crab-dsql slice 43: the executor's frontier list, cleared

### Converted
- Five flips (sixty-two through sixty-six), every one a shape the
  EXECUTOR's two-arrow gate had named while its compiler half was
  missing: **STARTING [WITH]** (`blr_starting`; NOT keeps a real
  blr_not, like LIKE), **FIRST/SKIP (:param)** (a PARENTHESIZED
  parameter compiles to the bare parameter2 — and `FIRST :P` is a
  syntax error in the ENGINE too: the old refusal had been correct
  all along, only the parenthesized spelling was missing),
  **DISTINCT over a derived table** (the project's field translates
  through the derived list — one guard term fell), **FOR-less
  SUBSTRING** (the engine fills the length with INT MAX — probed
  literal 0x7FFFFFFF), and **expression select items in quantified
  subqueries** (the comparand wraps in `blr_derived_expr` over the
  subquery stream — the two-phase span parse, again).
- The 2-arg SUBSTRING flip reached the VIEW surface through the
  shared parser: the view gate's old refusal now compiles, and
  RDB$VIEW_BLR confirmed the same INT-MAX byte live.
- Every re-enabled EXECUTOR check went green on the first run —
  the frontier list worked exactly as designed: gate names gap,
  compiler slice clears it, executor check comes back by itself.

### Guarded
- Union-in-subquery stays named WITH its transcript (the wrapper's
  stream is a blr_union; the comparison reads fid(union ctx, 0)).
  General limit expressions, expression items in SCALAR subselects.
  NULLIF/IIF over field branches is documented as a MODEL BOUNDARY,
  not a gap: the unifying cast's target needs the field's catalog
  type, and this compiler is catalog-free by design. Gates:
  qa/dsql-proc-blr.sh 253 → 262, view 128 (one refusal flipped to
  a live check), exe 105 → 110; 66 dsql tests; 390 unit pins; 263
  workspace tests.

## 2026-07-29 — fire-crab-exe slice 12: the string functions

### Converted
- **UPPER / LOWER** (`blr_upcase`/`blr_lowcase`, unary),
  **CHAR_LENGTH / OCTET_LENGTH** (`blr_strlen` + the length-type
  byte the dsql side probed years of slices ago, read back),
  **SUBSTRING** (`blr_substring` — the 0-based start arriving as
  the reference compiler's unfolded `subtract(from, 1)`, exactly
  the tree the playbook says to match; negative start or length is
  a runtime error, past-the-end is empty, NULL propagates through
  all three operands) and **TRIM** (the where byte: both / leading
  / trailing over spaces).

### Guarded
- TRIM-by-character (spec 1) refuses; GEN_ID stays named — a
  SELECT that WRITES, against fcexe's read-only file model, is a
  design decision rather than a parse arm. One frontier swap:
  two-argument SUBSTRING (FROM without FOR) is a dsql-side gap.
  Gate: 98 → 105 checks. 261 workspace tests.

## 2026-07-29 — fire-crab-exe slice 11: simple CASE, cross-family casts, RANGE value bounds

### Converted
- **RANGE value bounds**: key arithmetic over the single sort key —
  the frame is the contiguous run of rows whose key lies within
  cur∓v along the traversal's own axis (PRECEDING subtracts along
  it, FOLLOWING adds, DESC flips the sign). A NULL current key
  frames its peer group alone, and NULL keys never qualify for a
  value edge (their comparisons are UNKNOWN). Ascending, DESC and
  CURRENT-to-FOLLOWING forms all hold against the engine.
- **Cross-family casts**: int→text renders plain decimal; text→int
  parses, a bad string raising the engine's conversion error. Width
  and range violations error as before — never silent.
- **The simple CASE** (`blr_decode`): an operand, counted condition
  values, counted results with the extra one as ELSE; a NULL
  operand matches nothing and takes the else (or NULL without one).

### Guarded
- GEN_ID and the built-in string functions (UPPER et al) are the
  new named frontier. Gate: 92 → 98 checks. 261 workspace tests.

## 2026-07-29 — fire-crab-exe slice 10: frame extents

### Converted
- **The v4 framed window** (`blr_window_win`): subcoded clauses —
  partition (the v3 layout under a tag), order, map, extent unit
  (RANGE 0 / ROWS 1), frame bounds (preceding 0 / following 1 /
  current row 2, values optional) — closing with its OWN `blr_end`
  where the v3 window leans on the rse's; a single bound implies
  CURRENT ROW as the second, the dsql-probed law read back. Both
  generations mix freely in one statement, and parse through one
  shared map/sort-key reader.
- **Execution**: every fold and every valued function now runs over
  a per-row FRAME SPAN — the default reproduces slice 8's peer
  semantics exactly (no order: the partition; order: unbounded
  through the current peers), ROWS frames offset by row position,
  and RANGE keeps its value-less peer forms. Sliding sums (`ROWS
  BETWEEN 1 PRECEDING AND CURRENT ROW` walking through a NULL),
  lookahead sums, CURRENT-to-UNBOUNDED tails, a framed LAST_VALUE
  and an explicit RANGE UNBOUNDED..CURRENT all hold against the
  engine row for row.

### Guarded
- RANGE frames with VALUE bounds (the key-arithmetic form) and
  cross-family casts remain named. Gate: 86 → 92 checks. 261
  workspace tests.

## 2026-07-29 — fire-crab-exe slice 9: conditionals and the valued window functions

### Converted
- **CAST** (`blr_cast` + a dsc): integer range checks ERROR rather
  than wrap, text width overflow is the engine's string-truncation
  error rather than a silent cut, NULL passes through; cross-family
  conversions refuse by name. **COALESCE** takes the first
  non-NULL. **blr_value_if** — the conditional the searched CASE
  compiles to under its unifying cast — where UNKNOWN takes the
  else branch.
- **The valued window functions**: LAG/LEAD (the row an offset
  ago/ahead in partition order, the third argument when the
  partition runs out — the canonicalized three-argument form the
  dsql side probed, read back), FIRST_VALUE, LAST_VALUE — the
  default RANGE frame's famous trap, engine-verified: it answers
  the CURRENT PEER GROUP's last value, not the partition's — and
  NTH_VALUE (the nth only if the frame reaches it).

### Guarded
- Frame extents (blr_window_win) and cross-family casts (int↔text)
  remain named. Two frontier swaps: NULLIF and IIF over FIELD
  branches are dsql-side guards (the unify-typing law needs the
  catalog). Gate: 78 → 86 checks. 261 workspace tests.

## 2026-07-29 — fire-crab-exe slice 8: windows — the last named refusal falls

### Converted
- **Windows** (`blr_window`): a window is an aggregate that KEEPS
  its rows — every source row survives, each window's context
  binding a slot-row of computed values the body reads by fid.
  Per window (`blr_partition_by`): whole-partition aggregates when
  the window has no ORDER; RUNNING aggregates over the default
  RANGE frame when it does — peers included, rows with equal sort
  keys sharing the value (the gate's running SUM walks straight
  through a NULL, which contributes nothing, exactly as the
  engine's does); and ROW_NUMBER / RANK / DENSE_RANK
  (`blr_agg_function`, counted name) by peer-group position. The
  remap fids after the partition keys are bookkeeping and parse
  away. Windows process in declaration order, each re-sorting the
  row set — the LAST window's order is the emission order, the
  engine's sort-per-window pipeline, and the multi-window check
  (a running SUM beside a partition COUNT) held.
- Like the union, the window consumes the rse's closing end itself
  — no clauses follow a window in this wrapper.

### Guarded
- Frame extents (`blr_window_win` — the v4 subcoded form) and
  CAST/CASE value verbs are the new frontier, named by fresh
  refusals. Gate: 70 → 78 checks. 261 workspace tests. With this,
  every refusal the executor's slice 1 declared has been flipped
  by a later slice — the roadmap ate itself in eight steps.

## 2026-07-29 — fire-crab-exe slice 7: subquery predicates, scalar subselects

### Converted
- **EXISTS / SINGULAR**: `blr_any` / `blr_unique` over one rse.
  Correlation cost NOTHING: the outer row's frames are already on
  the evaluation stack when the inner scan runs, so `U.UID = T.ID`
  resolves through the ordinary frame search - the design dividend
  of the binding model, third time paying.
- **Quantified comparisons**: `blr_ansi_any` / `blr_ansi_all` over
  a wrapper rse whose single STREAM is the subquery (the
  derived-table arm parses it) and whose boolean is the comparison.
  ANY: true beats unknown beats false; ALL the mirror; the empty
  set answers false/true. NOT IN's famous trap holds: one NULL in
  the subquery poisons every row to UNKNOWN, and the gate's
  `ID NOT IN (SELECT AMT FROM T)` answers EMPTY exactly as the
  engine does - the wrong-in-most-hand-rolled-executors case.
- **Scalar subselects**: `blr_via(singular-rse, value, else)` - one
  row binds and the value evaluates, none and the else (NULL) does,
  a second row is sing_err. `blr_derived_expr` (191) is a
  bookkeeping wrapper - stream ids, then the expression - parsing
  straight through.

### Guarded
- Windows are the last named refusal. Two checks swapped at the
  frontier (expression subquery items, union-in-subquery - both
  dsql-side guards). Gate: 63 → 70 checks. 261 workspace tests.

## 2026-07-29 — fire-crab-exe slice 6: UNION and the remaining simple booleans

### Converted
- **UNION**: `blr_union` standing in the stream slot — its own
  context, per-branch rse + positional map, branches concatenating
  in order onto slot-indexed union frames. Two byte-level laws:
  the opcode is 76 — `blr_eoc`'s — disambiguated purely by
  POSITION; and a union has NO terminator of its own — the branch
  count bounds it, and the next `blr_end` belongs to the OUTER rse
  (the first parse consumed one end too many and refused its own
  probe to learn this). The DISTINCT form needed nothing: it is
  the outer rse's `blr_project` over the union's fids, and the
  existing project machinery dedupes union frames unchanged.
- **The remaining simple booleans**: IN-list (`blr_in_list`,
  u16-counted, three-valued — no match beside a NULL comparand is
  UNKNOWN, not false), BETWEEN (3VL on both bounds), LIKE
  (character-based backtracking — the porting playbook's own
  pseudocode, executable at last) and STARTING WITH. `blr_text2`
  literals (charset-carrying) decode alongside.

### Guarded
- Windows and subquery predicates (EXISTS et al) remain named. One
  check swapped: STARTING WITH executes but fcdsql does not compile
  it yet — another cross-crate frontier the two-arrow gate named.
  Gate: 54 → 63 checks. 261 workspace tests.

## 2026-07-29 — fire-crab-exe slice 5: join chains, index retrievals

### Converted
- **Join chains**: `blr_rs_stream` nests as a SOURCE of the outer
  rs_stream — the left-nested shape the dsql crate emits. Join
  sources went recursive (`JoinSource::Rel | Nested`), a nested
  join's bindings splice whole into the outer product, and an outer
  join over a chain pads EVERY context the nested side binds. A
  mixed chain — `T JOIN T LEFT JOIN U` — holds against the engine.
- **Index retrievals**: `PLAN (T INDEX (names))` executes as the
  real BitmapTableScan. The B-tree walk (`ods::walk_index_leaves`)
  yields record numbers; records fetch by number; and VISIBILITY IS
  DECIDED ON THE RECORD ITSELF — the index only says where records
  might be, the paper's own law about Firebird's index
  architecture, now executable. The index name resolves through
  RDB$INDICES to its 0-based index-root slot (the catalog's
  RDB$INDEX_ID is 1-based). `PLAN (T NATURAL)` runs the plain scan.

### Guarded
- Windows and UNION remain named refusals. Gate: 49 → 54 checks
  (three-stream chains, chain + WHERE, mixed LEFT chain, PLAN
  INDEX with a parameter, PLAN INDEX + ORDER, PLAN NATURAL). 261
  workspace tests.

## 2026-07-29 — fire-crab-exe slice 4: outer joins, derived tables

### Converted
- **Outer joins**: `blr_join_type` (80) with operands left/right/
  full (1/2/3, probed after a wrong first guess — the numbers live
  in blr.h, not intuition). A preserved-side row with no ON match
  emits once with the other side's frame an EMPTY row — and the
  binding model makes null-padding free: a field read off an empty
  frame answers NULL through the ordinary lookup, no special record
  needed. The anti-join (`WHERE B.UA IS NULL` over the padded side)
  and `COUNT(*)` over it hold against the engine.
- **Derived tables**: a nested rse standing in the stream slot. Its
  bindings pass straight through — the inner stream's context IS
  what outer references name — so the feature is one parser arm and
  ZERO executor code. Outer WHERE, ORDER BY and aggregates over
  derived tables compose as they always did.

### Guarded
- Windows, 3+-stream join chains (nested rs_stream), outer joins
  over more than two streams, explicit PLANs (blr_plan awaits the
  index-retrieval slice). One check swapped when phase A refused:
  DISTINCT-over-derived is a dsql-side guard, so its byte-pin
  cannot hold until the dsql crate flips it — the gate's two-arrow
  design surfaces cross-crate frontiers exactly. Gate: 41 → 49
  checks. 261 workspace tests.

## 2026-07-29 — fire-crab-exe slice 3: expressions, joins, DISTINCT

### Converted
- **Value expressions**: blr_add / subtract / multiply / divide /
  negate / concatenate — NULL propagates through every verb, integer
  division truncates toward zero, and divide-by-zero and overflow
  are runtime ERRORS, not wrong numbers.
- **Inner joins**: `blr_rs_stream` — the NestedLoopJoin — with
  aliased `blr_relation2` streams and the ON boolean evaluated over
  the joined frames. The executor's core generalized from
  single-frame rows to BINDINGS (one frame per joined stream), so
  the whole tower — filters, DISTINCT, sorts, aggregates, FIRST/
  SKIP — composes over joins with no per-feature work: COUNT(*)
  over a join ran the moment joins parsed.
- **DISTINCT**: `blr_project` as the rse clause it is — sort-based
  unique over the projected values, NULL grouping WITH NULL; the
  engine's null-first output order held unprompted (the nulls-low
  law reaching the project sort).

### Guarded
- LEFT/outer joins (blr_join_type refuses in the join clause loop),
  derived tables, windows. Gate: `qa/exe-run-blr.sh` 32 → 41
  checks (three refusals flipped; join+WHERE, aggregate-over-join,
  DISTINCT+ORDER, expression params). 262 workspace tests.

## 2026-07-29 — fire-crab-exe slice 2: parameters, aggregates, singular, FIRST/SKIP

### Converted
- **Three of slice 1's own refusals flipped** by the same gate
  machinery that installed them. INPUT PARAMETERS: message 0 binds
  up front from fcexe's CLI arguments (typed by the message slots),
  `blr_receive` is transparent to the synchronous looper, and
  `blr_parameter2` joins the value expressions. AGGREGATES:
  `blr_aggregate` as a stream with its own context — group-by keys
  fold rows with NULL grouping WITH NULL (set semantics), the map's
  verbs (count / count2 / total / average / min / max) carry the
  engine's empty-set rules: COUNT of nothing is 0 but SUM/AVG/MIN/
  MAX are NULL, a keyless aggregate of an empty set still yields ONE
  row, integer AVG truncates; outputs read `blr_fid`, and HAVING is
  just the outer rse's boolean evaluated over the aggregate frame.
  SINGULAR selects: a second row is a runtime ERROR (the engine's
  sing_err), never a truncation. FIRST/SKIP: rse clauses executed in
  the tower's order — sort, then skip, then first.
- The rse parser split into entry/body so `blr_singular` wraps and
  aggregate sources nest without double-consuming tags; frames now
  carry an optional relation (aggregate frames are slot-indexed,
  read by fid — a bare field over one refuses).

### Guarded
- Joins, value expressions, DISTINCT (blr_project) and windows
  remain named refusals. Gate: `qa/exe-run-blr.sh` grew 20 → 32
  checks (13 fresh incl. three flips; text CLI arguments quote on
  the SQL side — the engine parsed a bare `bb` as a column and
  fcexe was right first). 5 unit tests; 262 workspace tests.

## 2026-07-29 — fire-crab-blb slice 2: level-2 creation + wire adoption

### Converted
- **Level-2 blob creation.** The pointer-page layout was probed off
  the engine's own 36 MB level-2 blob before a byte was written:
  data pages keep the blob-wide lead page and their GLOBAL sequence;
  pointer pages are type 8 with `blp_pointers`, carry the blob-wide
  lead, SEQUENCE 0 (the engine writes 0 on every pointer page), and
  a `blp_length` counting the entry BYTES of their u32 data-page
  vectors; `blh_max_sequence` still counts data pages (last
  sequence). The gate writes an 18 MB blob through this path and
  the engine reads all eighteen million bytes back - gfix silent,
  gbak happy. "Level-3 does not exist" is now an explicit refusal.
- **Wire adoption.** The server's SEVEN blob call sites now read
  through `fire_crab_blb::read_blob_content` - op_open_blob /
  op_get_segment serve level-2 blobs no earlier reader could. Gate
  phase C: node-firebird fetches every fcblb-written blob over the
  wire (the 18 MB level 2 included) and the assembled content
  equals the source files. The pre-existing `qa/serve-real-blob.sh`
  differential stays green on the swapped reader.

### Guarded
- Blob GC, filters, stream creation, temporary blobs (unchanged
  refusals). Gate `qa/blb-levels.sh` grew to 17 checks; serve-real
  blob/show/nofallback regressions green; 260 workspace tests.

## 2026-07-29 — fire-crab-blb slice 1: blob storage, both directions

### Converted
- **A NEW CRATE for `src/jrd/blb.cpp`'s on-disk addressing.** `blh`
  headers and `blp` blob pages as typed codecs — every `ods.h`
  static_assert mirrored as a unit test, so a drifted offset fails
  before it mis-reads a byte. Reading at ALL THREE levels: 0
  (inline), 1 (page vector), 2 (pointer pages) — the gate's 36 MB
  engine-created blob is a genuine level 2, read byte-for-byte
  against the engine's own OCTET_LENGTH / SUBSTRING answers.
  Creation at levels 0 and 1 through fire-crab's own placement
  (`ods::insert_blob_slot` + the now-public `ods::allocate_page`),
  segment framing intact, plus the referencing record's `bid` laid
  into the image — and the ENGINE reads every fcblb-written blob
  back in full, `gfix -v -full -n` finds neither errors nor
  warnings, `gbak` backs the file up.
- **Three probe-settled laws**: `blh_max_sequence` is the LAST page
  sequence, not the count — ods.h's "Number of data pages" comment
  misleads, `blb.cpp:2377`'s `>` test decides, and the engine
  reading one page past a count-valued vector (then declaring the
  file corrupt) is how the law announced itself. `blh_length`
  counts payload with framing excluded (OCTET_LENGTH equals it at
  every level). And `rhd_blob`/`rhd_stream_blob` are 16/32 — a
  first-guess 8 made every real blob "not a blob".
- **Extensive companion documentation**:
  [docs/blob-conversion.md](docs/blob-conversion.md) — placement,
  the three levels, pinned layouts, framings, the probe log, the
  two-direction oracle design, scope table and roadmap.

### Guarded
- Level-2 CREATION (refuses past the level-1 vector ceiling), blob
  GC, blob filters, stream-blob creation, temporary blobs. 8 unit
  tests (offset pins, round-trips, zero-length segments, stream
  truncation, empty blobs, vector termination, ceiling math); gate
  `qa/blb-levels.sh` (15 checks, both directions, levels asserted
  0/0/null/0/1/2); 260 workspace tests.

## 2026-07-29 — fire-crab-lck slice 1: the lock table's policy

### Converted
- **A NEW CRATE for `src/lock/lock.cpp`** — the lock table that
  arbitrates every shared resource: modes (`LCK_none..LCK_EX`,
  values identical), the compatibility matrix (transcribed from
  `lock.cpp:150`), the `lbl_counts` + `lbl_state` single-aggregate
  grant probe (`lock.cpp:2228` — sound because granted sets are
  mutually compatible; the companion doc carries the argument),
  enqueue with WAIT / NO WAIT, convert (tested against everyone
  ELSE's aggregate, `lock.cpp:2535`), dequeue with the FIFO
  `post_pending` regrant, queue fairness (a late compatible arrival
  parks behind a blocked head — no starvation), and the wait-for
  deadlock scan with the scanning request as victim.
- **Two oracles.** The SOURCE pin: `fclck pin-source` re-parses the
  `compatibility[LCK_max][LCK_max]` initializer out of the vendored
  engine and diffs all 49 cells against the crate's constant — the
  transcription itself is under differential test. And the LIVE
  matrix: `SET TRANSACTION RESERVING` maps reservation modes onto
  LCK_SR/SW/PR/PW, so four fifo-held modes probed by four `NO WAIT`
  reservations give 16 engine-arbitrated cells, every one equal to
  `fclck compat` — including the famous SR-beside-PW COMPATIBLE
  (protected write excludes other writers, not MVCC readers). A
  live two-attachment cross-update then draws the engine's own
  SQLSTATE 40001 deadlock — the cycle the crate's scan denies.
- **Extensive companion documentation**:
  [docs/lock-manager-conversion.md](docs/lock-manager-conversion.md)
  — the two layers, the scope table, the matrix's meaning, the
  aggregate-soundness argument, the three verbs, FIFO fairness, the
  deadlock scan, both oracles, the probe log and the roadmap.

### Guarded
- The arena (shared memory, hash chains), blocking-AST delivery,
  lock data words, timeouts and series semantics ride later slices.
  8 unit tests; gate `qa/lck-reserving-matrix.sh` (source pin + 16
  live cells + live deadlock, all green first run — the embedded
  engine refuses a second attachment, so the gate drives the REAL
  server); 252 workspace tests.

## 2026-07-29 — fire-crab-cch slice 1: the careful-write precedence graph

### Converted
- **A NEW CRATE for the mechanism that replaces a write-ahead log.**
  `fire-crab-cch` converts cch.cpp's precedence graph: `CCH_fetch` /
  `CCH_mark`, `CCH_precedence`/`check_precedence` (the referenced
  page reaches disk before the page that references it; an edge that
  would close a cycle is not added — the window page is written
  immediately instead), `write_buffer`'s recursive higher-queue
  drain (what makes the graph load-bearing rather than advisory) and
  `clear_precedence`.
- **The crash-matrix differential**: `fccch crash-matrix` runs a
  relation-growing insert batch through fire-crab's own write path
  (header, TIP, PIP, pointer and data pages all change), flushes
  through the graph, and materializes every crash prefix. The ENGINE
  judges each one: `gfix -v -full -n` — no errors at any careful
  prefix; `isql` — exactly the pre-operation committed rows on every
  partial prefix (the TIP commit flip goes LAST, so the interrupted
  work is simply not there), all 122 on the full one.
- **The teeth**: the naive reverse order breaks at 5 of 8 prefixes —
  wrong-page-type corruption, file-shorter-than-expected read
  failures, and PHANTOM ROWS from the uncommitted insert (a
  readable, validating-adjacent file answering rows that were never
  committed — the class careful writes exist to prevent).
- **A rule the gate itself probed**: the PIP bit goes out AFTER the
  data page it allocates but BEFORE the pointer that names it. The
  draft had PIP last; a pointer-ahead-of-PIP prefix validated with
  page ERRORS. The right side's window shows only a benign orphan
  WARNING — space leaked, data never harmed, the artifact a real
  kill -9 can leave.

### Guarded
- 4 unit tests (chain drain order, cycle fallback, clean pages
  impose no order, prefixes grow the file like a disk); 244
  workspace tests; exe gate 20/20 intact.

## 2026-07-29 — fire-crab-exe slice 1: the BLR request executor

### Converted
- **A NEW CRATE, and the third direction of the same oracle.** The
  dsql crate PRODUCES the engine's bytes; the ods crate READS the
  engine's pages; `fire-crab-exe` now RUNS the bytes against the
  pages — `src/jrd/exe.cpp`'s statement looper over the
  `src/jrd/recsrc/` record sources. `fcexe <db> <proc>` reads
  `RDB$PROCEDURE_BLR` (the blob fcdsql matches byte-for-byte),
  parses the `FOR SELECT ... DO SUSPEND` wrapper — messages,
  INTERLEAVED declares+inits (the law the dsql side probed, read
  back), stall, labels, the for-loop, the twin sends with the EOF
  short — and executes it: FullTableScan (`visible_rows`, the
  VIO_get visibility rule) under FilteredStream (three-valued
  booleans: wide-integer numeric alignment, PAD-SPACE text, Kleene
  AND/OR) under SortedStream (blr_sort; **NULLs sort LOW — first
  ascending, last descending — probed against the live engine, the
  draft had it backwards**).
- **The loop closes**: SQL → (fcdsql, byte-checked at the catalog)
  BLR → (fcexe) rows `==` `SELECT * FROM <proc>` on the C++ engine.
  Gate: `qa/exe-run-blr.sh` — 15 checks each asserting BOTH arrows
  (fcdsql still matches the stored bytes, fcexe's rows match the
  engine's), plus 5 refusals.

### Guarded
- Input parameters (blr_receive), aggregates, joins, value
  expressions, the singular SELECT INTO shape — unknown verbs
  refuse, never guess. 240 workspace tests; all dsql/wire gates
  green.

## 2026-07-29 — fire-crab-wire: UPDATE OR INSERT

### Converted
- **`UPDATE OR INSERT INTO t (cols) VALUES (...) [MATCHING (cols)]`** —
  the engine's upsert, desugared at prepare into the UPDATE and INSERT
  plans the server already runs: try the update whose WHERE is the
  MATCHING columns, store when no row moved — the same execution plan
  `UpdateOrInsertNode` compiles. The MATCHING list defaults to the
  table's PRIMARY KEY columns, read from the catalog (multi-column
  keys included); the statement types as an INSERT, as the engine
  types it.
- **The engine's specific error where the key is missing**: a PK-less
  table without MATCHING refuses AT PREPARE with `isc_dsql_error` +
  `isc_primary_key_required` — `Primary key required on table
  "PUBLIC"."T"`, SQLSTATE 22000 — the one line that names what to
  fix, where the generic Dynamic SQL Error would hide it. (This came
  in as a user report: the upsert on a PK-less table "should work" —
  the engine itself requires MATCHING there, and now fire-crab says
  so in the engine's words.)

### Guarded
- `?` parameters (the two desugared plans would double-bind one
  client message), NULL matching values (the engine compares MATCHING
  with null-safe `blr_equiv`; a plain `=` would silently mis-match),
  RETURNING, a missing column list. Gate: `qa/serve-real-upsert.sh`
  (17 checks — the same script through fcwire and the C++ engine
  leaves two files the engine reads identically; gfix + gbak
  validate); 6 regression gates + 237 workspace tests green.

## 2026-07-29 — fire-crab-dsql slice 42: DISTINCT, PLAN INDEX, ROWS m TO n

### Converted
- **DISTINCT in body FOR SELECTs** (flip fifty-nine): `blr_project`
  over the select columns AFTER the boolean — the slice-6 view law
  landing at body numbering unchanged; multi-column and ORDER BY
  variants live-verified by the gate, never separately probed.
- **PLAN (tbl INDEX (names))** (flip sixty — a slice-41 refusal):
  `blr_indices` + a count + counted index names standing where
  `blr_sequential` stood; two-index plans battery-verified.
- **ROWS m TO n** (flip sixty-one): the legacy row limits desugar
  to UNFOLDED arithmetic — first = add(subtract(n, m), 1), skip =
  subtract(m, 1) — literal expression trees in the same rse slots
  OFFSET/FETCH fills.

### Guarded
- Recursive CTEs probed and named: WITH RECURSIVE = `blr_recurse`,
  a union-like whose anchor branch is an ordinary rse + map but
  whose RECURSIVE branch has ZERO streams — it reads the
  recursion's own context by fid. Transcript held. Also: ROWS n
  alone, ROWS with parameter bounds, DISTINCT in the singular
  form / over aggregates / over joins, empty index lists, PLAN
  JOIN. Gate: `qa/dsql-proc-blr.sh` grew to 253 checks (11
  fresh); 381 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 41: five doors - sort exprs, window exprs, OFFSET/FETCH, PLAN, params in HAVING

### Converted
- **Expression sort keys** (flip fifty-four): the raw expression in
  the sort clause — bare literals refuse (the engine reads them as
  POSITIONS, a wrong-bytes hazard closed at the same stroke).
- **Window passthrough expressions** (flip fifty-five): fields into
  the default window's map, the item rebuilt over the fids — the
  group-expression law in window clothing.
- **OFFSET/FETCH** (flip fifty-six): the standard spelling of SKIP
  and FIRST — the same rse clauses in the same probed order. PLAN,
  NATURAL, OFFSET, ROWS and ONLY joined the keyword list (PLAN was
  being slurped as a table ALIAS — the alias trap again).
- **PLAN (tbl NATURAL)** (flip fifty-seven): `blr_plan` +
  `blr_retrieve` + the stream re-emitted + `blr_sequential`, LAST
  in the rse after the sort. Other plan forms refuse.
- **Parameters in HAVING** (flip fifty-eight — a slice-9 refusal,
  thirty-two slices old, felled by the gate's own battery
  statement): parameters and variables pass through the aggregate
  boundary plainly.
- **HAVING without GROUP BY** — pinned: an aggregate with zero
  group keys, live through composition all along.

### Guarded
- ORDER BY positions, PLAN INDEX/ORDER/JOIN forms, OFFSET/FETCH
  with parameters. Gate: `qa/dsql-proc-blr.sh` grew to 243 checks
  (7 fresh); 369 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 40: item expressions, group-expr keys, multi-ctes

### Converted
- **Select-item expressions** (flip fifty-one): body FOR SELECT and
  SELECT INTO items are FULL value expressions at the stream
  context — parsed by the general val() (bare names resolve as
  COLUMNS there; the stream scope is set), plain columns keeping
  their shape for the aggregate/cursor paths.
- **GROUP BY expressions** (flip fifty-two — slice 39's transcript
  cashed): the group list takes the raw expression, the map carries
  its BARE fields, and select items REBUILD over the mapped fids —
  in SELECT-ITEM order, each item contributing its fields (deduped)
  or its aggregate verb, the slice-8 map law generalized. ORDER BY
  keys over aggregates rebuild the same way — the gate itself
  caught `ORDER BY SALARY / 1000` refusing and forced the fix.
- **Multiple ctes** (flip fifty-three): comma-separated WITH lists,
  each expanding once at its FROM reference — one pinned expanding
  inside a correlated subquery.

### Guarded
- Select items whose fields aren't group-key fields, non-aggregate
  expression ORDER keys, twice-referenced/unreferenced ctes,
  expression passthrough beside windows. Gate: `qa/dsql-proc-blr.sh`
  grew to 236 checks (5 fresh); 363 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 39: WITH ctes, expression INSERT..SELECT

### Converted
- **WITH ctes** (flip forty-nine): the engine INLINES a
  non-recursive cte as a DERIVED table — the cte name becomes the
  relation2 alias (`"W1" "PUBLIC"."U2"`), column aliases translate,
  inner WHERE inside, exactly the derived machinery by another
  syntax. The parser records the body's token SPAN at WITH and
  expands it at the FROM reference — one cte, referenced exactly
  once (recursion refuses because the expansion consumes the single
  use). Works in the singular SELECT INTO and FOR loops.
- **Expression INSERT..SELECT** (flip fifty — the FIFTIETH refusal
  to fall): source items are FULL value expressions at the source
  stream, via the same two-phase list parse every select uses.

### Probed, unconverted
- **GROUP BY expressions**: the expression rides the group list but
  the map carries the BARE fields, and select items are REBUILT
  over the mapped fids — a named refusal with its transcript.

### Guarded
- GROUP BY expressions, multiple ctes, twice-referenced ctes,
  unreferenced ctes, INSERT..SELECT over aggregates. Gate:
  `qa/dsql-proc-blr.sh` grew to 232 checks (6 fresh — a
  two-column cte, one correlated through EXISTS from the cte's
  derived stream); 360 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 38: body unions, INSERT..SELECT

### Converted
- **UNION in body FOR SELECTs** (flip forty-seven — slice 37's
  transcript cashed): `blr_union` claims the statement's FIRST
  slot — a lookahead reserves it before the branch streams number —
  with per-branch rses (each WHERE inside) and maps; a DISTINCT
  union appends `blr_project` over the union fids; duplicate select
  columns keep separate slots; INTO reads union fids. UNION ALL
  chains of any length; mixed ALL/distinct refuses.
- **INSERT ... SELECT** (flip forty-eight — a refusal named in
  slice 12, twenty-six slices ago): a marks(1, 4)-stamped FOR loop
  over the source rse storing one row per source row — the SOURCE
  stream numbers FIRST, the target claims the next slot. Plain and
  qualified source columns, a source WHERE, working in procedures,
  subroutines and triggers.

### Guarded
- Mixed ALL/distinct unions, unions beside every other structure
  (sorts, cursors, locks, aggregates, windows, joins, derived),
  INSERT..SELECT with expressions or aggregates. Gate:
  `qa/dsql-proc-blr.sh` grew to 226 checks (6 fresh — a
  three-branch union with aliases, INSERT..SELECT inside a
  subroutine), `qa/dsql-trig-blr.sh` holds 48 with the trigger
  INSERT..SELECT flipped; 353 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 37: derived-column aliases

### Converted
- **Derived-column aliases** (flip forty-six — slice 36's refusal,
  transcript in hand): `(SELECT UID AS X FROM U2) D` records an
  outer-to-inner name map, and every outer reference to `X` —
  qualified or bare, in select items, WHEREs, ORDER keys or
  correlated subqueries — TRANSLATES to the inner column at the
  shared context: `D.X` emits the underlying `UID`. One translation
  point in the field resolver; the three hardcoded bare-name parse
  sites now route through it (which also carries their join-refusal
  and gains the translation for free).

### Probed, unconverted
- **UNION in body FOR SELECTs**: `blr_union` claims the statement's
  FIRST slot with branch streams following and fid outputs — a
  named refusal with the transcript. **Named windows** (WINDOW W
  AS): the engine's own resolver rejected both probe placements —
  guarded as an engine-side blocker.

### Guarded
- UNION in bodies, named windows, derived expressions/stars. Gate:
  `qa/dsql-proc-blr.sh` grew to 220 checks (6 fresh — a two-alias
  derived pair, one under IN (SELECT), one correlated through
  EXISTS); 349 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 36: NTH_VALUE, derived tables in bodies

### Converted
- **NTH_VALUE** (flip forty-four): canonicalizes like its LAG/LEAD
  siblings — a FROM FIRST indicator (literal 0) appended as the
  third `blr_agg_function` argument.
- **Derived tables in body FOR SELECTs** (flip forty-five): the
  view convention at body numbering — the inner rse in the stream
  slot with alias text `"D" "PUBLIC"."U2"`, the inner WHERE inside
  it, the outer WHERE at the rse level, ONE shared context.
  Pass-through column lists only (a derived-column alias needs
  outer-to-inner name mapping — guarded with the transcript).
- **Derived tables in subqueries** — pinned: the shape was LIVE
  through composition since the subquery slice (stream_item always
  could return a derived stream), compiling byte-identical without
  a single covering test until now.

### Guarded
- Derived-column aliases, derived streams beside aggregates/
  windows/joins/cursors/locks, named windows (the WINDOW clause —
  the engine's own placement rules resisted the probe). Gate:
  `qa/dsql-proc-blr.sh` grew to 214 checks (6 fresh); 347 unit
  byte-pins.

## 2026-07-29 — fire-crab-dsql slice 35: windowed argument functions, frame extents

### Converted
- **LAG / LEAD / FIRST_VALUE / LAST_VALUE** (flip forty-two):
  argument-taking window functions under `blr_agg_function` — a
  counted name and true argument count. LAG and LEAD canonicalize
  to THREE arguments: the value, the offset (filled with literal 1
  when omitted), and the default (filled with blr_null) — probed
  against explicit-argument forms sharing one window.
- **Frame extents** (flip forty-three — slice 34's refusal): a
  framed window switches to the v4 `blr_window_win` verb with
  subcoded clauses — 1 partition (the v3 layout under a tag), 2
  order, 3 map, 4 extent unit (RANGE 0 / ROWS 1), 5 frame bound
  (frame number + bound code: 0 preceding / 1 following / 2
  current row), 6 frame value — and its OWN blr_end where the v3
  form leans on the shared rse end. UNBOUNDED is a bound sans
  value; a single-bound frame implies CURRENT ROW as frame two.
  v3 and v4 windows mix freely in one statement.

### Guarded
- NTH_VALUE, exclusion clauses, frames without an ORDER BY, named
  windows (the WINDOW clause). Gate: `qa/dsql-proc-blr.sh` grew to
  208 checks (7 fresh — among them LAST_VALUE over an
  UNBOUNDED-to-UNBOUNDED range and a mixed framed/unframed pair);
  343 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 34: window functions

### Converted
- **Window functions** (flip forty-one): `<fn> OVER ([PARTITION BY
  ...] [ORDER BY ...])` in FOR SELECT bodies — `blr_window` wraps
  the inner rse (its WHERE inside), then a window count and per
  window `blr_partition_by`: context, partition keys as source
  fields then REMAPPED as fids into the window's own map, a sort
  clause, the map. The laws: passthrough columns live in the
  DEFAULT (empty-spec) window beside empty-spec OVER () functions;
  each distinct (partition, order) spec gets its own window, in
  ENCOUNTER order, claiming the contexts after the stream; a
  window's map holds its items in select order with the partition
  keys appended; outputs read fids at per-window contexts. The
  aggregate verbs work windowed, and the named zero-argument
  functions (ROW_NUMBER, RANK, DENSE_RANK) ride
  `blr_agg_function` — a counted name and an argument count. The
  battery's RANK / DENSE_RANK / three-item multi-window /
  two-key-partition checks were never probed — green on the
  convention alone.

### Guarded
- Frame extents (ROWS/RANGE BETWEEN — the v4 `blr_window_win`
  verb), windows beside aggregates/GROUP BY/joins/statement ORDER
  BY, the singular form, named windows. Gate: `qa/dsql-proc-blr.sh`
  grew to 201 checks (7 fresh); 337 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 33: aggregates over joins, joined cursors

### Converted
- **Aggregates over joins** (flip thirty-nine — slice 32's own
  refusal): the join chain sits INSIDE the aggregate's inner rse
  with the WHERE after it, and the aggregate claims the slot after
  ALL the join streams (a joined COUNT put it at 2 over streams 0
  and 1) — the slice-8 next-slot law counting past a chain. GROUP
  BY with qualified keys, HAVING and ORDER BY ride the existing
  map machinery.
- **Joins in cursor declarations** (flip forty): BOTH streams carry
  the cursor pairing — `"CX" "A"` and `"CX" "B"` — the slice-31
  infection reaching the chain via the same cur stamp; each
  output's derived_expr wrap names its column's OWN stream (probed:
  `BF 01 00` then `BF 01 01`), and FETCH reads fields at per-stream
  contexts. Positioned DML on a joined cursor refuses (not
  updatable), as do aggregate joined cursors and WITH LOCK over
  chains.

### Guarded
- Aggregate cursors over joins, positioned DML on joined cursors,
  joins under AS CURSOR, subqueries in joined-cursor WHEREs (the
  scope refuses them). Gate: `qa/dsql-proc-blr.sh` grew to 194
  checks (6 fresh); 327 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 32: joins in body FOR SELECTs, packaged calls

### Converted
- **Joins in body FOR SELECTs** (flip thirty-seven): INNER/LEFT/
  RIGHT/FULL join chains compile in FOR SELECT and the singular
  SELECT INTO — the view's left-nested chain at body numbering, ON
  at the join level, WHERE at the rse level, join_type absent for
  INNER. The MERGE scope generalized to a RANGE of stream indexes:
  qualified names resolve across the chain, and BARE names refuse —
  the gate itself caught a bare column binding to the FIRST stream
  where the engine resolves through the catalog (a wrong-bytes
  hazard closed before it shipped). A three-stream chain and a FULL
  OUTER under the singular form pinned.
- **Packaged routine calls** (flip thirty-eight):
  `EXECUTE PROCEDURE PKG.P` = `blr_exec_proc2` (counted package +
  name, exec_proc-style u16 counts); `PKG.F(x)` in expressions =
  `blr_function2` (package, name, a count BYTE, the arguments) —
  compact verbs, not the invoke forms subroutines take.

### Guarded
- Aggregates over joins, joins under AS CURSOR, bare columns
  across a join, subqueries inside ON clauses, derived streams in
  chains. Gate: `qa/dsql-proc-blr.sh` grew to 188 checks (6
  fresh); 323 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 31: the cursor-alias infection, DISTINCT scalars

### Converted
- **Subqueries inside cursor rses** (flip thirty-five — slice 30's
  guarded law, converted with its transcript): every stream under a
  cursor's rse — subquery streams included — carries the cursor's
  concatenated alias: the cursor name paired with the stream's own
  alias (`"CX" "X"`) or its schema-qualified name
  (`"CX" "PUBLIC"."T"`). Implemented as a post-parse STAMP walking
  the boolean tree (the AS CURSOR name isn't known until after its
  WHERE parses), a `cur` slot on the stream, and one emission
  branch; relation3 takes the same string in its alias slot inside
  subroutines — DECLARE CURSOR, AS CURSOR, and cursor-in-subroutine
  all pinned. Found on the way: subselect's ON-clause guard
  (`outer` = None) also fired during declare sections — `outer`
  now sets before the declares.
- **DISTINCT aggregate scalars** (flip thirty-six): the dedicated
  verbs for COUNT/SUM/AVG, MIN/MAX folding DISTINCT away — the
  slice-10 law reaching the scalar-subselect surface.

### Guarded
- Quantified comparisons over aggregate output, derived tables in
  subqueries, subqueries in MERGE ON clauses. Gate:
  `qa/dsql-proc-blr.sh` grew to 182 checks (4 fresh + slice 30's
  refusal flipped); 314 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 30: aggregate scalar subselects

### Converted
- **Aggregate scalar subselects** (flip thirty-four — slice 29's
  refusal, transcript in hand): `(SELECT MAX(ID) FROM T [WHERE])`
  as a value compiles to `via(singular, rse1(aggregate at the NEXT
  slot over the inner rse — its WHERE INSIDE — zero group keys, a
  one-slot map), fid(agg, 0), null)`. The aggregate claims the slot
  after its stream, as everywhere; in a FOR's WHERE the subquery
  stream lands at 1 over the FOR's 0 with the aggregate at 2. All
  five verbs plus COUNT(*)/COUNT(col); works in assignments, WHERE
  comparisons, SET values, and inside subroutine bodies (battery).
- EXISTS inside subroutine bodies pinned by composition —
  relation3's empty alias slot on the subquery stream.

### Guarded
- Subqueries inside a CURSOR's rse — their streams INHERIT the
  cursor alias string (probed: the EXISTS stream carried
  `"CX" "PUBLIC"."T"`), a peculiar law left with its transcript;
  quantified comparisons over aggregate output; DISTINCT aggregate
  scalars. Gate: `qa/dsql-proc-blr.sh` grew to 178 checks (8
  fresh); 311 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 29: subqueries in bodies, aliased AS CURSOR

### Converted
- **Subqueries in body statements** (flip thirty-two — the second
  slice-7 refusal to fall in two slices): EXISTS/SINGULAR,
  IN (SELECT)/ANY/ALL and scalar subselects work in body WHEREs and
  assignments. The whole view-compiler subquery machinery carried
  over on TWO changes: the subquery stream takes the NEXT context
  id in the statement's numbering (`si + base` — the view formula
  was this law at base 1 all along), and the enclosing statement's
  stream stays visible to QUALIFIED names (a `host` slot in the
  field resolver — probed: an EXISTS correlated on the FOR's table
  by name). A scalar subselect in an assignment claims ctx 0.
- **Aliased AS CURSOR** (flip thirty-three): the cursor name pairs
  with the table ALIAS — `"CU" "E"` — the DECLARE CURSOR law; in a
  subroutine the same string rides relation3's alias slot (battery,
  by composition).

### Guarded
- Aggregate scalar subselects (`(SELECT MAX(..) ...)` — transcript
  in hand), joins/comma-FROM inside subqueries, subqueries in ON
  clauses. Gate: `qa/dsql-proc-blr.sh` grew to 170 checks (9
  fresh — among them NOT EXISTS, > ALL, IF (EXISTS ...) and
  back-to-back scalar subselects); 305 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 28: aliased streams, subroutines in triggers

### Converted
- **Aliased streams in body statements** (flip thirty — one of the
  OLDEST refusals, named in slice 7): `FOR SELECT ... FROM T E`,
  `DELETE FROM T E`, `UPDATE T E SET ...` all compile — relation2
  with the quoted alias at top level, relation3 with the alias in
  its always-present slot inside subroutines (the QV4 transcript),
  qualified references resolving through the one stream with the
  field machinery unchanged. Aliased aggregate sources with
  qualified group keys ride along.
- **Subroutines in trigger bodies** (flip thirty-one): DECLARE
  PROCEDURE/FUNCTION takes the same grouped-declare slot cursors do
  — the sub_decl machinery shared verbatim, sub calls working from
  trigger statements (a probe passed NEW.ID as a sub-function
  argument, resolved in the OUTER trigger scope).

### Guarded
- Aliased streams under AS CURSOR (the alias string's shape
  unprobed), aliased positioned DML, derived FOR streams. Gate:
  `qa/dsql-proc-blr.sh` grew to 161 checks (7 fresh + the slice-7
  alias refusal flipped to a check), `qa/dsql-trig-blr.sh` to 48;
  302 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 27: streams inside subroutines

### Converted
- **blr_relation3** (flip twenty-nine — slice 26's refusal, the
  transcript already in hand): inside a SUBROUTINE body every
  stream qualifies itself — counted schema `PUBLIC`, counted EMPTY
  package, the name, then the alias slot relation2 would carry (the
  quoted alias, a cursor's name string) or a counted empty when
  relation-plain, then the context. The layout read from the
  engine's own `RelationSourceNode::genBlr` — the mystery byte
  between schema and name was the empty package string. ONE
  emission switch (a `sub` flag on the stream, set at parse) turns
  the whole converted surface loose inside subroutines: INSERT,
  DELETE/UPDATE loops, singular SELECT INTO over aggregates,
  FOR SELECT, DECLAREd cursors, AS CURSOR loops with positioned
  DML, UPDATE OR INSERT and MERGE — the battery runs them all,
  most never probed in subroutine clothing.
- **Zero-argument sub-function calls** flipped with the gate's own
  find: `F()` compiles — the argument tag rides along with count 0
  where invoke_procedure omits its empty tags.

### Guarded
- Derived tables inside subroutines, nested subroutines, aliased
  FOR streams (top level and sub alike — the relation3-with-alias
  transcript is in hand). Gate: `qa/dsql-proc-blr.sh` grew to 155
  checks (8 fresh + slice 26's streams refusal flipped to a check);
  296 unit byte-pins.

## 2026-07-29 — fire-crab-dsql slice 26: subroutines, named ES parameters - and a latent fix

### Converted
- **DECLARE FUNCTION** (flip twenty-six): `blr_subfunc_decl` —
  counted name, type 0, a deterministic/aggregate flag byte,
  u16-counted parameter-name lists (the return slot an UNNAMED
  output), then the WHOLE inner body's BLR as a u32-counted blob —
  compiled by the same body machinery as top-level procedures on a
  fresh parser. RETURN <expr> = begin(assign the unnamed slot 0,
  the no-EOF send, blr_leave 0); function sends DROP the EOF
  assignment their message still declares. Calls are
  `blr_invoke_function` value expressions: id clause (4 sub, 3
  counted name), u16-counted arguments.
- **DECLARE PROCEDURE** (flip twenty-seven): `blr_subproc_decl`,
  same frame with a SELECTABLE flag (a SUSPEND anywhere inside);
  calls take `blr_invoke_procedure` with input values (tag 3) and
  output variables (tag 5). A void subroutine goes WITHOUT
  blr_stall where a top-level body keeps it.
- **Named EXECUTE STATEMENT parameters** (flip twenty-eight,
  slice 25's refusal): tag 12 with a counted name before each
  value; plus the modifiers ON EXTERNAL (5) / AS USER (6) /
  PASSWORD (7) / ROLE (14) — clause order from the engine's own
  genBlr; a modifier alone forces the FULL blr_exec_stmt form even
  on a parameterless literal.

### Fixed
- **The declare-section law, re-read**: a two-local probe showed
  procedure LOCALS group — declare, declare, init, init — NOT the
  per-variable interleave sixteen slices had assumed (outputs DO
  interleave; single-local bodies can't tell the difference, and no
  battery statement had two inited locals). The slice-21 "deferral"
  law was this grouping all along. A latent wrong-bytes path,
  closed with pins at top level, in sub-procedures and in
  sub-functions.

### Guarded
- Streams inside subroutine bodies (they emit blr_relation3 with an
  explicit schema — probed, unconverted), nested subroutines,
  zero-argument sub-function calls, RETURN outside functions,
  SUSPEND inside them, mixed named/unnamed ES parameters. Two more
  subroutine laws pinned on the way: a SUBROUTINE's inputs RESERVE
  variable slots (locals number past them — top-level bodies don't)
  — gate: `qa/dsql-proc-blr.sh` grew to 147 checks (12 fresh); 291
  unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 25: MERGE branch chains, parameterized EXECUTE STATEMENT, WITH LOCK

### Converted
- **Multi-branch MERGE** (flip twenty-three): branches of one kind
  form an if-else CHAIN in SQL order — each conditional branch
  `if(cond, action, <next>)` where the next if fills the else slot
  BY POSITION, the last conditional getting a bare end, an
  unconditional LAST branch filling the else directly. The rse
  boolean ORs kind-terms built from left-nested or-chains:
  `and(not(missing), or(c1, c2, ...))` matched /
  `and(missing, or-chain)` not-matched, each simplified to its bare
  missing-test when the kind has an unconditional branch. Contexts
  allocate BY KIND in branch order — every matched UPDATE claims a
  new-record slot, then every INSERT its store slot. A branch after
  its kind's unconditional one refuses (unreachable — one else slot).
- **Parameterized EXECUTE STATEMENT** (flip twenty-four):
  `('<sql>') (vals)` compiles the FULL `blr_exec_stmt` — tag-prefixed
  clauses in fixed order: 1 in-count, 2 out-count, 3 sql, 4 the FOR
  form's DO statement, 11 input values, 13 output variables,
  blr_end. The literal no-param forms keep their compact verbs
  (exec_sql / exec_into).
- **WITH LOCK** (flip twenty-five): `blr_writelock` between the
  stream and the boolean — in FOR SELECT, DECLAREd cursors and AS
  CURSOR loops alike; the battery drives locked cursors through
  positioned UPDATEs in both cursor forms.

### Guarded
- WITH LOCK over aggregates or beside ORDER BY (unprobed emission
  order), named EXECUTE STATEMENT parameters (`a := :v`), branches
  after an unconditional one. Gate: `qa/dsql-proc-blr.sh` grew to
  135 checks (12 fresh); 279 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 24: conditional MERGE, scroll fetch, RETURNING, EXECUTE STATEMENT

### Converted
- **WHEN [NOT] MATCHED AND <cond>**: the condition joins the rse
  boolean's branch term — `and(not(missing), cond)` /
  `and(missing, cond)`, bare cond for a matched-only merge — and
  wraps the branch action in `if(cond, action, bare end)` nested in
  its slot (flip twenty; slice 23's refusal in the gate flipped to
  a check).
- **SCROLL cursors + FETCH directions**: `blr_scrollable` before
  the dcl_cursor rse; `FETCH <dir> FROM c` is cursor_stmt sub-verb
  3 + a direction byte (0 next, 1 prior, 2 first, 3 last, 4
  absolute, 5 relative) + an offset value — `blr_null` unless
  ABSOLUTE/RELATIVE. NEXT works unscrolled; the rest demand SCROLL
  (flip twenty-one).
- **DML RETURNING ... INTO**: three different shapes for one clause
  — INSERT = `blr_store2` with a second returning begin at the
  store's context; UPDATE = `blr_modify2` under a SINGULAR rse,
  returning reading the NEW record; DELETE = NO erase2 at all — a
  begin holding the returning assigns then the PLAIN erase, under a
  singular rse. RETURNING makes the loops singular.
- **EXECUTE STATEMENT**: plain = `blr_exec_sql` + the sql literal;
  `[FOR] ... INTO` = `blr_exec_into` with u16 out-count, the sql,
  flag 1 (singleton) or flag 0 + the labeled loop's DO statement,
  then the variables LAST (flip twenty-two).

### Guarded
- Multiple same-kind MERGE branches (if-else chains, probed but
  unconverted), backward fetch on unscrolled cursors, RETURNING on
  positioned DML, RETURNING expressions, EXECUTE STATEMENT with
  expression sql / USING / external sources. Gate:
  `qa/dsql-proc-blr.sh` grew to 123 checks (13 fresh); 271 unit
  byte-pins.

## 2026-07-28 — fire-crab-dsql slice 23: MERGE, AS CURSOR, cursors in triggers

### Converted
- **MERGE**: one probed sentence — `for(marks(1, 6), rse(join2(
  source@0, target@1, [LEFT], ON-boolean), [branch-union boolean]),
  if(<matched test>, ...))`, branching on `missing(dbkey(target))`.
  The join is LEFT only when a NOT MATCHED branch needs unmatched
  rows — matched-only merges compile an INNER join with NO rse
  boolean. The rse boolean ORs the branch conditions in canonical
  order (matched first); SQL branch order leaves NO trace. Branch
  contexts allocate UPDATE's new record first, then INSERT's store
  (update+insert = 2,3; anything-else+insert = 2). The UPDATE half
  is `blr_modify(target, new) + marks(1, 2)` (MARK_MERGE), DELETE is
  the positioned-erase shape with marks(1, 2), INSERT re-emits the
  TARGET stream — alias and all — under `blr_store`. Sources read
  ctx 0, target-org fields ctx 1; bare names refuse (catalog-free).
- **FOR SELECT ... [INTO ...] AS CURSOR name**: the ordinary labeled
  FOR loop whose relation2 alias carries the CURSOR NAME exactly
  like a DECLAREd cursor's — no dcl_cursor, no outputs section. The
  INTO clause becomes OPTIONAL; its assign-sources wrap in
  blr_derived_expr. WHERE CURRENT OF in the DO body targets the
  FOR's own context, in scope for the body only.
- **Cursors in TRIGGER bodies**: DECLARE CURSOR works in triggers —
  the declaration keeps its SOURCE slot among the grouped declares
  (the trigger flavor of the deferral law), numbering past OLD/NEW
  (probed at ctx 2). MERGE and AS CURSOR loops ride along.

### Guarded
- WHEN MATCHED AND <cond>, multiple same-kind MERGE branches,
  sub-select sources, bare names in MERGE scope; ORDER BY on an AS
  CURSOR loop; OPEN/FETCH/CLOSE against a FOR cursor; a FOR cursor
  named outside its loop. Gate: `qa/dsql-proc-blr.sh` grew to 110
  checks (12 fresh), `qa/dsql-trig-blr.sh` to 46 (4 fresh — among
  them a trigger MERGE and a trigger AS-CURSOR positioned update,
  neither probed directly); 261 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 22: cursors completed - aliases, aggregates, positioned DML

### Converted
- **WHEN SQLSTATE '<s>'**: handler code 8 + counted string — flip
  thirteen.
- **Handlers carrying handlers**: a handler's block body with its
  OWN WHEN nests `blr_block` again WITH its own error-handler
  section — the slice-20 refusal flipped (fourteen) by one probe.
- **Cursor table aliases + qualified columns**: with `FROM T A` the
  relation2 alias string becomes `"CX" "A"` — cursor name + table
  alias — replacing the schema-qualified table; qualified columns,
  WHERE and ORDER BY refs resolve through the one visible stream
  (flip fifteen).
- **AGGREGATE cursors**: `blr_aggregate` nests inside the
  dcl_cursor rse at ctx+1 — claiming a SECOND context slot (probed
  on a two-cursor body) — with the WHERE inside the inner rse,
  group_by + map as in FOR SELECT, and the outputs and
  fetch-sources as BARE `blr_fid` slots: no blr_derived_expr
  wrapper (flip sixteen). The engine itself demands AS names for
  aggregate columns — the parser requires them too.
- **Positioned DML**: `DELETE ... WHERE CURRENT OF` is `blr_erase`
  at the CURSOR's own context — no fresh slot — with
  `blr_marks(1, 1)` (MARK_POSITIONED) TRAILING the erase, where a
  DML loop's marks(1, 4) LEAD its rse. `UPDATE ... WHERE CURRENT
  OF` is `blr_modify` from the cursor's context to ONE fresh slot,
  marks(1, 1), then the assignments — SET sources read the
  cursor's context (probed: `SALARY = SALARY + 1`). The INTO-less
  `FETCH` that positions them carries an empty begin/end.

### Guarded
- DISTINCT aggregates, HAVING and ORDER BY in aggregate cursors;
  positioned DML against the wrong table or an aggregate cursor.
  Gate: `qa/dsql-proc-blr.sh` grew to 98 checks (11 fresh — among
  them a WHILE-driven sweep pairing FETCH INTO with a multi-column
  positioned UPDATE, never probed directly); 247 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 21: autonomous transactions and cursors

### Converted
- **IN AUTONOMOUS TRANSACTION DO**: `blr_auto_trans`, a sub-code
  byte (0), the statement — composing with blocks and POST_EVENT in
  the battery.
- **Multi-column MATCHING**: one `blr_equiv` per column, left-nested
  under `blr_and` (probed on two, batteried on a three-column upsert
  matching two).
- **WHEN SQLCODE <n>**: handler code 1 + i16 little-endian — flip
  twelve.
- **CURSORS**: `DECLARE name CURSOR FOR (SELECT ...)` is
  `blr_dcl_cursor` — u16 number, the rse whose relation2 alias
  carries the CURSOR NAME like a derived table's, u16 output count,
  `blr_derived_expr`-wrapped outputs. OPEN/CLOSE/FETCH are
  `blr_cursor_stmt` sub-verbs 0/1/2, fetch carrying its
  into-assignments. The battery drives a cursor through a WHILE loop
  guarded by ROW_COUNT.
- **A new ordering law, pinned three ways**: a variable's INIT is
  DEFERRED past cursor declarations that follow it — flushing before
  the next variable's declare or at the section end. Found by the
  gate (a cursor-after-variable battery statement), settled by two
  targeted probes.

### Guarded
- WHEN SQLSTATE (unprobed layout), qualified cursor columns,
  aggregate cursor selects. Gate: `qa/dsql-proc-blr.sh` grew to 87
  checks; 236 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 20: UPDATE OR INSERT and settled probes

### Converted
- **UPDATE OR INSERT**, from the shape slice 19 probed: a begin
  holding a marks-stamped modify-loop whose boolean is `blr_equiv`
  (0x2E — null-safe equality) on the MATCHING column, then
  `if(row_count = 0, store)`. Contexts allocated store, modify-new,
  rse-org IN THAT ORDER — the INSERT half claims its slot first.
  MATCHING is REQUIRED (the default needs the primary key — the
  catalog) and single-column (more are unprobed). The battery runs
  one with an expression VALUES (`:P1 * 10`).
- **CURRENT_CONNECTION / CURRENT_TRANSACTION**: internal_info(1) and
  (2) — the context-code family grows (5=ROW_COUNT, 6=trigger
  action).
- **Slice 19's named probes settled — flips ten and eleven**:
  MULTIPLE handlers per block emit one error-handler section per
  WHEN, sequential; a BLOCK as a handler's body nests blr_block
  AGAIN with no handler section of its own. Both pinned.

### Guarded
- UPDATE OR INSERT without MATCHING (a primary-key catalog lookup),
  multi-column MATCHING, handlers that carry their own handlers.
  Gate: `qa/dsql-proc-blr.sh` grew to 80 checks (6 fresh); 225 unit
  byte-pins.

## 2026-07-28 — fire-crab-dsql slice 19: error handling

### Converted
- **WHEN handlers**: a BEGIN..END carrying WHEN becomes `blr_block`
  — a begin with the guarded statements, `blr_error_handler` with a
  u16 code count and the code, the handler STATEMENT, blr_end. Three
  code kinds probed: WHEN ANY = blr_default_code (4); WHEN EXCEPTION
  <name> = 9, 0, counted name; WHEN GDSCODE <name> = 0, counted
  UPPERCASED name. Handlers work in procedures and triggers alike.
- **The plain-block law confirmed**: a nested BEGIN..END WITHOUT
  handlers stays a DOUBLE begin in both body kinds — blr_block
  belongs to handler-carrying blocks only (a proc IF-block probe
  settled it).
- **ROW_COUNT**: blr_internal_info(5) — beside the trigger-action
  code 6, one family of context codes. The battery feeds it from
  UPDATE and DELETE and guards an EXCEPTION with it.
- **UPDATE OR INSERT probed**, not yet converted: a modify-loop plus
  a row_count-guarded store, with blr_equiv (0x2E — null-safe
  equality) for MATCHING. It holds a named refusal until the next
  slice.

### Guarded
- A BLOCK as a handler body (blr_block nests differently there),
  WHEN SQLCODE/SQLSTATE, multiple handlers per block, UPDATE OR
  INSERT. Gate: `qa/dsql-proc-blr.sh` grew to 73 checks (6 fresh:
  WHEN ANY DO EXIT, division guarded by a parameter, ROW_COUNT into
  IF/EXCEPTION); 220 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 18: domain validation, sequences, events

### Converted
- **The SEVENTH catalog store: domain validation.** A DOMAIN's CHECK
  lands in `RDB$FIELDS.RDB$VALIDATION_BLR` — and its shape DIFFERS
  from a table CHECK's system trigger: the RAW boolean, NOT negated,
  no abort wrapper, between blr_version5 and blr_eoc, with VALUE
  compiling to `blr_fid(0, 0)`. The same clause keyword, two stores,
  two shapes — routed by whether the clause speaks of VALUE.
- **Sequences, two verbs for one concept**: `GEN_ID(seq, inc)` is
  blr_gen_id (counted name + increment value) while
  `NEXT VALUE FOR seq` is blr_gen_id2 (the name alone) — the verb
  chosen by SYNTAX, not semantics.
- **POST_EVENT <value>;**: blr_post + the event-name value, a
  statement in either body kind (a conditional POST_EVENT under IF
  is in the battery).

### Guarded
- (nothing new — the surface grew cleanly.) Gates:
  `qa/dsql-field-blr.sh` grew to 39 checks (5 validations incl.
  VALUE IN (1,2,3) — integer items stay uncast even against a fid)
  and `qa/dsql-trig-blr.sh` to 42; 214 unit byte-pins across seven
  stores.

## 2026-07-28 — fire-crab-dsql slice 17: constraints and two more stores

### Converted
- **Domain defaults**: `RDB$FIELDS.RDB$DEFAULT_VALUE` — the same
  minimal frame as column defaults, read from the domain's catalog
  row (`compile_default` unchanged; the gate grew a domain section).
- **Expression indexes**: `RDB$INDICES.RDB$EXPRESSION_BLR` — a
  COMPUTED BY expression byte-shaped exactly like a computed
  column's (`compile_computed` unchanged; new gate section).
- **CHECK constraints**: the engine's OWN system triggers
  (RDB$TRIGGERS types 1 and 3 — byte-identical): begin, blr_if over
  the NEGATED condition — `CHECK (A < B)` stores blr_geq, the NOT
  fold reused — whose then-branch is blr_abort with blr_gds_code
  'check_constraint', a bare-end else, fields at CONTEXT 1 (the NEW
  record). `compile_check` handles the clause.

### Fixed
- **The CHECK battery exposed a LATENT VIEW-COMPILER GAP**: the
  engine CASTS non-integer IN-list items to the left side's CATALOG
  type — `S IN ('a','b')` stores blr_cast varying2(10) per item, the
  column's declared type, in views and CHECKs alike — and fire-crab
  had only ever pinned integer IN-lists, so a string IN-list would
  have emitted UNCAST bytes. Probed in both stores, then closed:
  integer literals and input parameters (both probed uncast) stay;
  everything else refuses. A refusal slot went into the view gate
  beside the fix.

### Guarded
- String and decimal IN-list items (catalog casts), CHECKs with
  string IN-lists. Gate: `qa/dsql-field-blr.sh` grew to 34 checks
  (12 fresh: 3 domains, 3 indexes, 5 CHECKs incl. BETWEEN and
  compound AND); 207 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 16: the fourth oracle — column BLR

### Converted
- **Oracle number four: column BLR.** A DEFAULT clause is stored
  verbatim in `RDB$RELATION_FIELDS.RDB$DEFAULT_VALUE`, a COMPUTED BY
  expression in `RDB$FIELDS.RDB$COMPUTED_BLR` — both with the
  SMALLEST wrapper of the four oracles: `blr_version5, the value,
  blr_eoc`.
- **Defaults are as narrow as the engine's own grammar**: literals
  (signs folding), NULL, and the niladic context functions —
  CURRENT_DATE 0xA0, CURRENT_TIME 0xA2, CURRENT_TIMESTAMP 0xA1, one
  verb each (`DEFAULT 3 + 4` is an ENGINE syntax error, so fcdsql
  refuses it too).
- **COMPUTED BY takes the whole converted expression surface** with
  the table's columns as bare fields at CONTEXT 0 — arithmetic,
  functions, concatenation, COALESCE, CAST, SUBSTRING, a
  cast-wrapped CASE — the stream is anonymous, so qualified names
  refuse.
- The context functions are Val variants now, usable everywhere the
  expression surface reaches.

### Guarded
- Non-grammar defaults, qualified names in computed expressions, and
  a CASE with FIELD branches in a computed — the engine compiles it,
  but its cast descriptor needs the CATALOG's column types, so the
  catalog-free line holds. New gate: `qa/dsql-field-blr.sh` — 22
  checks; 200 unit byte-pins across four oracles.

## 2026-07-28 — fire-crab-dsql slice 15: calls, exceptions, exit

### Converted
- **EXECUTE PROCEDURE**: `blr_exec_proc` — a counted name, u16 input
  count + values, u16 output count + blr_variable targets
  (`RETURNING_VALUES :v, ...`). Arg-less calls carry two zero words.
- **EXCEPTION <name>**: `blr_abort, 2, counted name`. **EXIT**:
  `blr_leave 0` — it leaves the WRAPPER's label, the same leave verb
  WHILE uses.
- **(FOR) SELECT inside TRIGGER bodies**: the stream takes the next
  context after OLD/NEW, labels share the numbering, and the DO body
  is any statement (no row-send — that is SUSPEND's, and SUSPEND is
  procedure-only).
- **The aggregate-context law GENERALISED**: the aggregate node takes
  stream ctx + 1 wherever the stream lands — probed at 1-over-0
  (slice 8), 3-over-2 (a trigger's singular aggregate select) and
  2-over-1 (an aggregate after a DML). The slice-14 refusal of
  aggregates at nonzero contexts fell to a probe — flip nine — and
  HAVING/ORDER-BY fids now carry the right context everywhere.

### Guarded
- (nothing new — the slice REMOVED a refusal). Gates:
  `qa/dsql-proc-blr.sh` grew to 67 checks, `qa/dsql-trig-blr.sh` to
  38 (12 fresh battery statements incl. RETURNING_VALUES into a
  local and EXCEPTION raised from a trigger); 189 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 14: general procedure bodies

### Converted
- **The statement surfaces UNIFIED**: procedure bodies now run the
  same statement machine as triggers — bodies mix FOR SELECT loops,
  singular SELECT INTOs (into locals too), DML, IF/WHILE and
  SUSPENDs freely, with FOR labels numbering alongside the WHILEs.
  Every prior single-statement shape re-emits byte-identically
  through the general machine (the 174 existing pins are the
  regression net that proved it).
- **Outputs ARE variables**: `R1 = 5;` assigns variable 0; locals
  continue the numbering (interleaved declare/init in procedures
  where triggers group). SUSPEND anywhere is the row send.
- **RETURNS is OPTIONAL**: a no-output procedure carries a ONE-SLOT
  message 1 — just the EOF short — and a flag-only final send
  (probed).
- **Name resolution split**: outside stream scopes a bare name
  resolves local variables FIRST, then input parameters (probed:
  `IF (I1 > 0)` compiles the message reference bare); inside
  selects, subqueries and DML WHEREs a bare name stays a COLUMN —
  variables need their colon — and `:name` reaches locals and
  outputs as blr_variable.

### Guarded
- SUSPEND without outputs, aggregate selects after stream-claiming
  statements (the aggregate-context law is probed only at 0). Gate:
  `qa/dsql-proc-blr.sh` grew to 59 checks (10 fresh multi-statement
  battery statements incl. two-SUSPEND bodies and IF THEN INSERT
  ELSE DELETE); 182 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 13: PSQL control

### Converted
- **DECLARE [VARIABLE]**: declares sit between the outer begin and
  label 0, each null-initialised UNLESS an initialiser replaces the
  null. With several variables, **triggers group ALL declares first,
  THEN the inits — where procedures interleave per variable** (both
  probed: read the bytes, not the symmetry). Bare names resolve to
  local variables FIRST; `v = expr;` assigns to blr_variable.
- **WHILE (c) DO stmt**: blr_label N, blr_loop, begin, blr_if(c,
  body, blr_leave N), end — labels number in ENCOUNTER order after
  the wrapper's 0; nested loops probed (outer 1, inner 2, leaves
  matching).
- **INSERTING / UPDATING / DELETING**: eql(blr_internal_info(literal
  6), literal 1/2/3) — so NOT INSERTING folds to neq through the
  ordinary inverse law, and the predicates compose under AND/OR
  (battery: UPDATING OR DELETING, UPDATING AND v > 100). Multi-event
  headers (BEFORE INSERT OR UPDATE OR DELETE) leave no trace like
  the rest of the header.

### Guarded
- Assignments to undeclared names, bare LEAVE (loop control beyond
  WHILE's own is unconverted). Gate: `qa/dsql-trig-blr.sh` grew to
  34 checks (8 fresh PSQL battery statements); 174 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 12: the DML verbs

### Converted
- **INSERT is `blr_store`(relation, assignments)** — no for-wrapper;
  the target claims the next context and assignments follow the
  column list's order. The list is REQUIRED (without it the mapping
  needs the catalog). VALUES read OLD/NEW freely.
- **DELETE is `blr_for` over a `blr_marks(1, 4)`-stamped rse, then
  `blr_erase(ctx)`** — blr_marks is the DSQL's loop stamp, probed on
  every UPDATE/DELETE and absent on store.
- **UPDATE is the same loop with `blr_modify(org, new,
  assignments)`** — and the NEW-record context is allocated BEFORE
  the rse stream's (probed: modify 3,2 with the rse at 3). SET
  targets write the new context; SET sources and the WHERE read the
  ORG stream (`SET UA = UA + 1` reads ctx 3, writes ctx 2 — pinned).
- Inside a DML's WHERE a bare name binds to the DML's own stream —
  the innermost-scope rule again (battery: `WHERE DEPT_ID =
  OLD.DEPT_ID AND SALARY = 0`, engine-agreed). Contexts keep
  counting across multiple DML statements (a two-DML trigger is in
  the battery); DML composes under IF.

### Guarded
- INSERT without a column list, column/value miscounts (an engine
  error), INSERT ... SELECT (unprobed). Gate: `qa/dsql-trig-blr.sh`
  grew to 24 checks (8 fresh DML battery statements); 166 unit
  byte-pins.

## 2026-07-28 — fire-crab-dsql slice 11: the third oracle — triggers

### Converted
- **Oracle number three: `RDB$TRIGGER_BLR`.** A trigger body is
  compiled by the same DSQL and stored verbatim — with the leanest
  wrapper of the three oracles: blr_begin, blr_label 0, a DOUBLE
  blr_begin holding the statements, three ends, eoc. The HEADER
  (table, BEFORE/AFTER, event, POSITION) leaves NO trace — catalog
  data, like a view's select list.
- **OLD is CONTEXT 0, NEW is CONTEXT 1** — modelled as two
  pseudo-streams, so qualified fields resolve through the ordinary
  path and bare names refuse (ambiguous between the two records).
- **Statements**: `NEW.col = <value>;` is blr_assignment(value,
  field); `IF (cond) THEN stmt [ELSE stmt]` is blr_if — with a bare
  blr_end byte in a MISSING else slot (probed); a nested BEGIN..END
  block is a DOUBLE blr_begin (probed); statements concatenate. The
  whole converted expression surface rides on trigger fields — the
  battery runs UPPER, SUBSTRING, CHAR_LENGTH, a cast-wrapped CASE
  and IN lists against OLD/NEW columns.

### Guarded
- OLD targets (read-only in the engine), bare column names, empty
  bodies, database-level triggers (ON CONNECT — a different
  wrapper). New gate: `qa/dsql-trig-blr.sh` — 14 checks, all
  byte-identical on the first run; 158 unit byte-pins across three
  oracles.

## 2026-07-28 — fire-crab-dsql slice 10: SELECT INTO, FIRST/SKIP, DISTINCT aggregates

### Converted
- **The SINGULAR `SELECT ... INTO`** (no FOR): `blr_for` over
  `blr_singular(rse)` with NO label 1; the for's body holds only the
  assignments, and a trailing `SUSPEND;` compiles as a SIBLING send
  after the for — without it only the final EOF send remains (both
  probed). The whole rse surface (WHERE, aggregates, inputs) rides
  inside.
- **FIRST <n> / SKIP <n>**: rse sub-clauses carrying one value each;
  probed order stream, FIRST, SKIP, boolean, sort.
- **The DISTINCT aggregate verbs**: COUNT/SUM/AVG get dedicated
  verbs (agg_count_distinct 0x5E, agg_total_distinct 0x5F,
  agg_average_distinct 0x60) while **MIN(DISTINCT) and MAX(DISTINCT)
  FOLD to the plain verbs** — probed byte-identical. Two prior
  refusals became features (COUNT(DISTINCT), the bare SELECT INTO
  body) — flips seven and eight.

### Guarded
- `FIRST :param` without parens (an ENGINE syntax error),
  parenthesised FIRST expressions, FIRST/SKIP over aggregate streams
  or in the singular form (unprobed placements). Gate:
  `qa/dsql-proc-blr.sh` grew to 48 checks (11 fresh battery
  statements incl. singular+input+aggregate and a grouped
  COUNT(DISTINCT) with an input); 149 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 9: input parameters

### Converted
- **Input parameters are MESSAGE 0**: one dsc + null-flag blr_short
  per parameter and NO EOF slot (outputs' message 1 has one); the
  whole loop block sits under `blr_receive 0` — its begin's own
  blr_end doubles as the receive's end, and the final EOF send stays
  outside it (probed).
- **`:name` is a direct message reference**: blr_parameter2(0, 2i,
  2i+1) used STRAIGHT as a value — no variable is declared for
  inputs, unlike outputs. Inputs ride anywhere a value does in the
  FOR select: comparisons, arithmetic (`A + :I1`), IN lists,
  BETWEEN two inputs inside an aggregate's source WHERE — all in
  the battery, beside ORDER BY and GROUP BY.
- The slice-7 refusal of input parameters became this feature; its
  gate slot flipped to a positive check (an UNUSED input still
  shapes message 0 and the receive wrapper — checked
  differentially). The sixth refusal-to-feature flip.

### Guarded
- `:name` that misses the input list, inputs inside HAVING (they
  would cross the aggregate boundary — unprobed), and `:name`
  outside a procedure body refuse. Gate: `qa/dsql-proc-blr.sh` grew
  to 37 checks (7 fresh input battery statements); 138 unit
  byte-pins.

## 2026-07-28 — fire-crab-dsql slice 8: aggregates and GROUP BY

### Converted
- **The aggregate is a STREAM**: `blr_aggregate` with its OWN context
  (1) wrapping the source rse (ctx 0) — and the WHERE stays the
  SOURCE rse's boolean, inside the aggregate. Then `blr_group_by`
  (count byte + keys — present even with ZERO keys) and `blr_map`.
- **The verbs**: agg_count (COUNT(*)), agg_count2 (COUNT(v) — counts
  non-null values, a DIFFERENT verb), agg_max/min/total/average.
  Arguments take full value expressions (`SUM(SALARY * 12)` in the
  battery).
- **Two order laws**: the group_by list follows the GROUP BY CLAUSE
  order while the map follows the SELECT-LIST order — probed to
  differ on one statement (`SELECT A, S ... GROUP BY S, A`).
- **Everything downstream speaks blr_fid(1, slot)**: the DO body's
  assignments, ORDER BY's sort keys, and HAVING — the OUTER rse's
  boolean — where a group-key column becomes its slot's fid and an
  aggregate call DEDUPS against the map: a structurally equal
  aggregate REUSES its select-list slot (probed: HAVING COUNT(*)
  beside SELECT COUNT(*) stores fid 1,1 — no third slot) while a
  fresh one APPENDS (HAVING COUNT(*) beside SELECT MAX adds slot 2).

### Guarded
- A plain column beside an aggregate without GROUP BY, GROUP BY
  without aggregates, select columns missing from GROUP BY,
  `COUNT(DISTINCT ...)` (the distinct agg verbs), non-grouped columns
  in HAVING, and LIKE/IN/subqueries over aggregate output refuse.
  Gate: `qa/dsql-proc-blr.sh` grew to 29 checks (10 fresh aggregate
  battery statements incl. a compound HAVING with AND); 134 unit
  byte-pins.

## 2026-07-28 — fire-crab-dsql slice 7: the second oracle — procedures and ORDER BY

### Converted
- **Oracle number two: `RDB$PROCEDURE_BLR`.** A procedure's
  `FOR SELECT ... DO SUSPEND` body holds what a view cannot — ORDER
  BY — and the engine stores its compiled BLR verbatim too.
  `compile_procedure` emits the WHOLE body byte-identically:
  blr_message 1 with 2n+1 dscs (each parameter's dsc FOLLOWED BY a
  null-flag blr_short, then one final blr_short — the EOF flag; the
  dsc encodings are the CAST ones, byte for byte), a blr_declare +
  NULL-init per parameter, blr_stall, two blr_labels, blr_for over
  the rse, field→variable assignments (INTO names pick the
  variables — an out-of-order INTO is in the battery), and twin
  blr_sends: each variable through blr_parameter2 (value slot 2i,
  null slot 2i+1), the EOF flag (parameter 2n) literal short 1
  inside the loop and 0 after it.
- **ORDER BY**: `blr_sort` after the rse's boolean — a count byte,
  then per key blr_ascending or blr_descending and the value. Mixed
  directions probed (DESC, ASC on one statement).
- **The context-base law**: procedure bodies number streams from
  CONTEXT 0 where view BLR numbers from 1 (probed: the FOR stream is
  `blr_relation 'T' 0`). One parser serves both — `P.base` is 1 for
  views, 0 for procedures. The body's WHERE reuses the whole
  converted expression surface (functions, CASE, IN — all at ctx 0).

### Guarded
- Input parameters (they add a second message), subqueries inside
  procedure bodies (contexts unprobed), aliased FOR streams,
  `ORDER BY <position>`, sort expressions, INTO names that miss the
  RETURNS list or miscount the columns, and multi-statement bodies
  all refuse. New gate: `qa/dsql-proc-blr.sh` — 17 checks, every
  battery statement fresh; 121 unit byte-pins across both oracles.

## 2026-07-28 — fire-crab-dsql slice 6: DISTINCT, scalar subselects, derived tables, UNION

### Converted
- **DISTINCT**: `blr_project` after the boolean — a count byte and
  the SELECT LIST's columns. The one place the select list leaves a
  trace in view BLR (everywhere else it compiles away).
- **Scalar subselects as values**: `blr_via(blr_singular(rse),
  value, blr_null)` — usable anywhere a value is: both comparison
  sides, inside arithmetic (`SALARY + (SELECT ...)`), beside other
  subquery predicates.
- **Derived tables**: an rse IN THE STREAM SLOT whose relation2
  alias text is `"ALIAS" "PUBLIC"."TABLE"` — the schema-qualified
  underlying table rides along in the alias (probed; a PLAIN alias
  stays short `"X"`). The whole derived table has ONE context,
  shared by inner and outer references. Rides anywhere a stream can
  (probed as a join's left side). Pass-through column lists only;
  the alias is required.
- **UNION [ALL]**: the statement rse's single stream is `blr_union`
  — its own context byte (1, claimed BEFORE any branch stream, which
  is why the compiler pre-scans for a top-level UNION), a branch
  count, then per branch an rse (branch WHERE inside) and a
  `blr_map` (u16 count, then u16-field-number/value pairs). The
  DISTINCT form appends `blr_project` over `blr_fid(1, 0..n)`;
  UNION ALL does not. Three-branch chains probed (contexts 2, 3, 4).

### Guarded
- Mixed `UNION`/`UNION ALL` chains (they bind by precedence rules
  not yet probed), column-count mismatches (an engine error),
  DISTINCT inside union branches, `DISTINCT *`, DISTINCT over
  expressions, alias-less derived tables and derived union branches
  all refuse. The slice-5 refusal of scalar subselects became a
  feature — its gate slot flipped to a positive check. Gate:
  `qa/dsql-view-blr.sh` grew to 127 checks (17 fresh slice-6 battery
  statements; 3 new refusal slots); 115 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 5: subquery predicates

### Converted
- **EXISTS / SINGULAR**: `blr_any` / `blr_unique` over ONE rse — the
  subquery's WHERE is that rse's boolean and its select list leaves
  no trace, exactly like a view's (`SELECT 1` ≡ `SELECT *`, probed).
  NOT keeps a REAL `blr_not` over both: no inverse verbs.
- **IN (SELECT ...) and the quantified comparisons**: `blr_ansi_any`
  / `blr_ansi_all` with a DOUBLE-NESTED rse — the outer rse's single
  STREAM IS the subquery's rse (which carries the subquery's own
  WHERE), and the quantified comparison is the OUTER rse's boolean.
  `= ANY` compiles byte-identical to IN; SOME to ANY; ALL keeps the
  WRITTEN comparison.
- **The negation law**: the quantifier FLIPS and the comparison
  INVERTS — `NOT IN` is ansi_all + neq, `NOT (A = ANY ...)` the
  same, `NOT (A > ALL ...)` is ansi_any + leq (all probed).
- **Scoping**: subquery streams JOIN the statement's context
  numbering (T=1, U2=2, a subquery's V3T takes 3 — probed) but stay
  INVISIBLE to outer bare names; inside a subquery a bare name binds
  to the subquery's OWN stream (innermost-scope-first; an outer
  reference must be qualified). Aliased subquery streams are
  blr_relation2. Subqueries compose: under AND/OR, inside CASE
  conditions, with expression left-hand sides.

### Guarded
- Scalar subselects as VALUES (`A = (SELECT ...)`), subqueries inside
  ON clauses (they would interleave the join chain's stream
  numbering), multi-stream subqueries and multi-column select lists
  refuse as unconverted. Gate: `qa/dsql-view-blr.sh` grew to 108
  checks (16 fresh slice-5 battery statements; 4 new refusal slots);
  101 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 4: CAST and the conditionals

### Converted
- **CAST**: `blr_cast` + a dsc, each target's layout probed:
  SMALLINT/INTEGER/BIGINT are dtype + scale; NUMERIC(p≤4) is SHORT
  but DECIMAL(p≤9) is ALWAYS LONG (SQL's "at least p"); p 10..=18 is
  INT64 and beyond refuses; VARCHAR/CHAR carry a charset word and a
  length word; DATE/TIME/TIMESTAMP are a bare dtype.
- **Searched CASE and IIF** (byte-identical sugar): ONE `blr_cast`
  over a `blr_value_if` chain — each further WHEN nests in the ELSE
  slot, a missing ELSE is `blr_null`. The cast's descriptor is the
  branches' UNIFIED type, law probed case by case: NULL branches are
  ignored; text branches take blr_text2 at the MAX length
  ('yes'/'no' → CHAR(3)); exact numerics take MAX integer digits +
  MIN scale and the dtype that FITS the total (≤4 short, ≤9 long,
  else int64) — so long(0) ∪ long(-1) WIDENS to int64 (9+1=10
  digits): `CASE ... THEN 1.5 ELSE 0 END` casts to int64 scale -1.
- **Simple CASE**: `blr_decode` — count byte, comparands, count byte,
  results; the ELSE is one extra result and its absence is unmarked.
  NO cast wrapper (probed). **COALESCE**: `blr_coalesce`, count byte
  + values, also wrapper-free — so field arguments are fine there.
- **NULLIF(a, b)**: `cast(value_if(a = b, NULL, a))` — the dsc comes
  from the BRANCHES (NULL and a); b NEVER shapes it (probed:
  NULLIF(1, 2.55) casts to long scale 0).

### Guarded
- A FIELD branch under a cast wrapper refuses — its descriptor lives
  in the catalog and this compiler never guesses one (COALESCE and
  decode take fields freely: no descriptor to compute). Single-arg
  COALESCE (an engine syntax error), FLOAT/NUMERIC(>18) casts,
  all-NULL branch lists and text/numeric mixtures refuse as unprobed.
  Gate: `qa/dsql-view-blr.sh` grew to 90 checks (24 fresh slice-4
  battery statements; 4 new refusal slots); 85 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 3: outer joins, chains, functions

### Converted
- **Outer joins**: `blr_join_type` follows the join's streams and
  precedes its ON boolean, carrying 1=LEFT, 2=RIGHT, 3=FULL — and is
  ABSENT for INNER (probed). `LEFT OUTER JOIN` compiles byte-identical
  to `LEFT JOIN`.
- **Join chains**: each ON binds to its LEFT, so the chain nests left —
  the second join's `blr_join` node holds the first join's node as its
  first stream slot (probed on a three-table chain), and a type byte
  sits only on its own node in a mixed inner/outer chain.
- **INT64 literals**: a literal past blr_long's 32 bits emits
  `blr_int64` (dtype 0x10, one scale byte, 8 little-endian bytes); the
  sign still folds into the literal.
- **The first built-in functions in compiled BLR**: `blr_upcase` /
  `blr_lowcase` (one operand); `blr_strlen` with its length-type byte
  (CHAR_LENGTH=1, OCTET_LENGTH=2 — probed, not assumed); `blr_substring`
  whose start is 0-BASED and compiled as `blr_subtract(<from>, 1)`
  UNFOLDED (probed: `FROM 1` stores subtract(1,1), not literal 0);
  `blr_trim` with a where byte (0=BOTH, 1=LEADING, 2=TRAILING) and a
  spec byte (0=spaces, 1=explicit <what>); a bare `TRIM('a' FROM s)`
  is BOTH. Functions compose (UPPER(TRIM(x)), functions inside ON).

### Fixed
- A hand-written expected pin for `A = -5000000000` was WRONG — the
  compiler was right and the pin invented. The engine probe settled
  it (the pinned bytes now come from RDB$VIEW_BLR, per the project
  rule: never pin what was not probed).

### Guarded
- An unknown name followed by `(` — a UDF or an unconverted built-in —
  refuses instead of falling back to a field read; `SUBSTRING` without
  `FOR` and `CROSS JOIN` refuse as unprobed layouts. Gate:
  `qa/dsql-view-blr.sh` grew to 62 checks (19 fresh slice-3 battery
  statements incl. UPPER-inside-ON and a NULL-hunting outer join);
  52 unit byte-pins.

## 2026-07-28 — fire-crab-dsql slice 2: expressions, IN, streams

### Converted
- **Value expressions** in the compiled BLR: blr_add / subtract /
  multiply / divide / negate / concatenate with the engine's
  precedence; a sign before a NUMERIC LITERAL folds into it (probed:
  `A = -1` stores the negative literal, no negate verb) while
  blr_negate survives before fields; parens reshape the tree.
- **IN lists**: FB5's dedicated `blr_in_list` (value, little-endian
  u16 count, values); `NOT IN` keeps a real blr_not — and the De
  Morgan folder treats InList like LIKE/MISSING.
- **Multi-stream RSEs**: comma-FROM lists emit streams side by side
  with 1-based contexts; `[INNER] JOIN ... ON` emits `blr_join`
  nesting like an rse with the ON clause as its own boolean
  sub-clause; aliases emit `blr_relation2` with the alias UPPERCASED
  IN DOUBLE QUOTES (probed: `FROM T x` stores `"X"`). Qualified
  fields resolve to their stream's context; a BARE field in a
  multi-stream statement refuses — the engine resolves those through
  the catalog, and this catalog-free compiler never guesses a
  context. Gate: `qa/dsql-view-blr.sh` grew to 41 checks (15 fresh
  slice-2 battery statements; LEFT JOIN and bare multi-stream fields
  hold refusal slots); 31 unit byte-pins.

## 2026-07-28 — fire-crab-dsql: SQL → BLR, first slice

### Converted
- **The `fire-crab-dsql` crate** — the beginning of `src/dsql/`'s
  conversion, with the purest oracle in the project: `CREATE VIEW`
  makes the ENGINE's DSQL compile the SELECT and store the BLR
  verbatim in `RDB$VIEW_BLR`, so fire-crab-dsql's output is compared
  BYTE FOR BYTE against the original compiler's for the identical
  statement. First slice: the view-shaped single-relation SELECT with
  WHERE booleans. Probed compilation laws, each pinned: the select
  list leaves NO trace (mapping is positional catalog data); NOT
  compiles away — inverse verbs for comparisons, De Morgan through
  AND/OR — surviving only over LIKE and MISSING; `NOT BETWEEN`
  expands to `lss OR gtr` while BETWEEN stays `blr_between`; IS NULL
  is `blr_missing`; decimal literals keep their written scale; text
  literals are `blr_text2` with charset and length words; AND/OR
  chains nest left. Gate: `qa/dsql-view-blr.sh`, 26 checks — a
  battery deliberately beyond the unit-test pins, plus refusals
  (ORDER BY, arithmetic values, IN, aggregates, joins) that must
  refuse rather than guess.

## 2026-07-28 — predicate-surface completion

### Converted
- **CASE inside WHERE**: the tokenizer lexes the `CASE .. END` span by
  balancing the KEYWORDS (nested CASEs nest, an 'end' inside a string
  literal is skipped) and hands it whole to the expression parser —
  searched, simple, and nested forms as filters.
- **`?` against expression sides**: `WHERE UPPER(S) = ?` claims its
  slot with a bind descriptor SYNTHESIZED from the expression's type;
  at execute the value substitutes as a literal and the term evaluates
  three-valued (`Term::ExprParam` → `ExprCond` at bind).
- **Expressions in JOIN predicates**: arithmetic, functions, CASE and
  column-vs-column over the combined row, through a synthetic
  single-relation view (bare unambiguous names; ambiguous names
  refuse rather than guess a side). Gate:
  `qa/serve-real-predfull.sh`, 20 checks (node-firebird drives the
  parameter phase); wherexpr/nofallback stale refusals flipped
  (36 / 54).

## 2026-07-28 — status-vector fidelity

### Fixed
- **The 22018 conversion error carries its offending string** as an
  `isc_arg_string` in the status vector (`EvalErr::ConversionError`
  gained a payload; the vector writer ships an XDR counted string) —
  isql now prints `conversion error from string "pear"` identically on
  both sides, closing the missing-argument placeholder difference.
- **DML errors gained a vector channel**: `execute_dml` returns
  `ExecErr { Text, Eval }`, and a per-row eval error in a DML's WHERE
  (`UPDATE ... WHERE A / 0 = 1`) answers the engine's own 22012 vector
  instead of a generic SQL error. The wherexpr/aggexpr gates' SQLSTATE
  workarounds flipped back to exact differential checks.

## 2026-07-28 — fallible predicates, expressions everywhere in WHERE

### Converted
- **Full expression comparison sides in WHERE**: `A + 1 > B`, column
  vs column, parenthesised sides, `(A + B) * 2 = 6`, arithmetic
  BETWEEN/IN bounds, CAST/COALESCE/NULLIF/IIF as predicate sides —
  a token-level precedence parser folds operator tokens back into
  expression trees; bare columns and literals keep the classic fast
  paths (parameters, exact numeric terms). Gate:
  `qa/serve-real-wherexpr.sh`, 35 checks.

### Fixed
- **`Predicate::matches` became FALLIBLE** — the architectural change
  under the feature. A per-row eval error (`WHERE A / 0 = 1`, a
  negative length from a column, a failed CAST) now PROPAGATES through
  every predicate consumer and reaches the client with the engine's
  own vector, mid-statement. The "no-raise fence" is gone: previously
  fenced shapes (runtime MOD divisors, column lengths, CAST, DATEADD
  in WHERE) are admitted; the wherefn gate's refusal entries moved to
  differential checks (51).

### Guarded
- Type fences remain (text under MOD/SIGN/ABS), as does the
  `?`-against-expression-side refusal and CASE-in-WHERE. Documented
  differences: some errors surface at EXECUTE in the engine vs first
  FETCH here (one leading blank in isql); a DML WHERE error answers a
  generic SQL error (text channel, not a vector).

## 2026-07-28 — temporal arithmetic

### Converted
- **`DATEADD` / `DATEDIFF`** (both syntaxes each) and the **native
  temporal operators** (`D + 7`, `7 + D`, `TS + 1`, `DATE − DATE`,
  `TS − TS`, `TIME − TIME`). Probed laws: month-end clamping, TIME
  wrapping midnight, DATE absorbing clock units by truncation,
  DATEDIFF's calendar-component YEAR/MONTH vs boundary-crossing clock
  units (signed), MILLISECOND at NUMERIC(18,1), TIME−TIME seconds at
  −4, TIMESTAMP differences as nanodays truncating to 9 exact digits,
  and numeric addends CVT-rounding (D + 0.5 moves a day). DATEDIFF is
  admitted to WHERE (it cannot raise); DATEADD refuses there (range
  errors are mid-cursor). Composes with EXTRACT, CASE, aggregates and
  GROUP BY expressions. Gate: `qa/serve-real-datemath.sh`, 40 checks.

## 2026-07-28 — GROUP BY expressions

### Converted
- **Expression grouping keys**: `GROUP BY UPPER(S)` /
  `EXTRACT(YEAR FROM D)` / `MOD(A, 2)` / `CASE ... END`, and
  `GROUP BY <ordinal>` naming an expression select item — each key
  computed per row into a synthetic value slot, bucketed like a field
  (NULL keys share a bucket). Select-list expressions match group keys
  STRUCTURALLY (parsed trees compare; column names case-insensitive,
  literals exact), so `GROUP BY upper( s )` matches `SELECT UPPER(S)`.
- **HAVING breadth**: expression aggregates (`HAVING SUM(A + ID) > 5`,
  `COUNT(NULLIF(A, 1))`, `SUM(IIF(...))`) fold as hidden items;
  NUMERIC aggregates compare through exact scale alignment
  (`HAVING AVG(N) > 0`, `SUM(N) > 0.10`); text MIN/MAX compare
  pad-trimmed (`HAVING MIN(S) = 'apple'`). Gate:
  `qa/serve-real-groupexpr.sh`, 30 checks; the aggexpr gate's HAVING
  refusal moved to its answered list (38 checks).

### Fixed
- The HAVING aggregate lexer scanned to the FIRST close paren, so a
  nested call (`COUNT(NULLIF(A, 1))`) broke the token; it scans to the
  MATCHING paren now.
- `GROUP BY` split its list on every comma, so `MOD(A, 2)`'s argument
  comma broke the key; top-level commas only now.

## 2026-07-28 — aggregates over expressions

### Converted
- **Expression arguments in every aggregate**: `SUM(A + ID)`,
  `AVG(N * 2)`, `MIN(UPPER(S))`, `MAX(S || '!')`,
  `COUNT(NULLIF(G, 1))`, `SUM(IIF(...))`, `SUM(CASE ... END)`,
  `MIN(EXTRACT(YEAR FROM D))` — evaluated per row before the fold,
  lone and grouped. The group fold became FALLIBLE: an eval error in
  the argument (`SUM(A / 0)`) aborts the fetch with the engine's own
  vector. SUM widens one step (probed: LONG → BIGINT, INT64-ranked →
  INT128 — `SUM(K)` and `SUM(A + ID)` both describe INT128); AVG keeps
  its width. Gate: `qa/serve-real-aggexpr.sh`, 37 checks.

### Fixed
- A lone aggregate's output column was headed `CONSTANT`; the engine
  names it by FUNCTION. `Plan::Scalar` now carries its header name
  (COUNT/MIN/MAX/SUM, GEN_ID for generator reads, CONSTANT for the
  bare-literal case) — the standing difference the previous slice
  documented.
- `GEN_ID(<missing generator>, 0)` answered NULL where the engine
  raises "generator is not defined" — caught by this slice's header
  probes; it now refuses.

### Guarded
- Expression aggregates in HAVING refuse (a later slice); the
  conversion error inside an aggregate raises with the matching
  SQLSTATE 22018 but without the engine's offending-string argument —
  a documented difference, not a silent one.

## 2026-07-28 — the aggregate surface beyond integers

### Converted
- **`AVG`** (SUM/COUNT with truncating-toward-zero division at the
  operand's scale — probed: AVG(1,2)=1, AVG(-3.00, 0.05)=-1.47),
  **MIN/MAX over text and temporal columns** (the column's own type and
  wire form on the wire), **SUM/AVG over scaled numerics** (the
  engine's NUMERIC(18,s) widening), and **`COUNT(DISTINCT col)`**
  (distinct non-NULLs, compared with the predicates' exact equality).
  All of it in lone aggregates, WHERE-filtered, GROUP BY buckets and
  HAVING (including hidden AVG items). Gate: `qa/serve-real-aggfn.sh`,
  36 checks.

### Fixed
- A value wider than its announced wire form now RAISES at emit on the
  plain-output path too (a group's SUM spilling past BIGINT would have
  encoded zero bytes).

### Guarded
- `SUM/AVG/MIN/MAX(DISTINCT ...)`, `AVG` over text, `SUM` over dates
  refuse at prepare. The lone COUNT/MIN/MAX/SUM fast path still headers
  its column `CONSTANT` where the engine names the function — made
  visible by this slice's header checks, kept for now (the COUNT(*)
  fast path is what system relations depend on), AVG routes through
  the group machinery and headers correctly.

## 2026-07-28 — the temporal expression surface

### Converted
- **`EXTRACT`**, temporal literals (`DATE '...'`, `TIME '...'`,
  `TIMESTAMP '...'`), the clock keywords (`CURRENT_DATE`, `LOCALTIME`,
  `LOCALTIMESTAMP`), and DATE/TIME/TIMESTAMP columns as expression
  operands — through conditionals, concatenation, arithmetic on
  extracted parts, and WHERE predicates. Probed conventions: WEEKDAY
  0 = Sunday, YEARDAY 0-based, ISO 8601 week, SECOND at NUMERIC(9,4),
  MILLISECOND at NUMERIC(9,1); wrong parts fail at prepare; DATE vs
  TIMESTAMP converts as midnight. Gate: `qa/serve-real-extract.sh`,
  42 checks.
- **`docs/porting-playbook.md`** — tips for the next agent porting to
  another language: the method (probe first, engine as oracle, refuse
  loudly, diversify fixtures, prove gates fail pre-fix), the core
  algorithms in language-agnostic pseudocode (expression pipeline and
  its emit invariant, dialect-3 scale arithmetic, three-valued logic,
  DNF predicates with the no-raise fence, civil-date math, LIKE), the
  traps that cost real time, and the porting order that worked.

### Guarded
- Mixed temporal kinds (or a temporal beside a number) in a
  conditional refuse at prepare — the wire form could not carry both.
  `CURRENT_TIME`/`CURRENT_TIMESTAMP` (TIME ZONE types) refuse; the
  clock capture happens at plan time, a documented divergence for
  prepare-once-execute-many clients.

## 2026-07-28 — CASE, and the conditional typing law

### Converted
- **CASE expressions**, searched and simple, with full boolean
  conditions (`OR`/`AND`/`NOT`/parenthesised groups, three-valued
  Kleene) — and `IIF` upgraded to the same condition grammar (the
  engine parses IIF into a searched CASE; both header as `CASE`). The
  simple form desugars to `=` conditions, so `WHEN NULL` never matches
  — the engine's rule, for free. Gate: `qa/serve-real-case.sh`,
  44 checks.
- **`docs/expression-surface.md`** — the converted expression subsystem
  documented against its engine sources (`parse.y` precedence,
  `ExprNodes.cpp` scale/promotion laws, `SysFunction.cpp`, CVT
  coercions, the IIF→CASE lowering), with every probed law and the
  refusal policy in one place.

### Fixed
- **The conditional typing law**: a conditional typed from its FIRST
  branch alone, so `COALESCE(A, 0.5)` — integer first, scaled second —
  announced scale 0 and the scaled branch's raw value could not decode
  (0.5 read as 0.05, or an overflow refusal). Probed: the engine
  announces scale −1 and prints `-7.0`. Two rules close it: any
  exact-numeric branch beside integer ones types the conditional
  Numeric at the branches' minimum scale, and every branch value is
  ALIGNED to the announced scale at emit (`value_of`). A latent bug in
  ALL the older conditionals, exposed by the new gate's mixed-scale
  branches.

## 2026-07-28 — the scalar-function surface

### Converted
- **Built-in scalar functions** in the select list, computed columns and
  everywhere expressions go: `UPPER`, `LOWER`, `CHAR_LENGTH` /
  `CHARACTER_LENGTH`, `OCTET_LENGTH`, `SUBSTRING (FROM/FOR)`, `TRIM`
  (sides, multi-character `<what>`), `LEFT`, `RIGHT`, `REPLACE`,
  `POSITION` (both syntaxes, optional start), `REVERSE`, `ABS`, `MOD`,
  `SIGN`, `LPAD`, `RPAD` — the parser's string intrinsics
  (`blr_upcase`, `blr_substring`, `blr_trim`, `blr_strlen`) plus the
  `SysFunction.cpp` table. Every semantic probed against the engine
  before implementation; a literal negative `SUBSTRING` length fails at
  PREPARE with the engine's own `isc_bad_substring_length` vector
  (`Plan::RefusedEval`). Gate: `qa/serve-real-functions.sh`, 80 checks.
- **Function calls in WHERE** — a call on either side of a comparison,
  under `IS [NOT] NULL`, as a `LIKE` subject, inside `BETWEEN`/`IN`,
  under `AND`/`OR`/`NOT`, in SELECT and DML alike; evaluated per row
  through the select-list expression machinery with the predicate
  surface's three-valued logic and pad-insensitive text compare. Gate:
  `qa/serve-real-wherefn.sh`, 51 checks.

### Fixed
- The query splitter took the FIRST `FROM` in the statement —
  `SUBSTRING(S FROM 2)` and `TRIM(x FROM y)` carry their own `FROM`
  inside the select list's parentheses and broke the split. The clause
  `FROM` is now the first at paren depth zero on a literal-masked copy,
  which also stops a `' FROM '` inside a string literal splitting the
  query (a latent bug the new tests pin).
- An un-aliased `IIF` output column was headed `IIF`; the engine parses
  IIF into a searched CASE and heads it `CASE`. Invisible until now
  because the conditionals gate compares with headings off.

### Guarded
- A WHERE term answers only true/false and cannot carry the engine's
  mid-cursor error, so any predicate expression whose per-row
  evaluation could RAISE (`MOD` by a non-literal or zero divisor, a
  length from a column, a text operand under a numeric function, `CAST`)
  refuses at prepare — never admitted to silently exclude a row the
  engine would have raised on.
- A malformed call (`UPPER()`, `TRIM(LEADING S)`) refuses at prepare via
  the `names_expr_call` guard — the conditionals' malformed-call rule
  extended to every function name — rather than being misread as a
  column name.

## 2026-07-27 — the query surface rounds out

### Converted
- Subqueries in WHERE: `IN` / `NOT IN` / `EXISTS` / `NOT EXISTS` /
  scalar, evaluated up front and folded into the outer predicate
  (a correlated `EXISTS` runs as a semi-join).
- PSQL execution: `EXECUTE PROCEDURE` interpreted from the stored
  source; DML inside bodies; selectable procedures (`SUSPEND`, a
  procedure as a row source); `FOR SELECT` cursor loops.
- `UPDATE ... SET col = <expression>`, evaluated per row against the
  pre-statement row (SQL's simultaneous assignment: `SET A = B, B = A`
  swaps).
- Views: `RDB$VIEW_SOURCE` expanded and re-planned against the base
  table (positional rename map from `RDB$RELATION_FIELDS`).
- `UNION` / `UNION ALL`; `INSERT ... SELECT` through one shared
  row-source path; result modifiers `FIRST` / `SKIP` / `DISTINCT` /
  `ROWS` in the engine's grammar order.
- Conditional expressions `COALESCE` / `NULLIF` / `IIF` — the three NULL
  rules probed and pinned.
- Transaction rollback, statement-level rollback, and `SAVEPOINT`
  (whose bug was the statement-TYPE code: clients dispatch on it).

### Fixed
- Per-handle statement state — the server had served one statement per
  connection, which made a second prepare clobber the first and
  libfbclient segfault in teardown (found by the firebird-qa tree run).
- Record images are `fmt_length` exactly, no 4-byte rounding — the
  engine BUGCHECKed (sqz.cpp:179) once an UPDATE packed a slack image.

### Guarded
- The fixed-answer fallback (4242) closed at the root: an unplannable
  query RAISES; `qa/serve-real-nofallback.sh` hunts the leak across
  every surface. Writing the gate found five leaks the per-surface
  gates had missed, one a real correctness bug (a qualified outer
  column in a correlated `EXISTS`).
- Refusals fail at PREPARE, not mid-cursor — mid-cursor refusals made
  clients report "request synchronization error" and drop the
  connection (which is what libfbclient segfaults on).

## 2026-07-25/26 — DDL breadth, triggers, INT128

### Converted
- Expression→BLR compiler: computed columns (`COMPUTED BY`) through
  CREATE/ALTER/DROP; CHECK constraints (the boolean layer, a negated
  De-Morgan trigger pair); user `CREATE TRIGGER` — all six events,
  `DECLARE VARIABLE`, `WHILE`, `EXCEPTION`, nested blocks, `WHEN`
  handlers (named, `GDSCODE`/`SQLCODE`, `ANY`), embedded
  UPDATE/DELETE — byte-exact BLR the engine then executes.
- FK referential actions: `CASCADE`, `SET NULL`, `SET DEFAULT`,
  multi-column keys; NO-ACTION partner checks enforced in the DML path;
  the FK-parent DML guard.
- INT128 end to end: declarations (`NUMERIC(19..38)`), expression
  results with the engine's dtype promotion rules, index keys
  (`idx_bcd` BCD encoding, PMAX 39), WHERE predicates over scaled
  NUMERIC/DECIMAL/INT128 with exact i128 scale alignment.
- Column DEFAULTs applied on fire-crab's own INSERT, session-dependent
  defaults (`USER`, `CURRENT_CONNECTION`, ...) evaluated per attachment.
- IDENTITY columns (both kinds, RESTART, SET GENERATED, DROP IDENTITY),
  column POSITION, GLOBAL TEMPORARY TABLEs, domain-typed columns with
  overrides, `COMMENT ON DATABASE`, GRANT/REVOKE on
  procedures/functions/sequences/exceptions.
- `op_drop_database`, database aliases via `databases.conf`,
  `op_disconnect`/`op_execute2`, real-width text describes, the SRP
  proof compared by value (an auth flake fixed).

## 2026-07-24 — the security catalog and the object zoo

### Converted
- GRANT / REVOKE with the engine's recomputed ACLs — including the full
  per-column ACL compiler ported from `grant.epp` (squeeze-and-reappend
  ordering), role membership with the admin option, and
  `REVOKE GRANT OPTION FOR`.
- CREATE / DROP / ALTER for sequences, exceptions, roles, domains;
  `COMMENT ON` across the object zoo (a text blob whose charset byte
  only a byte-compare could catch); `SET STATISTICS`; ALTER INDEX
  ACTIVE/INACTIVE with index selectivity written the way the engine
  computes it.
- FOREIGN KEY in CREATE TABLE and by ALTER (the gbak-restore blocker
  solved); named PRIMARY KEY / UNIQUE constraints; DROP CONSTRAINT with
  the engine's deferred index drop.
- `RDB$FIELD_LENGTH` is the BYTE length — a divergence found by the
  domain slice and then fixed everywhere, making fire-crab's
  `RDB$RUNTIME` blob byte-identical to the engine's.

## 2026-07-23 — ALTER TABLE, and the expression surface begins

### Converted
- ALTER TABLE ADD / DROP COLUMN / ALTER TYPE — catalog amendment via new
  format versions, the field-id hole, RLE-packed in-place updates;
  SET/DROP NOT NULL (the first constraint the engine enforces on a
  fire-crab-written file without a restore).
- Select-list expression surface: `/` and `||`, `CAST`, numeric
  operands, dialect-3 scale arithmetic (probed rules), decimal
  literals; `GEN_ID(name, step)` / `NEXT VALUE FOR` — a SELECT that
  writes; auto-id INSERTs; SHOW PROCEDURE source.

## 2026-07-22 — from first SELECT to the firebird-qa milestone

### Converted
- The wire SERVER grew from answering `SELECT COUNT(*)` to: projections,
  WHERE (three-valued), ORDER BY (engine NULL order), aggregates,
  GROUP BY, HAVING, INNER and OUTER equi-joins, native wire types,
  BLOB content over the blob ops, INT128 + DECFLOAT (decNumber-exact
  rendering), TIME ZONE types, system-table projections through
  formats computed the way `ini.epp` computes them.
- The write path: INSERT into real pages, UPDATE/DELETE version chains
  the engine's own sweep collects, page allocation, B-tree index
  maintenance with splits, multi-segment and DESCENDING keys, parameter
  binding with engine-CVT coercions, the LIKE/BETWEEN/IN predicate
  surface, CREATE TABLE the engine adopts, PK/NOT NULL/CREATE
  INDEX/DROP TABLE the engine enforces and navigates.
- The outside faces: the python firebird-driver, the Services API +
  `op_create`, MON$ virtual tables — **the official firebird-qa pytest
  suite bootstraps against fire-crab and tests pass**; `SHOW` over the
  legacy BLR request API (a request-execution subsystem beside DSQL),
  generator reads and writes.

## 2026-07-21 — the storage layer, bottom-up

### Converted
- ODS page structures (header, TIP, PIP, pointer, data pages) with a
  gstat differential across 123 real databases; record RLE compression
  round-tripped; full-row decoding through `RDB$FORMATS` (blob
  assembly included) against live SELECTs; B-tree leaf walks against
  live ORDER BY; the transaction system (TIP chain, delta
  back-versions, MVCC visibility) against a file frozen
  mid-uncommitted-work; GC/sweep prediction against `gfix -sweep`;
  BLR decoding against the engine's own printer; the wire protocol as
  a CLIENT — XDR, SRP-256 from scratch, Arc4 — logging in to the real
  engine and running SELECTs that match isql row-for-row.
