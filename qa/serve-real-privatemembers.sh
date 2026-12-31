#!/bin/bash
# PRIVATE MEMBERS OF A PACKAGE, those of its body alone: declared in it before
# they are written or not, called by the members beside them and by nobody else,
# with defaults of their own, in the catalog, gone with the body. And what a
# body is refused for: a member missing or twice, another signature than
# declared, a routine that is not there or not yet. Scripts (privatemembers/)
# run through isql on both servers; then the database made here is read by the
# engine.
#
# Usage: qa/serve-real-privatemembers.sh [port]   (default 4781)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4781}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-privatemembers.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/privatemembers-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/privatemembers-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/privatemembers/$2.sql"; } > "$D/privatemembers-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/privatemembers-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/privatemembers-$3\.sql/F/" > "$D/privatemembers-$3.out"
}
for s in "$here"/privatemembers/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/privatemembers-$s-e.out")
    if [ "$n" -lt 20 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/privatemembers-$s-e.out" "$D/privatemembers-$s-f.out" > "$D/privatemembers-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/privatemembers-d" | cut -c1-200; fail=1; fi
done

# the routines and triggers made here, run by the engine
A=(-user "$U" -password "$P")
cat > "$D/privatemembers-r.sql" <<'Q'
select p1.f(9) from rdb$database; select * from p1.p(9); select p2.f(9) from rdb$database; select * from p2.p(9);
select p4.f() from rdb$database; select p1.h(9) from rdb$database; execute procedure p1.q(9);
Q
rows() { "$ISQL" -q "${A[@]}" -i "$D/privatemembers-r.sql" "127.0.0.1/$1:$2" 2>&1 | grep -v '^$'; }
rows "$PORT" "$D/privatemembers-members-f.fdb" > "$D/privatemembers-r1"
cp "$D/privatemembers-members-f.fdb" "$D/privatemembers-copy.fdb"; chmod 666 "$D/privatemembers-copy.fdb"
v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/privatemembers-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
rows 3050 "$D/privatemembers-copy.fdb" > "$D/privatemembers-r2"
if [ "$(grep -c 'is private to package' "$D/privatemembers-r1")" = 2 ] && cmp -s "$D/privatemembers-r1" "$D/privatemembers-r2"; then echo "OK   the engine runs what was made here"
else echo "DIFF the engine runs what was made here"; diff "$D/privatemembers-r1" "$D/privatemembers-r2" | head -10; fail=1; fi

[ $fail = 0 ] && echo "OK   privatemembers: seen by their package alone"
exit $fail
