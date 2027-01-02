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
v0.5.97 (2026-12-31) functions that read tables called from any statement, SELECT reports its row count,
v0.5.98 (2026-12-31) selectable procedures as tables, views over them, IN and BETWEEN of variables by index,
v0.5.99 (2027-01-01) parameters and variables of domains compiled and checked, private members of packages, nested procedures read as rows, events and context of DDL triggers, totals of expressions read a row at a time,
v0.5.100 (2027-01-01) arguments by name, selects and computed columns of any shape, faster DDL,
v0.5.101 (2027-01-01) the national collations,
v0.5.102 (2027-01-01) collations of domains, computed columns and views, collated sorts and joins by weights,
v0.5.103 (2027-01-02) temporary tables declared in routines,
v0.5.104 (2027-01-02) text outside ASCII and RDB$ERROR in compiled routines, statements with triggers that write in
linear time,
v0.5.105 (2027-01-02) the plan lines of one table as the engine's optimizer chooses them, indexes of every kind read by
the executor. The full per-increment record is the git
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

## v0.5.105 — 2027-01-02

The plan lines of one table and of joins as the engine's optimizer chooses them, composed for whole statements;
indexes of texts, dates, several columns and expressions read by the executor.
The full sweep: 724 gates, 32,115 checks the same as the engine.
The upstream suite: 1624 of 2892.

## 2027-01-02 — plan lines, and the indexes the executor reads (`ods`, `opt`, `dsql`, `exe`, `wire`)

- **Faster**: the executor reads an index of texts, dates, several columns or an expression; it knew those of one number
  and scanned the table for the rest. Over 300,000 rows a lookup of a text, a date or two columns takes 1 to 4 ms, where
  it took 50 to 230 (the engine 1 to 5). Ranges behind equal columns, `STARTING WITH`, `LIKE 'x%'`, `IS NULL`, `IN` and
  the two sides of an OR are looked up too, and of several indexes the most selective is read (`crates/exe/src/bands.rs`).
- **Converted**: the choice of indexes for one table is the engine's (`Retrieval.cpp`, `crates/opt/src/retrieval.rs`):
  compound, descending, partial, boolean and expression indexes, several for one condition, the index an ORDER BY,
  GROUP BY, MIN or MAX walks, a user's `PLAN`.
- **Converted**: the legacy plan of a whole statement is put together from those of its parts
  (`crates/wire/src/plan_lines.rs`): derived tables, CTEs, views, unions, DISTINCT, subqueries each under its own line,
  semi-joins, UPDATE and DELETE.
- **Converted**: the order, the nesting and the kind (loops, hashes) of a join of tables are the engine's
  (`InnerJoin.cpp`, `OuterJoin.cpp`, `Optimizer.cpp`; `crates/opt/src/rivers.rs`): inner, outer, full and crossed ones,
  lists, under ORDER BY, GROUP BY and FIRST. Not yet those of views, derived tables and subqueries.
- **Converted**: a join in parentheses on the right of a join (`A LEFT JOIN (B JOIN C ON ..) ON ..`), run as the chain with
  the same rows (`crates/wire/src/joins.rs`); one with an outer join between two such joins has none and is refused.
- **Converted**: the explained plan of one table's read has the scans the optimizer chose, with their bounds.
- **Converted**: a result of more columns than the client's buffer describes is described in parts, as the client asks on.
- **Converted**: `CREATE INDEX .. WHERE <boolean column>`, `NOT` and `IS TRUE` of one.
- Gate: `planlines` - 318 statements and 1,100 random ones planned on both servers, 480 random joins, the rows of 150
  more, and the rows of 1,250 random conditions over indexes of every kind.

## v0.5.104 — 2027-01-02

Text outside ASCII, RDB$ERROR and exceptions of triggers in compiled routines;
statements whose triggers write take time by their rows, not by the square of them.
The full sweep: 723 gates, 32,089 checks the same as the engine.
The upstream suite: 1558 of 2892.

## 2027-01-02 — text outside ASCII and RDB$ERROR in compiled routines (`ods`, `dsql`, `exe`, `wire`)

- **Faster**: a statement over a table whose triggers write took time by the square of its rows: `INSERT .. SELECT` of
  4,000 rows with one such trigger 16.7 s, now 0.5 s (the engine 1.0), and 64,000 rows 8.8 s (the engine over 50). The
  transaction's ids, one for each row, are kept as ranges instead of a list read through for every one.
- **Faster**: a stored function called from a routine is found and set up once: a million calls 1.1 s, with arguments
  1.25 (1.5 and 1.8 before; the engine 1.4 and 1.2).
- **Fixed**: a trigger's BLR has its string literals in the attachment's character set, as the engine's (it had them in NONE).
- **Converted**: text outside ASCII in compiled bodies - literals, parameters, widths, UPPER and LOWER, comparisons - where
  all of a request is UTF8. Where several sets meet, it is refused as before.
- **Converted**: `RDB$ERROR(GDSCODE | SQLCODE | SQLSTATE | EXCEPTION | MESSAGE)`, the message with every place the error
  came through; `CONTAINING`, `LIKE .. ESCAPE`, `SIMILAR TO` and `TRIM(<text> FROM ..)` in compiled bodies.
- **Converted**: a compiled routine writes a table whose triggers raise exceptions; an error names the trigger and its
  line, then the routines around it. One raised again by a handler (`EXCEPTION;`) has both stacks at any depth.
- Gate: `bodytext`.

## v0.5.103 — 2027-01-02

Temporary tables declared in routines (DECLARE LOCAL TEMPORARY TABLE).
The full sweep: 722 gates, 32,079 checks the same as the engine.
The upstream suite: 1557 of 2893.

## 2027-01-02 — temporary tables declared in routines (`ods`, `dsql`, `exe`, `wire`)

- **Converted**: `DECLARE [LOCAL] TEMPORARY TABLE` in procedures, functions, packages, triggers of tables and of
  transactions, EXECUTE BLOCK and nested routines, with its indices and NOT NULLs. The compiler writes the engine's BLR
  (`blr_dcl_local_table`, `blr_local_table_id`, `blr_outer_map`, columns by `blr_fid`); the executor keeps the rows with
  the running routine: each level of a recursion has its own, a nested routine and an autonomous transaction see those
  of the routine around them, an error takes back what its block did. Errors, places and dependencies are the engine's.
- **Converted**: database triggers whose bodies declare routines or tables run through the compiler.
- **Converted**: in bodies only the executor runs, `RDB$GET_CONTEXT` and `RDB$SET_CONTEXT`; `SUM` and `AVG` of INT128
  far from its range; texts assigned to FLOAT and DOUBLE; `RETURNING` of a condition (`RETURNING NOT B INTO C`).
- **Fixed**: `CRYPT_HASH(X)` without its USING is the engine's Token unknown, at its place.
- **Faster**: a row of a declared table is found by an index on an integer column: 5,000 such reads of 5,000 rows take
  0.03 s, as in the engine, where reading the table for each took 12.6.
- Gate: `localtables` (scripts on both servers; the engine checks and runs the routines made here).

## v0.5.102 — 2027-01-01

Collations of domains, computed columns and views; collated sorts and joins by weights;
a column of a domain changes its type without changing the domain.
The full sweep: 721 gates, 32,035 checks the same as the engine.
The upstream suite: 1550 of 2892.

## 2027-01-01 — collations of domains, computed columns and views (`ods`, `dsql`, `exe`, `wire`)

- **Fixed, serious**: `ALTER TABLE T ALTER C TYPE ..` of a column of a domain changed the DOMAIN, and with it every
  table that uses it. The column now leaves its domain, which stays as it was; `TYPE <domain>` works too.
- **Fixed**: LIKE under a written COLLATE inside IIF and CASE ignored the collation.
- **Fixed**: a derived table of constants over a GROUP BY (`SELECT X FROM (SELECT 1 + 1 X FROM T GROUP BY 1)`) answered
  0 or NULL.
- **Fixed**: DECODE and a simple CASE keep the length of the branch they take (`DECODE(1, 1, 'a', 'bcd') || '|'` is `a|`),
  where IIF, a searched CASE and COALESCE pad; MIN, MAX, a window and a computed column over one pad as well.
- **Fixed**: two collations of one character set in a comparison: the greater of the two decides, a written one or not.
- **Fixed**: a view's expression column is stored with the collation its value has (it was stored with none).
- **Converted**: COLLATE after a domain in a column's definition; computed columns with the collation of their expression;
  LIKE and STARTING WITH under any collation in plans and in stored code.
- **Faster**: a collated text is weighed once for a sort, a group or a join. Over 200,000 rows, `COUNT(DISTINCT)` of a
  collated column takes 0.25 s and a join on one 1.9 s (both took minutes), GROUP BY 0.65 s (1.2), ORDER BY 0.8 s (1.2).
- Gate: `collcols`.

## v0.5.101 — 2027-01-01

The collations of the single-byte character sets, and the attributes a collation
of theirs takes.
The full sweep: 720 gates, 32,015 checks the same as the engine.
The upstream suite: 1545 of 2892.

## 2027-01-01 — the national collations (`ods`, `dsql`, `exe`, `wire`)

- **Converted**: every collation of the single-byte character sets (`DE_DE`, `PXW_CSY`, `WIN_CZ_CI_AI`,
  `DB_FRA850`, `PDOX_CYRL` ..): 86 tables of weights taken from the engine's own sources by
  `qa/narrow-tables.py`, where `PXW_INTL` alone was known. They order, group, compare, fold case, match LIKE,
  CONTAINING and STARTING WITH, and key an index, in tables, domains, views and stored code.
- **Converted**: `CREATE COLLATION` over them, with CASE / ACCENT INSENSITIVE, NO PAD and their specific
  attributes; `FROM EXTERNAL ('..')`; no FROM at all; the ICU collation every such set has
  (`WIN1251_UNICODE`).
- **Converted**: a folding collation's key says less than its comparison: under `DE_DE` without case and accents
  'ß' and 'ss' are one value to DISTINCT, to a sort and to a unique index, and are not equal.
- **Fixed**: TRIM under a folding collation takes what it finds by that collation (`TRIM('a' FROM 'AbA')`).
- **Fixed**: LIST over a NONE or OCTETS column joined its bytes as UTF-8 text: OCTET_LENGTH, HASH and the
  client saw two bytes for each above 127.
- **Faster**: comparing a collated column builds no key per row.
- Gate: `narrow` (every collation, 211 strings each; the engine checks and reads the indexes made here).

## v0.5.100 — 2027-01-01

Arguments by name; selects, views and writes the compiler describes and runs; computed
columns of any expression; DDL in a large catalog 3 to 6 times faster.
The full sweep: 719 gates, 32,004 checks the same as the engine.
The upstream suite: 1520 of 2892.

## 2027-01-01 — arguments by name, selects of any shape, computed columns (`ods`, `dsql`, `exe`, `wire`)

**Converted**
- Arguments by name and `DEFAULT` in calls of procedures and functions, `FROM P(A => 1)` too, each with the engine's error.
- Views and compiled bodies: UNION branches that join, group, number rows or read derived tables; recursive and derived
  selects of any shape (the recursion compiler of its own is gone, 2,800 lines); windows over derived tables; `INTO
  NEW.<column>` in BEFORE triggers; lists in HAVING; hex, INT128 and DECFLOAT literals; `FETCH FIRST ROW ONLY`.
- **A SELECT, a view or a write the planner has no reading of is described and run by the compiler**
  (`dsql::describe_select`): types, names, sources and nullability as the engine describes them.
- Computed columns of any expression: subqueries, procedures, stored functions, sequences, other computed columns, wide
  literals; several in one ALTER; `ALTER .. TYPE .. COMPUTED BY`. An unknown column, one declared later and the column
  itself are the engine's errors, placed.
- UPDATE, DELETE and INSERT .. SELECT over such columns.

**Fixed**
- A view's column that is a computed column of its table was stored with the expression in the relation's summary
  (RDB$RUNTIME). The engine compiles it over the view: where it reads a column the view has not, the engine refused every
  read of the view with 42S22.
- A computed text over columns of a UTF8 database was stored without its character set.
- A subquery in a computed column read no row of its own table in compiled selects.
- What a computed column draws from a sequence is kept after a SELECT.
- `CAST(.. AS VARCHAR(n))` in a stored view has the database's character set.
- INT128 arithmetic out of range gives the engine's error for each case.

**Faster**
- DDL in a database with many objects: a walk of a system table compares the name in the stored row and decodes only the
  rows that have it; a record is unpacked into a buffer of its size; the functions' signatures are found by name. With
  200 of each object, CREATE VIEW 168 -> 36 ms, CREATE OR ALTER PROCEDURE 26 -> 6, DROP PROCEDURE 30 -> 5, CREATE
  TRIGGER 24 -> 6.

New gates: `argnames`, `selects`, `compiled`.

## v0.5.99 — 2027-01-01

Domains, private package members and nested procedures read as rows in compiled code;
DDL triggers see every event; totals of expressions read a row at a time.
The full sweep: 716 gates, 31,931 checks the same as the engine.
The upstream suite: 1468 of 2893.

## 2027-01-01 — domains in stored code, private members, nested procedures as rows (`dsql`, `exe`, `ods`, `wire`)

**Converted**
- Parameters, variables and CASTs of domains in routines: DEFAULT, NOT NULL and CHECK, each error with its place.
- Members of a package's body that its header does not have.
- A procedure declared in a routine is a stream (`blr_select_procedure`, `blr_subproc`): joined, sorted, in a subquery,
  in a cursor, one from another; what its body names the routine depends on.
- Parameter defaults: BIGINT, NUMERIC and approximate literals, `DATE '..'`, TRUE and FALSE. `RETURNING_VALUES (..)`.
- COMMENT ON the parameters of package members; `IS [NOT] TRUE | FALSE | UNKNOWN`; BOOLEAN domains with a CHECK.
- DDL triggers: CREATE OR ALTER, ALTER ROLE, ALTER SEQUENCE and SET GENERATOR, ALTER DOMAIN .. TO and its DEFAULT fire
  them; the context gives EVENT_TYPE, OBJECT_TYPE, SCHEMA_NAME, OLD_OBJECT_NAME and NEW_OBJECT_NAME.

**Fixed**
- COMMENT, GRANT and REVOKE were refused in a database with a DDL trigger.
- A RECREATE fired the event of its CREATE twice; a DDL trigger did not fire for its own creation, as the engine's does.
- The errors of package headers and bodies name the verb written, and a member declared twice.
- SUM over a stored function that gives BIGINT was announced as BIGINT (INT128 in the engine), AVG of its multiple too;
  aggregates of functions that give NUMERIC or INT128 were refused.

**Faster**
- An aggregate of expressions over one table reads it a few pages at a time and holds no row: a third to a half less
  time over 100,000 rows (`COUNT(*) .. WHERE A + 1 = 2` 85 -> 45 ms).

- Gates `domainvars`, `privatemembers`, `nestedrows`, `aggwalk`.

## v0.5.98 — 2026-12-31

A selectable procedure is read wherever a table is, and a view may stand on one.
BETWEEN and IN of variables use the index in compiled code.
The full sweep: 712 gates, 31,903 checks the same as the engine.
The upstream suite: 1454 of 2892.

## 2026-12-31 — selectable procedures as tables, keys a variable names (`exe`, `dsql`, `ods`, `burp`, `wire`)

**Converted**
- A selectable procedure is a stream of compiled code (`blr_procedure` .. `blr_procedure4`): in writes, subqueries,
  MERGE sources, cursors, blocks, over a package's procedure, one that reads its own rows, and in a join that hands it
  each row's values. A SELECT the planner refuses over one is described by a stand-in and run compiled. Of 370
  statements 47 are refused, 251 before.
- Views over procedures, plain and packaged, alone, joined, in subqueries and UNIONs: BLR, `RDB$VIEW_RELATIONS` (context
  type 2, the package) and dependencies are the engine's; backed up and restored in both directions.
- `IN` lists of arithmetic, functions, COALESCE and NULLs, cast to the list's common type; a SELECT list's text literal
  under an attachment without a character set.
- INSERT .. VALUES with subqueries inside a loop.

**Fixed**
- A view's expression columns recorded no dependencies: a table such a column reads could be dropped under the view.
- Compiled code read the catalog's newest record without asking whether its transaction had committed: a DROP refused or
  rolled back left a procedure, function or index it could not find.
- Compiled writes refused a table one of whose indexes was dropped or inactive. It is keyed as long as its tree stands.
- `FOR SELECT .., (SELECT .. FROM X) .. INTO ..` whose body writes X: the subquery sees X as the loop began, the body's
  own subqueries as it is.

- A routine that reads the table a statement writes, called beside or inside a subquery: `UPDATE T SET K = F() + (SELECT
  ..)` worked out every row's values before the first write. They are worked out as each row's turn comes, the subquery's
  own tables as the statement began. In a condition, a subquery that reads nothing of the row is asked once, as the
  engine does; an EXISTS or IN it may hash is refused where the two ways differ. Of 295 such statements v0.5.97 gave 86
  another result; now 98 are refused and one error text differs.
- A procedure without a SUSPEND is refused as a table of compiled code.
- Compiled code gave COALESCE, MAXVALUE and MINVALUE the type of the value picked, not the list's: `COALESCE(1, 2.50)`
  is `1.00` as text, `MINVALUE('a', 'bc')` is `'a '`, a CHAR column in COALESCE is padded to the longest. A descriptor
  now carries its scale, through aggregates, subqueries and stored functions.
- A computed column is cast to its own type in compiled code (CORE-5097): `C1 INTEGER COMPUTED BY (1.2)` is 1, and 1 as
  text. FLOAT and BOOLEAN ones in the source interpreter too.
- Compiled code joins DOUBLE PRECISION, FLOAT, INT128 and DECFLOAT values to text, and assigns the last two to text.

**Faster**
- `BETWEEN :A AND :B` and `IN (:A, :B)` in compiled code read the index; they read the whole table. 300 such lookups in
  20,000 rows 3,460 -> 4 ms.

- Gates `procrows`, `listtypes` (6,660 answers of value lists; 426 are known to differ, 501 before) and `computedtypes`
  (2,394 answers; 52 are known to differ); 235 statements more in `callseen`.
- The documents: the README, the roadmap, the subsystem map, the QA page and TODO.md rewritten to what holds today. The
  frozen history and ledger of the roadmap and the old conversion plan are removed (they are in v0.5.97), and the entries
  before v0.1.0 moved to two files under `docs/`. `qa/backlog.sh` runs the statements known to differ.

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
- **Fixed**: `GROUP BY X` in a derived table, where X names both an item and a column (`SELECT ID / 10 ID, COUNT(*)
  .. GROUP BY ID`), grouped by the column: as many groups as it has values, where the engine has one for each item.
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

## Before v0.1.0

The increments up to it are in [docs/changelog-2026-12.md](docs/changelog-2026-12.md) and
[docs/changelog-2026-07-to-11.md](docs/changelog-2026-07-to-11.md).
