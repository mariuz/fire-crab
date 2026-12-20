#!/bin/bash
# THE CRASH HARNESS, IN THE SWEEP.
#
# qa/cch-crash-harness.sh cuts a commit after every page it writes and has
# the engine's gfix and isql read what is left. It was run by hand only, and
# for an unknown time it had stopped at its first workload before cutting
# anything ("workload too small") with nobody told. Here the sweep runs it.
#
#   qa/serve-real-crashorder.sh
#
# Takes no port: it starts no server. Needs the engine's tools and fccch.

set -u
cd "$(dirname "$0")/.." || exit 1
FCCCH="${FCCCH:-$PWD/target/release/fccch}"
[ -x "$FCCCH" ] || { echo "FAIL fccch is not built: $FCCCH"; exit 1; }
export FCCCH
out=$(bash qa/cch-crash-harness.sh 2>&1); rc=$?
echo "$out"
# four workloads, each with its careful order and its teeth
n=$(grep -c '^OK ' <<<"$out")
[ "$n" -eq 8 ] || { echo "FAIL $n of 8 checks ran to their end"; exit 1; }
exit $rc
