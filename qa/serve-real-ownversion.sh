#!/bin/bash
# A TRANSACTION WRITING A RECORD AGAIN MAKES NO FURTHER VERSION.
#
# The engine's `VIO_modify` and `VIO_erase` ask whose the newest version
# of the record is: the transaction's own (and, for an update, in the
# same format) is rewritten where it lies - `VIO_update_in_place` - and
# the one version behind it stays the only one. fcwire made a version
# per statement: an account updated ten times in a transaction left ten
# old versions for a sweep, where the engine leaves one.
#
# Each cell runs one transaction through the engine and through fcwire,
# each over its own copy of the same file, and compares what a reader
# sees afterwards AND what `gstat -r` counts in the closed file: records
# and versions of the table. The cells: the same row updated three
# times, updated then deleted, stored then updated, stored then deleted,
# a loop in a block, a statement that fails after one that did not.
#
# Two cells compare what a reader sees and NOT the count: the engine
# undoes a rollback and a savepoint by taking its versions off the pages
# (the undo log), fcwire by declaring their transaction dead and leaving
# them to the collector - so the files differ there until a sweep.
#
# Usage: qa/serve-real-ownversion.sh [port]   (default 6311)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GSTAT="${GSTAT:-gstat}"; PORT="${1:-6311}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"; A="$D/ownversion-eng.fdb"; B="$D/ownversion-fc.fdb"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-ownversion.log 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 30 ]; do kill -0 $srv 2>/dev/null || break
  ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break; i=$((i+1)); sleep 0.1; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire not running - port $PORT in use?"; exit 1; }

run() { printf 'SET HEADING OFF;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -ch NONE -user "$U" -pas "$P" "$1" 2>&1 \
          | grep -v '^$' | sed 's/  */ /g; s/^ //; s/ *$//' | tr '\n' '|'; }
# records and versions of T, as the engine's own gstat counts a closed file
versions() { "$GSTAT" -r -t T -user "$U" -pas "$P" "$1" 2>/dev/null | grep -E "total records|total versions" \
    | sed 's/.*total records: \([0-9]*\).*/records \1/; s/.*total versions: \([0-9]*\),.*/versions \1/' | tr '\n' ' '; }
fresh() {
    rm -f "$A" "$B"
    printf "CREATE DATABASE '127.0.0.1/3050:%s' USER '%s' PASSWORD '%s' PAGE_SIZE 8192;\nCREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER, S VARCHAR(100));\nCREATE INDEX T_V ON T (V);\nCOMMIT;\nINSERT INTO T VALUES (1, 10, 'one');\nINSERT INTO T VALUES (2, 20, 'two');\nINSERT INTO T VALUES (3, 30, 'three');\nCOMMIT;\n" "$A" "$U" "$P" \
        | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    [ -s "$A" ] || { echo "FAIL the engine did not create $A"; exit 1; }
    cp "$A" "$B" && chmod 666 "$B"
}
READ="SELECT ID, V, S FROM T ORDER BY ID; SELECT COUNT(*) FROM T WHERE V >= 0; SELECT ID FROM T WHERE V = 11;"
cell() { # <name> <the transaction> [seen] - `seen`: what a reader sees only
    fresh
    local eo fo ev fv er fr
    eo=$(run "127.0.0.1/3050:$A" "$2"); fo=$(run "127.0.0.1/$PORT:$B" "$2")
    ev=$(versions "$A"); fv=$(versions "$B")
    [ "${3:-}" = seen ] && { ev="as seen"; fv="as seen"; }
    er=$(run "127.0.0.1/3050:$A" "$READ"); fr=$(run "127.0.0.1/$PORT:$B" "$READ")
    if [ "$eo" = "$fo" ] && [ "$er" = "$fr" ] && [ "$ev" = "$fv" ] && [ -n "$ev" ]; then echo "OK   $1 [$ev]"
    else echo "DIFF $1"; echo "     engine: [$eo] [$ev] [$er]"; echo "     fc:     [$fo] [$fv] [$fr]"; fail=1; fi
}

cell "one row updated three times" \
     "UPDATE T SET V = 11 WHERE ID = 1; UPDATE T SET V = 12 WHERE ID = 1; UPDATE T SET V = 11, S = 'again' WHERE ID = 1; SELECT V, S FROM T WHERE ID = 1; COMMIT;"
cell "every row updated twice" \
     "UPDATE T SET V = V + 1; UPDATE T SET V = V + 1, S = S || '!'; SELECT SUM(V) FROM T; COMMIT;"
cell "updated, then deleted" \
     "UPDATE T SET V = 11 WHERE ID = 2; DELETE FROM T WHERE ID = 2; SELECT COUNT(*) FROM T; COMMIT;"
cell "stored, then updated twice" \
     "INSERT INTO T VALUES (4, 40, 'four'); UPDATE T SET V = 41 WHERE ID = 4; UPDATE T SET V = 11 WHERE ID = 4; SELECT V FROM T WHERE ID = 4; COMMIT;"
cell "stored, then deleted" \
     "INSERT INTO T VALUES (4, 40, 'four'); DELETE FROM T WHERE ID = 4; SELECT COUNT(*) FROM T; COMMIT;"
cell "stored, updated, deleted, stored again" \
     "INSERT INTO T VALUES (4, 40, 'four'); UPDATE T SET V = 11 WHERE ID = 4; DELETE FROM T WHERE ID = 4; INSERT INTO T VALUES (4, 11, 'back'); SELECT V, S FROM T WHERE ID = 4; COMMIT;"
cell "updated twice and deleted, all rolled back" \
     "UPDATE T SET V = 11 WHERE ID = 1; UPDATE T SET V = 12 WHERE ID = 1; DELETE FROM T WHERE ID = 3; SELECT COUNT(*), SUM(V) FROM T; ROLLBACK;" seen
cell "an update undone to a savepoint between two that stay" \
     "UPDATE T SET V = 11 WHERE ID = 1; SAVEPOINT A; UPDATE T SET V = 99 WHERE ID = 1; UPDATE T SET V = 98 WHERE ID = 2; ROLLBACK TO SAVEPOINT A; SELECT SUM(V) FROM T; UPDATE T SET S = 'after' WHERE ID = 1; SELECT V, S FROM T WHERE ID = 1; COMMIT;" seen
cell "a loop in a block updates one row ten times" \
     "SET TERM ^; EXECUTE BLOCK AS DECLARE I INTEGER = 0; BEGIN WHILE (I < 10) DO BEGIN UPDATE T SET V = V + 1 WHERE ID = 1; I = I + 1; END END^ SET TERM ;^ SELECT V FROM T WHERE ID = 1; COMMIT;"
cell "a failing statement after an update leaves the update" \
     "UPDATE T SET V = 11 WHERE ID = 1; UPDATE T SET ID = 2 WHERE ID = 1; UPDATE T SET V = V + 0 WHERE ID = 1; SELECT V FROM T WHERE ID = 1; COMMIT;"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
rm -f "$A" "$B"
[ $fail = 0 ] && echo "PASS ownversion" || echo "FAIL ownversion"
exit $fail
