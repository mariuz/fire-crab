#!/bin/bash
# WRITES IN A TRIGGER'S BODY, beside the engine: MERGE, UPDATE OR INSERT, any
# select as an INSERT's source, RETURNING and subqueries, fired by a statement
# of the client's - an INSERT of one row and of several, an UPDATE, a DELETE -
# and what is left after an error and after a savepoint undone.
#
#   qa/serve-real-trigwrites.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4191}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/trigwrites-eng.fdb"; FC="$D/trigwrites-fc.fdb"; LOG="/tmp/fc-serve-trigwrites-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int not null primary key, x int default 7, s varchar(10)); create table u (id int, x int, s varchar(10)); create table log (n int, a varchar(30));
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

fail=0; ran=0; n=0
ask() { printf 'set list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -v '^$'; }
both() { e=$(ask "127.0.0.1/3050:$ENG" "$1"); f=$(ask "127.0.0.1/$PORT:$FC" "$1"); ran=$((ran + 1)); }
fresh="delete from t; delete from u; delete from log; insert into t values (1, 10, 'a'); insert into t values (3, 30, 'c'); insert into u values (1, 5, 'p'); insert into u values (3, 7, 'q'); commit;"
while IFS='~' read -r when body stmts; do n=$((n + 1))
    both "$fresh set term ^; create trigger tu$n for u $when as declare v int; declare w varchar(30); begin $body end^ set term ;^ commit;
select hex_encode(cast(rdb\$trigger_blr as varchar(4000) character set octets)) h from rdb\$triggers where rdb\$trigger_name = 'TU$n'; $stmts
select * from t order by id; select * from u order by id, x; select * from log order by n, a; commit; drop trigger tu$n; commit;"
    if ! case "$e" in "H "*) true ;; *) false ;; esac; then echo "FAIL $when $body: the engine does not take it: $e"; fail=1
    elif [ "$e" = "$f" ]; then echo "OK   $when $body $stmts"
    else echo "DIFF $when $body $stmts"; echo "     engine: $(echo "$e" | paste -sd'|' | tr -s ' ' | cut -c1-1500)"; echo "     fc:     $(echo "$f" | paste -sd'|' | tr -s ' ' | cut -c1-1500)"; fail=1; fi
done <<'Q'
before insert~update or insert into t (id, x) values (new.id, 5) matching (id);~insert into u values (2, 2, 'z');
before insert~update or insert into t (id, x) values (new.id + 1, 5) matching (id) returning x into :v; new.x = v;~insert into u values (2, 2, 'z');
before insert~update or insert into t (id, x) values (new.id, new.x) returning id + x into :v; new.x = v;~insert into u values (3, 2, 'z'); insert into u values (4, 2, 'z');
after insert~merge into t using (select id i, max(x) m from u group by id) d on t.id = d.i when matched then update set x = d.m when not matched then insert (id, x) values (d.i, d.m);~insert into u values (2, 2, 'z'); insert into u values (1, 99, 'z');
after insert~merge into t using u on t.id = u.id when matched then delete;~insert into u values (2, 2, 'z');
after insert~insert into log (n, a) select count(*), max(s) from u;~insert into u values (2, 2, 'z'); insert into u select id + 10, x, s from u;
before insert~insert into log (n, a) select count(*), max(s) from u;~insert into u values (2, 2, 'z'); insert into u select id + 10, x, s from u;
before insert~update t set x = (select max(x) from u) + new.x where id = 1;~insert into u values (2, 2, 'z'); insert into u values (2, 50, 'z');
before insert~update t set x = x + new.x where id = 3 returning old.x, new.s into :v, :w; new.x = v; new.s = w;~insert into u values (2, 2, 'z');
before insert~insert into t (id, x) select max(id) + 1, new.x from t returning id into :v; new.id = v;~insert into u values (2, 2, 'z'); insert into u values (2, 3, 'y');
before insert~insert into t (id, x) values (new.id, default) returning x into :v; new.x = v;~insert into u values (2, 2, 'z');
after update~update or insert into log (n, a) values (new.id, old.x || '>' || new.x) matching (n);~update u set x = x + 1; update u set x = 0 where id = 3;
before update~delete from t where id = old.id returning x into :v; new.x = v;~update u set x = x + 1 where id = 3;
after delete~update t set x = (select count(*) from u) where id = old.id;~delete from u where id = 1; delete from u;
before delete~insert into log (n, a) select old.id, s from t order by id desc rows 1;~delete from u;
after insert or update or delete~merge into log using (select coalesce(new.id, old.id) i from rdb$database) d on log.n = d.i when matched then update set a = a || '+' when not matched then insert (n, a) values (d.i, '1');~insert into u values (2, 2, 'z'); update u set x = 1; delete from u where id = 2;
before insert~insert into t (id, x) select id, 1 from u; ~insert into u values (2, 2, 'z');
after insert~update or insert into t (id, x) values (new.id, 1) matching (x) returning id into :v;~insert into u values (1, 2, 'z');
before insert~update or insert into t (id, x) values (new.id, 5 / new.x);~insert into u values (2, 0, 'z'); insert into u values (2, 1, 'z');
before insert~update or insert into t (id, x) values (new.id, 5) matching (id);~savepoint a; insert into u values (2, 2, 'z'); rollback to a; insert into u values (5, 2, 'z'); rollback;
before insert~insert into t (id, x) select max(id) + new.x, 1 from t;~insert into u values (2, 2, 'z'); insert into u values (2, 3, 'y');
before insert~insert into log (n, a) select id, new.s from t group by id;~insert into u values (2, 2, 'z');
before insert~insert into log (n, a) select max(id + new.x), new.s from t having max(x) > new.x;~insert into u values (2, 2, 'z'); insert into u values (2, 99, 'y');
before update~insert into log (n, a) select max(id), upper(new.s || old.s) from t;~update u set s = 'k';
before insert~update t set x = x * 2 where id = 1 returning x + old.x into :v; new.x = v;~insert into u values (2, 2, 'z');
before insert~insert into t (id) values (new.id) returning new.x into :v; new.id = v;~insert into u values (2, 22, 'z');
after insert~insert into t (id, x) select id + 10, x from t;~insert into u values (2, 2, 'z');
before insert~insert into t (id, x) values (new.id, (select max(x) from t) + 1);~insert into u values (7, 2, 'z'); insert into u values (8, 2, 'z');
after insert~insert into log (n, a) select (select count(*) from log) + t.id, s from t order by id;~insert into u values (2, 2, 'z'); insert into u values (2, 3, 'y');
before insert~insert into log (n) select (select x from t) from u;~insert into u values (2, 2, 'z');
before delete~insert into log (n) select coalesce((select max(n) from log), 0) + old.id from t;~delete from u;
after insert~if (new.id < 6) then insert into u values (new.id + 1, 0, 'r');~insert into u values (4, 2, 'z');
before insert~if (new.id < 6) then insert into u values (new.id + 1, 0, 'r'); new.x = (select count(*) from u);~insert into u values (4, 2, 'z');
after update~if (new.x < 9) then update u set x = x + 1 where id = new.id;~update u set x = x + 1;
after update~insert into u select id + 10, x, s from u where id = old.id;~update u set x = x + 1; update u set x = 0 where id > 10;
after insert~delete from u where id = new.id - 1; insert into log (n) select count(*) from u;~insert into u values (2, 2, 'z'); insert into u select id + 1, x, s from u order by id;
after insert~delete from u where id = new.id - 1; insert into log (n) select count(*) from u;~insert into u values (2, 2, 'z'); insert into u select id + 1, x, s from u order by id desc;
before insert~if (new.id > 2) then update or insert into t (id, x) values (new.id, 5); else new.x = -1;~insert into u values (2, 2, 'z'); insert into u values (3, 2, 'z');
Q
# ...and in a FUNCTION's body, called once and once for each row
while IFS='~' read -r body stmts; do n=$((n + 1))
    both "$fresh set term ^; create function fw$n (k int) returns int as declare v int; begin $body end^ set term ;^ commit;
select hex_encode(cast(rdb\$function_blr as varchar(4000) character set octets)) h from rdb\$functions where rdb\$function_name = 'FW$n'; ${stmts//FN/fw$n}
select * from t order by id; select * from u order by id, x; select * from log order by n, a; commit; drop function fw$n; commit;"
    if ! case "$e" in "H "*) true ;; *) false ;; esac; then echo "FAIL function $body: the engine does not take it: $e"; fail=1
    elif [ "$e" = "$f" ]; then echo "OK   function $body $stmts"
    else echo "DIFF function $body $stmts"; echo "     engine: $(echo "$e" | paste -sd'|' | tr -s ' ' | cut -c1-1500)"; echo "     fc:     $(echo "$f" | paste -sd'|' | tr -s ' ' | cut -c1-1500)"; fail=1; fi
done <<'Q'
update or insert into t (id, x) values (:k * 2, 1) matching (id) returning id into :v; return v;~select FN(4) r from rdb$database; select FN(4) r from rdb$database;
merge into t using u on t.id = u.id when matched then update set x = t.x + :k; return row_count;~select FN(4) r from rdb$database;
insert into log (n, a) select count(*) + :k, max(s) from u; return k;~select FN(id) r from u order by id;
update t set x = (select max(x) from u) where id = :k returning old.x into :v; return v;~select FN(3) r from rdb$database; select FN(9) r from rdb$database;
update or insert into t (id, x) values (:k, 10 / :k) matching (id); return 1;~select FN(0) r from rdb$database; select FN(2) r from rdb$database;
update or insert into t (id, x) values (:k, 1) matching (id); return k;~savepoint a; select FN(6) r from rdb$database; rollback to a; select FN(7) r from rdb$database; rollback;
Q
kill $srv; wait $srv 2>/dev/null; trap - EXIT
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi
rm -f "$ENG" "$FC"
echo "ran $ran checks"
exit $fail
