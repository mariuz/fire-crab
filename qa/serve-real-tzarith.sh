#!/bin/bash
# ARITHMETIC OVER A DECFLOAT(16) AND OVER A ZONED TIME, beside the engine.
#
# A DECFLOAT(16) with any other number is DECFLOAT(34): `D / 3` had 16 digits
# where the engine has 34, and what was computed from it went on from the
# shorter value. Two DECFLOAT(16)s are described DECFLOAT(16), and keep 34
# digits until they are sent: `D / G * G` is 10.00000000000000.
#
# A WITH TIME ZONE value plus or minus a number moves on its UTC instant and
# keeps its zone (addTimeStamp, addSqlTime): a day after 01:30 in Berlin on the
# day the clocks change is 02:30. It was refused.
#
#   qa/serve-real-tzarith.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4176}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/tzarith-eng.fdb"; FC="$D/tzarith-fc.fdb"; LOG="/tmp/fc-serve-tzarith-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int, s smallint, x int, b bigint, h int128, n numeric(9,2), d decfloat(16), g decfloat(16), e decfloat(34), f double precision, r float,
  dt date, tm time, ts timestamp, tz timestamp with time zone, tt time with time zone);
commit;
insert into t values (1, 3, 3, 3, 3, 3, 10, 3, 10, 0.25, 0.5, date '2026-01-02', time '23:59:50', timestamp '2026-01-02 03:04:05', timestamp '2026-01-02 03:04:05.6789 UTC', time '10:11:12 UTC');
insert into t values (2, 7, 7, 7, 7, 7.5, 1.234567890123456, 7, 1, -1.75, 2.5, date '2024-02-28', time '00:00:01', null, timestamp '2026-03-29 01:30:00 Europe/Berlin', time '23:59:59 +02:00');
insert into t values (3, 1, null, 1, 1, 1, null, 1, 1, null, null, null, null, null, null, null);
commit;
SQL
)
[ -z "$built" ] && [ -f "$ENG" ] || { echo "FAIL building the fixture: $built"; exit 1; }
cp "$ENG" "$FC" && chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 50 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
ask() { printf 'set sqlda_display on;\nset list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -vE '^ *(:|INPUT|OUTPUT|$)'; }
same() { # <label> <sql>: type, values and errors alike
    local e f; ran=$((ran + 1))
    e=$(ask "127.0.0.1/3050:$ENG" "$2"); f=$(ask "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1"; else echo "DIFF $1"; printf '     engine: %s\n     fc:     %s\n' "${e//$'\n'/ | }" "${f//$'\n'/ | }"; fail=1; fi
}
every() { for e in "$@"; do same "$e" "select $e q from t order by id;"; done; }

echo "-- a DECFLOAT(16) beside another number --"
every "d / s" "d / x" "d / b" "d / h" "d / n" "d / e" "d / 3" "d / 2.5" "x / d" "n / d" "3 / d" "d * n" "d * x" "d + n" "d - x" "-(d / 3)" "abs(d / 3)" "coalesce(d / 3, 0)" "cast(d / 3 as decfloat(16))" "cast(d / 3 as varchar(50))"
echo "-- two of them: sent short, computed long --"
every "d / g" "d / g * 3" "(d / g) * g" "d / g + x" "d / g - d / g" "(d / g) / g" "d * g / 7" "cast(d / g as decfloat(34))" "cast(d / g as varchar(50))" "coalesce(d / g, d)"
same "where d / 3 > a 16-digit bound" "select id from t where d / 3 > 3.3333333333333333 order by id;"
echo "-- a zoned timestamp and days --"
every "tz + 1" "1 + tz" "tz - 1" "tz + 0.5" "tz - 1.25" "tz + n" "tz + s" "tz + b" "tz + h" "tz + x" "tz + cast(null as int)" "tz + 1 - 1" "tz + 1 - tz" "cast(tz + 1 as date)" "cast(tz + 1 as varchar(60))" "(tz + 1) at time zone '+03:00'" "extract(timezone_hour from tz + 1)" "coalesce(tz + 1, tz)"
echo "-- a zoned time and seconds --"
every "tt + 1" "1 + tt" "tt - 1" "tt + 0.5" "tt + 86400" "tt - 40000"
echo "-- moved by a double or a DECFLOAT, zoned or not --"
for w in ts tz dt tm tt; do every "$w + f" "$w - f" "f + $w" "$w + r" "$w + d" "$w - d" "d + $w" "$w + e" "$w + n"; done
every "ts + 0.25e0" "ts + f * 2" "ts + sqrt(4)" "ts + d / 4" "cast(ts + f as varchar(40))" "coalesce(tz + f, tz)"
same "where ts + f > .." "select id from t where ts + f > timestamp '2026-01-02 04:00:00';"
same "order by dt + d" "select id from t where dt is not null order by dt + d desc;"
echo "-- and where else they stand --"
same "max(tz + 1)" "select max(tz + 1) q from t;"
same "where tz + 1 > .." "select id from t where tz + 1 > timestamp '2026-01-03 00:00:00 UTC' order by id;"
same "order by tz - 1" "select id from t where tz is not null order by tz - 1 desc;"
same "now + 1 - now" "select current_timestamp + 1 - current_timestamp q from rdb\$database;"
same "update t set tz = tz + 1" "update t set tz = tz + 1, tt = tt - 1; select tz, tt from t order by id; rollback;"
same "a plain timestamp still" "select ts + 1 q, ts - 0.25 r from t order by id;"
echo "-- out of range --"
ran=$((ran + 1)); q="select tz + 100000000 q from t where id = 1;"
e=$(ask "127.0.0.1/3050:$ENG" "$q"); f=$(ask "127.0.0.1/$PORT:$FC" "$q")
if [ "$e" = "$f" ] && [[ "$e" == *22008* ]]; then echo "OK   tz + 100000000 is 22008"; else echo "DIFF tz + 100000000: engine [$e] fc [$f]"; fail=1; fi

echo "-- beside a NULL literal: no answer on either side --"
for w in "ts + null" "null + tz" "dt + null" "tt + null"; do
    ran=$((ran + 1)); q="select $w q from t;"
    e=$(ask "127.0.0.1/3050:$ENG" "$q"); f=$(ask "127.0.0.1/$PORT:$FC" "$q")
    if [[ "$e" == *42000* && "$f" == *42000* ]]; then echo "OK   $w is refused"; else echo "DIFF $w: engine [$e] fc [$f]"; fail=1; fi
done

echo "ran $ran checks"
exit $fail
