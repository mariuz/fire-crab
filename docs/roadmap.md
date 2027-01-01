# fire-crab roadmap

What is left between this server and Firebird 6, in the order it is taken up. The method is in
[methodology.md](methodology.md), what is finished in the [changelog](../CHANGELOG.md), and the single open items are in
[TODO.md](../TODO.md).

The rule for all of it: the engine is the specification, and every claim is checked against the live server. When its
answer is not known, this server refuses.

## Where it stands (2027-01-01)

| | |
|---|---|
| Reference engine | LI-T6.0.0.2182 |
| Upstream suite | 1,468 of 2,893 tests (50.7%, v0.5.99); the engine 2,485 of 2,899 |
| Gates | 719 `qa/serve-real-*.sh`; a full sweep takes about half an hour at eight gates at once |
| Expected red | 8 gates in [`qa/known-red.txt`](../qa/known-red.txt), all pinned to a newer engine build |

A statement is compiled to BLR by `dsql`, planned by `opt` and run by `exe`, as in the engine. This holds for queries,
writes, MERGE, and the bodies of procedures, functions, triggers and blocks. What that route does not take goes to the
older interpreter in `wire`, or is refused. The interpreter is still the larger part of `wire/src/server.rs`.

## The order of work

**1. Finish the compiled route.** It decides both how much works and how fast it is.

- Scalar subqueries of any shape: a recursion, a `LIST`, a UNION beside another subquery. This is next.
- Functions and procedures that write, called from a query or a write.
- What the interpreter still answers: MERGE with subqueries in RETURNING, views over UNIONs in loops, named exceptions
  in handlers, collated text in some shapes.
- Then the interpreter's code goes, form by form.

**2. Wrong answers and refusals of the backlog** below, wrong answers first.

**3. Statements that are refused whole:** schemas, shadows, publication, mappings, external tables, blob filters,
encryption of the file.

**4. Monitoring, services and system packages:** the MON$ statistics tables; repair, validate and database properties;
`RDB$BLOB_UTIL`, `RDB$PROFILER`, and the rest of `RDB$TIME_ZONE_UTIL` and `RDB$SQL`.

**5. A database shared by processes:** a lock table in shared memory, file locks, the page cache under memory pressure,
collection of old versions in the background.

**6. What does not exist yet:** the batch API, UDRs and other plugins, replication, Windows.

**7. The client side:** a client library in Rust, and `isql`, `gbak`, `gfix`, `gsec` and `nbackup` of our own.

Speed goes with every step: each release measures the statements it touched beside the engine. The next targets are in
[TODO.md](../TODO.md) under Speed. Beside the steps run the [proofs](formal-verification.md) and the
[bridges between the two engines](cross-engine-roadmap.md).

## Backlog

These are the statements that were once found to differ, 153 of them, in [`qa/backlog.txt`](../qa/backlog.txt).
`qa/backlog.sh` runs each on both servers. On 2026-12-31, 74 gave the same output, 46 were refused here and 33 differed.
A line that gives the same output twice can leave the file.

### Different

| Name in the file | What differs |
|---|---|
| `utf8 padding order` | `'a'` followed by a TAB sorts before `'a'` on the engine, after it here |
| `codepage hole read`, `.. store` | the byte 0x81 of WIN1252 reads as U+0000 there and U+0081 here, and U+0081 can be stored here |
| `recursive cte join order` | a recursive CTE joined to a table: with FIRST and no ORDER BY other rows come |
| `invariant or in derived` | `ID = 1 OR 1/0 > 0` over a derived table raises before the first row there, after it here |
| `left join streams before raise` | one row comes before the error there, none here |
| `bad default text` | `INTEGER DEFAULT 'abc' NOT NULL` is refused there, accepted here |
| `time_zone_util` | `TRANSITIONS` returns no rows here |
| `mon attachments`, `io`, `memory`, `parallel` | system attachments are not listed, statistics are empty |
| `sql explain` | `RDB$SQL.EXPLAIN` returns no rows here |
| `having plan`, `chain plan` | another plan, or none printed |
| `failed ddl counters`, `check trigger numbering`, `identity pk constraints` | names and numbers of the catalog after a failed statement, or their order |
| `derived literal nullable`, `lateral nullable`, `lpad subquery size` | the described type: nullable, or its length |
| `rdb$database with lock`, `boolean blob`, `dup output name`, `ddl token unknown`, `blank name`, `join view unknown`, `grant column` | both refuse, with another message |
| `insert select error count` | the rows counted before an error |
| `comment`, `listagg` | the number shown for a blob; its text is the same |

`all over empty` differs on purpose: `N > ALL (<no rows>)` is true in SQL and false on this engine build. `on external`
needs a second server.

### Refused

| Group | Names in the file |
|---|---|
| DDL | `shadow`, `schema`, `drop schema`, `publication`, `declare filter`, `external table`, `mapping`, `create or alter mapping`, `udr`, `alter add computed beside`, `delimited names blanks`, `check int text literal` |
| System packages and functions | `blob_util`, `tz version`, `profiler`, `any_value`, `rsa`, `similar substring`, `blr hex` |
| Sequences and functions that write, in a query | `gen in iif`, `gen case when`, `gen and`, `gen distinct`, `filter func`, `impure call where dml`, `.. returning`, `.. derived` |
| Windows | `range offset date`, `range double`, `rows no order`, `list over`, `lag expr` |
| CTEs and LATERAL | `cte in exists`, `delete in with`, `cte forward`, `recursive two members`, `lateral on 1=1` |
| Quoted names | `quoted alias update`, `quoted keyword body`, `view quoted alias`, `returning old quoted` |
| Others | `group by decfloat expr`, `decfloat nan group`, `merge using join`, `view self recursion`, `datediff null` |

## How a step is finished

A step has a gate that compares both servers, and the gate fails on the build before the step. Then come the unit tests,
the related gates, a full sweep, and for a release the upstream suite. How to run them is in
[qa-and-benchmarks.md](qa-and-benchmarks.md).
