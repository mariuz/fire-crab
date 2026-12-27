#!/bin/bash
# RUN THE WHOLE serve-real SUITE, several gates at a time.
#
# A gate is mostly WAITING - on its own fcwire, on the engine at 3050,
# on fsync - so the suite is latency-bound long before it is CPU-bound,
# and running a few at once shortens the wall clock well past the core
# count. What makes that safe is that every gate already takes its PORT
# as `$1` and builds its own scratch databases; this runner hands each
# one a private port so no two ever meet.
#
#   qa/sweep.sh [-j N] [-o LOG] [PATTERN...]
#
#     -j N        gates at a time (default: one per core, at least 4)
#     -o LOG      where the combined log goes (default /tmp/fc-sweep.log)
#     -x SECS     THE QUICK TIER: leave out every gate whose last full
#                 sweep took longer than SECS. The check between two
#                 full sweeps when changes are batched. By sweep 71's
#                 timings (2026-12-15, 552 gates, 9552 s of gate time):
#                 `-x 30` keeps 496 gates and 4403 s, `-x 20` keeps 461
#                 and 3524 s. It is NOT a sweep: it never rewrites the
#                 timings and says so in its summary line.
#     -w "NAMES"  with -x: these gates too, however slow
#     PATTERN...  run only gates whose name contains one of these
#
# The log keeps the SERIAL format - `=== <gate>`, the gate's own lines,
# `--- rc=<n> <gate>` - because everything that reads a sweep (and every
# habit built around one) greps for those. Each gate writes to its own
# file and is appended whole when it finishes, so nothing interleaves.
#
# WHAT STAYS SERIAL, and why - see SERIAL below. Two kinds: gates that
# MEASURE TIME or contention (`idxcost` compares an index plan's
# milliseconds against a scan's, and a box running four gates at once
# made the index side look 2x SLOWER than the scan - it passes alone at
# the same load average, so what it was reporting was the sweep) (a parallel sweep makes a loaded box, and a
# gate that waits on a lock or compares a service's line-buffered output
# starts reporting the load instead of the server), and the four gates
# that share scratch-database NAMES with another gate. Those run alone,
# after the parallel phase.
set -u
cd "$(dirname "$0")/.."
export PATH="${PATH}:/opt/firebird/bin"
export NODE_PATH="${NODE_PATH:-/home/ubuntu/work}"
# ONE GATE PER CORE. The default was a fixed 4, set on a two-core box
# where the suite was latency-bound; on eight cores the same suite is
# CPU-bound (every probe is a client process and a server thread doing
# an SRP handshake), and -j 8 measured 1320 s against ~2500 s at -j 4
# for the same 527 gates and the same 13 red ones (2026-12-12). Past the
# core count there is nothing left to take.
JOBS=$(nproc 2>/dev/null || echo 4)
[ "$JOBS" -ge 4 ] 2>/dev/null || JOBS=4
LOG=/tmp/fc-sweep.log
# LAST RUN'S TIMINGS, kept in the repo, and used to start the SLOW gates
# FIRST (longest-processing-time-first, the classic schedule). Unknown
# gates sort first, so a NEW gate is never left to the tail.
#
# MEASURED, so nobody re-derives it: on this two-core box the ordering
# buys NOTHING. Arrival order and LPT both ran the full suite in 1659s
# (340 gates, 9321 checks). LPT pays only when the TAIL dominates - one
# long gate still running while cores idle - and at -j 4 the cores are
# already saturated, so the wall clock is total work over parallelism
# and no reordering changes total work. (-j 6 and -j 8 measured 30s and
# 29s against -j 4's 31s on a subset: the same ceiling.) It is kept
# because it costs nothing and DOES pay on a wider box or a filtered
# run, where the tail is the whole story. The real remaining lever is
# the slow gates themselves: textcolcmp alone is 291s of the 1659.
KNOWN=qa/sweep-times.txt
PATS=()
QUICK=
WITH=
while [ $# -gt 0 ]; do
    case "$1" in
        -j) JOBS="$2"; shift 2 ;;
        -o) LOG="$2"; shift 2 ;;
        -x) QUICK="$2"; shift 2 ;;
        -w) WITH="$2"; shift 2 ;;
        *) PATS+=("$1"); shift ;;
    esac
done

# Gates that must not share the box with another gate.
#   concurrency/carefulflush/gencomp/gendurable: they time waits, or run
#     several servers of their own
#   gbakverbose: it compares the ENGINE's service line stream against
#     fire-crab's, and a loaded box re-chunks the engine's output
#     mid-line (diagnosed 2026-08-28 - the mangling is the engine's)
#   fetchbatch/textwidth2: each shares its scratch DB NAMES with another
#     gate (batch, temporalwhere)
#   battery-lck-reserving-matrix: it times lock waits against a deadline
#   battery-opt-stale: it shares fc-optstale.fdb with battery-opt-plans
#   battery-svc-info: it compares the ENGINE's count of attachments and
#     databases, which every other gate running beside it changes
SERIAL="concurrency carefulflush gbakverbose gencomp gendurable fetchbatch textwidth2 idxcost settransaction monitoring battery-lck-reserving-matrix battery-opt-stale battery-svc-info"

is_serial() { case " $SERIAL " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }

gates=()
for f in qa/serve-real-*.sh; do
    n=$(basename "$f" .sh); n=${n#serve-real-}
    if [ ${#PATS[@]} -gt 0 ]; then
        keep=0
        for p in "${PATS[@]}"; do case "$n" in *"$p"*) keep=1 ;; esac; done
        [ $keep -eq 1 ] || continue
    fi
    if [ -n "$QUICK" ] && [ -f "$KNOWN" ]; then
        # a gate with no record is NEW: it runs
        t=$(awk -v g="$n" '$2 == g {print $1}' "$KNOWN" | head -1)
        case " $WITH " in *" $n "*) t=0 ;; esac
        [ "${t:-0}" -le "$QUICK" ] || { left=$((${left:-0} + 1)); continue; }
    fi
    gates+=("$n")
done

# ...ordered slowest-first from the last run's record
if [ -f "$KNOWN" ] && [ ${#gates[@]} -gt 1 ]; then
    ordered=$(
        for n in "${gates[@]}"; do
            t=$(awk -v g="$n" '$2 == g {print $1}' "$KNOWN" | head -1)
            echo "${t:-99999} $n"
        done | sort -rn | awk '{print $2}'
    )
    gates=()
    while read -r n; do [ -n "$n" ] && gates+=("$n"); done <<<"$ordered"
fi

: > "$LOG"
# 0777 and NOT 1777: the sticky bit stops this server renaming its own
# work file over a scratch database the ENGINE created (they run as
# different users), so the commit fails "Permission denied" and the
# gate reads as a silent-write defect in whatever is under test.
mkdir -p /tmp/fbhandson && chmod 0777 /tmp/fbhandson 2>/dev/null
TMP=$(mktemp -d /tmp/fc-sweep-XXXXXX)
trap 'rm -rf "$TMP"' EXIT
TIMES="$TMP/times"
: > "$TIMES"

# A private port per gate. Well clear of the engine's 3050 and of every
# gate's own default; the stride leaves room for the gates that start a
# second and third server of their own (PORT+1, PORT+2).
# A GATE'S PORT, and it has to be FREE. The arithmetic alone gave a
# distinct number per gate, which is not the same thing: a server
# leaked by an earlier run - or anything else on the box - can be
# sitting on it, and a gate that cannot bind FAILS THE SWEEP for a
# reason that has nothing to do with the server under test (measured:
# `gendurable` failed on 60004 while the port was momentarily held, and
# passed standalone on the same port minutes later). So the number is a
# STARTING POINT and this walks up to one nobody is listening on.
port_free() {
    if command -v ss >/dev/null 2>&1; then
        ! ss -ltn 2>/dev/null | grep -q ":$1 "
    elif command -v nc >/dev/null 2>&1; then
        ! nc -z 127.0.0.1 "$1" 2>/dev/null
    else
        true
    fi
}
port_of() {
    local p=$((20000 + $1 * 4)) tries=0
    while [ $tries -lt 64 ]; do
        port_free "$p" && { echo "$p"; return; }
        p=$((p + 1))
        tries=$((tries + 1))
    done
    echo "$p"
}

run_one() { # <index> <name>
    local i="$1" n="$2" f="qa/serve-real-$2.sh" out="$TMP/$2.out"
    local t0 t1 rc
    t0=$(date +%s)
    # A GATE'S `$1` IS NOT ALWAYS A PORT. Thirteen of them take a
    # <clean-db-path> instead, print a usage line and exit 1 when it is
    # missing - which is what a sweep has always given them, and is not
    # a failure. Handing one a PORT NUMBER makes it try to open a
    # database called "20676" and fail every check it has (measured: 11
    # DIFFs from serve-real-groupby alone). They are told apart by the
    # `PORT="${1:` their own text carries.
    if grep -qF 'PORT="${1:' "$f"; then
        timeout 900 bash "$f" "$(port_of "$i")" >"$out" 2>&1
        rc=$?
    elif fixture=$(fixture_for "$n"); then
        # A GATE WHOSE `$1` IS A DATABASE, not a port. Thirteen of them
        # read a prepared scratch database instead of building one, and
        # for want of it they had never run in ANY sweep - 171 checks
        # over the core query surface (joins, grouping, HAVING,
        # projection, the system catalogue, the type matrix) that
        # nothing was watching. Each gets its OWN COPY, because they
        # write, and its port after it.
        mine="$D_SCRATCH/sweep-$n.fdb"
        cp "$fixture" "$mine" 2>/dev/null && chmod 666 "$mine"
        timeout 900 bash "$f" "$mine" "$(port_of "$i")" >"$out" 2>&1
        rc=$?
        rm -f "$mine"
    else
        timeout 900 bash "$f" >"$out" 2>&1
        rc=$?
    fi
    t1=$(date +%s)
    # ONE GATE'S BLOCK IS APPENDED UNDER A LOCK. The three writes below
    # are three appends, and at one gate per core two gates finishing in
    # the same instant wrote `=== a`, `=== b`, a's lines, b's lines
    # (2026-12-12: dffuncs' two FAILs were read as exprpattern's).
    { flock 9
      echo "=== qa/serve-real-$n.sh"
      cat "$out"
      echo "--- rc=$rc qa/serve-real-$n.sh"
    } 9>>"$LOG.lock" >>"$LOG"
    echo "$((t1 - t0)) $n" >>"$TIMES"
    rm -f "$out"
}

D_SCRATCH=/tmp/fbhandson
# WHICH PREPARED DATABASE a `$1`-is-a-database gate wants. Twelve read
# the JOIN scratch (qa/mkjoindb.sh builds it); the type matrix reads its
# own (qa/mktypesdb.sh). A gate not named here is one that takes no
# argument at all.
fixture_for() {
    case "$1" in
        join|outerjoin|project|insert|syscat|joinchain|joingroup|orderagg|groupby|having|query|where)
            echo "$D_SCRATCH/joindb_clean.fdb" ;;
        types) echo "$D_SCRATCH/wiretypes_clean.fdb" ;;
        *) return 1 ;;
    esac
}
# built ONCE, here, so a first run on a fresh box has them
for spec in "joindb_clean.fdb:qa/mkjoindb.sh" "wiretypes_clean.fdb:qa/mktypesdb.sh"; do
    fdb="$D_SCRATCH/${spec%%:*}"
    [ -f "$fdb" ] || bash "${spec##*:}" >/dev/null 2>&1
done

echo "sweep: ${#gates[@]} gates, -j $JOBS, log $LOG${QUICK:+ - QUICK TIER, ${left:-0} gate(s) over ${QUICK}s left out}"
start=$(date +%s)
i=0
running=0
for n in "${gates[@]}"; do
    i=$((i + 1))
    is_serial "$n" && continue
    run_one "$i" "$n" &
    running=$((running + 1))
    if [ "$running" -ge "$JOBS" ]; then
        wait -n 2>/dev/null || wait
        running=$((running - 1))
    fi
done
wait

# ...and the ones that need the box to themselves. Their ports start at
# 28004: ABOVE every parallel gate's (20000 + 4 a gate) and BELOW the
# kernel's range for outgoing connections (32768-60999 here). They started
# at 60004, INSIDE that range, where any client socket of the box can be
# holding the number - `gendurable`, `settransaction` and `concurrency` each
# lost a sweep to "port 60004 already in use" and were green alone.
i=2000
for n in "${gates[@]}"; do
    is_serial "$n" || continue
    i=$((i + 1))
    run_one "$i" "$n"
done

end=$(date +%s)
echo "SWEEP DONE" >>"$LOG"; rm -f "$LOG.lock"
ok=$(grep -c '^OK' "$LOG"); bad=$(grep -cE '^DIFF|^FAIL' "$LOG")
# ...AND A GATE THAT DIED WITHOUT SAYING SO. Counting only DIFF/FAIL
# LINES made a gate that exits non-zero invisible: the thirteen gates
# whose `$1` is a database printed a usage line and exited 1 in every
# sweep, and the summary called it a clean run. An `rc` is a failure
# whether or not the gate got as far as printing one.
died=$(grep -E '^--- rc=[^0]' "$LOG" | grep -cv '^--- rc=0 ')
echo "sweep: $((end - start))s  gates=$(grep -c '^=== ' "$LOG")  OK=$ok  DIFF/FAIL=$bad  rc!=0=$died"
# WHAT IS NEWS. A red gate named in qa/known-red.txt with the count it
# names is the expected state of the box (an engine-build pin, a
# recorded divergence) and is summarised in one line; everything else -
# a red gate nobody listed, a listed gate whose count moved, a listed
# gate that went green - is printed, and only that decides the exit
# code. A filtered run judges only the gates it ran.
KNOWN_RED=qa/known-red.txt
verdict=$(awk -v known="$KNOWN_RED" '
    BEGIN { while ((getline l < known) > 0) { if (l ~ /^#/ || l ~ /^ *$/) continue
                split(l, a, " "); want[a[1]] = a[2]; cls[a[1]] = a[3] } }
    /^=== qa\/serve-real-/ { g = $2; sub(/^qa\/serve-real-/, "", g); sub(/\.sh$/, "", g); n = 0; ran[g] = 1; next }
    /^(DIFF|FAIL)/ { n++ }
    /^--- rc=/ { rc = $2; sub(/^rc=/, "", rc)
        if (n > 0 || rc != 0) {
            if (!(g in want)) printf "UNEXPECTED  %s: %d DIFF/FAIL, rc=%s\n", g, n, rc
            else if (want[g] != n) printf "MOVED       %s: %d DIFF/FAIL where %d are recorded (%s)\n", g, n, want[g], cls[g]
            else { kn++; kc += n; by[cls[g]]++ }
        } else if (g in want) printf "NOW GREEN   %s: delete its line from %s\n", g, known
    }
    END { s = ""; for (c in by) s = s sprintf(" %s=%d", c, by[c])
          printf "KNOWN       %d gates, %d DIFF/FAIL lines, as recorded:%s\n", kn, kc, s }
' "$LOG")
news=$(printf '%s\n' "$verdict" | grep -cE '^(UNEXPECTED|MOVED|NOW GREEN)')
printf '%s\n' "$verdict" | grep -E '^KNOWN' | sed 's/^KNOWN  */known red: /'
if [ "$news" -ne 0 ]; then
    echo "NEWS ($news):"
    printf '%s\n' "$verdict" | grep -vE '^KNOWN' | sed 's/^/  /'
    for g in $(printf '%s\n' "$verdict" | awk '/^(UNEXPECTED|MOVED)/ {sub(/:$/, "", $2); print $2}'); do
        awk -v g="qa/serve-real-$g.sh" '$0 == "=== " g {f = 1; next} /^--- rc=/ {f = 0} f && /^(DIFF|FAIL)/' "$LOG" | head -5 | sed "s/^/    [$g] /"
    done
else
    echo "nothing unexpected"
fi
# keep the record for the next run's ordering (a FULL sweep only: a
# filtered one would drop every gate it did not run)
if [ ${#PATS[@]} -eq 0 ] && [ -z "$QUICK" ]; then
    sort -rn "$TIMES" > "$KNOWN"
fi
echo "slowest gates:"; sort -rn "$TIMES" | head -8 | awk '{printf "  %4ss  %s\n", $1, $2}'
exit $([ "$news" -eq 0 ] && echo 0 || echo 1)
