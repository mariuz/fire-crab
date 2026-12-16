#!/bin/bash
# A BODY'S SELECT .. INTO, ITS VARIABLES BOUND, ANSWERED BY THE BLR ROUTE.
#
# A body's `SELECT .. WHERE K = :I INTO ..` was planned at every step with
# the variable written in as a literal (60 us a step of a lookup loop,
# the engine's 3.6). It is planned once per text now, the variables bound
# as `CAST(? AS <their type>)`, and run by the BLR executor's kept request
# - whose keyed scan takes a CAST of a parameter as an index key, and
# fetches the row by its pointer page's slot, not by a map of every data
# page. The B-tree descent and the leaf walk start from the page's jump
# table where the bound allows (`btr::BtreePage::jump_start`).
#
# What must not move: the INTO contract (a miss leaves the slots and sets
# ROW_COUNT 0, a second row is the singleton error), a NULL key, a key the
# column cannot hold, the body's own earlier write, a procedure, a
# descending index, and a range over a multi-level index whose text keys
# share prefixes.
#
#   qa/serve-real-boundinto.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4685}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/boundinto-eng-$PORT.fdb"; FC="$D/boundinto-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, G INTEGER, S VARCHAR(30), K SMALLINT);
CREATE DESCENDING INDEX T_G_DESC ON T (G);
CREATE TABLE W (NAME VARCHAR(40) NOT NULL PRIMARY KEY, N INTEGER);
CREATE TABLE D (K INTEGER, V INTEGER);
CREATE INDEX D_K ON D (K);
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= 6000) DO BEGIN
    INSERT INTO T VALUES (:I, :I * 3, 'row ' || :I, MOD(:I, 300));
    INSERT INTO W VALUES ('key ' || LPAD(:I * 7, 6, '0') || IIF(MOD(:I, 5) = 0, ' tail', ''), :I);
    I = I + 1;
  END
  INSERT INTO D VALUES (1, 10); INSERT INTO D VALUES (1, 11); INSERT INTO D VALUES (2, 20);
END^
CREATE PROCEDURE P_LOOKUP (A INTEGER) RETURNS (R VARCHAR(30), C INTEGER) AS
BEGIN
  SELECT S FROM T WHERE ID = :A INTO :R; C = ROW_COUNT; SUSPEND;
END^
SET TERM ;^
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/boundinto-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/boundinto-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-boundinto-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/boundinto-build-$PORT.log"' EXIT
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

blk() { printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (%s) AS %s^\nSET TERM ;^' "$1" "$2"; }

echo "--- 1 the INTO contract"
both "1 200 lookups by the primary key, summed" "$(blk 'A BIGINT, N INTEGER' 'DECLARE I INTEGER = 1; DECLARE X INTEGER; BEGIN A = 0; N = 0; WHILE (I <= 200) DO BEGIN SELECT G FROM T WHERE ID = :I INTO :X; A = A + X; N = N + ROW_COUNT; I = I + 1; END SUSPEND; END')" "60300"
both "1 a miss leaves the slot and sets ROW_COUNT 0" "$(blk 'X INTEGER, C INTEGER' 'DECLARE I INTEGER = 99999; BEGIN X = -1; SELECT G FROM T WHERE ID = :I INTO :X; C = ROW_COUNT; SUSPEND; END')" "-1"
both "1 a second row is the singleton error" "$(blk 'X INTEGER' 'DECLARE I INTEGER = 1; BEGIN SELECT V FROM D WHERE K = :I INTO :X; SUSPEND; END')" "multiple rows"
both "1 a NULL key finds nothing" "$(blk 'X INTEGER, C INTEGER' 'DECLARE I INTEGER; BEGIN X = 5; SELECT G FROM T WHERE ID = :I INTO :X; C = ROW_COUNT; SUSPEND; END')"
both "1 a BIGINT key past SMALLINT against a SMALLINT column" "$(blk 'X INTEGER, C INTEGER' 'DECLARE I BIGINT = 100000; BEGIN X = 7; SELECT COUNT(*) FROM T WHERE K = :I INTO :X; C = ROW_COUNT; SUSPEND; END')"
both "1 two columns, text among them, two variables" "$(blk 'S VARCHAR(30), G INTEGER' 'DECLARE I INTEGER = 41; DECLARE J INTEGER = 123; BEGIN SELECT S, G FROM T WHERE ID = :I AND G = :J INTO :S, :G; SUSPEND; END')" "row 41"
echo "--- 2 what the body did before, a procedure, an index of each kind"
both "2 the body's own insert and update are read" "$(blk 'X INTEGER, Y INTEGER' 'DECLARE I INTEGER = 7001; BEGIN INSERT INTO T VALUES (:I, 5, NULL, 1); SELECT G FROM T WHERE ID = :I INTO :X; UPDATE T SET G = 6 WHERE ID = :I; SELECT G FROM T WHERE ID = :I INTO :Y; SUSPEND; END') ROLLBACK;" "5"
both "2 a stored procedure's lookup: a hit at each end, a miss" "SELECT R, C FROM P_LOOKUP(1); SELECT R, C FROM P_LOOKUP(6000); SELECT R, C FROM P_LOOKUP(6001);" "row 6000"
both "2 a descending index's key" "$(blk 'X INTEGER, C INTEGER' 'DECLARE I INTEGER = 0; DECLARE Q INTEGER; BEGIN C = 0; X = 0; WHILE (I < 300) DO BEGIN I = I + 1; Q = NULL; SELECT ID FROM T WHERE G = :I INTO :Q; IF (Q IS NOT NULL) THEN BEGIN X = X + Q; C = C + 1; END END SUSPEND; END')" "5050"
echo "--- 3 a multi-level index through its jump tables"
both "3 every key by equality - a fifth of them carry a tail and miss" "$(blk 'A BIGINT, C INTEGER' 'DECLARE I INTEGER = 1; DECLARE Q INTEGER; BEGIN A = 0; C = 0; WHILE (I <= 600) DO BEGIN Q = NULL; SELECT N FROM W WHERE NAME = '"'"'key '"'"' || LPAD(:I * 7, 6, '"'"'0'"'"') INTO :Q; IF (Q IS NOT NULL) THEN BEGIN A = A + Q; C = C + 1; END I = I + 1; END SUSPEND; END')"
both "3 ranges whose bounds are prefixes of keys" "SELECT COUNT(*), MIN(N), MAX(N) FROM W WHERE NAME BETWEEN 'key 0' AND 'key 01';
SELECT COUNT(*), MIN(N), MAX(N) FROM W WHERE NAME BETWEEN 'key 0350' AND 'key 0351';
SELECT COUNT(*), MIN(N), MAX(N) FROM W WHERE NAME >= 'key 04199' AND NAME < 'key 0420';
SELECT COUNT(*) FROM W WHERE NAME BETWEEN 'key 00' AND 'key 1';
SELECT NAME FROM W WHERE NAME STARTING WITH 'key 0035' ORDER BY NAME;"
both "3 the primary key by range and by equality at the ends" "SELECT COUNT(*), SUM(G) FROM T WHERE ID BETWEEN 2990 AND 3010;
SELECT G FROM T WHERE ID = 1; SELECT G FROM T WHERE ID = 6000; SELECT G FROM T WHERE ID = 6001;
SELECT COUNT(*) FROM T WHERE G BETWEEN 1000 AND 1100;"

echo "--- panic check"
both "no panic and the server is still up" "SELECT 1 AS ONE FROM RDB\$DATABASE;"
echo "boundinto: $ran cells"
[ $fail -eq 0 ] && echo PASS || { echo FAIL; exit 1; }
