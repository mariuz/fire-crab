#!/bin/bash
# A SELECT SERVED BY THE BLR PATH - SQL -> fire-crab-dsql's BLR ->
# fire-crab-exe's record sources -> rows: item 3 of
# docs/roadmap.md, moving SQL execution out of `wire` one
# statement family at a time. The route is EXPERIMENTAL and off unless
# FC_EXEC_SELECT is set; this gate runs the server with it ON and holds
# every answer to the engine's.
#
# A cell proves TWO things: the rows are the engine's, AND the BLR path
# served them - the server's trace names each statement it served
# (`exe_select served`), so a cell the interpreter quietly answered (the
# route declining) cannot pass as a measurement of the executor. A
# `declined` cell pins the opposite: a shape the route must leave to the
# interpreter, still answered right.
#
# Slice 1: no parameters, every output an exact numeric or a temporal.
# Found on the way: fire-crab-exe ordered no DATE / TIME / TIMESTAMP - a
# sort called them equal and MIN / MAX kept the first (`MAX(D)` answered
# the earliest date); an unorderable pair of non-NULL values now FAILS the
# run instead (the caller falls back), and the temporal kinds order.
#
#   qa/serve-real-exeselect.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4649}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/exs-eng-$PORT.fdb"; FC="$D/exs-fc-$PORT.fdb"
LOG="/tmp/fc-serve-exs-$PORT.log"
mkdir -p "$D"
sudo -n rm -f "$ENG" "$FC" 2>/dev/null; rm -f "$ENG" "$FC" 2>/dev/null
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INT PRIMARY KEY, N NUMERIC(9,2), B BIGINT, D DATE, TS TIMESTAMP, TM TIME, S VARCHAR(10), G SMALLINT);
INSERT INTO T VALUES (1, 1.50, 10, DATE '2024-01-02', TIMESTAMP '2024-01-02 10:00:00', TIME '10:00:00', 'abc', 1);
INSERT INTO T VALUES (2, -2.25, NULL, DATE '2024-03-04', TIMESTAMP '2023-12-31 23:59:59', TIME '09:30:00', 'xyz', 1);
INSERT INTO T VALUES (3, NULL, 30, NULL, NULL, NULL, NULL, 2);
INSERT INTO T VALUES (4, 7.00, 30, DATE '2023-06-15', TIMESTAMP '2024-01-02 09:59:59', TIME '23:00:00', 'abc', 2);
CREATE TABLE U (ID INT, T_ID INT, V NUMERIC(18,4));
INSERT INTO U VALUES (10, 1, 0.5);
INSERT INTO U VALUES (11, 1, 1.25);
INSERT INTO U VALUES (12, 4, -3);
CREATE TABLE W (ID INT, V VARCHAR(10) CHARACTER SET UTF8, K CHAR(3) CHARACTER SET UTF8);
INSERT INTO W VALUES (1, 'café', 'é');
INSERT INTO W VALUES (2, 'Zeta', 'ab');
INSERT INTO W VALUES (3, NULL, NULL);
INSERT INTO W VALUES (4, 'abc', 'ab');
CREATE TABLE DU (ID INT, S VARCHAR(10) CHARACTER SET UTF8);
INSERT INTO DU VALUES (1, 'a');
INSERT INTO DU VALUES (2, 'a ');
INSERT INTO DU VALUES (3, 'a  ');
INSERT INTO DU VALUES (4, 'ab');
INSERT INTO DU VALUES (5, NULL);
CREATE TABLE DUC (UC VARCHAR(10) CHARACTER SET UTF8 COLLATE UNICODE);
INSERT INTO DUC SELECT S FROM DU;
CREATE TABLE X (ID INT, P VARCHAR(5) CHARACTER SET WIN1252);
INSERT INTO X VALUES (1, 'x');
CREATE VIEW VT AS SELECT ID, N FROM T WHERE ID < 3;
CREATE TABLE A (ID INT, R FLOAT, D DOUBLE PRECISION, N NUMERIC(9,3));
INSERT INTO A VALUES (1, 1.5, 2.675, 2.675);
INSERT INTO A VALUES (2, -2.5, -0.125, -0.125);
INSERT INTO A VALUES (3, 3.14159, 1e300, 123456.789);
INSERT INTO A VALUES (4, 0.1, 0.1, 0.1);
INSERT INTO A VALUES (5, NULL, NULL, NULL);
CREATE TABLE BO (ID INT, B BOOLEAN);
INSERT INTO BO VALUES (1, TRUE);
INSERT INTO BO VALUES (2, FALSE);
INSERT INTO BO VALUES (3, NULL);
CREATE TABLE WI (ID INT, I INT128, N NUMERIC(38,2));
INSERT INTO WI VALUES (1, 170141183460469231731687303715884105727, 1.25);
INSERT INTO WI VALUES (2, -5, -0.5);
INSERT INTO WI VALUES (3, NULL, 123456789012345678901234567890.12);
CREATE TABLE DF (ID INT, A DECFLOAT(16), B DECFLOAT(34), N NUMERIC(9,2));
INSERT INTO DF VALUES (1, 1.0, 1.00, 1.00);
INSERT INTO DF VALUES (2, 2.5, -3E+100, 2.50);
INSERT INTO DF VALUES (3, 1.00, 1E-6000, -1);
INSERT INTO DF VALUES (4, NULL, NULL, NULL);
CREATE TABLE E (ID INT, N INT);
CREATE INDEX E_N ON E (N);
CREATE TABLE Z (ID INT, T TIME WITH TIME ZONE, TS TIMESTAMP WITH TIME ZONE);
INSERT INTO Z VALUES (1, TIME '10:00:00 +02:00', TIMESTAMP '2024-01-02 10:00:00 +02:00');
INSERT INTO Z VALUES (2, TIME '09:30:00 UTC', TIMESTAMP '2023-12-31 23:59:59 UTC');
INSERT INTO Z VALUES (3, NULL, NULL);
INSERT INTO Z VALUES (4, TIME '10:00:00 +02:00', TIMESTAMP '2024-01-02 08:00:00 UTC');
INSERT INTO Z VALUES (5, TIME '07:07:07 Europe/Paris', TIMESTAMP '2024-05-05 10:00:00 Europe/Paris');
CREATE TABLE ZR (ID INT, TS TIMESTAMP WITH TIME ZONE);
INSERT INTO ZR VALUES (1, TIMESTAMP '2024-01-02 10:00:00 +02:00');
INSERT INTO ZR VALUES (2, '9999-12-31 23:00:00 -02:00');
CREATE TABLE BL (ID INT, B BLOB SUB_TYPE TEXT, BB BLOB);
INSERT INTO BL VALUES (1, 'hello blob', 'binary bytes');
INSERT INTO BL VALUES (2, 'second row text blob with more content here', 'more binary');
INSERT INTO BL VALUES (3, NULL, NULL);
CREATE TABLE TIE_I (G INT, V BIGINT);
INSERT INTO TIE_I VALUES (1, 200);
INSERT INTO TIE_I VALUES (1, 1);
INSERT INTO TIE_I VALUES (2, 7);
INSERT INTO TIE_I VALUES (2, 3000000000);
INSERT INTO TIE_I VALUES (2, -5);
INSERT INTO TIE_I VALUES (3, 4294967295);
INSERT INTO TIE_I VALUES (3, -2);
INSERT INTO TIE_I VALUES (3, 4294967296);
INSERT INTO TIE_I VALUES (3, -1);
CREATE TABLE TIE_D (G INT, D DOUBLE PRECISION);
INSERT INTO TIE_D VALUES (1, 1.1);
INSERT INTO TIE_D VALUES (1, 2.0);
CREATE TABLE TIE_V (G INT, V VARCHAR(10));
INSERT INTO TIE_V VALUES (1, 'b');
INSERT INTO TIE_V VALUES (1, 'a ');
INSERT INTO TIE_V VALUES (1, 'aa');
INSERT INTO TIE_V VALUES (2, NULL);
INSERT INTO TIE_V VALUES (2, '');
INSERT INTO TIE_V VALUES (2, 'a');
CREATE TABLE TIE_WH (G INT, H INT, X INT, V VARCHAR(10));
INSERT INTO TIE_WH VALUES (1, 1, 100, 'k');
INSERT INTO TIE_WH VALUES (1, 2, 0, 'k');
CREATE TABLE TIE_U1 (G INT, V INT);
INSERT INTO TIE_U1 VALUES (1, 10);
INSERT INTO TIE_U1 VALUES (1, 30);
CREATE TABLE TIE_U2 (G INT, V INT);
INSERT INTO TIE_U2 VALUES (1, 20);
INSERT INTO TIE_U2 VALUES (1, 40);
CREATE TABLE TIE_W (G INT, A VARCHAR(500), B VARCHAR(500), C VARCHAR(500));
INSERT INTO TIE_W VALUES (1, 'x', 'x', 'x');
INSERT INTO TIE_W VALUES (1, 'a', 'a', 'a');
CREATE TABLE TIE_RN (G INT, V INT);
INSERT INTO TIE_RN VALUES (1, 30);
INSERT INTO TIE_RN VALUES (1, 10);
INSERT INTO TIE_RN VALUES (1, 20);
CREATE TABLE TIE_S (G INT, S1 SMALLINT, S2 SMALLINT);
INSERT INTO TIE_S VALUES (1, 1, 2);
INSERT INTO TIE_S VALUES (1, 2, 1);
CREATE TABLE TIE_TZ (G INT, W TIME WITH TIME ZONE);
INSERT INTO TIE_TZ VALUES (1, TIME '10:00:00 -03:00');
INSERT INTO TIE_TZ VALUES (1, TIME '10:00:00 +05:00');
CREATE TABLE TIE_B (G INT, X BLOB SUB_TYPE TEXT);
INSERT INTO TIE_B VALUES (1, 'zzz');
INSERT INTO TIE_B VALUES (1, 'a');
CREATE TABLE TIE_C (G INT, V VARCHAR(10) CHARACTER SET UTF8 COLLATE UNICODE_CI);
INSERT INTO TIE_C VALUES (1, 'a');
INSERT INTO TIE_C VALUES (1, 'B');
CREATE TABLE TIE_CI (V VARCHAR(10) CHARACTER SET UTF8 COLLATE UNICODE_CI);
INSERT INTO TIE_CI VALUES ('A');
INSERT INTO TIE_CI VALUES ('a');
INSERT INTO TIE_CI VALUES ('B');
INSERT INTO TIE_CI VALUES ('b');
CREATE TABLE TIE_O (G INT, O BOOLEAN);
INSERT INTO TIE_O VALUES (1, TRUE);
INSERT INTO TIE_O VALUES (1, FALSE);
CREATE TABLE DFA (G INT, A DECFLOAT(16), B DECFLOAT(34));
INSERT INTO DFA VALUES (1, '0.1', '0.2');
INSERT INTO DFA VALUES (1, '1.5', '2.25');
INSERT INTO DFA VALUES (2, NULL, NULL);
INSERT INTO DFA VALUES (2, '-0', '0');
CREATE TABLE DFC (V DECFLOAT(34));
INSERT INTO DFC VALUES ('1.5');
INSERT INTO DFC VALUES ('1.500');
INSERT INTO DFC VALUES ('1.50');
INSERT INTO DFC VALUES ('0');
INSERT INTO DFC VALUES ('-0');
INSERT INTO DFC VALUES ('0E5');
INSERT INTO DFC VALUES ('-0E-3');
INSERT INTO DFC VALUES ('0.00');
INSERT INTO DFC VALUES ('99');
INSERT INTO DFC VALUES ('100');
INSERT INTO DFC VALUES ('0.5');
INSERT INTO DFC VALUES ('-3.5');
CREATE TABLE DFS (V DECFLOAT(34));
INSERT INTO DFS VALUES ('NaN');
INSERT INTO DFS VALUES ('sNaN');
INSERT INTO DFS VALUES ('NaN123');
INSERT INTO DFS VALUES ('NaN456');
INSERT INTO DFS VALUES ('Infinity');
INSERT INTO DFS VALUES ('-Infinity');
INSERT INTO DFS VALUES ('-NaN');
INSERT INTO DFS VALUES ('-sNaN');
INSERT INTO DFS VALUES ('NaN999');
INSERT INTO DFS VALUES ('NaN1000');
INSERT INTO DFS VALUES (NULL);
CREATE TABLE DFM (V DECFLOAT(34), W INT);
INSERT INTO DFM VALUES ('1.5', 100);
INSERT INTO DFM VALUES ('1.50', 7);
CREATE TABLE DFN (V DECFLOAT(34));
INSERT INTO DFN VALUES ('1.5');
CREATE TABLE DFO (V DECFLOAT(34));
INSERT INTO DFO VALUES ('88');
INSERT INTO DFO VALUES ('88.0');
INSERT INTO DFO VALUES ('88.00');
INSERT INTO DFO VALUES ('-88');
INSERT INTO DFO VALUES ('-88.0');
INSERT INTO DFO VALUES ('9.99E+33');
INSERT INTO DFO VALUES ('99.9E+32');
INSERT INTO DFO VALUES ('9990000000000000000000000000000000');
INSERT INTO DFO VALUES ('88E-2080');
INSERT INTO DFO VALUES ('880E-2081');
INSERT INTO DFN VALUES (NULL);
INSERT INTO DFN VALUES ('NaN');
INSERT INTO DFN VALUES ('2.5');
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > /tmp/exs-build.log 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' /tmp/exs-build.log; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
FC_EXEC_SELECT=1 FC_EXEC_SELECT_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "$LOG" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; sudo -n rm -f "$ENG" "$FC" 2>/dev/null; rm -f "$ENG" "$FC" 2>/dev/null' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf "%s\nSELECT 'DONE' AS X FROM RDB\$DATABASE;\n" "$2" | timeout -s KILL 60 "$ISQL" -q -ch "${CS:-NONE}" -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' | grep -av '^$' | sed 's/  */ /g; s/ *$//'; }
# route <label> <served|declined> <one SELECT, no trailing ;>
route() {
    ran=$((ran + 1))
    local e c before after
    e=$(run "127.0.0.1/$REAL:$ENG" "$3;")
    before=$(grep -ac "exe_select served [0-9]* rows: \"$(printf '%s' "$3" | sed 's/[][\.*^$/]/\\&/g')\"" "$LOG")
    c=$(run "127.0.0.1/$PORT:$FC" "$3;")
    after=$(grep -ac "exe_select served [0-9]* rows: \"$(printf '%s' "$3" | sed 's/[][\.*^$/]/\\&/g')\"" "$LOG")
    local by; [ "$after" -gt "$before" ] && by=served || by=declined
    if [ "$e" != "$c" ]; then echo "DIFF $1 (the BLR path $by it)"; diff <(printf '%s\n' "$e") <(printf '%s\n' "$c") | head -12 | sed 's/^/     /'; fail=1
    elif [ "$by" != "$2" ]; then echo "FAIL $1 - the BLR path $by it, the cell says $2"; fail=1
    else echo "OK   $1 ($by)"; fi
}

echo "--- 1 one table: scan, filter, sort, limits"
route "1 a scan, exact numerics" served "SELECT ID, N, B, G FROM T ORDER BY ID"
route "1 a filter on a scaled column" served "SELECT ID FROM T WHERE N > 0 ORDER BY ID"
route "1 a sort DESC over a NUMERIC with NULLs" served "SELECT ID, N FROM T ORDER BY N DESC"
route "1 FIRST / SKIP - a NAVIGATED walk, the index serves it in the engine's tie order" declined "SELECT FIRST 2 SKIP 1 ID FROM T ORDER BY ID"
route "1 a text predicate, a numeric output" served "SELECT ID FROM T WHERE S = 'abc' ORDER BY ID"
route "1 an ORDER BY ordinal over computed outputs" served "SELECT ID * 2, N + 1 FROM T ORDER BY 1 DESC"
route "1 IS NULL / IN / BETWEEN" served "SELECT ID FROM T WHERE N IS NULL OR B IN (10, 99) OR ID BETWEEN 3 AND 4 ORDER BY ID"

echo "--- 2 the temporal kinds: ordered, compared, folded"
route "2 a DATE output sorted DESC" served "SELECT ID, D FROM T WHERE D IS NOT NULL ORDER BY D DESC"
route "2 MIN / MAX of a DATE, a TIMESTAMP, a TIME" served "SELECT MAX(D), MIN(D), MAX(TS), MIN(TS), MAX(TM), MIN(TM) FROM T"
route "2 a TIMESTAMP and a TIME sorted" served "SELECT ID, TS, TM FROM T ORDER BY TS, TM"

echo "--- 3 aggregates, grouping, joins"
route "3 COUNT / SUM / MAX over the table" served "SELECT COUNT(*), SUM(N), MAX(B), MIN(G) FROM T"
route "3 GROUP BY a SMALLINT, HAVING" served "SELECT G, COUNT(*), SUM(N) FROM T GROUP BY G HAVING COUNT(*) > 1 ORDER BY G"
route "3 an inner join, a NUMERIC(18,4) output" served "SELECT T.ID, U.V FROM T JOIN U ON U.T_ID = T.ID ORDER BY U.ID"
route "3 a HASH join on exact keys of different scales (1.00 meets 1)" served "SELECT T.ID, U.ID FROM T JOIN U ON U.T_ID * 1.00 = T.ID ORDER BY 2"
route "3 ...a self join, the key on both sides" served "SELECT A.ID, B.ID FROM T A JOIN T B ON B.G = A.G ORDER BY 1, 2"
route "3 ...a NULL key meets nothing" served "SELECT A.ID FROM T A JOIN T B ON B.N = A.N ORDER BY 1"
route "3 EXISTS" served "SELECT ID FROM T WHERE EXISTS (SELECT 1 FROM U WHERE U.T_ID = T.ID) ORDER BY ID"

echo "--- 6 text outputs in their own set (slice 2)"
route "6 a NONE text output, sorted" served "SELECT ID, S FROM T ORDER BY S, ID"
CS=UTF8 route "6 UTF8 text outputs under a UTF8 attachment: VARCHAR / CHAR padding, sorted" served "SELECT ID, V, K FROM W ORDER BY V, ID"
CS=UTF8 route "6 MAX / MIN of text, a text predicate, GROUP BY text" served "SELECT MAX(V), MIN(K) FROM W"
CS=UTF8 route "6 ...a range over text" served "SELECT ID FROM W WHERE V > 'c' ORDER BY ID"
CS=UTF8 route "6 ...GROUP BY a CHAR" served "SELECT K, COUNT(*) FROM W GROUP BY K ORDER BY K"
CS=UTF8 route "6 ...LIKE / STARTING WITH" served "SELECT ID, V FROM W WHERE V STARTING WITH 'c' OR V LIKE 'Z%' ORDER BY 1"
route "6 UTF8 outputs under a NONE attachment" served "SELECT ID, V FROM W ORDER BY ID"
CS=UTF8 route "6 a text in the ATTACHMENT's set under a UTF8 attachment: a literal, a CAST, a concatenation (slice 6)" served "SELECT ID, 'x' || V, CAST(ID AS VARCHAR(5)), 'lit' FROM W ORDER BY ID"
route "6 ...under a NONE attachment, a statement of ASCII only" served "SELECT ID, 'x' || S FROM T ORDER BY ID"

echo "--- 7 bound parameters (slice 3): each ? an input of the procedure, typed as the prepare described it"
if command -v node >/dev/null 2>&1 && node -e 'require("node-firebird")' 2>/dev/null; then
qmsg() { FC_DB="$2" FC_PORT="$1" FC_Q="$3" FC_P="$4" timeout 25 node -e '
  process.on("uncaughtException",()=>{console.log("CONN_ERR");process.exit(1);});
  const F=require("node-firebird");
  const fmt=r=>(!r||!r.length)?"(none)":r.map(x=>Object.values(x).join()).join(";");
  F.attach({host:"127.0.0.1",port:+process.env.FC_PORT,database:process.env.FC_DB,user:"SYSDBA",password:"masterkey",encoding:"UTF8"},(e,db)=>{
    if(e){console.log("CONN_ERR");process.exit(1);}
    db.query(process.env.FC_Q,JSON.parse(process.env.FC_P),(e2,r)=>{
      console.log(e2?("ERR "+e2.message.replace(/\s+/g," ").trim()):("rows "+fmt(r)));
      db.detach();process.exit(0);
    });
  });' 2>/dev/null; }
proute() { # <label> <served|declined> <sql> <json params>
    ran=$((ran + 1))
    local e c before after pat
    pat="exe_select served [0-9]* rows: \"$(printf '%s' "$3" | sed 's/[][\.*^$/]/\\&/g')\""
    e=$(qmsg "$REAL" "$ENG" "$3" "$4"); before=$(grep -ac "$pat" "$LOG")
    c=$(qmsg "$PORT" "$FC" "$3" "$4"); after=$(grep -ac "$pat" "$LOG")
    local by; [ "$after" -gt "$before" ] && by=served || by=declined
    case "$e$c" in *CONN_ERR*) echo "FAIL $1 - a connection died [$e] [$c]"; fail=1; return;; esac
    if [ "$e" != "$c" ]; then echo "DIFF $1 (the BLR path $by it)"; echo "     eng=[$e]"; echo "     fc =[$c]"; fail=1
    elif [ "$by" != "$2" ]; then echo "FAIL $1 - the BLR path $by it, the cell says $2"; fail=1
    else echo "OK   $1 ($by) [$e]"; fi
}
proute "7 an INTEGER parameter in a range - NAVIGATED" declined "SELECT ID FROM T WHERE ID > ? ORDER BY ID" '[1]'
proute "7 two parameters, BETWEEN, an aggregate" served "SELECT COUNT(*), SUM(N) FROM T WHERE ID BETWEEN ? AND ?" '[2, 4]'
proute "7 a text parameter against a UTF8 column" served "SELECT ID, V FROM W WHERE V = ? ORDER BY ID" '["café"]'
proute "7 LIKE a parameter" served "SELECT ID FROM W WHERE V LIKE ? ORDER BY ID" '["%e%"]'
proute "7 a CHAR column's padding against a parameter" served "SELECT ID, K FROM W WHERE K = ? ORDER BY ID" '["ab"]'
proute "7 FIRST with a parameterised filter" served "SELECT FIRST 1 ID FROM T WHERE ID >= ? ORDER BY ID DESC" '[1]'
proute "7 a NULL bound" served "SELECT COUNT(*) FROM T WHERE N = ?" '[null]'
proute "7 a DATE parameter" served "SELECT ID FROM T WHERE D < ? ORDER BY ID" '["2024-02-01"]'
echo "--- 8 DECLINED bound values: the engine compares what the move would change"
proute "8 a fractional bound against an INTEGER slot - no row equals 2.4, the move made it 2" declined "SELECT ID FROM T WHERE ID = ? ORDER BY ID" '["2.4"]'
proute "8 ...COALESCE of 1.25 described INTEGER - the executor kept the double and encoded 0" declined "SELECT COALESCE(?, 0) FROM T WHERE ID = 1" '[1.25]'
proute "8 a TIMESTAMP message into a TIME slot - the engine promotes the TIME to TODAY" declined "SELECT ID FROM T WHERE IIF(TM = ?, 1, 0) = 1 ORDER BY ID" '["2024-01-10 10:00:00"]'
proute "8 a negated parameter" served "SELECT ID FROM T WHERE -CAST(? AS INTEGER) = -2" '[2]'
proute "8 control: a whole number bound - NAVIGATED" declined "SELECT ID FROM T WHERE ID = ? ORDER BY ID" '[2]'
else echo "SKIP 7 node-firebird not resolvable"; fi

echo "--- 4 DECLINED: the interpreter answers, right"
route "4 a codepage relation (the executor orders by code point, WIN1252 by byte)" declined "SELECT ID FROM X ORDER BY ID"
route "4 a DATE literal in the predicate (slice 14: the BLR compiler takes the ISO spelling)" served "SELECT ID FROM T WHERE D > DATE '2024-02-01' ORDER BY ID"
route "4 ...a TIMESTAMP and a TIME literal" served "SELECT ID FROM T WHERE TS < TIMESTAMP '2024-01-02 10:00:00' OR TM = TIME '23:00:00' ORDER BY ID"
route "4 ...a one-digit spelling serves (slice 64: the compiler takes 1-2 digit fields)" served "SELECT ID FROM T WHERE D = DATE '2024-3-4' ORDER BY ID"
route "4 ...a month-day-year guess still declines" declined "SELECT ID FROM T WHERE D = DATE '12-2-1'"
route "4 a CAST to TIMESTAMP" served "SELECT CAST(D AS TIMESTAMP) FROM T ORDER BY ID"
route "4 a DOUBLE output" served "SELECT CAST(N AS DOUBLE PRECISION) FROM T ORDER BY ID"
echo "--- 10 the approximate kinds (slice 5): compared and folded as doubles, FLOAT beside FLOAT or exact in SINGLE precision"
route "10 DOUBLE and FLOAT outputs" served "SELECT ID, R, D FROM A ORDER BY ID"
route "10 SUM / AVG over the approximate kinds decline (the sum depends on its order and overflows to a raise: aggfold)" declined "SELECT SUM(R), AVG(R), SUM(D), AVG(D), MIN(R), MAX(D) FROM A"
route "10 HAVING SUM(D) - the fold SKIPPED a double and answered no rows; it declines now" declined "SELECT COUNT(*) FROM A HAVING SUM(D) > 1"
route "10 ...AVG(R)" declined "SELECT COUNT(*) FROM A HAVING AVG(R) > 0"
route "10 a FLOAT 0.1 is NOT > 0.1: single precision" served "SELECT ID FROM A WHERE R > 0.1 ORDER BY ID"
route "10 ...and = 0.1" served "SELECT ID FROM A WHERE R = 0.1 ORDER BY ID"
route "10 a FLOAT beside a DOUBLE compares in double" served "SELECT ID FROM A WHERE R < D ORDER BY ID"
route "10 an exact column beside a DOUBLE" served "SELECT ID FROM A WHERE N = D ORDER BY ID"
route "10 sorted DESC, NULLs" served "SELECT ID, R FROM A ORDER BY R DESC"
route "10 GROUP BY / DISTINCT a FLOAT" served "SELECT R, COUNT(*) FROM A GROUP BY R ORDER BY 1"
# --- 16. SYSTEM FUNCTIONS (exe slice 16): blr_sys_function evaluated with the engine's laws ---------------
route "16 ABS / SIGN / FLOOR / CEILING / ROUND / TRUNC over exacts" served "SELECT ID, ABS(N), SIGN(N), FLOOR(N), CEILING(N), ROUND(N), TRUNC(N), ABS(B), FLOOR(G) FROM T ORDER BY ID"
route "16 ROUND / TRUNC at a scale keep the storage scale; MOD rounds its operands" served "SELECT ID, ROUND(N, 1), TRUNC(N, 1), ROUND(N, -1), ROUND(N, 5), MOD(ID, 2), MOD(N, 2), MOD(B, 7) FROM T ORDER BY ID"
route "16 FLOOR / CEILING / ABS / SIGN over doubles keep the negative zero" served "SELECT ID, FLOOR(D), CEILING(D), ABS(D), SIGN(D), FLOOR(R), CEILING(R) FROM A ORDER BY ID"
route "16 ROUND / TRUNC of a double go through the engine's integer path: unconverted (declined)" declined "SELECT ID, ROUND(D), TRUNC(D) FROM A ORDER BY ID"
route "16 the double functions" served "SELECT ID, SQRT(ID), EXP(ID), LN(ID), LOG(2, ID), LOG10(ID), POWER(ID, 2), PI(), SIN(ID), COS(ID), TAN(ID), ATAN2(ID, 2), SINH(ID), ACOSH(ID), POWER(N, 2) FROM T ORDER BY ID"
CS=UTF8 route "16 the text functions in characters" served "SELECT ID, LEFT(S, 2), RIGHT(S, 2), LPAD(S, 5, 'x'), RPAD(S, 5), REVERSE(S), REPLACE(S, 'a', 'Q'), POSITION('b' IN S), POSITION('c', S, 2), OVERLAY(S PLACING 'ZZ' FROM 2), OVERLAY(S PLACING 'ZZ' FROM 2 FOR 1), ASCII_VAL(S), UNICODE_VAL(S), HEX_ENCODE(S), BASE64_ENCODE(S) FROM T ORDER BY ID"
CS=UTF8 route "16 ASCII_CHAR / UNICODE_CHAR / the BIN_ functions" served "SELECT ASCII_CHAR(65), UNICODE_CHAR(233), BIN_AND(7, 3), BIN_OR(1, 2), BIN_XOR(7, 2), BIN_SHL(7, 2), BIN_SHR(-7, 1), BIN_NOT(7), BIN_AND(7, 3, 1) FROM RDB\$DATABASE"
CS=UTF8 route "16 MAXVALUE / MINVALUE under the comparison, NULL if any is" served "SELECT ID, MAXVALUE(ID, B), MINVALUE(N, ID), MAXVALUE(S, 'm'), MINVALUE(D, DATE '2024-01-01') FROM T ORDER BY ID"
route "16 DATEADD by calendar and by ticks, a fraction rounded" served "SELECT ID, DATEADD(DAY, 1, D), DATEADD(MONTH, 1, D), DATEADD(1 YEAR TO D), DATEADD(WEEK, 1, D), DATEADD(HOUR, 1, TS), DATEADD(MINUTE, 5, TM), DATEADD(MILLISECOND, 1500, TS), DATEADD(1.5 DAY TO D), DATEADD(-1 MONTH TO TIMESTAMP '2024-03-31 01:02:03') FROM T ORDER BY ID"
route "16 DATEDIFF by field, MILLISECOND as NUMERIC(18,1)" served "SELECT ID, DATEDIFF(DAY, D, TS), DATEDIFF(MONTH, D, DATE '2024-06-15'), DATEDIFF(YEAR, D, TS), DATEDIFF(HOUR, TS, TIMESTAMP '2024-01-02 12:00:00'), DATEDIFF(MINUTE, TM, TIME '12:00:00'), DATEDIFF(SECOND, TM, TIME '12:00:00'), DATEDIFF(MILLISECOND, TM, TIME '10:00:01') FROM T ORDER BY ID"
route "16 FIRST_DAY / LAST_DAY keep a TIMESTAMP's time" served "SELECT ID, FIRST_DAY(OF MONTH FROM D), LAST_DAY(OF MONTH FROM D), FIRST_DAY(OF YEAR FROM TS), LAST_DAY(OF YEAR FROM TS) FROM T ORDER BY ID"
route "16 system functions in a WHERE" served "SELECT ID FROM T WHERE ABS(N) > 2 AND MOD(ID, 2) = 1 AND DATEDIFF(DAY, D, DATE '2024-12-31') > 100 ORDER BY ID"
route "16 HASH is the engine's 64-bit ELF hash over the text bytes, a number rendered first" served "SELECT ID, HASH(S), HASH(N), HASH(ID), HASH(B), HASH(0 - ID) FROM T ORDER BY ID"
route "16 HASH .. USING an algorithm is unconverted (declined)" declined "SELECT ID, HASH(S USING SHA1) FROM T ORDER BY ID"
route "16 ROUND of a double at a scale is unconverted (declined)" declined "SELECT ID, ROUND(D, 2) FROM A ORDER BY ID"
route "16 a domain error is the engine's raise (declined)" declined "SELECT SQRT(-1) FROM RDB\$DATABASE"
route "16 MOD by zero is the engine's 22012 (declined)" declined "SELECT ID, MOD(ID, 0) FROM T ORDER BY ID"
# --- 17. STATISTICAL AGGREGATES (exe): blr_agg_function folded in DOUBLE, the interpreter's measured laws ---
route "17 VAR_POP / VAR_SAMP / STDDEV_POP / STDDEV_SAMP over exacts" served "SELECT VAR_POP(N), VAR_SAMP(N), STDDEV_POP(N), STDDEV_SAMP(N), VAR_SAMP(B), STDDEV_POP(ID) FROM T"
route "17 ...grouped: the engine folds in its SORT's order (declined)" declined "SELECT G, VAR_POP(N), VAR_SAMP(N), STDDEV_SAMP(B), COUNT(*) FROM T GROUP BY G ORDER BY G"
route "17 CORR / COVAR_POP / COVAR_SAMP / REGR_* over (Y, X)" served "SELECT CORR(N, ID), COVAR_POP(N, ID), COVAR_SAMP(B, ID), REGR_SLOPE(N, ID), REGR_INTERCEPT(N, ID), REGR_R2(N, ID), REGR_COUNT(B, N), REGR_AVGX(N, ID), REGR_AVGY(N, ID), REGR_SXX(N, ID), REGR_SXY(N, ID), REGR_SYY(N, ID) FROM T"
route "17 ...a NULL on either side skips the pair; a zero variance is NULL" served "SELECT CORR(B, ID), REGR_SLOPE(ID, B), REGR_R2(G, G), REGR_COUNT(B, N), VAR_SAMP(B) FROM T WHERE ID > 1"
route "17 over doubles and a FLOAT, 1e300 among them" served "SELECT VAR_POP(D), VAR_SAMP(R), STDDEV_POP(D), STDDEV_SAMP(R), CORR(D, R), REGR_SLOPE(R, ID) FROM A"
route "17 ...over an expression" served "SELECT VAR_SAMP(N * 2 + ID), CORR(N + 1, ID * 3) FROM T"
route "17 over an INT128: the DECIMAL128 path (declined)" declined "SELECT VAR_SAMP(I) FROM WI"
route "17 over a DECFLOAT: the DECIMAL128 path (declined)" declined "SELECT STDDEV_POP(A) FROM DF"
# --- 18. LIST (exe): ungrouped, in scan order; its BLOB result reached through a CAST / CHAR_LENGTH -------
CS=UTF8 route "18 LIST in scan order, NULLs skipped, the default separator" served "SELECT CAST(LIST(S) AS VARCHAR(100)) FROM T"
CS=UTF8 route "18 ...a written separator" served "SELECT CAST(LIST(S, ' - ') AS VARCHAR(100)) FROM T"
CS=UTF8 route "18 ...DISTINCT: sorted and unique" served "SELECT CAST(LIST(DISTINCT S) AS VARCHAR(100)) FROM T"
CS=UTF8 route "18 ...an INTEGER operand rendered" served "SELECT CAST(LIST(ID, ';') AS VARCHAR(100)) FROM T"
CS=UTF8 route "18 ...CHAR_LENGTH of it" served "SELECT CHAR_LENGTH(LIST(S)) FROM T"
CS=UTF8 route "18 ...over no row: NULL" served "SELECT CAST(LIST(S) AS VARCHAR(100)) FROM T WHERE ID > 99"
CS=UTF8 route "18 ...WITHIN GROUP by a key" served "SELECT CAST(LIST(S, ',') WITHIN GROUP (ORDER BY ID DESC) AS VARCHAR(100)) FROM T"
CS=UTF8 route "18 ...WITHIN GROUP: a tie between different values is the sort's order (declined)" declined "SELECT CAST(LIST(S, ',') WITHIN GROUP (ORDER BY G) AS VARCHAR(100)) FROM T"
CS=UTF8 route "18 grouped LIST folds in the sort's order (declined)" declined "SELECT G, CAST(LIST(S) AS VARCHAR(100)) FROM T GROUP BY G ORDER BY G"
# --- 19. STATISTICAL AGGREGATES over exact sums; windows stay with the interpreter here -------------------
# The route declines EVERY window (the 2026-10-06 tie guard), so exe's statistical
# window functions run only inside stored routines - pinned in qa/exe-run-blr.sh.
# These cells hold the route's answer, which must stay the engine's.
route "19 OVER (): declined at the route's window guard" declined "SELECT ID, VAR_SAMP(N) OVER (), STDDEV_POP(ID) OVER () FROM T ORDER BY ID"
route "19 OVER (ORDER BY a unique key): running, declined likewise" declined "SELECT ID, VAR_POP(N) OVER (ORDER BY ID), STDDEV_SAMP(N) OVER (ORDER BY ID) FROM T ORDER BY ID"
route "19 ...partitioned and running" declined "SELECT ID, VAR_SAMP(N) OVER (PARTITION BY G ORDER BY ID), CORR(N, ID) OVER (PARTITION BY G ORDER BY ID) FROM T ORDER BY ID"
route "19 ...a sliding ROWS frame" declined "SELECT ID, VAR_POP(N) OVER (ORDER BY ID ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) FROM T ORDER BY ID"
route "19 ...doubles, running" declined "SELECT ID, VAR_SAMP(D) OVER (ORDER BY ID), REGR_SLOPE(D, ID) OVER (ORDER BY ID) FROM A ORDER BY ID"
route "19 grouped statistical aggregates over small integers: exact, served" served "SELECT G, VAR_SAMP(ID), STDDEV_POP(B), CORR(ID, G) FROM T GROUP BY G ORDER BY G"
route "10 IN over a FLOAT (slice 15: the items are typed among THEMSELVES - int64 scale -1 here - and the FLOAT operand never shapes them, measured; promoted from declined)" served "SELECT ID FROM A WHERE R IN (0.1, 1.5) ORDER BY ID"
route "10 BETWEEN over a DOUBLE" served "SELECT ID, D FROM A WHERE D BETWEEN 0 AND 3 ORDER BY D"
route "10 MIN / MAX keep the kind" served "SELECT MIN(R), MAX(D), MAX(R) FROM A"
route "10 arithmetic over a double: IEEE, an integer operand exact under 2^53 (slice 10)" served "SELECT D * 2, R * 3, D + R, R / 3 FROM A ORDER BY ID"
route "10 ...a scaled operand joins as its double" served "SELECT N * D FROM A ORDER BY ID"
route "10 ...and a division by zero (the engine raises)" declined "SELECT D / 0 FROM A WHERE ID = 1"
echo "--- 11 BOOLEAN (slice 7): outputs, TRUE / FALSE literals, ordered FALSE before TRUE"
route "11 a BOOLEAN output" served "SELECT ID, B FROM BO ORDER BY ID"
route "11 = TRUE" served "SELECT ID FROM BO WHERE B = TRUE"
route "11 = FALSE OR IS NULL" served "SELECT ID FROM BO WHERE B = FALSE OR B IS NULL ORDER BY ID"
route "11 GROUP BY, sorted" served "SELECT B, COUNT(*) FROM BO GROUP BY B ORDER BY 1"
route "11 MAX / MIN" served "SELECT MAX(B), MIN(B) FROM BO"
echo "--- 12 INT128 / NUMERIC(38) (slice 8)"
route "12 INT128 and NUMERIC(38,2) outputs at their extremes" served "SELECT ID, I, N FROM WI ORDER BY ID"
route "12 compared and sorted" served "SELECT ID, I FROM WI WHERE I > -10 ORDER BY I DESC"
route "12 MAX / MIN / COUNT" served "SELECT MAX(I), MIN(N), COUNT(I) FROM WI"
route "12 SUM and AVG over INT128, far from its range" served "SELECT SUM(N), AVG(N), SUM(N + ID) FROM WI"
route "12 ...grouped" served "SELECT MOD(ID, 2), SUM(N), AVG(N), COUNT(*) FROM WI GROUP BY 1"
route "12 ...near its range declines (where it overflows is the engine's summation order: aggfold)" declined "SELECT SUM(I) FROM WI"
route "12 arithmetic in the exact scale rules" served "SELECT I + 1, N * 2 FROM WI WHERE ID = 2"
echo "--- 13 DECFLOAT read-only (slice 11): outputs, compared by VALUE, MIN / MAX"
route "13 DECFLOAT(16) / (34) outputs, their cohorts kept" served "SELECT ID, A, B FROM DF ORDER BY ID"
route "13 = an exact literal: 1.0 and 1.00 are 1" served "SELECT ID FROM DF WHERE A = 1 ORDER BY ID"
route "13 beside an exact column" served "SELECT ID FROM DF WHERE A > N ORDER BY ID"
route "13 MAX / MIN at the exponent extremes" served "SELECT MAX(B), MIN(B) FROM DF"
route "13 GROUP BY a DECFLOAT serves (slice 67: the cohort law)" served "SELECT A, COUNT(*) FROM DF GROUP BY A"
route "13 arithmetic over DECFLOAT (slice 40 serves it)" served "SELECT A * 2 FROM DF WHERE ID = 2"
echo "--- 14 INDEX retrieval (slice 13): an equality or a range on an indexed exact column"
route "14 the PRIMARY KEY by equality" served "SELECT ID, N FROM T WHERE ID = 2"
route "14 ...by a parameter-free range, both bounds - NAVIGATED" declined "SELECT ID FROM T WHERE ID BETWEEN 2 AND 3 ORDER BY ID"
route "14 ...an open range, mirrored - NAVIGATED too" declined "SELECT ID FROM T WHERE 2 < ID ORDER BY ID"
route "14 ...an open range, mirrored, in no order" served "SELECT ID FROM T WHERE 2 < ID"
route "14 ...a value the column cannot hold matches nothing" served "SELECT ID FROM T WHERE ID = 2.5"
echo "--- 9 system relations: their formats are built in, never stored (slice 4)"
route "9 a SYSTEM relation, numeric outputs" served "SELECT RDB\$RELATION_ID, RDB\$SYSTEM_FLAG FROM RDB\$RELATIONS WHERE RDB\$RELATION_ID < 12"
route "9 ...an aggregate over one" served "SELECT COUNT(*), MAX(RDB\$FIELD_POSITION) FROM RDB\$RELATION_FIELDS WHERE RDB\$SYSTEM_FLAG = 0"
route "9 ...joined to a user table's count" served "SELECT COUNT(*) FROM RDB\$RELATIONS R JOIN RDB\$RELATION_FIELDS F ON F.RDB\$RELATION_NAME = R.RDB\$RELATION_NAME WHERE R.RDB\$SYSTEM_FLAG = 0"
route "9 ...an IN list over a system NAME column (each literal cast to CHAR(63) set 4: the built-in format typed)" served "SELECT COUNT(*) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME IN ('RDB\$DATABASE', 'RDB\$FIELDS', 'NOPE')"
route "9 ...NOT IN beside a numeric key" served "SELECT COUNT(*) FROM RDB\$RELATIONS WHERE RDB\$RELATION_ID < 12 AND RDB\$RELATION_NAME NOT IN ('RDB\$DATABASE')"
route "9 a VIRTUAL relation declines (its rows are computed)" declined "SELECT MON\$PAGE_SIZE FROM MON\$DATABASE"
route "9 ...and a MON\$ column beside a numeric expression" declined "SELECT MON\$SQL_DIALECT + 0 FROM MON\$DATABASE"
route "4 a view joined to a table, expanded" served "SELECT COUNT(*) FROM VT JOIN U ON U.T_ID = VT.ID"
route "4 a text literal against an INTEGER over an EMPTY indexed table (the engine raises at compile)" declined "SELECT ID FROM E WHERE N = 'x'"

echo "--- 5 the BLR compiler: an ORDER BY ordinal is the item it names"
both() { ran=$((ran + 1)); local e c; e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "$e" = "$c" ]; then echo "OK   $1"; else echo "DIFF $1"; diff <(printf '%s\n' "$e") <(printf '%s\n' "$c") | head -12 | sed 's/^/     /'; fail=1; fi; }
both "5 CREATE PROCEDURE over FOR SELECT .. ORDER BY 2 DESC, 1 / an aggregate's 2 / an expression's 1 (refused before)" "SET TERM ^;
CREATE PROCEDURE PO1 RETURNS (R INT, Q NUMERIC(9,2)) AS BEGIN FOR SELECT ID, N FROM T ORDER BY 2 DESC, 1 INTO :R, :Q DO SUSPEND; END^
CREATE PROCEDURE PO3 RETURNS (R INT, Q BIGINT) AS BEGIN FOR SELECT G, COUNT(*) FROM T GROUP BY G ORDER BY 2 DESC, 1 INTO :R, :Q DO SUSPEND; END^
CREATE PROCEDURE PO5 RETURNS (R BIGINT) AS BEGIN FOR SELECT ID * 2 FROM T ORDER BY 1 DESC INTO :R DO SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT * FROM PO1; SELECT * FROM PO3; SELECT * FROM PO5;"
rec() { ran=$((ran + 1)); local e c; e=$(run "127.0.0.1/$REAL:$ENG" "$2" | tr '\n' '|'); c=$(run "127.0.0.1/$PORT:$FC" "$2" | tr '\n' '|')
    if [ "$e" != "$3" ]; then echo "FAIL $1 - THE ENGINE ANSWERS [$e], not the pinned [$3]"; fail=1
    elif [ "$c" = "$e" ]; then echo "FAIL $1 - now agrees; promote the cell"; fail=1
    elif [ "$c" != "$4" ]; then echo "FAIL $1 - this server answers [$c], not the recorded [$4]"; fail=1
    else echo "OK   $1 (recorded)"; fi; }
rec "5 RECORDED an ordinal past the select list: the engine's -104 vector, a bare refusal here" "SET TERM ^;
CREATE PROCEDURE PO7 RETURNS (R INT) AS BEGIN FOR SELECT ID FROM T ORDER BY 2 INTO :R DO SUSPEND; END^
SET TERM ;^
ROLLBACK;" 'Statement failed, SQLSTATE = 42000|unsuccessful metadata update|-CREATE PROCEDURE "PUBLIC"."PO7" failed|-Dynamic SQL Error|-SQL error code = -104|-Invalid column position used in the ORDER BY clause|X|======|DONE|' 'Statement failed, SQLSTATE = 42000|Dynamic SQL Error|X|======|DONE|'

echo "--- 38 BLOB and WITH TIME ZONE outputs on the BLR path (slice 38)"
route "38 a BLOB SUB_TYPE TEXT output" served "SELECT ID, B FROM BL ORDER BY ID"
route "38 a binary BLOB output" served "SELECT ID, BB FROM BL ORDER BY ID"
route "38 TIME / TIMESTAMP WITH TIME ZONE outputs" served "SELECT ID, T, TS FROM Z ORDER BY ID"
route "38 ...filtered on a plain column" served "SELECT ID, TS FROM Z WHERE ID > 2 ORDER BY ID"
route "38 ORDER BY a zoned column (UTC instant)" served "SELECT ID, TS FROM Z ORDER BY TS, ID"
route "38 ORDER BY TIME WITH TIME ZONE" served "SELECT ID, T FROM Z ORDER BY T, ID"
route "38 ORDER BY zoned, true ties keep scan order" served "SELECT ID, TS FROM Z ORDER BY TS"
route "38 WHERE zoned IS NULL" served "SELECT ID FROM Z WHERE TS IS NULL OR T IS NULL ORDER BY ID"
route "38 MIN / MAX over zoned columns" served "SELECT MIN(TS), MAX(TS), MIN(T), MAX(T) FROM Z"
route "38 a zoned equi-join" served "SELECT A.ID, B.ID FROM Z A JOIN Z B ON B.TS = A.TS ORDER BY 1, 2"
route "38 UNION ALL over zoned serves, branch order" served "SELECT TS FROM Z UNION ALL SELECT TS FROM Z"
# NOTE (slice 38 finding, resolved by slice 39): UNION ALL with ORDER BY
# over TRUE ties was a served-wrong on BOTH fc executors - and the cause
# was not the union at all but the sort's full-record tiebreak, which
# section 39 pins cell by cell (the "39 UNION ALL + ORDER BY" cell is
# this note's shape, now served).
route "38 CAST from BLOB declines to the interpreter" declined "SELECT CAST(B AS VARCHAR(20)) FROM BL ORDER BY ID"
route "38 a past-calendar instant declines to the 22008 raise" declined "SELECT ID, TS FROM ZR ORDER BY ID"
# GROUP BY / DISTINCT / UNION DISTINCT over tz keys: the route must DECLINE -
# the interpreter refuses (the engine's tie representative flips with plan
# shape, pinned in serve-real-tzdml.sh) and the route serving it would be a
# served-wrong. fc-only pins: the engine's representative is not pinned here.
dec() { # <label> <sql>
    ran=$((ran + 1))
    local c before after
    before=$(grep -ac "exe_select served [0-9]* rows: \"$(printf '%s' "$2" | sed 's/[][\.*^$/]/\\&/g')\"" "$LOG")
    c=$(run "127.0.0.1/$PORT:$FC" "$2;")
    after=$(grep -ac "exe_select served [0-9]* rows: \"$(printf '%s' "$2" | sed 's/[][\.*^$/]/\\&/g')\"" "$LOG")
    case "$c" in *"Dynamic SQL Error"*)
        if [ "$after" -gt "$before" ]; then echo "FAIL $1 - the BLR path SERVED it"; fail=1
        else echo "OK   $1 (declined, interpreter refuses)"; fi;;
        *) echo "DIFF $1 - no refusal: [$c]"; fail=1;; esac
}
dec "38 GROUP BY a zoned column declines (unstable engine representative)" "SELECT TS, COUNT(*) FROM Z GROUP BY TS"
dec "38 DISTINCT over zoned declines" "SELECT DISTINCT TS FROM Z"
dec "38 UNION DISTINCT over zoned declines" "SELECT TS FROM Z UNION SELECT TS FROM Z"

echo "--- 39 the sort-record tiebreak (slice 39): key ties break by the record past the keys"
route "39 int data past 255 orders numerically, raw" served "SELECT V FROM TIE_I WHERE G = 1 ORDER BY G"
route "39 negative int data sorts after positives" served "SELECT V FROM TIE_I WHERE G = 2 ORDER BY G"
route "39 bigint compares the low word first" served "SELECT V FROM TIE_I WHERE G = 3 ORDER BY G"
route "39 double compares the low mantissa first" served "SELECT D FROM TIE_D ORDER BY G"
route "39 varchar length decides before characters" served "SELECT V FROM TIE_V WHERE G = 1 ORDER BY G"
route "39 empty sorts before NULL before a value (interpreter)" declined "SELECT V, OCTET_LENGTH(V) FROM TIE_V WHERE G = 2 ORDER BY G"
route "39 a WHERE-only column breaks ties" served "SELECT H, G FROM TIE_WH WHERE H IN (1, 2) ORDER BY G"
route "39 unreferenced columns do not participate" served "SELECT G, X FROM TIE_WH ORDER BY G"
route "39 ...on the interpreter (OCTET_LENGTH twin)" declined "SELECT G, X, OCTET_LENGTH(V) FROM TIE_WH ORDER BY G"
route "39 DESC keys still break ties ascending" served "SELECT V FROM TIE_RN ORDER BY G DESC"
route "39 UNION ALL + ORDER BY ties follow data" served "SELECT G, V FROM TIE_U1 UNION ALL SELECT G, V FROM TIE_U2 ORDER BY 1"
route "39 UNION ALL self: full ties keep arrival" served "SELECT G, V FROM TIE_RN UNION ALL SELECT G, V FROM TIE_RN ORDER BY 1, 2"
route "39 UNION DISTINCT over a collated key: the full-strength representative (interpreter)" declined "SELECT V FROM TIE_CI UNION SELECT V FROM TIE_CI ORDER BY 1"
route "39 wide rows refetch: ties keep scan order" served "SELECT A, B, C FROM TIE_W ORDER BY G"
route "39 shorts share their long with the flags" served "SELECT S1, S2 FROM TIE_S ORDER BY G"
route "39 tz ties break by halves" served "SELECT W FROM TIE_TZ ORDER BY G"
route "39 blob ties break by id" served "SELECT X FROM TIE_B ORDER BY G"
route "39 collated data compares raw (interpreter: collation unrouted)" declined "SELECT V FROM TIE_C ORDER BY G"
route "39 boolean data: false first" served "SELECT O FROM TIE_O ORDER BY G"
route "39 ROW_NUMBER over ties numbers in data order (interpreter)" declined "SELECT V, ROW_NUMBER() OVER (ORDER BY G) FROM TIE_RN ORDER BY 2"
route "39 ...a double's low mantissa numbers first (interpreter)" declined "SELECT D, ROW_NUMBER() OVER (ORDER BY G) FROM TIE_D ORDER BY 2"
route "39 ...varchar length numbers before characters (interpreter)" declined "SELECT V, ROW_NUMBER() OVER (ORDER BY G) FROM TIE_V WHERE G = 1 ORDER BY 2"

# --- §40 decfloat arithmetic, ordering, grouping (NaN/cohort/total-order) ---
route "40 exact decimal add 0.1+0.2" served "SELECT CAST('0.1' AS DECFLOAT(16)) + CAST('0.2' AS DECFLOAT(16)) FROM RDB\$DATABASE"
route "40 division rounds to 34 digits" served "SELECT CAST(1 AS DECFLOAT(34)) / CAST(3 AS DECFLOAT(34)) FROM RDB\$DATABASE"
# (a quotient past 16 digits is the interpreter's: what is computed on from it keeps 34)
route "40 division rounds to 16 digits" declined "SELECT CAST(1 AS DECFLOAT(16)) / CAST(3 AS DECFLOAT(16)) FROM RDB\$DATABASE"
route "40 divide by zero is 22012" declined "SELECT CAST(1 AS DECFLOAT(34)) / CAST(0 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 0/0 is 22000" declined "SELECT CAST(0 AS DECFLOAT(34)) / CAST(0 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 overflow is 22003 (dec16)" declined "SELECT CAST('9.999999999999999E+6144' AS DECFLOAT(16)) * CAST(100 AS DECFLOAT(16)) FROM RDB\$DATABASE"
route "40 overflow is 22003 (dec34)" declined "SELECT CAST('9.999999999999999999999999999999999E+6144' AS DECFLOAT(34)) * CAST(100 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 mixed widths widen to 34" served "SELECT CAST('1.1' AS DECFLOAT(16)) + CAST('2.22' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 decfloat plus integer" served "SELECT CAST('1.5' AS DECFLOAT(16)) + 2 FROM RDB\$DATABASE"
route "40 decfloat plus numeric" served "SELECT CAST('1.5' AS DECFLOAT(34)) + CAST(225 AS NUMERIC(10,2)) FROM RDB\$DATABASE"
route "40 decfloat plus double" served "SELECT CAST('1.5' AS DECFLOAT(34)) + CAST(2.25 AS DOUBLE PRECISION) FROM RDB\$DATABASE"
route "40 minus zero renders" served "SELECT CAST('-0' AS DECFLOAT(34)), CAST('-1' AS DECFLOAT(34)) * CAST(0 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 ties round half up away from zero" served "SELECT CAST('1.0000000000000005' AS DECFLOAT(16)), CAST('-1.0000000000000005' AS DECFLOAT(16)) FROM RDB\$DATABASE"
route "40 cohort renders and adds" served "SELECT CAST('1.50' AS DECFLOAT(34)), CAST('1.5' AS DECFLOAT(34)) + CAST('0.00' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 specials render" served "SELECT CAST('Infinity' AS DECFLOAT(34)), CAST('NaN' AS DECFLOAT(34)), CAST('sNaN' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 underflow clamps to 0E-Etiny" served "SELECT CAST('1E-6143' AS DECFLOAT(16)) / CAST(10 AS DECFLOAT(16)) FROM RDB\$DATABASE"
route "40 quiet NaN propagates" served "SELECT CAST('NaN' AS DECFLOAT(34)) + 1 FROM RDB\$DATABASE"
route "40 signaling sNaN is 22000" declined "SELECT CAST('sNaN' AS DECFLOAT(34)) + 1 FROM RDB\$DATABASE"
route "40 NaN equality signals" declined "SELECT CAST('NaN' AS DECFLOAT(34)) = CAST('NaN' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 NaN comparison signals" declined "SELECT CAST('NaN' AS DECFLOAT(34)) < CAST(1 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 arithmetic over a table, nulls, ordered" served "SELECT A + B, A * B FROM DFA ORDER BY 1"
route "40 total order over specials" served "SELECT V FROM DFS ORDER BY 1"
route "40 total order over specials reversed" served "SELECT V FROM DFS ORDER BY 1 DESC"
route "40 cohorts order by bytes, plus zero first" served "SELECT V FROM DFC ORDER BY 1"
route "40 value order across exponents (slice 65: the union unifies DECFLOAT)" served "SELECT CAST('99' AS DECFLOAT(34)) FROM RDB\$DATABASE UNION ALL SELECT CAST('100' AS DECFLOAT(34)) FROM RDB\$DATABASE UNION ALL SELECT CAST('999' AS DECFLOAT(34)) FROM RDB\$DATABASE UNION ALL SELECT CAST('1000' AS DECFLOAT(34)) FROM RDB\$DATABASE ORDER BY 1"
route "40 DISTINCT keeps the MAX cohort" served "SELECT DISTINCT V FROM DFC ORDER BY 1"
route "40 DISTINCT payloads merge to MAX, sNaN apart" served "SELECT DISTINCT V FROM DFS ORDER BY 1"
route "40 UNION DISTINCT over three branches" served "SELECT V FROM DFM WHERE W = 100 UNION SELECT V FROM DFM WHERE W = 7 UNION SELECT V FROM DFM WHERE W > 0 ORDER BY 1"
route "40 cohorts and zeros keep tiebreak DESC" served "SELECT V FROM DFC ORDER BY 1 DESC"
route "40 Infinity minus Infinity is 22000" declined "SELECT CAST('Infinity' AS DECFLOAT(34)) - CAST('Infinity' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 Infinity over Infinity is 22000" declined "SELECT CAST('Infinity' AS DECFLOAT(34)) / CAST('Infinity' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 Infinity times zero is 22000" declined "SELECT CAST('Infinity' AS DECFLOAT(34)) * CAST(0 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 MIN/MAX keep first arrival" served "SELECT MIN(V), MAX(V) FROM DFC"
route "40 MIN/MAX over NaN signals" declined "SELECT MIN(V), MAX(V) FROM DFS"
route "40 SUM/AVG propagate quiet NaN" served "SELECT SUM(V), AVG(V) FROM DFN"
route "40 SUM over sNaN signals" declined "SELECT SUM(V) FROM DFS"
route "40 COUNT DISTINCT over cohorts and NaN" served "SELECT COUNT(DISTINCT V) FROM DFC"
route "40 GROUP BY decfloat over cohorts and zeros (NaN-free, slice 67 serves)" served "SELECT V, COUNT(*) FROM DFC GROUP BY V ORDER BY 1"
route "40 GROUP BY decfloat signals on a NaN boundary (NaN)" declined "SELECT V, COUNT(*) FROM DFS WHERE V IS NOT NULL GROUP BY V ORDER BY 1"
route "40 ABS CEIL FLOOR" served "SELECT ABS(V), CEIL(V), FLOOR(V) FROM DFC ORDER BY 1"
route "40 ROUND half up TRUNC SIGN" declined "SELECT ROUND(V), TRUNC(V), SIGN(V) FROM DFC ORDER BY 1"
route "40 SQRT POWER (slice 68 serves)" served "SELECT SQRT(V), POWER(V, 2) FROM DFM WHERE W > 0 ORDER BY 1"
route "40 EXP LN (slice 68 serves)" served "SELECT EXP(V), LN(V) FROM DFM WHERE W > 0 ORDER BY 1"
route "40 MOD is half-up integer-cast" declined "SELECT MOD(CAST('5.5' AS DECFLOAT(34)), CAST(2 AS DECFLOAT(34))), MOD(CAST(5.5 AS DOUBLE PRECISION), CAST(2 AS DOUBLE PRECISION)) FROM RDB\$DATABASE"
route "40 SQRT of negative is 42000" declined "SELECT SQRT(CAST(-1 AS DECFLOAT(34))) FROM RDB\$DATABASE"
route "40 LN of zero is 42000" declined "SELECT LN(CAST(0 AS DECFLOAT(34))) FROM RDB\$DATABASE"
route "40 POWER of negative to fraction is 22000" declined "SELECT POWER(CAST(-2 AS DECFLOAT(34)), CAST(0.5 AS DECFLOAT(34))) FROM RDB\$DATABASE"
route "40 EXP overflow is 22003" declined "SELECT EXP(CAST(20000 AS DECFLOAT(34))) FROM RDB\$DATABASE"
route "40 CAST decfloat to int rounds half up" served "SELECT CAST(CAST('2.5' AS DECFLOAT(34)) AS INTEGER), CAST(CAST('-2.5' AS DECFLOAT(34)) AS INTEGER), CAST(CAST('2.4' AS DECFLOAT(34)) AS INTEGER) FROM RDB\$DATABASE"
route "40 CAST decfloat to int overflow is 22000" declined "SELECT CAST(CAST('1E30' AS DECFLOAT(34)) AS INTEGER) FROM RDB\$DATABASE"
CS=UTF8 route "40 CAST decfloat to varchar renders cohort" served "SELECT CAST(CAST('1.50' AS DECFLOAT(34)) AS VARCHAR(40)), CAST(CAST('NaN' AS DECFLOAT(34)) AS VARCHAR(40)) FROM RDB\$DATABASE"
route "40 CAST varchar to decfloat" served "SELECT CAST('1.50' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 CAST garbage varchar is 22018" declined "SELECT CAST('zzz' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 CAST int to decfloat" served "SELECT CAST(7 AS DECFLOAT(16)), CAST(7 AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 CAST NaN to double is 22000" declined "SELECT CAST(CAST('NaN' AS DECFLOAT(34)) AS DOUBLE PRECISION) FROM RDB\$DATABASE"
route "40 CAST double to decfloat" served "SELECT CAST(CAST(2.25 AS DOUBLE PRECISION) AS DECFLOAT(16)), CAST(CAST(2.25 AS DOUBLE PRECISION) AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 CAST dec16 to dec34 widens" served "SELECT CAST(CAST('1.5' AS DECFLOAT(16)) AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 COMPARE_DECFLOAT cohort and NaN" served "SELECT COMPARE_DECFLOAT(CAST('1.5' AS DECFLOAT(34)), CAST('1.50' AS DECFLOAT(34))), COMPARE_DECFLOAT(CAST('NaN' AS DECFLOAT(34)), CAST(1 AS DECFLOAT(34))) FROM RDB\$DATABASE"
route "40 WHERE decfloat equality is cohort-blind" served "SELECT COUNT(*) FROM DFC WHERE V = CAST('1.5' AS DECFLOAT(34))"
route "40 WHERE decfloat equality streams partial then signals" declined "SELECT V FROM DFS WHERE V = CAST('1.5' AS DECFLOAT(34))"
route "40 88-cohort orders by the record" served "SELECT V FROM DFO WHERE V = 88 ORDER BY 1"
route "40 88-cohort keeps the record order DESC" served "SELECT V FROM DFO WHERE V = 88 ORDER BY 1 DESC"
route "40 negative 88-cohort" served "SELECT V FROM DFO WHERE V = -88 ORDER BY 1"
route "40 full-width cohort member sorts first" served "SELECT V FROM DFO WHERE V = CAST('9.99E+33' AS DECFLOAT(34)) ORDER BY 1"
route "40 combination field never decides" served "SELECT V FROM DFO WHERE V = CAST('8.8E-2079' AS DECFLOAT(34)) ORDER BY 1"
route "40 exotic cohorts order and cohort-match" served "SELECT V FROM DFO ORDER BY 1"
route "40 exotic cohorts reversed" served "SELECT V FROM DFO ORDER BY 1 DESC"
route "40 exotic DISTINCT keeps record-greatest" served "SELECT DISTINCT V FROM DFO ORDER BY 1"
route "40 exotic GROUP BY merges by value (slice 67 serves)" served "SELECT V, COUNT(*) FROM DFO GROUP BY V ORDER BY 1"
route "40 dec16 column orders natively" served "SELECT A FROM DF ORDER BY 1"
route "40 33-digit payload renders" served "SELECT CAST('NaN123456789012345678901234567890123' AS DECFLOAT(34)) FROM RDB\$DATABASE"
route "40 34-digit payload is 22018" declined "SELECT CAST('NaN1234567890123456789012345678901234' AS DECFLOAT(34)) FROM RDB\$DATABASE"

echo "--- 42 UNION branch expressions (slice 42): value expressions in branch lists, unified per column"
route "42 arithmetic beside a plain column, int64 unification" served "SELECT B + 1 FROM T UNION ALL SELECT ID FROM U ORDER BY 1"
route "42 literals in branch lists" served "SELECT 1 FROM T UNION ALL SELECT 2 FROM U"
route "42 DISTINCT over expression branches" served "SELECT B + 1 FROM T UNION SELECT ID FROM U ORDER BY 1"
route "42 a text function beside its own column" served "SELECT UPPER(S) FROM T UNION ALL SELECT S FROM T ORDER BY 1"
route "42 filtered, DESC" served "SELECT G * 2 FROM T WHERE ID > 1 UNION ALL SELECT ID FROM U ORDER BY 1 DESC"
route "42 a union with expressions as a derived body" served "SELECT Z.X FROM (SELECT B + 1 AS X FROM T UNION ALL SELECT ID FROM U) Z ORDER BY 1"
route "42 three branches, expressions on two" served "SELECT B + 1 FROM T UNION ALL SELECT ID FROM U UNION ALL SELECT T_ID + 2 FROM U ORDER BY 1"
route "42 two columns, one an expression" served "SELECT B + 1, S FROM T UNION ALL SELECT ID, S FROM T ORDER BY 2 DESC, 1"
# Boundary the interpreter serves: the route's shape law declines a
# concatenation over an integer (the BLR executor evaluates it - pinned
# in exe-run-blr - but the route's CONCATENATE needs text operands).
route "42 an integer beside text in || declines to the interpreter" declined "SELECT (ID || '-') FROM T UNION ALL SELECT S FROM T ORDER BY 1"
# Boundary the interpreter serves: a UNION with a converting text
# branch (slice-42 regression - the executor delivered branch values
# unmoved, fromloc §12: Ã© for é, the 22000 missing) declines, while
# same-set text unions serve above.
route "42 a converting text union declines to the interpreter" declined "SELECT S FROM T UNION ALL SELECT V FROM W ORDER BY 1"

echo "--- 43 GROUP BY aliases and function-call keys (slice 43): a whole key resolves the select list first"
route "43 GROUP BY an alias" served "SELECT G AS X, COUNT(*) FROM T GROUP BY X ORDER BY X"
route "43 GROUP BY an alias over a call" served "SELECT UPPER(S) AS U, COUNT(*) FROM T GROUP BY U ORDER BY U"
route "43 an alias shadows a same-named column" served "SELECT N AS ID, COUNT(*) FROM T GROUP BY ID ORDER BY ID"
route "43 GROUP BY the raw call" served "SELECT UPPER(S), COUNT(*) FROM T GROUP BY UPPER(S) ORDER BY 1"

echo "--- 44 JOIN ... USING (slice 44): ON equalities, COALESCE merged names, merged star"
route "44 equijoin via USING" served "SELECT A.ID, B.G FROM T A JOIN T B USING (ID) ORDER BY 1"
route "44 a bare merged name in list and WHERE" served "SELECT ID FROM T A JOIN T B USING (ID) WHERE ID > 2 ORDER BY 1"
route "44 star lists each pair at the left column" served "SELECT * FROM T A JOIN T B USING (ID) ORDER BY 1"
route "44 LEFT JOIN via USING" served "SELECT A.ID, B.S FROM T A LEFT JOIN T B USING (ID) ORDER BY 1"
route "44 FULL JOIN via USING" served "SELECT A.ID FROM T A FULL JOIN T B USING (ID) ORDER BY 1"
# (a derived table as a side of a join: a constant of it is NULL where the join found no row)
route "44 a derived side" served "SELECT ID, B.V FROM T A LEFT JOIN (SELECT ID, V FROM U) B USING (ID) ORDER BY 1"
route "44 a constant of a derived side" served "SELECT A.ID, B.V FROM T A LEFT JOIN (SELECT ID, 5 V FROM U) B ON A.ID = B.ID ORDER BY 1"

echo "--- 45 UNION branch FIRST / SKIP (slice 45): the leading limit is the first branch's"
route "45 FIRST in the first branch" served "SELECT FIRST 2 G FROM T WHERE ID = 4 UNION ALL SELECT ID FROM U ORDER BY 1"
route "45 FIRST in the second branch" served "SELECT G FROM T WHERE ID = 1 UNION ALL SELECT FIRST 5 ID FROM U ORDER BY 1"
route "45 SKIP empties a single-row branch" served "SELECT SKIP 1 G FROM T WHERE ID = 4 UNION ALL SELECT ID FROM U WHERE ID = 10 ORDER BY 1"
route "45 FIRST beside a DISTINCT union" served "SELECT FIRST 2 G FROM T WHERE ID = 4 UNION SELECT ID FROM U WHERE ID = 10 ORDER BY 1"

echo "--- 46 UNION branch DISTINCT (slice 46): a branch's own project over its raw items"
route "46 DISTINCT in the first branch" served "SELECT DISTINCT G FROM T WHERE ID >= 3 UNION ALL SELECT ID FROM U ORDER BY 1"
route "46 DISTINCT in the second branch" served "SELECT G FROM T WHERE ID = 1 UNION ALL SELECT DISTINCT ID FROM U ORDER BY 1"
route "46 FIRST beside a branch DISTINCT" served "SELECT FIRST 2 DISTINCT G FROM T WHERE ID >= 3 UNION ALL SELECT ID FROM U WHERE ID = 10 ORDER BY 1"
route "46 the traceless ALL" served "SELECT ALL G FROM T WHERE ID = 1 UNION ALL SELECT ID FROM U WHERE ID = 10 ORDER BY 1"

echo "--- 47 limits in recursion (slice 47): the BLR path compiles them, the interpreter serves the anchor ones"
route "47 CONTROL plain recursion declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID FROM N"
route "47 anchor FIRST declines" declined "WITH RECURSIVE N AS (SELECT FIRST 2 ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID FROM N"
# Boundary the interpreter does NOT serve yet: FIRST / SKIP / ROWS on the
# recursive MEMBER raise the interpreter's 42000 (the engine accepts all
# three) - no route cells until that gap closes; the BLR bytes and the
# executor's per-wave application are pinned in dsql-proc-blr / exe-run-blr.
# Slice 48 measured the same 42000 for ORDER BY on the member (the engine
# answers the walk as if it were not there) - still no route cells.

echo "--- 49 the outer select over a recursion (slice 49): the BLR path declines, the interpreter serves"
route "49 outer WHERE declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID FROM N WHERE N.ID > 2"
route "49 outer ORDER BY declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID FROM N ORDER BY 1 DESC"
route "49 outer DISTINCT declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT DISTINCT N.ID FROM N"
route "49 outer FIRST declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT FIRST 2 N.ID FROM N"

echo "--- 50 aggregates over a recursion (slice 50): the BLR path declines, the interpreter serves"
route "50 COUNT declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT COUNT(*) FROM N"
route "50 GROUP BY declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID, COUNT(*) FROM N GROUP BY N.ID"
route "50 HAVING declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT COUNT(*) FROM N HAVING COUNT(*) > 1"

echo "--- 51 joins with a recursion (slice 51): the BLR path declines, the interpreter serves"
route "51 JOIN declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID FROM N JOIN U ON U.T_ID = N.ID"
route "51 comma declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT N.ID FROM N, U WHERE U.T_ID = N.ID"
route "51 USING declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT ID FROM N JOIN U USING (ID)"

echo "--- 52 twin towers (slice 52): the BLR path declines, the interpreter serves"
route "52 twin JOIN declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT A.ID FROM N A JOIN N B ON B.ID = A.ID"
route "52 twin comma declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT A.ID FROM N A, N B WHERE B.ID = A.ID"
route "52 twin USING declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT ID FROM N A JOIN N B USING (ID)"

echo "--- 53 aggregate completeness over the recursion (slice 53): the BLR path declines, the interpreter serves"
# (LIST over the recursion and aggregates inside expressions decline too,
#  but the interpreter mis-serves both - a flagged blob id for LIST, a bare
#  42000 for the expression - so no route cells pin them; the compiler side
#  is pinned byte-identical in qa/dsql-proc-blr.sh)
route "53 a statistical verb over the recursion declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT VAR_SAMP(A.ID) FROM N A"
route "53 FILTER over the recursion declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT SUM(A.ID) FILTER (WHERE A.ID > 1) FROM N A"
route "53 a HAVING subquery over the recursion declines" declined "WITH RECURSIVE N AS (SELECT ID FROM T WHERE ID = 1 UNION ALL SELECT N.ID + 1 FROM N WHERE N.ID < 5) SELECT COUNT(*) FROM N A HAVING COUNT(*) > (SELECT COUNT(*) FROM T)"

echo "--- 55 ordered-set / hypothetical-set aggregates (slice 55 compiled them; slices 72 and 73 serve them from the executor)"
route "55 PERCENTILE_CONT over a scaled column with a NULL (slice 72 serves)" served "SELECT PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY N) FROM T"
route "55 PERCENTILE_DISC over a BIGINT with a NULL (slice 72 serves)" served "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY B) FROM T"
route "55 RANK over a BIGINT (slice 73 serves)" served "SELECT RANK(25) WITHIN GROUP (ORDER BY B) FROM T"
route "55 DENSE_RANK and CUME_DIST side by side (slice 73 serves)" served "SELECT DENSE_RANK(2) WITHIN GROUP (ORDER BY G), CUME_DIST(7) WITHIN GROUP (ORDER BY B) FROM T"
route "55 PERCENT_RANK over a BIGINT (slice 73 serves)" served "SELECT PERCENT_RANK(25) WITHIN GROUP (ORDER BY B) FROM T"
route "55 a grouped percentile (slice 72 serves)" served "SELECT G, PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY N) FROM T GROUP BY G ORDER BY G"
route "55 a percentile in HAVING (slice 72 serves)" served "SELECT G FROM T GROUP BY G HAVING PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY N) > 0 ORDER BY G"
route "55 a two-key hypothetical (slice 73 serves)" served "SELECT RANK(2, 'x') WITHIN GROUP (ORDER BY G, S) FROM T"
route "55 PERCENTILE_DISC over text (slice 72 serves)" served "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY S) FROM T"
route "55 an expression order key (slice 72 serves)" served "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY B + 0) FROM T"
route "55 a folded direct argument (slice 66 compiles it, slice 73 serves)" served "SELECT RANK(1 + 1) WITHIN GROUP (ORDER BY B) FROM T"
route "55 an out-of-range fraction raises on both" declined "SELECT PERCENTILE_CONT(2) WITHIN GROUP (ORDER BY B) FROM T"
# (no route cell for a percentile window: the compiler refuses it and the
#  interpreter answers 42000 where the engine serves the rows; no cell for
#  an arity mismatch either: both raise the engine's 42000 text, but fc
#  raises at prepare with no described column where the engine describes
#  RANK_AGG first - the compiler side of both is pinned byte-identical in
#  qa/dsql-proc-blr.sh, refusal and stored mismatch respectively)

echo "--- 56 AT TIME ZONE / AT LOCAL (slice 56): the BLR path declines, the interpreter serves"
route "56 a TIMESTAMP column at a fixed offset (slice 70 serves)" served "SELECT TS AT TIME ZONE '+02:00' FROM T ORDER BY ID"
route "56 a TIME column at a fixed offset (slice 70 serves)" served "SELECT TM AT TIME ZONE '-05:30' FROM T ORDER BY ID"
route "56 a DATE column at UTC" declined "SELECT D AT TIME ZONE 'UTC' FROM T ORDER BY ID"
route "56 two AT values side by side (slice 70 serves)" served "SELECT TS AT TIME ZONE '+02:00', TM AT TIME ZONE '+02:00' FROM T ORDER BY ID"
route "56 an AT comparison in WHERE (slice 70 serves)" served "SELECT ID FROM T WHERE TS AT TIME ZONE '+02:00' = TIMESTAMP '2024-01-02 12:00:00 UTC' ORDER BY ID"
route "56 a chained AT (slice 70 serves)" served "SELECT TS AT TIME ZONE '+02:00' AT TIME ZONE '-03:00' FROM T ORDER BY ID"
route "56 AT LOCAL (slice 70 serves)" served "SELECT TS AT LOCAL FROM T ORDER BY ID"
# (no route cell for a ruled named zone: the compiler holds it
#  byte-identical, but the interpreter refuses what it cannot place
#  without tzdata rules - the attimezone gate's recorded boundary)

echo "--- 57 zoned temporal literals (slice 57): the BLR path declines, the interpreter serves"
route "57 a zoned TIMESTAMP literal (slice 70 serves)" served "SELECT TIMESTAMP '2020-06-15 12:00:00 +05:00' FROM T ORDER BY ID"
route "57 a zoned TIME literal (slice 70 serves)" served "SELECT TIME '12:00:00 UTC' FROM T ORDER BY ID"
route "57 a zoned literal in a comparison" declined "SELECT ID FROM T WHERE TS > TIMESTAMP '2024-01-01 00:00:00 +02:00' ORDER BY ID"
route "57 AT beside a zoned literal (slice 70 serves)" served "SELECT TS AT TIME ZONE '+02:00', TIMESTAMP '2020-06-15 12:00:00 +05:00' FROM T ORDER BY ID"
route "57 AT over a zoned literal (slice 70 serves)" served "SELECT TIMESTAMP '2020-06-15 12:00:00 +05:00' AT TIME ZONE '+02:00' FROM T ORDER BY ID"
route "57 a day-wrapped zoned TIME (slice 70 serves)" served "SELECT TIME '00:30:00 +05:00' FROM T ORDER BY ID"
route "57 a DATE literal AT refuses in the compiler, the interpreter serves" declined "SELECT DATE '2020-06-15' AT TIME ZONE '+02:00' FROM T ORDER BY ID"
# (no route cell for a named-region literal: the compiler refuses what
#  it cannot place without tzdata rules - same boundary as the
#  interpreter's)

echo "--- 58 the DECODE() function (slice 58): the BLR path serves"
route "58 DECODE with a default" served "SELECT DECODE(ID, 1, 100, 200) FROM T ORDER BY ID"
route "58 DECODE without a default" served "SELECT DECODE(ID, 1, 100) FROM T ORDER BY ID"
route "58 DECODE in WHERE" served "SELECT ID FROM T WHERE DECODE(ID, 1, 100, 200) > 150 ORDER BY ID"
route "58 nested DECODE" served "SELECT DECODE(DECODE(ID, 1, 2, 3), 2, 20, 30) FROM T ORDER BY ID"
route "58 DECODE of texts" served "SELECT DECODE(ID, 1, 'aa', 'zz') FROM T ORDER BY ID"
# (no route cell past 254 pairs: the engine stores lossy there and the
#  compiler refuses - pinned by unit test)

echo "--- 59 the QUARTER part (slice 59): EXTRACT is the BLR path's since 2026-12-15, FIRST_DAY / LAST_DAY OF QUARTER the interpreter's"
route "59 EXTRACT(QUARTER) over a DATE" served "SELECT EXTRACT(QUARTER FROM D) FROM T ORDER BY ID"
route "59 EXTRACT(QUARTER) over a TIMESTAMP" served "SELECT EXTRACT(QUARTER FROM TS) FROM T ORDER BY ID"
route "59 QUARTER in WHERE" served "SELECT ID FROM T WHERE EXTRACT(QUARTER FROM D) = 2 ORDER BY ID"
route "59 FIRST_DAY OF QUARTER" declined "SELECT FIRST_DAY(OF QUARTER FROM D) FROM T ORDER BY ID"
route "59 LAST_DAY OF QUARTER" declined "SELECT LAST_DAY(OF QUARTER FROM D) FROM T ORDER BY ID"
route "59 GROUP BY QUARTER" served "SELECT EXTRACT(QUARTER FROM D), COUNT(*) FROM T GROUP BY EXTRACT(QUARTER FROM D) ORDER BY 1"
route "59 QUARTER over a TIME is the engine's prepare-time -105 on both" declined "SELECT EXTRACT(QUARTER FROM TM) FROM T ORDER BY ID"
# (no route cell for DATEADD / DATEDIFF with QUARTER: the engine raises
#  its fetch-time Invalid part, the interpreter refuses as before)

echo "--- 60 the TIMEZONE_* parts (slice 60): the BLR path declines, the interpreter serves"
route "60 TIMEZONE_HOUR over a TIMESTAMP" declined "SELECT EXTRACT(TIMEZONE_HOUR FROM TS) FROM T ORDER BY ID"
route "60 TIMEZONE_MINUTE over a TIME" declined "SELECT EXTRACT(TIMEZONE_MINUTE FROM TM) FROM T ORDER BY ID"
route "60 TIMEZONE_NAME over a TIMESTAMP" declined "SELECT EXTRACT(TIMEZONE_NAME FROM TS) FROM T ORDER BY ID"
route "60 TIMEZONE in WHERE" declined "SELECT ID FROM T WHERE EXTRACT(TIMEZONE_HOUR FROM TS) = 2 ORDER BY ID"
route "60 TIMEZONE over a zoned literal" declined "SELECT EXTRACT(TIMEZONE_HOUR FROM TIMESTAMP '2020-06-15 12:00:00 +05:00') FROM T ORDER BY ID"
route "60 TIMEZONE_NAME over NULL answers NULL" declined "SELECT EXTRACT(TIMEZONE_NAME FROM NULL) FROM T ORDER BY ID"
route "60 TIMEZONE over a DATE is the engine's prepare-time -105 on both" declined "SELECT EXTRACT(TIMEZONE_HOUR FROM D) FROM T ORDER BY ID"
# (no route cell for DATEADD / DATEDIFF with a TIMEZONE_* part: the
#  interpreter's prepare refuses as before - the engine stores the part
#  literal and fails it at fetch)

echo "--- 61 BIT_LENGTH (slice 61): the BLR path declines, the interpreter serves"
route "61 BIT_LENGTH over a column" declined "SELECT BIT_LENGTH(S) FROM T ORDER BY ID"
route "61 BIT_LENGTH over a literal" declined "SELECT BIT_LENGTH('café') FROM T ORDER BY ID"
route "61 BIT_LENGTH in WHERE" declined "SELECT ID FROM T WHERE BIT_LENGTH(S) > 8 ORDER BY ID"
route "61 GROUP BY BIT_LENGTH" declined "SELECT BIT_LENGTH(S), COUNT(*) FROM T GROUP BY BIT_LENGTH(S) ORDER BY 1"

echo "--- 62 JOINs inside derived tables (slice 62): chains serve, the flat comma declines"
route "62 an inner join in a derived table" served "SELECT I, V FROM (SELECT T.ID I, U.V V FROM T JOIN U ON U.T_ID = T.ID) D ORDER BY I, V"
route "62 ...a LEFT join, NULL-extended" served "SELECT I, V FROM (SELECT T.ID I, U.V V FROM T LEFT JOIN U ON U.T_ID = T.ID) D ORDER BY I, V"
route "62 ...a USING self-join, the merged column bare" served "SELECT G, N FROM (SELECT G, A.N N FROM T A JOIN T B USING (G)) D ORDER BY G, N"
route "62 ...an expression item over the chain" served "SELECT I, V2 FROM (SELECT T.ID I, U.V * 2 V2 FROM T JOIN U ON U.T_ID = T.ID) D ORDER BY I, V2"
route "62 ...a comma list" served "SELECT I, V FROM (SELECT T.ID I, U.V V FROM T, U WHERE U.T_ID = T.ID) D ORDER BY I, V"

echo "--- 63 FILTER over expression arguments (slice 63): the desugared CAST serves"
route "63 COUNT DISTINCT over MOD with FILTER" served "SELECT G, COUNT(DISTINCT MOD(B,2)) FILTER (WHERE B > 3) C FROM T GROUP BY G ORDER BY G"

echo "--- 64 relaxed temporal spellings (slice 64): one-digit fields serve, MDY guesses decline"
route "64 a one-digit TIME literal" served "SELECT ID FROM T WHERE TM = TIME '9:30:0' ORDER BY ID"
route "64 a one-digit TIMESTAMP literal" served "SELECT ID FROM T WHERE TS < TIMESTAMP '2024-1-2 10:0:0' ORDER BY ID"

echo "--- 65 union unification over DECFLOAT (slice 65): the widest width wins"
route "65 ...mixed widths across columns" served "SELECT A FROM DF UNION ALL SELECT B FROM DF ORDER BY 1"

echo "--- 66 group-constant direct args (slice 66): the compiler holds them, slice 73 serves"
route "66 RANK over an arithmetic direct arg" served "SELECT RANK(1 + 1) WITHIN GROUP (ORDER BY B) FROM T"

echo "--- 67 GROUP BY a DECFLOAT (slice 67): single-key serves, multi-key declines"
route "67 ...multi-key with a decfloat declines" declined "SELECT A, ID, COUNT(*) FROM DF GROUP BY A, ID ORDER BY 1, 2"

echo "--- 68 decimal SQRT/POWER/EXP/LN/LOG10 (slice 68): valid serves, domain raises stay declined"
route "68 LOG10 over a decfloat" served "SELECT LOG10(V) FROM DFM WHERE W > 0 ORDER BY 1"

echo "--- 69 LOG/INT128/mixed DblDec (slice 69): decimal LOG and INT128 serve, mixed computes in DOUBLE, base-1 declines"
route "69 LOG over a decfloat" served "SELECT LOG(V, 8) FROM DFM ORDER BY 1"
route "69 SQRT over an INT128" served "SELECT SQRT(CAST(4 AS INT128)) FROM T"
route "69 mixed POWER computes in DOUBLE" served "SELECT POWER(CAST(2 AS DOUBLE PRECISION), CAST(3 AS DECFLOAT(34))) FROM T"
route "69 LOG(1, x) declines" declined "SELECT LOG(1, ID) FROM T"

echo "--- 70 AT TIME ZONE in the executor (slice 70): ruled regions serve, bad zones decline to the raise"
route "70 AT over a ruled region" served "SELECT TS AT TIME ZONE 'Europe/Paris' FROM T ORDER BY ID"
route "70 AT over a ruled region in summer" served "SELECT TIMESTAMP '2024-07-02 10:00:00' AT TIME ZONE 'Europe/Paris' FROM T ORDER BY ID"
route "70 AT with a bad zone declines to the raise" declined "SELECT TS AT TIME ZONE 'Mars' FROM T ORDER BY ID"

echo "--- 71 BIT_LENGTH in the executor (slice 71): UTF8 columns serve, NONE-byte shapes decline with OCTET_LENGTH"
route "71 BIT_LENGTH over a UTF8 column" served "SELECT BIT_LENGTH(V) FROM W ORDER BY ID"
route "71 BIT_LENGTH in WHERE" served "SELECT ID FROM W WHERE BIT_LENGTH(V) > 8 ORDER BY ID"
route "71 GROUP BY BIT_LENGTH" served "SELECT BIT_LENGTH(V), COUNT(*) FROM W GROUP BY BIT_LENGTH(V) ORDER BY 1"
route "71 BIT_LENGTH counts CHAR padding in bytes" served "SELECT BIT_LENGTH(K) FROM W ORDER BY ID"

echo "--- 72 ordered-set percentiles in the executor (slice 72): empty sets NULL unvalidated, DESC and expressions serve, non-numeric CONT and decimal orders decline"
route "72 an empty set is NULL" served "SELECT PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY B) FROM T WHERE 1 = 0"
route "72 ...unvalidated: an out-of-range fraction over an empty set is NULL" served "SELECT PERCENTILE_CONT(2) WITHIN GROUP (ORDER BY B) FROM T WHERE 1 = 0"
route "72 a NULL fraction is NULL" served "SELECT PERCENTILE_CONT(NULL) WITHIN GROUP (ORDER BY B), PERCENTILE_DISC(NULL) WITHIN GROUP (ORDER BY B) FROM T"
route "72 DESC" served "SELECT PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY B DESC), PERCENTILE_DISC(0.25) WITHIN GROUP (ORDER BY B DESC) FROM T"
route "72 asymmetric interpolation" served "SELECT PERCENTILE_CONT(0.1) WITHIN GROUP (ORDER BY B), PERCENTILE_CONT(0.9) WITHIN GROUP (ORDER BY N) FROM T"
route "72 a folded fraction" served "SELECT PERCENTILE_CONT(1/2) WITHIN GROUP (ORDER BY B) FROM T"
route "72 a percentile beside a plain aggregate" served "SELECT COUNT(*), PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY B) FROM T"
route "72 PERCENTILE_DISC over a SMALLINT" served "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY G) FROM T"
route "72 CONT over a DECFLOAT declines" declined "SELECT PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY A) FROM DF"
route "72 DISC over a DECFLOAT declines" declined "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY A) FROM DF"
route "72 DISC over an INT128 declines" declined "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY I) FROM WI"
route "72 NULLS placement serves (the placement is a no-op: NULLs drop out)" served "SELECT PERCENTILE_DISC(0.5) WITHIN GROUP (ORDER BY B NULLS LAST) FROM T"
# (no route cell for CONT over text: the engine describes the column and
#  raises at fetch, fc refuses at prepare - an unpinnable divergence the
#  interpreter predates this slice with; exe-run-blr pins the refuse)

echo "--- 73 hypothetical-set aggregates in the executor (slice 73): the engine CASTS the argument to its key's type, so the executor places only what that cast cannot change and declines the rest"
route "73 the four verbs over a BIGINT with a NULL" served "SELECT RANK(25) WITHIN GROUP (ORDER BY B), DENSE_RANK(25) WITHIN GROUP (ORDER BY B), PERCENT_RANK(25) WITHIN GROUP (ORDER BY B), CUME_DIST(30) WITHIN GROUP (ORDER BY B) FROM T"
route "73 DESC" served "SELECT RANK(25) WITHIN GROUP (ORDER BY B DESC), DENSE_RANK(15) WITHIN GROUP (ORDER BY B DESC), CUME_DIST(30) WITHIN GROUP (ORDER BY B DESC) FROM T"
route "73 a NULL key is the zero's peer under the default placement" served "SELECT RANK(0) WITHIN GROUP (ORDER BY B), RANK(-5) WITHIN GROUP (ORDER BY B), RANK(5) WITHIN GROUP (ORDER BY B), DENSE_RANK(0) WITHIN GROUP (ORDER BY B) FROM T"
route "73 ...and sits at its end under the other one" served "SELECT RANK(0) WITHIN GROUP (ORDER BY B NULLS LAST), RANK(50) WITHIN GROUP (ORDER BY B NULLS LAST), RANK(NULL) WITHIN GROUP (ORDER BY B NULLS LAST), RANK(0) WITHIN GROUP (ORDER BY B DESC NULLS FIRST) FROM T"
route "73 a NULL argument" served "SELECT RANK(NULL) WITHIN GROUP (ORDER BY B), CUME_DIST(NULL) WITHIN GROUP (ORDER BY B DESC NULLS FIRST), DENSE_RANK(NULL, NULL) WITHIN GROUP (ORDER BY G, B) FROM T"
route "73 two keys, mixed directions and placement" served "SELECT RANK(1, 30) WITHIN GROUP (ORDER BY G, B NULLS LAST), RANK(2, 0) WITHIN GROUP (ORDER BY G DESC, B), CUME_DIST(2, 0) WITHIN GROUP (ORDER BY G, B DESC) FROM T"
route "73 a text key: trailing blanks are peers" served "SELECT RANK('abc') WITHIN GROUP (ORDER BY S), DENSE_RANK('xyz') WITHIN GROUP (ORDER BY S), CUME_DIST('abc  ') WITHIN GROUP (ORDER BY S) FROM T"
route "73 temporal keys" served "SELECT RANK(DATE '2024-01-02') WITHIN GROUP (ORDER BY D), CUME_DIST(DATE '2024-01-02') WITHIN GROUP (ORDER BY D), RANK(TIMESTAMP '2024-01-02 10:00:00') WITHIN GROUP (ORDER BY TS), RANK(TIME '10:00:00') WITHIN GROUP (ORDER BY TM) FROM T"
route "73 a BOOLEAN key" served "SELECT RANK(TRUE) WITHIN GROUP (ORDER BY B), RANK(FALSE) WITHIN GROUP (ORDER BY B) FROM BO"
route "73 a scaled argument at its key's scale" served "SELECT RANK(1.50) WITHIN GROUP (ORDER BY N), CUME_DIST(7) WITHIN GROUP (ORDER BY N) FROM T"
route "73 a DOUBLE key takes any exact argument" served "SELECT RANK(2) WITHIN GROUP (ORDER BY D), CUME_DIST(0.1) WITHIN GROUP (ORDER BY D) FROM A"
route "73 grouped, and in HAVING" served "SELECT G, RANK(15) WITHIN GROUP (ORDER BY B), CUME_DIST(30) WITHIN GROUP (ORDER BY B) FROM T GROUP BY G HAVING RANK(15) WITHIN GROUP (ORDER BY B) > 0 ORDER BY G"
route "73 an empty set is 1 / 1 / 0 / 1" served "SELECT RANK(5) WITHIN GROUP (ORDER BY B), DENSE_RANK(5) WITHIN GROUP (ORDER BY B), PERCENT_RANK(5) WITHIN GROUP (ORDER BY B), CUME_DIST(5) WITHIN GROUP (ORDER BY B) FROM T WHERE 1 = 0"
route "73 ...its argument never evaluated (the interpreter raised 22012 here)" served "SELECT RANK(1/0) WITHIN GROUP (ORDER BY B) FROM T WHERE 1 = 0"
route "73 ...and raised once a row folds" declined "SELECT RANK(1/0) WITHIN GROUP (ORDER BY B) FROM T"
route "73 an empty grouped set is no row" served "SELECT G, RANK(25) WITHIN GROUP (ORDER BY B) FROM T WHERE 1 = 0 GROUP BY G"
route "73 beside a plain aggregate, an expression key" served "SELECT COUNT(*), RANK(CAST(30 AS BIGINT)) WITHIN GROUP (ORDER BY B + 0) FROM T"
route "73 the cast ROUNDS a finer argument to its key (19.6 places 20; the interpreter casts)" declined "SELECT CUME_DIST(29.6) WITHIN GROUP (ORDER BY B), CUME_DIST(29.4) WITHIN GROUP (ORDER BY B), CUME_DIST(29.5e0) WITHIN GROUP (ORDER BY B) FROM T"
route "73 ...and rounds to a NUMERIC key's scale" declined "SELECT CUME_DIST(1.495) WITHIN GROUP (ORDER BY N), CUME_DIST(1.494) WITHIN GROUP (ORDER BY N) FROM T"
route "73 ...and raises 22003 past the key's range" declined "SELECT RANK(100000) WITHIN GROUP (ORDER BY G) FROM T"
route "73 ...and 22001 for a text longer than its key" declined "SELECT RANK('abcdefghijklmnop') WITHIN GROUP (ORDER BY S) FROM T"
route "73 ...and converts across families" declined "SELECT RANK('20') WITHIN GROUP (ORDER BY B), RANK('2024-01-02') WITHIN GROUP (ORDER BY D) FROM T"
route "73 ...and refuses what does not convert" declined "SELECT RANK(1) WITHIN GROUP (ORDER BY B) FROM BO"
route "73 an all-NULL key beside a value declines (no value witnesses the key's type)" declined "SELECT RANK(5) WITHIN GROUP (ORDER BY N), CUME_DIST(0) WITHIN GROUP (ORDER BY N) FROM T WHERE N IS NULL"
# (no route cell for a finer argument over an EXPRESSION key - `CUME_DIST(19.6)
#  WITHIN GROUP (ORDER BY B / 2)`: the engine casts to the expression's type
#  and answers, both paths here refuse - a recorded refusal, see the roadmap)

echo "--- 74 COUNT(DISTINCT)'s key over text: a UTF8 text under its own collation by its bytes"
# (the engine's aggregate-distinct sort, measured on 2182: 'a', 'a ', 'a  '
#  stay three values under UTF8's default collation and merge under
#  UNICODE, NONE and WIN1252; fire-crab-exe trimmed them all)
route "74 COUNT(DISTINCT) over a UTF8 VARCHAR keeps the trailing-blank spellings apart" served "SELECT COUNT(DISTINCT S) FROM DU"
route "74 ...per group, beside COUNT(*)" served "SELECT ID / 10, COUNT(DISTINCT S), COUNT(*) FROM DU GROUP BY 1"
route "74 ...under UTF8 COLLATE UNICODE they are one value (a collated relation: the interpreter's)" declined "SELECT COUNT(DISTINCT UC) FROM DUC"

echo "--- panic check"
ran=$((ran + 1))
if grep -aq 'panicked at' "$LOG"; then echo "FAIL the server PANICKED"; fail=1
elif ! kill -0 $srv 2>/dev/null; then echo "FAIL the server is gone"; fail=1
else echo "OK   no panic and the server is still up"; fi
echo "ran $ran checks"
if [ "$ran" -lt 401 ]; then echo "FAIL only $ran checks ran (floor 401) - cells went missing"; fail=1; fi
exit $fail
