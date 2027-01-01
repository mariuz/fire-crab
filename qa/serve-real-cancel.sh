#!/bin/bash
# A RUNNING STATEMENT CAN BE ENDED: by the client's cancel, and by the
# memory it may take.
#
# 1. Ctrl-C in isql sends op_cancel on the busy connection. It was read
#    after the statement, so a query over five catalog relations (upstream
#    core_6458) ran on with nobody waiting for it.
# 2. ...and collected its rows until the allocator gave up, which ended
#    the SERVER. A statement that meets the limit raises the engine's
#    "unable to allocate memory" now and the server carries on.
#
# The cancels run on both servers and their output must match. The limit
# is this server's own (the engine spills to disk where this one
# collects), so those cells state what is expected of it.
#
#   qa/serve-real-cancel.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4862}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/cancel-eng-$PORT.fdb"; FC="$D/cancel-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
{ printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\n" "$REAL" "$ENG" "$U" "$P"
  cat <<'SQL'
CREATE TABLE T (ID INTEGER);
SET TERM ^;
CREATE PROCEDURE SPIN AS DECLARE I BIGINT = 0; BEGIN WHILE (1 = 1) DO I = I + 1; END^
SET TERM ;^
COMMIT;
SQL
} | "$ISQL" -q -b > "/tmp/cancel-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/cancel-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
FC_MEMORY_LIMIT=400 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-cancel-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/cancel-build-$PORT.log" "/tmp/cancel-$PORT.sql"' EXIT
i=0; while [ $i -lt 40 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; n=0
verdict() { # <label> <got> <want>
    n=$((n + 1))
    if [ "$2" = "$3" ]; then echo "OK   $1 [$(printf '%s' "$2" | head -c 150)]"
    else echo "FAIL $1"; echo "   got:  $2"; echo "   want: $3"; fail=1; fi
}
run() { # <dsn>: the script on stdin
    timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' | grep -v '^ *$' | sed 's/  */ /g; s/^ //; s/ $//' | paste -sd'|'
}
# Ctrl-C one second in; one still running 20 s later is killed, and says so
interrupted() { # <dsn> <sql>
    printf '%s\n' "$2" > "/tmp/cancel-$PORT.sql"
    timeout -s INT -k 20 1 "$ISQL" -q -user "$U" -pas "$P" -i "/tmp/cancel-$PORT.sql" "$1" > "/tmp/cancel-$PORT.out" 2>&1
    [ $? = 137 ] && echo "NOT CANCELLED" >> "/tmp/cancel-$PORT.out"
    tr -d '\r' < "/tmp/cancel-$PORT.out" | grep -v '^ *$' | grep -v '^After line' | sed 's/  */ /g; s/^ //; s/ $//' | paste -sd'|'
    rm -f "/tmp/cancel-$PORT.out"
}
both() { # <label> <sql>
    local e f
    e=$(interrupted "127.0.0.1/$REAL:$ENG" "$2"); f=$(interrupted "127.0.0.1/$PORT:$FC" "$2")
    # (an empty answer: the Ctrl-C came before isql had connected)
    for _ in 1 2 3; do [ -n "$e" ] && break; sleep 1; e=$(interrupted "127.0.0.1/$REAL:$ENG" "$2"); done
    for _ in 1 2 3; do [ -n "$f" ] && break; sleep 1; f=$(interrupted "127.0.0.1/$PORT:$FC" "$2"); done
    case "$e" in *"operation was cancelled"*) ;; *) echo "FAIL $1: the engine was not cancelled [$e]"; fail=1; n=$((n + 1)); return;; esac
    verdict "$1" "$f" "$e"
}
FIVE='RDB$TYPES A, RDB$TYPES B, RDB$TYPES C, RDB$TYPES D, RDB$TYPES E'
echo '--- 1. Ctrl-C'
both 'a count over a derived table of a join' "SELECT COUNT(*) FROM (SELECT 1 I FROM $FIVE);"
both 'a count over the join itself' "SELECT COUNT(*) FROM $FIVE;"
both 'a fold that has to see every row' "SELECT COUNT(*), MAX(A.RDB\$TYPE + E.RDB\$TYPE) FROM $FIVE WHERE A.RDB\$TYPE + B.RDB\$TYPE + C.RDB\$TYPE + D.RDB\$TYPE < -99999999;"
both 'a loop in a procedure' 'EXECUTE PROCEDURE SPIN;'
both 'a loop in a block, past its WHEN ANY' 'SET TERM ^; EXECUTE BLOCK AS DECLARE I BIGINT = 0; BEGIN WHILE (1 = 1) DO I = I + 1; WHEN ANY DO I = 0; END^ SET TERM ;^'
verdict 'the server answers afterwards' "$(echo 'SET HEADING OFF; SELECT 7 FROM RDB$DATABASE;' | run "127.0.0.1/$PORT:$FC")" 7

echo '--- 2. the memory limit (400 MB here)'
FOUR='RDB$TYPES A, RDB$TYPES B, RDB$TYPES C, RDB$TYPES D'
NOMEM='Statement failed, SQLSTATE = HY001|unable to allocate memory from operating system'
verdict 'a sort of 298^4 rows raises, and the session goes on' \
    "$(printf 'SET HEADING OFF;\nSELECT A.RDB$TYPE FROM %s ORDER BY B.RDB$TYPE;\nSELECT 8 FROM RDB$DATABASE;\n' "$FOUR" | run "127.0.0.1/$PORT:$FC")" "$NOMEM|8"
# (what it collects are values, each its own)
verdict 'a fold that collects raises' \
    "$(printf 'SET HEADING OFF;\nSELECT COUNT(DISTINCT A.RDB$TYPE || B.RDB$TYPE_NAME || C.RDB$TYPE_NAME || D.RDB$TYPE_NAME) FROM %s;\nSELECT 9 FROM RDB$DATABASE;\n' "$FOUR" | run "127.0.0.1/$PORT:$FC")" "$NOMEM|9"
verdict 'a statement that needs little is served after them' \
    "$(printf 'SET HEADING OFF;\nSELECT COUNT(*) FROM RDB$TYPES A, RDB$TYPES B WHERE A.RDB$TYPE = B.RDB$TYPE;\n' | run "127.0.0.1/$PORT:$FC")" \
    "$(printf 'SET HEADING OFF;\nSELECT COUNT(*) FROM RDB$TYPES A, RDB$TYPES B WHERE A.RDB$TYPE = B.RDB$TYPE;\n' | run "127.0.0.1/$REAL:$ENG")"
kill -0 $srv 2>/dev/null && verdict 'the server is alive' yes yes || verdict 'the server is alive' no yes

echo "ran $n checks"
[ $fail = 0 ] && echo "cancel: all match"
exit $fail
