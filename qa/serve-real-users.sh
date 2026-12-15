#!/bin/bash
# USERS: `CREATE / ALTER / CREATE OR ALTER / RECREATE / DROP USER`, what
# `SEC$USERS` and `SEC$USER_ATTRIBUTES` show of them, and A LOGIN AS THE
# USER MADE.
#
# The upstream suite found this first (qa/upstream-qa.sh, 2026-12-15):
# its `user` fixture runs `CREATE USER` on a connection, and every one
# of the ~120 tests that asks for a user ended `Dynamic SQL Error`
# before its own first line.
#
# Each cell is one script through isql, against the engine's server and
# against fcwire, the text compared whole. The engine's security
# database is the box's, so the names are this gate's own (TMP$FCU...)
# and it drops them before and after.
#
# What the server keeps is its PROCESS's: see [SEC_STORE] in
# crates/wire/src/server.rs.
#
#   qa/serve-real-users.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4743}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
DBE="$D/fc-users-e.fdb"; DBF="$D/fc-users-f.fdb"
LOG="/tmp/fc-serve-users-$PORT.log"
fail=0; ran=0
mkdir -p "$D"

rm -f "$DBE" "$DBF"
"$ISQL" -q -b -user "$U" -pas "$P" <<EOF >/dev/null 2>&1 || { echo "FAIL create"; exit 1; }
CREATE DATABASE '127.0.0.1/$REAL:$DBE' USER '$U' PASSWORD '$P';
CREATE TABLE T (ID INTEGER, V INTEGER);
CREATE TABLE T2 (ID INTEGER);
CREATE SEQUENCE G;
CREATE ROLE R1;
SET TERM ^;
CREATE PROCEDURE PR RETURNS (N INTEGER) AS BEGIN N = 1; END^
SET TERM ;^
COMMIT;
INSERT INTO T VALUES (1, 10);
COMMIT;
EOF
cp "$DBE" "$DBF" && chmod 666 "$DBF"

FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null' EXIT
sleep 0.5

CLEAN="DROP USER IF EXISTS TMP\$FCU1; DROP USER IF EXISTS TMP\$FCU2; DROP USER IF EXISTS \"tmp\$fcu3\"; DROP USER IF EXISTS TMP\$FCU4; COMMIT;"
echo "$CLEAN" | "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$DBE" >/dev/null 2>&1

# run <side e|f> <user> <password> <sql>
run() {
    local db="127.0.0.1/$REAL:$DBE"
    [ "$1" = f ] && db="127.0.0.1/$PORT:$DBF"
    printf '%s\n' "$4" | timeout -s KILL 30 "$ISQL" -q -user "$2" -pas "$3" "$db" 2>&1 \
        | grep -v '^$' | grep -v "${NOWARN:-^\$never}" | sed 's/ *$//' | tr '\n' '|'
}
both() { # <label> <sql> [user] [password]
    local e f
    e=$(run e "${3:-$U}" "${4:-$P}" "$2"); f=$(run f "${3:-$U}" "${4:-$P}" "$2")
    ran=$((ran + 1))
    # an EMPTY answer is a match only where the cell says silence is
    # what it expects: two servers that both failed to answer agree too
    if [ "$e" = "$f" ] && { [ -n "$e" ] || [ "${5:-}" = quiet ]; }; then
        echo "OK   $1 [$(printf '%s' "$e" | cut -c1-150)]"
    else
        echo "DIFF $1"; echo "     engine: $e"; echo "     fc:     $f"; fail=1
    fi
}
SHOW="set list on; select sec\$user_name, sec\$first_name, sec\$middle_name, sec\$last_name, sec\$active, sec\$admin, sec\$plugin from sec\$users where upper(sec\$user_name) starting with 'TMP\$FCU' order by 1; select sec\$user_name, sec\$key, sec\$value, sec\$plugin from sec\$user_attributes where upper(sec\$user_name) starting with 'TMP\$FCU' order by 1, 2;"

both "1 a user made, and what SEC\$USERS shows" "CREATE USER tmp\$fcu1 PASSWORD 'pw1' FIRSTNAME 'Ann' LASTNAME 'Lee'; COMMIT; $SHOW"
both "2 the same name again" "CREATE USER tmp\$fcu1 PASSWORD 'x'; COMMIT;"
both "3 no password" "CREATE USER tmp\$fcu2; COMMIT;"
both "4 ALTER and DROP of nobody" "ALTER USER tmp\$fcu_none SET FIRSTNAME 'a'; DROP USER tmp\$fcu_none; COMMIT;"
both "5 names, tags, inactive" "ALTER USER tmp\$fcu1 SET MIDDLENAME 'M' LASTNAME '' TAGS (k = 'v', \"q\" = 'w'); ALTER USER tmp\$fcu1 INACTIVE; COMMIT; $SHOW"
both "6 a tag dropped, a tag changed" "ALTER USER tmp\$fcu1 TAGS (DROP k, \"q\" = 'w2') ACTIVE; COMMIT; $SHOW"
both "7 CREATE OR ALTER makes, then alters" "CREATE OR ALTER USER tmp\$fcu2 PASSWORD 'pw2'; COMMIT; CREATE OR ALTER USER tmp\$fcu2 FIRSTNAME 'Two'; COMMIT; $SHOW"
both "8 RECREATE starts over" "RECREATE USER tmp\$fcu2 PASSWORD 'pw2b'; COMMIT; $SHOW"
both "9 IF NOT EXISTS / IF EXISTS say nothing" "CREATE USER IF NOT EXISTS tmp\$fcu2 PASSWORD 'zz'; DROP USER IF EXISTS tmp\$fcu_none; COMMIT; $SHOW"
both "10 a quoted name, the admin role, the plugin named" "CREATE USER \"tmp\$fcu3\" PASSWORD 'pw3' GRANT ADMIN ROLE USING PLUGIN Srp; COMMIT; $SHOW"
both "11 the admin role taken back" "ALTER USER \"tmp\$fcu3\" REVOKE ADMIN ROLE; COMMIT; $SHOW"
both "12 the server's own user is in SEC\$USERS" "set list on; select sec\$user_name, sec\$active, sec\$admin, sec\$plugin from sec\$users where sec\$user_name = 'SYSDBA';"
both "13 COUNT over SEC\$USERS" "select count(*) from sec\$users where sec\$user_name = 'TMP\$FCU1' and sec\$plugin = 'Srp';"

# THE LOGIN: the user made attaches under its own password...
both "14 a login as the user made" "set list on; select current_user from rdb\$database;" 'tmp$fcu1' pw1
both "15 ...the recreated one under its NEW password" "set list on; select current_user from rdb\$database;" 'tmp$fcu2' pw2b
# ...and not under another, nor the one RECREATE replaced, nor a name nobody has
both "16 a wrong password" "select 1 from rdb\$database;" 'tmp$fcu1' nope
both "17 the password RECREATE replaced" "select 1 from rdb\$database;" 'tmp$fcu2' pw2
both "18 a name nobody has" "select 1 from rdb\$database;" 'tmp$fcu_none' pw1
both "19 an inactive user" "ALTER USER tmp\$fcu1 INACTIVE; COMMIT;" "" "" quiet
both "20 ...does not log in" "select 1 from rdb\$database;" 'tmp$fcu1' pw1
both "21 a password changed" "ALTER USER tmp\$fcu1 ACTIVE PASSWORD 'new1'; COMMIT;" "" "" quiet
both "22 ...is the one that logs in" "set list on; select current_user from rdb\$database;" 'tmp$fcu1' new1
both "23 ...and the old one does not" "select 1 from rdb\$database;" 'tmp$fcu1' pw1

# REVOKE ALL ON ALL: what the suite's user fixture runs before it drops
# a user that was granted anything
PRIVS="select trim(rdb\$user) u, rdb\$privilege p, trim(rdb\$relation_name) o, trim(rdb\$field_name) f, rdb\$object_type t from rdb\$user_privileges where rdb\$user in ('TMP\$FCU4', 'OTHER') order by 1, 3, 2, 4;"
both "26 a user granted on a table, a column, a procedure, a sequence, a role" "CREATE USER tmp\$fcu4 PASSWORD 'pw4'; COMMIT; GRANT SELECT, INSERT ON T TO tmp\$fcu4; GRANT UPDATE (V) ON T TO tmp\$fcu4; GRANT SELECT ON T2 TO tmp\$fcu4 WITH GRANT OPTION; GRANT EXECUTE ON PROCEDURE PR TO tmp\$fcu4; GRANT USAGE ON SEQUENCE G TO tmp\$fcu4; GRANT R1 TO tmp\$fcu4; GRANT SELECT ON T TO OTHER; COMMIT; $PRIVS"
both "27 the granted user reads the table" "select id, v from t;" 'tmp$fcu4' pw4
both "28 REVOKE ALL ON ALL takes every one of them, and only that user's" "REVOKE ALL ON ALL FROM tmp\$fcu4; COMMIT; $PRIVS"
# RECORDED, not converted: for a grantee who holds nothing the engine
# answers a WARNING (`Warning: ALL on ALL is not granted to <n>.`,
# dyn_miss_priv_warning, in the execute's status vector). This server
# sends warnings with a PREPARE only; the statement itself agrees - it
# succeeds and changes nothing - and that is what the cell compares.
NOWARN='^Warning: ALL on ALL is not granted' both "29 ...and of a user who holds nothing, changes nothing" "REVOKE ALL ON ALL FROM tmp\$fcu4; REVOKE ALL ON ALL FROM USER tmp\$fcu_none, OTHER; COMMIT; $PRIVS" "" "" quiet
both "30 the count the fixture asks for" "select count(*) from (select rdb\$user as a from rdb\$user_privileges union all select sec\$user as a from sec\$db_creators) where a = 'TMP\$FCU4';"
both "31 the user, dropped after" "DROP USER tmp\$fcu4; COMMIT;" "" "" quiet

both "24 dropped, and gone" "DROP USER tmp\$fcu1; DROP USER tmp\$fcu2; DROP USER \"tmp\$fcu3\" USING PLUGIN Srp; COMMIT; select count(*) from sec\$users where upper(sec\$user_name) starting with 'TMP\$FCU';"
both "25 a dropped user does not log in" "select 1 from rdb\$database;" 'tmp$fcu1' new1

echo "$CLEAN" | "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$DBE" >/dev/null 2>&1
kill $SRV 2>/dev/null; wait $SRV 2>/dev/null
# the ACLs the revokes rewrote are the engine's to read
ran=$((ran + 1))
v=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "$DBF" 2>&1)
if [ -z "$v" ]; then echo "OK   the engine validates the file the grants and revokes wrote"
else echo "DIFF gfix -v -full: $v"; fail=1; fi
echo "ran $ran checks"
exit $fail
