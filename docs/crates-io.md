# fire-crab

An incremental conversion of the [Firebird](https://github.com/FirebirdSQL/firebird)
database engine from C++ to Rust, each piece tested differentially against
the real Firebird 6. This crate is one part of it.

**It is an experiment, not a replacement for Firebird.** It is incomplete,
what it has not converted it refuses, and its privilege checks are new and
not complete. Do not keep data in it that you cannot lose, and do not let
users into it whom you would not trust with all of it.

```sh
cargo install fire-crab-wire          # the server, `fcwire`
fcwire serve 127.0.0.1:3051 SYSDBA masterkey

cargo install fcstat                  # a gstat-like inspector
fcstat header /path/to/db.fdb
```

It reads and writes the on-disk structure of Firebird 6 (ODS 14).

| crate | what it converts |
|---|---|
| `fire-crab-wire` | the server and the wire protocol (`fcwire`) |
| `fire-crab-ods` | the on-disk structure: pages, records, indices, catalog |
| `fire-crab-dsql` | SQL to BLR |
| `fire-crab-exe` | BLR execution |
| `fire-crab-opt` | the optimizer's access paths |
| `fire-crab-cch` | the page cache and careful writes |
| `fire-crab-lck` | the lock manager |
| `fire-crab-blb` | blobs |
| `fire-crab-burp` | the `gbak` format |
| `fire-crab-evt` | events |
| `fire-crab-auth` | SRP authentication |
| `fire-crab-svc` | the Services manager |
| `fire-crab-pio` | platform I/O |
| `fcstat` | the inspector |

The crates are released together under one version, and each asks for
exactly that version of the others. Their Rust interfaces may change in any
release.

Status, test results and documentation:
<https://github.com/mariuz/fire-crab>. Licensed under the Initial
Developer's Public License 1.0, as the code it converts; the text is in
the package.
