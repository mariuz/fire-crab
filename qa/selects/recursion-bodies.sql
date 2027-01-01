create table t1(id int, p int, s varchar(10), d date, n numeric(9,2)); commit; insert into t1 values(1,null,'a', date '2020-01-01', 1.5); insert into t1 values(2,1,'b', date '2020-01-02', 2.5); insert into t1 values(3,2,'c', null, 3.5); insert into t1 values(4,1,'d', date '2021-01-01', 4.5); commit;
set term ^;
create procedure a1 returns(a int, b varchar(50), c int) as begin for with recursive n as (select id, s, 0 l from t1 where p is null union all select t.id, n.s || '/' || t.s, n.l + 1 from n join t1 t on t.p = n.id) select id, s, l from n into a, b, c do suspend; end^
create procedure a2(x int) returns(a int, b date) as begin for with recursive n as (select id, d from t1 where id = :x union all select t.id, t.d from t1 t join n on t.p = n.id where t.n > :x) select n.id, max(n.d) from n group by n.id having count(*) > 0 order by 1 desc into a, b do suspend; end^
create procedure a3 returns(a int, b numeric(12,2)) as declare c cursor for (with recursive n as (select id, n from t1 where p is null union all select t.id, n.n + t.n from t1 t, n where t.p = n.id) select id, n v from n); begin open c; while (1=1) do begin fetch c into a, b; if (row_count = 0) then leave; suspend; end close c; end^
create procedure a4 returns(a int) as begin with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9) select sum(i) from n into a; suspend; select max(z.q) from (with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9) select i*3 q from n) z into a; suspend; end^
create procedure a5 returns(a int, b int) as begin for with m as (select id, p from t1), k as (select m.id, x.c from m left join (select p, count(*) c from t1 group by p) x on x.p = m.id) select id, coalesce(c, 0) from k order by id into a, b do suspend; end^
create procedure a6 returns(a int, b int) as begin for select x.a, y.b from (select id a from (select id, p from t1 where p is not null) q) x join (select first 2 id b from t1 order by id desc) y on y.b > x.a order by 1, 2 into a, b do suspend; end^
create function f1(k int) returns int as declare r int; begin r = (select count(*) from (select distinct p from (select p from t1 where id < :k) z) w); return r; end^
create trigger tr1 for t1 before insert as begin with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 5) select count(*) from n into new.p; end^
set term ;^
commit;
select * from a1; select * from a2(1); select * from a3; select * from a4; select * from a5; select * from a6; select f1(4) from rdb$database; insert into t1(id) values (9) returning p;
set list on; set blob all;
select rdb$procedure_name, rdb$procedure_blr from rdb$procedures where rdb$system_flag=0 order by 1;
select rdb$function_name, rdb$function_blr from rdb$functions where rdb$system_flag=0 order by 1;
select rdb$trigger_name, rdb$trigger_blr from rdb$triggers where rdb$trigger_name='TR1';
