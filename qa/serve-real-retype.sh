#!/bin/bash
# A RETYPE THE ENGINE REFUSES IS REFUSED WITH ITS REASON.
#
# `ALTER TABLE .. ALTER [COLUMN] c TYPE t` is checked by the engine's
# AlterDomainNode::checkUpdate (DdlNodes.epp) by the two DTYPES first:
# DYN 209 *Cannot change datatype for "C". Conversion from base type @2
# to @3 is not supported.* for a pair it does not convert (INTEGER to
# SMALLINT, DATE to TIME, BOOLEAN to INTEGER ..), DYN 210 *.. from a
# character type to a non-character type.* for text into anything else;
# a column of a PRIMARY KEY / UNIQUE / FOREIGN KEY index is JRD 218
# *Cannot update index segment used by an Integrity Constraint*. This
# server refused each with a bare 42000. A retype the engine ACCEPTS and
# this server does not (a number into a wide enough VARCHAR) stays bare.
#
#   qa/serve-real-retype.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4691}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/retype-eng-$PORT.fdb"; FC="$D/retype-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE RT (ID INTEGER NOT NULL PRIMARY KEY, I INTEGER, J INTEGER, S VARCHAR(5), S2 VARCHAR(5), D DATE, T TIME, B BOOLEAN, W SMALLINT);
CREATE INDEX RT_I ON RT (I);
CREATE INDEX RT_S ON RT (S);
INSERT INTO RT VALUES (1, 10, 11, 'a', 'b', DATE '2020-01-02', TIME '10:00:00', TRUE, 5);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/retype-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/retype-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-retype-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/retype-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <sql> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-90)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}

echo "--- 1 DYN 209: a base-type pair the engine does not convert"
both "1 INTEGER to SMALLINT (an indexed column)" "ALTER TABLE RT ALTER COLUMN I TYPE SMALLINT;" "Conversion from base type INTEGER to SMALLINT"
both "1 INTEGER to DATE" "ALTER TABLE RT ALTER COLUMN J TYPE DATE;" "INTEGER to DATE"
both "1 DATE to TIME, TIME to DATE" "ALTER TABLE RT ALTER COLUMN D TYPE TIME;
ALTER TABLE RT ALTER COLUMN T TYPE DATE;" "TIME to DATE"
both "1 BOOLEAN to INTEGER" "ALTER TABLE RT ALTER COLUMN B TYPE INTEGER;" "BOOLEAN to INTEGER"
echo "--- 2 DYN 210: text into a non-text type"
both "2 VARCHAR to INTEGER (an indexed column), to DATE, to BOOLEAN" "ALTER TABLE RT ALTER COLUMN S TYPE INTEGER;
ALTER TABLE RT ALTER COLUMN S2 TYPE DATE;
ALTER TABLE RT ALTER COLUMN S2 TYPE BOOLEAN;" "from a character type to a non-character type"
echo "--- 3 JRD 218: a column of the primary key"
both "3 the PRIMARY KEY column to BIGINT" "ALTER TABLE RT ALTER COLUMN ID TYPE BIGINT;" "Cannot update index segment used by an Integrity Constraint"
echo "--- 4 what both accept still lands"
both "4 SMALLINT to INTEGER, VARCHAR(5) to VARCHAR(20) over an index, read back" "ALTER TABLE RT ALTER COLUMN W TYPE INTEGER;
ALTER TABLE RT ALTER COLUMN S TYPE VARCHAR(20);
COMMIT;
INSERT INTO RT (ID, W, S) VALUES (2, 100000, 'a longer string');
SELECT ID, W, S FROM RT WHERE S = 'a longer string';
SELECT ID FROM RT WHERE I = 10;" "2 100000 a longer string"

echo "retype: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
