#!/bin/bash
# A NEGATED ZERO LITERAL KEEPS ITS SIGN WHERE A DECFLOAT READS IT.
#
# The engine's parser folds a minus into a numeric literal; a ZERO has no
# negative integer, so `-0` is stored as a DOUBLE literal carrying its
# text - `blr_literal blr_double "-0"`, and "-0.00" for `-0.00` (measured
# on 2182, in a procedure's BLR) - and a DECFLOAT cast of it converts the
# text: `CAST(-0 AS DECFLOAT(16))`, `CAST(-(0) AS ..)` are -0,
# `CAST(-0.00 AS DECFLOAT(34))` -0.00. This server folded the minus into
# the integer and answered 0 / 0.00, on the interpreter, on the BLR route
# and in a stored routine alike. The integer, NUMERIC and DOUBLE casts
# are 0 on both.
#
# THE LITERAL IS TYPED BY WHERE IT STANDS: only on a DECFLOAT spine - a
# DECFLOAT cast, a minus, arithmetic, COALESCE, a conditional's branch,
# up to the item or the assignment - does it convert as its text. Under
# a cast to anything else, a `||` or a comparison it is the exact zero:
# `CAST(CAST(-0 AS DECFLOAT(16)) AS VARCHAR(10))` is '0' where a COMPUTED
# -0 renders '-0' (measured; serve-real-dftraps.sh's cells 4 and 5).
#
#   qa/serve-real-negzero.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4684}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/negzero-eng-$PORT.fdb"; FC="$D/negzero-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE Z (A DECFLOAT(16), B DECFLOAT(34), I INTEGER);
INSERT INTO Z VALUES (0, 0, 0);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/negzero-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/negzero-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-negzero-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/negzero-build-$PORT.log"' EXIT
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

echo "--- 1 a client SELECT (the BLR route)"
both "1 CAST(-0 AS DECFLOAT(16)), CAST(-0.00 AS DECFLOAT(34))" "SELECT CAST(-0 AS DECFLOAT(16)) AS C1, CAST(-0.00 AS DECFLOAT(34)) AS C2 FROM RDB\$DATABASE;" "C1 C2|-0 -0.00"
both "1 a parenthesised zero, a spaced minus" "SELECT CAST(-(0) AS DECFLOAT(16)) AS C3, CAST(- 0 AS DECFLOAT(16)) AS C4 FROM RDB\$DATABASE;" "-0 -0"
both "1 over a table's row" "SELECT CAST(-0 AS DECFLOAT(16)) AS C5, -A AS NA, -B AS NB FROM Z;" "-0 -0 -0"
both "1 the negate of the negative zero is zero" "SELECT -CAST(-0 AS DECFLOAT(16)) AS N3 FROM RDB\$DATABASE;" "N3|0|"
both "1 the integer, NUMERIC and DOUBLE casts are 0" "SELECT CAST(-0 AS INTEGER) AS I1, CAST(-0 AS NUMERIC(5,2)) AS I2, -0 AS I3 FROM RDB\$DATABASE;" "0 0.00 0"
both "1 OFF the DECFLOAT spine it is the exact zero: under a VARCHAR cast, a concatenation, a WHERE" "SELECT CAST(CAST(-0 AS DECFLOAT(16)) AS VARCHAR(10)) AS V3, CAST(-0 AS DECFLOAT(16)) || '' AS V4 FROM RDB\$DATABASE;
SELECT 1 AS W FROM RDB\$DATABASE WHERE CAST(CAST(-0 AS DECFLOAT(16)) AS VARCHAR(10)) = '0';" "V3 V4|0 0|W|1|"
both "1 ...while a COMPUTED -0 renders its sign there" "SELECT CAST(-CAST(0 AS DECFLOAT(16)) AS VARCHAR(10)) AS V1 FROM RDB\$DATABASE;" "V1|-0|"
both "1 on the spine: COALESCE, IIF, arithmetic" "SELECT COALESCE(CAST(-0 AS DECFLOAT(16)), 1) AS C1, CAST(-0 AS DECFLOAT(16)) * 1 AS C2, IIF(1=1, CAST(-0 AS DECFLOAT(16)), 1) AS C3 FROM RDB\$DATABASE;" "C1 C2 C3|-0 -0 -0|"
both "1 -0 + 0 is 0" "SELECT CAST(-0 AS DECFLOAT(16)) + 0 AS S FROM RDB\$DATABASE;" "S|0|"
echo "--- 2 the interpreter (a shape the BLR route declines: a string literal beside it)"
both "2 beside a text item" "SELECT CAST(-0 AS DECFLOAT(16)) AS C1, CAST(-0.00 AS DECFLOAT(34)) AS C2, 'x' || '' AS T FROM RDB\$DATABASE;" "-0 -0.00 x"
echo "--- 3 a stored routine"
both "3 a procedure's assignments" "SET TERM ^;
CREATE PROCEDURE PZ RETURNS (R DECFLOAT(34), S DECFLOAT(16), I INTEGER) AS BEGIN R = CAST(-0.00 AS DECFLOAT(34)); S = CAST(-(0) AS DECFLOAT(16)); I = -0; SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT R, S, I FROM PZ;
SELECT OCTET_LENGTH(RDB\$PROCEDURE_BLR) AS L FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'PZ';
DROP PROCEDURE PZ;
COMMIT;" "-0.00 -0 0|L|182|"
both "3 an EXECUTE BLOCK" "SET TERM ^;
EXECUTE BLOCK RETURNS (D DECFLOAT(16)) AS BEGIN D = CAST(-0 AS DECFLOAT(16)); SUSPEND; END^
SET TERM ;^" "D|-0|"

echo "--- 4 a minus over a negated literal is still a literal"
both "4 -(-0.0e0), -(-1), -(-(3)) describe as CONSTANT" "SET SQLDA_DISPLAY ON;
SELECT -(-0.0e0) FROM RDB\$DATABASE;
SELECT -(-1) FROM RDB\$DATABASE;
SELECT -(-(3)) FROM RDB\$DATABASE;" "name: CONSTANT alias: CONSTANT"
echo "--- 5 a minus over TEXT is the dialect-3 refusal, at prepare"
both "5 -('4'), -'4', -('a' || 'b'), -(CAST(2 AS VARCHAR(3))), ABS(-('4'))" "SELECT -('4') FROM RDB\$DATABASE;
SELECT -'4' FROM RDB\$DATABASE;
SELECT -('a' || 'b') FROM RDB\$DATABASE;
SELECT 1 + -(CAST(2 AS VARCHAR(3))) FROM RDB\$DATABASE;
SELECT ABS(-('4')) FROM RDB\$DATABASE;
SELECT -(CAST('2' AS INTEGER)) FROM RDB\$DATABASE;" "Strings cannot be negated (applied the minus operator) in dialect 3"
echo "negzero: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
