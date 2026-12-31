# The statements of serve-real-oddnames.sh, run against one server.
# usage: oddnames.py <port> <scratch .fdb>; one line per answer:
#   N  a table with an odd name: made, read by a procedure, filled, dropped
# What this server does not serve is "refused".
import random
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
R=random.Random(11); A=[chr(i) for i in range(32,127) if chr(i) not in "<>|\"'^"]
N=['.:@lHG0/[(%Y*.9H\\}~#Ozn,uu0%f4-q~2:3_s1_)gez(m6a','a,b(','a,b)','a(b','a)b','a.b','a--b','a/*b','a?b','a:b','a;b']+["".join(R.choice(A) for _ in range(R.randint(32,63))) for _ in range(90)]
for i,n in enumerate(N):
    q='"'+n+'"'
    for k,s in enumerate((f"recreate table {q}(id int)",f"create or alter procedure sp_chk as declare id1 int; begin select /* x */ id from {q} where rdb$db_key = make_dbkey('{q}', 0) into id1; end",f"insert into {q} values(1)",f"select id from {q}",f"drop procedure sp_chk",f"drop table {q}")):
        try:
            c.execute(s); r="ok"
            if k==3: r=str(c.fetchall())
            con.commit()
        except Exception as e: r=why(e); con.rollback()
        print("N",i,k,r,"" if r=="ok" else repr(n))
con.drop_database()
