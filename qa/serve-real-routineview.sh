#!/bin/bash
# WHAT A STORED ROUTINE THAT ONLY READS SEES: the rows its own transaction
# has inserted, changed and deleted and not committed, and - in a snapshot
# transaction - none that another connection committed since it began. The
# same for EXECUTE PROCEDURE, SELECT FROM, a function and a block. One
# script on both servers.
#
#   qa/serve-real-routineview.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4886}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T=$(mktemp -d); fail=0; ran=0
mkdir -p "$D"; rm -f "$D"/fc-routineview-?.fdb
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-routineview-$PORT.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-routineview-?.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
run() { # <port> <e|f>
    { echo "CREATE DATABASE '127.0.0.1/$1:$D/fc-routineview-$2.fdb';"; cat "$T/in"; } \
        | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" 2>&1 | grep -vE '^$|^RDB[$]PROCEDURE_SOURCE +[0-9a-f]+:' | sed 's/ *$//' >"$T/$2"
    rm -f "$D/fc-routineview-$2.fdb"
}
cell() { # <label>, the script on stdin
    cat >"$T/in"
    run "$REAL" e & local a=$!
    run "$PORT" f; wait $a
    ran=$((ran + 1))
    if cmp -s "$T/e" "$T/f" && [ -s "$T/e" ]; then
        echo "OK   $1 ($(wc -l <"$T/e") lines)"
    else
        echo "DIFF $1"; diff "$T/e" "$T/f" | sed 's/^/     /' | head -24; fail=1
    fi
}
HEAD="SET TERM ^;
CREATE TABLE T (ID INTEGER, S VARCHAR(5))^ COMMIT^
CREATE PROCEDURE R1 RETURNS (N INTEGER) AS BEGIN FOR SELECT ID FROM T ORDER BY ID INTO N DO SUSPEND; END^
CREATE PROCEDURE R2 RETURNS (N INTEGER) AS BEGIN SELECT COUNT(*) FROM T INTO N; SUSPEND; END^
CREATE PROCEDURE R3 RETURNS (N INTEGER) AS BEGIN SELECT SUM(ID) FROM T INTO N; END^
CREATE FUNCTION FN RETURNS INTEGER AS DECLARE N INTEGER; BEGIN SELECT COUNT(*) FROM T INTO N; RETURN N; END^
CREATE PROCEDURE R5 RETURNS (N INTEGER) AS
  DECLARE FUNCTION C RETURNS INTEGER AS DECLARE N INTEGER; BEGIN SELECT COUNT(*) FROM T INTO N; RETURN N; END
BEGIN N = C(); SUSPEND; END^
COMMIT^"
READ="SELECT * FROM R1^ SELECT * FROM R2^ EXECUTE PROCEDURE R2^ EXECUTE PROCEDURE R3^ SELECT FN() FROM RDB\$DATABASE^ SELECT * FROM R5^
EXECUTE BLOCK RETURNS (N INTEGER) AS DECLARE FUNCTION C RETURNS INTEGER AS DECLARE N INTEGER; BEGIN SELECT COUNT(*) FROM T INTO N; RETURN N; END BEGIN N = C(); SUSPEND; END^"
cell "1 its own changes, not committed" <<E
$HEAD
INSERT INTO T VALUES (5, 'a')^ $READ
COMMIT^ $READ
UPDATE T SET ID = 6^ $READ
DELETE FROM T^ $READ
ROLLBACK^ $READ
E
cell "2 under a savepoint" <<E
$HEAD
INSERT INTO T VALUES (1, 'a')^ SAVEPOINT A^ INSERT INTO T VALUES (2, 'b')^ $READ
ROLLBACK TO A^ $READ
E
cell "3 a snapshot and another connection's commit" <<E
$HEAD
INSERT INTO T VALUES (1, 'a')^ COMMIT^
SET TRANSACTION ISOLATION LEVEL SNAPSHOT^
SELECT COUNT(*) FROM T^
EXECUTE BLOCK AS BEGIN IN AUTONOMOUS TRANSACTION DO INSERT INTO T VALUES (7, 'z'); END^
$READ
COMMIT^ $READ
SET TRANSACTION ISOLATION LEVEL READ COMMITTED^
EXECUTE BLOCK AS BEGIN IN AUTONOMOUS TRANSACTION DO INSERT INTO T VALUES (8, 'y'); END^
$READ
E
cell "4 an autonomous block's rows, in the next statement" <<E
$HEAD
SET TRANSACTION READ COMMITTED NO RECORD_VERSION^
EXECUTE BLOCK AS BEGIN IN AUTONOMOUS TRANSACTION DO INSERT INTO T VALUES (8, 'x'); END^
SELECT COUNT(*) FROM T^ SELECT * FROM R2^ COMMIT^
SET TRANSACTION READ COMMITTED READ CONSISTENCY^
EXECUTE BLOCK RETURNS (K INTEGER) AS BEGIN IN AUTONOMOUS TRANSACTION DO INSERT INTO T VALUES (9, 'x'); SELECT COUNT(*) FROM T INTO K; SUSPEND; END^
SELECT COUNT(*) FROM T^ SELECT * FROM R2^ COMMIT^
SET TRANSACTION ISOLATION LEVEL SNAPSHOT^
EXECUTE BLOCK AS BEGIN IN AUTONOMOUS TRANSACTION DO INSERT INTO T VALUES (10, 'x'); END^
SELECT COUNT(*) FROM T^ SELECT * FROM R2^
E
echo "---- $ran cells"
[ "$fail" = 0 ] && echo "routineview: all match" || echo "routineview: DIFFERENCES"
exit $fail
