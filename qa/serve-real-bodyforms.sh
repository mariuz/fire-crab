#!/bin/bash
# ROUTINE BODIES THE COMPILER TOOK NO FURTHER: `EXCEPTION .. USING` AND
# A FUNCTION CALL IN A CASE BRANCH.
#
# `EXCEPTION e USING (v1, ..)` is blr_abort with blr_exception_params:
# the name, a word count, the values (measured off RDB$PROCEDURE_BLR on
# 2182); the raise fills @1, @2 .. and a NULL is `*** null ***`. A
# searched CASE whose branch is a COALESCE, an UPPER or a concatenation
# is typed by the union column laws, as the engine's MAKE_desc_from_list
# does. This server refused both bodies (a bare 42000). Each routine is
# created on each side and its stored BLR compared byte for byte.
#
#   qa/serve-real-bodyforms.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4693}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/bodyforms-eng-$PORT.fdb"; FC="$D/bodyforms-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE EXCEPTION E1 'bad @1 and @2';
CREATE EXCEPTION E0 'plain';
CREATE TABLE T (ID INTEGER);
INSERT INTO T VALUES (1);
INSERT INTO T VALUES (2);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/bodyforms-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/bodyforms-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-bodyforms-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/bodyforms-build-$PORT.log"' EXIT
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
# ...with the engine's `-At procedure .. line: N, col: M` dropped: a body
# compiled here stores no RDB$DEBUG_INFO (a TODO of its own)
bothnoat() { # <label> <sql> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2" | sed -E 's/-At procedure [^|]*\|//g'); c=$(run "127.0.0.1/$PORT:$FC" "$2" | sed -E 's/-At procedure [^|]*\|//g')
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-90)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1 EXCEPTION .. USING: the stored BLR"
both "1 a plain raise, USING two literals, USING an expression and a variable, USING NULL" "SET TERM ^;
CREATE PROCEDURE P0 AS BEGIN EXCEPTION E0; END^
CREATE PROCEDURE P1 AS BEGIN EXCEPTION E1 USING (1, 'x'); END^
CREATE PROCEDURE P2 (A INTEGER) AS DECLARE S VARCHAR(10) = 'q'; BEGIN EXCEPTION E1 USING (A + 1, S); END^
CREATE PROCEDURE P3 AS BEGIN EXCEPTION E1 USING (NULL); END^
SET TERM ;^
COMMIT;
SELECT RDB\$PROCEDURE_NAME, CAST(RDB\$PROCEDURE_BLR AS VARCHAR(400) CHARACTER SET OCTETS) FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME STARTING WITH 'P' ORDER BY 1;" "P1 0502040101000700029B110002028007024531020015080001000000150F0000010078FFFFFF0E010201150700000019010000FFFF4C"
echo "--- 2 ...and what they raise"
bothnoat "2 the parameters fill @1 and @2; a NULL is *** null ***, a missing one stays @2" "EXECUTE PROCEDURE P1; EXECUTE PROCEDURE P2(4); EXECUTE PROCEDURE P3;" "-bad *** null *** and @2"
echo "--- 3 a function call in a searched CASE's branch"
both "3 ELSE COALESCE, THEN COALESCE, ELSE UPPER in functions; ELSE COALESCE in a procedure: the stored BLR" "SET TERM ^;
CREATE FUNCTION F1(A INTEGER) RETURNS VARCHAR(10) AS BEGIN RETURN CASE WHEN A > 0 THEN 'pos' ELSE COALESCE(NULL, 'neg') END; END^
CREATE FUNCTION F4(A INTEGER) RETURNS VARCHAR(10) AS BEGIN RETURN CASE WHEN A > 0 THEN COALESCE(NULL, 'pos') ELSE 'neg' END; END^
CREATE FUNCTION F5(A INTEGER) RETURNS VARCHAR(10) AS BEGIN RETURN CASE WHEN A > 0 THEN 'pos' ELSE UPPER('neg') END; END^
CREATE PROCEDURE PC(A INTEGER) RETURNS (R VARCHAR(10)) AS BEGIN R = CASE WHEN A > 0 THEN 'pos' ELSE COALESCE(NULL, 'neg') END; SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT RDB\$FUNCTION_NAME, CAST(RDB\$FUNCTION_BLR AS VARCHAR(400) CHARACTER SET OCTETS) FROM RDB\$FUNCTIONS WHERE RDB\$SYSTEM_FLAG = 0 ORDER BY 1;
SELECT CAST(RDB\$PROCEDURE_BLR AS VARCHAR(400) CHARACTER SET OCTETS) FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'PC';" "CA022D150F000003006E6567"
both "3 ...and what they answer" "SELECT F1(1), F1(-1), F4(1), F4(-1), F5(-1) FROM RDB\$DATABASE; SELECT * FROM PC(-1); SELECT * FROM PC(2);" "pos neg pos neg NEG"

echo "--- 4 a loop's label is its DEPTH: sibling loops share 1"
both "4 FOR then WHILE, WHILE then FOR, two FORs then a WHILE, nested WHILEs with a labelled LEAVE: the stored BLR" "SET TERM ^;
CREATE PROCEDURE L1 RETURNS (R INTEGER) AS DECLARE I INTEGER = 0; BEGIN FOR SELECT ID FROM T INTO :R DO SUSPEND; WHILE (I < 2) DO BEGIN I = I + 1; END END^
CREATE PROCEDURE L3 RETURNS (R INTEGER) AS DECLARE I INTEGER = 0; BEGIN WHILE (I < 2) DO BEGIN I = I + 1; END FOR SELECT ID FROM T INTO :R DO SUSPEND; END^
CREATE PROCEDURE L4 RETURNS (R INTEGER) AS DECLARE I INTEGER = 0; BEGIN FOR SELECT ID FROM T INTO :R DO SUSPEND; FOR SELECT ID FROM T INTO :R DO SUSPEND; WHILE (I < 2) DO I = I + 1; END^
CREATE PROCEDURE L6 RETURNS (R INTEGER) AS DECLARE I INTEGER = 0; DECLARE J INTEGER; BEGIN R = 0; OUTERL: WHILE (I < 3) DO BEGIN I = I + 1; J = 0; WHILE (J < 3) DO BEGIN J = J + 1; R = R + 1; IF (I = 2) THEN LEAVE OUTERL; END END WHILE (I < 5) DO I = I + 1; SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT RDB\$PROCEDURE_NAME, CAST(RDB\$PROCEDURE_BLR AS VARCHAR(600) CHARACTER SET OCTETS) FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME STARTING WITH 'L' ORDER BY 1;
SELECT * FROM L1; SELECT * FROM L3; SELECT * FROM L6;" "L1 05"

echo "--- 5 a branch naming a parameter or a local: typed by its declaration"
both "5 ELSE X, ELSE COALESCE(X, 0), a local, a VARCHAR, IIF: the stored BLR" "SET TERM ^;
CREATE FUNCTION FB (X INTEGER) RETURNS INTEGER AS BEGIN RETURN CASE WHEN X > 5 THEN 1 ELSE X END; END^
CREATE FUNCTION FC (X INTEGER) RETURNS INTEGER AS DECLARE Y INTEGER; BEGIN Y = X; RETURN CASE WHEN X > 5 THEN 1 ELSE COALESCE(Y, 0) END; END^
CREATE FUNCTION FD (X INTEGER) RETURNS INTEGER AS BEGIN RETURN CASE WHEN X > 5 THEN 1 ELSE COALESCE(X, 0) END; END^
CREATE FUNCTION FE (X VARCHAR(5)) RETURNS VARCHAR(5) AS BEGIN RETURN CASE WHEN X > 'a' THEN 'b' ELSE COALESCE(X, 'z') END; END^
CREATE FUNCTION FG (X INTEGER) RETURNS INTEGER AS BEGIN RETURN IIF(X > 5, 1, COALESCE(X, 0)); END^
CREATE PROCEDURE PD (X BIGINT) RETURNS (R BIGINT) AS BEGIN R = CASE WHEN X > 5 THEN 1 ELSE COALESCE(X, 0) END; SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT RDB\$FUNCTION_NAME, CAST(RDB\$FUNCTION_BLR AS VARCHAR(400) CHARACTER SET OCTETS) FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME IN ('FB', 'FC', 'FD', 'FE', 'FG') ORDER BY 1;
SELECT CAST(RDB\$PROCEDURE_BLR AS VARCHAR(400) CHARACTER SET OCTETS) FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'PD';" "FG 05"
both "5 ...and what they answer" "SELECT FB(3), FC(NULL), FD(NULL), FD(9), FE(NULL), FG(NULL) FROM RDB\$DATABASE; SELECT * FROM PD(NULL);"

echo "bodyforms: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
