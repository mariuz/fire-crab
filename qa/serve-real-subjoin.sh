#!/bin/bash
# SUBQUERIES AND JOINS TOGETHER: EXISTS, IN, ANY, ALL, SINGULAR and scalar
# subqueries in the WHERE, the ON and the items of a join or a comma list, with
# joins and further subqueries inside them, correlated to any table around
# them; and the same in a derived table and a procedure's body. Both servers run
# the same statements over the same rows, the engine's output the only expectation.
#
# Usage: qa/serve-real-subjoin.sh [port]   (default 4980)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4980}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-subjoin.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/subjoin-*.fdb' EXIT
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
    a=$(run 3050 "$D/subjoin-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/subjoin-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

statements() { # <kind>
python3 - "$1" <<'PY'
import sys
froms = ["a join b on b.id=a.id", "a left join b on b.id=a.k", "a, b", "a, b join c on c.id=b.id",
         "a join c on c.id=a.id, b", "a left join c on c.id=a.id and exists (select 1 from b x where x.id=c.n) join b on b.id=a.n"]
subs = [
 "exists (select 1 from c x where x.id=a.id)", "exists (select 1 from c x where x.id=b.k)", "not exists (select 1 from c x where x.id=b.id and x.n=a.n)",
 "a.k in (select x.id from c x)", "a.k not in (select x.id from c x where x.n=1)", "a.n = (select max(x.n) from c x where x.id=b.id)",
 "a.id > all (select x.n from c x where x.id=a.id)", "a.n = any (select x.n from b x join c y on y.id=x.id where x.k=b.k)",
 "exists (select 1 from b x join c y on y.id=x.id where x.id=a.id)",
 "exists (select 1 from b x left join c y on y.id=x.id and y.n=a.n where x.id=b.id and y.id is null)",
 "exists (select 1 from b x, c y where y.id=x.id and x.k=a.n)", "(select count(*) from b x join c y on y.id=x.id where x.id<a.id) > 3",
 "exists (select 1 from b x where x.id=a.id and exists (select 1 from c y where y.id=x.id and y.n=a.n))",
 "a.id in (select x.id from b x where x.k in (select y.id from c y where y.n=(select min(z.n) from c z where z.id=y.id)))",
 "exists (select 1 from c x where x.id=a.id) and not exists (select 1 from c x where x.id=b.k)",
 "exists (select 1 from c x where x.id=a.id) or a.n=(select max(x.n) from b x where x.id=b.id)",
 "a.id in (select x.id from b x join c y using (id))",
 "exists (select 1 from (select id q from c where n=1) x where x.q=a.id)",
 "exists (select 1 from b x where s=a.s and x.id<>a.id)",
]
out = []
for f in froms:
    on = " and b.k=a.n" if f in ("a, b", "a, b join c on c.id=b.id", "a join c on c.id=a.id, b") else ""
    for w in subs:
        if sys.argv[1] == "where":
            out.append(f"select a.id, b.id from {f} where {w}{on} order by 1, 2;")
            out.append(f"select a.n, count(*), sum(b.id) from {f} where {w}{on} group by a.n order by a.n;")
            out.append(f"select count(*) from (select a.id x, b.id y from {f} where {w}{on}) d;")
            out.append(f"select count(*) from (select first 2 a.id x, b.id y from {f} where {w}{on}) d;")
        elif f == "a join b on b.id=a.id":
            out.append(f"select a.id, b.id from a left join b on b.id=a.id and {w} order by 1, 2;")
            out.append(f"select a.id, (select count(*) from c z where z.id=b.id) from a join b on b.id=a.id order by 1;")
            out.append(f"select d.x, c.n from (select a.id x from a join b on b.id=a.id where {w}) d left join c on c.id=d.x order by 1, 2;")
            out.append("set term ^;")
            out.append(f"execute block returns (r1 int, r2 int) as begin for select a.id, b.id from {f} where {w} order by 1, 2 into r1, r2 do suspend; end^")
            out.append(f"execute block returns (r1 int) as begin select count(*) from {f} where {w} into r1; suspend; end^")
            out.append("set term ;^")
print("\n".join(out))
PY
}
SETUP='create table a(id int, k int, n int, s varchar(5)); create table b(id int, k int, n int, s varchar(5)); create table c(id int, n int); commit;
set term ^; execute block as declare i int = 0; begin while (i < 24) do begin i = i + 1;
 insert into a values(:i, iif(mod(:i,7)=0, null, mod(:i*5,11)), mod(:i,4), iif(mod(:i,5)=0, null, '"'"'s'"'"'||mod(:i,3)));
 if (mod(:i,3) > 0) then insert into b values(:i, iif(mod(:i,6)=1, null, mod(:i*3,10)), mod(:i,5), iif(mod(:i,4)=0, null, '"'"'s'"'"'||mod(:i,4)));
 if (mod(:i,2) > 0) then insert into c values(:i, mod(:i,3)); end end^ set term ;^ commit;'

VIEW='create view va as select id, k, n, s from a; commit;'
KEYS='create index an on a(n); create index bk on b(k); create descending index bn on b(n); alter table a alter id set not null; alter table b alter id set not null; commit; alter table a add primary key(id); alter table b add primary key(id); create index cid on c(id); commit;'
same "in the WHERE of each join, no index" 1500 <<< "$SETUP $VIEW
$(statements where)"
same "...and with indexes" 1500 <<< "$SETUP $VIEW $KEYS
$(statements where)"
same "in an ON, the items, a derived table, a body" 700 <<< "$SETUP $VIEW $KEYS
$(statements else)"
[ $fail = 0 ] && echo "PASS subjoin" || echo "FAIL subjoin"
exit $fail
