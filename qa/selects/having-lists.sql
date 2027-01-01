create table t1(id int, p int, s varchar(10)); commit;
create view v1 as select p, count(*) c from t1 group by p having count(*) in (1, 2);
create view v2 as select p, count(*) c from t1 group by p having count(*) not in (1, 2);
create view v3 as select p, count(*) c from t1 group by p having max(s) in ('a', 'b') and p in (1,2);
set term ^;
create procedure l1 returns(a int) as begin for select count(*) from t1 having count(*) in (1, 2) into a do suspend; end^
set term ;^
commit; set blob all;
select rdb$relation_name as name, rdb$view_blr from rdb$relations where rdb$view_blr is not null and rdb$system_flag=0 order by 1;
