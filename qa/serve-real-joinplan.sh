#!/bin/bash
# THE PLAN LINE OF A JOIN, against the engine, each case in a fresh
# database: a nested loop over the inner stream's primary key with the
# smaller table driving (aliased and not, either FROM order), a HASH where
# neither join column is indexed, a GROUP BY over the join sorting it
# (`PLAN SORT (JOIN (..))`), and a MIN / MAX over the join - the lines opt
# plans, which this server now prints.
#
# The x cases are EXPLAINED plans: a Nested Loop Join (inner) over its
# streams in plan order - the driver's Full Scan, or its index walk for a
# MIN / MAX - each inner stream a Filter over Table .. Access By ID over a
# Bitmap of its join index, under an Aggregate for an ungrouped aggregate;
# and an ON written in parentheses (arno's test_opt_inner_join_01).
# The o cases a two-stream OUTER join - the preserved side driving, the
# other riding its join index, a RIGHT join its sides exchanged - line
# and explained (`Nested Loop Join (outer)`).
# Not here: the explained plan of a HASH join and of a sorted GROUP BY;
# a join under a WHERE (the engine's HASH with the filter's
# index), its own ORDER BY, an outer join, a three-way chain and a comma
# join - opt does not plan them as the engine does, and no line is printed.
#
#   qa/serve-real-joinplan.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4629}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; mkdir -p "$D"; T=$(mktemp -d)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-joinplan-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/joinplan-*-"$PORT"-*.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
# one case: a fresh database on each side, the statements, the two outputs
one() { # <name> <statements, each ended by ^>
    local s f
    for s in "$REAL" "$PORT"; do
        f="$D/joinplan-$1-$PORT-$s.fdb"; rm -f "$f"
        echo "create database '127.0.0.1/$s:$f' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
        printf 'SET LIST ON;\nSET TERM ^;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$s:$f" 2>&1 |
            grep -v '^$' | sed 's/[ \t]\+/ /g' >"$T/$1.$s"
        rm -f "$f"
    done
}
cases="$T/cases"
cat >"$cases" <<'CASES'
j1|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select count(*) from t100 join t10 on t10.id = t100.id^
j2|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select * from t100 a join t10 b on b.id = a.id^
j3|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select * from t10 b join t100 a on b.id = a.id^
j4|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select * from t3 a join t3 b on a.x = b.x^
j5|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select a.v, count(*) from t100 a join t10 b on b.id = a.id group by a.v^
j6|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select min(a.id) from t100 a join t10 b on b.id = a.id^
j7|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set plan on^ set planonly on^ select max(a.id) from t100 a join t10 b on b.id = a.id^
x1|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set planonly on^ set explain on^ select count(*) from t100 join t10 on t10.id = t100.id^
x2|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set planonly on^ set explain on^ select * from t100 a join t10 b on b.id = a.id^
x3|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set planonly on^ set explain on^ select * from t10 b join t100 a on b.id = a.id^
x4|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set planonly on^ set explain on^ select min(a.id) from t100 a join t10 b on b.id = a.id^
x5|create table t100 (id int not null primary key, v int)^ create table t10 (id int not null primary key, w int)^ create table t3 (id int, x int)^ commit^ insert into t100 select x, mod(x, 9) from generate_series(1, 100) g(x)^ insert into t10 select x, x from generate_series(1, 10) g(x)^ insert into t3 select x, x from generate_series(1, 3) g(x)^ commit^ create index t100_v on t100 (v)^ commit^ set planonly on^ set explain on^ select max(a.id) from t100 a join t10 b on b.id = a.id^
x6|create table table_10 (id integer not null)^ create table table_100 (id integer not null)^ commit^ insert into table_10 select x from generate_series(1, 10) g(x)^ insert into table_100 select x from generate_series(1, 100) g(x)^ commit^ create unique asc index pk_table_10 on table_10 (id)^ create unique asc index pk_table_100 on table_100 (id)^ commit^ set planonly on^ set plan on^ set explain on^ SELECT Count(*) FROM Table_100 t100 JOIN Table_10 t10 ON (t10.ID = t100.ID)^
o1|create table colors (colorid int not null primary key, colorname varchar(20))^ create table flowers (flowerid int not null primary key, flowername varchar(30), colorid int)^ commit^ insert into colors values (1, 'red')^ insert into colors values (2, 'white')^ insert into colors values (3, 'blue')^ insert into flowers values (1, 'rose', 1)^ insert into flowers values (2, 'lily', 2)^ insert into flowers values (3, 'iris', null)^ commit^ set plan on^ set planonly on^ select f.flowername, c.colorname from flowers f left join colors c on (c.colorid = f.colorid)^
o2|create table colors (colorid int not null primary key, colorname varchar(20))^ create table flowers (flowerid int not null primary key, flowername varchar(30), colorid int)^ commit^ insert into colors values (1, 'red')^ insert into colors values (2, 'white')^ insert into colors values (3, 'blue')^ insert into flowers values (1, 'rose', 1)^ insert into flowers values (2, 'lily', 2)^ insert into flowers values (3, 'iris', null)^ commit^ set plan on^ set planonly on^ select f.flowername, c.colorname from flowers f left join colors c on c.colorid = f.colorid and c.colorid >= 1^
o3|create table colors (colorid int not null primary key, colorname varchar(20))^ create table flowers (flowerid int not null primary key, flowername varchar(30), colorid int)^ commit^ insert into colors values (1, 'red')^ insert into colors values (2, 'white')^ insert into colors values (3, 'blue')^ insert into flowers values (1, 'rose', 1)^ insert into flowers values (2, 'lily', 2)^ insert into flowers values (3, 'iris', null)^ commit^ set plan on^ set planonly on^ select f.flowername, c.colorname from colors c right join flowers f on c.colorid = f.colorid^
oe1|create table colors (colorid int not null primary key, colorname varchar(20))^ create table flowers (flowerid int not null primary key, flowername varchar(30), colorid int)^ commit^ insert into colors values (1, 'red')^ insert into colors values (2, 'white')^ insert into colors values (3, 'blue')^ insert into flowers values (1, 'rose', 1)^ insert into flowers values (2, 'lily', 2)^ insert into flowers values (3, 'iris', null)^ commit^ set planonly on^ set explain on^ select f.flowername, c.colorname from flowers f left join colors c on (c.colorid = f.colorid)^
oe2|create table colors (colorid int not null primary key, colorname varchar(20))^ create table flowers (flowerid int not null primary key, flowername varchar(30), colorid int)^ commit^ insert into colors values (1, 'red')^ insert into colors values (2, 'white')^ insert into colors values (3, 'blue')^ insert into flowers values (1, 'rose', 1)^ insert into flowers values (2, 'lily', 2)^ insert into flowers values (3, 'iris', null)^ commit^ set planonly on^ set explain on^ select f.flowername, c.colorname from flowers f left join colors c on c.colorid = f.colorid and c.colorid >= 1^
oe3|create table colors (colorid int not null primary key, colorname varchar(20))^ create table flowers (flowerid int not null primary key, flowername varchar(30), colorid int)^ commit^ insert into colors values (1, 'red')^ insert into colors values (2, 'white')^ insert into colors values (3, 'blue')^ insert into flowers values (1, 'rose', 1)^ insert into flowers values (2, 'lily', 2)^ insert into flowers values (3, 'iris', null)^ commit^ set planonly on^ set explain on^ select f.flowername, c.colorname from colors c right join flowers f on c.colorid = f.colorid^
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
