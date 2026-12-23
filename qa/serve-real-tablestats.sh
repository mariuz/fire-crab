#!/bin/bash
# THE ATTACHMENT'S RECORD COUNTERS, isc_info_read_seq_count and
# isc_info_read_idx_count (the driver's get_table_access_stats; upstream
# arno/indices upper_lower_bounds_01/02). A record found visible by a
# natural walk counts as sequential, one fetched through an index as
# indexed - for SELECT, UPDATE and DELETE - and a prepare's own reads do
# not count. The per-statement deltas, relation by relation, must be the
# engine's; fc answered an error response for either item.
#
# Not here yet: a join's inner side and FIRST n ... ORDER BY over an
# index read the table naturally on fc's BLR path where the engine
# navigates the index, so their counts differ by design until it does.
#
#   qa/serve-real-tablestats.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4620}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
FCPY="${FCPY:-}"
if [ -z "$FCPY" ] || ! "$FCPY" -c "import firebird.driver" 2>/dev/null; then
    echo "SKIP python firebird-driver not available (set FCPY to a venv python)"
    exit 0
fi
mkdir -p "$D"
PY="$D/fc-tablestats-$PORT.py"
cat > "$PY" <<'PYEOF'
import sys, os
from firebird.driver import connect, create_database
host, tag = sys.argv[1], sys.argv[2]
path = f"{os.environ.get('FC_D', '/tmp/fbhandson')}/tablestats_{tag}.fdb"
try: os.remove(path)
except OSError: pass
db = f'{host}:{path}'
c = create_database(db, user='SYSDBA', password='masterkey')
for s in ["create table t (id int not null, v varchar(10))", "create unique index t_id on t (id)",
          "create table u (id int primary key, tid int)", "create index u_tid on u (tid)"]:
    c.execute_immediate(s); c.commit()
cur = c.cursor()
for i in range(1, 101): cur.execute("insert into t values (?, ?)", (i, 'v%d' % i))
for i in range(1, 21): cur.execute("insert into u values (?, ?)", (i, i * 5))
c.commit(); c.close()
def stats(con):
    out = {}
    for tbl in con.info.get_table_access_stats():
        if tbl.table_id >= 128:
            out[tbl.table_id] = (tbl.sequential or 0, tbl.indexed or 0)
    return out
cases = [
    ("natural count", "select count(*) from t"),
    ("unique lookup", "select v from t where id = 50"),
    ("range", "select count(*) from t where id between 10 and 19"),
    ("range+natural filter", "select count(*) from t where id > 90 and v like 'v9%'"),
    ("arno bounds", "select count(*) from t t1 where t1.id > 1 and t1.id >= 10 and t1.id = 50 and t1.id <= 90 and t1.id < 100"),
    ("u natural", "select count(*) from u where tid + 0 = 25"),
    ("update natural", "update t set v = 'n' where v = 'v11'"),
    ("delete natural", "delete from u where tid + 0 = 100"),
    ("update range", "update t set v = 'r' where id between 20 and 24"),
    ("update by key", "update t set v = 'x' where id = 7"),
    ("delete by key", "delete from t where id = 8"),
    ("insert dup check", "insert into t values (101, 'n')"),
    ("natural where", "select count(*) from t where v = 'v3'"),
    # MIN over a self-join: T1 ORDER T_ID, T2 INDEX - one record each.
    # Not here: a MIN the engine navigates through ANOTHER stream's index
    # (`.. JOIN U ON U.TID = T1.ID`: U ORDER U_TID first) - fc keeps the
    # FROM order, so the answer agrees and the counts do not
    ("join min navigated", "select min(t1.id) from t t1 join t t2 on t2.id = t1.id"),
]
for name, sql in cases:
    con = connect(db, user='SYSDBA', password='masterkey')
    before = stats(con)
    cur = con.cursor()
    try:
        cur.execute(sql)
        try: cur.fetchall()
        except Exception: pass
        con.commit()
        after = stats(con)
        d = {k: (after[k][0] - before.get(k, (0, 0))[0], after[k][1] - before.get(k, (0, 0))[1]) for k in after}
        d = {k: v for k, v in d.items() if v != (0, 0)}
        print(name, sorted(d.items()))
    except Exception as e:
        print(name, 'ERR', str(e).splitlines()[0])
    con.close()
PYEOF

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-tablestats.log 2>&1 &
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
rm -f "$D"/tablestats_*.fdb
fail=0
n=0
while IFS= read -r line; do
    n=$((n + 1))
    f=$(sed -n "${n}p" <<<"$F")
    if [ "$line" = "$f" ]; then echo "OK   $line";
    else echo "FAIL ${line%% *}"; echo "     eng [$line]"; echo "     fc  [$f]"; fail=1; fi
done <<<"$E"
[ "$n" -ge 12 ] || { echo "FAIL only $n outcomes from the engine"; fail=1; }
[ "$(wc -l <<<"$F")" = "$n" ] || { echo "FAIL fc printed $(wc -l <<<"$F") outcomes, the engine $n"; fail=1; }

[ $fail = 0 ] && echo "PASS tablestats" || echo "FAIL tablestats"
exit $fail
