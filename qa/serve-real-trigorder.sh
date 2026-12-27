#!/bin/bash
# TRIGGERS FIRE IN POSITION ORDER, and those that SHARE a position in the
# order the engine's sort leaves them: neither by name nor by creation, but
# by the bytes of the sort record, where the name starts one byte into a
# 32-bit word (fire_crab_ods::sortrec::cmp_trigger_names). A BEFORE trigger
# changes the row, so the order decides what is stored.
#
# CHECK constraints are triggers too: of two that a row breaks, the error
# names the one that fires first. fcwire's own file must hold the order as
# well - the engine reads the list from RDB$RUNTIME - so the engine runs the
# same rows over fcwire's file.
#
# Both servers run the same DDL+DML over their own copies; the resulting
# stored value must agree.
#
# Usage: qa/serve-real-trigorder.sh [port]   (default 4140)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4140}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/trigorder-eng.fdb"; FC="$D/trigorder-fc.fdb"
rm -f "$ENG" "$FC"
echo "create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192 default character set NONE;" \
    | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1 || { echo "FAIL create $ENG"; exit 1; }
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$ENG" >/tmp/trigorder-build.log 2>&1 <<'SQL'
create table samep (id integer primary key, s varchar(40));
commit;
set term ^;
create trigger za_t for samep before insert position 0 as begin new.s = new.s || 'Z'; end^
create trigger mb_t for samep before insert position 0 as begin new.s = new.s || 'M'; end^
create trigger ac_t for samep before insert position 0 as begin new.s = new.s || 'A'; end^
set term ;^
commit;
create table posn (id integer primary key, s varchar(40));
commit;
set term ^;
create trigger p_c for posn before insert position 8 as begin new.s = new.s || 'C'; end^
create trigger p_a for posn before insert position 2 as begin new.s = new.s || 'A'; end^
create trigger p_b for posn before insert position 5 as begin new.s = new.s || 'B'; end^
set term ;^
commit;
-- a fourth same-position pair created in reverse-alpha order, to show
-- the order tracks CREATION, not name
create table samep2 (id integer primary key, s varchar(40));
commit;
set term ^;
create trigger z_first for samep2 before insert position 0 as begin new.s = new.s || 'F'; end^
create trigger a_second for samep2 before insert position 0 as begin new.s = new.s || 'S'; end^
set term ;^
commit;
SQL
if grep -qi error /tmp/trigorder-build.log; then echo "FAIL building the fixture:"; sed 's/^/     /' /tmp/trigorder-build.log; exit 1; fi
cp "$ENG" "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-trigorder.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0
both() { # <label> <table> <insert+select>
    local a b
    a=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$ENG" <<< "$3" 2>&1 | sed 's/[[:space:]]*$//')
    b=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$FC" <<< "$3" 2>&1 | sed 's/[[:space:]]*$//')
    if [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s' "$a" | tr -d ' \n' | sed 's/S//')]"; else echo "FAIL $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -6 | sed 's/^/     /'; fail=1; fi
}
both "same-position BEFORE triggers fire in the engine's order" samep \
     "insert into samep (id,s) values (1,''); select s from samep;"
both "distinct positions fire in position order" posn \
     "insert into posn (id,s) values (1,''); select s from posn;"
both "same-position order over reverse-alpha names" samep2 \
     "insert into samep2 (id,s) values (1,''); select s from samep2;"
# the names the engine sorts, not the ones a reader would: DDL and rows on
# each server, then the ENGINE over the file fcwire made
rm -f "$D"/trigorder-[ab].fdb
for w in "3050 a" "$PORT b"; do
    set -- $w
    echo "create database '127.0.0.1/$1:$D/trigorder-$2.fdb' user '$U' password '$P';" | "$ISQL" -q
    "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$D/trigorder-$2.fdb" <<< "$(cat <<'QSQL'
create table k(a int
, constraint c1 check(bin_and(a,1)=0)
, constraint c2 check(bin_and(a,2)=0)
, constraint c3 check(bin_and(a,4)=0)
, constraint c4 check(bin_and(a,8)=0)
, constraint c5 check(bin_and(a,16)=0)
, constraint c6 check(bin_and(a,32)=0)
, constraint c7 check(bin_and(a,64)=0)
, constraint c8 check(bin_and(a,128)=0)
, constraint c9 check(bin_and(a,256)=0)
, constraint c10 check(bin_and(a,512)=0)
, constraint c11 check(bin_and(a,1024)=0)
, constraint c12 check(bin_and(a,2048)=0)
); commit;
set list on; set term ^;
create table ta(id int, s varchar(20))^
create table tb(id int, s varchar(20))^
create table tc(id int, s varchar(20))^
create table td(id int, s varchar(20))^
create table te(id int, s varchar(20))^
create table tf(id int, s varchar(20))^
create table tg(id int, s varchar(20))^
create table th(id int, s varchar(20))^
create table ti(id int, s varchar(20))^
create trigger za_t for ta before insert as begin new.s = new.s || '0'; end^
create trigger mb_t for ta before insert as begin new.s = new.s || '1'; end^
create trigger ac_t for ta before insert as begin new.s = new.s || '2'; end^
create trigger zb for tb before insert as begin new.s = new.s || '0'; end^
create trigger mb for tb before insert as begin new.s = new.s || '1'; end^
create trigger ab for tb before insert as begin new.s = new.s || '2'; end^
create trigger c1 for tc before insert as begin new.s = new.s || '0'; end^
create trigger c3 for tc before insert as begin new.s = new.s || '1'; end^
create trigger c2 for tc before insert as begin new.s = new.s || '2'; end^
create trigger d9 for td before insert as begin new.s = new.s || '0'; end^
create trigger d1 for td before insert as begin new.s = new.s || '1'; end^
create trigger e2 for te before insert as begin new.s = new.s || '0'; end^
create trigger e1 for te before insert as begin new.s = new.s || '1'; end^
create trigger e3 for te before insert as begin new.s = new.s || '2'; end^
create trigger f3 for tf before insert as begin new.s = new.s || '0'; end^
create trigger f2 for tf before insert as begin new.s = new.s || '1'; end^
create trigger f1 for tf before insert as begin new.s = new.s || '2'; end^
create trigger f0 for tf before insert as begin new.s = new.s || '3'; end^
create trigger gabcdefg2 for tg before insert as begin new.s = new.s || '0'; end^
create trigger gabcdefg1 for tg before insert as begin new.s = new.s || '1'; end^
create trigger h_long_name_b for th before insert as begin new.s = new.s || '0'; end^
create trigger h_long_name_a for th before insert as begin new.s = new.s || '1'; end^
create trigger trg_i for ti before insert as begin new.s = new.s || '0'; end^
create trigger tr2_i for ti before insert as begin new.s = new.s || '1'; end^
commit^
set term ;^
commit;
QSQL
)" 2>&1 | sed 's/^/FAIL ddl: /'
done
rows() { # <port> <file>
    "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$2" <<< "$(cat <<'QSQL'
set list on;
insert into k values(66);
insert into k values(6);
insert into k values(4094);
insert into k values(4092);
insert into k values(4088);
insert into k values(2560);
insert into k values(1030);
insert into k values(272);
insert into k values(528);
insert into k values(3072);
insert into k values(2049);
insert into k values(1088);
insert into k values(0);
update k set a=66;
update k set a=6;
update k set a=4094;
update k set a=4092;
update k set a=4088;
update k set a=2560;
update k set a=1030;
update k set a=272;
update k set a=528;
insert into ta values(1,''); select 'a' k, s from ta;
insert into tb values(1,''); select 'b' k, s from tb;
insert into tc values(1,''); select 'c' k, s from tc;
insert into td values(1,''); select 'd' k, s from td;
insert into te values(1,''); select 'e' k, s from te;
insert into tf values(1,''); select 'f' k, s from tf;
insert into tg values(1,''); select 'g' k, s from tg;
insert into th values(1,''); select 'h' k, s from th;
insert into ti values(1,''); select 'i' k, s from ti;
rollback;
QSQL
)" 2>&1 | sed 's/[[:space:]]*$//'
}
want=$(rows 3050 "$D/trigorder-a.fdb")
[ "$(grep -c 'At trigger' <<< "$want")" -ge 15 ] || { echo "FAIL the engine's own rows"; fail=1; }
for w in "$PORT b fcwire" "3050 b engine-over-fcwire's-file"; do
    set -- $w
    # (fcwire's file is this user's; the engine's service is another)
    [ "$2" = b ] && chmod 666 "$D/trigorder-b.fdb"
    got=$(rows "$1" "$D/trigorder-$2.fdb")
    if [ "$want" = "$got" ]; then echo "OK   nine tables' triggers and twelve CHECKs in order: $3"; else echo "DIFF $3"; diff <(echo "$want") <(echo "$got") | head -8 | sed 's/^/     /'; fail=1; fi
done
rm -f "$D"/trigorder-[ab].fdb
kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
[ $fail = 0 ] && echo "PASS trigorder" || echo "FAIL trigorder"
exit $fail
