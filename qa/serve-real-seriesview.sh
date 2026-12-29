#!/bin/bash
# VIEWS AND PROCEDURES OVER GENERATE_SERIES, beside the engine.
#
# A view keeps blr_table_value_fun: the subcode, the context, the quoted alias,
# the arguments with a step left out as a literal 1, the column's type and name.
# The column is a computed one and the series has no RDB$VIEW_RELATIONS row.
# Everything stored is compared byte by byte, then the engine reads fc's file.
# With it, CROSS JOIN in a view, over tables too.
#
#   qa/serve-real-seriesview.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4178}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/seriesview-eng.fdb"; FC="$D/seriesview-fc.fdb"; LOG="/tmp/fc-serve-seriesview-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int); create table u (k int); create table log (x bigint);
commit;
insert into t values (1); insert into t values (2); insert into u values (2); insert into u values (3);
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

# the view made on both, then what the catalog holds of it and what it answers
blr="select hex_encode(cast(rdb\$view_blr as varchar(900) character set octets)) h from rdb\$relations where rdb\$relation_name ="
cols="select r.rdb\$field_name f, r.rdb\$base_field b, r.rdb\$view_context x, r.rdb\$update_flag u, f.rdb\$field_type t, f.rdb\$field_scale s, f.rdb\$field_precision p, f.rdb\$field_sub_type st, hex_encode(cast(f.rdb\$computed_blr as varchar(300) character set octets)) cb from rdb\$relation_fields r join rdb\$fields f on r.rdb\$field_source = f.rdb\$field_name where r.rdb\$relation_name ="
ctx="select rdb\$relation_name r, rdb\$view_context c, rdb\$context_name n from rdb\$view_relations where rdb\$view_name ="
dep="select rdb\$depended_on_name dn, rdb\$field_name fn from rdb\$dependencies where rdb\$dependent_name ="
n=0; made=()
view() { # <label> <column list or ''> <select> [<order by>]
    n=$((n + 1)); local v="V$n"; made+=("$v|${4:-}")
    same "$1" "create view $v $2 as $3; commit; $blr '$v'; $cols '$v' order by r.rdb\$field_position; $ctx '$v' order by 2; $dep '$v' order by 1, 2; select * from $v ${4:-};"
}
echo "-- views: the stored form, the columns, the rows --"
view "two arguments" "" "select n from generate_series(1, 5) as g(n)"
view "a step, qualified" "" "select g.n from generate_series(1, 10, 3) g(n)"
view "downwards" "" "select n from generate_series(-1, -5, -2) as g(n)"
view "a star" "" "select * from generate_series(1, 3) as g(n)"
view "a star over an unnamed column" "(a)" "select * from generate_series(1, 3) g"
view "quoted names" "" "select \"n\" from generate_series(1, 2) as \"g\"(\"n\")"
view "computed arguments" "" "select n from generate_series(1 + 1, 2 * 3) as g(n)"
view "past an integer" "" "select n from generate_series(1, 5000000000, 2500000000) as g(n)"
view "an INT128" "" "select n from generate_series(1, cast(5 as int128)) as g(n)"
view "a scaled cast" "" "select n from generate_series(1, cast(3 as numeric(9, 2))) as g(n)"
view "tenths, a computed column, a WHERE" "" "select n, n * 2 d from generate_series(1.0, 3.0, 0.5) as g(n) where n > 1"
view "a NULL limit has no rows" "" "select n from generate_series(1, null) as g(n)"
view "aggregates over 500" "" "select count(*) c, sum(n) s from generate_series(1, 500) as g(n)"
view "distinct" "" "select distinct n from generate_series(1, 3) as g(n)" "order by 1"
view "its own ORDER BY" "" "select n from generate_series(1, 9) as g(n) order by n desc"
view "joined to a table" "" "select t.id, g.n from t join generate_series(1, 3) as g(n) on g.n <= t.id" "order by 1, 2"
view "before a LEFT JOIN" "" "select g.n, t.id from generate_series(1, 3) as g(n) left join t on t.id = g.n" "order by 1"
view "a comma list, a star" "" "select * from t, generate_series(1, 3) as g(n)" "order by 1, 2"
view "CROSS JOIN of two" "" "select p.n, q.m from generate_series(1, 2) as p(n) cross join generate_series(1, 2) as q(m)" "order by 1, 2"
view "CROSS JOIN of tables" "" "select t.id, u.k from t cross join u" "order by 1, 2"
view "CROSS JOIN, then an ON" "" "select t.id, u.k, w.k j from t cross join u join u w on w.k = t.id" "order by 1, 2, 3"
echo "-- used --"
same "joined and filtered" "select t.id, v1.n from t join v1 on v1.n = t.id where v1.n > 1 order by 1;"
raises "INSERT: read-only" 42000 "insert into v1 values (1);"
raises "UPDATE: read-only" 42000 "update v1 set n = 2;"
raises "DELETE: read-only" 42000 "delete from v1;"
echo "-- in a procedure: the stored form and the rows --"
pblr="select hex_encode(cast(rdb\$procedure_blr as varchar(900) character set octets)) h from rdb\$procedures where rdb\$procedure_name ="
proc() { n=$((n + 1)); same "$1" "set term ^; create procedure p$n $2^ set term ;^ commit; $pblr 'P$n'; select * from p$n $3;"; }
proc "FOR SELECT" "returns (n bigint) as begin for select n from generate_series(1, 3) as g(n) into :n do suspend; end" ""
proc "an aggregate" "returns (n bigint) as begin select sum(n) from generate_series(1, 300) as g(n) into :n; suspend; end" ""
proc "a parameter" "(k int) returns (n bigint) as begin for select n from generate_series(1, :k) as g(n) into :n do suspend; end" "(4)"
proc "a step, a WHERE, an order" "returns (n numeric(18, 1)) as begin for select g.n from generate_series(1.0, 4.0, 0.5) as g(n) where g.n > 1 order by g.n desc into :n do suspend; end" ""
proc "joined to a table" "returns (i int, n bigint) as begin for select t.id, g.n from t join generate_series(1, 3) as g(n) on g.n >= t.id order by 1, 2 into :i, :n do suspend; end" ""
proc "an INT128" "returns (n int128) as begin for select n from generate_series(1, cast(3 as int128)) as g(n) into :n do suspend; end" ""
proc "a NULL parameter" "(k int) returns (n bigint) as begin for select n from generate_series(1, :k) as g(n) into :n do suspend; end" "(null)"
proc "a loop that writes" "returns (n bigint) as declare v bigint; begin for select n from generate_series(1, 4) as g(n) into :v do insert into log values (:v); select sum(x) from log into :n; suspend; end" ""
raises "a step of zero" 42000 "set term ^; create procedure pz (k int) returns (n bigint) as begin for select n from generate_series(1, 5, :k) as g(n) into :n do suspend; end^ set term ;^ commit; execute procedure pz(0);"
raises "...in a function" 42000 "set term ^; create function fz (k int) returns bigint as declare s bigint; begin select sum(n) from generate_series(1, 5, :k) as g(n) into :s; return s; end^ set term ;^ commit; select fz(0) from rdb\$database;"
same "a function" "select fz(2) q from rdb\$database;"
same "a block" "set term ^; execute block returns (n bigint) as declare k int = 2; begin for select n from generate_series(1, 5, :k) as g(n) into :n do suspend; end^ set term ;^"
proc "a declared cursor" "returns (n bigint) as declare c cursor for (select n from generate_series(1, 3) as g(n)); begin open c; fetch c into :n; suspend; end" ""
# (refused here, the engine runs them: nothing may be stored)
for body in "returns (n bigint) as begin for select g.n from t, generate_series(1, t.id) as g(n) into :n do suspend; end"; do
    ran=$((ran + 1)); f=$(ask "127.0.0.1/$PORT:$FC" "set term ^; create procedure prf $body^ set term ;^ commit; select count(*) c from rdb\$procedures where rdb\$procedure_name = 'PRF';")
    if [[ "$f" == *42000* && "$f" == *" 0" ]]; then echo "OK   refused, nothing stored: ${body:20:40}.."; else echo "DIFF recorded refusal: $f"; fail=1; fi
done

echo "-- the ENGINE over fc's file --"
kill $srv; wait $srv 2>/dev/null
bad=0; for m in "${made[@]}"; do
    q="select * from ${m%%|*} ${m#*|};"
    e=$(ask "127.0.0.1/3050:$ENG" "$q"); f=$(ask "127.0.0.1/3050:$FC" "$q")
    [ "$e" = "$f" ] || { bad=$((bad + 1)); echo "     ${m%%|*}: [${f//$'\n'/ | }]"; }
done
ran=$((ran + 1)); if [ $bad = 0 ]; then echo "OK   it reads all ${#made[@]} views, with the rows of its own"; else echo "DIFF $bad views read otherwise"; fail=1; fi
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi

echo "ran $ran checks"
exit $fail
