#!/usr/bin/env python3
"""How a bound text, double or exact number is read under + - * / and in a
CASE, on one server: operand-params.py <port> <file>. Prints a line a case."""
import sys
from decimal import Decimal as D
from firebird.driver import create_database

port, path = sys.argv[1:3]
con = create_database(f"127.0.0.1/{port}:{path}", user="SYSDBA", password="masterkey", overwrite=True)
c = con.cursor()
c.execute("create table t(id int, i int, b bigint, n numeric(9,2), n4 numeric(4,1), n18 numeric(18,4),"
          " n38 numeric(38,6), d double precision)")
con.commit()
c.execute("insert into t values(1, 100, 5000000000, 12.34, 5.5, 1234.5678, 9.000001, 2.5)")
con.commit()
c.execute("create view w as select id, i, b, n, n4, n18, n38, d from t")
con.commit()
c.execute("create trigger wt for w before update as begin update t set n = new.n, n18 = new.n18 where id = old.id; end")
con.commit()

VALUES = ("1.25", 1.25, D("1.25"), "3", "0.07", None)
TREES = ["? * 2", "2 * ?", "? * 1.5", "10 / ?", "? / 3", "n + ?", "? - n", "? * ?", "? / ?", "-? * 2", "abs(?) / ?",
         "? * d", "d / ?", "? * b", "b * ?", "n18 * ?", "? * n38", "(? * 2) / ?", "(? + n18) * ?", "? / ? / ?",
         "? * (n + ?)", "? - ? * 1.55", "case when i > 0 then ? * 2 else n end", "iif(i > 0, 2 * ?, 1.5)",
         "nullif(?, n18)", "cast(? as numeric(9,3)) * ?"]


def show(sql, col, table="t"):
    st = c.prepare(sql)
    m = st._in_meta
    slots = [(m.get_type(k).name, m.get_scale(k), m.get_length(k)) for k in range(m.get_count())]
    st.free()
    for v in VALUES:
        try:
            c.execute(sql, (v,) * sql.count("?"))
            c.execute(f"select {col} from t")
            r = c.fetchall()
        except Exception as e:
            r = str(e).replace("\n", " | ")[:90]
        con.rollback()
        print(sql, slots, repr(v), r)


for col in ("i", "n", "n4", "n18", "n38", "d"):
    for tree in TREES:
        show(f"update t set {col} = {tree}", col)
for col in ("n", "n18"):
    for tree in TREES[:10]:
        show(f"update w set {col} = {tree}", col)
con.drop_database()
