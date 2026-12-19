#!/bin/bash
# THE SOURCE MAP: RDB$DEBUG_INFO of a procedure, function, trigger and
# packaged routine, byte for byte - and what it is for, the `At procedure ..
# line: L, col: C` of an error raised in a routine this server stored.
#
#   qa/serve-real-debuginfo.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4876}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
DBE="$D/fc-debuginfo-e.fdb"; DBF="$D/fc-debuginfo-f.fdb"
T=$(mktemp -d); fail=0; ran=0
mkdir -p "$D"; rm -f "$DBE" "$DBF"
out=$("$ISQL" -q -b -user "$U" -pas "$P" 2>&1 <<EOF
CREATE DATABASE '127.0.0.1/$REAL:$DBE' USER '$U' PASSWORD '$P';
CREATE TABLE T (ID INTEGER, X INTEGER);
COMMIT;
CREATE EXCEPTION E1 'x'; COMMIT;
EOF
) || { echo "FAIL create: $out"; exit 1; }
cp "$DBE" "$DBF" && chmod 666 "$DBF"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-debuginfo-$PORT.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -rf "$T"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done

run() { # <db> <sql>
    printf 'SET TERM ^;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 \
        | grep -vE '^[= ]*$|^(After|At) line [0-9]+ in file|^ *[0-9a-f]+:[0-9a-f]+ *$' | sed 's/ *$//'
}
cell() { # <label> <sql>
    run "127.0.0.1/$REAL:$DBE" "$2" >"$T/e" & local a=$!
    run "127.0.0.1/$PORT:$DBF" "$2" >"$T/f"; wait $a
    ran=$((ran + 1))
    if cmp -s "$T/e" "$T/f" && [ -s "$T/e" ]; then
        echo "OK   $1 ($(wc -l <"$T/e") lines)"
    else
        echo "DIFF $1"; diff "$T/e" "$T/f" | sed 's/^/     /' | head -24; fail=1
    fi
}
HEX() { echo "SELECT HEX_ENCODE(CAST(RDB\$DEBUG_INFO AS VARCHAR(4000) CHARACTER SET OCTETS)) D FROM RDB\$$1S WHERE RDB\$$1_NAME = '$2'^"; }
cell "1 D1" "CREATE PROCEDURE D1 (A INTEGER, B INTEGER) RETURNS (R INTEGER) AS
DECLARE V INTEGER = 5;
DECLARE VARIABLE W INTEGER;
DECLARE C CURSOR FOR (SELECT ID FROM T);
BEGIN
  V = 1;
  IF (A = 1) THEN R = 2; ELSE BEGIN R = 3; SUSPEND; END
  WHILE (V < 3) DO V = V + 1;
  L: FOR SELECT ID FROM T INTO R DO BEGIN IF (R = 1) THEN LEAVE L; END
  FOR SELECT ID FROM T AS CURSOR Q DO DELETE FROM T WHERE CURRENT OF Q;
  OPEN C; FETCH C INTO W; CLOSE C;
  SELECT MAX(ID) FROM T INTO W;
  INSERT INTO T VALUES (1, 2);
  FOR V = 1 TO 2 DO EXIT;
  WHEN ANY DO BEGIN EXCEPTION E1; END
END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE D1)"
cell "1 D2" "CREATE FUNCTION D2 (A INTEGER) RETURNS INTEGER AS
BEGIN
  BEGIN A = 2; WHEN ANY DO A = 3; END
  EXECUTE STATEMENT 'x' INTO A;
  RETURN A;
END^
COMMIT^ SET LIST ON^ $(HEX FUNCTION D2)"
cell "1 D3" "CREATE PROCEDURE D3 AS
DECLARE PROCEDURE SUB1 (Z INTEGER) AS BEGIN Z = 1; END
BEGIN
  EXECUTE PROCEDURE SUB1(1);
END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE D3)"
cell "1 D4" "CREATE TRIGGER D4 FOR T BEFORE INSERT AS DECLARE I INTEGER; BEGIN FOR I = 1 TO 2 DO NEW.X = I; END^
COMMIT^ SET LIST ON^ $(HEX TRIGGER D4)"
cell "1 D5" "CREATE FUNCTION D5 (A INTEGER) RETURNS INTEGER AS
DECLARE FUNCTION SF (Q INTEGER) RETURNS INTEGER AS
  DECLARE K INTEGER = 1;
BEGIN
  RETURN Q + K;
END
DECLARE Z INTEGER;
BEGIN
  IF (A = 1) THEN
    RETURN SF(1);
  SELECT ID FROM T WHERE ID = 1 INTO Z;
  UPDATE T SET X = 1 WHERE ID = 1 RETURNING X INTO Z;
  UPDATE OR INSERT INTO T (ID, X) VALUES (1, 2) MATCHING (ID);
  MERGE INTO T USING T S ON T.ID = S.ID WHEN MATCHED THEN UPDATE SET X = 1;
  DELETE FROM T WHERE ID = 9;
  IN AUTONOMOUS TRANSACTION DO DELETE FROM T;
  FOR EXECUTE STATEMENT 'SELECT 1 FROM T' INTO Z DO BEGIN END
  EXCEPTION E1;
  POST_EVENT 'x';
END^
COMMIT^ SET LIST ON^ $(HEX FUNCTION D5)"
cell "1 D6" "CREATE PROCEDURE D6 RETURNS (R INTEGER NOT NULL) AS
BEGIN
  INSERT INTO T (ID) VALUES (1) RETURNING ID INTO R;
  BEGIN
    INSERT INTO T (ID) VALUES (1);
    R = 1;
    WHEN SQLCODE -803 DO R = 2;
    WHEN GDSCODE lock_conflict DO BEGIN R = 3; END
  END
  BEGIN END
  SUSPEND;
END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE D6)"
cell "1 D7" "CREATE OR ALTER PROCEDURE D7 AS /* c */ BEGIN /* d */ DELETE FROM T; END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE D7)"
cell "1 D8" "CREATE PROCEDURE D8 AS BEGIN END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE D8)"
cell "1 a package body" "CREATE PACKAGE PK AS BEGIN PROCEDURE M1 (A INTEGER); FUNCTION M2 RETURNS INTEGER; END^
CREATE PACKAGE BODY PK AS
BEGIN
  PROCEDURE M1 (A INTEGER) AS
  BEGIN
    A = 1;
  END
  FUNCTION M2 RETURNS INTEGER AS BEGIN RETURN 1; END
END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE M1) $(HEX FUNCTION M2)"
cell "2 ALTER, over several lines" "ALTER PROCEDURE D8
AS
  DECLARE I INTEGER;
BEGIN
  I = 1; I = 2;
END^
COMMIT^ SET LIST ON^ $(HEX PROCEDURE D8)"
cell "2 an INSERT without its column list" "CREATE PROCEDURE D9 AS BEGIN INSERT INTO T VALUES (1, 2); DELETE FROM T; END^ COMMIT^ SET LIST ON^ $(HEX PROCEDURE D9)"
cell "3 an error's place" "CREATE PROCEDURE R1 (B INTEGER) RETURNS (I INTEGER) AS BEGIN I = 1; I = I / B; SUSPEND; END^
CREATE OR ALTER PROCEDURE R2
AS
  DECLARE I INTEGER;
BEGIN
  I = 0;
  -- a comment
  WHILE (I < 3) DO
    I = 1 / I;
END^
CREATE FUNCTION R3 (B INTEGER) RETURNS INTEGER AS
BEGIN
  RETURN 1 / B;
END^
CREATE PROCEDURE R4 AS DECLARE I INTEGER; BEGIN EXECUTE PROCEDURE R1(0) RETURNING_VALUES I; END^
CREATE PROCEDURE R5 (B INTEGER) RETURNS (I INTEGER) AS BEGIN FOR I = 1 TO 3 BY B DO SUSPEND; END^
COMMIT^
SELECT * FROM R1(0)^ EXECUTE PROCEDURE R1(0)^ EXECUTE PROCEDURE R2^ SELECT R3(0) FROM RDB\$DATABASE^ EXECUTE PROCEDURE R4^ SELECT * FROM R5(0)^"
cell "3 ...and a trigger's" "DROP TRIGGER D4^ COMMIT^ CREATE TRIGGER R6 FOR T BEFORE INSERT AS
DECLARE I INTEGER;
BEGIN
  FOR I = 1 TO 2 DO
    NEW.X = 1 / (I - I);
END^ COMMIT^ INSERT INTO T VALUES (1, 2)^"

# 4: the file this server wrote, opened by the engine - and the one its gbak
# makes of it, through a backup by each server
same() { # <label> <database> <expected file>
    run "127.0.0.1/$REAL:$2" "$ERR" >"$T/g"; ran=$((ran + 1))
    if cmp -s "$3" "$T/g" && grep -q 'line: 8, col: 5' "$T/g"; then echo "OK   $1 ($(wc -l <"$T/g") lines)"
    else echo "DIFF $1"; diff "$3" "$T/g" | sed 's/^/     /' | head -24; fail=1; fi
}
ERR="SELECT * FROM R1(0)^ EXECUTE PROCEDURE R2^ SELECT R3(0) FROM RDB\$DATABASE^ EXECUTE PROCEDURE R4^ SET LIST ON^ $(HEX PROCEDURE R2) $(HEX FUNCTION R3)"
run "127.0.0.1/$REAL:$DBE" "$ERR" >"$T/w"
GBAK="${GBAK:-gbak}"; FBK="$D/fc-debuginfo.fbk"; DBR="$D/fc-debuginfo-r.fdb"
# (through the service manager: this server does not serve gbak's own requests)
for by in $PORT $REAL; do
    rm -f "$FBK" "$DBR"
    out=$("$GBAK" -b -se "127.0.0.1/$by:service_mgr" -user "$U" -pas "$P" "$DBF" "$FBK" 2>&1 && "$GBAK" -c -se "127.0.0.1/$PORT:service_mgr" -user "$U" -pas "$P" "$FBK" "$DBR" 2>&1) || echo "     gbak: $out"
    chmod 666 "$DBR"
    same "4 backed up by $([ "$by" = "$PORT" ] && echo this server || echo the engine), restored by this server" "$DBR" "$T/w"
done
kill $SRV; wait $SRV 2>/dev/null
same "4 the file itself, opened by the engine" "$DBF" "$T/w"
rm -f "$FBK" "$DBR"

rm -f "$DBE" "$DBF"
echo "---- $ran cells"
[ "$fail" = 0 ] && echo "debuginfo: all match" || echo "debuginfo: DIFFERENCES"
exit $fail
