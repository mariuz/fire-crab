#!/bin/bash
# A JOIN READS THE LARGE SIDE BY THE SMALL SIDE'S KEYS (since v0.5.81): the
# rows are fetched through an index and not by a scan, and are the same ones:
# NULL and repeated keys, keys of another scale or type, descending indexes,
# outer joins, deleted, changed and uncommitted rows, rows of an older format.
#
# Both servers run the same script over their own new database, the engine's
# output the only expectation.
#
# Usage: qa/serve-real-keyedjoin.sh [port]   (default 4993)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4993}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-keyedjoin.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/keyedjoin-*.fdb' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
run() { # <port> <file>  (script on stdin)
    rm -f "$2"
    echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;" | "$ISQL" -q || return
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//'
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/keyedjoin-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/keyedjoin-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}
fill='create table s(id int, k int, n numeric(9,2), d double precision, x varchar(5)); create table b(id int not null primary key, k int, n numeric(9,2), t varchar(12)); commit;
set term ^; execute block as declare i int = 0; begin while (i < 4000) do begin insert into b values(:i, iif(mod(:i,7)=0, null, mod(:i,500)), :i/4.00, '"'"'t'"'"' || :i); i = i + 1; end end^ set term ;^
insert into s values(1, 10, 2.50, 3, '"'"'11'"'"'); insert into s values(2, 10, 2.51, 3.5, '"'"'12'"'"'); insert into s values(3, null, 2.25, null, null); insert into s values(4, 99999, null, 1e3, '"'"'13'"'"'); insert into s values(5, 499, 999.75, 0, '"'"'14'"'"'); insert into s values(6, 0, 0, 7, '"'"'15'"'"'); insert into s values(7, -1, -1, -1, '"'"'16'"'"'); commit;
create index bk on b(k); create descending index bn on b(n); commit; set count on;'
same "a large side joined to a few keys" 90 <<QSQL
$fill
select s.id, b.id, b.t from s join b on b.id = s.k order by 1,2;
select s.id, b.id, b.t from b join s on b.id = s.k order by 1,2;
select s.id, count(*), sum(b.id), min(b.t) from s join b on b.k = s.k group by s.id order by 1;
select s.id, count(*), sum(b.id) from b join s on b.k = s.k and b.id > 100 group by s.id order by 1;
select s.id, b.id, b.n from s join b on b.n = s.n order by 1,2;
select s.id, b.id from s join b on b.id = s.n order by 1,2;
select s.id, b.id from s join b on b.id = s.d order by 1,2;
select s.id, b.id from s join b on b.id = s.k + 1 order by 1,2;
select s.id, b.id from s join b on b.id = s.x order by 1,2;
select count(*) from s join b on b.k = s.k or b.id = s.id;
select a.id, b.id, c.id from s a join b on b.id = a.k join b c on c.id = b.id + 1 order by 1,2,3;
select a.id, b.id, c.id from b join s a on b.id = a.k join s c on c.id = a.id order by 1,2,3;
QSQL
same "the optional side of an outer join" 60 <<QSQL
$fill
select s.id, b.id, b.t from s left join b on b.id = s.k order by 1,2;
select s.id, b.id, b.t from b right join s on b.id = s.k order by 1,2;
select s.id, count(b.id), sum(b.id) from s left join b on b.k = s.k and b.id < 900 group by s.id order by 1;
select s.id, b.id from s left join b on b.n = s.n and s.id > 1 order by 1,2;
select s.id, b.id from s left join b on b.id = s.k where b.id is null order by 1;
select count(*), count(s.id), sum(b.id) from b left join s on b.id = s.k;
select count(*), count(s.id), count(b.id) from s full join b on b.id = s.k;
QSQL
same "rows changed, deleted and not yet committed" 50 <<QSQL
$fill
update b set k = 12345 where id = 510; update b set id = 5000 where id = 10; delete from b where id = 499; commit;
select s.id, b.id, b.k from s left join b on b.id = s.k order by 1,2;
select s.id, count(b.id), sum(b.id) from s left join b on b.k = s.k group by s.id order by 1;
update b set k = 10 where id between 20 and 25; insert into b values(10, 499, 2.5, 'new'); delete from b where id = 0;
select s.id, b.id, b.k from s join b on b.id = s.k order by 1,2;
select s.id, count(b.id), sum(b.id) from b join s on b.k = s.k group by s.id order by 1;
rollback;
select s.id, b.id, b.k from s join b on b.id = s.k order by 1,2;
alter table b add z int default 7 not null; commit; insert into b values(10, 499, 2.5, 'new', 8); commit;
select s.id, b.id, b.z from s join b on b.id = s.k order by 1,2;
alter index bk inactive; commit;
select s.id, count(b.id), sum(b.z) from s left join b on b.k = s.k group by s.id order by 1;
QSQL
same "in a body that writes what it reads" 12 <<QSQL
$fill
set term ^;
create procedure p returns(a int, c int, t int) as begin
  select count(*), sum(b.id), sum(s.id) from s join b on b.id = s.k into a, c, t; suspend;
  insert into b values(99999, 1, 1, 'w'); update b set k = 1 where id = 10;
  select count(*), sum(b.id), sum(s.id) from s join b on b.id = s.k into a, c, t; suspend;
  select count(*), sum(b.id), sum(s.id) from s left join b on b.k = s.k into a, c, t; suspend;
end^ set term ;^ commit;
select * from p;
select count(*) from s join b on b.id = s.k;
QSQL
[ $fail = 0 ] && echo "PASS keyedjoin" || echo "FAIL keyedjoin"
exit $fail
