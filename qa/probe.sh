#!/bin/bash
# ONE DIFFERENTIAL PROBE: the same script against the engine and against
# fire-crab, each over its own copy of a fresh database.
#
#   qa/probe.sh <tag> <port> <setup.sql> <query.sql>
#
#     tag        names the scratch files, so probes can run side by side
#     port       where this probe's own fcwire listens
#     setup.sql  run ONCE, on the engine, to build the fixture (DDL + rows;
#                an empty file is fine); the file is then COPIED for
#                fire-crab, so both sides read the same bytes
#     query.sql  run on both; the two outputs are compared
#
# Environment: PROBE_CH (isql -ch, default none), PROBE_DBCS (the
# database's DEFAULT CHARACTER SET, default NONE), FCWIRE, ISQL,
# PROBE_KEEP=1 keeps the two databases for a follow-up.
#
# Prints `SAME` and the shared output, or `DIFF` and both outputs. Exit
# 0 on SAME, 1 on DIFF, 2 when the probe itself could not run. A fresh
# database per probe is the point: a shared one drifts under the probes
# before it, and a control that agrees by ERRORING on both sides (a
# missing table, a typo) proves nothing - read the output, not just the
# verdict.
set -u
[ $# -eq 4 ] || { sed -n '2,20p' "$0"; exit 2; }
TAG="$1"; PORT="$2"; SETUP="$3"; QUERY="$4"
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-/opt/firebird/bin/isql}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson/probe
mkdir -p /tmp/fbhandson "$D" 2>/dev/null; chmod 0777 /tmp/fbhandson "$D" 2>/dev/null
ENG="$D/$TAG-eng.fdb"; FC="$D/$TAG-fc.fdb"
rm -f "$ENG" "$FC"
CH=(); [ -n "${PROBE_CH:-}" ] && CH=(-ch "$PROBE_CH")

{ echo "CREATE DATABASE '127.0.0.1/3050:$ENG' USER '$U' PASSWORD '$P' PAGE_SIZE 8192 DEFAULT CHARACTER SET ${PROBE_DBCS:-NONE};"
  cat "$SETUP"; echo; echo "COMMIT;"
} | timeout -s KILL 60 "$ISQL" -q "${CH[@]}" -user "$U" -pas "$P" >"$D/$TAG-setup.log" 2>&1
[ -s "$ENG" ] || { echo "PROBE FAILED: the engine did not create $ENG"; cat "$D/$TAG-setup.log"; exit 2; }
if [ -s "$D/$TAG-setup.log" ]; then echo "--- setup said (engine):"; sed 's/^/    /' "$D/$TAG-setup.log"; fi
cp "$ENG" "$FC" && chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$D/$TAG-serve.log" 2>&1 &
srv=$!
cleanup() { kill "$srv" 2>/dev/null; [ -n "${PROBE_KEEP:-}" ] || rm -f "$ENG" "$FC"; }
trap cleanup EXIT
i=0; while [ $i -lt 30 ]; do
    kill -0 "$srv" 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 "$srv" 2>/dev/null || { echo "PROBE FAILED: fcwire is not running - port $PORT in use?"; exit 2; }

run() { timeout -s KILL 60 "$ISQL" -q "${CH[@]}" -user "$U" -pas "$P" "$1" <"$QUERY" 2>&1 | tr -d '\r' | sed 's/[[:space:]]*$//'; }
a=$(run "127.0.0.1/3050:$ENG"); b=$(run "127.0.0.1/$PORT:$FC")
if [ "$a" = "$b" ]; then
    echo "SAME"; printf '%s\n' "$a" | sed 's/^/    /'; exit 0
fi
echo "DIFF"
echo "--- engine:"; printf '%s\n' "$a" | sed 's/^/    /'
echo "--- fire-crab:"; printf '%s\n' "$b" | sed 's/^/    /'
exit 1
