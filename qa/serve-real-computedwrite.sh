#!/bin/bash
# COMPILED WRITES TO A TABLE WITH COMPUTED COLUMNS: loops, cursors, triggers,
# MERGE, UPDATE OR INSERT and RETURNING over columns whose value no record
# holds - read, compared and returned like any other, and never assigned to.
#
# Usage: qa/serve-real-computedwrite.sh [port]   (default 4700)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4700}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-computedwrite.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/computedwrite-*.fdb' EXIT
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
    a=$(run 3050 "$D/computedwrite-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/computedwrite-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "procedures, triggers, cursors, MERGE and RETURNING over computed columns" 70 <<'Q'
create table c(id int not null primary key, a int, b numeric(9,2), s varchar(10), ab computed by (a * b), u computed by (upper(s) || '!'), n int default 7, late computed by (id + n));
create table l(id int, what varchar(60)); create index ca on c(a);
set term ^;
create trigger cbi for c before insert or update as begin if (new.a > 100) then new.a = 100; new.b = coalesce(new.b, 1); end^
create trigger cau for c after update or delete as begin insert into l values(old.id, old.ab || '/' || coalesce(old.u, '-')); end^
create procedure w as declare i int = 0; begin while (i < 10) do begin insert into c(id, a, b, s) values(:i, :i * 30, null, 'x' || :i); i = i + 1; end
 update c set b = 2.5, s = s || 'y' where id > 3; update c set a = ab, s = u where id in (4, 5); delete from c where ab > 200 and id > 7; for select id, late from c where late > 10 into i, i do update c set n = :i where id = :i - 7; end^
create procedure w2 returns (r numeric(18,2), t varchar(12)) as begin insert into c(id, a, b, s) values(50, 2, 3, 'q') returning ab, u into r, t; suspend; update c set a = 9 where id = 50 returning new.ab, old.u into r, t; suspend; delete from c where id = 50 returning ab, u into r, t; suspend; end^
create procedure w3 as declare i int; begin for select id from c as cursor k do update c set n = n + 1 where current of k; end^
create procedure w4 as begin merge into c using (select 60 id, 1 a from rdb$database union all select 1, 5 from rdb$database) z on c.id = z.id when matched then update set a = z.a when not matched then insert (id, a, s) values(z.id, z.a, 'm'); update or insert into c(id, a, s) values(2, 3, 'uoi') matching(id); end^
set term ;^
commit;
execute procedure w; select * from c order by id; select * from l order by id, what; 
select * from w2; execute procedure w3; execute procedure w4; select * from c order by id; select * from l order by id, what; commit;
select id from c where a + id > 50 order by id; select id from c where a = 100 order by id;
Q
same "a computed column takes no value" 9 <<'Q'
create table c(id int, a int, x computed by (a + id));
commit;
set term ^;
execute block as begin update c set x = 3; end^
execute block as begin insert into c(id, x) values(71, 1); end^
execute block as declare i int = 2; begin while (i > 0) do begin insert into c values(:i, 5); i = i - 1; end end^
set term ;^
select * from c;
Q

gen() { # <seed> <blocks>
python3 - "$1" "$2" <<'P'
import random,sys
r=random.Random(int(sys.argv[1])); n=int(sys.argv[2])
print("""create table c(id int not null primary key, a int, n int default 7, total computed by (a * n), b numeric(9,2), t varchar(12), u computed by (upper(t) || ':' || coalesce(a, 0)), d date, later computed by (dateadd(coalesce(n, 0) day to d)));
create index ca on c(a); create descending index cb on c(b, n); create table l(id int, what varchar(80)); create table o(k int, v int); commit;
insert into o select mod(rdb$field_id * 7, 40), rdb$field_position from rdb$relation_fields rows 60;
set term ^;
create trigger ci for c before insert or update as begin if (new.a > 50) then new.a = 50; end^
create trigger cu for c after update or delete as begin if (old.total > 60 or old.u starting 'Q') then insert into l values(old.id, old.total || '/' || old.u); end^
commit^""")
def num(): return r.choice(['null',str(r.randint(-20,70)),':i',':i * 3','k - 5'])
def val(c,k): 
    e={'a':r.choice([':i',':i + 3','null',str(r.randint(-9,60)),k]),'b':r.choice(['1.25',':i / 4.0','null']),'t':r.choice(["'q' || :i","'Ab'",'null']),'n':r.choice([':i','2','null']),'d':r.choice(["date '2024-02-27'",'null'])}
    return e[c]
def sets(own):
    cs=r.sample(['a','b','t','n','d'],r.randint(1,3))
    return ', '.join(f"{c} = "+(r.choice(['total','n','later - d']) if own and c in('a','n') and r.random()<.4 else ('u' if own and c=='t' and r.random()<.2 else val(c,':i'))) for c in cs)
for q in range(n):
    k=r.random(); s=''
    ins=r.sample(['a','b','t','n','d'],r.randint(1,5))
    if k<.3: s=f"i = {r.randint(0,30)}; while (i < {r.randint(31,60)}) do begin insert into c(id, {', '.join(ins)}) values(:i, {', '.join(val(c,'5') for c in ins)}); i = i + {r.randint(1,4)}; when any do i = i + 1; end"
    elif k<.45: s=f"for select k, v from o where k < {r.randint(5,40)} order by k, v into i, j do begin update c set {sets(True)} where id = :i {r.choice(['','and total > 9','and later is not null'])}; m = m + row_count; end"
    elif k<.6: s=f"for select id, total, u from c where {r.choice(['total > 20','a between 3 and 30','u like :p','later > d'])} order by id as cursor q do begin m = m + coalesce(q.total, 1); {r.choice(['update c set '+sets(True).replace(':i','(q.id)')+' where current of q;','delete from c where current of q;','if (mod(q.id, 3) = 0) then delete from c where current of q;'])} end"
    elif k<.7: s=f"i = {r.randint(0,60)}; update or insert into c(id, {', '.join(ins)}) values(:i, {', '.join(val(c,'5') for c in ins)}) matching(id) returning total, char_length(u) into m, j; m = coalesce(m, -1) + coalesce(j, -2);"
    elif k<.8: s=f"merge into c using (select k, max(v) v from o group by k) z on c.id = z.k when matched and c.total > 5 then update set b = z.v, n = c.total - 1 when matched then delete when not matched and z.v < 9 then insert (id, a, t) values(z.k, z.v, 'm');"
    elif k<.9: s=f"i = {r.randint(0,60)}; delete from c where id = :i returning total, a into m, j; m = coalesce(m, -1) + coalesce(j, -2);"
    else: s=f"i = {r.randint(1,9)}; update c set {sets(True)} where total > {r.randint(0,40)} or id < {r.randint(0,9)}; m = row_count;"
    print(f"execute block returns (q int, m bigint, j int) as declare i int; declare p varchar(5) = 'Q%'; begin q = {q}; m = 0; {s} suspend; end^")
    if q%4==3: print("select count(*), sum(id * a), sum(total), sum(b), sum(char_length(u)), max(u), min(later), sum(n) from c^ select count(*), sum(id), max(what) from l^")
    if q%6==5: print(r.choice(['commit^','rollback^']))
print("commit^ select * from c order by id^ select * from c where a > 10 order by a, id^ select * from l order by id, what^")
P
}
for seed in 1 2 3; do same "150 random writing blocks, seed $seed" 400 <<< "$(gen $seed 150)"; done
# the file as the engine sees it: nothing damaged, and the same rows
gfix=$(gfix -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$D/computedwrite-fc.fdb" 2>&1)
rows() { echo "select * from c order by id; select id from c where a > 10 order by a, id; select * from l order by id, what;" | "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/3050:$1" 2>&1; }
if [ -z "$gfix" ] && [ "$(rows "$D/computedwrite-fc.fdb")" = "$(rows "$D/computedwrite-eng.fdb")" ]; then echo "OK   the engine reads the file this server wrote"
else echo "DIFF the engine reads the file this server wrote"; echo "$gfix" | head -5; fail=1; fi
[ $fail = 0 ] && echo "PASS computedwrite" || echo "FAIL computedwrite"
exit $fail
