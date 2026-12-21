#!/bin/bash
# THE TRACE SERVICE, driven by the engine's own fbtracemgr against both
# servers (jrd/trace/TraceService.cpp, utilities/ntrace/TracePluginImpl.cpp):
#
#   - the service's replies: `Trace session ID N started`, the -LIST entry
#     (name, user, date, flags, plugins), paused / resumed / stopped, and
#     `Trace session ID N not found` for an id nobody holds;
#   - the session's log, read as fbtracemgr reads it (isc_info_svc_to_eof
#     with a one-second timeout, until the stop ends it): TRACE_INIT /
#     FINI, ATTACH / DETACH, START / COMMIT / ROLLBACK_TRANSACTION,
#     EXECUTE_STATEMENT_START / FINISH with `Statement N:` for a statement
#     that has a request (none for DDL, SET TRANSACTION, COMMIT) and its
#     records fetched, and ERROR AT JStatement::prepare with the engine's
#     message texts; PREPARE_STATEMENT (FAILED ...), FREE_STATEMENT and
#     CLOSE_CURSOR, an EXECUTE IMMEDIATE a prepare and a free of its own;
#     a statement's parameters, every type, NULL and a cut string (with a
#     python driver: isql sends none); with print_plan, a statement's plan
#     under its text in every record of it.
#
# Normalised before the compare: the timestamp and the `(pid:plugin)` of a
# record's header, ATT_n, TRA_n, statement ids, the client's port and pid,
# the session id and date, the database file's name, and the counters
# after a record's milliseconds (this server times a statement but keeps
# no page counters for it). Dropped: the engine's own READ ONLY READ
# COMMITTED transaction (`INIT_n`, REC_VERSION) that ends at the detach -
# the metadata transaction of its attachment, which this server has no
# counterpart of.
#
#   qa/serve-real-trace.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; FBTRACEMGR="${FBTRACEMGR:-fbtracemgr}"
PORT="${1:-4232}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"; T="$D/trace-$PORT"
# (no `-` in a database name: SIMILAR TO refuses one outside brackets)
command -v "$FBTRACEMGR" >/dev/null 2>&1 || { echo "SKIP fbtracemgr not found"; exit 0; }
mkdir -p "$D"
ENG="$D/traceeng$PORT.fdb"; FC="$D/tracefc$PORT.fdb"
rm -f "$ENG" "$FC" "$T".*
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$T.serve" 2>&1 & srv=$!
# KEEP=1 leaves the logs ($T.eng.log, $T.fc.log, ...) to look at
trap 'kill $srv 2>/dev/null; [ -n "${KEEP:-}" ] || rm -f "$ENG" "$FC" "$T".*' EXIT
for db in "$ENG" "$FC"; do
    echo "CREATE DATABASE '127.0.0.1/$REAL:$db' USER '$U' PASSWORD '$P';" | "$ISQL" -q >/dev/null 2>&1
    chmod 666 "$db" 2>/dev/null
done
[ -s "$ENG" ] && [ -s "$FC" ] || { echo "FAIL fixture not created"; exit 1; }
i=0; while [ $i -lt 50 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

# the work the sessions watch: DDL, a transaction ended by a COMMIT
# statement, a write, a cursor, a prepare error
WORK='create table t1(id int);
commit;
insert into t1 values (1);
insert into t1 values (2);
select id as c from t1 order by id;
select count(*) from t1 where id > 1;
select * from nosuch;
commit;
'

# THE PARAMETERS a statement ran with (`param<i> = <type>, "<value>"`)
# need a client that sends them, which isql does not: a python driver
# run after isql, when $FCPY has one (env.sh sets it; CI may not).
FCPY="${FCPY:-}"
if [ -n "$FCPY" ] && "$FCPY" -c "import firebird.driver" 2>/dev/null; then PYOK=1; else PYOK=0; fi
cat >"$T.py" <<'PYEOF'
import sys, datetime, decimal
from firebird.driver import connect
with connect(sys.argv[1], user=sys.argv[2], password=sys.argv[3], charset='UTF8') as c:
    cur = c.cursor()
    cur.execute('create table tp (a smallint, b int, c bigint, d numeric(9,2), e numeric(18,4), f varchar(10), '
                'g char(5), h double precision, i float, j date, k time, l timestamp, m boolean, n decfloat(16), '
                'o decfloat(34), p int128, q numeric(30,3), r varchar(200), s blob sub_type text)')
    c.commit()
    cur.execute('insert into tp values (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)',
                (7, -42, 9000000000, decimal.Decimal('12.34'), decimal.Decimal('-0.0005'), 'h\u00e9llo', 'ab',
                 1.5, 0.25, datetime.date(2026, 12, 21), datetime.time(13, 45, 6, 123400),
                 datetime.datetime(2026, 12, 21, 1, 2, 3, 400), True, decimal.Decimal('1.5'),
                 decimal.Decimal('-2.25E+10'), 170141183460469231731687303715884105727,
                 decimal.Decimal('-1.005'), 'x' * 100, 'blobtext'))
    cur.execute('insert into tp (a, b, f) values (?, ?, ?)', (None, None, None))
    cur.execute('select f from tp where a = ?', (7,))
    cur.fetchall()
    cur.execute('update tp set b = ? where a = ?', (5, 7))
    cur.execute('update tp set b = ? where a = ?', (6, 8))
    c.commit()
PYEOF

one() { # <side> <port> <db>
    local side=$1 port=$2 db=$3 out="$T.$1" svc id i
    svc="-se 127.0.0.1/$port:service_mgr -user $U -pas $P"
    printf 'database = %%[\\\\/]%s\n{\nenabled = true\nlog_initfini = true\nlog_connections = true\nlog_transactions = true\nlog_statement_start = true\nlog_statement_finish = true\nlog_statement_prepare = true\nlog_statement_free = true\nlog_errors = true\nprint_plan = true\ntime_threshold = 0\n}\n' \
        "$(basename "$db")" >"$out.conf"
    timeout -s KILL 60 "$FBTRACEMGR" $svc -start -name gate -config "$out.conf" >"$out.log" 2>&1 & local rd=$!
    id=""; i=0
    while [ -z "$id" ] && [ $i -lt 100 ]; do
        id=$(sed -n 's/^Trace session ID \([0-9]*\) started.*/\1/p' "$out.log"); i=$((i + 1)); sleep 0.1
    done
    [ -n "$id" ] || { echo "FAIL $side: no session started"; cat "$out.log"; return; }
    printf '%s' "$WORK" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$port:$db" >/dev/null 2>&1
    local fini=1
    if [ $PYOK = 1 ]; then
        timeout -s KILL 60 "$FCPY" "$T.py" "127.0.0.1/$port:$db" "$U" "$P" >"$out.py" 2>&1; fini=2
    fi
    # the whole log READ before the stop: the engine drops what its reader
    # has not fetched when a session stops (measured under the sweep's
    # load: its log cut after 54 lines). The detach's TRACE_FINI is the last
    # record (one per attachment), and fbtracemgr writes what it reads
    # every second.
    i=0; while [ "$(grep -c 'TRACE_FINI' "$out.log")" -lt $fini ] && [ $i -lt 300 ]; do i=$((i + 1)); sleep 0.1; done
    "$FBTRACEMGR" $svc -list >"$out.list" 2>&1
    "$FBTRACEMGR" $svc -suspend -id "$id" >"$out.ctl" 2>&1
    "$FBTRACEMGR" $svc -resume -id "$id" >>"$out.ctl" 2>&1
    "$FBTRACEMGR" $svc -stop -id 99999 >>"$out.ctl" 2>&1
    "$FBTRACEMGR" $svc -stop -id "$id" >>"$out.ctl" 2>&1
    wait $rd
}
one eng "$REAL" "$ENG" & e=$!
one fc "$PORT" "$FC"
wait $e

norm() {
    sed -E 's/^[0-9T:.-]+ \([0-9]+:0x[0-9a-f]+\) /TS /; s/\(ATT_[0-9]+/(ATT_n/; s/TCPv[46]:[0-9a-f.:]+\/[0-9]+/ADDR/;
        s/isql:[0-9]+/isql:PID/; s/^(\t)[^ ]*python[0-9.]*:[0-9]+/\1PY:PID/; s/TRA_[0-9]+/TRA_n/; s/INIT_[0-9]+/INIT_n/; s/^Statement [0-9]+:/Statement N:/;
        s/^( +[0-9]+) ms.*/ MS/; s/trace(eng|fc)[0-9]+\.fdb/DB/; s/SESSION_[0-9]+/SESSION_N/;
        s/ID:? [0-9]+/ID N/; s/^(  date: +).*/\1D/' "$1" |
    # the engine's own read-only READ COMMITTED transaction of an
    # attachment: no client begins it (the python driver's begins are
    # the same on both servers, traced), and this server has none
    awk 'BEGIN { RS = ""; ORS = "\n\n" } !/_TRANSACTION\n.*\n.*\n\t\t\(TRA_n, (INIT_n, )?READ_COMMITTED \| REC_VERSION \| WAIT \| READ_ONLY\)/'
}
fail=0; ran=0
cell() { # <label> <file suffix>
    ran=$((ran + 1))
    if diff <(norm "$T.eng$2") <(norm "$T.fc$2") >"$T.diff" 2>&1; then
        echo "OK   $1 ($(norm "$T.fc$2" | grep -c .) lines)"
    else
        echo "DIFF $1"; sed 's/^/     /' "$T.diff" | head -20; fail=1
    fi
}
cell "the session's log" .log
cell "the -LIST entry" .list
cell "paused, resumed, an unknown id, stopped" .ctl
ran=$((ran + 1))
if grep -q 'EXECUTE_STATEMENT_FINISH' "$T.fc.log" && grep -q 'ERROR AT JStatement::prepare' "$T.fc.log" \
    && grep -q '^2 records fetched' "$T.fc.log"; then
    echo "OK   teeth: the log holds the finish, its rows and the error"
else
    echo "FAIL teeth: the fc log lacks the statement records"; fail=1
fi
ran=$((ran + 1))
if [ $PYOK = 0 ]; then
    echo "OK   parameters: skipped, no python firebird-driver (set FCPY)"
elif grep -q '^param18 = blob, ' "$T.fc.log" && grep -q '^param2 = char(4), "<NULL>"' "$T.fc.log" \
    && ! grep -qv '^$' "$T.fc.py"; then
    echo "OK   teeth: the parameters are in the log, the python run clean"
else
    echo "FAIL teeth: the fc log lacks the parameters"; sed 's/^/     /' "$T.fc.py" | head -5; fail=1
fi
ran=$((ran + 1))
if grep -aq 'panicked at' "$T.serve"; then echo "FAIL the server PANICKED"; fail=1
else echo "OK   no panic"; fi
echo "ran $ran checks"
[ $fail -eq 0 ] && echo "PASS trace" || echo "FAIL trace"
exit $fail
