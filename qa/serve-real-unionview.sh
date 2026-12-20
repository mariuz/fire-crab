#!/bin/bash
# A VIEW OVER A UNION, beside the engine: its BLR, the tables it names in
# RDB$VIEW_RELATIONS (the union is context 1, its branches 2..), each column's
# own domain, then its rows, read plainly, filtered, joined and from a body.
#
#   qa/serve-real-unionview.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4197}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/unionview-eng.fdb"; FC="$D/unionview-fc.fdb"; LOG="/tmp/fc-serve-unionview-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int, n numeric(9,2), d double precision, s varchar(5), dt date);
create table u (id int, x bigint, s varchar(9), dt date);
commit;
insert into t values (1, 1.25, 2.5, 'ab', date '2026-01-02');
insert into t values (2, -3.33, -0.5, null, null);
insert into u values (1, 4000000000, 'abcdefghi', date '2025-12-31');
insert into u values (7, null, 'ab', date '2026-01-02');
commit;
SQL
)
[ -z "$built" ] && [ -f "$ENG" ] || { echo "FAIL building the fixture: $built"; exit 1; }
cp "$ENG" "$FC" && chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 50 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
ask() { printf 'set list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -v '^$'; }
both() { e=$(ask "127.0.0.1/3050:$ENG" "$1"); f=$(ask "127.0.0.1/$PORT:$FC" "$1"); ran=$((ran + 1)); }
verdict() { if [ "$e" = "$f" ]; then echo "OK   $1"; else echo "DIFF $1"; printf '     engine: %s\n     fc:     %s\n' "${e//$'\n'/ | }" "${f//$'\n'/ | }"; fail=1; fi; }
same() { # <label> <sql>: the engine answers rows, and fc the same
    both "$2"
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    verdict "$1"
}

raises() { # <label> <sqlstate> <sql>: both with this state, alike
    both "$3"
    case "$e" in *"SQLSTATE = $2"*) verdict "$1" ;; *) echo "FAIL $1: the engine does not raise $2: $e"; fail=1 ;; esac
}
n=0
view() { # view <label> <columns or nothing> <select>
    n=$((n + 1)); v="VU$n"
    same "$1" "create view $v $2 as $3; commit;
select hex_encode(cast(rdb\$view_blr as varchar(4000) character set octets)) h, rdb\$format f, cast(rdb\$view_source as varchar(400)) s from rdb\$relations where rdb\$relation_name = '$v';
select rdb\$relation_name r, rdb\$view_context c, rdb\$context_name n, rdb\$context_type t, rdb\$relation_schema_name s from rdb\$view_relations where rdb\$view_name = '$v' order by 2;
select f.rdb\$field_name f, f.rdb\$base_field b, f.rdb\$view_context c, f.rdb\$update_flag u, f.rdb\$null_flag z, d.rdb\$field_type t, d.rdb\$field_scale sc, d.rdb\$field_length l, d.rdb\$field_sub_type st, d.rdb\$field_precision p, d.rdb\$character_length cl, d.rdb\$character_set_id cs, hex_encode(cast(d.rdb\$computed_blr as varchar(400) character set octets)) cb from rdb\$relation_fields f join rdb\$fields d on d.rdb\$field_name = f.rdb\$field_source where f.rdb\$relation_name = '$v' order by f.rdb\$field_position;
select * from $v order by 1; select count(*) from $v;"
}
while IFS='|' read -r label cols q; do view "$label" "$cols" "$q"; done <<'Q'
two plain columns||select id from t union all select id from u
duplicates dropped||select id from t union select id from u
an INTEGER beside a BIGINT||select id from t union all select x from u
an INTEGER beside a NUMERIC|(a)|select id from t union all select n from t
a product beside its factor|(a)|select n * n from t union all select n from t
two columns, two widths|(a, b)|select id, s from t union all select x, s from u
a literal, an alias and a system table|(a)|select id from t a where id > 1 union all select 1 from rdb$database
three branches|(a)|select id from t union all select id from u union all select x from u
a NULL|(a)|select id from t union all select null from u
dates||select dt from t union all select dt from u
an expression beside a column|(a)|select id + 1 from t union all select id from u
a double beside a NUMERIC|(a)|select d * 2 from t union all select n from t
ABS beside its column|(a)|select abs(n) from t union all select n from t
a quotient beside its column|(a)|select n / n from t union all select n from t
MOD beside an INTEGER|(a)|select mod(n, 2) from t union all select id from t
a length beside a BIGINT|(a)|select char_length(s) from t union all select x from u
days between dates|(a)|select dt - date '2025-01-01' from t union all select id from u
conditions in both||select id, s from t where s is not null union all select id, s from u where id > 1
Q
same "filtered" "select * from vu6 where b = 'ab' order by 1;"
same "joined to a table" "select a.id, b.s from vu1 a join u b on b.id = a.id order by 1, 2;"
same "grouped" "select id, count(*) c from vu1 group by id order by 1;"
same "from a body" "set term ^; create procedure pu returns (v bigint) as begin for select id from vu1 order by id into :v do suspend; end^ set term ;^ commit; select * from pu;"
same "a table for the bodies" "create table l (v varchar(60)); commit; select count(*) from l;"
for q in "-d from t union all select s from u" "abs(d) from t union all select id from u" "dt from t union all select s from u" "x * x from u union all select s from t" "n / n from t union all select n from t"; do
    n=$((n + 1)); same "in a body: $q" "delete from l; set term ^; create procedure p$n as declare v varchar(60); begin for select $q into :v do insert into l (v) values (:v); end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(4000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; execute procedure p$n; select * from l order by v; commit;"
done
same "a negated double at BIGINT's edge, in a body" "create table edge (d double precision); commit; insert into edge values (-9.2233720368547758e18); commit; set term ^; create procedure e1 returns (v bigint) as begin select mod(d, 2) from edge into :v; suspend; end^ create procedure e2 returns (v double precision) as begin select -d from edge into :v; suspend; end^ create procedure e3 returns (v bigint) as begin v = mod(-9223372036854774784e0, 2); suspend; end^ commit^ select * from e2^ select * from e3^ set term ;^"
raises "...past it, in a body" 22003 "select * from e1;"
raises "...past it, in a query" 22003 "select mod(-9223372036854775807e0, 2) from rdb\$database;"
raises "read-only" 42000 "insert into vu1 values (9);"
raises "a column list too short" 07002 "create view bad (a) as select id, s from t union all select id, s from u;"
raises "an expression without a name" 42000 "create view bad as select id + 1 from t union all select id from u;"
same "dropped" "drop procedure pu; drop view vu1; commit; select count(*) from rdb\$relations where rdb\$relation_name = 'VU1'; select count(*) from rdb\$view_relations where rdb\$view_name = 'VU1';"

kill $srv; wait $srv 2>/dev/null
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi
echo "ran $ran checks"
exit $fail
