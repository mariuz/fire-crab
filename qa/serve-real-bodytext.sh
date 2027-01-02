#!/bin/bash
# TEXT OUTSIDE ASCII IN A COMPILED BODY, and what such bodies ask of text and
# of errors: literals, arguments, outputs, widths, UPPER and LOWER, CONTAINING,
# LIKE .. ESCAPE, SIMILAR TO and TRIM by a text, in procedures, functions,
# triggers and blocks over UTF8; RDB$ERROR with its five words, over the
# errors a body, a routine it calls and a constraint raise; EXCEPTION in the
# triggers of a table such a body writes, and raised again by a handler, with
# the places the stack names. Scripts
# (bodytext/) run through isql on both servers; then the routines made here
# are run by the engine.
#
# Usage: qa/serve-real-bodytext.sh [port]   (default 4756)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4756}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-bodytext.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/bodytext-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/bodytext-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$here/bodytext/$2.sql"; } > "$D/bodytext-$3.sql"
    timeout 120 "$ISQL" -q -ch UTF8 -i "$D/bodytext-$3.sql" 2>&1 | grep -v '^$' |
        sed "s/  */ /g; s/ $//; s/bodytext-$3\.sql/F/" > "$D/bodytext-$3.out"
}
for s in "$here"/bodytext/*.sql; do
    s=$(basename "$s" .sql)
    script 3050 "$s" "$s-e"; script "$PORT" "$s" "$s-f"
    n=$(wc -l < "$D/bodytext-$s-e.out")
    if [ "$n" -lt 20 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff "$D/bodytext-$s-e.out" "$D/bodytext-$s-f.out" > "$D/bodytext-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/bodytext-d" | cut -c1-200; fail=1; fi
done

# the routines made here, run by the engine
A=(-user "$U" -password "$P" -ch UTF8)
cat > "$D/bodytext-r.sql" <<'Q'
SET LIST ON;
SELECT * FROM READS('z'); SELECT * FROM CALLER; SELECT PREMIER(V) FROM T ORDER BY ID; SELECT * FROM LOGT ORDER BY ID;
Q
rows() { "$ISQL" -q "${A[@]}" -i "$D/bodytext-r.sql" "127.0.0.1/$1:$2" 2>&1 | grep -v '^$'; }
cp "$D/bodytext-plain-f.fdb" "$D/bodytext-copy.fdb"; chmod 666 "$D/bodytext-copy.fdb"
rows "$PORT" "$D/bodytext-plain-f.fdb" > "$D/bodytext-r1"
v=$("$GFIX" -v -full -user "$U" -password "$P" "127.0.0.1/3050:$D/bodytext-copy.fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix finds nothing"; else echo "DIFF gfix"; echo "$v" | head -5; fail=1; fi
rows 3050 "$D/bodytext-copy.fdb" > "$D/bodytext-r2"
if [ "$(wc -l < "$D/bodytext-r1")" -gt 60 ] && cmp -s "$D/bodytext-r1" "$D/bodytext-r2"; then echo "OK   the engine runs what was made here"
else echo "DIFF the engine runs what was made here"; diff "$D/bodytext-r1" "$D/bodytext-r2" | head -10; fail=1; fi

[ $fail = 0 ] && echo "OK   bodytext: a body's text as the engine's"
exit $fail
