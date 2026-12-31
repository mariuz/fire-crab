#!/bin/bash
# QUOTED NAMES OF ANY CHARACTERS (namesql.py): dots, commas, brackets,
# colons, quotes, question marks, comment marks and keywords in the names of
# tables, columns, constraints, domains, indexes, views, triggers, procedures,
# functions, packages, roles, sequences, exceptions, variables, cursors, CTEs
# and derived tables; what the catalog holds of them and what an error says.
# One answer is refused: a cursor so named, read in a trigger that this
# server interprets.
#
# Usage: qa/serve-real-namesql.sh [port]   (default 4763)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4763}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
REFUSED=1
if [ -z "${FCPY:-}" ]; then echo "SKIP namesql: no FCPY"; exit 0; fi
here=$(cd "$(dirname "$0")" && pwd)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-namesql.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/namesql-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/namesql.py" 3052 "$D/namesql-e.fdb" > "$D/namesql-a" 2>&1 &
"$FCPY" "$here/namesql.py" "$PORT" "$D/namesql-f.fdb" > "$D/namesql-b" 2>&1
wait $!
n=$(wc -l < "$D/namesql-a")
if [ "$n" -lt 1300 ] || [ "$n" != "$(wc -l < "$D/namesql-b")" ]; then
    echo "FAIL $n answers from the engine, $(wc -l < "$D/namesql-b") here"; fail=1
    tail -2 "$D/namesql-a"; tail -2 "$D/namesql-b"
else
    for k in S C P; do
        paste -d $'\x01' "$D/namesql-a" "$D/namesql-b" | grep -a "^$k " > "$D/namesql-k"
        awk -F $'\x01' '$1 != $2 && $2 !~ / refused/ { print "     engine: " $1; print "     here:   " $2 }' "$D/namesql-k" > "$D/namesql-d"
        if [ -s "$D/namesql-d" ]; then echo "DIFF $k lines"; head -20 "$D/namesql-d" | cut -c1-260; fail=1
        else echo "OK   $k lines [$(wc -l < "$D/namesql-k")]"; fi
    done
    r=$(paste -d $'\x01' "$D/namesql-a" "$D/namesql-b" | awk -F $'\x01' '$1 != $2 && $2 ~ / refused/' | wc -l)
    if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r answers refused, at most $REFUSED expected"; fail=1
    else echo "OK   refused: $r of $n"; fi
fi

[ $fail = 0 ] && echo "OK   namesql: all served as the engine"
exit $fail
