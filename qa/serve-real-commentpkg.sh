#!/bin/bash
# COMMENT ON PACKAGE: the RDB$PACKAGES row's description.
#
# Measured on 2182: the comment lands on the one row the header and body
# share; IS NULL clears it; a system package (RDB$TIME_ZONE_UTIL) takes
# one too; a name not there is "unsuccessful metadata update / COMMENT ON
# "PUBLIC"."X" failed / Package "PUBLIC"."X" not found" (DYN 256), and a
# quoted lower-case name is its own name. The statement was refused here
# (`CommentTarget::Package`).
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-commentpkg.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4798}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/commentpkg-eng-$PORT.fdb"; FC="$D/commentpkg-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
INSERT INTO S1 VALUES (1, 'a');
INSERT INTO S1 VALUES (2, 'b');
INSERT INTO S1 VALUES (9, 'z');
SET TERM ^;
CREATE PACKAGE PK AS BEGIN PROCEDURE P1 (A INTEGER); END^
CREATE PACKAGE BODY PK AS BEGIN PROCEDURE P1 (A INTEGER) AS BEGIN END END^
SET TERM ;^
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/commentpkg-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/commentpkg-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-commentpkg-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/commentpkg-build-$PORT.log"' EXIT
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
}

echo "--- 1 COMMENT ON PACKAGE"
both "1 set, read back, cleared" "COMMENT ON PACKAGE PK IS 'pkg note';
COMMIT;
SELECT RDB\$PACKAGE_NAME, CAST(RDB\$DESCRIPTION AS VARCHAR(40)) FROM RDB\$PACKAGES WHERE RDB\$PACKAGE_NAME = 'PK';
COMMENT ON PACKAGE pk IS NULL;
COMMIT;
SELECT RDB\$PACKAGE_NAME, CAST(RDB\$DESCRIPTION AS VARCHAR(40)) FROM RDB\$PACKAGES WHERE RDB\$PACKAGE_NAME = 'PK';" "PK pkg note"
both "1 a name not there, a quoted lower-case one, a system package" "COMMENT ON PACKAGE NOPK IS 'x';
COMMENT ON PACKAGE \"pk\" IS 'x';
COMMENT ON PACKAGE \"PK\" IS 'again';
COMMENT ON PACKAGE RDB\$TIME_ZONE_UTIL IS 'x';
COMMIT;
SELECT RDB\$PACKAGE_NAME, CAST(RDB\$DESCRIPTION AS VARCHAR(40)) FROM RDB\$PACKAGES WHERE RDB\$DESCRIPTION IS NOT NULL ORDER BY 1;" "Package \"PUBLIC\".\"NOPK\" not found"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "commentpkg: $ran cells"
if [ "$ran" -lt 3 ]; then
    echo "DIFF only $ran checks ran (expected at least 3) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
