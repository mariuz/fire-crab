#!/bin/bash
# HOW A NUMBER IS READ where its type is not the one it is used as:
#   - a bound text, double or exact number under + - * / and in a CASE, with
#     what the statement says it wants (operand-params.py): the operator
#     decides, so `10 / ?` reads '1.25' as 1 and `N + ?` as 1.25;
#   - a DOUBLE or FLOAT into every exact type, NUMERIC(38) included, in a
#     column, a variable, a default and a loop, to the last digit;
#   - and a loop over DOUBLE and NUMERIC of 300,000 passes in seconds.
#
# Usage: qa/serve-real-operandread.sh [port]   (default 4752)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4752}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-operandread.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/operandread-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
verdict() { # <label> <least lines> <engine's> <this server's>
    if [ "$(wc -l < "$3")" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; head -5 "$3" | sed 's/^/     /'; fail=1
    elif cmp -s "$3" "$4"; then echo "OK   $1 [$(wc -l < "$3") lines]"
    else echo "DIFF $1"; diff "$3" "$4" | head -20 | sed 's/^/     /'; fail=1; fi
}
run() { # <port> <file>  (script on stdin)
    rm -f "$2"
    echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;" | "$ISQL" -q || return
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -av '^After line'
}
same() { # <label> <least lines>  (script on stdin)
    local sql; sql=$(cat)
    run 3050 "$D/operandread-eng.fdb" <<< "$sql" > "$D/operandread-a"
    run "$PORT" "$D/operandread-fc.fdb" <<< "$sql" > "$D/operandread-b"
    verdict "$1" "$2" "$D/operandread-a" "$D/operandread-b"
}

if [ -n "${FCPY:-}" ]; then
    "$FCPY" "$here/operand-params.py" 3050 "$D/operandread-pe.fdb" > "$D/operandread-a" 2>&1
    "$FCPY" "$here/operand-params.py" "$PORT" "$D/operandread-pf.fdb" > "$D/operandread-b" 2>&1
    verdict "parameters" 1000 "$D/operandread-a" "$D/operandread-b"
else echo "SKIP parameters: no FCPY"; fi

same "doubles into columns" 40 <<'S'
create table t(id int, n38 numeric(38,2), n18 numeric(18,2), i128 int128, d double precision, f float, r numeric(38,6));
create table z(a numeric(38,3) default 2.5e0, b int);
commit;
insert into t(id, d, f) values(1, 10.075, 10.075);
insert into t(id, d, f) values(2, 1e21, 1e21);
insert into t(id, d, f) values(3, -1e30, -7.5);
insert into t(id, d, f) values(4, 123456789012345678, 0.000001);
insert into t(id, n38) values (10, 10.075e0);
insert into t(id, n18) values (11, 10.075e0);
insert into t(id, n38) values (12, 1e21);
insert into t(id, i128) values (14, 1e30);
insert into t(id, i128) values (15, -2.5e0);
insert into t(id, i128) select 16, d from t where id = 2;
insert into t(id, n38) select 17, d * 1.5 from t where id = 1;
update t set n38 = 10.075e0 where id = 1;
update t set i128 = d where id < 5;
update t set r = d where id < 5;
update t set r = f where id = 3;
update t set r = sqrt(2) where id = 11;
select id, n38, n18, i128, r from t order by id;
update t set n38 = d where id = 1 returning n38;
update t set n38 = f where id = 1 returning n38;
update t set n38 = 1e37 where id = 1;
update t set n38 = d * 1e8 where id = 3;
merge into t using (select 5e0 x from rdb$database) s on t.id = 1 when matched then update set n38 = s.x;
select n38 from t where id = 1;
update or insert into t(id, n38) values (20, 2.5e0) matching (id);
select n38 from t where id = 20;
insert into z(b) values (1);
insert into z(a) values (3.25e0);
select a from z where a > 3e0;
select a from z;
S

same "a double's text" 15 <<'S'
create table t(id int, d double precision, f float);
commit;
insert into t values(1, 3860228252031854e0, 12345678); insert into t values(2, 123456789012345e0, 1234567.5);
insert into t values(3, -9007199254740992e0, -87654320); insert into t values(4, 1e15, 1e7); insert into t values(5, 1e16, 1e8);
commit;
set heading off;
select id, cast(d as varchar(40)) || '<', d || '<', cast(f as varchar(40)) || '<', f || '<' from t order by id;
select cast(list(d) as varchar(400)), cast(list(f, ';') as varchar(400)) from t;
select cast(cast(id as double precision) * 3860228252031854 as varchar(40)) || '<' from t where id = 1;
set term ^;
create procedure v returns (v varchar(40), w varchar(40)) as declare d double precision; declare f float;
begin for select d, f from t order by id into d, f do begin v = d; w = d || '<' || f; suspend; end end^
set term ;^
commit;
select * from v;
S

same "doubles into variables" 60 <<'S'
create table t(id int not null primary key, n numeric(9,2), i int, s smallint, b bigint, n18 numeric(18,4), d double precision);
commit;
set term ^;
create procedure p(d double precision, f float) returns (n numeric(9,2), i int, s smallint, b bigint, n18 numeric(18,4)) as
begin n = d; i = d; s = d; b = d; n18 = d; suspend; n = f; i = f; s = f; b = f; n18 = f; suspend; end^
create procedure q(d double precision) returns (i int) as begin i = d; suspend; when any do begin i = -1; suspend; end end^
create procedure w returns (n numeric(9,2), i int, x int) as declare d double precision = 0.005; declare k int = 0;
begin
  while (k < 40) do begin
    insert into t(id, n, i, s, b, n18, d) values (:k, :d, :d, :d, :d, :d, :d);
    d = d * -1.07 - 0.005; k = k + 1;
  end
  for select n, i, s from t order by id into n, i, x do suspend;
end^
create procedure m(b bigint, n numeric(38,4)) returns (a double precision, c double precision, e double precision, g double precision)
as declare d double precision = 1e0; begin a = d * b; c = d * n; e = n / (d + 2); g = b - d / 3; suspend; end^
create procedure l(m int) returns (r numeric(18,4)) as declare k int = 0; declare a numeric(18,4) = 0; declare d double precision = 1.1;
begin while (k < m) do begin a = a + d * k; a = a / 1.5e0; k = k + 1; end r = a; suspend; end^
set term ;^
commit;
select * from p(10.075, 10.075); select * from p(-2.5, 2.5); select * from p(32767.4, -32768.4);
select * from p(1.005, 1.005); select * from p(null, 1); select * from p(0.5, -0.5);
select * from p(32767.5, 1); select * from p(1e10, 1);
select * from q(2147483647.4); select * from q(2147483647.5); select * from q(-2147483648.5);
select * from w; select n18, b, d from t order by id;
select * from m(9007199254740993, 123456789012345678901234.5678); select * from m(-9223372036854775807, -0.0001);
select * from l(10); select * from l(3000);
S

# (the loop took a hundred times the engine's time: sixteen seconds)
a=$(awk '{printf "%d", $1 * 1000}' /proc/uptime)
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$D/operandread-fc.fdb" <<< 'set heading off; select * from l(300000);' > "$D/operandread-b" 2>&1
b=$(awk '{printf "%d", $1 * 1000}' /proc/uptime)
if ! grep -aq 659993.4001 "$D/operandread-b"; then echo "FAIL the loop answered"; head -3 "$D/operandread-b"; fail=1
elif [ $((b - a)) -lt 5000 ]; then echo "OK   300,000 passes over DOUBLE and NUMERIC in seconds"
else echo "FAIL 300,000 passes over DOUBLE and NUMERIC took $((b - a)) ms"; fail=1; fi
[ $fail = 0 ] && echo "OK   operandread"
exit $fail
