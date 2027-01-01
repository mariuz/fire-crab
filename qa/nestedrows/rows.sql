create table test_1(f01 int); commit;
set term ^;
create trigger tr1 active before alter role as declare c int; begin c=1; end^
create trigger tr2 before alter role as declare c varchar(99); begin c = rdb$get_context('DDL_TRIGGER','OBJECT_NAME'); end^
create trigger tr3 before create table or alter role as declare c rdb$field_name; begin c='a'; end^
create trigger tr4 before create table as declare c rdb$field_name; begin c = rdb$get_context('DDL_TRIGGER','OBJECT_NAME'); end^
create trigger tr5 before create table as declare c varchar(99); begin c = rdb$get_context('DDL_TRIGGER','OBJECT_NAME'); end^
create procedure o1 returns(m int) as declare procedure inn returns(m int) as begin m=1; suspend; end begin select m from inn into m; suspend; end^
create procedure o2 returns(m int) as declare procedure inn(a int, b int=3) returns(m int, k int) as begin m=a; k=b; suspend; end begin for select i.m from inn(2) as i where i.k>1 order by 1 desc into m do suspend; end^
create procedure o3 returns(m int) as declare procedure inn(a int) returns(m int) as begin m=a; suspend; end begin for select i.m from test_1 t join inn(t.f01) i on 1=1 into m do suspend; end^
set term ;^ commit; set list on;
select rdb$procedure_name, cast(rdb$procedure_blr as varchar(1500) character set octets) h from rdb$procedures where rdb$procedure_name starting 'O' order by 1;
select rdb$trigger_name, rdb$trigger_type from rdb$triggers where rdb$trigger_name starting 'TR' order by 1;
set list off;
create table t2(id int, s varchar(10)); insert into t2 values(1,'a'); insert into t2 values(2,'b'); insert into t2 values(3,'c'); insert into test_1 values(2); insert into test_1 values(3); commit;
set term ^;
create procedure q1 returns(m int, s varchar(20)) as declare procedure inn(a int, b int=3) returns(m int, s varchar(10)) as begin for select id,s from t2 where id between :a and :b order by id into m,s do suspend; end
 declare v int;
 begin select count(*) from inn(2) into m; s='count'; suspend;
 for select m,s from inn(1) order by m desc into m,s do suspend;
 for select t.f01, x.s from test_1 t join inn(t.f01, t.f01) x on x.m=t.f01 order by 1 into m,s do suspend;
 for select t.f01, x.s from test_1 t left join inn(3) x on x.m=t.f01 order by 1 into m,s do suspend;
 select max(m) from inn(1,2) into m; s='max'; suspend;
 m=(select sum(z.m) from inn(1) z where z.s<>'a'); s='sum'; suspend;
 if (exists(select 1 from inn(9,10))) then s='yes'; else s='no'; suspend;
 for select m, 'cur' k from inn(1) as cursor c do begin m=c.m; s='cur'; suspend; end
 for select inn.m, inn.s from inn(2) where inn.m=2 into m,s do suspend;
 end^
select * from q1^
create procedure q2(n int) returns(m int) as declare procedure a(n int) returns(m int) as begin while (n>0) do begin m=n; suspend; n=n-1; end end
 declare procedure b(n int) returns(m int) as begin for select m from a(:n) into m do begin m=m*10; suspend; end end
 begin for select m from b(:n) into m do suspend; for select first 2 m from b(:n) into m do suspend; execute procedure b(:n) returning_values m; suspend; end^
select * from q2(3)^
execute block returns(m int) as declare procedure a(n int) returns(m int) as begin m=n; suspend; m=n+1; suspend; end begin for select m from a(7) into m do suspend; end^
set term ;^ commit; set list on; 
select rdb$procedure_name, cast(rdb$procedure_blr as varchar(8000) character set octets) h from rdb$procedures where rdb$procedure_name starting 'Q' order by 1;
select rdb$dependent_name,rdb$depended_on_name,rdb$field_name from rdb$dependencies where rdb$dependent_name starting 'Q' or rdb$dependent_name starting 'O' order by 1,2,3;
