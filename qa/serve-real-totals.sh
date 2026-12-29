#!/bin/bash
# TOTALS FOLDED AS THE RECORDS ARE READ (fire_crab_exe's plain_totals):
# COUNT, SUM, AVG, MIN and MAX of whole-number columns over one table or a
# view that filters one, under comparisons, BETWEEN and IS [NOT] NULL - by an
# index range or the whole table - beside what still takes the general way
# (OR, a double, a text, a computed column); records of older formats,
# deleted ones, and ones this transaction wrote.
#
# Usage: qa/serve-real-totals.sh [port]   (default 4918)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4918}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-totals.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/totals-*.fdb' EXIT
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
    a=$(run 3050 "$D/totals-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/totals-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

gen() { # <seed> <queries>
python3 - "$1" "$2" <<'P'
import random,sys
r=random.Random(int(sys.argv[1])); n=int(sys.argv[2])
print("""create table t(id int not null primary key, s smallint, i int, b bigint, d numeric(9,2), n decimal(18,4), f double precision, c varchar(10), k int, x computed by (i+1));
create index ti on t(i); create index td on t(d); create descending index tk on t(k); create view v as select id, i, d, b from t where i > -20;
commit;""")
def num(lo,hi,dec=0): 
    return 'null' if r.random()<.15 else (str(r.randint(lo,hi)) if not dec else "%.*f"%(dec,r.uniform(lo,hi)))
for i in range(300):
    print(f"insert into t(id,s,i,b,d,n,f,c,k) values({i},{num(-50,50)},{num(-50,50)},{num(-9*10**14,9*10**14)},{num(-90,90,2)},{num(-900,900,4)},{num(-9,9,1)},{r.choice(['null',chr(39)+'a'+chr(39),chr(39)+chr(39)])},{num(0,9)});")
print("commit; delete from t where id in (7,8,9); update t set i = null, d = 4.25 where id between 20 and 25; commit; alter table t add z numeric(9,3) default 1.5 not null; alter table t alter s type int; commit; insert into t(id,i,d,z) values(1000,5,1.125,9.999); commit;")
print("update t set s = 3 where id = 30;") 
cols=['id','s','i','b','d','n','k','z']; ops=['=','<>','<','<=','>','>=']
def lit(): return r.choice([str(r.randint(-60,60)),"%.2f"%r.uniform(-60,60),str(r.randint(0,300)),"%.4f"%r.uniform(-9,9),"null","'5'","2+3"] if r.random()<.6 else [str(r.randint(-60,60))])
def cond():
    c=r.choice(cols+['f','c','x']); k=r.random()
    if k<.2: return f"{c} is {r.choice(['','not '])}null"
    if c=='c': return "c = 'a'"
    if k<.35: return f"{c} between {lit()} and {lit()}"
    if k<.5: return f"{lit()} {r.choice(ops)} {c}"
    if k<.55: return f"({c} > 3 or i < 2)"
    if k<.6: return f"not ({c} > 3)"
    return f"{c} {r.choice(ops)} {lit()}"
def agg(cs):
    a=r.choice(['count(*)','count','count','sum','sum','avg','min','max','max']); 
    return a if '(' in a else f"{a}({r.choice(cs)})"
for q in range(n):
    if q==n//2: print("commit; delete from t where id > 280; insert into t(id,i,d) values(2000,7,2);")
    v=r.random()<.2; cs=['id','i','d','b'] if v else cols+['x']+(['c'] if r.random()<.1 else [])
    items=', '.join(f"{agg(cs)} a{j}" for j in range(r.randint(1,4)))
    if any(w in items for w in ('sum(c)','avg(c)')): continue
    w='' if r.random()<.25 else ' where '+' and '.join(f"i {r.choice(ops)} {lit()}" if v else cond() for _ in range(r.randint(1,3)))
    h=r.choice(['','','',' having count(*) > 3'])
    q=f"select {items} from {'v' if v else 't'}{w}{h}"
    if r.random()<.1 and '(c)' not in q: q=f"select a0 + 1 from ({q}) q"
    print(q+';')
P
}
same "700 random queries, seed 1" 1200 <<< "$(gen 1 700)"
same "700 random queries, seed 2" 1200 <<< "$(gen 2 700)"
same "700 random queries, seed 3" 1200 <<< "$(gen 3 700)"
[ $fail = 0 ] && echo "PASS totals" || echo "FAIL totals"
exit $fail
