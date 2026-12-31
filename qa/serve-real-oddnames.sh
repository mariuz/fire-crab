#!/bin/bash
# TABLES WITH ODD NAMES (oddnames.py): 101 quoted names, 90 of them drawn at
# random (always the same ones) from the printable characters, brackets,
# commas, dots, colons and question marks among them. Upstream's gh_8203 draws
# five such names a run, and failed on the runs that drew an open bracket
# without its close.
#
# Usage: qa/serve-real-oddnames.sh [port]   (default 4753)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4753}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
REFUSED=0
if [ -z "${FCPY:-}" ]; then echo "SKIP oddnames: no FCPY"; exit 0; fi
here=$(cd "$(dirname "$0")" && pwd)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-oddnames.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/oddnames-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/oddnames.py" 3050 "$D/oddnames-e.fdb" > "$D/oddnames-a" 2>&1 &
"$FCPY" "$here/oddnames.py" "$PORT" "$D/oddnames-f.fdb" > "$D/oddnames-b" 2>&1
wait $!
n=$(wc -l < "$D/oddnames-a")
if [ "$n" -lt 600 ] || [ "$n" != "$(wc -l < "$D/oddnames-b")" ]; then
    echo "FAIL $n answers from the engine, $(wc -l < "$D/oddnames-b") here"; fail=1
    tail -2 "$D/oddnames-a"; tail -2 "$D/oddnames-b"
else
    for k in N; do
        paste -d $'\x01' "$D/oddnames-a" "$D/oddnames-b" | grep -a "^$k " > "$D/oddnames-k"
        awk -F $'\x01' '$1 != $2 && $2 !~ / refused/ { print "     engine: " $1; print "     here:   " $2 }' "$D/oddnames-k" > "$D/oddnames-d"
        if [ -s "$D/oddnames-d" ]; then echo "DIFF $k lines"; head -20 "$D/oddnames-d" | cut -c1-260; fail=1
        else echo "OK   $k lines [$(wc -l < "$D/oddnames-k")]"; fi
    done
    r=$(paste -d $'\x01' "$D/oddnames-a" "$D/oddnames-b" | awk -F $'\x01' '$1 != $2 && $2 ~ / refused/' | wc -l)
    if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r answers refused, at most $REFUSED expected"; fail=1
    else echo "OK   refused: $r of $n"; fi
fi

[ $fail = 0 ] && echo "OK   oddnames: all served as the engine"
exit $fail
