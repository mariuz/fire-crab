#!/bin/bash
# A PROCEDURE THAT WRITES, SERVED THROUGH THE BLR EXECUTOR.
#
# `EXECUTE PROCEDURE` of a body that updates, deletes and inserts was the
# source interpreter's alone. Its first slice through `fire_crab_exe`
# (`try_procedure_blr_writing`): the request runs against the image, its
# page work is replayed under the transaction the statement reserves
# (`apply_writing_under`), and the working copy installed - when the
# transaction has written nothing yet, the body neither suspends nor
# draws a generator, and all its page work was followed.
#
# Two files from one script, one written by the engine and one through
# fire-crab, the same sessions run against each:
#
#   * committed, and read back - by the table and by its indexes;
#   * ROLLED BACK - the transaction the executor's records carry dies,
#     and the table is what it was;
#   * read back INSIDE the transaction, before the commit;
#   * a block the body undoes (an error caught two blocks out);
#   * an error nobody catches - the engine's words, nothing left behind;
#   * and the slice's edges, pinned: a transaction that has written, a
#     table still holding a rolled-back transaction's versions.
#
# Then the ENGINE reads the file fire-crab wrote, and validates it.
#
#   qa/serve-real-exeprocwrite.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4741}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
DBE="$D/fc-exeprocwrite-e.fdb"
DBF="$D/fc-exeprocwrite-f.fdb"
LOG="/tmp/fc-serve-exeprocwrite-$PORT.log"
fail=0
ran=0
mkdir -p "$D"

rm -f "$DBE" "$DBF"
"$ISQL" -q -b -user "$U" -pas "$P" <<EOF >/dev/null 2>&1 || { echo "FAIL create"; exit 1; }
CREATE DATABASE '$DBE' USER '$U' PASSWORD '$P' PAGE_SIZE 8192;
CREATE TABLE W (ID INTEGER, K INTEGER, S VARCHAR(200));
CREATE TABLE LG (ID INTEGER, WHAT VARCHAR(20));
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= 300) DO BEGIN
    INSERT INTO W VALUES (:I, MOD(:I * 7919, 50), RPAD('w', MOD(:I, 30) + 1, 'w'));
    I = I + 1;
  END
END^
COMMIT^
CREATE INDEX W_K ON W (K)^
CREATE UNIQUE INDEX W_ID ON W (ID)^
/* updates that grow the record, deletes, inserts */
CREATE PROCEDURE P_UPD (A INTEGER) AS DECLARE I INTEGER = 0;
BEGIN
  UPDATE W SET K = K + 100, S = S || 'grown longer' WHERE MOD(ID, :A) = 0;
  DELETE FROM W WHERE K < 3;
  WHILE (I < 20) DO BEGIN
    INSERT INTO W VALUES (:A * 1000 + :I, :I, 'new');
    I = I + 1;
  END
  INSERT INTO LG VALUES (:A, 'upd');
END^
/* nothing but a store */
CREATE PROCEDURE P_INS (A INTEGER, B NUMERIC(9,2)) AS
BEGIN INSERT INTO W VALUES (:A, :B * 100, 'ins'); END^
/* output parameters after the writes */
CREATE PROCEDURE P_OUT (A INTEGER) RETURNS (N INTEGER, M INTEGER) AS
BEGIN
  UPDATE W SET S = 'out ' || :A WHERE ID <= :A * 10;
  N = ROW_COUNT;
  DELETE FROM W WHERE ID BETWEEN 200 AND 200 + :A;
  M = ROW_COUNT;
  INSERT INTO LG VALUES (:A, 'out');
END^
/* a block undone: the inner handler fails too, the outer one catches */
CREATE PROCEDURE P_ERR (A INTEGER) RETURNS (L INTEGER) AS
BEGIN
  UPDATE W SET K = 777 WHERE ID BETWEEN 50 AND 60;
  BEGIN
    BEGIN
      UPDATE W SET K = -1 WHERE ID BETWEEN 100 AND 160;
      INSERT INTO W VALUES (99999, 1, 'gone');
      L = 1 / (:A - :A);
    WHEN ANY DO L = 1 / (:A - :A);
    END
  WHEN ANY DO L = -5;
  END
  INSERT INTO LG VALUES (:A, 'err');
END^
/* an error nobody catches, after writes */
CREATE PROCEDURE P_DIV (A INTEGER) RETURNS (L INTEGER) AS
BEGIN
  UPDATE W SET K = 555 WHERE ID <= 20;
  INSERT INTO LG VALUES (:A, 'div');
  L = 1 / (:A - :A);
END^
SET TERM ;^
COMMIT;
EOF
cp "$DBE" "$DBF"
chmod 666 "$DBE" "$DBF"

FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$DBE" "$DBF"' EXIT
i=0; while [ $i -lt 20 ]; do
    command -v nc >/dev/null 2>&1 && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT in use?"; exit 1; }

run() { # <conn> <sql>
    printf '%s\n' "$2" | timeout 60 "$ISQL" -q -b -user "$U" -pas "$P" "$1" 2>&1 |
        sed 's/^[[:space:]]*//; s/[[:space:]]*$//' | grep -v '^$' | tr '\n' '|'
}

# the table whole, by its indexes, and the log
STATE="SELECT COUNT(*), SUM(ID), SUM(K), SUM(CHAR_LENGTH(S)), MIN(S), MAX(S) FROM W;
SELECT COUNT(*), MIN(ID), MAX(ID) FROM W WHERE K BETWEEN 100 AND 200;
SELECT COUNT(*), SUM(K) FROM W WHERE ID >= 1000;
SELECT COUNT(*), SUM(K) FROM W WHERE K IN (-1, 555, 777);
SELECT ID, WHAT FROM LG ORDER BY ID, WHAT;"

both() { # <label> <session>
    local eng fc
    eng=$(run "$DBE" "SET HEADING OFF;
$2")
    fc=$(run "127.0.0.1/$PORT:$DBF" "SET HEADING OFF;
$2")
    ran=$((ran + 1))
    if [ "$eng" = "$fc" ]; then echo "OK   $1 [$(printf '%s' "$eng" | cut -c1-90)]"
    else echo "DIFF $1"; echo "     engine: $eng"; echo "     fc:     $fc"; fail=1; fi
}

served() { grep -ac "exe_proc_write served" "$LOG"; }

before=$(served)
both "1 committed: updates, deletes, inserts" "EXECUTE PROCEDURE P_UPD(3);
COMMIT;
$STATE"
both "2 read back inside the transaction, then committed" "EXECUTE PROCEDURE P_OUT(7);
$STATE
COMMIT;
$STATE"
both "3 a block undone under a handler" "EXECUTE PROCEDURE P_ERR(2);
COMMIT;
$STATE"
both "4 a second procedure over what the others left" "EXECUTE PROCEDURE P_UPD(11);
COMMIT;
$STATE"
both "5 rolled back: the table is what it was" "EXECUTE PROCEDURE P_UPD(5);
$STATE
ROLLBACK;
$STATE"
after=$(served)
# (after the count: the rollback left dead versions, and this one is the
# source path's from its first statement - still the engine's words)
both "6 an error nobody catches leaves nothing" "EXECUTE PROCEDURE P_DIV(2);
$STATE
COMMIT;
$STATE"

# A STORE ALONE over the dead versions 5 left: the executor's page work
# is not followed there, and it must DECLINE - not answer with nothing
# written (it did: sweep 59, serve-real-dblparam). The source path stores.
d0=$(grep -ac "exe_proc_write declined P_INS: a record stored that was not placed" "$LOG")
both "7 a store alone, over a rolled-back transaction's versions" "EXECUTE PROCEDURE P_INS(70001, 2.5);
SELECT ID, K, S FROM W WHERE ID = 70001;
COMMIT;
SELECT ID, K, S FROM W WHERE ID = 70001;"
d1=$(grep -ac "exe_proc_write declined P_INS: a record stored that was not placed" "$LOG")
ran=$((ran + 1))
if [ "$d1" -gt "$d0" ]; then echo "OK   teeth: that store was declined by the executor's route, by name"
else echo "DIFF teeth: the store of 7 was not declined as 'not placed'"; grep -a "exe_proc_write.*P_INS" "$LOG" | tail -3 | sed 's/^/     /'; fail=1; fi

# TEETH: the executor served every call of 1-5
ran=$((ran + 1))
if [ $((after - before)) -eq 5 ]; then
    echo "OK   teeth: the executor served the 5 calls that write (1 - 5)"
else
    echo "DIFF teeth: the executor served $((after - before)) calls, 5 expected"
    grep -a "exe_proc_write" "$LOG" | tail -8 | sed 's/^/     /'
    fail=1
fi

# THE SLICE'S EDGES, pinned - on fire-crab alone, and each leaves nothing.
# Outside them the call is the source interpreter's, which does not run
# these bodies: the client is refused, as it was before this route.
edge() { # <label> <session> <why, in the log>
    local fc n0 n1
    n0=$(grep -ac "exe_proc_write declined.*$3" "$LOG")
    fc=$(run "127.0.0.1/$PORT:$DBF" "SET HEADING OFF;
$2")
    n1=$(grep -ac "exe_proc_write declined.*$3" "$LOG")
    ran=$((ran + 1))
    if [ "$n1" -gt "$n0" ] && printf '%s' "$fc" | grep -q "Statement failed"; then
        echo "OK   edge: $1 - declined ($3)"
    else
        echo "DIFF edge: $1 - expected a refusal for '$3'"; echo "     fc: $(printf '%s' "$fc" | cut -c1-200)"; fail=1
    fi
}
# (5 left the versions of a dead transaction at the head of its records -
# and so does any statement of this server that failed and was undone:
# the engine backs those out before it writes, and PageOp::Backout is
# not asked for that yet. The largest edge of the slice.)
edge "a table with a rolled-back transaction's versions" "EXECUTE PROCEDURE P_UPD(19);
ROLLBACK;" "its page work was not followed"
edge "a transaction that has written" "INSERT INTO LG VALUES (0, 'own');
EXECUTE PROCEDURE P_OUT(1);
ROLLBACK;" "the transaction has written"

# THE ENGINE READS WHAT FIRE-CRAB WROTE: the server stops, and the
# engine opens its file
fcstate=$(run "127.0.0.1/$PORT:$DBF" "SET HEADING OFF;
$STATE")
kill $srv 2>/dev/null; wait $srv 2>/dev/null
engstate=$(run "$DBF" "SET HEADING OFF;
$STATE")
ran=$((ran + 1))
if [ "$fcstate" = "$engstate" ] && [ -n "$engstate" ]; then
    echo "OK   the engine reads fire-crab's file as fire-crab does"
else
    echo "DIFF the engine reads fire-crab's file otherwise"; echo "     fc:     $fcstate"; echo "     engine: $engstate"; fail=1
fi
ran=$((ran + 1))
val=$("$GFIX" -v -full -user "$U" -pas "$P" "$DBF" 2>&1)
if [ -z "$val" ]; then
    echo "OK   gfix -v -full is clean on fire-crab's file"
else
    echo "DIFF gfix -v -full: $(printf '%s' "$val" | head -5 | tr '\n' '|')"; fail=1
fi

echo "ran $ran checks"
exit $fail
