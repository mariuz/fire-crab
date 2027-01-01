#!/usr/bin/env python3
# One script a quarter of the national collations of the single-byte sets:
# 211 strings under each, put in order, grouped, compared, cased, matched and
# looked up by index.
#
# Usage: isql .. "name set" lines | qa/narrow-scripts.py <directory>
import sys

words = ("a A b ch CH Ch cg ci d dz ll LL l lm ss SS st oe ae ab a-b a_b ab- . cs dzs gy ty zs ij nj lj "
         "h i n o u y z Zs").split()
values = [w.replace("_", " ").replace(".", "").encode().hex() for w in words]
values += ["%02x" % b for b in range(0x80, 0x100)]
values += ["63%02x68" % b for b in range(0x80, 0x100, 3)]


def script(name, charset):
    t = "t_" + name.lower()
    yield f"create table {t} (id int, s varchar(8) character set {charset} collate {name});\ncommit;"
    yield "set term ^;\nexecute block as begin"
    for i, v in enumerate(values):
        if not v and name == "TIS620_UNICODE":
            continue  # (no key at all, beside keys of characters that weigh nothing)
        yield f"insert into {t} values ({i}, _{charset} x'{v}');"
    yield "end^\nset term ;^\ncommit;"
    octets = "as varchar(8) character set octets"
    for q in (
        f"select list(id) ids from (select id from {t} order by s, id)",
        f"select list(id) ids from (select id from {t} order by s desc, id)",
        f"select list(x.a) firsts from (select min(id) a from {t} group by s order by s) x",
        f"select count(*) same, sum(x.id - y.id) d from {t} x join {t} y on x.s = y.s",
        f"select count(distinct s) n, sum(octet_length(s)) o from {t}",
        f"select hash(list(cast(upper(s) {octets}))) u, hash(list(cast(lower(s) {octets}))) l from {t}",
        f"select list(id) lk from (select id from {t} where s like '_' order by id)",
        f"select list(id) lk from (select id from {t} where s like 'a%' order by id)",
        f"select list(id) cn from (select id from {t} where s containing 'a' order by id)",
        f"select list(id) st from (select id from {t} where s starting with 'c' order by id)",
        f"select list(id) tr from (select id from {t} where char_length(trim('a' from s)) = 0 order by id)",
        f"create index i_{t} on {t} (s);\ncommit",
        f"select count(*) ix from {t} where s = 'ss'",
        f"select list(id) st from (select id from {t} where s starting with 'c' order by id)",
        f"select list(id) bt from (select id from {t} where s between 'b' and 'm' order by id)",
    ):
        if "containing" in q and name == "PDOX_ASCII":
            continue  # (22018 on the engine: a letter with no capital in the set)
        yield q + ";"


# (NXT_ESP is the default collation under another name)
names = [line.split() for line in sys.stdin if len(line.split()) == 2 and 'NXT_ESP' not in line]
quarter = (len(names) + 3) // 4
for part in range(4):
    with open(f"{sys.argv[1]}/narrow-all{part + 1}.sql", "w") as out:
        for name, charset in names[part * quarter:(part + 1) * quarter]:
            print(*script(name, charset), sep="\n", file=out)
print(len(names))
