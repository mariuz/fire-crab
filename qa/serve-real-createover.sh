#!/bin/bash
# CREATE DATABASE WHERE A FILE ALREADY IS (create-over.py): refused, database
# or not - the file stays as it is - unless the client asks to overwrite; and
# neither that nor DROP DATABASE while another attachment is on it.
#
# Usage: qa/serve-real-createover.sh [port]   (default 4744)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4744}"
D="/tmp/fbhandson"; F="$D/createover.fdb"
[ -x "${FCPY:-}" ] || { echo "SKIP createover: no FCPY"; exit 0; }
"$FCWIRE" serve "127.0.0.1:$PORT" SYSDBA masterkey >/tmp/fc-serve-createover.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$F"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
rm -f "$F"; e=$("$FCPY" "$(dirname "$0")/create-over.py" 3050 "$F" 2>&1)
rm -f "$F"; c=$("$FCPY" "$(dirname "$0")/create-over.py" "$PORT" "$F" 2>&1)
n=$(printf '%s\n' "$e" | wc -l)
if [ "$n" -lt 11 ]; then echo "FAIL the engine answered too little"; printf '%s\n' "$e" | head -5; exit 1; fi
if [ "$e" = "$c" ]; then echo "OK   created over a file, and dropped in use [$n lines]"; echo "PASS createover"; exit 0; fi
echo "DIFF created over a file"; diff <(printf '%s\n' "$e") <(printf '%s\n' "$c") | head -20 | sed 's/^/     /'; exit 1
