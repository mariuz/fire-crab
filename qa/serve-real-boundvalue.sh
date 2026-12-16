#!/bin/bash
# A BODY'S VALUE PLANNED ONCE, ITS VARIABLES BOUND - and the client
# statement shape that makes it possible.
#
# A PSQL value the body's arithmetic grammar cannot hold (a built-in
# function, a CASE, ..) is answered by the planner as `SELECT <value> FROM
# RDB$DATABASE`, with every variable written into the text as a literal -
# planned again at every evaluation, since the literal changes: a
# 10000-step `A = A + MOD(I, 7)` loop was 358 ms (the engine's 2.5).
# Where every variable the value reads is a declared SMALLINT / INTEGER /
# BIGINT holding an integer or NULL, it is spelled `CAST(? AS <its type>)`
# now, planned once per text and bound per step (eval_raw_scalar_bound):
# 56 ms. A text with a string literal, a query of its own, a trigger's
# row or a variable of another kind keeps the literal route.
#
# That spelling needed a client statement this server refused and the
# engine answers: a built-in function whose argument is `CAST(? AS T)`
# (`SELECT MOD(CAST(? AS INTEGER), 7) FROM RDB$DATABASE` [10] is 3).
# Three cells of section 1 RECORD divergences this change did not make
# (the previous binary answers them the same): a DECFLOAT target over
# POWER / a decimal division refuses, a NUMERIC(9,2) product under
# ROUND(.., 0) concatenates as 8.00 where the engine writes 8, and a
# scalar subquery correlated by a variable beside a function refuses.
# Section 2 pins those, through node-firebird; a BARE `?` as a function's
# argument is still refused (recorded - the engine types it from the
# function).
#
#   qa/serve-real-boundvalue.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4689}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/boundvalue-eng-$PORT.fdb"; FC="$D/boundvalue-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER);
INSERT INTO T VALUES (1, 10);INSERT INTO T VALUES (2, 20);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/boundvalue-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/boundvalue-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-boundvalue-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/boundvalue-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

. "$(dirname "$0")/noderun.sh"
trap 'nr_close_all; kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/boundvalue-build-$PORT.log"' EXIT
nr_open eng "$REAL" "$ENG"; nr_open fc "$PORT" "$FC"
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

# a client statement with parameters, through node-firebird
param() { # <label> <sql> <json params>
    ran=$((ran + 1))
    local e c
    e=$(nr_ask eng q "$2" "$3"); c=$(nr_ask fc q "$2" "$3")
    if [ "$c" = "$e" ]; then echo "OK   $1 [$e]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# a RECORDED difference: both pinned; a cell that starts to agree FAILS
paramrec() { # <label> <sql> <json> <engine> <this server>
    ran=$((ran + 1))
    local e c
    e=$(nr_ask eng q "$2" "$3"); c=$(nr_ask fc q "$2" "$3")
    if [ "$e" != "$4" ]; then echo "FAIL $1 - THE ENGINE ANSWERS [$e], not the pinned [$4]"; fail=1
    elif [ "$c" = "$e" ]; then echo "FAIL $1 - now agrees; promote the cell"; fail=1
    elif [ "$c" != "$5" ]; then echo "FAIL $1 - this server answers [$c], not the recorded [$5]"; fail=1
    else echo "OK   $1 (recorded)"; fi
}
# a RECORDED difference, older than this gate: both sides pinned
rec() { # <label> <sql> <engine> <this server>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); e=${e#*SENTINEL|}; c=$(run "127.0.0.1/$PORT:$FC" "$2"); c=${c#*SENTINEL|}
    if [ "$e" != "$3" ]; then echo "FAIL $1 - THE ENGINE ANSWERS [$e], not the pinned [$3]"; fail=1
    elif [ "$c" = "$e" ]; then echo "FAIL $1 - now agrees; promote the cell"; fail=1
    elif [ "$c" != "$4" ]; then echo "FAIL $1 - this server answers [$c], not the recorded [$4]"; fail=1
    else echo "OK   $1 (recorded)"; fi
}
blk() { printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (R BIGINT) AS %s^\nSET TERM ;^' "$1"; }

echo "--- 1 a body's value over typed integer variables, planned once and bound per step"
both "1 MOD in a loop" "$(blk 'DECLARE I INTEGER = 0; BEGIN R = 0; WHILE (I < 50) DO BEGIN R = R + MOD(I, 7); I = I + 1; END SUSPEND; END')" "R|147"
both "1 SMALLINT, INTEGER and BIGINT variables" "$(blk 'DECLARE S SMALLINT = 7; DECLARE I INTEGER = 100000; DECLARE B BIGINT = 3000000000; BEGIN R = ABS(-S) + MOD(B, I) + MAXVALUE(S, I); SUSPEND; END')"
both "1 a NULL variable" "$(blk 'DECLARE I INTEGER; BEGIN R = COALESCE(MOD(I, 7), -1); SUSPEND; R = MOD(I, 7); SUSPEND; END')"
both "1 the same text, the values changing" "$(blk 'DECLARE I INTEGER = -20; BEGIN WHILE (I < 20) DO BEGIN R = SIGN(I) * MOD(ABS(I), 6); SUSPEND; I = I + 7; END END')"
both "1 a raise at one step" "$(blk 'DECLARE I INTEGER = 3; BEGIN WHILE (I >= 0) DO BEGIN R = MOD(10, I); SUSPEND; I = I - 1; END END')" "SQLSTATE = 22012"
both "1 an overflow at one step" "$(blk 'DECLARE B BIGINT = 9223372036854775000; DECLARE I INTEGER = 0; BEGIN WHILE (I < 4) DO BEGIN R = ABS(B) + I * 400; SUSPEND; I = I + 1; END END')" "SQLSTATE = 22003"
both "1 into a narrower target: the target's range" "$(printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (S SMALLINT) AS DECLARE I INTEGER = 32760; BEGIN WHILE (I < 32770) DO BEGIN S = ABS(I) + 1; SUSPEND; I = I + 3; END END^\nSET TERM ;^')" "SQLSTATE = 22003"
rec "1 a DECFLOAT target (refused here before this change too)" "$(printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (D DECFLOAT(34)) AS DECLARE I INTEGER = 1; BEGIN D = POWER(I + 1, 0.5); SUSPEND; D = MOD(I, 3) / 3.0; SUSPEND; END^\nSET TERM ;^')" "D|1.4142135623730951|0.3|" "Statement failed, SQLSTATE = 42000|Dynamic SQL Error|"
rec "1 a variable of another kind keeps the literal route" "$(printf 'SET TERM ^;\nEXECUTE BLOCK RETURNS (V VARCHAR(20)) AS DECLARE N NUMERIC(9,2) = 2.5; DECLARE I INTEGER = 3; BEGIN V = MOD(I, 2) || \x27/\x27 || ROUND(N * I, 0); SUSPEND; END^\nSET TERM ;^')" "V|1/8|" "V|1/8.00|"
rec "1 a subquery beside a variable (refused here before this change too)" "$(blk 'DECLARE I INTEGER = 1; BEGIN WHILE (I < 3) DO BEGIN R = ABS(I) + (SELECT V FROM T WHERE ID = :I); SUSPEND; I = I + 1; END END')" "R|11|22|" "Statement failed, SQLSTATE = 42000|Dynamic SQL Error|"
both "1 a procedure called twice keeps no value of the first call" "$(printf 'SET TERM ^;\nCREATE PROCEDURE P (I INTEGER) RETURNS (R BIGINT) AS BEGIN R = MOD(I, 5) * 10 + ABS(I); SUSPEND; END^\nSET TERM ;^\nSELECT R FROM P(7);\nSELECT R FROM P(-13);\nROLLBACK;')"

echo "--- 2 a client statement: a built-in function over CAST(? AS <type>)"
param "2 MOD" "SELECT MOD(CAST(? AS INTEGER), 7) AS M FROM RDB\$DATABASE" "[10]"
param "2 ABS over BIGINT, in arithmetic" "SELECT ABS(CAST(? AS BIGINT)) + 1 AS M FROM RDB\$DATABASE" "[-5]"
param "2 beside a bare cast operand" "SELECT CAST(? AS INTEGER) + MOD(CAST(? AS INTEGER), 7) AS M FROM RDB\$DATABASE" "[3, 12]"
param "2 a raise" "SELECT MOD(CAST(? AS INTEGER), 0) AS M FROM RDB\$DATABASE" "[3]"
param "2 NULL" "SELECT MOD(CAST(? AS INTEGER), 7) AS M FROM RDB\$DATABASE" "[null]"
param "2 SUBSTRING's position" "SELECT SUBSTRING('abcdef' FROM CAST(? AS INTEGER) FOR 2) AS M FROM RDB\$DATABASE" "[3]"
param "2 ROUND over a NUMERIC cast" "SELECT ROUND(CAST(? AS NUMERIC(9,3)), 1) AS M FROM RDB\$DATABASE" "[2.675]"
param "2 over a table's rows" "SELECT ID, MOD(V, CAST(? AS INTEGER)) AS M FROM T ORDER BY ID" "[3]"
param "2 a BARE ? as a function's argument (the engine types it) - 2026-12-16, qa/serve-real-funcparam.sh" "SELECT MOD(?, 7) AS M FROM RDB\$DATABASE" "[10]"

echo "boundvalue: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
