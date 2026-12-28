#!/bin/bash
# A SUBQUERY OF MORE THAN 32,768 VALUES in a WHERE - EXISTS, NOT EXISTS, IN and
# = ANY, alone, beside an OR, under FIRST, a GROUP BY and a join: it makes no
# list of the predicate and is asked for each row. All were refused.
#
# Usage: qa/serve-real-bigsubq.sh [port]   (default 4978)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4978}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_EXEC_SELECT_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-bigsubq.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/bigsubq-*.fdb' EXIT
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
    a=$(run 3050 "$D/bigsubq-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/bigsubq-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "subqueries of 40,000 rows" 30 <<'SQL'
create table t(id int not null primary key, k int, s varchar(10));
create table u(id int, k int);
set term ^;
execute block as declare i int = 1; begin while (i<=40000) do begin insert into t values(:i,mod(:i,7),'s'||:i); insert into u values(:i*2, mod(:i,5)); i=i+1; end end^
set term ;^
commit;
create index u_id on u(id);
commit;
select count(*) from t a where exists (select 1 from t b where b.id = a.id);
select count(*) from t a where not exists (select 1 from u b where b.id = a.id);
select count(*) from t a where exists (select 1 from u b where b.id = a.id and b.k = 2);
select count(*) from t a where a.id in (select b.id from t b);
select count(*) from t a where a.id in (select b.id from u b);
select count(*) from t a where a.id = any (select b.id from u b);
select count(*) from t a where a.s in (select b.s from t b);
select count(*) from t a where a.id in (select b.k from t b);
select a.id from t a where a.id<3 and exists (select 1 from t b where b.id = a.id);
select count(*) from t a where a.k = 3 or exists (select 1 from u b where b.id = a.id);
select first 3 a.id, a.s from t a where a.id in (select b.id from u b) order by a.id;
select a.k, count(*) from t a where a.id in (select b.id from u b) group by a.k order by 1;
select count(*) from t a left join u b on b.id = a.id where a.id in (select id from u);
select * from (select count(*) c from t where id in (select id from u)) d;
SQL
[ $fail = 0 ] && echo "PASS bigsubq" || echo "FAIL bigsubq"
exit $fail
