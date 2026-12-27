#!/bin/bash
# SET ROLE, the attach's role, SET SESSION IDLE TIMEOUT.
#
# A role is taken when it exists and is granted to the user or to PUBLIC,
# SYSDBA not exempt (SCL_role_granted); one the attach names and may not
# have is dropped for NONE. An idle session is shut down when its time is
# up: its transaction rolled back then, its locks gone, and its next call
# answered `connection shutdown / Idle timeout expired`.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-sessionset.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-6371}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/sessionset-eng-$PORT.fdb"; FC="$D/sessionset-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
{ printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\n" "$REAL" "$ENG" "$U" "$P"
  cat <<'SQL'
CREATE TABLE T (ID INTEGER);
CREATE TABLE D (ID INTEGER, R VARCHAR(63) DEFAULT CURRENT_ROLE);
CREATE ROLE ACNT; CREATE ROLE BOSS; CREATE ROLE NOGRANT; CREATE ROLE "low"; CREATE ROLE PUB;
COMMIT;
GRANT ACNT TO SYSDBA; GRANT BOSS TO SYSDBA; GRANT "low" TO SYSDBA; GRANT PUB TO PUBLIC;
COMMIT;
SQL
} | "$ISQL" -q -b > "/tmp/sessionset-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/sessionset-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-sessionset-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/sessionset-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 60 "$ISQL" -q ${ROLE:+-role "$ROLE"} -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <script> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-100)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
    kill -0 $srv 2>/dev/null || { echo "FAIL the server died in: $1"; tail -3 "/tmp/fc-serve-sessionset-$PORT.log"; exit 1; }
}

R="SELECT CURRENT_ROLE, RDB\$GET_CONTEXT('SYSTEM', 'CURRENT_ROLE') FROM RDB\$DATABASE;"
M="COMMIT; SELECT MON\$ROLE FROM MON\$ATTACHMENTS WHERE MON\$ATTACHMENT_ID = CURRENT_CONNECTION;"
echo "--- 1 the attach's role"
both "1 none asked" "$R $M" "NONE NONE"
ROLE=BOSS both "1 one granted" "$R $M" "BOSS BOSS"
ROLE=NOGRANT both "1 one that is not granted" "$R $M" "NONE NONE"
ROLE=NOSUCH both "1 one that does not exist" "$R $M" "NONE NONE"
echo "--- 2 SET ROLE"
both "2 granted, through PUBLIC, quoted, NONE" "SET ROLE ACNT; $R $M SET ROLE pub; $R SET ROLE \"low\"; $R SET ROLE NONE; $R" "low low"
both "2 refused: not granted, unknown, not trusted" "SET ROLE ACNT; SET ROLE NOGRANT; SET ROLE NOSUCH; SET ROLE \"acnt\"; SET TRUSTED ROLE; $R" "SQLSTATE = 0P000"
both "2 a column's DEFAULT CURRENT_ROLE, a body's" "SET ROLE ACNT; INSERT INTO D (ID) VALUES (1); SELECT * FROM D;
SET TERM ^; EXECUTE BLOCK RETURNS (R VARCHAR(63)) AS BEGIN R = CURRENT_ROLE; SUSPEND; END^" "ACNT"
ROLE=BOSS both "2 ALTER SESSION RESET puts the attach's back" "SET AUTODDL OFF; COMMIT; SET ROLE ACNT; $R ALTER SESSION RESET; $R" "BOSS BOSS"

echo "--- 3 the idle timeout"
I="SELECT RDB\$GET_CONTEXT('SYSTEM', 'SESSION_IDLE_TIMEOUT') FROM RDB\$DATABASE;"
both "3 its units" "$I SET SESSION IDLE TIMEOUT 15 HOUR; $I SET SESSION IDLE TIMEOUT 2 MINUTE; $I SET SESSION IDLE TIMEOUT 7; $I
COMMIT; SELECT MON\$IDLE_TIMEOUT FROM MON\$ATTACHMENTS WHERE MON\$ATTACHMENT_ID = CURRENT_CONNECTION; SET SESSION IDLE TIMEOUT 0; $I" "54000"
# (the statement's own error; what isql says of the lost connection
# afterwards - the engine's 08006 - is not compared)
idle() { # <database> <what the idle client says next>
    { printf "SET AUTODDL OFF; SET SESSION IDLE TIMEOUT 1 SECOND; INSERT INTO T VALUES (7);\n"; sleep 2.5; printf '%s\n' "$2"; } \
        | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' | grep -a -E '08003|shutdown|Idle' | sort -u | tr '\n' '|'
    run "$1" "SELECT COUNT(*) FROM T;"
}
for next in "SELECT 1 FROM RDB\$DATABASE;" "COMMIT;"; do
    ran=$((ran + 1)); idle "127.0.0.1/$REAL:$ENG" "$next" > "/tmp/sessionset-e-$PORT.out" & pe=$!
    c=$(idle "127.0.0.1/$PORT:$FC" "$next"); wait $pe; e=$(cat "/tmp/sessionset-e-$PORT.out"); rm -f "/tmp/sessionset-e-$PORT.out"
    if [ "${e#*Idle timeout expired}" != "$e" ] && [ "$c" = "$e" ]; then echo "OK   3 an idle session is shut down, then: $next [$e]"
    else echo "DIFF 3 an idle session is shut down, then: $next"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
done

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix -v -full: $g"; fail=1
fi
echo "$ran cells"
[ $fail -eq 0 ] && echo "PASS sessionset" || echo "FAIL sessionset"
exit $fail
