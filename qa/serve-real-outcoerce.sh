#!/bin/bash
# THE CLIENT'S OUTPUT TYPE IS THE TYPE OF THE ROW IT READS.
#
# A statement describes its columns; a client may still ask for any of
# them in ANOTHER type - the legacy XSQLDA coercion every isc_dsql
# application can use (COUNT(*) read into a long, a date read as VARCHAR,
# everything read as text). fbclient sends the chosen layout as the
# output-message BLR and the engine converts each row to it, as a CAST
# does. This server sent the column's own bytes whatever was asked:
#
#   SELECT COUNT(*) FROM C        asked as a long
#   engine: 3         fire-crab: Error reading data from the connection
#   SELECT N FROM C  (NUMERIC(9,2) 12.34)   asked as a long
#   engine: 12        fire-crab: 1234          <- a WRONG VALUE, in silence
#   SELECT D FROM C  (a DATE)               asked as a long
#   engine: conversion error                fire-crab: 61386 (its day number)
#
# Found 2026-12-12 by qa/fbint64.c reading a COUNT(*); measured the same
# day with qa/fbcoerce.c: 49 of 56 (column type x asked type) pairs
# differed, a broken stream or a wrong value. Closed for the targets
# short / long / int64 (any scale), double, float, varying and text.
#
# The laws, all the engine's CAST laws:
#   * an exact target rounds half away from zero (2.5 -> 3, -0.05 -> 0)
#     and is range-checked (100000 as a short: numeric value is out of
#     range); a scale asked for is the scale delivered (12.34 as a
#     long scale 2 is the raw 1234, as an int64 scale 1 the raw 123);
#   * a text source converts by the numeric grammar or raises
#     *conversion error from string*; a DATE or BOOLEAN asked as a
#     number raises it too;
#   * a text target is the value's CAST-to-VARCHAR spelling
#     (2.500000000000000, 1.5000000, 2026-12-12, TRUE), and one that does
#     not fit raises string truncation;
#   * rows before a failing one are delivered, then the error.
#
# NOT converted yet, recorded below: a BLOB source, and a temporal /
# boolean / INT128 / DECFLOAT target.
#
# Usage: qa/serve-real-outcoerce.sh [port]   (default 4694)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4694}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/outcoerce-eng-$PORT.fdb"; FC="$D/outcoerce-fc-$PORT.fdb"
RIG="$D/fc-fbcoerce-$PORT"
cc -o "$RIG" "$(dirname "$0")/fbcoerce.c" -I/opt/firebird/include -L/opt/firebird/lib -lfbclient -Wl,-rpath,/opt/firebird/lib 2>/dev/null \
    || { echo "FAIL cannot build qa/fbcoerce.c"; exit 1; }
rm -f "$ENG" "$FC"
echo "create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192 default character set NONE;" \
    | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1 || { echo "FAIL create $ENG"; exit 1; }
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$ENG" >"/tmp/outcoerce-build-$PORT.log" 2>&1 <<'SQL'
CREATE TABLE C (ID INTEGER, SM SMALLINT, I INTEGER, B BIGINT, N NUMERIC(9,2), Q NUMERIC(18,4), DP DOUBLE PRECISION, F FLOAT, S VARCHAR(20), CH CHAR(6), D DATE, TM TIME, TS TIMESTAMP, BO BOOLEAN, H INT128, W NUMERIC(38,4), DF DECFLOAT(34), D16 DECFLOAT(16));
INSERT INTO C VALUES (1, 7, 100000, 5000000000, 12.34, 1.5, 2.5, 1.5, '42', 'ab', '2026-12-12', '13:14:15.1234', '2026-12-12 13:14:15.1234', TRUE, 9, 1.5, 1.25, 1.25);
INSERT INTO C VALUES (2, -7, -3, -3, -0.05, 2.45678, 3.5, -0.1, ' 7 ', '12.5', '1999-01-02', '00:00:00', '1999-01-02 00:00:00', FALSE, -9, -2.5, 2.5, -2.5);
INSERT INTO C VALUES (3, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO C VALUES (4, 32767, 2147483647, 9223372036854775807, 9999999.99, 99999999999999.9999, 1e300, 3.4e38, '1e2', '-0.5', '0001-01-01', '23:59:59.9999', '9999-12-31 23:59:59.9999', TRUE, 170141183460469231731687303715884105727, 12345678901234567890.1234, 1E+400, 9.999999999999999E+384);
CREATE TABLE R (ID INTEGER, N NUMERIC(9,2), DP DOUBLE PRECISION, S VARCHAR(20));
INSERT INTO R VALUES (1, 0.5, 0.5, '0.5');
INSERT INTO R VALUES (2, -0.5, -0.5, '-0.5');
INSERT INTO R VALUES (3, 1.5, 1.5, '1.5');
INSERT INTO R VALUES (4, -1.5, -1.5, '-1.5');
INSERT INTO R VALUES (5, 2.49, 2.4999999, '2.49');
INSERT INTO R VALUES (6, 0.004, 0.004, '');
CREATE TABLE T (ID INTEGER, S VARCHAR(20));
INSERT INTO T VALUES (1, '10');
INSERT INTO T VALUES (2, '20');
INSERT INTO T VALUES (3, 'abc');
INSERT INTO T VALUES (4, '40');
CREATE TABLE BL (ID INTEGER, B BLOB SUB_TYPE TEXT);
INSERT INTO BL VALUES (1, '123');
CREATE TABLE EMPTYT (ID INTEGER, N NUMERIC(9,2));
COMMIT;
SQL
if grep -qi 'error\|failed' "/tmp/outcoerce-build-$PORT.log"; then echo "FAIL building the fixture:"; sed 's/^/     /' "/tmp/outcoerce-build-$PORT.log"; exit 1; fi
cp "$ENG" "$FC"; chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-outcoerce-$PORT.log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
E="127.0.0.1/3050:$ENG"; F="127.0.0.1/$PORT:$FC"
at() { timeout 30 "$RIG" "$1" "$2" "$3" 2>&1 | tr '\n' ' ' | sed 's/ *$//'; }
both() { # <asked type> <sql>
    ran=$((ran + 1))
    local e f; e=$(at "$E" "$1" "$2"); f=$(at "$F" "$1" "$2")
    case "$e" in "(unknown"*|"(no output"*|"") echo "FAIL $1 | $2 - the rig could not ask: $e"; fail=1; return;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1 | $2 [$(echo "$e" | cut -c1-110)]"; else
        echo "DIFF $1 | $2"; echo "     eng: $e"; echo "     fc:  $f"; fail=1; fi
}
law() { # <want> <asked type> <sql> : the engine's answer is pinned too
    ran=$((ran + 1))
    local e f; e=$(at "$E" "$2" "$3"); f=$(at "$F" "$2" "$3")
    if [ "$e" != "$1" ]; then echo "FAIL $2 | $3 - the ENGINE answers [$e], the law here says [$1]"; fail=1
    elif [ "$e" = "$f" ]; then echo "OK   $2 | $3 [$e]"; else
        echo "DIFF $2 | $3"; echo "     eng: $e"; echo "     fc:  $f"; fail=1; fi
}
# RECORDED: not converted yet. Pinned as "they differ", so the day one
# starts agreeing is news.
rec() { # <asked type> <sql>
    ran=$((ran + 1))
    local e f; e=$(at "$E" "$1" "$2"); f=$(at "$F" "$1" "$2")
    if [ "$e" = "$f" ]; then echo "FAIL $1 | $2 - NOW THE SAME [$e]: promote this cell to both"; fail=1
    else echo "OK   $1 | $2 (recorded delta) [eng: $(echo "$e" | cut -c1-60)]"; fi
}

echo "--- 1 the laws, pinned"
law "3"            long   "SELECT COUNT(*) FROM C WHERE ID < 4"
law "12;0;<null>;10000000" long "SELECT N FROM C ORDER BY ID"
law "1234;-5;<null>;999999999" long:2 "SELECT N FROM C ORDER BY ID"
law "123;-1;<null>;100000000" int64:1 "SELECT N FROM C ORDER BY ID"
law "3;4;<null>"   long   "SELECT DP FROM C WHERE ID < 4 ORDER BY ID"
law "1;-1;2;-2;2;0" long  "SELECT N FROM R ORDER BY ID"
law "1;-1;2;-2;2;0" long  "SELECT DP FROM R ORDER BY ID"
law "[2026-12-12];[1999-01-02];<null>;[0001-01-01]" varying "SELECT D FROM C ORDER BY ID"
law "[TRUE];[FALSE];<null>;[TRUE]" varying "SELECT BO FROM C ORDER BY ID"
law "[2.500000000000000];[3.500000000000000];<null>" varying "SELECT DP FROM C WHERE ID < 4 ORDER BY ID"
law "ERR | arithmetic exception, numeric overflow, or string truncation | numeric value is out of range" short "SELECT I FROM C WHERE ID = 1"
law 'ERR | conversion error from string "2026-12-12"' long "SELECT D FROM C WHERE ID = 1"
law '10;20 ERR | conversion error from string "abc"' long "SELECT S FROM T ORDER BY ID"

echo "--- 2 every column type, asked as every converted type"
for col in SM I B N Q DP F S CH D TM TS BO H W DF D16; do
    for ty in short long long:2 int64 int64:1 int64:6 double float varying text:44 varying:3 text:1; do
        both "$ty" "SELECT $col FROM C ORDER BY ID"
    done
done

echo "--- 3 rounding, the text grammar, rows before a raise"
for ty in short long:1 int64 double float varying:10; do
    both "$ty" "SELECT N FROM R ORDER BY ID"
    both "$ty" "SELECT DP FROM R ORDER BY ID"
    both "$ty" "SELECT S FROM R ORDER BY ID"
    both "$ty" "SELECT S FROM T ORDER BY ID"
done

echo "--- 4 expressions, aggregates, literals; an empty result"
for ty in long int64:2 double varying; do
    both "$ty" "SELECT SUM(N) FROM C WHERE ID < 4"
    both "$ty" "SELECT AVG(I) FROM C WHERE ID < 4"
    both "$ty" "SELECT I / 7 FROM C WHERE ID < 4 ORDER BY ID"
    both "$ty" "SELECT N * 2 FROM C WHERE ID < 4 ORDER BY ID"
    both "$ty" "SELECT DP + 1 FROM C WHERE ID < 4 ORDER BY ID"
    both "$ty" "SELECT 2.5 FROM RDB\$DATABASE"
    both "$ty" "SELECT '17' FROM RDB\$DATABASE"
    both "$ty" "SELECT CAST(NULL AS INTEGER) FROM RDB\$DATABASE"
    both "$ty" "SELECT N FROM EMPTYT"
    both "$ty" "SELECT MAX(ID) FROM C"
    both "$ty" "SELECT COALESCE(SM, -1) FROM C ORDER BY ID"
    both "$ty" "SELECT ID FROM C WHERE N > 0 ORDER BY ID DESC"
done

echo "--- 5 CONTROL what was asked is what the column is: nothing converts"
both short   "SELECT SM FROM C ORDER BY ID"
both long    "SELECT I FROM C ORDER BY ID"
both int64   "SELECT B FROM C ORDER BY ID"
both long:2  "SELECT N FROM C ORDER BY ID"
both int64:4 "SELECT Q FROM C ORDER BY ID"
both double  "SELECT DP FROM C ORDER BY ID"
both float   "SELECT F FROM C ORDER BY ID"
both varying:20 "SELECT S FROM C ORDER BY ID"
both text:6  "SELECT CH FROM C ORDER BY ID"

echo "--- 6 RECORDED: not converted yet"
rec long    "SELECT B FROM BL"
rec varying "SELECT B FROM BL"

echo "--- panic check"
ran=$((ran + 1))
if grep -aq 'panicked at' "/tmp/fc-serve-outcoerce-$PORT.log"; then echo "FAIL the server PANICKED"; fail=1
elif ! kill -0 $srv 2>/dev/null; then echo "FAIL the server is gone"; fail=1
else echo "OK   no panic and the server is still up"; fi
echo "ran $ran checks"
# the floor is the MEASURED count on the 2026-12-12 binary
if [ "$ran" -lt 301 ]; then echo "FAIL only $ran checks ran (floor 301) - cells went missing"; fail=1; fi
kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
rm -f "$RIG"
[ $fail = 0 ] && echo "PASS outcoerce" || echo "FAIL outcoerce"
exit $fail
