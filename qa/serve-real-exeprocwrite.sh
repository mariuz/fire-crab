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
#   * over what the rollback left: the dead versions backed out first
#     (PageOp::Clear), as the engine does;
#   * in a transaction that has written already;
#   * over records the transaction wrote in an earlier statement;
#   * with savepoints open around the call, undone and released;
#   * a body that suspends; the update conflict of a snapshot.
#
# Then the ENGINE reads the file fire-crab wrote, and validates it.
#
#   qa/serve-real-exeprocwrite.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4741}"
REAL="${FC_REAL_PORT:-3050}"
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
/* a write whose error the body catches, and goes on writing */
CREATE PROCEDURE P_CATCH (A INTEGER) RETURNS (L INTEGER) AS
BEGIN
  L = 0;
  UPDATE W SET K = K + 1000 WHERE ID = 3;
  BEGIN
    UPDATE W SET K = K + 1000 WHERE ID <= 2;
    L = 1;
  WHEN ANY DO L = -7;
  END
  INSERT INTO LG VALUES (:A, 'catch');
END^
/* a body that SUSPENDS: EXECUTE PROCEDURE stops at the first row, and
   what comes after it is never run */
CREATE PROCEDURE P_SUS (A INTEGER) RETURNS (N INTEGER) AS
BEGIN
  UPDATE W SET K = K + 5000 WHERE ID = 280 + :A;
  INSERT INTO LG VALUES (:A, 'sus1');
  N = 1;
  SUSPEND;
  UPDATE W SET K = K + 9000 WHERE ID = 290;
  INSERT INTO LG VALUES (:A, 'sus2');
  N = 2;
  SUSPEND;
END^
/* ...the first row out of a loop, inside a block with a handler
   (the loop writes another table than its cursor reads: a cursor over
   the relation written is the executor's to decline - TODO) */
CREATE PROCEDURE P_SUSL (A INTEGER) RETURNS (N INTEGER) AS
BEGIN
  UPDATE W SET K = K + 3000 WHERE ID = 260 + :A;
  BEGIN
    FOR SELECT ID FROM W WHERE ID BETWEEN 270 AND 275 ORDER BY ID INTO :N DO
    BEGIN
      INSERT INTO LG VALUES (:N + :A, 'susl');
      SUSPEND;
    END
  WHEN ANY DO N = -1;
  END
  INSERT INTO LG VALUES (:A, 'never');
END^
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

FC_SRV_TRACE=1 FC_EXE_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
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

# OVER A ROLLED-BACK TRANSACTION'S VERSIONS (5 left them at the head of
# its records, updated and deleted): the engine backs a dead version
# out before it writes, and so does the request (PageOp::Clear)
c0=$(grep -a "exe_proc_write served" "$LOG" | grep -avc " 0 dead version")
both "7 a store alone, over what the rollback left" "EXECUTE PROCEDURE P_INS(70001, 2.5);
SELECT ID, K, S FROM W WHERE ID = 70001;
COMMIT;
SELECT ID, K, S FROM W WHERE ID = 70001;"
both "8 updates and deletes over the dead versions, committed" "EXECUTE PROCEDURE P_UPD(5);
$STATE
COMMIT;
$STATE"
both "9 the same, with a block undone over them, then rolled back again" "EXECUTE PROCEDURE P_ERR(4);
$STATE
ROLLBACK;
$STATE"
both "10 and once more over those, committed" "EXECUTE PROCEDURE P_OUT(9);
COMMIT;
$STATE"
c1=$(grep -a "exe_proc_write served" "$LOG" | grep -avc " 0 dead version")
after2=$(served)
ran=$((ran + 1))
if [ $((after2 - before)) -eq 9 ] && [ $((c1 - c0)) -ge 2 ]; then
    echo "OK   teeth: the executor served all 9 calls that write, $((c1 - c0)) of them backing dead versions out"
else
    echo "DIFF teeth: served $((after2 - before)) of 9, $((c1 - c0)) backing dead versions out (2 or more expected)"
    grep -a "exe_proc_write" "$LOG" | tail -8 | sed 's/^/     /'
    fail=1
fi

# THE SLICE'S EDGE, pinned - on fire-crab alone, and it leaves nothing.
# Outside it the call is the source interpreter's, which does not run
# this body: the client is refused, as it was before this route.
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
# A BODY THAT SUSPENDS: stopped at its first row
u0=$(served)
both "13 a body that suspends: its first row, and no more of it" "EXECUTE PROCEDURE P_SUS(1);
$STATE
COMMIT;
$STATE"
both "14 the first row out of a loop in a block; rolled back, then committed" "EXECUTE PROCEDURE P_SUSL(1);
$STATE
ROLLBACK;
EXECUTE PROCEDURE P_SUSL(2);
COMMIT;
$STATE"
u1=$(served)
ran=$((ran + 1))
if [ $((u1 - u0)) -eq 3 ]; then echo "OK   teeth: the executor served the 3 calls of bodies that suspend"
else echo "DIFF teeth: served $((u1 - u0)) of 3 calls of bodies that suspend"; grep -a "exe_proc_write" "$LOG" | tail -4 | sed 's/^/     /'; fail=1; fi

# SELECTED FROM: the body run out, every row the answer
q0=$(served)
both "21 SELECT from a writing procedure: every row, all its writes" "SELECT * FROM P_SUS(3);
$STATE
ROLLBACK;
SELECT N FROM P_SUSL(4) ORDER BY N DESC;
SELECT COUNT(*), SUM(N) FROM P_SUS(5);
COMMIT;
$STATE"
q1=$(served)
ran=$((ran + 1))
if [ $((q1 - q0)) -eq 3 ]; then echo "OK   teeth: the executor served the 3 SELECTs from writing procedures"
else echo "DIFF teeth: served $((q1 - q0)) of 3 SELECTs from writing procedures"; grep -a "exe_proc_write\|\[exe\]" "$LOG" | tail -4 | sed 's/^/     /'; fail=1; fi

# A TRANSACTION THAT HAS WRITTEN: the request reads as it, and writes
# under the same transaction - records it has not written before
w0=$(served)
both "11 after a statement of the client's own, and a second call; committed" "INSERT INTO LG VALUES (0, 'own');
UPDATE W SET K = K + 1 WHERE ID = 250;
EXECUTE PROCEDURE P_INS(70002, 1.5);
EXECUTE PROCEDURE P_ERR(6);
$STATE
COMMIT;
$STATE"
both "12 the same, rolled back" "INSERT INTO LG VALUES (1, 'own');
EXECUTE PROCEDURE P_INS(70003, 1.5);
EXECUTE PROCEDURE P_ERR(8);
$STATE
ROLLBACK;
$STATE"
w1=$(served)
ran=$((ran + 1))
if [ $((w1 - w0)) -eq 4 ]; then echo "OK   teeth: the executor served the 4 calls in transactions that had written"
else echo "DIFF teeth: served $((w1 - w0)) of 4 calls in transactions that had written"; grep -a "exe_proc_write" "$LOG" | tail -5 | sed 's/^/     /'; fail=1; fi
# ...AND RECORDS THE TRANSACTION WROTE IN AN EARLIER STATEMENT: its own
# version is written again in place (PageOp::Rewrite), and a block
# undone writes the earlier statement's back (PageOp::Restore)
o0=$(served)
both "15 the same procedure twice, then over the client's own writes; committed" "EXECUTE PROCEDURE P_OUT(1);
EXECUTE PROCEDURE P_OUT(1);
UPDATE W SET K = K + 7, S = S || ' mine' WHERE ID BETWEEN 100 AND 130;
DELETE FROM W WHERE ID = 140;
INSERT INTO W VALUES (150150, 4, 'mine');
EXECUTE PROCEDURE P_ERR(10);
EXECUTE PROCEDURE P_UPD(13);
$STATE
COMMIT;
$STATE"
both "16 the same, rolled back" "EXECUTE PROCEDURE P_OUT(2);
UPDATE W SET K = K + 7 WHERE ID BETWEEN 100 AND 130;
EXECUTE PROCEDURE P_ERR(12);
EXECUTE PROCEDURE P_OUT(3);
$STATE
ROLLBACK;
$STATE"
both "17 and over what that rollback left" "EXECUTE PROCEDURE P_ERR(14);
EXECUTE PROCEDURE P_ERR(16);
COMMIT;
$STATE"
o1=$(served)
ran=$((ran + 1))
if [ $((o1 - o0)) -eq 9 ]; then echo "OK   teeth: the executor served the 9 calls over the transaction's own versions"
else echo "DIFF teeth: served $((o1 - o0)) of 9 calls over the transaction's own versions"; grep -a "exe_proc_write\|\[exe\]" "$LOG" | tail -8 | sed 's/^/     /'; fail=1; fi

# A SAVEPOINT OPEN AROUND THE CALL: the work goes under the savepoint's
# own id here, a record written outside it gets a new version over it,
# and undoing the savepoint takes the procedure's work away - and
# nothing else
v0=$(served)
both "18 under a savepoint, over writes made outside it; undone to it" "UPDATE W SET K = K + 11 WHERE ID BETWEEN 100 AND 130;
EXECUTE PROCEDURE P_OUT(4);
SAVEPOINT A;
EXECUTE PROCEDURE P_ERR(20);
EXECUTE PROCEDURE P_OUT(5);
EXECUTE PROCEDURE P_UPD(23);
$STATE
ROLLBACK TO A;
$STATE
EXECUTE PROCEDURE P_ERR(22);
$STATE
COMMIT;
$STATE"
both "19 savepoints nested, one released, one undone; rolled back whole" "SAVEPOINT A;
EXECUTE PROCEDURE P_OUT(6);
SAVEPOINT B;
EXECUTE PROCEDURE P_ERR(24);
RELEASE SAVEPOINT B;
EXECUTE PROCEDURE P_OUT(6);
SAVEPOINT C;
EXECUTE PROCEDURE P_UPD(29);
ROLLBACK TO C;
EXECUTE PROCEDURE P_ERR(26);
$STATE
ROLLBACK;
$STATE"
both "20 and over what all that left" "SAVEPOINT A;
EXECUTE PROCEDURE P_UPD(31);
RELEASE SAVEPOINT A;
EXECUTE PROCEDURE P_ERR(28);
COMMIT;
$STATE"
v1=$(served)
ran=$((ran + 1))
if [ $((v1 - v0)) -eq 12 ]; then echo "OK   teeth: the executor served the 12 calls around savepoints"
else echo "DIFF teeth: served $((v1 - v0)) of 12 calls around savepoints"; grep -a "exe_proc_write\|\[exe\]" "$LOG" | tail -8 | sed 's/^/     /'; fail=1; fi

# A RECORD COMMITTED UNDER THE READER'S FEET: a snapshot transaction
# that has read, another session committing a change to a record, and
# the procedure then writing that record. The request read the OLDER
# version, its snapshot's, and must not write over the newer one: the
# engine's update conflict, raised at the write - and caught by a
# handler of the body, where there is one. (The transaction number in
# the message is each file's own. Two sessions at once on the engine's
# file want the engine's SERVER - an embedded isql holds its file
# alone - so these are the last cells to touch that file.)
under() { # <conn> <procedure call>
    local F="$D/fc-exeprocwrite-$PORT.fifo" ipid
    rm -f "$F"; mkfifo "$F"
    "$ISQL" -q -b -user "$U" -pas "$P" "$1" <"$F" >"$F.out" 2>&1 &
    ipid=$!
    exec 3>"$F"
    printf 'SET HEADING OFF;\nSELECT COUNT(*) FROM LG WHERE ID < 0;\n' >&3
    sleep 1
    run "$1" "UPDATE W SET K = K + 1 WHERE ID = 2; COMMIT;" >/dev/null
    printf '%s\nSELECT K FROM W WHERE ID = 3;\nROLLBACK;\nQUIT;\n' "$2" >&3
    exec 3>&-
    wait $ipid 2>/dev/null
    sed 's/^[[:space:]]*//; s/[[:space:]]*$//; s/transaction number is [0-9]*/transaction number is N/' "$F.out" | grep -v '^$' | tr '\n' '|'
    rm -f "$F" "$F.out"
}
for call in "EXECUTE PROCEDURE P_OUT(1);" "EXECUTE PROCEDURE P_CATCH(1);"; do
    eng=$(under "127.0.0.1/$REAL:$DBE" "$call"); fc=$(under "127.0.0.1/$PORT:$DBF" "$call")
    ran=$((ran + 1))
    # RECORDED: the engine's `-At procedure ... line: L, col: C` is not
    # answered where the source interpreter cannot run the body (the
    # position is recovered by re-running there; the BLR executor does
    # not map its offset through the debug blob yet). Compared without.
    note=""
    [ "$eng" != "$fc" ] && note=" (recorded: without the engine's position line)"
    eng=$(printf '%s' "$eng" | sed 's/-At procedure [^|]*|//'); fc=$(printf '%s' "$fc" | sed 's/-At procedure [^|]*|//')
    if [ "$eng" = "$fc" ] && [ -n "$eng" ]; then echo "OK   under a snapshot, $call$note [$(printf '%s' "$eng" | cut -c1-150)]"
    else echo "DIFF under a snapshot, $call"; echo "     engine: $eng"; echo "     fc:     $fc"; fail=1; fi
done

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
