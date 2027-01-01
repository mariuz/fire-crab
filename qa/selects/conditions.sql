create table t1(id int, p int, s varchar(10)); create table a6(h varchar(10), k varchar(5)); commit;
set term ^;
create procedure l2 returns(a int, b int) as begin for select z.q, 1 from (with recursive n as (select 1 i from t1 union all select i + 1 from n where i < 9) select i * 3 q from n) z into a, b do suspend; end^
create procedure l4 returns(a boolean, b varchar(10)) as begin for select true b, k from a6 union all select h=k, h from a6 where not true into a,b do suspend; end^
set term ;^
create view c4 as select true b, k from a6 union all select h=k, h from a6 where not true;
create view c5 as select true b, k from a6 union all select h='k', h from a6 where not true;
create view c6 as select (h='k') b, h from a6 union select not h=k, h from a6;
commit; set list on; set blob all;
select rdb$procedure_name, rdb$procedure_blr from rdb$procedures where rdb$system_flag=0 order by 1;
select rdb$relation_name, rdb$view_blr from rdb$relations where rdb$relation_name starting 'C' order by 1;
