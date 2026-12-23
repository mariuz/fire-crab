#!/bin/bash
# AN INDEX THAT BOTH BOUNDS THE WALK AND DELIVERS THE ORDER BY is the
# engine's one `ORDER` access - since CORE-1550 the index appears in the
# ORDER part alone, never also as INDEX (upstream arno/indices
# test_timestamps_01). fc sorted a bounded read of a DATE or TIMESTAMP
# key (`PLAN SORT (E INDEX (PK))`), sorted a term-less ORDER BY over one,
# and printed no plan line at all for a bounded navigated walk or a
# FIRST / SKIP over one table. Plan lines and rows must be the engine's,
# and gfix finds fc's file clean.
#
#   qa/serve-real-navorder.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4621}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-navorder.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0
while [ $i -lt 100 ]; do
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

mk() { # <dsn> <file>
    rm -f "$2"
    echo "create database '$1:$2' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
}
run() { # <dsn> <file> <statements> -> one line, blob ids masked
    printf '%s\n' "$3" | "$ISQL" -q -user "$U" -pas "$P" "$1:$2" 2>&1 \
        | sed -E 's/  */ /g; s/[0-9a-f]+:[0-9a-f]+$/BLOB/' | grep -vE '^ ?$|^=+' | tr '\n' '|'
}

fdb="$D/navorder_f.fdb"; edb="$D/navorder_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "tables with DATE, TIMESTAMP and INTEGER primary keys" "create table era (begindatetime timestamp not null, enddatetime timestamp not null, constraint pk_begindatetime primary key (begindatetime));
create table dd (d date not null constraint dd_pk primary key, n int);
create table n (id int not null primary key, v int);
commit;
insert into era values ('1858-11-15 18:00', '1858-11-15 20:00');
insert into era values ('1858-11-16 12:00', '1858-11-17 00:00');
insert into era values ('1858-11-17 00:00', '1858-11-17 00:00');
insert into era values ('2020-01-01', '2020-01-02');
insert into dd values ('2024-02-28', 1);
insert into dd values ('2024-02-29', 2);
insert into dd values ('2024-03-01', 3);
insert into dd values ('1999-12-31', 4);
insert into n values (1, 1); insert into n values (2, 1); insert into n values (3, 1);
insert into n values (4, 1); insert into n values (5, 1); insert into n values (18, 1);
insert into n values (19, 1); insert into n values (20, 1);
commit;"
cell "select e.begindatetime, e.enddatetime from era e where e.begindatetime >= '1700-01-01' order by begindatetime asc" "set plan on; select e.begindatetime, e.enddatetime from era e where e.begindatetime >= '1700-01-01' order by begindatetime asc;"
cell "select e.begindatetime from era e where e.begindatetime >= timestamp '1858-11-16 00:00' order by begindatetime" "set plan on; select e.begindatetime from era e where e.begindatetime >= timestamp '1858-11-16 00:00' order by begindatetime;"
cell "select begindatetime from era where '1900-01-01' > begindatetime order by begindatetime" "set plan on; select begindatetime from era where '1900-01-01' > begindatetime order by begindatetime;"
cell "select begindatetime from era where begindatetime < '1900-01-01' order by begindatetime desc" "set plan on; select begindatetime from era where begindatetime < '1900-01-01' order by begindatetime desc;"
cell "select first 2 begindatetime from era order by begindatetime" "set plan on; select first 2 begindatetime from era order by begindatetime;"
cell "select first 1 skip 1 begindatetime from era where begindatetime > '1858-11-15' order by begindatetime" "set plan on; select first 1 skip 1 begindatetime from era where begindatetime > '1858-11-15' order by begindatetime;"
cell "select count(*) from era where begindatetime between '1858-11-16' and '1900-01-01'" "set plan on; select count(*) from era where begindatetime between '1858-11-16' and '1900-01-01';"
cell "select d, n from dd where d > '2024-01-01' order by d" "set plan on; select d, n from dd where d > '2024-01-01' order by d;"
cell "select d from dd order by d" "set plan on; select d from dd order by d;"
cell "select first 2 id from n order by id" "set plan on; select first 2 id from n order by id;"
cell "select id from n where id >= 18 order by id" "set plan on; select id from n where id >= 18 order by id;"
cell "select id from n where id between 2 and 4 order by id" "set plan on; select id from n where id between 2 and 4 order by id;"
cell "select first 2 id from n where id > 3 order by id" "set plan on; select first 2 id from n where id > 3 order by id;"
cell "update era set enddatetime = enddatetime where begindatetime >= '2000-01-01'" "set plan on; update era set enddatetime = enddatetime where begindatetime >= '2000-01-01';"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
chmod 666 "$fdb" 2>/dev/null
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full over fc's file";
else echo "FAIL gfix -v -full over fc's file"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS navorder" || echo "FAIL navorder"
exit $fail
