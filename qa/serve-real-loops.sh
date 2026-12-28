#!/bin/bash
# FOR SELECT loops whose body changes what the loop reads: its table, or a
# variable of its condition. The engine fetches a row when the loop comes to it
# and judges it by the variables of then - but sees each record as it was when
# the loop began, or at the last SUSPEND after that. Both servers run the same
# script, the engine's output the only expectation; then 800 random blocks.
#
# Not here (TODO): a declared cursor, a join and an ORDER BY in index order over
# the table written with a SUSPEND in the loop; a loop that meets rows it stored
# itself (their place on the page decides); an error after a SUSPEND, which
# leaves the work before it.
#
# Usage: qa/serve-real-loops.sh [port]   (default 4987)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4987}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-loops.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/loops-*.fdb' EXIT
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
    a=$(run 3050 "$D/loops-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/loops-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "loops with and without SUSPEND" 60 <<'SQL'
create table t(id int not null primary key, k int); create table u(id int, k int);
insert into t select n, n from generate_series(1, 6) as g(n); insert into u select n, n from generate_series(1, 6) as g(n);
create table l(a int, b int, c varchar(20));
commit;
set term ^;
create procedure g1 as declare i int; declare k int; begin for select id, k from t into i, k do begin insert into l values (:i, :k, 'plain'); update t set k = k + 100 where id = :i + 1; end end^
create procedure g2 as declare i int; declare k int; begin insert into l values (0,0,'x'); update t set k = k + 1 where id = 5; for select id, k from t into i, k do begin insert into l values (:i, :k, 'changes'); update t set k = k + 100 where id = :i + 1; end end^
create procedure g3 as declare i int; declare k int; begin for select a.id, b.k from u a join t b on a.id = b.id into i, k do begin insert into l values (:i, :k, 'join'); update t set k = k + 100 where id = :i + 1; end end^
create procedure g4 as declare i int; declare k int; begin for select id, k from t order by id into i, k do begin insert into l values (:i, :k, 'nav'); delete from t where id = :i + 1; insert into t values (:i + 100, 0); end end^
create procedure g6 as declare i int; declare k int; begin for select id, k from t where exists (select 1 from u where u.id = t.id and u.k = t.k) into i, k do begin insert into l values (:i, :k, 'sub'); update u set k = k + 100 where id = :i + 1; end end^
create procedure g7 as begin for select id, k from t as cursor c do begin insert into l values (c.id, c.k, 'as cursor'); update t set k = k + 100 where id = c.id + 1; end end^
create procedure g8 returns (i int, k int) as begin for select id, k from t into i, k do begin suspend; update t set k = k + 100 where id = :i + 1; if (i = 3) then begin suspend; update t set k = k + 1000 where id = 4 or id = 5; end end end^
set term ;^
commit;
execute procedure g1; select * from l; rollback;
execute procedure g2; select * from l; rollback;
execute procedure g3; select * from l; rollback;
execute procedure g4; select * from l; rollback;
execute procedure g6; select * from l; rollback;
execute procedure g7; select * from l; rollback;
select * from g8; rollback;
SQL
same "rows changed, erased and stored further on" 80 <<'SQL'
create table t(id int not null primary key, k int, s int);
insert into t select n, n, 0 from generate_series(1, 12) as g(n);
commit;
set term ^;
execute block returns (i int, k int) as begin for select id, k from t into i, k do begin update t set k = k + 100 where id = :i + 1; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t order by k into i, k do begin update t set k = k + 100 where id = :i + 1; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t into i, k do begin delete from t where id = :i + 1; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t where k > 5 into i, k do begin update t set k = 6 where id = :i + 1 or id = 12 - :i; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t where id between 3 and 9 into i, k do begin update t set id = id + 100 where id = :i + 1; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t where id between 3 and 9 into i, k do begin update t set k = k + 100 where id = :i + 1; suspend; end end^
rollback^
rollback^
rollback^
execute block returns (i int, k int) as begin for select id, k from t into i, k do begin if (i < 5) then insert into t values (100 + :i, 1, 1); suspend; end end^
rollback^
create index ts on t(s)^
commit^
execute block returns (i int, k int) as begin for select id, k from t where mod(k, 3) = 0 into i, k do begin update t set k = 3 where id = :i + 1; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t where k > 5 into i, k do begin insert into t values (:i + 100, :k - 1, 0); suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t into i, k do begin begin update t set k = 50 where id = :i + 1; if (mod(i, 2) = 0) then i = 1/0; when any do k = 0; end suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t into i, k do begin delete from t where id > :i and mod(id, 2) = 0; insert into t values (200 + :i, 7, 7); if (i > 220) then exception; suspend; if (i > 205) then leave; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t where s = 0 into i, k do begin update t set s = 1 where id = :i + 1; suspend; end end^
rollback^
execute block returns (i int, k int) as declare j int; begin for select id, k from t into i, k do begin for select id from t where id > :i and id < :i + 3 into j do update t set k = k + :j where id = :j; suspend; end end^
rollback^
execute block returns (i int, k int) as begin for select id, k from t order by s, k desc into i, k do begin update t set k = k + 100 where id = :i - 1; suspend; end end^
rollback^

SQL
same "a variable of the condition moves" 40 <<'SQL'
create table t(id int not null primary key, k int, s int);
insert into t select n, n, 0 from generate_series(1, 12) as g(n);
commit;
set term ^;
execute block returns (i int, x int) as begin x = 3; for select id from t where k > :x into i do begin x = x + 2; suspend; end end^
execute block returns (i int, x int) as begin x = 3; for select id from t where id > :x into i do begin x = x + 2; suspend; end end^
execute block returns (i int, x int) as begin x = 3; for select id from t where k <= :x into i do begin x = 6; suspend; end end^
execute block returns (i int, x int) as begin x = 3; for select id, :x + k from t into i, x do begin suspend; end end^
execute block returns (i int, x int) as begin x = 3; for select id, :x + k from t order by k into i, x do begin suspend; end end^
create procedure p(n int) returns (i int, x int) as begin x = 3; for select id from t where k > :x into i do begin x = x + 2; suspend; end end^
set term ;^
select * from p(1);
set term ^;
execute block returns (i int, x int) as begin x = 9; for select id from t where k <= :x into i do begin x = x - 1; suspend; end end^
execute block returns (i int, x int) as begin x = 3; for select id from t where k <= :x order by k into i do begin x = x + 2; suspend; end end^
execute block returns (i int, x int) as begin x = 1; for select id from t where 12 / :x > 0 into i do begin x = 0; suspend; end end^
execute block returns (i int, x int) as begin x = 1; begin for select id from t where 12 / :x > 0 into i do begin x = 0; suspend; end when any do begin x = 5; insert into t values (77, 7, 7); end end for select id from t where k = 7 into i do suspend; end^
rollback^
set term ;^
SQL
gen() { python3 - "$1" "$2" g <<'P'
import random,sys
G=len(sys.argv)>3
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); c=R.choice
print("""create table t(id int not null primary key, k int, n int, s varchar(10));
create index tn on t(n);
insert into t select n, mod(n * 7, 13), mod(n, 5), 's' || mod(n, 3) from generate_series(1, 25) as g(n);
create table l(a int, b int);
commit;""")
def cond():
    return c(['','','where k > :x','where k <= :x','where k > %d'%R.randint(0,9),'where n = %d'%R.randint(0,4),*([] if G else ['where n >= :x']),'where id between %d and %d'%(R.randint(1,8),R.randint(9,25)),
      "where s = 's1'","where s = 's' || :x",'where k between 2 and 9 and n < 4','where mod(k + :x, 3) = 0','where id > :x','where k is null or k > 5',"where s starting with 's' and k <> :x"])
def tgt():
    return c(['id = :i + %d'%R.randint(1,4),'id = :i - %d'%R.randint(1,4),'id = :i','id > :i and k > %d'%R.randint(3,11),'id < :i','k = :kk','n = %d and id > :i'%R.randint(0,4),'id = %d'%R.randint(1,30)])
def st(d=0):
    if d==0 and G and R.random()<.12: return "insert into l values (:i, :c);"
    r=R.random()
    if r<.35: return "update t set %s where %s;"%(c(['k = k + 1','k = :x','k = %d'%R.randint(0,12),"s = 's1'","s = 's' || :x",'k = null','n = mod(n + 1, 5)','k = :i, s = null']),tgt())
    if r<.5: return "delete from t where %s;"%tgt()
    if r<.62 and not G: return "q = q + 1; if (q < 340) then insert into t values (:q, mod(:q, 13), mod(:i, 5), 's' || mod(:i, 3));"
    if r<.8: return c(['x = x + 1;','x = x - 1;','x = mod(x + 3, 7);','x = mod(i, 4);'])
    if r<.86: return "if (mod(i, %d) = 0) then %s"%(R.randint(2,5),c(['leave;','continue;']))
    if r<.93 and d==0: return "begin %s x = x / %s; %s when any do begin %s end end"%(st(1),c(['0','1','mod(i, 2)']),st(1),st(1))
    if d==0: return "for select id from t %s into j do begin %s c = c + 1; end"%(c(['where k > 4','where id > :i','where n = 2 order by k']),st(1))
    return "c = c + 1;"
for p in range(N):
    sel=c(['id, k','id, k','id, :x + k','id, k + :c'])
    order=c(['','','','order by k','order by s, k'])
    print("select 'BLOCK %d' from rdb$database;\nset term ^;"%p)
    body=' '.join(st() for _ in range(R.randint(1,3)))
    if R.random()<.3: body='suspend; '+body
    else: body+=' suspend;'
    out=c(['i, kk','i, kk','i, x'])
    print("execute block returns (i int, kk int, x int, j int, c int) as declare q int = 300; begin x = %d; c = 0; for select %s from t %s %s into %s do begin c = c + 1; if (c > 400) then leave; %s end end^"%(R.randint(0,6),sel,cond(),order,out,body))
    print("set term ;^\nselect * from t order by id;\nrollback;")
P
}
for seed in 1 2 3 4; do
    same "200 random loops, seed $seed" 3000 <<< "$(gen $seed 200)"
done
served=$(grep -c 'exe_proc_write served' /tmp/fc-serve-loops.log)
[ "$served" -ge 600 ] && echo "OK   the compiled route ran them" || { echo "FAIL only $served ran on the compiled route"; fail=1; }
[ $fail = 0 ] && echo "PASS loops" || echo "FAIL loops"
exit $fail
