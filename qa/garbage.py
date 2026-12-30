# The statements of serve-real-garbage.sh, run against one server.
# usage: garbage.py <port> <scratch .fdb> [seconds]; one line per answer:
#   E  an EXISTS over one key, read as a set, beside triggers and rollbacks
#   G  the file does not grow under updates committed or rolled back
#   S  an open snapshot keeps its rows beside commits and a sweep
# With seconds: readers and writers at once, a line of what went wrong.
import os, random, subprocess, sys, threading, time
from firebird.driver import create_database, connect, tpb, Isolation
port, path = sys.argv[1], sys.argv[2]
dsn = f"127.0.0.1/{port}:{path}"
WHO = dict(user="SYSDBA", password="masterkey")
SNAP = tpb(isolation=Isolation.SNAPSHOT)
con = create_database(dsn, **WHO, overwrite=True)
c = con.cursor()


def stress(seconds):
    c.execute("create table t(id int not null primary key, k int, v varchar(200), b blob sub_type text)"); con.commit()
    c.execute("create index tk on t(k)"); c.execute("create descending index tkd on t(k, id)"); con.commit()
    c.execute("execute block as declare i int = 0; begin while (i < 2000) do begin i = i + 1; insert into t values(:i, mod(:i, 97), 'row ' || :i, 'blob ' || :i); end end"); con.commit()
    whole = "select count(*), sum(id), sum(k), sum(char_length(v)), sum(hash(v)), sum(char_length(b)) from t"
    keyed = "select count(*), sum(id) from t where k >= 0"
    bad, stop, done = [], threading.Event(), [0, 0, 0]

    def reader(n):
        rnd = random.Random(n); cn = connect(dsn, **WHO)
        while not stop.is_set():
            tr = cn.transaction_manager(default_tpb=SNAP); tr.begin(); cu = tr.cursor(); first = None
            for _ in range(rnd.randint(2, 12)):
                try: a = cu.execute(whole).fetchone(); b = cu.execute(keyed).fetchone()
                except Exception as x: bad.append(("reader", str(x)[:150])); break
                first = first or a
                if a != first or b != a[:2]: bad.append(("reader", first, a, b)); break
                done[0] += 1; time.sleep(rnd.random() * .03)
            tr.commit()

    def writer(n):
        rnd = random.Random(100 + n); cn = connect(dsn, **WHO); cu = cn.cursor(); nid = 10000 * (n + 1)
        while not stop.is_set():
            try:
                for _ in range(rnd.randint(1, 3)):
                    w, m = rnd.randint(0, 5), rnd.randint(0, 30)
                    if w == 0: cu.execute("update t set k = k + 1, v = ? where mod(id, 31) = ?", ("x" * rnd.randint(1, 200), m))
                    elif w == 1: cu.execute("delete from t where mod(id, 31) = ? and id > 1000", (m,))
                    elif w == 2:
                        cu.execute("execute block (a int = ?, n int = ?) as begin while (n > 0) do begin insert into t values(:a, mod(:a, 97), 'new ' || :a, 'nb ' || :a); a = a + 1; n = n - 1; end end", (nid, 60)); nid += 60
                    elif w == 3: cu.execute("update t set b = 'changed ' || id where mod(id, 31) = ?", (m,))
                    elif w == 4: cu.execute("update t set k = mod(id, 97), v = 'back' where mod(id, 31) = ?", (m,))
                    else:
                        for _ in "ab": cu.execute("update t set k = -k where mod(id, 62) = ?", (m,))
                if rnd.random() < .4: cn.rollback(); done[2] += 1
                else: cn.commit(); done[1] += 1
            except Exception as x:
                if "conflict" not in str(x) and "deadlock" not in str(x): bad.append(("writer", str(x)[:150]))
                cn.rollback()

    th = [threading.Thread(target=reader, args=(i,)) for i in range(3)] + [threading.Thread(target=writer, args=(i,)) for i in range(3)]
    for x in th: x.start()
    time.sleep(seconds); stop.set()
    for x in th: x.join()
    a, b = c.execute(whole).fetchone(), c.execute(keyed).fetchone()
    d = c.execute("select count(*) from (select id from t where k >= -1000000 order by k desc, id desc)").fetchone()
    if a[:2] != b or d[0] != a[0]: bad.append(("at the end", a, b, d))
    print("bad", len(bad), "reads", done[0], "commits", done[1], "rollbacks", done[2])
    for x in bad[:5]: print(x)


if len(sys.argv) > 3:
    stress(float(sys.argv[3])); con.close(); sys.exit()

for s in ("create table t(id int not null primary key, k int, b bigint, s smallint, d double precision, v varchar(10), g int)",
          "create table u(id int not null primary key, k int, b bigint, s smallint, n numeric(9,2), v varchar(10), z int)",
          "create view vu as select id, k, n, z from u where k > 5", "create table e(id int, k int, n int)"): c.execute(s)
con.commit()
# (no key is 0: the engine's hash join loses those, EXISTS and NOT EXISTS
# together find a row less than there are)
c.execute("""execute block as declare i int = 0; begin while (i < 900) do begin i = i + 1;
 insert into t values(:i, iif(mod(:i, 11) = 0, null, 1 + mod(:i * 7, 500)), :i * 3, 1 + mod(:i, 300), mod(:i, 400), mod(:i, 350), 0);
 if (i <= 600) then insert into u values(:i, iif(mod(:i, 13) = 0, null, 1 + mod(:i * 3, 400)), :i * 6, 1 + mod(:i, 200), :i / 7.0, mod(:i, 250), iif(:i = 599, 0, 1)); end end""")
con.commit()
B = [("u where u.k = t.k and u.n < ?", (60,)), ("u where u.k = t.k and u.n < ? + 1", (60,)), ("u where t.k = u.k and u.id > ? * 2 and u.n < ? + 5", (20, 60)),
     ("u where u.b = t.b and u.n < ? + 1", (60,)), ("u where u.s = t.s and u.n < ? + 1", (20,)), ("u where u.k = t.b and u.n < ? + 1", (60,)), ("u where u.b = t.k and u.n < ? + 1", (60,)),
     ("u where u.n = t.k and u.id < ? + 1", (500,)), ("u where u.k = t.k and 10 / u.z > ? - 1", (1,)), ("u where u.id = t.id and u.id < 500 and 10 / u.z > ? - 1", (1,)),
     ("u where u.k = t.k and (u.n < ? + 1 or u.id = 7)", (3,)), ("u where u.k = t.k and u.n between ? and ? + 3", (3, 9)), ("u where u.k = t.k and u.id > ? + 0", (None,)),
     ("vu where vu.k = t.k and vu.n < ? + 1", (60,)), ("e where e.k = t.k and e.n < ? + 1", (60,)),
     ("t x where x.id = t.id - 1 and x.d < ? + 1", (250,)), ("t x where x.k = t.id and x.d < ? + 1", (250,)), ("t x where x.g = t.id and x.d < ? + 1", (250,)),
     ("u x where x.k = t.k and x.n < ? + 1 and x.id in (1, 5, 300, 400, 500)", (250,)), ("u where u.k = t.k + 1 and u.n < ? + 1", (60,))]


def run(q, a):
    try:
        c.execute(q, a); n = c.fetchall() if q.startswith("sel") else c.affected_rows
        r = n, c.execute("select count(*), sum(id), sum(g), sum(k) from t").fetchone()
    except Exception as x: r = "ERR " + str(getattr(x, "sqlstate", None) or " ".join(str(x).split())[:60])
    print("E", q, "|", a, "|", r); con.rollback()


def both(b, a, stmts):
    for neg in ("", "not "):
        for q in stmts: run(q + f" where {neg}exists (select 1 from {b})", a)


for b, a in B: both(b, a, ("select count(*) from t", "update t set g = g + 1", "delete from t"))
c.execute("create trigger tr for t before update as begin insert into u(id, k, n) values (100000 + new.id, old.k + 1, 1); end"); con.commit()
for b, a in B[:3] + B[15:18]: both(b, a, ("update t set g = g + 1",))
c.execute("recreate trigger tr for t after delete as begin delete from u where k = old.k + 7; end"); con.commit()
for b, a in B[:3] + B[15:18]: both(b, a, ("delete from t",))
c.execute("drop trigger tr"); con.commit()
st = c.prepare("update t set g = g + 1 where exists (select 1 from u where u.k = t.k and u.n < ? + 1)")
for a in (60, 5, 60, None, 90):
    c.execute(st, (a,)); print("E prepared once |", a, c.affected_rows); c.execute("update u set k = k + 1 where id < 300")
con.rollback(); st.free()


def pages(): return c.execute("select mon$pages from mon$database").fetchone()[0]


for name, stmts, end in (("commit", ("update t set g = g + 1, k = k + 1",), con.commit), ("rollback", ("update t set g = g + 1, k = k + 1", "delete from t"), con.rollback),
                         ("insert, rollback", ("insert into u(id, k) select id + 50000, k from t",), con.rollback)):
    for i in range(20):
        if i == 5: was = pages(); con.commit()
        for q in stmts: c.execute(q); end()
    n = pages(); con.commit(); print("G", name, "| 15 times more |", "steady" if n <= was + 20 else f"{was} -> {n} pages")

r = connect(dsn, **WHO); tr = r.transaction_manager(default_tpb=SNAP); tr.begin(); rc = tr.cursor()
q = "select count(*), sum(id), sum(k) from u"
print("S before |", rc.execute(q).fetchone())
c.execute("update u set k = 2 where id <= 200"); c.execute("delete from u where id > 400"); con.commit(); print("S committed beside |", rc.execute(q).fetchone())
for i in range(5): c.execute("update u set k = k + 1"); con.commit()
print("S more |", rc.execute(q).fetchone(), rc.execute("select count(*) from u where id > 0").fetchone())
o = subprocess.run([os.environ.get("GFIX", "gfix"), "-sweep", "-user", "SYSDBA", "-password", "masterkey", dsn], capture_output=True, text=True)
print("S swept |", o.returncode, rc.execute(q).fetchone(), "| now", c.execute(q).fetchone())
con.commit(); tr.commit(); print("S after |", rc.execute(q).fetchone())
tr.commit(); r.close(); con.close()
