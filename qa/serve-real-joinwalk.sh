#!/bin/bash
# INNER JOINS WALKED A ROW AT A TIME (fire_crab_exe's joins.rs): what adds a
# join up, groups it or takes its first rows holds its sides and never its
# rows. Random joins of two to four tables - by commas, by JOIN .. ON, over
# views and derived tables, with keys of numbers, texts and dates, of two
# kinds, computed, NULL - under counts, sums, groups, HAVING, FIRST, and in
# a compiled procedure; then a product of 26 million rows in little memory.
#
# Usage: qa/serve-real-joinwalk.sh [port]   (default 4920)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4920}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-joinwalk.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/joinwalk-*.fdb' EXIT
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
    a=$(run 3050 "$D/joinwalk-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/joinwalk-fc.fdb" <<< "$sql")
    # (the engine ends a few joins over a grouped table in "no current record
    # for fetch operation": those are left out, and there may only be a few)
    printf '%s\n' "$a" > "$D/joinwalk-a.txt"; printf '%s\n' "$b" > "$D/joinwalk-b.txt"
    { read -r lost; } < <(python3 - "$D/joinwalk-a.txt" "$D/joinwalk-b.txt" <<'P'
import re,sys
a,b=(re.split(r'(?m)^(?=Q\d+$)',open(f).read()) for f in sys.argv[1:])
lost=[i for i,x in enumerate(a) if 'no current record for fetch operation' in x] if len(a)==len(b) else []
for f,t in zip(sys.argv[1:],(a,b)): open(f,'w').write(''.join(x for i,x in enumerate(t) if i not in lost))
print(len(lost))
P
)
    a=$(cat "$D/joinwalk-a.txt"); b=$(cat "$D/joinwalk-b.txt"); rm -f "$D"/joinwalk-?.txt
    if [ "$lost" -gt 5 ]; then echo "FAIL $1: the engine lost $lost answers"; fail=1
    elif [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

gen() { # <seed> <queries> [loops | order | outer | loopsouter | orderouter]  (loops: the join feeds a loop or an INSERT; order: and its rows' order tells)
python3 - "$1" "$2" "${3:-}" <<'P'
import random,sys
r=random.Random(int(sys.argv[1])); n=int(sys.argv[2]); mode=sys.argv[3].removesuffix('outer')
outer=sys.argv[3].endswith('outer')
def kind():
    if outer: return r.choice(['left ','left ','right ','',''])
    return 'left ' if r.random()<.08 else ''
print("""create table a(id int not null primary key, k int, m numeric(9,2), c varchar(6), d date, v bigint);
create table b(id int not null primary key, k smallint, m decimal(18,3), c char(6), d date, v int, x computed by (k * 2));
create table e(id int not null primary key, k bigint, m int, c varchar(6) character set none, d timestamp, v int);
create table z(x bigint, y numeric(18,3)); create index bk on b(k); create descending index ek on e(k); create index ac on a(c);
create view w as select id, k, m, v from b where k > 0; create view j(id, k, v) as select a.id, b.k, a.v + b.v from a join b on a.k = b.k;
commit;""")
def num(lo,hi,dec=0): return 'null' if r.random()<.12 else (str(r.randint(lo,hi)) if not dec else "%.*f"%(dec,r.randint(lo*4,hi*4)/4))
# (no key is 0: the engine's hash of an EXISTS loses it between a SMALLINT and a
# BIGINT - `EXISTS (SELECT 1 FROM B WHERE B.K = E.K)` leaves E's rows of 0 out)
def key(): return r.choice(['null','-2','-1']+[str(k) for k in range(1,10)]*2)
def txt(): return r.choice(["null","''","'1'","'2'","' 3'","'a'","'a '","'b'","'5'","'B'"])
def day(ts=0): return 'null' if r.random()<.1 else f"'2026-01-0{r.randint(1,6)}{r.choice(['',' 12:00']) if ts else ''}'"
for t,c in (('a',60),('b',45),('e',38)):
    for i in range(c): print(f"insert into {t}(id,k,m,c,d,v) values({i},{key()},{num(-3,9,2 if t!='e' else 0)},{txt()},{day(t=='e')},{num(-99,99)});")
print("commit; delete from b where id in (3,4); update a set k = 4 where id between 10 and 14; commit;")
cols=['id','k','m','v']
def query():
    many=r.choice([2,2,3,3,3,4]); src=[]
    for i in range(many):
        t=r.choice(['a','b','e','a','b','e','w','j','(select id, k, m, v from e where v > -50)','(select a.k id, cast(count(*) as integer) k, sum(a.v) m, max(a.v) v from a group by a.k)'])
        src.append((t,f"t{i}"))
    def col(i,odd=.08):
        t=src[i][0]
        if t in 'abe' and r.random()<odd: return f"t{i}."+r.choice(['c','d']+(['x'] if t=='b' else []))
        return f"t{i}."+r.choice(['id','k','v'] if t=='j' else cols)
    def link(i):
        j=r.randrange(i); k=r.random()
        if k<.62: return f"t{j}.k = t{i}.{r.choice(['k','k','id'])}"
        if k<.70 and src[i][0] in 'abe' and src[j][0] in 'abe':
            c=r.choice('cd'); return f"t{j}.{c} = t{i}.{c}"
        if k<.76: return f"{col(j,0)} + 1 = {col(i,0)}"
        if k<.88: return f"{col(j,0)} {r.choice(['<','>','<=','<>'])} {col(i,0)}"
        if k<.92: return f"(t{j}.k = t{i}.k or t{i}.id = 5)"
        if k<.96: return f"t{j}.k = t{i}.k and {col(i,0)} < {col(j,0)}"
        return f"{col(j,0)} = {col(i,0)}"
    def cond():
        i=r.randrange(many); k=r.random()
        if k>=.5 and k<.6 and src[i][0][0]=='(': i=0
        if k>=.5 and k<.6 and src[i][0][0]=='(': k=.9
        if k<.4: return f"{col(i,0)} {r.choice(['<','>','=','<>'])} {r.randint(-3,40)}"
        if k<.5: return f"{col(i)} is {r.choice(['','not '])}null"
        if k<.6: return f"exists (select 1 from b q where q.k = {col(i,0)})"
        if k<.7: return f"{col(i,0)} + {col(r.randrange(many),0)} > {r.randint(-5,9)}"
        if k<.8: return f"{col(i,0)} in (1, 2, 3, {col(r.randrange(many),0)})"
        return f"{col(i,0)} between 0 and {r.randint(3,30)}"
    ws=[cond() for _ in range(r.choice([0,0,1,1,2]))]
    if r.random()<(.05 if outer else .45):
        f=', '.join(f"{t} {a}" for t,a in src); ws=[link(i) for i in range(1,many) if r.random()<.92]+ws; r.shuffle(ws)
    else:
        f=f"{src[0][0]} t0"
        for i in range(1,many):
            t,a=src[i]
            f+=(f" cross join {t} {a}" if r.random()<(.06 if not mode or 'cross' not in f else 0) else f" {kind()}join {t} {a} on {link(i)}"+(f" and {col(i,0)} > {r.randint(-3,5)}" if r.random()<.2 else ''))
    w=' where '+' and '.join(ws) if ws else ''
    def agg():
        a=r.choice(['count(*)','count(*)','count','sum','sum','min','max','avg','count(distinct ']); i=r.randrange(many)
        if a.endswith(')'): return a
        if a[-1]==' ': return a+col(i,0)+')'
        e=col(i,.1 if a in('count','min','max') else 0)
        if a=='sum' and r.random()<.3: e+=' + '+col(r.randrange(many),0)
        return f"{a}({e})"
    if mode:
        x,y=col(0,0),col(many-1,0); k=r.random(); sums="select count(*), sum(x), sum(y), sum(mod(x, 7) * y) from z;"
        if k<.2 and mode=='loops': return f"insert into z select {x}, {y} from {f}{w}; {sums} rollback"
        top="declare x bigint; declare y numeric(18,3); declare c int = 2; begin n = 0; s = 0;"
        each={'order':"s = mod(s * 31 + coalesce(x, 5) + 7 * coalesce(y, 3), 1000003);"}.get(mode,"s = s + coalesce(x, 5) * (coalesce(y, 0) + 1);")
        if k<.35: each+=" insert into z values(:x, :y); update b set v = 1, k = 3 where id = :x; update a set v = v + 1 where id = :x;"
        elif k<.45: each+=" if (n > 30) then leave;" if mode=='order' else " if (mod(n, 3) = 0) then continue;"
        elif k<.55: w+=(' and ' if w else ' where ')+f"{col(0,0)} > :c"; each+=r.choice([""," c = c + 1;"]) if mode=='order' else ""
        elif k<.65: each=f"begin {each} s = s {'/ (n - 7)' if mode=='order' else '+ 5 / (coalesce(x, 0) - 3)'}; when any do s = s + 1; end"
        elif k<.75: each+=" if (n < 5) then suspend;" if mode=='order' else ""
        elif k<.85: each+=" n = n + (select count(*) from b q where q.k = :x);"
        return f"set term ^; execute block returns (n bigint, s numeric(18,3)) as {top} for select {x}, {y} from {f}{w} into x, y do begin n = n + 1; {each} end suspend; end^ set term ;^ {sums} rollback"
    k=r.random()
    if k<.25: return f"select count(*) from {f}{w}"
    if k<.6: return "select "+', '.join(f"{agg()} r{j}" for j in range(r.randint(1,4)))+f" from {f}{w}"
    if k<.85:
        g=col(r.choice([i for i in range(many) if 'group' not in src[i][0]] or [0]),.15); h=r.choice(['','',' having count(*) > 2'])
        return f"select {g} g, "+', '.join(f"{agg()} r{j}" for j in range(r.randint(1,3)))+f" from {f}{w} group by 1{h} order by 1"
    if k<.95: return f"select count(*) from (select first {r.randint(1,40)} t0.id i from {f}{w})"
    return f"select count(*), sum(z) from (select {col(0,0)} z from {f}{w}) q where z > 0"
for q in range(n):
    s=query()
    print(f"set heading off; select 'Q{q}' from rdb$database; set heading on;")
    if r.random()<.15 and s.startswith('select count(*) from'):
        print(f"set term ^; execute block returns (n bigint) as begin {s} into n; suspend; end^ set term ;^")
    else: print(s+';')
P
}
# (first: what the joins below hold stays with the server a while)
echo "-- a product of 26 million rows"
DB="$D/joinwalk-big.fdb"; rm -f "$DB"
echo "create database '127.0.0.1/$PORT:$DB' user '$U' password '$P';" | "$ISQL" -q
T='RDB$TYPES a, RDB$TYPES b, RDB$TYPES c'
got=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$DB" 2>&1 <<< "set heading off; select count(*) - (select count(*) from rdb\$types) * (select count(*) from rdb\$types) * (select count(*) from rdb\$types) from $T; select sum(a.rdb\$type) - (select sum(rdb\$type) from rdb\$types) * (select count(*) from rdb\$types) * (select count(*) from rdb\$types) from $T; select first 1 1 from $T; select count(*) - (select count(*) from rdb\$types) * (select count(*) from rdb\$types) * 9 from rdb\$types a left join rdb\$types b on b.rdb\$type > -1000000 right join (select first 9 rdb\$type t from rdb\$types) c on c.t is not null;" | tr -s ' \n' ' ')
most=$(awk '/VmHWM/{print int($2 / 1024)}' /proc/$srv/status)
if [ "$got" = " 0 0 1 0 " ]; then echo "OK   its count, its sum, its first row; the count of an outer one"; else echo "FAIL the product: $got"; fail=1; fi
if [ "$most" -lt 200 ]; then echo "OK   the server never held 200 MB"; else echo "FAIL the server held $most MB"; fail=1; fi

for seed in 1 2 3 4; do
    same "500 random joins, seed $seed" 900 <<< "$(gen $seed 500)"
done
for seed in 5 6; do
    same "400 joins that feed loops and INSERTs, seed $seed" 900 <<< "$(gen $seed 400 loops)"
done
for seed in 7 8; do
    same "400 joins, most of them LEFT and RIGHT, seed $seed" 900 <<< "$(gen $seed 400 outer)"
done
same "200 of those that feed loops and INSERTs, seed 9" 900 <<< "$(gen 9 200 loopsouter)"

[ $fail = 0 ] && echo "PASS joinwalk" || echo "FAIL joinwalk"
exit $fail
