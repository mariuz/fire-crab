#!/bin/bash
# CREATE VIEW OVER A DERIVED TABLE, made by the engine and by fcwire in two
# files, and BOTH files' catalogs then read by the ENGINE: RDB$VIEW_BLR (the
# derived table folded into the view's rse), RDB$VIEW_RELATIONS (a derived
# table's streams named down its chain of aliases, `"X" "PUBLIC"."T"`; a UNION
# inside takes a context no row records), RDB$RELATION_FIELDS and RDB$FIELDS
# (every column a derived table yields is an expression column with computed
# BLR; a stored table's column beside it keeps its base field), and the rows
# the view answers - a bare `*` written out item by item, a derived table
# without an alias (its tables named for themselves: "PUBLIC"."T", or the
# inner alias alone), an aggregate over a derived table (the aggregate's rse
# with the derived stream inside). Boundary: a derived table inside a derived
# table.
#
#   qa/serve-real-derivedview.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4218}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; mkdir -p "$D"; T=$(mktemp -d)
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-derivedview-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/derivedview-*-"$PORT"-*.fdb' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
CAT='set list on;
select rdb$view_name, rdb$relation_name, rdb$view_context, rdb$context_name, rdb$context_type from rdb$view_relations order by 1, 3;
select r.rdb$relation_name, r.rdb$dbkey_length, cast(cast(r.rdb$view_blr as blob sub_type 0) as varchar(800) character set octets) vb from rdb$relations r where r.rdb$view_blr is not null and r.rdb$system_flag = 0 order by 1;
select rf.rdb$relation_name, rf.rdb$field_name, rf.rdb$field_source, rf.rdb$view_context, rf.rdb$base_field, rf.rdb$field_position, rf.rdb$update_flag, f.rdb$field_type, f.rdb$field_length, f.rdb$field_scale, f.rdb$field_sub_type, f.rdb$field_precision, f.rdb$character_set_id, f.rdb$null_flag, cast(cast(f.rdb$computed_blr as blob sub_type 0) as varchar(400) character set octets) cb from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name = rf.rdb$field_source join rdb$relations r on r.rdb$relation_name = rf.rdb$relation_name where r.rdb$view_blr is not null and r.rdb$system_flag = 0 order by 1, 6;
select * from v;'
# one case: the statements on each server in a file of its own, then each
# file's catalog through the engine
one() { # <name> <statements>
    local s f
    for s in "$REAL" "$PORT"; do
        f="$D/derivedview-$1-$PORT-$s.fdb"; rm -f "$f"
        echo "create database '127.0.0.1/$s:$f' page_size 8192;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
        printf '%s\n' "$2" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$s:$f" >"$T/$1.ddl.$s" 2>&1
        chmod 666 "$f" 2>/dev/null
        printf '%s\n' "$CAT" | timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$f" 2>&1 |
            grep -v '^$' | sed 's/[ \t]\+/ /g' >"$T/$1.$s"
        rm -f "$f"
    done
}
cases="$T/cases"
cat >"$cases" <<'CASES'
w1|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t tt) x; commit;
w2|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select x.a, u.b from (select a from t) x join u on x.a = u.c; commit;
w3|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select t.a, u.b from t join u on t.a = u.c) x; commit;
w5|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t union all select c from u) x; commit;
w7|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a, count(*) n from t group by a) x; commit;
w8|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select first 1 a from t) x; commit;
w9|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select distinct a from t) x; commit;
w10|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t) x where x.a > 0; commit;
w11|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select 1 as k, a + 1 as a1 from t) x; commit;
w12|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select 1 as a from rdb$database) x; commit;
w13|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v (p, q) as select x.a, x.b from (select a, b from t) x where x.a > 1; commit;
w6|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t) x, (select c from u) y; commit;
s1|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t) x join u on x.a = u.c; commit;
s2|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from t, (select c from u) y; commit;
s3|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t) x join u uu on x.a = uu.c; commit;
s4|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select x.*, u.c from (select a, b from t) x join u on x.a = u.c; commit;
s5|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t) x left join (select c, b from u) y on x.a = y.c; commit;
n1|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select a from t); commit;
n2|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select a from (select a from t); commit;
n3|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select max(i) as m from (select a as i from t); commit;
n4|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select a from (select a from t tt); commit;
n5|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select * from (select 1 as a from rdb$database); commit;
n6|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into u values(2,'q'); commit; create view v as select a + 1 as a1 from (select a from t); commit;
g1|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into t values(2,'z'); insert into u values(2,'q'); commit; create view v as select max(x.i) as m from (select a as i from t) x; commit;
g2|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into t values(2,'z'); insert into u values(2,'q'); commit; create view v as select x.a, count(*) as n from (select a from t) x group by x.a; commit;
g3|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into t values(2,'z'); insert into u values(2,'q'); commit; create view v as select a, count(*) as n, min(b) as mb from (select a, b from t where a > 0) group by a having count(*) > 1; commit;
g4|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into t values(2,'z'); insert into u values(2,'q'); commit; create view v as select count(*) as n from (select a + 1 as a1 from t tt) x; commit;
g5|create table t(a int, b varchar(5)); create table u(c int, b varchar(5)); commit; insert into t values(1,'x'); insert into t values(2,'y'); insert into t values(2,'z'); insert into u values(2,'q'); commit; create view v as select sum(a) + 1 as s from (select a from t) x where x.a > 1; commit;
CASES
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
    if ! grep -q 'RDB$VIEW_NAME' "$e"; then echo "FAIL $name: the engine stored no view"; fail=1
    elif cmp -s "$e" "$f"; then echo "OK   $name [$(grep -m1 '^VB ' "$e" | cut -c1-90)]"
    else echo "DIFF $name ($(head -c 120 "$T/$name.ddl.$PORT" | tr '\n' ' '))"; diff "$e" "$f" | head -12 | sed 's/^/     /'; fail=1; fi
done <"$cases"
echo "ran $n cases"
exit $fail
