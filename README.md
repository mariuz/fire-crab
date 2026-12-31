# fire-crab 🔥🦀

An incremental conversion of the [Firebird](https://github.com/FirebirdSQL/firebird) 6 database engine from C++ to
Rust, tested against the real engine from the first commit. It is a server: `isql`, `gbak`, `gfix` and the Firebird
drivers connect to it, and the two servers read each other's database files.

**It is an experiment, not a replacement for Firebird.** What it has not converted it refuses. Do not keep data in it
that you cannot lose.

**Status and test results, updated after every CI run: <https://mariuz.github.io/fire-crab/>**

## Quick start

```sh
cargo install fire-crab-wire fcstat       # or, from a checkout: cargo build --release
fcwire serve 127.0.0.1:3051 SYSDBA masterkey
isql -user SYSDBA -password masterkey 127.0.0.1/3051:/tmp/test.fdb

fcstat header /tmp/test.fdb               # the inspector, like gstat -h
```

No Firebird is needed to run it: databases are created natively, in the on-disk structure of Firebird 6 (ODS 14).

## How far it is

Measured with v0.5.97 on 2026-12-31, against Firebird 6.0.0.2182:

| | |
|---|---|
| Firebird's own test suite ([firebird-qa](https://github.com/FirebirdSQL/firebird-qa)) | 1,426 of 2,892 tests pass (49.3%); the engine itself passes 85.7% of them on the same setup |
| Gates of this repository | 709, with 31,879 checks that give the engine's answer |
| Code | 17 crates, 339,000 lines of Rust, tests included |

| Area | State |
|---|---|
| Database files | Read and written in both directions: records, versions, indexes, blobs, catalog. `gfix` finds them clean |
| Transactions | Snapshots, read committed, savepoints, sweep, collection of old versions, waits on the row another transaction holds, deadlocks found |
| Queries | Joins, subqueries, UNION, grouping, window functions, recursive CTEs, LATERAL, procedures as tables |
| Writes | INSERT, UPDATE, DELETE, MERGE, UPDATE OR INSERT, RETURNING, triggers, constraints with their actions |
| PSQL | Procedures, functions, packages, triggers, cursors, EXECUTE BLOCK, EXECUTE STATEMENT, also on another server |
| DDL | Tables, views, indexes, domains, sequences, exceptions, roles, users, collations, temporary tables |
| Types | All of Firebird 6, with DECFLOAT, INT128, time zones, blobs. Arrays: in part |
| Connections | Wire protocol with SRP login, Arc4 and ChaCha encryption, compression, events, cancel, time-outs |
| Tools | Backup and restore over the network or as a service, statistics, sweep, users, trace |
| Speed | From 3 times slower than Firebird to 30 times faster by statement, mostly 0.6 to 2 times its time (`qa/bench.sh`) |

**Not there yet:** several schemas in one database, publication and replication, shadows, encryption of the file,
external tables, UDRs, repair by `gfix`, most of the system packages, Windows, a lock table shared between processes.
The full lists are [docs/roadmap.md](docs/roadmap.md) and [TODO.md](TODO.md), and `qa/backlog.sh` runs the statements
known to differ on both servers.

## How it is converted

1. **Every piece is checked against the C++ engine when it is written.** A *gate* runs the same input on both servers
   and compares the answers, the errors, the catalog or the bytes of the file.
2. **The C++ source is the specification.** Structures, constants and algorithms name the file they come from.
3. **Refuse, never guess.** Where the engine's answer is not known the server raises an error. A wrong answer counts as
   worse than a refusal.

The method is described in [docs/methodology.md](docs/methodology.md), and what each part of the engine became in
[docs/subsystem-map.md](docs/subsystem-map.md). The project grew out of a
[conceptual-architecture paper on Firebird](https://github.com/mariuz/conceptual-architecture-for-firebird-paper), whose
documents explain each subsystem of the C++ engine before its source is read.

## Layout

| Crate | What it converts |
|---|---|
| `ods` | the on-disk structure: pages, records, versions, indexes, the catalog and DDL |
| `dsql` | SQL and PSQL to BLR, byte for byte what the engine stores |
| `opt` | the optimizer: access paths, join order, the plan |
| `exe` | the execution of BLR |
| `wire` | the server `fcwire`: the protocol, statements, services, and the older interpreter of SQL behind `exe` |
| `cch` | the page cache and the order pages are written in |
| `lck` | the lock table and its deadlock scan |
| `blb` | blobs |
| `burp` | the `gbak` file format |
| `svc` | the Services manager's requests and answers |
| `auth` | SRP authentication and the ciphers |
| `evt` | events |
| `pio` | reading and writing the file |
| `fcstat` | the inspector |
| `cxx`, `udr`, `hybrid` | tests with one engine inside the other: [docs/cross-engine-testing.md](docs/cross-engine-testing.md) |

- `qa/` holds the gates and the tools that run them: [docs/qa-and-benchmarks.md](docs/qa-and-benchmarks.md).
- `CHANGELOG.md` says what each release and each step changed.
- `docs/` holds the documents below.

| Document | |
|---|---|
| [roadmap.md](docs/roadmap.md) | the plan, and the statements known to differ |
| [subsystem-map.md](docs/subsystem-map.md) | the engine's source, the paper's document and the crate for each subsystem |
| [methodology.md](docs/methodology.md), [porting-playbook.md](docs/porting-playbook.md) | the method; the core algorithms in pseudocode |
| [formal-verification.md](docs/formal-verification.md) | what is proved with a model checker |
| [cross-engine-testing.md](docs/cross-engine-testing.md), [cross-engine-roadmap.md](docs/cross-engine-roadmap.md) | C++ inside Rust tests, Rust inside the engine |
| [authentication](docs/authentication-conversion.md), [blobs](docs/blob-conversion.md), [locks](docs/lock-manager-conversion.md), [platform I/O](docs/platform-io-conversion.md), [services](docs/services-conversion.md), [expressions](docs/expression-surface.md) | how one subsystem was converted, and the rules measured on the engine |

## License

The conversion follows the code it converts: Initial Developer's Public
License (IDPL), compatible with Firebird's IPL/IDPL licensing.
