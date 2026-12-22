#!/bin/bash
# A DATE, TIME OR TIMESTAMP INDEX DRIVES A RETRIEVAL (upstream
# core_2073). A one-segment index over a temporal column is keyed from
# a typed literal or a STRING the comparison converts by CAST's rules
# (`D >= '01.03.2008'`, either side), ascending or descending, for
# SELECT, UPDATE and DELETE; fc read the table. The plan lines and rows
# must be the engine's, and gfix finds fc's file clean.
#
#   qa/serve-real-temporalidx.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4619}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-temporalidx.log 2>&1 &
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

fdb="$D/temporalidx_f.fdb"; edb="$D/temporalidx_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "DATE, TIME and TIMESTAMP indexes and their rows" "create table td (id int, d date, t time, ts timestamp);
create index td_d on td (d); create desc index td_t on td (t); create index td_ts on td (ts);
commit;
insert into td values (1, '2008-01-01', '10:00:00', '2008-01-01 10:00:00');
insert into td values (2, '2008-03-01', '12:30:00', '2008-03-01 00:00:00');
insert into td values (3, '2008-03-02', '23:59:59.9999', '2008-03-01 00:00:00.0001');
insert into td values (4, '2009-12-31', '00:00:00', '2009-12-31 23:59:59.9999');
insert into td values (5, null, null, null);
insert into td values (6, '1858-11-17', '00:00:00.0001', '1858-11-17 00:00:00');
commit;
set plan on;"
cell "select id from td t where '01.03.2008' >= t.d order by id" "set plan on; select id from td t where '01.03.2008' >= t.d order by id;"
cell "select id from td where d = date '2008-03-01'" "set plan on; select id from td where d = date '2008-03-01';"
cell "select id from td where d between '2008-03-01' and '2008-12-31' order by id" "set plan on; select id from td where d between '2008-03-01' and '2008-12-31' order by id;"
cell "select id from td where d < '2008-03-01' order by id" "set plan on; select id from td where d < '2008-03-01' order by id;"
cell "select id from td where t > '12:00' order by id" "set plan on; select id from td where t > '12:00' order by id;"
cell "select id from td where t <= time '10:00:00' order by id" "set plan on; select id from td where t <= time '10:00:00' order by id;"
cell "select id from td where ts >= '2008-03-01' order by id" "set plan on; select id from td where ts >= '2008-03-01' order by id;"
cell "select id from td where ts > timestamp '2008-03-01 00:00:00' order by id" "set plan on; select id from td where ts > timestamp '2008-03-01 00:00:00' order by id;"
cell "select id from td where ts = '2008-03-01 00:00:00.0001'" "set plan on; select id from td where ts = '2008-03-01 00:00:00.0001';"
cell "select id from td where d is null" "set plan on; select id from td where d is null;"
cell "update td set id = id + 10 where d = '2008-03-02'" "set plan on; update td set id = id + 10 where d = '2008-03-02';"
cell "select id from td where d >= '2008-03-02' order by id" "set plan on; select id from td where d >= '2008-03-02' order by id;"
cell "delete from td where ts < '2008-02-01'" "set plan on; delete from td where ts < '2008-02-01';"
cell "select id from td order by id" "set plan on; select id from td order by id;"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
chmod 666 "$fdb" 2>/dev/null
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full over fc's file";
else echo "FAIL gfix -v -full over fc's file"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS temporalidx" || echo "FAIL temporalidx"
exit $fail
