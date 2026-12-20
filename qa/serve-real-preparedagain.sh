#!/bin/bash
# A STATEMENT PREPARED ONCE AND EXECUTED AGAIN reads the clock, the rows its
# subqueries fold, the session and the transaction of EACH execution. The plan
# held what the prepare had read: a prepared INSERT .. CURRENT_TIMESTAMP
# stored one instant in every row (v0.5.8 and before). A batch the same, a
# message at a time.
#
#   qa/serve-real-preparedagain.sh [port]
#
# Needs the real engine on 3050 and a python with firebird-driver ($FCPY).
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"; FCPY="${FCPY:-}"
ISQL="${ISQL:-isql}"; PORT="${1:-4205}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
if [ -z "$FCPY" ] || ! "$FCPY" -c "import firebird.driver" 2>/dev/null; then
    echo "SKIP python firebird-driver not available (set FCPY to a venv python)"; exit 0
fi
D=/tmp/fbhandson; ENG="$D/preparedagain-eng-$PORT.fdb"; FC="$D/preparedagain-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
"$ISQL" -q -user "$U" -pas "$P" >"$T/build" 2>&1 <<SQL
create database '127.0.0.1/$REAL:$ENG';
create table t (id int); create table l (a timestamp default localtimestamp); create table l1 (id int, a timestamp); create sequence g; commit;
insert into t values (1); insert into l1 values (1, timestamp '2020-01-01'); commit;
create view v as select localtimestamp a from t;
set term ^;
create function f returns timestamp as begin return localtimestamp; end^
create procedure p returns (a timestamp) as begin a = localtimestamp; suspend; end^
create procedure pa (x timestamp) returns (a timestamp) as begin a = x; suspend; end^
create procedure pt (x varchar(60)) returns (a varchar(60)) as begin a = x; suspend; end^
create procedure pi (x timestamp) as begin insert into l values (:x); end^
create procedure pl as begin insert into l values (localtimestamp); end^
commit^
SQL
[ -s "$ENG" ] && [ ! -s "$T/build" ] || { echo "FAIL building the fixture"; head -5 "$T/build"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-preparedagain-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$ENG" "$FC"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
py="$(dirname "$0")/prepared-again.py"
timeout 120 "$FCPY" "$py" "127.0.0.1/$REAL:$ENG" >"$T/e" 2>"$T/e2" & a=$!
timeout 120 "$FCPY" "$py" "127.0.0.1/$PORT:$FC" >"$T/f" 2>"$T/f2"; wait $a
fail=0; ran=0
while IFS= read -r e <&3; do
    IFS= read -r f <&4 || f=""
    ran=$((ran + 1))
    case "$e" in *" ERR "*) echo "FAIL the engine does not answer: $e"; fail=1; continue ;; esac
    if [ "$e" = "$f" ]; then echo "OK   $e"; else echo "DIFF"; echo "     engine: $e"; echo "     fc:     $f"; fail=1; fi
done 3<"$T/e" 4<"$T/f"
[ $ran -eq 52 ] || { echo "FAIL $ran of 52 cases"; tail -3 "$T/e2"; fail=1; }
echo "ran $ran checks"
exit $fail
