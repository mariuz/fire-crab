#!/bin/bash
# A PROCEDURE THAT FINDS ITS ROWS BY A KEY: SELECT INTO, EXISTS, UPDATE and
# DELETE with an indexed column equal to a variable or an expression of them,
# in a loop that changes the same table - so the index of the file is read
# through what the request has written: rows changed to the key and away from
# it, erased, stored, and all of it undone by a block's handler. 100 random
# procedures over 60 rows; then loops of 20,000 keys, which end in a second
# and took from minutes to hours by a scan for each key.
#
# Usage: qa/serve-real-bodykeys.sh [port]   (default 4977)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4977}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_EXEC_SELECT_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-bodykeys.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/bodykeys-*.fdb' EXIT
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
    a=$(run 3050 "$D/bodykeys-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/bodykeys-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

gen() { python3 - "$1" "$2" <<'P'
import random, sys
random.seed(int(sys.argv[1])); N=int(sys.argv[2])
print('''create table t(id int not null primary key, k int, n numeric(9,2), b bigint, s smallint);
create index t_k on t(k); create index t_n on t(n); create descending index t_b on t(b); create index t_s on t(s);
create table l(p int, step int, a bigint, c bigint, d numeric(18,2));
create exception boom 'boom';
commit;
set term ^;
execute block as declare x int = 1; begin while (x <= 60) do begin insert into t values (:x, nullif(mod(:x*7, 11), 3), mod(:x*3, 17)/2.0, nullif(mod(:x*5, 13), 4), mod(:x, 5)); x = x + 1; end end^
set term ;^
commit;''')
def key(v=None):
    c=random.choice(['id','id','k','n','b','s'])
    v=v or random.choice([':i',':j',':i + 1',':i - :j',':x','3','null','cast(:j as bigint)',':i * 2','-:j','coalesce(:x, 2)'])
    return '%s = %s'%(c,v)
def cond():
    c=key()
    r=random.random()
    if r<.3: c+=' and '+random.choice(['k > 2','n is not null','b <> :j','id between 5 and 40','s < 4'])
    elif r<.4: c+=' and '+key()
    return c
def stmt(d):
    r=random.random()
    if r<.30: return 'update t set %s where %s;'%(random.choice(['k = :i','k = k + 1','n = n + 0.5','b = :j','s = mod(id, 7)','k = null','k = :i, b = b + 1','n = :i','id = id + 100','id = -id']),cond())
    if r<.42: return 'delete from t where %s;'%cond()
    if r<.55: return 'q = q + 1; insert into t values (:q, :i, :j, :i + :j, mod(:i, 6));'
    if r<.75: return 'select count(*), sum(k), sum(n) from t where %s into u, v, w; st = st + 1; insert into l values (:pn, :st, :u, :v, :w);'%cond()
    if r<.82: return 'x = null; select max(b) from t where %s into x;'%cond()
    if r<.88 and d<2: return 'begin %s %s x = 1/0; when any do x = 5; end'%(stmt(d+1),stmt(d+1))
    if r<.94 and d<2: return 'if (exists (select 1 from t where %s)) then begin %s end else begin %s end'%(cond(),stmt(d+1),stmt(d+1))
    return 'j = mod(j + 3, 9);'
for p in range(N):
    body='\n    '.join(stmt(0) for _ in range(random.randint(3,7)))
    print('''select 'PROC %d' from rdb$database;
set term ^;
create procedure p%d as
declare i int = 1; declare j int = 2; declare x int; declare q int = 1000; declare st int = 0; declare pn int = %d;
declare u bigint; declare v bigint; declare w numeric(18,2);
begin
  while (i <= 12) do begin
    %s
    i = i + 1;
  end
end^
set term ;^
commit;
execute procedure p%d;
select * from t order by id;
select step, a, c, d from l where p = %d order by step;
rollback;'''%(p,p,p,body,p,p))
P
}
same "100 random procedures, seed 1" 5000 <<< "$(gen 1 100)"
same "100 random procedures, seed 2" 5000 <<< "$(gen 2 100)"
big() { cat <<'SQL'
create table t(id int not null primary key, k int);
create table t2(id int, k int);
set term ^;
create procedure p1 (n int) as declare i int = 1; begin while (i<=n) do begin insert into t values(:i,mod(:i,7)); i=i+1; end end^
create procedure p2 (n int) as declare i int = 1; begin while (i<=n) do begin insert into t2 (id, k) values(:i,:i); i=i+1; end end^
create procedure p3 as declare i int; begin for select id from t2 into :i do update t set k = :i + 1 where id = :i; end^
create procedure p4 as declare i int; begin for select id from t2 into :i do delete from t where id = :i + 10; end^
create procedure p5 returns (c bigint, s bigint) as declare i int; begin s = 0; for select id from t2 into :i do begin c = null; select k from t where id = :i into c; s = s + coalesce(c, 0); end suspend; end^
commit^
execute procedure p1 (20000)^
execute procedure p2 (20000)^
execute procedure p3^
select * from p5^
execute procedure p4^
select * from p5^
select count(*), sum(id), sum(k) from t^
execute block as declare i int; begin for select id from t2 into :i do insert into t values (:i + 30000, 1); end^
select count(*), sum(id), sum(k) from t^
set term ;^
SQL
}
t0=$SECONDS
same "loops of 20,000 keys" 12 <<< "$(big)"
[ $((SECONDS - t0)) -lt 60 ] && echo "OK   ...in less than a minute" || { echo "FAIL ...took $((SECONDS - t0)) s"; fail=1; }
[ $fail = 0 ] && echo "PASS bodykeys" || echo "FAIL bodykeys"
exit $fail
