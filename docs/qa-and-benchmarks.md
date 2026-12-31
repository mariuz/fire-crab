# Tests and benchmarks

fire-crab is tested by comparison: the same input to it and to Firebird, and the outputs compared. This page says what
there is and how to run it. Figures of single releases are in the [changelog](../CHANGELOG.md).

## What there is

| | What it checks | How to run it | Time |
|---|---|---|---|
| Unit tests | layouts, codecs, single functions; some with the engine's own files | `cargo test` | minutes |
| Gates | one subject each, on both servers: answers, messages, catalog, bytes | `qa/serve-real-<name>.sh` | seconds to minutes |
| Pretest | the changed crates' unit tests, the quick gates, the gates a change names | `qa/pretest.sh` | minutes |
| Sweep | every gate, several at a time | `qa/sweep.sh -j 8` | half an hour on 8 cores |
| Upstream suite | [firebird-qa](https://github.com/FirebirdSQL/firebird-qa), the engine project's own tests | `qa/upstream-qa.sh` | under an hour |
| Backlog | the statements known to differ | `qa/backlog.sh` | minutes |
| OLTP-EMUL | the engine project's workload: how much of its schema builds | `qa/oltp-emul.sh` | minutes |
| Proofs | properties for every input within a bound | `qa/verify.sh` | see [formal-verification.md](formal-verification.md) |

The gates need Firebird 6 running on port 3050 (`FC_REAL_PORT` for the scripts that take another), `isql` on the path,
the `employee` database, and `/tmp/fbhandson` writable by both servers. Some use the Python driver, whose interpreter
`FCPY` names, or node-firebird. A gate without what it needs prints `SKIP`. For the server's own log set `FC_SRV_TRACE=1`.

## Reading a sweep

The last lines are the verdict: `nothing unexpected`, or the gates that are newly red, whose count moved, or that turned
green. [`qa/known-red.txt`](../qa/known-red.txt) holds the gates expected to be red, with their number of lines and the
reason. Compare the total of OK lines with the sweep before: a gate that skipped is not red, and shows only there.

## What a gate must do

- **Fail on the old build.** A gate that was green before the change checks nothing of it.
- **Compare with the engine, not with a recorded text**, wherever the engine can be asked.
- **Count refusals.** A gate over many statements holds the number refused (`REFUSED=`), so that it can only fall.
- **Show that the new code ran.** Where a slower path gives the same answer, look in the trace for the route taken.
- **Let the engine judge the file.** After writes: `gfix -v -full`, a backup by `gbak`, the rows read by the engine.
- **Ask many statements in one session.** An `isql` for each costs 93 ms, one more statement in a session 2.7 ms
  (2026-12-12).

## Continuous integration

On each push `ci.yml` builds, runs the unit tests and every gate that takes under 30 seconds, beside an installed
engine; `nightly.yml` runs the sweep, `upstream.yml` the upstream suite,
`oltp-emul.yml` the workload's build, `verify.yml` the proofs. `page.yml` publishes the results on the
[status page](https://mariuz.github.io/fire-crab/).

## Benchmarks

`qa/bench.sh [port] [rows]` runs the same statements on both servers, over the same rows, in one session each, and
prints milliseconds and the ratio. Run it on a quiet machine and read the ratios. On 2026-12-31, over 20,000 rows, in ms:

| Statement | Firebird | fire-crab |
|---|---:|---:|
| attach and detach | 183 | 135 |
| primary key lookup | 0.19 | 0.54 |
| `COUNT(*)`, full scan | 5.3 | 3.5 |
| full scan, unindexed filter | 6.4 | 4.1 |
| `LIKE` on a text, full scan | 12 | 22 |
| `SUM` over an expression | 7.2 | 15 |
| `GROUP BY`, 100 groups | 17 | 23 |
| `ORDER BY` unindexed, first 10 | 10 | 16 |
| join on a primary key | 14 | 17 |
| `IN` over a subquery | 6.6 | 14 |
| correlated `EXISTS` | 6.9 | 9.4 |
| `ROW_NUMBER` over partitions | 48 | 40 |
| insert one row and commit | 20 | 30 |
| loop of 10,000 steps | 3.2 | 0.9 |

These are one run on one machine. The single-row figures move by a few tenths from run to run.
