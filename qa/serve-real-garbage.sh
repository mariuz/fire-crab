#!/bin/bash
# OLD VERSIONS GO WHEN THEIR TRANSACTION ENDS (garbage.py). An UPDATE or a
# DELETE rolled back takes its versions off the pages, a committed one those
# no living snapshot reads: the file does not grow with the number of
# transactions. A snapshot open beside it keeps the rows it began with, beside
# `gfix -sweep` too (which took them away). And an EXISTS over one key reads
# the inner table once: the same rows as the engine, with triggers that change
# that table while the statement runs.
#
# Then readers and writers at once: no snapshot may see its rows change, an
# index must find what the table holds, and the engine's gfix must find the
# file in order.
#
# Usage: qa/serve-real-garbage.sh [port]   (default 4757)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4757}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
[ -n "${FCPY:-}" ] || { echo "SKIP garbage: no FCPY"; exit 0; }
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-garbage.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/garbage-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
"$FCPY" "$here/garbage.py" 3050 "$D/garbage-e.fdb" > "$D/garbage-a" 2>&1 &
"$FCPY" "$here/garbage.py" "$PORT" "$D/garbage-f.fdb" > "$D/garbage-b" 2>&1
wait $!
for k in E G S; do
    grep -a "^$k " "$D/garbage-a" > "$D/garbage-ka"; grep -a "^$k " "$D/garbage-b" > "$D/garbage-kb"
    n=$(wc -l < "$D/garbage-ka")
    case $k in E) want=149 ;; G) want=3 ;; S) want=5 ;; esac
    if [ "$n" -lt $want ]; then echo "FAIL $k lines: $n from the engine, $want expected"; tail -2 "$D/garbage-a"; fail=1
    elif cmp -s "$D/garbage-ka" "$D/garbage-kb"; then echo "OK   $k lines [$n]"
    else echo "DIFF $k lines"; diff "$D/garbage-ka" "$D/garbage-kb" | head -20 | cut -c1-260; tail -2 "$D/garbage-b"; fail=1; fi
done
"$FCPY" "$here/garbage.py" "$PORT" "$D/garbage-s.fdb" 15 > "$D/garbage-c" 2>&1
if grep -q "^bad 0 reads [1-9]" "$D/garbage-c"; then echo "OK   readers beside writers: $(cat "$D/garbage-c")"
else echo "FAIL readers beside writers"; head -8 "$D/garbage-c" | cut -c1-260; fail=1; fi
kill $srv; wait $srv 2>/dev/null
for f in f s; do
    chmod 666 "$D/garbage-$f.fdb"
    v=$("${GFIX:-gfix}" -v -full -user "$U" -password "$P" "127.0.0.1/3050:$D/garbage-$f.fdb" 2>&1)
    if [ -z "$v" ]; then echo "OK   the engine's gfix finds garbage-$f in order"
    else echo "FAIL gfix over garbage-$f: $v" | head -8; fail=1; fi
done
[ $fail = 0 ] && echo "OK   garbage: gone as on the engine"
exit $fail
