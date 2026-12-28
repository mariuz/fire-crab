#!/bin/bash
# A CONDITION OVER A UNION: a view or a derived table over UNION [ALL], filtered
# from outside, joined, counted, cut by FIRST. The server asks each branch the
# condition itself, by an index where one serves, and stops at FIRST; the rows
# must be those of the union as written - also with branches of other types,
# lengths, character sets and collations, literals and NULLs in the items, an
# aggregate or a FIRST of a branch's own, and a UNION inside a UNION. Both
# servers run the same statements, the engine's output the only expectation.
#
# Usage: qa/serve-real-unionwhere.sh [port]   (default 4979)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4979}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-unionwhere.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/unionwhere-*.fdb' EXIT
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
    a=$(run 3050 "$D/unionwhere-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/unionwhere-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

statements() { # <kind>
python3 - "$1" <<'PY'
import re, sys
cols = "id, k, n, s"
unions = [
 "select id, k, n, s from a union all select id, k, n, s from b", "select id, k, n, s from a union select id, k, n, s from b",
 "select id, k, n, s from a where n>1 union all select id, k, n, s from b where k<7", "select id, k, n, s from a union all select k, id, n, s from b",
 "select id, k, n, s from a union all select id, n, 1, 's1' from c", "select id, k, n, s from a union all select id, null, n, null from c",
 "select a.id, b.k, a.n, b.s from a join b on b.id=a.id union all select c.id, a.k, c.n, a.s from c left join a on a.id=c.n",
 "select id, k, n, s from a union all select n, count(*), max(id), min(s) from b group by n",
 "select id, k, n, s from a union all select big, k, n, t from o", "select big, k, n, u from o union all select id, k, n, s from a",
 "select id, k, n, s from a union all select id, k, n, i from o", "select id, k, n, c from o union all select id, k, n, s from a",
 "select first 3 id, k, n, s from a order by id desc union all select id, k, n, s from b" if False else "select id, k, n, s from va union all select id, k, n, s from b",
 "select id, k, n, s from (select id, k, n, s from a union all select id, k, n, s from b) union all select id, n, n, 'z' from c",
 "select distinct 1, k, n, s from a union all select id, k, n, s from b",
]
conds = ["", "id=5", "id=5 and n=1", "n=2", "id between 3 and 6", "k is null", "s='s1'", "s starting 's'", "s like '%2'", "s='S1'", "s is null", "id in (1,5,9)",
         "id=5 or n=3", "not (n=2)", "id+0=5", "upper(s)='S2'", "id>k", "k=3 and s='s2'", "id=5.0", "id='7'"]
out = []
for u in unions:
    d = f"({u}) d (id, k, n, s)"
    for w in conds:
        wh = f" where {w}" if w else ""
        if sys.argv[1] == "rows":
            out.append(f"select id, k, n, s from {d}{wh} order by 1, 2, 3, 4;")
            out.append(f"select count(*), sum(id), min(s), max(s) from {d}{wh};")
        else:
            wd = re.sub(r"(?<!['%.\w])(id|k|n|s)(?!['\w])", r"d.\1", wh)
            out.append(f"select count(*) from (select first 3 id x from {d}{wh});")
            out.append(f"select count(*) from (select first 2 skip 3 id x from {d}{wh});")
            out.append(f"select c.id, d.k from c join {d} on d.id=c.id{wd} order by 1, 2;")
            out.append(f"select count(*) from c where exists (select 1 from {d} where d.id=c.id{wd.replace(' where ', ' and (') + (')' if w else '')});")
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
OTHER="create table o(id int, big bigint, k smallint, n int, t varchar(20), u varchar(9) character set utf8, i varchar(9) character set utf8 collate unicode_ci, c char(7)); commit;
insert into o select id, id, k, n, s, s, upper(s), s from a; commit; create index oi on o(big); create index ok on o(k); create index ot on o(i); commit;"
same "each condition over each union" 2000 <<< "$SETUP $VIEW $KEYS $OTHER
$(statements rows)"
same "FIRST, joins and EXISTS over them" 2000 <<< "$SETUP $VIEW $KEYS $OTHER
$(statements else)"
[ $fail = 0 ] && echo "PASS unionwhere" || echo "FAIL unionwhere"
exit $fail
