#!/bin/bash
# UNLIST, Firebird 6's table-valued function: one row per item of a text
# split at a separator.
#
# Measured on 2182:
# - the separator defaults to ','; an empty item is skipped; an empty
#   separator yields the whole text; a NULL or empty text yields no row
# - the column is VARCHAR(32) unless RETURNING names a type; a failed
#   conversion raises before the first row is sent
# - the column is named by the alias list, else UNLIST, and describes as
#   a field of that name
# - over another stream's column it is an implicit LATERAL
# fire-crab refused every one (411 of the refused SELECTs in the upstream
# suite's run). It now respells the call as the derived table of its rows
# ([rewrite_unlist]), per outer row through the LATERAL planner where an
# argument names another stream.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-unlist.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4801}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/unlist-eng-$PORT.fdb"; FC="$D/unlist-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
INSERT INTO S1 VALUES (1, 'a');
INSERT INTO S1 VALUES (2, 'b');
INSERT INTO S1 VALUES (9, 'z');
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/unlist-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/unlist-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-unlist-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/unlist-build-$PORT.log"' EXIT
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

echo "--- 1 splitting"
both "1 default separator, empty items, an empty separator, NULL and empty text" "SELECT * FROM UNLIST('a,b,c') AS A(X);
SELECT * FROM UNLIST('a,b,,c,', ',') AS A(X);
SELECT * FROM UNLIST('abc', '') AS A(X);
SELECT * FROM UNLIST(NULL, ',') AS A(X);
SELECT * FROM UNLIST('', ',') AS A(X);
SELECT X FROM UNLIST('b;a;c', ';') AS A(X) ORDER BY 1;" "abc"
both "1 no column list, no alias, a quoted column, a tab separator" "SELECT * FROM UNLIST('x;y', ';') U;
SELECT U.* FROM UNLIST('x;y', ';') AS U;
SELECT * FROM UNLIST('q	w	', '	') AS A(\"tab col\");" "tab col"

echo "--- 2 RETURNING and the describe"
both "2 RETURNING a number, an aggregate over it" "SELECT * FROM UNLIST('1 2 3', ' ' RETURNING INTEGER) AS A(N);
SELECT SUM(N) FROM UNLIST('1,2,3' RETURNING INT) AS U(N);" "6"
both "2 the describe: VARCHAR(32) and a RETURNING type, named as fields" "SET SQLDA_DISPLAY ON;
SELECT * FROM UNLIST('a,bb', ',') AS A(X);
SELECT * FROM UNLIST('1,2', ',' RETURNING BIGINT) AS A(X);" "name: X alias: X"
both "2 a conversion error raises before any row" "SELECT * FROM UNLIST('1,x', ',' RETURNING INT) AS A(N);" "22018"

echo "--- 3 over another stream: an implicit LATERAL"
both "3 the comma form and the explicit LATERAL" "SELECT S.ID, U.X FROM S1 S, UNLIST(S.V || ',' || S.V, ',') AS U(X) ORDER BY 1;
SELECT S.ID, U.X FROM S1 S CROSS JOIN LATERAL (SELECT * FROM UNLIST(S.V || ',' || S.V, ',') AS U(X)) U ORDER BY 1;" "9 z"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "unlist: $ran cells"
if [ "$ran" -lt 6 ]; then
    echo "DIFF only $ran checks ran (expected at least 6) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
