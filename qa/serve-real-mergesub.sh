#!/bin/bash
# SUBQUERIES IN THE BRANCHES OF A MERGE (mergesub.py). Compiled into the
# statement's one pass, where each branch ran again for every row: the BLR of
# 225 stored shapes against the engine's; what a subquery sees of the rows the
# MERGE has written (nothing: every table is as the MERGE found it, also those
# its triggers write); and a `?` inside such a subquery, inside one of a join's
# WHERE, and in the branches of a UNION. What is not served is "refused" -
# allowed, and counted, so that it can only become less.
#
# Usage: qa/serve-real-mergesub.sh [port]   (default 4753)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4753}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
REFUSED=12
if [ -z "${FCPY:-}" ]; then echo "SKIP mergesub: no FCPY"; exit 0; fi
here=$(cd "$(dirname "$0")" && pwd)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-mergesub.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/mergesub-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/mergesub.py" 3050 "$D/mergesub-e.fdb" > "$D/mergesub-a" 2>&1 &
"$FCPY" "$here/mergesub.py" "$PORT" "$D/mergesub-f.fdb" > "$D/mergesub-b" 2>&1
wait $!
n=$(wc -l < "$D/mergesub-a")
if [ "$n" -lt 480 ] || [ "$n" != "$(wc -l < "$D/mergesub-b")" ]; then
    echo "FAIL $n answers from the engine, $(wc -l < "$D/mergesub-b") here"; fail=1
    tail -2 "$D/mergesub-a"; tail -2 "$D/mergesub-b"
else
    for k in B V P; do
        paste -d $'\x01' "$D/mergesub-a" "$D/mergesub-b" | grep -a "^$k " > "$D/mergesub-k"
        awk -F $'\x01' '$1 != $2 && $2 !~ / refused/ { print "     engine: " $1; print "     here:   " $2 }' "$D/mergesub-k" > "$D/mergesub-d"
        if [ -s "$D/mergesub-d" ]; then echo "DIFF $k lines"; head -20 "$D/mergesub-d" | cut -c1-260; fail=1
        else echo "OK   $k lines [$(wc -l < "$D/mergesub-k")]"; fi
    done
    r=$(paste -d $'\x01' "$D/mergesub-a" "$D/mergesub-b" | awk -F $'\x01' '$1 != $2 && $2 ~ / refused/' | wc -l)
    if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r answers refused, at most $REFUSED expected"; fail=1
    else echo "OK   refused: $r of $n"; fi
fi

[ $fail = 0 ] && echo "OK   mergesub: all served as the engine"
exit $fail
