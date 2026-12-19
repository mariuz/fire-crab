#!/bin/bash
# CREATE LOCAL TEMPORARY TABLE (Firebird 6): a table only its attachment
# sees, its definition included. The engine keeps it in memory; here its
# catalog rows, records and indexes are on PRIVATE PAGES laid over the
# shared image (crates/ods Image::private), so this gate asks three things:
#
#   - the same scripts answer the same on both servers: rows, lifetimes,
#     rollback and savepoints, indexes, ALTER, every refusal
#   - another attachment never sees the table, and may have its own of
#     the same name
#   - THE FILE never has it: the engine reads the file afterwards, finds no
#     relation, and gfix finds nothing wrong
#
#   qa/serve-real-localtemp.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4865}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
E="$D/fc-localtemp-e.fdb"; F="$D/fc-localtemp-f.fdb"; T="$D/fc-localtemp-$PORT"
LOG="/tmp/fc-serve-localtemp-$PORT.log"
mkdir -p "$D"; fail=0; ran=0
rm -f "$E" "$F"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$E" "$F" "$D"/fc-localtemp-r[ef].fdb "$T".*' EXIT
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
CREATE TABLE P (ID INTEGER NOT NULL PRIMARY KEY, V VARCHAR(20));
INSERT INTO P VALUES (1, 'one');
INSERT INTO P VALUES (2, 'two');
COMMIT;
EOF
done
X="CREATE LOCAL TEMPORARY TABLE X (A INTEGER NOT NULL, B VARCHAR(5)) ON COMMIT PRESERVE ROWS^"
Y="CREATE LOCAL TEMPORARY TABLE Y (A INTEGER)^"

both "rows kept and rows deleted at the commit" "$X $Y
INSERT INTO X VALUES (1, 'a')^ INSERT INTO Y VALUES (5)^ SELECT * FROM X^ SELECT * FROM Y^ COMMIT^ SELECT * FROM X^ SELECT * FROM Y^"
both "a new attachment has neither" "SELECT * FROM X^ SELECT * FROM Y^"
both "NOT NULL" "$X INSERT INTO X (B) VALUES ('c')^ SELECT COUNT(*) FROM X^"
both "update, delete, join with a table of the file" "$X
INSERT INTO X SELECT ID, V FROM P^ INSERT INTO X VALUES (3, 'c')^ UPDATE X SET B = 'z' WHERE A = 2^ DELETE FROM X WHERE A = 3^
SELECT P.ID, P.V, X.B FROM P JOIN X ON X.A = P.ID ORDER BY 1^ COMMIT^ SELECT * FROM X ORDER BY A^"
both "a rollback takes the rows back" "$X COMMIT^ INSERT INTO X VALUES (1, 'a')^ COMMIT^ INSERT INTO X VALUES (2, 'b')^ ROLLBACK^ SELECT * FROM X^"
both "a savepoint too" "$X COMMIT^ INSERT INTO X VALUES (1, 'a')^ SAVEPOINT S^ INSERT INTO X VALUES (2, 'b')^ ROLLBACK TO S^ SELECT * FROM X^"
both "COMMIT RETAIN keeps the rows" "$Y COMMIT^ INSERT INTO Y VALUES (1)^ COMMIT RETAIN^ SELECT * FROM Y^ COMMIT^ SELECT * FROM Y^"
# NOT asked of the engine: 6.0.0.2182 ends the whole server process on this
# script (met 2026-12-19). The answer is the documented one, "Transactional
# DDL" in README.created_local_temporary_tables.md.
check "the definition is the transaction's" \
    "$(printf 'SET TERM ^;\nSET AUTODDL OFF^ %s ROLLBACK^ SELECT * FROM X^ %s INSERT INTO X VALUES (1, %s)^ COMMIT^ SELECT * FROM X^' "$X" "$X" "'a'" | on "$PORT" "$F" | norm)" \
    'Statement failed, SQLSTATE = 42S02|Dynamic SQL Error|-SQL error code = -204|-Table unknown|-"X"|-At line 1, column 15|A B|============ ======|1 a|'
both "an index, unique" "$X CREATE UNIQUE INDEX XI ON X (A)^ INSERT INTO X VALUES (1, 'a')^ INSERT INTO X VALUES (1, 'b')^ SELECT * FROM X WHERE A = 1^"
both "an index dropped" "$X CREATE UNIQUE INDEX XI ON X (A)^ DROP INDEX XI^ INSERT INTO X VALUES (1, 'a')^ INSERT INTO X VALUES (1, 'b')^ SELECT * FROM X ORDER BY B^"
both "ALTER TABLE: add" "$X INSERT INTO X VALUES (1, 'a')^ COMMIT^ ALTER TABLE X ADD C SMALLINT^ SELECT * FROM X^"
both "ALTER TABLE: rename, retype, drop" "$X INSERT INTO X VALUES (1, 'a')^ COMMIT^ ALTER TABLE X ALTER COLUMN B TO D^ ALTER TABLE X ALTER COLUMN A TYPE BIGINT^ ALTER TABLE X ADD E INTEGER^ ALTER TABLE X DROP D^ INSERT INTO X VALUES (5000000000, 7)^ SELECT * FROM X ORDER BY A^"
both "DROP TABLE" "$X INSERT INTO X VALUES (1, 'a')^ COMMIT^ DROP TABLE X^ SELECT * FROM X^ $X SELECT COUNT(*) FROM X^"
both "a name taken" "$X $X CREATE LOCAL TEMPORARY TABLE IF NOT EXISTS X (Q INTEGER)^ CREATE LOCAL TEMPORARY TABLE P (A INTEGER)^"
both "a blob of many pages" "CREATE LOCAL TEMPORARY TABLE BL (ID INTEGER, B BLOB SUB_TYPE TEXT) ON COMMIT PRESERVE ROWS^
EXECUTE BLOCK AS DECLARE B BLOB SUB_TYPE TEXT = ''; DECLARE I INT = 0; BEGIN WHILE (I < 40) DO BEGIN B = B || LPAD('', 1000, 'x'); I = I + 1; END INSERT INTO BL VALUES (1, :B); END^ COMMIT^
SELECT ID, CHAR_LENGTH(B) FROM BL^"
both "thousands of rows with an index" "$X CREATE INDEX XI ON X (A)^
EXECUTE BLOCK AS DECLARE I INT = 0; BEGIN WHILE (I < 5000) DO BEGIN INSERT INTO X VALUES (:I, 'r'); I = I + 1; END END^ COMMIT^
SELECT COUNT(*), SUM(A) FROM X^ SELECT * FROM X WHERE A = 4321^ DELETE FROM X WHERE A < 4998^ COMMIT^ SELECT * FROM X ORDER BY A^"
both "EXECUTE BLOCK and EXECUTE STATEMENT" "$X EXECUTE BLOCK AS BEGIN INSERT INTO X VALUES (3, 'z'); EXECUTE STATEMENT 'INSERT INTO X VALUES (4, ''y'')'; END^ SELECT * FROM X ORDER BY A^"
both "the catalog does not show it" "$X SELECT COUNT(*) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'X'^ SELECT COUNT(*) FROM RDB\$RELATION_FIELDS WHERE RDB\$RELATION_NAME = 'X'^ SELECT COUNT(*) FROM RDB\$RELATIONS^"
for c in "A INTEGER PRIMARY KEY" "A INTEGER, PRIMARY KEY (A)" "A INTEGER, CHECK (A > 0)" "A INTEGER UNIQUE" "A INTEGER CONSTRAINT NN NOT NULL" \
    "A INTEGER DEFAULT 3" "A COMPUTED BY (1)" "A INTEGER GENERATED BY DEFAULT AS IDENTITY" "A INTEGER [3]" "A INTEGER REFERENCES P (ID)"; do
    both "refused: $c" "CREATE LOCAL TEMPORARY TABLE Z ($c)^"
done
both "refused: an expression index" "$X CREATE INDEX XE ON X COMPUTED BY (A + 1)^"
both "refused: a partial index" "$X CREATE INDEX XP ON X (A) WHERE A > 1^"
both "refused: a view over it" "$X CREATE VIEW V AS SELECT A FROM X^"
both "refused: a procedure over it" "$X CREATE PROCEDURE PX AS BEGIN INSERT INTO X VALUES (3, 'z'); END^"
both "refused: a trigger on it" "$X CREATE TRIGGER TX FOR X BEFORE INSERT AS BEGIN END^"
both "refused: a foreign key to it" "$X CREATE TABLE FK (A INTEGER REFERENCES X (A))^"
both "refused: GRANT" "$X GRANT SELECT ON X TO PUBLIC^"
both "refused: COMMENT ON" "$X COMMENT ON TABLE X IS 'c'^"
both "refused: ALTER .. ADD a default" "$X ALTER TABLE X ADD D INTEGER DEFAULT 3^"
both "refused: ALTER .. ADD a key" "$X ALTER TABLE X ADD CONSTRAINT PKX PRIMARY KEY (A)^"
M="SELECT MON\$TABLE_ID, MON\$TABLE_NAME, MON\$TABLE_TYPE FROM MON\$LOCAL_TEMPORARY_TABLES ORDER BY 1^"
both "MON\$LOCAL_TEMPORARY_TABLES" "$X $Y COMMIT^ $M"
both "MON\$LOCAL_TEMPORARY_TABLE_COLUMNS" "$X COMMIT^ SELECT MON\$TABLE_NAME, MON\$FIELD_NAME, MON\$FIELD_POSITION, MON\$FIELD_TYPE, MON\$NOT_NULL, MON\$FIELD_LENGTH, MON\$CHAR_LENGTH FROM MON\$LOCAL_TEMPORARY_TABLE_COLUMNS ORDER BY 3^"

# two attachments at once: each its own X, neither the other's
mkfifo "$T.p"
timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$F" <"$T.p" >"$T.one" 2>&1 & one=$!
exec 4>"$T.p"
printf 'SET TERM ^;\n%s INSERT INTO X VALUES (1, %s)^ COMMIT^ SELECT * FROM X^\nOUT %s^\nSELECT 1 FROM RDB$DATABASE^\nOUT^\n' "$X" "'one'" "$T.ready" >&4
i=0; until [ -s "$T.ready" ]; do i=$((i + 1)); [ $i -lt 100 ] || break; sleep 0.1; done
check "another attachment does not see it" "$(printf 'SET TERM ^;\nSELECT COUNT(*) FROM RDB$RELATIONS WHERE RDB$RELATION_NAME = %s^ SELECT * FROM X^' "'X'" | on "$PORT" "$F" | norm | grep -c 'Table unknown')" 1
check "... and has an X of its own" "$(printf 'SET TERM ^;\nCREATE LOCAL TEMPORARY TABLE X (Q INTEGER) ON COMMIT PRESERVE ROWS^ INSERT INTO X VALUES (99)^ COMMIT^ SELECT * FROM X^' | on "$PORT" "$F" | norm)" "Q|============|99|"
check "... and may create one for everybody" "$(printf 'CREATE TABLE ALLS (A INTEGER); INSERT INTO ALLS VALUES (7); COMMIT;' | on "$PORT" "$F" | norm)" ""
printf 'COMMIT^ SELECT * FROM X^ SELECT * FROM ALLS^\n' >&4; exec 4>&-; wait $one
check "the first still has its own, and the new table" "$(norm <"$T.one")" "A B|============ ======|1 one|A B|============ ======|1 one|A|============|7|"

# connection threads are pooled, and what one compiled must not answer the
# next: the same text over each attachment's own X, one after the other
for k in 1 2 3; do
    printf 'SET TERM ^;\nCREATE LOCAL TEMPORARY TABLE X (A INTEGER, B INTEGER) ON COMMIT PRESERVE ROWS^ COMMIT^ INSERT INTO X (A) VALUES (%s)^ COMMIT^ SELECT A FROM X WHERE A > 0^' "$k" | on "$PORT" "$F" >"$T.k$k"
    printf 'SET TERM ^;\nSELECT A FROM X WHERE A > 0^' | on "$PORT" "$F" >>"$T.k$k"
done
check "the next attachment is not answered from this one's table" "$(cat "$T.k1" "$T.k2" "$T.k3" | norm | sed 's/-At line[^|]*|//g')" \
    "$(for k in 1 2 3; do printf 'A|============|%s|Statement failed, SQLSTATE = 42S02|Dynamic SQL Error|-SQL error code = -204|-Table unknown|-"X"|' $k; done)"
both "thirty thousand bytes read back" "CREATE LOCAL TEMPORARY TABLE BL (ID INTEGER, B BLOB SUB_TYPE TEXT) ON COMMIT PRESERVE ROWS^ INSERT INTO BL VALUES (1, LPAD('end', 30000, 'x'))^ COMMIT^ SELECT CHAR_LENGTH(B), RIGHT(CAST(SUBSTRING(B FROM 29000) AS VARCHAR(2000)), 5) FROM BL^"

both "RECREATE, over one and over none" "RECREATE LOCAL TEMPORARY TABLE X (A INTEGER)^ COMMIT^ INSERT INTO X VALUES (1)^ COMMIT^ RECREATE LOCAL TEMPORARY TABLE X (Z INTEGER) ON COMMIT PRESERVE ROWS^ COMMIT^ INSERT INTO X VALUES (2)^ COMMIT^ SELECT * FROM X^"
both "dropped and created again in one transaction: no row of the old one" "SET AUTODDL OFF^ $X COMMIT^ INSERT INTO X VALUES (3, 'a')^ COMMIT^ DROP TABLE X^ CREATE LOCAL TEMPORARY TABLE X (Q INTEGER) ON COMMIT PRESERVE ROWS^ SELECT COUNT(*) FROM X^ INSERT INTO X VALUES (9)^ SELECT * FROM X^ COMMIT^ SELECT * FROM X^"
both "a thousand rows before the definition is committed, in no time" "SET AUTODDL OFF^ CREATE LOCAL TEMPORARY TABLE L (A INTEGER) ON COMMIT PRESERVE ROWS^ INSERT INTO L SELECT I FROM GENERATE_SERIES(1,4000) AS S(I)^ SAVEPOINT S1^ UPDATE L SET A = -A WHERE MOD(A,3) = 0^ SELECT COUNT(*), SUM(A) FROM L^ ROLLBACK TO S1^ SELECT COUNT(*), SUM(A) FROM L^ RELEASE SAVEPOINT S1^ ALTER TABLE L ADD B INTEGER^ INSERT INTO L VALUES (1, 2)^ SELECT COUNT(*), SUM(B) FROM L^ COMMIT^ SELECT COUNT(*) FROM L^"
both "CREATE .. AS" "CREATE LOCAL TEMPORARY TABLE X AS (SELECT ID, V FROM P) WITH DATA ON COMMIT PRESERVE ROWS^ COMMIT^ SELECT * FROM X ORDER BY ID^"
both "used by another transaction: ALTER, DROP" "$X COMMIT^ SELECT COUNT(*) FROM X^ ALTER TABLE X ADD C INTEGER^ DROP TABLE X^ COMMIT^ INSERT INTO X VALUES (1, 'a')^ ALTER TABLE X ADD C INTEGER^ COMMIT^ ALTER TABLE X ADD C INTEGER^ SELECT * FROM X^"
both "... and indexes" "$X COMMIT^ SELECT COUNT(*) FROM X^ CREATE INDEX XI ON X (A)^ COMMIT^ CREATE INDEX XI ON X (A)^ SELECT COUNT(*) FROM X^ ALTER INDEX XI INACTIVE^ DROP INDEX XI^"
both "... by the block around an autonomous one" "SET AUTODDL OFF^ $X COMMIT^ INSERT INTO X VALUES (1, 'a')^ EXECUTE BLOCK AS BEGIN EXECUTE STATEMENT 'ALTER TABLE X DROP COLUMN A' WITH AUTONOMOUS TRANSACTION; END^ COMMIT^ SELECT * FROM X^"
both "the columns' types, as monitored" "CREATE LOCAL TEMPORARY TABLE X (A REAL, B LONG FLOAT, C NCHAR(2), D BINARY(4), E BLOB, F BLOB SUB_TYPE TEXT SEGMENT SIZE 2000 CHARACTER SET WIN1250, G NUMERIC(9,2), H VARCHAR(3) CHARACTER SET UTF8 COLLATE UNICODE_CI)^ COMMIT^
SELECT MON\$FIELD_NAME, MON\$FIELD_TYPE, MON\$FIELD_SUB_TYPE, MON\$FIELD_LENGTH, MON\$CHAR_LENGTH, MON\$CHARACTER_SET_ID, MON\$COLLATION_ID FROM MON\$LOCAL_TEMPORARY_TABLE_COLUMNS ORDER BY MON\$FIELD_POSITION^"

# A READ-ONLY DATABASE takes them, and not one byte of it changes
RE="$D/fc-localtemp-re.fdb"; RF="$D/fc-localtemp-rf.fdb"; rm -f "$RE" "$RF"
for x in "$REAL:$RE" "$PORT:$RF"; do
    echo "CREATE DATABASE '127.0.0.1/$x' PAGE_SIZE 8192; CREATE TABLE P (ID INTEGER); INSERT INTO P VALUES (1); COMMIT;" | "$ISQL" -q -user "$U" -pas "$P" 2>&1
    "$GFIX" -user "$U" -pas "$P" -mode read_only "127.0.0.1/$x" 2>&1
done
chmod 644 "$RF" 2>/dev/null; before=$(cksum <"$RF")
ro() { printf 'SET TERM ^;\n%s\n' "$X COMMIT^ CREATE UNIQUE INDEX XI ON X (A)^ INSERT INTO X VALUES (1, 'a')^ INSERT INTO X VALUES (2, 'b')^ COMMIT^ INSERT INTO X VALUES (2, 'c')^ UPDATE X SET B = 'z' WHERE A = 1^ ROLLBACK^ DELETE FROM X WHERE A = 2^ COMMIT^ SELECT * FROM X^ $Y COMMIT^ INSERT INTO Y VALUES (1)^ SELECT * FROM Y^ COMMIT^ SELECT * FROM Y^
INSERT INTO P VALUES (2)^ CREATE TABLE Q (A INTEGER)^ COMMIT^ DROP TABLE X^ DROP TABLE Y^ COMMIT^ SELECT * FROM X^ SELECT * FROM P^ INSERT INTO P VALUES (2)^" | on "$1" "$2" | norm; }
check "a read-only database: theirs, and nothing else" "$(ro "$PORT" "$RF")" "$(ro "$REAL" "$RE")"
check "... whose file is as it was" "$(cksum <"$RF")" "$before"

# the file
kill $srv 2>/dev/null; wait $srv 2>/dev/null
chmod 666 "$F"
check "the engine finds no such relation in the file" \
    "$(echo "SET LIST ON; SELECT LIST(TRIM(RDB\$RELATION_NAME)) L FROM (SELECT RDB\$RELATION_NAME FROM RDB\$RELATIONS WHERE RDB\$SYSTEM_FLAG = 0 ORDER BY 1);" | on "$REAL" "$F" | norm | grep -oE '[A-Z]+(,[A-Z]+)+$|[A-Z]+,[A-Z]+' | head -1)" "ALLS,P"
check "gfix finds nothing wrong" "$("$GFIX" -user "$U" -pas "$P" -v -full "127.0.0.1/$REAL:$F" 2>&1)" ""
echo "ran $ran checks"
[ $ran = 58 ] || { echo "FAIL expected 58 checks, ran $ran"; fail=1; }
exit $fail
