#!/bin/bash
# A DECFLOAT OR INT128 PARAMETER BOUND IN ITS OWN TYPE.
#
# This server describes a DECFLOAT / INT128 parameter as what it is
# (SQL_DEC16 / SQL_DEC34 / SQL_INT128). A client that believes the describe
# sends the value in that type's own message layout - fbclient always could,
# node-firebird does from 2.27 - where the QA client (node-firebird 2.17)
# sends text. The input-message parser knew none of the three dtypes, and
# an unknown dtype there DROPS THE CONNECTION, because the message length
# is unknowable:
#
#   SELECT ID FROM DF WHERE D34 = ?     [1.1 as a decimal128]
#   engine: 1          fire-crab: read ECONNRESET, and the attachment gone
#
# Measured 2026-12-12 as four gates newly red under node-firebird 2.27
# (dfparambind 89 lines, slottype 10, numericwhere 9, dfparam16 2); closed
# the same day. This gate holds it WITHOUT that driver: qa/fbnative.c binds
# through fbclient, the value's bytes taken from the reference engine.
#
# The laws, all measured here against the live engine:
#   * A DECFLOAT MESSAGE COMPARES AS A DECFLOAT, whatever the slot was
#     described as: the column promotes to it, as against a DECFLOAT
#     literal. Nothing is converted to the slot's type first, which is
#     where it parts from the TEXT bind of the same value:
#       D16 = ?         12345678901234565   no row (text: narrowed to 16
#                                           digits, the ..57E+1 row)
#       N INTEGER = ?   9.5                 no row, and `N > ?` orders
#     and a SPECIAL is a value, not a spelling: `D16 < ?` bound Infinity
#     answers every finite row, where the TEXT 'Infinity' is a conversion
#     error (qa/serve-real-dfparam16.sh keeps the text half); a NaN in a
#     comparison is *Decimal float invalid operation*;
#   * a STORE converts as an assignment does (2.5 into INTEGER is 3, 18
#     digits into DECFLOAT(16) narrow), a CAST reads the value exactly
#     (trailing zeros, -0, the exponent form);
#   * an INT128 arrives with its scale (12345 scale -2 is 123.45) and is
#     the native exact bind qa/fbint64.c already measures.
#
# RECORDED (pinned on both sides): a DECFLOAT message against a TEXT
# column; the message of two refused stores.
#
# Two refusals this gate found on the way and closed, in the TEXT bind as
# much as the native one: a value past INT64 against a NUMERIC(38,s)
# column (`W = ?` '12345678901234567890.1234' was *numeric value is out
# of range*), and a native exact value with a fraction against an INTEGER
# column (95 scale -1 was *Dynamic SQL Error*).
#
# Usage: qa/serve-real-dfnativebind.sh [port]   (default 4693)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4693}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/dfnative-eng-$PORT.fdb"; FC="$D/dfnative-fc-$PORT.fdb"
RIG="$D/fc-fbnative-$PORT"
cc -o "$RIG" "$(dirname "$0")/fbnative.c" -I/opt/firebird/include -L/opt/firebird/lib -lfbclient -Wl,-rpath,/opt/firebird/lib 2>/dev/null \
    || { echo "FAIL cannot build qa/fbnative.c"; exit 1; }
rm -f "$ENG" "$FC"
echo "create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192 default character set NONE;" \
    | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1 || { echo "FAIL create $ENG"; exit 1; }
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$ENG" >"/tmp/dfnative-build-$PORT.log" 2>&1 <<'SQL'
CREATE TABLE DF (ID INTEGER, D34 DECFLOAT(34), D16 DECFLOAT(16), N INTEGER, Q NUMERIC(18,4), W NUMERIC(38,4), H INT128, DP DOUBLE PRECISION, S VARCHAR(40));
INSERT INTO DF VALUES (1, 1.1, 1.5, 10, 1.5, 1.5, 10, 1.5, '1.5');
INSERT INTO DF VALUES (2, 0.3, 2.25, 20, 2.25, 2.25, 20, 2.25, '2.25');
INSERT INTO DF VALUES (3, 12345678901234565, 1234567890123457E+1, 30, 123.4567, 12345678901234567890.1234, 170141183460469231731687303715884105727, 1e300, 'x');
INSERT INTO DF VALUES (4, -7.5, -7.5, -7, -7.5, -7.5, -7, -7.5, '-7.5');
INSERT INTO DF VALUES (5, NULL, NULL, NULL, NULL, NULL, NULL, NULL, NULL);
INSERT INTO DF VALUES (6, CAST('Infinity' AS DECFLOAT(34)), CAST('-Infinity' AS DECFLOAT(16)), 0, 0, 0, 0, 0, '0');
CREATE TABLE EMPTYT (ID INTEGER, D34 DECFLOAT(34), D16 DECFLOAT(16));
CREATE TABLE W (ID INTEGER, D34 DECFLOAT(34), D16 DECFLOAT(16), N INTEGER, Q NUMERIC(18,4), H INT128, DP DOUBLE PRECISION, S VARCHAR(60));
COMMIT;
SQL
if grep -qi 'error\|failed' "/tmp/dfnative-build-$PORT.log"; then echo "FAIL building the fixture:"; sed 's/^/     /' "/tmp/dfnative-build-$PORT.log"; exit 1; fi
cp "$ENG" "$FC"; chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-dfnative-$PORT.log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
SRC="127.0.0.1/3050:$ENG"
E="127.0.0.1/3050:$ENG"; F="127.0.0.1/$PORT:$FC"
at() { timeout 30 "$RIG" "$SRC" "$1" "$2" "$3" "$4" 2>&1 | tr '\n' ' ' | sed 's/ *$//'; }
# both sides answer the same - and the engine's answer is not a rig failure
both() { # <label> <kind> <value> <sql>
    ran=$((ran + 1))
    local e f; e=$(at "$E" "$2" "$3" "$4"); f=$(at "$F" "$2" "$3" "$4")
    case "$e" in SRC*|"(expected"*|"(unknown"*|"") echo "FAIL $1 - the rig could not ask: $e"; fail=1; return;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1 [$e]"; else
        echo "DIFF $1"; echo "     eng: $e"; echo "     fc:  $f"; fail=1; fi
}
# ...and the engine's answer is pinned too (a law, not just an agreement)
law() { # <label> <want> <kind> <value> <sql>
    ran=$((ran + 1))
    local e f; e=$(at "$E" "$3" "$4" "$5"); f=$(at "$F" "$3" "$4" "$5")
    if [ "$e" != "$2" ]; then echo "FAIL $1 - the ENGINE answers [$e], the law here says [$2]"; fail=1
    elif [ "$e" = "$f" ]; then echo "OK   $1 [$e]"; else
        echo "DIFF $1"; echo "     eng: $e"; echo "     fc:  $f"; fail=1; fi
}
# RECORDED: both refuse, the message differs. Pinned on both sides, so a
# change either way is news.
rec() { # <label> <engine want> <fc want> <kind> <value> <sql>
    ran=$((ran + 1))
    local e f; e=$(at "$E" "$4" "$5" "$6"); f=$(at "$F" "$4" "$5" "$6")
    if [ "$e" = "$f" ]; then echo "FAIL $1 - NOW THE SAME [$e]: promote this cell to both"; fail=1
    elif [ "$e" = "$2" ] && [ "$f" = "$3" ]; then echo "OK   $1 (recorded delta) [eng: $e] [fc: $f]"; else
        echo "DIFF $1 - the recorded delta moved"; echo "     eng: $e"; echo "     fc:  $f"; fail=1; fi
}
state() { # <label> <sql> : the same rows through isql on both
    ran=$((ran + 1))
    local e f
    e=$(echo "$2" | "$ISQL" -q -user "$U" -pas "$P" "$E" 2>&1 | tr -s ' \n' ' ')
    f=$(echo "$2" | "$ISQL" -q -user "$U" -pas "$P" "$F" 2>&1 | tr -s ' \n' ' ')
    if [ "$e" = "$f" ]; then echo "OK   $1 [$(echo "$e" | cut -c1-150)]"; else
        echo "DIFF $1"; echo "     eng: $e"; echo "     fc:  $f"; fail=1; fi
}
TXT="SELECT CAST(? AS VARCHAR(60)) FROM RDB\$DATABASE"

echo "--- 1 THE CONNECTION SURVIVES: a comparison, the parameter in the column's own type"
law  "1 D34 = ? dec34 1.1 (was ECONNRESET)"        "1"      dec34 1.1 "SELECT ID FROM DF WHERE D34 = ?"
law  "1 the cohort: 1.10 is 1.1"                   "1"      dec34 1.10 "SELECT ID FROM DF WHERE D34 = ?"
law  "1 D16 = ? dec16 1.5"                         "1"      dec16 1.5 "SELECT ID FROM DF WHERE D16 = ?"
both "1 D34 > ? ordered"                                    dec34 0.5 "SELECT ID FROM DF WHERE D34 > ? ORDER BY ID"
both "1 D34 BETWEEN ? AND 2"                                dec34 -8 "SELECT ID FROM DF WHERE D34 BETWEEN ? AND 2 ORDER BY ID"
both "1 D34 <> ?"                                           dec34 1.1 "SELECT ID FROM DF WHERE D34 <> ? ORDER BY ID"
both "1 D34 IS DISTINCT FROM ?"                             dec34 1.1 "SELECT ID FROM DF WHERE D34 IS DISTINCT FROM ? ORDER BY ID"
both "1 D34 IN (?, 0.3)"                                    dec34 1.1 "SELECT ID FROM DF WHERE D34 IN (?, 0.3) ORDER BY ID"
both "1 no row"                                             dec34 99 "SELECT ID FROM DF WHERE D34 = ?"
both "1 an empty table"                                     dec34 1.1 "SELECT ID FROM EMPTYT WHERE D34 = ?"
law  "1 COUNT over the comparison"                 "2"      dec34 1 "SELECT COUNT(*) FROM DF WHERE D34 < ?"

echo "--- 2 the width that was bound is not the column's"
law  "2 a dec34 against DECFLOAT(16)"              "1"      dec34 1.5 "SELECT ID FROM DF WHERE D16 = ?"
law  "2 a dec16 against DECFLOAT(34)"              "1"      dec16 1.1 "SELECT ID FROM DF WHERE D34 = ?"
law  "2 a dec34 of 17 digits is NOT narrowed to DECFLOAT(16) (its text is)" "(none)" dec34 12345678901234565 "SELECT ID FROM DF WHERE D16 = ?"
law  "2 ...it matches only as the value it is"     "3"      dec34 12345678901234570 "SELECT ID FROM DF WHERE D16 = ?"
law  "2 a dec34 9.5 against INTEGER is not rounded to 10" "(none)" dec34 9.5 "SELECT ID FROM DF WHERE N = ?"
law  "2 ...but orders against it"                  "1;2;3"  dec34 9.5 "SELECT ID FROM DF WHERE N > ? ORDER BY ID"
law  "2 a dec34 past the NUMERIC(18,4) scale matches nothing" "(none)" dec34 1.50004 "SELECT ID FROM DF WHERE Q = ?"
both "2 ...and matches its own D34 row"                     dec34 12345678901234565 "SELECT ID FROM DF WHERE D34 = ?"
both "2 a dec34 against INTEGER"                            dec34 10 "SELECT ID FROM DF WHERE N = ?"
both "2 ...a fractional one matches nothing"                dec34 10.5 "SELECT ID FROM DF WHERE N = ?"
both "2 ...one past every integer"                          dec34 1e400 "SELECT ID FROM DF WHERE N = ?"
both "2 a dec34 against NUMERIC(18,4)"                      dec34 2.25 "SELECT ID FROM DF WHERE Q = ?"
law  "2 a dec34 against NUMERIC(38,4)"             "3"      dec34 12345678901234567890.1234 "SELECT ID FROM DF WHERE W = ?"
both "2 a dec34 against INT128"                             dec34 20 "SELECT ID FROM DF WHERE H = ?"
both "2 a dec34 against DOUBLE"                             dec34 2.25 "SELECT ID FROM DF WHERE DP = ?"
rec  "2 a dec34 against VARCHAR: the engine converts each ROW to DECFLOAT and raises at 'x'; here the text compares" \
     '2 ERR | Decimal float invalid operation.  An indeterminant error occurred during an operation. | conversion error from string "x"' "2" \
     dec34 2.25 "SELECT ID FROM DF WHERE S = ?"
both "2 a dec16 against INTEGER"                            dec16 -7 "SELECT ID FROM DF WHERE N = ?"

echo "--- 3 A NATIVE SPECIAL IS A VALUE"
law  "3 D34 < Infinity: every finite row"          "1;2;3;4" dec34 Infinity "SELECT ID FROM DF WHERE D34 < ? ORDER BY ID"
law  "3 D34 = Infinity: the row that stores it"    "6"      dec34 Infinity "SELECT ID FROM DF WHERE D34 = ?"
law  "3 D16 < Infinity (the TEXT is a conversion error)" "1;2;3;4;6" dec16 Infinity "SELECT ID FROM DF WHERE D16 < ? ORDER BY ID"
both "3 D16 = -Infinity"                                    dec16 -Infinity "SELECT ID FROM DF WHERE D16 = ?"
both "3 D16 > -Infinity, a dec34 bound"                     dec34 -Infinity "SELECT ID FROM DF WHERE D16 > ? ORDER BY ID"
both "3 D34 = NaN raises"                                   dec34 NaN "SELECT ID FROM DF WHERE D34 = ?"
both "3 D16 = NaN raises"                                   dec16 NaN "SELECT ID FROM DF WHERE D16 = ?"
both "3 NaN over an empty table does not"                   dec34 NaN "SELECT ID FROM EMPTYT WHERE D34 = ?"
both "3 Infinity against INTEGER"                           dec34 Infinity "SELECT ID FROM DF WHERE N < ? ORDER BY ID"

echo "--- 4 the value itself, read back as text"
law  "4 the exponent form survives"   "1.23456789012345678901234567890123E+100" dec34 1.23456789012345678901234567890123E+100 "$TXT"
law  "4 trailing zeros survive"       "1.100"     dec34 1.100 "$TXT"
law  "4 minus zero"                   "-0"        dec34 -0 "$TXT"
law  "4 Infinity"                     "Infinity"  dec34 Infinity "$TXT"
both "4 NaN"                                      dec34 NaN "$TXT"
both "4 the smallest subnormal"                   dec34 1E-6176 "$TXT"
both "4 the largest finite"                       dec34 9.999999999999999999999999999999999E+6144 "$TXT"
both "4 a dec16"                                  dec16 1.100 "SELECT CAST(CAST(? AS DECFLOAT(16)) AS VARCHAR(60)) FROM RDB\$DATABASE"
both "4 arithmetic over it"                       dec34 10 "SELECT CAST(CAST(? AS DECFLOAT(34)) / 3 AS VARCHAR(60)) FROM RDB\$DATABASE"
both "4 CAST to INTEGER rounds"                   dec34 2.5 "SELECT CAST(? AS INTEGER) FROM RDB\$DATABASE"
both "4 CAST to NUMERIC(18,2)"                    dec34 2.345 "SELECT CAST(CAST(? AS NUMERIC(18,2)) AS VARCHAR(30)) FROM RDB\$DATABASE"

echo "--- 5 INT128, with its scale"
law  "5 INT128 = ?"                               "2"      int128 20 "SELECT ID FROM DF WHERE H = ?"
law  "5 the largest INT128"                       "3"      int128 170141183460469231731687303715884105727 "SELECT ID FROM DF WHERE H = ?"
law  "5 scale 2 against INTEGER: 20.00"           "2"      int128:2 20.00 "SELECT ID FROM DF WHERE N = ?"
law  "5 scale 2 against DECFLOAT: 0.30"           "2"      int128:2 0.30 "SELECT ID FROM DF WHERE D34 = ?"
law  "5 scale 4, past INT64, against NUMERIC(38,4) (was: numeric value is out of range)" "3" int128:4 12345678901234567890.1234 "SELECT ID FROM DF WHERE W = ?"
both "5 ...and orders against it"                          int128:4 12345678901234567890.1233 "SELECT ID FROM DF WHERE W > ? ORDER BY ID"
both "5 scale 4, within INT64, against NUMERIC(38,4)"      int128:4 2.25 "SELECT ID FROM DF WHERE W = ?"
law  "5 scale 1 against INTEGER: 9.5 is not rounded" "(none)" int128:1 9.5 "SELECT ID FROM DF WHERE N = ?"
both "5 an INT128 against VARCHAR compares as a number"    int128:2 2.25 "SELECT ID FROM DF WHERE ID < 3 AND S = ?"
both "5 negative, scale 1"                                 int128:1 -7.5 "SELECT ID FROM DF WHERE Q = ?"
both "5 past INTEGER matches nothing"                      int128 99999999999 "SELECT ID FROM DF WHERE N = ?"
both "5 as text"                                           int128 170141183460469231731687303715884105727 "$TXT"
both "5 the smallest, as text"                             int128 -170141183460469231731687303715884105728 "$TXT"
both "5 scaled, as NUMERIC text"                           int128:4 -12345678901234567890.1234 "SELECT CAST(CAST(? AS NUMERIC(38,4)) AS VARCHAR(60)) FROM RDB\$DATABASE"
both "5 a small scaled one"                                int128:3 0.005 "SELECT CAST(CAST(? AS NUMERIC(38,3)) AS VARCHAR(60)) FROM RDB\$DATABASE"

echo "--- 6 WRITES"
both "6 INSERT a dec34 into DECFLOAT(34)"                  dec34 3.75 "INSERT INTO W (ID, D34) VALUES (1, ?)"
both "6 ...into DECFLOAT(16): 18 digits narrow"            dec34 1.23456789012345678 "INSERT INTO W (ID, D16) VALUES (2, ?)"
both "6 ...into INTEGER: 2.5 rounds to 3"                  dec34 2.5 "INSERT INTO W (ID, N) VALUES (3, ?)"
both "6 ...into INTEGER: 3.5 rounds to 4"                  dec34 3.5 "INSERT INTO W (ID, N) VALUES (4, ?)"
both "6 ...into NUMERIC(18,4)"                             dec34 1.23456 "INSERT INTO W (ID, Q) VALUES (5, ?)"
both "6 ...into DOUBLE"                                    dec34 0.1 "INSERT INTO W (ID, DP) VALUES (6, ?)"
both "6 ...into VARCHAR"                                   dec34 1.100 "INSERT INTO W (ID, S) VALUES (7, ?)"
both "6 Infinity into DECFLOAT(34)"                        dec34 Infinity "INSERT INTO W (ID, D34) VALUES (8, ?)"
both "6 NaN into DECFLOAT(16)"                             dec34 NaN "INSERT INTO W (ID, D16) VALUES (9, ?)"
both "6 an INT128 into INT128"                             int128 -170141183460469231731687303715884105728 "INSERT INTO W (ID, H) VALUES (10, ?)"
both "6 a scaled INT128 into DECFLOAT(34)"                 int128:3 7.125 "INSERT INTO W (ID, D34) VALUES (11, ?)"
both "6 UPDATE by a native key"                            dec34 3.75 "UPDATE W SET S = 'hit' WHERE D34 = ?"
both "6 UPDATE SET to a native value"                      dec16 9.5 "UPDATE W SET D16 = ? WHERE ID = 1"
both "6 DELETE by a native key"                            int128:3 7.125 "DELETE FROM W WHERE D34 = ?"
state "6 ...and the table holds the same rows" "SELECT * FROM W ORDER BY ID;"
rec  "6 Infinity into INTEGER: refused on both, the message differs" \
     "ERR | Decimal float invalid operation.  An indeterminant error occurred during an operation." "ERR | Dynamic SQL Error" \
     dec34 Infinity "INSERT INTO W (ID, N) VALUES (20, ?)"
rec  "6 a finite value past INTEGER: refused on both, the message differs" \
     "ERR | Decimal float invalid operation.  An indeterminant error occurred during an operation." "ERR | Dynamic SQL Error" \
     dec34 1e20 "INSERT INTO W (ID, N) VALUES (21, ?)"
state "6 ...and neither refusal left a row" "SELECT COUNT(*) FROM W WHERE ID >= 20;"

echo "--- panic check"
ran=$((ran + 1))
if grep -aq 'panicked at' "/tmp/fc-serve-dfnative-$PORT.log"; then echo "FAIL the server PANICKED"; fail=1
elif ! kill -0 $srv 2>/dev/null; then echo "FAIL the server is gone"; fail=1
else echo "OK   no panic and the server is still up"; fi
echo "ran $ran checks"
# the floor is the MEASURED count on the 2026-12-12 binary
if [ "$ran" -lt 82 ]; then echo "FAIL only $ran checks ran (floor 82) - cells went missing"; fail=1; fi
kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
rm -f "$RIG"
[ $fail = 0 ] && echo "PASS dfnativebind" || echo "FAIL dfnativebind"
exit $fail
