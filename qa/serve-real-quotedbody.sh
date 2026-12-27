#!/bin/bash
# NAMES IN QUOTES, whatever they name. "low" and LOW are two objects: a
# sequence, exception, domain, role, routine, trigger, package or column
# called one of them is made, called, altered, commented on, granted and
# dropped by that spelling and no other. Until v0.5.80 most of the DDL and
# every lookup in the catalog folded the name, so "low" was LOW.
#
# Also the package members the same work reached: a member may call a plain
# function, its own sibling hides a plain function of the same name (fcwire
# called the plain one), and a packaged procedure runs from its BLR.
#
# Both servers run the same script over their own new database, the engine's
# output the only expectation.
#
# Usage: qa/serve-real-quotedbody.sh [port]   (default 4991)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4991}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-quotedbody.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/quotedbody-*.fdb' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
run() { # <port> <file>  (script on stdin)
    rm -f "$2"
    echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;" | "$ISQL" -q || return
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//'
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/quotedbody-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/quotedbody-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}
same "every kind of object by its quoted name" 250 <<'QSQL'
set list on; set autoddl on;
create sequence "low" start with 5; create sequence "Mix" ; select next value for "low" from rdb$database; select gen_id("Mix",2) from rdb$database;
alter sequence "low" restart with 9; set generator "Mix" to 40; select next value for "low", gen_id("Mix",0) from rdb$database;
create exception "ex" 'one'; create or alter exception "Ex" 'two'; alter exception "ex" 'three';
create domain "dom" as int default 3 check (value < 100); create domain "Dom" as varchar(5);
create table "tab"("a" "dom", b "Dom", c "dom" not null); insert into "tab"(b) values('x'); insert into "tab"("a",c) values(100,1); select * from "tab";
create role "rol"; create role "Rol"; grant "rol" to user zed; grant select on "tab" to role "rol";
set term ^;
create procedure "prc"("p" int) returns("r" int) as begin "r" = "p" + 1; suspend; end^
create procedure "Prc" returns(r int) as begin execute procedure "prc"(5) returning_values r; suspend; end^
create function "fnc"("x" int) returns int as begin return "x" * 2; end^
create function "Fnc" returns int as begin return "fnc"(4); end^
create trigger "trg" for "tab" before insert as begin if (new."a" = 7) then exception "ex"; if (new."a" = 8) then exception "Ex"; new."a" = "fnc"(new."a"); end^
create package "pkg" as begin function "f" returns int; procedure "p" returns(o int); end^
create package body "pkg" as begin function "f" returns int as begin return "fnc"(11); end procedure "p" returns(o int) as begin o = "f"(); suspend; end end^
set term ;^
select * from "prc"(1); select * from "Prc"; execute procedure "prc"(3); select "fnc"(3), "Fnc"() from rdb$database; select "pkg"."f"() from rdb$database; select * from "pkg"."p";
insert into "tab"("a",c) values(7,1); insert into "tab"("a",c) values(8,1); insert into "tab"("a",c) values(9,1); select * from "tab";
comment on sequence "low" is 'cs'; comment on domain "dom" is 'cd'; comment on role "rol" is 'cr'; comment on procedure "prc" is 'cp'; comment on parameter "prc"."p" is 'cpp'; comment on function "fnc" is 'cf'; comment on trigger "trg" is 'ct'; comment on package "pkg" is 'ck'; comment on exception "ex" is 'ce';
alter domain "dom" set default 4; alter trigger "trg" inactive;
grant execute on procedure "prc" to role "rol"; grant execute on function "fnc" to "rol"; grant execute on package "pkg" to "rol"; grant usage on sequence "low" to "rol"; grant usage on exception "ex" to "rol";
select rdb$generator_name n, rdb$description d from rdb$generators where rdb$system_flag=0 order by 1;
select rdb$exception_name n, rdb$message m, rdb$description d from rdb$exceptions order by 1;
select rdb$field_name n, rdb$default_source s, rdb$description d from rdb$fields where rdb$system_flag=0 and rdb$field_name not starting 'RDB$' order by 1;
select rdb$role_name n, rdb$description d from rdb$roles where rdb$system_flag=0 order by 1;
select rdb$procedure_name n, rdb$package_name p, rdb$description d from rdb$procedures order by 1,2; select rdb$function_name n, rdb$package_name p, rdb$description d from rdb$functions where rdb$system_flag=0 order by 1,2;
select rdb$trigger_name n, rdb$trigger_inactive i, rdb$description d from rdb$triggers where rdb$system_flag=0 order by 1; select rdb$package_name n, rdb$description d from rdb$packages where rdb$system_flag=0 order by 1;
select rdb$parameter_name n, rdb$procedure_name p, rdb$description d from rdb$procedure_parameters order by 2,1;
select rdb$dependent_name n, rdb$dependent_type t, rdb$depended_on_name d, rdb$field_name f, rdb$depended_on_type o from rdb$dependencies order by 1,2,3,4;
select rdb$user u, rdb$relation_name r, rdb$privilege p, rdb$object_type t, rdb$user_type y from rdb$user_privileges where rdb$user in ('rol','ROL','Rol','ZED') order by 1,2,3;
drop sequence "Mix"; drop exception "Ex"; drop role "Rol"; drop procedure "Prc"; drop function "Fnc"; drop trigger "trg"; drop package body "pkg"; drop package "pkg"; drop domain "dom"; drop procedure "prc"; drop table "tab"; drop domain "dom"; drop function "fnc"; drop exception "ex"; drop sequence "low"; drop role "rol";
select count(*) from rdb$generators where rdb$system_flag=0; select count(*) from rdb$user_privileges where rdb$user in ('rol','ROL');
QSQL
same "a quoted column of a quoted domain with a CHECK" 5 <<'QSQL'
set list on; create domain "dom" as int check (value < 100); create domain dm as int check (value < 100); create table "t1"("a" "dom"); create table t2("a" dm); create table t3(a "dom"); create table "t4"(a dm); commit;
insert into "t1" values(1); insert into t2 values(1); insert into t3 values(1); insert into "t4" values(1); insert into "t1"("a") values(200); insert into t3 values(200); update "t1" set "a"=5; select * from "t1";
QSQL
same "quoted names in triggers and procedures" 25 <<'QSQL'
set list on; set term ^;
create table "tab"("a" int, c int)^
create exception "ex" 'one'^
create trigger "trg" for "tab" before insert as begin if (new."a" = 7) then exception "ex"; new.c = 5; end^
create trigger "tr2" for "tab" before insert as begin new.c = new.c + 1; end^
create procedure "prc"("p" int) returns("r" int) as begin "r" = "p" + 1; suspend; end^
create procedure q1 returns(r int) as begin execute procedure "prc"(5) returning_values r; suspend; end^
create procedure q2 returns(r int) as begin select "r" from "prc"(5) into r; suspend; end^
create procedure q3 returns(r int) as begin for select "r" from "prc"(5) into r do suspend; end^
execute block returns(r int) as begin execute procedure "prc"(5) returning_values r; suspend; end^
commit^
set term ;^
select rdb$trigger_name from rdb$triggers where rdb$system_flag=0;
insert into "tab" values(7,1); insert into "tab" values(1,1); select * from "tab"; select * from q1; select * from q2; select * from q3;
alter trigger "tr2" inactive; insert into "tab" values(1,1); select * from "tab"; commit; drop trigger "tr2"; drop trigger "trg";
QSQL
same "EXECUTE PROCEDURE and SELECT of a quoted procedure" 20 <<'QSQL'
set list on; set term ^;
create procedure prc(p int) returns(r int) as begin r = p + 1; suspend; end^
create procedure "prc"(p int) returns(r int) as begin r = p + 2; suspend; end^
execute block returns(r int) as begin execute procedure prc(5) returning_values r; suspend; end^
execute block returns(r int) as begin execute procedure prc(5) returning_values :r; suspend; end^
execute block returns(r int) as begin execute procedure prc 5 returning_values :r; suspend; end^
execute block returns(r int) as begin execute procedure "prc" (5) returning_values :r; suspend; end^
execute block returns(r int) as begin execute procedure "prc"(5) returning_values :r; suspend; end^
execute block returns(r int) as begin select r from prc(5) into r; suspend; end^
execute block returns(r int) as begin select r from "prc"(5) into r; suspend; end^
QSQL
same "quoted parameters and variables" 20 <<'QSQL'
set list on; set term ^;
execute block returns(r int) as declare "p" int = 3; begin r = "p" + 1; suspend; end^
execute block returns("r" int) as declare p int = 3; begin "r" = p + 1; suspend; end^
execute block returns("r" int) as declare p int = 3; begin "r" = 1; suspend; end^
execute block returns("r" int) as declare p int = 3; begin select 1 from rdb$database into "r"; suspend; end^
execute block returns("r" int) as declare "p x" int = 3; begin if ("p x" = 3) then "r" = :"p x"; suspend; end^
execute block returns("r" int) as declare "p x" int = 3; begin while ("p x" > 0) do "p x" = "p x" - 1; "r"="p x"; suspend; end^
execute block returns("r" int, r int) as begin "r" = 1; r = 2; suspend; end^
QSQL
same "plain functions called by package members" 15 <<'QSQL'
set list on; set term ^;
create function fd(a int, b int default 5) returns int as begin return a+b; end^
create function dbl(a int) returns int as begin return a*100; end^
create package pk as begin function dbl(a int) returns int; function q(a int) returns int; procedure p(a int) returns(r int); end^
create package body pk as begin function dbl(a int) returns int as begin return a*2; end
 function q(a int) returns int as begin return dbl(a) + fd(a) + fd(a,1); end
 procedure p(a int) returns(r int) as begin r = fd(dbl(a)); suspend; end end^
commit^
set term ;^
select pk.q(3) from rdb$database; select r from pk.p(4);
select rdb$dependent_name n, rdb$depended_on_name d, rdb$depended_on_type t, rdb$package_name p, rdb$dependent_type y from rdb$dependencies order by 1,2,3;
drop function fd;
QSQL
same "a package's own member hides a plain function" 18 <<'QSQL'
set list on; set term ^;
create function dbl(a int) returns int as begin return a*100; end^
create function oth(a int) returns int as begin return a+1; end^
create package pk as begin function dbl(a int) returns int; function f1(a int) returns int; procedure p1(a int) returns(r int);procedure p2(a int) returns(r int); procedure p3(a int) returns(r int); end^
create package body pk as begin function dbl(a int) returns int as begin return a*2; end
 function f1(a int) returns int as begin return dbl(a); end
 procedure p1(a int) returns(r int) as begin r = dbl(a); suspend; end
 procedure p2(a int) returns(r int) as begin select dbl(:a) from rdb$database into r; suspend; end
 procedure p3(a int) returns(r int) as begin if (dbl(a) = 8) then r = 1; else r = 0; suspend; end
 end^
commit^
set term ;^
select pk.f1(4) from rdb$database; select r from pk.p1(4); select r from pk.p2(4); select r from pk.p3(4); execute procedure pk.p1(4);
QSQL
[ $fail = 0 ] && echo "PASS quotedbody" || echo "FAIL quotedbody"
exit $fail
