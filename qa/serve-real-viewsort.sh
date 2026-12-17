#!/bin/bash
# A VIEW KEEPS ITS ORDER BY, AND A BLR BLOB READS AS BYTES OR AS TEXT.
#
# `CREATE VIEW v AS SELECT .. ORDER BY ..` is accepted by the engine and
# the sort is stored in the view's rse (RDB$VIEW_BLR): blr_sort after the
# boolean and before DISTINCT's projection, a position naming its select
# item, NULLS FIRST / LAST as B2 / B4 before the direction. This server
# refused the CREATE (a bare 42000). Each view below is created on each
# side and its stored BLR compared byte for byte.
#
# The bytes are read with `CAST(<blob> AS VARCHAR(n) CHARACTER SET
# OCTETS)`: the engine answers a system sub_type's stored bytes there
# (BLR 2, ACL 3) and, into any other set, the blob through its filter to
# TEXT - for BLR the pretty printer's lines run together. This server
# refused both with isc_nofilter(2, 1).
#
#   qa/serve-real-viewsort.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4692}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/viewsort-eng-$PORT.fdb"; FC="$D/viewsort-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE T (ID INTEGER, V INTEGER);
INSERT INTO T VALUES (3, 1);
INSERT INTO T VALUES (1, NULL);
INSERT INTO T VALUES (2, 5);
CREATE VIEW VE AS SELECT ID FROM T ORDER BY ID DESC;
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/viewsort-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/viewsort-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-viewsort-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/viewsort-build-$PORT.log"' EXIT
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

echo "--- 1 views with an ORDER BY: created on each side, the stored BLR byte for byte"
both "1 ORDER BY a column, by two keys under a WHERE, by a position DESC NULLS LAST, NULLS FIRST, over a JOIN, under DISTINCT" "CREATE VIEW VS1 AS SELECT ID FROM T ORDER BY ID;
CREATE VIEW VS2 AS SELECT ID, V FROM T WHERE ID > 0 ORDER BY V DESC, ID;
CREATE VIEW VS3 AS SELECT ID FROM T ORDER BY 1 DESC NULLS LAST;
CREATE VIEW VS4 AS SELECT ID FROM T ORDER BY V NULLS FIRST;
CREATE VIEW VS5 AS SELECT A.ID FROM T A JOIN T B ON A.ID = B.ID ORDER BY B.V;
CREATE VIEW VS6 AS SELECT DISTINCT ID FROM T ORDER BY ID;
COMMIT;
SELECT RDB\$RELATION_NAME, CAST(RDB\$VIEW_BLR AS VARCHAR(300) CHARACTER SET OCTETS) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME STARTING WITH 'VS' ORDER BY 1;" "VS1 0543014A0154014601481701024944FF4C"
echo "--- 2 reading them: the view's order"
both "2 each view read whole" "SELECT * FROM VS1; SELECT * FROM VS2; SELECT * FROM VS3; SELECT * FROM VS4; SELECT * FROM VS5; SELECT * FROM VS6;" "ID V|2 5|3 1|1 <null>"
both "2 a WHERE over the view, the engine's own view (VE)" "SELECT ID FROM VS2 WHERE ID < 3; SELECT * FROM VE;" "ID|3|2|1"
echo "--- 3 a system sub_type through CAST"
both "3 BLR into OCTETS is its bytes; into NONE, UTF8 and the default set the printed text" "SELECT CAST(RDB\$VIEW_BLR AS VARCHAR(300) CHARACTER SET OCTETS) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';
SELECT CAST(RDB\$VIEW_BLR AS VARCHAR(300)) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';
SELECT CAST(RDB\$VIEW_BLR AS VARCHAR(300) CHARACTER SET UTF8) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';
SELECT CAST(RDB\$VIEW_BLR AS VARCHAR(300) CHARACTER SET NONE) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';" "blr_version5,blr_rse, 1, blr_relation, 1, 'T', 1, blr_sort, 1, blr_descending"
both "3 an ACL into OCTETS is its bytes" "SELECT CAST(RDB\$ACL AS VARCHAR(300) CHARACTER SET OCTETS) FROM RDB\$SECURITY_CLASSES WHERE RDB\$SECURITY_CLASS = 'SQL\$1';" "CAST|"

both "3 VARBINARY / BINARY casts (of a BLR blob, a literal, a number) and CHAR_LENGTH of a BLR blob, described" "SELECT CAST(RDB\$VIEW_BLR AS VARBINARY(100)) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';
SELECT CHAR_LENGTH(RDB\$VIEW_BLR), OCTET_LENGTH(RDB\$VIEW_BLR) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';
SELECT CAST('ab' AS VARBINARY(5)), CAST('ab' AS BINARY(4)), CAST(12 AS VARBINARY(5)) FROM RDB\$DATABASE;
SET SQLDA_DISPLAY ON;
SELECT CAST('ab' AS VARBINARY(5)), CAST('ab' AS BINARY(4)), CHAR_LENGTH(RDB\$VIEW_BLR) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';" "6162 61620000 3132"

both "3 HASH / CRYPT_HASH of a BLR blob hash its stored bytes" "SELECT HASH(RDB\$VIEW_BLR), HASH(RDB\$VIEW_BLR USING CRC32), CRYPT_HASH(RDB\$VIEW_BLR USING SHA256) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'VE';
SELECT HASH(RDB\$VIEW_BLR) FROM RDB\$RELATIONS WHERE RDB\$RELATION_NAME = 'RDB\$DATABASE';
SELECT COUNT(*) FROM RDB\$RELATIONS WHERE HASH(RDB\$VIEW_BLR) = HASH(CAST(RDB\$VIEW_BLR AS VARBINARY(1000)));" "COUNT"
echo "viewsort: $ran cells"
[ $fail -eq 0 ] && echo "PASS" || echo "FAIL"
exit $fail
