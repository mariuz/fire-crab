#!/bin/bash
# `RDB$DB_KEY`: a record's key as a value - in a select list, a WHERE, a join,
# an ORDER BY, a RETURNING, a body, a view, a subselect - its describe, the
# errors it gets, a lookup by it, and `MAKE_DBKEY`. Both servers run the same
# script over their own new database, the engine's output the only expectation.
#
# Usage: qa/serve-real-dbkey.sh [port]   (default 4986)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4986}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
# (under a cap: a key read as a field once sized a list by its number, 4 GB)
( ulimit -c 0; ulimit -v 3000000; exec "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" ) >/tmp/fc-serve-dbkey.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/dbkey-*.fdb' EXIT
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
    a=$(run 3050 "$D/dbkey-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/dbkey-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}
same "reads and writes" 150 <<'QSQL'
create table t(id int, f varchar(5));
create table u(id int, k char(8) character set octets);
commit;
insert into t values(1,'a'); insert into t values(2,'b'); insert into t values(3,'c');
commit;
set list on;
select id, rdb$db_key from t;
select t.rdb$db_key, t.* from t order by 1 desc;
select rdb$db_key from rdb$database;
select id from t where rdb$db_key = (select min(rdb$db_key) from t);
select count(*) from t where rdb$db_key is not null;
select a.id, b.id from t a join t b on a.rdb$db_key = b.rdb$db_key order by 1;
select a.id, b.id from t a left join t b on a.rdb$db_key = b.rdb$db_key and b.id>1 order by 1;
select a.rdb$db_key k from t a left join t b on b.id=99 where b.rdb$db_key is null;
insert into u select id, rdb$db_key from t;
select t.id, t.f from t join u on t.rdb$db_key = u.k order by 1;
select id from t where rdb$db_key in (select k from u where id<3) order by id;
select id, k from (select id, rdb$db_key k from t) x where x.k is not null order by id;
update t set f = 'z' where rdb$db_key = (select k from u where id=2);
select * from t;
delete from t where rdb$db_key = (select k from u where id=1);
select * from t;
select id from t order by rdb$db_key desc;
select count(distinct rdb$db_key) from t;
select octet_length(rdb$db_key), char_length(rdb$db_key) from t;
insert into t values(9,'n') returning rdb$db_key;
update t set f='q' where id=9 returning id, rdb$db_key;
set term ^;
execute block returns(i int, k char(8) character set octets) as begin
 for select id, rdb$db_key from t into i, k do suspend; end^
execute block returns(i int, j int) as declare k char(8) character set octets; begin
 for select id, rdb$db_key from t into i, k do begin
  select id from t where rdb$db_key = :k into j; suspend; end end^
create procedure p returns(i int, k char(8) character set octets) as begin
 for select id, rdb$db_key from t into i, k do begin update t set f='p'||id where rdb$db_key = :k; suspend; end end^
set term ;^
commit;
select * from p;
create view v as select id, rdb$db_key k from t;
create view v1 as select id, f from t;
create view v2(a,b) as select a.id, b.id from t a join t b on a.id=b.id;
commit;
select * from v;
select id, rdb$db_key from v1;
select a, rdb$db_key, octet_length(rdb$db_key) from v2;
select id, count(*) from t group by id, rdb$db_key;
select cast(rdb$db_key as varchar(8) character set octets) from t;
select rdb$db_key || 'x' from t;
select rdb$db_key from t union all select rdb$db_key from t;
select first 1 rdb$db_key from t where rdb$db_key > x'0000000000000000';
select t.id from t where t.rdb$db_key = x'8000000001000000';
set planonly;
select id from t where rdb$db_key = x'8000000001000000';
QSQL
same "describe and names" 30 <<'QSQL'
create table t(id int, db_key int); commit; insert into t values(1,2); commit;
set sqlda_display on;
select rdb$db_key, db_key, rdb$db_key k, t.rdb$db_key from t;
select x.db_key from (select rdb$db_key from t) x;
select * from (select rdb$db_key from t) x;
select min(rdb$db_key), rdb$db_key||'a' from t group by rdb$db_key;
with c as (select rdb$db_key from t) select * from c;
QSQL
same "views" 60 <<'QSQL'
create table t(id int, f varchar(5)); create table u(id int, g int); commit;
insert into t values(1,'a'); insert into t values(2,'b'); insert into u values(1,7); insert into u values(2,8);insert into u values(2,9); commit;
create view v1 as select id, f from t;
create view v2(a,b) as select u.id, t.f from t join u on t.id=u.id;
create view v6 as select v1.id, u.g from u left join v1 on v1.id=u.g;
create view v9 as select id, rdb$db_key k from t;
create view v12(rk) as select rdb$db_key from t;
commit;
select id, rdb$db_key from v1;
select a, rdb$db_key from v2;
select id, rdb$db_key from v6;
select id,k, rdb$db_key from v9;
select * from v10;
select * from v12;
select * from v1 where rdb$db_key = (select min(rdb$db_key) from t);
select v1.*, v1.rdb$db_key from v1 join v2 on v2.a=v1.id;
update v1 set f='zz' where rdb$db_key = (select max(rdb$db_key) from v1) returning id, rdb$db_key;
delete from v1 where rdb$db_key = (select max(rdb$db_key) from v1);
select * from t;
select rdb$dbkey_length, rdb$relation_name from rdb$relations where rdb$system_flag=0 order by 2;
create view v11 as select rdb$db_key from t;
select rdb$view_context c, rdb$base_field b, rdb$field_name n from rdb$relation_fields where rdb$relation_name in ('V9','V12') order by 3;
QSQL
same "views of joins" 60 <<'QSQL'
create table t(id int, f varchar(5)); create table u(id int, g int); create table w(id int); commit;
insert into t values(1,'a'); insert into t values(2,'b'); insert into u values(1,7); insert into u values(2,8); insert into w values(1);insert into w values(3); commit;
create view v1 as select t.id, u.g from t left join u on t.id=u.g;
create view v2 as select t.id, u.g, w.id w from t, u, w where t.id=u.id;
create view v4 as select t.id from t left join v1 on v1.id=t.id+5;
create view v5 as select id from t;
create view v6 as select w.id, v5.id i from w left join v5 on v5.id=w.id;
commit;
select id, rdb$db_key from v1;
select id, rdb$db_key from v2;
select id, rdb$db_key from v4;
select id, i, rdb$db_key from v6;
select t.id, v5.rdb$db_key from t left join v5 on v5.id=t.id+1;
select t.id, v2.rdb$db_key from t left join v2 on v2.id=t.id+1;
select id, rdb$db_key is null from v1;
select x.k from (select rdb$db_key k from v2) x;
select * from v5 a join v5 b on a.rdb$db_key=b.rdb$db_key;
select * from v5 where rdb$db_key=x'8000000001000000';
insert into v5 values(8) returning rdb$db_key;
QSQL
same "binary subselects" 40 <<'QSQL'
create table u(id int, v varchar(8) character set octets, w varchar(8)); commit;
insert into u values(1,'abc','abc');insert into u values(2,x'80FF',null);insert into u values(3,x'C3A9','é');insert into u values(4,x'41','A');commit;
select id from u where v in ('abc');
select id from u where not (v in (select v from u where id=2));
select id from u where v = (select v from u where id=2);
select id from u where v = (select w from u where id=3);
select id from u where not( v in (select w from u where id in (3,4)));
select id from u where not( w in (select v from u where id in (3,4)));
select id from u where v in (select w from u);
select id from u where w in (select v from u where id<>2);
select id from u where v in (x'80FF',x'41');
select id from u where v in (select v from u);
select id from u a where exists (select 1 from u b where b.v=a.v);
select id from u a where not exists (select 1 from u b where b.v=a.v and b.id>1);
select id from u where v > (select v from u where id=3);
select id from u where v > all (select v from u where id=3);
select max(v) from u;
select (select v from u where id=2) from rdb$database;
create table t(id int, f varchar(5)); create table u2(id int, k char(8) character set octets,v varchar(8) character set octets); commit;
insert into t values(1,'a'); insert into t values(2,'b'); insert into u2 select id,rdb$db_key,rdb$db_key from t; commit;
select id from t where rdb$db_key in (select k from u2 where id<3) order by id;
select id from t where rdb$db_key in (select k from u2);
select id from u2 where k in (select k from u2);
select id from t where rdb$db_key in (select rdb$db_key from t);
select id from t where f in (select f from t);
select id from t where rdb$db_key not in (select k from u2);
select id from t where exists(select 1 from u2 where u2.k=t.rdb$db_key);
select id from t where rdb$db_key = any (select k from u2);
select id from u2 where v in (select rdb$db_key from t);
select id from t where rdb$db_key in (select v from u2);
select id from u2 where k in (select cast(f as char(8) character set octets) from t);
QSQL
same "returning into" 15 <<'QSQL'
create table t(id int, n int, f varchar(5)); commit;
insert into t values(1,1,'a'); insert into t values(2,1,'b'); commit;
set term ^;
execute block returns(k char(8) character set octets) as begin insert into t values(4,4,'4') returning rdb$db_key into k; suspend; end^
execute block returns(k char(8) character set octets, i int) as begin update t set f='e' where id=2 returning rdb$db_key, id into k,i; suspend; end^
execute block returns(k char(8) character set octets) as begin delete from t where id=1 returning rdb$db_key into k; suspend; end^
create procedure p3(k char(8) character set octets) returns(i int) as begin select id from t where rdb$db_key=:k into i; suspend; end^
create function f1(i int) returns char(8) character set octets as begin return (select t.rdb$db_key from t where id=:i); end^
commit^
select f1(2) from rdb$database^
execute procedure p3(x'8000000002000000')^
execute block returns(i int,k char(8) character set octets) as begin for select id, rdb$db_key from t order by rdb$db_key desc into i,k do suspend; end^
QSQL
same "MAKE_DBKEY" 60 <<'QSQL'
create table t(id int, n int); create table "low"(id int); commit; insert into t values(1,1); insert into t values(2,null); commit;
select make_dbkey('t',1) from rdb$database;
select make_dbkey('low',1) from rdb$database;
select make_dbkey('"low"',1) from rdb$database;
select make_dbkey('nope',1) from rdb$database;
select make_dbkey('PUBLIC.T',1), make_dbkey('SYSTEM.RDB$RELATIONS',1), make_dbkey('RDB$RELATIONS',1) from rdb$database;
select make_dbkey(128,n) from t;
select make_dbkey(-1,n) from t;
select make_dbkey(128,-1) from t;
select make_dbkey(128,-2) from t;
select make_dbkey(128,1,-1) from t;
select make_dbkey(128,1,2),make_dbkey(128,1,2,3), make_dbkey(128,1,-2,3) from t;
select make_dbkey(null,1) from t;
select make_dbkey(128) from t;
select id from t where rdb$db_key=make_dbkey('T',0);
select id from t where rdb$db_key>make_dbkey('T',0);
set sqlda_display on;
select make_dbkey('T',1), make_dbkey(id,1) from t;
QSQL
same "plans" 18 <<'QSQL'
create table t(id int, n int, f varchar(5)); create index ti on t(id); commit;
set planonly;
select id from t where rdb$db_key = x'8000000001000000';
select id from t where rdb$db_key = x'8000000001000000' and id=1;
select id from t where rdb$db_key in (x'8000000001000000',x'8000000002000000');
select id from t where rdb$db_key > x'8000000001000000';
select id from t where rdb$db_key = x'8000000001000000' order by id;
select id from t where rdb$db_key is null;
select count(*) from t where rdb$db_key = x'8000000001000000';
select id from t where rdb$db_key = 'abc';
select id from t where rdb$db_key = make_dbkey('T',1);
select id from t where n=1 and rdb$db_key = make_dbkey('T',1);
select 1 from rdb$database where rdb$db_key=x'0100000001000000';
QSQL
same "keys that name nothing" 15 <<'QSQL'
create table t(id int); create table u(id int); commit; insert into t values(1);insert into t values(2); insert into u values(1); commit;
create view v as select id from t; commit;
select id from t where rdb$db_key = x'8000000001';
select id from t where rdb$db_key = x'800000000100000000';
select id from t where rdb$db_key = x'8100000001000000';
select id from t where rdb$db_key = 'abc';
select id from t where rdb$db_key = 5;
select id from t where rdb$db_key = x'8000000009000000';
select id from t where rdb$db_key = x'8000000001000000' or rdb$db_key=x'8000000002000000';
select id from v where rdb$db_key = x'8000000001000000';
select id from t where rdb$db_key = x'8000000002000000' and id=2;
select id from t where rdb$db_key = null;
QSQL
same "binary arguments" 30 <<'QSQL'
create table t(id int, n int, f varchar(5)); create index ti on t(id); commit;
set term ^;
create procedure p3(k char(8) character set octets) returns(i int, h varchar(20)) as begin i=octet_length(k); h=hex_encode(k); suspend; end^
create procedure p4(k varchar(8)) returns(i int, h varchar(20)) as begin i=octet_length(k); h=hex_encode(k); suspend; end^
create procedure p5(k varchar(8) character set utf8) returns(i int) as begin i=octet_length(k); suspend; end^
commit^
set term ;^
execute procedure p3(x'8000000002000000');
execute procedure p3(x'80');
execute procedure p3('80');
execute procedure p4(x'41');
execute procedure p4(x'80');
execute procedure p5(x'C3A9');
execute procedure p5(x'80');
select * from p3(x'8000000002000000');
select * from p5(x'C3A9');
select * from t, p3(x'80');
QSQL
[ $fail = 0 ] && echo "PASS dbkey" || echo "FAIL dbkey"
exit $fail
