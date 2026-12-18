#!/bin/bash
# Publish the workspace's crates to crates.io, from a clean checkout of a
# release tag. What is published already is passed over, so a run that was
# cut short is simply started again.
#
#   qa/publish-crates.sh --dry-run    package and build them all, send nothing
#   qa/publish-crates.sh              publish (needs `cargo login` first)
#
# crates.io lets an account create five NEW crates at once and then one
# every ten minutes; that refusal (429) is waited out, any other ends the run.
set -u
cd "$(dirname "$0")/.." || exit 1
# each after the ones it depends on; udr, cxx and hybrid are publish = false
CRATES="fire-crab-ods fire-crab-dsql fire-crab-evt fire-crab-lck fire-crab-pio
        fire-crab-auth fire-crab-blb fire-crab-exe fire-crab-opt fcstat
        fire-crab-svc fire-crab-burp fire-crab-cch fire-crab-wire"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

if [ "${1:-}" = --dry-run ]; then
    exec cargo publish --workspace --dry-run
fi
if [ -n "$(git status --porcelain)" ]; then
    echo "the checkout is not clean" >&2; exit 1
fi
if [ "$(git rev-parse HEAD)" != "$(git rev-parse -q --verify "v$V^{commit}")" ]; then
    echo "HEAD is not the tag v$V" >&2; exit 1
fi

log=$(mktemp); trap 'rm -f "$log"' EXIT
for c in $CRATES; do
    while :; do
        code=$(curl -s -A fire-crab-publish -o /dev/null -w '%{http_code}' "https://crates.io/api/v1/crates/$c/$V")
        if [ "$code" = 200 ]; then echo "$c $V is there"; break; fi
        if cargo publish -p "$c" 2>&1 | tee "$log"; [ "${PIPESTATUS[0]}" = 0 ]; then
            echo "$c $V published"; break
        fi
        if grep -qiE '429|too many' "$log"; then
            echo "$c: the rate limit; again in ten minutes ($(date +%H:%M))"; sleep 610
        else
            echo "$c $V NOT published" >&2; exit 1
        fi
    done
done
