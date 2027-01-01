#!/bin/bash
# TOTALS OF EXPRESSIONS over one table, which is walked a row at a time
# (joins.rs, [Exec::table_walk]): aggregates of calculated values with and
# without GROUP BY, under conditions that are calculated too, in views, in
# subqueries and in stored bodies that wrote to the table, over an empty table,
# over rows of an older format, and the errors. The script (aggwalk/) runs
# through isql on both servers.
#
# Usage: qa/serve-real-aggwalk.sh [port]   (default 4783)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4783}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-aggwalk.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/aggwalk-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/aggwalk-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/aggwalk/$2.sql"; } > "$D/aggwalk-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/aggwalk-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/aggwalk-$3\.sql/F/" > "$D/aggwalk-$3.out"
}
for s in "$here"/aggwalk/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/aggwalk-$s-e.out")
    if [ "$n" -lt 20 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/aggwalk-$s-e.out" "$D/aggwalk-$s-f.out" > "$D/aggwalk-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/aggwalk-d" | cut -c1-200; fail=1; fi
done

[ $fail = 0 ] && echo "OK   aggwalk: summed as the engine sums them"
exit $fail
