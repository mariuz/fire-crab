#!/bin/bash
# PARAMETERS AND VARIABLES OF DOMAINS in functions, procedures, triggers,
# packages and blocks: NOT NULL, CHECK and DEFAULT of the domain, the same of
# one that is altered while a routine names it, and the error with the place of
# every routine it came through. Scripts (domainvars/) run through isql on both
# servers; then the database this server made is read by the engine.
#
# Usage: qa/serve-real-domainvars.sh [port]   (default 4780)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4780}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-domainvars.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/domainvars-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/domainvars-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/domainvars/$2.sql"; } > "$D/domainvars-$3.sql"
    timeout 120 "$ISQL" -q -i "$D/domainvars-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/domainvars-$3\.sql/F/" > "$D/domainvars-$3.out"
}
for s in "$here"/domainvars/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/domainvars-$s-e.out")
    if [ "$n" -lt 40 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/domainvars-$s-e.out" "$D/domainvars-$s-f.out" > "$D/domainvars-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/domainvars-d" | cut -c1-200; fail=1; fi
done

# the routines and triggers made here, run by the engine
A=(-user "$U" -password "$P")
cat > "$D/domainvars-r.sql" <<'Q'
insert into t values(11,10,0); insert into t values(12,-10,1); insert into t values(13,10,2); insert into t values(14,10,3);
select * from t order by id; select pk.f(9) from rdb$database; select pk.f(4) from rdb$database; execute procedure pk.q(-1); rollback;
Q
rows() { "$ISQL" -q "${A[@]}" -i "$D/domainvars-r.sql" "127.0.0.1/$1:$2" 2>&1 | grep -v '^$'; }
rows "$PORT" "$D/domainvars-bodies-f.fdb" > "$D/domainvars-r1"
cp "$D/domainvars-bodies-f.fdb" "$D/domainvars-copy.fdb"; chmod 666 "$D/domainvars-copy.fdb"
v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/domainvars-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
rows 3050 "$D/domainvars-copy.fdb" > "$D/domainvars-r2"
if [ "$(grep -c '^validation error' "$D/domainvars-r1")" = 5 ] && cmp -s "$D/domainvars-r1" "$D/domainvars-r2"; then echo "OK   the engine runs what was made here"
else echo "DIFF the engine runs what was made here"; diff "$D/domainvars-r1" "$D/domainvars-r2" | head -10; fail=1; fi

[ $fail = 0 ] && echo "OK   domainvars: checked as the engine checks them"
exit $fail
