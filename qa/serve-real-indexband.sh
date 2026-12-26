#!/bin/bash
# THE BANDS OF AN INDEX beyond `=` and a plain range: STARTING WITH, a LIKE
# that opens with literal text, IS NULL, an IN list, IS NOT DISTINCT FROM, and
# text ranges - over one-segment and compound, ascending and descending
# indexes of VARCHAR, CHAR, UTF8 and the three ICU collations. A band that is
# too narrow LOSES ROWS, so every answer is compared with the engine's, along
# with the PLAN that says the index was read at all.
#
#   qa/indexband/tables.sql     four tables of the same rows (NULLs, empty and
#                               blank texts, near-miss prefixes), indexed, then
#                               updated, deleted from and inserted into
#   qa/indexband/answers-q.sql  every predicate over every column: PLAN, count,
#                               sum, least and greatest of the ids
#   qa/indexband/explain-q.sql  the explained plans
#
#   qa/serve-real-indexband.sh [port]
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
FCWIRE="${FCWIRE:-$HERE/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4945}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T="$(mktemp -d)"
mkdir -p "$D"
fail=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$T/log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-indexband-*' EXIT
i=0; while [ $i -lt 20 ]; do
    command -v nc >/dev/null 2>&1 && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT in use?"; exit 1; }
make_db() { rm -f "$1"; printf "CREATE DATABASE '%s' USER '%s' PASSWORD '%s' PAGE_SIZE 8192 DEFAULT CHARACTER SET UTF8;\n" "$1" "$U" "$P" | "$ISQL" -q -b >/dev/null 2>&1 || return 1
    chmod 666 "$1"; }
run() { # port, database, script (echoed, blank runs and trailing blanks gone)
    (cd "$HERE/indexband" && "$ISQL" -q -e -ch UTF8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" -i "$3" 2>&1) | sed 's/  */ /g; s/ *$//' | grep -v '^$'; }
same() { # what, got, want: OK a statement, the first difference otherwise
    if [ ! -s "$3" ]; then echo "DIFF $1: the engine answered nothing"; fail=1
    elif cmp -s "$2" "$3"; then echo "OK   $1 ($(wc -l < "$3") lines)"
    else echo "DIFF $1"; diff "$2" "$3" | head -12 | sed 's/^/     /'; fail=1; fi; }
A="$D/fc-indexband-crab.fdb"; B="$D/fc-indexband-engine.fdb"
make_db "$A" && make_db "$B" || { echo "FAIL scratch"; exit 1; }
run "$PORT" "$A" tables.sql >"$T/sf"; run "$REAL" "$B" tables.sql >"$T/se"
same "made and changed alike" "$T/sf" "$T/se"
for s in answers explain; do
    run "$REAL" "$B" $s-q.sql >"$T/ee"
    run "$PORT" "$A" $s-q.sql >"$T/ff"; same "$s: alike" "$T/ff" "$T/ee"
    run "$REAL" "$A" $s-q.sql >"$T/ef"; same "$s: the engine over fire-crab's file" "$T/ef" "$T/ee"
    run "$PORT" "$B" $s-q.sql >"$T/fe"; same "$s: fire-crab over the engine's file" "$T/fe" "$T/ee"
done
v=$("$GFIX" -v -full -user "$U" -pas "$P" "127.0.0.1/$REAL:$A" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full finds nothing in the indexes written here"; else echo "DIFF gfix: $v"; fail=1; fi
# RECORDED: the engine LOSES ROWS here. `> 'abc'` over the leading segment of a
# compound index under UNICODE_CI leaves out 'abcd', which its own scan of the
# table (PLAN .. NATURAL) finds; this server answers as the scan does.
one() { printf 'SET HEADING OFF;\n%s\n' "$2" | "$ISQL" -q -ch UTF8 -user "$U" -pas "$P" "127.0.0.1/$1" 2>&1 | tr -d ' \n'; }
for c in CI AI; do
    q="SELECT COUNT(*) FROM TAC WHERE $c > 'abc'"
    ix=$(one "$REAL:$B" "$q;"); scan=$(one "$REAL:$B" "$q PLAN (TAC NATURAL);"); fc=$(one "$PORT:$A" "$q;")
    if [ "$fc" != "$scan" ]; then echo "DIFF $c > over a compound index: here $fc, the engine's scan $scan"; fail=1
    elif [ "$ix" = "$scan" ]; then echo "DIFF $c > over a compound index: the engine's index now agrees with its scan; promote"; fail=1
    else echo "OK   $c > over a compound index: every row ($fc; the engine's index finds $ix)"; fi
done
[ $fail -eq 0 ] && echo "index bands: every answer the engine's" || echo "index bands: DIFFERENCES"
exit $fail
