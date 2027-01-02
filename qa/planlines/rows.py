# rows and random conditions over them, an index of every kind: rows.py <seed> <rows>
import random,sys
seed=int(sys.argv[1]); n=int(sys.argv[2]); R=random.Random(seed)
print("""create table t(id int not null primary key, a int, b numeric(9,2), c bigint, d date, e timestamp, f time, s varchar(12), h char(6), x double precision, o boolean, q numeric(30,2));
create table u(id int, a int, s varchar(12), d date);
commit;""")
def q(v): return 'null' if v is None else v
S=['','a','ab','abc','abcd','abcde','ab c','b','B','~','a b','zz','A1',' x']
def val(k):
    if R.random()<.12: return None
    return {'a':lambda:str(R.randint(-3,8)),'b':lambda:R.choice(['-1.5','0','0.01','1','1.25','2','2.5','100','-300.75']),'c':lambda:R.choice(['0','1','-1','255','256','65536','-70000','9999999999']),
     'd':lambda:"date '20%02d-0%d-1%d'"%(R.randint(0,3),R.randint(1,3),R.randint(0,3)),'e':lambda:"timestamp '200%d-01-01 %02d:00:00'"%(R.randint(0,3),R.choice([0,0,12])),'f':lambda:"time '%02d:00'"%R.randint(0,5),
     's':lambda:"'%s'"%R.choice(S),'h':lambda:"'%s'"%R.choice(S),'x':lambda:R.choice(['0e0','1e0','-1.5e0','0.1e0','2e0','1e10']),'o':lambda:R.choice(['true','false']),'q':lambda:R.choice(['0','1.5','-1.5','123456789012345678901.25','2'])}[k]()
cols='abcdefshxoq'
for i in range(n): print(f"insert into t values({i},"+','.join(q(val(k)) for k in cols)+");")
for i in range(12): print(f"insert into u values({i},{q(val('a'))},{q(val('s'))},{q(val('d'))});")
print("commit;")
for i in range(9):
    k=R.sample(cols,R.choice([1,1,2,2,3]))
    print(f"create {R.choice(['','','descending '])}index i{i} on t({','.join(k)});")
for i,e in enumerate(R.sample(['upper(s)','a+1','a*b','lower(h)','c-a','s||h','extract(year from d)'],3)):
    print(f"create {R.choice(['','descending '])}index e{i} on t computed by ({e});")
ex={'upper(s)':'s','a+1':'a','lower(h)':'s','c-a':'c','s||h':'s','extract(year from d)':None,'a*b':'b'}
print("commit;")
def one(a=''):
    if R.random()<.2:
        e=R.choice(list(ex)); k=ex[e]; v=(lambda:str(R.randint(2000,2004))) if k is None else (lambda:val(k) or '1')
        if k=='s': v=lambda:val('s') or "'a'"
    else:
        k=R.choice(cols); e=a+k; v=lambda:val(k) or 'null'
    r=R.random()
    if r<.4: return f"{e} = {v()}" if R.random()<.8 else f"{v()} = {e}"
    if r<.6: return f"{e} {R.choice(['<','<=','>','>='])} {v()}"
    if r<.7: return f"{e} between {v()} and {v()}"
    if r<.8: return f"{e} is null"
    if r<.9: return f"{e} in ({v()},{v()})"
    if k in ('s','h'): return f"{e} {R.choice(['starting with','like'])} '{R.choice(['a','ab','ab%','a_c%','abcde','','%','ab ','b%'])}'"
    return f"{e} {R.choice(['=','<>'])} {v()}"
def cond(d=0):
    r=R.random()
    if d<2 and r<.55: return f"({cond(d+1)} and {cond(d+1)})"
    if d<2 and r<.7: return f"({cond(d+1)} or {cond(d+1)})"
    return one()
print("-- the statements\nset list on; set count on;")
for i in range(250):
    c=cond()
    r=R.random()
    if r<.6: print(f"select id from t where {c};")
    elif r<.7: print(f"select count(*), min(a), max(s) from t where {c};")
    elif r<.8:
        k=R.choice(['a','s','d']); op=R.choice(['=','=','>=','<'])
        print(f"select u.id, (select count(*) from t where t.{k} {op} u.{k} and {one('t.')}) n from u;")
    elif r<.88: print(f"select u.id, case when exists(select 1 from t where t.{R.choice(['a = u.a','s = u.s','d = u.d','h = u.s','a = u.a and t.s = u.s'])} and {one('t.')}) then 1 else 0 end e from u;")
    elif r<.94: print(f"select u.id, t.id from u join t on t.a = u.a and t.{R.choice(['s = u.s','d = u.d','s >= u.s'])} order by 1,2;")
    else: print(f"update t set a=a where {c}; rollback;")
