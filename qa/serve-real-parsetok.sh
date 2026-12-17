#!/bin/bash
# THE PARSER'S REFUSAL COMES FIRST: HASH TAKES NO SECOND OPERAND.
#
# HASH is `HASH(x)` or `HASH(x USING <algorithm>)` (parse.y), so a comma
# after the operand is -104 Token unknown at the comma - before any name
# in the statement is resolved. This server resolved `CRC32` in `HASH(B,
# CRC32)` as a column and answered -206 Column unknown; a refusal planned
# at prepare now yields to the parser's.
#
#   qa/serve-real-parsetok.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4695}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/parsetok-eng-$PORT.fdb"; FC="$D/parsetok-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER NOT NULL, V INTEGER, B BLOB SUB_TYPE TEXT);
INSERT INTO T VALUES (1, 1, 'abc');
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/parsetok-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/parsetok-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-parsetok-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/parsetok-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <sql> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-90)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1 a second HASH operand"
both "1 HASH(B, CRC32), in a WHERE, over an expression, beside an unknown column" "SELECT HASH(B, CRC32) FROM T WHERE ID = 1;
SELECT ID FROM T WHERE HASH(B, MD5) = 1;
SELECT HASH(COALESCE(V, 1), 2) FROM T;
SELECT NOSUCH, HASH(V, 1) FROM T;" "-Token unknown - line 1, column 14"
echo "--- 2 the forms the grammar has"
both "2 HASH(x USING CRC32), HASH(x), CRYPT_HASH(x USING SHA256)" "SELECT HASH(B USING CRC32), HASH(V), CRYPT_HASH(B USING SHA256) IS NOT NULL FROM T WHERE ID = 1;" "-1035918283 49 <true>"
both "2 an unknown column alone is still -206" "SELECT NOSUCH FROM T;" "-Column unknown"

both "4 RECURSIVE after a comma in a WITH list is the parser's -104 at the word" "WITH X AS (SELECT 1 AS A FROM RDB\$DATABASE), RECURSIVE R AS (SELECT 1 AS N FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3) SELECT N FROM R;" "Token unknown - line 1, column 46|-RECURSIVE"

echo "--- 5 an UNUSED CTE beside a recursive one: the engine's warnings, passed last"
both "5 one unused CTE warns, the walk answers" "WITH RECURSIVE R AS (SELECT 1 AS N FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3), U AS (SELECT 1 AS Z FROM RDB\$DATABASE) SELECT N FROM R;" '-CTE "U" is not used in query|N|1|2|3'
both "5 two, in declaration order, either side of the walk" "WITH RECURSIVE U AS (SELECT 1 AS Z FROM RDB\$DATABASE), R AS (SELECT 1 AS N FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3), V AS (SELECT 2 AS Z FROM RDB\$DATABASE) SELECT N FROM R;" '-CTE "U" is not used in query|-CTE "V" is not used in query'
both "5 an unused CTE that cannot stand is the refusal, warnings attached" "WITH RECURSIVE R AS (SELECT 1 AS N FROM RDB\$DATABASE UNION ALL SELECT N + 1 FROM R WHERE N < 3), U (A, B) AS (SELECT 1 FROM RDB\$DATABASE) SELECT N FROM R;" "has more columns than the number of items"

echo "parsetok: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
