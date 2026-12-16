#!/bin/bash
# qa/site-build.sh <tier> <status.json> <outdir> - the status page
# (site/) with one run's data put into it, ready to publish.
#
# A publication replaces the whole site, and a run knows only its own
# tier, so what the page already shows of the OTHER tier and the history
# of every earlier run are read back from the live page first; where
# there is none yet, the copies committed under site/data/ stand in.
#
#   SITE_URL   the live page (default: derived from GITHUB_REPOSITORY)
set -eu
TIER="${1:?usage: site-build.sh <full|quick> <status.json> <outdir>}"; STATUS="$2"; OUT="$3"
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REPO="${GITHUB_REPOSITORY:-mariuz/fire-crab}"
URL="${SITE_URL:-https://${REPO%%/*}.github.io/${REPO##*/}}"
mkdir -p "$OUT"; cp -r "$HERE/site/." "$OUT/"
for f in full quick history; do
    if curl -fsSL --max-time 30 "$URL/data/$f.json" -o "$OUT/data/$f.json.live" 2>/dev/null \
        && python3 -c "import json,sys; json.load(open(sys.argv[1]))" "$OUT/data/$f.json.live" 2>/dev/null; then
        mv "$OUT/data/$f.json.live" "$OUT/data/$f.json"
    else
        rm -f "$OUT/data/$f.json.live"
    fi
done
cp "$STATUS" "$OUT/data/$TIER.json"
python3 "$HERE/qa/site-data.py" --history "$OUT/data/history.json" "$STATUS"
touch "$OUT/.nojekyll"
ls -la "$OUT/data"
