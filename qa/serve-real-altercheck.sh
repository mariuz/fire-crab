#!/bin/bash
# `ALTER TABLE .. ADD` with a CHECK - alone, several in a statement, on the
# column being added - takes what CREATE TABLE takes, stores the engine's BLR
# and dependencies, and fails where the engine fails; `DROP <column>` takes
# the column's own constraints with it. Beside them, what the probes for it
# found: a bare outer column in a CHECK's or a body's subselect, and
# `IF (EXISTS (SELECT ..))` in a BEFORE trigger.
#
# Both servers run the same script over their own new database, the engine's
# output the only expectation.
#
# Usage: qa/serve-real-altercheck.sh [port]   (default 4990)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4990}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-altercheck.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/altercheck-*.fdb' EXIT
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
    a=$(run 3050 "$D/altercheck-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/altercheck-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}
same "conditions" 90 <<'QSQL'
set list on;
create table t1(a int, "b" varchar(10), c int, d date);
commit;
insert into t1 values(1,'x',5,'2020-01-01');
commit;
alter table t1 add check ("b" <> 'q');
alter table t1 add constraint k2 check (c > 0), add constraint k3 check (a < c);
alter table t1 add constraint k4 check (a between 0 and 100 and c in (5,6,7));
alter table t1 add constraint k5 check (upper("b") like 'X%' or "b" is null);
alter table t1 add constraint k6 check (exists(select 1 from rdb$database));
alter table t1 add constraint k7 check (d > date '2000-01-01');
alter table t1 add e int check (e > 1), add f int;
alter table t1 add constraint k8 check (char_length("b") < 8 and coalesce(a,0) + c < 200);
alter table t1 add constraint k9 check (not (a = 9));
alter table t1 add constraint k10 check (case when a = 1 then 1 else 0 end = 1 or a > 1);
commit;
insert into t1 values(1,'q',5,'2020-01-01',2,1);
insert into t1 values(1,'xa',-5,'2020-01-01',2,1);
insert into t1 values(8,'xa',5,'2020-01-01',2,1);
insert into t1 values(1,'xa',5,'1990-01-01',2,1);
insert into t1 values(1,'xa',5,'2020-01-01',1,1);
insert into t1 values(1,'xa',5,'2020-01-01',2,1);
insert into t1 values(1,'ya',5,'2020-01-01',2,1);
select count(*) from t1;
select rdb$constraint_name n, rdb$constraint_type t from rdb$relation_constraints where rdb$relation_name='T1' order by 1;
select t.rdb$trigger_name n, t.rdb$trigger_type y, t.rdb$trigger_source s, hash(t.rdb$trigger_blr) h from rdb$triggers t where rdb$relation_name='T1' order by 1;
select rdb$dependent_name d, rdb$field_name f, rdb$depended_on_name o from rdb$dependencies order by 1,2,3;
QSQL
same "names, errors and places" 90 <<'QSQL'
create table t2(a int, "b" varchar(10), c int, d date, n numeric(9,2));
create domain dd as int;
create table t3(x dd, y int computed by (x+1), z varchar(5) character set octets);
commit;
alter table t2 add constraint u1 check (nosuch > 0);
alter table t2 add constraint u2 check ("B" = 'x');
alter table t2 add constraint u3 check (upper(nosuch) = 'X');
alter table t2 add constraint u5 check (exists(select 1 from notable));
alter table nota add constraint u9 check (a > 1);
alter table t2 add constraint v1 check ("b" <> ')');
alter table t2 add constraint "v 2" check (a <> 77);
alter table t2 add constraint v3 check (t2.a <> 78 and t2."b" <> 'zz');
alter table t2 add constraint v4 check (n > 1.5);
alter table t2 add constraint v5 check (c > 0), add constraint v6 check (a < c);
alter table t2 add constraint v7 check (a <> (select count(*) from t2 x where x.a = t2.c));
alter table t2 add constraint v8 check ("b" in ('aa','bb') or "b" is null);
alter table t3 add constraint w1 check (x > 1);
alter table t3 add constraint w3 check (z <> 'a');
alter table t2 add constraint v4 check (n > 1.5);
commit;
insert into t2 values (1,'aa',4,null,2);
insert into t2 values (77,'aa',4,null,2);
insert into t2 values (1,'cc',4,null,2);
insert into t2 values (1,'aa',4,null,1);
insert into t3(x) values (1);
insert into t3(x) values (9);
insert into t3(x) values (8);
insert into t3(x,z) values (8,'a');
set list on;
select * from t2; select * from t3;
select t.rdb$trigger_name n, t.rdb$trigger_type y, hash(t.rdb$trigger_blr) h from rdb$triggers t where rdb$system_flag=3 order by 1;
select rdb$constraint_name n, rdb$constraint_type t from rdb$relation_constraints where rdb$relation_name in ('T2','T3') order by 1;
select rdb$dependent_name d, rdb$field_name f, rdb$depended_on_name o from rdb$dependencies order by 1,2,3;
QSQL
same "constraints of a new column" 60 <<'QSQL'
create table p(id int not null primary key);
create table t(a int);
commit;
insert into p values(1);
insert into t values(5);
commit;
alter table t add b int check (b > 0);
alter table t add c int default 3 constraint cc check (c < 10) constraint c2 check (c <> 7);
alter table t add d int references p;
alter table t add "e" int unique;
alter table t add f int constraint fr references p(id) on delete cascade check (f > 0), add g int check (g > a);
alter table t add h varchar(5) check (h in ('a','b')), drop a;
alter table t add i int check (nosuch > 0);
alter table t add l int default 2 not null constraint lu unique check (l > 0);
commit;
insert into t(b) values(0);
insert into t(b,c) values(1,7);
insert into t(b,d) values(1,9);
insert into t(b,"e",f,g) values(1,1,1,1);
insert into t(b,"e",f,g,h,l) values(1,2,1,1,'c',9);
insert into t(b,"e",f,g,h,l) values(1,1,1,1,'a',8);
set list on;
select * from t;
select rdb$constraint_name n, rdb$constraint_type t, rdb$index_name i from rdb$relation_constraints where rdb$relation_name='T' order by 1;
select rdb$field_name, rdb$field_position, rdb$field_id from rdb$relation_fields where rdb$relation_name='T' order by 2;
select t.rdb$trigger_name n, t.rdb$trigger_type y, hash(t.rdb$trigger_blr) h from rdb$triggers t where rdb$system_flag=3 order by 1;
QSQL
same "names spent by failures" 20 <<'QSQL'
set list on;
create table t(a int);
alter table t add b int check (nosuch > 0);
alter table t add c int;
select rdb$field_source c from rdb$relation_fields where rdb$field_name='C' and rdb$relation_name='T';
alter table t add d int unique, add e int check (nosuch > 0);
alter table t add f int check (f>0);
select rdb$field_source f from rdb$relation_fields where rdb$field_name='F' and rdb$relation_name='T';
select rdb$constraint_name n from rdb$relation_constraints where rdb$relation_name='T' order by 1;
select rdb$trigger_name n from rdb$triggers where rdb$relation_name='T' order by 1;
alter table t add g int check (g > 0), add h int check (nosuch > 0);
alter table t add i int check (i>0);
select rdb$field_source f from rdb$relation_fields where rdb$field_name='I' and rdb$relation_name='T';
select rdb$constraint_name n from rdb$relation_constraints where rdb$relation_name='T' order by 1;
select rdb$trigger_name n from rdb$triggers where rdb$relation_name='T' order by 1;
alter table t add j int check (j > 0) unique, drop nope;
alter table t add k int check (k>0);
select rdb$field_source f from rdb$relation_fields where rdb$field_name='K' and rdb$relation_name='T';
select rdb$constraint_name n from rdb$relation_constraints where rdb$relation_name='T' order by 1;
select rdb$trigger_name n from rdb$triggers where rdb$relation_name='T' order by 1;
QSQL
# (one CHECK to a table: a DROP of a checked column takes EVERY CHECK of the
# table on the engine - its query lacks a join, SystemTriggers.epp
# beforeDeleteRelationField - which this server does not do; below)
same "dropping a constrained column" 40 <<'QSQL'
create table p(id int not null primary key);
create table t(a int, b int check (b > 0), c int unique, d int references p, e int, f int not null, g int not null primary key, h int, constraint u2 unique(e,h), n int, o computed by (n+1), id int generated by default as identity);
create table t2(j int, k int, constraint ck check (j > k));
create table t3(m int check (m > (select count(*) from p)), x int);
create table s(id int not null primary key, z int);
create table r(x int references s);
create table t4(a int not null, b int not null, primary key(a,b));
create table r2(x int, y int, constraint fk2 foreign key (x,y) references t4(a,b));
create index ih on t(a);
grant update(d) on t to public;
commit;
alter table t drop b;
alter table t drop c;
alter table t drop d;
alter table t drop e;
alter table t drop f;
alter table t drop g;
alter table t drop n;
alter table t drop a;
alter table t drop id;
alter table t2 drop j;
alter table t2 drop k;
alter table t3 drop m;
alter table s drop id;
alter table r drop x;
alter table r2 drop x;
alter table t4 drop a;
commit;
alter table t2 drop constraint ck;
alter table t2 drop j;
insert into t(a,e,h) values(1,2,3);
insert into t(a,e,h) values(1,2,3);
insert into t3(x) values(0);
select * from t; select * from t2; select * from t3;
set list on;
select rdb$constraint_name n, rdb$constraint_type t from rdb$relation_constraints where rdb$relation_name in ('T','T2','T3','T4','S','R','R2','P') order by 1;
select rdb$trigger_name from rdb$triggers where rdb$system_flag <>1 order by 1;
select rdb$constraint_name n, rdb$trigger_name t from rdb$check_constraints where rdb$constraint_name not starting with 'RDB$' order by 1,2;
select rdb$dependent_name d, rdb$field_name f, rdb$depended_on_name o from rdb$dependencies order by 1,2,3;
select rdb$field_name f, rdb$field_position p, rdb$field_id i from rdb$relation_fields where rdb$relation_name='T' order by 2;
select rdb$generator_name g from rdb$generators where rdb$system_flag = 0 or rdb$system_flag is null or rdb$system_flag = 6 order by 1;
select rdb$privilege p, rdb$field_name f from rdb$user_privileges where rdb$relation_name='T' and rdb$user='PUBLIC';
QSQL
same "subselects reading the row" 60 <<'QSQL'
set list on; set blob all;
create table b(x int, z int);
create table a(p int, y int, constraint q1 check (y > (select count(*) from b where x = y)), constraint q2 check (exists (select 1 from b where z = p and x < y) or p < 100));
commit;
insert into b values(1,200);
insert into a values(1,1);
insert into a values(1,2);
insert into a values(200,2);
insert into a values(300,2);
set term ^;
create procedure pp returns (r int) as begin for select (select count(*) from b where x < y) from a into r do suspend; end^
create trigger tg for b before insert as begin if (exists(select 1 from a where p = new.x and y > 0)) then new.z = 5; end^
set term ;^
commit;
select * from pp;
insert into b values(200,1);
select * from b;
create view vv(q) as select (select count(*) from b where x < y) from a;
select * from vv;
create table qq(a int, constraint zz check (a in (select nocol from b)));
select rdb$trigger_name, rdb$trigger_blr from rdb$triggers where rdb$system_flag=3 and rdb$trigger_type=1 order by 1;
select rdb$procedure_blr from rdb$procedures where rdb$procedure_name='PP';
QSQL
same "EXISTS in a trigger" 10 <<'QSQL'
create table aa(p int, y int);
create table b(x int, z int);
create table b2(x int, z int);
create table b3(x int, z int);
commit;
insert into aa values(200,2);
commit;
set list on;
set term ^;
create trigger t2 for b before insert as begin if (exists(select 1 from aa where p = new.x)) then new.z = 7; end^
create trigger t3 for b2 before insert as declare n int; begin select count(*) from aa where p = new.x into n; new.z = n; end^
create trigger t4 for b3 after insert as begin if (exists(select 1 from aa where p = new.x)) then insert into b2 values(200,3); end^
create procedure q(x int) as begin if (exists(select 1 from aa where p = :x)) then insert into b2 values(200,4); end^
set term ;^
commit;
insert into b values(200,1);
insert into b2 values(200,1);
insert into b3 values(200,1);
execute procedure q(200);
select * from b; select * from b2; select * from b3;
QSQL
same "dependencies of checks" 30 <<'QSQL'
set list on;
create table t1(a int, "b" varchar(10), c int, d date, e int check (e > 1), f int,
 check ("b" <> 'q'),
 constraint k2 check (c > 0), constraint k3 check (a < c),
 constraint k4 check (a between 0 and 100 and c in (5,6,7)),
 constraint k5 check (upper("b") like 'X%' or "b" is null),
 constraint k6 check (exists(select 1 from rdb$database)),
 constraint k7 check (d > date '2000-01-01'),
 constraint k8 check (char_length("b") < 8 and coalesce(a,0) + c < 200),
 constraint k9 check (not (a = 9)),
 constraint k10 check (case when a = 1 then 1 else 0 end = 1 or a > 1));
commit;
insert into t1 values(1,'q',5,'2020-01-01',2,1);
insert into t1 values(1,'xa',5,'1990-01-01',2,1);
insert into t1 values(1,'xa',5,'2020-01-01',2,1);
insert into t1 values(1,'ya',5,'2020-01-01',2,1);
select count(*) from t1;
select t.rdb$trigger_name n, t.rdb$trigger_type y, hash(t.rdb$trigger_blr) h from rdb$triggers t where rdb$relation_name='T1' order by 1;
select rdb$dependent_name d, rdb$field_name f, rdb$depended_on_name o from rdb$dependencies order by 1,2,3;
QSQL
# the other CHECKs of the table stay (the engine loses them, above)
rm -f "$D/altercheck-keep.fdb"
echo "create database '127.0.0.1/$PORT:$D/altercheck-keep.fdb' user '$U' password '$P';" | "$ISQL" -q
got=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$D/altercheck-keep.fdb" 2>&1 <<'QSQL'
create table t(a int, b int check (b > 0), c int, constraint ck check (c > 0)); commit;
alter table t drop b; commit;
insert into t(a,c) values(1,-1);
QSQL
)
case "$got" in *'CHECK constraint "CK"'*) echo "OK   the table's other CHECKs stay";; *) echo "FAIL the table's other CHECKs: $got"; fail=1;; esac
[ $fail = 0 ] && echo "PASS altercheck" || echo "FAIL altercheck"
exit $fail
