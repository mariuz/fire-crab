#!/bin/bash
# THE EXPLAINED PLAN OF A SORTED READ: `Sort (record length: N, key
# length: M)` over the read, the lengths laid out as the engine's
# Optimizer::generateSort lays them (a NULL flag and the value per key on
# 4-byte boundaries; a flag byte per referenced non-key field, then the
# fields aligned by type, the record number, the transaction and the
# dbkey-valid byte) - WHERE-only columns, SELECT *, every numeric,
# temporal and boolean key type, text and DOUBLE data, FIRST / SKIP over
# the sort. fc answered no explained plan for a sorted read.
#
# Text keys in an internal text type (NONE, OCTETS, ASCII, UTF8 default
# collation) key their stored bytes, each VARYING key adding a length
# slot; under FIRST the fields are refetched (a `Refetch` node, no data
# in the record).
#
# Not here: an expression key or a collated (INTL) text key.
#
#   qa/serve-real-sortexplain.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4626}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
FCPY="${FCPY:-}"
if [ -z "$FCPY" ] || ! "$FCPY" -c "import firebird.driver" 2>/dev/null; then
    echo "SKIP python firebird-driver not available (set FCPY to a venv python)"
    exit 0
fi
mkdir -p "$D"
PY="$D/fc-sortexplain-$PORT.py"
cat > "$PY" <<'PYEOF'
import sys, os
from firebird.driver import connect, create_database
host, tag = sys.argv[1], sys.argv[2]
path = f"{os.environ.get('FC_D', '/tmp/fbhandson')}/sortexplain_{tag}.fdb"
try: os.remove(path)
except OSError: pass
db = f'{host}:{path}'
c = create_database(db, user='SYSDBA', password='masterkey')
c.execute_immediate("create table w (a int, b int, c bigint, d varchar(10), e double precision, f smallint, g date, h timestamp, i numeric(18,2), j char(3), k boolean, l int128, m numeric(4,1))"); c.commit()
c.execute_immediate("create table nn (a int not null, b int not null)"); c.commit()
c.execute_immediate("insert into w (a, b) values (1, 2)"); c.commit(); c.close()
con = connect(db, user='SYSDBA', password='masterkey')
qs = ["select a from w order by a", "select a from w where b > 0 order by a", "select a, b from w order by a",
      "select b from w order by a", "select * from w order by a", "select a from w order by a desc",
      "select a from w order by b, a", "select c from w order by c", "select e from w order by f",
      "select g, h from w order by h", "select i from w order by i", "select k from w order by k",
      "select l from w order by l", "select m, a from w order by m", "select d from w order by a",
      "select j from w order by a", "select a from w order by a nulls last", "select a from nn order by a",
      "select a from w where a > 0 order by a", "select a + 1 from w order by a", "select first 1 a from w order by a", "select a, a from w order by a", "select a from w where d = 'x' order by a", "select skip 1 a, e from w order by f", "select a, l from w where l > 0 order by k, a"]
for q in qs:
    cur = con.cursor()
    try:
        ps = cur.prepare(q); print('Q', q); print(ps.detailed_plan); ps.free()
    except Exception as e:
        print('ERR', q, str(e).replace('\n', ' | '))
con.close()
import sys, os
from firebird.driver import connect, create_database
host, tag = sys.argv[1], sys.argv[2]
path = f"{os.environ.get('FC_D', '/tmp/fbhandson')}/sortexplain_t_{tag}.fdb"
try: os.remove(path)
except OSError: pass
db = f'{host}:{path}'
c = create_database(db, user='SYSDBA', password='masterkey', charset='UTF8')
c.execute_immediate("create table x (a int, s varchar(10) character set none, c char(3) character set none, u varchar(5) character set utf8, o varchar(4) character set octets, w varchar(6) character set win1252, z varchar(5) character set utf8 collate unicode, q char(2) character set ascii)"); c.commit()
c.execute_immediate("insert into x (a, s) values (1, 'p')"); c.commit(); c.close()
con = connect(db, user='SYSDBA', password='masterkey', charset='UTF8')
qs = ["select s from x order by s", "select a from x order by s", "select c from x order by c", "select a, s from x order by c, s",
      "select u from x order by u", "select o, a from x order by o", "select q from x order by q", "select s, u from x order by a",
      "select a from x order by s desc, a", "select first 1 s from x where a > 0 order by s"]
for q in qs:
    cur = con.cursor()
    try:
        ps = cur.prepare(q); print('Q', q); print(ps.detailed_plan); ps.free()
    except Exception as e:
        print('ERR', q, str(e).replace('\n', ' | '))
con.close()
PYEOF

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-sortexplain.log 2>&1 &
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
rm -f "$D"/sortexplain_*.fdb
fail=0
n=0
while IFS= read -r line; do
    n=$((n + 1))
    f=$(sed -n "${n}p" <<<"$F")
    if [ "$line" = "$f" ]; then echo "OK   $line";
    else echo "FAIL ${line%% *}"; echo "     eng [$line]"; echo "     fc  [$f]"; fail=1; fi
done <<<"$E"
[ "$n" -ge 70 ] || { echo "FAIL only $n outcomes from the engine"; fail=1; }
[ "$(wc -l <<<"$F")" = "$n" ] || { echo "FAIL fc printed $(wc -l <<<"$F") outcomes, the engine $n"; fail=1; }

[ $fail = 0 ] && echo "PASS sortexplain" || echo "FAIL sortexplain"
exit $fail
