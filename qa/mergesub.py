# The statements of serve-real-mergesub.sh, run against one server.
# usage: mergesub.py <port> <scratch .fdb>; one line per answer:
#   B  the BLR of a stored MERGE whose branches hold subqueries
#   V  which rows such a subquery sees: the tables as the MERGE found them
#   P  a `?` in a subquery of a MERGE, and in one over a join, a UNION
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
for s in ("create table t(id int primary key,n int,k int)","create table s(id int primary key,n int)","create table u(id int primary key,n int)"): c.execute(s)
con.commit()
M="merge into t using s on t.id=s.id "
E="exists(select 1 from u where u.id=s.id and u.n<3)"
F="exists(select 1 from u where u.id=t.id)"
G="s.n in (select u.n from u where u.id=t.id)"
H="(select max(u.n) from u)>3"
V="(select u.n from u where u.id=s.id)"
W="(select max(u.n) from u where u.id>t.id)"
OE="exists(select 1 from u where u.id=t.id and u.n<3)"
GS="merge into t using (select n,max(id) id from s group by n) s on t.id=s.id "
DS="merge into t using (select id+1 id,n from s) s on t.id=s.id "
JS="merge into t using (select s.id,u.n from s join u on u.id=s.id) s on t.id=s.id "
Q=[]
for X in (E,F,G,H,"not "+E,E+" and "+F,E+" or "+F+" or "+H,"s.n>1 and "+E,"s.n>all(select n from u)","s.n between "+V+" and 5",V+"=t.n",E+" and t.n=(select count(*) from u)","coalesce("+V+",0)=1"):
  for m in (M,GS,DS,JS):
    Q.append(m+f"when matched and {X} then update set k=1")
    Q.append(m+f"when matched and {X} then delete when matched then update set k=2")
  Q.append(M+f"when matched and {X} then update set k=1,n=2 when matched and t.n=1 then delete")
  Q.append(M+f"when matched and t.n=1 then delete when matched and {X} then update set k=1,n=2 when not matched then insert(id) values(s.id)")
for v in (V,W,V+"+"+W,"coalesce("+V+","+W+")","(select first 1 u.n from u order by u.id)","case when "+F+" then 1 else 2 end","iif("+E+","+V+",0)"):
  for m in (M,GS,DS):
    Q.append(m+f"when matched then update set k={v}")
    Q.append(m+f"when matched and {E} then update set k={v},n={V} when matched and {F} then update set k={v}")
IV="(select u.n from u where u.id=s.id)"
for m in (M,GS,DS,JS):
  Q+=[m+f"when not matched and {E} then insert(id) values(s.id)",
  m+f"when not matched and {E} then insert(id,k) values(s.id,{IV}) when not matched and {H} then insert(id,k,n) values({IV},1,(select max(n) from u))",
  m+f"when not matched then insert values(s.id,{IV},{IV}+{IV})",
  m+f"when not matched and {E} then insert(id,k) values(s.id,{IV}) when matched and {F} then update set k={V}",
  m+f"when not matched and {E} then insert(id,k) values(s.id,{IV}) when matched and {F} then update set k={V} when matched then delete",
  m+f"when not matched by source and {OE} then delete",
  m+f"when not matched by source and {OE} then update set k={W} when not matched by source and {H} then delete",
  m+f"when not matched by source and {OE} then update set k={W} when matched and {E} then update set k=3 when not matched and {E} then insert(id,k) values(s.id,{IV})",
  m+f"when not matched by source then update set k={W} when matched and {E} then delete when not matched then insert(id) values(s.id)"]
Q+=["merge into t using s on t.id=s.id and exists(select 1 from u where u.id=s.id) when matched then update set k=1",
"merge into t using s on t.id=s.id and "+F+" when matched and "+E+" then update set k=1 when not matched and "+E+" then insert(id) values(s.id)",
"merge into t using s on t.id=(select u.id from u where u.id=s.id) when matched then delete",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from t where t.id=b.id) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from s where s.id=a.id and s.n=b.n) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where u.id=a.id and exists(select 1 from s where s.id=u.id and s.n=b.n)) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from u join s on s.id=u.id where u.id=a.id) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where id=a.id) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where u.id=k) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and b.n in (select n from u union select n from s) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and (a.n between b.n and 7) and coalesce(a.n,b.n) in (1,2) then update set k=1",
"merge into t a using s b on a.id=b.id when matched and case a.n+b.n when 1 then 2 when 3 then 4 end=2 then update set k=1",
"merge into t a using s b on a.id=b.id when matched and coalesce(a.n+b.n,nullif(a.n+1,2))=2 then update set k=coalesce(a.n+b.n,1)",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where u.id=a.id) then update set k=1 returning new.k,(select max(n) from u) into :x",
"merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where u.id=a.id) then update set k=1 returning new.k,b.n into :x,:x",
"begin merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where u.id=a.id) then delete; end delete from s where exists(select 1 from u where u.id=s.id)",
"for select id from u into :x do merge into t a using s b on a.id=b.id when matched and exists(select 1 from u where u.id=a.id and u.n=:x) then delete"]
for i,q in enumerate(Q):
    try: c.execute(f"create procedure p{i} as declare x int; begin {q}; end"); con.commit()
    except Exception as e: print("B",i,why(e)); con.rollback(); continue
    c.execute(f"select rdb$procedure_blr from rdb$procedures where rdb$procedure_name='P{i}'"); r=c.fetchone()[0]
    r=r if isinstance(r,bytes) else r.read(); print("B",i,r.hex())
con.drop_database()

con, c = fresh()
for s in ("create table t(id int,n int,k int)","create table s(id int,n int)","create table l(id int generated by default as identity,a int)","create table p(id int primary key,n int,k int)","create sequence g"): c.execute(s)
con.commit()
c.execute("create trigger tb for p after update as begin insert into l(a) values(new.id); end"); con.commit()
c.execute("create function cnt returns int as begin return (select count(*) from t where k is not null); end"); con.commit()
for i in range(1,7): c.execute("insert into t(id,n) values(?,?)",(i,i)); c.execute("insert into p(id,n) values(?,?)",(i,i))
for i in range(2,10): c.execute("insert into s values(?,?)",(i,i*10))
con.commit()
M="merge into t using s on t.id=s.id "; P="merge into p t using s on t.id=s.id "
Q=[M+"when matched then update set k=(select count(*) from t where k is not null)",
M+"when matched then update set k=(select sum(x.n) from t x),n=100",
M+"when matched and (select count(*) from t x where x.k is not null)<2 then update set k=1",
M+"when matched and exists(select 1 from t x where x.id=t.id-1 and x.k is null) then update set k=1",
M+"when matched and (select count(*) from t)>4 then delete",
M+"when matched and (select count(*) from t)>4 then delete when matched then update set k=9",
M+"when not matched then insert(id,k) values(s.id,(select count(*) from t))",
M+"when not matched and (select count(*) from t)<8 then insert(id,k) values(s.id,1)",
M+"when not matched and not exists(select 1 from t x where x.id=s.id-1 and x.k=5) then insert(id,k) values(s.id,5)",
M+"when matched then delete when not matched then insert(id,k) values(s.id,(select count(*) from t))",
M+"when matched then update set k=cnt()",
M+"when matched and cnt()<2 then update set k=1",
M+"when not matched by source then update set k=(select count(*) from t) when matched and (select max(k) from t) is null then update set k=77",
P+"when matched then update set k=(select count(*) from l)",
P+"when matched and (select count(*) from l)<2 then update set k=1",
P+"when matched and exists(select 1 from l where a=t.id-1) then update set k=2 when matched then update set k=1",
P+"when matched then update set k=(select count(*) from p where k is not null),n=(select max(n) from p)+1",
P+"when matched then update set n=gen_id(g,1),k=(select count(*) from p x where x.n>=t.n)",
P+"when matched then update set k=1/(select count(*)-count(k) from p)",
P+"when matched then update set k=10/(t.id-(select max(4) from p))",
P+"when not matched then insert(id,k) values((select max(id)+1 from p),1)",
M+"when not matched then insert(id,k) values((select max(id)+1 from t),1)",
"merge into t using (select id,n from t) s on t.id=s.id when matched and (select max(k) from t) is null then update set k=(select min(n) from t)+s.n, n=0"]
def show():
    o=[]
    for t in ("t","p"):
        c.execute(f"select id,n,k from {t} order by id,k"); o.append(str(c.fetchall()).replace("None","-"))
    c.execute("select count(*),sum(a) from l"); o.append(str(c.fetchone())); return " ".join(o)
for i,q in enumerate(Q):
  for w in ("dml","blk","pre","proc","loop"):
    try:
        if w=="dml": c.execute(q)
        elif w=="blk": c.execute(f"execute block as begin {q}; end")
        elif w=="pre": c.execute(f"execute block as begin update t set k=3 where id=5; insert into t(id,n,k) values(20,1,2); update p set k=3 where id=5; {q}; end")
        elif w=="proc":
            c.execute(f"create or alter procedure x as begin {q}; end"); con.commit(); c.execute("execute procedure x")
        else: c.execute(f"execute block as declare i int=0; begin while (i<2) do begin {q}; i=i+1; end end")
        a="ok"
    except Exception as e: a=why(e)
    try: r=show()
    except Exception as e: r=why(e)
    con.rollback(); print("V",i,w,a,r)
con.drop_database()

con, c = fresh()
for s in ("create table t(id int primary key,n int,k int)","create table s(id int primary key,n int)","create table u(id int primary key,n int)"): c.execute(s)
con.commit()
for t in "tsu":
    c.execute(f"execute block as declare i int=1; begin while (i<=30) do begin insert into {t}(id,n) values(:i,mod(:i,7)); i=i+1; end end")
con.commit()
M = "merge into t using s on t.id=s.id "
E = "exists(select 1 from u where u.id=s.id and u.n<?)"
MERGES = [(M + "when matched and " + E + " then update set k=1", 1),
          (M + "when matched and s.n>? and exists(select 1 from u where u.id=s.id and u.n<?+1) then update set k=?", 3),
          (M + "when matched then update set k=(select u.n from u where u.id=t.id and u.n<?)", 1),
          (M + "when matched then update set k=(select max(u.n) from u where u.n<?),n=?", 2),
          (M + "when matched and (select u.n from u where u.id=s.id and u.n>?)>? then delete", 2),
          (M + "when matched and s.n in (select u.n from u where u.id=t.id and u.n<?) then update set k=3", 1),
          ("merge into t using (select id+15 id,n from s where n>?) s on t.id=s.id when not matched and exists(select 1 from u where u.id=s.id-15 and u.n<?) "
           "then insert(id,n,k) values(s.id,?,(select max(n) from u where n<?))", 4),
          (M + "when not matched by source and exists(select 1 from u where u.id=t.id and u.n<?) then delete", 1),
          ("merge into t using s on t.id=s.id and " + E + " when matched then update set k=? when not matched then insert(id) values(s.id+?)", 3)]
ARGS = [(3, 2, 5, 4), (2, 1, 6, 3), ("3", "2", "5", "4"), (None, 1, 2, 3), (1, None, 2, 3), (2.5, 1.5, 2.5, 3.5), ("x", 1, 2, 3)]
for i, (q, n) in enumerate(MERGES):
    for a in ARGS:
        if i == 7 and a[0] == "x":
            continue  # no row asks: the engine never converts it
        try:
            c.execute(q, a[:n])
            c.execute("select count(*),count(k),sum(n),sum(k),sum(id) from t")
            r = str(c.fetchone())
        except Exception as e:
            r = why(e)
        con.rollback()
        print("P", "merge", i, a[:n], r)
E="exists(select 1 from u where u.id=s.id and u.n<?)"
J="from s s join t t on s.id=t.id where "
QUERIES = [("select s.id "+J+E,(3,)),("select s.id "+J+"s.id>? and "+E+" and t.id<?",(4,3,20)),("select s.id "+J+E+" and s.id>?",(3,4)),
("select s.id "+J+E+" and exists(select 1 from u where u.id=t.id and u.n>?)",(5,1)),("select s.id "+J+"s.id>? and "+E+" and t.id<? and exists(select 1 from u where u.id=t.id and u.n>?) and t.id<>?",(2,5,28,1,9)),
("select cast(? as int),s.id "+J+E+" and s.id>?",(77,3,4)),("select s.id from s s join t t on s.id=t.id and t.id<? where "+E+" and s.id>?",(22,3,4)),
("select s.id from s s join (select id from t where id>?) t on s.id=t.id where "+E+" and s.id<?",(6,3,20)),
("select count(*) "+J+E,(3,)),("select s.id "+J+"(select u.n from u where u.id=t.id and u.n<?)>?",(4,1)),("select s.id "+J+"s.n in (select u.n from u where u.id=t.id and u.n<?) and s.id>?",(4,3)),
("select s.id "+J+E,("3",)),("select s.id "+J+E,(None,)),("select s.id "+J+E,("x",)),("select s.id "+J+"s.id>? and "+E,("4","3")),
("select s.n,count(*) "+J+E+" and s.id>? group by s.n having count(*)>? order by 1",(3,2,0)),
("select (select max(n) from u where id<?),s.id "+J+E,(9,3)),("select s.id from s s left join t t on s.id=t.id where t.id is null or "+E,(3,)),
("select s.id "+J+"? > 3 and "+E,(4,3)),("select s.id "+J+"exists(select 1 from u where u.id=s.id and u.n<? and exists(select 1 from t x where x.id=u.id and x.id>?)) and s.id<?",(4,3,20)),
("select first ? s.id "+J+E+" order by 1",(2,3)),("select s.id "+J+E+" order by s.id rows ?",(3,2)),
("select s.id "+J+E+" union all select s.id from s where id<?",(3,3))]
QUERIES += [(s.replace("s s join","s join").replace("select s.id from","select s.id  from"),a) for s,a in QUERIES[:2]]
QUERIES += [("select id from s where exists(select 1 from u where u.id=s.id and u.n<?) union all select id from s where id<?",(3,3)),
("select id from s where id<? union all select id from s where exists(select 1 from u where u.id=s.id and u.n<?)",(3,3)),
("select 1 from s s, t t where not exists(select 1 from u where u.id=s.id and u.n<?)",(3,)),
("select id from s where id<? union all select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?)",(3,3)),
("select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) union all select id from s where id=2",(3,)),
("select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) union all select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?)",(3,2)),
("with c as (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?)) select id from c where id>?",(3,9)),
("select id from (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?)) where id>?",(3,9)),
("select id from s where id in (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?)) and id>?",(3,9))]
QUERIES += [("select 1 from (select id+15 id,n from s) s, t t where not exists(select 1 from u where u.id=s.id-15 and u.n<?)",(3,)),
("select 1 from (select id+15 id,n from s) s, t t where not exists(select 1 from u where u.id=s.id-15 and u.n<3)",()),
("select 1 from (select id+15 id,n from s) s, t t where not exists(select 1 from u where u.id=s.id and u.n<?)",(3,)),
("select 1 from (select id+15 id,n from s) s where not exists(select 1 from u where u.id=s.id-15 and u.n<?)",(3,)),
("select 1 from (select id,n from s) s, t t where not exists(select 1 from u where u.id=s.id-15 and u.n<?)",(3,)),
("select id from s where id<? union all select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<3)",(3,)),
("select id from s where id<? union all select s.id from s s join t t on s.id=t.id where s.id>? and exists(select 1 from u where u.id=s.id and u.n<?) and t.id<?",(3,8,3,20)),
("select 1 from (select id,n from s) d where not exists(select 1 from u where u.id=d.id and u.n<3)",()),
("select 1 from (select id,n from s) d where not exists(select 1 from u where u.id=d.id-1 and u.n<3)",()),
("select 1 from (select id,n from s) d join t t on t.id=d.id where not exists(select 1 from u where u.id=d.id and u.n<3)",()),
("select 1 from (select id,n from s) s join t t on t.id=s.id where not exists(select 1 from u where u.id=s.id and u.n<3)",()),
("select 1 from (select id,n from s) d, t t where not exists(select 1 from u where u.id=d.id and u.n<3)",()),
("select cast(? as int),id from (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<3) and s.id>?)",(1,5)),
("select cast(? as int),id from (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) and s.id>?)",(1,2,5)),
("select x.id,y.id from (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) and s.id>?) x join (select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) and s.id>?) y on x.id=y.id where x.id<?",(4,5,2,3,20)),
("select d.id from (select id,n from s) as d(id,nn) join t t on t.id=d.id where exists(select 1 from u where u.id=d.id and u.n<d.nn)",()),
("select d.id from (select id,n from s) \"d\" join t t on t.id=\"d\".id where exists(select 1 from u where u.id=\"d\".id and u.n<3)",()),
("select id from (select s.id from s) , t t where exists(select 1 from u where u.id=s.id and u.n<3)",()),
("select count(*) from (select s.id i from s) , t t where exists(select 1 from u where u.id=i and u.n<3)",()),
]
# (a branch or a derived table with a qualified name is planned again: the
# parameters before it stay)
QUERIES += [("select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) union all select s.id from s where id<?",(3,3)),
("select s.id from s s join t t on s.id=t.id where exists(select 1 from u where u.id=s.id and u.n<?) union all select id from s where id<?",(3,3)),
("select s.id from s s join t t on s.id=t.id where s.n<? union all select s.id from s where id<?",(3,3)),
("select id from s where n<? union all select s.id from s where id<?",(3,3)),
("select id from s where n<? union all select s.id from s where s.id<?",(3,3)),
("select id from s where n<? union all select (select max(n) from u where id<?) from s where id<?",(2,9,3)),
("select id from s where n<? union all select (select max(n) from u) from s where id<?",(2,3)),
("select id from s where n<? union all select id from (select s.id from s where s.id<?) where id>?",(2,9,3)),
("select id from s where n<? union all select a.id from s a where a.id<? order by 1",(2,9)),
("select id from s where n<? union all select * from (with c as (select id from s where id<?) select id from c)",(2,9)),
("select id from s where n<? union all select row_number() over(order by id) from s where id<?",(2,9)),
("select cast(? as int),id from s where n<? union all select n,s.id from s where s.id<?",(7,2,9)),
("select cast(? as int),id from s where n<? union all select cast(? as int),s.id from s where s.id<?",(7,2,8,9)),
("select cast(? as int),id from (select s.id from s where s.id>?) where id<?",(7,2,9)),
("select cast(? as int),id from (select s.id from s where s.id>? order by s.id) where id<?",(7,2,9)),
("select cast(? as int),id from (select (select max(n) from u) id from s where id>?) where id<?",(7,2,9)),
("select cast(? as int),x.id from s x join (select s.id from s where s.id>?) y on x.id=y.id where y.id<?",(7,2,9)),
("select id from s where n<? union all select distinct s.n from s where s.id<?",(2,9)),
("select id from s where n<? union all select first 2 s.n from s where s.id<? order by 1",(2,9)),
("select id from s where n<? union all select s.n from s where s.id<? group by s.n having count(*)>?",(2,29,1)),
("select id from s where id in (select n from s where n<? union all select s.id from s where s.id>?) and id<>?",(2,28,1)),
("with c as (select id from s where n<? union all select s.id from s where s.id<?) select id from c where id>?",(2,9,3))]
for q, a in QUERIES:
    for again in range(2):
        try:
            c.execute(q, a)
            r = c.fetchall()
            r = str(r) if len(r) < 40 else str((len(r), r[:9]))
        except Exception as e:
            r = why(e)
        print("P", "query", r, q, a)
con.drop_database()
