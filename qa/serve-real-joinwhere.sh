#!/bin/bash
# WHERE A CONDITION IS TAKEN: each join kind - INNER, LEFT, RIGHT, FULL, a comma
# list, chains of three, a derived table, a view - with conditions on one side,
# on the other, on both, in the ON and in the WHERE, NULLs among the keys; and
# FIRST over each. The server reads each relation under the conditions on it
# alone, by an index or by the other side's keys, and stops at FIRST: the rows
# must be those of the join as written. Both servers run the same statements
# over the same rows, the engine's output the only expectation.
#
# Usage: qa/serve-real-joinwhere.sh [port]   (default 4983)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4983}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-joinwhere.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/joinwhere-*.fdb' EXIT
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
    a=$(run 3050 "$D/joinwhere-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/joinwhere-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

# the statements: every FROM with every condition
statements() { # <how: rows|first>
python3 - "$1" <<'PY'
import sys
froms = [
 "a join b on b.id=a.id", "a left join b on b.id=a.id", "a right join b on b.id=a.id", "a full join b on b.id=a.id",
 "a, b", "a join b on b.k=a.k and a.n=2", "a left join b on b.k=a.k and b.n=2", "a left join b on b.k=a.k and a.n=2",
 "a right join b on b.k=a.k and b.n=2", "a right join b on b.k=a.k and a.n=2", "a full join b on b.k=a.k and a.n=2",
 "(select id, k, n, s from a where id > 4) a join b on b.id=a.id", "va a left join b on b.id=a.id",
 "b join a on a.id=b.k", "a join b on b.id=a.k left join c on c.id=b.k", "a left join b on b.id=a.k join c on c.id=a.n",
 "a left join b on b.id=a.k join c on c.id=b.n", "a join b on b.id=a.id join c on c.id=b.id",
 "c join a on a.k=c.id right join b on b.id=a.n", "a, b, c",
]
where = [
 "", "a.id=5", "b.id=5", "a.n=3", "b.n=3", "a.n=3 and b.n=3", "a.id<9 and b.k>2", "b.id is null", "a.id is null", "a.k is null",
 "coalesce(b.n,0)=0", "b.n is not null and a.s='s1'", "a.n=3 or b.n=1", "not (b.n=2)", "a.id between 3 and 8", "a.k in (1,2,5) and b.s starting 's'",
 "a.id=5 and b.id=6", "b.k=a.n", "a.s like '%2' and b.id>a.n", "a.id=? ",
]
out = []
for f in froms:
    comma = f in ("a, b", "a, b, c")
    for w in where:
        if "?" in w:
            continue
        if comma:
            on = "b.id=a.k" if f == "a, b" else "c.id=a.n and c.id=b.k"
            w = on + (" and (" + w + ")" if w else "")
        has_c = "c" in f.replace("select", "").replace("coalesce", "").split() or f == "a, b, c" or "join c" in f or f.startswith("c ")
        cols = "a.id, b.id, a.n, b.n" + (", c.id" if has_c else "")
        tail = f"from {f}" + (f" where {w}" if w else "")
        if sys.argv[1] == "rows":
            out.append(f"select {cols} {tail} order by 1, 2, 3, 4" + (", 5" if has_c else "") + ";")
            out.append(f"select count(*), sum(a.id), sum(b.k) {tail};")
        else:
            n = 3
            out.append(f"select count(*) from (select first {n} a.id x {tail});")
            out.append(f"select count(*) from (select first 2 skip 1 b.id x {tail});")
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
same "each join under each condition, no index" 2000 <<< "$SETUP $VIEW
$(statements rows)"
same "...and with indexes" 2000 <<< "$SETUP $VIEW $KEYS
$(statements rows)"
same "FIRST over each" 1000 <<< "$SETUP $VIEW
$(statements first)"
same "...and with indexes" 1000 <<< "$SETUP $VIEW $KEYS
$(statements first)"
[ $fail = 0 ] && echo "PASS joinwhere" || echo "FAIL joinwhere"
exit $fail
