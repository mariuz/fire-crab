#!/bin/bash
# A CHARACTER SET OR COLLATION THAT IS NOT THERE, IN DDL AND IN A QUERY;
# AND A NAMED INLINE NOT NULL.
#
# Measured on 2182, each answered a bare 42000 here:
# - a column or domain over `CHARACTER SET <none>` - -204 *Data type
#   unknown* / *CHARACTER SET @1 is not defined* (HY004); `COLLATE` on a
#   type that is no text - *Invalid use of CHARACTER SET or COLLATE*;
#   `COLLATE <not the set's>` - *COLLATION @1 for CHARACTER SET @2 is not
#   defined* (22021), SYSTEM for a built-in of another set. CREATE TABLE
#   and ALTER TABLE ADD wrap it in *unsuccessful metadata update*, CREATE
#   DOMAIN in its own *failed* item alone ([ddl_charset_plan]);
# - a CREATE TABLE failing so leaves spent what the columns BEFORE it
#   drew (domains, inline constraint names); ALTER TABLE ADD nothing;
# - an introducer naming no set - -504 *CHARACTER SET @1 is not defined*
#   (2C000);
# - `A INTEGER CONSTRAINT N1 NOT NULL` names the NOT NULL row N1 (no
#   INTEG_<n> drawn); this server refused it.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-ddlcharset.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4793}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/ddlcharset-eng-$PORT.fdb"; FC="$D/ddlcharset-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
CREATE DOMAIN D0 AS INTEGER;
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/ddlcharset-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/ddlcharset-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-ddlcharset-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/ddlcharset-build-$PORT.log"' EXIT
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

echo "--- 1 CREATE TABLE, ALTER TABLE ADD, CREATE DOMAIN"
both "1 CREATE TABLE: an unknown set, COLLATE on an INTEGER" "CREATE TABLE U5 (A VARCHAR(5) CHARACTER SET NOSUCHCS);
CREATE TABLE U4 (A INTEGER COLLATE NOSUCHCOLL);" "-Invalid use of CHARACTER SET or COLLATE"
both "1 CREATE TABLE: an unknown collation, another set's" "CREATE TABLE U6 (A VARCHAR(5) COLLATE NOSUCHCOLL);
CREATE TABLE U7 (A VARCHAR(5) CHARACTER SET UTF8 COLLATE WIN1250);" "COLLATION \"SYSTEM\".\"WIN1250\" for CHARACTER SET \"SYSTEM\".\"UTF8\" is not defined"
both "1 ALTER TABLE ADD" "ALTER TABLE S1 ADD Q VARCHAR(5) CHARACTER SET NOSUCHCS;
ALTER TABLE S1 ADD Q2 VARCHAR(5) COLLATE NOSUCHCOLL;" "-ALTER TABLE \"PUBLIC\".\"S1\" failed"
both "1 CREATE DOMAIN" "CREATE DOMAIN D4 AS VARCHAR(5) CHARACTER SET NOSUCHCS;
CREATE DOMAIN D5 AS INTEGER COLLATE NOSUCHCOLL;
CREATE DOMAIN D6 AS VARCHAR(5) COLLATE NOSUCHCOLL;" "CREATE DOMAIN \"PUBLIC\".\"D6\" failed"

echo "--- 2 in a query"
both "2 a CAST, a COLLATE, an introducer" "SELECT CAST('a' AS VARCHAR(5) CHARACTER SET NOSUCHCS) FROM RDB\$DATABASE;
SELECT 'a' COLLATE NOSUCHCOLL FROM RDB\$DATABASE;
SELECT _NOSUCHCS 'a' FROM RDB\$DATABASE;" "-SQL error code = -504"
both "2 a real introducer still reads" "SELECT _WIN1252 'a' || _UTF8 'b' AS T FROM RDB\$DATABASE;" "T|ab"

echo "--- 3 what a failed CREATE TABLE leaves spent"
both "3 a first column draws nothing, a later one the columns before" "CREATE TABLE U8 (A INTEGER, B VARCHAR(5) CHARACTER SET NOSUCHCS);
CREATE TABLE U9 (A INTEGER);
COMMIT;
SELECT RDB\$FIELD_SOURCE FROM RDB\$RELATION_FIELDS WHERE RDB\$RELATION_NAME = 'U9';"
both "3 ...an inline NOT NULL's INTEG_<n> too; ALTER ADD nothing" "CREATE TABLE U11 (A INTEGER NOT NULL, B INTEGER COLLATE X);
ALTER TABLE S1 ADD Q VARCHAR(5) COLLATE NOSUCHCOLL;
CREATE TABLE U13 (A INTEGER NOT NULL);
COMMIT;
SELECT R.RDB\$CONSTRAINT_NAME, F.RDB\$FIELD_SOURCE FROM RDB\$RELATION_CONSTRAINTS R, RDB\$RELATION_FIELDS F WHERE R.RDB\$RELATION_NAME = 'U13' AND F.RDB\$RELATION_NAME = 'U13';"

echo "--- 4 a named inline NOT NULL"
both "4 CREATE TABLE and ALTER TABLE ADD name it" "CREATE TABLE U12 (A INTEGER CONSTRAINT N1 NOT NULL, B INTEGER NOT NULL);
ALTER TABLE U12 ADD C INTEGER DEFAULT 0 CONSTRAINT N2 NOT NULL;
COMMIT;
SELECT RDB\$CONSTRAINT_NAME, RDB\$CONSTRAINT_TYPE FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'U12' ORDER BY 1;
SELECT RDB\$CONSTRAINT_NAME, RDB\$TRIGGER_NAME FROM RDB\$CHECK_CONSTRAINTS WHERE RDB\$CONSTRAINT_NAME STARTING 'N' ORDER BY 1;" "N2 C"
both "4 ...and it holds" "INSERT INTO U12 (A, B) VALUES (NULL, 1);
INSERT INTO U12 (A, B) VALUES (1, 1);
SELECT * FROM U12;" "1 1 0"

echo "--- 5 an introduced literal is named CONSTANT"
both "5 _UTF8, _WIN1252, _OCTETS text: name and value; described; in a derived table and a WHERE" "SELECT _UTF8 'abc' FROM RDB\$DATABASE;
SELECT _WIN1252 'abc', _OCTETS 'ab' FROM RDB\$DATABASE;
SELECT _OCTETS 'a''b', CHAR_LENGTH(_OCTETS 'xyz') FROM RDB\$DATABASE;
SET SQLDA_DISPLAY ON;
SELECT _UTF8 'abc' FROM RDB\$DATABASE;
SET SQLDA_DISPLAY OFF;
SELECT X FROM (SELECT _UTF8 'q' X FROM RDB\$DATABASE);
SELECT _UTF8 'a' || 'b' FROM RDB\$DATABASE;" "name: CONSTANT alias: CONSTANT"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "ddlcharset: $ran cells"
if [ "$ran" -lt 12 ]; then
    echo "DIFF only $ran checks ran (expected at least 12) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
