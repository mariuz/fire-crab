# Changelog: 1 to 16 December 2026

The increments that went into v0.1.0, newest first. Later ones are in the [changelog](../CHANGELOG.md), earlier ones in
[changelog-2026-07-to-11.md](changelog-2026-07-to-11.md).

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

