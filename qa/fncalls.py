#!/usr/bin/env python3
"""Stored functions that read tables, called wherever a statement may call one.

fncalls.py <port> <database file>: every statement is run and what it answers,
and leaves in the tables, is a line - the gate compares the engine's with ours.
  W  plain writes, B the same in an EXECUTE BLOCK, X many functions in as many
  shapes of a write, R queries, C a BOOLEAN function as a condition, K what a
  value kept from an earlier call may not hide, N how many records a statement
  says it selected and wrote."""
import os
import sys

from firebird.driver import Isolation, connect, create_database, tpb
from firebird.driver.types import StmtInfoCode

port, base = sys.argv[1:3]

# (the driver falls over a statement that outlives its connection: all are held)
HELD = []
sys.stdout.reconfigure(line_buffering=True)


def fresh(tag):
    f = f"127.0.0.1/{port}:{base}-{tag}"
    con = create_database(f, overwrite=True, user="SYSDBA", password="masterkey", charset="utf8")
    c = con.cursor()

    def ex(s, p=()):
        try:
            c.execute(s, p)
            return str(c.fetchall()) if c.description else "ok %s" % c.affected_rows
        except Exception as e:
            t = " ".join(str(e).split())
            # (nothing beside "Dynamic SQL Error" but a place: not served)
            return " refused" if t == "Dynamic SQL Error" or t.startswith("Dynamic SQL Error -At ") else "ERR " + t[:230]

    for s in SETUP:
        r = ex(s)
        con.commit()
        if r[:3] != "ok ":
            print("SETUP", r, s)
    return f, con, c, ex


SETUP = ["create table t(id int primary key,k int,n int)","create table u(id int primary key,k int,n int)","create table l(id int,m int)","create sequence g",
"create function cnt returns int as declare r int; begin select count(*) from t where k=1 into r; return r; end",
"create function mx(a int) returns int as declare r int; begin select max(n) from t where id<=:a into r; return r; end",
"create function su(a int) returns int as begin return (select sum(n) from u where k=:a); end",
"create function ex(a int) returns boolean as begin return exists(select 1 from u where id=:a and k>1); end",
"create function wr(a int) returns int as begin insert into l values(:a,(select count(*) from l)); return a; end",
"create function lk returns int as declare r int; begin select count(*) from l into r; return r; end",
"create function dt(a int) returns int deterministic as declare r int; begin select max(n) from t where id<=:a into r; return r; end",
"create function pl(a int) returns int as begin return a+1; end",
"create view v as select id,k,n from t where k<9","create view vf as select id,k,su(k) s from t",
"create procedure ps(a int) returns(o int) as begin for select n from u where k<=:a order by id into o do suspend; end"]
WRITES = ["update t set k=1 where id=cnt()+1","update t set n=cnt()","update t set k=1,n=cnt()","update t set n=mx(id)","update t set n=mx(id) where id>2","update t set n=n+mx(3)","update t set n=su(k)","update t set n=su(k) where ex(id)","update t set n=0 where ex(id)","update t set n=0 where mx(id)>20","update t set n=mx(id)+1 where mx(id)<40","update t set k=1 where cnt()<3","update t set k=1 where cnt()<3 and id>1","update t set k=k+1 where id=2 or mx(id)=10",
"update t set n=wr(id)","update t set n=wr(id) where id>2","update t set n=lk() where wr(id)>0","update t set k=wr(id),n=lk()","update t set n=su(k) order by id desc rows 2","update t set n=mx(id) order by id desc","update t set n=mx(id) returning id","update t set n=mx(id) where id=3 returning old.n,new.n","update t set n=cnt() where id=3 returning cnt(),n","update t set k=1 where id=3 returning cnt()",
"update t set n=dt(id)","update t set n=dt(3)+k","update v set n=mx(id)","update v set n=su(k) where ex(id)","update t set n=(select max(su(u.k)) from u where u.id=t.id)","update t set n=coalesce(su(id),mx(id))","update t set n=case when ex(id) then su(k) else mx(id) end","update t set n=pl(mx(id))","update t set n=pl(id)",
"delete from t where ex(id)","delete from t where mx(id)>20","delete from t where cnt()>1","delete from t where cnt()>1 and id<3","delete from t where id=cnt()","delete from t where wr(id)=2","delete from t where su(k)>30","delete from t where not ex(id)","delete from t where mx(id)>20 returning id","delete from v where mx(id)>20","delete from t where dt(id)<30","delete from t order by mx(id) desc rows 1","delete from t where id in (select su(k)-29 from u)",
"insert into t select id+10,k,mx(id) from u","insert into t select id+10,k,cnt() from u","insert into t(id,n) select id+10,su(k) from u where ex(id)","insert into t select id+10,cnt(),mx(99) from t","insert into t(id,n) select id+10,mx(99) from t order by id","insert into l select id,lk() from t","insert into l select wr(id),lk() from t","insert into l select su(k),count(*) from t group by 1","insert into l select id,su(k) from vf","insert into l select id,s from vf","insert into l select o,su(o) from ps(3)","insert into t values(50,cnt(),mx(99))","insert into t(id,n) values(51,su(2)) returning n","insert into t(id,k,n) values(51,1,0) returning cnt()","insert into l select t.id,su(u.k) from t join u on u.id=t.id","insert into l select id,su(k) from t union all select id,mx(id) from u","insert into l select id,dt(id) from t",
"update or insert into t(id,n) values(3,mx(3))","update or insert into t(id,n) values(33,mx(3)) returning n","merge into t using u on t.id=u.id when matched then update set n=su(u.k) when not matched then insert(id,n) values(u.id,mx(99))",
"select id,mx(id) from t order by id","select id from t where ex(id)","select id,s from vf order by id","select sum(mx(id)) from t","select id from t order by mx(id),id"]
MARKED = [("update t set n=su(?) where id=?",(2,3)),("update t set n=mx(id)+? where ex(id)",(5,)),("delete from t where mx(id)>?",(20,)),("insert into t(id,n) select id+?,su(k) from u",(20,)),("update t set n=mx(?)",(3,)),("delete from t where su(?)=k",(2,))]


def writes(block):
    f, con, c, ex = fresh("b" if block else "w")
    for i,x in enumerate(WRITES + MARKED):
        s,p=x if isinstance(x,tuple) else (x,())
        for q in ("delete from t","delete from u","delete from l"): c.execute(q)
        for k in range(1,6): c.execute("insert into t values(?,?,?)",(k,0 if k%2 else 1,k*10))
        for k in range(1,5): c.execute("insert into u values(?,?,?)",(k*2-1,k%3+1,k*10))
        con.commit()
        r=ex("execute block as begin " + s + "; end" if block and not p and s[:6] != "select" else s, p)
        print("B" if block else "W", i,r,"T",ex("select id,k,n from t order by id"),"L",ex("select id,m from l"),"|",s,p)
        con.rollback()
    HELD.append(locals())


def many(tag="x"):
    """many functions in many writes"""
    f, con, c, ex = fresh(tag)
    for s in ["create function mv(a int) returns int as begin return (select count(*) from v where id<=:a); end",
    "create function n2(a int) returns int as begin return mx(a)+su(a); end",
    "create function n3(a int) returns int as begin return n2(a)+pl(a); end",
    "create function fj(a int) returns int as begin return (select sum(t.n+u.n) from t join u on t.id=u.id where t.id<=:a); end",
    "create function fp(a int) returns int as declare r int; begin select sum(o) from ps(:a) into r; return r; end",
    "create function st(a int) returns varchar(20) as begin return (select max('n'||n) from t where id<=:a); end",
    "create function dd(a int) returns date as begin return (select dateadd(max(n) day to date '2020-01-01') from t where id<=:a); end",
    "create table x(id int primary key,k int,n int,s varchar(20),d date,q numeric(9,2),b boolean)","create index xk on x(k)","create descending index xn on x(n)",
    "create table lg(id int,m int)","create table ch(id int, x int references x on delete cascade on update cascade)",
    "create table y(id int,n int)","create trigger yb before insert or update or delete on y as begin insert into lg values(coalesce(new.id,old.id),(select count(*) from lg)); if(not deleting) then new.n=coalesce(new.n,0)+1; end",
    "create function lgc returns int as begin return (select count(*) from lg); end",
    "create function yc(a int) returns int as begin return (select sum(n) from y where id<>:a); end",
    "create function xs(a int) returns int as begin return (select sum(n) from x where k=:a); end",
    "create function chc(a int) returns int as begin return (select count(*) from ch where x=:a); end",
    "create view vc as select id,n from t where n<100 with check option","create view vj as select t.id,t.n,u.k from t join u on u.id=t.id","create view vv as select id,n from v where id<5",
    "create package pk as begin function pf(a int) returns int; end","create package body pk as begin function pf(a int) returns int as begin return (select sum(n) from t where id<=:a); end end"]:
        r=ex(s); con.commit()
        if r[:3]=="ERR": print("SETUP",r,s)
    fns=["mx({})","su({})","mv({})","n2({})","n3({})","fj({})","fp({})","pk.pf({})","xs({})","yc({})","lgc()","cnt()","chc({})"]
    S=[]
    for f in fns:
        a=f.format("id")
        S+=[f"update x set n={a}",f"update x set n=n+{a} where {a}>1",f"update x set n={a} order by k desc rows 3",f"update x set n={a} order by n desc",f"update x set k={a}+id where k>0",f"update x set n={a} where k=1",
            f"delete from x where {a}>10",f"delete from x where {a}>10 and k=1",f"delete from x order by {a}, id rows 2",f"delete from x where id in (select {a} from u)",f"delete from x where exists(select 1 from u where u.id=x.id and {f.format('u.id')}>5)",
            f"insert into x(id,n) select id+20,{a} from x",f"insert into x(id,n) select id+20,{a} from t where {a}>5",f"insert into x(id,n) select id+20,{a} from x order by k,id",f"insert into x(id,n) select max(id)+20+k,{f.format('k')} from x group by k",f"insert into x(id,k,n) select id+20,count(*) over(),{a} from t",f"insert into x(id,n) select distinct id+20,{a} from t",
            f"update y set n={a}",f"delete from y where {a}>1",f"insert into y select id+5,{a} from y",f"insert into y select id+5,{a} from t",f"update t set n={a}",f"delete from t where {a}>20",f"update v set n={a}",f"update vv set n={a}",f"delete from vv where {a}>10",f"update vc set n={a}*3",f"insert into v(id,n) values(70,{f.format(3)})",
            f"update x set q={a}/3.0,s={a},b=({a}>3)",f"insert into x(id,n) values((select max(id)+1 from x),{f.format(2)})",f"update x a set n={f.format('a.id')} where a.id>1",f"update or insert into x(id,n) values(2,{f.format(4)}) matching(id)"]
    S+=["update x set s=st(id)","update x set d=dd(id)","update x set s=st(id)||'é'","update x set s=st(3) where s is null","update x set id=st(2)","update x set nope=mx(1)","update x set n=mx(1) where nope=1","update nope set n=mx(1)","update x set n=mx()","update x set n=mx(1,2)","update x set n=nofn(1)","update x set q=1/su(77)","update x set n=mx(id)/(id-3)","delete from x where 1/(id-3)>mx(0)","insert into x(id,n) select 3,mx(3) from rdb$database","insert into x(id) select mx(id) from t","delete from x where mx('a')=1","insert into x(id,n) values(1,mx(3))","update x set n=mx(id),n=2","update x set id=id+mx(5)","update x set id=mx(1)","delete from t where lower(st(id))='n10'"]
    for i,s in enumerate(S):
        for q in ("delete from t","delete from u","delete from l","delete from ch","delete from x","delete from y","delete from lg"): c.execute(q)
        for k in range(1,6): c.execute("insert into t values(?,?,?)",(k,0 if k%2 else 1,k*10)); c.execute("insert into x(id,k,n) values(?,?,?)",(k,k%3,k)); c.execute("insert into y values(?,?)",(k,k))
        for k in range(1,5): c.execute("insert into u values(?,?,?)",(k*2-1,k%3+1,k*10)); c.execute("insert into ch values(?,?)",(k,k))
        c.execute("delete from lg"); con.commit()
        r=ex(s)
        print("X", i,r,"T",ex("select id,k,n from t order by id"),"X",ex("select id,k,n,s,d,q,b from x order by id"),"Y",ex("select id,n from y order by id,n"),"L",ex("select id,m from lg order by m,id"),"C",ex("select * from ch order by 1"),"|",s,flush=True)
        con.rollback()
    HELD.append(locals())


def queries(tag="r"):
    """queries"""
    f, con, c, ex = fresh(tag)
    for s in ["create view v1 as select id,pl(k) p from t","create view v2(a,b) as select id,mx(id) from t where ex(id)","create view v3 as select t.id,su(t.k) s,u.n from t join u on u.id=t.id","create view v4 as select k,sum(mx(id)) m from t group by k","create view v5 as select id,mx(id)+su(k) z from t order by id rows 3"
    ,"create view v6 as select id,cast(mx(id) as varchar(10)) c, case when ex(id) then 1 else 0 end e from t"]:
        r=ex(s); con.commit()
        if r[:3]=="ERR": print("SETUP",r,s)
    for k in range(1,6): c.execute("insert into t values(?,?,?)",(k,0 if k%2 else 1,k*10))
    for k in range(1,5): c.execute("insert into u values(?,?,?)",(k*2-1,k%3+1,k*10))
    con.commit()
    Q=[]
    for v,a,b in (("vf","id","s"),("v1","id","p"),("v2","a","b"),("v3","id","s"),("v4","k","m"),("v5","id","z"),("v6","id","c"),("v6","id","e")):
        Q+=[f"select * from {v}",f"select {b} from {v} where {a}=1",f"select {a},{b} from {v} order by {b} desc,{a}",f"select sum({b}) from {v}",f"select count(*) from {v}",f"select max({b}),count({b}) from {v} where {a}>0",f"select {b},count(*) from {v} group by {b} order by 1",f"select x.{a},x.{b},t.n from {v} x join t on t.id=x.{a} order by 1",f"select {a} from {v} where {b}>10 order by {a}",f"select {b}+1 from {v} order by {a}",f"select distinct {b} from {v} order by 1",f"select * from (select {a},{b} from {v}) d where {b} is not null order by 1",f"select id from t where id in (select {b} from {v})",f"select id,(select max({b}) from {v} where {v}.{a}=t.id) from t order by id",f"select first 2 {a},{b} from {v} order by {a}",f"with c as (select * from {v}) select {b} from c order by {a}",f"select {b} from {v} union all select n from t order by 1"]
    for f in ("mx(id)","su(k)","ex(id)","pl(id)","cnt()","n+mx(id)","coalesce(su(id),0)","mx(pl(id))"):
        Q+=[f"select {f} from t order by id",f"select id,{f} x from t where id<4 order by id",f"select id from t order by {f},id",f"select {f},count(*) from t group by {f} order by 1",f"select {f},count(*) from t group by 1 order by 1",f"select sum(n) from t group by {f} order by 1",f"select count(*) from t where {f} is not null",f"select distinct {f} from t order by 1",f"select t.id,{f.replace('(id)','(t.id)').replace('(k)','(t.k)').replace('n+','t.n+')} from t join u on t.id=u.id order by 1",f"select t.id from t left join u on t.id=u.id where {f.replace('(id)','(t.id)').replace('(k)','(t.k)').replace('n+','t.n+')} is not null order by 1",f"select max({f}),min({f}) from t" if f!="ex(id)" else "select 1 from t rows 1",f"select x from (select {f} x from t) d order by 1",f"with c as (select id,{f} x from t) select x from c order by id",f"select (select {f} from t where id=2) from rdb$database",f"select id,row_number() over(order by {f},id) from t order by id",f"select case when {f} is null then 'a' else 'b' end from t",f"select {f} from t union select 7 from t" if f!="ex(id)" else "select 1 from t rows 1",f"select id from u where exists(select 1 from t where t.id=u.id and {f.replace('(id)','(t.id)').replace('(k)','(t.k)').replace('n+','t.n+')} is not null) order by id",f"select first 2 skip 1 {f} from t order by id",f"select {f} from t where n between 10 and 30 order by n desc",f"select list({f}) from (select * from t order by id) t"]
    for i,s in enumerate(Q): print("R", i,ex(s),"|",s,flush=True)
    HELD.append(locals())


def conditions(tag="c"):
    """a BOOLEAN function as a condition"""
    f, con, c, ex = fresh(tag)
    c.execute("alter table t add b boolean"); con.commit()
    for k in range(1,6): c.execute("insert into t values(?,?,?,?)",(k,k%2,k*10,[True,False,None][k%3]))
    for k in range(1,5): c.execute("insert into u values(?,?,?)",(k*2-1,k%3+1,k*10))
    con.commit()
    c.execute("create function bp(a int) returns boolean as begin return a>2; end"); con.commit()
    for q in ("iif(b,1,0)","iif(ex(id),1,0)","iif(ex(id)=true,1,0)","iif(ex(id) is true,1,0)","iif(not ex(id),1,0)","iif(b and ex(id),1,0)","iif(ex(id) or b,1,0)","case when ex(id) then 'a' when b then 'b' else 'c' end","ex(id) and b","iif(bp(id),1,0)","case ex(id) when true then 1 else 2 end","iif(n>10 and ex(id),1,0)","not ex(id)","iif(mx(id),1,0)","iif(id,1,0)","iif((ex(id)),1,0)","iif(ex(id) is null,1,0)","iif(ex(id)<>b,1,0)","sum(iif(ex(id),1,0)) over(order by id)","iif(coalesce(b,false),1,0)","iif((select b from t where id=1),1,0)"):
        print("C", ex(f"select id,{q} from t order by id"),q)
    for q in ("select id from t where iif(ex(id),1,0)=1 order by id","select sum(iif(ex(id),n,0)) from t","select t.id,iif(ex(u.id),1,0) from t left join u on u.id=t.id order by 1","update t set n=iif(ex(id),1,0) where id<4","create view vc as select id,case when ex(id) then 1 else 0 end e from t","execute block returns(a int) as begin a=iif(ex(1),1,0); suspend; a=iif(ex(3),1,0); suspend; end","select id from t where ex(id) or b order by id","select id from t where (ex(id) and b) or bp(id) order by id"): print("C", ex(q),q); con.commit()
    HELD.append(locals())


def kept(tag="k"):
    """a value kept from an earlier call"""
    f, con, c, ex = fresh(tag)
    for s in ["create function rn(a int) returns int as begin return (select max(n) from t where id<=:a)*0+gen_id(g,1); end","create function cx(a int) returns varchar(20) as begin return (select max(n) from t)||rdb$get_context('USER_TRANSACTION','X'); end",
    "create function w2(a int) returns int as begin return wr(a); end","create function dy(a int) returns int as declare r int; begin execute statement 'select max(n) from t' into r; return r; end",
    "create function ry(a int) returns int as begin return (select count(distinct rand()) from t); end","create function cu(a int) returns int as declare c cursor for (select n from t where id<=:a order by id desc); declare r int; begin open c; fetch c into r; close c; return r; end",
    "create function bad(a int) returns int as begin return 10/(select n-20 from t where id=:a); end","create function tx(a varchar(10)) returns int as begin return (select count(*) from t where cast(id as varchar(10))=:a); end",
    "create table bl(id int, b blob sub_type text)","create function bf(a int) returns blob sub_type text as begin return (select b from bl where id=:a); end",
    "create trigger lb before insert on l as begin new.m=coalesce(new.m,0)+(select count(*) from l); end",
    "create procedure pw(a int) returns(o int) as begin insert into l values(:a,1); o=a; suspend; end","create function vp(a int) returns int as begin return (select sum(o) from pw(:a)); end","create exception ee 'x'","create function xc(a int) returns int as begin if ((select count(*) from t where id=:a)=0) then exception ee; return a; end"]:
        r=ex(s); con.commit()
        if r[:3]=="ERR": print("SETUP",r,s)
    def fill():
        for q in ("delete from t","delete from u","delete from l","delete from bl"): c.execute(q)
        for k in range(1,6): c.execute("insert into t values(?,?,?)",(k,k%2,k*10)); c.execute("insert into bl values(?,?)",(k,"b%d"%k))
        for k in range(1,5): c.execute("insert into u values(?,?,?)",(k*2-1,k%3+1,k*10))
        con.commit()
    fill()
    Q=["select mx(5) from t rows 2","update t set n=n+100 where id=5","select mx(5) from t rows 2","execute block returns(a int,b int) as begin a=mx(5); update t set n=n+1 where id=5; b=mx(5); suspend; a=mx(5); delete from t where id=5; b=mx(5); suspend; end",
    "execute block returns(a int,b int) as declare i int; begin for select id from t order by id into i do begin a=mx(9); update t set n=n+7 where id=:i; b=mx(9); suspend; end end",
    "select id,wr(1) from t order by id","select id,m from l order by 1,2","select id,w2(1) from t order by id","select id,m from l order by 1,2","select id,m from l order by 1,2",
    "select id,dy(1) from t order by id","select t.id,dy(1) from t join u on u.id=t.id order by 1","select count(*) from t where ry(1)>0","select id,cu(id) from t order by id","select t.id,cu(t.id) from t join u on u.id=t.id order by 1","select sum(cu(id)) from t","select id,m from l order by 1,2",
    "select id,bad(id) from t order by id desc","select t.id,bad(t.id) from t join u on u.id=t.id order by 1 desc","select id from t where id<>2 and bad(id)>0 order by id","select t.id from t join u on u.id=t.id where t.id=1 or bad(t.id)<0","select t.id from t left join u on u.id=t.id where t.id<>2 and bad(t.id) is not null order by 1","select id,(select bad(t.id) from u where u.id=t.id) from t where id<>2 order by id",
    "select id,tx(id) from t order by id","select id,tx(id||' '),tx(' '||id) from t order by id","select cast(bf(id) as varchar(10)) from t order by id","select t.id,cast(bf(t.id) as varchar(10)) from t join u on u.id=t.id order by 1","select id,xc(id) from t order by id","select t.id,xc(u.id) from t left join u on u.id=t.id order by 1","select u.id,xc(u.id+1) from u join t on t.id=u.id order by 1",
    "update u set n=mx(5)","select * from u order by id","update t set k=su(2) ,n=su(id)","select * from t order by id","insert into u select id+20,k,su(1) from t","select * from u order by id","insert into l select id,su(1) from t","select * from l order by 1,2","insert into l select id,lk() from t","select * from l order by 1,2","delete from u where mx(id)>10","select * from u",
    "merge into t using u on t.id=u.id when matched then update set n=su(1)+t.id when not matched then insert(id,n) values(u.id,mx(3))","select * from t order by id",
    "select sum(mx(id)) over(order by id) from t","select id,mx(id) m, rank() over(partition by k order by mx(id)) from t order by id","select k,sum(mx(id)) from t group by k having max(mx(id))>10 order by 1","select mx(id) from t union all select su(id) from u order by 1","select t.id from t join u on mx(t.id)=su(u.k)+0 order by 1","select t.id,x.m from t left join lateral (select max(u.n)+mx(t.id) m from u where u.id<=t.id) x on true order by 1","select id from t where mx(id) in (select mx(u.id) from u) order by id","select id from t where mx(id)=(select max(mx(u.id)) from u) order by id","select first 2 t.id,mx(t.id) from t join u on u.id>=t.id order by 2 desc,1","select distinct mx(t.id) from t join u on u.id=t.id order by 1","select case when ex(id) then 1 else 0 end from t order by id","select iif(ex(id),1,0) from t order by id","select iif(mx(id)>20,1,0) from t order by id","select t.id,iif(ex(t.id),1,0) from t join u on u.id=t.id order by 1","select count(*) from t where not ex(id)","select ex(id) or mx(id)>20 from t order by id","select coalesce(nullif(mx(id),20),-1) from t order by id"]
    for i,q in enumerate(Q): print("K", i,ex(q),"|",q,flush=True)
    con.rollback(); fill()
    # another connection commits between two statements, and between two fetches
    c2=connect(f,user="SYSDBA",password="masterkey",charset="utf8"); d=c2.cursor()
    for iso in (Isolation.READ_COMMITTED_RECORD_VERSION,Isolation.SNAPSHOT):
        con.begin(tpb(iso,lock_timeout=0)); print("K", iso.name,ex("select mx(5) from t rows 1"),ex("select t.id,mx(5) from t join u on u.id=t.id"))
        d.execute("update t set n=n+1000 where id=5"); c2.commit()
        print("K", ex("select mx(5) from t rows 1"),ex("select t.id,mx(5) from t join u on u.id=t.id"),ex("update u set n=mx(5)"),ex("select n from u")); con.rollback()
    c.execute("select t.id,mx(?) from t join u on u.id=t.id order by 1",(5,)); print("K", c.fetchall()); c.execute("select mx(?) from t",(2,)); print("K", c.fetchall())
    p=c.prepare("select t.id,mx(t.id) from t join u on u.id=t.id where t.id>? order by 1")
    for a in (0,2,0): c.execute(p,(a,)); print("K", c.fetchall()); d.execute("update t set n=n+1 "); c2.commit(); con.commit()
    HELD.append(locals())


def counted(tag="n"):
    """the records a statement says it selected and wrote"""
    f, con, c, ex = fresh(tag)
    for k in range(1,6): c.execute("insert into t values(?,?,?)",(k,0 if k%2 else 1,k*10)); c.execute("insert into u values(?,?,?)",(k,1,k))
    con.commit()
    def info(): return sorted((k.name[:3],v) for k,v in c._stmt.info.get_info(StmtInfoCode.RECORDS).items())
    def go(s,p=(),n=None):
        try:
            c.execute(s,p); r=[]
            if c.description: r=c.fetchall() if n is None else c.fetchmany(n)
            a=info()
            print("N", len(r),a,s,p,n)
        except Exception as e: print("N", "ERR",str(e)[:80].replace("\n"," "),s)
    for s in ("select id from t","select id from t where id<4","select count(*) from t","select mx(id) from t","select id from t where mx(id)>20","select t.id from t join u on t.id=u.id","select k,count(*) from t group by k","select id from t order by n desc","select distinct k from t","select id from t union all select id from u","select id from t union select id from u","select id from v","select o from ps(3)","select first 2 id from t","select id,(select max(n) from u) from t","select id from t where 1=0","select id from t where exists(select 1 from u where u.id=t.id and u.id<3)","select 1 from rdb$database","select * from (select id from t) d","select sum(n) over() from t","select id from t where id=2","select id from t where id in (select id from u where id<3)","select n from t where id=? ","select id from t for update","select id from t with lock","execute block returns(a int) as begin for select id from t into a do suspend; end","execute procedure ps(1)","update t set n=1 returning id","update t set n=(select max(n) from u)","insert into l select id,n from t","delete from t where id in (select id from u where id<3)")+("execute block returns(a int) as declare b int; begin for select id from t into b do for select id from u where id<=:b into a do suspend; end","execute block returns(a int) as begin select count(*) from t into a; suspend; select first 1 id from t into a; suspend; end","execute block as declare a int; begin for select id from t into a do begin update u set n=1 where id=:a; end end","execute block returns(a int) as begin a=1; suspend; end","execute block returns(a int) as begin for select o from ps(3) into a do suspend; end","select id from t where mx(id)>0 and su(id)>0","execute block returns(a int) as begin a=mx(3); suspend; end","update t set n=1 where id=2 returning id","insert into t values(9,9,9) returning id","insert into t(id) select id+30 from t returning id","delete from t where id>3 returning id","delete from t","update or insert into t(id,n) values(1,1)","update or insert into t(id,n) values(1,1) returning id","merge into t using u on t.id=u.id when matched then update set n=1","merge into t using u on t.id=u.id when matched then update set n=1 returning t.id","merge into t using u on t.id=u.id+3 when matched then update set n=1 when not matched then insert(id) values(u.id+3)","select first 1 id from t","select id from t rows 2 to 3","select max(n) from t group by k having count(*)>9","with recursive r as (select 1 i from rdb$database union all select i+1 from r where i<5) select * from r","select gen_id(g,1) from t","select 1/(id-3) from t","select id from t fetch first 3 rows only","select list(id) from t","insert into l values(1,1)","insert into l values(1,(select max(n) from t))","update t set n=1 where 1=0","select coalesce((select id from t where id=2),0) from u"):
        p=(2,) if "?" in s else ()
        go(s,p); con.rollback()
    # not fetched, and part of many
    c.execute("select id from t"); print("N", "nofetch",info())
    for q in range(2500): c.execute("insert into l values(?,?)",(q,q))
    con.commit()
    for q in ("select id from l","select id from l order by id desc","select l.id from l join t on t.id=l.id or 1=1","select id from l union all select id from l"):
        c.execute(q); c.fetchall(); print("N", "all",info(),q)
    d=con.cursor(); s1=d.prepare("select id from t where id>?"); 
    d.execute(s1,(1,)); d.fetchall(); print("N", d.affected_rows); d.execute(s1,(3,)); print("N", d.affected_rows); d.fetchall(); print("N", d.affected_rows)
    e=con.cursor(); e.execute("select id from u"); e.fetchall(); print("N", e.affected_rows,d.affected_rows)
    e.open("select id from t") ; e.fetch_last(); print("N", "scroll",e.affected_rows); e.fetch_first(); print("N", e.affected_rows); e.fetchall(); print("N", e.affected_rows); e.fetch_first(); e.fetchall(); print("N", e.affected_rows)
    HELD.append(locals())


writes(False)
writes(True)
many()
queries()
conditions()
kept()
counted()
sys.stdout.flush()
os._exit(0)
