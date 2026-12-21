#!/bin/bash
# THREE SPELLINGS THE ENGINE READS, against the engine, each case in a fresh
# database: `*` and `T.*` beside a GROUP BY, which the engine expands into the
# columns they stand for; a derived table written straight after FROM or JOIN
# (`FROM(SELECT ..)W`); and `<value> [NOT] IN UNLIST(..)`, whose items take the
# value's type - its conversion and truncation errors included.
# And UNLIST WITHOUT AN ALIAS, which the engine does not read as a table at
# all: -204 Procedure unknown "UNLIST" at the word, whatever its arguments.
# And `Q.*` over a LATERAL side or its base (`T CROSS JOIN UNLIST(T.S, ',') U`,
# `.. LATERAL (..) U`): the side's columns, written out as a bare `*` reads them.
#
#   qa/serve-real-unlistform.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4214}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; mkdir -p "$D"; T=$(mktemp -d)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-unlistform-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/unlistform-*-"$PORT"-*.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
# one case: a fresh database on each side, the statements, the two outputs
one() { # <name> <statements, each ended by ^>
    local s f
    for s in "$REAL" "$PORT"; do
        f="$D/unlistform-$1-$PORT-$s.fdb"; rm -f "$f"
        echo "create database '127.0.0.1/$s:$f' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
        printf 'SET LIST ON;\nSET TERM ^;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$s:$f" 2>&1 |
            grep -v '^$' | sed 's/[ \t]\+/ /g' >"$T/$1.$s"
        rm -f "$f"
    done
}
cases="$T/cases"
cat >"$cases" <<'CASES'
tl51-s1|create table t(e varchar(5))^ commit^ insert into t values('x')^ insert into t values('x')^ insert into t values('1')^ select * from t group by 1^
tl51-s2|create table t(e varchar(5))^ commit^ insert into t values('x')^ insert into t values('1')^ select t.* from t group by e^
tl51-s3|create table t(e varchar(5), f int)^ commit^ insert into t values('x', 1)^ insert into t values('x', 1)^ select * from t group by 1, 2^
tl51-s5|select u.* from (select 'x' as e from rdb$database) u group by 1^
tl51-s6|select * from (select 'x' as e, 1 as f from rdb$database) u group by e, f^
tl51-s7|select u.* from (select 'x' as e from rdb$database union all select 'x' from rdb$database) u group by u.e^
tl51-s8|create table t(e varchar(5), f int)^ commit^ insert into t values('x', 1)^ insert into t values('x', 1)^ select t.*, count(*) from t group by 1, 2^
tl51-s9|create table t(e varchar(5), f int)^ commit^ insert into t values('x', 1)^ select a.* from t a join t b on a.e = b.e group by a.e, a.f^
tl51-s12|create table t(e varchar(5))^ commit^ insert into t values('x')^ select * from t group by e having count(*) > 0 order by 1^
tl51-s13|select u.* from unlist('group by a* as a,1,2,3') as u(example_19) group by 1^
tl52-w1|select w.* from (select u.* from (select 'x' as a from rdb$database union all select '1' from rdb$database) u) w^
tl52-w2|select w.* from(select u.* from (select 'x' as a from rdb$database union all select '1' from rdb$database) u) w^
tl52-w3|select w.* from(select u.* from unlist('*,*,as a') as u(example_22)) w^
tl52-w4|select w.* from (select u.* from unlist('*,*,as a') as u(example_22)) w^
tl52-w5|select c.* from(select u.* from unlist('cd,*,as a,as cd') as u) as c(example_28)^
tl52-w6|select w.* from(select 1 as a from rdb$database) w^
tl52-w7|select * from(select 1 as a from rdb$database) w^
tl52-w8|select w.a from(select 1 as a from rdb$database)w where w.a = 1^
tl52-w9|select count(*) from(select 1 as a from rdb$database) as w^
tl52-w10|select * from(select 1 as a from rdb$database)w join(select 1 as b from rdb$database)v on w.a = v.b^
tl52-w11|select * from (select 1 as a from rdb$database)w^
tl53-i1|create table e(n smallint)^ commit^ insert into e values(2)^ insert into e values(9)^ insert into e values(5)^ select n from e where n in unlist('2,4,5,7,11') order by 1^
tl53-i2|create table e(n smallint)^ commit^ insert into e values(2)^ insert into e values(9)^ select n from e where n not in unlist('2,4') order by 1^
tl53-i3|create table e(s varchar(10))^ commit^ insert into e values('4')^ insert into e values(' 4')^ select '[' || s || ']' from e where s in unlist('2, 4,5') order by 1^
tl53-i4|create table e(d date)^ commit^ insert into e values('2024-01-02')^ select d from e where d in unlist('2024-01-02,2024-01-03')^
tl53-i5|create table e(n int)^ commit^ insert into e values(2)^ select n from e where n in unlist('2,x')^
tl53-i6|create table e(s varchar(2))^ commit^ insert into e values('ab')^ select s from e where s in unlist('ab,abcdef')^
tl53-i7|create table e(n int)^ commit^ insert into e values(2)^ select n from e where n in unlist('1:2', ':')^
tl53-i8|create table e(n int)^ commit^ insert into e values(2)^ select n from e where n in unlist('2,3' returning int)^
tl53-i9|create table e(n int)^ commit^ insert into e values(null)^ insert into e values(1)^ select count(*) from e where n not in unlist('2,3')^
tl53-i10|create table e(n numeric(5,2))^ commit^ insert into e values(2.5)^ select n from e where n in unlist('2.50,3')^
nv1|select * from unlist('a;b', ';');
nv3|select * from unlist(cast('a;b' as varchar(10)), ';');
nv8|select * from unlist(upper('a;b'), ';');
nv9|select * from unlist('a;b', ';' || '');
nv10|select * from unlist((select 'a;b' from rdb$database), ';');
nv13|select * from rdb$database, unlist('a;b', ';');
nv14|select * from rdb$database r join unlist('a;b', ';') on 1=1;
nv15|select * from unlist('a;b', ';') where 1=1;
nv16|select * from unlist('a;b', ';') u where 1=1;
nv17|select * from unlist('a;b', ';') "u";
nv18|select x from unlist('1,2' returning int) as t(x) order by 1;
lm1|create table t(id int, s varchar(30)); commit; insert into t values(1,'1,2'); insert into t values(2,'3'); commit; select u.* from t cross join unlist(t.s, ',') as u(x);
lm5|create table t(id int, s varchar(30)); commit; insert into t values(1,'1,2'); insert into t values(2,'3'); commit; select u.* from t cross join lateral (select 1 as k from rdb$database) u;
lm6|create table t(id int, s varchar(30)); commit; insert into t values(1,'1,2'); insert into t values(2,'3'); commit; select u.* from t cross join lateral (select * from unlist(t.s, ',') as v(x)) u;
lm7|create table t(id int, s varchar(30)); commit; insert into t values(1,'1,2'); insert into t values(2,'3'); commit; select t.*, u.* from t cross join lateral (select t.id * 2 as d from rdb$database) u order by 1;
lm8|create table t(id int, s varchar(30)); commit; insert into t values(1,'1,2'); insert into t values(2,'3'); commit; select u.*, t.id from t left join lateral (select * from unlist(t.s, ',') as v(x)) u on true order by 2, 1;
lm9|create table t(id int, s varchar(30)); commit; insert into t values(1,'1,2'); insert into t values(2,'3'); commit; select x.* from t x cross join unlist(x.s, ',') u order by 1;
CASES
# four at a time; the server is a background job too, so each case's job is
# waited for by its own id
n=0; jobs=()
while IFS='|' read -r name sql; do
    one "$name" "$sql" </dev/null & jobs+=($!)
    n=$((n + 1))
    if [ ${#jobs[@]} = 4 ]; then wait "${jobs[@]}"; jobs=(); fi
done <"$cases"
[ ${#jobs[@]} = 0 ] || wait "${jobs[@]}"
fail=0
while IFS='|' read -r name _; do
    e="$T/$name.$REAL"; f="$T/$name.$PORT"
    if [ ! -s "$e" ]; then echo "FAIL $name: the engine printed nothing"; fail=1
    elif cmp -s "$e" "$f"; then echo "OK   $name [$(paste -sd'|' "$e" | cut -c1-150)]"
    else echo "DIFF $name"; diff "$e" "$f" | head -12 | sed 's/^/     /'; fail=1; fi
done <"$cases"
echo "ran $n cases"
exit $fail
