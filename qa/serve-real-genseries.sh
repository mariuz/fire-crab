#!/bin/bash
# GENERATE_SERIES in a FROM (Firebird 6), and the other small pieces of the
# upstream suite's temporary-table scripts that are not about such tables:
# RELEASE SAVEPOINT .. ONLY, REAL and LONG FLOAT columns, DROP COLUMN. The
# same script on both servers, rows, types and refusals compared.
#
#   qa/serve-real-genseries.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4866}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
E="$D/fc-genseries-e.fdb"; F="$D/fc-genseries-f.fdb"; T="$D/fc-genseries-$PORT"
LOG="/tmp/fc-serve-genseries-$PORT.log"
mkdir -p "$D"; fail=0; ran=0
rm -f "$E" "$F"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$E" "$F" "$D"/fc-genseries-r[ef].fdb "$T".*' EXIT
i=0; until (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; do i=$((i + 1)); [ $i -lt 50 ] || { echo "FAIL fcwire is not listening on $PORT"; exit 1; }; sleep 0.1; done
check() { ran=$((ran + 1)); if [ "$2" = "$3" ]; then echo "OK   $1"; else
    echo "DIFF $1"; echo "     got:  [$2]"; echo "     want: [$3]"; fail=1; fi; }
norm() { grep -v '^ *$' | sed -E 's/[[:space:]]+/ /g; s/^ //; s/ $//' | tr '\n' '|'; }
on() { timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1; }
# the same script on both servers, each on its own copy
both() { # <what> <script>
    local e f
    e=$(printf 'SET TERM ^;\n%s\n' "$2" | on "$REAL" "$E" | norm)
    f=$(printf 'SET TERM ^;\n%s\n' "$2" | on "$PORT" "$F" | norm)
    check "$1" "$f" "$e"
}
for x in "$REAL:$E" "$PORT:$F"; do
    "$ISQL" -q -b -user "$U" -pas "$P" >/dev/null 2>&1 <<EOF || { echo "FAIL scratch database $x"; exit 1; }
CREATE DATABASE '127.0.0.1/$x' PAGE_SIZE 8192;
CREATE TABLE P (A INTEGER);
INSERT INTO P VALUES (2);
INSERT INTO P VALUES (3);
CREATE TABLE W (A INTEGER, B VARCHAR(9));
COMMIT;
EOF
done
G="FROM GENERATE_SERIES"
both "counted up, down and by a step" "SELECT * $G(1,3) AS S(I)^ SELECT * $G(3,1,-1) S(I)^ SELECT * $G(1,10,3) AS S(N)^"
both "away from the limit: nothing" "SELECT * $G(3,1) S(I)^ SELECT * $G(1,3,-1) S(I)^ SELECT COUNT(*) $G(5,5) S(I)^ SELECT COUNT(*) $G(5,5,-1) S(I)^"
both "a NULL: nothing" "SELECT * $G(1,NULL) S^ SELECT COUNT(*) $G(NULL,3) S(I)^"
both "the type: INT64, INT128, the widest scale" "SET SQLDA_DISPLAY ON^ SELECT * $G(1,2) S(I)^ SELECT * $G(1.0,2,0.25) S(I)^ SELECT * $G(CAST(1 AS INT128),3) S(I)^ SELECT * $G(-1.5,1,0.5) S(I)^"
# (it cannot be named: "Column unknown" there, "Procedure unknown" here)
both "no column name: the function's" "SET SQLDA_DISPLAY ON^ SELECT * $G(1,2) S^"
# (in LIST mode: the engine raises the zero step at the first fetch, after
# isql's heading, and this server at the prepare)
both "no zero step, no inexact argument" "SET LIST ON^ SELECT * $G(1,3,0) S(I)^ SELECT * $G('a',3) S(I)^ SELECT * $G(1e0,3) S(I)^"
both "a hundred, one more, and many, in order" "SELECT MAX(I), COUNT(*) $G(1,100) S(I)^ SELECT MAX(I), COUNT(*) $G(1,101) S(I)^ SELECT MIN(I), MAX(I), COUNT(*), SUM(I) $G(1,54321) S(I)^ SELECT FIRST 3 SKIP 250 I $G(1,1000) S(I)^ SELECT COUNT(*), MIN(I), MAX(I), SUM(I) $G(-1000,1000,7) S(I)^ SELECT COUNT(*) $G(0,9.9,0.01) S(I)^"
both "filtered, sorted, in a CTE, in a subquery" "SELECT I $G(1,9) S(I) WHERE MOD(I,4) = 0 ORDER BY I DESC^ WITH T AS (SELECT I $G(1,3) S(I)) SELECT * FROM T WHERE I > 1^ SELECT (SELECT SUM(I) $G(1,4) S(I)) Q FROM RDB\$DATABASE^"
both "INSERT .. SELECT" "INSERT INTO W SELECT N, 'x' || N $G(1,10,3) AS S(N)^ INSERT INTO W (A) SELECT I $G(1,1000) AS S(I)^ SELECT COUNT(*), SUM(A), MAX(B) FROM W^ ROLLBACK^"
both "two of them; over another table's column" "SELECT A.I, B.J $G(1,2) A(I) CROSS JOIN GENERATE_SERIES(5,6) B(J)^ SELECT P.A, S.I FROM P, GENERATE_SERIES(1,P.A) AS S(I)^ SELECT P.A, S.I FROM P LEFT JOIN LATERAL (SELECT * $G(1,P.A) AS H(I)) S ON TRUE^"
both "a variable for a limit" "EXECUTE BLOCK RETURNS (K BIGINT) AS DECLARE N INTEGER = 3; BEGIN FOR SELECT I $G(1,:N) AS S(I) INTO K DO SUSPEND; END^"
both "RELEASE SAVEPOINT .. ONLY: that one, and its work stays with the one before" "INSERT INTO W (A) VALUES (1)^ SAVEPOINT A^ INSERT INTO W (A) VALUES (2)^ SAVEPOINT B^ INSERT INTO W (A) VALUES (3)^ RELEASE SAVEPOINT A ONLY^ ROLLBACK TO B^ SELECT A FROM W^ ROLLBACK TO A^ SELECT A FROM W^ ROLLBACK^"
both "... the inner one" "SAVEPOINT A^ INSERT INTO W (A) VALUES (2)^ SAVEPOINT B^ INSERT INTO W (A) VALUES (3)^ RELEASE SAVEPOINT B ONLY^ ROLLBACK TO B^ ROLLBACK TO A^ SELECT COUNT(*) FROM W^ ROLLBACK^"
both "... three deep, the middle one" "SAVEPOINT A^ INSERT INTO W (A) VALUES (1)^ SAVEPOINT B^ INSERT INTO W (A) VALUES (2)^ SAVEPOINT C^ INSERT INTO W (A) VALUES (3)^ RELEASE SAVEPOINT B ONLY^ ROLLBACK TO C^ SELECT A FROM W^ ROLLBACK TO A^ SELECT COUNT(*) FROM W^ COMMIT^ SELECT COUNT(*) FROM W^"
both "REAL and LONG FLOAT" "CREATE TABLE R (A LONG FLOAT NOT NULL, B REAL DEFAULT 1.5)^ CREATE DOMAIN DR REAL^ ALTER TABLE R ADD C REAL^ COMMIT^ SHOW TABLE R^ SHOW DOMAIN DR^ INSERT INTO R (A) VALUES (2)^ SELECT * FROM R^"
both "DROP COLUMN" "ALTER TABLE R DROP COLUMN B^ COMMIT^ SHOW TABLE R^ SELECT * FROM R^"
echo "ran $ran checks"
[ $ran = 16 ] || { echo "FAIL expected 16 checks, ran $ran"; fail=1; }
exit $fail
