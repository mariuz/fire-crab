#!/bin/bash
# ARGUMENTS BY NAME AND DEFAULT: P(C => 1, A => 2), F(1, DEFAULT) in
# statements, in routines, triggers, packages and views, with the engine's
# errors, the BLR and the dependencies of what is stored. Scripts (argnames/)
# run through isql on both servers; then the engine runs what was made here.
#
# Usage: qa/serve-real-argnames.sh [port]   (default 4786)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4786}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-argnames.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/argnames-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/argnames-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/argnames/$2.sql"; } > "$D/argnames-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/argnames-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/^\(RDB.[A-Z_]*BLR\) [0-9a-f]*:[0-9a-f]*$/\1/; s/argnames-$3\.sql/F/" > "$D/argnames-$3.out"
}
for s in "$here"/argnames/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/argnames-$s-e.out")
    if [ "$n" -lt 30 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/argnames-$s-e.out" "$D/argnames-$s-f.out" > "$D/argnames-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/argnames-d" | cut -c1-200; fail=1; fi
done


# the routines and views made here, run by the engine
A=(-user "$U" -password "$P")
echo 'select * from w3; select * from w6; select * from x2; select rr(b => 4, a => 3) from rdb$database; select * from pk.q(b => 7);' > "$D/argnames-r.sql"
rows() { "$ISQL" -q "${A[@]}" -i "$D/argnames-r.sql" "127.0.0.1/$1:$2" 2>&1 | grep -v '^$'; }
rows "$PORT" "$D/argnames-stored-f.fdb" > "$D/argnames-r1"
cp "$D/argnames-stored-f.fdb" "$D/argnames-copy.fdb"; chmod 666 "$D/argnames-copy.fdb"
v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/argnames-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
rows 3050 "$D/argnames-copy.fdb" > "$D/argnames-r2"
if [ "$(wc -l < "$D/argnames-r1")" -ge 15 ] && cmp -s "$D/argnames-r1" "$D/argnames-r2"; then echo "OK   the engine runs what was made here"
else echo "DIFF the engine runs what was made here"; diff "$D/argnames-r1" "$D/argnames-r2" | head -10; fail=1; fi

[ $fail = 0 ] && echo "OK   argnames: called as the engine calls them"
exit $fail
