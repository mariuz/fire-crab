#!/bin/bash
# A DATE BESIDE A TIMESTAMP in compiled bodies: a date is the midnight it
# begins with - in joins (hashed, by an index, nested), subqueries, ranges,
# lists and plain comparisons, NULLs among both.
#
# Usage: qa/serve-real-datestamp.sh [port]   (default 4703)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4703}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-datestamp.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/datestamp-*.fdb' EXIT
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
    a=$(run 3050 "$D/datestamp-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/datestamp-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

sql=$(cat <<'Q'
create table a(id int not null primary key, d date, v int); create table e(id int, d timestamp, v int); create table ai(id int, d date); create table ei(id int, d timestamp);
insert into a select row_number() over(), dateadd(mod(row_number() over(),7) day to date '2024-01-01'), 1 from rdb$fields rows 40; insert into a values(100, null, 3);
insert into e select id, cast(d as timestamp) + iif(mod(id,3)=0, 0.5, 0), id from a; insert into ai select id, d from a; insert into ei select id, d from e;
commit; create index aid on ai(d); create descending index eid on ei(d); create descending index aid2 on ai(d); create index eid2 on ei(d); commit;
set term ^;
Q
python3 - <<'P'
qs=[]
for a in('a','ai'):
  for e in('e','ei'):
    for op in('=','<','>=','<>','is not distinct from'):
      qs+= [f"{a} a join {e} e on a.d {op} e.d", f"{e} e left join {a} a on e.d {op} a.d"]
    qs+= [f"{a} a where exists(select 1 from {e} e where e.d = a.d)", f"{e} e where e.d in (select d from {a})", f"{a} a where a.d not in (select d from {e} where d is not null)"]
for t in('a','ai','e','ei'):
  for op in('=','<','>=','<=','>','<>'):
    for q in("timestamp '2024-01-03 12:00'","timestamp '2024-01-03'","date '2024-01-03'"): qs.append(f"{t} where d {op} {q}")
  qs+= [f"{t} where d between date '2024-01-02' and timestamp '2024-01-04 12:00'",f"{t} where d in (date '2024-01-02', date '2024-01-05')", f"{t} where timestamp '2024-01-03 12:00' > d"]
for i,q in enumerate(qs):
  al=q.split()[1] if q.split()[1]!='where' else q.split()[0]
  print(f"execute block returns (q int, n int, s bigint) as declare i int; begin q={i}; n=0; s=0; for select {al}.id from {q} into i do begin n=n+1; s=s+coalesce(i,0); end suspend; end^")
print("create procedure p returns (n int) as declare d date; declare t timestamp; begin for select d from e order by id into t do begin d = t; if (d < t) then n = coalesce(n,0) + 1; if (t = d) then n = coalesce(n,0) + 100; end suspend; end^\ncommit^\nselect * from p^")
P
)
same "dates beside timestamps in 136 blocks and a procedure" 540 <<< "$sql"
compiled=$(grep -c "routed block declined" /tmp/fc-serve-datestamp.log)
gen() { # <seed> <blocks>
python3 - "$1" "$2" <<'P'
import random,sys
r=random.Random(int(sys.argv[1])); print("set list on; set term ^;")
def lit(k):
    d=f"{r.choice([1859,1900,2024,r.randint(1000,9900)]):04d}-{r.randint(1,12):02d}-{r.randint(1,28):02d}"; t=f"{r.randint(0,23):02d}:{r.randint(0,59):02d}:{r.randint(0,59):02d}.{r.randint(0,9999):04d}"
    return {'d':('date',f"date '{d}'"),'t':('time',f"time '{t}'"),'s':('timestamp',f"timestamp '{d} {t}'"),'i':('bigint',str(r.randint(-4000,4000))),'n':('numeric(18,9)',"%.9f"%r.uniform(-900,900)),'m':('numeric(18,1)',"%.1f"%r.uniform(-900,900)),'f':('double precision',"%.6fe0"%r.uniform(-900,900))}[k]
i=0
while i<int(sys.argv[2]):
    a,b,op=r.choice('dtsimnf'),r.choice('dtsimnf'),r.choice('+-'); ta,tb=a in 'dts',b in 'dts'
    if not(ta or tb) or (op=='-' and tb and a!=b) or (op=='+' and ta and tb and {a,b}!={'d','t'}): continue
    (at,av),(bt,bv)=lit(a),lit(b); i+=1
    print(f"execute block returns (q int, n varchar(40)) as declare a {at} = {av}; declare b {bt} = {bv}; begin q={i}; n = a {op} b; suspend; end^")
P
}
same "sums and differences of dates, 500 random blocks" 1500 <<< "$(gen 1 500)"
same "text and numbers too long for a text variable" 50 <<'Q'
set term ^;
execute block returns (n varchar(3)) as begin n = 12345; suspend; end^
execute block returns (n char(3)) as begin n = 1.25; suspend; end^
execute block returns (n varchar(3)) as begin n = 'abc   '; suspend; end^
execute block returns (n varchar(3)) as begin n = 'abcd  '; suspend; end^
execute block returns (n varchar(3)) as begin n = 'ab' || 12345; suspend; end^
execute block returns (n varchar(3)) as declare a bigint = 123456; begin n = a; suspend; end^
execute block returns (n varchar(2)) as begin begin n = 12345; when any do n = 'ok'; end suspend; end^
execute block returns (n varchar(3)) as begin n = 12345678901234; suspend; end^
execute block returns (n varchar(3) character set win1252) as begin n = 12345; suspend; end^
execute block as declare v char(3) character set ascii; begin v = 1234.56; end^
execute block as declare v char(3) character set octets; begin v = 12345; end^
execute block as declare v char(3) character set none; begin v = date '2024-01-01'; end^
create table w(c varchar(4), d char(2))^
commit^
execute block as begin insert into w(c) values(123456); end^
execute block as begin insert into w(d) values('abc'); end^
execute block as declare i int = 99; begin while (i < 102) do begin insert into w(d) values(:i); i = i + 1; end end^
select * from w^
Q
left=$(grep "declined a block" /tmp/fc-serve-datestamp.log | grep -v "conversion error" | sort | uniq -c)
[ -n "$left" ] && { echo "FAIL a sum left the compiled route"; echo "$left" | head -3; fail=1; }
if [ "$compiled" != 0 ]; then echo "FAIL a block left the compiled route"; fail=1; else echo "OK   every block ran compiled"; fi
[ $fail = 0 ] && echo "PASS datestamp" || echo "FAIL datestamp"
exit $fail
