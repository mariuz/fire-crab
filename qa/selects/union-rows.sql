create table t1(id int, s varchar(10), n numeric(10,2)); create table t2(id int, s varchar(20), n numeric(18,2)); create table t3(id bigint, s char(5)); commit;
insert into t1 values(1,'a',1.5); insert into t1 values(4,'d',2.5); insert into t2 values(2,'b', 3.25); insert into t3 values(3,'c'); commit;
create view w1 as select sum(n) as s, max(s) m, count(*) c from t1 union all select n, s, id from t2;
create view w2 as select row_number() over(order by id) r, s from t1 union all select id, s from t3;
create view w3 as select a.id, b.s from t1 a, t2 b union select x.id, x.s from (select id, s from t3) x;
create view w4 as select (select max(id) from t2) as q, s from t1 union all select id, s from t3;
create view w5 as select sum(id) s from t1 group by t1.s having count(*) > 0 union select 5 from rdb$database;
create view w6 as select a.s, count(*)*2 c from t1 a left join t2 b on a.id=b.id where a.id in (select id from t1) group by a.s union all select s, 1 from t3 where id > (select min(id) from t1);
create view w7 as select distinct a.s from t1 a join t2 b on 1=1 union all select first 1 s from t3;
commit;
set count on; select * from w1; select * from w2; select * from w3; select * from w4; select * from w5; select * from w6; select * from w7; set count off;
set term ^;
create procedure p1 returns(a bigint, b varchar(20)) as begin for select count(*), max(s) from t1 union all select id, s from t3 order by 1 desc into a, b do suspend; end^
create procedure p2 returns(a bigint, b varchar(20)) as begin for select a.id, b.s from t1 a join t2 b on b.id > a.id union select id, s from t3 order by 2 rows 1 to 3 into :a, :b do suspend; for select id, s from t3 into a, b do suspend; end^
create procedure p3 returns(a bigint, b varchar(20)) as begin insert into t3 select max(id), 'z' from t1 union all select a.id, 'y' from t1 a cross join t2 b; for select id, s from t3 into a, b do suspend; end^
create procedure p4 returns(a bigint) as declare x int = 2; begin for select count(*) from t1 where id > :x union all select x.i from (select id i from t2 where id < :x + 5) x into a do begin suspend; for select id from t3 into a do suspend; end end^
set term ;^
commit;
select * from p1; select * from p2; select * from p3; select * from p4;
set blob all;
select rdb$relation_name as name, rdb$view_blr from rdb$relations where rdb$relation_name starting 'W' order by 1;
select rdb$procedure_name as name, rdb$procedure_blr from rdb$procedures where rdb$procedure_name starting 'P' order by 1;
