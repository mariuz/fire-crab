# random statements over one table with an index of every kind: statements.py <rows> <seed>
import random, sys
random.seed(int(sys.argv[2]))
print("""set list off;
create table t(id int not null primary key, a int, b int, c int, d date, s varchar(20), u varchar(20) character set utf8 collate unicode_ci, f boolean, n numeric(10,2), x computed by (a+b), big bigint);
create index t_ab on t(a,b);
create index t_bca on t(b,c,a);
create descending index t_cd on t(c);
create descending index t_ad on t(a,d);
create index t_s on t(s);
create index t_u on t(u);
create index t_up on t computed by (upper(s));
create index t_sum on t computed by (a+c);
create index t_part on t(d) where b > 5;
create index t_part2 on t(c) where s is not null;
create unique index t_n on t(n, id);
create unique index t_un on t(u, id);
create index t_f on t(f);
create index t_x on t computed by (x);
commit;
set term ^;
execute block as declare i int=0; begin while(i<%d) do begin i=i+1; insert into t(id,a,b,c,d,s,u,f,n,big) values(:i,mod(:i,10),mod(:i,37),mod(:i*7,200),date '2000-01-01'+mod(:i,90),'s'||mod(:i,50),'u'||mod(:i,300),mod(:i,3)=0,:i/10.0,:i); end end^
set term ;^
commit;
%s
-- the statements"""%(int(sys.argv[1]),'\n'.join('set statistics index %s;'%x for x in 't_ab t_bca t_cd t_ad t_s t_u t_up t_sum t_part t_part2 t_n t_un t_f t_x'.split())+"\ncommit;"))
ic=['id','a','b','c','big','n','x','a+c','a + b']
def lit(): return str(random.choice([1,2,5,7,30,500]))
def pr():
    r=random.random()
    if r<.5:
        c=random.choice(ic); k=random.choice(['=','=','=','<','>','<=','>=','<>'])
        return random.choice([f"{c} {k} {lit()}",f"{c} {k} {lit()}",f"{lit()} {k} {c}",f"{c} between {lit()} and {lit()}",f"{c} in ({lit()}, {lit()}, 99)",f"{c} is null",f"{c} is not distinct from {lit()}",f"{c} = {random.choice(ic[:5])}"])
    if r<.75:
        c=random.choice(['s','u','upper(s)'])
        return random.choice([f"{c} = 's5'",f"{c} like 's1%'",f"{c} like '%s1'",f"{c} starting with 's'",f"{c} in ('s1','s2')",f"{c} > 's3'",f"{c} is null",f"{c} is not null",f"{c} containing 'x'",f"{c} similar to 's1%'"])
    return random.choice(["f","not f","f = true","f is true","f is null","d = date '2000-02-01'","d > date '2000-02-01'","d between date '2000-01-05' and date '2000-01-09'","b > 5","s is not null","not (a = 1)","not (a = 1 and b = 2)","extract(year from d) = 2000","coalesce(a,b) = 1"])
def w():
    n=random.choice([1,1,2,2,3,4]); o=pr()
    for _ in range(n-1):
        j=random.choice([' and ',' and ',' or ']); q=pr()
        if random.random()<.3: q='('+q+random.choice([' or ',' and '])+pr()+')'
        o+=j+q
    return o
keys=['id','a','b','c','d','s','u','n','x','f','a, b','b, c','b, c, a','a, d','a desc','c desc','a desc, d desc','upper(s)','a+c','n, id','u, id','id desc','a nulls last','a nulls first','c desc nulls first','c desc nulls last','d desc']
for i in range(220):
    r=random.random(); wh='' if random.random()<.2 else ' where '+w()
    if r<.3: print(f"select id from t{wh};")
    elif r<.55: print(f"select id from t{wh} order by {random.choice(keys)};")
    elif r<.7: print(f"select first 5 id from t{wh} order by {random.choice(keys)};")
    elif r<.85:
        k=random.choice([k for k in keys if ' desc' not in k and 'nulls' not in k]); print(f"select count(*) from t{wh} group by {k};")
    elif r<.93: print(f"select {random.choice(['min','max'])}({random.choice(['id','a','b','c','d','n','s','u','upper(s)','a+c'])}) from t{wh};")
    elif r<.97: print(f"delete from t{wh};")
    else: print(f"select x1.id from t x1{wh};")
