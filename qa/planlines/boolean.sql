create table test(id int not null primary key, f01 int, x1 boolean, x2 int);
create index ix1 on test(f01) where not x1;
create index ix2 on test(f01) where x1 = false;
create index ix3 on test(f01) where x2 = 3;
commit;
select rdb$index_name, rdb$condition_source from rdb$indices where rdb$relation_name='TEST';
-- the statements
select 1 from test where not x1;
select 1 from test where x1 = false;
select 1 from test where x2=3;
