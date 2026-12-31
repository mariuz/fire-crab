# The statements of serve-real-callseen.sh, run against one server.
# usage: callseen.py <port> <scratch .fdb>; one line per answer:
#   F  stored functions that read tables, called from writes and bodies
#   W  in the subqueries of a condition or a SET (callseen.sql): asked once, or at each row
#   D  DETERMINISTIC ones: which calls keep their first answer
# What this server does not serve is "refused".
import sys
from firebird.driver import create_database
port, path = sys.argv[1], sys.argv[2]


def fresh():
    con = create_database(f"127.0.0.1/{port}:{path}", user="SYSDBA", password="masterkey", overwrite=True)
    return con, con.cursor()


def why(x):
    t = " ".join(str(x).split())
    return "refused" if t.startswith("Dynamic SQL Error") or t.endswith("unconverted") else "ERR " + t[:110]


con, c = fresh()
for s in ("create table t(id int,n int,k int)","create table s(id int,n int)"): c.execute(s)
con.commit()
c.execute("create function cnt returns int as begin return (select count(*) from t where k is not null); end")
c.execute("create function cnd(x int) returns int deterministic as begin return (select count(*) from t where k is not null)+x; end")
c.execute("create function tot returns int as declare r int; begin select count(*) from t into r; return r; end")
c.execute("create procedure q(x int) returns(r int) as begin select count(*) from t where k is not null into r; suspend; end")
c.execute("create function dbl(x int) returns int deterministic as begin return x*2; end")
c.execute("create function lst returns varchar(100) as declare r varchar(100)=''; declare i int; begin for select id from t order by id into :i do r=r||i||','; return r; end")
c.execute("create function las returns int as begin return (select first 1 id from t); end")
c.execute("create function rec(x int) returns int as declare r int; begin if (x<=0) then return (select count(*) from t where k is not null); r=rec(x-1); return r; end")
c.execute("create function dvz(x int) returns int as begin return 1/x; end")
c.execute("create table lg(s varchar(100))")
con.commit()
c.execute("create trigger tbi for s before insert as begin new.n=cnt()*100+coalesce(new.n,0); end")
con.commit()
for i in range(1,6): c.execute("insert into t(id,n) values(?,?)",(i,i)); c.execute("insert into s values(?,?)",(i+3,i))
con.commit()
Q=["update t set k=cnt()","update t set k=cnt()+1 where id>1","update t set k=1 where cnt()<2","delete from t where tot()>2","insert into t(id,k) select id+10,cnt() from s","insert into t(id,k) select id+10,tot() from s","insert into t(id,k) values(50,cnt())",
"update t set k=cnd(id)","update t set k=cnd(0)","update or insert into t(id,k) values(1,cnt()) matching(id)","update t set k=(select r from q(1))","update t set k=(select r from q(t.id))",
"merge into t using s on t.id=s.id when matched then update set k=cnt() when not matched then insert(id,k) values(s.id,cnt())",
"merge into t using s on t.id=s.id when matched and cnt()<1 then update set k=cnt() when not matched and tot()<7 then insert(id,k) values(s.id,tot())",
"execute block as declare i int=1; begin while (i<5) do begin update t set k=cnt() where id=:i; i=i+1; end end",
"execute block as declare i int=1; begin while (i<5) do begin insert into t(id,k) values(:i+20,cnt()); i=i+1; end end",
"execute block as declare i int; begin for select id from t into :i do update t set k=cnt() where id=:i; end",
"execute block as declare i int; begin update t set k=1 where id=1; i=cnt(); insert into t(id,k) values(99,:i); end",
"execute block as declare i int=1; begin while (i<5) do begin insert into t(id,k) values(:i+20,dbl(:i)); i=i+1; end end",
"execute block as declare i int=1; declare r int; begin while (i<5) do begin r=dbl(i); insert into t(id,k) values(:i+20,:r); i=i+1; end end",
"execute block as declare i int=1; declare r int; begin while (i<5) do begin r=cnd(0); insert into t(id,k) values(:i+20,:r); i=i+1; end end",
"execute block as declare i int=1; begin while (i<5) do begin update t set k=cnd(0) where id=:i; i=i+1; end end",
"execute block as declare i int=1; begin while (i<5) do begin update t set k=cnt()+cnd(0) where cnd(0)<3 and id=:i; i=i+1; end end",
"execute block as declare i int=1; begin while (i<5) do begin insert into t(id,k) values(:i+20,char_length(lst())); i=i+1; end end",
"execute block as declare i int=1; begin while (i<5) do begin insert into t(id,k) values(:i+20,las()); i=i+1; end end",
"execute block as declare i int=1; begin while (i<5) do begin update t set k=rec(3) where id=:i; i=i+1; end end",
"merge into t using s on t.id=s.id when matched then update set k=rec(2) when not matched then insert(id,k) values(s.id,rec(1))",
"merge into t using s on t.id=s.id when matched then update set k=(select cnt() from rdb$database) when not matched then insert(id,k) values(s.id,(select max(cnt()) from s))",
"merge into t using s on t.id=s.id when matched then update set k=(select count(*) from t where k is not null)+cnt()*10 when not matched then insert(id,k) values(s.id,(select count(*) from t)+tot()*10)",
"merge into t using s on t.id=s.id when matched then update set k=cnd(0) when not matched then insert(id,k) values(s.id,cnd(1))",
"merge into t using s on t.id=s.id when matched then update set k=dvz(t.id-5)",
"insert into s(id,n) select id,n from t",
"execute block as begin update t set k=1 where id<4; insert into s(id) values(77); insert into t(id,k) select id,n from s where id=77; end",
"execute block as declare x int; begin update t set k=1 where id<4; insert into lg values(lst()); select sum(cnt()) from s into :x; insert into t(id,k) values(70,:x); end",
"execute block as declare x int; begin update t set k=1 where id<4; for select id from s where cnt()=3 into :x do insert into t(id,k) values(:x+100,cnt()); end"]
for i,q in enumerate(Q):
    for w in ("one","after","proc"):
        try:
            if w=="after": c.execute("update t set k=5 where id=3")
            if w=='proc':
                c.execute("create or alter procedure pp as "+(q[17:] if q.startswith("execute block") else "begin "+q+"; end")); con.commit(); c.execute("execute procedure pp")
            else: c.execute(q)
            a="ok"
        except Exception as e: a=why(e)
        
        try:
            c.execute("select id,k from t order by id,k"); print("F",i,w,a,str(c.fetchall()).replace("None","-"))
        except Exception as e: print("F",i,w,a,"FETCH",why(e))
        con.rollback()
con.drop_database()

con, c = fresh()
for s in ("create table t(id int,n int,k int)","create table s(id int,k int)","create table si(id int primary key,k int)"): c.execute(s)
con.commit()
for i in range(1,5): c.execute("insert into t(id,n) values(?,?)",(i,i)); c.execute("insert into si values(?,?)",(i,i))
for i,k in ((1,1),(2,2),(3,2)): c.execute("insert into s values(?,?)",(i,k))
con.commit()
c.execute("create function cnt returns int as begin return (select count(*) from t where k is not null); end")
c.execute("create function cnf(x int) returns int as begin return (select count(*) from t where k is not null); end")
c.execute("create procedure q(x int) returns(r int) as begin select count(*) from t where k is not null into r; suspend; end")
con.commit()
for i,q in enumerate(open(__file__[:-2]+"sql").read().splitlines()):
    try: c.execute(q); a="ok"
    except Exception as e: a=why(e)
    if a=="refused": print("W",i,"refused",q[:60])
    else: c.execute("select id,k from t order by id,k"); print("W",i,a,str(c.fetchall()).replace("None","-"),q[:60])
    con.rollback()
con.drop_database()

con, c = fresh()
for s in ("create table t(id int,n int,k int)","create table o(id int,k int)"): c.execute(s)
con.commit()
c.execute("create function cnt returns int as begin return (select count(*) from t where k is not null); end")
c.execute("create function cnd(x int) returns int deterministic as begin return (select count(*) from t where k is not null)+x; end")
c.execute("create function cn0 returns int deterministic as begin return (select count(*) from t where k is not null); end")
con.commit()
for i in range(1,6): c.execute("insert into t(id,n) values(?,?)",(i,i))
con.commit()
L="execute block as declare i int=1; declare r int; begin while (i<5) do begin %s i=i+1; end end"
Q=[L%s for s in ("update t set k=cnd(0) where id=:i;","update t set k=cnd(0)+0 where id=:i;","update t set k=cnt()*0+cnd(0) where id=:i;","update t set k=cnd(0) where cnd(0)<3 and id=:i;","update t set k=1 where cnd(0)<2 and id=:i;",
"update t set k=cn0() where id=:i;","update t set k=1 where id=:i; r=cnd(0); insert into o values(:i,:r);","update t set k=1 where id=:i; r=cnd(0)+0; insert into o values(:i,:r);","update t set k=1 where id=:i; insert into o values(:i,cnd(0));","update t set k=1 where id=:i; insert into o select :i,cnd(0) from rdb$database;",
"update t set k=1 where id=:i; r=(select cnd(0) from rdb$database); insert into o values(:i,:r);","update t set k=1 where id=:i; if (cnd(0)<3) then insert into o values(:i,1);","update t set k=1 where id=:i; select max(cnd(0)) from t into :r; insert into o values(:i,:r);","update t set k=1 where id=:i; insert into o select :i,count(*) from t where cnd(0)>=n;","update t set k=1 where id=:i; r=cn0(); insert into o values(:i,:r);","update t set k=1 where id=:i; r=cn0()+cnd(0); insert into o values(:i,:r);")]
Q+=["update t set k=cnd(0)+0","update t set k=1 where cnd(0)<2","delete from t where cn0()=0 and id<4","merge into t using (select id from t) s on t.id=s.id when matched and cnd(0)<2 then update set k=cnd(0)",
"execute block as declare i int; begin for select id from t where cnd(0)<3 into :i do update t set k=1 where id=:i; end",
"execute block as declare i int; begin for select id from t where cnt()<3 into :i do update t set k=1 where id=:i; end",
"execute block as declare i int; begin for select id from t where cnt()<3 order by id into :i do update t set k=1 where id=:i; end",
"execute block as declare i int; declare j int; begin for select id,cnt() from t into :i,:j do update t set k=:j where id=:i; end",
"execute block as declare i int; declare j int; begin for select id,cnt() from t order by id into :i,:j do update t set k=:j where id=:i; end",
"execute block as declare i int; declare j int; begin for select t.id,cnt() from t join t x on x.id=t.id into :i,:j do update t set k=:j where id=:i; end",
"execute block as declare i int; declare j int; begin for select first 3 t.id,cnt() from t into :i,:j do update t set k=:j where id=:i; end"]
for i,q in enumerate(Q):
    try: c.execute("create or alter procedure pp as "+(q[17:] if q.startswith("execute block") else "begin "+q+"; end")); con.commit(); c.execute("execute procedure pp"); a="ok"
    except Exception as e: a=why(e)
    try:
        c.execute("select id,k from t order by id"); x=str(c.fetchall()).replace("None","-"); c.execute("select id,k from o order by id"); x+=" O "+str(c.fetchall())
    except Exception as e: x="FETCH"
    con.rollback(); print("D",i,a,x)
con.drop_database()
