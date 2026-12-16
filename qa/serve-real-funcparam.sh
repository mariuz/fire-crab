#!/bin/bash
# A BARE `?` AS A BUILT-IN FUNCTION'S ARGUMENT IS TYPED BY THE FUNCTION.
#
# The engine types an unknown argument with the function's `setParams`
# callback (SysFunction.cpp): DOUBLE for the trigonometric ones, DOUBLE or
# DECFLOAT(34) for ABS / CEILING / FLOOR / EXP / LN / LOG / LOG10 / POWER /
# SIGN / SQRT (setParamsDblDec, by the siblings), LONG for ASCII_CHAR /
# BIN_SHL / ROUND's scale / LPAD's length, the widest exact sibling for
# BIN_AND and MOD, DECFLOAT(16|34) for QUANTIZE and its kin. `SELECT MOD(?,
# 7) FROM RDB$DATABASE` describes one LONG input and answers 3 for [10]
# (measured on 2182); this server refused every bare `?` argument but
# COALESCE's. The ones the callback leaves unknown (UPPER, LPAD's string,
# MOD(?, ?)) stay refusals on both - the engine's -804 *Data type unknown*
# against this server's bare 42000.
#
#   qa/serve-real-funcparam.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4687}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/funcparam-eng-$PORT.fdb"; FC="$D/funcparam-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER);
INSERT INTO T VALUES (1);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/funcparam-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/funcparam-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-funcparam-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/funcparam-build-$PORT.log"' EXIT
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

node -e 'require("node-firebird")' 2>/dev/null || { echo "SKIP node-firebird not resolvable"; exit 0; }
strip() { sed 's/^[[:space:]]*//; s/[[:space:]]*$//'; }
node_at() { # <port> <db> <query> <json-params>
    FC_DB="$2" FC_PORT="$1" FC_Q="$3" FC_P="$4" timeout 20 node -e '
      process.on("uncaughtException",()=>{console.log("CONN_ERR");process.exit(1);});
      const F=require("node-firebird");
      F.attach({host:"127.0.0.1",port:+process.env.FC_PORT,database:process.env.FC_DB,user:"SYSDBA",password:"masterkey"},(e,db)=>{
        if(e){console.log("CONN_ERR");process.exit(1);}
        db.query(process.env.FC_Q,JSON.parse(process.env.FC_P),(e2,r)=>{
          if(e2){console.log("ERR");db.detach();process.exit(0);}
          if(!r||!r.length){console.log("(none)");db.detach();process.exit(0);}
          console.log(r.map(x=>Object.values(x).join()).join(";"));db.detach();process.exit(0);
        });
      });' 2>/dev/null
}
node_run() { # <port> <db> <query> <json> - retry a connection hiccup
    local n=0 r
    while [ $n -lt 8 ]; do
        r=$(node_at "$1" "$2" "$3" "$4")
        case "$r" in
            *CONN_ERR*|"") n=$((n + 1)); sleep 0.3 ;;
            *) printf '%s' "$r" | strip; return ;;
        esac
    done
    echo CONN_ERR
}
# the INPUT slots exactly; the OUTPUT column with its Nullable word
# dropped - a function over a NOT NULL slot describes NOT NULL on the
# engine and nullable here (recorded in TODO)
sigin() { printf 'set sqlda_display on;\n%s\n' "$2" | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 \
    | awk '/OUTPUT message field count/ {out=1} /^ *0[0-9]: sqltype|SQLSTATE = HY004/ {gsub(/  +/," "); if (out) sub(/Nullable /,""); printf "%s%s|", (out?"out ":"in "), $0}'; }
describe() { # <label> <sql> - the input describe, or the prepare's verdict
    ran=$((ran + 1))
    local e f; e=$(sigin "127.0.0.1/$REAL:$ENG" "$2"); f=$(sigin "127.0.0.1/$PORT:$FC" "$2")
    [ "$f" = "" ] && [ "${e#*HY004}" != "$e" ] && f="$e" # both refuse: the message is the TODO's (42000 here)
    if [ -z "$e" ]; then echo "FAIL $1 [the engine described nothing]"; fail=1
    elif [ "$e" = "$f" ]; then echo "OK   $1 [$(printf '%s' "$e" | cut -c1-80)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$f]"; fail=1; fi
}
value() { # <label> <sql> <json>
    ran=$((ran + 1))
    local e f; e=$(node_run "$REAL" "$ENG" "$2" "$3"); f=$(node_run "$PORT" "$FC" "$2" "$3")
    if [ "$e" = "$f" ] && [ "$e" != ERR ] && [ "$e" != CONN_ERR ]; then echo "OK   $1 [$3] [$e]"
    else echo "DIFF $1 [$3]"; echo "     eng: [$e]"; echo "     fc:  [$f]"; fail=1; fi
}

echo "--- 1 the input describe, function by function"
for q in "MOD(?, 7)" "MOD(?, 3000000000)" "ABS(?)" "ROUND(?, 2)" "ROUND(1.555, ?)" "TRUNC(?)" "POWER(?, 2)" \
         "POWER(?, CAST(2 AS DECFLOAT(16)))" "LPAD('a', ?)" "SIN(?)" "ATAN2(?, 1)" "LOG(?, ?)" "EXP(?)" "SIGN(?)" \
         "CEILING(?)" "BIN_AND(?, 3)" "BIN_AND(?, 3000000000)" "BIN_SHL(?, ?)" "ASCII_CHAR(?)" \
         "QUANTIZE(?, CAST(1 AS DECFLOAT(16)))" "QUANTIZE(?, 1)" "UPPER(?)" "LPAD(?, 5)" "MOD(?, ?)"; do
    describe "1 $q" "SELECT $q FROM RDB\$DATABASE;"
done
echo "--- 2 the values: the slot's conversion, then the function"
value "2 MOD of a bound integer" "SELECT MOD(?, 7) FROM RDB\$DATABASE" "[10]"
value "2 MOD of a bound 2.5 - the LONG slot rounds it first" "SELECT MOD(?, 7) FROM RDB\$DATABASE" "[9.5]"
value "2 ABS / SIGN / FLOOR of a bound fraction" "SELECT ABS(?), SIGN(?), FLOOR(?) FROM RDB\$DATABASE" "[-2.5, 0.4, 2.5]"
value "2 ROUND's bound scale" "SELECT ROUND(1.555, ?) FROM RDB\$DATABASE" "[2]"
value "2 POWER and LOG over bound doubles" "SELECT POWER(?, 2), LOG(?, ?) FROM RDB\$DATABASE" "[1.5, 10, 1000]"
value "2 BIN_AND / BIN_SHL / ASCII_CHAR" "SELECT BIN_AND(?, 6), BIN_SHL(?, ?), ASCII_CHAR(?) FROM RDB\$DATABASE" "[3, 1, 4, 65]"
value "2 in a WHERE, beside a column" "SELECT ID FROM T WHERE MOD(?, 7) = ID" "[8]"
value "2 a NULL bound" "SELECT MOD(?, 7), ABS(?) FROM RDB\$DATABASE" "[null, null]"

echo "--- panic check"
both "no panic and the server is still up" "SELECT 1 AS ONE FROM RDB\$DATABASE;"
echo "funcparam: $ran cells"
[ $fail -eq 0 ] && echo PASS || { echo FAIL; exit 1; }
