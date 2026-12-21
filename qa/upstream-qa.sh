#!/bin/bash
# THE UPSTREAM SUITE (FirebirdSQL/firebird-qa) AGAINST fcwire - and, with
# `-e`, against the engine, so that what fails on both is told apart
# from what fails here.
#
# Not a gate of the sweep: it is the MEASURE of what is left. It prints,
# per test directory, passed / failed / error / skipped, and writes the
# failing test ids to a file to work from.
#
#   qa/upstream-qa.sh [-e] [-j N] [-t SECS] [-o OUTDIR] [tests/functional/basic ...]
#
#   -e        the engine too (its server on $FC_REAL_PORT, default 3050)
#   -E        the engine ONLY, keeping the fcwire results already in
#             the output directory - the summary then reads both
#   FC_QA_PYTEST_ARGS  more pytest switches (-vv: whole assertion diffs in the logs)
#   -j N      N pytest processes at once, each on a slice of the test
#             FILES and its own fcwire (default 4)
#   -t SECS   per-test timeout (default 30)
#   -o DIR    where the junit files and the summary go
#             (default /tmp/fbhandson/qa/out)
#
# The rig lives OUTSIDE the checkout (/tmp/fbhandson/qa): a copy of the
# suite (the plugin writes beside its tests), a writable employee.fdb,
# a driver config naming both servers. Needs a venv with pytest,
# firebird-qa and pytest-timeout. pytest < 9 if --forked is ever used:
# under 9 every forked test ends `EXITED with status 3` (measured
# 2026-12-15, pytest 9.2.0 + pytest-forked 1.7.5; 8.4.2 runs).
#
set -u
HERE="$(cd "$(dirname "$0")/.." && pwd)"
FCWIRE="${FCWIRE:-$HERE/target/release/fcwire}"
SUITE="${FC_QA_SUITE:-$HERE/../firebird-qa}"
VENV="${FC_QA_VENV:-$HOME/.local/share/fire-crab-qa/pyvenv}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
QA=/tmp/fbhandson/qa
OUT="$QA/out"
JOBS=4; TMO=30; ENGINE=0; FC=1
while getopts "eEj:t:o:" o; do
    case $o in
        e) ENGINE=1 ;;
        E) ENGINE=1; FC=0 ;;
        j) JOBS=$OPTARG ;;
        t) TMO=$OPTARG ;;
        o) OUT=$OPTARG ;;
        *) exit 2 ;;
    esac
done
shift $((OPTIND - 1))
[ $# -eq 0 ] && set -- tests/functional tests/bugs
[ -x "$VENV/bin/pytest" ] || { echo "FAIL no pytest in $VENV"; exit 1; }
[ -d "$SUITE/tests" ] || { echo "FAIL no suite at $SUITE"; exit 1; }

mkdir -p "$QA" "$OUT"
rm -f "$OUT/server-died.txt"
# the suite, copied: the plugin writes beside it, and the checkout is a
# submodule nobody edits
rsync -a --delete --exclude .git "$SUITE/" "$QA/firebird-qa/"
# THE ENGINE'S `qa` DIRECTORY IS ROOT'S TO REMOVE. At start the plugin
# empties and REMOVES <engine home>/examples/empbuild/qa, then makes it
# again; where an administrator made that directory once (the parent is
# root's), the emptying works and the removal is refused - and the
# session dies before a test runs. The rig's conftest lets that one
# refusal pass: the directory is there and empty, which is what the
# plugin wanted of it.
#
# And the sessions here run SIDE BY SIDE, one per test file, which the
# plugin was not written for. Two things of its own tripped over that,
# and both read as failures of whatever was being tested:
#   - every session removed and re-made that `qa` directory as it
#     began, under the sessions already running (and two at once died
#     on each other's rmdir). The rig leaves a directory that is there
#     alone; the runner empties it once, before the first session.
#   - the cache of empty databases was written with a plain copy, and
#     a session reading it meanwhile got half a file ("File size is
#     less than expected" at a test's first attach). Written beside and
#     renamed into place now, and once: the plugin's own bookkeeping
#     never finds what it stored in the same session, so it stored
#     again before every test.
cat > "$QA/firebird-qa/conftest.py" <<'PY'
import os, shutil, tempfile
import firebird.qa.plugin as _p
_remove_dir = _p.remove_dir
def remove_dir(path):
    if path.name == 'qa' and path.is_dir():
        return
    try:
        _remove_dir(path)
    except (PermissionError, FileNotFoundError):
        pass
_p.remove_dir = remove_dir
def store_db(self, src_path, page_size=None, sql_dialect=None, charset=None):
    ods = _p._vars_['ods']
    stem = f"db-{ods[0]}.{ods[1]}-{page_size}-{sql_dialect}-{charset}"
    dst = self.cache / (stem + '.fdb')
    if not dst.exists():
        fd, tmp = tempfile.mkstemp(dir=self.cache, suffix='.tmp')
        os.close(fd)
        shutil.copyfile(src_path, tmp)
        os.chmod(tmp, 0o666)
        os.replace(tmp, dst)
    self.databases[stem] = dst
_p.DbCache.store_db = store_db
# A tool's `-se localhost:service_mgr` (25 tests write the service
# manager so) names no port: it reached the DEFAULT port's server - the
# engine - and the test measured that instead (syspriv
# test_use_gbak_utility's second backup never reached fire-crab). It
# means the server under test, so it is sent there.
def _route(name):
    run = getattr(_p.Action, name)
    def routed(self, *a, switches=None, **kw):
        host = _p._vars_.get('host') or ''
        if switches and host and host != 'localhost':
            switches = [f"{host}:service_mgr" if isinstance(s, str) and s.lower() == 'localhost:service_mgr' else s
                        for s in switches]
        return run(self, *a, switches=switches, **kw)
    setattr(_p.Action, name, routed)
for _n in ('gbak', 'gstat', 'gfix', 'nbackup', 'svcmgr'):
    _route(_n)
PY
EMP="$QA/employee.fdb"
cp /opt/firebird/examples/empbuild/employee.fdb "$EMP" 2>/dev/null || { echo "FAIL no employee.fdb to copy"; exit 1; }
chmod 666 "$EMP"
cat > "$QA/fc-databases.conf" <<CONF
employee = $EMP
employee.fdb = $EMP
CONF

# the test FILES of the paths asked for, dealt into $JOBS slices
cd "$QA/firebird-qa" || exit 1
find "$@" \( -name '*_test.py' -o -name 'test_*.py' \) 2>/dev/null | sort > "$OUT/files.txt"
total=$(wc -l < "$OUT/files.txt")
[ "$total" -gt 0 ] || { echo "FAIL no test files under: $*"; exit 1; }
rm -f "$OUT"/slice.* "$OUT"/engine-*.log "$OUT"/engine-*.dead
find "$OUT" -mindepth 2 -maxdepth 2 -path '*/engine-*' -name '*.xml' -delete
if [ $FC -eq 1 ]; then
    rm -f "$OUT"/fc-*.log "$OUT"/fcwire-*.log "$OUT"/fc-*.dead
    find "$OUT" -mindepth 2 -maxdepth 2 -path '*/fc-*' -name '*.xml' -delete
fi
split -d -n "r/$JOBS" "$OUT/files.txt" "$OUT/slice."

run_side() { # <side: fc|engine>
    local side=$1 pids="" i=0 port srv qadir
    # the plugin's `qa` directory beside the side's employee.fdb, made
    # (or emptied) ONCE here - see the rig's conftest above
    qadir="$QA/qa"; [ "$side" = engine ] && qadir=/opt/firebird/examples/empbuild/qa
    mkdir -p "$qadir" 2>/dev/null; chmod 0777 "$qadir" 2>/dev/null
    find "$qadir" -mindepth 1 -delete 2>/dev/null
    for s in "$OUT"/slice.*; do
        [ -s "$s" ] || continue
        i=$((i + 1))
        (
            conf="$OUT/driver-$side-$i.conf"
            if [ "$side" = fc ]; then
                port=$((4600 + i))
                # the slice's server, startable AGAIN: a test that kills
                # it (two did, by memory: 7 and 14 GB before the kernel
                # stepped in) must cost its own file, not every file
                # behind it in the slice - 426 of them, the first time.
                # Address space is capped so that a runaway dies alone.
                start_srv() {
                    ( ulimit -v $((6 * 1024 * 1024)); FC_DATABASES_CONF="$QA/fc-databases.conf" FC_ISQL="${ISQL:-isql}" \
                        exec "$FCWIRE" serve "127.0.0.1:$port" "$U" "$P" ) >>"$OUT/fcwire-$i.log" 2>&1 &
                    srv=$!
                    sleep 0.5
                }
                : >"$OUT/fcwire-$i.log"
                start_srv
                trap 'kill $srv 2>/dev/null' EXIT
            else
                port=$REAL
            fi
            # THE PORT GOES IN THE HOST. The plugin builds the address
            # it hands the command-line tools (isql, gbak, gfix, gstat,
            # fbsvcmgr) as `<host>:<path>` and never adds the port, so
            # with `port =` set apart every tool went to the DEFAULT
            # port - the engine's - and a test driven through isql
            # passed on the engine whichever server it was meant for.
            # The first measurements made with this runner (2133 of
            # 2894, "73.7%") were of that mixture and mean nothing.
            cat > "$conf" <<CONF
[firebird.driver]
servers = $side

[$side]
host = 127.0.0.1/$port
user = $U
password = $P
CONF
            # ONE pytest PER TEST FILE. One session for a whole slice
            # did not survive: a test that timed out under --forked
            # raised in the PARENT (pytest-timeout's signal lands there)
            # and the session ended INTERNALERROR with four fifths of
            # its files unrun (2026-12-15: 614 of ~3100); the plugin
            # also ends a session at its --max-errors. A file of its own
            # needs no fork: a client crash costs that file only, and a
            # hang is `timeout`'s to end. The junit file is written
            # before the interpreter's teardown, where libfbclient's
            # NULL call happens, so a crash there still leaves a result.
            mkdir -p "$OUT/$side-$i"
            n=0
            while read -r f; do
                n=$((n + 1))
                if [ "$side" = fc ] && ! kill -0 "$srv" 2>/dev/null; then
                    echo "$last" >>"$OUT/server-died.txt"
                    start_srv
                fi
                # WHAT THE SERVER HOLDS as each file begins (kB resident):
                # the two deaths by memory did not reproduce with the
                # named tests run alone (51 MB), so the growth is over
                # the files before them - this is the trail to it
                if [ "$side" = fc ]; then
                    echo "$(awk '/VmRSS/{print $2}' "/proc/$srv/status" 2>/dev/null) $f" >>"$OUT/rss-$i.txt"
                fi
                last=$f
                x="$OUT/$side-$i/$n.xml"
                # IN A SESSION OF ITS OWN, and the whole session is ended
                # when the file is done. A test that times out leaves its
                # children behind - isql clients, and `fbsvcmgr
                # action_trace_start` holding a TRACE SESSION open on the
                # server. Two such sessions left on the engine made every
                # later attach there start extra transactions, and an
                # hour on, a test that compares the engine's sweep with
                # ours failed 6 of its 24 cases for it (2026-12-15).
                setsid timeout -s KILL $((TMO * 3 + 30)) "$VENV/bin/pytest" --server "$side" \
                    --driver-config "$conf" --timeout="$TMO" --timeout-method=signal \
                    -p no:cacheprovider -q ${FC_QA_PYTEST_ARGS:-} --junitxml="$x" "$f" >>"$OUT/$side-$i.log" 2>&1 &
                tpid=$!
                wait $tpid
                rc=$?
                kill -KILL -- "-$tpid" 2>/dev/null
                [ -s "$x" ] || echo "$rc $f" >>"$OUT/$side-$i.dead"
            done <"$s"
        ) &
        pids="$pids $!"
    done
    # shellcheck disable=SC2086
    wait $pids
}

SECONDS=0
[ $FC -eq 1 ] && run_side fc
if [ $ENGINE -eq 1 ]; then
    # the plugin makes a `qa` directory beside the engine's employee.fdb
    # and stops the session when it cannot
    if [ -w /opt/firebird/examples/empbuild/qa ] || [ -w /opt/firebird/examples/empbuild ]; then
        run_side engine
    else
        echo "SKIP the engine side: /opt/firebird/examples/empbuild/qa is not writable (as root: mkdir it, chmod 777)"
        ENGINE=0
    fi
fi

"$VENV/bin/python" - "$OUT" "$ENGINE" <<'PY'
import sys, glob, collections, xml.etree.ElementTree as ET
out, engine = sys.argv[1], sys.argv[2] == "1"
def read(side):
    res = {}
    # a file that left no result at all (killed on time, or the
    # interpreter died before writing one)
    for d in glob.glob(f"{out}/{side}-*.dead"):
        for line in open(d):
            rc, _, path = line.strip().partition(" ")
            res[path[:-3].replace("/", ".") + "::(file)"] = "error"
    for f in glob.glob(f"{out}/{side}-*/*.xml"):
        try:
            root = ET.parse(f).getroot()
        except ET.ParseError:
            continue
        for tc in root.iter("testcase"):
            tid = tc.get("classname", "") + "::" + tc.get("name", "")
            kind = "passed"
            for child in tc:
                if child.tag in ("failure", "error", "skipped"):
                    kind = {"failure": "failed", "error": "error", "skipped": "skipped"}[child.tag]
                    break
            res[tid] = kind
    return res
fc = read("fc")
eng = read("engine") if engine else {}
def group(tid):
    parts = tid.split("::")[0].split(".")
    if len(parts) > 2 and parts[1] == "functional":
        return ".".join(parts[1:3])
    return parts[1] if len(parts) > 1 else tid
tab = collections.defaultdict(collections.Counter)
for tid, kind in fc.items():
    tab[group(tid)][kind] += 1
    if engine and kind in ("failed", "error") and eng.get(tid) == "passed":
        tab[group(tid)]["only_here"] += 1
tot = collections.Counter()
print(f"{'group':34} {'pass':>6} {'fail':>6} {'error':>6} {'skip':>6}" + (f" {'fc-only':>8}" if engine else ""))
for g in sorted(tab):
    c = tab[g]; tot.update(c)
    print(f"{g:34} {c['passed']:6} {c['failed']:6} {c['error']:6} {c['skipped']:6}" + (f" {c['only_here']:8}" if engine else ""))
ran = tot['passed'] + tot['failed'] + tot['error']
print(f"{'TOTAL':34} {tot['passed']:6} {tot['failed']:6} {tot['error']:6} {tot['skipped']:6}" + (f" {tot['only_here']:8}" if engine else ""))
if ran:
    print(f"fire-crab passes {tot['passed']} of {ran} tests that ran ({100.0 * tot['passed'] / ran:.1f}%)")
if engine:
    eran = sum(1 for k in eng.values() if k != "skipped")
    epass = sum(1 for k in eng.values() if k == "passed")
    if eran:
        print(f"the engine passes {epass} of {eran} ({100.0 * epass / eran:.1f}%)")
with open(f"{out}/failing.txt", "w") as f:
    for tid in sorted(t for t, k in fc.items() if k in ("failed", "error")):
        mark = " [engine passes]" if eng.get(tid) == "passed" else ""
        f.write(f"{fc[tid]:7} {tid}{mark}\n")
PY
echo "ran in ${SECONDS}s; failing ids: $OUT/failing.txt; logs: $OUT"
[ -s "$OUT/server-died.txt" ] && { echo "fcwire DIED during (restarted after):"; sed 's/^/    /' "$OUT/server-died.txt"; }
# nothing of a test should outlive it (each ran in its own session,
# ended above): say so if something did
ps -eo pid,etimes,args | grep -c "[/]tmp/pytest-of\|[a]ction_trace_start" | sed 's/^/stray test processes left: /'
