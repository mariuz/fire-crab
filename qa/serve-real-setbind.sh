#!/bin/bash
# SET BIND OF <type> TO <type>.
#
# The session's coercion rules for output messages (jrd/Coercion.cpp):
# a column whose described type a rule names is described, and sent, as
# the rule's target. Measured on 2182:
# - LEGACY: DECFLOAT is DOUBLE, a zoned TIMESTAMP / TIME the plain one in
#   the session zone, INT128 BIGINT (its scale kept), BOOLEAN CHAR(5);
# - CHAR without a length is the source's text width (DSC_string_length,
#   the scale zeroed first: TIMESTAMP WITH TIME ZONE 58, TIME WITH TIME
#   ZONE 46, DECFLOAT(16) 23, INT128 47, NUMERIC(18,2) 20), CHARACTER
#   SET NONE;
# - the newest rule naming the column wins; TIMESTAMP WITH TIME ZONE and
#   TIME WITH TIME ZONE each name only their own type, `TIME ZONE` both,
#   a bare DECFLOAT both widths; NATIVE takes the rule back.
# fire-crab refused every SET BIND. The rules now change the describe;
# the row follows, converted to what the client then declares (the
# output-coercion path, a zoned value to TIMESTAMP / TIME new with it).
# Output only: an input parameter is not coerced yet.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-setbind.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4806}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/setbind-eng-$PORT.fdb"; FC="$D/setbind-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (X INT, Y INT, Z INT);
COMMIT;
INSERT INTO T VALUES (1, 2, 3);
INSERT INTO T VALUES (1, 5, 0);
INSERT INTO T VALUES (2, 7, 9);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/setbind-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/setbind-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-setbind-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/setbind-build-$PORT.log"' EXIT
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

echo "--- 1 DECFLOAT, INT128, NUMERIC, BOOLEAN and the zoned types, bound"
both "1 LEGACY, CHAR, CHAR(n), VARCHAR(n), DOUBLE PRECISION, NUMERIC(18[,s]), TIMESTAMP / TIME, NATIVE" "set sqlda_display on;
set bind of decfloat to double precision;
select cast(1.5 as decfloat(16)) a, cast(2 as decfloat(34)) b from rdb\$database;
set bind of decfloat to legacy;
select cast(1.5 as decfloat(16)) a from rdb\$database;
set bind of decfloat to char;
select cast(1.5 as decfloat(16)) a from rdb\$database;
set bind of decfloat to native;
set bind of numeric(38) to numeric(18);
select cast(12.34 as numeric(38,2)) a, cast(5 as int128) b from rdb\$database;
set bind of int128 to legacy;
select cast(5 as int128) b from rdb\$database;
set bind of time zone to legacy;
select timestamp '2020-01-02 10:00 +02:00' t, time '10:00 +02:00' u from rdb\$database;
set bind of boolean to legacy;
select true b from rdb\$database;
set bind of bigint to double precision;
select cast(7 as bigint) b from rdb\$database;
set bind of timestamp with time zone to char;
select timestamp '2020-01-02 10:00:01.5 +02:00' t, timestamp '2020-01-02 10:00 Europe/Bucharest' u from rdb\$database;
set bind of time with time zone to char;
select time '10:00:01 +02:00' t from rdb\$database;
set bind of timestamp with time zone to varchar(128);
select timestamp '2020-01-02 10:00 +02:00' t from rdb\$database;
set bind of timestamp with time zone to timestamp without time zone;
set bind of time with time zone to time without time zone;
select timestamp '2020-01-02 10:00 +02:00' t, time '10:00 +02:00' u from rdb\$database;
set bind of timestamp with time zone to native;
select timestamp '2020-01-02 10:00 +02:00' t from rdb\$database;
set bind of time zone to legacy;
set bind of timestamp with time zone to legacy;
select timestamp '2020-01-02 10:00 +05:00' t, time '10:00 -03:00' u from rdb\$database;
set bind of decfloat to numeric(18,4);
select cast(1.23456 as decfloat(34)) d from rdb\$database;
set bind of int128 to char;
select cast(-5 as int128) a, cast(12.5 as numeric(38,1)) b from rdb\$database;
set bind of boolean to char(5);
select false b from rdb\$database;
set bind of decfloat to native;
select cast(2 as decfloat(16)) d from rdb\$database;
set sqlda_display on;
select cast(1.5 as decfloat(16)) a, timestamp '2020-01-02 10:00 +05:00' t from rdb\$database;" "sqltype: 480 DOUBLE"

echo "--- 2 which rule matches which column: the newest that names it"
both "2 TIMESTAMP WITH TIME ZONE vs TIME WITH TIME ZONE vs TIME ZONE, DECFLOAT vs DECFLOAT(16), NUMERIC(18,2) vs BIGINT" "set sqlda_display on;
set bind of timestamp with time zone to char;
select timestamp '2020-01-02 10:00 +05:00' t, time '10:00 -03:00' u from rdb\$database;
set bind of timestamp with time zone to native;
set bind of time with time zone to legacy;
select timestamp '2020-01-02 10:00 +05:00' t, time '10:00 -03:00' u from rdb\$database;
set bind of time with time zone to native;
set bind of time zone to char;
select timestamp '2020-01-02 10:00 +05:00' t, time '10:00 -03:00' u from rdb\$database;
set bind of timestamp with time zone to timestamp;
select timestamp '2020-01-02 10:00 +05:00' t, time '10:00 -03:00' u from rdb\$database;
set bind of decfloat(16) to char;
set bind of decfloat to double precision;
select cast(1 as decfloat(16)) a, cast(1 as decfloat(34)) b from rdb\$database;
set bind of numeric(18,2) to char;
select cast(1.5 as numeric(18,2)) a, cast(7 as bigint) b from rdb\$database;
" "len: 46 charset: 0"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "setbind: $ran cells"
if [ "$ran" -lt 3 ]; then
    echo "DIFF only $ran checks ran (expected at least 3) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
