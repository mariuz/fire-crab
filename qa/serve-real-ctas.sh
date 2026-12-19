#!/bin/bash
# CREATE TABLE .. AS <query> [WITH [NO] DATA]: the columns' types, domains and
# NOT NULLs as the catalog holds them, the rows, what is refused and what a
# refusal leaves behind - and the file, opened by the engine afterwards.
#
#   qa/serve-real-ctas.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4878}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
DBE="$D/fc-ctas-e.fdb"; DBF="$D/fc-ctas-f.fdb"
T=$(mktemp -d); fail=0; ran=0
mkdir -p "$D"; rm -f "$DBE" "$DBF"
out=$("$ISQL" -q -b -user "$U" -pas "$P" 2>&1 <<EOF
CREATE DATABASE '127.0.0.1/$REAL:$DBE' USER '$U' PASSWORD '$P';
CREATE DOMAIN DN AS NUMERIC(9,2) DEFAULT 1 NOT NULL;
CREATE DOMAIN DV AS VARCHAR(10) CHARACTER SET UTF8;
CREATE DOMAIN "d l" AS INTEGER;
COMMIT;
CREATE TABLE S (ID INTEGER NOT NULL, N NUMERIC(10,2), V VARCHAR(10), D DN, W DV, B BLOB SUB_TYPE TEXT,
  CC COMPUTED BY (ID + 1), DF INTEGER DEFAULT 5, L "d l");
CREATE TABLE U (A VARCHAR(5) CHARACTER SET UTF8 COLLATE UNICODE_CI, B CHAR(3) CHARACTER SET WIN1252,
  T BLOB SUB_TYPE TEXT CHARACTER SET UTF8, BB BLOB, DC DECFLOAT(34), TZ TIMESTAMP WITH TIME ZONE, TI TIME,
  FL FLOAT, SM SMALLINT, DE DECIMAL(4,1), I8 INT128, BO BOOLEAN);
COMMIT;
INSERT INTO S (ID, N, V, D, W, B, L) VALUES (1, 1.5, 'a', 2, 'w', 'blob', 7);
INSERT INTO S (ID, N, V, D, W, B, L) VALUES (2, NULL, NULL, 3, NULL, NULL, NULL);
INSERT INTO U (A, B, SM, DE) VALUES ('aB', 'x', 3, 1.5);
CREATE VIEW VS AS SELECT ID, N, ID + 1 E FROM S;
CREATE VIEW Q AS SELECT TRIM(RF.RDB\$RELATION_NAME) R, RF.RDB\$FIELD_POSITION P, TRIM(RF.RDB\$FIELD_NAME) F,
  IIF(RF.RDB\$FIELD_SOURCE SIMILAR TO 'RDB\$[0-9]+ *', 'auto', TRIM(RF.RDB\$FIELD_SOURCE)) SRC, RF.RDB\$NULL_FLAG NN,
  F.RDB\$FIELD_TYPE T, F.RDB\$FIELD_SUB_TYPE ST, F.RDB\$FIELD_LENGTH L, F.RDB\$FIELD_SCALE SC,
  F.RDB\$FIELD_PRECISION PR, F.RDB\$CHARACTER_LENGTH CL, F.RDB\$CHARACTER_SET_ID CS, F.RDB\$COLLATION_ID CO,
  F.RDB\$SEGMENT_LENGTH SG, F.RDB\$NULL_FLAG FN, RF.RDB\$COLLATION_ID RCO, RF.RDB\$DEFAULT_SOURCE DS
  FROM RDB\$RELATION_FIELDS RF JOIN RDB\$FIELDS F ON F.RDB\$FIELD_NAME = RF.RDB\$FIELD_SOURCE;
COMMIT;
EOF
) || { echo "FAIL create: $out"; exit 1; }
cp "$DBE" "$DBF" && chmod 666 "$DBF"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-ctas-$PORT.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -rf "$T"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done

run() { # <db> <sql>
    printf 'SET TERM ^;\nSET LIST ON^\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 \
        | grep -vE '^$|^(After|At) line [0-9]+ in file' | sed 's/ *$//'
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
# the statement, its columns in the catalog, its rows
made() { cell "$1" "$3^ COMMIT^ SELECT * FROM Q WHERE R = '$2' ORDER BY P^ SELECT * FROM $2^"; }
made "1 every column of a table" C1 "CREATE TABLE C1 AS SELECT ID, N, V, D, W, CC, DF, L FROM S"
made "1 names of its own, no data" C2 "CREATE TABLE C2 (A, \"b c\") AS (SELECT ID, N FROM S) WITH NO DATA"
made "1 expressions" C3 "CREATE TABLE C3 AS SELECT 1 I, 1.25 N, 'abc' S, ID + 1 E, N * 2 M, V || 'x' VX, CAST(N AS DOUBLE PRECISION) DP, TRUE BO, CAST(1 AS DECFLOAT(16)) DF, NULL NU FROM S"
made "1 aggregates" C4 "CREATE TABLE C4 AS SELECT MAX(ID) MX, SUM(N) SN, AVG(N) AN, COUNT(*) CN, MIN(V) MV, MAX(D) MD FROM S"
made "1 an outer join frees a NOT NULL domain" C5 "CREATE TABLE C5 AS SELECT A.ID, B.D BD, B.W BW, B.ID BID FROM S A LEFT JOIN S B ON B.ID = A.ID + 1"
made "1 a UNION" C6 "CREATE TABLE C6 AS (SELECT ID FROM S UNION ALL SELECT ID + 10 FROM S) WITH DATA"
made "1 a WITH" C7 "CREATE TABLE C7 AS (WITH W AS (SELECT MAX(ID) M FROM S) SELECT S.ID, W.M FROM S, W)"
made "1 a derived table" C8 "CREATE TABLE C8 AS SELECT X.ID, X.D FROM (SELECT ID, D FROM S) X"
made "1 quoted names, ORDER BY, ROWS" C9 "CREATE TABLE C9 AS SELECT ID \"low\", V \"L 2\" FROM S ORDER BY ID DESC ROWS 1"
made "1 a view" C10 "CREATE TABLE C10 AS SELECT * FROM VS"
made "1 the other types" C11 "CREATE TABLE C11 AS SELECT A, B, DC, TZ, TI, FL, SM, DE, I8, BO FROM U"
made "1 GROUP BY" C12 "CREATE TABLE C12 AS SELECT V, COUNT(*) N FROM S GROUP BY V"
made "1 parentheses twice" C13 "CREATE TABLE C13 AS ((SELECT ID FROM S ORDER BY 1 DESC FETCH FIRST ROW ONLY))"
cell "1 a blob's text" "CREATE TABLE C14 AS SELECT ID, B FROM S^ COMMIT^ SELECT ID, CAST(B AS VARCHAR(20)) B FROM C14^"
cell "1 the constraints" "SELECT TRIM(RDB\$RELATION_NAME) R, TRIM(RDB\$CONSTRAINT_NAME) C, TRIM(RDB\$CONSTRAINT_TYPE) T FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$CONSTRAINT_NAME STARTING WITH 'INTEG_' ORDER BY 1, 2^"
cell "2 temporary tables" "SET AUTODDL OFF^
CREATE GLOBAL TEMPORARY TABLE G1 AS SELECT ID, V FROM S WITH DATA ON COMMIT PRESERVE ROWS^ SELECT * FROM G1^ COMMIT^ SELECT * FROM G1^
CREATE GLOBAL TEMPORARY TABLE G2 AS (SELECT ID FROM S) ON COMMIT DELETE ROWS^ SELECT * FROM G2^ COMMIT^ SELECT * FROM G2^
SELECT TRIM(RDB\$RELATION_NAME) R, RDB\$RELATION_TYPE T FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME STARTING WITH 'G' ORDER BY 1^"
cell "2 in one transaction, rolled back" "SET AUTODDL OFF^ CREATE TABLE R1 AS SELECT ID FROM S^ SELECT * FROM R1^ ROLLBACK^ SELECT COUNT(*) N FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'R1'^"
cell "2 IF NOT EXISTS, RECREATE" "CREATE TABLE IF NOT EXISTS C1 AS SELECT ID FROM S^ RECREATE TABLE C2 AS SELECT V FROM S^ COMMIT^ SELECT COUNT(*) N FROM C1^ SELECT * FROM C2^"
cell "2 EXECUTE STATEMENT" "EXECUTE BLOCK AS BEGIN EXECUTE STATEMENT 'CREATE TABLE ES (K) AS (SELECT ID FROM S) WITH DATA'; END^ COMMIT^ SELECT * FROM ES^"
cell "3 refused" "CREATE TABLE E1 AS SELECT ID + 1 FROM S^
CREATE TABLE E2 (A) AS SELECT ID, V FROM S^
CREATE TABLE E3 AS SELECT ID, ID FROM S^
CREATE TABLE E4 AS SELECT ID FROM NOPE^
CREATE TABLE C1 AS SELECT ID FROM S^
CREATE TABLE E6 AS SELECT 1 / (ID - 1) X FROM S^
CREATE TABLE E7 AS SELECT ID FROM S WHERE ID = ?^
RECREATE TABLE C1 AS SELECT ID, 1 / (ID - 1) X FROM S^
COMMIT^ SELECT COUNT(*) N FROM C1^
SELECT COUNT(*) N FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME STARTING WITH 'E' AND RDB\$RELATION_NAME <> 'ES'^"
# the file this server wrote, opened by the engine
kill $SRV; wait $SRV 2>/dev/null
ran=$((ran + 1))
ALL="SELECT * FROM Q WHERE R STARTING WITH 'C' ORDER BY R, P^ SELECT * FROM C1^ SELECT * FROM C5^ INSERT INTO C1 (N) VALUES (1)^"
run "127.0.0.1/$REAL:$DBE" "$ALL" >"$T/e"; run "127.0.0.1/$REAL:$DBF" "$ALL" >"$T/f"
if cmp -s "$T/e" "$T/f" && [ -s "$T/e" ]; then echo "OK   4 the file, opened by the engine"; else
    echo "DIFF 4 the file, opened by the engine"; diff "$T/e" "$T/f" | sed 's/^/     /' | head -24; fail=1; fi
rm -f "$DBE" "$DBF"
echo "---- $ran cells"
[ "$fail" = 0 ] && echo "ctas: all match" || echo "ctas: DIFFERENCES"
exit $fail
