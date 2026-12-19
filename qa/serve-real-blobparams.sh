#!/bin/bash
# BLOB parameters, results and outputs of a function, a procedure and a block,
# text and binary: passed as a blob and as text, read from a table, joined,
# used in expressions and stored. One script on both servers (a blob's id is
# not compared, its content is).
#
#   qa/serve-real-blobparams.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4860}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T=$(mktemp -d); fail=0; ran=0
mkdir -p "$D"; rm -f "$D"/fc-blobparams-?.fdb
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-blobparams-$PORT.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-blobparams-?.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
run() { # <port> <e|f>
    { echo "CREATE DATABASE '127.0.0.1/$1:$D/fc-blobparams-$2.fdb';"; cat "$T/in"; } \
        | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" 2>&1 | grep -vE '^$|^RDB[$]PROCEDURE_SOURCE +[0-9a-f]+:' | sed -E 's/ *$//; s/^([A-Z]+ +)[0-9a-f]+:[0-9a-f]+$/\1blob/' >"$T/$2"
    rm -f "$D/fc-blobparams-$2.fdb"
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
cell "1 functions and procedures" <<'E'
SET TERM ^; SET LIST ON^ SET BLOB ALL^
CREATE TABLE T (ID INTEGER, B BLOB SUB_TYPE TEXT, C BLOB)^ COMMIT^ INSERT INTO T VALUES (1, 'hello', 'bin')^ INSERT INTO T VALUES (2, NULL, NULL)^ COMMIT^
CREATE FUNCTION F1 (P BLOB SUB_TYPE TEXT) RETURNS INTEGER AS BEGIN RETURN CHAR_LENGTH(P); END^
CREATE FUNCTION F2 (P VARCHAR(20)) RETURNS BLOB SUB_TYPE TEXT AS BEGIN RETURN P || '!'; END^
CREATE FUNCTION F3 (P BLOB SUB_TYPE TEXT) RETURNS BLOB SUB_TYPE TEXT AS BEGIN RETURN P; END^
CREATE PROCEDURE P1 (P BLOB SUB_TYPE TEXT) RETURNS (N INTEGER, V VARCHAR(20)) AS BEGIN N = CHAR_LENGTH(P); V = SUBSTRING(P FROM 1 FOR 3); SUSPEND; END^
CREATE PROCEDURE P2 (P VARCHAR(20)) RETURNS (B BLOB SUB_TYPE TEXT) AS BEGIN B = P; SUSPEND; B = P || 'x'; SUSPEND; END^
CREATE PROCEDURE P3 RETURNS (ID INTEGER, B BLOB SUB_TYPE TEXT) AS BEGIN FOR SELECT ID, B FROM T INTO ID, B DO SUSPEND; END^
CREATE PROCEDURE P4 (P BLOB) AS BEGIN INSERT INTO T (ID, C) VALUES (9, :P); END^ COMMIT^
SELECT F1('hello') R FROM RDB$DATABASE^
SELECT F1(B) R FROM T^
SELECT F1(NULL) R FROM RDB$DATABASE^
SELECT F2('abc') R FROM RDB$DATABASE^
SELECT F3(B) R FROM T^
SELECT * FROM P1('hello')^
EXECUTE PROCEDURE P1('hello')^
SELECT T.ID, X.N, X.V FROM T, P1(T.B) X^
SELECT * FROM P2('abc')^
EXECUTE PROCEDURE P2('abc')^
SELECT * FROM P3^
EXECUTE PROCEDURE P4('zz')^
SELECT ID, C FROM T WHERE ID = 9^
E
cell "2 a block's BLOB variables and outputs" <<'E'
SET TERM ^; SET LIST ON^ SET BLOB ALL^
CREATE TABLE T (ID INTEGER, B BLOB SUB_TYPE TEXT, C BLOB)^ COMMIT^ INSERT INTO T VALUES (1, 'hello', 'bin')^ INSERT INTO T VALUES (2, NULL, NULL)^ COMMIT^
EXECUTE BLOCK RETURNS (B BLOB SUB_TYPE TEXT) AS BEGIN B = 'abc'; SUSPEND; B = B || 'x'; SUSPEND; END^
EXECUTE BLOCK RETURNS (ID INTEGER, B BLOB SUB_TYPE TEXT) AS BEGIN FOR SELECT ID, B FROM T INTO ID, B DO SUSPEND; END^
EXECUTE BLOCK RETURNS (N INTEGER) AS DECLARE B BLOB SUB_TYPE TEXT; BEGIN SELECT B FROM T WHERE ID = 1 INTO B; N = CHAR_LENGTH(B); SUSPEND; END^
EXECUTE BLOCK RETURNS (V VARCHAR(9)) AS DECLARE B BLOB SUB_TYPE TEXT; BEGIN SELECT B FROM T WHERE ID = 1 INTO B; V = SUBSTRING(B FROM 1 FOR 3); SUSPEND; V = B; SUSPEND; END^
EXECUTE BLOCK AS DECLARE B BLOB SUB_TYPE TEXT; BEGIN SELECT B FROM T WHERE ID = 1 INTO B; INSERT INTO T (ID, B) VALUES (3, :B); B = 'lit'; INSERT INTO T (ID, B) VALUES (4, :B); END^
SELECT ID, B FROM T ORDER BY ID^
E
cell "3 packages, conditions, NULL, nothing in it" <<'E'
SET TERM ^; SET LIST ON^ SET BLOB ALL^
CREATE TABLE T (ID INTEGER, B BLOB SUB_TYPE TEXT, C BLOB)^ COMMIT^ INSERT INTO T VALUES (1, 'hello', 'bin')^ INSERT INTO T VALUES (2, '', NULL)^ COMMIT^
CREATE PACKAGE K AS BEGIN FUNCTION F (P BLOB SUB_TYPE TEXT) RETURNS BLOB SUB_TYPE TEXT; PROCEDURE Q (P BLOB) RETURNS (B BLOB, N INTEGER); END^
CREATE PACKAGE BODY K AS BEGIN FUNCTION F (P BLOB SUB_TYPE TEXT) RETURNS BLOB SUB_TYPE TEXT AS BEGIN RETURN P || '?'; END PROCEDURE Q (P BLOB) RETURNS (B BLOB, N INTEGER) AS BEGIN B = P; N = OCTET_LENGTH(P); SUSPEND; END END^
CREATE FUNCTION G (P BLOB SUB_TYPE TEXT, Q INTEGER) RETURNS VARCHAR(30) AS BEGIN IF (P IS NULL) THEN RETURN 'null'; IF (P = 'hello') THEN RETURN 'is hello'; IF (P = '') THEN RETURN 'empty'; RETURN P || Q; END^
CREATE PROCEDURE W (P BLOB SUB_TYPE TEXT = 'dflt') RETURNS (B BLOB SUB_TYPE TEXT) AS BEGIN B = P; SUSPEND; B = NULL; SUSPEND; B = ''; SUSPEND; B = 12; SUSPEND; END^ COMMIT^
SELECT K.F('a') R FROM RDB$DATABASE^ SELECT K.F(B) R FROM T ORDER BY ID^
SELECT * FROM K.Q('xyz')^ SELECT * FROM K.Q(NULL)^
SELECT G(B, 1) R FROM T ORDER BY ID^ SELECT G(NULL, 1) R, G('q', 7) S, G(12, 3) U FROM RDB$DATABASE^
SELECT * FROM W^ SELECT * FROM W('given')^ SELECT COUNT(*) N FROM W^
SELECT T.ID, X.B FROM T, W(T.B) X^
EXECUTE BLOCK RETURNS (R VARCHAR(30), B BLOB SUB_TYPE TEXT) AS BEGIN B = K.F('z'); R = G(B, 2); SUSPEND; EXECUTE PROCEDURE W('p') RETURNING_VALUES B; R = B; SUSPEND; END^
E
echo "---- $ran cells"
[ "$fail" = 0 ] && echo "blobparams: all match" || echo "blobparams: DIFFERENCES"
exit $fail
