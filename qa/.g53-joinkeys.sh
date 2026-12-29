#!/bin/bash
# A JOIN SIDE WITH NO INDEX, scanned for the keys of the other side alone
# (Exec::keys_to_keep): inner and outer joins, NULLs, numbers of other scales
# and types, columns whose type was altered under the rows, rows this
# transaction and this block have written. Then a view by its key, whose
# definition is held between statements: altered, dropped, made a table; and
# views named as numbers.
#
# Usage: qa/serve-real-joinkeys.sh [port]   (default 4906)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4906}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-joinkeys.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/joinkeys-*.fdb' EXIT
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
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -vE '^[A-Z$_]+ +[0-9a-f]+:[0-9a-f]+$' # (blob ids)
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3052 "$D/joinkeys-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/joinkeys-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}


same "joins and views" 200 <<'SQL'
create table a(id int not null primary key, k int, m numeric(9,2), s varchar(10), b bigint);
create table w(x int, y numeric(9,2), z varchar(10), g bigint, d double precision, n smallint);
insert into a select n, mod(n,7), n/2.00, n, n from generate_series(1,50) as q(n);
insert into a values (51, null, null, null, null);
insert into w select iif(mod(n,10)=0,null,n/3), n/4.00, n, n, n, mod(n,100) from generate_series(1,6000) as q(n);
commit;
select a.id, w.y from a join w on w.x = a.id where a.id = 5 order by 2;
select a.id, count(*) from a join w on w.x = a.k where a.id < 9 group by 1 order by 1;
select a.id, count(w.x) from a left join w on w.x = a.id where a.id > 48 group by 1 order by 1;
select a.id, count(*) from w left join a on w.x = a.id where w.y < 3 group by 1 order by 1;
select count(*), count(a.id), count(w.x) from w right join a on w.x = a.id and a.id in (3,4);
select count(*), count(a.id), count(w.x) from (select * from a where id < 4) a full join w on w.x = a.id;
select a.id, w.x, w.g from a join w on w.y = a.m where a.id in (3, 7, 50) order by 1, 3;
select a.id, w.x, w.g from a join w on w.y = a.id where a.id in (3, 7, 50) order by 1, 3;
select a.id, w.g from a join w on w.x = a.m where a.id < 7 order by 1, 2;
select a.id, w.g from a join w on w.d = a.id where a.id < 7 order by 1, 2;
select a.id, w.g from a join w on w.z = a.id where a.id < 7 order by 1, 2;
select a.id, w.g from a join w on w.g = a.s where a.id < 7 order by 1, 2;
select a.id, w.g from a join w on w.x = a.id + 1 and w.g > 10 where a.id < 5 order by 1, 2;
select a.id, w.g from a join w on w.x = a.id or w.g = 1 where a.id < 3 order by 1, 2;
select count(*) from a join w on w.x = a.id join w w2 on w2.g = w.g where a.id < 4;
select count(*) from a join w on w.x = a.id join w w2 on w2.x = w.x where a.id < 4;
select a.id from a where exists (select 1 from w where w.x = a.id and w.n = 9) order by 1;
select a.id, (select count(*) from a a2 join w on w.x = a2.id where a2.id = a.id) from a where a.id < 5 order by 1;
alter table w alter column n type bigint;
insert into w (x, n) values (2, 4000000000); insert into w (x, n) values (2, 3);
commit;
select a.id, count(*) from a join w on w.n = a.id where a.id < 5 group by 1 order by 1;
alter table w alter column n type numeric(18,2);
commit;
insert into w (x, n) values (2, 3.5); insert into w (x, n) values (2, 3);
select a.id, count(*) from a join w on w.n = a.id where a.id < 5 group by 1 order by 1;
alter table w alter column x type varchar(12); commit;
select a.id, count(*) from a join w on w.x = a.id where a.id < 5 group by 1 order by 1;
set autoddl off;
create table h(x int); commit;
insert into h select mod(n,500) from generate_series(1,3000) as q(n);
select a.id, count(*) from a join h on h.x = a.id where a.id < 5 group by 1 order by 1;
update h set x = 3 where x = 4;
select a.id, count(*) from a join h on h.x = a.id where a.id < 5 group by 1 order by 1;
delete from h where x = 3;
select a.id, count(*) from a join h on h.x = a.id where a.id < 5 group by 1 order by 1;
rollback;
select a.id, count(*) from a join h on h.x = a.id where a.id < 5 group by 1 order by 1;
set term ^;
execute block returns (i int, c int) as begin insert into h values (2); insert into h values (2); for select a.id, count(*) from a join h on h.x = a.id where a.id < 5 group by 1 order by 1 into i, c do suspend; end^
set term ;^
commit;
create view v1 as select id, k, id * 2 as dd from a; commit;
select * from v1 where id = 3; select * from v1 where id = 4;
select * from v1 where id = 3;
alter view v1 (id, k, dd, e) as select id, k, id * 5, 'q' from a; commit; select * from v1 where id = 3;
drop view v1; commit; select * from v1 where id = 3;
create table v1(id int, z int); commit; insert into v1 values (3, 9); select * from v1 where id = 3; rollback; 
create view "17" as select id from a; commit; select * from "17" where id = 3;
create view "1V" as select id from a; commit; select x.id from "1V" x join a on a.id = x.id where x.id = 3;
SQL
random() { python3 - "$1" "$2" <<'P'
import random,sys
R=random.Random(int(sys.argv[1])); c=R.choice; I=R.randint
print('''create table a(id int not null primary key, k int, m numeric(9,2), b bigint, s smallint);
create table w(x int, y numeric(9,3), g bigint, n smallint, h int128); create table z(x int, q numeric(18,2));
insert into a select n, mod(n, 11), n / 4.00, n * 3, mod(n, 9) from generate_series(1, 40) as g(n); insert into a values (41, null, null, null, null);
insert into w select iif(mod(n, 13) = 0, null, mod(n, 60)), mod(n, 90) / 8.000, mod(n * 7, 130), mod(n, 20), mod(n, 15) from generate_series(1, 3000) as g(n);
insert into z select mod(n, 45), mod(n, 50) / 2.00 from generate_series(1, 1500) as g(n); commit; set autoddl off;''')
A=['a.id','a.k','a.m','a.b','a.s','a.id + 1','a.k * 2']; W=['w.x','w.y','w.g','w.n','w.h']; Z=['z.x','z.q']
for i in range(int(sys.argv[2])):
    on='%s = %s'%((c(A),c(W)) if R.random()<.5 else (c(W),c(A)))
    if R.random()<.3: on+=c([' and w.n > 3',' and a.id <> 2',' and w.x + a.id > 9',' or a.id = 1'])
    j=c(['join','left join','right join','join','full join'])
    q='a %s w on %s'%(j,on)
    if R.random()<.4: q+=' %s z on %s = %s'%(c(['join','left join']),c(Z),c(['a.id','w.x','a.m','w.y']))
    wh=c(['a.id = %d'%I(1,41),'a.id in (%d, %d)'%(I(1,41),I(1,41)),'a.id < %d'%I(2,6),'a.k is null','w.x = %d and a.id < 9'%I(0,60)])
    print('select count(*), sum(a.id), sum(w.g), sum(w.y), sum(w.h) from %s where %s;'%(q,wh))
    if i%25==24: print(c(['update w set x = x + 1 where n = %d;'%I(0,19),'delete from w where n = %d;'%I(0,19),'insert into w select x, y, g, n, h from w where n = %d;'%I(0,19),'rollback;','commit;']))
P
}
for seed in 1 2 3; do same "150 random joins, seed $seed" 600 <<< "$(random $seed 150)"; done
[ $fail = 0 ] && echo "PASS joinkeys" || echo "FAIL joinkeys"
exit $fail
