# Subsystem map

For each part of the C++ engine: its source, the document of the
[paper](https://github.com/mariuz/conceptual-architecture-for-firebird-paper) that explains it, the crate that converts
it, and what is left. The order of the remaining work is in [roadmap.md](roadmap.md).

## Storage

| C++ source | Read first | Crate | Left |
|---|---|---|---|
| `jrd/ods.h`, `pag.cpp`: pages, header, page inventory | [on-disk-structure](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/on-disk-structure.md) | `ods` (`pages`, `header`, `pip`) | shadows |
| `jrd/sqz.cpp`: record compression, differences | [on-disk-structure](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/on-disk-structure.md) | `ods` (`sqz`, `tra`) | |
| `jrd/dpm.epp`: where records go | [on-disk-structure](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/on-disk-structure.md) | `ods` (`data`, `pointer`, `dpm`, `dml`) | the page a version goes to after a backout, in one case |
| `jrd/btr.cpp`, `btn.cpp`, `idx.cpp`: indexes | [indexing-and-full-text-search](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/indexing-and-full-text-search.md) | `ods` (`btr`, `btw`) | |
| `jrd/blb.cpp`: blobs | [blob-handling](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/blob-handling.md) | `blb`; [document](blob-conversion.md) | filters, arrays in part |
| `jrd/ini.epp`, `dyn*.epp`, `dfw.epp`: catalog and DDL | [catalog-bootstrap](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/catalog-bootstrap.md), [metadata-cache](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/metadata-cache.md) | `ods` (`catalog_*`, `ddl`), `wire` | the refused DDL of the roadmap |
| `jrd/intl.cpp`, `common/*`: character sets, collations, conversions | [internationalization](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/internationalization.md), [sql-dialect-and-types](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/sql-dialect-and-types.md) | `ods` (`intl`, `format`) | bytes without a character in a code page |
| `jrd/cch.cpp`: page cache | [page-cache-coherency](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/page-cache-coherency.md), [careful-writes-and-crash-safety](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/careful-writes-and-crash-safety.md) | `cch` | memory pressure, several processes |
| `jrd/os/posix/unix.cpp`: files | [careful-writes-and-crash-safety](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/careful-writes-and-crash-safety.md) | `pio`; [document](platform-io-conversion.md) | file locks, raw devices, Windows |
| `jrd/nbak.cpp`: incremental backup | [backup-and-recovery](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/backup-and-recovery.md) | `ods` (`delta`), `wire` | |

## Transactions and locks

| C++ source | Read first | Crate | Left |
|---|---|---|---|
| `jrd/tra.cpp`, `tpc.cpp`, `vio.cpp`: transactions, record versions | [transactions-and-concurrency](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/transactions-and-concurrency.md) | `ods` (`tra`), `exe`, `wire` | |
| `jrd/vio.cpp`: garbage collection, sweep | [garbage-collection-and-sweep](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/garbage-collection-and-sweep.md) | `ods` (`gc`), `wire` | collection in the background, a sweep beside writers |
| `lock/lock.cpp`, `jrd/lck.cpp`: locks | [lock-manager](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/lock-manager.md) | `lck`; [document](lock-manager-conversion.md) | a table shared by processes |
| `jrd/event.cpp`: events | [firebird-events](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/firebird-events.md) | `evt`, `wire` | |

## Language

| C++ source | Read first | Crate | Left |
|---|---|---|---|
| `dsql/`: SQL and PSQL to BLR | [grammar-and-parser](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/grammar-and-parser.md), [blr-intermediate-language](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/blr-intermediate-language.md) | `dsql` | the shapes it refuses, listed in [TODO.md](../TODO.md) |
| `jrd/optimizer/`: access paths, join order | [query-optimizer-and-execution](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/query-optimizer-and-execution.md) | `opt` | merge joins, some costs, plan texts |
| `jrd/exe.cpp`, `recsrc/`, `dsql/*Nodes.cpp`: execution | [query-optimizer-and-execution](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/query-optimizer-and-execution.md), [request-lifecycle-code-trace](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/request-lifecycle-code-trace.md) | `exe`; [expressions](expression-surface.md) | domain-typed variables, routines that write, collated text in part |
| `jrd/par.cpp`, `gds.cpp`: BLR read and printed | [blr-intermediate-language](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/blr-intermediate-language.md) | `ods` (`blr`) | |

## Around the engine

| C++ source | Read first | Crate | Left |
|---|---|---|---|
| `remote/`: wire protocol | [firebird-wire-protocol](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/firebird-wire-protocol.md) | `wire` | the batch API; the client side beyond a test client |
| `auth/`: login | [security-architecture](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/security-architecture.md) | `auth`; [document](authentication-conversion.md) | mappings, `Legacy_Auth` |
| `jrd/svc.cpp`, `utilities/`, `alice/`: services | [services-api](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/services-api.md) | `svc`, `wire`; [document](services-conversion.md) | repair, validate, some properties |
| `burp/`: backup and restore | [backup-and-recovery](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/backup-and-recovery.md) | `burp` | |
| `jrd/trace/`: trace | [trace-and-audit](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/trace-and-audit.md) | `wire` (`trace`) | records of plans, statistics, the sweep |
| `jrd/Monitoring.cpp`: MON$ tables | [monitoring-and-tuning](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/monitoring-and-tuning.md) | `wire` | statistics, system attachments |
| `jrd/replication/`, `jrd/CryptoManager.cpp`, `jrd/extds/`, `plugins/` | [replication-architecture](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/replication-architecture.md), [extensibility](https://github.com/mariuz/conceptual-architecture-for-firebird-paper/blob/master/extensibility.md) | `wire` for statements on another server | replication, encryption, plugins |

For most rows the paper's repository also has runnable samples with their verified output, which are good first test
cases.
