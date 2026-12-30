#!/usr/bin/env python3
"""Random MERGE statements over small tables, as an isql script.

usage: merge-random.py <seed> <count> [body]

Each statement is followed by the tables it wrote and a ROLLBACK. With `body`
every one stands in a procedure with RETURNING where one row can come of it.
"""
import random
import sys

seed, count = int(sys.argv[1]), int(sys.argv[2])
body = "body" in sys.argv[3:]
R = random.Random(seed)
out = []
say = out.append
say("create table t(id int, v int, s varchar(6) default 'd', n numeric(9,2)); create unique index ti on t(id);")
say("create table p(id int not null primary key, v int check (v < 90), c computed by (v * 2), s varchar(6) default 'x' not null);")
say("create table q(id int, v int, s varchar(6), n numeric(9,2)); create table l(k int, a int, b int); create sequence g;")
say("create table src(id int, v int, s varchar(6), n numeric(9,2)); create index sx on src(id); create table one(id int, v int, s varchar(6), n numeric(9,2)); commit;")
say("set term ^; create trigger tq for q before insert or update as begin new.v = coalesce(new.v, 0) + 100; insert into l values(1, new.id, old.id); end^")
say("create trigger aq for q after update or delete as begin insert into l values(2, new.id, old.id); end^ set term ;^ commit;")


def row(ids):
    i = R.choice(ids) if R.random() < 0.95 else "null"
    v = "null" if R.random() < 0.12 else str(R.randint(-9, 60))
    s = "null" if R.random() < 0.12 else "'%s'" % R.choice(["a", "b", "cd", "d", "xyz", ""])
    n = "null" if R.random() < 0.12 else str(R.randint(-900, 900) / 100)
    return i, v, s, n


for i in R.sample(range(1, 40), 22):
    _, v, s, n = row([i])
    say(f"insert into t values({i}, {v}, {s}, {n});")
    say(f"insert into q values({i}, {v}, {s}, {n});")
    if R.random() < 0.7:
        say(f"insert into p(id, v, s) values({i}, {v}, {s if s != 'null' else repr('n')});")
say("insert into t values(null, 5, 'z', 1); insert into q values(null, 5, 'z', 1); delete from l;")
for i in R.sample(range(1, 40), 18):
    say("insert into src values(%s, %s, %s, %s);" % row([i]))
say("insert into src values(null, 3, 'n', 2); insert into src values(3, 1, 'dup', 1); insert into src values(3, 50, 'dup', 1);")
say("insert into one values(%s, 7, 'o', 1.5);" % R.randint(1, 40))
say("commit; set count on;")


def cond(a, b, both=True):
    """a condition over the target `a`, and the source `b` where it is there"""
    c = [f"{a}.v > {R.randint(-5, 50)}", f"{a}.s = 'a'", f"{a}.s is not null", f"{a}.id between 5 and {R.randint(6, 40)}",
         f"mod({a}.id, 3) = {R.randint(0, 2)}", f"{a}.v is null", f"{a}.s in ('a', 'cd', 'x')"]
    if both:
        c += [f"{a}.v < {b}.v", f"{a}.s = {b}.s", f"{b}.v > {R.randint(-5, 50)}", f"{b}.n < 2 or {a}.v > 3", f"{b}.s starting with 'd'"]
    c = R.sample(c, R.choice([1, 1, 1, 2]))
    return (" and " if R.random() < 0.6 else " or ").join(c)


def only_source(b):
    return R.choice([f"{b}.v > {R.randint(-5, 40)}", f"{b}.id > 9", f"{b}.s is null", f"{b}.s <> 'dup'", f"{b}.id between 2 and 30 and {b}.n > 0"])


def value(a, b, kind, both):
    if kind == "v":
        c = [f"{a}.v + 1", "7", "null", f"coalesce({a}.v, 0) * 2", f"iif({a}.v > 3, 1, 2)"] if a else ["7", "null"]
        if both:
            c += [f"{b}.v", f"{b}.v", f"{b}.v * 3 - 1", f"cast({b}.n as int)", f"char_length({b}.s)"]
            if a:
                c += [f"{a}.v + {b}.v"]
        return R.choice(c)
    if kind == "s":
        c = ["'m'", "'way too long'", "default", "upper('ab')"]
        if a:
            c += [f"{a}.s || '+'", f"{a}.id"]
        if both:
            c += [f"{b}.s", f"{b}.s", f"{b}.s || '-'", f"substring({b}.s from 1 for 2)", f"{b}.v"]
        return R.choice(c)
    c = ["1.5", "null", "0.005"] + ([f"{a}.n + 1", f"{a}.v / 3.0"] if a else []) + ([f"{b}.n", f"{b}.n * {b}.v"] if both else [])
    return R.choice(c)


def statement():
    tgt = R.choice(["t", "t", "t", "p", "q", "q"])
    has_n = tgt != "p"
    a = R.choice([tgt, "a"])
    into = tgt if a == tgt else f"{tgt} {R.choice(['', 'as '])}a"
    kind = R.random()
    if kind < 0.35:
        using, b = "src", "src"
    elif kind < 0.6:
        using, b = "src b", "b"
    elif kind < 0.75:
        using, b = "one b", "b"
    elif kind < 0.9:
        using, b = f"(select id, v, s, n from src where {only_source('src')}) b", "b"
    else:
        using, b = "(select id, max(v) v, min(s) s, sum(n) n from src group by id) b", "b"
    on = f"{a}.id = {b}.id"
    if R.random() < 0.3:
        on += " and " + R.choice([only_source(b), f"{a}.v > 0", f"{a}.s is not null", f"{b}.s <> 'dup'"])
    elif R.random() < 0.08:
        on = R.choice([f"{a}.id < {b}.id and {b}.id < 4", f"{a}.v = {b}.v", f"{a}.id = {b}.id + 1"])
    kinds = R.sample(["m", "n", "o"], R.choice([1, 1, 2, 2, 2, 3]))
    if sorted(kinds) == ["m", "o"]:
        # (a target the engine reads first and pairs twice: the second pair sees
        # what the first one wrote, and may pass where this server raises)
        on += f" and {b}.s <> 'dup'"
    text = []
    for k in kinds:
        many = R.choice([1, 1, 1, 2, 3])
        for w in range(many):
            last = w + 1 == many
            free = last and R.random() < 0.6
            if k == "n":
                when = "when not matched" + R.choice(["", "", " by target"]) + ("" if free else " and " + only_source(b))
                cols = [("id", f"{b}.id"), ("v", value(None, b, "v", True)), ("s", value(None, b, "s", True))]
                if has_n:
                    cols.append(("n", value(None, b, "n", True)))
                if R.random() < 0.35 and (has_n or True):
                    if tgt == "p":
                        text.append(f"{when} then insert values ({', '.join(x for _, x in cols)})")
                    else:
                        text.append(f"{when} then insert values ({', '.join(x for _, x in cols)})")
                else:
                    cols = [cols[0]] + R.sample(cols[1:], R.randint(0, len(cols) - 1))
                    text.append(f"{when} then insert ({', '.join(c for c, _ in cols)}) values ({', '.join(x for _, x in cols)})")
                continue
            both = k == "m"
            when = ("when matched" if both else "when not matched by source") + ("" if free else " and " + cond(a, b, both))
            if R.random() < 0.3:
                text.append(f"{when} then delete")
                continue
            sets = R.sample(["v", "s"] + (["n"] if has_n else []), R.randint(1, 2))
            if R.random() < 0.06:
                sets.append("id")
            text.append(when + " then update set " + ", ".join(
                f"{R.choice(['', a + '.'])}{c} = " + (f"{a}.id + {R.choice([100, 0, 1])}" if c == "id" else value(a, b, c, both)) for c in sets))
    R.shuffle(text)
    return tgt, a, b, f"merge into {into} using {using} on {on} " + " ".join(text)


for k in range(count):
    tgt, a, b, sql = statement()
    say(f"/* {k} */")
    if body:
        ret = ""
        if R.random() < 0.7:
            items = [f"{a}.id", R.choice([f"{a}.v", "old.v", "new.v", f"{b}.v", f"{a}.v + coalesce({b}.v, 0)", "coalesce(new.v, old.v, -1)"]), R.choice([f"{a}.s", "new.s", "old.s", f"{b}.s"])]
            ret = f" returning {', '.join(items)} into :r1, :r2, :r3"
            if "using one b" not in sql and R.random() < 0.8:
                sql = sql.replace(" when ", " and %s.id = %d when " % (b, R.randint(1, 39)), 1) if "by source" not in sql else sql
        say("set term ^;")
        say(f"execute block returns (r1 int, r2 int, r3 varchar(12), c int) as begin r1 = -1; {sql}{ret}; c = row_count; suspend; end^")
        say("set term ;^")
    else:
        say(sql + ";")
    say(f"select * from {tgt} order by 1, 2, 3;")
    if tgt == "q":
        say("select * from l order by 1, 2, 3;")
    say("rollback;")
print("\n".join(out))
