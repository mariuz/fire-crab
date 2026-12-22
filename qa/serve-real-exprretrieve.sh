#!/bin/bash
# AN EXPRESSION INDEX DRIVES A RETRIEVAL. `CREATE INDEX .. COMPUTED BY
# (UPPER(S))` was maintained by fire-crab on every write, but never read:
# `WHERE UPPER(S) = 'AB'` walked the whole table, where 2182 reads the
# index (PLAN INDEX). Now a conjunct `<expr> <cmp> <constant>` (either way
# round), `<expr> STARTING WITH '<prefix>'` and `<expr> IS NULL` key a band
# of the index whose expression is the same, for SELECT, UPDATE and DELETE,
# ascending and descending.
#
# Each statement runs on both servers over the same rows and indexes; the
# rows AND the PLAN line must be the engine's. A band too narrow would lose
# rows, and the counts and sums catch that; the old binary printed NATURAL
# for every one of these, so the plan lines catch a retrieval that never
# happened. gfix -v -full then checks the fc copy's indexes after the
# UPDATE and DELETE wrote through them.
#
# Not here: a conjunction of two expression indexes (2182 ANDs both into
# one bitmap, `INDEX (IY_N, IY_UP)`; fire-crab reads one - same rows, a
# different plan line), a non-ASCII text constant (not keyed), and a
# boolean expression (`NOT B`: refused at CREATE INDEX).
#
#   qa/serve-real-exprretrieve.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4609}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-exprretrieve.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0
while [ $i -lt 100 ]; do
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

setup() { # the table, 120 rows, the indexes
    echo "create table y(id int, s varchar(12), n int, m numeric(9,2), d date, c computed by (s || '!'));"
    echo "commit;"
    local r s
    for r in $(seq 1 120); do
        case $((r % 5)) in 0) s="'abc'";; 1) s="'Abd'";; 2) s="'b'";; 3) s=null;; 4) s="'ab '";; esac
        echo "insert into y values ($r, $s, $((r % 7)), $((r % 11)) * 1.25, date '2024-01-01' + $((r * 3)));"
    done
    echo "commit;"
    echo "create index iy_up on y computed by (upper(s));"
    echo "create descending index iy_n on y computed by (n * 2);"
    echo "create index iy_m on y computed by (m + 1);"
    echo "create index iy_d on y computed by (extract(month from d));"
    echo "create index iy_c on y computed by (lpad(c, 6, '*'));"
    echo "commit;"
    # BIGINT * INT is INT128: the 128-bit key (IDX_BCD), which neither
    # CREATE INDEX nor the write path took - a table carrying one, made
    # by the engine, refused every INSERT here
    echo "create table z(id int, n bigint);"
    echo "commit;"
    for r in 1 2 3 4 5; do
        case $r in 1) s=5;; 2) s=-7;; 3) s=null;; 4) s=4611686018427387904;; 5) s=9223372036854775807;; esac
        echo "insert into z values ($r, $s);"
    done
    echo "commit;"
    echo "create index iz_2 on z computed by (n * 2);"
    echo "create descending index iz_3 on z computed by (n * 3);"
    echo "commit;"
}

build() { # <dsn> <file>
    rm -f "$2"
    echo "create database '$1:$2' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    setup | "$ISQL" -q -user "$U" -pas "$P" "$1:$2" 2>&1
}

run() { # <dsn> <file> <statements> -> one line
    printf 'set plan on;\n%s\n' "$3" | "$ISQL" -q -user "$U" -pas "$P" "$1:$2" 2>&1 \
        | sed 's/  */ /g' | grep -vE '^ ?$|^=+' | tr '\n' '|'
}

fdb="$D/exprretrieve_f.fdb"; edb="$D/exprretrieve_e.fdb"
be=$(build "127.0.0.1/3050" "$edb"); bf=$(build "127.0.0.1/$PORT" "$fdb")
if [ -n "$be$bf" ]; then
    echo "FAIL the table and its expression indexes"; echo "     eng [$be]"; echo "     fc  [$bf]"
    exit 1
fi

cell() { # <label> <statements>
    local e f
    e=$(run "127.0.0.1/3050" "$edb" "$2"); f=$(run "127.0.0.1/$PORT" "$fdb" "$2")
    if [ "$e" = "$f" ]; then echo "OK   $1 [$f]";
    else echo "FAIL $1"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi
}

q="select count(*), sum(id) from y where"
cell "equality on UPPER(S)"                 "$q upper(s) = 'ABC';"
cell "the constant on the left"             "$q 'AB' = upper(s);"
cell "STARTING WITH a prefix"               "$q upper(s) starting with 'AB';"
cell "STARTING WITH a prefix ending blank"  "$q upper(s) starting with 'AB ';"
cell "NOT STARTING WITH scans"              "$q upper(s) not starting with 'AB';"
cell "a range, both ends"                   "$q upper(s) > 'AB' and upper(s) < 'B';"
cell "IS NULL reads the NULL key"           "$q upper(s) is null;"
cell "descending: >= keys from below"       "$q n * 2 >= 8;"
cell "descending: < keys from above"        "$q n * 2 < 4;"
cell "descending: equality"                 "$q n * 2 = 6;"
cell "descending: the constant on the left" "$q 6 >= n * 2;"
cell "a scaled key, exact"                  "$q m + 1 = 4.75;"
cell "a scaled key, a range"                "$q m + 1 > 7.3;"
cell "an integer against a scaled key"      "$q m + 1 = 6;"
cell "a month key"                          "$q extract(month from d) = 2;"
cell "over a computed column"               "$q lpad(c, 6, '*') = '**abc!';"
cell "an OR scans"                          "$q upper(s) = 'AB' or n = 5;"
cell "a parameter-free conjunct beside it"  "$q upper(s) = 'ABC' and id > 60;"
z="select count(*), sum(id) from z where"
cell "an INT128 key: equality"              "$z n * 2 = 10;"
cell "an INT128 key past BIGINT"            "$z n * 2 = 18446744073709551614;"
cell "an INT128 key, a range"               "$z n * 2 > 0;"
cell "a descending INT128 key"              "$z n * 3 < 0;"
cell "writes keep the INT128 keys"          "insert into z values (6, 21); update z set n = n + 1 where n * 2 = 10; delete from z where n * 3 < 0; commit; $z n * 2 >= 12;"
cell "UPDATE through the index"             "update y set s = 'zzz' where upper(s) = 'ABD'; commit; $q upper(s) = 'ZZZ';"
cell "DELETE through the index"             "delete from y where n * 2 > 10; commit; select count(*), sum(id) from y;"
cell "the indexes after the writes"         "$q n * 2 > 6; $q upper(s) starting with 'Z';"

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full finds every record in every expression index";
else echo "FAIL gfix -v -full over the expression indexes"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS exprretrieve" || echo "FAIL exprretrieve"
exit $fail
