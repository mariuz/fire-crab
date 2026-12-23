#!/bin/bash
# AN INDEX THE ORDER BY NAVIGATES, the engine's way (upstream arno
# optimizer test_opt_sort_by_index_*, core_1550): a non-unique or
# nullable index navigates (its ties come in key-then-record order, the
# engine's walk), a descending one serves DESC, NULLS FIRST / LAST on
# the walk's side change nothing, and a compound index's leading segment
# fixed by equality goes unnamed (`WHERE ID1 = 1 ORDER BY ID2`). The
# legacy plan line, the EXPLAINED plan (`Table .. Access By ID` over
# `Index .. Full Scan` / `Range Scan (partial match: k/n)`, `First N
# Records` / `Skip N Records` over the read) and the rows must be the
# engine's. fc sorted all of these, explained none, and the sort put
# ties in another order.
#
# Not here: a sorted read's and an aggregate's explained plans (their
# record and key lengths are not computed), and `WHERE ID1 = 2 AND
# ID2 = 5 ORDER BY ID1`, which the engine navigates and opt's
# navigate-vs-sort arithmetic sorts.
#
#   qa/serve-real-navexplain.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4624}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
FCPY="${FCPY:-}"
if [ -z "$FCPY" ] || ! "$FCPY" -c "import firebird.driver" 2>/dev/null; then
    echo "SKIP python firebird-driver not available (set FCPY to a venv python)"
    exit 0
fi
mkdir -p "$D"
PY="$D/fc-navexplain-$PORT.py"
cat > "$PY" <<'PYEOF'
import sys, os
from firebird.driver import connect, create_database
host, tag = sys.argv[1], sys.argv[2]
path = f"{os.environ.get('FC_D', '/tmp/fbhandson')}/navexplain_{tag}.fdb"
try: os.remove(path)
except OSError: pass
db = f'{host}:{path}'
c = create_database(db, user='SYSDBA', password='masterkey')
for s in ["create table t (id int not null, v int)", "create asc index t_id on t (id)",
          "create table u (id int, v int)", "create index u_id on u (id)", "create descending index u_id_d on u (v)",
          "create table c (id1 int, id2 int)", "create index c_12 on c (id1, id2)"]:
    c.execute_immediate(s); c.commit()
cur = c.cursor()
for i in range(1, 31): cur.execute("insert into t values (?, ?)", (i % 7, i))
for i in range(1, 21): cur.execute("insert into u values (?, ?)", (None if i % 5 == 0 else i % 4, None if i % 6 == 0 else i))
for i in range(1, 21): cur.execute("insert into c values (?, ?)", (i % 3, 20 - i))
c.commit(); c.close()
con = connect(db, user='SYSDBA', password='masterkey')
qs = [
 "select id, v from t order by id",
 "select id, v from t t1 order by t1.id asc",
 "select id from t where id between 2 and 4 order by id",
 "select first 3 id, v from t order by id",
 "select id, v from u order by id",
 "select id, v from u order by id nulls first",
 "select v from u order by v desc",
 "select v from u order by v desc nulls last",
 "select id1, id2 from c where id1 = 1 order by id1, id2",
 "select id1, id2 from c where id1 = 1 order by id2",
 "select id1, id2 from c order by id1, id2",
 "select first 2 skip 1 id, v from t order by id",
 "select skip 25 id, v from t order by id",
 "select first 2 id, v from t where v > 3",
 "select id from t where id = 3",
 "select v from u where v < 5 order by v desc",
]
for q in qs:
    cur = con.cursor()
    try:
        ps = cur.prepare(q)
        print('Q', q); print(ps.plan); print(ps.detailed_plan)
        rs = cur.execute(ps); print([tuple(r) for r in rs]); rs.close(); ps.free()
    except Exception as e:
        print('ERR', str(e).replace('\n', ' | '))
con.close()
PYEOF

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-navexplain.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$PY"' EXIT
i=0
while [ $i -lt 100 ]; do
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

E=$(FC_D="$D" timeout 120 "$FCPY" "$PY" "127.0.0.1/$REAL" e 2>&1)
F=$(FC_D="$D" timeout 120 "$FCPY" "$PY" "127.0.0.1/$PORT" f 2>&1)
rm -f "$D"/navexplain_*.fdb
fail=0
n=0
while IFS= read -r line; do
    n=$((n + 1))
    f=$(sed -n "${n}p" <<<"$F")
    if [ "$line" = "$f" ]; then echo "OK   $line";
    else echo "FAIL ${line%% *}"; echo "     eng [$line]"; echo "     fc  [$f]"; fail=1; fi
done <<<"$E"
[ "$n" -ge 40 ] || { echo "FAIL only $n outcomes from the engine"; fail=1; }
[ "$(wc -l <<<"$F")" = "$n" ] || { echo "FAIL fc printed $(wc -l <<<"$F") outcomes, the engine $n"; fail=1; }

[ $fail = 0 ] && echo "PASS navexplain" || echo "FAIL navexplain"
exit $fail
