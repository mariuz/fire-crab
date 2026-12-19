#!/bin/bash
# SET AUTOTERM ON: isql sends the text up to each `;` with the
# PREPARE_REQUIRE_SEMICOLON flag and goes on reading while the answer is
# "Unexpected end of command" - so a server has to tell a PSQL body that is
# not finished from a statement that is wrong. One script on both servers.
#
#   qa/serve-real-autoterm.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4880}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T=$(mktemp -d); fail=0; ran=0
mkdir -p "$D"; rm -f "$D"/fc-autoterm-?.fdb
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-autoterm-$PORT.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-autoterm-?.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
run() { # <port> <e|f>
    { echo "CREATE DATABASE '127.0.0.1/$1:$D/fc-autoterm-$2.fdb';"; cat "$T/in"; } \
        | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" 2>&1 | grep -vE '^$|^RDB[$]PROCEDURE_SOURCE +[0-9a-f]+:' | sed 's/ *$//' >"$T/$2"
    rm -f "$D/fc-autoterm-$2.fdb"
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
cell "1 procedures" <<'E'
CREATE TABLE T (ID INTEGER);
SET AUTOTERM ON;
CREATE PROCEDURE P1 (A INTEGER) RETURNS (R INTEGER) AS
  DECLARE V INTEGER = 5;
  DECLARE W VARCHAR(10) = 'a;b';
BEGIN
  R = A + V; /* ; end; */
  SUSPEND;
  R = CASE WHEN A = 1 THEN 10 ELSE 20 END;
  SUSPEND;
END;
SELECT * FROM P1(1);
E
cell "2 a nested function, triggers, packages, blocks" <<'E'
CREATE TABLE T (ID INTEGER);
SET AUTOTERM ON;
CREATE OR ALTER PROCEDURE F1 (A INTEGER) RETURNS (R INTEGER) AS
  DECLARE FUNCTION G (B INTEGER) RETURNS INTEGER AS BEGIN RETURN B * 2; END
BEGIN
  R = G(A) + 1;
  SUSPEND;
END;
SELECT * FROM F1(3);
SET LIST ON;
SELECT RDB$PROCEDURE_SOURCE, HEX_ENCODE(CAST(RDB$PROCEDURE_BLR AS VARCHAR(2000) CHARACTER SET OCTETS)) B FROM RDB$PROCEDURES WHERE RDB$PROCEDURE_NAME = 'F1';
SET LIST OFF;
CREATE TRIGGER TR FOR T BEFORE INSERT AS BEGIN NEW.ID = NEW.ID + 1; END;
INSERT INTO T VALUES (1);
ALTER TRIGGER TR INACTIVE;
CREATE PACKAGE PK AS BEGIN PROCEDURE Q RETURNS (X INTEGER); FUNCTION H RETURNS INTEGER; END;
CREATE PACKAGE BODY PK AS BEGIN PROCEDURE Q RETURNS (X INTEGER) AS BEGIN X = 1; SUSPEND; END FUNCTION H RETURNS INTEGER AS BEGIN RETURN 2; END END;
SELECT * FROM PK.Q;
EXECUTE BLOCK RETURNS (N INTEGER) AS DECLARE I INTEGER; BEGIN FOR SELECT ID FROM T INTO I DO BEGIN N = I; SUSPEND; END END;
SELECT * FROM T;
E
cell "3 refusals, positions, the stored source" <<'E'
CREATE TABLE T (ID INTEGER);
SET AUTOTERM ON;
SELECT NOPE FROM T;
CREATE PROCEDURE R2 AS
DECLARE I INTEGER;
BEGIN
  I = 1 / 0;
END;
EXECUTE PROCEDURE R2;
SELECT RDB$PROCEDURE_SOURCE FROM RDB$PROCEDURES WHERE RDB$PROCEDURE_NAME = 'R2';
COMMIT;
SET TERM ^;
SELECT COUNT(*) FROM T^
E
echo "---- $ran cells"
[ "$fail" = 0 ] && echo "autoterm: all match" || echo "autoterm: DIFFERENCES"
exit $fail
