#!/bin/bash
# ONE REQUEST, ONE INSTANT: every clock keyword a statement reads - and the
# routines it runs - is the moment the request began; 'now' is the clock itself. Slow work
# stands between two readings in each cell, so a clock read twice shows. Two
# readings are asked to DIFFER, not to grow: a system clock can be set back.
# The answers are differences and comparisons, never a time.
#
#   qa/serve-real-requestclock.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4203}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; ENG="$D/requestclock-eng-$PORT.fdb"; FC="$D/requestclock-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
{ echo "create database '127.0.0.1/$REAL:$ENG';"
  cat <<'SQL'
create table t (id int, a timestamp, b timestamp default current_timestamp, c timestamp); commit;
set term ^;
create function slow returns int as declare i int = 0; begin while (i < 60000) do i = i + 1; return 0; end^
create function ts returns timestamp as begin return cast('now' as timestamp); end^
create procedure two returns (d numeric(18, 9)) as declare a timestamp; declare i int = 0; begin a = current_timestamp; while (i < 60000) do i = i + 1; d = cast(current_timestamp as timestamp) - a; suspend; end^
create procedure nowtwice returns (d numeric(18, 9)) as declare a timestamp; declare i int = 0; begin a = cast('now' as timestamp); while (i < 60000) do i = i + 1; d = cast('now' as timestamp) - a; suspend; end^
create procedure rowsof returns (a timestamp) as declare i int = 0; declare r int = 0; begin while (r < 3) do begin i = 0; while (i < 30000) do i = i + 1; a = localtimestamp; r = r + 1; suspend; end end^
create procedure inner_es returns (later smallint) as declare a timestamp; declare b timestamp; declare i int = 0; begin a = localtimestamp; while (i < 60000) do i = i + 1; execute statement 'select localtimestamp from rdb$database' into b; later = iif(b <> a, 1, 0); suspend; end^
commit^
SQL
} | "$ISQL" -q -user "$U" -pas "$P" >"$T/build" 2>&1
[ -s "$ENG" ] && [ ! -s "$T/build" ] || { echo "FAIL building the fixture"; head -5 "$T/build"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-requestclock-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$ENG" "$FC"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0; ran=0
ask() { printf 'set heading off;\n%s\n' "$2" | timeout 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | sed 's/  */ /g; s/^ //; s/ $//' | grep -v '^$' | paste -sd'|'; }
same() { # <label> <sql>
    local e f; ran=$((ran + 1)); e=$(ask "127.0.0.1/$REAL:$ENG" "$2"); f=$(ask "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1 [$e]"; else echo "DIFF $1"; echo "     engine: $e"; echo "     fc:     $f"; fail=1; fi
}
DB='from rdb$database'
same "two readings around slow work" "select iif(a = b, 'one', 'two') from (select current_timestamp a, slow() s, current_timestamp b $DB);"
same "current_timestamp + 1 - current_timestamp" "select current_timestamp + 1 - current_timestamp $DB;"
same "the two kinds of clock" "select iif(cast(current_timestamp as timestamp) = localtimestamp, 'one', 'two') $DB;"
same "'now' and the clock" "select iif(abs(datediff(second from localtimestamp to cast('now' as timestamp))) < 30, 'near', 'far') $DB;"
same "'now' after slow work, read before the clock" "set term ^; execute block returns (d varchar(9)) as declare a timestamp; declare i int = 0; begin while (i < 60000) do i = i + 1; a = cast('now' as timestamp); d = iif(a <> localtimestamp, 'another', 'the same'); suspend; end^"
same "a function's clock is its caller's" "select iif(slow() = 0 and ts() = localtimestamp, 'one', 'two') $DB;"
same "a procedure, one request" "select d from two;"
same "'now' twice in a procedure" "select iif(d <> 0, 'moves', 'stands') from nowtwice;"
same "the rows of a selectable procedure" "select count(distinct a) from rowsof;"
same "a procedure's clock is its caller's" "select count(*) from rowsof where a = localtimestamp;"
same "a statement of its own has its own" "select later from inner_es;"
same "a default and a value" "insert into t (id, a) values (1, localtimestamp); select iif(a = b, 'one', 'two') from t; rollback;"
same "the rows of one insert" "insert into t (id, a) select 1, localtimestamp from rdb\$types rows 5; select count(distinct a), count(distinct b) from t; rollback;"
same "two statements differ" "insert into t (id, a) values (1, localtimestamp); select count(*) from two; insert into t (id, a) values (2, localtimestamp); select count(distinct a) from t; rollback;"
same "a block" "set term ^; execute block returns (d numeric(18, 9)) as declare a timestamp; declare i int = 0; begin a = localtimestamp; while (i < 60000) do i = i + 1; d = localtimestamp - a; suspend; end^"
echo "ran $ran checks"
exit $fail
