# Testing one engine inside the other

The differential gates under `qa/` put a wire between the two engines: the
same SQL goes to Firebird and to `fcwire`, and the answers are compared.
That checks whole statements. These two tools check PIECES, in one
process, with nothing in between:

| direction | crate | what runs where |
|---|---|---|
| C++ inside Rust | `crates/cxx` (`fire-crab-cxx`) | Firebird's own C++ - snippets over its headers, its client library, the embedded engine - linked into a Rust test binary |
| Rust inside C++ | `crates/udr` (`fire-crab-udr`) | pieces of fire-crab behind a UDR function, `FC_CALL`, that the real Firebird engine calls from its own SQL |

A third crate goes further than testing beside: `crates/hybrid` puts a
Rust function IN PLACE of a C++ one inside the real engine. The whole
picture - what is linked or loaded into what, and which test owns each
arrow:

```mermaid
flowchart LR
    subgraph RT["Rust test process: cargo test -p fire-crab-cxx"]
        direction TB
        RS["fire-crab crates<br/>ods, exe, wire"]
        CXX["fire-crab-cxx<br/>call, Engine"]
        SN["C++ snippets<br/>cpp/snippets"]
        INT["engine-internal snippets<br/>cpp/internal: sqz, diff"]
        LIVE["fccxx::Live<br/>thread_db, attachment, transaction"]
        ENGA["libfcengine.a<br/>the engine's own objects"]
        RS -. compared with .- CXX
        CXX --> SN
        CXX --> INT
        CXX --> LIVE
        INT --> ENGA
        LIVE --> ENGA
    end

    subgraph FB["Installed Firebird 6"]
        direction TB
        CL["libfbclient<br/>IUtil, y-valve"]
        EMB["embedded engine<br/>libEngine14.so"]
        CL --> EMB
    end

    subgraph UDR["Firebird engine process: target/udr-root"]
        direction TB
        SQL["engine SQL<br/>SELECT FC_CALL(name, a1, a2, a3)"]
        SHIM["libfcudr.so<br/>C++ UDR shim"]
        PIECES["fire-crab-udr<br/>PIECES registry"]
        SQL --> SHIM --> PIECES
    end

    subgraph HYB["Hybrid engine: target/hybrid-root"]
        direction TB
        CALLER["engine C++ callers<br/>vio, dpm, burp"]
        WRAP["Rust replacement<br/>sqz::unpack_into"]
        REAL["C++ body kept<br/>Compressor::unpack"]
        CALLER -- "ld --wrap" --> WRAP
        WRAP -. "fallback, FC_HYBRID=off" .-> REAL
    end

    SN --> CL
    CXX -- "Engine::attach, eval" --> EMB
    LIVE -- "Engine::linked" --> DB[("database file")]
    EMB --> DB
    RS -- "reads the same bytes" --> DB
    PIECES --> RSU["fire-crab crates"]
    WRAP --> RSH["fire-crab-ods"]
```

| arrow | built by | checked by |
|---|---|---|
| snippets, embedded engine | `cargo build -p fire-crab-cxx` | `tests/differential.rs` |
| engine-internal snippets | `FIREBIRD_BUILD=<tree>` (`qa/fbsrc-build.sh`) | `tests/internal.rs` |
| live context | the same | `tests/live.rs` |
| `FC_CALL` | `qa/udr-build.sh` | `qa/serve-real-udr.sh` |
| link-time replacement | `qa/hybrid-engine.sh <tree>` | `qa/serve-real-hybrid.sh` |

Both testing tools speak one vocabulary: a piece has a NAME, takes TEXT arguments (a
missing one is SQL NULL) and answers text, NULL, or an error. The Rust
pieces are the registry in `crates/udr/src/lib.rs` (`PIECES`); the C++
ones are the snippets in `crates/cxx/cpp/snippets/`. A name present on
both sides (`date.render`, `time.render`, `dec34.canon`, `int128.render`)
is a pair that can be compared directly.

## C++ inside Rust: `fire-crab-cxx`

```rust
use fire_crab_cxx as cxx;

// a C++ snippet, by name
cxx::call("date.render", &[Some("0")])?;            // Some("1858-11-17")

// the embedded C++ engine, attached in THIS process - no server
let eng = cxx::Engine::scratch()?;                  // a database of its own
eng.eval("SQRT(CAST(2 AS DECFLOAT(34)))")?;         // the engine's answer, as text
eng.exec("CREATE TABLE T (ID INTEGER)")?;
eng.query("SELECT * FROM T")?.lines();
```

An error carries the engine's status vector: its gds codes, then its text
(`[335544321,335544778] arithmetic exception, ... Integer divide by zero`).

**Adding a piece of C++.** Drop a file in `crates/cxx/cpp/snippets/`:

```cpp
#include "../fc_cxx.h"
FC_CXX_SNIPPET(time_render, "time.render")
{
    unsigned h, m, s, f;
    fccxx::util()->decodeTime((ISC_TIME) fccxx::need_int(a, 0), &h, &m, &s, &f);
    char b[32];
    snprintf(b, sizeof b, "%02u:%02u:%02u.%04u", h, m, s, f);
    return std::string(b);
}
```

`build.rs` compiles every file there with the Firebird headers and links
`libfbclient`; the snippet registers itself, nothing is declared in Rust.
`fccxx::master()` and `fccxx::util()` are the client library's interfaces,
which is the engine's own date, time, DECFLOAT, INT128 and time-zone
code.

### Engine-internal C++ (`cpp/internal/`)

The engine library exports one symbol, so `Jrd::Compressor`, or anything
else under `src/jrd`, `src/dsql` or `src/common`, cannot be called through
it. An internal snippet is instead compiled AS THE ENGINE IS - the tree's
generated headers, C++20, no RTTI, its platform defines - and linked with
the engine's own OBJECTS:

```sh
qa/fbsrc-build.sh ../firebird ~/work/fb-internal     # once, about 15 minutes
FIREBIRD_BUILD=~/work/fb-internal/src-tree cargo test -p fire-crab-cxx
```

`qa/fbsrc-build.sh` copies the Firebird source OUT of its checkout (which
stays untouched), configures and builds it there, and leaves
`temp/Release/libfcengine.a`: every object of the engine plugin's own link
line and the static libraries it links, as one archive. With
`FIREBIRD_BUILD` set, `build.rs` compiles `cpp/internal/*.cpp` too and
[`internal()`](../crates/cxx/src/lib.rs) is true; without it those
snippets are simply absent and their tests skip.

```cpp
#include "../fc_cxx_internal.h"
#include "../jrd/sqz.h"                      // any header of the source tree

FC_CXX_INTERNAL_SNIPPET(sqz_unpack, "sqz.unpack")
{
    const std::string in = fccxx::unhex(fccxx::need(a, 0));
    const ULONG n = Jrd::Compressor::getUnpackedLength((ULONG) in.size(), (const UCHAR*) in.data());
    std::string out(n, '\0');
    Jrd::Compressor::unpack((ULONG) in.size(), (const UCHAR*) in.data(), n, (UCHAR*) out.data());
    return fccxx::hex(out);
}
```

Two things make engine code runnable with no database behind it:

- an engine exception (`Firebird::Exception`: a `status_exception`, a
  `BadAlloc`) becomes the snippet's `Err`, with the engine's text;
- a `BUGCHECK` marks the current thread's DATABASE as damaged before it
  raises, and a snippet has none - that was a NULL dereference. The link
  wraps `ERR_bugcheck`, `ERR_soft_bugcheck`, `ERR_bugcheck_msg`,
  `ERR_corrupt` and `ERR_error` (`-Wl,--wrap`), so each is an ordinary
  `Err` naming the check: `engine BUGCHECK 179 (sqz.cpp:502)`.

### A live context: `fccxx::Live` and `Engine::linked`

Most of the engine takes a `thread_db*` first: the page cache, the
data-page manager, the B-tree, the metadata cache, the optimizer. A
snippet gets one by having THE ENGINE CODE LINKED INTO THE TEST PROCESS
attach a database itself (`cpp/fc_cxx_engine.h`):

```cpp
#include "../fc_cxx_engine.h"
#include "../jrd/dpm_proto.h"

FC_CXX_INTERNAL_SNIPPET(live_data_pages, "live.data_pages")
{
    fccxx::Live live(fccxx::need(a, 0));               // the database file
    const long long id = fccxx::need_int(a, 1);
    return live.with([&](Jrd::thread_db* tdbb) {       // attachment locked, tdbb bound
        return std::to_string(DPM_data_pages(tdbb, Jrd::MetadataCache::ensureRelation(tdbb, id)));
    });
}
```

`Live` attaches through `JProvider` (the engine's own entry, no plugin
manager in between), starts a transaction, and `with` is what an engine
thread is inside a call: `EngineContextHolder`, the transaction set, the
database's pool current. From Rust, `Engine::linked(path)` is the same
attachment behind the ordinary `query` / `eval`, so SQL runs on objects a
debugger, a sanitizer or a wrapped symbol can reach.

Shipped (`cpp/internal/live.cpp`): `live.data_pages` (`DPM_data_pages`),
`live.btr_keys` (every leaf entry of an index, read through `CCH` and
`IndexNode`, in `BTR_selectivity`'s walk), `live.plan` (the optimizer's
plan, plain or explained) and `live.records` - the engine's own table
scan (`VIO_next_record`: `DPM_next`, the version chase, `VIO_data`) over
a `record_param` the snippet builds, one line a record with its number,
transaction, format and bytes. `tests/live.rs` holds it against
`tra::visible_rows` over a table with three formats, delta back
versions, deleted rows, fragmented rows and an undone statement: 1458
records, the same bytes.

`live.request` (`cpp/internal/request.cpp`) is a compiled BLR request:
the BLR goes through `CMP_compile`, the request is driven with
`EXE_start`, `EXE_send` and `EXE_receive` as `jrd.cpp` drives it, and
each message it sends comes back as a line. The message layouts are the
compiled `MessageNode`'s own `Format`, so nothing about alignment is
restated on this side. `tests/live.rs` gives the same bytes - a
procedure's `RDB$PROCEDURE_BLR` - to `fire_crab_exe` and compares the
messages: 266 of 270 requests agree whole (2026-12-15) - sixty-seven
of them in the ERROR both raise, word for word - and the other four are
requests the Rust executor refuses (an INSERT .. SELECT from the
relation it stores into, an UPDATE under a cursor over the relation it
changes: the engine's cursor fetches as it goes, this one has its rows
before the first write; an INT128-typed product past 2^53 that fits
BIGINT, assigned to a DOUBLE; a
number longer than the text it is assigned to). Since the count of 88 the test took on CHECK constraints,
foreign keys that act (CASCADE, SET NULL, SET DEFAULT, of several
segments, a relation to itself), column defaults, identity columns,
strings assigned to temporals, stores, UPDATEs and DELETEs under an
open cursor, loops ended by an error (the engine's savepoints), errors
of built-in functions under a handler, EXTRACT, `||` over exact
numbers, CASTs that round and CASTs that overflow, and a
double divided by zero. `a_request_written_under_a_transaction_of_the_callers`
writes one request's work under a transaction left active, made dead and
committed, and has the engine read each; `qa/serve-real-exeprocwrite.sh`
is the same route through the wire server, session by session against
the engine. The first run
of this test had three more refusals - procedures with `WHEN ANY DO` -
and `blr_block` was converted from it; then the procedures that write.

Fifty-two of the requests WRITE - forty-three run (five of them over a
table with seven triggers: BEFORE ones that fill and change NEW, two on
one event in their sequence order, one for two events that asks which,
AFTER ones that read the table and write a log, one that fails for one
key under the procedure's handler, an inactive one), nine break a
constraint and leave both executors with the engine's error (a duplicate
primary key stored, a NULL for the key, an UPDATE colliding on its way,
a duplicate in a unique index of two segments, a duplicate CHAR under a
named constraint, a child stored and a child moved under no parent, a
parent with children erased and one re-keyed; the constraint or index named and the key printed as
`print_key` prints it): a searched UPDATE or DELETE, an INSERT, writes
to a table with a primary key (a key moved, a key freed by a DELETE and
stored again), a violation caught by a `WHEN ANY` with the statement's
writes undone and the request going on,
`ROW_COUNT` after each kind of statement, a later statement reading what
an earlier one changed, and an UPDATE - and an INSERT - that fails
inside a block with a handler. The engine runs each in a transaction `Live` rolls back;
`fire_crab_exe::execute_writing` runs it against an overlay and returns
the changes as a list (2851 of them), and the file is
never written by either. What they send is compared like any other
request's.

`a_foreign_keys_index_is_written_as_the_engine_writes_it` runs one
procedure over a parent and a child - 1859 changes: parents and children
stored, children moved, set to NULL and erased, parents erased and
re-keyed, some of them records the same request stored - through the
engine and through Rust, and compares the primary key's index and the
foreign key's entry for entry (2486), the rows in natural order, and
runs `gfix -v -full` over Rust's file. Its first run found Rust leaving
an entry for the key a record was STORED with after the request changed
or erased it: the engine takes those away when the later statement's
savepoint merges into the earlier one (`garbageCollectIdxLite`).

`the_engine_reads_the_changes_rust_applied` then makes the list
durable. Three procedures - UPDATEs and DELETEs over nine column types,
240 INSERTs, a record changed twice and then erased - run from one
starting file two ways: the engine executes and commits them;
`fire_crab_exe` executes their BLR and `apply_changes` writes the list
into the other copy through `ods::dml` (`format::encode_record` makes
the record images). The engine reads both files: the same 721 rows
column for column, the same aggregates, and `gfix -v -full` finds
nothing in the file Rust wrote. The records do NOT lie in the same
order in the two files there: the engine runs the three procedures in
one attachment and collects the first one's garbage while it scans for
the second, and one of them changes a record twice - neither is
followed by `apply_changes`.

One request over a settled table is. `a_new_record_goes_where_the_engine_puts_it`
runs twenty-nine workloads (one of them a pinned difference: a back
version stored after a backout, where the engine consults its cache's
precedence graph and takes a new page) - INSERTs into an empty table, after 300 rows,
5000 narrow rows, into the holes a DELETE and a sweep left, onto pages a
DELETE emptied; an UPDATE whose old versions are short differences, one
that makes every row longer than its page has room for (fragments), one
that makes rows shorter; a DELETE of a third and of all; an UPDATE, a
DELETE and 300 INSERTs in one procedure; records of up to 30000 bytes
stored new (their ends on pages of their own, `store_big_record`) and
short records UPDATEd to that length; records WRITTEN TWICE by the one
transaction (updated twice, grown and then cut, updated and then
deleted, stored and then updated or deleted - the engine rewrites its
own version where it lies); and WHAT WAS UNDONE (a store undone
statement by statement, an UPDATE undone half way, a block of changes
and erases undone whole - its handler failing too, since an error a
block handles undoes the failing statement alone - records written
before the block and again in it, two blocks and a statement undone in
one request: 2179 page operations for the 349 changes left) - through
the engine and through `apply_writing`, which replays the request's
page work in order, the undone with its undoing, through `ods::dpm`,
dpm.epp's store and update paths converted - and each of them again over the
same table with four indexes on it (ascending, descending, two
segments, unique), where the index entries of both files are then compared as
well: 91097 of them, the same keys naming the same record numbers - the
engine's DUPLICATE nodes among them (its index counts references: a key
that goes away and comes back is there twice, and `IndexRefs` follows
the savepoints to know which stay) - and
`gfix -v -full` clean on every file Rust wrote. The relation must
then LIE the same in both files, and does: the same data pages in the
same pointer-page slots with the same per-slot bits and `ppg_min_space`,
every record on the same line at the same offset with the same
compressed bytes, the page inventory's `pip_min`, `pip_extent` and
`pip_used` equal. That is what lets a request READ a relation after it
stored into it: the executor stores into a private copy of the image
and takes the record number from there - its UPDATEs and DELETEs are
done in that copy too, so an INSERT after them is still placed; the
nine requests that do (`P_W_INS_READ`, `P_W_INS_THEN`, `P_W_MIX_READ`:
up to 900 INSERTs, some after an UPDATE and a DELETE of half the table,
then natural scans, an aggregate, an UPDATE and a DELETE of the new
records) send the engine's messages. It first showed that `encode_record` left the unused
bits of the NULL flags clear where `Record::nullify` sets them.

`a_sweep_leaves_what_the_engines_sweep_leaves` does the same for the
collector. The engine makes garbage in a table of 700 rows - every row
changed, a third deleted, changed twice, changed and then deleted, all
deleted, the first pages emptied, every row grown past what its page
holds, and an insert, an update, a delete and a growing update ROLLED
BACK (through isql, `SET TRANSACTION NO AUTO UNDO`, so the versions
stay) - the file is copied, `gfix -sweep` runs over one copy and
`ods::gc::sweep` over the other, and the relation must lie the same:
the same lines given up, the same counts, the same pages gone from the
pointer page and free in the inventory, the same pages marked swept.
Twelve kinds of garbage, each again under three indexes (unique,
plain, descending): 24 of 24. In the indexed runs the entries of every
index are compared too - the sweep takes out the keys of the versions
it collects that no version left still has - and are the same, 20826
of them; the rows read the same through each index. The page
inventory is compared there as well: an index page thinned out is
merged into its left sibling and given back (`garbage_collect`,
btr.cpp), in Rust's file as in the engine's.

It also runs the BLR fire-crab's own compiler makes of the procedure
text in the engine: 71 runs, the same messages as the engine's BLR,
including the procedures whose bytes differ. That comparison is what
found the compiler leaving out the STATEMENT SAVEPOINT: the engine ran
its unwrapped BLR of the failing UPDATE to another sum than its own
(-53 for 231), because without `blr_start_savepoint` around the
statement a handler has nothing to undo and the four rows changed before
the error stay changed.

**`tests/live.rs`** runs them against the Rust
readers of the same file: 12000 leaf entries over four indexes agree
entry for entry, and the page count agreed only after
`pointer::relation_primary_data_pages` was written - the engine counts 30
pages where every slot of the pointer pages lists 32, because it leaves
out secondary and empty ones.

The tree `qa/fbsrc-build.sh` builds is the source HEAD (6.0.0.2183 here)
and the linked engine takes the INSTALLED Firebird's root for its
configuration, messages and intl modules (2182 here): one build apart,
same ODS. What a snippet still has to build for itself is request-level
state - an `rpb` with a record in it, a compiled request; see
[cross-engine-roadmap.md](cross-engine-roadmap.md), level L5.

**`tests/internal.rs`** runs `src/jrd/sqz.cpp` beside its Rust conversion
over 412 record-shaped byte strings: each side unpacks what the other
packed, the two pack to the SAME BYTES, and Rust applies the difference
records `Difference::make` produces. Its first run changed the
conversion: `sqz::pack` compressed runs from 3 equal bytes and never
wrote the 32-bit run form, where the engine compresses only from 8 and
writes `-2` past 65535 - a valid stream, but not the engine's bytes on
112 of the 412 records. It is the engine's algorithm now, byte for byte.

**The tests** (`cargo test -p fire-crab-cxx`) ask both sides the same
question - 4705 cells: dates across years 1 to 9999, times, DECFLOAT text,
INT128 text at seven scales, and the embedded engine's UPPER / LOWER,
DECFLOAT `+ - * /`, SQRT, LN, EXP, LOG10, POWER, DOUBLE text and time zone
ids against the Rust pieces. On their first run they found that
`Value::Int128` at a positive scale multiplied in `i128` and overflowed
(a panic in debug, a wrapped number in release) where the engine appends
the zeros as text.

**From a shell**, `target/release/fccxx`:

```
fccxx names                          the C++ snippets and the Rust pieces
fccxx pair dec34.canon 1.2300E+5     both sides, and SAME or DIFF
fccxx call date.render 61387         a C++ snippet
fccxx piece df.sqrt 2                a Rust piece
fccxx eval "1/0" "UPPER('x')"        SQL expressions on the embedded C++ engine
fccxx sql /tmp/x.fdb "SELECT ..."    statements on a database file, embedded
```

Built on a box with no Firebird the crate still compiles: `available()`
is false, every call is an `Err`, and the tests skip.
`FIREBIRD_INCLUDE` / `FIREBIRD_LIB` name another install than
`/opt/firebird`.

## Rust inside C++: `fire-crab-udr`

```sh
qa/udr-build.sh          # libfcudr.so, and a private Firebird root that loads it
```

The UDR directory of an installed Firebird belongs to root. An embedded
engine takes its root from `$FIREBIRD`, so the script lays out a directory
of symlinks to the installed one with a `plugins/udr` of its own
(`target/udr-root`): the real engine, the module loaded, no privilege
needed. For a server, copy `target/release/libfcudr.so` into its
`plugins/udr`.

```sql
-- FIREBIRD=target/udr-root isql -user SYSDBA /tmp/fbhandson/x.fdb
CREATE FUNCTION FC_CALL (NAME VARCHAR(63) CHARACTER SET UTF8,
    A1 VARCHAR(2000) CHARACTER SET UTF8, A2 VARCHAR(2000) CHARACTER SET UTF8,
    A3 VARCHAR(2000) CHARACTER SET UTF8)
  RETURNS VARCHAR(2000) CHARACTER SET UTF8
  EXTERNAL NAME 'fcudr!fc_call' ENGINE UDR;

SELECT FC_CALL('list', NULL, NULL, NULL) FROM RDB$DATABASE;

-- the engine's operator beside the Rust one, over the engine's own rows
SELECT COUNT(*) FROM N
 WHERE CAST(A + B AS VARCHAR(2000)) IS DISTINCT FROM FC_CALL('df.add', A, B, NULL);
```

A NULL argument is NULL to the piece, a NULL answer is SQL NULL, and an
error raises in the engine as one of its own (`WHEN ANY` catches it). A
panic in a piece is caught at the boundary and raised the same way; it
never unwinds into the engine. Being an ordinary function, a Rust piece
can sit wherever an engine expression can: a COMPUTED BY column, a CHECK
constraint, an expression index the optimizer then uses.

**Adding a piece of Rust.** One line in `PIECES` and a function
`fn(&[Option<&str>]) -> Answer` in `crates/udr/src/lib.rs`; rebuild with
`qa/udr-build.sh`. No C++ and no DDL changes.

**The gate**, `qa/serve-real-udr.sh` (30 cells, part of the sweep; it
SKIPs when the module is not built): the engine counts the rows where its
own answer and the Rust piece's differ - DECFLOAT `+ - * /`, SQRT, LN,
LOG10, EXP, POWER and comparison, UPPER / LOWER, DATE, TIME and DOUBLE
text, all 638 time zone ids - then the module's manners and the three
places above.

## Rust REPLACING C++: `fire-crab-hybrid`

`FC_CALL` runs Rust beside the engine's code. `crates/hybrid` puts Rust in
its place:

```sh
qa/hybrid-engine.sh ~/work/fb-internal/src-tree     # relinks libEngine14.so, prints a root
FIREBIRD=target/hybrid-root target/hybrid-root/bin/isql -user SYSDBA /tmp/fbhandson/x.fdb
```

The engine plugin is relinked from the engine's own objects - the link
line of the Firebird build, unchanged - plus `libfire_crab_hybrid.a` and
one `-Wl,--wrap=<symbol>` per replaced function. A function there is
named `__wrap_<mangled C++ symbol>`, so every call the rest of the engine
makes to the C++ one runs it instead; the C++ body stays reachable as
`__real_<symbol>`, which is both the fallback (a damaged stream goes to
the engine's own BUGCHECK) and the control: `FC_HYBRID=off` in the
environment runs the C++ throughout. `FC_HYBRID_LOG=<file>` receives the
call counts.

Replaced today:

| C++ function | Rust | what then runs on Rust |
|---|---|---|
| `Jrd::Compressor::unpack` | `ods::sqz::unpack_into` | every record the engine reads, of every table and system table |
| `Jrd::Compressor::pack` | `ods::sqz::store_runs`, `encode_runs` | every record the engine stores |
| `Jrd::Compressor::getUnpackedLength` | `ods::sqz::unpacked_length` | validation's length of every record (`gfix -v`) |
| `Jrd::Difference::make`, `makeNoDiff` | `ods::tra::make_differences`, `make_no_differences` | the back version every UPDATE stores |
| `Jrd::Difference::apply` | `ods::tra::apply_differences_into` | every older version a snapshot reads back |
| `Jrd::IndexNode::writeNode`, `getNodeSize`, `computePrefix` | `ods::btr::node_header`, `compute_prefix` | every index entry the engine inserts, splits or rebuilds |
| `Jrd::IndexJumpNode::readJumpNode`, `writeJumpNode`, `getJumpNodeSize` | `ods::btr::read_jump_header`, `jump_node_header`, `jump_node_size` | every jump table the engine reads on a lookup and rewrites on an insert |

`Difference` is a class; its only member is the 1024-byte buffer, so
`this` is the address of the differences and the wrappers take it as a
plain pointer. `IndexNode` is a struct of eight fields that the Rust side
states with `#[repr(C)]`; the snippet `btn.layout` prints the engine
compiler's offsets and `tests/internal.rs` holds them, so a layout
change in the source fails a test instead of corrupting an index.
`IndexJumpNode` is held the same way by `btn.jump_layout`.

The jump TABLE of a page is `generate_jump_nodes`, static in `btr.cpp`,
so it has no symbol to wrap and no snippet can call it. It is compared
through its output instead: rows keyed in rising order make
`insert_node` regenerate the whole table at every interval, so on a leaf
that has not split the bytes on the page are that function's result.
`tests/live.rs` `the_engines_jump_tables_against_the_rust_generator`
builds eight such indexes (integers, BIGINT, strings, timestamps,
doubles, duplicates) with the engine and regenerates each table with
`ods::btr::JumpTable` - byte-identical. Pages of split trees and of
`fast_load` builds lay their tables out their own way; for those
`btr::check_jump_table` checks what the engine's `find_node` relies on
(each entry points at a node and holds the bytes it shares with its
predecessor).

`Compressor::pack` is a member of a class with a private run list, made
by a constructor that is not replaced. The wrapper reads the list out of
the object (offsets held by `sqz.layout`), makes Rust's own decision for
the same bytes and compares the two before it writes: a call counts as
fallen back when the lists differ, which a compressor truncated for a
fragment does legitimately. On the gate's workload 16612 records were
written and Rust's list was the object's on every one.

`qa/serve-real-hybrid.sh` (18 cells): a workload - inserts, updates,
deletes, and a snapshot that must read the versions from before two
autonomous updates - prints the same bytes with Rust and with C++; the
counters show the Rust calls of each function and no fallback;
`gfix -v -full` is clean; each side reads the other's database; and a
backup taken on the hybrid restores on the C++.

The rule for the next ones, and the list, are in
[cross-engine-roadmap.md](cross-engine-roadmap.md) (route R2).
