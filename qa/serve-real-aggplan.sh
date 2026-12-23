#!/bin/bash
# THE PLAN LINE OF AN AGGREGATE OVER ONE TABLE, against the engine, each case
# in a fresh database (two rows, or 20,000 under SET PLANONLY): the scan its
# WHERE implies - several aggregates and expressions over them included - a
# lone MIN / MAX walking an index on its column (ORDER) with no WHERE, and a
# GROUP BY sorting that scan when no index starts with a grouped column. The
# w cases are the shapes the engine weighs by the data, over 200 rows: a
# lone MIN / MAX under a WHERE (navigation with another index's bitmap
# beside it, a bounded walk of a descending index, a unique key's lookup
# that does not navigate) and a GROUP BY led by an index (ORDER, its
# bound or another index's bitmap beside it, and a sort where the WHERE
# filters unindexed) - opt answers `SELECT FIRST 1 <arg> .. ORDER BY`
# and `SELECT <keys> .. ORDER BY <keys>`, the engine's own question.
# The x cases are those statements' EXPLAINED plans where they walk one
# index (Aggregate over the walk, a HAVING's Filter above it) or read a
# plain scan; the y cases a compound unique index's full match, a
# one-column index preferred to a compound one that matches as much, and
# an aliased MAX walking a descending index.
# Not here: the explained plan of a walk with another index's bitmap
# beside it and of a sorting GROUP BY;
# a MIN under an unconverted expression predicate (`ID + 0 >
# 5`: the engine navigates, fc prints NATURAL) and ORDER BY.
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
w1|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(id) from t where g = 3^
w2|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(id) from t where id > 50^
w3|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(id) from t where id > 50 and g = 3^
w4|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(id) from t where v = 'v9'^
w5|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select max(id) from t where g = 3^
w6|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select max(id) from t where id < 50^
w7|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select max(id) from t where id between 10 and 20^
w8|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(g) from t where id = 5^
w9|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(g) from t where id > 190^
w10|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select min(n) from t where g = 1^
w11|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g, count(*) from t group by g^
w12|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g, count(*) from t where g > 2 group by g^
w13|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g, count(*) from t where id > 100 group by g^
w14|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g, count(*) from t where v = 'x' group by g^
w15|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g, min(id) from t group by g^
w16|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g from t group by g having count(*) > 28^
w17|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select g, id, count(*) from t group by g, id^
w18|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select id, g, count(*) from t group by id, g^
w19|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select count(*), g from t group by g^
w20|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select v, count(*) from t group by v^
w21|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set plan on^ set planonly on^ select max(g) from t group by g^
x1|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select min(id) from t where id > 50^
x2|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select min(id) from t where v = 'v9'^
x3|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select max(id) from t where id < 50^
x4|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select max(id) from t where id between 10 and 20^
x5|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select min(g) from t where id = 5^
x6|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select min(n) from t where g = 1^
x7|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select g, count(*) from t group by g^
x8|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select g, count(*) from t where g > 2 group by g^
x9|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select g, min(id) from t group by g^
x10|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select g from t group by g having count(*) > 28^
x11|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select count(*), g from t group by g^
x12|create table t(id int not null, v varchar(10), g int, n numeric(9,2))^ commit^ insert into t select x, 'v' || x, mod(x, 7), x / 3.0 from generate_series(1, 200) g(x)^ commit^ create unique index t_id on t(id)^ create descending index t_id_d on t(id)^ create index t_g on t(g)^ commit^ set planonly on^ set explain on^ select max(g) from t group by g^
y1|create table selectiontest (f1 int not null, f2 int not null, f3 int)^ commit^ insert into selectiontest select mod(x, 10), mod(x, 100), x from generate_series(1, 1000) g(x)^ commit^ create unique index i_f1_f2_unique_asc on selectiontest (f1, f2, f3)^ create index i_f1 on selectiontest (f1)^ create table table_66 (id int)^ commit^ insert into table_66 select x from generate_series(1, 66) g(x)^ commit^ create descending index i_table_66_desc on table_66 (id)^ commit^ set planonly on^ set explain on^ select f1, f2, f3 from selectiontest where f1 = 5 and f2 = 50 and f3 = 550^
y2|create table selectiontest (f1 int not null, f2 int not null, f3 int)^ commit^ insert into selectiontest select mod(x, 10), mod(x, 100), x from generate_series(1, 1000) g(x)^ commit^ create unique index i_f1_f2_unique_asc on selectiontest (f1, f2, f3)^ create index i_f1 on selectiontest (f1)^ create table table_66 (id int)^ commit^ insert into table_66 select x from generate_series(1, 66) g(x)^ commit^ create descending index i_table_66_desc on table_66 (id)^ commit^ set planonly on^ set explain on^ select max(id) from table_66^
y3|create table selectiontest (f1 int not null, f2 int not null, f3 int)^ commit^ insert into selectiontest select mod(x, 10), mod(x, 100), x from generate_series(1, 1000) g(x)^ commit^ create unique index i_f1_f2_unique_asc on selectiontest (f1, f2, f3)^ create index i_f1 on selectiontest (f1)^ create table table_66 (id int)^ commit^ insert into table_66 select x from generate_series(1, 66) g(x)^ commit^ create descending index i_table_66_desc on table_66 (id)^ commit^ set planonly on^ set explain on^ select max(t66.id) as max_id from table_66 t66^
y4|create table selectiontest (f1 int not null, f2 int not null, f3 int)^ commit^ insert into selectiontest select mod(x, 10), mod(x, 100), x from generate_series(1, 1000) g(x)^ commit^ create unique index i_f1_f2_unique_asc on selectiontest (f1, f2, f3)^ create index i_f1 on selectiontest (f1)^ create table table_66 (id int)^ commit^ insert into table_66 select x from generate_series(1, 66) g(x)^ commit^ create descending index i_table_66_desc on table_66 (id)^ commit^ set planonly on^ set explain on^ select st.f1, st.f2, st.f3 from selectiontest st where st.f1 = 5 and st.f2 = 50 and st.f3 = 550^
y5|create table selectiontest (f1 int not null, f2 int not null, f3 int)^ commit^ insert into selectiontest select mod(x, 10), mod(x, 100), x from generate_series(1, 1000) g(x)^ commit^ create unique index i_f1_f2_unique_asc on selectiontest (f1, f2, f3)^ create index i_f1 on selectiontest (f1)^ create table table_66 (id int)^ commit^ insert into table_66 select x from generate_series(1, 66) g(x)^ commit^ create descending index i_table_66_desc on table_66 (id)^ commit^ set planonly on^ set explain on^ select st.f3 from selectiontest st where st.f1 = 5^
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
