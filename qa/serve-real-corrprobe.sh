#!/bin/bash
# serve-real-corrprobe.sh [port] - A CORRELATED SUBQUERY OVER A LARGE INNER
# SET, engine against this server.
#
# What it pins (2026-12-12): `EXISTS (SELECT 1 FROM T WHERE T.K = U.ID)` was
# REFUSED (*Dynamic SQL Error*) as soon as T held more than 4096 distinct
# keys - the membership the prepare folds it to was capped there - and the
# same for `U.ID IN (SELECT K FROM T)`. The cap is 32768 now, and the
# executor that then serves the statement no longer opens the inner
# relation whole for every outer row:
#   - an index key may be read from an OUTER row's field or expression
#     (`T.K = U.ID`, `T.ID = U.ID + 5000`);
#   - past the first few outer rows an EXISTS over a filtered relation is a
#     hash probe by the equality's inner side, the whole filter still
#     deciding every candidate;
#   - an IN over an invariant set is hashed once;
#   - and where the PREPARE evaluates the set, its thousands of ORed
#     equalities are answered as one integer, text or exact-numeric set
#     (section 5) - walked per row they took 5 s where the engine takes 0.1.
# So every cell here is a COUNT or a short ordered list the two must agree
# on, over inner sets on both sides of the old cap, keyed by an indexed
# integer, an unindexed one, a scaled numeric, text, an expression, with
# NULLs on either side, under NOT, with a residual filter, and with FEWER
# outer rows than the probe waits for (the per-row path) as well as more.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4693}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/corrprobe-eng-$PORT.fdb"; FC="$D/corrprobe-fc-$PORT.fdb"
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
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/corrprobe-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/corrprobe-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-corrprobe-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/corrprobe-build-$PORT.log"' EXIT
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
# A RECORDED REFUSAL: the engine answers, this server says it cannot - and
# the day it answers, this cell fails so the record is taken down
refused() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(eng "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ] || [ "${e#*Statement failed}" != "$e" ]; then echo "FAIL $1 [the engine did not answer: $e]"; fail=1
    elif [ "${c#*Dynamic SQL Error}" != "$c" ]; then echo "OK   RECORDED $1 (engine [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-40)], this server refuses)"
    elif [ "$c" = "$e" ]; then echo "FAIL $1 - NOW ANSWERED, and the same: make it a plain cell"; fail=1
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1. EXISTS, the inner keyed by an indexed column: past the old cap of 4096 keys"
c "1 EXISTS over T.K (6000 keys, indexed)"            "U WHERE EXISTS (SELECT 1 FROM T WHERE T.K = U.ID)"
c "1 ...over the primary key"                         "U WHERE EXISTS (SELECT 1 FROM T WHERE T.ID = U.ID)"
c "1 ...SELECT * inside"                              "U WHERE EXISTS (SELECT * FROM T WHERE T.K = U.ID)"
c "1 ...the sides the other way round"                "U WHERE EXISTS (SELECT 1 FROM T WHERE U.ID = T.K)"
c "1 ...NOT EXISTS"                                   "U WHERE NOT EXISTS (SELECT 1 FROM T WHERE T.K = U.ID + 5600)"
c "1 ...a key that is an expression over the outer"   "U WHERE EXISTS (SELECT 1 FROM T WHERE T.ID = U.ID * 9)"
c "1 ...with a residual filter"                       "U WHERE EXISTS (SELECT 1 FROM T WHERE T.K = U.ID AND T.G < 5)"
c "1 ...a residual that no row passes"                "U WHERE EXISTS (SELECT 1 FROM T WHERE T.K = U.ID AND T.G < 0)"
c "1 ...an outer filter beside it"                    "U WHERE U.ID > 650 AND EXISTS (SELECT 1 FROM T WHERE T.K = U.ID)"
c "1 ...under OR"                                     "U WHERE U.ID < 3 OR EXISTS (SELECT 1 FROM T WHERE T.K = U.ID AND T.G = 1)"
both "1 ...the rows, ordered" "SELECT FIRST 5 U.ID FROM U WHERE EXISTS (SELECT 1 FROM T WHERE T.K = U.ID AND T.G = 3) ORDER BY 1 DESC;"

echo "--- 2. EXISTS by a key no index serves: the probe"
c "2 an unindexed integer"                            "U WHERE EXISTS (SELECT 1 FROM T WHERE T.G = U.ID)"
c "2 text (6000 distinct)"                            "U WHERE EXISTS (SELECT 1 FROM T WHERE T.S = U.NAME)"
c "2 ...NOT EXISTS"                                   "U WHERE NOT EXISTS (SELECT 1 FROM T WHERE T.S = U.NAME)"
c "2 a scaled numeric against another scale"          "U WHERE EXISTS (SELECT 1 FROM T WHERE T.N = U.M)"
c "2 ...against an integer"                           "U WHERE EXISTS (SELECT 1 FROM T WHERE T.N = U.ID)"
c "2 a text key built from the outer"                 "U WHERE EXISTS (SELECT 1 FROM T WHERE T.S = 'row ' || U.ID)"
c "2 NULLs in the inner key"                          "U WHERE EXISTS (SELECT 1 FROM T WHERE T.X = U.ID)"
c "2 NULLs in the outer key"                          "U WHERE EXISTS (SELECT 1 FROM T WHERE T.G = U.Y)"
c "2 ...NOT EXISTS over both"                         "U WHERE NOT EXISTS (SELECT 1 FROM T WHERE T.X = U.Y)"
c "2 a residual beside the equality"                  "U WHERE EXISTS (SELECT 1 FROM T WHERE T.X = U.ID AND T.G > 90)"
c "2 an inequality residual on the outer"             "U WHERE EXISTS (SELECT 1 FROM T WHERE T.X = U.ID AND T.ID > U.ID * 8)"
c "2 the inner empty"                                 "U WHERE EXISTS (SELECT 1 FROM E WHERE E.K = U.ID)"
c "2 ...NOT EXISTS over the empty inner"              "U WHERE NOT EXISTS (SELECT 1 FROM E WHERE E.K = U.ID)"
c "2 the larger relation outside"                     "T WHERE EXISTS (SELECT 1 FROM U WHERE U.ID = T.G)"
c "2 ...by text"                                      "T WHERE EXISTS (SELECT 1 FROM U WHERE U.NAME = T.S)"
c "2 a self join"                                     "T WHERE EXISTS (SELECT 1 FROM T X WHERE X.K = T.ID AND X.G < 5)"

echo "--- 3. FEWER outer rows than the probe waits for: the per-row opening"
c "3 one outer row"                                   "U WHERE U.ID = 7 AND EXISTS (SELECT 1 FROM T WHERE T.S = U.NAME)"
c "3 five"                                            "U WHERE U.ID < 6 AND EXISTS (SELECT 1 FROM T WHERE T.G = U.ID)"
c "3 eight, nine and ten"                             "U WHERE U.ID BETWEEN 8 AND 10 AND EXISTS (SELECT 1 FROM T WHERE T.X = U.ID)"
c "3 exactly eight"                                   "U WHERE U.ID <= 8 AND EXISTS (SELECT 1 FROM T WHERE T.X = U.Y)"
c "3 exactly nine"                                    "U WHERE U.ID <= 9 AND NOT EXISTS (SELECT 1 FROM T WHERE T.X = U.Y)"

echo "--- 4. IN and its quantified kin over a large set"
c "4 IN over 6000 keys"                               "U WHERE U.ID IN (SELECT T.K FROM T)"
c "4 ...the large relation outside, itself inside"    "T WHERE ID IN (SELECT K FROM T)"
c "4 NOT IN (no NULL in the set)"                     "U WHERE U.ID NOT IN (SELECT T.K FROM T)"
c "4 NOT IN over a set holding NULL"                  "U WHERE U.ID NOT IN (SELECT T.X FROM T)"
c "4 IN over a set holding NULL"                      "U WHERE U.ID IN (SELECT T.X FROM T)"
c "4 a NULL outer value"                              "U WHERE U.Y IN (SELECT T.G FROM T)"
c "4 ...NOT IN"                                       "U WHERE U.Y NOT IN (SELECT T.G FROM T WHERE T.G < 50)"
c "4 a filtered set"                                  "T WHERE G IN (SELECT ID FROM U WHERE ID < 20)"
c "4 an empty set"                                    "T WHERE G IN (SELECT ID FROM U WHERE ID < 0)"
c "4 ...NOT IN the empty set"                         "T WHERE G NOT IN (SELECT ID FROM U WHERE ID < 0)"
c "4 scale against scale"                             "T WHERE N IN (SELECT M FROM U)"
c "4 an integer against a scaled set"                 "T WHERE G IN (SELECT M FROM U)"
c "4 text"                                            "T WHERE S IN (SELECT NAME FROM U)"
c "4 = ANY"                                           "T WHERE G = ANY (SELECT ID FROM U WHERE ID < 40)"
c "4 <> ALL"                                          "T WHERE G <> ALL (SELECT ID FROM U WHERE ID < 40)"
c "4 > ANY"                                           "T WHERE G > ANY (SELECT ID FROM U WHERE ID BETWEEN 90 AND 95)"
c "4 an expression on each side"                      "T WHERE G + 1 IN (SELECT ID - 1 FROM U WHERE ID BETWEEN 5 AND 9)"
# two memberships ANDed ARE a product (19 x 600 groups): past the
# multiplicative cap of 64, the prepare's normal form refuses
refused "4 two subqueries in one WHERE" "SELECT COUNT(*) FROM T WHERE G IN (SELECT ID FROM U WHERE ID < 20) AND X IN (SELECT Y FROM U);"
c "4 ...two small ones"                               "T WHERE G IN (SELECT ID FROM U WHERE ID < 6) AND X IN (SELECT Y FROM U WHERE ID < 9)"
both "4 the rows, ordered" "SELECT FIRST 4 ID, G FROM T WHERE G IN (SELECT ID FROM U WHERE ID BETWEEN 97 AND 99) ORDER BY ID DESC;"

echo "--- 5. a membership the prepare evaluates: thousands of keys as ONE set, not a list walked per row"
c "5 6000 integer keys against the primary key"       "T WHERE ID IN (SELECT K FROM T)"
c "5 ...NOT IN"                                       "T WHERE ID NOT IN (SELECT K FROM T WHERE K > 3000)"
c "5 ...a filter ANDed in front"                      "T WHERE G > 50 AND ID IN (SELECT K FROM T)"
c "5 ...and behind"                                   "T WHERE ID IN (SELECT K FROM T) AND G > 50"
c "5 ...a column holding NULLs"                       "T WHERE X IN (SELECT K FROM T)"
c "5 6000 scaled keys, the same scale"                "T WHERE N IN (SELECT N FROM T)"
c "5 a scaled column against integer keys"            "T WHERE N IN (SELECT ID FROM U)"
c "5 an integer column against scaled keys"           "T WHERE G IN (SELECT N FROM T)"
c "5 scale 1 against scale 2"                         "U WHERE M IN (SELECT N FROM T)"
c "5 ...NOT IN"                                       "U WHERE M NOT IN (SELECT N FROM T)"
c "5 5000 text keys"                                  "T WHERE S IN (SELECT S FROM T WHERE ID > 1000)"
c "5 text keys with trailing blanks"                  "U WHERE NAME IN (SELECT S || '   ' FROM T)"
c "5 ...NOT IN"                                       "U WHERE NAME NOT IN (SELECT S FROM T WHERE ID < 3000)"
c "5 under OR"                                        "T WHERE G = 3 OR ID IN (SELECT K FROM T WHERE K < 3000)"
c "5 NOT IN a large set holding NULL"                 "T WHERE ID NOT IN (SELECT X FROM T)"
c "5 NOT IN, the column holding NULLs"                "T WHERE X NOT IN (SELECT K FROM T WHERE K > 300)"
c "5 <> ALL over 3000 keys"                           "T WHERE ID <> ALL (SELECT K FROM T WHERE K < 3000)"
c "5 NOT IN 3000 text keys"                           "T WHERE S NOT IN (SELECT S FROM T WHERE ID > 3000)"
c "5 NOT IN scaled keys, a filter beside it"          "T WHERE N NOT IN (SELECT N FROM T WHERE ID > 3000) AND G < 50"
c "5 NOT (x IN ...)"                                  "T WHERE NOT (ID IN (SELECT K FROM T WHERE K > 3000))"
both "5 the rows, ordered" "SELECT FIRST 4 ID, N FROM T WHERE N IN (SELECT M FROM U WHERE ID > 690) ORDER BY ID DESC;"
both "5 a SUM over the kept rows" "SELECT SUM(ID), MIN(N), MAX(S) FROM T WHERE ID IN (SELECT K FROM T WHERE K BETWEEN 100 AND 4500);"

echo "--- 6. the server is alive and did not panic"
ran=$((ran + 1))
if kill -0 $srv 2>/dev/null && ! grep -aq 'panicked at' "/tmp/fc-serve-corrprobe-$PORT.log"; then echo "OK   6 no panic in the server log"
else echo "FAIL 6 the server panicked or died"; fail=1; fi

echo "ran $ran checks"
# counted from a measured run: cells that silently disappear fail the gate
if [ "$ran" -lt 75 ]; then echo "FAIL only $ran checks ran; 75 were measured"; fail=1; fi
exit $fail
