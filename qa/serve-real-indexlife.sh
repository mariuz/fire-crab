#!/bin/bash
# EXPRESSION AND PARTIAL INDEXES THROUGH THEIR LIFE: unique ones, builds over
# duplicates, ALTER INDEX, SET STATISTICS, dependencies, and a gbak restore.
#
#   qa/serve-real-indexlife.sh [port]
set -u
trap '' PIPE
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"; GBAK="${GBAK:-gbak}"
REAL="${FC_REAL_PORT:-3050}"; PORT="${1:-4995}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; W=$(mktemp -d); LOG="/tmp/fc-indexlife-$PORT.log"
fail=0; ran=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 & srv=$!
sleep 1
sql() { timeout -k 2 90 "$ISQL" -q -user "$U" -password "$P" "$@" 2>&1; }
same() { # <name> <engine file> <our file>
    ran=$((ran + 1))
    if cmp -s "$2" "$3" && [ -s "$2" ]; then echo "OK   $1"
    else echo "DIFF $1"; diff "$2" "$3" | head -20; fail=1; fi; }
clean() { # <name> <file>: the engine's own validation
    ran=$((ran + 1)); local out; out=$("$GFIX" -v -full -user "$U" -password "$P" "127.0.0.1/$REAL:$2" 2>&1)
    if [ -z "$out" ]; then echo "OK   $1"; else echo "DIFF $1: $out"; fail=1; fi; }
script() { # <key> <name>: stdin on both servers
    cat > "$W/$1.sql"; local w F
    for w in "eng:$REAL" "fc:$PORT"; do F="$D/fc-indexlife-$1-$PORT-${w%:*}.fdb"; rm -f "$F"
        echo "create database '127.0.0.1/${w#*:}:$F';" | sql >/dev/null; chmod 666 "$F" 2>/dev/null
        sql "127.0.0.1/${w#*:}:$F" -i "$W/$1.sql" > "$W/$1.${w%:*}"; done
    same "$2" "$W/$1.eng" "$W/$1.fc"; clean "... and the engine validates the file" "$D/fc-indexlife-$1-$PORT-fc.fdb"; }
script unique "a UNIQUE index of an expression or with a WHERE keeps the engine's rule and message" <<'E'
create table t(id int primary key, s varchar(30) character set utf8, n int, d date, b boolean, w varchar(20) character set win1252, m numeric(9,2), f double precision);
create unique index u1 on t computed by (id+1000);
create unique index u2 on t computed by (upper(s));
create unique index u3 on t computed by (n*2) where n > 50;
create unique index u4 on t(m) where m > 5;
create unique index u5 on t computed by (d + 1);
create unique index u6 on t computed by (f/2);
commit;
insert into t(id,s,n,d,m,f) values(1,'ab',60,'2020-01-01',7.25,3);
insert into t(id,s) values(2,'Ab');
insert into t(id,n) values(3,60);
insert into t(id,n) values(4,40);
insert into t(id,n) values(5,40);
insert into t(id,m) values(6,7.25);
insert into t(id,d) values(7,'2020-01-01');
insert into t(id,f) values(8,3);
insert into t(id) values(9);
insert into t(id) values(10);
update t set s='AB' where id=9;
update t set n=61 where id=1;
update t set n=61 where id=4;
update t set id=id where id=1;
update t set n = 60 where id in (4,5);
insert into t(id,s) values(11,null);
delete from t where id=1; insert into t(id,s,n) values(12,'AB',61);
rollback;
select count(*) from t;
create unique index u7 on t computed by (mod(id,2)); 
insert into t(id,s) values(20,'x'); insert into t(id,s) values(22,'y'); insert into t(id,s) values(24,'x'); commit;
create unique index u8 on t computed by (id/100);
create unique index u9 on t computed by (left(s,0));
create unique index u10 on t(b) where id > 5;
alter table t drop s;
select id from t order by id;
E
script build "CREATE UNIQUE INDEX over duplicates, an expression with a WHERE, ALTER INDEX, SET STATISTICS" <<'E'
create table t(id int primary key, s varchar(30) character set utf8, n int);
insert into t values(1,'a',5); insert into t values(2,'A',5); insert into t values(3,'c',50); insert into t values(4,'c',50); commit;
create unique index a on t computed by (upper(s)); 
create unique index b on t computed by (n*2) where n > 10;
create unique descending index b2 on t computed by (n*2);
create unique index c on t computed by (id*3) where n > 10; commit;
create index d on t computed by (upper(s)) where id < 4; commit;
insert into t values(5,'q',60); update t set id=6 where id=5; commit;
select id from t where upper(s)='C';
select rdb$index_name, cast(rdb$condition_source as varchar(60)) c, cast(rdb$expression_source as varchar(60)) x, rdb$statistics from rdb$indices where rdb$relation_name='T' order by 1;
set plan on; drop index d; create index e on t computed by (upper(s)); commit;
select id from t where upper(s)='C'; select id from t where upper(s) starting with 'C'; select id from t where upper(s) >= 'C' order by 1; select id from t where 'C' = upper(s);
select id from t where upper(s)=_utf8 'C'; select id from t where upper(s)=:x;
alter index e inactive; commit; alter index e active; alter index c inactive; commit; alter index c active; commit;
select id from t where upper(s)='C';
insert into t values(9,'q',60); insert into t values(10,'q',61); update t set id=9 where id=10;
set statistics index e; set statistics index c; commit;
select rdb$index_name, rdb$statistics from rdb$indices where rdb$relation_name='T' and rdb$index_inactive = 0 order by 1;
E
script depend "what an index reads is a dependency: ALTER TABLE .. DROP refuses it, DROP TABLE takes it along" <<'E'
create table t(id int primary key, s varchar(30) character set utf8, n int, m int, k int, q int);
create index a on t computed by (upper(s)); create index b on t(m) where n > 10; create index c on t computed by (n+m) where k > 1 or n = 3; create index d on t(q); commit;
set list on;
select rdb$dependent_name d, rdb$dependent_type t, rdb$depended_on_type ot, rdb$field_name f from rdb$dependencies where rdb$dependent_type in (6,37) order by 1,2,4;
alter table t drop s; commit; alter table t drop k; commit; alter table t drop m; commit; alter table t drop q; commit;
alter table t alter s to s2; commit; alter table t alter s type varchar(40) character set utf8; commit;
insert into t values(1,'a',11,3,4,5); commit;
insert into t values(2,'b',12,3,4,6); commit; select * from t;
drop table t; commit; select count(*) from rdb$dependencies where rdb$depended_on_name='T' or rdb$dependent_type in (6,37);
drop table t; commit; select count(*) from rdb$dependencies where rdb$depended_on_name='T' or rdb$dependent_type in (6,37);
E
# (2182 raises "Statement format outdated" when one session drops an index
# and then its column, so the column goes in a second session)
for w in "eng:$REAL" "fc:$PORT"; do F="$D/fc-indexlife-dropcol-$PORT-${w%:*}.fdb"; rm -f "$F"; DB="127.0.0.1/${w#*:}:$F"
    { echo "create database '$DB';" | sql; chmod 666 "$F" 2>/dev/null
    sql "$DB" <<'E'
create table t(id int primary key, s varchar(30) character set utf8, n int, m int, k int, q int);
create index a on t computed by (upper(s)); create index b on t(m) where n > 10; create index d on t(q); create index e on t(q, k); commit;
insert into t values(1,'a',11,3,4,5); commit;
drop index d; drop index e; commit;
E
    sql "$DB" <<'E'
alter table t drop q; commit;
insert into t values(2,'b',12,3,4); commit; insert into t values(3,'b',12,3,4); commit; select * from t where k=4; create index f on t(k); commit; set plan on; select id from t where k=4 order by 1;
select rdb$index_name, rdb$index_id from rdb$indices where rdb$relation_name='T' and rdb$index_inactive=0 order by 1;
E
    } > "$W/dropcol.${w%:*}"; done
same "the column of a dropped index can go, and its slot is used again" "$W/dropcol.eng" "$W/dropcol.fc"
clean "... and the engine validates the file" "$D/fc-indexlife-dropcol-$PORT-fc.fdb"
# gbak: expression, partial, descending, unique and inactive indexes, with and without -i
SRC="$D/fc-indexlife-src-$PORT.fdb"; FBK="$D/fc-indexlife-src-$PORT.fbk"; rm -f "$SRC" "$FBK"
sql <<E
create database '127.0.0.1/$REAL:$SRC'; create table t(id int primary key, s varchar(30) character set utf8, n int);
create index tx on t computed by (upper(s)); create descending index txd on t computed by (n*2); create unique index tu on t computed by (id+1000); create index tp on t(n) where n > 50; create index tpe on t computed by (n+1) where s starting 'a'; create index tin on t computed by (n+7); create index tn on t(s); commit;
set term ^; execute block as declare i int=0; begin while (i<300) do begin insert into t values(:i, iif(mod(:i,3)=0,'a','B')||:i, mod(:i,100)); i=i+1; end end^ set term ;^ commit; alter index tin inactive; commit;
E
"$GBAK" -b -user "$U" -password "$P" "127.0.0.1/$REAL:$SRC" "$FBK"
for i in "" -i; do for w in "eng:$REAL" "fc:$PORT"; do F="$D/fc-indexlife-rest$i-$PORT-${w%:*}.fdb"; rm -f "$F"
    { "$GBAK" -c $i -user "$U" -password "$P" "$FBK" "127.0.0.1/${w#*:}:$F" 2>&1; chmod 666 "$F" 2>/dev/null
    sql "127.0.0.1/${w#*:}:$F" <<'E'
select rdb$index_name n, rdb$index_id i, rdb$index_inactive x, rdb$unique_flag u, rdb$index_type t, rdb$segment_count c, rdb$statistics st from rdb$indices where rdb$system_flag=0 order by 1;
set plan on; select count(*) from t where upper(s)='A3'; select count(*) from t where n*2 > 190; select count(*) from t where n > 90; select count(*) from t where id+1000=1005;
insert into t values(1000,'zz',60); select id from t where upper(s)='ZZ'; rollback; insert into t values(-1000+5+1000,'zz',60);
E
    } > "$W/rest$i.${w%:*}"; done
    same "gbak -c $i of expression, partial and inactive indexes: ids, states, statistics, plans" "$W/rest$i.eng" "$W/rest$i.fc"
    clean "... and the engine validates the file" "$D/fc-indexlife-rest$i-$PORT-fc.fdb"; done

ran=$((ran + 1))
if kill -0 $srv 2>/dev/null && ! grep -aq 'panicked at' "$LOG"; then echo "OK   the server is still running, with no panic"
else echo "DIFF the server died or panicked: $LOG"; fail=1; fi
kill $srv 2>/dev/null; rm -rf "$W"; rm -f "$D"/fc-indexlife-*-$PORT*.f??
echo "ran $ran checks"
if [ "$ran" -lt 13 ]; then echo "FAIL only $ran checks ran (floor 13)"; fail=1; fi
exit $fail
