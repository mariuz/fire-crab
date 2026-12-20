#!/bin/bash
# THREE STATEMENT FORMS, beside the engine: a parenthesised query as a whole
# statement with a clause after it, a nested routine whose parameters have
# defaults, and a FOR SELECT grouped by COALESCE, a system function or DECODE.
# A clause after the parenthesis is the query's own, unless the query is ordered
# or limited itself, when it is a derived table. The routines are compared as
# stored, byte by byte, and the engine runs them off fc's file.
#
#   qa/serve-real-stmtforms.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4184}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/stmtforms-eng.fdb"; FC="$D/stmtforms-fc.fdb"; LOG="/tmp/fc-serve-stmtforms-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int, x int, s varchar(5)); create table w (id int, x int);
commit;
insert into t values (1, 10, 'a'); insert into t values (2, null, 'b'); insert into t values (3, 30, 'b');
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

refused() { # <label> <sql>: the engine does something else with it, fc refuses
    both "$2"
    if [ "$e" != "$f" ] && [[ "$f" == "Statement failed, SQLSTATE = 42000"$'\n'"Dynamic SQL Error" ]]; then echo "OK   $1 (refused, as recorded)"; else echo "DIFF recorded refusal: $1"; printf '     engine: %s\n     fc:     %s\n' "${e//$'\n'/ | }" "${f//$'\n'/ | }"; fail=1; fi
}
echo "-- a parenthesised query --"
while IFS='|' read -r label q; do same "$label" "$q;"; done <<'Q'
alone|(select id from t)
ROWS after an order|(select id from t order by id) rows 1
ROWS m TO n|(select id from t order by id desc) rows 2 to 3
ORDER BY after|(select id from t) order by 1 desc
by a column not selected|(select id from t) order by x
by an expression|(select id from t) order by id + 1
by an alias|(select id k from t) order by k desc
by a qualified column|(select t.id from t) order by t.id
twice in parentheses|((select id from t order by id)) rows 2
OFFSET after|(select id from t order by id) offset 1 rows
FETCH after|(select id from t order by id) fetch first row only
FIRST inside, ROWS after|(select first 2 id from t order by id) rows 1
FETCH inside, ROWS after|(select id from t order by id fetch first 2 rows only) rows 1
ordered twice|(select x a from t order by id) order by a nulls last rows 2
a union inside|(select id from t union select 7 from rdb$database) order by 1 desc
DISTINCT|(select distinct s from t) order by 1 desc
an aggregate|(select count(*) from t)
Q
refused "ROWS inside" "(select id from t order by id rows 2) rows 1;"
refused "an unnamed column in an ordered one" "(select id + 1 from t order by id) rows 1;"
refused "FOR UPDATE after" "(select id from t order by id) for update;"

echo "-- routines, as stored and as run --"
n=0
proc() { # <label> <outputs and body>
    n=$((n + 1)); local p="P$n"
    same "$1" "set term ^; create procedure $p returns $2^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(2000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = '$p'; select * from $p;"
}
proc "a nested function, its argument left out" "(r int) as declare function f(a int = 3) returns int as begin return a * 2; end begin r = f(); suspend; r = f(5); suspend; end"
proc "the last one left out" "(r int) as declare function f(a int, b int default 4) returns int as begin return a * b; end begin r = f(2); suspend; r = f(2, 3); suspend; end"
proc "text, a negative number, NULL" "(r varchar(30)) as declare function f(a varchar(9) = 'a''b', b int = -5, c int default null) returns varchar(30) as begin return a || b || coalesce(c, '-'); end begin r = f(); suspend; r = f('x', 2); suspend; end"
proc "a nested procedure" "(r int) as declare procedure q(a int = 7, b int default -2) returns (z int) as begin z = a * b; end begin execute procedure q returning_values r; suspend; execute procedure q(3) returning_values r; suspend; execute procedure q(3, 4) returning_values r; suspend; end"
proc "COALESCE, by position" "(a int, b int) as begin for select coalesce(x, 0), count(*) from t group by 1 into :a, :b do suspend; end"
proc "COALESCE, written out, HAVING" "(a int, b int) as begin for select coalesce(x, 0), count(*) from t group by coalesce(x, 0) having coalesce(x, 0) >= 0 into :a, :b do suspend; end"
proc "over two columns" "(a int, b int) as begin for select coalesce(x, id), count(*) from t group by 1 into :a, :b do suspend; end"
proc "over a grouped column" "(a int, b int) as begin for select coalesce(x, 0), count(*) from t group by x into :a, :b do suspend; end"
proc "a system function" "(a int, b int) as begin for select abs(x), count(*) from t group by 1 having count(*) > 0 into :a, :b do suspend; end"
proc "DECODE, ordered" "(a int, b int) as begin for select decode(s, 'a', 1, 2), count(*) from t group by 1 order by 1 into :a, :b do suspend; end"
proc "CASE" "(a varchar(20), b int) as begin for select case when x > 10 then 1 else 0 end, count(*) from t group by 1 into :a, :b do suspend; end"
proc "NULLIF" "(a int, b int) as begin for select nullif(x, 10), count(*) from t group by 1 into :a, :b do suspend; end"
proc "an expression over the key" "(a int, b int) as begin for select coalesce(x, 0) + 1, count(*) from t group by coalesce(x, 0) into :a, :b do suspend; end"
# a scalar subquery whose item is an expression
while IFS='|' read -r label b; do proc "$label" "(a int) as begin $b end"; done <<'Q'
a subquery's expression|a = (select x + 1 from t where id = 3); suspend;
...a function|a = (select coalesce(x, 0) from t where id = 2); suspend;
...a literal|a = (select 5 from t where id = 3); suspend;
over an aggregate|a = (select max(id) + 1 from t); suspend;
over two|a = (select max(x) - min(x) from t); suspend;
over one twice|a = (select max(id) * max(id) from t); suspend;
with a WHERE|a = (select coalesce(max(id), 0) + 1 from t where id < 3); suspend;
over COUNT(*)|a = (select 1 + count(*) from t); suspend;
negated|a = (select -max(id) from t); suspend;
cast|a = (select cast(max(id) as bigint) from t); suspend;
with an outer column|for select (select max(t2.id) + t.x from t t2) from t into :a do suspend;
in a WHERE, correlated|for select id from t where id < (select max(t2.id) + 1 from t t2 where t2.id <> t.id) into :a do suspend;
...with no aggregate|for select id from t where id < (select t2.id + 1 from t t2 where t2.id = t.id) into :a do suspend;
in an IF|if ((select max(id) + 1 from t) > 2) then a = 1; suspend;
two, added|a = (select x from t where id = 3) + (select max(id) from t); suspend;
two, in COALESCE|a = coalesce((select x from t where id = 2), (select max(id) from t)); suspend;
two, under AND in an IF|if ((select max(id) from t) > 2 and (select x from t where id = 3) > 2) then a = 1; suspend;
two, as an item|for select (select x from t where id = 3) + (select max(id) from t) from t into :a do suspend;
two, in a WHERE|select max(id) from t where x > (select id from t where id = 3) + (select max(id) from t) into :a; suspend;
Q
wrote() { # <label> <statement>: what it leaves in W, and its stored form
    n=$((n + 1)); local p="P$n"
    same "$1" "set term ^; create procedure $p returns (a int) as begin delete from w; insert into w (id, x) values (1, 10); $2 select count(*) from w into :a; suspend; end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(2000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = '$p'; select * from $p; commit; select id, x from w order by id;"
}
wrote "INSERT of the next number" "insert into w (id, x) values ((select max(id) + 1 from w), 5);"
wrote "INSERT, the subquery inside" "insert into w (id, x) values ((select coalesce(max(id), 0) from w) + 1, 5);"
wrote "UPDATE from one" "update w set x = (select max(id) + 1 from t) where id = 1;"
refused "a column beside the aggregate" "set term ^; create procedure px returns (a int) as begin a = (select id + max(id) from t); suspend; end^"
refused "a subquery in the item of one" "set term ^; create procedure px returns (a int) as begin a = (select max(id) + (select min(id) from t) from t); suspend; end^"
refused "a required argument left out" "set term ^; execute block returns (r int) as declare function f(a int, b int = 3) returns int as begin return a * b; end begin r = f(); suspend; end^"
refused "one too many" "set term ^; execute block returns (r int) as declare function f(a int, b int = 3) returns int as begin return a * b; end begin r = f(1, 2, 3); suspend; end^"
refused "a column under an expression key" "set term ^; create procedure px returns (a int, b int) as begin for select x, count(*) from t group by coalesce(x, 0) into :a, :b do suspend; end^"

echo "-- the ENGINE over fc's file --"
kill $srv; wait $srv 2>/dev/null
bad=0; for k in $(seq 1 $n); do
    e=$(ask "127.0.0.1/3050:$ENG" "select * from p$k;"); f=$(ask "127.0.0.1/3050:$FC" "select * from p$k;")
    [ "$e" = "$f" ] || { bad=$((bad + 1)); echo "     P$k: [${f//$'\n'/ | }]"; }
done
ran=$((ran + 1)); if [ $bad = 0 ]; then echo "OK   it runs all $n procedures, with its own rows"; else echo "DIFF $bad procedures answer otherwise"; fail=1; fi
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi

echo "ran $ran checks"
exit $fail
