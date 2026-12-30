#!/usr/bin/env python3
"""MERGE with parameters through a driver: what each one gives and leaves.

usage: merge-params.py <port> <database file>

The times go to stderr.
"""
import sys,time
from firebird.driver import connect, create_database
port, path = sys.argv[1:3]
con=create_database(f"127.0.0.1/{port}:{path}",user="SYSDBA",password="masterkey",overwrite=True)
c=con.cursor()
c.execute("create table t(id int, v int, s varchar(10), n numeric(9,2))"); c.execute("create table s(id int, v int)"); con.commit()
c.execute("execute block as declare i int = 0; begin while (i < 3000) do begin i = i + 1; insert into s values(:i, :i); if (mod(i, 2) = 0) then insert into t values(:i, 0, 'a', 1); end end"); con.commit()
for sql,args in [
 ("merge into t using s on t.id = s.id and s.v > ? when matched then update set v = s.v + ?, s = ? when not matched then insert (id, v, s) values (s.id, ?, ?)",(10,5,"it's",None,"x")),
 ("merge into t using s on t.id = s.id when matched and t.v > ? then delete when matched then update set v = ?",(2000,-1)),
 ("merge into t using s on t.id = s.id when matched then update set n = ?",(1.25,)),
 ("merge into t using s on t.id = s.id and s.id = ? when matched then update set v = 9 when not matched and s.id = ? then insert (id,v) values (?, 1)",(4,7,8)),
 ("merge into t using s on t.id = s.id when matched then update set s = ?",("éa",)),
 ("merge into t using (select id, v from s where v between ? and ?) b on t.id = b.id when matched and b.v < ? then delete when matched then update set v = ?",(5,900,300,77)),
 ("merge into t using (select cast(? as integer) id, cast(? as varchar(5)) s from rdb$database) b on t.id = b.id when matched then update set s = b.s when not matched then insert (id, s, n) values (b.id, b.s, ?)",(90001,"ab'c",2.5)),
 ("merge into t using (select id, count(*) k from s group by id having count(*) < ?) b on t.id = b.id when matched and k = ? then update set n = ?",(3,1,-3.75)),
 ("merge into t using (select cast(? as integer) id from rdb$database) b on t.id = b.id when matched then update set v = current_connection * 0 + b.id when not matched then insert (id) values (?)",(90001,1)),
 ("merge into t using s on t.id = s.id when matched and s.v = ? then delete returning old.id",(1000,)),
]:
    t0=time.perf_counter(); 
    try: c.execute(sql,args); r=c.fetchall() if 'returning' in sql else c.affected_rows
    except Exception as e: r=str(e)[:150]
    dt=time.perf_counter()-t0
    c.execute("select count(*), sum(v), min(s), max(s), sum(n), sum(id) from t"); print(r,c.fetchone()); print("%.3f"%dt,file=sys.stderr)
con.commit()
for i in range(3):
    t0=time.perf_counter()
    for k in range(500): c.execute("merge into t using (select cast(? as int) x from rdb$database) d on t.id = d.x when matched then update set v = ? when not matched then insert (id, v) values (?, ?)",(k,k,k,k))
    print("500 single %.3f"%(time.perf_counter()-t0),file=sys.stderr); con.commit()
c.execute("select count(*), sum(v) from t"); print(c.fetchone())
c.execute("recreate table t(id int, s varchar(10), n numeric(9,2))"); con.commit()
for sql,args in [
 ("merge into t using (select cast(? as integer) id, cast(? as varchar(5)) s from rdb$database) b on t.id = b.id when matched then update set s = b.s when not matched then insert (id, s, n) values (b.id, b.s, ?)",(90001,"ab",2.5)),
 ("merge into t using (select cast(? as integer) id, cast(? as varchar(5)) s from rdb$database) b on t.id = b.id when matched then update set s = b.s when not matched then insert (id, s) values (b.id, b.s)",(90001,"xb")),
 ("execute block (a varchar(5) = ?) as begin insert into t(s) values(:a); end",("eb",)),
 ("merge into t using (select 5 id from rdb$database) b on t.id = b.id when not matched then insert (id, s) values (b.id, ?)",("zz",)),
 ("merge into t using (select cast(? as integer) id from rdb$database) b on t.id = b.id when not matched then insert (id, n) values (b.id, current_connection * 0)",(7,)),
]:
    try: c.execute(sql,args); r='ok'
    except Exception as e: r=str(e)[:150]
    c.execute("select * from t order by id"); print(r,c.fetchall())
con.commit()
# `? * 2` into a scaled column, by the form of the value: a table, a view its
# triggers write, a MERGE into each
for x in ["recreate table t(id int, nm numeric(9,2), v int)", "insert into t values(1, 0, 0)", "create view w as select id, nm, v from t",
          "create trigger wt for w before update as begin update t set nm = new.nm, v = new.v where id = old.id; end"]:
    c.execute(x); con.commit()
MERGE = "merge into {} a using (select 1 k from rdb$database) s on a.id = s.k when matched then update set nm = {}"
for value in ["? * 2", "2 * ?", "-? * 2", "? + 1", "?"]:
    for q in ["update t set nm = " + value, "update w set nm = " + value, MERGE.format("t", value), MERGE.format("w", value), "insert into t(nm) values (" + value + ")"]:
        for a in (1.25, "1.25", 3):
            try: c.execute(q, (a,)); r = "ok"
            except Exception as e: r = str(e)[:80]
            c.execute("select nm from t order by id"); print(q[:12], value, repr(a), r, c.fetchall()); con.rollback()
con.drop_database()
