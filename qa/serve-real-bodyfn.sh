#!/bin/bash
# A bare (unqualified) PLAIN user-function call inside a PSQL body -
# `R = DBL(A)`, `RETURN F(A) + 1`. fc refused it: the body's value surface
# knew aggregates, DECLAREd sub-functions, sibling package members and
# built-ins, but not a standalone CREATE FUNCTION. A plain call compiles to
# blr_function (0x64) - counted name, a count byte, the arguments (probed
# from the engine's RDB$FUNCTION_BLR); the exe executor gained blr_function
# (an empty package resolves the plain function, the slot a bare sibling
# takes), dsql binds a bare name against the catalog's plain functions
# (passed from the server via compile_*_with_funcs), and a function's own
# signature is added so a RECURSIVE self-call resolves.
#
# Covered (fc vs the live engine, and the ENGINE runs fc's stored BLR): a
# function and a procedure calling a plain function, a NESTED call
# (DBL(DBL(A))), a multi-arg callee with a call as an argument, a call in
# an IF condition, and a recursive FACT. Arity-mismatch and unknown-name
# both REFUSE on both sides.
#
# A body that both calls a function and draws a GENERATOR runs too: the
# source interpreter calls functions since 2026-12-27.
#
# Boundaries (recorded):
#  - recursion past fc's depth guard (48) refuses where the engine goes
#    ~1000 then raises 54001 - the same stand-in the other slices carry.
#
#   qa/serve-real-bodyfn.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4940}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
A="$D/fc-bodyfn-crab.fdb"; B="$D/fc-bodyfn-engine.fdb"
LOG="/tmp/fc-serve-bodyfn-$PORT.log"
mkdir -p "$D"; fail=0; ran=0
make_db() { rm -f "$1"; "$ISQL" -q -b -user "$U" -pas "$P" <<EOF >/dev/null 2>&1 || return 1
CREATE DATABASE '$1' USER '$U' PASSWORD '$P' PAGE_SIZE 8192;
COMMIT;
EOF
    chmod 666 "$1"; }
make_db "$A" || { echo "FAIL scratch A"; exit 1; }
make_db "$B" || { echo "FAIL scratch B"; exit 1; }
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$A" "$B"' EXIT
i=0; while [ $i -lt 20 ]; do command -v nc >/dev/null 2>&1 && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break; i=$((i + 1)); sleep 0.1; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT in use?"; exit 1; }
check() { ran=$((ran + 1)); if [ "$2" = "$3" ]; then echo "OK   $1"; else
    echo "DIFF $1"; echo "     got:  [$2]"; echo "     want: [$3]"; fail=1; fi; }
enorm() { grep -v '^$' | sed 's/  */ /g; s/ *$//; /-At function/d; /-At procedure/d' | tr '\n' '|'; }

read -r -d '' SETUP <<'SQL'
SET TERM ^;
CREATE FUNCTION DBL(A INTEGER) RETURNS INTEGER AS BEGIN RETURN A * 2; END^
CREATE FUNCTION ADD3(A INTEGER, B INTEGER, C INTEGER) RETURNS INTEGER AS BEGIN RETURN A + B + C; END^
CREATE FUNCTION FQ(A INTEGER) RETURNS INTEGER AS BEGIN RETURN DBL(A) + 1; END^
CREATE PROCEDURE PQ(A INTEGER) RETURNS (R INTEGER) AS BEGIN R = DBL(A) * 3; SUSPEND; END^
CREATE FUNCTION FNEST(A INTEGER) RETURNS INTEGER AS BEGIN RETURN DBL(DBL(A)); END^
CREATE FUNCTION FMULTI(A INTEGER) RETURNS INTEGER AS BEGIN RETURN ADD3(A, DBL(A), 1); END^
CREATE PROCEDURE PIF(A INTEGER) RETURNS (R INTEGER) AS BEGIN IF (DBL(A) > 5) THEN R = 1; ELSE R = 0; SUSPEND; END^
CREATE FUNCTION FACT(N INTEGER) RETURNS INTEGER AS BEGIN IF (N <= 1) THEN RETURN 1; RETURN N * FACT(N - 1); END^
CREATE PROCEDURE PCOA(A INTEGER) RETURNS (R INTEGER) AS BEGIN R = A; SUSPEND; END^
CREATE OR ALTER PROCEDURE PCOA(A INTEGER) RETURNS (R INTEGER) AS BEGIN R = DBL(A) + 1; SUSPEND; END^
SET TERM ;^
COMMIT;
SQL
e=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$B" <<< "$SETUP" 2>&1 | enorm)
c=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$A" <<< "$SETUP" 2>&1 | enorm)
check "the body-function-call routines build on both" "$c" "$e"

cat > "$D/b.sql" <<'SQL'
SET LIST ON;
SELECT FQ(5) R FROM RDB$DATABASE;
SELECT R FROM PQ(4);
SELECT FNEST(3) R FROM RDB$DATABASE;
SELECT FMULTI(5) R FROM RDB$DATABASE;
SELECT R FROM PIF(4);
SELECT R FROM PIF(1);
SELECT FACT(5) R FROM RDB$DATABASE;
SELECT FACT(8) R FROM RDB$DATABASE;
SELECT R FROM PCOA(4);
SQL
rows_of() { "$ISQL" -q -user "$U" -pas "$P" "$1" -i "$D/b.sql" 2>&1 | enorm; }
check "call / nested / multi-arg / IF-cond / recursion / CREATE-OR-ALTER, fc runs its own" \
    "$(rows_of "127.0.0.1/$PORT:$A")" "$(rows_of "127.0.0.1/$REAL:$B")"

# arity mismatch and an unknown name both REFUSE on both sides
aof() { printf 'SET TERM ^;\n%s^\nSET TERM ;^\n' "$1" | "$ISQL" -q -user "$U" -pas "$P" "$2" 2>&1 | grep -qiE 'error|failed' && echo REFUSE || echo OK; }
ar_e=$(aof "CREATE FUNCTION FBAD(A INT) RETURNS INT AS BEGIN RETURN DBL(1,2); END" "127.0.0.1/$REAL:$B")
ar_c=$(aof "CREATE FUNCTION FBAD(A INT) RETURNS INT AS BEGIN RETURN DBL(1,2); END" "127.0.0.1/$PORT:$A")
check "arity mismatch DBL(1,2) refuses on both" "$ar_c" "$ar_e"
un_e=$(aof "CREATE FUNCTION FUNK(A INT) RETURNS INT AS BEGIN RETURN NOPE(A); END" "127.0.0.1/$REAL:$B")
un_c=$(aof "CREATE FUNCTION FUNK(A INT) RETURNS INT AS BEGIN RETURN NOPE(A); END" "127.0.0.1/$PORT:$A")
check "unknown NOPE(A) refuses on both" "$un_c" "$un_e"

# the ENGINE runs fc's stored blr_function BLR
kill $srv 2>/dev/null; wait $srv 2>/dev/null
cat > "$D/b.sql" <<'SQL'
SET LIST ON;
SELECT FQ(10) R, FNEST(4) R2, FACT(6) R3 FROM RDB$DATABASE;
SELECT R FROM PQ(7);
SQL
efile=$("$ISQL" -q -user "$U" -pas "$P" "$B" -i "$D/b.sql" 2>&1 | enorm)
cfile=$("$ISQL" -q -user "$U" -pas "$P" "$A" -i "$D/b.sql" 2>&1 | enorm)
check "the ENGINE runs fc's stored blr_function BLR" "$cfile" "$efile"
ran=$((ran + 1))
if echo "$cfile" | grep -q "R3 720"; then echo "OK   FACT(6)=720 via fc's stored blr_function"; else
    echo "DIFF recursion did not run: [$cfile]"; fail=1; fi

# a body that calls a function AND draws a generator (refused until
# 2026-12-27), and draws inside larger expressions and conditions (stored
# before that, and failed when run): what each answers, the generator after
# them, the BLR
"$FCWIRE" serve "127.0.0.1:$((PORT+1))" "$U" "$P" >/dev/null 2>&1 &
srv2=$!; sleep 0.4
cat > "$D/b.sql" <<'SQL'
CREATE SEQUENCE GG; COMMIT;
SET TERM ^;
CREATE FUNCTION FGEN(A INT) RETURNS INT AS BEGIN RETURN DBL(A) + GEN_ID(GG,1); END^
CREATE FUNCTION FGEN2(A INT) RETURNS INT AS BEGIN RETURN GEN_ID(GG, 2) * 100 + DBL(GEN_ID(GG, 1)); END^
CREATE FUNCTION FGENB1 (A INTEGER) RETURNS INTEGER AS BEGIN return A * 1000 + gen_id(GG, 1); END^
CREATE PROCEDURE PGENB1 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = A * 1000 + gen_id(GG, 1); SUSPEND; END^
CREATE FUNCTION FGENB2 (A INTEGER) RETURNS INTEGER AS BEGIN return A * 1000 + gen_id(GG,1); END^
CREATE PROCEDURE PGENB2 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = A * 1000 + gen_id(GG,1); SUSPEND; END^
CREATE FUNCTION FGENB3 (A INTEGER) RETURNS INTEGER AS BEGIN return A + gen_id(GG, 1); END^
CREATE PROCEDURE PGENB3 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = A + gen_id(GG, 1); SUSPEND; END^
CREATE FUNCTION FGENB4 (A INTEGER) RETURNS INTEGER AS BEGIN return gen_id(GG, 1) + A; END^
CREATE PROCEDURE PGENB4 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = gen_id(GG, 1) + A; SUSPEND; END^
CREATE FUNCTION FGENB5 (A INTEGER) RETURNS INTEGER AS BEGIN return gen_id(GG, 1); END^
CREATE PROCEDURE PGENB5 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = gen_id(GG, 1); SUSPEND; END^
CREATE FUNCTION FGENB6 (A INTEGER) RETURNS INTEGER AS BEGIN return next value for GG; END^
CREATE PROCEDURE PGENB6 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = next value for GG; SUSPEND; END^
CREATE FUNCTION FGENB7 (A INTEGER) RETURNS INTEGER AS BEGIN return A + next value for GG; END^
CREATE PROCEDURE PGENB7 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = A + next value for GG; SUSPEND; END^
CREATE FUNCTION FGENB8 (A INTEGER) RETURNS INTEGER AS BEGIN return DBL(A) + gen_id(GG, 1); END^
CREATE PROCEDURE PGENB8 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = DBL(A) + gen_id(GG, 1); SUSPEND; END^
CREATE FUNCTION FGENB9 (A INTEGER) RETURNS INTEGER AS BEGIN return DBL(A) + A * 1000 + gen_id(GG, 1); END^
CREATE PROCEDURE PGENB9 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = DBL(A) + A * 1000 + gen_id(GG, 1); SUSPEND; END^
CREATE FUNCTION FGENB10 (A INTEGER) RETURNS INTEGER AS BEGIN return DBL(A) * 1000 + gen_id(GG, 1); END^
CREATE PROCEDURE PGENB10 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = DBL(A) * 1000 + gen_id(GG, 1); SUSPEND; END^
CREATE FUNCTION FGENB11 (A INTEGER) RETURNS INTEGER AS BEGIN A = A * 1000 + gen_id(GG, 1); return A; END^
CREATE PROCEDURE PGENB11 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN A = A * 1000 + gen_id(GG, 1); R = A; SUSPEND; END^
CREATE FUNCTION FGENB12 (A INTEGER) RETURNS INTEGER AS BEGIN A = gen_id(GG, 1); return A * 1000; END^
CREATE PROCEDURE PGENB12 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN A = gen_id(GG, 1); R = A * 1000; SUSPEND; END^
CREATE FUNCTION FGENB13 (A INTEGER) RETURNS INTEGER AS BEGIN return A * 1000 + gen_id(GG, A); END^
CREATE PROCEDURE PGENB13 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = A * 1000 + gen_id(GG, A); SUSPEND; END^
CREATE FUNCTION FGENB14 (A INTEGER) RETURNS INTEGER AS BEGIN A = gen_id(GG, A * 2); return A; END^
CREATE PROCEDURE PGENB14 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN A = gen_id(GG, A * 2); R = A; SUSPEND; END^
CREATE FUNCTION FGENB15 (A INTEGER) RETURNS INTEGER AS BEGIN return (A + gen_id(GG, 1)) * 2; END^
CREATE PROCEDURE PGENB15 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = (A + gen_id(GG, 1)) * 2; SUSPEND; END^
CREATE FUNCTION FGENB16 (A INTEGER) RETURNS INTEGER AS BEGIN return A * 1000; END^
CREATE PROCEDURE PGENB16 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = A * 1000; SUSPEND; END^
CREATE FUNCTION FGENB17 (A INTEGER) RETURNS INTEGER AS BEGIN if (gen_id(GG, 1) > 0) then return gen_id(GG, 0) + A; return -1; END^
CREATE PROCEDURE PGENB17 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN if (gen_id(GG, 1) > 0) then R = gen_id(GG, 0) + A; R = -1; SUSPEND; END^
CREATE FUNCTION FGENB18 (A INTEGER) RETURNS INTEGER AS BEGIN if (gen_id(GG, 1) + A > 2 * gen_id(GG, 1)) then return 1; return gen_id(GG, 0) - A; END^
CREATE PROCEDURE PGENB18 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN if (gen_id(GG, 1) + A > 2 * gen_id(GG, 1)) then R = 1; R = gen_id(GG, 0) - A; SUSPEND; END^
CREATE FUNCTION FGENB19 (A INTEGER) RETURNS INTEGER AS BEGIN while (gen_id(GG, 1) < 200) do A = A + 1; return A; END^
CREATE PROCEDURE PGENB19 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN while (gen_id(GG, 1) < 200) do A = A + 1; R = A; SUSPEND; END^
CREATE FUNCTION FGENB20 (A INTEGER) RETURNS INTEGER AS BEGIN A = next value for GG * 2 - next value for GG; return A; END^
CREATE PROCEDURE PGENB20 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN A = next value for GG * 2 - next value for GG; R = A; SUSPEND; END^
CREATE FUNCTION FGENB21 (A INTEGER) RETURNS INTEGER AS BEGIN return gen_id(GG, A * 2) / 2 - 1; END^
CREATE PROCEDURE PGENB21 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = gen_id(GG, A * 2) / 2 - 1; SUSPEND; END^
CREATE FUNCTION FGENB22 (A INTEGER) RETURNS INTEGER AS BEGIN return 10 / (gen_id(GG, 1) - gen_id(GG, 0)); END^
CREATE PROCEDURE PGENB22 RETURNS (R INTEGER) AS DECLARE A INTEGER = 3; BEGIN R = 10 / (gen_id(GG, 1) - gen_id(GG, 0)); SUSPEND; END^
SET TERM ;^
COMMIT;
SET LIST ON;
SELECT FGEN(5) R FROM RDB$DATABASE;
SELECT FGEN2(1) R FROM RDB$DATABASE;
SELECT FGENB1(3) F1 FROM RDB$DATABASE; SELECT R P1 FROM PGENB1;
SELECT FGENB2(3) F2 FROM RDB$DATABASE; SELECT R P2 FROM PGENB2;
SELECT FGENB3(3) F3 FROM RDB$DATABASE; SELECT R P3 FROM PGENB3;
SELECT FGENB4(3) F4 FROM RDB$DATABASE; SELECT R P4 FROM PGENB4;
SELECT FGENB5(3) F5 FROM RDB$DATABASE; SELECT R P5 FROM PGENB5;
SELECT FGENB6(3) F6 FROM RDB$DATABASE; SELECT R P6 FROM PGENB6;
SELECT FGENB7(3) F7 FROM RDB$DATABASE; SELECT R P7 FROM PGENB7;
SELECT FGENB8(3) F8 FROM RDB$DATABASE; SELECT R P8 FROM PGENB8;
SELECT FGENB9(3) F9 FROM RDB$DATABASE; SELECT R P9 FROM PGENB9;
SELECT FGENB10(3) F10 FROM RDB$DATABASE; SELECT R P10 FROM PGENB10;
SELECT FGENB11(3) F11 FROM RDB$DATABASE; SELECT R P11 FROM PGENB11;
SELECT FGENB12(3) F12 FROM RDB$DATABASE; SELECT R P12 FROM PGENB12;
SELECT FGENB13(3) F13 FROM RDB$DATABASE; SELECT R P13 FROM PGENB13;
SELECT FGENB14(3) F14 FROM RDB$DATABASE; SELECT R P14 FROM PGENB14;
SELECT FGENB15(3) F15 FROM RDB$DATABASE; SELECT R P15 FROM PGENB15;
SELECT FGENB16(3) F16 FROM RDB$DATABASE; SELECT R P16 FROM PGENB16;
SELECT FGENB17(3) F17 FROM RDB$DATABASE; SELECT R P17 FROM PGENB17;
SELECT FGENB18(3) F18 FROM RDB$DATABASE; SELECT R P18 FROM PGENB18;
SELECT FGENB19(3) F19 FROM RDB$DATABASE; SELECT R P19 FROM PGENB19;
SELECT FGENB20(3) F20 FROM RDB$DATABASE; SELECT R P20 FROM PGENB20;
SELECT FGENB21(3) F21 FROM RDB$DATABASE; SELECT R P21 FROM PGENB21;
SELECT FGENB22(3) F22 FROM RDB$DATABASE; SELECT R P22 FROM PGENB22;
SELECT GEN_ID(GG, 0) G FROM RDB$DATABASE;
SELECT RDB$FUNCTION_NAME, HEX_ENCODE(CAST(RDB$FUNCTION_BLR AS VARCHAR(2000) CHARACTER SET OCTETS)) B FROM RDB$FUNCTIONS WHERE RDB$FUNCTION_NAME STARTING 'FGEN' ORDER BY 1;
SQL
gen_c=$(rows_of "127.0.0.1/$((PORT+1)):$A"); gen_e=$(rows_of "127.0.0.1/$REAL:$B")
kill $srv2 2>/dev/null; wait $srv2 2>/dev/null
check "generators beside calls, in expressions and conditions: answers, the generator after them, BLR" "$gen_c" "$gen_e"
ran=$((ran + 1))
case "$gen_e" in *"R 11|"*"FGEN2"*) echo "OK   the engine ran the generator bodies" ;; *) echo "DIFF the engine: [$gen_e]"; fail=1 ;; esac

gf=$("$GFIX" -v -full -user "$U" -pas "$P" "$A" 2>&1)
ran=$((ran + 1))
if [ -z "$gf" ]; then echo "OK   gfix -v -full clean on fc's file"; else echo "DIFF gfix: $gf"; fail=1; fi

echo "ran $ran checks"
exit $fail
