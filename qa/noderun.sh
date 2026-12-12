# qa/noderun.sh - ONE node process and attachment PER GATE SIDE (qa/noderun.js)
# instead of `node -e` and an attach per cell.  Source it.
#
#   nr_open <name> <port> <database>        start a runner
#   nr_ask  <name> <op> <sql> <json> [rb]   one cell; prints its one answer
#   nr_close_all                            end them (call from the EXIT trap)
#
# The ops (q, qtx, qmsg, qn, qtxn, qrb, qok, qj, gds) print what the per-cell snippets they replace
# printed, CONN_ERR included; a runner that stops answering is replaced.
# As with qa/session.sh the attachment is no longer fresh for every cell, so
# a gate moves only when its output is BYTE-IDENTICAL to its per-cell run.
NR_DIR="${NR_DIR:-$(mktemp -d /tmp/fc-noderun.XXXXXX)}"
NR_JS="$(dirname "${BASH_SOURCE[0]}")/noderun.js"
declare -A _nr_pid _nr_in _nr_out _nr_port _nr_db

nr_open() { _nr_port[$1]="$2"; _nr_db[$1]="$3"; _nr_start "$1"; }

_nr_start() {
    local n="$1" fin="$NR_DIR/$1.in" fout="$NR_DIR/$1.out" ifd ofd k shut=""
    rm -f "$fin" "$fout"; mkfifo "$fin" "$fout" || return 1
    # (a runner must not inherit its siblings' pipe ends - see qa/session.sh)
    for k in "${!_nr_in[@]}"; do shut+=" ${_nr_in[$k]}>&- ${_nr_out[$k]}<&-"; done
    for k in "${_sess_in[@]}" "${_sess_out[@]}"; do shut+=" $k>&-"; done
    eval "exec node $(printf '%q %q %q' "$NR_JS" "${_nr_port[$n]}" "${_nr_db[$n]}") $shut" <"$fin" >"$fout" 2>/dev/null &
    _nr_pid[$n]=$!
    exec {ifd}>"$fin" {ofd}<"$fout"
    _nr_in[$n]=$ifd; _nr_out[$n]=$ofd
}

_nr_stop() {
    local ifd="${_nr_in[$1]:-}" ofd="${_nr_out[$1]:-}" pid="${_nr_pid[$1]:-}" i=0
    [ -n "$ifd" ] && exec {ifd}>&-
    if [ -n "$pid" ]; then
        while kill -0 "$pid" 2>/dev/null && [ $i -lt 30 ]; do i=$((i + 1)); sleep 0.1; done
        kill -9 "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
    fi
    [ -n "$ofd" ] && exec {ofd}<&-
    unset "_nr_in[$1]" "_nr_out[$1]" "_nr_pid[$1]"
}
nr_close_all() { local n; for n in "${!_nr_port[@]}"; do _nr_stop "$n"; done; rm -rf "$NR_DIR"; }

nr_ask() { # <name> <op> <sql> <json> [rb]
    local n="$1" line nl=$'\n' rs=$'\x1e' us=$'\x1f'
    local sql="${3//$nl/$rs}" js="${4//$nl/$rs}" rb="${5:-}"; rb="${rb//$nl/$rs}"
    local op="$2"
    case "$3$4${5:-}" in
        *$'\r'*|*"$rs"*|*"$us"*)   # bytes a line protocol cannot carry
            op="b64:$2"
            sql=$(printf '%s' "$3" | base64 -w0); js=$(printf '%s' "$4" | base64 -w0)
            rb=$(printf '%s' "${5:-}" | base64 -w0) ;;
    esac
    printf '%s\n' "$op$us$sql$us$js$us$rb" >&"${_nr_in[$n]}" 2>/dev/null
    # the runner answers within its own timeout; past that it is gone
    if IFS= read -r -t "$(( ${NODERUN_TIMEOUT:-20} + 10 ))" -u "${_nr_out[$n]}" line; then
        printf '%s' "${line//$rs/$nl}"
    else
        echo CONN_ERR
    fi
}
