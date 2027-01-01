create table t1(id int, p int, s varchar(10));commit;
create view b2 as with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9) select z.q from (select i*3 q from n) z;
create view b3 as with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9) select max(z.q) m from (select i*3 q from n) z;
create view b4 as with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9), z as (select i*3 q from n) select max(z.q) m from z;
create view b5 as with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9), z as (select i*3 q, t1.id from n, t1) select z.q+1 m from z;
create view b6 as with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 9), z as (select i*3 q, t1.id from n, t1) select max(z.q+1) m from z where z.q > 3;
commit; set list on; set blob all;
select rdb$relation_name, rdb$view_blr from rdb$relations where rdb$system_flag=0 and rdb$relation_name<>'T1' order by 1;
select rf.rdb$relation_name,f.rdb$computed_blr from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name=rf.rdb$field_source where rf.rdb$system_flag=0 and rf.rdb$relation_name not starting 'T' order by 1, rf.rdb$field_position;
