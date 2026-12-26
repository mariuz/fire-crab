#!/bin/bash
# A DATABASE'S OWN COLLATIONS IN USE - CREATE COLLATION's result as the
# collation of columns, keys and indexes, each statement answered by both
# servers over twin databases.
#
#   qa/usercoll/columns.sql    12 user collations (CASE / ACCENT INSENSITIVE,
#                              NO PAD, NUMERIC-SORT, LOCALE, DISABLE-COMPRESSIONS)
#                              and the 3 built-in ones, a column of each;
#                              57 statements over every column
#   qa/usercoll/indexes.sql    a PRIMARY KEY, a UNIQUE pair, a FOREIGN KEY with
#                              its actions, ascending, descending and compound
#                              indexes over each of the 15, then changes
#   qa/usercoll/declare.sql    COLLATE after NOT NULL, DEFAULT, a CHECK and a key,
#                              in tables and domains, and in a CAST
#   qa/usercoll/use.sql        DROP COLLATION of one in use, the key size
#                              limit, SHOW, a duplicate under NUMERIC-SORT
#
# and what the ENGINE makes of the files: gfix over the indexes written here
# (every entry looked up by the key the engine builds), the queries answered
# by the engine over fire-crab's file and by fire-crab over the engine's, and
# a backup and restore by either server.
#
#   qa/serve-real-usercoll.sh [port]
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
FCWIRE="${FCWIRE:-$HERE/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"; GBAK="${GBAK:-gbak}"
PORT="${1:-4944}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
T="$(mktemp -d)"
mkdir -p "$D"
fail=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$T/log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/fc-usercoll-*' EXIT
i=0; while [ $i -lt 20 ]; do
    command -v nc >/dev/null 2>&1 && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT in use?"; exit 1; }
make_db() { rm -f "$1"; printf "CREATE DATABASE '%s' USER '%s' PASSWORD '%s' PAGE_SIZE 8192 DEFAULT CHARACTER SET UTF8;\n" "$1" "$U" "$P" | "$ISQL" -q -b >/dev/null 2>&1 || return 1
    chmod 666 "$1"; }
run() { # port, database, script (echoed, blank runs and trailing blanks gone)
    (cd "$HERE/usercoll" && "$ISQL" -q -e -ch UTF8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" -i "$3" 2>&1) | sed 's/  */ /g; s/ *$//' | grep -v '^$'; }
same() { # what, got, want: OK a statement, the first difference otherwise
    if [ ! -s "$3" ]; then echo "DIFF $1: the engine answered nothing"; fail=1
    elif cmp -s "$2" "$3"; then echo "OK   $1 ($(wc -l < "$3") lines)"
    else echo "DIFF $1"; diff "$2" "$3" | head -12 | sed 's/^/     /'; fail=1; fi; }
for s in columns indexes declare use; do
    A="$D/fc-usercoll-$s-crab.fdb"; B="$D/fc-usercoll-$s-engine.fdb"
    make_db "$A" && make_db "$B" || { echo "FAIL scratch $s"; exit 1; }
    run "$PORT" "$A" $s.sql >"$T/$s.sf"; run "$REAL" "$B" $s.sql >"$T/$s.se"
    same "$s: made alike" "$T/$s.sf" "$T/$s.se"
    [ -f "$HERE/usercoll/$s-q.sql" ] || continue
    run "$REAL" "$B" $s-q.sql >"$T/$s.ee"
    run "$PORT" "$A" $s-q.sql >"$T/$s.ff"; same "$s: answered alike" "$T/$s.ff" "$T/$s.ee"
    run "$REAL" "$A" $s-q.sql >"$T/$s.ef"; same "$s: the engine over fire-crab's file" "$T/$s.ef" "$T/$s.ee"
    run "$PORT" "$B" $s-q.sql >"$T/$s.fe"; same "$s: fire-crab over the engine's file" "$T/$s.fe" "$T/$s.ee"
done
A="$D/fc-usercoll-indexes-crab.fdb"
v=$("$GFIX" -v -full -user "$U" -pas "$P" "127.0.0.1/$REAL:$A" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full finds nothing in the indexes written here"; else echo "DIFF gfix: $v"; fail=1; fi
for by in "$PORT fire-crab" "$REAL the-engine"; do
    set -- $by; K="$D/fc-usercoll-$1.fbk"
    "$GBAK" -b -se "127.0.0.1/$1:service_mgr" -user "$U" -pas "$P" "$A" "$K" >"$T/b" 2>&1 || { echo "DIFF backup by $2: $(head -3 "$T/b")"; fail=1; continue; }
    chmod 666 "$K" 2>/dev/null
    for into in "$PORT fire-crab" "$REAL the-engine"; do
        set -- $by $into; R="$D/fc-usercoll-$1-$3.fdb"
        "$GBAK" -rep -se "127.0.0.1/$3:service_mgr" -user "$U" -pas "$P" "$K" "$R" >"$T/r" 2>&1 || { echo "DIFF backup by $2, restore by $4: $(head -3 "$T/r")"; fail=1; continue; }
        chmod 666 "$R" 2>/dev/null
        # (the restored indexes have statistics of their own)
        run "$REAL" "$R" indexes-q.sql | grep -v '^[A-Z]*[$A-Z0-9_]* [01] 0\.[0-9]*$' >"$T/r.e"; grep -v '^[A-Z]*[$A-Z0-9_]* [01] 0\.[0-9]*$' "$T/indexes.ee" >"$T/r.w"
        same "backup by $2, restore by $4" "$T/r.e" "$T/r.w"
    done
done
[ $fail -eq 0 ] && echo "user collations: every answer the engine's" || echo "user collations: DIFFERENCES"
exit $fail
