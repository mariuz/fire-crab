#!/bin/bash
# AN AGGREGATE OF AN EXPRESSION INSIDE A LARGER ONE: MAX(UPPER(N)) || '!',
# MAX(A + 1) - MIN(A), HAVING MAX(F * 2) > 3 - each value kind a MIN or a MAX
# can answer, with its description. And an aggregate over a context word:
# MAX(CURRENT_DATE), COUNT(CURRENT_TIMESTAMP), MAX(USER), beside a column whose
# quoted name is that word.
#
#   qa/serve-real-aggtyped.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4207}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; ENG="$D/aggtyped-eng-$PORT.fdb"; FC="$D/aggtyped-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
cat >"$T/ddl" <<'SQL'
create table t (id int, n varchar(9), c char(4), f double precision, r float, b boolean, a timestamp, w varchar(9) character set win1252, u varchar(5) character set utf8, "CURRENT_DATE" int, "USER" int);
create table z (id int, n varchar(9), a timestamp); commit;
insert into t values (1, 'abc', 'x', 1.5, 0.5, true, timestamp '2020-01-01 10:00:00', 'p', 'x', 7, 8);
insert into t values (1, 'abd', 'y', 2.5, 1.5, false, timestamp '2021-01-01 10:00:00', 'q', 'y', 9, 6);
insert into t values (2, null, null, null, null, null, null, null, null, null, null); commit;
create view v as select max(current_date) d, count(localtime) n from t; commit;
SQL
echo "create database '127.0.0.1/$REAL:$ENG';" | "$ISQL" -q -user "$U" -pas "$P" >"$T/build" 2>&1
[ -s "$ENG" ] && [ ! -s "$T/build" ] || { echo "FAIL building the fixture"; head -5 "$T/build"; exit 1; }
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$REAL:$ENG" <"$T/ddl" >"$T/ddl.out" 2>&1
[ ! -s "$T/ddl.out" ] || { echo "FAIL building the fixture"; head -5 "$T/ddl.out"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-aggtyped-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$ENG" "$FC"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0; ran=0
ask() { printf 'set heading off;\n%s\n' "$2" | timeout 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | sed 's/  */ /g; s/^ //; s/ $//' | grep -v '^$' | paste -sd'|'; }
same() { # <label> <sql>
    local e f; ran=$((ran + 1)); e=$(ask "127.0.0.1/$REAL:$ENG" "$2"); f=$(ask "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1 [$e]"; else echo "DIFF $1"; echo "     engine: $e"; echo "     fc:     $f"; fail=1; fi
}
d='set sqlda_display on;'
same "a text" "select max(upper(n)) || '!' from t; select iif(max(upper(n)) = 'ABD', 1, 0) from t; select coalesce(max(upper(n)), 'none') from t where id = 2; select max(c || n) || c from t group by c order by c;"
same "a text, described" "$d select max(upper(n)) || '!', max(c || n) || 'zz', max(upper(w)) || w, max(u || 'z') || 'z' from t group by w;"
same "a double and a float" "select max(f * 2) + 1, min(f * 2) * max(id), coalesce(max(f / 2), 0) from t; select id from t group by id having max(f * 2) > 3; select coalesce(max(f * 2), -1) from t group by id order by id;"
same "a double and a float, described" "$d select max(f * 2) + 1, coalesce(max(coalesce(r, 0)), 0) from t;"
same "a date and a time" "select max(a + 1) - min(a), max(cast(a as date)) + 1, extract(year from max(dateadd(1 day to a))), coalesce(max(cast(a as time)), time '00:00') from t; select datediff(day from max(a + 1) to date '2020-02-01') from t;"
same "a date in HAVING" "select id from t group by id having max(cast(a as date)) = date '2021-01-01'; select id, max(cast(a as date)) - 1 from t group by id having max(a + 1) is null;"
same "a date and a time, described" "$d select max(a + 1) - min(a), max(cast(a as date)) + 1, coalesce(max(cast(a as time)), time '00:00'), max(cast(a as timestamp with time zone)) + 1 from t;"
same "ordered by one" "select id, max(upper(n)) || '-' || min(lower(n)) from t group by id having max(upper(n)) > 'A' or count(*) = 1 order by max(upper(n)) || 'x' desc;"
same "a null test" "select id from t group by id having max(a + 1) is null; select id from t group by id having max(upper(n)) is not null; select id from t group by id having max(a) is null and min(f * 2) is null; select id from t group by id having count(n) is null;"
same "a text joined with a literal" "select upper(max(n || 'zz')), char_length(max(n || 'zz')), substring(min(n || 'zz') from 2) from t; select char_length(max(user)), max(user) || '!', iif(max(current_role) = 'NONE', 1, 0) from t;"
same "a boolean as a condition" "select id from t group by id having max(b); select id from t group by id having not min(b); select id from t group by id having (max(b)) and count(*) > 1; select id from t group by id having max(b) is not true; select iif(max(b), 'y', 'n'), case when min(b) then 1 when max(b) then 2 end, max(b) and count(*) > 2, max(id > 1) from t;"
same "in parentheses, compared" "select id from t group by id having (max(id)) > 1; select id from t group by id having (max(n)) like 'ab%'; select id from t group by id having ((max(id)) > 1 or (count(*)) = 9); select id from t group by id having (max(id)) in (1, 5); select iif((max(id)) > 1, 1, 0) from t;"
same "over no row" "select max(upper(n)) || '!', max(a + 1) - 1, count(current_date), max(current_date) from z; select id, max(current_date) from z group by id;"
same "a clock keyword" "select count(current_timestamp), count(distinct current_date), max(current_date) - current_date, count(current_date) filter (where id = 1) from t; select iif(max(localtimestamp) = localtimestamp, 1, 0), iif(min(current_timestamp) = current_timestamp, 1, 0) from t; select id, count(localtime) over (partition by id) from t order by id;"
same "a clock keyword in HAVING, a view, a subquery" "select id from t group by id having max(current_date) = current_date order by id; select d - current_date, n from v; select count(*) from t where current_date = (select max(current_date) from t);"
same "the user and the role" "select max(user), min(current_role), char_length(max(current_user)) from t; select count(current_connection), count(current_transaction), count(user) from t;"
same "the user, described" "$d select max(user), min(current_role), count(user) from t; select current_user, current_role, user || 'x' from t where id = 2;"
same "over a derived table" "select iif(max(x) > 1, 'more', 'one'), max(x) + 1, count(*) * 2 from (select id x from t); select case when max(x) > 99 then 5 end from (select id x from t) where x > 1; select max(x) > 1 from (select id x from t); select max(x) + 1 from (select id x from t) where x > 99; select max(x) + 1 from (select id x from t) having count(*) > 99; with c as (select id x from t) select count(*) + 1 from c;"
same "over a view, a join, a union" "select max(n) + 1 from v; select iif(count(*) > 1, 'more', 'one'), max(a.id) + min(b.id) from t a join t b on a.id = b.id; select 'n' || count(*) from t a left join t b on a.id = b.id + 1; select count(distinct x) + 1 from (select id x from t union all select id + 1 from t); select (select max(x) + 1 from (select id x from t)) from rdb\$database;"
same "over a derived table, described" "$d select max(x) + 1, count(*) * 2, iif(count(*) > 1, 'more', 'one') from (select id x from t);"
same "a subquery's date, double, time" "select id, (select max(cast(a as date)) from t), (select max(cast(a as date)) from t) + id, (select avg(id * 1e0) from t) * 2 from t order by id; select (select max(a) from t), (select max(cast('10:11:12.3456' as time)) from t) from rdb\$database;"
same "a subquery's date, double, described" "$d select (select max(cast(a as date)) from t), (select avg(id * 1e0) from t), (select cast(1 as float) from rdb\$database), (select cast(1.5 as decfloat(16)) from rdb\$database) from t where id = 2;"
same "columns named so" "select max(\"CURRENT_DATE\"), min(\"USER\"), count(distinct \"CURRENT_DATE\") from t;"
# not a boolean: refused by both
for q in "select id from t group by id having max(id)" "select iif(max(n), 1, 0) from t" "select id from t where max(b)"; do
    ran=$((ran + 1))
    for s in "127.0.0.1/$REAL:$ENG" "127.0.0.1/$PORT:$FC"; do
        case "$(ask "$s" "$q;")" in *SQLSTATE*) ;; *) echo "FAIL not refused on $s: $q"; fail=1 ;; esac
    done
done
echo "ran $ran checks"
exit $fail
