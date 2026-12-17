#!/bin/bash
# THE TRANSACTION HAS AN ID BEFORE ITS FIRST WRITE.
#
# The engine numbers a transaction when it STARTS; this server reserves
# the number at the first write. So `CURRENT_TRANSACTION` refused in every
# form - after an INSERT too, the planner never knew the id - and
# `RDB$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID')` answered NULL, a WRONG
# answer. Now a statement that names the id reserves it if no write has,
# the same number the first write would have taken and the one the
# transaction then commits under; inside an autonomous block it is the
# block's own.
#
# The two servers number differently, so no cell compares a NUMBER: each
# compares what the id is equal to - the SYSTEM key, a row written with
# it, MON$TRANSACTIONS, itself a statement later, the next transaction's.
#
#   qa/serve-real-curtx.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4688}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/curtx-eng-$PORT.fdb"; FC="$D/curtx-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE TX (N INTEGER, T BIGINT);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/curtx-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/curtx-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-curtx-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/curtx-build-$PORT.log"' EXIT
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

echo "--- 1 a read, before any write"
both "1 a positive BIGINT" "SELECT CURRENT_TRANSACTION > 0 AS POS FROM RDB\$DATABASE;" "POS|<true>"
both "1 the SYSTEM key TRANSACTION_ID is the same id" "SELECT CAST(RDB\$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID') AS BIGINT) = CURRENT_TRANSACTION AS SAME_KEY FROM RDB\$DATABASE;" "SAME_KEY|<true>"
both "1 the key alone, first in its transaction" "SELECT RDB\$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID') IS NOT NULL AS HAS_ID FROM RDB\$DATABASE;" "HAS_ID|<true>"
both "1 MON\$TRANSACTIONS lists it" "SELECT (SELECT COUNT(*) FROM MON\$TRANSACTIONS M WHERE M.MON\$TRANSACTION_ID = CURRENT_TRANSACTION) AS IN_MON FROM RDB\$DATABASE;" "IN_MON|1"
both "1 described BIGINT NOT NULL, named CURRENT_TRANSACTION" "SET SQLDA_DISPLAY ON;
SELECT CURRENT_TRANSACTION FROM RDB\$DATABASE WHERE 1 = 0;" "CURRENT_TRANSACTION"
echo "--- 2 the id a write carries"
both "2 the row written with it is found by it" "INSERT INTO TX VALUES (2, CURRENT_TRANSACTION);
SELECT COUNT(*) AS C FROM TX WHERE N = 2 AND T = CURRENT_TRANSACTION;
ROLLBACK;" "C|1"
both "2 reserved by a read, kept by the write after it" "SELECT CURRENT_TRANSACTION > 0 AS POS FROM RDB\$DATABASE;
INSERT INTO TX VALUES (3, CURRENT_TRANSACTION);
SELECT COUNT(*) AS C FROM TX WHERE N = 3 AND T = CURRENT_TRANSACTION;
SELECT (SELECT COUNT(*) FROM MON\$TRANSACTIONS M WHERE M.MON\$TRANSACTION_ID = CURRENT_TRANSACTION) AS IN_MON FROM RDB\$DATABASE;
ROLLBACK;" "C|1|IN_MON|1"
both "2 a ROLLBACK after a read-only use leaves nothing" "SELECT CURRENT_TRANSACTION > 0 AS POS FROM RDB\$DATABASE;
ROLLBACK;
SELECT COUNT(*) AS C FROM TX;" "POS|<true>|C|0"
both "2 one id per transaction, a new one after COMMIT" "INSERT INTO TX VALUES (4, CURRENT_TRANSACTION);
INSERT INTO TX VALUES (4, CURRENT_TRANSACTION);
COMMIT;
INSERT INTO TX VALUES (4, CURRENT_TRANSACTION);
SELECT COUNT(DISTINCT T) AS D, MAX(T) > MIN(T) AS GREW FROM TX WHERE N = 4;
COMMIT;" "D GREW|2 <true>"
both "2 a committed transaction's id is no longer current" "SELECT COUNT(*) AS C FROM TX WHERE N = 4 AND T = CURRENT_TRANSACTION;" "C|0"
echo "--- 3 a body"
both "3 an autonomous block has its own" "SET TERM ^;
EXECUTE BLOCK RETURNS (SAME_OUTSIDE BOOLEAN, DIFF_INSIDE BOOLEAN) AS
DECLARE O BIGINT; DECLARE I BIGINT;
BEGIN
  O = CURRENT_TRANSACTION;
  IN AUTONOMOUS TRANSACTION DO I = CURRENT_TRANSACTION;
  SAME_OUTSIDE = (O = CURRENT_TRANSACTION);
  DIFF_INSIDE = (I <> O);
  SUSPEND;
END^
SET TERM ;^" "<true> <true>"

echo "--- 4 a READ ONLY transaction is numbered too"
both "4 its id, the SYSTEM key, MON\$TRANSACTIONS' read-only row; its write still refused" "SET TRANSACTION READ ONLY;
SELECT CURRENT_TRANSACTION > 0 AS POS FROM RDB\$DATABASE;
SELECT CURRENT_TRANSACTION = CAST(RDB\$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID') AS BIGINT) AS SAME_KEY FROM RDB\$DATABASE;
SELECT COUNT(*) AS RO FROM MON\$TRANSACTIONS WHERE MON\$TRANSACTION_ID = CURRENT_TRANSACTION AND MON\$READ_ONLY = 1;
INSERT INTO TX VALUES (9, 9);
COMMIT;" "attempted update during read-only transaction"
both "4 READ ONLY READ COMMITTED, the key first" "SET TRANSACTION READ ONLY READ COMMITTED;
SELECT RDB\$GET_CONTEXT('SYSTEM', 'TRANSACTION_ID') IS NOT NULL AS HAS_ID FROM RDB\$DATABASE;
ROLLBACK;" "HAS_ID|<true>"

echo "--- 5 DEFAULT CURRENT_TRANSACTION stores the writer's id"
both "5 two rows, one transaction, one id; a new one after COMMIT" "CREATE TABLE DTX (ID INTEGER, TX BIGINT DEFAULT CURRENT_TRANSACTION);
COMMIT;
INSERT INTO DTX (ID) VALUES (1);
INSERT INTO DTX (ID) VALUES (2);
SELECT ID, TX = CURRENT_TRANSACTION AS MINE FROM DTX ORDER BY ID;
COMMIT;
INSERT INTO DTX (ID) VALUES (3);
SELECT ID, TX = CURRENT_TRANSACTION AS MINE FROM DTX ORDER BY ID;
SELECT COUNT(DISTINCT TX) AS IDS FROM DTX;
ROLLBACK;" "IDS|2"

echo "curtx: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
