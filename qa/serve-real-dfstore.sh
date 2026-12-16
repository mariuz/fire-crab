#!/bin/bash
# A DECFLOAT SPECIAL STORED INTO A NUMERIC COLUMN IS CONVERTED, OR RAISES.
#
# The engine's assignment converts an Infinity or a NaN like any value,
# under the session's DECFLOAT traps (measured on 2182):
#   * into an exact column (SMALLINT .. INT128, NUMERIC) any special is an
#     invalid operation - the bare 22000 under the Invalid trap, 0 without;
#   * into a DOUBLE / FLOAT an Infinity overflows - the bare 22003 under the
#     Overflow trap, the signed infinity without - and a NaN is invalid -
#     22000 under the Invalid trap, NaN without.
# This server refused every such statement at prepare (a bare 42000): the
# INSERT's constant fold had no error carrier and UPDATE's SET answered
# "does not fit". A CAST in a select list already agreed.
#
#   qa/serve-real-dfstore.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4689}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/dfstore-eng-$PORT.fdb"; FC="$D/dfstore-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S (N INTEGER, I INTEGER, D DOUBLE PRECISION, F FLOAT, B BIGINT, M NUMERIC(9,2), X DECFLOAT(16));
INSERT INTO S (N, X) VALUES (1, CAST('Inf' AS DECFLOAT(16)));
INSERT INTO S (N, X) VALUES (2, CAST('NaN' AS DECFLOAT(16)));
INSERT INTO S (N, X) VALUES (3, 5);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/dfstore-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/dfstore-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-dfstore-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/dfstore-build-$PORT.log"' EXIT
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

INF="CAST('Inf' AS DECFLOAT(16))"; NINF="CAST('-Inf' AS DECFLOAT(34))"; NAN="CAST('NaN' AS DECFLOAT(16))"; SNAN="CAST('-sNaN' AS DECFLOAT(16))"
echo "--- 1 traps at their default: the VALUES of an INSERT"
both "1 Infinity into an INTEGER is 22000" "INSERT INTO S (N, I) VALUES (10, $INF);" "SQLSTATE = 22000"
both "1 a NaN into a BIGINT, an sNaN into a NUMERIC" "INSERT INTO S (N, B) VALUES (10, $NAN);
INSERT INTO S (N, M) VALUES (10, $SNAN);" "SQLSTATE = 22000"
both "1 Infinity into a DOUBLE / FLOAT is the bare 22003" "INSERT INTO S (N, D) VALUES (10, $INF);
INSERT INTO S (N, F) VALUES (10, $NINF);" "Floating-point overflow"
both "1 a NaN into a DOUBLE is 22000" "INSERT INTO S (N, D) VALUES (10, $NAN);" "SQLSTATE = 22000"
both "1 the first failing value names the error" "INSERT INTO S (N, D, I) VALUES (10, $INF, $NAN);
INSERT INTO S (N, I, D) VALUES (10, $NAN, $INF);" "SQLSTATE = 22003"
both "1 into a DECFLOAT and a text column it stores" "INSERT INTO S (N, X) VALUES (11, $NINF);
SELECT N, X FROM S WHERE N = 11;
ROLLBACK;" "-Infinity"
echo "--- 2 an UPDATE, a constant and a column; INSERT .. SELECT"
both "2 SET to a constant special" "UPDATE S SET I = $NAN;
UPDATE S SET D = $NINF WHERE N = 3;" "SQLSTATE = 22003"
both "2 SET to a column holding one, row by row" "UPDATE S SET I = X;
UPDATE S SET D = X WHERE N = 1;
UPDATE S SET D = X WHERE N = 2;" "Floating-point overflow"
both "2 INSERT .. SELECT" "INSERT INTO S (N, I) SELECT 12, X FROM S WHERE N = 1;
INSERT INTO S (N, D) SELECT 12, X FROM S WHERE N = 2;" "SQLSTATE = 22000"
both "2 nothing landed" "SELECT COUNT(*) AS C, COUNT(I) AS CI, COUNT(D) AS CD FROM S;" "C CI CD|3 0 0"
echo "--- 3 a body's variable"
both "3 into an INTEGER output, a DOUBLE output, from a variable" "SET TERM ^;
EXECUTE BLOCK RETURNS (R INTEGER) AS BEGIN R = $INF; SUSPEND; END^
EXECUTE BLOCK RETURNS (R DOUBLE PRECISION) AS BEGIN R = $INF; SUSPEND; END^
EXECUTE BLOCK RETURNS (R DOUBLE PRECISION) AS DECLARE V DECFLOAT(16); BEGIN V = $NAN; R = V; SUSPEND; END^
SET TERM ;^" "At block line"
echo "--- 4 traps off: the conversion's value lands"
both "4 no traps: 0 into the exact columns, the IEEE value into the approximate" "SET DECFLOAT TRAPS TO;
INSERT INTO S (N, I) VALUES (21, $INF);
INSERT INTO S (N, D) VALUES (22, $NAN);
INSERT INTO S (N, I) VALUES (23, $NINF);
INSERT INTO S (N, B) VALUES (24, $NAN);
INSERT INTO S (N, D) VALUES (25, $INF);
INSERT INTO S (N, F) VALUES (26, $NINF);
INSERT INTO S (N, M) VALUES (27, $SNAN);
SELECT N, I, B, D, F, M FROM S WHERE N > 20 ORDER BY N;
ROLLBACK;" "Infinity"
both "4 only Division_by_zero: neither raises" "SET DECFLOAT TRAPS TO Division_by_zero;
INSERT INTO S (N, I) VALUES (31, $NAN);
INSERT INTO S (N, D) VALUES (32, $INF);
SELECT N, I, D FROM S WHERE N > 30 ORDER BY N;
ROLLBACK;" "Infinity"
both "4 only Invalid_operation: the DOUBLE stores Infinity, the INTEGER raises" "SET DECFLOAT TRAPS TO Invalid_operation;
INSERT INTO S (N, D) VALUES (41, $INF);
INSERT INTO S (N, I) VALUES (42, $INF);
SELECT N, I, D FROM S WHERE N > 40 ORDER BY N;
ROLLBACK;" "SQLSTATE = 22000"
both "4 no traps: an UPDATE from the column, INSERT .. SELECT, a body" "SET DECFLOAT TRAPS TO;
UPDATE S SET I = X, D = X;
INSERT INTO S (N, B, F) SELECT 50 + N, X, X FROM S WHERE N < 3;
SELECT N, I, D, B, F FROM S ORDER BY N;
SET TERM ^;
EXECUTE BLOCK RETURNS (R INTEGER, Q DOUBLE PRECISION) AS BEGIN R = $NAN; Q = $NINF; SUSPEND; END^
SET TERM ;^
ROLLBACK;" "NaN"

echo "dfstore: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
