#!/bin/bash
# A RECURSIVE CTE IN THE SHAPES ITS BOUND ROWS DO NOT REACH.
#
# A walk's accumulated rows bind only the FROM they are planned for, so
# each of these was refused here; measured on 2182, the engine answers
# them all. Each walk is now materialised alone, respelled as a typed
# literal rowset and the statement planned again over plain CTEs
# ([plan_walks_literal]); a column read straight through keeps the
# walk's describe ([relabel_walk_cols]).
#
# RECORDED, not covered: a UNION over the walk announces a blank, nullable
# column on the engine; a declared-list walk with a constant anchor
# `CONSTANT` (the walk path's own blank here); and a top-level UNION whose
# branch raises loses the rows before the error (general, not the walk).
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-walklit.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4794}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/walklit-eng-$PORT.fdb"; FC="$D/walklit-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
INSERT INTO S1 VALUES (1, 'a');
INSERT INTO S1 VALUES (2, 'b');
INSERT INTO S1 VALUES (9, 'z');
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/walklit-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/walklit-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-walklit-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/walklit-build-$PORT.log"' EXIT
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

echo "--- 1 two walks, two derived tables, a CTE over the walk"
both "1 two recursive CTEs crossed" "WITH RECURSIVE R1 (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R1 WHERE N < 3), R2 (M) AS (SELECT 10 FROM RDB\$DATABASE UNION ALL SELECT M + 10 FROM R2 WHERE M < 30) SELECT N, M FROM R1, R2 ORDER BY 1, 2;" "3 30"
both "1 two derived tables over the walk, joined" "WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 4) SELECT A.N, B.N FROM (SELECT N FROM R WHERE N < 3) A JOIN (SELECT N FROM R WHERE N > 2) B ON 1 = 1 ORDER BY 1, 2;" "2 4"
both "1 a plain CTE over the walk read in an IN list" "WITH RECURSIVE R AS (SELECT 1 AS N FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3), Q AS (SELECT N * 3 M FROM R) SELECT * FROM Q WHERE M IN (SELECT N * 3 FROM R WHERE N > 1);"

echo "--- 2 subqueries and a UNION reading the walk"
both "2 a scalar subquery beside an aggregate" "WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 4) SELECT (SELECT COUNT(*) FROM R) C, MAX(N) FROM R;" "4 4"
both "2 IN and a correlated EXISTS" "WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT * FROM S1 WHERE ID IN (SELECT N FROM R) ORDER BY 1;
WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 5) SELECT ID FROM S1 S WHERE EXISTS (SELECT 1 FROM R WHERE R.N = S.ID) ORDER BY 1;"
both "2 a UNION with a table" "WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT N FROM R UNION SELECT ID FROM S1 ORDER BY 1;" "9"
both "2 an empty walk" "WITH RECURSIVE R (N) AS (SELECT 1 FROM RDB\$DATABASE WHERE 1 = 0 UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT (SELECT COUNT(*) FROM R), 'x' FROM RDB\$DATABASE;" "0 x"

echo "--- 3 the walk's types, its data, its describe"
both "3 text, NUMERIC, NULL, BIGINT and DATE through the respelling" "WITH RECURSIVE R (N, T, D, X, B, DT) AS (SELECT 1, CAST('a' AS VARCHAR(10)), CAST(1.5 AS NUMERIC(9,2)), CAST(NULL AS INTEGER), CAST(5000000000 AS BIGINT), DATE '2024-01-31' FROM RDB\$DATABASE UNION ALL SELECT N + 1, T || 'b', D * 2, X, B + 1, DT + 1 FROM R WHERE N < 3) SELECT R.*, (SELECT COUNT(*) FROM R) C FROM R;" "6.00"
both "3 a walk over table rows reads them anew after a change" "WITH RECURSIVE R (N) AS (SELECT ID FROM S1 WHERE ID = 1 UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT COUNT(*), (SELECT MAX(N) FROM R) FROM R;
UPDATE S1 SET ID = 5 WHERE ID = 1;
WITH RECURSIVE R (N) AS (SELECT ID FROM S1 WHERE ID = 1 UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT COUNT(*), (SELECT MAX(N) FROM R) FROM R;
ROLLBACK;"
both "3 a column read through keeps the anchor's describe" "SET SQLDA_DISPLAY ON;
WITH RECURSIVE R AS (SELECT ID FROM S1 WHERE ID = 1 UNION ALL SELECT ID + 1 FROM R WHERE ID < 3) SELECT ID, (SELECT COUNT(*) FROM R) C FROM R;
WITH RECURSIVE R AS (SELECT ID AS K FROM S1 WHERE ID = 1 UNION ALL SELECT K + 1 FROM R WHERE K < 3) SELECT K, (SELECT COUNT(*) FROM R) C FROM R;" "name: ID alias: K"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "walklit: $ran cells"
if [ "$ran" -lt 11 ]; then
    echo "DIFF only $ran checks ran (expected at least 11) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
