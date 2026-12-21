#!/bin/bash
# FORCED WRITES OFF MEANS NO SYNC AT COMMIT.
#
# The engine's CCH_flush syncs an async database only when
# MaxUnflushedWrites or MaxUnflushedWriteTime says so, and outside
# Windows both are -1: never (config.h, cch.cpp). fcwire fsynced every
# commit of one. Counted here with strace over fcwire's own system calls:
#   sync   every commit syncs before it answers - once per level of the
#          careful order (fire_crab_cch::write_levels), not per page: no
#          O_SYNC open, at least one fsync per commit (2026-12-21; each
#          page used to open O_DSYNC, a sync per page)
#   async  no O_SYNC open, no fsync, no fdatasync
# and in both, no commit opens the live file with O_TRUNC: the first INSERT
# into a new table grows the file, and that commit used to rewrite it whole
# - unsynced, and nothing but a truncated file on the disk meanwhile -
# and the rows of both must be on the file for the engine to read.
#
#   qa/serve-real-asyncwrite.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-6341}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
command -v strace >/dev/null 2>&1 || { echo "SKIP strace not found"; exit 0; }
mkdir -p "$D"
fail=0; ran=0
T="/tmp/asyncwrite-$PORT"
trap 'rm -f "$D"/asyncwrite-*-"$PORT".fdb "$T".*' EXIT

one() { # <mode>
    local mode=$1 db="$D/asyncwrite-$1-$PORT.fdb" tr="$T.$1.strace" srv i
    rm -f "$db"
    printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\nCREATE TABLE T (ID INTEGER);\nCOMMIT;\n" \
        "$REAL" "$db" "$U" "$P" | "$ISQL" -q -b >"$T.build" 2>&1
    [ -s "$db" ] || { echo "FAIL fixture not created"; cat "$T.build"; exit 1; }
    "$GFIX" -write "$mode" -user "$U" -pas "$P" "127.0.0.1/$REAL:$db" || { echo "FAIL gfix -write $mode"; exit 1; }
    chmod 666 "$db" 2>/dev/null
    cp "$db" "$db.c" && mv -f "$db.c" "$db" && chmod 666 "$db"
    strace -f -qq -e trace=openat,fsync,fdatasync,sync_file_range -o "$tr" \
        "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$T.serve" 2>&1 & srv=$!
    i=0; while [ $i -lt 50 ]; do
        kill -0 $srv 2>/dev/null || break
        ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
        i=$((i + 1)); sleep 0.1
    done
    kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
    for i in 1 2 3 4 5 6 7 8; do echo "INSERT INTO T VALUES ($i); COMMIT;"; done \
        | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$db" >"$T.out" 2>&1
    # fcwire is strace's only child, whatever FCWIRE is called: ending it ends both
    pkill -P $srv; wait $srv 2>/dev/null
    syncs=$(grep -c -E '(fsync|fdatasync)\(' "$tr")
    truncs=$(grep -F "$db" "$tr" | grep -c O_TRUNC)
    opens=$(grep -F "$db" "$tr" | grep -c -E 'O_D?SYNC')
    rows=$(printf 'SET HEADING OFF;\nSELECT COUNT(*), SUM(ID) FROM T;\n' \
        | "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$db" 2>&1 | tr -s ' \n' ' ' | sed 's/^ //; s/ $//')
    check=$("$GFIX" -v -full -user "$U" -pas "$P" "127.0.0.1/$REAL:$db" 2>&1)
}
say() { # <label> <got> <want>
    ran=$((ran + 1))
    if [ "$2" = "$3" ]; then echo "OK   $1 [$2]"; else echo "DIFF $1: got [$2], want [$3]"; fail=1; fi
}

one async
say "async: fsync / fdatasync calls over 8 commits" "$syncs" 0
say "async: opens with O_SYNC" "$opens" 0
say "async: opens that truncate the file" "$truncs" 0
say "async: the engine reads the rows" "$rows" "8 36"
say "async: gfix -v -full" "$check" ""
one sync
say "sync: every commit syncs the file (one fsync per level)" "$([ "$syncs" -ge 8 ] && echo yes || echo "no ($syncs)")" yes
say "sync: opens with O_SYNC (the levels sync instead)" "$opens" 0
say "sync: opens that truncate the file" "$truncs" 0
say "sync: the engine reads the rows" "$rows" "8 36"
say "sync: gfix -v -full" "$check" ""
echo "$ran cells"
[ $fail -eq 0 ] && echo "PASS asyncwrite" || echo "FAIL asyncwrite"
exit $fail
