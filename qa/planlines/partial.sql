create table test(id int not null primary key, f01 int, f02 int, x1 boolean, x2 boolean);
create index test_f01_id on test(f01, id);
create index test_f02_only on test(f02);
create index ix1 on test(f01) where not x1;
create view v_test as select b.* from test b where f01 = 18 and id <= 5 order by id desc rows 1;
commit;
-- the statements
select count(*) from (select * from test where f01 = 1 and f02=0 order by f01, id);
select count(*) from (select * from test -- hello
 where f01 = 1 and f02=0 order by f01, id);
select * from test where f01 is null and f02=0 order by f01, id;
select * from test where f01 = 1 and f02=0 order by f01, id;
select 1 from test where not x1;
select 1 from test where x1 <> true;
select 1 from test where not true = x1;
select 1 from rdb$relations where rdb$db_key = cast('1234' as char(8) character set octets);
select 1 from rdb$relations where rdb$db_key = ? and rdb$relation_id = 0;
select 1 from rdb$relations where rdb$db_key in (?, ?);
select 1 from rdb$relations where rdb$db_key > ?;
select 1 from rdb$relations where rdb$db_key = ? and rdb$relation_name = 'RDB$RELATIONS';
select * from v_test;
select id from test where id = 1 plan (test natural);
select id from test t where t.id = 1 plan (t natural);
