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
commit;
SQL
}
statements() { # <kind>
python3 - "$1" <<'PY'
import re, sys
views = "v1 v2 v3 v4 v5 v6 v7 v8 v9 w1 w2 w3 w4 w5 w6 w7 w8 w9 x1 x2 x3 x4".split()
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
[ $fail = 0 ] && echo "PASS viewexec" || echo "FAIL viewexec"
exit $fail
