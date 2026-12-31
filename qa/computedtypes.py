"""A computed column of a declared type: every type over eighteen expressions, read
by a select, in text, in a condition, through a derived table, in a block, and
written back. qa/computedtypes.py <port>: one line a statement."""
import sys,os
from firebird.driver import create_database
from firebird.driver.types import DatabaseError
p=sys.argv[1]
c=create_database(f"127.0.0.1/{p}:/tmp/fbhandson/computedtypes-{p}.fdb",user="SYSDBA",password="masterkey",overwrite=True); x=c.cursor()
T=["smallint","integer","bigint","int128","numeric(9,1)","numeric(9,3)","numeric(18,4)","double precision","float","decfloat(16)","decfloat(34)","char(6)","varchar(6)","varchar(2)","varchar(30)","date","time","timestamp","boolean"]
X=["1.2","1.55","a","n","n*2","f","2.5e0","'7'","v","a||''","null","dt","ts","a/2","-a","upper(v)","'2024-01-02'","'x'"]
for i,t in enumerate(T):
  cols=",".join(f"x{k} {t} computed by ({e})" for k,e in enumerate(X))
  x.execute(f"create table c{i}(id int primary key,a int,n numeric(9,2),f double precision,v varchar(5),dt date,ts timestamp,{cols})"); c.commit()
  x.execute(f"insert into c{i}(id,a,n,f,v,dt,ts) values(1,3,4.25,5.5,'ab',date '2024-02-03',timestamp '2024-02-03 10:11:12')"); c.commit()
  for k,e in enumerate(X):
    r=[]
    for q in (f"select x{k} from c{i}",f"select x{k}||'|' from c{i}",f"select id from c{i} where x{k}||''='1'",f"select z||'|' from (select x{k} z from c{i}) y",f"execute block returns(m varchar(60)) as begin for select x{k} from c{i} into m do suspend; end",f"execute block returns(m varchar(60)) as begin for select id,x{k} from c{i} as cursor q do begin m=q.x{k}||'|'; update c{i} set v=q.x{k} where id=1; suspend; end end",f"select v from c{i}"):
      try: x.execute(q); v=x.fetchone(); r.append(repr(v and v[0]))
      except DatabaseError as z: r.append('E'+str(z.sqlstate))
    c.rollback()
    for w,v in zip(('select','text','where','derived','block','write','after'),r): print(t,e,w,'->',v)
sys.stdout.flush(); os._exit(0)
