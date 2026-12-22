#!/bin/bash
# CREATE INDEX OVER A TABLE ANOTHER TRANSACTION HAS WRITTEN (the regular
# half of upstream core_4754, whose GTT half the engine itself fails).
# The engine's StoreIndexNode::create protects the relation - PROTECTED
# READ under the statement's wait settings - and a transaction that wrote
# the table and has not ended holds it in SHARED WRITE, so the index is
# refused: "lock conflict on no wait transaction" (NO WAIT) or "lock
# time-out on wait transaction" (WAIT n), then "object TABLE .. is in
# use". From another attachment and from another transaction of the same
# one alike; a GTT is not protected; the writer itself, a mere reader and
# a writer that has committed do not block; the protection is gone after
# the statement (a writer after CREATE INDEX, before its COMMIT, goes
# on). fc created the index every time. Each server runs the same script;
# the printed outcomes must be the engine's.
#
# Needs a python with firebird-driver ($FCPY); skips without.
#
#   qa/serve-real-idxprotect.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4617}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
FCPY="${FCPY:-}"
if [ -z "$FCPY" ] || ! "$FCPY" -c "import firebird.driver" 2>/dev/null; then
    echo "SKIP python firebird-driver not available (set FCPY to a venv python)"
    exit 0
fi
mkdir -p "$D"
PY="$D/fc-idxprotect-$PORT.py"
cat > "$PY" <<'PYEOF'
import sys, os
from firebird.driver import connect, create_database, tpb, Isolation, TraAccessMode
host, tag = sys.argv[1], sys.argv[2]
side = tag
D = os.environ.get('FC_D', '/tmp/fbhandson')
for kind in ['table','gtt_preserve','gtt_delete','table_other_att']:
    path=f'{D}/idxprotect_{tag}_{kind}.fdb'
    import os
    try: os.remove(path)
    except: pass
    db=f'{host}:{path}'
    c=create_database(db,user='SYSDBA',password='masterkey'); 
    ddl={'table':'create table t(x int, y int)','table_other_att':'create table t(x int, y int)','gtt_preserve':'create global temporary table t(x int,y int) on commit preserve rows','gtt_delete':'create global temporary table t(x int,y int) on commit delete rows'}[kind]
    c.execute_immediate(ddl); c.commit(); c.close()
    p=tpb(isolation=Isolation.READ_COMMITTED_RECORD_VERSION, access_mode=TraAccessMode.WRITE, lock_timeout=0)
    con=connect(db,user='SYSDBA',password='masterkey')
    con2=connect(db,user='SYSDBA',password='masterkey') if kind=='table_other_att' else con
    a=con.transaction_manager(p); b=con2.transaction_manager(p)
    try:
        a.cursor().execute('insert into t select 1,2 from rdb$types')
        b.cursor().execute('create index t_x_y on t (x,y)')
        b.commit(); print(kind,'no error')
    except Exception as e:
        print(kind,'ERR',str(e).replace('\n',' | '),getattr(e,'gds_codes',None))
    try: a.commit()
    except Exception as e: print(kind,'commit a ERR',e)
    try:
        b.rollback()
    except: pass
    con.close()
    if con2 is not con: con2.close()

def fresh(tag):
    path=f'{D}/idxprotect_{side}_{tag}.fdb'
    try: os.remove(path)
    except: pass
    db=f'{host}:{path}'
    c=create_database(db,user='SYSDBA',password='masterkey'); c.execute_immediate('create table t(x int, y int)'); c.commit(); c.close()
    return db
def tp(lt): return tpb(isolation=Isolation.READ_COMMITTED_RECORD_VERSION, access_mode=TraAccessMode.WRITE, lock_timeout=lt)
def case(tag, fn):
    db=fresh(tag); con=connect(db,user='SYSDBA',password='masterkey'); con2=connect(db,user='SYSDBA',password='masterkey')
    try: print(tag, fn(con,con2))
    except Exception as e: print(tag,'ERR',str(e).replace('\n',' | '),getattr(e,'gds_codes',None))
    for c in (con,con2):
        try: c.rollback()
        except: pass
        c.close()
def wait1(con,con2):
    a=con.transaction_manager(tp(0)); b=con2.transaction_manager(tp(1))
    a.cursor().execute('insert into t values (1,2)')
    try: b.cursor().execute('create index i on t (x)'); b.commit(); return 'created'
    finally: a.rollback()
def selfwrite(con,con2):
    a=con.transaction_manager(tp(0)); a.cursor().execute('insert into t values (1,2)'); a.cursor().execute('create index i on t (x)'); a.commit(); return 'created'
def reader(con,con2):
    a=con.transaction_manager(tp(0)); c=a.cursor(); c.execute('select count(*) from t'); c.fetchall()
    b=con2.transaction_manager(tp(0)); b.cursor().execute('create index i on t (x)'); b.commit(); a.commit(); return 'created'
def committed(con,con2):
    a=con.transaction_manager(tp(0)); a.cursor().execute('insert into t values (1,2)'); a.commit()
    b=con2.transaction_manager(tp(0)); b.cursor().execute('create index i on t (x)'); b.commit(); return 'created'
def thenwrite(con,con2):
    b=con2.transaction_manager(tp(0)); b.cursor().execute('create index i on t (x)')
    a=con.transaction_manager(tp(0))
    try: a.cursor().execute('insert into t values (1,2)'); r='insert ok'
    except Exception as e: r='insert ERR '+str(e).replace('\n',' | ')
    b.commit(); return r
for n,f in [('wait1',wait1),('selfwrite',selfwrite),('reader',reader),('committed',committed),('thenwrite',thenwrite)]: case(n,f)
PYEOF

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-idxprotect.log 2>&1 &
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
rm -f "$D"/idxprotect_*.fdb
fail=0
n=0
while IFS= read -r line; do
    n=$((n + 1))
    f=$(sed -n "${n}p" <<<"$F")
    if [ "$line" = "$f" ]; then echo "OK   $line";
    else echo "FAIL ${line%% *}"; echo "     eng [$line]"; echo "     fc  [$f]"; fail=1; fi
done <<<"$E"
[ "$n" -ge 9 ] || { echo "FAIL only $n outcomes from the engine"; fail=1; }
[ "$(wc -l <<<"$F")" = "$n" ] || { echo "FAIL fc printed $(wc -l <<<"$F") outcomes, the engine $n"; fail=1; }

[ $fail = 0 ] && echo "PASS idxprotect" || echo "FAIL idxprotect"
exit $fail
