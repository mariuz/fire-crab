#!/bin/bash
# COLLATIONS ON COLUMNS: a domain column's own COLLATE, the collation a
# computed column takes from its expression, LIKE under a collation wherever a
# condition stands (a CASE, a projection, a stored body), and a column that
# leaves its domain: ALTER COLUMN .. TYPE gives it a type of its own and leaves
# the domain alone. What was made here the engine checks (gfix), reads, and
# restores.
#
# Usage: qa/serve-real-collcols.sh [port]   (default 4796)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4796}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
GBAK="${FB_GBAK:-/opt/firebird/bin/gbak}"
D="/tmp/fbhandson"; rm -f "$D"/collcols-*
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-collcols.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; [ -n "${KEEP:-}" ] || rm -f "$D"/collcols-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/collcols-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$2"; } > "$D/collcols-$3.isql"
    timeout 100 "$ISQL" -q -i "$D/collcols-$3.isql" 2>&1 | grep -av '^$' |
        sed "s/  */ /g; s/ $//; s/ [0-9a-f]*:[0-9a-f][0-9a-f]*//g; s/collcols-$3\.isql/F/" > "$D/collcols-$3.out"
}
A=(-user "$U" -password "$P")
# every table and column of a database, and every column's rows in its own order
cat > "$D/collcols-cat.isql" <<'Q'
select rf.rdb$relation_name, rf.rdb$field_name, rf.rdb$collation_id, f.rdb$collation_id, f.rdb$field_length, f.rdb$field_type,
  iif(rf.rdb$field_source starting 'RDB$', '-', rf.rdb$field_source) from rdb$relation_fields rf
  join rdb$fields f on f.rdb$field_name = rf.rdb$field_source where rf.rdb$system_flag = 0 order by 1, 2;
Q
for f in "$here"/collcols/*.sql; do
    s=$(basename "$f" .sql)
    script 3050 "$f" "$s-e"; script "$PORT" "$f" "$s-f"
    n=$(wc -l < "$D/collcols-$s-e.out")
    if [ "$n" -lt 8 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff -a "$D/collcols-$s-e.out" "$D/collcols-$s-f.out" > "$D/collcols-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/collcols-d" | cut -c1-200; fail=1; fi
    cp "$D/collcols-$s-f.fdb" "$D/collcols-copy.fdb"; chmod 666 "$D/collcols-copy.fdb"
    v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/collcols-copy.fdb" 2>&1)
    [ -z "$v" ] || { echo "DIFF gfix $s"; echo "$v" | head -5; fail=1; }
    # the catalog, as the engine reads the file, and after a backup restored here
    grep -i "^select .* from [a-z][a-z0-9]*\( order by [^;]*\)\?;$" "$f" | grep -v 'rdb\$' > "$D/collcols-q.isql"
    cat "$D/collcols-cat.isql" >> "$D/collcols-q.isql"
    rm -f "$D"/collcols-r.f*
    "$GBAK" -b "${A[@]}" "127.0.0.1/$PORT:$D/collcols-$s-f.fdb" "$D/collcols-r.fbk" > "$D/collcols-gbak" 2>&1
    "$GBAK" -c "${A[@]}" "$D/collcols-r.fbk" "127.0.0.1/$PORT:$D/collcols-r.fdb" >> "$D/collcols-gbak" 2>&1
    [ -s "$D/collcols-gbak" ] && { echo "DIFF gbak $s"; head -5 "$D/collcols-gbak"; fail=1; }
    for t in "1 3050 $s-e.fdb" "2 3050 copy.fdb" "3 $PORT $s-f.fdb" "4 $PORT r.fdb"; do
        set -- $t
        timeout 60 "$ISQL" -q "${A[@]}" -i "$D/collcols-q.isql" "127.0.0.1/$2:$D/collcols-$3" 2>&1 | grep -av '^$' |
            sed "s/  *[0-9a-f]*:[0-9a-f][0-9a-f]* *$//" > "$D/collcols-t$1"
    done
    if [ "$(wc -l < "$D/collcols-t1")" -ge 3 ] && cmp -s "$D/collcols-t1" "$D/collcols-t2" && cmp -s "$D/collcols-t1" "$D/collcols-t3" &&
        cmp -s "$D/collcols-t1" "$D/collcols-t4"; then echo "OK   $s: the file read by the engine, and restored"
    else
        echo "DIFF $s: the file, or its restore"; fail=1
        for n in 2 3 4; do diff -a "$D/collcols-t1" "$D/collcols-t$n" | head -8 | cut -c1-200; done
    fi
done

[ $fail = 0 ] && echo "OK   collcols: a column's collation is the engine's wherever it comes from"
exit $fail
