#!/bin/bash
# THE PROOFS: every `#[kani::proof]` in the workspace, run by the Kani
# model checker (docs/formal-verification.md). A gate compares answers on
# the inputs somebody thought of; a proof covers every input within its
# bound, and its failure is a counterexample.
#
# Not a gate of the sweep: it needs no server and no engine, and it needs
# Kani:   cargo install --locked kani-verifier@0.68.0 && cargo kani setup
#
#   qa/verify.sh [harness ...]      all of them, or those whose name contains
#
# FC_VERIFY_JOBS (default 2) proofs run at once, each solver held to
# FC_VERIFY_MEM kB (default 4.5 GB) and FC_VERIFY_SECS seconds (default
# 300). A proof that needs more is to be made cheaper, not given more:
# see "Writing one" in the document.
set -u
cd "$(dirname "$0")/.." || exit 1
cargo kani --version >/dev/null 2>&1 || { echo "cargo kani is not installed (see the head of this file)" >&2; exit 2; }
CRATES="fire-crab-lck fire-crab-ods"
pick=(); for h in "$@"; do pick+=(--harness "$h"); done
want=$(grep -rh '#\[kani::proof\]' crates/*/src | wc -l)
log=$(mktemp); trap 'rm -f "$log"' EXIT
ulimit -v "${FC_VERIFY_MEM:-4718592}"
fail=0; proved=0
for c in $CRATES; do
    cargo kani -p "$c" -j "${FC_VERIFY_JOBS:-2}" --harness-timeout "${FC_VERIFY_SECS:-300}s" -Z unstable-options --output-format terse ${pick[@]+"${pick[@]}"} > "$log" 2>&1; rc=$?
    grep -E 'Checking harness|^VERIFICATION:|^Verification Time|^Failed Checks|^ *File:|^error[:\[]|^CBMC failed|^CBMC timed out|^Verification failed for' "$log"
    proved=$((proved + $(grep -c '^VERIFICATION:- SUCCESSFUL' "$log")))
    # a name that matches nothing in this crate is no failure of it
    if [ $rc != 0 ] && ! { [ $# -gt 0 ] && grep -q 'Failed to match the following harness' "$log"; }; then
        echo "$c: rc $rc"; tail -15 "$log"; fail=1
    fi
done
if [ $# -gt 0 ]; then
    echo "$proved proofs hold of those named"; [ "$proved" -gt 0 ] || fail=1
else
    echo "$proved of $want proofs hold"
fi
# a run of everything that proved fewer than there are has lost some
[ $# -gt 0 ] || [ "$proved" = "$want" ] || fail=1
[ $fail = 0 ] && echo "verify: PASS" || echo "verify: FAIL"
exit $fail
