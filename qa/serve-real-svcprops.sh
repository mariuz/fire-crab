#!/bin/bash
# THE SERVICE MANAGER AS A DRIVER USES IT: backup and restore, the
# shutdown ladder and gfix's header switches, asked through
# `isc_action_svc_*` by the reference python driver - one script, run
# against the engine's server and against fcwire, the two outputs
# compared line by line.
#
# The upstream suite's plugin does all of this (qa/upstream-qa.sh):
# every `restore()` of the driver carries `isc_spb_res_access_mode`,
# which this server's framing table did not know, and shutdown / online
# through the service were not wired at all.
#
# What is compared: that each call succeeds or fails ALIKE (the first
# three lines of an error's text, the file names masked), the rows a
# restored database holds, and what MON$DATABASE says after each switch.
#
# Needs a python with firebird-driver ($FCPY); skips without.
#
#   qa/serve-real-svcprops.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4746}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
FCPY="${FCPY:-}"
LOG="/tmp/fc-serve-svcprops-$PORT.log"
if [ -z "$FCPY" ] || ! "$FCPY" -c "import firebird.driver" 2>/dev/null; then
    echo "SKIP python firebird-driver not available (set FCPY to a venv python)"
    exit 0
fi
mkdir -p "$D"
PY="$D/fc-svcprops-$PORT.py"
cat > "$PY" <<'PYEOF'
import os, sys
from firebird.driver import connect_server, connect, create_database, driver_config, ShutdownMode, ShutdownMethod, OnlineMode, SrvRestoreFlag, DbAccessMode, DbSpaceReservation, DbWriteMode
port, tag = sys.argv[1], sys.argv[2]
D = os.environ.get('FC_D', '/tmp/fbhandson')
s = driver_config.register_server('s'); s.host.value='127.0.0.1'; s.port.value=port; s.user.value='SYSDBA'; s.password.value='masterkey'
path=f'{D}/fc-svcprops-{tag}.fdb'; fbk=f'{D}/fc-svcprops-{tag}.fbk'; rest=f'{D}/fc-svcprops-{tag}-r.fdb'
for p in (path, fbk, rest):
    try: os.remove(p)
    except OSError: pass
d = driver_config.register_database('d'); d.server.value='s'; d.database.value=path
r = driver_config.register_database('r'); r.server.value='s'; r.database.value=rest
def show(label, f):
    # (a service that has just ANSWERED WITH AN ERROR is still "busy" for
    # a moment on the engine; a start that meets that is asked again -
    # on a slower box step 10 reported the wait instead of the shutdown)
    import time
    for _ in range(50):
        try: print(label, f()); return
        except Exception as e:
            if 'Service is currently busy' in str(e): time.sleep(0.2); continue
            print(label, 'ERR', str(e).replace(path,'<db>').replace(rest,'<rest>').replace(fbk,'<fbk>').splitlines()[:3]); return
    print(label, 'ERR service stayed busy')
con = create_database('d'); con.execute_immediate('create table t (id int)'); con.commit()
con.execute_immediate('insert into t values (7)'); con.commit(); con.close()
def q(db, sql):
    with connect(db) as c:
        cur=c.cursor(); cur.execute(sql); return cur.fetchall()
# MON$PAGE_BUFFERS is read only AFTER it was set: where the header says
# 0 the engine reports its configured default and this server the 0
# (recorded in mon_database_rows)
MON='select mon$shutdown_mode, mon$read_only, mon$reserve_space, mon$forced_writes, mon$sweep_interval from mon$database'
MONB='select mon$page_buffers from mon$database'
with connect_server('s') as srv:
    show('1 fresh', lambda: q('d', MON))
    def bk():
        srv.database.backup(database=path, backup=fbk); return len(srv.readlines()) >= 0
    show('2 backup', bk)
    def rs(**kw):
        srv.database.restore(database=rest, backup=fbk, **kw); srv.readlines(); return q('r', 'select id from t')
    show('3 restore', rs)
    show('4 restore over it', rs)
    show('5 restore REPLACE', lambda: rs(flags=SrvRestoreFlag.REPLACE))
    show('6 restore read-only', lambda: rs(flags=SrvRestoreFlag.REPLACE, access_mode=DbAccessMode.READ_ONLY))
    show('6b ...and it IS read-only', lambda: q('r', 'select mon$read_only from mon$database'))
    show('6c ...so a restore over it', lambda: rs(flags=SrvRestoreFlag.REPLACE))
    show('7 shutdown single forced', lambda: srv.database.shutdown(database=path, mode=ShutdownMode.SINGLE, method=ShutdownMethod.FORCED, timeout=0))
    show('8 mode', lambda: q('d', MON))
    show('9 same again', lambda: srv.database.shutdown(database=path, mode=ShutdownMode.SINGLE, method=ShutdownMethod.FORCED, timeout=0))
    show('10 full', lambda: srv.database.shutdown(database=path, mode=ShutdownMode.FULL, method=ShutdownMethod.FORCED, timeout=0))
    show('11 attach in full', lambda: q('d', MON))
    show('12 online', lambda: srv.database.bring_online(database=path))
    show('13 mode', lambda: q('d', MON))
    show('14 online again', lambda: srv.database.bring_online(database=path))
    show('15 multi via attachments', lambda: srv.database.shutdown(database=path, mode=ShutdownMode.MULTI, method=ShutdownMethod.DENY_ATTACHMENTS, timeout=1))
    show('16 online normal', lambda: srv.database.bring_online(database=path, mode=OnlineMode.NORMAL))
    show('17 buffers', lambda: srv.database.set_default_cache_size(database=path, size=333))
    show('18 sweep', lambda: srv.database.set_sweep_interval(database=path, interval=1234))
    show('19 reserve', lambda: srv.database.set_space_reservation(database=path, mode=DbSpaceReservation.USE_FULL))
    show('20 write sync', lambda: srv.database.set_write_mode(database=path, mode=DbWriteMode.SYNC))
    show('21 after', lambda: q('d', MON) + q('d', MONB))
    show('22 read only', lambda: srv.database.set_access_mode(database=path, mode=DbAccessMode.READ_ONLY))
    show('23 after', lambda: q('d', MON))
    show('24 write refused', lambda: q('d', 'insert into t values (8) returning id'))
    show('25 read write', lambda: srv.database.set_access_mode(database=path, mode=DbAccessMode.READ_WRITE))
PYEOF
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null; rm -f "$PY"' EXIT
sleep 0.5
E=$(FC_D="$D" timeout 180 "$FCPY" "$PY" "$REAL" e 2>&1 | sed 's/fc-svcprops-e/fc-svcprops-X/g')
F=$(FC_D="$D" timeout 180 "$FCPY" "$PY" "$PORT" f 2>&1 | sed 's/fc-svcprops-f/fc-svcprops-X/g')
fail=0; ran=0
n=$(printf '%s\n' "$E" | wc -l)
[ "$n" -ge 26 ] || { echo "FAIL the engine side answered $n lines, not the 26+ of the script"; printf '%s\n' "$E" | tail -5; fail=1; }
while IFS= read -r le <&3 && IFS= read -r lf <&4; do
    ran=$((ran + 1))
    if [ "$le" = "$lf" ]; then echo "OK   $(printf '%s' "$le" | cut -c1-150)"
    else echo "DIFF"; echo "     engine: $le"; echo "     fc:     $lf"; fail=1; fi
done 3< <(printf '%s\n' "$E") 4< <(printf '%s\n' "$F")
[ "$(printf '%s\n' "$F" | wc -l)" = "$n" ] || { echo "DIFF fc answered a different number of lines"; fail=1; }
echo "ran $ran checks"
exit $fail
