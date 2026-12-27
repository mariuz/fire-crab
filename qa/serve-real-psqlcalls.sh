#!/bin/bash
# STORED FUNCTIONS CALLED ALL OVER A ROUTINE'S BODY, and the shapes a real
# workload's routines are written in (FirebirdSQL's OLTP-EMUL): a call in an IF,
# in an UPDATE's SET and WHERE, among an INSERT's values, as an EXECUTE
# PROCEDURE's argument, inside EXECUTE STATEMENT's text; a BOOLEAN one as a
# condition by itself; a condition returned or assigned; `SET T.COL = ..`;
# RDB$DB_KEY; a cursor loop over a join; FIRST / ROWS over a join and in a
# subselect; an exception whose message is a subselect; a view that calls.
#
#   qa/psqlcalls/stored.sql    the routines and views; stored-q.sql reads back
#                              their BLR, which must be the engine's bytes
#   qa/psqlcalls/run.sql       bodies made, run, and the tables they wrote
#                              read, one after another
#
#   qa/serve-real-psqlcalls.sh [port]
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
FCWIRE="${FCWIRE:-$HERE/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4946}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T="$(mktemp -d)"
mkdir -p "$D"
fail=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$T/log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-psqlcalls-*' EXIT
i=0; while [ $i -lt 20 ]; do
    command -v nc >/dev/null 2>&1 && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT in use?"; exit 1; }
make_db() { rm -f "$1"; printf "CREATE DATABASE '%s' USER '%s' PASSWORD '%s' PAGE_SIZE 8192;\n" "$1" "$U" "$P" | "$ISQL" -q -b >/dev/null 2>&1 || return 1
    chmod 666 "$1"; }
run() { # port, database, script (echoed, blank runs and trailing blanks gone)
    (cd "$HERE/psqlcalls" && "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$2" -i "$3" 2>&1) | sed 's/  */ /g; s/ *$//' | grep -v '^$'; }
same() { # what, got, want: OK a statement, the first difference otherwise
    if [ ! -s "$3" ]; then echo "DIFF $1: the engine answered nothing"; fail=1
    elif cmp -s "$2" "$3"; then echo "OK   $1 ($(wc -l < "$3") lines)"
    else echo "DIFF $1"; diff "$2" "$3" | head -12 | sed 's/^/     /'; fail=1; fi; }
A="$D/fc-psqlcalls-crab.fdb"; B="$D/fc-psqlcalls-engine.fdb"
fresh() { make_db "$A" && make_db "$B" || { echo "FAIL scratch"; exit 1; }; }
fresh
run "$PORT" "$A" stored.sql >"$T/sf"; run "$REAL" "$B" stored.sql >"$T/se"
if [ -s "$T/se" ]; then echo "FAIL the engine refuses the fixture"; head -5 "$T/se"; exit 1; fi
if [ -s "$T/sf" ]; then echo "DIFF refused here:"; grep -A6 'Statement failed' "$T/sf" | head -20 | sed 's/^/     /'; fail=1; else echo "OK   every routine and view is taken"; fi
run "$REAL" "$B" stored-q.sql >"$T/ee"
run "$PORT" "$A" stored-q.sql >"$T/ff"; same "stored: the engine's BLR" "$T/ff" "$T/ee"
run "$REAL" "$A" stored-q.sql >"$T/ef"; same "stored: read by the engine over fire-crab's file" "$T/ef" "$T/ee"
fresh
run "$PORT" "$A" run.sql >"$T/ff"; run "$REAL" "$B" run.sql >"$T/ee"
n=0; bad=0
split() { awk -v d="$2" '/^ ?case [0-9]+$/{k=$2} k{print > (d "/" k)}' "$1"; }
mkdir -p "$T/e" "$T/f"; split "$T/ee" "$T/e"; split "$T/ff" "$T/f"
for f in "$T"/e/*; do
    k=$(basename "$f"); n=$((n + 1)); [ -f "$T/f/$k" ] || : >"$T/f/$k"
    if ! cmp -s "$f" "$T/f/$k"; then bad=$((bad + 1)); same "case $k: $(sed -n "s/.*create procedure Z$k returns (X integer, Y varchar(40)) as \(.*\)^ set term.*/\1/p" "$HERE/psqlcalls/run.sql")" "$T/f/$k" "$f"; fi
done
if [ $n -lt 30 ]; then echo "DIFF only $n bodies ran on the engine"; fail=1
elif [ $bad -eq 0 ]; then echo "OK   $n bodies: what each answers and what it leaves in the tables"; fi
v=$("$GFIX" -v -full -user "$U" -pas "$P" "127.0.0.1/$REAL:$A" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $v"; fail=1; fi
[ $fail -eq 0 ] && echo "function calls in bodies: as the engine" || echo "function calls in bodies: DIFFERENCES"
exit $fail
