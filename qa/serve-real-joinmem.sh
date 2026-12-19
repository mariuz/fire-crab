#!/bin/bash
# A JOIN IS WALKED, NOT COLLECTED: two ways a join took the server down.
#
# 1. COUNT over a join with one group. The joined rows were collected
#    before the fold read the first of them, so the product of three
#    catalog relations (upstream core_5488) ended in "memory allocation
#    failed" and took every other connection with it.
# 2. isql's SHOW DEPENDENCIES compiles a BLR request over four catalog
#    relations. Every combination of their rows was built before the
#    boolean was asked anything (upstream gh_8661); each conjunct is
#    tested now at the first stream that can decide it.
#
# fcwire runs under a capped address space here, so either coming back is
# a dead server and not a slow box. Twin databases from one fixture;
# every script runs on both and the isql output must match.
#
#   qa/serve-real-joinmem.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-6331}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/joinmem-eng-$PORT.fdb"; FC="$D/joinmem-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
{ printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\n" "$REAL" "$ENG" "$U" "$P"
  cat <<'SQL'
CREATE TABLE W (ID INTEGER, V INTEGER);
CREATE TABLE E0 (ID INTEGER, S VARCHAR(5));
CREATE TABLE TEST (ID INTEGER PRIMARY KEY, N INTEGER);
CREATE VIEW V_TEST1 AS SELECT ID FROM TEST;
CREATE VIEW V_TEST2 AS SELECT ID, N FROM TEST;
CREATE VIEW V_TEST3 AS SELECT ID FROM V_TEST2;
CREATE EXCEPTION EX_ONE 'one';
CREATE SEQUENCE SQ;
SET TERM ^;
CREATE PROCEDURE P_ONE AS DECLARE X INTEGER; BEGIN
  INSERT INTO TEST (ID, N) VALUES (NEXT VALUE FOR SQ, 1); SELECT COUNT(*) FROM V_TEST1 INTO :X; EXCEPTION EX_ONE; END^
CREATE TRIGGER TR_ONE FOR TEST BEFORE INSERT AS BEGIN IF (NEW.N < 0) THEN EXCEPTION EX_ONE; END^
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= 160) DO BEGIN INSERT INTO W VALUES (:I, IIF(MOD(:I, 4) = 0, NULL, :I)); I = I + 1; END END^
SET TERM ;^
COMMIT;
SQL
} | "$ISQL" -q -b > "/tmp/joinmem-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/joinmem-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
# 1.5 GB: a server at rest maps a fraction of it, and 160^3 joined rows
# collected need more
( ulimit -v 1572864; exec "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" ) > "/tmp/fc-serve-joinmem-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/joinmem-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <script> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-100)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
    kill -0 $srv 2>/dev/null || { echo "FAIL the server died in: $1"; tail -3 "/tmp/fc-serve-joinmem-$PORT.log"; exit 1; }
}

# The order isql's SHOW DEPENDENCIES lists a TABLE's dependents in is the
# engine's access path (the request has no sort, and the order has moved
# between engine builds): the names are compared as a set, as the upstream
# test does.
asset() { # <label> <script> <contained>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2" | tr '|,' '\n\n' | sed 's/^ *//' | sort | tr '\n' '|')
    c=$(run "127.0.0.1/$PORT:$FC" "$2" | tr '|,' '\n\n' | sed 's/^ *//' | sort | tr '\n' '|')
    if [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "$e" | cut -c1-100)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
    kill -0 $srv 2>/dev/null || { echo "FAIL the server died in: $1"; exit 1; }
}

echo "--- 1 one group that only counts"
both "1 the product of three relations" "SELECT COUNT(*) FROM W, W B, W C;" "4096000"
both "1 a nullable column, a constant, an expression" "SELECT COUNT(*), COUNT(B.V), 7, COUNT(A.V + B.V) FROM W A CROSS JOIN W B;" "25600 19200 7 14400"
both "1 filtered, outer, over no rows" "SELECT COUNT(*) FROM W A JOIN W B ON A.ID < B.ID WHERE B.V IS NOT NULL;
SELECT COUNT(*), COUNT(B.ID) FROM W A LEFT JOIN W B ON B.ID = A.V;
SELECT COUNT(*), COUNT(E.ID), 5 FROM W A JOIN E0 E ON E.ID = A.ID;" "160 120"
both "1 a HAVING that keeps it, one that does not" "SELECT COUNT(*) FROM W A, W B HAVING COUNT(*) > 100;
SELECT COUNT(*) FROM W A, W B HAVING COUNT(*) > 100000000;
SELECT 'after' FROM RDB\$DATABASE;" "after"
both "1 an argument that raises" "SELECT COUNT(1 / (A.ID - 3)) FROM W A, W B;" "22012"
both "1 the folds that still collect" "SELECT COUNT(DISTINCT A.V), SUM(B.ID), MIN(A.ID), MAX(B.V) FROM W A, W B;
SELECT MOD(A.ID, 3), COUNT(*) FROM W A, W B GROUP BY 1;" "120 2060800 1 159"
both "1 in a derived table and an EXECUTE BLOCK" "SELECT C + 1 FROM (SELECT COUNT(*) C FROM W A, W B);
SET TERM ^;
EXECUTE BLOCK RETURNS (N INTEGER) AS BEGIN SELECT COUNT(*) FROM W A, W B INTO :N; SUSPEND; END^
SET TERM ;^" "25601"

both "1 over a derived table, a CTE, a UNION ALL of the product" "SELECT COUNT(*) FROM (SELECT A.ID I FROM W A, W B, W C);
WITH Q AS (SELECT A.V I FROM W A, W B, W C) SELECT COUNT(*), COUNT(I) FROM Q;
SELECT COUNT(*) FROM (SELECT A.ID I FROM W A, W B, W C UNION ALL SELECT B.ID FROM W A, W B);
SELECT COUNT(*) FROM (SELECT A.ID I FROM W A, W B, W C) WHERE I < 3;" "4096000"
both "1 ordered: one row, by its ordinal" "SELECT COUNT(*) FROM W A, W B ORDER BY 1;
SELECT COUNT(*) FROM W A JOIN W B ON A.ID = B.V ORDER BY 1 DESC;
SELECT COUNT(*) FROM W A, W B ORDER BY 2;" "25600"
both "1 a derived table's raiser, past and before the count" "SELECT COUNT(*) FROM (SELECT 1 / (A.ID - 3) Q FROM W A, W B);
SELECT COUNT(Q) FROM (SELECT 1 / (A.ID - 3) Q FROM W A, W B);"

echo "--- 2 the BLR request's nested loops"
asset "2 SHOW DEPENDENCIES of a table, as a set" "SHOW DEPENDENCIES TEST;" "V_TEST1"
both "2 of a view, a procedure, a trigger" "SHOW DEPENDENCIES V_TEST2;
SHOW DEPENDENCIES P_ONE;
SHOW DEPENDENCIES TR_ONE;" "EX_ONE"
both "2 of an exception, a sequence, nothing at all" "SHOW DEPENDENCIES EX_ONE;
SHOW DEPENDENCIES SQ;
SHOW DEPENDENCIES W;"
both "2 the joins SHOW already made" "SHOW TABLE TEST;
SHOW INDICES;
SHOW VIEW V_TEST2;
SHOW PROCEDURES;" "V_TEST2"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix -v -full: $g"; fail=1
fi
echo "$ran cells"
[ $fail -eq 0 ] && echo "PASS joinmem" || echo "FAIL joinmem"
exit $fail
