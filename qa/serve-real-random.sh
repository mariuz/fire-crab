#!/bin/bash
# RAND() AND GEN_UUID() OVER A TABLE: a value of its own for each row and each
# call, in a select list, a derived table, a view, INSERT, UPDATE, MERGE, a
# condition, a sort, an aggregate. The values themselves cannot be compared,
# so each cell compares what must hold of them: how many are distinct, their
# length and version, the range, and that a condition takes a part of the rows.
# The bounds are wide: the narrowest, of BETWEEN, misses about once in a million runs.
#
#   qa/serve-real-random.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4209}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; ENG="$D/random-eng-$PORT.fdb"; FC="$D/random-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
cat >"$T/ddl" <<'SQL'
create table t (id int not null primary key, a int, n varchar(40)); create table u (id int, u char(16) character set octets, d double precision, s varchar(36)); commit;
set term ^; execute block as declare i int = 0; begin while (i < 600) do begin i = i + 1; insert into t values (:i, mod(:i, 3), iif(mod(:i, 2) = 0, 'n' || :i, null)); end end^ set term ;^ commit;
create view v as select id, gen_uuid() x, rand() r from t; commit;
SQL
echo "create database '127.0.0.1/$REAL:$ENG';" | "$ISQL" -q -user "$U" -pas "$P" >"$T/build" 2>&1
[ -s "$ENG" ] && [ ! -s "$T/build" ] || { echo "FAIL building the fixture"; head -5 "$T/build"; exit 1; }
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$ENG" <"$T/ddl" >"$T/ddl.out" 2>&1
[ ! -s "$T/ddl.out" ] || { echo "FAIL building the fixture"; head -5 "$T/ddl.out"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-random-$PORT.log" 2>&1 & srv=$!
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
twice() { # <sql> <the engine's answer, "" for any> - refused here
    local e f; ran=$((ran + 1)); e=$(ask "127.0.0.1/$REAL:$ENG" "$1"); f=$(ask "127.0.0.1/$PORT:$FC" "$1")
    case "$e" in *SQLSTATE*|"") echo "FAIL the engine does not answer: $1: $e"; fail=1; return ;; esac
    if [ -n "$2" ] && [ "$e" != "$2" ]; then echo "FAIL the engine answers $e, not $2: $1"; fail=1; return; fi
    case "$f" in *"SQLSTATE = 42000"*) echo "OK   refused, the engine draws twice [$e]: $1" ;; *) echo "FAIL answered $f: $1"; fail=1 ;; esac
}
same "one for each row" "select count(distinct x) from (select gen_uuid() x from t); select min(octet_length(x)) from (select gen_uuid() x from t); select count(distinct x) from (select rand() x from t); select count(*) from (select rand() x from t) where x < 0; select count(*) from (select rand() x from t) where x <= 1;"
same "one for each call" "select count(*) from (select gen_uuid() a, gen_uuid() b, rand() c, rand() d from t) where a = b or c = d;"
same "spread over the range" "select iif(min(x) < 0.1, 'low', '-') from (select rand() x from t); select iif(max(x) > 0.9, 'high', '-') from (select rand() x from t); select iif(avg(x) > 0.35, 'middle', '-') from (select rand() x from t); select count(distinct x) from (select cast(floor(rand() * 4) as int) x from t);"
same "the version and the variant" "select count(*) from (select uuid_to_char(gen_uuid()) s from t) where substring(s from 15 for 1) = '4'; select distinct substring(s from 15 for 1) from (select uuid_to_char(gen_uuid(7)) s from t); select iif(count(*) = 600, 'variant', '-') from (select uuid_to_char(gen_uuid()) s from t) where s similar to '_{19}[89AB]%'; select count(distinct gen_uuid(4)) from t;"
same "version 7 begins with the time" "select iif(abs(datediff(second from dateadd(cast(ms as bigint) millisecond to timestamp '1970-01-01') to cast(current_timestamp at time zone 'GMT' as timestamp))) < 60, 'now', 'not now') from (select cast('0x' || replace(substring(uuid_to_char(gen_uuid(7)) from 1 for 13), '-', '') as bigint) ms from rdb\$database);"
same "inserted" "insert into u values (1, gen_uuid(), rand(), uuid_to_char(gen_uuid())); insert into u select id + 1, gen_uuid(), rand(), uuid_to_char(gen_uuid()) from t; select count(*), count(distinct u), count(distinct d), count(distinct s) from u; commit;"
same "updated and merged" "update u set u = gen_uuid(), d = rand(), s = null; select count(distinct u), count(distinct d), count(s) from u; merge into u using t on u.id = t.id when matched then update set s = uuid_to_char(gen_uuid()); select count(distinct s) from u; rollback;"
same "within another expression" "select count(distinct x) from (select coalesce(n, uuid_to_char(gen_uuid())) x from t); select count(distinct x) from (select iif(a = 1, rand(), 7) x from t); select count(distinct x) from (select case when a = 1 then 0 when a = 2 then 2 else rand() end x from t);"
same "a condition takes a part" "select iif(count(*) > 200 and count(*) < 400, 'half', 'other') from t where rand() < 0.5; select iif(count(*) > 200 and count(*) < 400, 'half', 'other') from t where id > 0 and rand() < 0.5; select count(*) from t where id = 5 and rand() <= 1; select count(*) from t where rand() > 1; select iif(count(*) > 10 and count(*) < 140, 'tenth', 'other') from t where rand() < 0.1 and (a = 1 or id > 0);"
same "between draws for each bound" "select iif(count(*) > 160 and count(*) < 275, 'two draws', 'other') from t where rand() between 0.4 and 0.6;"
same "a write with one" "delete from t where rand() < 0.5; select iif(count(*) > 200 and count(*) < 400, 'half', 'other') from t; rollback; update t set a = -1 where rand() < 0.5; select iif(count(*) > 200 and count(*) < 400, 'half', 'other') from t where a = -1; rollback;"
same "a join on one" "select iif(count(*) > 200 and count(*) < 400, 'half', 'other') from t x join t y on x.id = y.id and rand() < 0.5;"
same "sorted by one" "select count(*), sum(id) from (select id from t order by rand()); select count(distinct id) from (select first 100 id from t order by rand()); select iif(sum(id) = 5050, 'in order', 'shuffled') from (select first 100 id from t order by rand());"
same "in an aggregate" "select count(distinct rand()), count(distinct gen_uuid()), count(gen_uuid()) from t; select count(distinct m) from (select a, max(rand()) m from t group by a); select count(*) from (select distinct rand() x from t);"
same "a view" "select count(*), count(distinct x), count(distinct r) from v;"
same "a subquery alone is one value" "select count(distinct x) from (select (select rand() from rdb\$database) x from t); select count(*) from (select (select gen_uuid() from rdb\$database) x from t) group by x;"
same "a union's column is drawn once" "select count(*) from (select rand() x from t union all select rand() from t) where x = x;"
# a derived table's column is drawn again at each reference on the engine;
# a row is made once here, so more than one reference is refused
twice "select count(*) from (select rand() x from t) where x = x;" 0
twice "select iif(max(x) < 0.5, 'kept', 'redrawn') from (select rand() x from t) where x < 0.5;" redrawn
twice "select count(*) from (select x, lag(x) over (order by x) p from (select rand() x from t)) where x >= p;" ""
# ...and a key that is drawn groups nothing
twice "select iif(count(*) > 4, 'split', 'four') from (select x, count(*) n from (select cast(floor(rand() * 4) as int) x from t) group by x);" split
twice "select iif(count(*) > 4, 'split', 'four') from (select cast(floor(rand() * 4) as int) x, count(*) n from t group by 1);" split
twice "select first 1 iif(r = r, 'same', 'two') from v;" two
twice "create table m (a char(16) character set octets, b char(16) character set octets); commit; merge into m using (select id, gen_uuid() g from t where id = 1) s on m.a = 'x' when not matched then insert values (s.g, s.g); select iif(a = b, 'same', 'two') from m; rollback; drop table m; commit;" two
same "described" "set sqlda_display on; select rand(), gen_uuid(), gen_uuid(7), rand() * 2 from t where id = 0;"
echo "ran $ran checks"
exit $fail
