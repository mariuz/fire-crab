#!/bin/bash
# A BLOB COLUMN DECLARED WITH A COLLATE: kept in the catalog and in the record
# format, and deciding comparisons, patterns, groups and joins over the column,
# its domain, a view and a derived table. Then GROUP BY over any blob: sorted by
# the blob's id, neighbours of equal content one group. The same script on both
# servers, and at the end each reads the other's file.
#
#   qa/serve-real-blobcollate.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4867}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
E="$D/fc-blobcollate-e.fdb"; F="$D/fc-blobcollate-f.fdb"; T="$D/fc-blobcollate-$PORT"
LOG="/tmp/fc-serve-blobcollate-$PORT.log"
mkdir -p "$D"; fail=0; ran=0
rm -f "$E" "$F"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$E" "$F" "$D"/fc-blobcollate-r[ef].fdb "$T".*' EXIT
i=0; until (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; do i=$((i + 1)); [ $i -lt 50 ] || { echo "FAIL fcwire is not listening on $PORT"; exit 1; }; sleep 0.1; done
check() { ran=$((ran + 1)); if [ "$2" = "$3" ]; then echo "OK   $1"; else
    echo "DIFF $1"; echo "     got:  [$2]"; echo "     want: [$3]"; fail=1; fi; }
norm() { grep -v '^ *$' | sed -E 's/[[:space:]]+/ /g; s/^ //; s/ $//' | tr '\n' '|'; }
on() { timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1; }
# the same script on both servers, each on its own copy
both() { # <what> <script>
    local e f
    e=$(printf 'SET TERM ^;\n%s\n' "$2" | on "$REAL" "$E" | norm)
    f=$(printf 'SET TERM ^;\n%s\n' "$2" | on "$PORT" "$F" | norm)
    check "$1" "$f" "$e"
}
for x in "$REAL:$E" "$PORT:$F"; do
    "$ISQL" -q -b -user "$U" -pas "$P" >/dev/null 2>&1 <<EOF || { echo "FAIL scratch database $x"; exit 1; }
CREATE DATABASE '127.0.0.1/$x' PAGE_SIZE 8192;
COMMIT;
EOF
done
# every case starts from this table, and drops what it made
Y="CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI, B BLOB SUB_TYPE TEXT CHARACTER SET UTF8)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab','Ab')^ INSERT INTO Y VALUES (2,'aB','aB')^ INSERT INTO Y VALUES (3,'c','c')^ COMMIT^ "
Z="COMMIT^ DROP TABLE Y^ COMMIT^"
# refused here, answered there: never a wrong answer
refused() { # <what> <statement>
    local f; f=$(printf 'SET TERM ^;\n%s\n' "$Y SET LIST ON^ $2 $Z" | on "$PORT" "$F" | norm)
    ran=$((ran + 1)); case "$f" in "Statement failed, SQLSTATE = 42000|Dynamic SQL Error|") echo "OK   $1 (refused)";; *) echo "DIFF $1: [$f]"; fail=1;; esac
}
both "equal" "$Y SET LIST ON^ SELECT ID FROM Y WHERE A='ab'^ $Z"
both "... a blob without one: the bytes" "$Y SET LIST ON^ SELECT ID FROM Y WHERE B='ab'^ $Z"
both "LIKE" "$Y SET LIST ON^ SELECT ID FROM Y WHERE A LIKE 'AB%'^ $Z"
both "CONTAINING, STARTING WITH" "$Y SET LIST ON^ SELECT ID FROM Y WHERE A CONTAINING 'B'^ SELECT ID FROM Y WHERE A STARTING WITH 'AB'^ $Z"
both "ORDER BY: the ids" "$Y SET LIST ON^ SELECT ID FROM Y ORDER BY A, ID DESC^ $Z"
both "a join on it" "$Y SET LIST ON^ SELECT COUNT(*) FROM Y Y1 JOIN Y Y2 ON Y1.A=Y2.A^ $Z"
both "IN, BETWEEN, greater" "$Y SET LIST ON^ SELECT ID FROM Y WHERE A IN ('AB','C')^ SELECT ID FROM Y WHERE A BETWEEN 'ab' AND 'B'^ SELECT ID FROM Y WHERE A > 'ab'^ $Z"
both "UPDATE by it" "$Y SET LIST ON^ UPDATE Y SET ID=9 WHERE A='AB'^ SELECT ID FROM Y^ SELECT MIN(ID) FROM Y WHERE A<>'AB'^ $Z"
both "what the catalog says, and SHOW TABLE" "$Y SET LIST ON^ SELECT RDB\$FIELD_NAME F, RDB\$COLLATION_ID C FROM RDB\$RELATION_FIELDS WHERE RDB\$RELATION_NAME='Y'^ SELECT F.RDB\$COLLATION_ID C, F.RDB\$CHARACTER_SET_ID S, F.RDB\$FIELD_SUB_TYPE T FROM RDB\$FIELDS F JOIN RDB\$RELATION_FIELDS R ON R.RDB\$FIELD_SOURCE=F.RDB\$FIELD_NAME WHERE R.RDB\$RELATION_NAME='Y' ORDER BY R.RDB\$FIELD_POSITION^ SHOW TABLE Y^ $Z"
both "CASE, a CAST, UPPER" "$Y SET LIST ON^ SELECT CASE WHEN A='ab' THEN 1 ELSE 0 END Q FROM Y^ SELECT ID FROM Y WHERE CAST(A AS VARCHAR(10))='ab'^ SELECT ID FROM Y WHERE UPPER(A)='AB'^ $Z"
both "under a function, concatenated" "$Y SET LIST ON^ SELECT ID FROM Y WHERE UPPER(A)='ab'^ SELECT ID FROM Y WHERE A||'x'='ABX'^ SELECT ID FROM Y WHERE TRIM(A)='AB'^ SELECT ID FROM Y WHERE COALESCE(A,'q')='AB'^ $Z"
both "against a blob without one, both ways" "$Y SET LIST ON^ SELECT ID FROM Y WHERE A=B^ SELECT ID FROM Y WHERE B=A^ $Z"
both "through a view" "$Y SET LIST ON^ CREATE VIEW V AS SELECT ID I, A AA FROM Y^ COMMIT^ SELECT I FROM V WHERE AA='AB'^ SELECT COUNT(*) FROM V GROUP BY AA^ SELECT RDB\$COLLATION_ID C FROM RDB\$RELATION_FIELDS WHERE RDB\$RELATION_NAME='V' ORDER BY RDB\$FIELD_POSITION^ DROP VIEW V^ $Z"
both "through a derived table, a UNION ALL" "$Y SET LIST ON^ SELECT COUNT(*) FROM (SELECT A FROM Y) D WHERE D.A='AB'^ SELECT COUNT(*) FROM (SELECT A FROM Y UNION ALL SELECT A FROM Y) D WHERE D.A='AB'^ $Z"
both "inside EXECUTE BLOCK" "$Y SET LIST ON^ EXECUTE BLOCK RETURNS (R INT) AS DECLARE X BLOB SUB_TYPE TEXT CHARACTER SET UTF8; BEGIN SELECT COUNT(*) FROM Y WHERE A='AB' INTO R; SUSPEND; SELECT A FROM Y WHERE ID=1 INTO X; IF (X='AB') THEN R=7; SUSPEND; END^ $Z"
both "a domain's, and ALTER TABLE ADD" "$Y SET LIST ON^ CREATE DOMAIN DB BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI_AI^ COMMIT^ ALTER TABLE Y ADD D DB^ ALTER TABLE Y ADD E BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI^ COMMIT^ UPDATE Y SET D='é', E='Q'^ COMMIT^ SELECT COUNT(*) FROM Y WHERE D='E'^ SELECT COUNT(*) FROM Y WHERE E='q'^ SELECT COUNT(*) FROM Y WHERE A='AB'^ $Z"
both "a written COLLATE wins" "$Y SET LIST ON^ SELECT ID FROM Y WHERE A COLLATE UCS_BASIC='Ab'^ SELECT ID FROM Y WHERE B COLLATE UNICODE_CI='AB'^ SELECT ID FROM Y WHERE CAST(A AS VARCHAR(9))='ab'^ $Z"
both "GROUP BY a blob: neighbours" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8)^ COMMIT^ INSERT INTO Y VALUES (1,'a')^ INSERT INTO Y VALUES (2,'a')^ INSERT INTO Y VALUES (3,'b')^ COMMIT^ SELECT COUNT(*) C, MIN(ID) I, MAX(ID) X FROM Y GROUP BY A^ SELECT COUNT(*) N FROM (SELECT DISTINCT A FROM Y) D^ SELECT COUNT(*) N FROM (SELECT A FROM Y UNION SELECT A FROM Y) D^ $Z"
both "... not neighbours" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8)^ COMMIT^ INSERT INTO Y VALUES (1,'a')^ INSERT INTO Y VALUES (2,'b')^ INSERT INTO Y VALUES (3,'a')^ COMMIT^ SELECT COUNT(*) C, MIN(ID) I, MAX(ID) X FROM Y GROUP BY A^ SELECT COUNT(*) N FROM (SELECT DISTINCT A FROM Y) D^ SELECT COUNT(*) N FROM (SELECT A FROM Y UNION SELECT A FROM Y) D^ $Z"
both "... under the collation" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'a')^ INSERT INTO Y VALUES (2,'A')^ INSERT INTO Y VALUES (3,'b')^ COMMIT^ SELECT COUNT(*) C, MIN(ID) I, MAX(ID) X FROM Y GROUP BY A^ SELECT COUNT(*) N FROM (SELECT DISTINCT A FROM Y) D^ SELECT COUNT(*) N FROM (SELECT A FROM Y UNION SELECT A FROM Y) D^ $Z"
both "... not neighbours under it" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'a')^ INSERT INTO Y VALUES (2,'b')^ INSERT INTO Y VALUES (3,'A')^ COMMIT^ SELECT COUNT(*) C, MIN(ID) I, MAX(ID) X FROM Y GROUP BY A^ SELECT COUNT(*) N FROM (SELECT DISTINCT A FROM Y) D^ SELECT COUNT(*) N FROM (SELECT A FROM Y UNION SELECT A FROM Y) D^ $Z"
both "... five rows, three groups" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'b')^ INSERT INTO Y VALUES (2,'A')^ INSERT INTO Y VALUES (3,'a')^ INSERT INTO Y VALUES (4,'B')^ INSERT INTO Y VALUES (5,'b')^ COMMIT^ SELECT COUNT(*) C, MIN(ID) I, MAX(ID) X FROM Y GROUP BY A^ SELECT COUNT(*) N FROM (SELECT DISTINCT A FROM Y) D^ SELECT COUNT(*) N FROM (SELECT A FROM Y UNION SELECT A FROM Y) D^ $Z"
both "RANK and PARTITION BY" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'a')^ INSERT INTO Y VALUES (2,'A')^ INSERT INTO Y VALUES (3,'b')^ COMMIT^ SELECT ID FROM Y ORDER BY A^ SELECT ID FROM Y ORDER BY A DESC^ SELECT ID, RANK() OVER (ORDER BY A) R, COUNT(*) OVER (PARTITION BY A) P FROM Y^ $Z"
both "three thousand rows: ids in number order" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y SELECT I, IIF(MOD(I/3,2)=0,'q','Q') || (I/6) FROM GENERATE_SERIES(1,3000) AS S(I)^ COMMIT^ SELECT COUNT(*) N, SUM(C) T, SUM(M*C) W FROM (SELECT COUNT(*) C, MIN(ID) M FROM Y GROUP BY A) D^ SELECT FIRST 15 ID FROM Y ORDER BY A^ $Z"
both "in a procedure's SELECT, a FOR loop, a function" "$Y SET LIST ON^ CREATE PROCEDURE SP RETURNS (N INT) AS BEGIN SELECT COUNT(*) FROM Y WHERE A = 'AB' INTO N; SUSPEND; FOR SELECT ID FROM Y WHERE A LIKE 'AB%' INTO N DO SUSPEND; END^ CREATE FUNCTION FN RETURNS INT AS BEGIN RETURN (SELECT COUNT(*) FROM Y WHERE A = 'aB'); END^ COMMIT^ SELECT N FROM SP^ SELECT FN() F FROM RDB\$DATABASE^ COMMIT^ DROP PROCEDURE SP^ DROP FUNCTION FN^ $Z"
both "in a procedure's UPDATE and DELETE" "$Y SET LIST ON^ CREATE PROCEDURE SP AS BEGIN UPDATE Y SET ID = ID + 10 WHERE A = 'AB'; DELETE FROM Y WHERE A = 'C'; END^ COMMIT^ EXECUTE PROCEDURE SP^ SELECT ID FROM Y^ COMMIT^ DROP PROCEDURE SP^ $Z"
both "a cursor's record, a collated blob: FOR .. AS CURSOR" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab')^ INSERT INTO Y VALUES (2,'aB')^ INSERT INTO Y VALUES (3,'c')^ COMMIT^ EXECUTE BLOCK RETURNS (R INT) AS BEGIN FOR SELECT A, ID FROM Y AS CURSOR C DO BEGIN R = 0; IF (C.A = 'AB') THEN R = C.ID; SUSPEND; END END^ COMMIT^ DROP TABLE Y^ COMMIT^"
both "a cursor's record, a collated blob: a declared cursor" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab')^ INSERT INTO Y VALUES (2,'aB')^ INSERT INTO Y VALUES (3,'c')^ COMMIT^ EXECUTE BLOCK RETURNS (R INT) AS DECLARE C CURSOR FOR (SELECT A, ID FROM Y); BEGIN OPEN C; FETCH C; R = 0; IF (C.A = 'AB') THEN R = C.ID; SUSPEND; CLOSE C; END^ COMMIT^ DROP TABLE Y^ COMMIT^"
both "a cursor's record, a collated blob: every comparison, from either side" "SET LIST ON^ CREATE TABLE Y (ID INT, A BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab')^ INSERT INTO Y VALUES (2,'aB')^ INSERT INTO Y VALUES (3,'c')^ COMMIT^ EXECUTE BLOCK RETURNS (R INT) AS BEGIN FOR SELECT A, ID, A B FROM Y AS CURSOR C DO BEGIN R = 0; IF ('AB' = C.A) THEN R = 1; IF (C.A <> 'ab') THEN R = R + 10; IF (C.A > 'AB') THEN R = R + 100; IF (C.A = C.B) THEN R = R + 1000; IF (C.A = 'b') THEN R = 9; SUSPEND; END END^ COMMIT^ DROP TABLE Y^ COMMIT^"
both "a cursor's record, a collated VARCHAR: FOR .. AS CURSOR" "SET LIST ON^ CREATE TABLE Y (ID INT, A VARCHAR(9) CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab')^ INSERT INTO Y VALUES (2,'aB')^ INSERT INTO Y VALUES (3,'c')^ COMMIT^ EXECUTE BLOCK RETURNS (R INT) AS BEGIN FOR SELECT A, ID FROM Y AS CURSOR C DO BEGIN R = 0; IF (C.A = 'AB') THEN R = C.ID; SUSPEND; END END^ COMMIT^ DROP TABLE Y^ COMMIT^"
both "a cursor's record, a collated VARCHAR: a declared cursor" "SET LIST ON^ CREATE TABLE Y (ID INT, A VARCHAR(9) CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab')^ INSERT INTO Y VALUES (2,'aB')^ INSERT INTO Y VALUES (3,'c')^ COMMIT^ EXECUTE BLOCK RETURNS (R INT) AS DECLARE C CURSOR FOR (SELECT A, ID FROM Y); BEGIN OPEN C; FETCH C; R = 0; IF (C.A = 'AB') THEN R = C.ID; SUSPEND; CLOSE C; END^ COMMIT^ DROP TABLE Y^ COMMIT^"
both "a cursor's record, a collated VARCHAR: every comparison, from either side" "SET LIST ON^ CREATE TABLE Y (ID INT, A VARCHAR(9) CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO Y VALUES (1,'Ab')^ INSERT INTO Y VALUES (2,'aB')^ INSERT INTO Y VALUES (3,'c')^ COMMIT^ EXECUTE BLOCK RETURNS (R INT) AS BEGIN FOR SELECT A, ID, A B FROM Y AS CURSOR C DO BEGIN R = 0; IF ('AB' = C.A) THEN R = 1; IF (C.A <> 'ab') THEN R = R + 10; IF (C.A > 'AB') THEN R = R + 100; IF (C.A = C.B) THEN R = R + 1000; IF (C.A = 'b') THEN R = 9; SUSPEND; END END^ COMMIT^ DROP TABLE Y^ COMMIT^"
TP="CREATE TABLE P (ID INT, V VARCHAR(9) CHARACTER SET UTF8)^ COMMIT^ INSERT INTO P VALUES (1,'AB')^ INSERT INTO P VALUES (2,'q')^ COMMIT^"
both "= ANY, <> ALL over a correlated set" "$Y $TP SET LIST ON^ SELECT ID FROM P WHERE V = ANY (SELECT A FROM Y WHERE Y.ID <> P.ID + 5)^ SELECT ID FROM P WHERE V <> ALL (SELECT A FROM Y WHERE Y.ID <> P.ID + 5)^ SELECT ID FROM P WHERE V IN (SELECT A FROM Y WHERE Y.ID <> P.ID + 5)^ COMMIT^ DROP TABLE P^ $Z"
both "... of blobs without a collation" "$Y $TP SET LIST ON^ INSERT INTO P VALUES (3,'Ab')^ SELECT ID FROM P WHERE V = ANY (SELECT B FROM Y WHERE Y.ID <> P.ID + 5)^ SELECT ID FROM P WHERE V IN (SELECT B FROM Y WHERE Y.ID <> P.ID + 5)^ SELECT ID FROM P WHERE V <> ALL (SELECT B FROM Y WHERE Y.ID <> P.ID + 5)^ COMMIT^ DROP TABLE P^ $Z"
both "an outer join, UPDATE OR INSERT by it" "$Y $TP SET LIST ON^ SELECT P.ID, Y.ID FROM P LEFT JOIN Y ON Y.A = P.V^ UPDATE OR INSERT INTO Y (ID, A) VALUES (40, 'AB') MATCHING (A)^ SELECT ID FROM Y^ COMMIT^ DROP TABLE P^ $Z"
refused "POSITION" "SELECT POSITION('B' IN A) FROM Y^"
# a blob decides the comparison it stands in, the left one of two: every
# pairing of a plain and a collated VARCHAR and blob, 'ab' against 'AB'
LR=""
for t in L:ab R:AB; do LR="$LR CREATE TABLE ${t%:*} (ID INT, VP VARCHAR(9) CHARACTER SET UTF8, VC VARCHAR(9) CHARACTER SET UTF8 COLLATE UNICODE_CI, BP BLOB SUB_TYPE TEXT CHARACTER SET UTF8, BC BLOB SUB_TYPE TEXT CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^ INSERT INTO ${t%:*} VALUES (1,'${t#*:}','${t#*:}','${t#*:}','${t#*:}')^ COMMIT^"; done
for x in VP VC BP BC; do for y in VP VC BP BC; do
    case "$x$y" in VPVP|VCVC|VPVC|VCVP) continue;; esac
    q="SELECT COUNT(*) A FROM L JOIN R ON L.$x = R.$y^ SELECT COUNT(*) B FROM L WHERE $x IN (SELECT $y FROM R)^ SELECT COUNT(*) C FROM L WHERE $x <> ALL (SELECT $y FROM R)^ SELECT COUNT(*) D FROM L WHERE $x = (SELECT $y FROM R)^ SELECT COUNT(*) E FROM L WHERE $x IN (SELECT $y FROM R WHERE R.ID = L.ID)^ SELECT IIF(L.$x = R.$y, 1, 0) F, NULLIF(L.$x, R.$y) IS NULL G FROM L JOIN R ON L.ID = R.ID^"
    # (an EXISTS over two blobs that differ in it is refused, below)
    case "$x$y" in BPBC|BCBP) ;; *) q="$q SELECT COUNT(*) H FROM L WHERE EXISTS (SELECT 1 FROM R WHERE R.$y = L.$x)^ SELECT COUNT(*) I FROM L WHERE NOT EXISTS (SELECT 1 FROM R WHERE L.$x = R.$y)^";; esac
    both "$x against $y" "$LR SET LIST ON^ $q COMMIT^ DROP TABLE L^ DROP TABLE R^ COMMIT^"
done; done
both "a written COLLATE beside a blob" "$LR SET LIST ON^ SELECT COUNT(*) C FROM L JOIN R ON L.VP COLLATE UNICODE_CI = R.BP^ SELECT COUNT(*) C FROM L JOIN R ON L.BP COLLATE UNICODE_CI = R.BP^ SELECT COUNT(*) C FROM L JOIN R ON L.BP = R.BP COLLATE UNICODE_CI^ SELECT COUNT(*) C FROM L WHERE BP = 'AB' COLLATE UNICODE_CI^ COMMIT^ DROP TABLE L^ DROP TABLE R^ COMMIT^"
both "IN and a DELETE over a subquery of blobs" "$Y $TP SET LIST ON^ SELECT ID FROM Y WHERE A IN (SELECT B FROM Y)^ DELETE FROM Y WHERE A IN (SELECT V FROM P)^ SELECT ID FROM Y^ COMMIT^ DROP TABLE P^ $Z"
for x in VP VC BP BC; do for y in BP BC; do
    both "$x against a per-row subquery's $y, from either side" "$LR SET LIST ON^ SELECT COUNT(*) A FROM L WHERE $x = (SELECT $y FROM R WHERE R.ID = L.ID)^ SELECT COUNT(*) B FROM L WHERE (SELECT $y FROM R WHERE R.ID = L.ID) = $x^ SELECT COUNT(*) C FROM L WHERE $x <> (SELECT $y FROM R WHERE R.ID = L.ID + 1)^ SELECT COUNT(*) D FROM L WHERE (SELECT $y FROM R WHERE R.ID = L.ID + 1) IS NULL^ COMMIT^ DROP TABLE L^ DROP TABLE R^ COMMIT^"
done; done
both "... more than one row" "$LR SET LIST ON^ INSERT INTO R (ID, BP) VALUES (2, 'x')^ SELECT ID FROM L WHERE BP = (SELECT BP FROM R WHERE R.ID >= L.ID)^ COMMIT^ DROP TABLE L^ DROP TABLE R^ COMMIT^"
refused "a blob out of a subquery as a select item" "SELECT (SELECT A FROM Y WHERE ID = 1) FROM Y^"
refused "EXISTS over two blobs that differ in it" "SELECT ID FROM Y Y1 WHERE EXISTS(SELECT 1 FROM Y Y2 WHERE Y2.A = Y1.B)^"
refused "a correlated subquery over two" "SELECT ID FROM Y Y1 WHERE EXISTS(SELECT 1 FROM Y Y2 WHERE Y2.A = Y1.A AND Y2.ID <> Y1.ID)^"
refused "SIMILAR TO" "SELECT ID FROM Y WHERE A SIMILAR TO 'a%'^"
# each server over the other's file
for x in "$REAL:$E" "$PORT:$F"; do printf 'SET TERM ^;\n%s\n' "$Y" | on "${x%%:*}" "${x#*:}" >/dev/null; done
kill $srv; wait $srv 2>/dev/null
Q="SET LIST ON^ SELECT ID FROM Y WHERE A = 'AB'^ SELECT COUNT(*) C FROM Y GROUP BY A^"
W="ID 1|ID 2|C 2|C 1|"
chmod 666 "$F"
check "the engine reads this server's file" "$(printf 'SET TERM ^;\n%s\n' "$Q" | on "$REAL" "$F" | norm)" "$W"
check "gfix finds nothing in it" "$("$GFIX" -v -full -user "$U" -pas "$P" "127.0.0.1/$REAL:$F" 2>&1 | norm)" ""
GBAK="${GBAK:-$(dirname "$(readlink -f "$(command -v "$ISQL")")")/gbak}"
"$GBAK" -b -user "$U" -pas "$P" "127.0.0.1/$REAL:$E" "$T.fbk" 2>&1 | head -3
cp "$E" "$T.fdb"; chmod 666 "$T.fdb"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >>"$LOG" 2>&1 &
srv=$!
i=0; until (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; do i=$((i + 1)); [ $i -lt 50 ] || { echo "FAIL no second start"; exit 1; }; sleep 0.1; done
check "this server reads the engine's" "$(printf 'SET TERM ^;\n%s\n' "$Q" | on "$PORT" "$T.fdb" | norm)" "$W"
R="$D/fc-blobcollate-rf.fdb"; rm -f "$R"
"$GBAK" -c -user "$U" -pas "$P" "$T.fbk" "127.0.0.1/$PORT:$R" 2>&1 | head -3
check "a restore keeps it" "$(printf 'SET TERM ^;\n%s\n' "$Q" | on "$PORT" "$R" | norm)" "$W"
kill $srv; wait $srv 2>/dev/null; chmod 666 "$R"
check "... for the engine too" "$(printf 'SET TERM ^;\n%s\n' "$Q" | on "$REAL" "$R" | norm)" "$W"
echo "ran $ran checks"
[ $ran = 68 ] || { echo "FAIL expected 68 checks, ran $ran"; fail=1; }
exit $fail
