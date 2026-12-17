#!/bin/bash
# A UNION ALL BRANCH OVER A DERIVED TABLE DELIVERS THE ROWS BEFORE A RAISER.
#
# The engine's cursor is lazy: a derived table's record source
# materialises and its projection runs per row on the way out, so
# `SELECT N, 10 / (N - 2) FROM (<1, 2>) UNION ALL ..` sends `1 -10` and
# then raises 22012 (measured on 2182). The branch was collected here
# first, and the error came alone ([branch_rows_each]'s Derived arm).
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-unionstream.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4796}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/unionstream-eng-$PORT.fdb"; FC="$D/unionstream-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
INSERT INTO S1 VALUES (1, 'a');
INSERT INTO S1 VALUES (2, 'b');
INSERT INTO S1 VALUES (9, 'z');
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/unionstream-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/unionstream-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-unionstream-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/unionstream-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <script> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-100)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1 the rows before the raiser"
both "1 a derived table, a CTE, the CTE twice" "SELECT N, 10 / (N - 2) FROM (SELECT 1 N FROM RDB\$DATABASE UNION ALL SELECT 2 FROM RDB\$DATABASE) UNION ALL SELECT 1, 0 FROM RDB\$DATABASE;
WITH Q AS (SELECT 1 N FROM RDB\$DATABASE UNION ALL SELECT 2 FROM RDB\$DATABASE) SELECT N, 10 / (N - 2) FROM Q UNION ALL SELECT N, 0 FROM Q;" "1 -10"
both "1 a filtered derived table over a table, a recursive walk" "SELECT X.N, 10 / (X.N - 2) FROM (SELECT ID N FROM S1) X WHERE X.N < 5 UNION ALL SELECT 1, 1 FROM RDB\$DATABASE;
WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT N, 10 / (N - 2) FROM R UNION ALL SELECT N, 0 FROM R;" "22012"

echo "--- 2 controls"
both "2 no raiser; a DISTINCT union still answers whole" "SELECT N FROM (SELECT 1 N FROM RDB\$DATABASE UNION ALL SELECT 2 FROM RDB\$DATABASE) UNION SELECT 3 FROM RDB\$DATABASE;
SELECT X.N FROM (SELECT ID N FROM S1) X UNION ALL SELECT 0 FROM RDB\$DATABASE;" "N|1|2|3"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "unionstream: $ran cells"
if [ "$ran" -lt 4 ]; then
    echo "DIFF only $ran checks ran (expected at least 4) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
