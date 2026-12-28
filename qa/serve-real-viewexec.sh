#!/bin/bash
# VIEWS, expanded from RDB$VIEW_BLR into the request that reads them (the BLR
# route): filters, joins, aggregates, unions, subqueries, DISTINCT, computed
# columns, constants and views of views, each read plain, filtered by every
# column, joined on either side, counted, grouped, cut by FIRST and inside
# subqueries. A view's column that reads none of its streams is NULL where an
# outer join found no row, one that reads them is what it comes to over their
# NULLs. Both servers run the same statements, the engine's output the only
# expectation; the last section wants the route to have served them.
#
# Usage: qa/serve-real-viewexec.sh [port]   (default 4973)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4973}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_EXEC_SELECT_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-viewexec.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/viewexec-*.fdb' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
run() { # <port> <file>  (script on stdin)
    rm -f "$2"
    echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;" | "$ISQL" -q || return
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -vE '^[A-Z$_]+ +[0-9a-f]+:[0-9a-f]+$' # (blob ids)
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/viewexec-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/viewexec-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

views() {
cat <<'SQL'
create view v1 (id, k, n, s) as select id, k, n, s from a;
create view v2 (id, k, n, s) as select id, k, n, s from a where n>1;
create view v3 (id, k, n, s) as select id, k+1, n*2, s||'x' from a where k is not null;
create view v4 (id, k, n, s) as select a.id, b.k, a.n, b.s from a join b on b.id=a.id;
create view v5 (id, k, n, s) as select a.id, b.k, a.n, b.s from a left join b on b.id=a.id and b.n>1;
create view v6 (id, k, n, s) as select id, k, n, s from a union all select id, k, n, s from b;
create view v7 (id, k, n, s) as select id, k, n, s from a union select id, n, k, s from b;
create view v8 (id, k, n, s) as select n, count(*), max(id), min(s) from a group by n;
create view v9 (id, k, n, s) as select distinct n, mod(id,2), 3, s from a;
create view w1 (id, k, n, s) as select id, (select max(b.k) from b where b.n=a.n), coalesce(n,0), 'c' from a;
create view w2 (id, k, n, s) as select id, 7, cast(null as int), coalesce(s,'none') from a;
create view w3 (id, k, n, s) as select id, k, n, s from v2 where k<9;
create view w4 (id, k, n, s) as select x.id, y.k, x.n, y.s from v1 x join v4 y on y.id=x.id;
create view w5 (id, k, n, s) as select x.id, y.k, coalesce(y.n,-1), y.s from v1 x left join w2 y on y.id=x.id+3;
create view w6 (id, k, n, s) as select id, k, n, s from v6 union all select id, k, n, s from w1;
create view w7 (id, k, n, s) as select id, k, n, s from a where exists (select 1 from v4 where v4.id=a.id and v4.n=a.n);
create view w8 (id, k, n, s) as select n, sum(k), count(distinct s), max(s) from v6 group by n having count(*)>2;
create view w9 (id, k, n, s) as select id, k, n, s from a where id in (select id from b) or n=3;
create view x1 (id, k, n, s) as select a.id, a.k, b.n, a.s from a, b where a.id=b.id;
create view x2 (id, k, n, s) as select a.id, a.pc, a.n, a.s from a;
create view x3 (id, k, n, s) as select id, case when n>1 then k else -k end, iif(s is null, 1, 0), upper(s) from a;
create view x4 (id, k, n, s) as select 1, 2, 3, 'one' from rdb$database;
create view x5 (id, k, n, s) as select first 7 id, k, n, s from a order by id desc;
create view x6 (id, k, n, s) as select distinct a.id, b.n, mod(a.k,3), a.s||b.s from a join b on b.id=a.id;
create view x7 (id, k, n, s) as select id, row_number() over(order by id), sum(n) over(partition by k), s from a;
create view x8 (id, k, n, s) as select a.id, count(*), sum(b.n), max(b.s) from a join b on b.n=a.n group by a.id;
create view x9 (id, k, n, s) as select id, k, n, s from a where n>0 order by id rows 3 to 12;
commit;
SQL
}
statements() { # <kind>
python3 - "$1" <<'PY'
import re, sys
views = "v1 v2 v3 v4 v5 v6 v7 v8 v9 w1 w2 w3 w4 w5 w6 w7 w8 w9 x1 x2 x3 x4 x5 x6 x7 x8 x9".split()
conds = ["", "id=5", "id=5 and n=1", "n=2", "id between 3 and 6", "k is null", "s='s1'", "s starting 's'", "s is null", "id in (1,5,9)", "id=5 or n=3",
         "not (n=2)", "k=7", "id>k", "upper(s)='S2' and k>1", "id='7'"]
out = []
for v in views:
    for w in conds:
        wh = f" where {w}" if w else ""
        wv = re.sub(r"(?<!['%.\w])(id|k|n|s)(?!['\w])", r"v.\1", w)
        an = f" and ({wv})" if w else ""
        if sys.argv[1] == "rows":
            out.append(f"select id, k, n, s from {v}{wh} order by 1, 2, 3, 4;")
            out.append(f"select count(*), sum(id), min(s), max(k) from {v}{wh};")
            out.append(f"select n, count(*), min(id) from {v}{wh} group by n order by 1;")
        elif sys.argv[1] == "joins":
            out.append(f"select c.id, v.k, v.n, v.s from c join {v} v on v.id=c.id{' where '+wv if w else ''} order by 1, 2, 3, 4;")
            out.append(f"select c.id, v.id, v.k, v.n, v.s from c left join {v} v on v.id=c.id{an} order by 1, 2, 3, 4, 5;")
            out.append(f"select c.id, v.k, v.s from {v} v left join c on v.id=c.id and c.n=1{' where '+wv if w else ''} order by 1, 2, 3;")
        else:
            out.append(f"select count(*) from (select first 3 id x from {v}{wh});")
            out.append(f"select count(*) from c where exists (select 1 from {v} v where v.id=c.id{an});")
            out.append(f"select c.id, (select max(v.k) from {v} v where v.id=c.id{an}) from c order by 1;")
            out.append(f"select count(*) from c where c.id in (select v.id from {v} v{' where '+wv if w else ''});")
if sys.argv[1] == "joins":
    for v in views:
        for u in views:
            out.append(f"select count(*), sum(v.id), min(u.s), max(v.k) from {v} v join {u} u on u.id=v.id;")
            out.append(f"select count(*), count(u.id), count(u.k), count(u.n), min(u.s) from {v} v left join {u} u on u.id=v.id+20;")
print("\n".join(out))
PY
}
SETUP='create table a(id int, k int, n int, s varchar(5)); create table b(id int, k int, n int, s varchar(5)); create table c(id int, n int); commit;
set term ^; execute block as declare i int = 0; begin while (i < 24) do begin i = i + 1;
 insert into a values(:i, iif(mod(:i,7)=0, null, mod(:i*5,11)), mod(:i,4), iif(mod(:i,5)=0, null, '"'"'s'"'"'||mod(:i,3)));
 if (mod(:i,3) > 0) then insert into b values(:i, iif(mod(:i,6)=1, null, mod(:i*3,10)), mod(:i,5), iif(mod(:i,4)=0, null, '"'"'s'"'"'||mod(:i,4)));
 if (mod(:i,2) > 0) then insert into c values(:i, mod(:i,3)); end end^ set term ;^ commit;'

VIEW='alter table a add pc computed by (k*10); commit;'
KEYS='create index an on a(n); create index bk on b(k); create descending index bn on b(n); alter table a alter id set not null; alter table b alter id set not null; commit; alter table a add primary key(id); alter table b add primary key(id); create index cid on c(id); commit;'
OTHER="$(views)"
same "each view by each condition" 5000 <<< "$SETUP $VIEW $KEYS $OTHER
$(statements rows)"
same "each view joined, and to each other" 5000 <<< "$SETUP $VIEW $KEYS $OTHER
$(statements joins)"
same "FIRST, EXISTS, scalar subqueries and IN over them" 4000 <<< "$SETUP $VIEW $KEYS $OTHER
$(statements else)"
declined=$(grep -c 'exe_select declined at a view' /tmp/fc-serve-viewexec.log)
[ "$declined" = 0 ] && echo "OK   every view expanded" || { echo "FAIL $declined statement(s) declined at a view"; grep 'declined at a view' /tmp/fc-serve-viewexec.log | sort | uniq -c | sort -rn | head -5 | cut -c1-200; fail=1; }
# A VIEW'S EXPRESSION ON AN OUTER JOIN'S EMPTY SIDE is worked out over the
# NULLs below it, and a WHERE that a NULL column would fail makes the join a
# plain one. Over a collated table the wire server's own plans answer it.
OUTER="create table a(id int, k int, s varchar(5)); create table b(id int, k int, s varchar(5) character set utf8 collate unicode_ci);
insert into a values(1,1,'a'); insert into a values(2,2,null); insert into a values(3,null,'c'); insert into b values(1,1,'x'); insert into b values(5,2,null);
create view v1(id,k,s,c) as select id, coalesce(k,9), coalesce(s,'none'), 3 from b;
create view v2(id,k,s,c) as select b.id, coalesce(a.k,b.k,7), a.s||'z', iif(b.s is null,1,0) from b left join a on a.id=b.id;
create view v3(id,k,s,c) as select v1.id, v1.k+1, v1.s, v1.c from v1;
create view v4(id,k,s,c) as select id, coalesce(k,9), s, row_number() over(order by id) from b;
create view v6(id,k,s,c) as select a.id, v1.k, v1.s, v1.c from a left join v1 on v1.id=a.id;
commit;
select a.id, v.* from a left join v1 v on v.id=a.id order by 1;
select a.id, v.* from a left join v2 v on v.id=a.id order by 1;
select a.id, v.* from a left join v3 v on v.id=a.id order by 1;
select a.id, v.* from a left join v4 v on v.id=a.id order by 1;
select a.id, v.* from a left join v6 v on v.id=a.id+1 order by 1;
select a.id, v.* from v1 v right join a on v.id=a.id order by 1;
select a.id, v.* from v1 v full join a on v.id=a.id order by 1,2;
select a.id, v.* from a full join v2 v on v.id=a.id order by 1,2;
select a.id, v.* from v3 v right join a on v.id=a.id left join v1 w on w.id=a.id and v.k=10 order by 1;
select a.id, v.s from a left join v1 v on v.id=a.id where v.s='none' order by 1;
select a.id, v.k from a left join v1 v on v.id=a.id where v.k=9 and a.id>1 order by 1;
select a.id, v.k from a left join v1 v on v.id=a.id where v.k is null order by 1;
select a.id, v.k from a left join v1 v on v.id=a.id where v.k>5 order by v.k, 1;
select v.k, count(*), min(v.s) from a left join v1 v on v.id=a.id group by v.k order by 1;
select a.id, d.k from a left join (select id, coalesce(k,9) k from v1) d on d.id=a.id order by 1;
select a.id, d.k from a left join (select id, coalesce(k,9) k from b) d on d.id=a.id order by 1;
select first 2 a.id, v.s from a left join v1 v on v.id=a.id order by v.s desc, a.id;
select a.id, (select v.k from b left join v1 v on v.id=a.id and b.id=v.id where b.id=1) from a order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.s||''='none' order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.s||''='none' order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.s||''='none' order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where coalesce(v.s,'q')='none' order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where coalesce(v.s,'q')='none' order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where coalesce(v.s,'q')='none' order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k+1=10 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k+1=10 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k+1=10 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k in (9,10) order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k in (9,10) order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k in (9,10) order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k between 8 and 9 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k between 8 and 9 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k between 8 and 9 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k=9 or v.k=1 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k=9 or v.k=1 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k=9 or v.k=1 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where not v.k=1 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where not v.k=1 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where not v.k=1 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.s like 'n%' order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.s like 'n%' order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.s like 'n%' order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.s starting 'n' order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.s starting 'n' order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.s starting 'n' order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.s is not null order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.s is not null order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.s is not null order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k is distinct from 1 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k is distinct from 1 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k is distinct from 1 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k=a.id+7 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k=a.id+7 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k=a.id+7 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where a.id=2 and v.s='none' order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where a.id=2 and v.s='none' order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where a.id=2 and v.s='none' order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k>all(select id from a) order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k>all(select id from a) order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k>all(select id from a) order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.k=(select 9 from rdb\$database) order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.k=(select 9 from rdb\$database) order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.k=(select 9 from rdb\$database) order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where exists(select 1 from a x where x.id+6=v.k) order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where exists(select 1 from a x where x.id+6=v.k) order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where exists(select 1 from a x where x.id+6=v.k) order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where upper(v.s)='NONE' order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where upper(v.s)='NONE' order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where upper(v.s)='NONE' order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.c is null order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.c is null order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.c is null order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where v.id is null and v.k=9 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where v.id is null and v.k=9 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where v.id is null and v.k=9 order by 1;
select a.id, v.k, v.s from a left join v1 v on v.id=a.id where case when v.k=9 then 1 else 0 end=1 order by 1;
select a.id, v.k, v.s from v1 v right join a on v.id=a.id where case when v.k=9 then 1 else 0 end=1 order by 1;
select a.id, v.k, v.s from v1 v full join a on v.id=a.id where case when v.k=9 then 1 else 0 end=1 order by 1;"
same "a view on an outer join's empty side, under each condition" 90 <<< "${OUTER/ character set utf8 collate unicode_ci/}"
same "...the same over a collated table" 90 <<< "$OUTER"
# A SIDE OF A JOIN READ BY THE OTHER'S KEYS, wherever its relation stands:
# under a view's WHERE, a join inside, a UNION's branch, a GROUP BY.
big() {
cat <<'SQL'
create table t (id int not null primary key, k int, n int, m bigint, s varchar(6));
create index t_k on t (k); create descending index t_m on t (m);
set term ^;
execute block as declare i int = 0; begin
  while (i < 4000) do begin
    insert into t values (:i, nullif(mod(:i*7, 900), 5), mod(:i, 97), nullif(mod(:i*3, 1000), 3)-500, 's'||mod(:i, 7)); i = i + 1; end end^
set term ;^
commit;
create view b1 (id, k, n) as select id, k, n from t where n<>7;
create view b2 (id, k, n) as select a.id, b.k, a.n from t a join t b on b.id=a.id;
create view b3 (id, k, n) as select a.id, a.k, coalesce(b.n,-1) from t a left join t b on b.id=a.id+1 and b.n>50;
create view b4 (id, k, n) as select id, k, n from t union all select id, m, n from t where n<50;
create view b5 (id, k, n) as select k, max(id), count(*) from t group by k;
create view b6 (id, k, n) as select distinct id, k, 4 from t where n>3;
create view b7 (id, k, n) as select first 50 id, k, n from t;
create view b8 (id, k, n) as select b1.id, b5.k, b5.n from b1 join b5 on b5.id=b1.k;
create view b9 (id, k, n) as select b.id, b.k, a.n from t a right join t b on b.id=a.id+3000;
create view c1 (id, k, n) as select id, k, n from t union select k, id, n from t where id<900;
create view c2 (id, k, n) as select id, k, n from t where exists (select 1 from b5 where b5.id=t.k and b5.n>4);
commit;
SQL
python3 - <<'P'
V='t b1 b2 b3 b4 b5 b6 b7 b8 b9 c1 c2'.split()
agg='count(*), count(v.id), sum(v.id), sum(v.k), min(v.n)'
for v in V:
    for kind in ('', 'left ', 'right '):
        for c in ('id', 'k'):
            for w in ('a.n=5', 'a.id between 20 and 24', 'a.k=17 or a.id=9'):
                print('select %s from t a %sjoin %s v on v.%s=a.id where %s;' % (agg, kind, v, c, w))
    print('select %s from t a full join %s v on v.id=a.id where a.n=5;' % (agg, v))
    print('select %s from t a left join %s v on v.id=a.m and v.k>3 where a.n=5;' % (agg, v))
    # (the engine takes up to 24 s for a pair with one of these)
    for x in V if v not in ('b8', 'b9', 'c2') else []:
        if x in ('b8', 'b9', 'c2'): continue
        print('select %s from t a join %s u on u.id=a.id join %s v on v.id=u.id where a.n=5;' % (agg, x, v))
        print('select %s from t a join %s u on u.id=a.id left join %s v on v.k=u.id where a.id<30;' % (agg, x, v))
P
}
same "4,000 rows: each side of a join by the other's keys" 2000 <<< "$(big)"
# conditions that read no table: asked once, in their order, before a row is
# read (PreFilteredStream) - also those a UNION's literal columns make so
same "conditions decided before a row is read" 60 <<'SQL'
create table t(id int not null primary key, k int, s varchar(5));
create table e(id int, s varchar(5));
insert into t values(1,10,'a');
insert into t values(2,20,'b');
insert into t values(3,null,'c');
commit;
create view u3 as select 0 as x, id from t union all select 1, id from t union all select 2, id from e;
create view u4 as select 'a' as x, id from t union all select 'bcd', id from t;
create view u5 as select 1.5 as x, id from t union all select 2, id from t;
create view u6 as select 1 as x, id from t union all select null, id from t;
create view u7 as select 1 as x from t union select 2 from t;
commit;
select x, id from u3 where x = 1;
select x, id from u3 where x = 5;
select x, id from u3 where x = 2;
select count(*) from u3 where x = 5;
select x, id from u3 where x <> 1 and id = 2;
select x, id from u3 where x in (1, 2) order by id;
select x, id from u3 where x is null;
select x, id from u3 where x = '1';
select x, id from u3 where x = 'q';
select x, id from u4 where x = 'a';
select x, id from u4 where x = 'a  ';
select x, id from u5 where x = 2;
select x, id from u6 where x is null;
select x, id from u6 where x = 1;
select x from u7 where x = 2;
select count(*), max(id), sum(k) from t where 1 = 0;
select k, count(*) from t where 1 = 0 group by k;
select count(*) from t having 1 = 0;
select id from t where 1 = 0 and 1/0 = 1;
select id from t where 1/0 = 1 and 1 = 0;
select id from e where 1/0 = 1 and 1 = 0;
select id from e where 1 = 0 and 1/0 = 1;
select id from t where 1 = 0 and id/0 = 1;
select id from t where id/0 = 1 and 1 = 0;
select id from t where 1 = 1 and id = 2;
select id from t where null = 1;
select id from t where not (null = 1);
select id from t where 1 = 0 or 2 = 3;
select id from t where 1 in (2, 3);
select id from t where 1 in (2, 1/0);
select id from t where (1 = 0 or 1/0 = 1) and 1 = 0;
select id from t where 1 = 0 and (id = 1 or 1/0 = 1);
select id from t where 1 = 0 and (id = 1 or id/0 = 1);
select a.id, b.id from t a left join t b on b.id = a.id and 1 = 0;
select a.id, b.id from t a left join t b on b.id = a.id where 1 = 0;
select a.id, b.id from t a join t b on b.id = a.id and 1 = 0;
select a.id from t a where exists (select 1 from t b where a.id = 2);
select a.id from t a where not exists (select 1 from t b where a.id = 2 and b.id = 1);
select a.id, (select count(*) from t b where a.id = 2) from t a;
select a.id, (select max(b.id) from t b where a.k > 15) from t a;
select a.id from t a where a.id in (select b.id from t b where a.k = 10);
select a.id, u.x from t a left join u3 u on u.id = a.id and u.x = 1;
select a.id, u.x from t a join u3 u on u.id = a.id and u.x = a.id;
select first 1 id from t where 1 = 0;
select id from (select id from t where 1 = 0) d;
select count(*) from (select id from t where 1 = 0 union all select id from t) d;
select id from t where 1 = 0 order by id;
select distinct k from t where 1 = 0;
select id from t where 'a' = 'a ' and id = 1;
select id from t where current_user = 'NOBODY';
select id from t where rand() < 0;
select id from e where null = 1 and 1/0 = 1;
select id from t where null = 1 and 1/0 = 1;
select id from e where 1/0 = 1;
select id from e where id = 1 and 1/0 = 1;
select id from t where id = 9 and 1/0 = 1;
select id from e where 1/0 = 1 or id = 1;
select count(*) from e where 1/0 = 1;
select t.id from t left join e on e.id = t.id where 1/0 = 1;
select id from u3 where 1/0 = 1;
select id from u3 where x = 1/0;
select id from (select id from e where 1/0 = 1) d;
select id from t where exists (select 1 from e where 1/0 = 1);
select id from t where exists (select 1 from e where t.id/0 = 1);
select id from t where 1 = 0 and exists (select 1 from e where 1/0 = 1);
select first 1 id from e where 1/0 = 1;
select id from e where cast('x' as int) = 1;
select id from e where cast('x' as int) = 1 and 1 = 0;
SQL
[ $fail = 0 ] && echo "PASS viewexec" || echo "FAIL viewexec"
exit $fail
