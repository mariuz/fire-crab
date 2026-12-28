#!/bin/bash
# A COLUMN THAT BECOMES A TEXT, or a longer one: `ALTER TABLE .. ALTER .. TYPE
# VARCHAR(n)` of a number, a date, a time, a BOOLEAN. The rows stored before
# read as their text, the catalog has the type's length, character set and no
# precision, a text too short is DYN 208, a BLOB is DYN 207; the same of a
# domain; an index over the column is built again, and the engine finds no
# error in the file.
#
# Usage: qa/serve-real-coltext.sh [port]   (default 4905)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4905}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-coltext.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/coltext-*.fdb' EXIT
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
    a=$(run 3050 "$D/coltext-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/coltext-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}


same "every type to a text, read, changed, stored" 300 <<'SQL'
create table f(id int, i int, s smallint, b bigint, n numeric(9,3), n8 numeric(18,4), h int128, h2 numeric(38,5), r float, dp double precision, d date, t time, ts timestamp, bo boolean, tz time with time zone, tsz timestamp with time zone, d16 decfloat(16), d34 decfloat(34), c char(4), vv varchar(4));
insert into f values (1, -5, 3, 1234567890123, -0.5, 12.3, 170141183460469231731687303715884105727, -1.5, 1.25, 1e100, '2020-02-03', '10:11:12.1234', '2020-02-03 04:05:06', true, '10:00 +02:00', '2020-01-01 10:00 Europe/Paris', 1.5, 1e30, 'ab', 'cd');
insert into f (id) values (2); commit;
alter table f alter column i type char(12); alter table f alter column s type varchar(6); alter table f alter column b type varchar(20); alter table f alter column n type char(12); alter table f alter column n8 type varchar(21);
alter table f alter column h type varchar(47); alter table f alter column h2 type varchar(48); alter table f alter column r type varchar(15); alter table f alter column dp type varchar(24); alter table f alter column d type char(10); alter table f alter column t type varchar(13); alter table f alter column ts type varchar(25); alter table f alter column bo type varchar(5);
alter table f alter column tz type varchar(46); alter table f alter column tsz type varchar(58); alter table f alter column d16 type varchar(23); alter table f alter column d34 type varchar(42); alter table f alter column c type varchar(4); alter table f alter column vv type char(6);
commit;
set list on; select * from f;
update f set id = id + 10; select * from f; commit;
insert into f (id, i, s, bo, d) values (3, 'abc', 7, false, date '2021-01-01'); select id, i, s, bo, d from f where id = 3;
select id, char_length(i), char_length(b), octet_length(n), i || '|', upper(bo) from f order by i, id;
select rdb$field_name, rdb$field_type, rdb$field_length, rdb$field_scale, rdb$field_sub_type, rdb$field_precision, rdb$character_length, rdb$character_set_id, rdb$collation_id from rdb$fields where rdb$field_name in (select rdb$field_source from rdb$relation_fields where rdb$relation_name = 'F') order by 1;
SQL
same "a text one character too short, a BLOB, a default, a domain" 60 <<'SQL'
create table s(i int, s smallint, b bigint, n numeric(9,3), h int128, h2 numeric(38,5), r float, dp double precision, d date, t time, ts timestamp, bo boolean, tz time with time zone, tsz timestamp with time zone, d16 decfloat(16), d34 decfloat(34), c char(4), vv varchar(4), bl blob); commit;
alter table s alter i type char(10); alter table s alter s type char(5); alter table s alter b type char(19); alter table s alter n type char(11); alter table s alter h type char(46); alter table s alter h2 type char(47); alter table s alter r type char(14); alter table s alter dp type char(23); alter table s alter d type char(9); alter table s alter t type char(12); alter table s alter ts type char(24); alter table s alter bo type char(4); alter table s alter tz type char(45); alter table s alter tsz type char(57); alter table s alter d16 type char(22); alter table s alter d34 type char(41); alter table s alter c type char(3); alter table s alter vv type char(3); alter table s alter bl type char(30);
alter domain dm type varchar(5); alter domain dm type varchar(11); commit; select * from dt;
create table de(a int default 5, b int not null); insert into de (b) values (1); commit; alter table de alter a type varchar(11); alter table de alter b type varchar(11); insert into de (b) values ('zz'); insert into de(a) values ('u'); select * from de;

create domain dm as int; create table dt(a dm, b int); insert into dt values (4, 5); commit;
alter domain dm type varchar(5); alter domain dm type varchar(11); commit; select * from dt;
SQL
same "character sets of columns and domains" 60 <<'SQL'
select rdb$character_set_name from rdb$database;
create table q(a varchar(3), i int, v varchar(3)); commit; alter table q alter i type varchar(12); alter table q alter v type varchar(4); commit;
select f.rdb$field_name, f.rdb$field_type, f.rdb$field_length, f.rdb$character_length, f.rdb$character_set_id, f.rdb$collation_id,f.rdb$field_precision,f.rdb$field_sub_type from rdb$fields f join rdb$relation_fields r on r.rdb$field_source = f.rdb$field_name where r.rdb$relation_name = 'Q' order by 1;
create table q2(a varchar(3) character set win1252, b varchar(3) character set utf8, i int, j int, k int, m date, o char(2) character set octets); insert into q2 values ('é','é',1,2,3,'2020-01-01', 'zz'); commit;
alter table q2 alter a type varchar(5); alter table q2 alter b type char(5); alter table q2 alter i type varchar(12) character set win1252; alter table q2 alter j type varchar(12) character set utf8; alter table q2 alter k type varchar(12) character set utf8 collate unicode_ci; alter table q2 alter m type varchar(12) character set octets; alter table q2 alter o type char(3); 
alter table q2 alter a type varchar(6) character set utf8;  commit;
set list on; select * from q2; set list off;
select r.rdb$field_name, f.rdb$field_type, f.rdb$field_length, f.rdb$character_length, f.rdb$character_set_id, f.rdb$collation_id, r.rdb$collation_id from rdb$fields f join rdb$relation_fields r on r.rdb$field_source = f.rdb$field_name where r.rdb$relation_name = 'Q2' order by 1;
create domain d1 as int; create domain d2 as varchar(3) character set win1252; commit; create table q3(a d1, b d2); insert into q3 values (77, 'é'); commit;
alter domain d1 type varchar(11); alter domain d2 type varchar(4); commit; select * from q3;
select f.rdb$field_name, f.rdb$field_type, f.rdb$field_length, f.rdb$character_length, f.rdb$character_set_id, f.rdb$collation_id, f.rdb$field_precision,f.rdb$field_sub_type from rdb$fields f where rdb$field_name in ('D1','D2') order by 1;
alter domain d2 type varchar(2); alter domain d2 type int; alter domain d2 type blob; create domain d3 as blob; alter domain d3 type varchar(9); create domain d4 as bigint; alter domain d4 type int; alter domain d4 type varchar(8);
create table q4(a varchar(3), i int, b blob); alter table q4 alter a type blob; alter table q4 alter i type blob sub_type text; alter table q4 alter b type int; alter table q4 alter b type blob sub_type text;

SQL
one() { "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[ ]*$//'; }
indexed() { # <word> <port> <file>
rm -f "$3"; echo "create database '127.0.0.1/$2:$3' user '$U' password '$P';" | "$ISQL" -q
one "$2" "$3" <<'Q'
create table ix(id int, n numeric(9,2), a int, d double precision); create unique index ixn on ix(n); create index ixa on ix(a); create index ixd on ix(d); create index ixan on ix(a, n);
insert into ix select n, n/4.00, mod(n, 50), n from generate_series(1,3000) as g(n); commit;
Q
one "$2" "$3" <<'Q'
alter table ix alter n type numeric(18,4); commit;
Q
one "$2" "$3" <<'Q'
insert into ix (id, n, a) values (5000, 8000.1234, 3); commit;
Q
one "$2" "$3" <<'Q'
alter table ix alter n type varchar(21); alter table ix alter a type varchar(11); commit;
Q
one "$2" "$3" <<'Q'
select id, n from ix where n = '2.5000'; select id, n from ix where n = '2.50'; select id, n from ix where n = '8000.1234'; select n from ix where id in (10, 11, 5000) order by id;
insert into ix (id, n) values (6000, '2.5000'); insert into ix (id, n) values (6001, '2.50'); insert into ix (id, n) values (6001, '8000.1234');
update ix set n = 'x' where id = 12; update ix set a = 'new' where id < 4; commit; select id from ix where a = 'new' order by 1; select count(*) from ix where a = '3'; select count(*) from ix where a starting '3'; select id from ix where a = '7' and n = '1.75';
delete from ix where id between 100 and 200; commit; select count(*), min(n), max(n), min(a), max(a) from ix; select first 5 id from ix order by n; select first 5 id from ix order by a, id;
Q
one "$2" "$3" <<'Q'
set autoddl off; alter table ix alter d type varchar(24); rollback; select id from ix where d = 7; insert into ix (id, d) values (7000, 7); select id from ix where d = 7 order by 1; commit;
Q
}
a=$(indexed eng 3050 "$D/coltext-eng.fdb"); b=$(indexed fc "$PORT" "$D/coltext-fc.fdb")
if [ "$(printf '%s\n' "$a" | wc -l)" -lt 60 ]; then echo "FAIL indexed columns: the engine answered too little"; fail=1
elif [ "$a" = "$b" ]; then echo "OK   indexed columns"; else echo "DIFF indexed columns"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
kill $srv; wait $srv 2>/dev/null; chmod 666 "$D/coltext-fc.fdb"
v=$(gfix -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$D/coltext-fc.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   the engine finds no error in the file"; else echo "FAIL gfix: $v"; fail=1; fi
r=$(echo "select count(*) from ix where a = '3'; select id from ix where n = '1.75'; select id from ix where a = 'new' order by 1;" | one 3050 "$D/coltext-fc.fdb" | tr -s ' =\n' ' ')
if [ "$r" = " COUNT 58 ID 7 ID 1 2 3 " ]; then echo "OK   the engine reads the indexes"; else echo "FAIL the engine reads the indexes: [$r]"; fail=1; fi
[ $fail = 0 ] && echo "PASS coltext" || echo "FAIL coltext"
exit $fail
