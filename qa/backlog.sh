#!/bin/bash
# THE BACKLOG, RUN: every statement of qa/backlog.txt on the engine and on
# fcwire, each over a fresh database, and which of them still differ. Not a
# gate of the sweep: it is how the list in docs/roadmap.md is measured.
#
#   qa/backlog.sh [port] [name pattern]      (default 4766, all)
#
# SAME     the same output            SAMEERR  the same, an error in it
# REFUSED  an error only here         DIFF     anything else
#
# A line of backlog.txt is a name, `|`, and what isql runs after the setup below.
set -u
here=$(cd "$(dirname "$0")" && pwd)
FCWIRE="${FCWIRE:-$here/../target/release/fcwire}"; ISQL="${ISQL:-/opt/firebird/bin/isql}"
PORT="${1:-4766}"; ONLY="${2:-.}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; W=$(mktemp -d)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "$W/server.log" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$W"; rm -f "$D"/backlog-*' EXIT
sleep 1; kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
k=0
while IFS='|' read -r name sql; do
    case "$name" in ''|'#'*) continue ;; esac
    [[ "$name" =~ $ONLY ]] || continue
    k=$((k + 1))
    for w in $REAL $PORT; do
        f="$D/backlog-$k-$w.fdb"; rm -f "$D"/backlog-shadow "$D"/backlog-external
        printf '%s\n' "create database '127.0.0.1/$w:$f' user '$U' password '$P' default character set utf8;
create table t(id int primary key,n int); create table u(id int primary key,n int); create index tn on t(n); commit;
insert into t values(1,10); insert into t values(2,20); insert into u values(1,7); commit;" "$sql" > "$W/sql"
        timeout 30 "$ISQL" -q -ch utf8 -i "$W/sql" 2>&1 | grep -v '^ *$' | grep -v '^After line' \
            | sed "s/  */ /g; s/ \$//; s/backlog-$k-$w/D/g; s/$w/PORT/g" > "$W/out.$w"
    done
    e=$(tr '\n' ' ' < "$W/out.$REAL" | cut -c1-150); f=$(tr '\n' ' ' < "$W/out.$PORT" | cut -c1-150)
    if cmp -s "$W/out.$REAL" "$W/out.$PORT"; then
        if grep -q SQLSTATE "$W/out.$PORT"; then echo "SAMEERR $name"; else echo "SAME    $name"; fi
    elif grep -q SQLSTATE "$W/out.$PORT" && ! grep -q SQLSTATE "$W/out.$REAL"; then echo "REFUSED $name"
    else echo "DIFF    $name"; echo "          engine: $e"; echo "          here:   $f"; fi
done < "$here/backlog.txt" | tee "$W/all"
echo; awk '/^(SAME|SAMEERR|REFUSED|DIFF) /{n[$1]++} END{for(v in n) printf "%s %d  ", v, n[v]; print ""}' "$W/all"
