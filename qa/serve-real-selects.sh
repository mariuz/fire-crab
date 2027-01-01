#!/bin/bash
# SELECTS OF EVERY SHAPE IN VIEWS AND BODIES: unions whose branches join, group
# or number rows, recursive queries of any layout, derived tables in derived
# tables, windows over them, conditions and wide or hex or q'..' literals as
# columns, INTO NEW.<column>. Scripts (selects/) run through isql on both
# servers, which print rows and BLR; then the engine runs what was made here.
#
# Usage: qa/serve-real-selects.sh [port]   (default 4788)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4788}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-selects.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/selects-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/selects-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/selects/$2.sql"; } > "$D/selects-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/selects-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/ [0-9a-f]*:[0-9a-f]*$//; s/selects-$3\.sql/F/" > "$D/selects-$3.out"
}
for s in "$here"/selects/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/selects-$s-e.out")
    if [ "$n" -lt 25 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/selects-$s-e.out" "$D/selects-$s-f.out" > "$D/selects-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/selects-d" | cut -c1-200; fail=1; fi
done

# what was stored here, checked and run by the engine
A=(-user "$U" -password "$P")
ran=0
for s in recursion recursion-shapes union-rows windows-bodies; do
    cp "$D/selects-$s-f.fdb" "$D/selects-copy.fdb"; chmod 666 "$D/selects-copy.fdb"
    v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/selects-copy.fdb" 2>&1)
    [ -z "$v" ] || { echo "DIFF gfix $s"; echo "$v" | head -5; fail=1; }
    case $s in
        recursion) q='select * from r1 order by 1; select * from r2 order by 1; select * from r3 order by 1; select * from q1 order by 1; select * from q2 order by 1; select * from q4 order by 1; select * from q5 order by 1;';;
        recursion-shapes) q='select * from r1 order by 1; select * from r4; select * from r6 order by 1; select * from r8 order by 1; select * from r9 order by 2; select * from s2 order by 1;';;
        union-rows) q='select * from w3 order by 1, 2; select * from w5 order by 1; select * from p2;';;
        *) q='select * from q1; select * from q3; select * from q5; select * from q7;';;
    esac
    echo "$q" > "$D/selects-r.sql"
    "$ISQL" -q "${A[@]}" -i "$D/selects-r.sql" "127.0.0.1/$PORT:$D/selects-$s-f.fdb" 2>&1 | grep -v '^$' > "$D/selects-r1"
    "$ISQL" -q "${A[@]}" -i "$D/selects-r.sql" "127.0.0.1/3050:$D/selects-copy.fdb" 2>&1 | grep -v '^$' > "$D/selects-r2"
    if [ "$(wc -l < "$D/selects-r1")" -ge 9 ] && cmp -s "$D/selects-r1" "$D/selects-r2"; then ran=$((ran + 1))
    else echo "DIFF the engine runs $s"; diff "$D/selects-r1" "$D/selects-r2" | head -10; fail=1; fi
done
[ $ran = 4 ] && echo "OK   the engine runs what was made here"

[ $fail = 0 ] && echo "OK   selects: compiled and run as the engine does"
exit $fail
