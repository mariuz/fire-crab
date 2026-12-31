"""The common type of a value list: COALESCE, MINVALUE, IIF, DECODE and NULLIF of
every pair of types, and COALESCE / MAXVALUE over what a list may hold, each cast
to text, put into another table, and in a condition. qa/listtypes.py <port>:
one line a statement."""
import sys, os
from firebird.driver import create_database
from firebird.driver.types import DatabaseError
p=sys.argv[1]
c=create_database(f"127.0.0.1/{p}:/tmp/fbhandson/listtypes-{p}.fdb",user="SYSDBA",password="masterkey",overwrite=True)
x=c.cursor(); x.execute("create table d(id int primary key,s smallint,i int,b bigint,h int128,n numeric(9,2),q numeric(18,4),w numeric(30,3),f double precision,r float,d decfloat(16),e decfloat(34),z int,dt date,ts timestamp,t varchar(5))"); x.execute("create sequence gg"); x.execute("create table g(x varchar(80))"); c.commit()
x.execute("insert into d values(1,1,2,3,4,5,6,7,8,9,10,11,null,date '2024-01-02',timestamp '2024-01-01 10:00:00','12')"); c.commit()
x.execute("create function fn(a int) returns numeric(9,2) as begin return a; end"); x.execute("create function fi(a int) returns int as begin return a; end"); x.execute("create function ft(a int) returns char(3) as begin return a; end"); c.commit()
X=["(select n from d d2)","(select sum(n) from d d2)","(select sum(q) from d d2 where 1=0)","(select max(n) from d d2 where d2.id=9)","(select count(*) from d d2)","(select avg(n) from d d2)","(select fn(id) from d d2)","fn(id)","fi(id)","fn(null)","ft(id)","n*2","n*q","n+q","n/3","-n","abs(n)","round(n)","round(q,2)","trunc(q,1)","floor(n)","ceil(q)","mod(i,3)","char_length(t)","extract(year from dt)","extract(second from ts)","position('2',t)","dt-dt","ts-ts","sign(n)","cast(n as numeric(18,4))","cast(null as numeric(9,3))","iif(id=1,n,1)","decode(id,1,n,q)","coalesce(z,n)","maxvalue(i,n)","sqrt(4)","power(2,2)","(select first 1 n from d d2 order by id)","(select sum(f) from d d2)","(select sum(d) from d d2 where 1=0)","(select max(t) from d d2)","gen_id(gg,0)","bin_and(i,3)","current_connection*0","upper(t)","substring(t from 1 for 1)","trim(t)","lpad(t,3)","left(t,1)"]
A=['s','i','b','h','n','q','w','f','r','d','e','1','2.50','3e0','dt','ts',"'9'",'t']
E=[]
for a in A:
  for b in A:
    if a!=b: E+=[f"coalesce({a},{b})",f"coalesce(nullif({a},{a}),{b})",f"minvalue({a},{b})",f"iif(id=1,{a},{b})",f"decode(id,1,{a},{b})",f"nullif({a},{b})"]
for a in X: E+=[f"coalesce({a},0)",f"coalesce(z,{a})",f"coalesce(1,{a})",f"maxvalue({a},1)",f"coalesce({a},2.125)",f"coalesce({a},'x')"]
G=["coalesce(sum(n),0)","coalesce(sum(q),1)","coalesce(sum(i),2.50)","coalesce(max(n),0)","coalesce(avg(n),0)","coalesce(count(*),1.5)","coalesce(sum(f),0)","coalesce(max(t),'none')","coalesce(sum(n*q),0)","maxvalue(sum(n),0)","coalesce(null,sum(n),0)","coalesce(min(dt),current_date)"]
for e in E:
  r=[]
  for q in (f"select cast({e} as varchar(60)) from d",f"insert into g select {e}||'|' from d returning x",f"select 1 from d where cast({e} as varchar(60))='q'"):
    try:
      x.execute(q); v=x.fetchone(); r.append(v and v[0])
    except DatabaseError as z: r.append('E'+str(z.sqlstate))
  for i,v in enumerate(r): print(e,('text','insert','where')[i],'->',repr(v))
x.execute("create table h(id int primary key, a char(1), b char(3), v varchar(4), n int)"); c.commit()
x.execute("insert into h values(1,'a','bcd','v',5)"); x.execute("insert into h values(2,null,'b',null,5)"); c.commit()
for e in ["coalesce(a,b)","coalesce(b,a)","coalesce(a,'zz')","coalesce(null,a,b)","coalesce(a,v)","coalesce(v,b)","maxvalue(b,a)","minvalue(a,b)","minvalue(a,'bc','bcde')","iif(n=5,a,b)","coalesce(upper(a),b)","minvalue('a','bc')","coalesce(a,cast('q' as char(4)))","coalesce(a,cast('q' as varchar(4)))","coalesce((select max(a) from h),b)"]:
  for q in (f"select {e}||'|' from h where id=1", f"select {e}||'|' from h where id=2", f"insert into g select {e}||'|' from h where id=1 returning x", f"select char_length({e}) from h where id=1", f"select id from h where {e}||'|'='a  |'"):
    try: x.execute(q); v=x.fetchone(); print(q,'->',repr(v and v[0]))
    except DatabaseError as z: print(q,'-> E'+str(z.sqlstate))
# in a body: columns of three sets, a computed one, read through a cursor
for n, cs in enumerate(("NONE", "UTF8", "WIN1252")):
  x.execute(f"create table k{n}(id int primary key, a char(1) character set {cs}, b char(3) character set {cs}, v varchar(4) character set {cs}, m int, s numeric(9,2), tot computed by (m*s))"); c.commit()
  x.execute(f"insert into k{n}(id,a,b,v,m,s) values(1,'a','bcd','v',2,3)"); x.execute(f"insert into k{n}(id) values(2)"); c.commit()
  for e in ("coalesce(q.a,'zz')","coalesce(q.b,'zz')","coalesce('zz',q.b)","coalesce(q.a,'zzzzzzz')","coalesce(q.a,q.b)","coalesce(q.a,'')","coalesce(q.a,q.v)","coalesce(upper(q.a),'zz')","coalesce(q.tot,1)","coalesce(0,q.tot)","coalesce(q.m,q.tot)"):
    try:
      x.execute(f"execute block returns(m varchar(60)) as begin for select id,a,b,v,m,tot from k{n} order by id as cursor q do begin m={e}||'|'; insert into g values(:m); suspend; end end"); print(cs,e,'->',[str(z[0]) for z in x.fetchall()])
    except DatabaseError as z: print(cs,e,'-> E'+str(z.sqlstate))
for e in G:
  for w in ("","where 1=0","group by id","where 1=0 group by id"):
    r=[]
    for q in (f"select cast({e} as varchar(60)) from d {w}",f"insert into g select {e}||'|' from d {w} returning x",f"select {e}||'q' from (select * from d) d {w}"):
      try:
        x.execute(q); v=x.fetchone(); r.append(v and v[0])
      except DatabaseError as z: r.append('E'+str(z.sqlstate))
    for i,v in enumerate(r): print(e,w,('text','insert','derived')[i],'->',repr(v))
sys.stdout.flush(); os._exit(0)
