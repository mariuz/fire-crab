#!/bin/bash
# A DECFLOAT SPECIAL IS A VALUE A ROW STORES.
#
# `CAST('Inf' AS DECFLOAT(34))`, `CAST('-sNaN12' AS DECFLOAT(16))` - an
# Infinity, a NaN with its sign, its signal and its payload - are values
# the engine stores as written: into a DECFLOAT column of either width, as
# their text into a VARCHAR, from VALUES, an UPDATE's SET and an INSERT ..
# SELECT alike, with `SET DECFLOAT TRAPS` armed or not (measured on 2182).
# This server refused every one of them at prepare (a bare 42000 Dynamic
# SQL Error): the constant's wire form, the encoder's NaN arm and the
# INSERT .. SELECT literal writer each turned a special away. A special
# into an INTEGER or a DOUBLE column is an error on both (22000 / 22003
# there, a refusal here - recorded in TODO).
#
#   qa/serve-real-dfspecial.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4683}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/dfspecial-eng-$PORT.fdb"; FC="$D/dfspecial-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE D (ID INTEGER, V DECFLOAT(34), S DECFLOAT(16), T VARCHAR(30));
INSERT INTO D (ID, V) VALUES (3, 1.5);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/dfspecial-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/dfspecial-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-dfspecial-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/dfspecial-build-$PORT.log"' EXIT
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

echo "--- 1 VALUES: an Infinity, a NaN, a signed signalling NaN with a payload"
both "1 under traps, into DECFLOAT(34) and DECFLOAT(16)" "SET DECFLOAT TRAPS TO DIVISION_BY_ZERO, INVALID_OPERATION, OVERFLOW;
INSERT INTO D (ID, V) VALUES (6, CAST('Inf' AS DECFLOAT(34)));
INSERT INTO D (ID, V, S) VALUES (7, CAST('NaN' AS DECFLOAT(34)), CAST('-sNaN12' AS DECFLOAT(16)));
INSERT INTO D (ID, V, S) VALUES (8, CAST('-NaN3' AS DECFLOAT(34)), CAST('sNaN' AS DECFLOAT(34)));
SELECT ID, V, S FROM D WHERE ID >= 6 ORDER BY ID; ROLLBACK;" "-sNaN12"
both "1 a quoted special into a DECFLOAT column" "INSERT INTO D (ID, V, S) VALUES (9, '-sNaN7', 'nan2');
SELECT ID, V, S FROM D WHERE ID = 9; ROLLBACK;" "-sNaN7"
both "1 without traps, and arithmetic over an Infinity" "SET DECFLOAT TRAPS TO;
INSERT INTO D (ID, V) VALUES (12, CAST('Inf' AS DECFLOAT(34)) * 2);
SELECT ID, V FROM D WHERE ID = 12; ROLLBACK;" "Infinity"
echo "--- 2 UPDATE, INSERT .. SELECT, a text column"
both "2 an UPDATE's SET stores a -Infinity at both widths" "UPDATE D SET V = CAST('-Inf' AS DECFLOAT(34)), S = CAST('-Infinity' AS DECFLOAT(16)) WHERE ID = 3;
SELECT ID, V, S FROM D WHERE ID = 3; ROLLBACK;" "-Infinity"
both "2 INSERT .. SELECT carries the special" "INSERT INTO D (ID, S) SELECT 13, CAST('-Inf' AS DECFLOAT(16)) FROM RDB\$DATABASE;
INSERT INTO D (ID, V) SELECT 14, CAST('-sNaN5' AS DECFLOAT(34)) FROM RDB\$DATABASE;
SELECT ID, V, S FROM D WHERE ID >= 13 ORDER BY ID; ROLLBACK;" "-sNaN5"
both "2 into a VARCHAR it is its text" "INSERT INTO D (ID, T) VALUES (10, CAST('Inf' AS DECFLOAT(34)));
INSERT INTO D (ID, T) VALUES (11, CAST('-NaN5' AS DECFLOAT(16)));
SELECT ID, T FROM D WHERE ID >= 10 ORDER BY ID; ROLLBACK;" "-NaN5"
both "2 a finite value still stores (the control)" "INSERT INTO D (ID, V, S) VALUES (15, CAST('1.50' AS DECFLOAT(34)), CAST('-0' AS DECFLOAT(16)));
SELECT ID, V, S FROM D WHERE ID = 15; ROLLBACK;" "1.50"

echo "--- panic check"
both "no panic and the server is still up" "SELECT 1 AS ONE FROM RDB\$DATABASE;"
echo "dfspecial: $ran cells"
[ $fail -eq 0 ] && echo PASS || { echo FAIL; exit 1; }
