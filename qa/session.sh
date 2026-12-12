# qa/session.sh - ONE isql PER GATE SIDE instead of one per cell.  Source it.
#
# A gate asks each cell with a fresh `isql`: a process, an attach and an SRP
# handshake per cell and per side.  Measured 2026-12-12, one trivial cell
# against the engine: 93 ms that way, 2.7 ms when ONE session answers every
# cell (1.4 ms embedded).  The attach is the cost, not the network.
#
#   sess_open  <name> <conn> [isql options..]   start a session
#   sess_run   <name> <script>                  run a cell, print its output
#   sess_close <name> / sess_close_all          end one / all (call from the gate's EXIT trap)
#
# `sess_run` prints what `printf '%s\n' "$script" | isql -q <conn> 2>&1` would,
# for a cell that is SESSION-INDEPENDENT.  The session is not a fresh attach,
# and three things a fresh one gave for nothing are done here instead:
#   * the cell's transaction ends: a COMMIT follows every cell, as isql's own
#     exit commits (a cell that wants its work gone says ROLLBACK itself);
#   * a cell that leaves the session unusable - a dropped connection, a
#     statement never terminated, a changed SET TERM, a hang - costs only
#     itself: no end marker within SESS_TIMEOUT seconds and the session is
#     killed and reopened for the next cell;
#   * `sess_run -f` asks in a FRESH session and leaves the shared one alone:
#     for the cell that changes what a later cell would see - SET TERM / LIST
#     / SQLDA_DISPLAY / BIND / TIME ZONE / ROLE, a context variable, a
#     session-level temporary table.
# Nothing else is reset.  So a gate moves to sessions only when its output is
# BYTE-IDENTICAL to its per-cell run; `SESS_OFF=1` keeps every cell on a
# fresh isql (the old behaviour) and is how that comparison is made.
#
# The server sees one long attachment where it saw hundreds.  A cell that
# tests the ATTACH itself (the DPB, a charset negotiation, a login) must
# stay on its own isql.
#
# SESS_EMBEDDED=1 (optional): a conn of the form 127.0.0.1/3050:<path> - the
# reference engine - is opened as the bare <path> under `sg firebird`, the
# engine loaded in-process, no socket.  It needs read/write access to the
# file through the firebird group and saves about a millisecond a cell once
# the session is persistent; it is off by default.
SESS_DIR="${SESS_DIR:-$(mktemp -d /tmp/fc-sess.XXXXXX)}"
SESS_TIMEOUT="${SESS_TIMEOUT:-25}"
SESS_ISQL="${ISQL:-isql}"
declare -A _sess_pid _sess_in _sess_out _sess_conn _sess_opts
_sess_seq=0

_sess_cmd() { # <conn> <opts> : the command line of one isql
    local conn="$1" opts="$2"
    if [ "${SESS_EMBEDDED:-0}" = 1 ] && [ "${conn#127.0.0.1/3050:}" != "$conn" ]; then
        printf 'sg firebird -c %q' "$(printf '%q -q -m %s -user %q %q' "$(command -v "$SESS_ISQL")" "$opts" "${ISC_USER:-SYSDBA}" "${conn#127.0.0.1/3050:}")"
    else
        printf '%q -q -m %s -user %q -pas %q %q' "$SESS_ISQL" "$opts" "${ISC_USER:-SYSDBA}" "${ISC_PASSWORD:-masterkey}" "$conn"
    fi
}

sess_open() { # <name> <conn> [isql options..]
    local n="$1" conn="$2"; shift 2
    _sess_conn[$n]="$conn"; _sess_opts[$n]="$*"
    [ "${SESS_OFF:-0}" = 1 ] && return 0
    _sess_start "$n"
}

_sess_start() {
    local n="$1" fin="$SESS_DIR/$1.in" fout="$SESS_DIR/$1.out" ifd ofd
    rm -f "$fin" "$fout"; mkfifo "$fin" "$fout" || return 1
    # stdbuf: isql writes through stdio, and a pipe would hold a cell's
    # output back until 4 KiB of it had gathered
    # the child must not inherit the OTHER sessions' pipe ends: a session
    # whose input is still held open by a sibling never sees end of input
    local k shut=""
    for k in "${!_sess_in[@]}"; do shut+=" ${_sess_in[$k]}>&- ${_sess_out[$k]}<&-"; done
    # (...nor a qa/noderun.sh runner's, when the gate uses both)
    for k in "${_nr_in[@]}" "${_nr_out[@]}"; do shut+=" $k>&-"; done
    eval "exec stdbuf -o0 -e0 $(_sess_cmd "${_sess_conn[$n]}" "${_sess_opts[$n]}") $shut" <"$fin" >"$fout" 2>&1 &
    _sess_pid[$n]=$!
    exec {ifd}>"$fin" {ofd}<"$fout"
    _sess_in[$n]=$ifd; _sess_out[$n]=$ofd
}

_sess_stop() {
    local n="$1" ifd="${_sess_in[$1]:-}" ofd="${_sess_out[$1]:-}" pid="${_sess_pid[$1]:-}"
    # END OF INPUT FIRST, and wait for it: isql then detaches by itself,
    # and the caller may drop or recreate the database the moment this
    # returns (a killed isql leaves the server to notice the attachment
    # is gone, and "object DATABASE is in use" to whoever comes next)
    [ -n "$ifd" ] && exec {ifd}>&-
    if [ -n "$pid" ]; then
        local i=0
        while kill -0 "$pid" 2>/dev/null && [ $i -lt 30 ]; do i=$((i + 1)); sleep 0.1; done
        # (isql handles SIGTERM itself and may not leave on it)
        kill -9 "$pid" 2>/dev/null; wait "$pid" 2>/dev/null
    fi
    [ -n "$ofd" ] && exec {ofd}<&-
    unset "_sess_in[$n]" "_sess_out[$n]" "_sess_pid[$n]"
}

sess_close() { _sess_stop "$1"; unset "_sess_conn[$1]" "_sess_opts[$1]"; }
sess_close_all() { local n; for n in "${!_sess_conn[@]}"; do sess_close "$n"; done; rm -rf "$SESS_DIR"; }

sess_run() { # [-f] <name> <script>
    local fresh=0; [ "$1" = "-f" ] && { fresh=1; shift; }
    local n="$1" script="$2" line mark ofd
    if [ "${SESS_OFF:-0}" = 1 ] || [ $fresh = 1 ]; then
        printf '%s\n' "$script" | eval "timeout $SESS_TIMEOUT $(_sess_cmd "${_sess_conn[$n]}" "${_sess_opts[$n]}")" 2>&1
        return 0
    fi
    [ -n "${_sess_pid[$n]:-}" ] && kill -0 "${_sess_pid[$n]}" 2>/dev/null || { _sess_stop "$n"; _sess_start "$n" || return 1; }
    _sess_seq=$((_sess_seq + 1)); mark="@@SESS-END-$$-$_sess_seq@@"
    # the marker is isql's own SHELL command: client-side, so it prints
    # whatever the server made of the cell, and prints nothing but itself
    printf '%s\nCOMMIT;\nSHELL echo %s;\n' "$script" "$mark" >&"${_sess_in[$n]}" 2>/dev/null
    ofd="${_sess_out[$n]}"
    while IFS= read -r -t "$SESS_TIMEOUT" -u "$ofd" line; do
        [ "$line" = "$mark" ] && return 0
        printf '%s\n' "$line"
    done
    # no marker: the cell took the session with it
    [ -n "$line" ] && printf '%s\n' "$line"
    _sess_stop "$n"
    return 0
}
# No trap is set here: a gate has its own (it kills its server). Add
# `sess_close_all` to it, BEFORE the server is killed.
