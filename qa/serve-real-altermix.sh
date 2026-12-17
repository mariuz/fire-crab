#!/bin/bash
# ONE ALTER TABLE, ANY MIX OF CLAUSES, ONE FORMAT.
#
# The engine takes `ALTER TABLE t ADD D INTEGER, DROP C` - any mix of
# ADD, DROP, ALTER [COLUMN] (TYPE, TO, SET DEFAULT, position) and
# constraint clauses - as one statement under ONE new format version,
# with positions keeping the gaps a DROP leaves (measured on 2182: five
# column-changing statements take a table from format 1 to 6). This
# server took only ADD clauses together and refused every other mix with
# a bare 42000. It now runs each clause's single-clause plan in order on
# one working image (the constraint clauses after the column ones), puts
# the image back if any step fails, and collapses the format versions
# the steps made into one (`ods::ddl::squash_formats`).
#
# A constraint that names a column the same statement drops is the
# engine's error; it stays refused here (section 3).
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-altermix.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4707}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/altermix-eng-$PORT.fdb"; FC="$D/altermix-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE A1 (ID INTEGER NOT NULL, B VARCHAR(5), C INTEGER);
INSERT INTO A1 VALUES (1, 'x', 10);
CREATE TABLE A2 (ID INTEGER NOT NULL, B VARCHAR(5), C INTEGER, D INTEGER);
ALTER TABLE A2 ADD CONSTRAINT PK_A2 PRIMARY KEY (ID);
INSERT INTO A2 VALUES (1, 'x', 10, 20);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/altermix-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/altermix-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-altermix-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/altermix-build-$PORT.log"' EXIT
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
# both refuse, the engine with its reason and this server bare: the
# STATE after must still agree (the next `both` cell reads it)
refused() { # <label> <script>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *"Statement failed"*) ;; *) echo "FAIL $1 - the engine answers [$e]"; fail=1; return ;; esac
    case "$c" in *"Statement failed"*) echo "OK   refused on both: $1" ;; *) echo "DIFF $1 answered here: [$c]"; fail=1 ;; esac
}
FMT="SELECT F.RDB\$FORMAT FROM RDB\$FORMATS F JOIN RDB\$RELATIONS R ON R.RDB\$RELATION_ID = F.RDB\$RELATION_ID WHERE R.RDB\$RELATION_NAME = 'A1' ORDER BY 1;"
POS="SELECT RF.RDB\$FIELD_NAME, RF.RDB\$FIELD_POSITION FROM RDB\$RELATION_FIELDS RF WHERE RF.RDB\$RELATION_NAME = 'A1' ORDER BY 2;"

echo "--- 1 mixes that answer: one format per statement, positions with gaps"
both "1 ADD beside DROP" "ALTER TABLE A1 ADD D INTEGER, DROP C; COMMIT; SELECT * FROM A1; $FMT" "ID B D|1 x <null>"
both "1 ADD with a DEFAULT beside ALTER TYPE" "ALTER TABLE A1 ADD E VARCHAR(3) DEFAULT 'q', ALTER B TYPE VARCHAR(8); COMMIT; SELECT * FROM A1; $FMT"
both "1 DROP beside ADD CONSTRAINT PRIMARY KEY: positions keep the gaps" "ALTER TABLE A1 DROP D, ADD CONSTRAINT PK_A1 PRIMARY KEY (ID); COMMIT; $POS $FMT" "E 4"
both "1 a rename beside ADD" "ALTER TABLE A1 ALTER COLUMN B TO BB, ADD F INTEGER; COMMIT; SELECT * FROM A1; $FMT"
both "1 ADD then SET DEFAULT on the column it adds" "ALTER TABLE A1 ADD G INTEGER, ALTER G SET DEFAULT 5; COMMIT; INSERT INTO A1 (ID, BB, G) VALUES (2, 'y', DEFAULT); SELECT * FROM A1 ORDER BY ID; $FMT"
both "1 constraints only (no new format)" "ALTER TABLE A1 ADD CONSTRAINT U1 UNIQUE (BB), DROP CONSTRAINT PK_A1; COMMIT; SELECT RDB\$CONSTRAINT_NAME, RDB\$CONSTRAINT_TYPE FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A1' ORDER BY 1; $FMT"

echo "--- 2 a step that fails takes the whole statement back"
both "2 DROP C then ADD C again" "ALTER TABLE A2 DROP C, ADD C VARCHAR(3); COMMIT; SELECT * FROM A2;" "ID B D C|1 x 20 <null>"
both "2 ADD NOT NULL over a row: the engine's 22006, nothing added" "ALTER TABLE A2 ADD K INTEGER NOT NULL, DROP D; COMMIT; SELECT * FROM A2; SELECT RDB\$FORMAT FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'A2';" "Cannot make field"
both "2 a DROP of a column that is not there: DYN 176 names it" "ALTER TABLE A2 ADD H INTEGER, DROP NOSUCH;" "column \"NOSUCH\" does not exist in table/view"
both "2 ...a DROP CONSTRAINT of one: DYN 130" "ALTER TABLE A2 ADD H2 INTEGER, DROP CONSTRAINT NOSUCH;" "CONSTRAINT NOSUCH does not exist."
both "2 ...and H was not added" "COMMIT; SELECT * FROM A2;"

echo "--- 3 a constraint over a column the statement drops: the engine's error, refused here"
refused "3 ADD CONSTRAINT CHECK over a dropped column" "ALTER TABLE A2 ADD CONSTRAINT CK_D CHECK (D > 0), DROP D;"
refused "3 DROP CONSTRAINT beside a DROP of its column" "ALTER TABLE A2 DROP CONSTRAINT PK_A2, DROP ID;"
both "3 ...the table as it was" "COMMIT; SELECT * FROM A2; SELECT RDB\$FORMAT FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'A2';"
both "3 TYPE then rename of one column" "ALTER TABLE A2 ALTER B TYPE VARCHAR(10), ALTER B TO B2; COMMIT; SELECT * FROM A2; SELECT RDB\$FORMAT FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'A2';"

# THE MISSING NAME, BY THE ENGINE'S OWN VECTOR (measured on 2182): DYN
# 176 quotes the column for a DROP, a retype, a default and a position,
# and leaves it bare for a NOT NULL change; DYN 130 for a constraint.
# This server had answered all of them with a bare 42000.
echo "--- 4 a column or constraint the table does not have"
both "4 DROP / ALTER TYPE / SET DEFAULT / POSITION of a missing column" "ALTER TABLE A2 DROP NOSUCH;
ALTER TABLE A2 ALTER NOSUCH TYPE INTEGER;
ALTER TABLE A2 ALTER NOSUCH SET DEFAULT 1;
ALTER TABLE A2 ALTER NOSUCH POSITION 1;" "column \"NOSUCH\" does not exist in table/view \"PUBLIC\".\"A2\""
both "4 SET / DROP NOT NULL of a missing column (named bare)" "ALTER TABLE A2 ALTER NOSUCH SET NOT NULL;
ALTER TABLE A2 ALTER NOSUCH DROP NOT NULL;" "column NOSUCH does not exist"
both "4 DROP CONSTRAINT of a missing constraint" "ALTER TABLE A2 DROP CONSTRAINT NOSUCH;" "CONSTRAINT NOSUCH does not exist."

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "altermix: $ran cells"
if [ "$ran" -lt 19 ]; then
    echo "DIFF only $ran checks ran (expected at least 19) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
