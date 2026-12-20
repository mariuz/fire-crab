#!/bin/bash
# THE FORMS OF A WRITE IN A STORED BODY, beside the engine: values, OLD and NEW
# in RETURNING, RETURNING of an INSERT .. SELECT, ORDER BY .. ROWS on an UPDATE
# and a DELETE, DEFAULT as a value, UPDATE OR INSERT by the primary key. The BLR
# is compared byte by byte, then what the procedure answers and leaves.
#
#   qa/serve-real-writeforms.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4190}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/writeforms-eng.fdb"; FC="$D/writeforms-fc.fdb"; LOG="/tmp/fc-serve-writeforms-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int not null primary key, x int default 7, s varchar(10)); create table k2 (a int not null, b int not null, c int, primary key (b, a));
create domain d5 int default 5; create table n (id int, d d5, p numeric(9,2));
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
fresh="delete from t; delete from k2; delete from n; insert into t values (1, 10, 'a'); insert into t values (2, null, 'b'); insert into t values (3, 30, 'c'); insert into k2 values (1, 2, 3); insert into n values (1, 1, 1.50); commit;"
while IFS= read -r q; do n=$((n + 1))
    both "$fresh set term ^; create procedure p$n returns (a int, b int, c varchar(20)) as declare v int = 3; begin $q; suspend; end^ set term ;^ commit;
select hex_encode(cast(rdb\$procedure_blr as varchar(4000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; select * from p$n; select * from t order by id; select * from k2 order by a, b; select * from n order by id, p; rollback;"
    if [ -z "$e" ] || case "$e" in "Statement failed"*) true ;; *) false ;; esac; then echo "FAIL $q: the engine does not take it: $e"; fail=1
    elif [ "$e" = "$f" ]; then echo "OK   $q"
    else echo "DIFF $q"; echo "     engine: $(echo "$e" | paste -sd'|' | tr -s ' ' | cut -c1-1500)"; echo "     fc:     $(echo "$f" | paste -sd'|' | tr -s ' ' | cut -c1-1500)"; fail=1; fi
done <<'Q'
insert into t (id, x) values (9, 4) returning id + x, x into :a, :b
insert into t (id) values (9) returning x, id, coalesce(s, 'none') into :a, :b, :c
insert into t (id, s) values (9, 'q') returning t.id, t.x, s || '!' into :a, :b, :c
insert into t (id, x) values (9, default) returning x into :a
insert into n (id, d, p) values (9, default, default) returning d, id into :a, :b
insert into t (id, x) select id + 10, x from t where id = 1 returning id, x * 2 into :a, :b
insert into t (id, x) select max(id) + 1, 5 from t returning id into :a
insert into t (id, x) select id + 10, x from t where id > 90 returning id into :a
insert into t (id, x) select id + 10, x from t returning id into :a
update t set x = x + 1 where id = 3 returning old.x, new.x into :a, :b
update t set x = x + 1, s = 'zz' where id = 3 returning new.x - old.x, x, old.s || new.s into :a, :b, :c
update t set x = 5 where id = 2 returning id, coalesce(old.x, -1) into :a, :b
update t set x = 5 where id > 90 returning x into :a
update t set x = 5 returning x into :a
update t set x = default where id = 3
update t set x = default, s = default where id < 3
update n set d = default, p = default
update t set x = default where id = 3 returning old.x, x into :a, :b
delete from t where id = 3 returning id, x * 2, s into :a, :b, :c
delete from t where id = 3 returning t.x into :a
delete from t where id > 90 returning x into :a
update t set x = 77 where id > 0 order by id rows 1
update t set x = 77 order by id desc rows 2
update t set x = 77 order by x nulls last, id desc rows 2 to 3
update t set x = 77 rows 1
update t set x = id * 2 where id > 1 order by id desc
update t set x = 77 order by id desc rows 1 returning id, old.x into :a, :b
delete from t where id > 0 order by id desc rows 1
delete from t order by id rows 2 to 3
delete from t order by x desc nulls first rows 1 returning id into :a
delete from t rows 2
update or insert into t (id, x) values (3, 9)
update or insert into t (id, x) values (4, 9) returning x into :a
update or insert into t (id, x) values (:v, 9) returning id + x, s into :a, :c
update or insert into t (x, id) values (9, :v + 1)
update or insert into t (id, x) values (:v + 0, 9) returning x * 2 into :a
update or insert into k2 (a, b, c) values (1, 2, 9) returning c into :a
update or insert into k2 (a, b, c) values (2, 1, 9)
update or insert into t (id, x) values (3, 9) matching (id) returning x + 1, id into :a, :b
Q
kill $srv; wait $srv 2>/dev/null; trap - EXIT
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi
rm -f "$ENG" "$FC"
echo "ran $ran checks"
exit $fail
