#!/bin/bash
# A FILE CUT SHORT, OR NOT A DATABASE: the attach and the reads answer the
# engine's error, never fewer rows.
#
#   qa/serve-real-shortfile.sh [port]
set -u
trap '' PIPE
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"; GBAK="${GBAK:-gbak}"
REAL="${FC_REAL_PORT:-3050}"; PORT="${1:-4996}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; W=$(mktemp -d); LOG="/tmp/fc-shortfile-$PORT.log"
fail=0; ran=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 & srv=$!
sleep 1
sql() { timeout -k 2 90 "$ISQL" -q -user "$U" -password "$P" "$@" 2>&1; }
same() { # <name> <engine file> <our file>
    ran=$((ran + 1))
    if cmp -s "$2" "$3" && [ -s "$2" ]; then echo "OK   $1"
    else echo "DIFF $1"; diff "$2" "$3" | head -20; fail=1; fi; }
clean() { # <name> <file>: the engine's own validation
    ran=$((ran + 1)); local out; out=$("$GFIX" -v -full -user "$U" -password "$P" "127.0.0.1/$REAL:$2" 2>&1)
    if [ -z "$out" ]; then echo "OK   $1"; else echo "DIFF $1: $out"; fail=1; fi; }
SRC="$D/fc-shortfile-src-$PORT.fdb"; F="$D/fc-shortfile-t-$PORT.fdb"; rm -f "$SRC" "$F"
echo "create database '127.0.0.1/$REAL:$SRC' page_size 16384;" | sql; chmod 666 "$SRC" 2>/dev/null
for n in 0 1 16 1024 4096 16383 16384 32767 32768 65535 65536; do for k in start random; do
    rm -f "$F"
    if [ $k = start ]; then head -c $n "$SRC" > "$F"; else head -c $n <(base64 -w0 /dev/urandom 2>/dev/null) > "$F"; fi
    chmod 666 "$F" 2>/dev/null
    for p in "$REAL" "$PORT"; do echo 'select 1 from rdb$database;' | sql "127.0.0.1/$p:$F" | grep -vE '^$|^Use CONN' > "$W/$p"; done
    same "$n bytes ($k): $(sed -n 2p "$W/$REAL" | cut -c1-60)" "$W/$REAL" "$W/$PORT"
done; done
# cut at a user table's pages: an error, never a short answer
rm -f "$SRC"; sql <<E
create database '127.0.0.1/$REAL:$SRC' page_size 8192; create table t(id int, s varchar(200)); commit;
set term ^; execute block as declare i int=0; begin while (i<20000) do begin insert into t values(:i, lpad('',200,uuid_to_char(gen_uuid()))); i=i+1; end end^ set term ;^ commit;
E
size=$(stat -c %s "$SRC"); head -c $((size / 8192 * 3 / 4 * 8192)) "$SRC" > "$F"; chmod 666 "$F" 2>/dev/null
for p in "$REAL" "$PORT"; do echo "set heading off; select 'counted', count(*) from t;" | sql "127.0.0.1/$p:$F" | grep -E 'counted|SQLSTATE|I/O|size is less' | sed 's/ *$//' > "$W/$p"; done
same "three quarters of a table: $(head -1 "$W/$REAL")" "$W/$REAL" "$W/$PORT"

ran=$((ran + 1))
if kill -0 $srv 2>/dev/null && ! grep -aq 'panicked at' "$LOG"; then echo "OK   the server is still running, with no panic"
else echo "DIFF the server died or panicked: $LOG"; fail=1; fi
kill $srv 2>/dev/null; rm -rf "$W"; rm -f "$D"/fc-shortfile-*-$PORT*.f??
echo "ran $ran checks"
if [ "$ran" -lt 24 ]; then echo "FAIL only $ran checks ran (floor 24)"; fail=1; fi
exit $fail
