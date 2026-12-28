#!/bin/bash
# Subqueries where a statement and a routine's body hold them: a scalar one, an
# IN, an EXISTS and a quantified one, over tables, views, a UNION's view and
# derived tables, in a WHERE, a select list, an UPDATE and a FOR SELECT whose
# body moves what they read. And what stands of a block that raises after a
# SUSPEND: what it had written as the last row went out. The engine's output is
# the only expectation.
#
# Not here (TODO): a writing procedure that raises, read by another routine's
# loop; which side of an AND / OR raises first.
#
# Usage: qa/serve-real-subqmix.sh [port]   (default 4902)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4902}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-subqmix.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/subqmix-*.fdb' EXIT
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
    a=$(run 3050 "$D/subqmix-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/subqmix-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "an error after a SUSPEND leaves what was sent" 60 <<'SQL'
create table t(id int not null primary key, k int); create table u(id int, k int); create generator g; insert into t select n, n from generate_series(1, 8) as g(n); commit;
create exception ex 'boo'; commit;
set term ^;
execute block returns (r int) as begin insert into u values (1,1); r = 1; suspend; insert into u values (2,2); r = 1/0; suspend; end^
select * from u^ rollback^ select * from u^
execute block returns (r int) as begin insert into u values (1,1); r = 1; suspend; insert into u values (2,2); suspend; insert into u values (3,3); exception ex; end^
select * from u^ rollback^
execute block returns (r int) as begin update t set k = 50 where id = 1; suspend; update t set k = 60 where id = 1; update t set k = 61 where id = 2; exception ex; end^
select * from t where id < 3^ rollback^
execute block returns (r int) as begin delete from t where id = 1; suspend; insert into t values (1, 99); suspend; delete from t where id < 5; exception ex; end^
select * from t where id < 7^ rollback^
execute block returns (r int) as begin begin insert into u values (1,1); suspend; insert into u values (2,2); exception ex; when any do begin insert into u values (3,3); exception ex; end end end^
select * from u^ rollback^
execute block returns (r int) as begin insert into u values (1,1); exception ex; end^
select * from u^ rollback^
execute block returns (r int) as begin r = gen_id(g, 1); suspend; r = gen_id(g, 1); exception ex; end^
select gen_id(g, 0) from rdb$database^ rollback^
execute block returns (r int) as begin for select id from t into r do begin insert into u values (:r, 1); if (r = 4) then exception ex; suspend; end end^
select * from u^ rollback^
create procedure p returns (r int) as begin insert into u values (1,1); r = 1; suspend; insert into u values (2,2); exception ex; end^
commit^
select * from p^
select * from u^ rollback^
execute procedure p^
select * from u^ rollback^
SQL
same "a handler after a SUSPEND" 50 <<'SQL'
create table t(id int not null primary key, k int); create table u(id int, k int); insert into t select n, n from generate_series(1, 8) as g(n); commit;
create exception ex 'boo'; commit;
set term ^;
execute block returns (r int) as begin r = 0; begin insert into u values (1,1); suspend; insert into u values (2,2); exception ex; when any do begin r = 5; end end suspend; end^
select * from u^ rollback^
execute block returns (r int) as begin r = 0; begin update t set k = 50 where id = 1; suspend; update t set k = 60 where id = 1; exception ex; when any do begin select k from t where id = 1 into r; end end suspend; end^
select * from t where id < 3^ rollback^
execute block returns (r int) as begin r = 0; begin insert into u values (1,1); begin insert into u values (2,2); suspend; insert into u values (3,3); exception ex; end when any do begin select count(*) from u into r; end end suspend; end^
select * from u^ rollback^
execute block returns (r int) as begin r = 0; begin for select id from t into r do begin insert into u values (:r, 1); if (r = 4) then exception ex; suspend; end when any do begin select count(*) from u into r; end end suspend; end^
select * from u^ rollback^
execute block returns (r int) as begin r = 0; begin for select id from t into r do begin insert into u values (:r, 1); if (r = 4) then exception ex; suspend; end when any do begin select count(*) from u into r; insert into u values (77, 7); exception ex; end end suspend; end^
select * from u^ rollback^
execute block returns (r int) as begin r = 0; begin delete from t where id < 3; suspend; insert into t values (1, 5); suspend; update t set k = 9 where id = 1; exception ex; when any do begin select sum(k) from t where id < 4 into r; end end suspend; end^
select * from t where id < 5^ rollback^
create procedure q returns (r int) as begin r = 0; begin insert into u values (1,1); suspend; insert into u values (2,2); exception ex; when any do begin r = 5; end end suspend; end^
commit^
execute block returns (r int) as begin for select r from q into r do begin end select count(*) from u into r; suspend; end^
rollback^
execute block returns (r int) as begin for select r from q into r do begin suspend; end select count(*) from u into r; suspend; end^
rollback^
select * from q^
select * from u^ rollback^
SQL
same "an error that leaves the block after a SUSPEND" 15 <<'SQL'
create table u(id int, k int); commit; create exception ex 'boo'; create exception ey 'yoo'; commit;
set term ^;
execute block returns (r int) as begin begin insert into u values (1,1); suspend; insert into u values (2,2); exception ex; when exception ey do begin r = 5; end end suspend; end^
select * from u^ rollback^
execute block returns (r int) as begin begin insert into u values (1,1); suspend; insert into u values (2,2); exception ex; when any do begin insert into u values (4,4); exception ey; end end suspend; end^
select * from u^ rollback^
execute block returns (r int) as begin begin insert into u values (1,1); suspend; insert into u values (2,2); when any do begin r = 5; end end insert into u values (3,3); exception ex; end^
select * from u^ rollback^
execute block returns (r int) as begin begin insert into u values (1,1); suspend; insert into u values (2,2); suspend; insert into u values (3,3); when any do begin r = 5; end end insert into u values (4,4); suspend; insert into u values (5,5); exception ex; end^
select * from u^ rollback^
SQL
same "a loop whose subquery moves with a variable" 60 <<'SQL'
create table t(id int not null primary key, k int); create table u(id int, n int); insert into t select n, n from generate_series(1, 8) as g(n); insert into u select n, n from generate_series(1, 8) as g(n); commit;
set term ^;
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select avg(y.n) from u y where y.id = :p) into r do begin p = p + 1; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select avg(y.n) from u y where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select avg(y.n) from u y where y.id = :p) into r do begin p = p + 2; end suspend; end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > :p into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from u y where y.id < 3) into r do begin p = p + 2; update u set n = n + 2 where id < 3; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from u y where y.id < 3) into r do begin p = p + 2; update u set n = n + 2 where id < 3; end suspend; end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id in (select y.n from u y where y.id >= :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id in (select y.n from u y where y.id >= 1) into r do begin p = p + 2; delete from u where id = :r + 1; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where exists (select 1 from u y where y.id = :p) into r do begin p = p + 3; suspend; end end^
execute block returns (r int, p int) as begin p = 0; while (p < 3) do begin p = p + 1; select max(y.n) from u y where y.id = :p into r; suspend; select count(*) from t x where x.id > (select max(y.n) from u y where y.id = :p) into r; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from u y where y.id = :p or y.id = x.id - 20) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select avg(y.n) from u y where y.id = :p) into r do begin p = p + 2; update t set k = 0 where id = :r + 1; suspend; end end^
rollback^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from u y where y.id < 3) into r do begin p = p + 2; update u set n = n + 2 where id < 3; update t set k = 0 where id = :r + 1; suspend; end end^
rollback^
execute block returns (r int, p int) as declare q int = 0; begin while (q < 3) do begin q = q + 1; p = q; for select x.id from t x where x.k > (select max(y.n) from u y where y.id = :p) into r do begin p = p + 1; update t set k = k - 1 where id = :r + 2; suspend; end end end^
rollback^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.k > :p and x.id <> (select min(y.n) + 3 from u y where y.id > :p) into r do begin p = p + 1; delete from u where id < 4; update t set k = k + 1 where id = :r + 1; suspend; end end^
rollback^
SQL
same "a loop whose subquery reads a UNION" 50 <<'SQL'
create table t(id int not null primary key, k int); create table u(id int, n int); create table w(id int, n int); insert into t select n, n from generate_series(1, 8) as g(n); insert into u select n, n from generate_series(1, 4) as g(n); insert into w select n, n from generate_series(5, 8) as g(n); create view vv as select id, n from u union all select id, n from w; create view v1 as select id, n from u; commit;
set term ^;
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from vv y where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from v1 y where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from (select * from u) y where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from u y join w z on y.id = z.id - 4 where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from vv y where y.id < 3) into r do begin p = p + 2; update u set n = n + 2; suspend; end end^
rollback^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select first 1 y.n from vv y where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select first 1 y.n from u y where y.id = :p) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) + :p from u y where y.id = 1) into r do begin p = p + 2; suspend; end end^
execute block returns (r int, p int) as begin p = 1; for select x.id from t x where x.id > (select max(y.n) from u y where y.id = (select max(z.id) from vv z where z.id = :p)) into r do begin p = p + 2; suspend; end end^
SQL
same "a loop that stores what its subquery reads" 30 <<'SQL'
create table t(id int not null primary key, k int, n int, s varchar(5)); create table u(id int not null primary key, k int, n int, s varchar(5)); create index uk on u(k); create table e(id int, k int, n int, s varchar(5));
create view v as select id, k, n, s from t; create view vv (id, k, n) as select id, k, n from t union all select id, k, n from u; commit;
insert into t select g, mod(g*7,23), nullif(mod(g,11),3), 's'||mod(g,4) from generate_series(1,60) as x(g); insert into u select g, mod(g*5,19), nullif(mod(g,7),2), 's'||mod(g,5) from generate_series(1,40) as x(g); commit;
set term ^;
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where x.id in (select y.k from vv y where y.n > 3) into r do begin s = s + r; p = p + 1; insert into u values (:r + 100 + :p * 100, :p, 1, null); end  suspend; end^
rollback^
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where x.id in (select y.k from u y where y.n > 3) into r do begin s = s + r; p = p + 1; insert into u values (:r + 100 + :p * 100, :p, 1, null); end  suspend; end^
rollback^
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where x.id in (select y.k from vv y where y.n > 3) into r do begin s = s + r; p = p + 1; end  suspend; end^
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where x.id in (select y.k from vv y) into r do begin s = s + r; p = p + 1; insert into u values (:r + 100 + :p * 100, :p, 1, null); suspend; end  suspend; end^
rollback^
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where x.id in (select y.k from vv y) into r do begin s = s + r; p = p + 1; insert into u values (:r + 100 + :p * 100, :p, 1, null); end  suspend; end^
rollback^
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where x.id in (select y.k from u y) into r do begin s = s + r; p = p + 1; insert into u values (:r + 100 + :p * 100, :p, 1, null); end  suspend; end^
rollback^
execute block returns (r int, s int, p int) as begin s = 0; p = 7; for select x.id from t x where exists (select 1 from vv y where y.k = x.id) into r do begin s = s + r; p = p + 1; insert into u values (:r + 100 + :p * 100, :p, 1, null); end  suspend; end^
rollback^
SQL
same "a subquery of the select list: its type, and its error" 50 <<'SQL'
create table t(id int not null primary key, k int); create table u(id int, k int, b bigint, s varchar(7)); insert into t values (1,1); insert into t values (2,1); insert into u values (1,1,1,'a'); insert into u values (2,2,2,'b'); commit;
select x.id, (select count(*) from u) a from t x;
select x.id, (select k from u where id = 5) a from t x;
select x.id, (select b from u where id = 1) a from t x;
select x.id, (select s from u where id = 1) a from t x;
select x.id, (select k from u) a from t x;
select x.id, (select k from u) a from t x where x.id > 5;
select (select k from u) a from rdb$database;
select x.id, 1 + (select k from u where id = 1) a from t x;
select x.id, (select sum(k) from u) a from t x order by 1;
select x.id, (select 1/0 from u where id = 1) a from t x where x.id > 5;
rollback; drop table t; drop table u; commit;
create table t(id int not null primary key, k int); create table u(id int, k int, b bigint, s varchar(7)); create table e (id int, k int); insert into t values (1,1); insert into t values (2,1); insert into u values (1,1,1,'a'); insert into u values (2,2,2,'b'); commit;
select x.id, (select first 1 y.k from u y where y.id = 5 order by y.id) a from t x;
select x.id, (select y.k from u y where y.id = 5) a from t x;
select x.id, (select first 1 y.k from u y where y.id = 5 order by y.id) a, (select max(y.k) from u y) b from t x;
select x.id, (select max(y.k) from u y where y.id = x.id) a, (select count(y.k) from u y) b from t x;
select x.id, (select max(y.k) from u y where y.id = x.id) a, (select y.k from u y where y.id = 7) b from t x;
select x.id, (select max(y.k) from u y where y.id = x.id) a, (select y.b from u y where y.id = 1) b from t x;
select x.id, (select max(y.k) from u y where y.id = x.id) a, (select y.s from u y where y.id = 1) b from t x;
select x.id, (select max(y.k) from u y where y.id = x.id) a, 5 + (select y.b from u y where y.id = 1) b from t x;
select x.id, (select max(y.k) from u y where y.id = x.id) a, (select y.k from u y) b from t x;
SQL
gen() { python3 - "$1" "$2" <<'P'
import random,sys
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); c=R.choice
print("""create table t(id int not null primary key, k int, n int, s varchar(5)); create table u(id int not null primary key, k int, n int, s varchar(5)); create index uk on u(k); create table e(id int, k int, n int, s varchar(5));
create view v as select id, k, n, s from t; create view vv (id, k, n) as select id, k, n from t union all select id, k, n from u; commit;
insert into t select g, mod(g*7,23), nullif(mod(g,11),3), 's'||mod(g,4) from generate_series(1,60) as x(g); insert into u select g, mod(g*5,19), nullif(mod(g,7),2), 's'||mod(g,5) from generate_series(1,40) as x(g); commit;""")
T=['t','u','v','vv','e','t','u']
def ag(): return c(['max(%s)','min(%s)','sum(%s)','count(%s)','max(%s) + 1','avg(%s)','count(distinct %s)'])%c(['y.id','y.k','y.n'])
def sub(o,var=None,d=0):
    w=c(['','where y.k > %d'%R.randint(0,20),'where y.n = %d'%R.randint(0,9),'where y.id = %s.k'%o,'where y.n is null','where y.k < (select max(z.k) from u z)'] + (['where y.k > :%s'%var,'where y.id = :%s'%var]*2 if var else []))
    return c(['(select %s from %s y %s)'%(ag(),c(T),w)]*4+['(select first 1 y.k from %s y %s order by y.id, y.k)'%(c(T),w),'(select y.k from u y where y.id = %d)'%R.randint(1,45),'(select max(y.k) from t y join u z on y.id = z.id)','(select y.k from u y where y.id < 3)'if R.random()<.15 else '(select max(q.a) from (select k a from u) q)'])
def cond(o,var=None):
    a=lambda: '%s.%s'%(o,c(['id','k','n']))
    return c(['%s = %s','%s > %s','%s <= %s','%s <> %s','%s + 1 = %s'])%(a(),sub(o,var)) if R.random()<.75 else c(['exists (select 1 from u y where y.k = %s)'%a(),'%s in (select y.k from %s y where y.n > 3)'%(a(),c(T)),'%s not in (select y.id from u y)'%a()])
for i in range(N):
    print("select 'Q%d' from rdb$database;"%i); t=c(['t','v','vv','(select * from t)','(select id, k, n from u)'])
    q=R.random()
    if q<.55: print('select x.id, x.k from %s x where %s order by 1, 2;'%(t,cond('x')+(c([' and ',' or '])+cond('x') if R.random()<.4 else '')))
    elif q<.7: print('select x.id, %s a, %s b from %s x where x.id < 9 order by 1, 2, 3;'%(sub('x'),sub('x'),t))
    elif q<.8: print('select first 3 x.id from (select * from t) x where %s;'%cond('x'))
    else:
        b=[]
        for _ in range(R.randint(2,4)):
            b.append(c(['select count(*) from %s x where %s into r;'%(t,cond('x','p')),'select first 1 x.id from (select id, k, n from t) x where %s order by x.id into r;'%cond('x','p'),'for select x.id from t x where %s into r do begin s = s + r; p = p + 1; %s end'%(cond('x','p'),c(['','update u set k = k + 1 where id = :r;','delete from u where id = :r;','suspend;','insert into u values (:r + 100 + :p * 100, :p, 1, null);'])),'update t x set x.k = %s where x.id < 5;'%sub('x','p'),'p = p + 3;']))
            b.append(c(['suspend;','','']))
        print("set term ^;\nexecute block returns (r int, s int, p int) as begin s = 0; p = %d; %s suspend; end^\nset term ;^\nselect sum(k), count(*) from u; select sum(k) from t; rollback;"%(R.randint(0,9),' '.join(b)))
P
}
for seed in 80 82 87 88 90 91 101 104; do
    same "250 random statements, seed $seed" 1500 <<< "$(gen $seed 250)"
done
interpreted=$(grep -c 'a block not compiled' /tmp/fc-serve-subqmix.log)
[ "$interpreted" = 0 ] && echo "OK   every block ran compiled" || { echo "FAIL $interpreted block(s) not compiled"; fail=1; }
[ $fail = 0 ] && echo "PASS subqmix" || echo "FAIL subqmix"
exit $fail
