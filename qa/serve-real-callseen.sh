#!/bin/bash
# A STORED FUNCTION SEES WHAT ITS CALLER WROTE (callseen.py). A function that
# reads tables, called from a block, a procedure or a MERGE that has written
# them (v0.5.94 answered from before the statement), in conditions asked row
# by row, in loops, recursive; and which calls of a DETERMINISTIC function keep
# the first answer. What is not served is "refused" - allowed, and counted, so
# that it can only become less.
#
# Usage: qa/serve-real-callseen.sh [port]   (default 4753)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4753}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
REFUSED=92
if [ -z "${FCPY:-}" ]; then echo "SKIP callseen: no FCPY"; exit 0; fi
here=$(cd "$(dirname "$0")" && pwd)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-callseen.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/callseen-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/callseen.py" 3050 "$D/callseen-e.fdb" > "$D/callseen-a" 2>&1 &
"$FCPY" "$here/callseen.py" "$PORT" "$D/callseen-f.fdb" > "$D/callseen-b" 2>&1
wait $!
n=$(wc -l < "$D/callseen-a")
if [ "$n" -lt 360 ] || [ "$n" != "$(wc -l < "$D/callseen-b")" ]; then
    echo "FAIL $n answers from the engine, $(wc -l < "$D/callseen-b") here"; fail=1
    tail -2 "$D/callseen-a"; tail -2 "$D/callseen-b"
else
    for k in F D W; do
        paste -d $'\x01' "$D/callseen-a" "$D/callseen-b" | grep -a "^$k " > "$D/callseen-k"
        awk -F $'\x01' '$1 != $2 && $2 !~ / refused/ { print "     engine: " $1; print "     here:   " $2 }' "$D/callseen-k" > "$D/callseen-d"
        if [ -s "$D/callseen-d" ]; then echo "DIFF $k lines"; head -20 "$D/callseen-d" | cut -c1-260; fail=1
        else echo "OK   $k lines [$(wc -l < "$D/callseen-k")]"; fi
    done
    r=$(paste -d $'\x01' "$D/callseen-a" "$D/callseen-b" | awk -F $'\x01' '$1 != $2 && $2 ~ / refused/' | wc -l)
    if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r answers refused, at most $REFUSED expected"; fail=1
    else echo "OK   refused: $r of $n"; fi
fi

[ $fail = 0 ] && echo "OK   callseen: all served as the engine"
exit $fail
