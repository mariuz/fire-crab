#!/bin/bash
# `EXECUTE PROCEDURE` INSIDE A BODY, run by the compiled route: recursion and
# mutual recursion, arguments and outputs of other types, a selectable
# procedure's first row, packages, what a call that raises undid, ROW_COUNT
# after a call, the whole `At procedure` stack of an error, each side by side
# with the engine. The trace says the compiled route served them.
#
# Usage: qa/serve-real-callproc.sh [port]   (default 4910)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4910}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-callproc.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/callproc-*.fdb' EXIT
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
    a=$(run 3050 "$D/callproc-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/callproc-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}



same "values, recursion, first rows, packages" 60 <<'SQL'
create table t(id int not null primary key, a int); commit;
set term ^;
create procedure inc(x int) returns (y int) as begin y = x + 1; end^
create procedure two(x int, z varchar(10)) returns (y bigint, w varchar(12)) as begin y = x * 2; w = z || '!'; end^
create procedure none as begin end^
create procedure sel(n int) returns (i int) as begin i = 1; while (i <= n) do begin suspend; i = i + 1; end end^
create procedure c1(n int) returns (s bigint) as declare i int = 0; declare z int; begin s = 0; while (i < n) do begin execute procedure inc(i) returning_values z; s = s + z; i = i + 1; end end^
create procedure c2 returns (a bigint, b varchar(12), c int) as begin execute procedure two(21, 'ab') returning_values a, b; execute procedure none; execute procedure sel(3) returning_values c; end^
create procedure c3 returns (c int) as begin c = 7; execute procedure sel(0) returning_values c; end^
create procedure fact(n int) returns (f bigint) as begin if (n <= 1) then f = 1; else begin execute procedure fact(n - 1) returning_values f; f = f * n; end end^
create procedure ev(n int) returns (r varchar(5)) as begin r = 'x'; end^
create procedure od(n int) returns (r varchar(5)) as begin if (n = 0) then r = 'even'; else execute procedure ev(n - 1) returning_values r; end^
alter procedure ev(n int) returns (r varchar(5)) as begin if (n = 0) then r = 'odd'; else execute procedure od(n - 1) returning_values r; end^
create procedure ty(a smallint, b numeric(9,2), c double precision, d date, e varchar(5), f boolean, g timestamp) returns (o varchar(100)) as begin o = coalesce(a, 'n') || ' ' || coalesce(b, 'n') || ' ' || coalesce(d, 'n') || ' ' || coalesce(e, 'n') || ' ' || coalesce(f, 'n') || ' ' || coalesce(g, 'n'); end^
create procedure cty returns (o1 varchar(100), o2 varchar(100)) as declare i bigint = 5; begin execute procedure ty(:i, 1.255, 2, date '2020-01-02', 'abc', true, date '2020-01-02') returning_values o1; execute procedure ty(null, null, null, null, null, null, null) returning_values o2; end^
create procedure rows3 returns (n int, y int) as begin n = 0; while (n < 3) do begin n = n + 1; execute procedure inc(n * 10) returning_values y; suspend; end end^
create procedure narrow returns (s smallint) as begin execute procedure inc(40000) returning_values s; end^
create package pk as begin procedure pp(x int) returns (y int); end^
create package body pk as begin procedure pp(x int) returns (y int) as begin y = x * 100; end end^
create procedure cpk returns (y int) as begin execute procedure pk.pp(4) returning_values y; end^
create procedure sub returns (y int) as declare procedure inner1(q int) returns (w int) as begin execute procedure inc(q) returning_values w; w = w * 2; end begin execute procedure inner1(4) returning_values y; end^
set term ;^
commit;
execute procedure c1(1000); execute procedure c2; execute procedure c3; execute procedure fact(12); execute procedure ev(9); execute procedure od(9);
execute procedure cty; select * from rows3; execute procedure cpk; execute procedure sub; execute procedure narrow; execute procedure fact(30);
set term ^;
execute block returns (r int, f bigint) as begin execute procedure inc(5) returning_values r; execute procedure fact(5) returning_values f; suspend; execute procedure inc(r) returning_values r; suspend; end^
SQL
same "writes, handlers, what a failed call undid" 60 <<'SQL'
create table t(id int not null primary key, a int); create table lg(n int, w varchar(20)); create exception ex 'no @1'; create sequence sq; commit;
set term ^;
create procedure put(i int, a int) returns (n int) as begin insert into t values (:i, :a); n = row_count; if (a < 0) then exception ex using (a); insert into lg values (:i, 'put'); end^
create procedure loop1(n int) returns (ok int, bad int) as declare i int = 0; declare c int; begin ok = 0; bad = 0; while (i < n) do begin begin execute procedure put(mod(i, 4), iif(i = 2, -1, i)) returning_values c; ok = ok + c; when any do bad = bad + 1; end i = i + 1; end end^
create procedure outer1(i int) as declare c int; begin insert into lg values (:i, 'before'); execute procedure put(i, -5) returning_values c; insert into lg values (:i, 'after'); end^
create procedure outer2(i int) as begin
  insert into lg values (:i, 'before2');
  begin
    execute procedure outer1(i);
  when exception ex do
    insert into lg values (:i, 'caught');
  end
end^
create procedure rc returns (a int, b int) as declare n int; begin update t set a = a + 1; a = row_count; execute procedure put(100, 1) returning_values n; b = row_count; end^
create procedure upall(x int) as begin update t set a = a + :x; end^
create procedure forw returns (id int, a int) as begin for select id, a from t order by id + 0 into id, a do begin execute procedure upall(10); suspend; end end^
create procedure gen returns (g int) as begin g = next value for sq; end^
create procedure cgen returns (g int) as begin execute procedure gen returning_values g; insert into lg values (:g, 'gen'); end^
create procedure div(x int) returns (y int) as
begin
  y = 1;
  y = 10 / x;
end^
create procedure cdiv(x int) returns (y int) as
begin
  if (x < 100) then
    execute procedure div(x) returning_values y;
end^
create procedure ccdiv(x int) returns (y int) as
begin
  y = 5;
  execute procedure cdiv(x) returning_values y;
  insert into lg values (:y, 'ccdiv');
end^
create procedure dup as
  declare c int;
begin
  execute procedure put(100, 3) returning_values c;
end^
set term ;^
commit;
execute procedure loop1(9); select * from t order by id; select * from lg order by n, w; commit;
execute procedure outer2(50); select * from t order by id; select * from lg order by n, w; execute procedure outer1(51); select count(*) from lg; commit;
execute procedure rc; select * from t order by id; commit; select * from forw; select * from t order by id; commit;
execute procedure cgen; execute procedure cgen; select gen_id(sq, 0) from rdb$database; rollback; select gen_id(sq, 0) from rdb$database;
execute procedure cdiv(5); execute procedure cdiv(0); execute procedure ccdiv(2); execute procedure ccdiv(0); select * from lg order by n, w; execute procedure dup;
set term ^;
execute block returns (y int) as begin execute procedure ccdiv(1) returning_values y; suspend; execute procedure ccdiv(0) returning_values y; suspend; end^
execute block as begin execute procedure dup; end^
execute block returns (e varchar(20)) as begin e = 'none'; begin execute procedure ccdiv(0) returning_values e; when any do e = 'some'; end suspend; end^
set term ;^
SQL
same "parameters of domains, defaults, texts, a changed procedure" 30 <<'SQL'
create domain pos as int check (value > 0); create domain nn as int not null; create table u(s varchar(10) character set utf8, w varchar(10) character set win1252); commit;
set term ^;
create procedure dp(x pos, y nn) returns (z pos) as begin z = x - y; end^
create procedure cdp(x int, y int) returns (z int) as begin execute procedure dp(x, y) returning_values z; end^
create procedure df(x int, y int = 5, d date = current_date) returns (z int) as begin z = x + y + iif(d = current_date, 100, 0); end^
create procedure cdf returns (a int, b int, c int) as begin execute procedure df(1) returning_values a; execute procedure df(1, 2) returning_values b; execute procedure df(1, 2, '2020-01-01') returning_values c; end^
create procedure tx(s varchar(3) character set utf8) returns (n int, m int) as begin n = char_length(s); m = octet_length(s); end^
create procedure ctx(s varchar(5) character set utf8) returns (n int, m int) as begin execute procedure tx(s) returning_values n, m; end^
create procedure ch(s char(5)) returns (r varchar(20)) as begin r = '[' || s || ']'; end^
create procedure cch returns (r varchar(20)) as begin execute procedure ch('ab') returning_values r; end^
create procedure conv returns (n int, m int) as begin execute procedure tx(123) returning_values n, m; execute procedure df('12', '3') returning_values n; end^
create procedure bad returns (n int) as begin execute procedure df('zz') returning_values n; end^
set term ;^
commit;
execute procedure cdp(5, 3); execute procedure cdp(-5, 3); execute procedure cdp(5, null); execute procedure cdp(3, 5);
execute procedure cdf; execute procedure ctx('abc'); execute procedure ctx('éà'); execute procedure ctx('abcd'); execute procedure cch; execute procedure conv; execute procedure bad;
set term ^;
create procedure v1 returns (n int) as begin n = 1; end^
create procedure cv returns (n int) as begin execute procedure v1 returning_values n; end^
set term ;^
commit; execute procedure cv; commit;
set term ^;
alter procedure v1 returns (n int) as begin n = 3; end^
set term ;^
commit; execute procedure cv;
SQL
n=$(grep -c 'exe_proc_write served' /tmp/fc-serve-callproc.log); [ "$n" -ge 8 ] && echo "OK   the compiled route served the writers [$n]" || { echo "FAIL the compiled route served only $n"; fail=1; }
[ $fail = 0 ] && echo "PASS" || echo "FAIL"
exit $fail
