#!/bin/bash
# IN LISTS OF TEXT IN A STORED BODY, beside the engine: the type the items are
# cast to - the common one of the items and the left side, as wide as the widest,
# an item that has it already left alone - for columns, expressions, variables
# and the columns of a derived table. The BLR is compared byte by byte, then the
# rows, then the same condition in a statement of its own.
#
#   qa/serve-real-inlist.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4189}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/inlist-eng.fdb"; FC="$D/inlist-fc.fdb"; LOG="/tmp/fc-serve-inlist-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table u (id int, s varchar(10), c char(3), w varchar(7) character set utf8, k char(2) character set utf8, n int, s5 varchar(5));
commit;
insert into u values (1, 'a', 'abc', 'w', 'k', 5, 'a'); insert into u values (2, 'b  ', 'b', 'x', 'kk', 7, 'b'); insert into u values (3, null, null, null, null, null, null);
commit;
SQL
)
[ -z "$built" ] && [ -f "$ENG" ] || { echo "FAIL building the fixture: $built"; exit 1; }
cp "$ENG" "$FC" && chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 50 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
ask() { printf 'set list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -v '^$'; }
both() { e=$(ask "127.0.0.1/3050:$ENG" "$1"); f=$(ask "127.0.0.1/$PORT:$FC" "$1"); ran=$((ran + 1)); }
n=0
body() { # <label> <select> [and as a statement]
    n=$((n + 1))
    both "set term ^; create procedure p$n returns (a int) as declare v3 char(3); declare vv varchar(4); begin v3 = 'abc'; vv = 'a'; for $2 into :a do suspend; end^ set term ;^ commit;
select hex_encode(cast(rdb\$procedure_blr as varchar(4000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; select * from p$n; ${3:-$2};"
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1 ;;
    *) if [ "$e" = "$f" ]; then echo "OK   $1"; else echo "DIFF $1"; echo "     engine: $(echo "$e" | paste -sd'|' | cut -c1-700)"; echo "     fc:     $(echo "$f" | paste -sd'|' | cut -c1-700)"; fail=1; fi ;; esac
}
while IFS= read -r c; do body "$c" "select id from u where $c"; done <<'Q'
c in ('abc', 'xyz')
c in ('abcd', 'c')
c not in ('abcd', 'c')
c in ('abc', null)
c in (c, 'abc', 'abcde')
s in ('a', 'a text longer than ten')
s in ('a', null)
s in (s5, 'a')
s5 in (s, 'a')
s in (s5, c)
s in (s, 'a')
s || c in ('aabc', 'c')
w in ('w', 'longer than 7')
k in ('k', 'kk', 'kkk')
upper(s) in ('A', 'B')
upper(c) in ('ABC', 'B')
n in ('5', '7')
n in ('5', '77')
n in ('5', 7)
cast(s as varchar(3)) in ('a', 'bbbb')
c in ('abc', 'b') and s not in ('b', 'ccc')
Q
while IFS= read -r c; do body "$c" "select id from u where $c" "select 1 from rdb\$database"; done <<'Q'
:v3 in ('abc', 'c')
:v3 in ('abcd', 'c')
:vv in ('abcd', 'c')
s in (:vv, 'a')
c in (:v3, 'a')
Q
while IFS='|' read -r label q; do body "a derived table's column: $label" "$q"; done <<'Q'
a column|select i from (select id i, s v from u) d where d.v in ('a', 'c')
a CHAR|select i from (select id i, c v from u) d where d.v in ('abc', 'c')
UTF8, NOT IN|select i from (select id i, w v from u) d where d.v not in ('abc', 'c')
an expression|select i from (select id i, s || c v from u) d where d.v in ('aabc', 'c')
an aggregate|select i from (select id i, max(s) v from u group by id) d where d.v in ('a', 'c')
a group's key|select i from (select s v, max(id) i from u group by s) d where d.v in ('a', 'c')
DISTINCT|select i from (select distinct id i, s v from u) d where v in ('a', 'c')
a join inside|select i from (select u.id i, t.s v from u join u t on t.id = u.id) d where d.v in ('a', 'c')
Q
kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
rm -f "$ENG" "$FC"
if [ $fail -eq 0 ]; then echo "PASS inlist ($ran checks)"; else echo "FAIL inlist"; fi
exit $fail
