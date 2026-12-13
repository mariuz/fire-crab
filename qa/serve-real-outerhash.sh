#!/bin/bash
# serve-real-outerhash.sh [port] - AN OUTER JOIN MEETS ITS BUCKET, and a
# join COUNT(*) WAITS FOR ITS PARAMETERS; engine against this server.
#
# What it pins (2026-12-13):
#  - `T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50` walked every pair of
#    the two tables in the BLR executor (15 s over 20000 x 2000 rows, the
#    engine 6 ms): only the INNER arm hashed its step. LEFT, RIGHT and FULL
#    hash the side that is not driving by the ON's crossing equality now,
#    and the whole ON still decides each candidate pair.
#  - `SELECT COUNT(*) FROM a JOIN b ON .. WHERE x > ?` was refused ("Dynamic
#    SQL Error"): the count was taken at prepare, before any value was
#    bound. It folds at fetch, so the `?` is answered.
# So the cells are the answers that must not move: every outer kind with a
# residual ON term on either side, NULL keys, text and mixed-scale keys,
# keys that cannot hash together, chains, the padded rows themselves - and
# the parameterised counts with their NULL, conversion and typing cases.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4696}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/outerhash-eng-$PORT.fdb"; FC="$D/outerhash-fc-$PORT.fdb"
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
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/outerhash-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/outerhash-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-outerhash-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/outerhash-build-$PORT.log"' EXIT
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


node -e 'require("node-firebird")' 2>/dev/null || { echo "SKIP node-firebird not resolvable"; exit 0; }
. "$(dirname "$0")/noderun.sh"
nr_open "p$REAL" "$REAL" "$ENG"; nr_open "p$PORT" "$PORT" "$FC"
trap 'nr_close_all; kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/outerhash-build-$PORT.log"' EXIT
# one prepared statement with bound values, on both sides
par() { # <label> <sql> <json args>
    ran=$((ran + 1))
    local e c
    e=$(nr_ask "p$REAL" qmsg "$2" "$3"); c=$(nr_ask "p$PORT" qmsg "$2" "$3")
    if [ -z "$e" ] || [ "${e#CONN_ERR}" != "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "$e" | cut -c1-60)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1. LEFT: the ON carries a key and something else"
c "1 a residual on the inner side"                 "T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50"
c "1 ...counted where it matched"                  "T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50 WHERE B.ID IS NOT NULL"
c "1 ...and where it did not"                      "T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50 WHERE B.ID IS NULL"
c "1 a residual on the outer side"                 "T A LEFT JOIN U B ON A.K = B.ID AND A.G = 7 WHERE B.ID IS NOT NULL"
c "1 the residual FIRST, the key last"             "T A LEFT JOIN U B ON B.M > 100 AND A.K = B.ID WHERE B.ID IS NOT NULL"
c "1 a WHERE on the outer side above it"           "T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50 WHERE A.ID > 5000"
c "1 the key alone"                                "T A LEFT JOIN U B ON A.K = B.ID WHERE B.ID IS NOT NULL"
c "1 an unindexed key with NULLs (G = Y)"          "T A LEFT JOIN U B ON A.G = B.Y AND B.ID > 3 WHERE B.ID IS NOT NULL"
c "1 NULLs on both sides (X = Y)"                  "T A LEFT JOIN U B ON A.X = B.Y WHERE B.ID IS NULL"
c "1 text (S = NAME)"                              "T A LEFT JOIN U B ON A.S = B.NAME AND B.ID > 10 WHERE B.ID IS NOT NULL"
c "1 scaled numerics of different scales (N = M)"  "T A LEFT JOIN U B ON A.N = B.M AND A.G < 50 WHERE B.ID IS NOT NULL"
c "1 an integer against a scaled numeric"          "T A LEFT JOIN U B ON A.ID = B.M WHERE B.ID IS NOT NULL"
c "1 an expression key (K + 1 = ID)"               "T A LEFT JOIN U B ON A.K + 1 = B.ID AND B.Y IS NOT NULL WHERE B.ID IS NOT NULL"
c "1 two keys (K = ID AND X = Y)"                  "T A LEFT JOIN U B ON A.K = B.ID AND A.X = B.Y WHERE B.ID IS NOT NULL"
c "1 an OR beside the key: no bucket decides it"   "T A LEFT JOIN U B ON A.K = B.ID OR (A.ID = 1 AND B.ID = 2) WHERE B.ID IS NOT NULL"
c "1 an empty inner side"                          "T A LEFT JOIN E B ON A.K = B.ID AND B.K > 0"
c "1 an empty outer side"                          "E A LEFT JOIN U B ON A.K = B.ID AND B.ID > 0"
both "1 the padded and the matched rows themselves" "SELECT A.ID, B.ID, B.NAME FROM T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 300 WHERE A.ID BETWEEN 40 AND 60 ORDER BY A.ID;"
both "1 aggregates over the padding"                "SELECT COUNT(*), COUNT(B.ID), SUM(B.M), MIN(A.ID), MAX(B.NAME) FROM T A LEFT JOIN U B ON A.K = B.ID AND B.Y IS NOT NULL;"
both "1 grouped"                                    "SELECT A.G, COUNT(B.ID) FROM T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 350 GROUP BY A.G ORDER BY 2 DESC, 1 ROWS 6;"

echo "--- 2. RIGHT and FULL"
c "2 RIGHT, a residual on the preserved side"      "U B RIGHT JOIN T A ON A.K = B.ID AND A.G = 7"
c "2 RIGHT, counted where it matched"              "U B RIGHT JOIN T A ON A.K = B.ID AND B.ID < 50 WHERE B.ID IS NOT NULL"
c "2 RIGHT, the small side preserved"              "T A RIGHT JOIN U B ON A.K = B.ID AND A.G = 7 WHERE A.ID IS NULL"
c "2 RIGHT over NULL keys"                         "T A RIGHT JOIN U B ON A.X = B.Y WHERE A.ID IS NULL"
c "2 FULL"                                         "T A FULL JOIN U B ON A.K = B.ID AND B.ID < 50"
c "2 FULL, the unmatched left rows"                "T A FULL JOIN U B ON A.K = B.ID AND B.ID < 50 WHERE B.ID IS NULL"
c "2 FULL, the unmatched right rows"               "T A FULL JOIN U B ON A.K = B.ID AND B.ID < 50 WHERE A.ID IS NULL"
c "2 FULL over text"                               "T A FULL JOIN U B ON A.S = B.NAME"
c "2 FULL over NULL keys on both sides"            "T A FULL JOIN U B ON A.X = B.Y AND A.G = 3"
both "2 RIGHT rows, ordered"                        "SELECT B.ID, A.ID FROM T A RIGHT JOIN U B ON A.K = B.ID AND A.G < 2 WHERE B.ID < 20 ORDER BY 1, 2;"
both "2 FULL aggregates"                            "SELECT COUNT(*), COUNT(A.ID), COUNT(B.ID), SUM(B.Y) FROM T A FULL JOIN U B ON A.G = B.Y AND A.ID < 500;"

echo "--- 3. chains, and keys that do not hash together"
c "3 LEFT then LEFT"                               "T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 400 LEFT JOIN U C ON B.Y = C.ID AND C.ID > 5 WHERE C.ID IS NOT NULL"
c "3 INNER then LEFT"                              "T A JOIN U B ON A.K = B.ID LEFT JOIN T C ON C.ID = B.Y AND C.G = 3 WHERE C.ID IS NULL"
c "3 LEFT then INNER"                              "T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 400 JOIN U C ON C.ID = A.G"
c "3 a key naming two earlier tables"              "T A JOIN U B ON A.K = B.ID LEFT JOIN U C ON C.ID = A.G + B.ID AND C.Y IS NOT NULL WHERE C.ID IS NOT NULL"
c "3 LEFT over a derived table"                    "T A LEFT JOIN (SELECT ID, Y FROM U WHERE ID < 100) B ON A.K = B.ID AND B.Y > 3 WHERE B.ID IS NOT NULL"
c "3 an integer key against digits in text"        "U A LEFT JOIN (SELECT ID, CAST(ID AS VARCHAR(10)) AS TX FROM U) B ON A.ID = B.TX AND B.ID < 9 WHERE B.ID IS NOT NULL"
raises "3 an integer key against text that is no number" "SELECT COUNT(*) FROM T A LEFT JOIN U B ON A.K = B.NAME AND B.ID < 50;"
raises "3 a raising residual beside the key"       "SELECT COUNT(*) FROM T A LEFT JOIN U B ON A.K = B.ID AND B.NAME = 5;"
c "3 a raising residual no candidate pair reaches" "E A LEFT JOIN U B ON A.K = B.ID AND B.NAME = 5"

echo "--- 4. COUNT(*) over a join, its WHERE or ON holding a ?"
J="SELECT COUNT(*) FROM T A JOIN U B ON A.K = B.ID"
par "4 one ? in the WHERE"                "$J WHERE A.ID > ?" '[3000]'
par "4 ...bound again, another value"     "$J WHERE A.ID > ?" '[5990]'
par "4 two, one a side"                   "$J WHERE A.ID > ? AND B.ID < ?" '[3000,50]'
par "4 a NULL bound"                      "$J WHERE A.ID > ?" '[null]'
par "4 a ? in the ON"                     "$J AND B.ID < ? WHERE A.ID > ?" '[50,3000]'
par "4 a LEFT join, ? in the ON"          "SELECT COUNT(*) FROM T A LEFT JOIN U B ON A.K = B.ID AND B.ID < ? WHERE A.ID > ?" '[50,5000]'
par "4 a RIGHT join, ? in the ON"         "SELECT COUNT(*) FROM U B RIGHT JOIN T A ON A.K = B.ID AND B.ID < ? WHERE A.ID > ?" '[50,5000]'
par "4 a FULL join, ? in the ON"          "SELECT COUNT(*) FROM T A FULL JOIN U B ON A.K = B.ID AND B.ID < ?" '[50]'
par "4 a comma join"                      "SELECT COUNT(*) FROM T A, U B WHERE A.K = B.ID AND A.ID > ?" '[3000]'
par "4 text"                              "$J WHERE A.S = ?" '["row 7"]'
par "4 text no row carries"               "$J WHERE A.S = ?" '["x"]'
par "4 text bound to an integer column: it raises" "$J WHERE A.ID > ?" '["abc"]'
par "4 digits in text bound to an integer column"  "$J WHERE A.ID > ?" '["5990"]'
par "4 the ? against a literal"           "$J WHERE ? = 1" '[1]'
par "4 ...and false"                      "$J WHERE ? = 1" '[2]'
par "4 BETWEEN ? AND ?"                   "$J WHERE A.ID BETWEEN ? AND ?" '[5,5000]'
par "4 IN (?, ?)"                         "$J WHERE B.ID IN (?, ?)" '[5,6]'
par "4 a scaled numeric"                  "$J WHERE A.N > ?" '[7000.5]'
par "4 IS NOT DISTINCT FROM ?"            "$J WHERE A.X IS NOT DISTINCT FROM ?" '[null]'
par "4 three tables"                      "SELECT COUNT(*) FROM T A JOIN U B ON A.K = B.ID JOIN U C ON C.ID = A.G WHERE C.ID > ? AND A.ID < ?" '[40,3000]'
par "4 no ? at all, beside them"          "$J WHERE A.ID > 3000" '[]'

echo "--- 5. the server is alive and did not panic"
ran=$((ran + 1))
if kill -0 $srv 2>/dev/null && ! grep -aq 'panicked at' "/tmp/fc-serve-outerhash-$PORT.log"; then echo "OK   5 no panic in the server log"
else echo "FAIL 5 the server panicked or died"; fail=1; fi
nr_close_all

echo "ran $ran checks"
# counted from a measured run: cells that silently disappear fail the gate
if [ "$ran" -lt 62 ]; then echo "FAIL only $ran checks ran; 62 were measured"; fail=1; fi
exit $fail
