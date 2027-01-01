#!/bin/bash
# PROCEDURES DECLARED IN A ROUTINE, read as rows: joined, sorted, in a
# subquery, in a cursor, with defaults, one from another; their BLR and what
# they add to the routine's dependencies. With them what is found around them
# in the suite's own scripts: CAST to a domain in a body, defaults of every
# literal, comments on the parameters of package members, the errors of package
# headers and bodies, and the events and the context of DDL triggers. Scripts
# (nestedrows/) run through isql on both servers; then the database made here
# is read by the engine.
#
# Usage: qa/serve-real-nestedrows.sh [port]   (default 4782)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4782}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-nestedrows.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/nestedrows-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/nestedrows-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/nestedrows/$2.sql"; } > "$D/nestedrows-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/nestedrows-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/nestedrows-$3\.sql/F/" > "$D/nestedrows-$3.out"
}
for s in "$here"/nestedrows/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/nestedrows-$s-e.out")
    if [ "$n" -lt 20 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/nestedrows-$s-e.out" "$D/nestedrows-$s-f.out" > "$D/nestedrows-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/nestedrows-d" | cut -c1-200; fail=1; fi
done

# the routines and triggers made here, run by the engine
A=(-user "$U" -password "$P")
cat > "$D/nestedrows-r.sql" <<'Q'
select * from q1; select * from q2(4); select * from o1; select * from o2; select * from o3;
Q
rows() { "$ISQL" -q "${A[@]}" -i "$D/nestedrows-r.sql" "127.0.0.1/$1:$2" 2>&1 | grep -v '^$'; }
rows "$PORT" "$D/nestedrows-rows-f.fdb" > "$D/nestedrows-r1"
cp "$D/nestedrows-rows-f.fdb" "$D/nestedrows-copy.fdb"; chmod 666 "$D/nestedrows-copy.fdb"
v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/nestedrows-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
rows 3050 "$D/nestedrows-copy.fdb" > "$D/nestedrows-r2"
if [ "$(grep -c '^ *[0-9]' "$D/nestedrows-r1")" -gt 25 ] && cmp -s "$D/nestedrows-r1" "$D/nestedrows-r2"; then echo "OK   the engine runs what was made here"
else echo "DIFF the engine runs what was made here"; diff "$D/nestedrows-r1" "$D/nestedrows-r2" | head -10; fail=1; fi

[ $fail = 0 ] && echo "OK   nestedrows: read as the engine reads them"
exit $fail
