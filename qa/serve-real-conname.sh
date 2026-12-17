#!/bin/bash
# A CONSTRAINT NAME THAT IS TAKEN IS REFUSED WITH THE ENGINE'S REASON.
#
# A PRIMARY KEY / UNIQUE constraint makes an index of its own name, so a
# name another table's constraint holds is "unsuccessful metadata update
# / ALTER TABLE @1 failed / Index @2 already exists" (DYN 251, 42S11) -
# from CREATE TABLE too, "CREATE TABLE @1 failed". A CHECK takes no index:
# its RDB$RELATION_CONSTRAINTS row collides on that table's unique key,
# the 23000 naming RDB$INDEX_69 and the (schema, name) key. This server
# answered the ALTERs with a bare 42000 and the CREATE with "Table @1
# already exists" - naming the table it was creating.
#
#   qa/serve-real-conname.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4694}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/conname-eng-$PORT.fdb"; FC="$D/conname-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE A (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE B (ID INTEGER NOT NULL, V INTEGER);
ALTER TABLE A ADD CONSTRAINT PK_A PRIMARY KEY (ID);
ALTER TABLE A ADD CONSTRAINT CK_A CHECK (V <> 13);
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/conname-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/conname-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-conname-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/conname-build-$PORT.log"' EXIT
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

echo "--- 1 a key constraint named like an existing index"
both "1 ADD CONSTRAINT PK_A PRIMARY KEY / UNIQUE on another table, UNIQUE on the same" "ALTER TABLE B ADD CONSTRAINT PK_A PRIMARY KEY (ID);
ALTER TABLE B ADD CONSTRAINT PK_A UNIQUE (V);
ALTER TABLE A ADD CONSTRAINT PK_A UNIQUE (V);" "-Index \"PUBLIC\".\"PK_A\" already exists"
both "1 CREATE TABLE with a CONSTRAINT PK_A PRIMARY KEY, then the table is not there" "CREATE TABLE C (ID INTEGER NOT NULL, CONSTRAINT PK_A PRIMARY KEY (ID));
SELECT COUNT(*) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'C';" "-CREATE TABLE \"PUBLIC\".\"C\" failed"
echo "--- 2 a CHECK named like an existing constraint"
both "2 CHECK named like a PRIMARY KEY, like another CHECK" "ALTER TABLE B ADD CONSTRAINT PK_A CHECK (V > 0);
ALTER TABLE B ADD CONSTRAINT CK_A CHECK (V > 0);" "RDB\$RELATION_CONSTRAINTS"
echo "--- 3 nothing was left behind, and a fresh name still lands"
both "3 B's constraints, then a PRIMARY KEY of its own" "SELECT COUNT(*) FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL';
ALTER TABLE B ADD CONSTRAINT PK_B PRIMARY KEY (ID);
COMMIT;
SELECT RDB\$CONSTRAINT_NAME, RDB\$CONSTRAINT_TYPE, RDB\$INDEX_NAME FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'B' AND RDB\$CONSTRAINT_TYPE <> 'NOT NULL';" "PK_B PRIMARY KEY PK_B"

echo "--- 4 a FAILED unnamed constraint still drew its INTEG_<n> and its RDB\$<n>"
both "4 ADD UNIQUE over duplicates fails, the next unnamed constraints are numbered past it" "CREATE TABLE D (ID INTEGER NOT NULL, V INTEGER);
COMMIT;
INSERT INTO D VALUES (1, 1); INSERT INTO D VALUES (2, 1);
COMMIT;
ALTER TABLE D ADD UNIQUE (V);
ALTER TABLE D ADD UNIQUE (ID);
COMMIT;
ALTER TABLE D ADD UNIQUE (V);
ROLLBACK;
ALTER TABLE D ADD CHECK (V > 0);
COMMIT;
SELECT RDB\$CONSTRAINT_NAME, RDB\$CONSTRAINT_TYPE, RDB\$INDEX_NAME FROM RDB\$RELATION_CONSTRAINTS WHERE RDB\$RELATION_NAME = 'D' ORDER BY 1;" "violation of PRIMARY or UNIQUE KEY constraint"

echo "conname: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
