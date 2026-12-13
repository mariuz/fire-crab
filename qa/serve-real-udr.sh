#!/bin/bash
# serve-real-udr.sh [port] - RUST INSIDE THE C++ ENGINE: the real Firebird
# engine runs pieces of fire-crab as a UDR function (FC_CALL, crates/udr)
# and compares them with its own code, in its own SQL, over its own data.
#
# No fcwire here and no wire: one embedded engine, rooted at the private
# root `qa/udr-build.sh` lays out (the port argument is the sweep's and is
# unused). Every cell asks the engine to count the rows where ITS answer
# and the Rust piece's differ; the count must be 0, over a few hundred
# rows the engine generated. Then the module's manners: NULL in and out,
# an unknown piece and a bad argument raising in the engine, and a Rust
# piece used where only an engine expression can be - a computed column, a
# CHECK constraint and an expression index.
#
# SKIPs when the module is not built (run qa/udr-build.sh).
set -u
ISQL="${ISQL:-isql}"
HERE="$(cd "$(dirname "$0")/.." && pwd)"
ROOT="${FC_UDR_ROOT:-$HERE/target/udr-root}"
TAG="${1:-0}"
D="/tmp/fbhandson"; DB="$D/udr-$TAG.fdb"
[ -f "$ROOT/plugins/udr/libfcudr.so" ] || { echo "SKIP libfcudr.so is not built (qa/udr-build.sh)"; exit 0; }
mkdir -p "$D"; rm -f "$DB"
trap 'rm -f "$DB" "/tmp/udr-build-$TAG.log"' EXIT
export FIREBIRD="$ROOT"
printf "CREATE DATABASE '%s' DEFAULT CHARACTER SET UTF8;
CREATE FUNCTION FC_CALL (NAME VARCHAR(63) CHARACTER SET UTF8, A1 VARCHAR(2000) CHARACTER SET UTF8,
    A2 VARCHAR(2000) CHARACTER SET UTF8, A3 VARCHAR(2000) CHARACTER SET UTF8)
  RETURNS VARCHAR(2000) CHARACTER SET UTF8 EXTERNAL NAME 'fcudr!fc_call' ENGINE UDR;
CREATE TABLE N (ID INTEGER NOT NULL PRIMARY KEY, A DECFLOAT(34), B DECFLOAT(34), F DOUBLE PRECISION, DT INTEGER, TM INTEGER);
CREATE TABLE S (ID INTEGER NOT NULL PRIMARY KEY, T VARCHAR(60));
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN
  WHILE (I <= 400) DO BEGIN
    INSERT INTO N VALUES (:I,
      CAST(:I * 7919 AS DECFLOAT(34)) / CAST(MOD(:I, 13) + 1 AS DECFLOAT(34)) - 1500,
      IIF(MOD(:I, 17) = 0, NULL, CAST(MOD(:I * 31, 997) AS DECFLOAT(34)) / 8 - 40),
      :I * 1.0e0 / 7 * POWER(1.0e1, MOD(:I, 21) - 10),
      MOD(:I * 104729, 3652058) - 678575,
      MOD(:I * 1299709, 864000000));
    INSERT INTO S VALUES (:I, IIF(MOD(:I, 19) = 0, NULL,
      'Straße ' || :I || ' ÉÀÜ éàü ǆ ΑΒΓ αβγς ёЁ ' || ASCII_CHAR(65 + MOD(:I, 26)) || ASCII_CHAR(97 + MOD(:I * 7, 26))));
    I = I + 1;
  END
END^
SET TERM ;^
COMMIT;\n" "$DB" | "$ISQL" -q -b -ch UTF8 -user SYSDBA > "/tmp/udr-build-$TAG.log" 2>&1
[ -s "$DB" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/udr-build-$TAG.log"; exit 1; }
if [ -s "/tmp/udr-build-$TAG.log" ]; then echo "FAIL the fixture script raised"; sed 's/^/   /' "/tmp/udr-build-$TAG.log"; exit 1; fi

fail=0; ran=0
run() { printf '%s\n' "$1" | timeout -s KILL 120 "$ISQL" -q -ch UTF8 -user SYSDBA "$DB" 2>&1 | tr -d '\r' \
    | grep -a -v '^$' | grep -a -v '^=' | sed -E 's/  */ /g; s/^ //; s/ *$//' | tr '\n' '|'; }
is() { # <label> <sql> <expected>
    ran=$((ran + 1))
    local r; r=$(run "$2")
    if [ "$r" = "$3" ]; then echo "OK   $1 [$(printf '%s' "$r" | cut -c1-70)]"
    else echo "DIFF $1"; echo "     want: [$3]"; echo "     got:  [$r]"; fail=1; fi
}
# the engine's expression and the Rust piece, over every row: how many differ
same() { # <label> <table and where> <engine expression> <piece call> <rows compared>
    ran=$((ran + 1))
    local r
    r=$(run "SELECT COUNT(*) AS C, SUM(IIF(($3) IS DISTINCT FROM ($4), 1, 0)) AS D FROM $2;")
    if [ "$r" = "C D|$5 0|" ]; then echo "OK   $1 [$5 rows, the engine and the Rust piece agree]"
    else
        echo "DIFF $1 [rows differing: $r]"; fail=1
        run "SELECT FIRST 3 ($3) AS ENG, ($4) AS RUST FROM $2 AND ($3) IS DISTINCT FROM ($4);" | sed 's/^/     /'; echo
    fi
}
V() { printf "CAST(%s AS VARCHAR(2000))" "$1"; }

echo "--- 1. the module is loaded and names its pieces"
is "1 FC_CALL('list') names the pieces" "SELECT IIF(FC_CALL('list', NULL, NULL, NULL) LIKE 'list,upper,lower,%df.pow%', 'yes', 'no') AS L FROM RDB\$DATABASE;" "L|yes|"
is "1 it is a UDR function of this database" "SELECT TRIM(RDB\$ENGINE_NAME) || ' ' || TRIM(RDB\$ENTRYPOINT) AS E FROM RDB\$FUNCTIONS WHERE RDB\$FUNCTION_NAME = 'FC_CALL';" "E|UDR fcudr!fc_call|"

echo "--- 2. DECFLOAT arithmetic: the engine's operators against decfloat.rs"
same "2 A + B"      "N WHERE B IS NOT NULL" "$(V 'A + B')" "FC_CALL('df.add', A, B, NULL)" 377
same "2 A - B"      "N WHERE B IS NOT NULL" "$(V 'A - B')" "FC_CALL('df.sub', A, B, NULL)" 377
same "2 A * B"      "N WHERE B IS NOT NULL" "$(V 'A * B')" "FC_CALL('df.mul', A, B, NULL)" 377
same "2 A / B"      "N WHERE B <> 0"        "$(V 'A / B')" "FC_CALL('df.div', A, B, NULL)" 377
same "2 SQRT(A)"    "N WHERE A > 0"         "$(V 'SQRT(A)')" "FC_CALL('df.sqrt', A, NULL, NULL)" 400
same "2 LN(A)"      "N WHERE A > 0"         "$(V 'LN(A)')" "FC_CALL('df.ln', A, NULL, NULL)" 400
same "2 LOG10(A)"   "N WHERE A > 0"         "$(V 'LOG10(A)')" "FC_CALL('df.log10', A, NULL, NULL)" 400
same "2 EXP(B / 8)" "N WHERE B IS NOT NULL" "$(V 'EXP(B / 8)')" "FC_CALL('df.exp', B / 8, NULL, NULL)" 377
same "2 POWER(B, 3)" "N WHERE B IS NOT NULL" "$(V 'POWER(B, CAST(3 AS DECFLOAT(34)))')" "FC_CALL('df.pow', B, 3, NULL)" 377
same "2 the text of A itself" "N WHERE 1 = 1" "$(V 'A')" "FC_CALL('dec34.canon', A, NULL, NULL)" 400
same "2 A against B, the order" "N WHERE B IS NOT NULL" "$(V 'SIGN(A - B)')" "FC_CALL('df.cmp', A, B, NULL)" 377
same "2 a NULL operand answers NULL" "N WHERE B IS NULL" "$(V 'A + B')" "FC_CALL('df.add', A, B, NULL)" 23

echo "--- 3. text, dates, times, doubles"
same "3 UPPER"  "S WHERE 1 = 1" "$(V 'UPPER(T)')" "FC_CALL('upper', T, NULL, NULL)" 400
same "3 LOWER"  "S WHERE 1 = 1" "$(V 'LOWER(T)')" "FC_CALL('lower', T, NULL, NULL)" 400
same "3 a DATE's text, years 1 to 9999" "N WHERE 1 = 1" "$(V "DATEADD(DT DAY TO DATE '1858-11-17')")" "FC_CALL('date.render', DT, NULL, NULL)" 400
same "3 a TIME's text" "N WHERE 1 = 1" "$(V "DATEADD(TM / 10.0 MILLISECOND TO TIME '00:00:00')")" "FC_CALL('time.render', TM, NULL, NULL)" 400
same "3 a DOUBLE's text, twenty decades" "N WHERE 1 = 1" "$(V 'F')" "FC_CALL('double.render', F, NULL, NULL)" 400
same "3 a time zone's id" "RDB\$TIME_ZONES WHERE 1 = 1" "$(V 'RDB$TIME_ZONE_ID')" "FC_CALL('tz.id', RDB\$TIME_ZONE_NAME, NULL, NULL)" "$(run 'SELECT COUNT(*) FROM RDB$TIME_ZONES;' | sed 's/COUNT|//; s/|//')"

echo "--- 4. the module's manners"
is "4 a NULL name answers NULL" "SELECT FC_CALL(NULL, 'x', NULL, NULL) AS R FROM RDB\$DATABASE;" "R|<null>|"
is "4 an unknown piece raises, in the engine's own vector" "SELECT FC_CALL('no.such', NULL, NULL, NULL) FROM RDB\$DATABASE;" "FC_CALL|Statement failed, SQLSTATE = HY000|fire-crab has no piece named 'no.such' (FC_CALL('list') names them)|-At function \"PUBLIC\".\"FC_CALL\"|"
is "4 a bad argument raises" "SELECT FC_CALL('df.add', 'abc', '1', NULL) FROM RDB\$DATABASE;" "FC_CALL|Statement failed, SQLSTATE = HY000|not a DECFLOAT: 'abc'|-At function \"PUBLIC\".\"FC_CALL\"|"
is "4 a piece's own error raises" "SELECT FC_CALL('df.ln', '-1', NULL, NULL) FROM RDB\$DATABASE;" "FC_CALL|Statement failed, SQLSTATE = HY000|decfloat Invalid|-At function \"PUBLIC\".\"FC_CALL\"|"
is "4 PSQL catches it" "SET TERM ^; EXECUTE BLOCK RETURNS (R VARCHAR(20)) AS BEGIN BEGIN R = FC_CALL('no.such', NULL, NULL, NULL); WHEN ANY DO R = 'caught'; END SUSPEND; END^" "R|caught|"
is "4 record compression round-trips inside the engine" "SELECT COUNT(*) AS C, SUM(IIF(FC_CALL('sqz.unpack', FC_CALL('sqz.pack', '0000000000000000' || LPAD(ID, 4, '0') || '0000000000', NULL, NULL), NULL, NULL) IS DISTINCT FROM '0000000000000000' || LPAD(ID, 4, '0') || '0000000000', 1, 0)) AS D FROM S;" "C D|400 0|"
is "4 ...and it compresses" "SELECT FC_CALL('sqz.pack', '00000000000000000000FF', NULL, NULL) AS P FROM RDB\$DATABASE;" "P|F60001FF|"

echo "--- 5. a Rust piece where only an engine expression can be"
is "5 a COMPUTED BY column" "ALTER TABLE S ADD TU COMPUTED BY (FC_CALL('upper', T, NULL, NULL)); COMMIT; SELECT COUNT(*) AS C FROM S WHERE TU IS DISTINCT FROM UPPER(T);" "C|0|"
is "5 a CHECK constraint refuses through it" "CREATE TABLE K (V VARCHAR(40) CHECK (FC_CALL('df.cmp', V, '100', NULL) = '-1')); COMMIT; INSERT INTO K VALUES ('99.5'); INSERT INTO K VALUES ('1E+2'); SELECT COUNT(*) AS C FROM K;" "Statement failed, SQLSTATE = 23000|Operation violates CHECK constraint \"INTEG_5\" on view or table \"PUBLIC\".\"K\"|-At trigger \"PUBLIC\".\"CHECK_1\"|C|1|"
is "5 an expression INDEX over it, used by the plan" "CREATE INDEX S_UP ON S COMPUTED BY (CAST(FC_CALL('upper', T, NULL, NULL) AS VARCHAR(80))); COMMIT; SET PLAN ON; SELECT COUNT(*) AS C FROM S WHERE CAST(FC_CALL('upper', T, NULL, NULL) AS VARCHAR(80)) = UPPER((SELECT T FROM S WHERE ID = 7));" "PLAN (\"PUBLIC\".\"S\" INDEX (\"PUBLIC\".\"RDB\$PRIMARY2\"))|PLAN (\"PUBLIC\".\"S\" INDEX (\"PUBLIC\".\"S_UP\"))|C|1|"

echo "ran $ran checks"
# counted from a measured run: cells that silently disappear fail the gate
if [ "$ran" -lt 30 ]; then echo "FAIL only $ran checks ran; 30 were measured"; fail=1; fi
exit $fail
