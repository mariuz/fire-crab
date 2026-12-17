#!/bin/bash
# A TEXT TYPE WRITTEN WITHOUT A LENGTH, and the CREATE DOMAIN spellings the
# TODO listed as refused.
#
# Measured on 2182: `VARCHAR`, `CHAR VARYING`, `CHARACTER VARYING`, `NCHAR
# VARYING` and `NATIONAL CHAR VARYING` without a length are 255
# characters - in a domain, a table column and a CAST alike - and `CHAR`
# without one is CHAR(1). This server refused them all, and an unsized
# `VARCHAR` domain answered *Token unknown*, which the engine does not
# raise ([size_unsized_varying], [parse_cast_target]). A DATE BETWEEN in a
# domain CHECK and DECFLOAT / INT128 defaults past INT64 are controls:
# they answer.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-unsized.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4797}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/unsized-eng-$PORT.fdb"; FC="$D/unsized-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
INSERT INTO S1 VALUES (1, 'a');
INSERT INTO S1 VALUES (2, 'b');
INSERT INTO S1 VALUES (9, 'z');
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/unsized-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/unsized-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-unsized-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/unsized-build-$PORT.log"' EXIT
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

echo "--- 1 an unsized varying type is 255 characters"
both "1 five spellings as domains, one with a set" "CREATE DOMAIN DV1 AS CHAR VARYING;
CREATE DOMAIN DV4 AS VARCHAR;
CREATE DOMAIN DV5 AS CHARACTER VARYING;
CREATE DOMAIN DV6 AS NCHAR VARYING;
CREATE DOMAIN DV7 AS NATIONAL CHAR VARYING;
CREATE DOMAIN DV8 AS CHAR VARYING CHARACTER SET UTF8;
COMMIT;
SELECT RDB\$FIELD_NAME, RDB\$FIELD_TYPE, RDB\$FIELD_LENGTH, RDB\$CHARACTER_LENGTH, RDB\$CHARACTER_SET_ID FROM RDB\$FIELDS WHERE RDB\$FIELD_NAME STARTING 'DV' ORDER BY 1;" "DV8 37 1020 255 4"
both "1 table columns" "CREATE TABLE TV (A CHAR VARYING, B CHARACTER VARYING, C VARCHAR);
COMMIT;
SELECT F.RDB\$FIELD_LENGTH, F.RDB\$CHARACTER_LENGTH FROM RDB\$RELATION_FIELDS R JOIN RDB\$FIELDS F ON F.RDB\$FIELD_NAME = R.RDB\$FIELD_SOURCE WHERE R.RDB\$RELATION_NAME = 'TV' ORDER BY R.RDB\$FIELD_POSITION;"
both "1 CASTs and their describe; CHAR alone is CHAR(1)" "SET SQLDA_DISPLAY ON;
SELECT CAST('abc' AS VARCHAR) A, CAST('x' AS CHARACTER VARYING CHARACTER SET UTF8) B, CAST('y' AS CHAR VARYING(3)) C FROM RDB\$DATABASE;
SET SQLDA_DISPLAY OFF;
SELECT CAST('abc' AS CHAR) FROM RDB\$DATABASE;" "expected length 1, actual 3"

echo "--- 2 controls: the domain spellings that answer"
both "2 a DATE BETWEEN check, DECFLOAT and INT128 defaults past INT64" "CREATE DOMAIN DD1 AS DATE CHECK (VALUE BETWEEN DATE '2000-01-01' AND DATE '2030-12-31');
CREATE DOMAIN DF1 AS DECFLOAT(34) DEFAULT 12345678901234567890123;
CREATE DOMAIN DI1 AS INT128 DEFAULT 123456789012345678901234567890;
CREATE TABLE TD (A DD1, B DF1, C DI1);
INSERT INTO TD (A) VALUES (DATE '2020-01-01');
INSERT INTO TD (A) VALUES (DATE '1990-01-01');
SELECT * FROM TD;" "123456789012345678901234567890"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "unsized: $ran cells"
if [ "$ran" -lt 5 ]; then
    echo "DIFF only $ran checks ran (expected at least 5) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
