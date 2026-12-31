# The statements of serve-real-namesql.sh, run against one server.
# usage: namesql.py <port> <scratch .fdb>; one line per answer:
#   S  the DDL, the catalog, DML and queries over objects with one odd name
#   C  a column with an odd name, in a statement of each kind
#   P  quoted names in stored bodies, blocks, CTEs and derived tables
#   (last) no name in the form the server keeps it in reaches a file
# What this server does not serve is "refused".
import random
import re
import sys
from firebird.driver import Isolation, connect, create_database, tpb
port, path = sys.argv[1], sys.argv[2]
at = dict(user="SYSDBA", password="masterkey", charset="utf8")


def opened(new):
    dsn = f"127.0.0.1/{port}:{path}"
    con = create_database(dsn, overwrite=True, **at) if new else connect(dsn, **at)
    con.default_tpb = tpb(Isolation.READ_COMMITTED_RECORD_VERSION, lock_timeout=2)
    return con, con.cursor()


def run(kind, i, k, con, c, s):
    try:
        c.execute(s)
        r = str([d[0] for d in c.description]) + " " + str(c.fetchall()) if c.description else "ok"
        con.commit()
    except Exception as x:
        t = " ".join(str(x).split())
        r = "refused" if t == "Dynamic SQL Error" or t.endswith("unconverted") else "ERR " + t[:400]
        con.rollback()
    print(kind, i, k, r, "|", " ".join(s.split())[:150], flush=True)


# inside the server such a name is spelled in private-use characters, U+F0000
# and up: none of them belongs in a file (one the server's own user owns, and
# this one cannot read, is the engine's)
guarded = 0


def closed(con):
    global guarded
    con.close()
    try:
        with open(path, "rb") as f:
            guarded += len(re.findall(rb"\xf3\xb0[\x80\x81]", f.read()))
    except PermissionError:
        pass


NAMES = ["No.", "Last, First", "a:b", "é.ü", "a\"b.c", "it's", "what?", " lead", "x;y(", "--", "group by x"]
for i, n in enumerate(NAMES):
    con, c = opened(True)
    D = lambda p, s="": '"' + p + n.replace('"', '""') + s + '"'
    q=D("");T=D("T ");P=D("P ");G=D("G ");X=D("X ");V=D("V ");F=D("F ");K=D("K ");M=D("M ");PK=D("K2 ");R=D("R ")
    S=[f"create domain {M} as int check(value>0)",
    f"create table {T}(id int constraint {K} primary key,{q} int default 7 not null,m {M}, w computed by({q}*2),t varchar(20))",
    f"insert into {T}(id,m) values(1,1)",f"insert into {T} values(2,3,4,'x')",f"insert into {T}(id,{q},m) values(2,3,4)",f"insert into {T}(id,{q},m) values(3,null,4)",f"insert into {T}(id,{q},m) values(3,1,-4)",
    f"select * from {T} order by {q} desc",f"select {q} as {X}, x.{q}+1 {G} from {T} x where x.{q}>0",f"select nope from {T}",f"select {q}.x from {T}",
    f"create table {R}(id int, {q} int, constraint {D('FK ')} foreign key({q}) references {T}(id) on delete cascade)",f"insert into {R} values(1,2)",f"insert into {R} values(1,99)",
    f"alter table {T} add constraint {D('CH ')} check({q}<100)",f"update {T} set {q}=200",f"update {T} set {q}={q}+1 where {q}=3 returning {q},old.{q}",
    f"create sequence {G} start with 5",f"select next value for {G}, gen_id({G},2) from rdb$database",
    f"create exception {X} 'bad, (one).'",
    f"create trigger {D('TR ')} for {T} before insert as begin if(new.{q}=13) then exception {X}; new.t='trg'; insert into {R}(id,{q}) values(new.{q},null); end",
    f"insert into {T}(id,{q},m) values(5,13,1)",f"insert into {T}(id,{q},m) values(6,14,1)",f"select t,{q} from {T} where id=6",f"select count(*) from {R}",
    f"create procedure {P}({q} int) returns({X} int) as declare {G} int; begin for select {q} from {T} where {q}>:{q} into :{X} do begin {G}={X}; suspend; end end",
    f"select * from {P}(1)",f"select p.{X} from {P}(3) p order by 1",f"execute procedure {P}(1)",
    f"create function {F}({q} int) returns int as begin return {q}*3; end",f"select {F}(id) from {T} order by 1",f"select {F}('z') from rdb$database",
    f"create view {V}({q},{X}) as select {q},w from {T} where {q}<50",f"select * from {V} v where v.{q}>3",f"update {V} set {q}=9 where {q}=4",f"select {X} from {V} group by {X} having count(*)>0",
    f"create package {PK} as begin function {F}(a int) returns int; end",f"create package body {PK} as begin function {F}(a int) returns int as begin return a+1; end end",f"select {PK}.{F}(4) from rdb$database",
    f"create role {R}",f"grant select on {T} to role {R}",f"grant execute on procedure {P} to {R}",f"grant select on {V} to user {D('U ')}",
    f"select trim(rdb$user),trim(rdb$relation_name),rdb$privilege,rdb$user_type from rdb$user_privileges where rdb$user not in('SYSDBA','PUBLIC') order by 1,2,3",
    f"comment on column {T}.{q} is 'c, (d).'",f"comment on table {T} is 'it is'",f"select trim(rdb$field_name),rdb$field_position,rdb$description from rdb$relation_fields where rdb$relation_name='{(('T '+n).replace(chr(39),chr(39)*2))}' order by 2",
    f"select trim(rdb$relation_name),char_length(trim(rdb$relation_name)),rdb$view_source from rdb$relations where rdb$system_flag=0 and rdb$relation_name like '%{n.replace(chr(39),chr(39)*2)}' order by 1",
    f"select trim(rdb$trigger_name),rdb$trigger_source from rdb$triggers where rdb$system_flag=0",f"select trim(rdb$procedure_name),rdb$procedure_source from rdb$procedures where rdb$system_flag=0",
    f"select trim(rdb$dependent_name),trim(rdb$depended_on_name),trim(rdb$field_name),rdb$dependent_type from rdb$dependencies where rdb$dependent_name not starting with 'RDB' and rdb$depended_on_name<>'UTF8' order by 1,2,3",
    f"select trim(rdb$index_name),trim(rdb$field_name) from rdb$index_segments where rdb$index_name not starting with 'RDB$INDEX' and rdb$index_name not starting with 'RDB$PRI' order by 1,2",
    f"create index {X} on {T}({q})",f"create index {G} on {T} computed by({q}+1)",f"create index {F} on {T}(id) where {q}>3",f"select id from {T} where {q}+1=10",f"select id from {T} where {q}=9",f"select id from {T} where id>0 and {q}>3 order by id",
    f"merge into {T} t using(select {q} from {T}) s on t.{q}=s.{q} when matched then update set {q}=s.{q}+1",
    f"with {G} as(select {q} from {T}) select a.{q} from {G} a join {G} b on a.{q}=b.{q} order by 1",
    f"select {q} from {T} union select id from {T} order by 1",f"select a.{q},(select max(b.{q}) from {T} b where b.{q}<a.{q}) from {T} a order by 1",f"select {q},row_number()over(order by {q}) from {T}",
    f"execute block returns({X} int) as begin select max({q}) from {T} into :{X}; execute statement 'select max({q.replace(chr(39),chr(39)*2)}) from {T.replace(chr(39),chr(39)*2)}' into :{X}; suspend; end",
    f"alter table {T} alter {q} to {D('Z ')}",f"alter table {T} add {D('Z ')} int, add zz int",f"alter table {T} alter {D('Z ')} type bigint",f"alter table {T} alter {D('Z ')} to {D('Y ')}",f"alter table {T} drop {D('Y ')}",f"alter table {T} drop {q}",
    f"create table {T}(a int)",f"drop table {D('NOT ')}",f"drop table {T}",f"drop procedure {D('NOT ')}",f"create or alter view {V}({q}) as select id from {T}",f"select * from {V}",f"drop view {V}",f"revoke select on {T} from role {R}",f"drop function {F}",f"drop trigger {D('TR ')}",f"drop role {R}",
    f"insert into {T}(id,{q},m) values(1,2,3)",f"alter index {X} inactive",f"set statistics index {X}",f"drop index {X}",f"alter sequence {G} restart with 9",f"select gen_id({G},0) from rdb$database",f"drop sequence {G}",f"update or insert into {T}(id,{q},m) values(6,77,3) matching(id) returning {q}",f"delete from {T} where {q}=77",f"recreate global temporary table {X}({q} int) on commit preserve rows",f"insert into {X} values(1)",f"select {q} from {X}",
    ]
    again = False
    for k, s in enumerate(S):
        if s == f"alter table {T} alter {q} to {D('Z ')}":
            closed(con)
            con, c = opened(False)
            for z in (f"drop view {V}", f"drop procedure {P}"):
                run("S", i, 200, con, c, z)
            continue
        run("S", i, k, con, c, s)
    closed(con)

con, c = opened(True)
R = random.Random(7)
A = [chr(i) for i in range(32, 127) if chr(i) not in "<>|\"'^"]
COLS = ["".join(R.choice(A) for _ in range(R.randint(32, 60))).rstrip() for _ in range(30)]
COLS += ["a?b", "?", "a--b", "a/*b", "a*/b", "a.b", ".", "a,b", "(", "a)b", "select 1 from t", "a;b", ":x", "a:x b", "a=b"]
COLS += [" a", "a where b", "union", "@1", "{x}", "%", "a\"b'c", "it's", "/*", "a join b on c", "a as b", "FC$P0", "(select 1)"]
for i, n in enumerate(COLS):
    q = '"' + n.replace('"', '""') + '"'
    v, x = q[:-1] + 'v"', q[:-1] + 'i"'
    for k, s in enumerate((f"create table {q}(id int, {q} int)", f"insert into {q}(id) values(1)", f"insert into {q}(id,{q}) values(2,3)",
            f"select count(*) from {q}", f"select {q},id from {q} where {q}=3", f"select x.{q} from {q} x order by x.{q}",
            f"select {q}.{q} from {q} where {q}.id=2", f"update {q} set {q}=5 where id=1", f"delete from {q} where {q}=3",
            f"create view {v} as select * from {q}", f"select * from {v}", f"create index {x} on {q}({q})",
            f"select id {q} from {q} a join {q} b using({q},id)", f"alter table {q} add z int", f"insert into {q}(id,z) values(3,4) returning {q}")):
        run("C", i, k, con, c, s)
closed(con)

con, c = opened(True)
for k, s in enumerate(['create table t(id int,"é" int,"a.b" int,"a b" int)','insert into t values(1,2,3,4)','select id from t where "é"=2','select id from t where "a.b"=3','select id from t where "a b"=4','select id from t where t."a.b"=3','select id from t where "a.b">2 and id=1','select id from t where "a.b" is not null','select id from t where "a.b"+1=4','select id from t where 3="a.b"','select "a.b" from t group by "a.b" having "a.b"=3']):
    run("P", 0, k, con, c, s)
closed(con)

con, c = opened(True)
for k, s in enumerate(['create table t(id int,"a.b" int,"low" int)','insert into t values(1,3,4)',
 'execute block returns("x y" int) as begin "x y"=1; suspend; end',
 'execute block returns("low" int) as begin "low"=1; suspend; end',
 'execute block returns("x y" int) as begin select id from t into :"x y"; suspend; end',
 'execute block returns("x y" int) as begin select id from t into "x y"; suspend; end',
 'execute block returns(r int) as declare "v w" int; begin "v w"=1; select "a.b" from t where id=:"v w" into r; suspend; end',
 'execute block returns(r int) as declare "low" int=1; begin select "a.b" from t where id=:"low" into r; suspend; end',
 'execute block returns(r int) as declare "low" int=1; begin for select "a.b" from t where id=:"low" into r do suspend; end',
 'execute block returns("low" int) as begin for select "a.b" from t into :"low" do suspend; end',
 'execute block returns(r int) as begin execute statement \'select "a.b" from t\' into r; suspend; end',
 'execute block returns("low" int) as begin execute statement \'select "a.b" from t\' into :"low"; suspend; end',
 'create procedure p1("i" int) returns(r int) as begin r=:"i"+1; suspend; end','select * from p1(1)',
 'create procedure p2("i j" int) returns("o p" int) as declare "k l" int; begin "k l"="i j"+1; "o p"="k l"; suspend; end','select * from p2(1)','select "o p" from p2(1)','execute procedure p2(1)',
 'create procedure p3("i j" int) returns("o p" int) as begin for select id from t where id=:"i j" into :"o p" do suspend; end','select * from p3(1)',
 'create procedure p4(i int) returns(o int) as begin for select id from t where id=:i as cursor "c d" do begin o="c d".id; suspend; end end','select * from p4(1)',
 'create procedure p5(i int) returns(o int) as declare "c d" cursor for (select id from t); begin open "c d"; fetch "c d" into o; close "c d"; suspend; end','select * from p5(1)',
 'with q as(select id from t) select * from q','with "q" as(select id from t) select * from "q"','with "q r" as(select id from t) select * from "q r"','with "q r" as(select id from t) select a.id from "q r" a join "q r" b on a.id=b.id','with "q r" as(select id from t),"s t"("u v") as(select id from "q r") select "u v" from "s t"','with recursive "q r" as(select 1 n from rdb$database union all select n+1 from "q r" where n<3) select n from "q r"',
 'select "d t".id from (select id from t) "d t"','select "d t"."c d" from (select id from t) "d t"("c d")',
 'execute block returns("x y" int) as declare procedure "s p"("a b" int) returns("c d" int) as begin "c d"="a b"*2; end begin execute procedure "s p"(4) returning_values "x y"; suspend; end',
 'create procedure p6 returns(o int) as begin insert into t(id,"a.b") values(9,9) returning "a.b" into :o; update t set "a.b"=:o+1 where "a.b"=:o; delete from t where id=9 returning "a.b" into o; suspend; end','select * from p6',
 ]):
    run("P", 1, k, con, c, s)
closed(con)

con, c = opened(True)
for k, s in enumerate(['create table t(id int,"a.b" int,"low" int,"a b" int,"a(" int)','insert into t values(1,3,4,5,6)',
'execute block returns(r int) as begin select "a.b" from t into r; suspend; end',
'execute block returns(r int) as begin select "a b" from t into r; suspend; end',
'execute block returns(r int) as begin select "a(" from t into r; suspend; end',
'execute block returns(r int) as begin select x."a.b" from t x into r; suspend; end',
'execute block returns(r int) as begin select "low" from t into r; suspend; end',
'execute block returns(r int) as begin select max("a.b") from t into r; suspend; end',
'execute block returns(r int) as begin select id from t where "a.b"=3 into r; suspend; end',
'execute block returns(r int) as begin update t set "a.b"=3 where "a.b"=3 returning id into :r; suspend; end',
'execute block returns(r int) as begin update t set "a.b"=3 where id=1 returning "a.b" into :r; suspend; end',
'execute block returns(r int) as begin insert into t(id,"a.b") values(9,9) returning id into :r; suspend; end',
'execute block returns(r int) as begin insert into t(id) values(9) returning "a.b" into :r; suspend; end',
'execute block returns(r int) as begin insert into t(id) values(9) returning "low" into :r; suspend; end',
'execute block returns(r int) as begin delete from t where id=9 and "a.b"=9 returning "a.b" into r; suspend; end',
'create procedure p7 returns(o int) as begin o=1; update t set "low"=:o+1 where "low"=:o;  suspend; end',
'create procedure p8 returns(o int) as begin o=1; update t set "a.b"=:o+1 where "a.b"=:o;  suspend; end',
'create procedure p9 returns(o int) as begin o=1; update t set "a.b"=:o+1;  suspend; end',
'create procedure p10 returns(o int) as begin delete from t where id=9 returning "a.b" into o;  suspend; end',
'create procedure p11 returns(o int) as begin insert into t(id,"a.b") values(9,9) returning "a.b" into :o;  suspend; end',]):
    run("P", 2, k, con, c, s)
closed(con)

con, c = opened(True)
for k, s in enumerate(['create table t(id int primary key,a int check(a>0),t varchar(9))','create table r(id int, a int)','create exception x \'bad\'',
'create trigger tr for t before insert as begin if(new.a=13) then exception x; new.t=\'trg\'; insert into r(id,a) values(new.a,null); end',
'insert into t(id,a) values(1,13)',
'create trigger "t r" for "R" before insert as declare "a.b" int; begin if(new."A"=13) then exception "X"; end',
'insert into "R"("ID","A") values(1,13)',
'create trigger "t""r" for "T" before insert position 5 as declare "a.b" int; begin "a.b"=1; if(new."A"=14) then exception "X"; end',
'insert into "T"("ID","A") values(1,14)',
'create table "T T"(id int,"a.b" int)',
'create trigger t2 for "T T" before insert as declare "a.b" int; begin "a.b"=1; if(new."a.b"=14) then exception "X"; end',
'insert into "T T"(id,"a.b") values(1,14)',
'create trigger t3 before insert on "T T" position 1 as declare "a.b" int; begin "a.b"=1; if(new."a.b"=15) then exception "X"; end',
'insert into "T T"(id,"a.b") values(1,15)',
'select trim(rdb$dependent_name),trim(rdb$depended_on_name),trim(rdb$field_name) from rdb$dependencies where rdb$depended_on_name<>\'UTF8\' order by 1,2,3',
'create table "u u"(id int,"a.b" int,"C" int)',
'create trigger t4 before insert on "u u" as declare "a.b" int=2; declare "low" int; begin "low"="a.b"+1; "a.b"=:"low"*2; new."a.b"="a.b"+"low"; end','insert into "u u"(id) values(1) returning "a.b"',
'create trigger t5 before insert on "u u" position 2 as declare "x y" int=0; begin "l l": while(1=1) do begin "x y"="x y"+1; if("x y">4) then leave "l l"; end new.c="x y"; end','insert into "u u"(id) values(2) returning "a.b",c',
'create table "w w"(id int,"a.b" int)','create trigger t6 after insert on "w w" as declare "x y" int; begin select max("a.b") from "w w" into :"x y"; for select "a.b" from "w w" as cursor "c c" do begin insert into r(id) values("c c"."a.b"); end insert into r(id,a) values(99,:"x y"); end','insert into "w w"(id) values(3)',
'insert into "u u"(id) values(3)',
'execute block returns(o int) as declare "x y" int=0; begin "l l": while(1=1) do begin "x y"="x y"+1; if("x y">4) then leave "l l"; end o="x y"; suspend; end',
'create function "f f"("a a" int) returns int as declare "b b" int; begin "b b"="a a"*2; return "b b"+1; end','select "f f"(id) from "u u"','update "u u" set "a.b"="f f"("a.b") where "f f"(id)=3 returning "a.b"',]):
    run("P", 3, k, con, c, s)
closed(con)
print("P", 9, 0, guarded, "| guarded characters in the files", flush=True)
con, c = opened(False)
con.drop_database()
