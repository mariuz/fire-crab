create table t(id int, a int, b int, op char(3)); commit;
insert into t values(1,10,5,'ins'); insert into t values(2,10,7,'upd'); insert into t values(3,20,7,'del'); insert into t values(4,20,null,'ins'); commit;
set term ^;
create procedure q1 returns(x int, y int) as begin for select d.id, dense_rank()over(order by d.a) from (select id, a from t) d into x, y do suspend; end^
create procedure q2 returns(x int, y int) as begin for select d.id, sum(d.c) over (partition by d.a order by d.id) from (select id, a, b + 1 as c from t where id > 1) d order by d.id into x, y do suspend; end^
create procedure q3 returns(x int, y int) as begin for select d.a, rank() over (order by d.s desc) from (select a, sum(b) as s from t group by a) d into x, y do suspend; end^
create procedure q4 returns(x int, y int) as begin for select d.id, count(*) over () + d.rn from (select id, row_number() over (order by b) as rn from t) d where d.id < 4 into x, y do suspend; end^
create procedure q5 returns(x int, y int) as begin for select first 2 d.id, lag(d.c) over (order by d.id) as z from (select id, a * 2 as c from t) d order by z into x, y do suspend; end^
create procedure q7 returns(x int, y int) as begin for select d.id, row_number() over (order by d.id) from (select id from t union all select a from t) d into x, y do suspend; end^
create procedure q8 returns(x int, y int) as begin for with w as (select id, a from t) select w.id, dense_rank()over(order by w.a) from w into x, y do suspend; end^
set term ;^
commit;
select * from q1; select * from q2; select * from q3; select * from q4; select * from q5; select * from q7; select * from q8;
set blob all; set list on;
select rdb$procedure_name, rdb$procedure_blr from rdb$procedures order by rdb$procedure_name;
