#!/bin/bash
# ONE SET OF COLUMNS, ONE KEY - AND A CONSTRAINT'S NAME IS A NAME.
#
# Two DDL over-acceptances of the 2026-12-12 re-measure, each of which
# left a schema the engine never writes:
#
# 1. `ALTER TABLE .. ADD CONSTRAINT .. UNIQUE|PRIMARY KEY (cols)` over a
#    set of columns another PRIMARY KEY / UNIQUE of the table already
#    keys is DYN 126 on the engine ("Same set of columns cannot be used
#    in more than one PRIMARY KEY and/or UNIQUE constraint definition") -
#    the SET, not the order, and each clause of a multi-clause ALTER sees
#    the ones before it (the statement fails whole: no key is left).
#    CREATE TABLE already refused it; ALTER wrote the second constraint
#    and its index.
# 2. `CONSTRAINT <a reserved word>` is the parser's -104, Token unknown at
#    the word: `CONSTRAINT CONSTRAINT CHECK (..)` (table- and column-level)
#    was CREATED here, `CONSTRAINT CHECK (..)` refused bare. A QUOTED
#    reserved word is a name like any other, and a non-reserved keyword
#    (KEY) is a bare name.
#
# Each cell is its own table, then the catalog it left.
#
#   qa/serve-real-ddlkeyset.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4686}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/ddlkeyset-eng-$PORT.fdb"; FC="$D/ddlkeyset-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T0 (ID INTEGER);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/ddlkeyset-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/ddlkeyset-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-ddlkeyset-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/ddlkeyset-build-$PORT.log"' EXIT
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

echo "--- 1 a key over a set of columns another key already keys"
both "1 UNIQUE beside the PRIMARY KEY on one column" "CREATE TABLE A1 (ID INTEGER NOT NULL, B INTEGER NOT NULL);
ALTER TABLE A1 ADD CONSTRAINT PK_A1 PRIMARY KEY (ID);
ALTER TABLE A1 ADD CONSTRAINT UQ_A1 UNIQUE (ID);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A1' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Same set of columns"
both "1 a second UNIQUE on the same column" "CREATE TABLE A2 (B INTEGER NOT NULL);
ALTER TABLE A2 ADD CONSTRAINT UQ_A2 UNIQUE (B);
ALTER TABLE A2 ADD CONSTRAINT UQ_A2B UNIQUE (B);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A2' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Same set of columns"
both "1 a column-level UNIQUE, then ADD UNIQUE unnamed" "CREATE TABLE A3 (A INTEGER NOT NULL UNIQUE, B INTEGER);
ALTER TABLE A3 ADD UNIQUE (A);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A3' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Same set of columns"
both "1 the set, not the order: UNIQUE (B, A) beside PRIMARY KEY (A, B)" "CREATE TABLE A4 (A INTEGER NOT NULL, B INTEGER NOT NULL, CONSTRAINT PK_A4 PRIMARY KEY (A, B));
ALTER TABLE A4 ADD CONSTRAINT UQ_A4 UNIQUE (B, A);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A4' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Same set of columns"
both "1 one ALTER, two clauses: the statement fails whole" "CREATE TABLE A5 (A INTEGER NOT NULL, B INTEGER NOT NULL);
ALTER TABLE A5 ADD CONSTRAINT PK_A5 PRIMARY KEY (A, B), ADD CONSTRAINT UQ_A5 UNIQUE (B, A);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A5' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Same set of columns"
both "1 a subset is another set: UNIQUE (A) beside UNIQUE (A, B)" "CREATE TABLE A6 (A INTEGER NOT NULL, B INTEGER NOT NULL, CONSTRAINT UQ_A6 UNIQUE (A, B));
ALTER TABLE A6 ADD CONSTRAINT UQ_A6A UNIQUE (A);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A6' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "UQ_A6A:UNIQUE"
both "1 a FOREIGN KEY over a keyed column is no key" "CREATE TABLE A7 (A INTEGER NOT NULL CONSTRAINT UQ_A7 UNIQUE);
ALTER TABLE A7 ADD CONSTRAINT FK_A7 FOREIGN KEY (A) REFERENCES A7 (A);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A7' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "FK_A7:FOREIGN KEY"
both "1 a PRIMARY KEY over a UNIQUE's column" "CREATE TABLE A8 (A INTEGER NOT NULL, CONSTRAINT UQ_A8 UNIQUE (A));
ALTER TABLE A8 ADD CONSTRAINT PK_A8 PRIMARY KEY (A);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'A8' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Same set of columns"
echo "--- 2 a reserved word where a constraint's name stands"
both "2 CONSTRAINT CONSTRAINT CHECK, table-level" "CREATE TABLE B1 (X INTEGER, CONSTRAINT CONSTRAINT CHECK (X > 0));
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B1' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Token unknown - line 1, column 40"
both "2 CONSTRAINT CONSTRAINT CHECK, column-level" "CREATE TABLE B2 (X INTEGER CONSTRAINT CONSTRAINT CHECK (X > 0));
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B2' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Token unknown - line 1, column 39"
both "2 CONSTRAINT CHECK: the name is missing" "CREATE TABLE B3 (X INTEGER, CONSTRAINT CHECK (X > 0));
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B3' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Token unknown - line 1, column 40"
both "2 ALTER TABLE ADD CONSTRAINT SELECT" "CREATE TABLE B4 (X INTEGER NOT NULL);
ALTER TABLE B4 ADD CONSTRAINT SELECT UNIQUE (X);
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B4' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "Token unknown"
both "2 a quoted reserved word is a name" "CREATE TABLE B5 (X INTEGER NOT NULL, CONSTRAINT \"UNIQUE\" UNIQUE (X), CONSTRAINT \"CHECK\" CHECK (X > 0));
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B5' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "B5:UNIQUE:UNIQUE"
both "2 a non-reserved keyword is a bare name" "CREATE TABLE B6 (X INTEGER NOT NULL, CONSTRAINT KEY PRIMARY KEY (X));
COMMIT;
SELECT TRIM(RDB\$RELATION_NAME) || ':' || TRIM(RDB\$CONSTRAINT_NAME) || ':' || TRIM(RDB\$CONSTRAINT_TYPE) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B6' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL' ORDER BY RDB\$CONSTRAINT_NAME;" "B6:KEY:PRIMARY KEY"

echo "ddlkeyset: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
