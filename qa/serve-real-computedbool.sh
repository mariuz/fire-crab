#!/bin/bash
# A CONDITION AS A COMPUTED COLUMN. `C COMPUTED BY (N > 1)`, `(NOT B)`,
# `(B AND C)`, `(B IS NULL)` and a CASE with TRUE / FALSE branches were
# refused at CREATE TABLE: the computed-column compiler read only values.
# The engine stores blr_bool_as_value over the condition, reads a bare
# BOOLEAN column as `B = TRUE`, and negates a comparison with a boolean
# literal by flipping the literal (`NOT B` is `B = FALSE`, `NOT (B <> TRUE)`
# is `B = TRUE`) - measured on 2182.
#
# Each server creates the same table; the rows, a WHERE over the columns,
# an ALTER TABLE .. ADD, and the stored RDB$COMPUTED_BLR (as isql prints
# it) and field types must be the engine's. Then an expression index over
# `NOT B`, made by fc, is read by the engine through fc's keys, and gfix
# finds the file clean.
#
#   qa/serve-real-computedbool.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4610}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-computedbool.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0
while [ $i -lt 100 ]; do
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

mk() { # <dsn> <file>
    rm -f "$2"
    echo "create database '$1:$2' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
}
run() { # <dsn> <file> <statements> -> one line, blob ids masked
    printf '%s\n' "$3" | "$ISQL" -q -user "$U" -pas "$P" "$1:$2" 2>&1 \
        | sed -E 's/  */ /g; s/[0-9a-f]+:[0-9a-f]+$/BLOB/' | grep -vE '^ ?$|^=+' | tr '\n' '|'
}

fdb="$D/computedbool_f.fdb"; edb="$D/computedbool_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "CREATE TABLE with condition columns" "create table t(id int, n int, b boolean, c boolean,
 c1 computed by (not b), c2 computed by (b = true), c3 computed by (n > 1),
 c4 computed by (b and c), c5 computed by (b is null), c6 computed by (iif(b, 1, 0)),
 c7 computed by (not (n > 1)), c8 computed by (case when n > 1 then true else false end),
 d1 computed by (not (b = true)), d2 computed by (not (b <> true)), d3 computed by (not (b and c)),
 d4 computed by (not b or c));
commit;
insert into t(id, n, b, c) values (1, 0, true, false);
insert into t(id, n, b, c) values (2, 5, false, true);
insert into t(id, n, b, c) values (3, null, null, true);
commit;"
cell "the rows"                 "select id, c1, c2, c3, c4, c5, c6, c7, c8, d1, d2, d3, d4 from t order by id;"
cell "a WHERE over them"        "select id from t where c3; select id from t where not c1; select id from t where c5 is true;"
cell "ALTER TABLE .. ADD one"   "alter table t add c9 computed by (n between 1 and 9); commit; select id, c9 from t order by id;"
cell "the stored BLR and types" "set list on; set blob all; select trim(rf.rdb\$field_name) f, f.rdb\$field_type, f.rdb\$computed_blr from rdb\$relation_fields rf join rdb\$fields f on f.rdb\$field_name = rf.rdb\$field_source where rf.rdb\$relation_name = 'T' and f.rdb\$computed_blr is not null order by rf.rdb\$field_position;"
cell "an expression index over NOT B" "create index t_nb on t computed by (not b); commit; insert into t(id, n, b, c) values (4, 2, false, false); commit;"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
chmod 666 "$fdb" 2>/dev/null
q="set plan on; select id from t where (not b) = true order by id; select id from t where (not b) is null;"
e=$(run "127.0.0.1/3050" "$edb" "$q"); f=$(run "127.0.0.1/3050" "$fdb" "$q")
if [ "$e" = "$f" ] && [[ "$f" == *T_NB* ]]; then echo "OK   the engine reads fc's NOT B index [$f]";
else echo "FAIL the engine reads fc's NOT B index"; echo "     own [$e]"; echo "     fc's [$f]"; fail=1; fi
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full over fc's file";
else echo "FAIL gfix -v -full over fc's file"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS computedbool" || echo "FAIL computedbool"
exit $fail
