#!/bin/bash
# A SELECTABLE PROCEDURE BESIDE OTHER SELECT ITEMS AND OTHER FROM ITEMS.
#
# Measured on 2182, each refused here before:
# - `SELECT 'point' MSG, P.* FROM P1 P` - a qualified star over a
#   procedure is its output parameters ([expand_qualified_stars]);
# - a procedure as a JOIN side or a comma-list item, with or without
#   arguments, on either side - read as a derived table over the call
#   ([splice_procedure_refs], [splice_procedure_calls_text]); a procedure
#   on the RIGHT of a join was never run before the fetch
#   ([materialise_procedures] / [plan_has_procselect] walked the join's
#   base only), which also failed for the derived-table spelling.
#
# A call taking a preceding stream's column (`S1 S JOIN GEN(S.ID) G`) is
# an implicit LATERAL on the engine: respelled as one here
# ([splice_lateral_call]) and run per outer row with the session
# ([materialise_lateral_procs]) - section 3; grouped, FIRST, DISTINCT
# and inside a derived table too, the nested LATERAL run with the
# session at the fetch ([materialise_nested_lateral_procs]) - section 4.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-procjoin.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4791}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/procjoin-eng-$PORT.fdb"; FC="$D/procjoin-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
INSERT INTO S1 VALUES (1, 'a');
INSERT INTO S1 VALUES (2, 'b');
INSERT INTO S1 VALUES (9, 'z');
SET TERM ^;
CREATE PROCEDURE P1 RETURNS (X INTEGER) AS BEGIN X = 7; SUSPEND; X = 8; SUSPEND; END^
CREATE PROCEDURE GEN (N INTEGER) RETURNS (K INTEGER, R VARCHAR(5)) AS BEGIN K = 1; WHILE (K <= N) DO BEGIN R = 'r' || K; SUSPEND; K = K + 1; END END^
CREATE PROCEDURE PE RETURNS (X INTEGER) AS BEGIN X = 1; SUSPEND; X = 1 / 0; SUSPEND; END^
SET TERM ;^
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/procjoin-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/procjoin-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-procjoin-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/procjoin-build-$PORT.log"' EXIT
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
}
refused() { # <label> <script>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *"Statement failed"*) echo "FAIL $1 - the engine refuses too: [$e]"; fail=1; return ;; esac
    case "$c" in *"Statement failed"*) echo "OK   RECORDED $1 (refused here; the engine answers)" ;; *) echo "DIFF $1 answered here: [$c]"; fail=1 ;; esac
}

echo "--- 1 a star over a procedure beside other items"
both "1 a literal beside P.*" "SELECT 'point' MSG, P.* FROM P1 P;" "point 8"
both "1 P1.* unaliased, an item after P.*, a column twice" "SELECT 'point' AS MSG, P1.* FROM P1;
SELECT P.*, 1 AS K FROM P1 P;
SELECT P.X, P.* FROM P1 P;"

echo "--- 2 a procedure among the FROM items"
both "2 a comma list, the procedure second" "SELECT 'a' MSG, S.*, P.* FROM S1 S, P1 P ORDER BY S.ID, P.X;" "a 9 z 8"
both "2 JOIN with the procedure first, ROWS" "SELECT * FROM P1 P JOIN S1 S ON S.ID < P.X ORDER BY P.X, S.ID ROWS 3;"
both "2 a call with arguments, INNER and LEFT" "SELECT S.ID, G.K, G.R FROM S1 S JOIN GEN(3) G ON G.K = S.ID ORDER BY 1;
SELECT S.ID, G.R FROM S1 S LEFT JOIN GEN(2) G ON G.K = S.ID ORDER BY 1;" "9 <null>"
both "2 unaliased, filtered by its own column" "SELECT S.ID, P1.X FROM S1 S, P1 WHERE P1.X = 8 ORDER BY 1;"
both "2 an aggregate over the join; a star beside a CROSS JOIN" "SELECT COUNT(*), SUM(G.K) FROM GEN(4) G JOIN S1 S ON S.ID <= G.K;
SELECT G.*, S.V FROM GEN(2) G CROSS JOIN S1 S WHERE S.ID = 1 ORDER BY G.K;" "7 19"
both "2 two calls joined" "SELECT A.K, B.K FROM GEN(2) A JOIN GEN(3) B ON B.K = A.K + 1;"
both "2 the derived-table spelling, the procedure on the right" "SELECT 'a' MSG, S.ID, P.X FROM S1 S CROSS JOIN (SELECT * FROM P1) P ORDER BY S.ID, P.X;"
both "2 a body that raises after a row, as a join side" "SELECT S.ID, P.X FROM S1 S, PE P ORDER BY 1;" "22012"

echo "--- 3 a call over a preceding stream's column: an implicit LATERAL"
both "3 JOIN ON, a comma list with a WHERE, an explicit LATERAL" "SELECT S.ID, G.K FROM S1 S JOIN GEN(S.ID) G ON 1 = 1 ORDER BY 1, 2;
SELECT S.ID, G.K, G.R FROM S1 S, GEN(S.ID) G WHERE G.K > S.ID - 2 ORDER BY 1, 2;
SELECT S.ID, G.K FROM S1 S CROSS JOIN LATERAL (SELECT K FROM GEN(S.ID)) G ORDER BY 1, 2;" "9 9 r9"
both "3 LEFT JOIN pads a row the call answers nothing for" "SELECT S.ID, G.K FROM S1 S LEFT JOIN GEN(S.ID - 1) G ON G.K = 1 ORDER BY 1, 2;
SELECT S.ID, G.K FROM S1 S LEFT JOIN GEN(S.ID - 1) G ON 1 = 1 ORDER BY 1, 2;" "1 <null>"
both "3 an ON naming both sides, a text column" "SELECT S.ID, G.K FROM S1 S JOIN GEN(S.ID) G ON G.K = S.ID - 1 WHERE S.ID > 1 ORDER BY 1;
SELECT S.V, G.R FROM S1 S, GEN(S.ID) G WHERE G.K = 1 ORDER BY 1;" "z r1"

echo "--- 4 grouping, FIRST, DISTINCT and a derived table over the lateral call"
both "4 GROUP BY, an aggregate alone, a LEFT join grouped" "SELECT S.ID, SUM(G.K) FROM S1 S JOIN GEN(S.ID) G ON 1 = 1 GROUP BY S.ID ORDER BY 1;
SELECT COUNT(*), MAX(G.R) FROM S1 S, GEN(S.ID) G;
SELECT S.V, COUNT(G.K) FROM S1 S LEFT JOIN GEN(S.ID - 1) G ON G.K = 1 GROUP BY S.V ORDER BY 1;" "9 45"
both "4 FIRST, DISTINCT, a derived table" "SELECT FIRST 2 S.ID, G.K FROM S1 S, GEN(S.ID) G ORDER BY 2 DESC, 1;
SELECT DISTINCT G.R FROM S1 S, GEN(S.ID) G WHERE G.K < 3 ORDER BY 1;
SELECT X.ID, X.K FROM (SELECT S.ID, G.K FROM S1 S, GEN(S.ID) G) X WHERE X.K = X.ID ORDER BY 1;" "9 9"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "procjoin: $ran cells"
if [ "$ran" -lt 16 ]; then
    echo "DIFF only $ran checks ran (expected at least 16) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
