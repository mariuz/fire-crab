#!/bin/bash
# The keys a compiled body checks as it writes: PRIMARY KEY, UNIQUE and FOREIGN
# KEY, over rows of the file and rows the same block has stored, changed and
# erased, with handlers and rows that refer to themselves. The first two hundred
# checks of an index look the key up in it, the later ones in the keys held
# (Exec::key_uses): both must answer as the engine. Then IN over a subquery that
# is asked for each row, whose values are held in a set, and the time of a block
# that writes one row of a large table.
#
# Usage: qa/serve-real-bodychecks.sh [port]   (default 4904)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4904}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-bodychecks.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/bodychecks-*.fdb' EXIT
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
    a=$(run 3050 "$D/bodychecks-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/bodychecks-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}


random() { python3 - "$1" "$2" <<'P'
import random,sys
R=random.Random(int(sys.argv[1])); N=int(sys.argv[2]); c=R.choice; I=R.randint
print("""create table p(id int not null primary key, a int, b varchar(10), constraint ua unique(a, b));
create table c(id int not null primary key, p int references p(id) %s);
create table s(id int not null primary key, up int references s(id)); create unique descending index sd on s(up, id);
insert into p select n, n, 'x' || mod(n, 5) from generate_series(1, 60) as g(n);
insert into c select n, n + 20 from generate_series(1, 30) as g(n); insert into s select n, nullif(n - 1, 0) from generate_series(1, 20) as g(n);
commit; set autoddl off; set term ^;""" % c(['', 'on delete cascade on update cascade', 'on delete set null', 'on update cascade']))
def st():
    k=I(1,90); return c(["insert into p values (%d, %d, 'x%d');"%(k,I(1,90),I(0,4)),"insert into p values (%d, null, null);"%k,"insert into p values (%d, %d, null);"%(k,I(1,60)),"update p set id = %d where id = %d;"%(I(1,90),k),"update p set a = %d, b = 'x%d' where id = %d;"%(I(1,60),I(0,4),k),
      "delete from p where id = %d;"%k,"delete from p where id between %d and %d;"%(k,k+3),"insert into c values (%d, %d);"%(I(1,60),k),"insert into c values (%d, null);"%I(1,60),"update c set p = %d where id = %d;"%(k,I(1,40)),"delete from c where p = %d;"%k,"update c set id = id + 30 where id = %d;"%I(1,30),
      "insert into s values (%d, %d);"%(k,c([k,I(1,30)])),"update s set up = %d where id = %d;"%(I(1,30),I(1,20)),"delete from s where id = %d;"%I(15,30),"update s set id = %d, up = %d where id = 20;"%(k,k)])
for i in range(N):
    b=' '.join('begin %s when any do n = n + 1; end'%st() if R.random()<.5 else st() for _ in range(I(1,6)))
    if R.random()<.1: b='while (i < 230) do begin i = i + 1; insert into p values (:i + %d, :i, \'w\'); end '%I(100,900)+b+' delete from p where b = \'w\';'
    print('execute block returns (n int) as declare i int = 0; begin n = 0; %s suspend; end^'%b)
    if R.random()<.3: print(c(['commit^','rollback^']))
    if i%10==9: print('select count(*), sum(id), sum(a) from p^ select count(*), sum(id), sum(p) from c^ select count(*), sum(id), sum(up) from s^')
P
}
for seed in 1 2 3 4; do
    same "250 random blocks that write three tables, seed $seed" 600 <<< "$(random $seed 250)"
done
same "keys taken, given back and referred to" 60 <<'SQL'
create table p(id int not null primary key, a int, b varchar(10), constraint ua unique(a,b));
create table c(id int not null primary key, p int references p(id));
create table s(id int not null primary key, up int references s(id));
create descending index dd on p(b);
create unique descending index du on c(id);
insert into p select n, n, 'x' || n from generate_series(1, 3000) as g(n);
insert into c select n, n from generate_series(1, 1000) as g(n);
insert into s select n, null from generate_series(1, 100) as g(n); commit;
set term ^;
execute block as begin insert into p values (5, 9999, 'q'); end^
execute block as begin insert into p values (5000, 5, 'x5'); end^
execute block as begin insert into p values (5000, 5, null); insert into p values (5001, 5, null); end^
execute block as begin insert into p values (5002, null, null); insert into p values (5003, null, null); end^
execute block as begin insert into p values (6000, 6000, 'a'); insert into p values (6000, 6001, 'a'); end^
execute block as begin delete from p where id = 2500; insert into p values (2500, 1, 'n'); insert into p values (2500, 2, 'n'); end^
execute block as begin delete from p where id = 2500; insert into p values (2500, 1, 'n'); end^
execute block as begin update p set id = 7000 where id = 2600; insert into p values (2600, 2600, 'z'); end^
execute block as begin update p set id = 7000 where id = 2601; end^
execute block as begin update p set id = id + 1 where id between 2700 and 2710; end^
execute block as begin update p set id = -id where id between 2700 and 2710; update p set id = -id + 1 where id < 0; end^
execute block as begin insert into c values (2000, 99999); end^
execute block as begin insert into c values (2000, null); insert into c values (2001, 2999); end^
execute block as begin insert into p values (8000, 8000, 'k'); insert into c values (8000, 8000); delete from c where id = 8000; delete from p where id = 8000; insert into c values (8001, 8000); end^
execute block as begin delete from p where id = 5; end^
execute block as begin delete from c where id = 5; delete from p where id = 5; end^
execute block as begin update p set id = 9000 where id = 6; end^
execute block as begin update p set id = 9001 where id = 1500; delete from p where id = 1501; end^
execute block as begin insert into s values (200, 200); insert into s values (201, 200); insert into s values (202, 203); end^
execute block as begin insert into s values (200, 200); insert into s values (201, 200); update s set id = 300, up = 300 where id = 201; end^
execute block as begin delete from s where id = 200; end^
execute block returns (k int, m varchar(200)) as declare i int = 0; begin while (i < 600) do begin i = i + 1; begin insert into p values (:i * 7, :i + 20000, 'l'); when any do begin k = coalesce(k, 0) + 1; end end end suspend; select count(*) from p into k; suspend; end^
execute block returns (k int) as declare i int = 0; begin k = 0; while (i < 500) do begin i = i + 1; insert into p values (:i + 30000, :i + 30000, 'l'); if (mod(i, 50) = 0) then begin insert into p values (:i + 30000, 1, 'r'); when any do k = k + 1; end end suspend; end^
execute block returns (k int) as declare i int = 0; begin k = 0; while (i < 500) do begin i = i + 1; insert into c values (:i + 30000, :i + 30000); if (mod(i, 50) = 0) then begin delete from p where id = :i + 30000; when any do k = k + 1; end end suspend; end^
set term ;^
commit; select count(*), sum(id), sum(a) from p;
SQL
same "...with a foreign key that acts" 60 <<'SQL'
create table p(id int not null primary key, a int, b varchar(10), constraint ua unique(a,b));
create table cc(id int not null primary key, p int references p(id) on delete cascade on update cascade);
create table s(id int not null primary key, up int references s(id));
create descending index dd on p(b);
insert into p select n, n, 'x' || n from generate_series(1, 3000) as g(n);
insert into cc select n, n + 1000 from generate_series(1, 1000) as g(n);
insert into s select n, null from generate_series(1, 100) as g(n); commit;
set term ^;
execute block as begin insert into p values (5, 9999, 'q'); end^
execute block as begin insert into p values (5000, 5, 'x5'); end^
execute block as begin insert into p values (5000, 5, null); insert into p values (5001, 5, null); end^
execute block as begin insert into p values (5002, null, null); insert into p values (5003, null, null); end^
execute block as begin insert into p values (6000, 6000, 'a'); insert into p values (6000, 6001, 'a'); end^
execute block as begin delete from p where id = 2500; insert into p values (2500, 1, 'n'); insert into p values (2500, 2, 'n'); end^
execute block as begin delete from p where id = 2500; insert into p values (2500, 1, 'n'); end^
execute block as begin update p set id = 7000 where id = 2600; insert into p values (2600, 2600, 'z'); end^
execute block as begin update p set id = 7000 where id = 2601; end^
execute block as begin update p set id = id + 1 where id between 2700 and 2710; end^
execute block as begin update p set id = -id where id between 2700 and 2710; update p set id = -id + 1 where id < 0; end^
execute block as begin delete from p where id = 5; end^
execute block as begin update p set id = 9000 where id = 6; end^
execute block as begin update p set id = 9001 where id = 1500; delete from p where id = 1501; end^
execute block returns (n int) as begin select p from cc where id = 500 into n; suspend; select count(*) from cc into n; suspend; end^
execute block as begin insert into s values (200, 200); insert into s values (201, 200); insert into s values (202, 203); end^
execute block as begin insert into s values (200, 200); insert into s values (201, 200); update s set id = 300, up = 300 where id = 201; end^
execute block as begin delete from s where id = 200; end^
execute block returns (k int, m varchar(200)) as declare i int = 0; begin while (i < 600) do begin i = i + 1; begin insert into p values (:i * 7, :i + 20000, 'l'); when any do begin k = coalesce(k, 0) + 1; end end end suspend; select count(*) from p into k; suspend; end^
execute block returns (k int) as declare i int = 0; begin k = 0; while (i < 500) do begin i = i + 1; insert into p values (:i + 30000, :i + 30000, 'l'); if (mod(i, 50) = 0) then begin insert into p values (:i + 30000, 1, 'r'); when any do k = k + 1; end end suspend; end^
set term ;^
select count(*), sum(id), sum(a) from p;  select count(*), sum(id), sum(p) from cc; select * from s where id > 99;
commit; select count(*), sum(id), sum(a) from p;
SQL
same "IN and ALL over many values, asked for each row" 25 <<'SQL'
create table t(id int not null primary key); create table u(id int); insert into t select n from generate_series(1, 2000) as g(n); insert into u select n * 2 from generate_series(1, 2000) as g(n); commit;

select * from (select count(*) c from t where id in (select id from u)) d;
select * from (select count(*) c from t where id not in (select id from u)) d;
select * from (select count(*) c from t where id <> all (select id from u)) d;
 insert into u values (null); commit;
select * from (select count(*) c from t where id not in (select id from u)) d;
select * from (select count(*) c from t where id in (select id from u)) d;
select * from (select count(*) c from t where id * 1.0 in (select id from u)) d;
select * from (select count(*) c from t where iif(id = 7, null, id) not in (select id from u where id is not null)) d;
select * from (select count(*) c from t where not (id in (select id from u where id < 90))) d;
SQL
DB="$D/bodychecks-big.fdb"; rm -f "$DB"
echo "create database '127.0.0.1/$PORT:$DB' user '$U' password '$P'; create table t(id int not null primary key, k int); insert into t select n, n from generate_series(1, 100000) as g(n); commit;" | "$ISQL" -q
took() { # <statement>: forty times, in ms
    local a b sql=$'set autoddl off;\nset term ^;\n'
    for i in $(seq 40); do sql+="${1//#/$i}^"$'\n'; done
    a=$(awk '{printf "%d", $1 * 1000000000}' /proc/uptime); "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$DB" <<< "$sql" >/dev/null 2>&1; b=$(awk '{printf "%d", $1 * 1000000000}' /proc/uptime)
    echo $(((b - a) / 1000000))
}
whole=$(took 'select sum(k) from t')
for q in 'execute block as begin insert into t values (200000 + #, 1); end' 'execute block as begin update t set k = 1 where id = #; end' 'execute block as begin delete from t where id = #; end'; do
    # (the best of three: one run of forty varies by twice under load; each
    # takes its own rows, so that none is a duplicate)
    one=$(took "$q")
    for off in 300000 400000; do again=$(took "${q//200000/$off}"); [ "$again" -lt "$one" ] && one=$again; done
    if [ $((one * 2)) -lt "$whole" ]; then echo "OK   one row: $q"; else echo "FAIL one row: $q took $one ms, a scan $whole ms"; fail=1; fi
done
rm -f "$DB"
[ $fail = 0 ] && echo "PASS bodychecks" || echo "FAIL bodychecks"
exit $fail
