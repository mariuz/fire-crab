# The statements of serve-real-paramstmt.sh, run against one server.
# usage: paramstmt.py <port> <scratch .fdb>; one line per answer:
#   P  what the statement says its parameters are
#   V  a WHERE over each column type, a statement mixing parameters
#   Q  parameters in subqueries, IN lists and INSERT .. SELECT
#   D  doubles copied from table to table
#   T  a text beside texts in a conditional: its length, the described columns
#   L  long and blank-padded texts into number columns, casts and operators;
#      the same through a view with a trigger
# An error is its SQLSTATE; what this server does not serve is "refused".
import sys
from decimal import Decimal as D
from firebird.driver import create_database
port, path = sys.argv[1], sys.argv[2]


def fresh():
    con = create_database(f"127.0.0.1/{port}:{path}", user="SYSDBA", password="masterkey", overwrite=True)
    return con, con.cursor()


def why(x):
    t = " ".join(str(x).split())
    if t == "Dynamic SQL Error":
        return "refused"
    return "ERR " + str(getattr(x, "sqlstate", None) or t[:60])


# recorded as different (TODO.md): not asked
OPEN = {("n38 < 10 / ?", "1234"), ("? / n38 > 1", "1234"), ("n38 = -? * 2", "1e-4"),
        ("iif(df > ?, 1, 0) = 1", " 3 "), ("iif(df > ?, 1, 0) = 1", "1e40"),
        ("set n = coalesce(?, 0) where id = 1", " 2.5 "), ("set sm = coalesce(?, 0) where id = 1", "1.999999999 "),
        ("i in (?, ? + 1, ?)", "1.1"), ("i in (?, ? + 1, ?)", "1.26")}


def is_open(q, v):
    return any(q.endswith(o) and str(v).startswith(p) for o, p in OPEN)


con, c = fresh()
c.execute("create table t(id int, i int, b bigint, n numeric(9,2), n18 numeric(18,4), n38 numeric(38,6), h int128, d double precision, f float, df decfloat(16), dg decfloat(34))"); con.commit()
for i,v in enumerate(["1","2.5","-1.25","0.9999999999999999","3","1.1","0.1","100","12345678.125","null"]):
    w=v+"e0" if v!="null" else v
    c.execute(f"insert into t values({i+1},{v},{v},{v},{v},{v},{v},{w},{w},{v},{v})")
con.commit()
cols=["i","b","n","n18","n38","d","f","df"]
vals=["1","1.25","0.9999999999999999","0.99999999999999999","0.1","2.5e0"," 3 ","-1.1000000000000000888","123456789012345678901234567890.5","1e400","1e-400","abc","",1,2.5,1.1,D("1.1"),D("0.05"),None]
E="{} > ? * 2|{} = ? * 1|{} = ? + 0|{} < ? + 1|{} <= 1 - ?|{} >= ? / 2|{} < 10 / ?|? + 0.5 > {}|{} * ? = 1|? * {} > 2|{} + ? > 2|{} - ? = 0|? / {} > 1|{} = -? * 2|{} = ? * 1e0|{} * 1e0 < ? + 0.1|{} = (? + 1) * 2|{} = ? * ?|{} = ? - ?|? * 1e0 = 1|? + 0e0 = {}|coalesce(?, {}) = 1|iif({} > ?, 1, 0) = 1|iif({} = ? * 2, 1, 0) = 1|cast(? as double precision) = {}|cast(? as float) = {}|abs(?) = {}|sqrt(?) > {}|{} between ? * 1 and ? + 5|{} in (? * 1, 3)|not {} = ? * 1|{} is distinct from ? + 0|{} * d > ?|? * d > {}|? * f = {}|? * df > {}|? * n38 < {}|{} + n18 = ? * 2|exists (select 1 from t u where u.{} = ? * 1 and u.id = t.id)".split("|")
for col in cols:
    for e in E:
        q=e.format(*[col]*e.count("{}")); sql=f"select id from t where {q} order by id"; im=None
        try:
            st=c.prepare(sql); m=st._in_meta; im=[(m.get_type(j).name,m.get_scale(j),m.get_length(j)) for j in range(m.get_count())]; st.free()
        except Exception as x: im=why(x)
        print("P",col,"|",q,"|",im)
        for v in vals:
            if is_open(q, v): continue
            try: c.execute(sql,(v,)*q.count("?")); r=[x[0] for x in c.fetchall()]
            except Exception as x: r=why(x)
            print("V",col,"|",q,"|",repr(v),r); con.rollback()
con.close()

con, c = fresh()
c.execute("create table t(id int not null primary key, i int, b bigint, n numeric(9,2), n18 numeric(18,4), h numeric(38,3), d double precision, f float, df decfloat(16), s varchar(40))"); con.commit()
for k in range(1,8):
    x=["1","2.5","-1.25","3","1.1","0.1","100"][k-1]
    c.execute(f"insert into t values({k},{x},{x},{x},{x},{x},{x}e0,{x}e0,{x},'{x}')")
con.commit()
SETS=["i = ?","n = ? * 2","n18 = ? + n","d = ? * 1.5","s = ?","i = coalesce(?, 7)","n = iif(i > ?, ?, 0)","df = ? + 1","f = ?","b = -?"]
WH=["i = ?","i = ? + 1","n > ? * 2","? * 2 < d","n18 <= ? / 2","h < ? + 1","df > ? * 1","f = ? * 1","iif(n = ?, 1, 0) = 1","coalesce(?, n) = n","cast(? as int) = i","s = ? || ''","i in (?, 3)","i between ? and ? + 2","-? = i","-n = ?","abs(?) = i","n = ? and d < ? + 1","i = ? or i = ? * 1","not i = ? + 0"]
VALS=["1","2.5"," 1.1 ","1e0","-1.25","0.05","1.1000000000000000888","1.5000000000000000001",1,2.5,1.1,D("1.1"),D("2.55"),None]
def run(sql,k):
    try:
        st=c.prepare(sql); m=st._in_meta; im=[(m.get_type(j).name,m.get_scale(j),m.get_length(j)) for j in range(m.get_count())]; st.free()
    except Exception as x: im=why(x)
    print("P",k,"|",sql,"|",im)
    n=sql.count("?")
    for a,v in enumerate(VALS):
        p=[VALS[(a+3*j)%len(VALS)] for j in range(n)]
        try:
            c.execute(sql,p)
            if sql[:6]=="select": r=c.fetchall()
            else: c.execute("select id,i,b,n,n18,h,d,f,df,s from t order by id"); r=[tuple(map(str,z)) for z in c.fetchall()]
        except Exception as x: r=why(x)
        con.rollback(); print("V",k,"|",sql,"|",p,"|",r)
for s in SETS:
    for w in WH: run(f"update t set {s} where {w}","U")
for w in WH:
    run(f"delete from t where {w}","D"); run(f"select id, cast(? as numeric(9,2)) + 1 from t where {w} order by id","S")
    run(f"select first 3 id from t where {w} and d > ? order by id","S"); run(f"insert into t(id, n) select id + 100, ? * 2 from t where {w}","I")
    run(f"select i, count(*) from t where {w} group by i having count(*) > ? - 1","G")
con.close()

con, c = fresh()
c.execute("create table t(id int, i int, n numeric(9,2), b bigint, d double precision, df decfloat(34), m numeric(30,3), v varchar(8))")
c.execute("create table s(id int, i int, n numeric(9,2), d double precision)"); con.commit()
for r in [(1,1,1.5,3,2.5,"1.5","2.125",'1'),(2,2,2.5,2,0.5,"2.5","1.000",'2.5'),(3,3,0,7,3,"0","-3.5",'x'),(4,None,None,None,None,None,None,None)]:
    c.execute("insert into t values(?,?,?,?,?,?,?,?)",r)
con.commit()
Q=[]
for col in "i n b d df m".split():
  for e in ["? + 1","? * 2","1 + ?","2 * ?","? / 2","-?",f"? + {col}",f"{col} * ?"]:
    x=e.replace(col,"u."+col) if col in e else e
    Q+= [f"select id from t where {col} in ({e}, 3)", f"select id from t where {col} not in (3, {e})",
         f"select id from t where exists (select 1 from t u where u.{col} = {x} and u.id = t.id)",
         f"select id from t where {col} = (select max(u.{col}) from t u where u.{col} <= {x})",
         f"select id from t where {col} >= any (select u.{col} from t u where u.{col} > {x})",
         f"select id, (select count(*) from t u where u.{col} < {x} and u.id <= t.id) from t",
         f"delete from t where {col} in (select u.{col} from t u where u.{col} = {x})",
         f"update t set {col} = (select max(u.{col}) from t u where u.{col} < {x})"]
Q+=["select id from t where i in (?, ? + 1, ?)","select id from t where i = ? and exists (select 1 from t u where u.i = ? + 1) and n < ? * 2",
 "select id from t where exists (select 1 from t u where u.i = ? + 1 and exists (select 1 from t w where w.n < ? * 2 and w.id = u.id))",
 "select id from t where exists (select 1 from t u where u.v = ? and u.i < ? + 1)","select id from t where i in (select u.i from t u where u.v starting with ? and u.n > ? - 1)",
 "select i, count(*) from t group by i having count(*) < (select max(i) from t where n < ? + 1)",
 "select first ? id from t where i in (select i from t where n < ? + 1) order by id",
 "select id, (select max(u.n) + ? from t u where u.i < ? + 1) from t","select id, (select u.n * ? from t u where u.id = t.id) from t",
 "insert into s(id, n) select id, (select max(u.n) from t u where u.n < ? + 1) from t where i < ? + 1",
 "insert into s(id, i, n, d) select id, ?, ? * n, ? + d from t where i in (? + 1, 3)","insert into s(id, d) select id, -? from t union all select id, d from t",
 "insert into s(i, n) select ?, max(n) + ? from t group by i","insert into s(i, n) select distinct ?, ? + 1 from t","insert into s(i, n) select coalesce(?, i), nullif(n, ?) from t",
 "insert into s(i,n) select t.i + ?, u.n from t join t u on u.id = t.id where u.n < ? * 2","insert into s(i,n) select x.i, ? from (select i from t where n > ? - 1) x"]
for q in Q:
    n=q.count("?")
    for vs in [("2",)*n,(1,)*n,("1.1",)*n,("1.26",)*n,(2.5,)*n,(None,)*n,("x",)*n]:
        if is_open(q, vs[0]): continue
        try:
            c.execute(q,vs)
            if q[0]!='s': 
                c.execute("select * from t order by id" if q[0]!='i' else "select * from s order by id, i, n, d")
            print("Q",q,vs[0],c.fetchall())
        except Exception as x: print("Q",q,vs[0],why(x))
        con.rollback()

# a DOUBLE copied from table to table is the same DOUBLE, to the last bit
import random
random.seed(3)
D = [1e-30, 1e30, 0.1, 1e-23, 7e-300, 1 / 3, 1e22, 3.4e38, 2.2e-308] + [random.uniform(1, 10) * 10.0 ** random.randint(-300, 300) for _ in range(300)]
c.execute("create table da(id int not null primary key, d double precision)")
c.execute("create table db(id int, d double precision)")
con.commit()
for i, v in enumerate(D): c.execute("insert into da values(?, ?)", (i, v))
con.commit()
for q in ["insert into db select id, d from da", "insert into db select id, d + 0e0 from da order by id",
          "insert into db select id, coalesce(d, 0e0) from da", "merge into db using da on db.id = da.id when not matched then insert values(da.id, da.d)",
          "insert into db select id, (select x.d from da x where x.id = da.id) from da"]:
    try:
        c.execute(q); c.execute("select id, d from db order by id")
        for i, v in c.fetchall(): print("D", q, i, repr(v), "" if v == D[i] else "MOVED")
    except Exception as x: print("D", q, why(x))
    con.rollback()
con.close()

con, c = fresh()
c.execute("create table t(id int, i int, n numeric(9,2), s varchar(10), sm smallint, b bigint, h numeric(38,3), d double precision, f float, c char(5), u varchar(7) character set utf8)")
c.execute("insert into t values(1,1,1,'a',1,1,1,1,1,'q','u')"); con.commit()
c.execute("create view v as select * from t"); con.commit()
c.execute("create trigger vb for v before update as begin update t set i = new.i, n = new.n, sm = new.sm where id = old.id; end"); con.commit()


def ask(k, q, v, back=None):
    n = q.count("?")
    try:
        c.execute(q, (v,) * n) if n else c.execute(q)
        if back: c.execute(back)
        r = c.fetchall()
    except Exception as x: r = why(x)
    print(k, q, "|", repr(v), r)
    if con.main_transaction.is_active(): con.rollback()


def described(q):
    try:
        st = c.prepare(q); m = [[(x.get_type(k).name, x.get_subtype(k), x.get_length(k), x.get_scale(k), x.get_charset(k)) for k in range(x.get_count())] for x in (st._out_meta, st._in_meta)]; st.free()
    except Exception as x: m = why(x)
    print("T", q, "|", m)
    if con.main_transaction.is_active(): con.rollback()


for e in ("coalesce(?, s)", "coalesce(s, ?)", "coalesce(?, c)", "coalesce(?, s, c)", "iif(id = 1, ?, s)", "iif(id = 1, s, ?)", "iif(id = 1, ?, c)", "nullif(?, s)", "nullif(?, c)",
          "case id when 1 then ? else s end", "case id when 1 then ? else c end", "case when id = 1 then ? when id = 2 then c else s end", "coalesce(?, 'ab')", "iif(id = 1, ?, 'ab')",
          "coalesce(?, u)", "iif(id = 1, ?, u)", "coalesce(?, u, s)", "coalesce(?, u, 'abcdefghijk')", "coalesce(?, s) || 'x'", "coalesce(iif(id = 1, ?, s), c)", "coalesce(?, ?, s)",
          "coalesce(?, i)", "iif(id = 1, ?, n)"):
    for q in (f"select {e} from t", f"select id, {e}, iif(id = ?, 1, 0) from t", f"select distinct {e} from t order by 1", f"select max({e}) from t", f"select {e} from t group by 1"): described(q)
    for v in ("x" * 10, "x" * 11, "x" * 10 + "   ", "x" * 5, "x" * 6, "x" * 7, "x" * 8, "xx", "xxx", "\u00e9" * 7, "12", None):
        ask("T", f"select {e} from t", v); ask("T", f"select id from t where {e} = 'xx'", v)
        ask("T", f"update t set s = {e}", v, "select s from t")

for tb in "tv":
    for col in ("i", "n", "sm"):
        for e in ("?", "coalesce(?, 0e0)", "coalesce(?, 0)", "coalesce(?, 1.5)", "iif(id = 1, ?, 0e0)", "nullif(?, 0e0)", "? + 0", "? + 0e0", "cast(? as int)", "cast(? as numeric(9,2))", "case when id = 1 then ? else 2.5e0 end"):
            for v in ("4.999999999999", "2.00000000000 ", "2.00000000000", "2.00000000000e0", " 2.5 ", "1.999999999 "):
                q = f"update {tb} set {col} = {e} where id = 1"
                if tb == "t" or not is_open(q, v): ask("L", q, v, f"select {col} from t")
z = "0"
for v in ["1." + z * k for k in (19, 20, 21, 22, 38, 40)] + [z * k + "1" for k in (18, 21, 22, 40)] + [" " * k + "1" for k in (21, 22, 40)] + ["1" + " " * k for k in (21, 22, 40)] + [
        "1." + z * 20 + " ", "1.5e" + z * 20 + "1", "0." + z * 22 + "5", "0.5" + z * 41, "1.5" + z * 39, "-1." + z * 38, "x" * 30, "1" * 30, ""]:
    for col in ("i", "n", "sm", "b", "h", "d", "f"):
        ask("L", f"update t set {col} = ?", v, f"select {col} from t")
        ask("L", f"update t set {col} = ? where id = 2", v, f"select {col} from t")
        ask("L", f"insert into t({col}) values(?)", v, f"select {col} from t where id is null")
    for q in ("select cast(? as smallint) from t", "select cast(? as numeric(4,1)) from t", "select cast(? as int) from t", "select id from t where ? + 0 = i", "select id from t where id * ? = n",
              "select id from t where ? + 0 = sm", "select id from t where b - ? = 0", "select coalesce(?, sm) from t", "select id from t where n = ? * 1", "select id from t where i < ? + 1", "select id from t where ? + 0e0 = i"): ask("L", q, v)
con.close()
