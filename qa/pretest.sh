#!/bin/bash
# THE PRETEST: minutes, before a sweep of half an hour and the upstream
# suite. It stops at the first stage that fails, cheapest first:
#
#   1. the unit tests of the crates that changed, and of the server
#   2. every gate of at most SECS seconds, with the gates that this change
#      touches or names (however slow) and the restore checks
#
#   qa/pretest.sh [-b BASE] [-x SECS] [-n] [NAME...]
#
#     -b BASE  what the change is measured from (default origin/master)
#     -x SECS  the slowest gate taken by time alone (default 5)
#     -n       say what would run, and run nothing
#     NAME...  gates to add
#
# EMBEDDED CELLS ARE NOT IN IT, measured 2026-12-27: `isql` with one query
# is 111 ms embedded, 123 ms through the engine's port and 122 ms through
# ours. What a gate pays for is the SESSION, not the network: a gate gets
# faster by judging many cells in one session.
set -u
cd "$(dirname "$0")/.."
BASE=origin/master SECS=5 DRY= MORE=
while [ $# -gt 0 ]; do
    case "$1" in
        -b) BASE="$2"; shift 2 ;;
        -x) SECS="$2"; shift 2 ;;
        -n) DRY=1; shift ;;
        *) MORE="$MORE $1"; shift ;;
    esac
done
changed=$( { git diff --name-only "$BASE"; git ls-files -o --exclude-standard; } | sort -u)
[ -n "$changed" ] || echo "pretest: nothing differs from $BASE"

# the crates that changed; wire holds the server, which uses them all
crates=$(printf '%s\n' "$changed" | sed -n 's,^crates/\([a-z]*\)/.*,\1,p' | grep -vx 'cxx\|udr\|hybrid' | sort -u)
[ -n "$crates" ] && crates=$(printf '%s\nwire\n' "$crates" | sort -u)
pkgs=$(for c in $crates; do sed -n 's/^name *= *"\(.*\)"/-p \1/p' "crates/$c/Cargo.toml" | head -1; done)

# the gates that changed, and those the change's comments name (`fetchdup`)
words=$(git diff -U0 "$BASE" -- crates | grep '^[-+]' | grep -oE '[a-z][a-z0-9]{3,}' | sort -u)
with="restoreall$MORE"
# (what runs a body, or its compiler: the gates of what a body may hold, slow as
# they are - two bugs of 0.5.83 were found by the sweep alone)
case " $(echo $crates) " in *" exe "*|*" dsql "*) with="$with psqlgram psqlassign psqlfetch semchk" ;; esac
for f in qa/serve-real-*.sh; do
    n=${f#qa/serve-real-}; n=${n%.sh}
    if printf '%s\n' "$changed" | grep -qxF "$f" || printf '%s\n' "$words" | grep -qxF "$n"; then with="$with $n"; fi
done
echo "pretest: unit tests of:" $crates
echo "pretest: gates to ${SECS}s, and: $with"
[ -z "$DRY" ] || exit 0

t0=$(date +%s)
if [ -n "$pkgs" ]; then
    out=$(cargo test --release $pkgs 2>&1) || { printf '%s\n' "$out" | grep -E '^error|FAILED|panicked|^test result' | head -40; echo "pretest: UNIT TESTS FAILED"; exit 1; }
    echo "pretest: $(printf '%s\n' "$out" | awk '/^test result/ {n += $4} END {print n + 0}') unit tests passed, $(($(date +%s) - t0))s"
fi
if [ -z "${FCWIRE:-}" ]; then
    cargo build --release --bin fcwire 2>&1 | grep -E '^error' && exit 1
fi
t1=$(date +%s)
bash qa/sweep.sh -x "$SECS" -w "$with" -o "${PRETEST_LOG:-/tmp/fc-pretest.log}"; rc=$?
echo "pretest: gates $(($(date +%s) - t1))s, all $(($(date +%s) - t0))s, rc=$rc"
exit $rc
