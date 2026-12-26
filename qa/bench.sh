#!/bin/bash
# qa/bench.sh [port] [rows] - HOW FAST, beside the engine.
#
# The gates ask "the same answer?"; this asks "at what cost?". One fixture
# (T: <rows> rows, a primary key, one index, one unindexed column; U: a
# tenth of that, to join), the same file under the engine and under fcwire,
# and each statement run N times inside ONE isql session per server - so
# the attach is not in the figure (it has a line of its own). Prints
# ms per statement for both and the ratio fire-crab / engine: under 1.0 this
# server is the faster one.
#
# It is a comparison on one box at one moment, not a benchmark: run it on a
# quiet machine, and read a ratio, not a millisecond. BENCH_ONLY=<regex>
# keeps the statements whose label matches.
set -u
. "$(dirname "$0")/../qa/session.sh" 2>/dev/null || true
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4699}"; ROWS="${2:-20000}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"; ENG="$D/bench-eng-$PORT.fdb"; FC="$D/bench-fc-$PORT.fdb"
rm -f "$ENG" "$FC"
"$ISQL" -q -b -user "$U" -pas "$P" >"/tmp/bench-build-$PORT.log" 2>&1 <<SQL || { echo "FAIL fixture"; cat "/tmp/bench-build-$PORT.log"; exit 1; }
CREATE DATABASE '127.0.0.1/3050:$ENG' PAGE_SIZE 8192;
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, K INTEGER, G INTEGER, N NUMERIC(12,2), S VARCHAR(40), D DATE);
CREATE TABLE U (ID INTEGER NOT NULL PRIMARY KEY, NAME VARCHAR(30));
CREATE TABLE W (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER);
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= $ROWS) DO BEGIN
    INSERT INTO T VALUES (:I, MOD(:I * 7919, $ROWS), MOD(:I, 100), :I * 1.25, 'row ' || :I || ' ' || MOD(:I * 31, 997), DATEADD(MOD(:I, 3650) DAY TO DATE '2015-01-01'));
    I = I + 1;
  END
  I = 1;
  WHILE (I <= $ROWS / 10) DO BEGIN INSERT INTO U VALUES (:I, 'name ' || :I); I = I + 1; END
END^
SET TERM ;^
COMMIT;
CREATE INDEX T_K ON T (K);
COMMIT;
SQL
[ -s "$ENG" ] || { echo "FAIL fixture not created"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-bench-$PORT.log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC"' EXIT
i=0; while [ $i -lt 30 ]; do ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break; i=$((i + 1)); sleep 0.1; done
E="127.0.0.1/3050:$ENG"; F="127.0.0.1/$PORT:$FC"
# THE MONOTONIC CLOCK, not `date +%s%N`: this box's wall clock steps back
# (~1.75 s under WSL), and a difference across a step came out negative -
# clamped to 0.00 - or ten times too large; a ratio read off one was noise
# (2026-12-26: "index range 10.6x" was ~1.5x measured steadily). The
# interpreter's start is in both ends of every difference and cancels.
now() { python3 -c 'import time; print(time.monotonic_ns())'; }
# ms for one statement: the script N times and 3N times, each in one
# session, and the DIFFERENCE over 2N - the attach, the process start and
# whatever else a session costs once are in both and cancel
run_n() { # <conn> <n> <script>  -> ns
    local t0 t1 k
    t0=$(now); for ((k = 0; k < $2; k++)); do printf '%s\n' "$3"; done | "$ISQL" -q -user "$U" -pas "$P" "$1" >"/tmp/bench-out-$PORT.txt" 2>&1; t1=$(now)
    echo $((t1 - t0))
}
best() { local m="" t k; for k in 1 2 3; do t=$(run_n "$@"); if [ -z "$m" ] || [ "$t" -lt "$m" ]; then m=$t; fi; done; echo "$m"; }
one() { # <conn> <n> <script>
    local a b
    # the BEST of three for each: other work on the box only ever adds time
    a=$(best "$1" "$2" "$3"); b=$(best "$1" $(($2 * 3)) "$3")
    awk -v d=$((b - a)) -v n=$(($2 * 2)) 'BEGIN { v = d / n / 1e6; if (v < 0) v = 0; printf "%.2f", v }'
}
printf '%-46s %10s %10s %7s\n' "statement (ms each)" "engine" "fire-crab" "ratio"
row() { # <label> <n> <script>
    [ -n "${BENCH_ONLY:-}" ] && ! [[ "$1" =~ $BENCH_ONLY ]] && return
    local e f
    e=$(one "$E" "$2" "$3"); f=$(one "$F" "$2" "$3")
    if grep -aq 'Statement failed' "/tmp/bench-out-$PORT.txt"; then f="$f!"; fi
    printf '%-46s %10s %10s %7s\n' "$1" "$e" "$f" "$(awk -v e="$e" -v f="${f%!}" 'BEGIN { if (e > 0) printf "%.2f", f / e; else print "-" }')"
}
attach() { local t0 t1 k; t0=$(now); for k in 1 2 3 4 5 6 7 8 9 10; do echo "COMMIT;" | "$ISQL" -q -user "$U" -pas "$P" "$1" >/dev/null 2>&1; done; t1=$(now); awk -v d=$((t1 - t0)) 'BEGIN { printf "%.2f", d / 10 / 1e6 }'; }
if [ -z "${BENCH_ONLY:-}" ] || [[ "attach" =~ $BENCH_ONLY ]]; then
    e=$(attach "$E"); f=$(attach "$F")
    printf '%-46s %10s %10s %7s\n' "attach + detach (a fresh isql)" "$e" "$f" "$(awk -v e="$e" -v f="$f" 'BEGIN { printf "%.2f", f / e }')"
fi
H=$((ROWS / 2))
row "SELECT 1 FROM RDB\$DATABASE"            200 "SELECT 1 FROM RDB\$DATABASE;"
row "primary key lookup"                     200 "SELECT S FROM T WHERE ID = $H;"
row "index lookup (K = ?), ~1 row"           200 "SELECT ID FROM T WHERE K = $H;"
row "index range, ~1% of the rows"            50 "SELECT COUNT(*) FROM T WHERE K BETWEEN 100 AND $((100 + ROWS / 100));"
row "COUNT(*) full scan"                      20 "SELECT COUNT(*) FROM T;"
row "full scan, unindexed filter"             20 "SELECT COUNT(*) FROM T WHERE G = 42;"
row "full scan, LIKE on text"                 20 "SELECT COUNT(*) FROM T WHERE S LIKE '%99 %';"
row "SUM over an expression"                  20 "SELECT SUM(N * 2 + G) FROM T;"
row "GROUP BY 100 groups"                     20 "SELECT G, COUNT(*), SUM(N) FROM T GROUP BY G;"
row "ORDER BY unindexed, FIRST 10"            20 "SELECT FIRST 10 ID, S FROM T ORDER BY S DESC;"
row "fetch 2000 rows, 6 columns"              20 "SELECT FIRST 2000 * FROM T;"
row "join T to U on a primary key"            20 "SELECT COUNT(*) FROM T JOIN U ON U.ID = T.G + 1;"
row "IN subquery"                             20 "SELECT COUNT(*) FROM T WHERE G IN (SELECT ID FROM U WHERE ID < 20);"
row "correlated EXISTS"                       20 "SELECT COUNT(*) FROM U WHERE EXISTS (SELECT 1 FROM T WHERE T.K = U.ID);"
row "DISTINCT over a full scan"               20 "SELECT COUNT(DISTINCT G) FROM T;"
row "window: ROW_NUMBER over a partition"     20 "SELECT MAX(R) FROM (SELECT ROW_NUMBER() OVER (PARTITION BY G ORDER BY ID) R FROM T);"
row "INSERT one row + COMMIT"                100 "INSERT INTO W VALUES (GEN_ID(RDB\$BACKUP_HISTORY, 0) + (SELECT COALESCE(MAX(ID), 0) + 1 FROM W), 1); COMMIT;"
row "UPDATE one row by key + COMMIT"         100 "UPDATE T SET G = G WHERE ID = $H; COMMIT;"
row "UPDATE 1% of the rows + ROLLBACK"        4 "UPDATE T SET N = N + 1 WHERE K BETWEEN 100 AND $((100 + ROWS / 100)); ROLLBACK;"
row "EXECUTE BLOCK, a 10000-step loop"        4 "$(printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (A INTEGER) AS DECLARE I INTEGER = 0; BEGIN A = 0; WHILE (I < 10000) DO BEGIN A = A + MOD(I, 7); I = I + 1; END SUSPEND; END^\nSET TERM ;^')"
row "EXECUTE BLOCK, 200 lookups in a loop"    20 "$(printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (A INTEGER) AS DECLARE I INTEGER = 1; DECLARE X INTEGER; BEGIN A = 0; WHILE (I <= 200) DO BEGIN SELECT G FROM T WHERE ID = :I INTO :X; A = A + X; I = I + 1; END SUSPEND; END^\nSET TERM ;^')"
echo "(! = the statement FAILED on fire-crab - its figure is the cost of refusing)"
