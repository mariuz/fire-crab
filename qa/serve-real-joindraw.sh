#!/bin/bash
# A GENERATOR DRAWN OVER A JOIN, and an INSERT whose source names one table
# twice, against the engine, each case in a fresh database: GEN_ID and NEXT
# VALUE FOR in the select list of a join, a statement's own or an INSERT's
# source, drawn once for each row read (ROWS, FIRST and SKIP draw for the rows
# they keep); the table-filling INSERT .. SELECT .. FROM RDB$TYPES, RDB$TYPES
# ROWS n of the upstream suite. The value the sequence is left at is compared.
#
#   qa/serve-real-joindraw.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4212}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; mkdir -p "$D"; T=$(mktemp -d)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-joindraw-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/joindraw-*-"$PORT"-*.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
# one case: a fresh database on each side, the statements, the two outputs
one() { # <name> <statements, each ended by ^>
    local s f
    for s in "$REAL" "$PORT"; do
        f="$D/joindraw-$1-$PORT-$s.fdb"; rm -f "$f"
        echo "create database '127.0.0.1/$s:$f' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
        printf 'SET LIST ON;\nSET TERM ^;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$s:$f" 2>&1 |
            grep -v '^$' | sed 's/[ \t]\+/ /g' >"$T/$1.$s"
        rm -f "$f"
    done
}
cases="$T/cases"
cat >"$cases" <<'CASES'
draw|CREATE SEQUENCE G^ COMMIT^ SELECT GEN_ID(G, 1) FROM RDB$TYPES A, RDB$TYPES B ROWS 3^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
drawexpr|CREATE SEQUENCE G^ COMMIT^ SELECT GEN_ID(G, 1) + 0 FROM RDB$TYPES A, RDB$TYPES B ROWS 3^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
nextfirst|CREATE SEQUENCE G^ COMMIT^ SELECT FIRST 2 SKIP 1 NEXT VALUE FOR G, 'k' FROM RDB$TYPES A, RDB$TYPES B^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
incr|CREATE SEQUENCE G INCREMENT BY 5^ COMMIT^ SELECT NEXT VALUE FOR G FROM RDB$DATABASE A, RDB$DATABASE B^ SELECT NEXT VALUE FOR G FROM RDB$DATABASE A, RDB$DATABASE B^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
oncol|CREATE SEQUENCE G^ COMMIT^ SELECT GEN_ID(G, 1), A.RDB$TYPE FROM RDB$TYPES A JOIN RDB$TYPES B ON A.RDB$TYPE = B.RDB$TYPE AND A.RDB$FIELD_NAME = B.RDB$FIELD_NAME WHERE A.RDB$TYPE = 1 AND A.RDB$FIELD_NAME = 'RDB$OBJECT_TYPE'^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
outer|CREATE SEQUENCE G^ COMMIT^ SELECT GEN_ID(G, 1) FROM RDB$TYPES A LEFT JOIN RDB$DATABASE B ON 1 = 0 ROWS 2^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
rollback|CREATE SEQUENCE G^ COMMIT^ SELECT GEN_ID(G, 1) FROM RDB$TYPES A, RDB$TYPES B ROWS 3^ ROLLBACK^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
fill|CREATE SEQUENCE G^ CREATE TABLE T (X INT, S VARCHAR(100))^ COMMIT^ INSERT INTO T SELECT GEN_ID(G, 1), RPAD('', 100, UUID_TO_CHAR(GEN_UUID())) FROM RDB$TYPES A, RDB$TYPES B ROWS 1000^ SELECT COUNT(*), COUNT(DISTINCT S), MIN(X), MAX(X) FROM T^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
fillbare|CREATE SEQUENCE G^ CREATE TABLE TEST (X INT, S VARCHAR(1000))^ COMMIT^ INSERT INTO TEST (X, S) SELECT GEN_ID(G, 1), RPAD('', 1000, UUID_TO_CHAR(GEN_UUID())) FROM RDB$TYPES, RDB$TYPES ROWS 1000^ SELECT COUNT(*), COUNT(DISTINCT S), MIN(X), MAX(X) FROM TEST^
returning|CREATE SEQUENCE G^ CREATE TABLE T (X BIGINT)^ COMMIT^ INSERT INTO T SELECT GEN_ID(G, 1) FROM RDB$TYPES A, RDB$DATABASE B WHERE A.RDB$TYPE < 3 ROWS 4 RETURNING X^ SELECT GEN_ID(G, 0) FROM RDB$DATABASE^
rownum|CREATE TABLE TEST (ID INT, S VARCHAR(8191))^ COMMIT^ INSERT INTO TEST (ID, S) SELECT ROW_NUMBER() OVER (), LPAD('', 8191, 'xy') FROM RDB$TYPES, RDB$TYPES ROWS 1700^ SELECT COUNT(*), MAX(ID), MAX(CHAR_LENGTH(S)) FROM TEST^
twice|CREATE TABLE T (X INT)^ COMMIT^ INSERT INTO T (X) SELECT 1 FROM RDB$DATABASE, RDB$DATABASE^ INSERT INTO T (X) SELECT 1 FROM RDB$DATABASE, RDB$DATABASE ROWS 1^ INSERT INTO T (X) SELECT 1 FROM RDB$DATABASE JOIN RDB$DATABASE ON 1 = 1^ SELECT COUNT(*) FROM T^
twiceuuid|CREATE TABLE T (X INT, S VARCHAR(100))^ COMMIT^ INSERT INTO T (X, S) SELECT 1, UUID_TO_CHAR(GEN_UUID()) FROM RDB$TYPES, RDB$TYPES ROWS 3^ INSERT INTO T (S) SELECT UUID_TO_CHAR(GEN_UUID()) FROM RDB$TYPES, RDB$TYPES ROWS 3^ SELECT COUNT(*), COUNT(DISTINCT S) FROM T^
twiceblock|CREATE TABLE T (X INT)^ COMMIT^ EXECUTE BLOCK AS BEGIN INSERT INTO T (X) SELECT 1 FROM RDB$DATABASE, RDB$DATABASE; END^ SELECT COUNT(*) FROM T^
CASES
# four at a time; the server is a background job too, so each case's job is
# waited for by its own id
n=0; jobs=()
while IFS='|' read -r name sql; do
    one "$name" "$sql" </dev/null & jobs+=($!)
    n=$((n + 1))
    if [ ${#jobs[@]} = 4 ]; then wait "${jobs[@]}"; jobs=(); fi
done <"$cases"
[ ${#jobs[@]} = 0 ] || wait "${jobs[@]}"
fail=0
while IFS='|' read -r name _; do
    e="$T/$name.$REAL"; f="$T/$name.$PORT"
    if [ ! -s "$e" ]; then echo "FAIL $name: the engine printed nothing"; fail=1
    elif cmp -s "$e" "$f"; then echo "OK   $name [$(paste -sd'|' "$e" | cut -c1-150)]"
    else echo "DIFF $name"; diff "$e" "$f" | head -12 | sed 's/^/     /'; fail=1; fi
done <"$cases"
echo "ran $n cases"
exit $fail
