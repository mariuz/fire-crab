#!/bin/bash
# A GROUPED OR AGGREGATE VIEW.
#
# Measured on 2182 (`CREATE VIEW V AS SELECT COUNT(*) C, X FROM T GROUP BY
# X` and kin):
# - RDB$VIEW_BLR is blr_rse 1, blr_aggregate <ctx> over the inner rse (the
#   WHERE its boolean), blr_group_by, blr_map, the HAVING a boolean;
# - the map holds each aggregate call and each column read outside one, in
#   the select list's order, then the HAVING's, each once;
# - EVERY column, a plain group key too, is an expression column whose
#   computed BLR reads the aggregate context (blr_fid <ctx>, <slot>).
# fire-crab refused every one, even `SELECT COUNT(*) C FROM T`. The
# statement compiler's singular SELECT builds that rse and map; the view
# path now emits them ([fire_crab_dsql::compile_view_aggregate]). One
# stream for now: a join, DISTINCT, ORDER BY or FIRST beside the
# aggregate stays refused.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-viewagg.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4805}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/viewagg-eng-$PORT.fdb"; FC="$D/viewagg-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (X INT, Y INT, Z INT);
COMMIT;
INSERT INTO T VALUES (1, 2, 3);
INSERT INTO T VALUES (1, 5, 0);
INSERT INTO T VALUES (2, 7, 9);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/viewagg-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/viewagg-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-viewagg-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/viewagg-build-$PORT.log"' EXIT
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

echo "--- 1 a grouped or aggregate view answers"
both "1 COUNT / SUM / MIN / MAX / AVG, a key, an expression over the map, WHERE, HAVING, DISTINCT" "create view b1 as select count(*) c, x from t group by x;
create view b2 as select sum(y) + count(*) s, x from t group by x;
create view b3 as select count(*) c1, count(*) c2 from t;
create view b4 as select max(y) m from t group by x;
create view b5 as select x, y, min(z) m from t where z > 0 group by x, y;
create view b6 as select x + 1 k, avg(y) a from t group by x + 1;
create view b7 as select count(y) c, x from t group by x having count(y) > 1;
create view b8 as select count(distinct y) c from t;
commit;
select * from b1 order by x; select * from b2 order by x; select * from b3; select * from b4 order by 1;
select * from b5 order by 1, 2; select * from b6 order by 1; select * from b7; select * from b8;" "C X|2 1|1 2"

echo "--- 2 the catalog: the view's BLR, each column's computed BLR, the describe"
both "2 RDB\$VIEW_BLR and the fields, byte for byte" "create view c1 as select count(*) c, x from t group by x;
create view c2 as select x + 1 k, avg(y) a, sum(y) + count(*) s from t where z > 0 group by x + 1 having max(z) > 1;
commit;
select r.rdb\$relation_name, hash(r.rdb\$view_blr) from rdb\$relations r where r.rdb\$relation_name in ('C1', 'C2') order by 1;
select f.rdb\$relation_name, f.rdb\$field_name, f.rdb\$base_field, f.rdb\$view_context, hash(d.rdb\$computed_blr), d.rdb\$field_type, d.rdb\$field_scale from rdb\$relation_fields f join rdb\$fields d on d.rdb\$field_name = f.rdb\$field_source where f.rdb\$relation_name in ('C1', 'C2') order by 1, f.rdb\$field_position;
set sqlda_display on;
select * from c2;" "name: K alias: K"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "viewagg: $ran cells"
if [ "$ran" -lt 3 ]; then
    echo "DIFF only $ran checks ran (expected at least 3) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
