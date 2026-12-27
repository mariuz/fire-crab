#!/bin/bash
# INSERT .. SELECT AND UPDATE OR INSERT IN A STORED BODY, beside the engine:
# any select as the source, RETURNING, subqueries among the values, and the
# variable the compiler keeps a computed MATCHING value in. The BLR is compared
# byte by byte, then what the procedure or the trigger does.
#
#   qa/serve-real-psqlwrites.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4188}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/psqlwrites-eng.fdb"; FC="$D/psqlwrites-fc.fdb"; LOG="/tmp/fc-serve-psqlwrites-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int, x int); create table u (id int, s varchar(10), n numeric(9,2));
commit;
SQL
)
[ -z "$built" ] && [ -f "$ENG" ] || { echo "FAIL building the fixture: $built"; exit 1; }
cp "$ENG" "$FC" && chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 50 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
ask() { printf 'set list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -v '^$'; }
both() { e=$(ask "127.0.0.1/3050:$ENG" "$1"); f=$(ask "127.0.0.1/$PORT:$FC" "$1"); ran=$((ran + 1)); }
verdict() { if [ "$e" = "$f" ]; then echo "OK   $1"; else echo "DIFF $1"; printf '     engine: %s\n     fc:     %s\n' "${e//$'\n'/ | }" "${f//$'\n'/ | }"; fail=1; fi; }
same() { # <label> <sql>: the engine answers rows, and fc the same
    both "$2"
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    verdict "$1"
}
raises() { # <label> <sqlstate> <sql>: both with this state, alike
    both "$3"
    case "$e" in *"SQLSTATE = $2"*) verdict "$1" ;; *) echo "FAIL $1: the engine does not raise $2: $e"; fail=1 ;; esac
}

fresh="delete from t; delete from u; insert into t values (1, 10); insert into t values (2, null); insert into t values (3, 30); insert into u values (1, 'a', 1.5); insert into u values (3, 'c', 2.25); insert into u values (3, 'd', null); commit;"
left="commit; select id, x from t order by id, x; select id, s, n from u order by id, s;"
n=0
proc() { # proc <label> <output declarations> <body>
    n=$((n + 1))
    same "$1" "$fresh set term ^; create procedure p$n $2 as begin $3 end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(4000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; execute procedure p$n; $left"
}
while IFS='|' read -r label q; do proc "INSERT .. SELECT $label" "" "insert into t (id, x) select $q;"; done <<'Q'
an aggregate|max(id) + 1, 5 from t
two aggregates|max(id) + 1, count(*) from t where x > 5
COALESCE over one|coalesce(max(id), 0) + 1, 0 from t where id > 100
GROUP BY|id, count(*) from u group by id
GROUP BY .. HAVING|id, sum(id) from u group by id having count(*) > 1
DISTINCT|distinct id, 7 from u
ORDER BY|id + 10, id from u where id > 1 order by s desc
FIRST|first 1 id + 10, id from u order by s desc
a join|t.id + 10, u.id from t join u on u.id = t.id
a left join|t.id + 10, u.id from t left join u on u.id = t.id
UNION ALL|id + 10, 1 from u union all select id + 20, 2 from t
UNION|id, 1 from u union select id, 1 from t
a WHERE with a subquery|id + 10, x from t where id in (select id from u)
an item that is one|id + 10, (select max(x) from t) from u
a derived table|d.a, d.b from (select id + 5 a, x b from t) d
a window|id + 10, row_number() over (order by s) from u
GENERATE_SERIES|g.n, g.n * 2 from generate_series(50, 53) as g(n)
Q
proc "two INSERT .. SELECTs, one after the other" "" "insert into t (id, x) select max(id) + 1, 1 from t; insert into t (id, x) select max(id) + 1, 2 from t;"
proc "INSERT .. SELECT in a loop" "returns (a int)" "for select id from u into :a do insert into t (id, x) select max(id) + 1, :a from t; suspend;"
proc "INSERT .. SELECT, ROW_COUNT" "returns (a int)" "insert into t (id, x) select id + 10, 1 from u; a = row_count; suspend;"
while IFS='|' read -r label q; do proc "UPDATE OR INSERT $label" "returns (a int, b int)" "b = 4; update or insert into $q; suspend;"; done <<'Q'
RETURNING, inserted|t (id, x) values (9, 5) matching (id) returning id into :a
RETURNING, updated|t (id, x) values (3, 5) matching (id) returning id, x into :a, :b
a subquery|t (id, x) values (1, (select max(id) from t)) matching (id)
...inserted|t (id, x) values (8, (select max(id) from t)) matching (id)
...RETURNING|t (id, x) values (8, (select max(id) from t)) matching (id) returning x into :a
two subqueries|t (id, x) values (1, (select max(id) from t) + (select min(id) from u)) matching (id)
MATCHING a subquery|t (id, x) values ((select max(id) + 1 from t), 5) matching (id) returning id into :a
MATCHING a plain subquery|t (id, x) values ((select id from t where x = 30), 5) matching (id) returning id into :a
MATCHING a COUNT|t (id, x) values ((select count(*) from t), 5) matching (id) returning id into :a
MATCHING a SUM|t (id, x) values ((select sum(id) from t), 5) matching (id) returning id into :a
MATCHING a variable|t (id, x) values (:b, 5) matching (id)
MATCHING an expression|t (id, x) values (:b - 1, 5) matching (id)
MATCHING a concatenation|u (id, s) values (7, 'a' || 'b') matching (s)
MATCHING two columns|t (id, x) values (3, 30) matching (id, x)
...in the other order|t (id, x) values (3, 30) matching (x, id)
...both computed|t (id, x) values (:b - 1, :b * 5) matching (x, id)
Q
while IFS='|' read -r label q; do proc "MERGE USING $label" "" "merge into t using ($q) s on t.id = s.i when matched then update set x = s.v when not matched then insert (id, x) values (s.i, s.v);"; done <<'Q'
a select|select 1 i, 11 v from rdb$database
a select with a WHERE|select id i, id * 7 v from u where s <> 'd'
UNION ALL|select 1 i, 11 v from rdb$database union all select 9, 99 from rdb$database
an aggregate|select id i, count(*) v from u group by id
Q
proc "MERGE, matched only" "" "merge into t using (select id i, count(*) v from u group by id) s on t.id = s.i when matched and s.v > 1 then delete when matched then update set x = s.v;"
proc "two computed MATCHINGs, one after the other" "returns (a int)" "a = 1; update or insert into t (id, x) values (:a + 1, 1) matching (id); update or insert into t (id, x) values (:a + 8, 2) matching (id); suspend;"
# what a MERGE's second match of one record, its counts and its inserts do
# (ROW_COUNT is by the order the source is read in - 1, 2 or 3 over the same
# rows, alike on both servers for 120 orders - and where a row lands depends on
# the room a sweep has freed, so the source that shows it is ordered)
while IFS='|' read -r label q; do n=$((n + 1)); same "MERGE, $label" "$fresh insert into u values (3, 'e', 9); insert into u values (8, 'f', 1); insert into u values (8, 'g', 1); commit; set term ^; create procedure p$n returns (a int) as begin merge into t using $q; a = row_count; suspend; end^ set term ;^ commit; select * from p$n; $left"; done <<'Q'
a record matched twice, taken once|(select id i, s v from u order by s) s on t.id = s.i when matched and (s.v = 'a' or s.v = 'c') then update set x = 9 when not matched then insert (id, x) values (s.i, 4)
a key inserted twice|(select id i from u where id = 8) s on t.id = s.i when matched then delete when not matched then insert (id, x) values (s.i, 4)
no source|(select id i from u where id > 90) s on t.id = s.i when matched then delete
conditions on both|(select id i, count(*) v from u group by id) s on t.id = s.i when matched and s.v > 2 then delete when matched then update set x = s.v when not matched and s.v > 1 then insert (id) values (s.i)
Q
raises() { both "$fresh insert into u values (3, 'e', 9); commit; $3; $left"; case "$e" in *"SQLSTATE = $2"*) verdict "$1" ;; *) echo "FAIL $1: the engine does not raise $2: $e"; fail=1 ;; esac; }
while IFS='|' read -r label q; do n=$((n + 1)); raises "MERGE, $label" 21000 "set term ^; create procedure p$n as begin merge into t using $q; end^ set term ;^ commit; execute procedure p$n"; done <<'Q'
a record matched twice|(select id i from u) s on t.id = s.i when matched then update set x = s.i
...deleted|(select id i from u) s on t.id = s.i when matched then delete
...from a table|u s on t.id = s.id when matched then update set x = s.id
Q
same "INSERT .. SELECT of an aggregate, in a trigger: stored" "$fresh set term ^; create trigger tu for u before insert as declare v int; begin v = 1; insert into t (id, x) select max(id) + 1, :v from t; end^ set term ;^ commit; select hex_encode(cast(rdb\$trigger_blr as varchar(4000) character set octets)) h from rdb\$triggers where rdb\$trigger_name = 'TU'; drop trigger tu; commit;"

kill $srv; wait $srv 2>/dev/null
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi
echo "ran $ran checks"
exit $fail
