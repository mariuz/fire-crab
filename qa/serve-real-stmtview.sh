#!/bin/bash
# WHAT A STATEMENT'S OWN SUBQUERIES READ, beside the engine: the tables as they
# stood before the statement - not the rows it has changed already, nor what a
# trigger did between two of them - for UPDATE, DELETE, MERGE and INSERT ..
# SELECT, as statements and in stored procedures, whose BLR is compared byte by
# byte.
#
#   qa/serve-real-stmtview.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4186}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/stmtview-eng.fdb"; FC="$D/stmtview-fc.fdb"; LOG="/tmp/fc-serve-stmtview-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int primary key, x int); create table u (id int, x int);
create table q (id int primary key, x int);
commit;
set term ^;
create trigger qt for q after insert or update or delete as begin update u set x = x + 100; end^
set term ;^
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

fresh="delete from t; delete from q; delete from u; insert into t values (1, 10); insert into t values (2, 20); insert into t values (3, 30); insert into q select * from t; delete from u; insert into u values (1, 5); insert into u values (3, 7); commit;"
left="commit; select id, x from t order by id; select id, x from q order by id; select id, x from u order by id;"
n=0
# each statement twice: sent by the client, then from a procedure
while IFS='|' read -r label q; do
    n=$((n + 1))
    same "$label" "$fresh $q; $left"
    same "  in a procedure" "$fresh set term ^; create procedure p$n as begin $q; end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(2000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; execute procedure p$n; $left"
done <<'Q'
an aggregate over the table itself|update t set x = (select max(x) - min(x) from t)
correlated, over rows already changed|update t set x = (select sum(t2.x) from t t2 where t2.id <= t.id)
correlated, over the rows before|update t set x = (select sum(t2.x) from t t2 where t2.id < t.id)
over a table its trigger writes|update q set x = (select sum(u.x) from u)
...correlated|update q set x = (select sum(u.x) from u where u.id <= q.id + 5)
DELETE by a table its trigger writes|delete from q where (select sum(u.x) from u where u.id <= q.id + 5) < 50
DELETE by EXISTS over itself|delete from t where exists (select 1 from t t2 where t2.id = t.id + 1)
DELETE by NOT EXISTS|delete from t where not exists (select 1 from u where u.id = t.id)
DELETE by IN|delete from t where id in (select id from u)
in SET and in WHERE|update t set x = (select max(x) from t) where x < (select max(x) + 1 from t)
...a column beside|update t set x = (select max(x) from t) + x where x < (select max(x) from t)
...IN|update t set x = (select x from u where id = 3) where id in (select id from u)
...two in the WHERE|update t set x = (select x from u where id = 3) where id in (select id from u) and x < (select max(x) from t)
...EXISTS, correlated|update t a set x = (select x from u where u.id = a.id) where exists (select 1 from u where u.id = a.id)
...COALESCE|update t set x = coalesce((select u.x from u where u.id = t.id), 0) where id in (select id from u)
two columns|update t set x = (select max(x) from u where u.id <= t.id), id = id + (select sum(x) from u)
two in one value|update t set x = (select x from u where id = 3) + (select max(x) from u)
Q
# MERGE and INSERT .. SELECT: as statements only
while IFS='|' read -r label q; do same "$label" "$fresh $q; $left"; done <<'Q'
MERGE, over rows already changed|merge into t using (select id from t) s on t.id = s.id when matched then update set x = (select sum(t2.x) from t t2 where t2.id <= t.id)
MERGE, over a table its trigger writes|merge into q using (select id from t) s on q.id = s.id when matched then update set x = (select sum(u.x) from u where u.id <= q.id + 5)
MERGE, a condition|merge into t using (select id from t) s on t.id = s.id when matched and (select sum(t2.x) from t t2 where t2.id <= t.id) > 10 then update set x = 1
INSERT .. SELECT, over a table its trigger writes|insert into q (id, x) select id + 10, (select sum(x) from u where u.id <= u2.id + 5) from u u2
Q
proc() { same "$1" "$fresh set term ^; create procedure $2 returns (a int) as begin $3 end^ set term ;^ commit; select * from $2; $left"; }
proc "in a loop: each statement afresh" l1 "a = 0; while (a < 3) do begin a = a + 1; update t set x = (select max(x) + 1 from t) where id = :a; end suspend;"
proc "under a FOR SELECT" l2 "for select id from u into :a do update t set x = (select sum(x) from t) where id = :a; suspend;"
proc "after a write of the procedure's own" l3 "update t set x = 50 where id = 1; update t set x = (select max(x) from t) where id = 2; a = row_count; suspend;"
raises() { both "$fresh $3; $left"; case "$e" in *"SQLSTATE = $2"*) verdict "$1" ;; *) echo "FAIL $1: the engine does not raise $2: $e"; fail=1 ;; esac; }
raises "a key taken twice, from a procedure" 23000 "set term ^; create procedure k1 as begin update t set x = (select max(x) from t), id = (select count(*) from u) + id; end^ set term ;^ commit; execute procedure k1"
raises "a division by zero in a later row" 22012 "set term ^; create procedure k2 as begin update t set x = (select max(x) from t) / (id - 2); end^ set term ;^ commit; execute procedure k2"

kill $srv; wait $srv 2>/dev/null
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi
echo "ran $ran checks"
exit $fail
