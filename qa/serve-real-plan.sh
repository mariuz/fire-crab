#!/bin/bash
# AN EXPLICIT PLAN on a SELECT.
#
# Measured on 2182:
# - a valid plan answers the statement's rows (JOIN, MERGE, HASH, NATURAL,
#   INDEX; in a subquery too);
# - a stream name the FROM has not is 42S02 "there is no alias or table
#   named "X" at this scope level";
# - a FROM stream the plan leaves out is HY000 "... is not referenced in
#   plan";
# - an index of another table, one with no predicate to serve, one whose
#   key no predicate names, and an ORDER item without an ORDER BY are
#   42000 "index ... cannot be used in the specified plan";
# - PLAN after ORDER BY is the grammar's Token unknown.
# fire-crab refused every one (141 statements in the upstream suite's
# run). It now checks the clause as the engine does and drops it where
# the rows cannot differ ([honour_plan_clause]). A missing index (the
# engine's "invalid request BLR at offset N") stays refused.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-plan.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4802}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/plan-eng-$PORT.fdb"; FC="$D/plan-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE H (ID INTEGER PRIMARY KEY, NAME VARCHAR(10), CID INTEGER);
CREATE TABLE C (ID INTEGER PRIMARY KEY, NAME VARCHAR(10));
CREATE INDEX C_NAME ON C (NAME);
COMMIT;
INSERT INTO C VALUES (1, 'red');
INSERT INTO C VALUES (2, 'blue');
INSERT INTO H VALUES (1, 'red', 1);
INSERT INTO H VALUES (2, 'x', 2);
INSERT INTO H VALUES (3, 'blue', 2);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/plan-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/plan-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-plan-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/plan-build-$PORT.log"' EXIT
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

echo "--- 1 a valid plan answers the statement's rows"
both "1 JOIN, a single stream NATURAL and by INDEX, MERGE and HASH" "select count(*) from h join c on h.cid = c.id where h.name = c.name plan join (h natural, c index (c_name));
select * from h plan (h natural) order by id;
select * from h where id = 2 plan (h index (rdb\$primary1));
select count(*) from h, c where h.cid = c.id plan merge (h natural, c natural);
select count(*) from h, c where h.cid = c.id plan hash (h natural, c natural);" "COUNT|3"
both "1 aliases, a subquery's own plan, an index named twice, a JOIN with ORDER BY" "select count(*) from h a, c b where a.cid = b.id plan join (a natural, b index (rdb\$primary2));
select (select count(*) from c plan (c natural)) from h where id = 1;
select * from h where id = 1 PLAN (H INDEX (RDB\$PRIMARY1, RDB\$PRIMARY1));
select a.id from h a join c b on a.cid = b.id where b.name = 'blue' plan join (b index (c_name), a natural) order by 1;
select * from h a plan (a natural) order by id;" "1 red 1"

echo "--- 2 an invalid plan: the engine's errors"
both "2 a stream the FROM has not (by table name over an alias too)" "select * from h plan (x natural);
select count(*) from h a, c b where a.cid = b.id plan join (h natural, c index (rdb\$primary2));" "at this scope level"
both "2 a FROM stream the plan leaves out" "select count(*) from h, c where h.cid = c.id plan (h natural);" "is not referenced in plan"
both "2 an index that cannot be used: another table's, no predicate, a key no predicate names, ORDER without ORDER BY" "select * from h plan (h index (c_name));
select * from h plan (h index (rdb\$primary1));
select * from c where name = 'red' plan (c index (rdb\$primary2));
select * from h where id > 1 plan (h order rdb\$primary1);" "cannot be used in the specified plan"
both "2 PLAN after ORDER BY is the grammar's Token unknown" "select * from h order by id plan (h order rdb\$primary1);" "Token unknown"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "plan: $ran cells"
if [ "$ran" -lt 7 ]; then
    echo "DIFF only $ran checks ran (expected at least 7) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
