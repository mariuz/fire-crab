#!/usr/bin/env python3
"""The rows of selectable procedures, read wherever a statement may read some.

procrows.py <port> <database file>: every statement is run over the same rows,
and what it answers and leaves in the tables is a line - the gate compares the
engine's with ours."""
import os
import sys

from firebird.driver import create_database

port, base = sys.argv[1:3]
con = create_database(f"127.0.0.1/{port}:{base}", overwrite=True, user="SYSDBA", password="masterkey", charset="utf8")
c = con.cursor()


def ex(s, p=None):
    try:
        c.execute(s, p) if p else c.execute(s)
        return repr(c.fetchall()) if c.description else "ok %s" % c.affected_rows
    except Exception as e:
        t = " ".join(str(e).split())
        # (nothing beside "Dynamic SQL Error" but a place: not served)
        return " refused" if t == "Dynamic SQL Error" or t.startswith("Dynamic SQL Error -At ") else "ERR " + t


for s in ["create table t(id int primary key,k int,n int)","create table u(id int primary key,k int,n int)","create table x(id int primary key,k int,n int,s varchar(20))","create table lg(id int,m int)","create table l(id int,m int)",
"create procedure ps(a int) returns(o int,n int) as begin o=0; while(o<a) do begin o=o+1; n=o*10; suspend; end end",
"create procedure pt(a int) returns(id int,n int) as begin for select id,n from t where id<=:a order by id into id,n do suspend; end",
"create procedure px(a int) returns(id int,n int) as begin for select id,n from x where id<=:a order by id into id,n do suspend; end",
"create procedure pn returns(o int) as begin o=1; suspend; o=null; suspend; o=3; suspend; end",
"create procedure pe(a int) returns(o int) as begin o=1; suspend; o=1/:a; suspend; end",
"create procedure pz(a int) returns(o int) as begin o=1/:a; suspend; end",
"create procedure pd(a int=3,b int=2) returns(o int) as begin o=a*b; suspend; o=a+b; suspend; end",
"create procedure pv(a varchar(10)) returns(s varchar(12),l int) as begin s=a||'x'; l=char_length(a); suspend; s=upper(a); suspend; end",
"create procedure pw(a int) returns(o int) as begin insert into lg values(:a,1); o=a; suspend; o=a+1; suspend; end",
"create procedure pc(a int) returns(o int) as begin for select n from ps(:a) into o do begin o=o+1; suspend; end end",
"create procedure pr(a int) returns(o int) as begin o=a; suspend; if(a>0) then for select o from pr(:a-1) into o do suspend; end",
"create procedure pi returns(o int) as begin o=0; while(1=1) do begin o=o+1; suspend; end end",
"create procedure pq(a int) returns(d date,q numeric(9,2),b boolean,f double precision) as begin d=date '2020-01-01'+a; q=a/3.0; b=(a>2); f=a/4e0; suspend; end",
"create function fp(a int) returns int as declare r int; begin select sum(o) from ps(:a) into r; return r; end",
"create function ft(a int) returns int as begin return (select sum(n) from pt(:a)); end",
"create function fx(a int) returns int as begin return (select sum(n) from px(:a)); end",
"create function fe(a int) returns int as begin return (select sum(o) from pe(:a)); end",
"create view v as select o,n from ps(4) where o>1","create view vt as select t.id,p.o from t join ps(t.id) p on p.o<3","create package pk as begin procedure pp(a int) returns(o int); function pf(a int) returns int; end",
"create package body pk as begin procedure pp(a int) returns(o int) as begin o=a; suspend; o=a*2; suspend; end function pf(a int) returns int as begin return (select sum(o) from pp(:a)); end end"]:
    r=ex(s); con.commit()
    if r[:3]=="ERR": print("SETUP",r,s,file=sys.stderr)
P=["ps({})","pt({})","px({})","pd({})","pc({})","pr({})","pn","pe({})","pz({})","pw({})","pk.pp({})"]
S=[]
for p in P:
    col="id" if p[:2] in("pt","px") else "o"
    a=p.format(3); d=p.format("x.id"); t=p.format("t.id"); e=p.format("u.id")
    S+=[f"insert into x(id,n) select {col}+20,{col} from {a} where {col} is not null",f"insert into x(id,n) select t.id*100+p.{col},p.{col} from t cross join {t} p",f"insert into l select t.id,p.{col} from t left join {t} p on p.{col}>2",
        f"update x set n=(select count(*) from {d})",f"update x set n=(select max({col}) from {a}) where k=1",f"update x set n=(select first 1 {col} from {d})",f"delete from x where id in (select {col} from {a})",f"delete from x where exists(select 1 from {d} p where p.{col}=x.id+1)",f"delete from x where id>all(select {col} from {a})",
        f"merge into x using {a} p on x.id=p.{col} when matched then update set n=x.n+p.{col} when not matched then insert(id,n) values(p.{col}+50,1)",f"merge into x using (select t.id,sum(p.{col}) s from t cross join {t} p group by t.id) q on q.id=x.id when matched then update set n=q.s",
        f"execute block returns(r int) as begin for select {col} from {a} into r do begin insert into l values(:r,1); suspend; end end",f"execute block returns(r int,q int) as begin for select t.id,p.{col} from t join {t} p on 1=1 order by 1,2 into r,q do begin update x set n=n+:q where id=:r; suspend; end end",
        f"execute block returns(r int) as begin for select {col} from {p.format(5)} into r do begin update t set n=n+100 where id=:r+1; update x set n=n+100 where id=:r+1; suspend; end end",
        f"execute block returns(r int) as declare i int=1; begin while(i<4) do begin r=(select sum({col}) from {p.format(':i')}); insert into l values(:i,:r); i=i+1; suspend; end end",
        f"execute block returns(r int) as begin for select {col} from {a} into r do begin suspend; when any do begin r=-1; suspend; end end when any do begin r=-2; suspend; end end",
        f"execute block as declare c cursor for (select {col} from {a}); declare r int; begin open c; while(1=1) do begin fetch c into r; if(row_count=0) then leave; insert into l values(:r,2); end close c; end",
        f"select t.id,(select sum({col}) from {t}) from t order by 1",f"select t.id,p.{col} from t,{t} p order by 1,2",f"select t.id,p.{col} from t left join {t} p on p.{col}=t.id order by 1,2",f"select count(*),sum({col}) from {a}",f"select {col} from {a} order by 1 desc",f"select u.id,p.{col} from u join {a} p on p.{col}=u.id order by 1",f"select {col} from {a} union all select id from t order by 1",f"select {col},row_number() over(order by {col}) from {a} order by 1"]
for f in ("fp({})","ft({})","fx({})","fe({})","pk.pf({})"):
    a=f.format("id")
    S+=[f"update x set n={a}",f"delete from x where {a}>10",f"insert into x(id,n) select id+20,{a} from x",f"insert into x(id,n) select id+20,{a} from t",f"select id,{a} from t order by 1",f"select t.id,{f.format('u.id')} from t join u on u.id=t.id order by 1",f"select sum({a}) from t",f"update t set n={a}",f"select {f.format(0)} from rdb$database",f"execute block returns(r int) as begin for select id from x where {a}>0 order by id into r do begin update t set n=n+1; update x set n=n+1 where id=:r+1; suspend; end end"]
S+=["insert into x(id,n) select o+30,n from v","update x set n=(select sum(o) from vt where vt.id=x.id)","delete from x where id in(select o from v)","select * from v order by 1","select * from vt order by 1,2","insert into l select id,o from vt",
"insert into x(id,n) select o+30,(select sum(n) from pt(o)) from ps(3)","insert into x(id,s) select l+40,s from pv('ab') where s<>'AB'","insert into x(id,s) select l+40,s from pv('abcdefghijk')","insert into x(id,s) select first 1 l+40,s from pv('zz') order by s","update x set s=(select first 1 s from pv(x.id))","insert into x(id,s) select first 1 l+40,s from pv('é')",
"insert into x(id,n) select first 3 o,o from pi","update x set n=(select first 1 o from pi)","delete from x where exists(select 1 from pi)","insert into x(id,n) select first 1 o+30,o from pe(0)","select first 1 o from pe(0)","insert into x(id,n) select o+30,1 from pd","insert into x(id,n) select o+30,1 from pd(7)","insert into x(id,n) select o+30,1 from pd(7,1)","insert into x(id,n) select o+30,1 from pd(1,2,3)","insert into x(id,n) select o+30,1 from ps('a')","insert into x(id,n) select nope from ps(1)","insert into x(id,n) select o from nop(1)",
"insert into x(id,s) select 60,d||' '||q||' '||b||' '||f from pq(5)","insert into x(id,s) select 60,d from pq(5) where b and q>1.6 and f=1.25","select d,q,b,f from pq(2) where d>date '2020-01-01'","update x set n=(select q from pq(x.id))","insert into x(id,n) select a.o*10+b.o,1 from ps(2) a cross join ps(a.o) b","insert into x(id,n) select a.o*10+b.o,1 from ps(2) a left join pt(a.o) p on p.id=2 join ps(3) b on b.o=a.o","insert into x(id,n) select t.id*100+p.o,u.n from t join u on u.id=t.id join ps(u.id) p on p.o=t.id","insert into x(id,n) select t.id*100+p.o,u.n from t join ps(t.id) p on p.o=t.id left join u on u.id=p.o",
"insert into l select k,count(*) from t join ps(t.id) p on 1=1 group by k","insert into l select distinct p.o,1 from t join ps(t.id) p on 1=1","insert into x(id,n) select o+30,n from ps(5) order by n desc rows 2","insert into x(id,n) select p.o+30,p.n from ps(3) p where not exists(select 1 from pt(p.o) q where q.id=2)","insert into x(id,n) select o+30,1 from ps(2) union all select id+60,1 from pt(2)",
"update x set n=(select sum(o) from ps(?)) where id=?","delete from x where id in(select o from ps(?))","insert into x(id,n) select o+?,1 from ps(?)","update x set (k,n)=(select o,n from ps(1))","update or insert into x(id,n) values((select max(o) from ps(2)),7) matching(id)","insert into x(id,n) values((select max(o)+30 from ps(2)),(select sum(o) from pr(4)))","select r.rdb$db_key from ps(1) r","insert into x(id,n) select p.o,1 from ps(2) p with lock"]
for i,s in enumerate(S):
    for q in ("delete from t","delete from u","delete from l","delete from x","delete from lg"): c.execute(q)
    for k in range(1,6): c.execute("insert into t values(?,?,?)",(k,0 if k%2 else 1,k*10)); c.execute("insert into x(id,k,n) values(?,?,?)",(k,k%3,k))
    for k in range(1,5): c.execute("insert into u values(?,?,?)",(k*2-1,k%3+1,k*10))
    con.commit()
    r=ex(s,(2,)*s.count("?") or None)
    print(i,r,"T",ex("select id,k,n from t order by id"),"X",ex("select id,k,n,s from x order by id"),"L",ex("select id,m from l order by id,m"),"G",ex("select id,m from lg order by id,m"),"|",s,flush=True)
    con.rollback()
sys.stdout.flush()
os._exit(0)
