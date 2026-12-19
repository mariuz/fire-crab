#!/bin/bash
# WHOSE DOMAIN A ROUTINE'S PARAMETER HAS: ALTER and DROP of a procedure, a
# function and a package (and a package's body over its header) take the
# domains made for their own parameters and no other - not the column's,
# which TYPE OF COLUMN is sourced by, and not one somebody named. One script
# on both servers.
#
#   qa/serve-real-paramdomain.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4890}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T=$(mktemp -d); fail=0; ran=0
mkdir -p "$D"; rm -f "$D"/fc-paramdomain-?.fdb
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-paramdomain-$PORT.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-paramdomain-?.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
run() { # <port> <e|f>
    { echo "CREATE DATABASE '127.0.0.1/$1:$D/fc-paramdomain-$2.fdb';"; cat "$T/in"; } \
        | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" 2>&1 | grep -vE '^$|^RDB[$]PROCEDURE_SOURCE +[0-9a-f]+:' | sed 's/ *$//' >"$T/$2"
    rm -f "$D/fc-paramdomain-$2.fdb"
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
cell "1 TYPE OF COLUMN, counted" <<'E'
SET TERM ^;
CREATE TABLE T (ID INTEGER, S VARCHAR(10))^ COMMIT^
CREATE PROCEDURE A (I TYPE OF COLUMN T.ID) RETURNS (O TYPE OF COLUMN T.S) AS BEGIN O = I; SUSPEND; END^
CREATE FUNCTION F (I TYPE OF COLUMN T.ID) RETURNS TYPE OF COLUMN T.S AS BEGIN RETURN I; END^ COMMIT^
SELECT COUNT(*) N1 FROM RDB$FIELDS WHERE RDB$FIELD_NAME STARTING WITH 'RDB$' AND RDB$SYSTEM_FLAG = 0^
ALTER PROCEDURE A (I INTEGER) AS BEGIN EXIT; END^ COMMIT^
SELECT COUNT(*) N2 FROM RDB$FIELDS WHERE RDB$FIELD_NAME STARTING WITH 'RDB$' AND RDB$SYSTEM_FLAG = 0^
DROP PROCEDURE A^ COMMIT^
SELECT COUNT(*) N3 FROM RDB$FIELDS WHERE RDB$FIELD_NAME STARTING WITH 'RDB$' AND RDB$SYSTEM_FLAG = 0^
DROP FUNCTION F^ COMMIT^
SELECT COUNT(*) N4 FROM RDB$FIELDS WHERE RDB$FIELD_NAME STARTING WITH 'RDB$' AND RDB$SYSTEM_FLAG = 0^
INSERT INTO T VALUES (1, 'a')^ SELECT * FROM T^
E
cell "2 named domains, packages" <<'E'
SET TERM ^;
CREATE DOMAIN DI AS INTEGER^ CREATE DOMAIN DS AS VARCHAR(5)^ CREATE TABLE T (ID INTEGER, S VARCHAR(10))^ COMMIT^
CREATE PROCEDURE A (I DI) RETURNS (O DS) AS BEGIN O = I; SUSPEND; END^
CREATE FUNCTION F (I DI) RETURNS TYPE OF DS AS BEGIN RETURN I; END^ COMMIT^
ALTER PROCEDURE A (I INTEGER, J TYPE OF COLUMN T.S) AS BEGIN EXIT; END^ COMMIT^ DROP PROCEDURE A^ COMMIT^ DROP FUNCTION F^ COMMIT^
SELECT TRIM(RDB$FIELD_NAME) D FROM RDB$FIELDS WHERE RDB$SYSTEM_FLAG = 0 ORDER BY 1^
CREATE PACKAGE P AS BEGIN PROCEDURE Q (I TYPE OF COLUMN T.ID, J DI, K INTEGER); END^ COMMIT^
ALTER PACKAGE P AS BEGIN FUNCTION Q (I TYPE OF COLUMN T.S) RETURNS DI; END^ COMMIT^
DROP PACKAGE P^ COMMIT^
SELECT TRIM(RDB$FIELD_NAME) D FROM RDB$FIELDS WHERE RDB$SYSTEM_FLAG = 0 ORDER BY 1^
INSERT INTO T VALUES (1, 'a')^ SELECT * FROM T^
E
echo "---- $ran cells"
[ "$fail" = 0 ] && echo "paramdomain: all match" || echo "paramdomain: DIFFERENCES"
exit $fail
