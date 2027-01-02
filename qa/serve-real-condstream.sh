#!/bin/bash
# WHAT IS EVALUATED AT OPEN, AND WHAT IS EVALUATED WHOLE.
#
# Two laws of the engine that a row-by-row, short-circuiting walk gets
# wrong - and gets wrong SILENTLY, by answering (and by updating and
# deleting) where the engine raises. Found by the 2026-12-12 re-measure:
# `DELETE FROM T WHERE ID > 0 OR 1/0 > 0` emptied a 64000-row table here.
#
# 1. THE CONDITIONAL STREAM (Optimizer::generateRetrieval,
#    Retrieval::matchBoolean). A conjunct `X OR C` whose X alternatives
#    all reach an index and whose C alternatives need no row is retrieved
#    as two streams, `PLAN (T NATURAL, T INDEX (..))`, and C is evaluated
#    ONCE AT OPEN to choose one - so C raises there, before any row and
#    whatever the rows hold. Measured on 6.0.0.2182:
#      - no index under X (a heap, `A <> 10`, `ID + 0 = 1`), or a third
#        alternative that is neither: no inversion, the OR is per row;
#      - an UNCONDITIONAL inversion beside it wins and the conditional
#        one is dropped (`A = 10 AND (ID = 1 OR 1/0 > 0)` answers; with
#        `B = 100`, `A <> 5` or `A IS NOT NULL` in its place it raises);
#      - of two conditional conjuncts the FIRST WRITTEN is kept;
#      - the condition is the OR of the invariant alternatives in
#        written order, stopping at the first TRUE.
# 2. THE IN LIST IS EVALUATED WHOLE (InListBoolNode::execute): every
#    item, not the items up to the first match. `1 IN (1, 1/0)` raises.
#
# Section 6 RECORDS what is still wrong: the conditional stream is not
# known behind a view or a derived table (no keys in hand there), and a
# bitmap OR fetches only its candidates where this server scans.
#
#   qa/serve-real-condstream.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4691}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/condstream-eng-$PORT.fdb"; FC="$D/condstream-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE P (ID INTEGER NOT NULL PRIMARY KEY, A INTEGER, B INTEGER, Z INTEGER);
CREATE INDEX IA ON P (A);
INSERT INTO P VALUES (1, 10, 100, 0);
INSERT INTO P VALUES (2, 20, 200, 1);
INSERT INTO P VALUES (3, 30, 300, 1);
CREATE TABLE ONE (ID INTEGER NOT NULL PRIMARY KEY, A INTEGER, B INTEGER, Z INTEGER);
CREATE INDEX OA ON ONE (A);
INSERT INTO ONE VALUES (1, 10, 100, 0);
CREATE TABLE E (ID INTEGER NOT NULL PRIMARY KEY, A INTEGER);
CREATE TABLE H (ID INTEGER, A INTEGER);
INSERT INTO H VALUES (1, 10);
CREATE TABLE W (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER);
INSERT INTO W VALUES (1, 0);INSERT INTO W VALUES (2, 0);INSERT INTO W VALUES (3, 0);
CREATE VIEW VP AS SELECT ID, A, B FROM ONE;
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/condstream-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/condstream-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-condstream-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/condstream-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v '^$' | sed -E 's/  */ /g; s/ *$//' | tr '\n' '|'; }
both() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-70)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# the same, and the engine's side must carry this text: a cell whose
# point is THE RAISE does not pass because both sides answered
raises() { # <label> <sql> [<what the engine's output must contain>]
    ran=$((ran + 1))
    local e c want="${3:-SQLSTATE = 22012}"
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "${e#*"$want"}" = "$e" ]; then echo "FAIL $1 - THE ENGINE DOES NOT RAISE [$want]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [raises]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# ...and its mirror: the engine must ANSWER (no SQLSTATE at all)
answers() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "${e#*SQLSTATE}" != "$e" ]; then echo "FAIL $1 - THE ENGINE RAISES: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-60)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# a RECORDED boundary: both sides pinned; a cell that starts to agree FAILS
rec() { # <label> <sql> <engine> <this server>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); e=${e#*SENTINEL|}; c=$(run "127.0.0.1/$PORT:$FC" "$2"); c=${c#*SENTINEL|}
    if [ "$e" != "$3" ]; then echo "FAIL $1 - THE ENGINE ANSWERS [$e], not the pinned [$3]"; fail=1
    elif [ "$c" = "$e" ]; then echo "FAIL $1 - now agrees; promote the cell"; fail=1
    elif [ "$c" != "$4" ]; then echo "FAIL $1 - this server answers [$c], not the recorded [$4]"; fail=1
    else echo "OK   $1 (recorded)"; fi
}
DZ='Statement failed, SQLSTATE = 22012|arithmetic exception, numeric overflow, or string truncation|-Integer divide by zero. The code attempted to divide an integer value by an integer divisor of zero.|'

echo "--- 1 the condition is evaluated AT OPEN: every row passes the indexed branch, and it raises"
raises "1 ID > 0 OR 1/0 > 0 (it answered all three rows)" "SELECT ID FROM P WHERE ID > 0 OR 1/0 > 0;"
raises "1 the invariant written first" "SELECT ID FROM P WHERE 1/0 > 0 OR ID > 0;"
raises "1 COUNT(*) (it counted 3)" "SELECT COUNT(*) FROM P WHERE ID > 0 OR 1/0 > 0;"
raises "1 MAX" "SELECT MAX(ID) FROM ONE WHERE ID = 1 OR 1/0 > 0;"
raises "1 ORDER BY the key" "SELECT ID FROM ONE WHERE ID = 1 OR 1/0 > 0 ORDER BY ID;"
raises "1 ORDER BY another column" "SELECT ID FROM ONE WHERE ID = 1 OR 1/0 > 0 ORDER BY A;"
raises "1 ROWS 1" "SELECT ID FROM ONE WHERE ID = 1 OR 1/0 > 0 ROWS 1;"
raises "1 a secondary index" "SELECT ID FROM ONE WHERE A = 10 OR 1/0 > 0;"
raises "1 BETWEEN" "SELECT ID FROM ONE WHERE ID BETWEEN 1 AND 2 OR 1/0 > 0;"
raises "1 IS NULL on the key" "SELECT ID FROM ONE WHERE ID IS NULL OR NOT (1/0 > 0);"
raises "1 an IN list as the indexed branch" "SELECT ID FROM ONE WHERE ID IN (1, 2) OR 1/0 > 0;"
raises "1 two indexed branches and the invariant" "SELECT ID FROM ONE WHERE ID = 1 OR A = 10 OR 1/0 > 0;"
raises "1 an invariant AND as the alternative" "SELECT ID FROM ONE WHERE ID = 1 OR (1/0 > 0 AND 1 = 1);"
raises "1 a conversion error is the condition's too" "SELECT ID FROM ONE WHERE ID = 1 OR CAST('x' AS INTEGER) = 1;" "SQLSTATE = 22018"
raises "1 over an EMPTY table" "SELECT ID FROM E WHERE ID = 1 OR 1/0 > 0;"
raises "1 no row passes the indexed branch" "SELECT ID FROM P WHERE ID > 5 OR 1/0 > 0;"

echo "--- 2 where there is no conditional stream the OR is per row, and short-circuits"
answers "2 a heap: no index, no inversion" "SELECT ID FROM H WHERE ID = 1 OR 1/0 > 0;"
answers "2 an expression on the key is not a match" "SELECT ID FROM ONE WHERE ID + 0 = 1 OR 1/0 > 0;"
answers "2 a third alternative that is neither indexed nor invariant" "SELECT ID FROM P WHERE A = 10 OR B > 0 OR 1/0 > 0;"
answers "2 an unindexed column" "SELECT ID FROM P WHERE B > 0 OR 1/0 > 0;"
answers "2 the invariant is row-dependent after all" "SELECT ID FROM P WHERE ID > 0 OR 1/(ID - ID) > 0;"
answers "2 the condition is TRUE: a full scan" "SELECT ID FROM P WHERE ID = 1 OR 1 = 1;"
answers "2 the condition is UNKNOWN: the index" "SELECT ID FROM P WHERE ID = 1 OR CAST(NULL AS INTEGER) > 0;"
answers "2 TRUE before the raise stops the OR" "SELECT ID FROM P WHERE ID = 1 OR 1 = 1 OR 1/0 > 0;"
raises  "2 ...and after it does not" "SELECT ID FROM P WHERE ID = 1 OR 1/0 > 0 OR 1 = 1;"
answers "2 a wholly invariant OR short-circuits" "SELECT ID FROM P WHERE 1 = 1 OR 1/0 > 0;"

echo "--- 3 beside other conjuncts: an unconditional inversion wins, the first conditional one is kept"
answers "3 A = 10 AND (ID = 1 OR 1/0 > 0): the index on A is taken" "SELECT ID FROM ONE WHERE A = 10 AND (ID = 1 OR 1/0 > 0);"
answers "3 A > 5 AND (..)" "SELECT ID FROM ONE WHERE A > 5 AND (ID = 1 OR 1/0 > 0);"
raises  "3 B = 100 AND (..): B has no index" "SELECT ID FROM ONE WHERE B = 100 AND (ID = 1 OR 1/0 > 0);"
raises  "3 A <> 5 AND (..): <> is not a match" "SELECT ID FROM ONE WHERE A <> 5 AND (ID = 1 OR 1/0 > 0);"
raises  "3 A IS NOT NULL AND (..)" "SELECT ID FROM ONE WHERE A IS NOT NULL AND (ID = 1 OR 1/0 > 0);"
raises  "3 two conditional conjuncts: the first written decides" "SELECT ID FROM ONE WHERE (ID = 1 OR 1/0 > 0) AND (A = 10 OR 1 = 1);"
answers "3 ...its mirror answers" "SELECT ID FROM ONE WHERE (ID = 1 OR 1 = 1) AND (A = 10 OR 1/0 > 0);"

echo "--- 4 THE WRITES: nothing is updated, nothing is deleted"
raises "4 UPDATE .. WHERE ID > 0 OR 1/0 > 0 (it updated every row)" "UPDATE W SET V = 9 WHERE ID > 0 OR 1/0 > 0;"
both   "4 ...and no row changed" "SELECT ID, V FROM W ORDER BY ID;"
raises "4 DELETE .. WHERE ID > 0 OR 1/0 > 0 (it deleted every row)" "DELETE FROM W WHERE ID > 0 OR 1/0 > 0;"
both   "4 ...and every row is still there" "SELECT COUNT(*) FROM W;"
both   "4 CONTROL an UPDATE the condition lets through" "UPDATE W SET V = 5 WHERE ID = 1 OR 1 = 0; SELECT ID, V FROM W ORDER BY ID;"

echo "--- 5 an IN list is evaluated WHOLE"
raises "5 1 IN (1, 1/0) (it answered: the first item matched)" "SELECT ID FROM P WHERE 1 IN (1, 1/0);"
raises "5 the raising item first" "SELECT ID FROM P WHERE 1 IN (1/0, 1);"
raises "5 over an EMPTY table" "SELECT ID FROM E WHERE 1 IN (1, 1/0);"
raises "5 an unindexed column: B IN (100, 1/0)" "SELECT ID FROM ONE WHERE B IN (100, 1/0);"
raises "5 the key column: ID IN (1, 1/0)" "SELECT ID FROM ONE WHERE ID IN (1, 1/0);"
raises "5 a row-dependent item: 1 IN (1, 1/Z) over Z = 0" "SELECT ID FROM ONE WHERE 1 IN (1, 1/Z);"
raises "5 ID IN (1, 1/Z)" "SELECT ID FROM ONE WHERE ID IN (1, 1/Z);"
answers "5 CONTROL a row-dependent item that does not raise" "SELECT ID FROM ONE WHERE 1 IN (1, 1/ID);"
raises "5 NOT IN" "SELECT ID FROM P WHERE 1 NOT IN (2, 1/0);"
raises "5 beside another conjunct" "SELECT ID FROM P WHERE ID = 1 AND 1 IN (1, 1/0);"
raises "5 as the invariant of a conditional stream" "SELECT ID FROM ONE WHERE ID = 1 OR 1 IN (1, 1/0);"
raises "5 a CAST item" "SELECT ID FROM ONE WHERE B IN (100, CAST('x' AS INTEGER));" "SQLSTATE = 22018"
answers "5 CONTROL a plain list" "SELECT ID FROM P WHERE ID IN (1, 3) ORDER BY ID;"
answers "5 CONTROL arithmetic items that do not raise" "SELECT ID FROM P WHERE ID IN (1 + 1, 6 / 2) ORDER BY ID;"

echo "--- 6 RECORDED: where the retrieval's keys are not in hand"
rec "6 RECORDED through a view (the engine's plan is conditional under it)" \
    "SELECT ID FROM VP WHERE ID = 1 OR 1/0 > 0;" " ID|============|$DZ" ' ID|============| 1|'
rec "6 RECORDED through a derived table" \
    "SELECT ID FROM (SELECT ID FROM ONE) X WHERE ID = 1 OR 1/0 > 0;" " ID|============|$DZ" ' ID|============| 1|'
# (an index serves both sides since v0.5.105, crates/exe/src/bands.rs)
answers "6 a bitmap OR fetches only its candidates: ID = 1 OR (1/0 > 0 AND A = 10) never reaches row 2" \
    "SELECT ID FROM P WHERE ID = 1 OR (1/0 > 0 AND A = 10);"

echo "--- panic check"
ran=$((ran + 1))
if grep -aq 'panicked at' "/tmp/fc-serve-condstream-$PORT.log"; then echo "FAIL the server PANICKED"; fail=1
elif ! kill -0 $srv 2>/dev/null; then echo "FAIL the server is gone"; fail=1
else echo "OK   no panic and the server is still up"; fi
echo "ran $ran checks"
# the floor is the MEASURED count on the 2026-12-12 binary
if [ "$ran" -lt 56 ]; then echo "FAIL only $ran checks ran (floor 56) - cells went missing"; fail=1; fi
exit $fail
