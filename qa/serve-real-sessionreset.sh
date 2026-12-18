#!/bin/bash
# ALTER SESSION RESET: the session as its attach left it.
#
# Attachment::resetSession: the statement's transaction is rolled back,
# with a warning when it had written; the context variables, SET TIME ZONE,
# SET DECFLOAT, SET BIND and the statement timeout go back, the temporary
# tables empty; and a transaction with the same options takes the old
# one's place.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-sessionreset.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-6361}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/sessionreset-eng-$PORT.fdb"; FC="$D/sessionreset-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
{ printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\n" "$REAL" "$ENG" "$U" "$P"
  cat <<'SQL'
CREATE TABLE T (ID INTEGER);
CREATE GLOBAL TEMPORARY TABLE G (ID INTEGER) ON COMMIT PRESERVE ROWS;
COMMIT;
SQL
} | "$ISQL" -q -b > "/tmp/sessionreset-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/sessionreset-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-sessionreset-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/sessionreset-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <script> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-100)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
    kill -0 $srv 2>/dev/null || { echo "FAIL the server died in: $1"; tail -3 "/tmp/fc-serve-sessionreset-$PORT.log"; exit 1; }
}

echo "--- 1 the transaction"
both "1 what it wrote is lost, with a warning" "SET AUTODDL OFF; COMMIT;
INSERT INTO T VALUES (1);
ALTER SESSION RESET;
SELECT COUNT(*) FROM T;
INSERT INTO T VALUES (2); COMMIT;
SELECT * FROM T;" "Transaction is rolled back due to session reset"
both "1 nothing written, no warning" "SET AUTODDL OFF; COMMIT;
SELECT COUNT(*) FROM T;
ALTER SESSION RESET;
SELECT COUNT(*) FROM T;" "COUNT"
both "1 its options carry over" "SET AUTODDL OFF; COMMIT;
SET TRANSACTION READ COMMITTED RECORD_VERSION LOCK TIMEOUT 5;
ALTER SESSION RESET;
SELECT MON\$LOCK_TIMEOUT, MON\$READ_ONLY FROM MON\$TRANSACTIONS WHERE MON\$TRANSACTION_ID = CURRENT_TRANSACTION;" "LOCK_TIMEOUT"

both "1 a SQL COMMIT or ROLLBACK leaves no transaction behind" "SET AUTODDL OFF; COMMIT;
SELECT COUNT(*) FROM MON\$TRANSACTIONS WHERE MON\$ATTACHMENT_ID = CURRENT_CONNECTION; COMMIT;
SELECT COUNT(*) FROM MON\$TRANSACTIONS WHERE MON\$ATTACHMENT_ID = CURRENT_CONNECTION; ROLLBACK;
SELECT COUNT(*) FROM MON\$TRANSACTIONS WHERE MON\$ATTACHMENT_ID = CURRENT_CONNECTION;" "COUNT"

echo "--- 2 the session"
both "2 context variables" "SET AUTODDL OFF; COMMIT;
SELECT RDB\$SET_CONTEXT('USER_SESSION', 'A', '1'), RDB\$SET_CONTEXT('USER_TRANSACTION', 'B', '2') FROM RDB\$DATABASE;
ALTER SESSION RESET;
SELECT RDB\$GET_CONTEXT('USER_SESSION', 'A'), RDB\$GET_CONTEXT('USER_TRANSACTION', 'B') FROM RDB\$DATABASE;" "<null> <null>"
both "2 the timeout, the zone" "SET AUTODDL OFF; COMMIT;
SET STATEMENT TIMEOUT 7; SET TIME ZONE 'America/Sao_Paulo';
SELECT RDB\$GET_CONTEXT('SYSTEM', 'STATEMENT_TIMEOUT'), RDB\$GET_CONTEXT('SYSTEM', 'SESSION_TIMEZONE') FROM RDB\$DATABASE;
ALTER SESSION RESET;
SELECT RDB\$GET_CONTEXT('SYSTEM', 'STATEMENT_TIMEOUT') FROM RDB\$DATABASE;
SELECT IIF(RDB\$GET_CONTEXT('SYSTEM', 'SESSION_TIMEZONE') = 'America/Sao_Paulo', 'kept', 'reset') AS Z FROM RDB\$DATABASE;" "reset"
both "2 DECFLOAT traps and rounding, SET BIND" "SET AUTODDL OFF; COMMIT;
SET DECFLOAT TRAPS TO; SET DECFLOAT ROUND CEILING; SET BIND OF DECFLOAT TO DOUBLE PRECISION;
ALTER SESSION RESET;
SELECT CAST(1.5 AS DECFLOAT(34)) FROM RDB\$DATABASE;
SELECT CAST(1 AS DECFLOAT(34)) / 3 FROM RDB\$DATABASE;
SELECT CAST(1 AS DECFLOAT(34)) / 0 FROM RDB\$DATABASE;" "SQLSTATE = 22012"
both "2 a temporary table's rows" "SET AUTODDL OFF; COMMIT;
INSERT INTO G VALUES (1); COMMIT;
SELECT COUNT(*) FROM G;
ALTER SESSION RESET;
SELECT COUNT(*) FROM G;" "COUNT|1|COUNT|0"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix -v -full: $g"; fail=1
fi
echo "$ran cells"
[ $fail -eq 0 ] && echo "PASS sessionreset" || echo "FAIL sessionreset"
exit $fail
