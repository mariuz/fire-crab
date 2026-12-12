#!/bin/bash
# serve-real-commajoin.sh [port] - A COMMA JOIN WHOSE KEY IS IN THE WHERE,
# engine against this server.
#
# What it pins (2026-12-13): `FROM T A, U B WHERE A.K = B.ID` formed every
# pair of the two tables and let the WHERE discard them - 22 s over 20000
# x 2000 rows where `JOIN .. ON` took 0.3 and the engine 0.1 - because a
# comma step has no ON and its access was built from nothing. The WHERE's
# plain column-to-column equalities across a step's boundary are that
# step's key now (an index probe or a hash, by the ON's own rules), and
# the WHERE stays whole above the join.
# So the cells are the answers that must not move: every key kind, three
# and four tables, NULL keys on either side, residual filters on either
# side, the shapes that must NOT be keyed (an OR, an expression, a
# cross-family pair, an inequality), outer joins beside the comma, and
# the same statements grouped, ordered and counted.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4694}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/commajoin-eng-$PORT.fdb"; FC="$D/commajoin-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, K INTEGER, G INTEGER, N NUMERIC(12,2), S VARCHAR(40), X INTEGER);
CREATE TABLE U (ID INTEGER NOT NULL PRIMARY KEY, NAME VARCHAR(40), M NUMERIC(9,1), Y INTEGER);
CREATE TABLE E (ID INTEGER NOT NULL PRIMARY KEY, K INTEGER);
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= 6000) DO BEGIN
    INSERT INTO T VALUES (:I, MOD(:I * 7919, 6000), MOD(:I, 100), :I * 1.25, 'row ' || :I, IIF(MOD(:I, 11) = 0, NULL, MOD(:I, 700)));
    I = I + 1;
  END
  I = 1;
  WHILE (I <= 700) DO BEGIN
    INSERT INTO U VALUES (:I, 'row ' || (:I * 5), :I * 2.5, IIF(MOD(:I, 7) = 0, NULL, :I));
    I = I + 1;
  END
END^
SET TERM ;^
COMMIT;
CREATE INDEX T_K ON T (K);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/commajoin-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/commajoin-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-commajoin-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/commajoin-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 120 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v '^$' | sed -E 's/  */ /g; s/ *$//' | tr '\n' '|'; }
# the engine's side is asked again when it did not answer at all (a busy
# box refuses a connection now and then - that is no finding about a cell)
eng() { local r n=0; while [ $n -lt 4 ]; do r=$(run "127.0.0.1/$REAL:$ENG" "$1"); [ "${r#*SENTINEL}" != "$r" ] && break; n=$((n + 1)); sleep 0.5; done; printf '%s' "$r"; }
both() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(eng "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "${e#*Statement failed}" != "$e" ]; then echo "FAIL $1 - THE ENGINE RAISES: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-60)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
c() { both "$1" "SELECT COUNT(*) FROM $2;"; }
# both raise, and the same vector
raises() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(eng "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*Statement failed}" = "$e" ]; then echo "FAIL $1 - the ENGINE does not raise: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-70)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1. two tables, the key in the WHERE"
c "1 an indexed integer key (T.K = U.ID)"             "T A, U B WHERE A.K = B.ID"
c "1 ...the sides the other way round"                "T A, U B WHERE B.ID = A.K"
c "1 ...the tables the other way round"               "U B, T A WHERE A.K = B.ID"
c "1 the primary key of both"                         "T A, U B WHERE A.ID = B.ID"
c "1 an unindexed integer (T.G = U.Y, NULLs in Y)"    "T A, U B WHERE A.G = B.Y"
c "1 NULLs on both sides (T.X = U.Y)"                 "T A, U B WHERE A.X = B.Y"
c "1 text (T.S = U.NAME)"                             "T A, U B WHERE A.S = B.NAME"
c "1 scaled numerics of different scales (N = M)"     "T A, U B WHERE A.N = B.M"
c "1 an integer against a scaled numeric"             "T A, U B WHERE A.ID = B.M"
c "1 no alias at all"                                 "T, U WHERE T.K = U.ID"
c "1 an empty side"                                   "T A, E B WHERE A.K = B.ID"
c "1 ...the empty side first"                         "E B, T A WHERE A.K = B.ID"
c "1 a self join by the primary key"                  "U A, U B WHERE A.ID = B.ID"
c "1 a self join by a column with duplicates"         "U A, T B WHERE A.Y = B.G AND B.ID < 900"

echo "--- 2. residual conjuncts beside the key"
c "2 a filter on the outer"                           "T A, U B WHERE A.K = B.ID AND A.ID < 300"
c "2 a filter on the inner"                           "T A, U B WHERE A.K = B.ID AND B.Y > 600"
c "2 filters on both, the key last"                   "T A, U B WHERE A.G = 3 AND B.ID > 100 AND A.K = B.ID"
c "2 two keys (K = ID AND X = Y)"                     "T A, U B WHERE A.K = B.ID AND A.X = B.Y"
c "2 a key and an inequality across"                  "T A, U B WHERE A.K = B.ID AND A.ID > B.Y"
c "2 a conjunct no row passes"                        "T A, U B WHERE A.K = B.ID AND 1 = 0"
c "2 IS NULL on the inner's other column"             "T A, U B WHERE A.K = B.ID AND B.Y IS NULL"
c "2 a LIKE on the inner"                             "T A, U B WHERE A.K = B.ID AND B.NAME LIKE 'row 1%'"
c "2 an IN list on the outer"                         "T A, U B WHERE A.K = B.ID AND A.G IN (1, 5, 9)"
c "2 a subquery beside the key"                       "T A, U B WHERE A.K = B.ID AND A.ID IN (SELECT K FROM T WHERE G = 7)"

echo "--- 3. what must NOT be keyed answers the same"
c "3 an OR of two keys"                               "T A, U B WHERE (A.K = B.ID OR A.X = B.ID) AND A.ID < 400"
c "3 an expression key (K + 1 = ID)"                  "T A, U B WHERE A.K + 1 = B.ID AND A.ID < 400"
c "3 an inequality only"                              "T A, U B WHERE A.K < B.ID AND A.ID < 40 AND B.ID < 40"
c "3 no key at all: the product"                      "T A, U B WHERE A.ID < 30 AND B.ID < 30"
c "3 no WHERE: the product of two small sides"        "E A, U B"
c "3 the key under NOT"                               "T A, U B WHERE NOT (A.K = B.ID) AND A.ID < 20 AND B.ID < 20"
raises "3 text against an integer: the hash key reads strictly" "SELECT COUNT(*) FROM T A, U B WHERE A.S = B.ID;"
c "3 ...a text column of digits against an integer"   "T A, U B WHERE B.ID = CAST(A.ID AS VARCHAR(10)) AND A.ID < 500"

echo "--- 4. three and four tables"
c "4 a chain (A.K = B.ID AND B.Y = C.ID)"             "T A, U B, U C WHERE A.K = B.ID AND B.Y = C.ID"
c "4 a star (both keyed to A)"                        "T A, U B, U C WHERE A.K = B.ID AND A.X = C.ID"
c "4 the middle one has no key until the third"       "U B, U C, T A WHERE A.K = B.ID AND A.X = C.ID AND B.ID < 50 AND C.ID < 50"
c "4 four tables"                                     "T A, U B, U C, T D WHERE A.K = B.ID AND B.Y = C.ID AND D.ID = C.ID AND A.G = 2"
c "4 a comma beside an explicit JOIN"                 "T A JOIN U B ON A.K = B.ID, U C WHERE C.ID = B.Y"
c "4 a comma beside a LEFT JOIN"                      "U B LEFT JOIN T A ON A.ID = B.ID * 20, U C WHERE C.ID = B.Y"
c "4 ...the comma key on the padded side"             "U B LEFT JOIN E A ON A.ID = B.ID, U C WHERE C.ID = A.K"
c "4 CROSS JOIN spelled out"                          "T A CROSS JOIN U B WHERE A.K = B.ID AND A.G = 4"
c "4 a derived table as a side"                       "T A, (SELECT ID, Y FROM U WHERE ID > 300) B WHERE A.K = B.ID"
c "4 a view-like derived aggregate as a side"         "U B, (SELECT G, COUNT(*) C FROM T GROUP BY G) A WHERE A.G = B.ID"

echo "--- 5. the rows themselves, grouped and ordered"
both "5 the first rows, ordered" "SELECT FIRST 6 A.ID, B.ID, B.NAME FROM T A, U B WHERE A.K = B.ID ORDER BY A.ID DESC, B.ID;"
both "5 ordered by the inner" "SELECT FIRST 6 B.ID, A.ID FROM T A, U B WHERE A.K = B.ID AND A.G = 9 ORDER BY B.ID, A.ID;"
both "5 a GROUP BY over the join" "SELECT A.G, COUNT(*), SUM(B.M) FROM T A, U B WHERE A.K = B.ID AND A.G < 6 GROUP BY A.G ORDER BY 1;"
both "5 aggregates of both sides" "SELECT COUNT(*), MIN(A.ID), MAX(B.NAME), SUM(A.N), COUNT(B.Y) FROM T A, U B WHERE A.K = B.ID;"
both "5 DISTINCT inner keys" "SELECT COUNT(DISTINCT B.ID), COUNT(DISTINCT A.G) FROM T A, U B WHERE A.X = B.Y;"
both "5 SELECT * of a small result" "SELECT * FROM T A, U B WHERE A.K = B.ID AND A.ID IN (7, 4003) ORDER BY A.ID;"
both "5 a HAVING over it" "SELECT B.ID, COUNT(*) FROM T A, U B WHERE A.G = B.ID GROUP BY B.ID HAVING COUNT(*) > 59 ORDER BY 1 DESC ROWS 5;"
both "5 the join inside a subquery" "SELECT COUNT(*) FROM U WHERE ID IN (SELECT B.ID FROM T A, U B WHERE A.K = B.ID AND A.G = 11);"
both "5 the join inside a derived table" "SELECT COUNT(*), SUM(Q.S) FROM (SELECT A.ID AS S FROM T A, U B WHERE A.K = B.ID) Q;"
both "5 an UPDATE's WHERE reading it, rolled back" "UPDATE U SET Y = 1 WHERE ID IN (SELECT B.ID FROM T A, U B WHERE A.K = B.ID AND A.G = 12); SELECT COUNT(*) FROM U WHERE Y = 1; ROLLBACK;"

echo "--- 6. the server is alive and did not panic"
ran=$((ran + 1))
if kill -0 $srv 2>/dev/null && ! grep -aq 'panicked at' "/tmp/fc-serve-commajoin-$PORT.log"; then echo "OK   6 no panic in the server log"
else echo "FAIL 6 the server panicked or died"; fail=1; fi

echo "ran $ran checks"
# counted from a measured run: cells that silently disappear fail the gate
if [ "$ran" -lt 53 ]; then echo "FAIL only $ran checks ran; 53 were measured"; fail=1; fi
exit $fail
