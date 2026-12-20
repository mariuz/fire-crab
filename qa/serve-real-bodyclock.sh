#!/bin/bash
# THE CLOCK IN A BODY: CURRENT_DATE, CURRENT_TIME, CURRENT_TIMESTAMP, LOCALTIME
# and LOCALTIMESTAMP, with a precision or without, assigned to NEW.<column>, a
# variable or an output, compared, computed with, returned. Also parameters
# and results WITH TIME ZONE. Each routine is created through the server under
# test, and its stored BLR compared with the engine's.
#
#   qa/serve-real-bodyclock.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4206}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; ENG="$D/bodyclock-eng-$PORT.fdb"; FC="$D/bodyclock-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
cat >"$T/ddl" <<'SQL'
create table t1 (id int, c timestamp); create table t2 (id int, c varchar(60), d varchar(60), e varchar(60)); create table t3 (id int, c timestamp, d date);
create table t4 (id int, c date); create table t5 (id int, c timestamp with time zone, d time with time zone); create table t6 (id int, c timestamp); create table l (id int, c timestamp, w varchar(5));
create sequence g; commit;
set term ^;
create trigger r1 for t1 before insert or update as begin if (inserting or new.c is null) then new.c = current_timestamp; end^
create trigger r2 for t2 before insert as begin new.c = current_timestamp; new.d = localtimestamp; new.e = current_date; end^
create trigger r3 for t3 before insert as begin if (new.id is null) then new.id = next value for g; new.c = localtimestamp(0); new.d = current_date; end^
create trigger r4 for t4 before insert as declare d date; begin d = current_date; if (new.c is null or new.c < current_date) then new.c = d + 1; end^
create trigger r5 for t5 before insert as begin new.c = current_timestamp; new.d = current_time; end^
create trigger r6 for t6 after insert or update or delete as begin if (deleting) then insert into l values (old.id, current_timestamp, 'del'); else insert into l values (new.id, localtimestamp, 'write'); end^
create procedure p1 returns (a timestamp, b time, c timestamp, d time, e date) as begin a = localtimestamp(0); b = localtime(2); c = current_timestamp(1); d = current_time(3); e = current_date; suspend; end^
create procedure p2 returns (n int) as begin select count(*) from t1 where c <= localtimestamp into :n; suspend; end^
create procedure z1 (a timestamp with time zone) returns (b timestamp with time zone, c varchar(60), d timestamp) as begin b = a; c = a; d = a; suspend; end^
create procedure z2 (a time with time zone) returns (b time with time zone, c time) as begin b = a; c = a; suspend; end^
create procedure z3 (a timestamp with time zone = current_timestamp) returns (n int) as begin n = datediff(second from a to current_timestamp); suspend; end^
create procedure x1 (a varchar(30)) returns (b varchar(60)) as begin b = '[' || a || ']'; suspend; end^
create procedure x2 (a char(26)) returns (b varchar(60)) as begin b = '[' || a || ']'; suspend; end^
create function f1 returns timestamp as begin return localtimestamp; end^
create function f2 returns timestamp with time zone as begin return current_timestamp; end^
create function f3 (a timestamp with time zone) returns timestamp with time zone as begin return dateadd(1 hour to a); end^
create function f4 (a timestamp with time zone, b timestamp with time zone) returns int as begin if (a < b) then return -1; if (a = b) then return 0; return 1; end^
commit^
set term ;^
create view v as select localtimestamp(0) a, localtime(2) b, current_timestamp(0) c from rdb$database; commit;
SQL
echo "create database '127.0.0.1/$REAL:$ENG';" | "$ISQL" -q -user "$U" -pas "$P" >"$T/build" 2>&1
[ -s "$ENG" ] && [ ! -s "$T/build" ] || { echo "FAIL building the fixture"; head -5 "$T/build"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-bodyclock-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$ENG" "$FC"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0; ran=0
ask() { printf 'set heading off;\n%s\n' "$2" | timeout 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | sed 's/  */ /g; s/^ //; s/ $//' | grep -v '^$' | paste -sd'|'; }
same() { # <label> <sql>
    local e f; ran=$((ran + 1)); e=$(ask "127.0.0.1/$REAL:$ENG" "$2"); f=$(ask "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1 [$e]"; else echo "DIFF $1"; echo "     engine: $e"; echo "     fc:     $f"; fail=1; fi
}
for s in "engine 127.0.0.1/$REAL:$ENG" "fc 127.0.0.1/$PORT:$FC"; do
    "$ISQL" -q -user "$U" -pas "$P" "${s#* }" <"$T/ddl" >"$T/ddl.out" 2>&1
    [ ! -s "$T/ddl.out" ] || { echo "FAIL ${s%% *}: creating the objects"; head -12 "$T/ddl.out"; exit 1; }
done
echo "OK   every object created through both"
DB='from rdb$database'
same "a timestamp into NEW" "insert into t1 (id) values (1); insert into t1 (id) select id + 1 from t1; update t1 set c = null where id = 2; select id, iif(c <= localtimestamp, 'set', 'no') from t1 order by id; commit;"
same "into a text, in the session's zone" "set time zone 'Europe/Bucharest'; insert into t2 (id) values (1); select char_length(c), substring(c from 25), char_length(d), char_length(e) from t2;"
same "beside a sequence" "insert into t3 (id) values (null); insert into t3 (id) select null from t3; select id, extract(millisecond from c), d - current_date from t3 order by id;"
same "compared and computed with" "insert into t4 (id) values (1); insert into t4 values (2, date '2000-01-01'); insert into t4 values (3, date '2099-01-01'); select id, iif(c = current_date + 1, 'tomorrow', cast(c as varchar(10))) from t4 order by id;"
same "into columns with a zone" "set time zone 'America/New_York'; insert into t5 (id) values (1); select iif(c <= current_timestamp, 1, 0), extract(timezone_hour from c) - extract(timezone_hour from current_timestamp), substring(cast(d as varchar(60)) from 15) from t5;"
same "after each write" "insert into t6 values (1, localtimestamp); update t6 set id = 2; delete from t6; select id, w, count(c) from l group by 1, 2 order by 1, 2;"
same "the trigger's clock is the statement's" "delete from t1; alter table t1 add a timestamp; commit; insert into t1 (id, a) values (1, localtimestamp); select iif(a = c, 'one', 'two') from t1;"
same "outputs with a precision" "select extract(millisecond from a), iif(cast(c as date) = e, 1, 0), iif(b <= d, 1, 0), mod(extract(millisecond from b), 10), mod(extract(millisecond from c), 100) from p1;"
same "in a query of a body" "select n from p2;"
same "functions" "select iif(f1() = localtimestamp, 'one', 'two'), iif(f2() = current_timestamp, 'one', 'two') $DB;"
same "a precision in a statement and a view" "select extract(millisecond from localtimestamp(0)), char_length(cast(localtime(2) as varchar(30))) $DB; select extract(millisecond from a), extract(millisecond from c), mod(extract(millisecond from b), 10) from v;"
same "a zoned argument keeps its zone" "set time zone '+01:00'; select b, c, d from z1(timestamp '2020-01-01 10:00:00 +05:00'); select b, c, d from z1(timestamp '2020-07-01 10:00:00 Europe/Paris'); select b, c, d from z1('2020-07-01 10:00:00 Europe/Paris'); select b, c, d from z1(timestamp '2020-01-01 10:00:00'); select b from z1(null);"
same "a zoned time" "set time zone '+01:00'; select b, c from z2(time '10:00:00 +05:00'); select b, c from z2(time '10:00:00'); execute procedure z2(time '10:00:00 +05:00');"
same "a clock as a default" "select n from z3; select iif(n > 1000, 'old', 'new') from z3(timestamp '2020-01-01 10:00:00 +02:00');"
same "a clock as an argument" "select n from z3(current_timestamp); select n from z3(localtimestamp);"
same "a date or a time into a text argument" "select b from x1(timestamp '2020-01-01 10:00:00'); select b from x1(date '2020-01-01'); select b from x1(time '10:00:00 +05:00'); select b from x2(date '2020-01-01'); select b from x1(true);"
same "a zoned function" "select f3(timestamp '2020-01-01 10:00:00 +02:00'), f3(null), f3('2020-01-01 10:00:00 -03:00') $DB; select f4(timestamp '2020-01-01 10:00:00 +02:00', timestamp '2020-01-01 08:00:00 +00:00'), f4(timestamp '2020-01-01 10:00:00 +02:00', timestamp '2020-01-01 09:00:00 +00:00') $DB;"
# the stored BLR, read by the engine from both files
kill $srv; wait $srv 2>/dev/null
blr='select trim(rdb$trigger_name), crypt_hash(rdb$trigger_blr using sha256) from rdb$triggers where rdb$system_flag = 0 union all select trim(rdb$procedure_name), crypt_hash(rdb$procedure_blr using sha256) from rdb$procedures where rdb$system_flag = 0 union all select trim(rdb$function_name), crypt_hash(rdb$function_blr using sha256) from rdb$functions where rdb$system_flag = 0 union all select trim(rdb$relation_name), crypt_hash(rdb$view_blr using sha256) from rdb$relations where rdb$system_flag = 0 and rdb$view_blr is not null order by 1;'
ran=$((ran + 1)); e=$(ask "127.0.0.1/$REAL:$ENG" "$blr"); f=$(ask "127.0.0.1/$REAL:$FC" "$blr")
if [ "$(tr '|' '\n' <<<"$e" | wc -l)" -ge 16 ] && [ "$e" = "$f" ]; then echo "OK   the stored BLR of every object"; else echo "DIFF the stored BLR"; diff <(tr '|' '\n' <<<"$e") <(tr '|' '\n' <<<"$f") | head -20; fail=1; fi
echo "ran $ran checks"
exit $fail
