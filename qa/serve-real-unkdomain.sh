#!/bin/bash
# A DOMAIN THAT DOES NOT EXIST, AND A DOMAIN BUILT ON SOMETHING THAT IS NO
# DATA TYPE.
#
# Measured on 2182:
# - a column over an unknown domain (CREATE TABLE, ALTER TABLE ADD, ALTER
#   .. TYPE) and a CAST to one (plain or TYPE OF) answer -607 *Invalid
#   command* / *Specified domain or source column @1 does not exist*
#   (isc_dsql_domain_not_found), inside the DDL verb's wrapper where there
#   is one; this server answered a bare 42000;
# - `CREATE DOMAIN D AS <a word that is no type>` - an unknown name, an
#   existing domain, no AS at all - is -104 *Token unknown* at the word.
#   This server CREATED those domains, with RDB$FIELD_TYPE 0.
#
# Twin databases from one fixture; every script runs on both and the
# isql output must match. Then the engine's gfix reads the fc file.
#
#   qa/serve-real-unkdomain.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4792}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/unkdomain-eng-$PORT.fdb"; FC="$D/unkdomain-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE S1 (ID INTEGER, V VARCHAR(10));
CREATE DOMAIN D0 AS INTEGER;
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/unkdomain-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/unkdomain-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-unkdomain-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/unkdomain-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v -E '^[= ]*$' | sed -E 's/  */ /g; s/ *$//; s/^ //' | tr '\n' '|'; }
both() { # <label> <script> [<what the engine's answer must contain>]
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ -n "${3:-}" ] && [ "${e#*"$3"}" = "$e" ]; then echo "FAIL $1 - the engine's answer lacks [$3]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-100)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
refused() { # <label> <script>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *"Statement failed"*) ;; *) echo "FAIL $1 - the engine answers [$e]"; fail=1; return ;; esac
    case "$c" in *"Statement failed"*) echo "OK   RECORDED $1 (refused on both)" ;; *) echo "DIFF $1 answered here: [$c]"; fail=1 ;; esac
}

echo "--- 1 a column over a domain that does not exist"
both "1 CREATE TABLE, the domain alone and with NOT NULL" "CREATE TABLE U1 (A NOSUCHDOM);
CREATE TABLE U2 (A INTEGER, B NOSUCHDOM NOT NULL);" "Specified domain or source column \"PUBLIC\".\"NOSUCHDOM\" does not exist"
both "1 ALTER TABLE ADD and ALTER .. TYPE" "ALTER TABLE S1 ADD Q NOSUCHDOM;
ALTER TABLE S1 ALTER V TYPE NOSUCHDOM;" "-ALTER TABLE \"PUBLIC\".\"S1\" failed"
both "1 ...nothing was written" "COMMIT; SELECT RDB\$RELATION_NAME FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME STARTING 'U'; SELECT RDB\$FIELD_NAME FROM RDB\$RELATION_FIELDS WHERE RDB\$RELATION_NAME = 'S1' ORDER BY 1;"

echo "--- 2 a CAST to a domain that does not exist"
both "2 CAST and CAST .. TYPE OF" "SELECT CAST(1 AS NOSUCHDOM) FROM RDB\$DATABASE;
SELECT CAST(1 AS TYPE OF NOSUCHDOM) FROM RDB\$DATABASE;" "-SQL error code = -607"
both "2 a CAST to a real domain still answers" "SELECT CAST('5' AS D0) + 1 AS N FROM RDB\$DATABASE;" "N|6"

echo "--- 3 a domain is built on a data type"
both "3 an unknown name, a domain, no AS" "CREATE DOMAIN D1 AS NOSUCHDOM;
CREATE DOMAIN D2 AS D0;
CREATE DOMAIN D3 NOSUCHDOM;" "-Token unknown - line 1, column 18"
both "3 ...none of them was created" "COMMIT; SELECT RDB\$FIELD_NAME, RDB\$FIELD_TYPE FROM RDB\$FIELDS WHERE RDB\$FIELD_NAME STARTING 'D' ORDER BY 1;" "D0 8"

echo "--- 4 a routine's parameter or local over an unknown domain"
both "4 a procedure's input, output, TYPE OF input and local" "SET TERM ^;
CREATE PROCEDURE PQ (A NOSUCHDOM) AS BEGIN END^
CREATE PROCEDURE PQ2 (A INTEGER) RETURNS (B NOSUCH2) AS BEGIN END^
CREATE PROCEDURE PQ4 (A TYPE OF NOSUCH4) AS BEGIN END^
CREATE PROCEDURE PQ3 AS DECLARE VARIABLE X NOSUCH3; BEGIN END^
SET TERM ;^" "-CREATE PROCEDURE \"PUBLIC\".\"PQ3\" failed"
both "4 a function's RETURNS and input; CREATE OR ALTER, RECREATE" "SET TERM ^;
CREATE FUNCTION FQ (A INTEGER) RETURNS NOSUCH5 AS BEGIN RETURN 1; END^
CREATE FUNCTION FQ2 (A NOSUCH6) RETURNS INTEGER AS BEGIN RETURN 1; END^
CREATE OR ALTER PROCEDURE PQ5 (A NOSUCH9) AS BEGIN END^
RECREATE PROCEDURE PQ6 (A NOSUCH10) AS BEGIN END^
SET TERM ;^" "RECREATE PROCEDURE \"PUBLIC\".\"PQ6\" failed"
both "4 an EXECUTE BLOCK's variable, input and output" "SET TERM ^;
EXECUTE BLOCK AS DECLARE X NOSUCHDOM; BEGIN END^
EXECUTE BLOCK (A NOSUCH7 = ?) AS BEGIN END^
EXECUTE BLOCK RETURNS (R NOSUCH8) AS BEGIN R = 1; SUSPEND; END^
SET TERM ;^" "NOSUCH8"
both "4 ...real domains still type them" "SET TERM ^;
CREATE PROCEDURE PQ7 (A D0, B TYPE OF D0) RETURNS (C D0) AS DECLARE X D0; DECLARE Y TYPE OF COLUMN S1.ID; BEGIN C = A; SUSPEND; END^
EXECUTE BLOCK RETURNS (R D0) AS DECLARE X D0 = 4; BEGIN R = X; SUSPEND; END^
SET TERM ;^
COMMIT;
SELECT RDB\$PROCEDURE_NAME FROM RDB\$PROCEDURES WHERE RDB\$PROCEDURE_NAME STARTING 'PQ' ORDER BY 1;" "PQ7"

echo "--- 5 TYPE OF COLUMN, COLLATE and CHARACTER SET"
both "5 TYPE OF COLUMN: a CAST that reads, a CAST and routines naming no column" "SELECT CAST('7' AS TYPE OF COLUMN S1.ID) + 1 AS N FROM RDB\$DATABASE;
SELECT CAST(1 AS TYPE OF COLUMN S1.NOPE) FROM RDB\$DATABASE;
SELECT CAST(1 AS TYPE OF COLUMN NOTAB.ID) FROM RDB\$DATABASE;
SET TERM ^;
CREATE PROCEDURE PT (A TYPE OF COLUMN S1.NOPE) AS BEGIN END^
CREATE PROCEDURE PT2 AS DECLARE X TYPE OF COLUMN S1.NOPE; BEGIN END^
EXECUTE BLOCK AS DECLARE X TYPE OF COLUMN NOTAB.ID; BEGIN END^
SET TERM ;^" "-column \"NOPE\" does not exist in table/view \"PUBLIC\".\"S1\""
both "5 TYPE OF where a table column or a domain is defined" "CREATE TABLE U3 (A TYPE OF COLUMN S1.NOPE);
ALTER TABLE S1 ADD Q TYPE OF COLUMN S1.ID;
CREATE DOMAIN D9 AS TYPE OF COLUMN S1.ID;" "-Token unknown - line 1, column 21"
both "5 COLLATE on an INTEGER" "CREATE TABLE U4 (A INTEGER COLLATE NOSUCHCOLL);"
both "5 ...an unknown CHARACTER SET" "CREATE TABLE U5 (A VARCHAR(5) CHARACTER SET NOSUCHCS);"

kill $srv 2>/dev/null; wait $srv 2>/dev/null
ran=$((ran + 1))
g=$("$GFIX" -v -full -user "$U" -pas "$P" "$FC" 2>&1)
if [ -z "$g" ]; then
    echo "OK   gfix -v -full finds nothing wrong with the fc-written file"
else
    echo "DIFF gfix: $g"
    fail=1
fi
echo "unkdomain: $ran cells"
if [ "$ran" -lt 16 ]; then
    echo "DIFF only $ran checks ran (expected at least 16) - did one silently skip?"
    fail=1
fi
[ $fail -eq 0 ] && echo PASS || echo FAIL
exit $fail
