#!/bin/bash
# A `SELECT *` VIEW KEEPS THE COLUMNS IT WAS CREATED WITH.
#
# The engine expands a view's star once, at CREATE, into the view's own
# fields (RDB$RELATION_FIELDS, each with its RDB$BASE_FIELD): an ALTER
# TABLE .. ADD on the base afterwards adds nothing to the view (measured
# on 2182). This server re-read the view from its source text, where the
# star named the base's columns as they are NOW - the counts no longer
# agreed and every read of the view refused (a bare 42000). The star is
# spelled as the view's base fields when the counts differ.
#
#   qa/serve-real-viewstar.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4690}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/viewstar-eng-$PORT.fdb"; FC="$D/viewstar-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE VB (ID INTEGER, A VARCHAR(5));
INSERT INTO VB VALUES (1, 'x');
INSERT INTO VB VALUES (5, 'z');
CREATE VIEW VV AS SELECT * FROM VB;
CREATE VIEW VA AS SELECT * FROM VB X WHERE X.ID < 3;
CREATE VIEW VN (P, Q) AS SELECT * FROM VB;
CREATE VIEW VVV AS SELECT * FROM VV;
COMMIT;
ALTER TABLE VB ADD C INTEGER;
ALTER TABLE VB ADD D VARCHAR(3) DEFAULT 'd';
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/viewstar-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/viewstar-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-viewstar-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/viewstar-build-$PORT.log"' EXIT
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

echo "--- 1 reading the view after the base grew"
both "1 SELECT * answers the two columns it was created with" "SELECT * FROM VV ORDER BY ID;" "ID A|1 x|5 z"
both "1 named columns, a count" "SELECT ID, A FROM VV WHERE ID > 1;
SELECT COUNT(*) AS N FROM VV;" "N|2"
both "1 an aliased base with a WHERE" "SELECT * FROM VA;" "ID A|1 x"
both "1 a column list of its own" "SELECT * FROM VN ORDER BY P;
SELECT P, Q FROM VN WHERE P > 1;" "P Q|5 z"
both "1 a view over the view" "SELECT * FROM VVV ORDER BY ID;
SELECT COUNT(*) AS N FROM VVV;" "ID A|1 x|5 z"
both "1 described with the two columns" "SET SQLDA_DISPLAY ON;
SELECT * FROM VV WHERE 1 = 0;" "OUTPUT message field count: 2"
echo "--- 2 writing through it"
both "2 INSERT, UPDATE, DELETE act on the base's two columns" "INSERT INTO VV VALUES (7, 'w');
UPDATE VV SET A = 'q' WHERE ID = 7;
SELECT * FROM VB ORDER BY ID;
DELETE FROM VV WHERE ID = 7;
SELECT COUNT(*) AS N FROM VB;
ROLLBACK;" "7 q <null> d"
echo "--- 3 the base itself has every column"
both "3 SELECT * from the base" "SELECT * FROM VB ORDER BY ID;" "ID A C D"

echo "viewstar: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
