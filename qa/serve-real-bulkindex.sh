#!/bin/bash
# A CREATE INDEX OVER ROWS ALREADY THERE is built in one pass
# (btw::build_index_bulk, the engine's fast_load): leaves filled in key
# order, each closed with the NEXT node as its END_BUCKET. The room kept
# for that terminator must be the next node's own size, prefixed against
# the page's last key - fire-crab kept the LAST node's size again, and a
# two-column key whose next node shares less of its prefix overflowed the
# page: "bulk-built index page does not fit", a bare 42000 at CREATE INDEX
# (core_0203's random rows, one run in five).
#
# Deterministic rows that overflowed every time: per three rows one X,
# with a Y that shares no prefix with its neighbour's. Each server builds
# the same two compound indexes over the same 30,000 rows; the indexes
# exist, a lookup reads through them, and gfix -v -full (on the fc copy)
# finds every record in every index.
#
#   qa/serve-real-bulkindex.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
GFIX="${GFIX:-gfix}"
PORT="${1:-4608}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
mkdir -p "$D"
fail=0

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-bulkindex.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0
while [ $i -lt 100 ]; do
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

build() { # <dsn> <file> -> what the statements answered, one line
    rm -f "$2"
    echo "create database '$1:$2' user '$U' password '$P' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -user "$U" -pas "$P" "$1:$2" 2>&1 <<'SQL' | sed 's/  */ /g' | grep -vE '^$' | tr '\n' '|'
create table test(x int, y int);
commit;
insert into test(x, y) select n / 3, mod(n * 7919, 1000) * 1000 + mod(n, 7)
  from (select row_number() over () n from rdb$types a, rdb$types b rows 30000);
commit;
create index test_y_x on test(y, x);
create index test_x_y on test(x, y);
commit;
set list on;
select count(*) k from rdb$indices where rdb$relation_name = 'TEST';
set plan on;
select count(*) c from test where x = 4000 and y >= 0;
select count(*) c from test where y = 25007;
SQL
}

fdb="$D/bulkindex_f.fdb"; edb="$D/bulkindex_e.fdb"
e=$(build "127.0.0.1/3050" "$edb"); f=$(build "127.0.0.1/$PORT" "$fdb")
if [ "$e" = "$f" ]; then echo "OK   two compound indexes bulk-built over 30,000 rows answer as 2182's [$f]";
else echo "FAIL two compound indexes bulk-built over 30,000 rows answer as 2182's"; echo "     eng [$e]"; echo "     fc  [$f]"; fail=1; fi

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
v=$("$GFIX" -v -full -user "$U" -pas "$P" "$fdb" 2>&1)
if [ -z "$v" ]; then echo "OK   gfix -v -full finds every record in every bulk-built index";
else echo "FAIL gfix -v -full over the bulk-built indexes"; printf '%s\n' "$v" | head -5 | sed 's/^/     /'; fail=1; fi
rm -f "$fdb" "$edb"

[ $fail = 0 ] && echo "PASS bulkindex" || echo "FAIL bulkindex"
exit $fail
