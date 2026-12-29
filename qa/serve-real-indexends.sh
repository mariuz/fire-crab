#!/bin/bash
# One end of an index: FIRST n .. ORDER BY an indexed column of a view or a
# derived table, and MIN / MAX, read a few entries and stop - over rows changed,
# erased, rolled back and put back, with NULLs at one end. The answers are the
# engine's; that the index was read shows in the last check, which is a ratio of
# two times on one machine.
#
# Usage: qa/serve-real-indexends.sh [port]   (default 4903)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4903}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-indexends.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/indexends-*.fdb' EXIT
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
    a=$(run 3050 "$D/indexends-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/indexends-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

ends() { python3 - "$1" "$2" <<'P'
import random,sys
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); c=R.choice
print("""create table t(id int not null primary key, k int, n numeric(9,2), b bigint, s varchar(10));
create index tk on t(k); create descending index tn on t(n); create index tb on t(b); create descending index tbd on t(b);
create table e(id int not null primary key, k int); create index ek on e(k); create view ve as select id, k from e;
create view v as select id, k, n, b, s from t; create view w (a, c) as select id, k from t where k > 20; commit;
insert into t select n, nullif(mod(n * 7, 900), 5), nullif(n * 0.25, 7.5), n * 3, 's' || mod(n, 3) from generate_series(1, 1500) as g(n);
commit; set autoddl off;""")
cols=['id','k','n','b']
def q():
    f=c(['min','max']); col=c(cols); w=c(['','','',"where s = 's1'",'where %s > %d'%(col,R.randint(-20,1400)),'where %s <= %d'%(col,R.randint(0,1400)),'where k = %d'%R.randint(0,900),'where k is null'])
    return c(['select {f}({c}) from t {w};','select {f}({c}) from t;','select {f}({c}) from v {w};','select {f}({c}) from (select * from t where s <> \'s2\') x {w};','select {f}(a) from w;','select {f}(c) from w;','select {f}(k) from e;','select {f}(id) from ve;',
      'select id from t where {c} = (select {f}({c}) from t);','select {f}({c}) + 1, {f}({c}) from t {w};','select id, (select {f}(y.{c}) from t y) from t where id < 40 and {c} > (select {f}({c}) - 30 from t);','select first 5 id, {c} from v order by {c} desc;','select first 5 id from t order by {c} desc, id;','select first 3 {c} from (select * from t) x order by {c};','select {f}(distinct {c}) from t;','select {f}(id), {f}(k) from t;']).format(f=f,c=col,w=w)
def d():
    a=R.randint(1,1500); return c(['delete from t where {c} = (select {f}({c}) from t);','delete from t where id between %d and %d;'%(a,a+R.randint(0,300)),'update t set {c} = {c} + 2000 where id = %d;'%a,'update t set {c} = null where {c} > (select max({c}) - 50 from t);' ,'update t set k = -k where id between %d and %d;'%(a,a+5),
      'insert into t values (%d, %d, %d, %d, \'x\');'%(R.randint(2000,99999),R.randint(-900,2000),R.randint(-900,2000),R.randint(-10**12,10**12)),'insert into e values (%d, null);'%R.randint(1,9999),'delete from e;','rollback;','rollback;','commit;','savepoint a;','rollback to a;']).format(f=c(['min','max']),c=c(['k','b','n']))
for i in range(N):
    print(q() if R.random()<.7 else d())
P
}
firsts() { python3 - "$1" "$2" <<'P'
import random,sys
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); c=R.choice
print("""create table t(id int not null primary key, k int, n numeric(9,2), b bigint, s varchar(10));
create index tk on t(k); create descending index tkd on t(k); create unique index tn on t(n); create descending index tb on t(b);
insert into t select n, nullif(mod(n * 7, 900), 5), n * 0.25, n * 3, 's' || mod(n, 3) from generate_series(1, 1500) as g(n);
commit;
update t set k = k + 1000 where mod(id, 11) = 0; update t set k = k - 1000 where mod(id, 22) = 0; update t set n = n + 1000 where mod(id, 13) = 0; delete from t where mod(id, 17) = 0;
commit;
create view v as select id, k, n, b, s from t where k > 20;
create view w (a, c) as select id, n from t;
commit;""")
for i in range(N):
    f=c(['first 3','first 1','first 7 skip 2','first 0','first 40','first 200'])
    col=c(['id','k','n','b']); d=c(['','',' desc'])
    wh=c(['','',"where s = 's1'",'where %s > %d'%(col,R.randint(0,1400)),'where %s <= %d'%(col,R.randint(0,1400)),'where id > %d'%R.randint(1,1500),'where mod(id, 5) = 0','where k = %d'%R.randint(0,900),'where %s is not null'%col,'where %s between 100 and 300'%col,"where %d < %s and s <> 's2'"%(R.randint(0,1500),col)])
    q=c(['select {f} * from v {w} order by {o}','select {f} * from (select * from t) x {w} order by {o}','select * from (select {f} id, k, n, b, s from t {w} order by {o}) x','select {f} x.id from (select * from t where b > 50) x {w} order by {o}',
       'select count(*), sum(id) from (select {f} * from t {w} order by {o}) x'])
    print(q.format(f=f,w=wh,o=col+d)+';')
P
}
for seed in 1 2 3; do
    same "200 random MIN and MAX among changes, seed $seed" 300 <<< "$(ends $seed 200)"
done
# (rows with equal keys come in the index's order on both: the answers are the
# whole result where the key is unique, and its sum where it is not)
for seed in 1 2 3; do
    same "200 random FIRST .. ORDER BY, seed $seed" 300 <<< "$(firsts $seed 200)"
done
# (600,000 rows: a total is folded while it is read, and a scan of 100,000 was
# no longer three times what thirty answers cost to send)
DB="$D/indexends-big.fdb"; rm -f "$DB"
echo "create database '127.0.0.1/$PORT:$DB' user '$U' password '$P'; create table t(id int not null primary key, k int); create view v as select * from t; insert into t select n, n from generate_series(1, 600000) as g(n); commit;" | "$ISQL" -q
took() { # <statement>: thirty times, in ms
    local a b sql=''
    for _ in $(seq 30); do sql+="$1"$'\n'; done
    a=$(awk '{printf "%d", $1 * 1000000000}' /proc/uptime); "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$DB" <<< "$sql" >/dev/null 2>&1; b=$(awk '{printf "%d", $1 * 1000000000}' /proc/uptime)
    echo $(((b - a) / 1000000))
}
whole=$(took 'select sum(k) from t;')
for q in 'select max(id) from t;' 'select min(id) from t;' 'select first 3 k from v order by id;'; do
    one=$(took "$q")
    if [ $((one * 3)) -lt "$whole" ]; then echo "OK   ends: $q reads an end of the index"; else echo "FAIL ends: $q took $one ms, a scan $whole ms"; fail=1; fi
done
rm -f "$DB"
[ $fail = 0 ] && echo "PASS indexends" || echo "FAIL indexends"
exit $fail
