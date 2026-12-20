# qa/prepared-again.py <dsn>: statements prepared once and executed again, after
# the clock, the rows or the session moved. One line a statement. The values are
# compared as a set: a system clock set back makes a later instant the smaller.
import sys, time, datetime
from firebird.driver import connect
Q=["select localtimestamp from rdb$database","select current_timestamp from rdb$database","select current_time(3) from rdb$database","select id, localtimestamp from t","select localtimestamp from t where id = ?","select id from t where id + datediff(millisecond from timestamp '2026-01-01' to localtimestamp)*0 = 1 and localtimestamp > ?",
"select f() from rdb$database","select a from p","select a from pa(localtimestamp)","select rand() from t","select gen_uuid() from rdb$database","select (select rand() from rdb$database) from t","select a from pt(current_timestamp)","select dateadd(1 day to localtimestamp) from rdb$database","select a from v","select extract(second from localtimestamp) from rdb$database"]
D=["insert into l values (localtimestamp)","execute procedure pi(localtimestamp)","insert into l values (current_timestamp)","insert into l select localtimestamp from t","insert into l default values","update l1 set a = localtimestamp","update l1 set a = current_timestamp where id = ?","insert into l (a) values (dateadd(0 day to localtimestamp))","execute procedure pl","update or insert into l1 (id, a) values (1, localtimestamp) matching (id)","delete from l1 where a > localtimestamp","merge into l1 using t on l1.id = t.id when matched then update set a = localtimestamp"]
R=[("select current_transaction from t","tx"),("select rdb$get_context('USER_SESSION','X') from t","ctx"),("select id from t where cast(id as varchar(9)) < rdb$get_context('USER_SESSION','X')","ctx"),("select next value for g from t",""),("select gen_id(g,0) from t","g"),("select current_user from t",""),("select id from t where id = gen_id(g,0)*0+1",""),("select rdb$get_context('SYSTEM','TRANSACTION_ID') from t","tx"),("select cast('today' as date), cast('now' as time) from t",""),("select 1 from t where exists (select 1 from l1 where a < localtimestamp and id > 1)","row"),("select (select max(id) from l1), localtimestamp from t","row"),("select x.m from (select max(id) m from l1) x","row"),("with c as (select max(id) m from l1) select m from c","row"),("select id from t union all select max(id) from l1","row"),("select first ? id from l1 where id <= (select max(id) from l1) order by id desc","row1"),
("insert into l1 (id) select max(id)+1 from l1","dml"),("insert into l1 (id) values ((select max(id) from l1)+1)","dml"),("delete from l1 where id = (select max(id) from l1)","dml"),("update l1 set id = (select max(id) from l1) + 1 where id = (select max(id) from l1)","dml"),("insert into l1 (id) values ((select max(id) from l1)+1) returning id","ret"),("update l1 set id = id + 1 where id = (select max(id) from l1) returning new.id","ret"),("merge into l1 using (select max(id) m from l1) x on l1.id = x.m when matched then update set id = x.m + 10","dml"),("update or insert into l1 (id) values ((select max(id) from l1)+1) matching (id)","dml")]
for name, dsn in (('-', sys.argv[1]),):
    c=connect(dsn,user='SYSDBA',password='masterkey'); cur=c.cursor()
    def moved(v): return 'moves' if v[0]!=v[1] else 'FROZEN'
    out=[]
    for q in Q:
        try:
            p=cur.prepare(q); a=[1] if 'id = ?' in q else [datetime.datetime(2020,1,1)] if '?' in q else []; r=[]
            for i in range(2): time.sleep(0.06); rs=cur.execute(p,a); r.append(str(rs.fetchone())); cur.close(); cur=c.cursor()
            out.append((q,moved(r)))
        except Exception as e: out.append((q,'ERR '+str(e).replace('\n',' ')[:60])); cur=c.cursor()
    for q in D:
        try:
            t='l1' if 'l1' in q else 'l'; p=cur.prepare(q); r=[]
            for i in range(2):
                time.sleep(0.06); cur.execute(p,[1] if '?' in q else []); k=c.cursor(); k.execute('select distinct a from '+t); r.append(sorted(map(str,k.fetchall()))); k.close()
            out.append((q,moved(r))); c.rollback(); cur=c.cursor()
        except Exception as e: out.append((q,'ERR '+str(e).replace('\n',' ')[:60])); c.rollback(); cur=c.cursor()
    [print('%-90s %s' % (q[:90], o)) for q, o in out]
    for q,how in R:
        cur=c.cursor(); w=c.cursor()
        try:
            w.execute("select rdb$set_context('USER_SESSION','X','0') from rdb$database"); w.fetchall()
            p=cur.prepare(q); r=[]
            for i in range(3):
                time.sleep(0.01); cur.execute(p,[1] if '?' in q else [])
                if how=='dml': w.execute('select max(id), count(*) from l1'); r.append(w.fetchall())
                else: r.append(cur.fetchall())
                if how=='ctx': w.execute("select rdb$set_context('USER_SESSION','X','%d') from rdb$database"%(i+5)); w.fetchall()
                if how=='g': w.execute("select next value for g from rdb$database"); w.fetchall()
                if how.startswith('row'): w.execute('insert into l1 (id,a) select max(id)+1, timestamp \'2020-01-01\' from l1')
                if how=='tx': c.commit(retaining=False); w=c.cursor(); cur=c.cursor(); p=cur.prepare(q) if name=='-' else p
            if how in ('dml','ret','row1') or how=='row' and 'localtimestamp' not in q or how=='g' or 'id = gen_id' in q or how=='ctx': out=str(r)
            elif how=='row': out=str([bool(x) if 'exists' in q else x[0][0] for x in r])
            else: out='same' if r[0]==r[1]==r[2] else 'moves'
            print('  %-70s %s'%(q[:70],out))
        except Exception as e: print('  %-70s ERR %s'%(q[:70],str(e)[:60].replace('\n',' ')))
        for f in (cur.close,w.close,c.rollback):
            try: f()
            except Exception as e: pass
    # a batch, each message a request
    try:
        cur=c.cursor(); cur.executemany("insert into l1 (id, a) values ((select max(id) from l1) + ?, localtimestamp)",[(1,)]*4); cur.execute('select count(distinct id), max(id) from l1'); print('  executemany',cur.fetchall()); c.rollback()
    except Exception as e: print('  executemany ERR',str(e)[:80])
    c.close()
