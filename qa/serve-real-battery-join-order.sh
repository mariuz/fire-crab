#!/bin/bash
# The sweep's door to qa/join-order.sh (qa/sweep.sh runs serve-real-*.sh).
exec bash "$(dirname "$0")/join-order.sh"
