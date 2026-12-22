#!/bin/bash
# TEXT RANGES THROUGH AN INDEX. A range over an ASCII literal (`V <
# 'AAAB'`) is read through an ascending text index as the engine reads
# it, and with the engine's band: both ends the literal's own key. That
# band is part of the answer - the engine compares with blank padding
# but keys without the blanks, so a stored `'AAAB' || ASCII_CHAR(1)`,
# LESS than 'AAAB', is a longer key outside `< 'AAAB'`'s band and every
# indexed range leaves it out (measured on 2182). fc scanned every text
# range. An aliased single-table FROM (`FROM T1 T WHERE T.ID > ..`) plans
# its index as the bare table does (it was NATURAL).
#
# RECORDED, not compared: under the DEFAULT collation the engine pads
# with blanks, so a value ending in a byte below the blank sorts BELOW
# its prefix; fc trims and compares (which is UCS_BASIC's rule, kept
# for it - qa/serve-real-ucsbasic.sh), so `> 'AAAB'` and `>= 'AAAB'` and
# their NATURAL twins differ on rows 3 and 9 - they run over S2, which holds the
# rest.
# Each server runs the same statements; plans and rows must be the
# engine's.
#
#   qa/serve-real-textrange.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4618}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-textrange.log 2>&1 &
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

fdb="$D/textrange_f.fdb"; edb="$D/textrange_e.fdb"
mk "127.0.0.1/3050" "$edb"; mk "127.0.0.1/$PORT" "$fdb"

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

cell "the rows, control bytes beside the bounds" "create table s (id int, v varchar(15), c char(6), u varchar(10) character set utf8);
create index s_v on s (v); create index s_c on s (c); create index s_u on s (u);
commit;
insert into s values (1, 'AAAA', 'AAAA', 'AAAA');
insert into s values (2, 'AAAB', 'AAAB', 'AAAB');
insert into s values (3, 'AAAB' || ascii_char(1), 'AAAB' || ascii_char(1), 'AAAB' || ascii_char(1));
insert into s values (4, 'AAAB ', 'AAAB ', 'AAAB ');
insert into s values (5, 'AAAC', 'AAAC', 'AAAC');
insert into s values (6, 'AAA', 'AAA', 'AAA');
insert into s values (7, '', '', '');
insert into s values (8, null, null, null);
insert into s values (9, 'AAAA' || ascii_char(31), 'AAAA' || ascii_char(31), 'AAAA' || ascii_char(31));
insert into s values (10, 'ÿ', 'B', 'é');
commit;
create table s2 (id int, v varchar(15)); create index s2_v on s2 (v); commit;
insert into s2 select id, v from s where id not in (3, 9); commit;
select id from s where v < 'AAAB' order by id;"
cell "where v <= 'AAAB'" "set plan on; select id from s where v <= 'AAAB' order by id;"
cell "where v > 'AAAB'" "set plan on; select id from s2 where v > 'AAAB' order by id;"
cell "where v >= 'AAAB'" "set plan on; select id from s2 where v >= 'AAAB' order by id;"
cell "where v > 'AAAA' and v < 'AAAC'" "set plan on; select id from s2 where v > 'AAAA' and v < 'AAAC' order by id;"
cell "where v between 'AAA' and 'AAAB'" "set plan on; select id from s2 where v between 'AAA' and 'AAAB' order by id;"
cell "where v < ''" "set plan on; select id from s where v < '' order by id;"
cell "where v >= ''" "set plan on; select id from s2 where v >= '' order by id;"
cell "where c < 'AAAB'" "set plan on; select id from s where c < 'AAAB' order by id;"
cell "where c <= 'AAAB '" "set plan on; select id from s where c <= 'AAAB ' order by id;"
cell "where c > 'AAAA'" "set plan on; select id from s2 where c > 'AAAA' order by id;"
cell "where u < 'AAAB'" "set plan on; select id from s where u < 'AAAB' order by id;"
cell "where u >= 'AAAB'" "set plan on; select id from s2 where u >= 'AAAB' order by id;"
cell "where u > 'AAAA'" "set plan on; select id from s2 where u > 'AAAA' order by id;"
cell "t where t.v < 'AAAB'" "set plan on; select id from s t where t.v < 'AAAB' order by id;"
cell "t where t.v <= 'AAAAB'" "set plan on; select id from s t where t.v <= 'AAAAB' order by id;"
cell "the same, NATURAL" "drop index s2_v; commit; set plan on; select id from s2 where v < 'AAAB' order by id; select id from s2 where v > 'AAAB' order by id; select id from s2 where v >= 'AAAB' order by id;"
cell "an aliased single table" "create table t1 (id integer); insert into t1 values (5); insert into t1 values (200000); commit; create desc index t1_idx on t1 (id); commit; set plan on; select t.id from t1 t where t.id >= 131071; select x.id from t1 as x where x.id < 10;"

cell "a DESCENDING compound index, NULLs in both places" "create table dc (f1 integer, f2 integer, f3 varchar(5));
insert into dc values (1, 1, 'a'); insert into dc values (1, 10, 'b'); insert into dc values (2, 1, 'c');
insert into dc values (2, 5, null); insert into dc values (2, null, 'd'); insert into dc values (2, 10, 'e');
insert into dc values (3, 1, 'f'); insert into dc values (null, 2, 'g'); insert into dc values (0, 0, 'h');
insert into dc values (256, 1, 'i'); insert into dc values (-1, 7, 'j');
commit; create desc index dc_12 on dc (f1, f2); create desc index dc_31 on dc (f3, f1); commit;"
cell "... the leading equality reads it" "set plan on; select f1, f2 from dc where f1 = 2 order by f2; select f1, f2 from dc t where t.f1 = 2 and t.f2 <= 5 order by f2; select f2 from dc where f1 = 0; select f2 from dc where f1 = 256; select f2 from dc where f1 = -1; select f2 from dc where f1 = 4;"
cell "... and a text leading segment" "set plan on; select f3, f1 from dc where f3 = 'd'; select f1 from dc where f3 = 'a';"
cell "... three segments" "create desc index dc_123 on dc (f2, f1, f3); commit; set plan on; select f1, f3 from dc where f2 = 1 order by f1;"

rm -f "$fdb" "$edb"
[ $fail = 0 ] && echo "PASS textrange" || echo "FAIL textrange"
exit $fail
