#!/bin/bash
# AN EXPRESSION INDEX THAT CANNOT KEY A ROW (upstream core_4075). The
# engine's key builder prepends isc_expression_eval_index, naming the
# index and its table, to the evaluation's own error - `bin_shl(1, BIT -
# 1)` over BIT = 0 is 42000, a date cast of '2014.02.33' is 22018 - and
# the row is not stored; fc answered the generic Dynamic SQL Error. A
# column qualified by its own table (`TEST.BIT`, `PUBLIC.TEST.BIT`) in
# the expression was refused at CREATE INDEX. Each server runs the same
# statements; the answers must be the engine's, and gfix finds fc's
# file clean.
#
#   qa/serve-real-indexevalerr.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4615}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-indexevalerr.log 2>&1 &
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

fdb="$D/indexevalerr_f.fdb"; edb="$D/indexevalerr_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "qualified columns in index expressions" "create table test (bit smallint);
create index idx_test_bit on test computed by (bin_shl(1, test.bit - 1));
create index idx_test_bit2 on test computed by (public.test.bit * 2);
create table t_table (f_year varchar(4), f_month_day varchar(5));
create index t_index on t_table computed by (cast(f_year || '.' || f_month_day as date));
commit;
set list on; select trim(rdb\$index_name) i, rdb\$expression_source from rdb\$indices where rdb\$relation_name in ('TEST', 'T_TABLE') order by 1;"
cell "an insert the expression cannot key" "insert into test values (0); insert into t_table (f_year, f_month_day) values ('2014', '02.33');"
cell "nothing was stored"     "select count(*) from test; select count(*) from t_table;"
cell "rows it can key"        "insert into test values (3); insert into t_table values ('2014', '02.28'); commit; select * from test; select * from t_table;"
cell "an update it cannot key" "update test set bit = 0; update t_table set f_month_day = '13.01'; select * from test; select * from t_table;"
cell "the index reads them"   "set plan on; select bit from test where bin_shl(1, bit - 1) = 4; select f_year from t_table where cast(f_year || '.' || f_month_day as date) = date '2014-02-28';"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
chmod 666 "$fdb" 2>/dev/null
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full over fc's file";
else echo "FAIL gfix -v -full over fc's file"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS indexevalerr" || echo "FAIL indexevalerr"
exit $fail
