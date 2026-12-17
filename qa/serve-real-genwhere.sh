#!/bin/bash
# A WHERE THAT DRAWS A GENERATOR DRAWS IT PER ROW, AS THE ROW IS TESTED.
#
# `GEN_ID(g, n)` in a WHERE was refused (a bare 42000) in SELECT, UPDATE
# and DELETE alike. The engine evaluates the boolean once per scanned
# row, lazily - an AND's right side only after a TRUE left, an OR's
# only after a FALSE one, a CASE branch only when taken - and every
# evaluation draws. The draws are not transactional: a ROLLBACK keeps
# them, and so does a statement that raises on a later row (measured on
# 2182: `UPDATE .. WHERE GEN_ID(G, 1) > 0 AND 100 / V > 0` with V = 0 on
# the second row is 22012 and leaves G at 2).
#
# Refused here (section 4): a drawing WHERE on an INDEXED relation (the
# engine keys the index with one draw and re-tests the row with another:
# `DELETE FROM TP WHERE ID = GEN_ID(G, 1)` over a primary key draws 2 and
# deletes nothing, where a natural walk deletes every row), a select list
# drawing the WHERE's own generator with no sort between them (the
# engine interleaves the two row by row), and an aggregate over a
# drawing WHERE.
#
#   qa/serve-real-genwhere.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4702}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/genwhere-eng-$PORT.fdb"; FC="$D/genwhere-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER, V INTEGER);
INSERT INTO T VALUES (1, 1);
INSERT INTO T VALUES (2, 0);
INSERT INTO T VALUES (3, 3);
INSERT INTO T VALUES (4, 4);
CREATE TABLE K (ID INTEGER PRIMARY KEY, V INTEGER);
INSERT INTO K SELECT ID, V FROM T;
CREATE SEQUENCE G1; CREATE SEQUENCE G2; CREATE SEQUENCE G3; CREATE SEQUENCE G4;
CREATE SEQUENCE G5; CREATE SEQUENCE G6; CREATE SEQUENCE G7; CREATE SEQUENCE G8;
CREATE SEQUENCE G9; CREATE SEQUENCE H9; CREATE SEQUENCE R1; CREATE SEQUENCE R2;
CREATE SEQUENCE S1 INCREMENT BY 3; CREATE SEQUENCE S2;
CREATE TABLE UW (ID INTEGER, V INTEGER NOT NULL, W INTEGER CHECK (W < 3));
INSERT INTO UW VALUES (1, 1, 0); INSERT INTO UW VALUES (2, 2, 0); INSERT INTO UW VALUES (3, 3, 0);
CREATE SEQUENCE W1; CREATE SEQUENCE W2; CREATE SEQUENCE W3;
CREATE TABLE TX (ID INTEGER, NEXT INTEGER);
INSERT INTO TX VALUES (1, 5); INSERT INTO TX VALUES (2, 6); INSERT INTO TX VALUES (3, 7);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/genwhere-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/genwhere-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-genwhere-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/genwhere-build-$PORT.log"' EXIT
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
refused() { # <label> <sql> <what the engine's answer must contain>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "NEWS $1 - IT AGREES NOW [$e]; promote the cell"; fail=1
    elif [ "${c#*Dynamic SQL Error}" != "$c" ]; then echo "OK   RECORDED $1 (refused here)"
    else echo "DIFF $1 - neither the engine's answer nor a refusal"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1 a SELECT draws once per scanned row"
both "1 every row passes; the generator after it" "SELECT ID FROM T WHERE GEN_ID(G1, 1) > 0 ORDER BY ID;
SELECT GEN_ID(G1, 0) AS G FROM RDB\$DATABASE;" "ID|1|2|3|4|G|4"
both "1 the draw decides the row: 5..8 drawn, 7 and 8 kept" "SELECT GEN_ID(G2, 4) FROM RDB\$DATABASE;
SELECT ID FROM T WHERE GEN_ID(G2, 1) > 6;
SELECT GEN_ID(G2, 0) AS G FROM RDB\$DATABASE;" "ID|3|4|G|8"
both "1 a NEXT draw of a negative step" "SELECT ID FROM T WHERE GEN_ID(G3, -2) < -4;
SELECT GEN_ID(G3, 0) AS G FROM RDB\$DATABASE;" "G|-8"
both "1 NEXT VALUE FOR draws by the sequence's own increment (and the first draw is its start)" "SELECT ID FROM TX WHERE NEXT VALUE FOR S1 > 4;
SELECT GEN_ID(S1, 0) AS G FROM RDB\$DATABASE;" "ID|3|G|7"
both "1 ...in a DELETE and an UPDATE; a column named NEXT is still a column" "DELETE FROM TX WHERE ID = 2 AND NEXT VALUE FOR S2 > 0;
SELECT ID FROM TX WHERE NEXT > 5;
UPDATE TX SET NEXT = NEXT + 1 WHERE NEXT VALUE FOR S2 < 3;
SELECT * FROM TX;
SELECT GEN_ID(S2, 0) AS G FROM RDB\$DATABASE;
ROLLBACK;" "ID NEXT|1 6|3 7|G|3"
echo "--- 2 laziness: only what the boolean evaluates draws"
both "2 an AND's right side after a TRUE left; an OR's after a FALSE left; a CASE branch when taken" "SELECT ID FROM T WHERE ID > 2 AND GEN_ID(G4, 1) > 0;
SELECT GEN_ID(G4, 0) AS G FROM RDB\$DATABASE;
SELECT ID FROM T WHERE V = 0 OR GEN_ID(G4, 10) > 30;
SELECT GEN_ID(G4, 0) AS G FROM RDB\$DATABASE;
SELECT ID FROM T WHERE CASE WHEN ID > 3 THEN GEN_ID(G4, 100) ELSE 0 END > 0;
SELECT GEN_ID(G4, 0) AS G FROM RDB\$DATABASE;" "G|132"
echo "--- 3 the draws outlive the statement"
both "3 an UPDATE that raises on its second row keeps both draws" "UPDATE T SET V = V WHERE GEN_ID(G6, 1) > 0 AND 100 / V > 0;
SELECT GEN_ID(G6, 0) AS G FROM RDB\$DATABASE;" "G|2"
both "3 a DELETE that deletes nothing drew for every row; a ROLLBACK keeps the draws" "DELETE FROM T WHERE GEN_ID(G7, 1) < 0;
ROLLBACK;
SELECT GEN_ID(G7, 0) AS G FROM RDB\$DATABASE;
SELECT COUNT(*) AS N FROM T;" "G|4|N|4"
# ...AND A WRITE THAT RAISES STOPS THE DRAWS AT ITS ROW: the engine tests
# and writes row by row, so the rows after the failing one are never
# compared (this server drew for every row first, then wrote)
both "3 an UPDATE whose NOT NULL fails at the second kept row: two draws, not three" "UPDATE UW SET V = NULLIF(ID, 2) WHERE GEN_ID(W1, 1) > 0;
SELECT GEN_ID(W1, 0) AS G FROM RDB\$DATABASE;" "G|2"
both "3 ...a CHECK failing at the third: three" "UPDATE UW SET W = ID WHERE GEN_ID(W2, 1) > 0;
SELECT GEN_ID(W2, 0) AS G FROM RDB\$DATABASE;" "G|3"
both "3 ...a column compared with the draw (the collecting walk), failing at its first kept row" "UPDATE UW SET V = NULL WHERE ID < GEN_ID(W3, 1) + 1;
SELECT GEN_ID(W3, 0) AS G FROM RDB\$DATABASE;"
both "3 a sort between: the filter draws first, the select list after the sort" "SELECT ID, GEN_ID(G8, 1) AS P FROM T WHERE GEN_ID(G8, 1) > 0 ORDER BY ID DESC;
SELECT GEN_ID(G8, 0) AS G FROM RDB\$DATABASE;" "ID P|4 5|3 6|2 7|1 8|G|8"
both "3 the select list drawing ANOTHER generator beside it" "SELECT ID, GEN_ID(H9, 1) AS P FROM T WHERE GEN_ID(G9, 1) > 2;
SELECT GEN_ID(G9, 0) AS G, GEN_ID(H9, 0) AS H FROM RDB\$DATABASE;" "G H|4 2"
echo "--- 4 RECORDED: refused here, never answered wrong"
refused "4 the select list drawing the WHERE's generator with no sort between (interleaved per row there)" "SELECT ID, GEN_ID(R1, 0) AS W FROM T WHERE GEN_ID(R1, 1) > 0 AND MOD(ID, 2) = 0;" "ID W|2 2|4 4"
refused "4 an INDEXED relation: the engine keys the index with one draw and re-tests the row with another" "SELECT ID FROM K WHERE ID = GEN_ID(G5, 1);
SELECT GEN_ID(G5, 0) AS G FROM RDB\$DATABASE;" "G|2"
refused "4 ...the DELETE spelling (a natural walk would delete every row; the engine none)" "DELETE FROM K WHERE ID = GEN_ID(R1, 1);
SELECT COUNT(*) AS N FROM K;
ROLLBACK;" "N|4"
refused "4 an aggregate over a drawing WHERE" "SELECT COUNT(*) AS N FROM T WHERE GEN_ID(R2, 1) > 0;" "N|4"

echo "genwhere: $ran cells"
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
