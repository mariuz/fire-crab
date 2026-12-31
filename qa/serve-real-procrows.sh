#!/bin/bash
# SELECTABLE PROCEDURES READ AS TABLES ARE: in writes, joins that hand each
# row's values to the procedure, subqueries, MERGE sources, cursors, blocks,
# recursion (procrows.py); and by scripts run through isql on both servers
# (procrows/): views over procedures with everything the catalog says of them,
# the BLR of cursors over procedures, what a FOR loop's own subqueries see of
# its writes, rows found by the keys a variable names (IN, BETWEEN), dependencies of a view's expressions, objects a DROP was refused.
# Then a database this server made is read by the engine, validated, backed up
# by each of the two and restored by the other.
# What is not served is "refused" - allowed, and counted, so that it can only
# become less.
#
# Usage: qa/serve-real-procrows.sh [port]   (default 4759)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4759}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GBAK="${FB_GBAK:-/opt/firebird/bin/gbak}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
REFUSED=47
if [ -z "${FCPY:-}" ]; then echo "SKIP procrows: no FCPY"; exit 0; fi
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-procrows.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/procrows-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/procrows.py" 3050 "$D/procrows-e.fdb" > "$D/procrows-a" 2>&1 &
"$FCPY" "$here/procrows.py" "$PORT" "$D/procrows-f.fdb" > "$D/procrows-b" 2>&1
wait $!
n=$(wc -l < "$D/procrows-a")
if [ "$n" -lt 370 ] || [ "$n" != "$(wc -l < "$D/procrows-b")" ]; then
    echo "FAIL $n answers from the engine, $(wc -l < "$D/procrows-b") here"; fail=1
    tail -2 "$D/procrows-a"; tail -2 "$D/procrows-b"
else
    paste -d $'\x01' "$D/procrows-a" "$D/procrows-b" > "$D/procrows-k"
    awk -F $'\x01' '$1 != $2 && $2 !~ /  refused T / { print "     engine: " $1; print "     here:   " $2 }' "$D/procrows-k" > "$D/procrows-d"
    if [ -s "$D/procrows-d" ]; then echo "DIFF statements"; head -20 "$D/procrows-d" | cut -c1-260; fail=1
    else echo "OK   statements [$n]"; fi
    r=$(awk -F $'\x01' '$1 != $2 && $2 ~ /  refused T /' "$D/procrows-k" | wc -l)
    if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r statements refused, at most $REFUSED expected"; fail=1
    else echo "OK   refused: $r of $n"; fi
fi

# (a blob's id is each server's own)
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/procrows-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/procrows/$2.sql"; } > "$D/procrows-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/procrows-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/ [0-9a-f]*:[0-9a-f]*$//; s/procrows-$3\.sql/F/" > "$D/procrows-$3.out"
}
for s in "$here"/procrows/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    if [ "$(wc -l < "$D/procrows-$s-e.out")" -lt 10 ]; then echo "FAIL $s: nothing from the engine"; fail=1
    elif diff "$D/procrows-$s-e.out" "$D/procrows-$s-f.out" > "$D/procrows-d"; then echo "OK   $s [$(wc -l < "$D/procrows-$s-e.out") lines]"
    else echo "DIFF $s"; head -30 "$D/procrows-d" | cut -c1-200; fail=1; fi
done

# the views' database, read by the other server, and through a backup
A=(-user "$U" -password "$P")
mine="$D/procrows-views-f.fdb"
for v in $(grep -o '^create view v[a-z0-9]*' "$here/procrows/views.sql" | awk '{print $3}'); do echo "select '$v', x.* from $v x;"; done > "$D/procrows-r.sql"
rows() { "$ISQL" -q -ch utf8 "${A[@]}" -i "$D/procrows-r.sql" "127.0.0.1/$1:$2" 2>&1 | sed 's/  */ /g; /^At line/d'; }
rows "$PORT" "$mine" > "$D/procrows-r1"
cp "$mine" "$D/procrows-copy.fdb"; chmod 666 "$D/procrows-copy.fdb"
check() { # what, file
    if [ "$(grep -c '^v' "$D/procrows-r1")" -gt 20 ] && cmp -s "$D/procrows-r1" "$2"; then echo "OK   $1"
    else echo "DIFF $1"; diff "$D/procrows-r1" "$2" | head -10; fail=1; fi
}
rows 3050 "$D/procrows-copy.fdb" > "$D/procrows-r2"; check "the engine reads the views made here" "$D/procrows-r2"
v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/procrows-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
for way in "3050 $PORT copy" "$PORT 3050 views-f"; do
    set -- $way
    rm -f "$D/procrows-b.fbk" "$D/procrows-back.fdb"
    "$GBAK" -b -se "127.0.0.1/$1:service_mgr" "${A[@]}" "$D/procrows-$3.fdb" "$D/procrows-b.fbk" 2>&1 | head -3
    "$GBAK" -c -se "127.0.0.1/$2:service_mgr" "${A[@]}" "$D/procrows-b.fbk" "$D/procrows-back.fdb" 2>&1 | head -3
    rows "$2" "$D/procrows-back.fdb" > "$D/procrows-r2"
    [ "$1" = 3050 ] && check "backed up by the engine, restored here" "$D/procrows-r2" || check "backed up here, restored by the engine" "$D/procrows-r2"
done

[ $fail = 0 ] && echo "OK   procrows: all read as the engine reads them"
exit $fail
