create table t1(id int, s varchar(10)); commit; insert into t1 values(1,'a'); insert into t1 values(2,'b'); insert into t1 values(5,'e'); commit;
-- recursive beside another
create view r1 as with recursive n as (select 1 i from rdb$database union all select i+1 from n where i < 5), m as (select id from t1) select n.i, m.id from n join m on m.id = n.i;
create view r2 as with recursive n as (select 1 i from rdb$database union all select i+1 from n where i < 5), m as (select i*2 k from n) select * from m;
create view r3 as with recursive n as (select 1 i from rdb$database union all select i+1 from n where i < 5) select * from (select i*2 k from n) x;
set term ^;
create procedure q1 returns(a int) as begin for with recursive n as (select 1 i from rdb$database union all select i+1 from n where i < 5), m as (select id from t1) select n.i from n join m on m.id = n.i into a do suspend; end^
create procedure q2 returns(a int) as begin for with recursive n as (select 1 i from rdb$database union all select i+1 from n where i < 5) select k from (select i*2 k from n) x into a do suspend; end^
create procedure q3 returns(a int) as begin insert into t1(id) with recursive n as (select 1 i from rdb$database union all select i+1 from n where i < 5) select i from n; for select id from t1 into a do suspend; end^
create procedure q4 returns(a int) as begin for with recursive m as (select id from t1), n as (select 1 i from rdb$database union all select i+1 from n where i < 5) select n.i from n cross join m into a do suspend; end^
create procedure q5 returns(a int, b int) as begin for with recursive n as (select id i, 0 l from t1 union all select n.i+1, n.l+1 from n where n.l < 3) select max(i), l from n group by l into a, b do suspend; end^
set term ;^
commit;
select * from r1; select * from r2; select * from r3; select * from q1; select * from q2; select * from q3; select * from q4; select * from q5;
commit;
set blob all;
select rdb$relation_name as name, rdb$view_blr from rdb$relations where rdb$relation_name starting 'R1' or rdb$relation_name starting 'R2' or rdb$relation_name='R3' order by 1;
select rdb$procedure_name as name, rdb$procedure_blr from rdb$procedures where rdb$procedure_name starting 'Q' order by 1;
