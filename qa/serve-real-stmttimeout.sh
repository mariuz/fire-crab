#!/bin/bash
# SET STATEMENT TIMEOUT: a statement that runs past it is cancelled.
#
# The engine arms a timer at each execute from the smaller-scoped of two
# limits - the statement's own (the client API's), else the attachment's -
# and every row and loop iteration asks whether it expired
# (DsqlRequest::setupTimer, thread_db::checkCancelState): isc_cancelled,
# HY008, with the limit that said so as the second line. The statement is
# undone and the session goes on.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-stmttimeout.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-6351}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/stmttimeout-eng-$PORT.fdb"; FC="$D/stmttimeout-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
{ printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';\n" "$REAL" "$ENG" "$U" "$P"
  cat <<'SQL'
CREATE TABLE W (ID INTEGER, V INTEGER);
CREATE TABLE R (ID INTEGER);
SET TERM ^;
CREATE PROCEDURE PL RETURNS (N INTEGER) AS BEGIN N = 1; SUSPEND; WHILE (1 = 1) DO N = N + 1; SUSPEND; END^
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= 160) DO BEGIN INSERT INTO W VALUES (:I, IIF(MOD(:I, 4) = 0, NULL, :I)); I = I + 1; END END^
SET TERM ;^
COMMIT;
SQL
} | "$ISQL" -q -b > "/tmp/stmttimeout-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/stmttimeout-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-stmttimeout-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/stmttimeout-build-$PORT.log"' EXIT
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
    kill -0 $srv 2>/dev/null || { echo "FAIL the server died in: $1"; tail -3 "/tmp/fc-serve-stmttimeout-$PORT.log"; exit 1; }
}

echo "--- 1 the setting"
both "1 its units, and what the session says" "SET STATEMENT TIMEOUT 15;
SELECT RDB\$GET_CONTEXT('SYSTEM', 'STATEMENT_TIMEOUT') FROM RDB\$DATABASE;
SET STATEMENT TIMEOUT 1500 MILLISECOND;
SELECT RDB\$GET_CONTEXT('SYSTEM', 'STATEMENT_TIMEOUT') FROM RDB\$DATABASE;
SET STATEMENT TIMEOUT 2 MINUTE;
SELECT RDB\$GET_CONTEXT('SYSTEM', 'STATEMENT_TIMEOUT') FROM RDB\$DATABASE;
SET STATEMENT TIMEOUT 1 HOUR;
SELECT RDB\$GET_CONTEXT('SYSTEM', 'STATEMENT_TIMEOUT') FROM RDB\$DATABASE;" "120000"
both "1 MON\$ATTACHMENTS" "SET STATEMENT TIMEOUT 7 SECOND;
SELECT MON\$STATEMENT_TIMEOUT FROM MON\$ATTACHMENTS WHERE MON\$ATTACHMENT_ID = CURRENT_CONNECTION;" "7000"

echo "--- 2 a statement past it"
# (each reads every row: a count that asks nothing of them is done at once)
both "2 a count over a product" "SET STATEMENT TIMEOUT 300 MILLISECOND;
SELECT COUNT(*) FROM W A, W B, W C, W D WHERE A.ID + B.ID + C.ID + D.ID < 0;" "HY008"
both "2 the session goes on, and 0 takes the limit away" "SET STATEMENT TIMEOUT 300 MILLISECOND;
SELECT COUNT(*) FROM W A, W B, W C, W D WHERE A.ID + B.ID + C.ID + D.ID < 0;
SELECT COUNT(*) FROM W;
SET STATEMENT TIMEOUT 0;
SELECT COUNT(*) FROM W A, W B, W C;" "4096000"
both "2 a sort, a GROUP BY" "SET STATEMENT TIMEOUT 300 MILLISECOND;
SELECT FIRST 1 A.ID FROM W A, W B, W C, W D ORDER BY A.ID + B.ID + C.ID + D.ID;
SELECT MOD(A.ID, 3), COUNT(*) FROM W A, W B, W C, W D GROUP BY 1;" "HY008"
both "2 a loop, and one with a WHEN ANY in it" "SET STATEMENT TIMEOUT 300 MILLISECOND;
SET TERM ^;
EXECUTE BLOCK RETURNS (N INTEGER) AS BEGIN N = 0; WHILE (1 = 1) DO SELECT COUNT(*) FROM W A, W B INTO :N; SUSPEND; END^
EXECUTE BLOCK AS DECLARE N INTEGER; BEGIN
  WHILE (1 = 1) DO BEGIN SELECT COUNT(*) FROM W A, W B INTO :N; WHEN ANY DO N = 0; END END^
SET TERM ;^
SELECT 'after' FROM RDB\$DATABASE;" "HY008"
both "2 no WHEN ANY answers it" "SET STATEMENT TIMEOUT 300 MILLISECOND;
SET TERM ^;
EXECUTE BLOCK RETURNS (N BIGINT) AS BEGIN
  INSERT INTO R VALUES (9);
  BEGIN SELECT COUNT(*) FROM W A, W B, W C, W D WHERE A.ID + B.ID + C.ID + D.ID < 0 INTO :N; WHEN ANY DO N = -1; END
  SUSPEND; END^
SET TERM ;^
SELECT COUNT(*) FROM R;" "HY008"
both "2 the rows suspended before it, of a block and of a procedure" "SET STATEMENT TIMEOUT 300 MILLISECOND;
SET TERM ^;
EXECUTE BLOCK RETURNS (N INTEGER) AS BEGIN N = 1; SUSPEND; WHILE (1 = 1) DO N = N + 1; SUSPEND; END^
SET TERM ;^
SELECT N FROM PL;" "N|1|Statement failed, SQLSTATE = HY008"
both "2 an INSERT .. SELECT is undone" "SET STATEMENT TIMEOUT 300 MILLISECOND;
INSERT INTO R SELECT A.ID FROM W A, W B, W C, W D WHERE A.ID + B.ID + C.ID + D.ID > 0;
SET STATEMENT TIMEOUT 0;
SELECT COUNT(*) FROM R;" "HY008"

echo "--- 3 a statement within it"
both "3 answers as without one" "SET STATEMENT TIMEOUT 60 SECOND;
SELECT COUNT(*) FROM W A, W B;
SELECT FIRST 3 ID, V FROM W ORDER BY ID DESC;
INSERT INTO R VALUES (1);
SELECT COUNT(*) FROM R;" "25600"

echo "--- 4 a long loop, and one only a kill ends"
both "4 a loop of 1,500,000 steps" "SET TERM ^;
EXECUTE BLOCK RETURNS (N INTEGER) AS BEGIN N = 0; WHILE (N < 1500000) DO N = N + 1; SUSPEND; END^" "1500000"
# (the statement's own error: what isql says of the lost connection
# afterwards - the engine's 08006 - is not compared)
killed() { # <database> <statement> - one that runs away, and its attachment deleted from another once it runs
    local o="/tmp/stmttimeout-kill-$PORT.out" k i=0
    printf 'SET TERM ^;\n%s^\n' "$2" \
        | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" > "$o" 2>&1 & k=$!
    sleep 1
    while [ $i -lt 50 ]; do
        printf 'DELETE FROM MON$ATTACHMENTS WHERE MON$ATTACHMENT_ID <> CURRENT_CONNECTION;\nCOMMIT;\n' \
            | "$ISQL" -q -user "$U" -pas "$P" "$1" > /dev/null 2>&1
        kill -0 $k 2>/dev/null || break
        i=$((i + 1)); sleep 0.2
    done
    wait $k 2>/dev/null
    tr -d '\r' < "$o" | grep -a -v -E '^[= ]*$' | grep -a -E '08003|shutdown|Killed' | sort -u | tr '\n' '|'; rm -f "$o"
}
while IFS='~' read -r what sql; do
    ran=$((ran + 1)); e=$(killed "127.0.0.1/$REAL:$ENG" "$sql"); c=$(killed "127.0.0.1/$PORT:$FC" "$sql")
    if [ -n "$e" ] && [ "$c" = "$e" ]; then echo "OK   4 $what ends with its attachment [$e]"
    else echo "DIFF 4 $what ends with its attachment"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
done <<'Q'
a runaway loop~EXECUTE BLOCK RETURNS (N BIGINT) AS BEGIN N = 0; WHILE (1 = 1) DO N = N + 1; SUSPEND; END
a loop that writes~EXECUTE BLOCK AS DECLARE N BIGINT = 0; BEGIN WHILE (1 = 1) DO BEGIN N = N + 1; UPDATE R SET ID = ID WHERE ID = -1; END WHEN ANY DO N = 0; END
a long query~SELECT COUNT(*) FROM W A, W B, W C, W D, W E WHERE A.ID + B.ID + C.ID + D.ID + E.ID < 0
Q

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix -v -full: $g"; fail=1
fi
echo "$ran cells"
[ $fail -eq 0 ] && echo "PASS stmttimeout" || echo "FAIL stmttimeout"
exit $fail
