#!/bin/bash
# A STRING NO DATE/TIME GRAMMAR READS, COMPARED WITH A TEMPORAL COLUMN,
# is the engine's 22018 `conversion error from string "<s>"` AT PREPARE
# - over an empty table, an unindexed column, inside an OR, for SELECT,
# UPDATE and DELETE, the first such literal naming it (an explicit CAST
# raises only when evaluated). fc refused with a bare Dynamic SQL Error.
#
#   qa/serve-real-dateconv.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4622}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-dateconv.log 2>&1 &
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

fdb="$D/dateconv_f.fdb"; edb="$D/dateconv_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "DATE, TIME and TIMESTAMP columns, indexed and not, and an empty table" "create table d1 (id int, d date);
create table d2 (id int, d date);
create index d2_d on d2 (d);
create table d3 (id int, t time, ts timestamp);
create table e1 (d date);
commit;
insert into d1 values (1, '2024-01-01'); insert into d1 values (2, null);
insert into d2 values (1, '2024-01-01');
insert into d3 values (1, '10:00', '2024-01-01 10:00');
commit;"
cell "select id from d1 where d = 'yesterday-ish'" "select id from d1 where d = 'yesterday-ish';"
cell "select id from d1 where d > 'x' or id = 1" "select id from d1 where d > 'x' or id = 1;"
cell "select id from d1 where 'nope' < d" "select id from d1 where 'nope' < d;"
cell "select id from d2 where d = 'yesterday-ish'" "select id from d2 where d = 'yesterday-ish';"
cell "select id from d3 where t = 'zz'" "select id from d3 where t = 'zz';"
cell "select id from d3 where ts >= 'zz'" "select id from d3 where ts >= 'zz';"
cell "select count(*) from e1 where d = 'bad'" "select count(*) from e1 where d = 'bad';"
cell "select id from d1 where d = '2024-01-01'" "select id from d1 where d = '2024-01-01';"
cell "update d1 set id = id where d = 'bad'" "update d1 set id = id where d = 'bad';"
cell "delete from d1 where d < 'bad'" "delete from d1 where d < 'bad';"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
chmod 666 "$fdb" 2>/dev/null
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full over fc's file";
else echo "FAIL gfix -v -full over fc's file"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS dateconv" || echo "FAIL dateconv"
exit $fail
