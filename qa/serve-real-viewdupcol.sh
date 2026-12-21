#!/bin/bash
# A VIEW NAMING A COLUMN TWICE, against the engine, each case in a fresh
# database: `SELECT A, B, A`, a column list `(X, X)`, `T.A, U.A` over a self
# join, `B AS A` - the engine's second RDB$RELATION_FIELDS row violates that
# table's unique index RDB$INDEX_72 at EXECUTE, under the statement's own verb
# (CREATE, RECREATE, CREATE OR ALTER VIEW), key value and all (23000), and
# nothing is written; a column list of the wrong length stays 07002.
#
#   qa/serve-real-viewdupcol.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4220}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; mkdir -p "$D"; T=$(mktemp -d)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-viewdupcol-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/viewdupcol-*-"$PORT"-*.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
# one case: a fresh database on each side, the statements, the two outputs
one() { # <name> <statements, each ended by ^>
    local s f
    for s in "$REAL" "$PORT"; do
        f="$D/viewdupcol-$1-$PORT-$s.fdb"; rm -f "$f"
        echo "create database '127.0.0.1/$s:$f' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
        printf 'SET LIST ON;\nSET TERM ^;\n%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$s:$f" 2>&1 |
            grep -v '^$' | sed 's/[ \t]\+/ /g' >"$T/$1.$s"
        rm -f "$f"
    done
}
cases="$T/cases"
cat >"$cases" <<'CASES'
d1|create table t(a int, b int)^ commit^ create view v as select a, b, a from t^ commit^ select rdb$relation_name from rdb$relations where rdb$relation_name='V'^
d2|create table t(a int, b int)^ commit^ create view v (x, x) as select a, b from t^ commit^ select rdb$relation_name from rdb$relations where rdb$relation_name='V'^
d3|create table t(a int, b int)^ commit^ create view v as select t.a, u.a from t, t u^ commit^ select rdb$relation_name from rdb$relations where rdb$relation_name='V'^
d4|create table t(a int, b int)^ commit^ create view v as select a, b as a from t^ commit^ select rdb$relation_name from rdb$relations where rdb$relation_name='V'^
d5|create table t(a int, b int)^ commit^ create view v (x, y) as select a, b, a from t^ commit^
d6|create table t(a int, b int)^ commit^ create view v (x, y, z) as select a, b from t^ commit^
d7|create table t(a int, b int)^ commit^ create view v as select a, b, a from t^ create view v as select a from t^ commit^ select rdb$relation_name from rdb$relations where rdb$relation_name='V'^
d8|create table t(a int, b int)^ commit^ create view v as select a from t^ commit^ recreate view v as select a, a from t^ commit^ select count(*) from rdb$relation_fields where rdb$relation_name='V'^
d9|create table t(a int, b int)^ commit^ create or alter view v as select a, b, b from t^ commit^
d10|create table t(a int, b int)^ commit^ create view v as select a, b, a from t^ select 1 from rdb$database^ commit^ select count(*) from rdb$relation_fields where rdb$relation_name='V'^
d11|create table t(a int, b int)^ commit^ create view v as select a from t^ commit^ create or alter view v as select a, b, b from t^ commit^ select count(*) from rdb$relation_fields where rdb$relation_name='V'^
d12|create table t(a int, b int)^ commit^ create or alter view v (x, y, x) as select a, b, a from t^ commit^ select count(*) from rdb$relations where rdb$relation_name='V'^
CASES
# four at a time; the server is a background job too, so each case's job is
# waited for by its own id
n=0; jobs=()
while IFS='|' read -r name sql; do
    one "$name" "$sql" </dev/null & jobs+=($!)
    n=$((n + 1))
    if [ ${#jobs[@]} = 4 ]; then wait "${jobs[@]}"; jobs=(); fi
done <"$cases"
[ ${#jobs[@]} = 0 ] || wait "${jobs[@]}"
fail=0
while IFS='|' read -r name _; do
    e="$T/$name.$REAL"; f="$T/$name.$PORT"
    if [ ! -s "$e" ]; then echo "FAIL $name: the engine printed nothing"; fail=1
    elif cmp -s "$e" "$f"; then echo "OK   $name [$(paste -sd'|' "$e" | cut -c1-150)]"
    else echo "DIFF $name"; diff "$e" "$f" | head -12 | sed 's/^/     /'; fail=1; fi
done <"$cases"
echo "ran $n cases"
exit $fail
