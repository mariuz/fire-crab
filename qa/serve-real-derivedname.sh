#!/bin/bash
# A NAME THAT A DERIVED TABLE OR A CTE DOES NOT HAVE: the engine's -206 with the
# name and its place, the 42702 of one that two of them have, wherever the name
# stands - a select list, WHERE, GROUP BY, HAVING, ORDER BY, a join, a body of
# either. Both servers run the same script over their own new database, the
# engine's output the only expectation.
#
# Usage: qa/serve-real-derivedname.sh [port]   (default 4985)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4985}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-derivedname.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/derivedname-*.fdb' EXIT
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
    a=$(run 3050 "$D/derivedname-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/derivedname-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}
same "a derived table" 60 <<'QSQL'
create table t(id int); commit;
select nope from (select id from t) x;
select x.nope from (select id from t) x;
select db_key from (select id from t) x;
select nope from t;
with c as (select id from t) select nope from c;
create view v as select id from t; commit;
select nope from v;
select id from (select id from t) x where nope=1;
select id from (select id from t) x order by nope;
select nope+1 from (select id from t) x;
select nope from (select id from t) x join t on 1=1;
QSQL
same "every clause" 200 <<'QSQL'
create table t(id int, n int); create table u(id int); create view v as select id from t; commit;
select id from (select id from t) x, t;
select id from (select id from t) x, (select id from t) y;
select id from t join (select id from t) x on 1=1;
select id from v, (select id from t) y;
with c as (select id from t) select id from c, t;
with c as (select id from t), d as (select id from t) select id from c, d;
with c as (select id from t) select id from c a, c b;
with c as (select nope from t) select id from c;
with c as (select nope from t) select nope2 from c;
with c as (select id from t) select id, nope from c;
with c(a) as (select id from t) select id from c;
with c(a) as (select id from t) select c.id from c;
with c as (select id from t), d as (select nope from c) select id from d;
with c as (select id from t) select id from c where nope=1 order by nope2;
with c as (select id from t) select id from t where nope=1;
with c as (select id from t) select id from t where id in (select nope from c);
with recursive c as (select id from t union all select c.id+1 from c where c.id<3) select nope from c;
with recursive c as (select id from t union all select c.nope from c where c.id<3) select id from c;
select x.id, x.n from (select id from t) x;
select a from (select id from t) x(a) where id=1;
select x.id from (select id a from t) x;
select id from (select nope from t) x;
select id from (select id from (select id a from t) y) x;
select count(*) from (select id from t) x group by nope;
select id from (select id from t) x group by id having nope>1;
select id from (select id from t) x where exists (select 1 from u where u.id=x.nope);
select id from (select id from t) x where exists (select 1 from u where nope=1);
select (select nope from u) from (select id from t) x;
select nope from (select id from t union select id from u) x;
select nope from (select count(*) c from t) x;
update t set n=(select nope from (select id from u) x);
delete from t where id=(select nope from (select id from u) x);
select X."id" from (select id from t) x;
select id from (select id from t);
select nope from (select id from t);
select id a from (select id from t) x order by a;
select id a from (select id from t) x order by b;
select id, id from (select id from t) x order by id;
QSQL
same "recursion, types and stars" 80 <<'QSQL'
create table t(id int, n int); create table u(id int, n int); commit;
insert into t values(1,1);commit;
with recursive c as (select id from t union all select c.nope from c where c.id<3) select id from c;
with recursive c as (select id from t union all select c.id+1 from c where c.nope<3) select id from c;
with recursive c as (select id from t union all select nope from c where c.id<3) select id from c;
with recursive c as (select id from t union all select u.id from c join u on u.id=c.nope) select id from c;
select x.id from (select id, n nn from t) x where x.n=1;
select max(nope) from (select id from t) x;
select id, count(*) from (select id,n from t) x group by n;
select n from (select id,n from t) x group by n having id>1;
select id from (select id,n from t) x order by 3;
select * from (select id,n from t) x order by 3;
select * from (select id,n from t) x join u on x.id=u.id order by u.nope;
select * from (select id,n from t) x left join u on id=1;
select * from (select id,n from t) x left join u on x.nn=u.id;
select sum(s) from (select 'a' s from t) x;
select coalesce(id,'a') , nope from (select id from t) x;
select id from t x, (select x.id from u) y;
select id from (select x.id from t) y, t x;
QSQL
[ $fail = 0 ] && echo "PASS derivedname" || echo "FAIL derivedname"
exit $fail
