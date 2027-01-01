create table t1(id int, p int, s varchar(10)); commit;
set term ^;
create trigger tr3 for t1 before insert as begin select count(*), 'x' from t1 into new.p, :new.s; end^
create trigger tr4 for t1 before insert as begin select count(*) from t1 into :new.p; insert into t1(id) values (5) returning id into new.p; end^
create trigger tr5 for t1 before insert as declare c cursor for (select id from t1); begin open c; fetch c into new.p; close c; execute statement 'select 1 from rdb$database' into new.p; for select id from t1 into new.p do begin end end^
create trigger tr6 for t1 before insert as begin with recursive n as (select 1 i from rdb$database union all select i + 1 from n where i < 5) select count(*) from n into new.p; :new.p = :new.p + 1; end^
create procedure pp returns (a int) as begin a = 3; end^
create trigger tr7 for t1 before insert as begin execute procedure pp returning_values new.p; end^
set term ;^
commit; set list on; set blob all;
select rdb$trigger_name, rdb$trigger_blr from rdb$triggers where rdb$system_flag=0 order by 1;
