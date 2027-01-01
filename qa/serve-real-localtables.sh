#!/bin/bash
# TABLES DECLARED IN A ROUTINE (`DECLARE [LOCAL] TEMPORARY TABLE`, new in
# Firebird 6): their indices, NOT NULLs and conversions, their rows in every
# statement a body has, in procedures, functions, packages, triggers of tables
# and of transactions, blocks and nested routines, under recursion and in
# autonomous transactions; what CREATE puts in RDB$DEPENDENCIES. Scripts
# (localtables/) run through isql on both servers; then the database made here
# is read by the engine.
#
# Usage: qa/serve-real-localtables.sh [port]   (default 4793)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4793}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-localtables.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/localtables-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/localtables-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/localtables/$2.sql"; } > "$D/localtables-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/localtables-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/localtables-$3\.sql/F/" > "$D/localtables-$3.out"
}
for s in "$here"/localtables/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/localtables-$s-e.out")
    if [ "$n" -lt 20 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/localtables-$s-e.out" "$D/localtables-$s-f.out" > "$D/localtables-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/localtables-d" | cut -c1-200; fail=1; fi
done

# the routines and triggers made here, run by the engine
A=(-user "$U" -password "$P")
cat > "$D/localtables-r.sql" <<'Q'
select * from f1; select * from f2; select * from f5; select * from f6; select * from f7(2);
select g1(id) from src where id = 3; select * from pk.p1; select * from h1; select * from h2; select * from tr;
insert into tr (id) values (77); select * from tr;
Q
rows() { "$ISQL" -q "${A[@]}" -i "$D/localtables-r.sql" "127.0.0.1/$1:$2" 2>&1 | grep -v '^$'; }
cp "$D/localtables-routines-f.fdb" "$D/localtables-copy.fdb"; chmod 666 "$D/localtables-copy.fdb"
rows "$PORT" "$D/localtables-routines-f.fdb" > "$D/localtables-r1"
v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/localtables-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
rows 3050 "$D/localtables-copy.fdb" > "$D/localtables-r2"
if [ "$(grep -c '^ *[0-9]' "$D/localtables-r1")" -gt 25 ] && cmp -s "$D/localtables-r1" "$D/localtables-r2"; then echo "OK   the engine runs what was made here"
else echo "DIFF the engine runs what was made here"; diff "$D/localtables-r1" "$D/localtables-r2" | head -10; fail=1; fi

[ $fail = 0 ] && echo "OK   localtables: declared as the engine declares them"
exit $fail
