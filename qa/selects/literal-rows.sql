select 9999999999999999999999 from rdb$database;
select -170141183460469231731687303715884105728 from rdb$database;
select 1 from rdb$database where true;
select 1e999, -1e999, 1e161/1e-161, 1e400 from rdb$database;
create table b4(c bigint check(c >= -268435456)); commit; insert into b4 values(1); insert into b4 values(-268435457);
create table e1(a int, id2 computed by (170141183460469231731687303715884105727 - a)); insert into e1 values(5); select * from e1;
set term ^; create procedure p returns(a double precision) as begin a = -1.5e3; suspend; end^ set term ;^ commit; set blob all; select rdb$procedure_blr from rdb$procedures where rdb$procedure_name='P';
