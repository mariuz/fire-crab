create table t1(id int, s varchar(10), n numeric(10,2)); create table t2(id int, s varchar(20), n numeric(18,2)); create table t3(id bigint, s char(5)); commit;
insert into t1 values(1,'a',1.5); insert into t1 values(4,'d',2.5); insert into t2 values(2,'b', 3.25); insert into t3 values(3,'c'); commit;
create view z1 as select a.s, count(*)*2 c from t1 a  group by a.s union all select s, 1 from t3;
create view z2 as select a.s, count(*) c from t1 a where a.id in (select id from t1) group by a.s union all select s, 1 from t3 where id > (select min(id) from t1);
create view z3 as select a.s, count(*)*2 c from t1 a where a.id in (select id from t1) group by a.s union all select s, 1 from t3;
create view z4 as select a.s, count(*)*2 c from t1 a where a.id in (select id from t1) group by a.s;
create view z5 as select a.s, count(*)*2 c from t1 a, t2 b where a.id in (select id from t1) group by a.s;
commit; set blob all; select rdb$relation_name as name, rdb$view_blr from rdb$relations where rdb$relation_name starting 'Z' order by 1;
