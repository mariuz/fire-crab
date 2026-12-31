#!/bin/bash
# STORED FUNCTIONS THAT READ TABLES, WHEREVER A STATEMENT MAY CALL ONE
# (fncalls.py): in plain UPDATE / DELETE / INSERT .. SELECT / UPDATE OR INSERT,
# compiled and run row by row as the engine runs them, also through a view; the
# same inside an EXECUTE BLOCK; in joins, derived tables, views, unions and
# windows; as a BOOLEAN condition. A value kept from an earlier call with the
# same arguments may hide no change: writes between, triggers, commits of
# another connection. And how many records each statement says it selected.
# What is not served is "refused" - allowed, and counted, so that it can only
# become less.
#
# Usage: qa/serve-real-fncalls.sh [port]   (default 4757)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4757}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
REFUSED=107
if [ -z "${FCPY:-}" ]; then echo "SKIP fncalls: no FCPY"; exit 0; fi
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-fncalls.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/fncalls-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/fncalls.py" 3050 "$D/fncalls-e" > "$D/fncalls-a" 2>&1 &
"$FCPY" "$here/fncalls.py" "$PORT" "$D/fncalls-f" > "$D/fncalls-b" 2>&1
wait $!
n=$(wc -l < "$D/fncalls-a")
if [ "$n" -lt 1040 ] || [ "$n" != "$(wc -l < "$D/fncalls-b")" ]; then
    echo "FAIL $n answers from the engine, $(wc -l < "$D/fncalls-b") here"; fail=1
    tail -2 "$D/fncalls-a"; tail -2 "$D/fncalls-b"
else
    for k in W B X R C K N; do
        paste -d $'\x01' "$D/fncalls-a" "$D/fncalls-b" | grep -a "^$k " > "$D/fncalls-k"
        awk -F $'\x01' '$1 != $2 && $2 !~ / refused/ { print "     engine: " $1; print "     here:   " $2 }' "$D/fncalls-k" > "$D/fncalls-d"
        if [ -s "$D/fncalls-d" ]; then echo "DIFF $k lines"; head -20 "$D/fncalls-d" | cut -c1-260; fail=1
        else echo "OK   $k lines [$(wc -l < "$D/fncalls-k")]"; fi
    done
    r=$(paste -d $'\x01' "$D/fncalls-a" "$D/fncalls-b" | awk -F $'\x01' '$1 != $2 && $2 ~ / refused/' | wc -l)
    if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r answers refused, at most $REFUSED expected"; fail=1
    else echo "OK   refused: $r of $n"; fi
fi

[ $fail = 0 ] && echo "OK   fncalls: all served as the engine"
exit $fail
