#!/bin/bash
# VIEWS WITH CHECK OPTION, WRITTEN HERE: the two triggers each gets (their
# numbers, types, BLR and dependencies), what CREATE VIEW refuses, the rows the
# condition stops - over defaults, table checks, BEFORE triggers, views of
# views -, ALTER, RECREATE and DROP. Then each server's file under the other
# server: the engine fires the triggers this one wrote. Last, a condition as a
# value (`VALUES (:I > 2)`) in blocks and statements.
#
# Usage: qa/serve-real-viewoption.sh [port]   (default 4708)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4708}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-viewoption.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/viewoption-*.fdb' EXIT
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
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -avE '^[A-Z$_]+ +[0-9a-f]+:[0-9a-f]+$' # (blob ids)
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/viewoption-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/viewoption-fc.fdb" <<< "$sql")
    local bad
    bad=$(gfix -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$D/viewoption-fc.fdb" 2>&1)
    if [ -n "$bad" ]; then echo "FAIL $1: gfix finds fault"; printf '%s\n' "$bad" | head -5; fail=1; fi
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same 'what CREATE VIEW writes' 600 <<'Q'
create table c1(id int, a int, s varchar(5) default 'd', t varchar(9)); create table c2(k int not null primary key, b bigint, c char(3), d date);
create view v1 as select id, a from c1 where a < 20 with check option;
create view v2(x, y) as select q.a, q.id from c1 q where q.a < 20 and s is null with check option;
create view v3 as select id, a+1 as b, a from c1 where a < 20 with check option;
create view v4 as select * from v1 where id > 3 with check option;
create view v5 as select a.id from c1 a, c1 b where a.id = b.id with check option;
create view v6 as select a from c1 with check option; create view v7 as select distinct a from c1 where a > 1 with check option; create view v8 as select max(a) m from c1 where a > 1 with check option;
create view v9 as select a+1 m from c1 where a > 1 with check option; create view v11 as select a from c1 where a > 1 union all select id from c1 with check option;
create view v12 as select c1.a, id as i2, t from c1 where upper(c1.t) starting with 'A' and (a between 1 and 9 or t in ('AB', 'ab')) and c1.id <> 4 with  check
 option;
create view v15 as select x.id from c1 x join c1 y on x.id = y.id where x.a > 1 with check option;
create view v16 as select id from c1 where coalesce(s, 'q') = 'q' or a * 2 > id with check option;
commit;
insert into v1 values(1, 30); insert into v1 values(1, 3); insert into v1 values(2, null); update v1 set a = 40; update v1 set a = 5 where id = 1; update v1 set a = null; insert into v2 values(3, 4); insert into v2 values(30, 4);
insert into v4 values(1, 5); insert into v4 values(5, 5); insert into v4 values(6, 50); update v4 set id = 1; update v4 set a = 77; insert into v12 values(3, 8, 'Abc'); insert into v12 values(3, 8, 'bc'); insert into v12 values(30, 8, 'ab'); update v12 set a = 0; update v12 set t = 'AB', a = 90; insert into v12 values(1, 4, 'A');
insert into v16 values(3); update v16 set id = 100;
insert into v1 select id + 10, a + 10 from c1 where a is not null; select * from c1 order by id, a, t; select * from c2;
commit; create or alter view v1 as select id, a from c1 where a < 50 with check option; insert into v1 values(70, 49); insert into v1 values(70, 50); alter view v2 as select id from c1; recreate view v6 as select a from c1 where a > 3 with check option; commit; drop view v4; drop view v1; insert into v6 values(1); commit;
set blob all; set list on;
select t.rdb$trigger_name, t.rdb$relation_name, t.rdb$trigger_sequence, t.rdb$trigger_type, t.rdb$trigger_inactive, t.rdb$system_flag, t.rdb$flags, t.rdb$valid_blr, t.rdb$trigger_source, t.rdb$trigger_blr, t.rdb$description, t.rdb$engine_name, t.rdb$sql_security from rdb$triggers t where rdb$relation_name starting 'V' order by 1;
select rdb$dependent_name a, rdb$depended_on_name b, rdb$field_name c, rdb$dependent_type d, rdb$depended_on_type e from rdb$dependencies order by 1,2,3; select rdb$relation_name, rdb$view_source from rdb$relations where rdb$relation_name starting 'V' order by 1;
Q

same 'the views for the other server' 30 <<'Q'
create table c1(id int, a int, s varchar(5) default 'd', t varchar(9)); create table c2(k int not null primary key, b bigint, c char(3), d date);
create view v1 as select id, a from c1 where a < 20 with check option;
create view v2(x, y) as select q.a, q.id from c1 q where q.a < 20 and s is null with check option;
create view v3 as select id, a+1 as b, a from c1 where a < 20 with check option;
create view v4 as select * from v1 where id > 3 with check option;
create view v5 as select a.id from c1 a, c1 b where a.id = b.id with check option;
create view v6 as select a from c1 with check option; create view v7 as select distinct a from c1 where a > 1 with check option; create view v8 as select max(a) m from c1 where a > 1 with check option;
create view v9 as select a+1 m from c1 where a > 1 with check option; create view v11 as select a from c1 where a > 1 union all select id from c1 with check option;
create view v12 as select c1.a, id as i2, t from c1 where upper(c1.t) starting with 'A' and (a between 1 and 9 or t in ('AB', 'ab')) and c1.id <> 4 with  check
 option;
create view v15 as select x.id from c1 x join c1 y on x.id = y.id where x.a > 1 with check option;
create view v16 as select id from c1 where coalesce(s, 'q') = 'q' or a * 2 > id with check option;
commit;
select count(*) from rdb$triggers where rdb$system_flag = 5;
Q

# each server's file, written by the other
other() { # <port>  (the file that same() left)
    echo "insert into v1 values(1, 30); insert into v1 values(1, 3); insert into v2 values(3, 30); insert into v2 values(3, 4); insert into v12 values(3, 8, 'Abc'); insert into v12 values(3, 8, 'bc'); commit; update v1 set a = 40; update v2 set x = null; update v12 set t = 'x'; update v12 set a = a + 1; update v16 set id = 1000; set list on; select * from c1 order by id, a; commit; drop view v2; drop table c1; commit; select rdb\$trigger_name from rdb\$triggers where rdb\$system_flag = 5;" |
        "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1" 2>&1 | sed 's/[[:space:]]*$//'
}
a=$(other "3050:$D/viewoption-eng.fdb"); b=$(other "3050:$D/viewoption-fc.fdb")
if [ "$(printf '%s\n' "$a" | grep -c 'violates CHECK')" -lt 4 ]; then echo "FAIL the engine stopped too few rows"; printf '%s\n' "$a" | head -5; fail=1
elif [ "$a" = "$b" ]; then echo "OK   the engine fires the triggers written here [$(printf '%s\n' "$a" | wc -l) lines]"
else echo "DIFF the engine over this server's views"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi

same 'the row, its defaults, the checks and the triggers under it' 40 <<'Q'
create table c1(id int, a int default 50, s varchar(5) default 'd', q int check (q > 0), constraint ca check (a < 100)); create table c2(k int not null, b int);
create view v1 as select id, a from c1 where a < 20 with check option; create view v2 as select id from c1 where a is null and s is null with check option; create view v3 as select id from v1 where a > 3 with check option; create view v4 as select id, a, q from c1 where q < 5 with check option;
create view v5 as select b from c2 where b > 0 with check option; commit;
insert into v1(id) values(1); insert into v2 values(2); insert into v3 values(3); insert into v1 values(4, 200); update v1 set a = 200; insert into v1 values(5, 5); update v1 set a = 200; update v3 set id = 9; insert into v4 values(1, 200, -1); insert into v4 values(1, 2, -1); insert into v4 values(1, 2, 7); insert into v4 values(1, 2, null); insert into v4 values(1,2,3); update v4 set q = -1; update v4 set q = 9; update v4 set q=9, a=300;
insert into v5 values(0); insert into v5 values(5); select * from c1 order by 1,2; commit;
set term ^; create trigger bi for c1 before insert as begin new.a = 1; end^ create trigger bu for c1 before update as begin new.a = 77; end^ set term ;^ commit; insert into v1 values(20, 30); insert into v1 values(21, 10); insert into v1(id) values(22); update v1 set id = 30; select * from c1 order by 1,2;
Q

same 'a condition as a value' 25 <<'Q'
create table c1(id int, a int); create table s(id int, bo boolean);
commit;
set term ^;
execute block as declare i int = 3; begin insert into s values(:i, mod(:i,2)=0); end^
execute block as declare i int = 3; begin insert into s values(:i, iif(:i=1, null, :i>2)); end^
execute block as declare i int = 3; declare b boolean; begin b = :i > 2; insert into s values(:i, :b); b = iif(i = 3, i < 2, null); insert into s values(:i, :b); end^
execute block as declare i int = 3; declare b boolean; begin b = not (i > 2) or i is null; insert into s values(5, :b); update s set bo = (:i in (1,2)) where id = 5; end^
execute block as declare i int = 3; begin insert into s values(:i, :i = 3 and :i < 9); end^
execute block returns (b boolean) as declare i int = 3; begin b = i between 1 and 5; suspend; select id > 2 from s rows 1 into b; suspend; end^
set term ;^
commit; select * from s;
insert into s values(9, 3 > 2); insert into s select id, id > 3 from s; update s set bo = id = 3; select * from s;
Q

[ $fail = 0 ] && echo "PASS viewoption"
exit $fail
