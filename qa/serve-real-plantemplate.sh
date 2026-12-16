#!/bin/bash
# A PLAN THAT READ ROWS, PREPARED AGAIN AFTER THE ROWS CHANGED.
#
# The interpreter's planner folds a subquery at prepare - a correlated
# EXISTS or an IN (SELECT ..) becomes a lookup table built from the inner
# table's rows - so such a plan is never kept in the statement cache
# (stmc.rs, PLAN_READ_ROWS). It was planned again at EVERY prepare, which
# was two thirds of a correlated EXISTS that the BLR route then answered
# on its own, reading the rows itself. Since 2026-12-16 the first plan of
# such a text is kept as a TEMPLATE (`plan_or_template`): a later prepare
# of the same text under the same schema takes it for the describe, the
# route serves the statement, and where the route declines the plan is
# made again before the interpreter reads its rows (`replan_template`).
#
# What this pins: every count below follows the rows as they are at that
# statement, in ONE session (one attachment, one statement cache), on
# both servers - for a statement the route serves (a column list) and for
# one it declines (a literal in the select list, text in the NONE
# attachment's set), whose answer would be the FIRST prepare's rows if
# the template were read.
#
#   qa/serve-real-plantemplate.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4697}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/plantemplate-eng-$PORT.fdb"; FC="$D/plantemplate-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE O (ID INTEGER NOT NULL PRIMARY KEY, G INTEGER);
CREATE TABLE I (ID INTEGER NOT NULL PRIMARY KEY, K INTEGER, V INTEGER);
CREATE INDEX IK ON I (K);
INSERT INTO O VALUES (1, 10);INSERT INTO O VALUES (2, 20);INSERT INTO O VALUES (3, 30);INSERT INTO O VALUES (4, 40);
INSERT INTO I VALUES (1, 1, 100);INSERT INTO I VALUES (2, 2, 200);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/plantemplate-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/plantemplate-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-plantemplate-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/plantemplate-build-$PORT.log"' EXIT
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

EX="SELECT COUNT(*) AS N FROM O WHERE EXISTS (SELECT 1 FROM I WHERE I.K = O.ID);"
EXL="SELECT 'n=' || COUNT(*) AS N FROM O WHERE EXISTS (SELECT 1 FROM I WHERE I.K = O.ID);"
IN="SELECT COUNT(*) AS N FROM O WHERE ID IN (SELECT K FROM I WHERE V > 0);"
INL="SELECT 'n=' || COUNT(*) AS N FROM O WHERE ID IN (SELECT K FROM I WHERE V > 0);"
ROWS="SELECT O.ID, O.G FROM O WHERE EXISTS (SELECT 1 FROM I WHERE I.K = O.ID) ORDER BY O.ID;"

echo "--- 1 a correlated EXISTS, the same text prepared after each change"
both "1 served by the route" "$EX
INSERT INTO I VALUES (3, 3, 300);
$EX
DELETE FROM I WHERE K = 1;
$EX
UPDATE I SET K = 4 WHERE K = 2;
$EX
DELETE FROM I;
$EX
ROLLBACK;
$EX" "N|2|N|3|N|2|N|2|N|0|N|2"
both "1 declined by the route (a literal in the list)" "$EXL
INSERT INTO I VALUES (3, 3, 300);
$EXL
DELETE FROM I WHERE K = 1;
$EXL
DELETE FROM I;
$EXL
ROLLBACK;
$EXL" "n=2|N|n=3|N|n=2|N|n=0|N|n=2"

echo "--- 2 an IN (SELECT ..), the same way"
both "2 served by the route" "$IN
UPDATE I SET V = 0 WHERE K = 1;
$IN
INSERT INTO I VALUES (3, 4, 1);
$IN
ROLLBACK;
$IN" "N|2|N|1|N|2|N|2"
both "2 declined by the route" "$INL
UPDATE I SET V = 0 WHERE K = 1;
$INL
INSERT INTO I VALUES (3, 4, 1);
$INL
ROLLBACK;
$INL" "n=2|N|n=1|N|n=2|N|n=2"

echo "--- 3 the rows themselves, and a commit between the prepares"
both "3 the matching rows follow" "$ROWS
INSERT INTO I VALUES (3, 3, 300);
COMMIT;
$ROWS
DELETE FROM I WHERE K = 3;
COMMIT;
$ROWS"

echo "--- 4 a schema change between the prepares: the template goes with the old schema"
both "4 a column added to the inner table" "$EX
ALTER TABLE I ADD W INTEGER;
COMMIT;
INSERT INTO I VALUES (3, 3, 300, 1);
$EX
ROLLBACK;
$EX"

echo "plantemplate: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
