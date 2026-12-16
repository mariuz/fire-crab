#!/bin/bash
# OLTP-EMUL (FirebirdSQL/oltp-emul), STEP ONE: ITS DATABASE BUILT ON BOTH
# SERVERS. The engine project's own OLTP workload is a schema of tables,
# views, triggers and some three hundred stored procedures, then many
# isql sessions running them. Before a session can run, the schema has to
# build - and that is what this measures: the build scripts, in the order
# 1run_oltp_emul.sh feeds them, through isql into a fresh database on the
# engine and on fcwire. The scripts begin with `set bail on`; that line is
# taken out of the copies run here, so that every statement gets its turn
# and the count is of ALL the statements refused, not of the first.
# (The database is made as the harness makes it: page size 8192, no
# default character set.)
#
# Not a gate of the sweep: like the upstream suite, a measure of what is
# left. Per script it prints the statements each server refused; then the
# objects each database ends up holding; then the refusals here, ranked.
#
#   qa/oltp-emul.sh [-o OUTDIR] [-p PORT] <oltp-emul checkout>
#
# Writes OUTDIR/oltp-emul.json (what the status page reads) and the two
# isql transcripts per script. The workload itself - one session, then N,
# then the score beside the engine's - follows once this is whole.
set -u
OUT=/tmp/fbhandson/oltp-emul; PORT=4795
while getopts "o:p:" o; do case $o in o) OUT=$OPTARG ;; p) PORT=$OPTARG ;; *) exit 2 ;; esac; done
shift $((OPTIND - 1))
SRC="${1:?usage: oltp-emul.sh [-o OUTDIR] [-p PORT] <oltp-emul checkout>}/src"
[ -f "$SRC/oltp30_DDL.sql" ] || { echo "FAIL no oltp30_DDL.sql under $SRC"; exit 1; }
HERE="$(cd "$(dirname "$0")/.." && pwd)"
FCWIRE="${FCWIRE:-$HERE/target/release/fcwire}"
ISQL="${ISQL:-/opt/firebird/bin/isql}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
TMO="${OLTP_TIMEOUT:-900}"
mkdir -p /tmp/fbhandson "$OUT"; chmod 0777 /tmp/fbhandson 2>/dev/null
ENG=/tmp/fbhandson/oltp-emul-eng.fdb; FC=/tmp/fbhandson/oltp-emul-fc.fdb
rm -f "$ENG" "$FC" "$OUT"/*.log "$OUT/oltp-emul.json"
echo "CREATE DATABASE '127.0.0.1/3050:$ENG' USER '$U' PASSWORD '$P' PAGE_SIZE 8192;" | "$ISQL" -q >/dev/null 2>&1
[ -s "$ENG" ] || { echo "FAIL the engine did not create $ENG"; exit 1; }
cp "$ENG" "$FC" && chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$OUT/fcwire.log" 2>&1 &
srv=$!
trap 'kill "$srv" 2>/dev/null; rm -f "$ENG" "$FC"' EXIT
for i in $(seq 1 50); do ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break; sleep 0.1; done

# the build, in 1run_oltp_emul.sh's order (the 3.0+ family of scripts)
SCRIPTS="oltp30_DDL oltp30_sp oltp_common_sp oltp_misc_debug oltp_main_filling"
rm -rf "$OUT/src"; mkdir -p "$OUT/src"
for s in $SCRIPTS; do sed '/^[[:space:]]*set bail on;[[:space:]]*$/Id' "$SRC/$s.sql" >"$OUT/src/$s.sql"; done
run() { # <side> <database> <script>
    ( cd "$OUT/src" && timeout -s KILL "$TMO" "$ISQL" -q -nod -user "$U" -pas "$P" "$2" -i "$3.sql" ) >"$OUT/$1-$3.log" 2>&1
    echo "rc=$?" >>"$OUT/$1-$3.log"
}
for s in $SCRIPTS; do
    run engine "127.0.0.1/3050:$ENG" "$s"
    kill -0 "$srv" 2>/dev/null || { "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >>"$OUT/fcwire.log" 2>&1 & srv=$!; sleep 1; echo "$s" >>"$OUT/server-died.txt"; }
    run fc "127.0.0.1/$PORT:$FC" "$s"
done
cat >"$OUT/objects.sql" <<'Q'
set heading off;
select 'tables', count(*) from rdb$relations where coalesce(rdb$system_flag, 0) = 0 and rdb$view_blr is null;
select 'views', count(*) from rdb$relations where coalesce(rdb$system_flag, 0) = 0 and rdb$view_blr is not null;
select 'procedures', count(*) from rdb$procedures where coalesce(rdb$system_flag, 0) = 0;
select 'functions', count(*) from rdb$functions where coalesce(rdb$system_flag, 0) = 0;
select 'triggers', count(*) from rdb$triggers where coalesce(rdb$system_flag, 0) = 0;
select 'indices', count(*) from rdb$indices where coalesce(rdb$system_flag, 0) = 0;
select 'generators', count(*) from rdb$generators where coalesce(rdb$system_flag, 0) = 0;
select 'exceptions', count(*) from rdb$exceptions where coalesce(rdb$system_flag, 0) = 0;
select 'domains', count(*) from rdb$fields where coalesce(rdb$system_flag, 0) = 0 and rdb$field_name not starting with 'RDB$';
Q
timeout -s KILL 120 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$ENG" -i "$OUT/objects.sql" >"$OUT/engine-objects.log" 2>&1
kill -0 "$srv" 2>/dev/null || { "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >>"$OUT/fcwire.log" 2>&1 & srv=$!; sleep 1; }
timeout -s KILL 120 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$FC" -i "$OUT/objects.sql" >"$OUT/fc-objects.log" 2>&1

python3 - "$OUT" $SCRIPTS <<'PY'
import collections, json, os, re, subprocess, sys, time
out, scripts = sys.argv[1], sys.argv[2:]
def read(p):
    try: return open(os.path.join(out, p), errors="replace").read()
    except OSError: return ""
def failures(t): return len(re.findall(r"^Statement failed, SQLSTATE", t, re.M))
def objects(t):
    d = {}
    for m in re.finditer(r"^(\w+)\s+(\d+)\s*$", t, re.M): d[m.group(1)] = int(m.group(2))
    return d
res = {"when": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "step": "build", "scripts": [], "refusals": []}
why = collections.Counter()
for s in scripts:
    e, f = read(f"engine-{s}.log"), read(f"fc-{s}.log")
    rc = lambda t: (re.findall(r"^rc=(\d+)$", t, re.M) or ["?"])[-1]
    res["scripts"].append({"name": s, "engine_failed": failures(e), "fc_failed": failures(f),
                           "engine_rc": rc(e), "fc_rc": rc(f)})
    for m in re.finditer(r"^Statement failed, SQLSTATE = (\S+)\n((?:(?!Statement failed|After line|At line).*\n){0,3})", f, re.M):
        lines = [l.strip() for l in m.group(2).split("\n") if l.strip()]
        msg = " | ".join(lines[:2])
        msg = re.sub(r'"[^"]*"|\'[^\']*\'', '"…"', msg)
        msg = re.sub(r"\b\d+\b", "N", msg)
        why[(m.group(1), msg[:140])] += 1
res["refusals"] = [{"sqlstate": k[0], "message": k[1], "count": n} for k, n in why.most_common(25)]
res["objects"] = {"engine": objects(read("engine-objects.log")), "fire_crab": objects(read("fc-objects.log"))}
res["server_died"] = read("server-died.txt").split()
sha = os.environ.get("GITHUB_SHA") or subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
res["commit"] = sha
json.dump(res, open(os.path.join(out, "oltp-emul.json"), "w"), indent=1)
print(f"{'script':22} {'engine refused':>15} {'fire-crab refused':>18}")
for s in res["scripts"]:
    print(f"{s['name']:22} {s['engine_failed']:>15} {s['fc_failed']:>18}   rc {s['engine_rc']}/{s['fc_rc']}")
print("\nobjects built          engine  fire-crab")
for k, v in res["objects"]["engine"].items():
    print(f"  {k:18} {v:>8} {res['objects']['fire_crab'].get(k, 0):>10}")
if res["server_died"]: print("\nfcwire died before:", " ".join(res["server_died"]))
print("\nfire-crab's refusals, by kind:")
for r in res["refusals"][:15]: print(f"  {r['count']:>5}  {r['sqlstate']}  {r['message']}")
PY
