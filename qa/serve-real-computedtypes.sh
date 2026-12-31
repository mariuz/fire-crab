#!/bin/bash
# A COMPUTED COLUMN IS OF ITS OWN TYPE: `C1 INTEGER COMPUTED BY (1.2)` is 1, and
# `|| ''` over it is '1' (FieldNode::pass1 casts the expression to the field,
# CORE-5097) - in a query, a condition, a derived table, a block and a write.
# Every statement of qa/computedtypes.py on the engine and on this server. What is
# not served is refused and counted, and so is what is known to differ: both
# counts can only fall.
#
#   qa/serve-real-computedtypes.sh [port]
set -u
PORT="${1:-4771}"; REAL="${FC_REAL_PORT:-3050}"
here=$(cd "$(dirname "$0")" && pwd)
FCWIRE="${FCWIRE:-$here/../target/release/fcwire}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
REFUSED=1133; DIFFERENT=426
FCPY="${FCPY:-python3}"
"$FCPY" -c 'import firebird.driver' 2>/dev/null || { echo "SKIP: no firebird-driver"; exit 0; }
W=$(mktemp -d); fail=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "$W/log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$W"; rm -f /tmp/fbhandson/computedtypes-"$PORT".fdb /tmp/fbhandson/computedtypes-"$REAL".fdb' EXIT
sleep 1; kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
"$FCPY" "$here/computedtypes.py" "$REAL" > "$W/a" 2>&1; "$FCPY" "$here/computedtypes.py" "$PORT" > "$W/b" 2>&1
n=$(wc -l < "$W/a"); m=$(wc -l < "$W/b")
[ "$n" -ge 2000 ] && [ "$n" = "$m" ] && echo "OK   answers [$n]" || { echo "DIFF answers: engine $n, here $m"; tail -3 "$W/a" "$W/b"; fail=1; }
paste -d $'\x01' "$W/a" "$W/b" | awk -F $'\x01' '$1 != $2' > "$W/d"
r=$(grep -c -E "E(42|0A)[0-9A-Z]*'?$" "$W/d"); d=$(($(wc -l < "$W/d") - r))
[ "$r" -le $REFUSED ] && echo "OK   refused: $r" || { echo "DIFF $r refused, at most $REFUSED expected"; fail=1; }
if [ "$d" -le $DIFFERENT ]; then echo "OK   known to differ: $d"
else echo "DIFF $d differ, at most $DIFFERENT expected"; grep -v -E "E(42|0A)[0-9A-Z]*'?$" "$W/d" | tr '\001' '#' | head -20; fail=1; fi
[ $fail = 0 ] && echo "computedtypes: ok" || echo "computedtypes: FAILED"
exit $fail
