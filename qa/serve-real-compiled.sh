#!/bin/bash
# WHAT THE COMPILER DESCRIBES AND RUNS: selects whose columns only the compiler
# types (SQLDA beside rows), and computed columns of any expression - subqueries,
# procedures, stored functions, sequences - created, altered, read and written.
# Scripts (compiled/) run through isql on both servers; then the engine reads
# what was made here.
#
# Usage: qa/serve-real-compiled.sh [port]   (default 4789)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4789}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-compiled.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/compiled-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/compiled-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/compiled/$2.sql"; } > "$D/compiled-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/compiled-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/ [0-9a-f]*:[0-9a-f]*$//; s/compiled-$3\.sql/F/" > "$D/compiled-$3.out"
}
for s in "$here"/compiled/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/compiled-$s-e.out")
    if [ "$n" -lt 8 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/compiled-$s-e.out" "$D/compiled-$s-f.out" > "$D/compiled-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/compiled-d" | cut -c1-200; fail=1; fi
done

# what was stored here, checked and read by the engine
A=(-user "$U" -password "$P")
ran=0
for s in computed-columns computed-writes computed-alter views; do
    cp "$D/compiled-$s-f.fdb" "$D/compiled-copy.fdb"; chmod 666 "$D/compiled-copy.fdb"
    v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/compiled-copy.fdb" 2>&1)
    [ -z "$v" ] || { echo "DIFF gfix $s"; echo "$v" | head -5; fail=1; }
    case $s in
        computed-columns) q='select * from c3; select * from c7; select * from c8; select * from d1; select * from d3; select * from d6;';;
        computed-writes) q='select * from t; select * from vt; select * from c8; select * from w;';;
        computed-alter) q='select * from c9; select f.rdb$field_length, f.rdb$character_set_id from rdb$fields f where f.rdb$computed_source is not null order by 1;';;
        *) q='select * from v2; select * from v3; select * from v4; select * from v7; select * from v16; select * from v18;';;
    esac
    echo "$q" > "$D/compiled-r.sql"
    "$ISQL" -q "${A[@]}" -i "$D/compiled-r.sql" "127.0.0.1/$PORT:$D/compiled-$s-f.fdb" 2>&1 | grep -v '^$' > "$D/compiled-r1"
    "$ISQL" -q "${A[@]}" -i "$D/compiled-r.sql" "127.0.0.1/3050:$D/compiled-copy.fdb" 2>&1 | grep -v '^$' > "$D/compiled-r2"
    if [ "$(wc -l < "$D/compiled-r1")" -ge 6 ] && cmp -s "$D/compiled-r1" "$D/compiled-r2"; then ran=$((ran + 1))
    else echo "DIFF the engine reads $s"; diff "$D/compiled-r1" "$D/compiled-r2" | head -10; fail=1; fi
done
[ $ran = 4 ] && echo "OK   the engine reads what was made here"

[ $fail = 0 ] && echo "OK   compiled: described, computed and written as the engine does"
exit $fail
