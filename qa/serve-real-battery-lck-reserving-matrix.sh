#!/bin/bash
# THE SWEEP'S DOOR TO qa/lck-reserving-matrix.sh. qa/sweep.sh runs the files named
# serve-real-*.sh and nothing else, so a battery beside them was run by
# hand or not at all (qa/exe-run-blr.sh carried two red cells nobody saw,
# that way). This file is only the name the sweep looks for: the cells,
# and what they compare, are the battery's own.
exec bash "$(dirname "$0")/lck-reserving-matrix.sh"
