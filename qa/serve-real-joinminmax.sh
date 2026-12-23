#!/bin/bash
# MIN / MAX OVER A JOIN (core_4798): with no GROUP BY, every join INNER and
# every aggregate MIN of one driver field (or every one MAX), the driver's
# index for that field is walked in its order and the first record the join
# keeps answers; an INNER step pairs as it reads, so the walk stops there. A
# one-group MIN / MAX fold that cannot navigate streams, keeping only its
# winners. Each cell compares the engine's isql output with fc's.
#
# Not here: the legacy PLAN line of a navigated MIN over a join (fc prints
# none).
#
#   qa/serve-real-joinminmax.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4627}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-joinminmax.log 2>&1 &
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

fdb="$D/joinminmax_f.fdb"; edb="$D/joinminmax_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "two tables, an ascending index on T.X, U.X indexed both ways, NULL keys" "create table t (x int, y varchar(10));
create table u (x int, z int);
commit;
set term ^;
execute block as declare n int = 600; begin while (n > 0) do begin insert into t (x, y) values (mod(:n, 37) + 5, 'r' || :n); insert into u (x, z) values (mod(:n, 11) + 9, :n); n = n - 1; end end^
set term ;^
insert into t (x, y) values (null, 'nul');
insert into u (x, z) values (null, -1);
commit;
create index t_x on t (x);
create descending index u_x_d on u (x);
create index u_x on u (x);
commit;"
cell "MIN over a three-way self-join (navigated)" "select min(a.x) from t a join t b on a.x = b.x join t c on b.x = c.x;"
cell "MAX over it (no descending index: the full fold, streamed)" "select max(a.x) from t a join t b on a.x = b.x join t c on b.x = c.x;"
cell "MIN and MAX together" "select min(a.x), max(a.x) from t a join u b on a.x = b.x;"
cell "MIN, the driver's ascending index" "select min(a.x) from t a join u b on a.x = b.x;"
cell "MAX, no descending driver index" "select max(a.x) from t a join u b on a.x = b.x;"
cell "MIN, driven by U" "select min(b.x) from u b join t a on a.x = b.x;"
cell "MAX, U's descending index" "select max(b.x) from u b join t a on a.x = b.x;"
cell "MIN under a WHERE on the inner side" "select min(a.x) from t a join u b on a.x = b.x where b.z > 590;"
cell "MAX under a WHERE on the inner side" "select max(a.x) from t a join u b on a.x = b.x where b.z < 5;"
cell "MIN under a WHERE on the driver" "select min(a.x) from t a join u b on a.x = b.x where a.y = 'r100';"
cell "MIN, an ON no row meets" "select min(a.x) from t a join u b on a.x = b.x and b.z = -5;"
cell "MIN with a constant and a COUNT (the fold)" "select min(a.x), 1, count(*) from t a join u b on a.x = b.x;"
cell "MIN with a HAVING that rejects it" "select min(a.x) from t a join u b on a.x = b.x having min(a.x) > 100;"
cell "MIN over a LEFT JOIN" "select min(b.x) from t a left join u b on a.x = b.x;"
cell "FIRST over an inner join, pairs as it reads" "select first 3 a.y, b.z from t a join u b on a.x = b.x where a.x = 12 order by a.y, b.z;"
cell "moved rows: stale index entries left by an UPDATE" "update t set x = 99 where x = 9;
update u set x = 7 where x = 19;
commit;
select min(a.x) from t a join u b on a.x = b.x;
select max(a.x) from t a join u b on a.x = b.x;
select max(b.x) from u b join t a on a.x = b.x;
select min(b.x) from u b join t a on a.x = b.x;"
cell "deleted rows" "delete from u where x < 12;
commit;
select min(a.x) from t a join u b on a.x = b.x;"
cell "MIN of a text field, the driver's key fixed" "select min(a.y) from t a join t b on a.x = b.x where a.x = 6;"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
chmod 666 "$fdb" 2>/dev/null
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full over fc's file";
else echo "FAIL gfix -v -full over fc's file"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS joinminmax" || echo "FAIL joinminmax"
exit $fail
