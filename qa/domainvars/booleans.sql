create domain d1 as boolean check(value);
create domain d2 as boolean check(not value);
create domain d3 as boolean check(value or value is null);
create domain d4 as boolean check(value is true);
create domain d6 as boolean check(value is not unknown and value<>false);
create domain d7 as boolean check(value=true);
create table t2(x boolean check(x), y boolean, check(x and not y)); commit;
set list on; select rdb$field_name,cast(rdb$validation_blr as varchar(200) character set octets) h from rdb$fields where rdb$field_name starting 'D' order by 1;
select rdb$trigger_name, cast(rdb$trigger_blr as varchar(300) character set octets) h from rdb$triggers where rdb$relation_name='T2' order by 1;
create table t(a d1,b d2,c d3, x boolean check(x), y boolean, check(x and not y));
insert into t values(true,false,null,true,false); insert into t values(false,false,null,true,false); insert into t values(true,true,null,true,false); insert into t values(true,false,false,true,false); insert into t values(true,false,true,false,false); insert into t values(true,false,true,true,true); insert into t values(null,null,true,null,null); commit;
select * from t;
set term ^;
create procedure p(a d1, b d2 = false) returns(r d3) as declare i d4 = true; begin r=a and not b; suspend; i=b; end^
create function f(a d1) returns boolean as begin return a; end^
set term ;^ commit;
select * from p(true); select * from p(true,true); select * from p(false); select f(true) from rdb$database; select f(null) from rdb$database;
select x from t where f(x) is true; select x from t where f(x) is not true; select count(*) from t where f(x) is unknown;
