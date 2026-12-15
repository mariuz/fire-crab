# Cross-engine roadmap: every Firebird module in Rust tests, every fire-crab module in Firebird

Two directions, one table. For each module of the Firebird source tree:

- **C++ in Rust** - how its code runs inside a Rust test beside its
  conversion (`crates/cxx`, [cross-engine-testing.md](cross-engine-testing.md));
- **Rust in C++** - how the fire-crab crate that converts it gets LOADED
  INTO the Firebird engine and REPLACES the C++ there, so the engine's own
  behaviour (and its whole QA suite) is the test.

What the conversion itself covers is [subsystem-map.md](subsystem-map.md)'s
business; this page is only about the two bridges.

## The routes

**C++ in Rust** - four levels, each needing more of the engine alive:

| level | what the snippet needs | mechanism | state |
|---|---|---|---|
| L1 client | nothing | `cpp/snippets/`, the client library's `IUtil` | working |
| L2 SQL | a database | `Engine::eval` / `query` on the embedded engine | working |
| L3 pure internal | the engine's objects | `cpp/internal/`, `FIREBIRD_BUILD` | working |
| L4 live context | a `thread_db`, attachment, transaction, page cache | `fccxx::Live` in `cpp/fc_cxx_engine.h`; `Engine::linked` | working |
| L5 request | a compiled request, an `rpb`, a record in a buffer | helpers to build them on top of L4 | **next** |

**Rust in C++** - four routes, from the outside in:

| route | what it replaces | mechanism | state |
|---|---|---|---|
| R1 UDR | nothing; runs BESIDE the engine's code in its SQL | `crates/udr`, `FC_CALL` | working |
| R2 link-time | one C++ FUNCTION, engine-wide | `crates/hybrid`, `-Wl,--wrap`, `qa/hybrid-engine.sh` | working (first function) |
| R3 plugin | a whole PLUGIN the engine loads through its plugin manager | a Rust `cdylib` behind a C++ shim implementing the interface | planned |
| R4 provider | the ENGINE: fire-crab as `Providers = FireCrab` under the real y-valve, wire server and tools | `IProvider` shim over `fire-crab-wire`'s executor | planned |

R2 is the route for the engine's insides, which have no plugin boundary.
Its rule: the C++ function must be called ACROSS object files (one
defined inline in a header, like `IndexNode::readNode`, has no symbol to
redirect) and have a signature Rust can state - a class counts when its
layout can be stated and a test holds it (`btn.layout`). Each replacement keeps the C++ body as its
control (`FC_HYBRID=off`) and its fallback.

## The module table

`conv` names the fire-crab crate (- when there is none yet). The two
right-hand columns are the bridges' state TODAY and the next step.

### Storage and transactions (`src/jrd`)

| Firebird module | conv | C++ in Rust | Rust in C++ |
|---|---|---|---|
| `sqz.cpp` record compression, differences | `ods::sqz`, `ods::tra` | **L3 done**: `sqz.pack/unpack/store/runs/unpacked_length`, `diff.make/apply` - byte-identical both ways | **R2 done**: `Compressor::unpack`, `pack` (reads the object's run list by stated offsets and checks Rust's own against it), `getUnpackedLength`, `Difference::apply`, `Difference::make`, `Difference::makeNoDiff`. Left: the constructor and `truncate` / `truncateTail`, which fill an engine container (`HalfStaticArray`) - the list is compared in `sqz.runs` instead |
| `ods.h`, `ods.cpp`, `pag.cpp` page layouts, PIP, header | `ods::{pages,header,pip}`, `pio` | L4: `PAG_*` under `Live` (next: header/PIP fields beside `ods::header`) | R2: `PAG_header` readers are static inside `pag.cpp`; candidates are the `Ods::` helpers (`bytesBitPIP`, `maxRecsPerDP`) |
| `dpm.epp` data-page manager | `ods::{pointer,data,dml}` | **L4 done**: `DPM_data_pages`. **L5 first step done**: `live.records` - `DPM_next` + the version chase + `VIO_data` over a `record_param` the snippet builds, against `tra::visible_rows`. **`DPM_store` converted** (`ods::dpm`: `locate_space`, `find_space`, `compress`, `mark_full`, `extend_relation`, `PAG_allocate_pages`) - and so are `DPM_update`, `fragment`, `DPM_chain` and the `DPM_secondary` store of an old version (`dpm::modify`, `dpm::erase`): `store_big_record` (a record longer than a page), and `VIO_update_in_place` with `DPM_delete` and `PAG_release_pages` under it (a record the same transaction writes again): nineteen INSERT / UPDATE / DELETE workloads, each also over an indexed table, leave a relation lying the same in the engine's file and in Rust's, line for line and piece for piece. The sweep's page work is the engine's as well (`purge`, `expunge`, `VIO_backout`/`DPM_backout`, `check_swept`): twelve kinds of garbage - old versions, deleted stubs, emptied pages, rolled-back inserts, updates and deletes - each also over an indexed table, are swept by `gfix -sweep` in one copy of a file and by `ods::gc::sweep` in another, and the relation lies the same in both. The index entries of the versions collected go with them (`IDX_garbage_collect`, `BTR_remove` with `garbage_collect`: 20826 entries left by either sweep, the same ones, and the same index pages given back to the inventory). Next: the entries of system relations and of expression indexes, then the collector between two requests | R2 after that: `DPM_data_pages`, then record fetch |
| `btr.cpp`, `btn.cpp`, `idx.cpp` B-tree | `ods::{btr,btw}` | **L4 done**: every leaf entry through CCH + `IndexNode`. **L3 done**: `btn.node` / `btn.prefix` / `btn.jump` - `writeNode`, `getNodeSize`, `readNode`, `computePrefix` and the three `IndexJumpNode` functions cell by cell; `generate_jump_nodes` (static) through the pages it leaves, against `btr::JumpTable`. Next: `BTR_key` / `BTR_make_key` beside `btw::build_index_key` | **R2 done**: `IndexNode::writeNode`, `getNodeSize`, `computePrefix` (`readNode` is inline in `btn.h` - no symbol to wrap) and `IndexJumpNode::readJumpNode`, `writeJumpNode`, `getJumpNodeSize`. Next: `BTR_key` compression (`compress`, static - needs a wrapped caller) |
| `cch.cpp` page cache, `sdw.cpp` shadows | `cch` | L4: fetch/release is what `live.btr_keys` rides on. Next: precedence graph (`CCH_precedence`) beside `cch`'s | R2 is deep here (latches, AST); route is R4 |
| `vio.cpp` record versions, `GarbageCollector`, sweep | `ods::{tra,gc}` | **L5 first step done** (`live.records`: `VIO_next_record`, every visible version through its deltas and fragments). Next: `VIO_garbage_collect` beside `gc::` | R2: the version chase needs `jrd_tra` state - after the `TPC_*` lookups |
| `tra.cpp`, `tpc.cpp` transactions, TIP cache | `ods::{tra,tip}` | L4: `TRA_get_state`, `TPC_snapshot_state` beside `tip::` | R2: `TPC_*` state lookups |
| `lck.cpp`, `src/lock/lock.cpp` lock manager | `lck` | L4: `LCK_lock` on a scratch lock; the lock table print beside `lck`'s policy | R2 no (shared memory protocol); R4 |
| `nbak.cpp` backup state, delta | `ods::delta` | L4: `BackupManager` state beside `delta::` | R2: delta page lookup |
| `blb.cpp`, `blob_filter.cpp`, `BlobUtil` | `blb` | L5: `blb::open/getSegment` beside `blb` reads | R2: blob page walk |
| `sort.cpp`, `TempSpace` | `ods::sortrec` | L4: `Sort` over generated keys beside the sort-record encoder | R2: key comparison callback |
| `ext.cpp` external tables | - | L5 | R3-like (file format only) |

### Language and execution

| Firebird module | conv | C++ in Rust | Rust in C++ |
|---|---|---|---|
| `src/dsql` parser, `pass1`, `gen` (SQL -> BLR) | `dsql` | L2 today (`RDB$VIEW_BLR`, the BLR of a prepared statement). Next L4: `DsqlStatement` BLR straight from the linked engine for ANY statement | R2: none sensible (the parser is one unit); R4 |
| `par.cpp`, `blp.h` BLR parse | `ods::blr` | L3: `PAR_blr` needs a pool and a `CompilerScratch` - L4 | R2: BLR pretty-print (`fb_print_blr` path) |
| `cmp.cpp`, `Statement`, node classes (`ExprNodes`, `StmtNodes`, `BoolNodes`, `AggNodes`, `WinNodes`) | `exe` | **L5 done**: `live.request` - compile BLR, run the request, read every message - beside `exe` on the same bytes and on `dsql`'s. `blr_block` with WHEN ANY converted from what it showed. A searched UPDATE / DELETE, INSERT .. VALUES, ROW_COUNT and the statement savepoint converted too (against an overlay, `execute_writing`), and `apply_changes` writes the result into the file, which the engine reads as its own. Writes under an open cursor, to constrained and indexed tables, the engine's savepoints, EXTRACT, exact numbers as text, and INT128 arithmetic typed by the node are converted since (270 requests compared, 266 agree, 2026-12-15). The wire server serves `EXECUTE PROCEDURE` of a writing body through it (`qa/serve-real-exeprocwrite.sh`). Next: `exe`'s remaining refusals - a cursor that reads what its loop writes (the lazy fetch), handler conditions other than ANY, a double or a temporal as text, string truncation's vector | R2 per node `execute` is virtual (no cross-object call): replace through a source hook or R4 |
| `evl.cpp`, `mov.cpp`, `cvt.cpp`, `cvt2.cpp`, `common/cvt.cpp`, `CvtFormat` conversions and comparison | `ods::format`, `wire` casts | **L1/L2 done** for text forms. Next L3: `CVT_move` / `CVT2_compare` over two descriptors - the conversion matrix cell by cell | **R2 next**: `CVT2_compare`, `CVT_get_*` are free functions called everywhere - the highest-yield replacements |
| `SysFunction.cpp` built-ins | `wire` (textual evaluator), `exe` | **L2 done** (`eval`); R1 beside them | R2: each `eval*` is static - replace via the function table (`SysFunction::functions[]` entries are pointers: patchable at load) |
| `common/DecFloat.cpp`, `Int128.cpp`, `BigInteger` | `ods::{decfloat,decmath}` | **L1/L2 done** (text, arithmetic, math) | R2 next: `DecimalStatus`-taking members of `Decimal128` (layout is two u64) |
| `optimizer/*`, `opt_proto.h` | `opt` | **L4 done**: `live.plan`. Next: selectivity/cost of one access path (`Retrieval`) beside `opt`'s numbers | R2: `Optimizer::` cost functions; needs L5 fixtures first |
| `recsrc/*` record sources (scans, joins, sort, window, recursive) | `exe`, `wire` | L2 today. L5: open a `RecordSource` tree | R2 no (virtual); R4 |
| `SystemTriggers.epp`, `dfw.epp`, `met.epp`, `ini.epp`, `dyn_util`, `DdlNodes` metadata + DDL | `ods::{catalog*,ddl}` | L4: `MetadataCache` lookups beside `catalog::` (next: relation, format, index descriptors by id) | R2 no; R4 |
| `scl.epp`, `grant.epp`, `Mapping.cpp` security classes | `ods::catalog_rows` (ACLs), `auth` | L4: `SCL_get_class`/mask beside the ACL encoder | R3 for mapping? no - R4 |
| `intl.cpp`, `Collation`, `CharSetContainer`, `IntlManager`, `src/intl/*`, `common/TextType`, `unicode_util` | `ods::{intl,coll}` | L2 today. Next L3: `TextType::key` / `compare`, `UnicodeUtil::utf16UpperCase` beside `coll::icu_key`, `intl::simple_case` | **R3-like next**: `fbintl` is a loadable module with a C entry (`LD_lookup_texttype`); a Rust `libfcintl.so` can register fire-crab's collations |
| `TimeZone.cpp`, `common/TimeZoneUtil` | `ods::tz` | **L1/L2 done** (ids). Next L3: `TimeZoneUtil::localTimeStampToUtc`, transitions beside `tz::displacement_at` | R2: `TimeZoneUtil::` statics |
| `Monitoring.cpp`, `inf.cpp`, `RuntimeStatistics`, `ConfigTable`, `KeywordsTable` | `wire` (MON$, info), `ods::keywords` | L2 | R4 |
| `event.cpp` | `evt` | L4: `EventManager` post/deliver beside `evt` | R2 no; R4 |
| `extds/*` external data sources | - | L2 | R3 (it is itself a provider consumer) |
| `ExtEngineManager`, `plugins/udr_engine` | `udr` (as a guest) | - | **R1 done**. Next R3: a Rust `IExternalEngine` (functions, procedures and triggers without the C++ UDR shim) |
| `replication/*` | - | L4 | R3: `TYPE_REPLICATOR` plugin |
| `trace/*`, `plugins/profiler` | - | L2 | R3: `TYPE_TRACE`, `TYPE_PROFILER` plugins in Rust (also a way to OBSERVE the engine from fire-crab) |
| `CryptoManager`, `plugins/crypt` | - | L4 | R3: `TYPE_DB_CRYPT`, `TYPE_KEY_HOLDER` |
| `svc.cpp` services | `svc` | L2 (service manager through the client) | R4 |
| `jrd.cpp`, `Attachment`, `Database`, `shut.cpp`, `EngineInterface.h` | `wire` (server core) | **L4 done** (`JProvider` attaches in the test process) | **R4**: this IS the provider boundary |

### Outside the engine

| Firebird module | conv | C++ in Rust | Rust in C++ |
|---|---|---|---|
| `src/remote` wire protocol, server, `inet` | `wire` | process-level today (drivers against `fcwire`); L3: `xdr_protocol` over a buffer beside the wire codec | R4 gives the real `firebird` server over fire-crab's engine |
| `src/auth` SRP, security database, `trusted` | `auth` | L3: `RemotePassword` (pure BigInteger maths) beside `auth`'s SRP | **R3 next**: `TYPE_AUTH_SERVER` / `TYPE_AUTH_CLIENT` / `TYPE_AUTH_USER_MANAGEMENT` in Rust - small interfaces, and every login of the real server then runs on fire-crab |
| wire encryption (`plugins/crypt/arc4`, ChaCha) | `wire` | L3: the cipher objects beside `wire`'s | R3: `TYPE_WIRE_CRYPT` |
| `src/yvalve` dispatcher, `why.cpp`, `gds.cpp`, `MasterImplementation`, `PluginManager`, `utl.cpp` | - (client side) | **L1 done** (it is the client library) | the HOST of R3/R4; nothing to replace |
| `src/common` (classes, config, `isc_sync`, `sha`, `sdl`, `xdr`, `StatementMetadata`, `MsgMetadata`) | `ods::config`, pieces | L3: `Config` values, `sha`/`CRC32C`, `sdl` beside theirs | R2: `CRC32C`, `sha` (free functions) |
| `src/burp` gbak | `burp` | process-level today (gbak files both ways). L3: `MVOL_*`/`compress` over a buffer beside `sqz::pack_rle3` | R2: burp's `compress`/`expand` |
| `src/alice` gfix, `src/utilities/gstat`, `nbackup`, `gsec`, `fbsvcmgr`, `fbtracemgr` | `fcstat`, `ods::val`, `pio` | process-level today (their output is diffed) | run them UNCHANGED over R4 |
| `src/isql`, `src/gpre`, `src/msgs`, `src/extlib`, `src/iscguard`, `utilities/guard` | - (`fbq` is a separate project) | - | - |

## Order of work

1. **L5 fixtures** (`fccxx::Live`): an `rpb` scanning a relation is done
   (`live.records`), and so is a compiled BLR request (`live.request`:
   `CMP_compile`, `EXE_start` / `EXE_send` / `EXE_receive`, beside
   `fire_crab_exe` on the same bytes - which showed what that executor
   refused: statements that write, and `blr_block` error handlers; the
   handlers are converted since, and so are UPDATE, DELETE and INSERT,
   held in an overlay beside the immutable image and written into the
   file by `apply_changes`; `DPM_store` is converted in `ods::dpm`, so
   a new record has the record number the engine gives it and the
   request can read the relation after an INSERT; `DPM_update`,
   `fragment` and `DPM_chain` are too, so an UPDATE and a DELETE leave
   the page as the engine leaves it, and `apply_changes` keeps a
   relation's plain indexes - the same entries as the engine's; the
   wire server's INSERT, UPDATE and DELETE go through `ods::dpm` too).
   A relation with a unique index, a primary key or NOT NULL columns
   is written too, a violation raising the engine's error in the
   engine's words, for a handler to catch; a foreign key that only
   refuses (NO ACTION, one segment) is kept on both its sides, its
   index written as the engine writes it; a relation's own triggers
   fire (`EXE_execute_triggers`), and the system's after them: a
   CHECK's, and a foreign key's action (CASCADE, SET NULL, SET DEFAULT
   - the keys referred to verified after the post triggers, as
   `IDX_erase` and `IDX_modify_check_constraints` are), keys of
   several segments and of a relation to itself too. A store fills
   a DEFAULT and an identity column. A store runs
   under an open cursor that does not read its relation (INSERT ..
   SELECT, FOR SELECT .. DO INSERT), and so do an UPDATE and a DELETE. What a statement or a block
   undid is followed on the pages, and the file written lies as the
   engine's (`apply_writing`); the request holds the engine's
   savepoints (a loop's only over changes). The index entries written are the
   engine's reference counts (`IndexRefs`). The expressions the
   comparison then tripped over are converted as it found them
   (2026-12-15): a built-in function's error under a handler, EXTRACT,
   `||` and an assignment of an exact number as text, a CAST that
   rounds or overflows, and arithmetic past BIGINT - typed by the
   node's descriptor as the engine types it (INT128 where a factor is
   a BIGINT), with the narrowing's own error. And the point of it all
   has begun: THE WIRE SERVER SERVES A WRITING PROCEDURE THROUGH THIS
   ROUTE (2026-12-15, `try_procedure_blr_writing`,
   `qa/serve-real-exeprocwrite.sh`, 29 checks against the engine
   session by session). `EXECUTE PROCEDURE` of a body that writes runs
   in the executor and its page work is replayed under the statement's
   transaction (`apply_writing_under`): in a transaction that has
   written or not, with savepoints open around the call, over the
   transaction's own versions (rewritten in place), over the versions
   of dead transactions (backed out first, as the engine does), a body
   that suspends (stopped at its first row, or run out under a
   `SELECT`), and with the engine's
   update conflict raised at the write where a snapshot does not see a
   committed head. Next, in this order: what that route still declines
   (a request that raises after advancing a generator; a head another
   transaction holds, where the engine waits; the position line of an
   error, which wants the BLR offset mapped through the debug blob);
   the cursor that reads what its loop writes (a lazy fetch); the
   server's other writing statements through the same route (EXECUTE
   BLOCK, triggers fired by the client's own DML); what is still
   declined in expressions (a double or a temporal as text, the string
   truncation vector, the time zone parts); and the cache's precedences
   in `find_space` (a back version after a backout - pinned; read
   2026-12-15 and found to hang on the request's record buffers, so it
   waits). Unlocks DPM, VIO, BTR key building, the executor and
   the optimizer's costs.
2. **R2 breadth**: `CVT2_compare` and the `CVT_get_*` family, `Decimal128`
   arithmetic (`Compressor`, `Difference`, `IndexNode` and `IndexJumpNode` are done) - each a line
   in `crates/hybrid` and a cell in `qa/serve-real-hybrid.sh`; then run
   the upstream QA suite (`extern/firebird-qa`) against the hybrid root.
3. **R3 auth**: SRP server + client + user management as a Rust plugin.
4. **R3 intl / external engine / trace**: collations from `ods::coll`;
   UDR without the C++ shim; a trace plugin feeding fire-crab's gates.
5. **R4 provider**: `IProvider` over fire-crab's executor - the real
   `firebird` server, isql, gbak and every driver on the Rust engine with
   no wire protocol of ours in between.
