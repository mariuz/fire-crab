#!/bin/bash
# THE NATIONAL COLLATIONS of the single-byte character sets (DE_DE, PXW_CSY,
# WIN_CZ_CI_AI, DB_FRA850 ..): all of them, 211 strings each, in order, in
# groups, compared, cased, matched and by index; then the ones CREATE COLLATION
# makes over them. What was made here the engine checks (gfix: keys and order)
# and reads by its own indexes.
#
# Usage: qa/serve-real-narrow.sh [port]   (default 4795)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
PORT="${1:-4795}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
ISQL="${FB_ISQL:-/opt/firebird/bin/isql}"
GFIX="${FB_GFIX:-/opt/firebird/bin/gfix}"
D="/tmp/fbhandson"; rm -f "$D"/narrow-*
here=$(cd "$(dirname "$0")" && pwd)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-narrow.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; [ -n "${KEEP:-}" ] || rm -f "$D"/narrow-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
script() { # port, script, out
    { echo "create database '127.0.0.1/$1:$D/narrow-$3.fdb' user $U password '$P' default character set utf8;"
      cat "$2"; } > "$D/narrow-$3.isql"
    timeout 240 "$ISQL" -q -i "$D/narrow-$3.isql" 2>&1 | grep -av '^$' |
        sed "s/  */ /g; s/ $//; s/ [0-9a-f]*:[0-9a-f][0-9a-f]*//g; s/narrow-$3\.isql/F/" > "$D/narrow-$3.out"
}
{ echo "create database '127.0.0.1/3050:$D/narrow-list.fdb' user $U password '$P';"
  echo "set heading off; select trim(c.rdb\$collation_name) || ' ' || trim(s.rdb\$character_set_name)
        from rdb\$collations c join rdb\$character_sets s on s.rdb\$character_set_id = c.rdb\$character_set_id
        where s.rdb\$bytes_per_character = 1 and c.rdb\$collation_id > 0 order by 1;"; } > "$D/narrow-list.isql"
n=$("$ISQL" -q -i "$D/narrow-list.isql" 2>/dev/null | python3 "$here/narrow-scripts.py" "$D")
[ "${n:-0}" -ge 80 ] || { echo "FAIL the engine lists ${n:-no} collations"; fail=1; }
for f in "$D"/narrow-all[1-4].sql "$here"/narrow/*.sql; do
    s=$(basename "$f" .sql); s=${s#narrow-}
    script 3050 "$f" "$s-e"; script "$PORT" "$f" "$s-f"
    n=$(wc -l < "$D/narrow-$s-e.out")
    if [ "$n" -lt 20 ]; then echo "FAIL $s: $n lines from the engine"; fail=1
    elif diff -a "$D/narrow-$s-e.out" "$D/narrow-$s-f.out" > "$D/narrow-d"; then echo "OK   $s [$n lines]"
    else echo "DIFF $s"; head -30 "$D/narrow-d" | cut -c1-200; fail=1; fi
done

A=(-user "$U" -password "$P")
ran=0
for s in all1 all2 all3 all4 made; do
    cp "$D/narrow-$s-f.fdb" "$D/narrow-copy.fdb"; chmod 666 "$D/narrow-copy.fdb"
    v=$("$GFIX" -v -full "${A[@]}" "127.0.0.1/3050:$D/narrow-copy.fdb" 2>&1)
    [ -z "$v" ] || { echo "DIFF gfix $s"; echo "$v" | head -5; fail=1; }
    # the reads again, through the keys written here
    if [ "$s" = made ]; then
        q="select id from t1 where b = 'A' order by id; select id from t1 where b starting with 'A' order by id;
           select id from t1 where g < 'b' order by id;"
    else
        q=$(grep -A99999 '^create index\|^select count(\*) ix\|^select list(id) [sb]t' "$D/narrow-$s.sql" |
            grep "^select count(\*) ix\|^select list(id) [sb]t")
    fi
    echo "$q" > "$D/narrow-r.isql"
    "$ISQL" -q "${A[@]}" -i "$D/narrow-r.isql" "127.0.0.1/$PORT:$D/narrow-$s-f.fdb" 2>&1 | grep -av '^$' > "$D/narrow-r1"
    "$ISQL" -q "${A[@]}" -i "$D/narrow-r.isql" "127.0.0.1/3050:$D/narrow-copy.fdb" 2>&1 | grep -av '^$' > "$D/narrow-r2"
    for r in "$D/narrow-r1" "$D/narrow-r2"; do sed -i "s/ *[0-9a-f]*:[0-9a-f]* *$//" "$r"; done
    if [ "$(wc -l < "$D/narrow-r1")" -ge 6 ] && cmp -s "$D/narrow-r1" "$D/narrow-r2"; then ran=$((ran + 1))
    else echo "DIFF the engine reads $s"; diff -a "$D/narrow-r1" "$D/narrow-r2" | head -10 | cut -c1-200; fail=1; fi
done
[ $ran = 5 ] && echo "OK   the engine reads the indexes made here"

[ $fail = 0 ] && echo "OK   narrow: the national collations order, compare and key as the engine's"
exit $fail
