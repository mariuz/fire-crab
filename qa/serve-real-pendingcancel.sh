#!/bin/bash
# A CANCEL THAT COMES BETWEEN TWO CALLS is dropped: the engine's dispatcher
# passes one on only while a call is in progress ("nothing to cancel"). Every
# order of raise, disable and enable, after an attach and inside a
# transaction; the same driver script against both servers.
# (One that comes during a call which ends without taking it raises in the
# next call: a race by nature, upstream's core_6458 meets it under load.)
#
#   qa/serve-real-pendingcancel.sh [port]
#
# Needs the real engine on 3050 and node-firebird.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4201}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; ENG="$D/pendingcancel-eng-$PORT.fdb"; FC="$D/pendingcancel-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
echo "create database '127.0.0.1/$REAL:$ENG';" | "$ISQL" -q -user "$U" -pas "$P" || { echo "FAIL building the fixture"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-pendingcancel-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$ENG" "$FC"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
js="$(dirname "$0")/pending-cancel.js"
node "$js" "$REAL" "$ENG" >"$T/e" 2>&1 & a=$!
node "$js" "$PORT" "$FC" >"$T/f" 2>&1; wait $a
fail=0; ran=0
grep -q '^no cancel, after the attach: rows 1, rows 1$' "$T/e" || { echo "FAIL the engine's half: $(head -3 "$T/e")"; fail=1; }
while IFS= read -r e <&3; do
    IFS= read -r f <&4 || f=""
    ran=$((ran + 1))
    if [ "$e" = "$f" ]; then echo "OK   $e"; else echo "DIFF"; echo "     engine: $e"; echo "     fc:     $f"; fail=1; fi
done 3<"$T/e" 4<"$T/f"
[ $ran -eq 32 ] || { echo "FAIL $ran of 32 cases"; fail=1; }
echo "ran $ran checks"
exit $fail
