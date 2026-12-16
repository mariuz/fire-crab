#!/bin/bash
# A BLR BLOB READS AS TEXT: THE SUB_TYPE 2 -> 1 FILTER IS THE ENGINE'S
# BLR PRETTY PRINTER.
#
# isql's `SET BLOB ALL` opens a system sub_type blob (BLR is 2) with a
# bpb asking for TEXT, and the engine answers through filter_blr
# (filters.cpp): one read of the source blob, fb_print_blr (gds.cpp)
# over it, each printed line one segment of the filtered blob. isql
# prints them after TAB_AS_SPACES and a tab. This server had no such
# filter and answered `filter not found to convert type 2 to type 1`.
#
# Section 1 reads the BLR of objects the ENGINE compiled - the fixture is
# built there and copied - so the bytes are the same on both sides and
# any difference is the printer's. Section 2 compiles the same objects
# on each server; a difference there can be the compiler's (compare the
# stored bytes - read the fc-written file back through the engine: this
# server's CAST of a sub_type 2 blob to VARCHAR refuses).
#
#   qa/serve-real-blrprint.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4741}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/blrprint-eng-$PORT.fdb"; FC="$D/blrprint-fc-$PORT.fdb"
LOG="/tmp/blrprint-build-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
{ printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\n" "$REAL" "$ENG" "$U" "$P"
  cat <<'EOF'
CREATE EXCEPTION E_BAD 'bad value @1';
CREATE GENERATOR G1;
CREATE DOMAIN D_POS INTEGER DEFAULT 7 CHECK (VALUE > 0);
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, A INTEGER, B VARCHAR(10) DEFAULT 'hi',
  C COMPUTED BY (A * 2), N NUMERIC(9,2) DEFAULT 1.25, TS TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
  P D_POS);
INSERT INTO T (ID, A) VALUES (1, 10);
INSERT INTO T (ID, A) VALUES (2, 20);
ALTER TABLE T ADD CONSTRAINT CK_A CHECK (A >= 0 OR A IS NULL);
CREATE VIEW V (ID, AA) AS SELECT ID, A + 1 FROM T WHERE A > 5;
CREATE VIEW VJ AS SELECT X.ID, Y.A FROM T X LEFT JOIN T Y ON X.ID = Y.ID ORDER BY X.ID;
SET TERM ^;
CREATE PROCEDURE P_EMPTY AS BEGIN END^
CREATE PROCEDURE P_SUM (LIM INTEGER, TAG VARCHAR(5) = 'z') RETURNS (S BIGINT, MSG VARCHAR(20)) AS
  DECLARE VARIABLE X INTEGER;
BEGIN
  S = 0;
  FOR SELECT A FROM T WHERE A < :LIM ORDER BY A INTO :X DO
  BEGIN
    IF (X IS NULL) THEN EXCEPTION E_BAD;
    ELSE S = S + X;
  END
  MSG = TAG || 'done';
  WHILE (S > 100) DO S = S - 1;
  SUSPEND;
WHEN ANY DO
  BEGIN
    S = -1;
    EXCEPTION E_BAD USING ('x');
  END
END^
CREATE PROCEDURE P_ERR AS
BEGIN
  BEGIN
    UPDATE T SET A = A + 1 WHERE ID = 1;
    DELETE FROM T WHERE ID = 99;
  WHEN SQLCODE -803 DO EXIT;
  WHEN GDSCODE lock_conflict DO EXCEPTION;
  WHEN SQLSTATE '22012' DO EXCEPTION E_BAD 'div';
  END
  INSERT INTO T (ID, A) VALUES (GEN_ID(G1, 1), NULL);
END^
CREATE TRIGGER TBI FOR T BEFORE INSERT AS
BEGIN
  IF (NEW.A IS NULL) THEN NEW.A = 1;
  IF (NEW.ID IS NULL) THEN NEW.ID = NEXT VALUE FOR G1;
END^
CREATE TRIGGER TBU FOR T BEFORE UPDATE POSITION 3 AS
BEGIN
  IF (NEW.A <> OLD.A AND NEW.B STARTING WITH 'h') THEN NEW.B = UPPER(OLD.B) || CAST(NEW.A AS VARCHAR(10));
END^
CREATE FUNCTION F_DBL (X INTEGER) RETURNS INTEGER AS BEGIN RETURN X * 2; END^
CREATE FUNCTION F_CASE (X INTEGER) RETURNS VARCHAR(10) AS
BEGIN
  RETURN CASE WHEN X > 0 THEN 'pos' WHEN X < 0 THEN 'neg' ELSE COALESCE(NULL, 'zero') END;
END^
SET TERM ;^
COMMIT;
EOF
} | "$ISQL" -q -b > "$LOG" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "$LOG"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-blrprint-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "$LOG"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
# the printed lines are compared EXACTLY (indentation is the point);
# only the line naming the blob's id (`RDB$PROCEDURE_BLR  1a:1e2` under
# SET LIST) differs by where each server put the blob - it is dropped
run() { printf 'SET LIST ON;\nSET BLOB ALL;\nSELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[A-Z$_0-9]+ +[0-9a-f]+:[0-9a-f]+$' | grep -a -v -E '^$' | tr '\n' '|'; }
both() { # <label> <sql> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | sed 's/        \t//g' | cut -c1-90)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
TAB='	'

echo "--- 1 the engine's BLR, read through the filter"
both "1 an empty procedure" "SELECT RDB\$PROCEDURE_BLR FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'P_EMPTY';" \
    "${TAB}blr_version5,|        ${TAB}blr_begin,|        ${TAB}   blr_message, 1, 1,0,|"
both "1 params, a default, FOR SELECT, IF/ELSE, WHILE, a WHEN ANY handler" \
    "SELECT RDB\$PROCEDURE_BLR FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'P_SUM';" "blr_error_handler"
both "1 WHEN SQLCODE / GDSCODE / SQLSTATE, re-raise, UPDATE, DELETE, INSERT, GEN_ID" \
    "SELECT RDB\$PROCEDURE_BLR FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'P_ERR';" "blr_sql_state"
both "1 a parameter's default value (RDB\$PROCEDURE_PARAMETERS)" \
    "SELECT RDB\$DEFAULT_VALUE FROM RDB\$PROCEDURE_PARAMETERS WHERE RDB\$PROCEDURE_NAME = 'P_SUM' AND RDB\$PARAMETER_NAME = 'TAG';" "blr_literal"
both "1 RDB\$TRIGGER_BLR: IF, NEXT VALUE FOR" "SELECT RDB\$TRIGGER_BLR FROM RDB\$TRIGGERS WHERE RDB\$TRIGGER_NAME = 'TBI';" "blr_gen_id"
both "1 RDB\$TRIGGER_BLR: AND, STARTING, UPPER, ||, CAST" "SELECT RDB\$TRIGGER_BLR FROM RDB\$TRIGGERS WHERE RDB\$TRIGGER_NAME = 'TBU';" "blr_cast"
both "1 RDB\$COMPUTED_BLR" "SELECT F.RDB\$COMPUTED_BLR FROM RDB\$RELATION_FIELDS RF JOIN RDB\$FIELDS F ON F.RDB\$FIELD_NAME = RF.RDB\$FIELD_SOURCE WHERE RF.RDB\$RELATION_NAME = 'T' AND RF.RDB\$FIELD_NAME = 'C';" "blr_multiply"
both "1 RDB\$DEFAULT_VALUE: text, numeric, CURRENT_TIMESTAMP" "SELECT RF.RDB\$FIELD_NAME, RF.RDB\$DEFAULT_VALUE FROM RDB\$RELATION_FIELDS RF WHERE RF.RDB\$RELATION_NAME = 'T' AND RF.RDB\$DEFAULT_VALUE IS NOT NULL ORDER BY RF.RDB\$FIELD_POSITION;" "blr_current_timestamp"
both "1 a domain's DEFAULT and CHECK (RDB\$FIELDS)" "SELECT RDB\$DEFAULT_VALUE, RDB\$VALIDATION_BLR FROM RDB\$FIELDS WHERE RDB\$FIELD_NAME = 'D_POS';" "blr_gtr"
both "1 RDB\$VIEW_BLR: a filtered projection" "SELECT RDB\$VIEW_BLR FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'V';" "blr_rse"
both "1 RDB\$VIEW_BLR: a LEFT JOIN with ORDER BY" "SELECT RDB\$VIEW_BLR FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VJ';" "blr_join_type"
both "1 RDB\$FUNCTION_BLR: RETURN X * 2" "SELECT RDB\$FUNCTION_BLR FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME = 'F_DBL';" "blr_multiply"
both "1 RDB\$FUNCTION_BLR: CASE, COALESCE" "SELECT RDB\$FUNCTION_BLR FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME = 'F_CASE';" "blr_value_if"
both "1 a CHECK constraint's trigger BLR" "SELECT RDB\$TRIGGER_BLR FROM RDB\$TRIGGERS WHERE RDB\$TRIGGER_SOURCE STARTING WITH 'CHECK' ROWS 1;" "blr_version5"
both "1 several BLR blobs in one result" "SELECT RDB\$PROCEDURE_NAME, RDB\$PROCEDURE_BLR FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME IN ('P_EMPTY', 'P_SUM', 'P_ERR') ORDER BY 1;" "P_SUM"
echo "--- 2 compiled on each server (a difference may be the compiler's)"
both "2 a procedure compiled here" "SET TERM ^;
CREATE PROCEDURE Q_ONE (I INTEGER) RETURNS (O INTEGER) AS BEGIN O = I + 1; SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT RDB\$PROCEDURE_BLR FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'Q_ONE';
DROP PROCEDURE Q_ONE;
COMMIT;" "blr_add"
both "2 a COMPUTED BY and a DEFAULT compiled here" "CREATE TABLE TQ (A INTEGER, B INTEGER DEFAULT 5, C COMPUTED BY (A - 3));
COMMIT;
SELECT RF.RDB\$FIELD_NAME, RF.RDB\$DEFAULT_VALUE, F.RDB\$COMPUTED_BLR FROM RDB\$RELATION_FIELDS RF JOIN RDB\$FIELDS F ON F.RDB\$FIELD_NAME = RF.RDB\$FIELD_SOURCE WHERE RF.RDB\$RELATION_NAME = 'TQ' ORDER BY RF.RDB\$FIELD_POSITION;
DROP TABLE TQ;
COMMIT;" "blr_subtract"
both "2 FOR SELECT, IF/ELSE, a WHEN ANY handler, a parameter default, compiled here" "SET TERM ^;
CREATE PROCEDURE Q_TWO (LIM INTEGER, TAG VARCHAR(5) = 'z') RETURNS (S INTEGER) AS DECLARE X INTEGER;
BEGIN
  S = 0;
  FOR SELECT A FROM T WHERE A < :LIM ORDER BY A INTO :X DO IF (X IS NULL) THEN S = -1; ELSE S = S + X;
  SUSPEND;
WHEN ANY DO S = -2;
END^
SET TERM ;^
COMMIT;
SELECT RDB\$PROCEDURE_BLR FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'Q_TWO';
SELECT RDB\$DEFAULT_VALUE FROM RDB\$PROCEDURE_PARAMETERS WHERE RDB\$PROCEDURE_NAME = 'Q_TWO' AND RDB\$PARAMETER_NAME = 'TAG';
DROP PROCEDURE Q_TWO;
COMMIT;" "blr_error_handler"
both "2 a trigger, a view, a function compiled here" "SET TERM ^;
CREATE TRIGGER Q_TR FOR T BEFORE UPDATE AS BEGIN IF (NEW.A <> OLD.A) THEN NEW.B = UPPER(OLD.B); END^
CREATE FUNCTION Q_F (X INTEGER) RETURNS VARCHAR(10) AS BEGIN RETURN CASE WHEN X > 0 THEN 'pos' ELSE 'neg' END; END^
SET TERM ;^
CREATE VIEW Q_V AS SELECT X.ID, Y.A FROM T X LEFT JOIN T Y ON X.ID = Y.ID WHERE X.A > 1;
COMMIT;
SELECT RDB\$TRIGGER_BLR FROM RDB\$TRIGGERS WHERE RDB\$TRIGGER_NAME = 'Q_TR';
SELECT RDB\$FUNCTION_BLR FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME = 'Q_F';
SELECT RDB\$VIEW_BLR FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'Q_V';
DROP TRIGGER Q_TR;
DROP FUNCTION Q_F;
DROP VIEW Q_V;
COMMIT;" "blr_join_type"
echo "--- 3 the filter's edges"
both "3 a NULL BLR prints nothing" "SELECT RDB\$PROCEDURE_NAME, RDB\$DEBUG_INFO FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME = 'P_EMPTY' AND 1 = 0;" ""
both "3 SET BLOB 2 reads the BLR too" "SET BLOB 2;
SELECT RDB\$FUNCTION_BLR FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME = 'F_DBL';" "blr_eoc"
both "3 the default SET BLOB (1) reports the sub_type instead" "SET BLOB 1;
SELECT RDB\$FUNCTION_BLR FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME = 'F_DBL';" "subtype"
echo "blrprint: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
