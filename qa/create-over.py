#!/usr/bin/env python3
"""CREATE DATABASE where a file already is, and DROP DATABASE in use.

usage: create-over.py <port> <database file>    (the file must not exist)
"""
import sys,os,time
from firebird.driver import connect, create_database
port, path = sys.argv[1:3]
dsn=f"127.0.0.1/{port}:{path}"
def mk(ow,**k):
    try: con=create_database(dsn,user="SYSDBA",password="masterkey",overwrite=ow,**k)
    except Exception as e: print(ow,str(e)[:300].replace("\n"," | ")); return None
    c=con.cursor(); c.execute("select count(*) from rdb$relations where rdb$system_flag=0"); print(ow,"tables",c.fetchone())
    try: c.execute("create table t(id int)"); con.commit()
    except Exception as e: print(str(e)[:90].replace("\n"," | "))
    return con
a=mk(False); print("held open"); b=mk(False); b=mk(True)
if b: b.close()
try: b=connect(dsn,user="SYSDBA",password="masterkey"); b.drop_database(); print("dropped in use")
except Exception as e: print("drop",str(e)[:300].replace("\n"," | ")); b.close()
try:
    c=a.cursor(); c.execute("select count(*) from t"); print("first",c.fetchone())
except Exception as e: print("first",str(e)[:300].replace("\n"," | "))
try: a.close()
except Exception as e: print("close",str(e)[:300].replace("\n"," | "))
t0=time.time(); mk(True).close(); mk(True).close(); print('quick', time.time()-t0<9)  # (3 was too little: a loaded machine took the engine longer)
try: connect(dsn,user="SYSDBA",password="masterkey").drop_database()
except Exception as e: print(str(e)[:300])
open(path,"w").write("not a database\n"); os.chmod(path,0o666)
mk(False); print("kept", os.path.exists(path) and os.path.getsize(path))
x=mk(True)
if x: x.drop_database()
if os.path.exists(path): os.remove(path)
