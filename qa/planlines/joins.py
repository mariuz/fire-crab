#!/usr/bin/env python3
"""Random joins over tables of several sizes, for their plan lines.

usage: joins.py <statements> <seed> [views] [queries] [chains] [rows]

views: some of the joined are views, CTEs' like or derived tables
queries: some conditions are an IN or an EXISTS
chains:  only trees of joins that are a chain of them too (what fire-crab runs)
rows:    counts and sums of them over small tables, not their plans
"""
import random
import sys

count, seed = int(sys.argv[1]), int(sys.argv[2])
R = random.Random(seed)
ROWS = 'rows' in sys.argv[3:]
VIEWS, QUERIES, CHAINS = ('views' in sys.argv[3:], 'queries' in sys.argv[3:], 'chains' in sys.argv[3:])

# table: rows, and its columns with how many values each has
SIZES = {'t0': 1, 't1': 20, 't2': 300, 't3': 5000, 't4': 20000}
if ROWS:
    SIZES = {'t0': 2, 't1': 8, 't2': 20, 't3': 30, 't4': 12}
COLUMNS = ['id', 'a', 'b', 'c', 'd']


def schema():
    out = []
    for t, n in SIZES.items():
        out.append(f"create table {t} (id int not null, a int, b int, c int, d int, s varchar(10));")
        spread = {c: R.choice([2, 5, 9] if ROWS else [2, 10, 100, 1000, max(n, 2)]) for c in COLUMNS[1:]}
        out.append("commit;")
        out.append("set term ^;")
        out.append(f"execute block as declare i int = 0; begin while (i < {n}) do begin i = i + 1; "
                   f"insert into {t} values (:i, mod(:i * 7, {spread['a']}), mod(:i * 11, {spread['b']}), "
                   f"mod(:i * 13, {spread['c']}), mod(:i * 17, {spread['d']}), 's' || mod(:i, 50)); end end^")
        out.append("set term ;^")
        out.append("commit;")
        if R.random() < .7:
            out.append(f"alter table {t} add constraint pk_{t} primary key (id);")
        for k in range(R.randint(0, 3)):
            cols = R.sample(COLUMNS[1:], R.choice([1, 1, 2]))
            desc = 'descending ' if R.random() < .15 else ''
            out.append(f"create {desc}index {t}_i{k} on {t} ({', '.join(cols)});")
        out.append("commit;")
    return out


def views():
    return [
        "create view v1 as select id, a, b, c, d, s from t3;",
        "create view v2 as select z.id, z.b as a, z.a as b, z.c, z.d, z.s from t2 z where z.c > 1;",
        "create view v3 (id, a, b, c, d, s) as select y.id, y.a, z.b, z.c, y.d, z.s from t3 y join t2 z on y.a = z.id;",
        "create view v4 (id, a, b, c, d, s) as select y.id, y.a, z.b, z.c, y.d, y.s from t2 y left join t1 z on y.a = z.id;",
        "create view v5 (id, a, b, c, d, s) as select y.id, max(y.a), min(y.b), sum(y.c), count(*), max(y.s) from t2 y group by y.id;",
        "commit;",
    ]


def table_or_view(n):
    r = R.random()
    if not VIEWS or r < .5:
        return f"{R.choice(list(SIZES))} {n}"
    if r < .8:
        return f"{R.choice(['v1', 'v2', 'v3', 'v4', 'v5'])} {n}"
    return f"(select q.id, q.a, q.b, q.c, q.d, q.s from {R.choice(list(SIZES))} q{R.choice(['', ' where ' + local('q')])}) {n}"


def condition(x, others):
    """One over the stream x, and another one's if there is any."""
    r = R.random()
    if QUERIES and r < .2:
        y, c = R.choice(list(SIZES)), R.choice(COLUMNS)
        also = R.choice(['', '', ' and ' + local('w')])
        return R.choice([
            f"{x}.{c} in (select w.{R.choice(COLUMNS)} from {y} w where 1 = 1{also})",
            f"exists (select 1 from {y} w where w.{R.choice(COLUMNS)} = {x}.{c}{also})",
            f"{x}.{c} = (select max(w.{R.choice(COLUMNS)}) from {y} w where w.{R.choice(COLUMNS)} = {x}.{R.choice(COLUMNS)}{also})",
            f"not exists (select 1 from {y} w where w.{R.choice(COLUMNS)} = {x}.{c}{also})",
        ])
    if others and r < .75:
        y = R.choice(others)
        op = R.choice(['='] * 9 + ['<', '>=', 'is not distinct from'])
        return f"{x}.{R.choice(COLUMNS)} {op} {y}.{R.choice(COLUMNS)}"
    return local(x)


def local(x):
    c = R.choice(COLUMNS)
    return R.choice([
        f"{x}.{c} = {R.randint(0, 30)}",
        f"{x}.{c} > {R.randint(0, 30)}",
        f"{x}.{c} between {R.randint(0, 10)} and {R.randint(10, 30)}",
        f"{x}.{c} in ({R.randint(0, 9)}, {R.randint(10, 20)})",
        f"{x}.{c} is null",
        f"{x}.s starting with 's{R.randint(1, 4)}'",
        f"({x}.{c} = {R.randint(0, 9)} or {x}.{R.choice(COLUMNS)} = {R.randint(0, 9)})",
        f"coalesce({x}.{c}, 1) = 1",
    ])


def conditions(x, others):
    return ' and '.join(condition(x, others) for _ in range(R.choice([1, 1, 1, 2, 2, 3])))


def source(names, depth, kinds, table=False):
    """A table, or a join in parentheses."""
    if not table and depth < 2 and R.random() < .12:
        text, own = chain(names, depth + 1, 2, kinds)
        return f"({text})", own
    n = f"x{len(names)}"
    names.append(n)
    return table_or_view(n), [n]


def chain(names, depth, size, kinds):
    text, own = source(names, depth, kinds)
    for _ in range(size - 1):
        t, more = source(names, depth, kinds, CHAINS and len(own) > 1 and kinds != ['inner'])
        kind = R.choice(kinds)
        if kind == 'cross':
            text += f" cross join {t}"
        else:
            text += f" {kind} join {t} on {conditions(more[-1], own)}"
        own = own + more
    return text, own


def statement():
    names = []
    size = R.choice([2, 2, 2, 3, 3, 4, 5])
    kinds = R.choice([['inner'], ['inner'], ['inner', 'left'], ['left'], ['inner', 'left', 'right', 'full', 'cross'], ['full']])
    if R.random() < .2:
        parts = [source(names, 0, kinds) for _ in range(min(size, 4))]
        table, own = ', '.join(p[0] for p in parts), sum((p[1] for p in parts), [])
        wher = [condition(own[k], own[:k]) for k in range(1, len(own)) if R.random() < .9]
    else:
        table, own = chain(names, 0, size, kinds)
        wher = []
    if R.random() < .5:
        wher.append(local(R.choice(own)))
    if R.random() < .15:
        wher.append(condition(own[-1], own[:-1]))
    text = f" from {table}"
    if wher:
        text += " where " + ' and '.join(wher)
    if ROWS:
        return 'select count(*), ' + ', '.join(f'sum({x}.{R.choice(COLUMNS[:5])})' for x in own) + text
    r, k = R.random(), f"{R.choice(own)}.{R.choice(COLUMNS)}"
    first = f"first {R.randint(1, 5)} " if R.random() < .15 else ''
    if r < .15:
        return f"select {k}, count(*){text} group by {k}"
    if r < .4:
        return f"select {first}1{text} order by {k}{R.choice(['', ' desc'])}"
    if r < .6:
        return f"select count(*){text}"
    return f"select {first}1{text}"


print('\n'.join(schema() + (views() if VIEWS else [])))
# (a server counts the pages anew when the database is opened)
print('-- settle')
if not ROWS:
    print('set planonly;')
for _ in range(count):
    print(statement() + ';')
