#!/bin/bash
# THE SWEEP'S DOOR TO qa/svc-stats.sh. qa/sweep.sh runs the files named
# serve-real-*.sh and nothing else, so a battery beside them was run by
# hand or not at all. This file is only the name the sweep looks for
# (and the port it hands out): the cells are the battery's own.
PORT="${1:-4235}"
exec bash "$(dirname "$0")/svc-stats.sh" "$PORT"
