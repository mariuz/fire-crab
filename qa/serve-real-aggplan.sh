#!/bin/bash
# THE PLAN LINE OF AN AGGREGATE OVER ONE TABLE, against the engine, each case
# in a fresh database (two rows, or 20,000 under SET PLANONLY): the scan its
# WHERE implies - several aggregates and expressions over them included - a
# lone MIN / MAX walking an index on its column (ORDER) with no WHERE, and a
# GROUP BY sorting that scan when no index starts with a grouped column. The
# shapes the engine weighs by the data (a grouped column leading an index, a
# lone MIN / MAX under an indexed WHERE with an index on its column, ORDER BY)
# are left out: this server prints no line for them.
#
#   qa/serve-real-aggplan.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4222}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; mkdir -p "$D"; T=$(mktemp -d)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-aggplan-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/aggplan-*-"$PORT"-*.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
# one case: a fresh database on each side, the statements, the two outputs
one() { # <name> <statements, each ended by ^>
    local s f
    for s in "$REAL" "$PORT"; do
        f="$D/aggplan-$1-$PORT-$s.fdb"; rm -f "$f"
        echo "create database '127.0.0.1/$s:$f' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
        printf 'SET LIST ON;\nSET TERM ^;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$s:$f" 2>&1 |
            grep -v '^$' | sed 's/[ \t]\+/ /g' >"$T/$1.$s"
        rm -f "$f"
    done
}
cases="$T/cases"
cat >"$cases" <<'CASES'
a1|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t^
a2|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t where id = 1^
a3|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select sum(id) from t where s = 'x'^
a4|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select max(id) from t^
a5|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select min(id) from t^
a6|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t where id > 1^
a7|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t a^
a8|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*), sum(id) from t where id between 1 and 3^
a9|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select max(n) from t^
a10|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select min(n) from t^
a11|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select max(s) from t^
a12|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) as c from t where s = 'a'^
a13|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select avg(n), count(distinct s) from t^
a14|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select max(id) from t where s = 'a'^
a15|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from rdb$database^
b1|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select min(n), count(*) from t^
b2|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select min(id) from t where s = 'a'^
b3|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t group by s^
b4|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) + 1 from t^
b5|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select max(n) as m from t^
m3|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select min(n), max(n) from t^
m7|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) * 2, sum(n) + 1 from t^
m8|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t where n = 1 group by s^
m9|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select max(id) + 1 from t^
m10|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select s, count(*) from t group by s having count(*) > 0^
m12|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select s, count(*) from t where id > 0 group by s^
m13|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select count(*) from t x group by x.s^
m14|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ create descending index t_nd on t(n)^ commit^ insert into t values(1,'a',1)^ insert into t values(2,'b',2)^ commit^ set plan on^ select min(s) from t^
g4|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select count(*) from t group by s^
h2|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select max(n) from t where id > 10^
h3|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select min(n), count(*) from t^
h4|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select max(id) from t where s = 'a1'^
h5|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select max(id) + 1 from t^
h6|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select count(*) from t where n = 1 group by s^
h7|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select count(*) from t where s = 'a1'^
h8|create table t(id int primary key, s varchar(10), n int)^ create index t_n on t(n)^ commit^ insert into t select x, 'a' || mod(x, 7), mod(x, 100) from generate_series(1, 20000) g(x)^ commit^ set statistics index t_n^ commit^ set plan on^ set planonly on^ select max(n), min(n) from t^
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
