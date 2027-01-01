create table test_1(f01 int); insert into test_1 values(5); commit;
create domain d2 as boolean;
set term ^;
create or alter procedure o1 returns(m int) as declare procedure inn returns(m int) as begin select max(f01) from test_1 into m; suspend; end begin select m from inn into m; suspend; end^
create procedure o2 returns(m int) as declare procedure inn returns(m int) as begin select max(f01) from test_1 into m; suspend; end begin select m from inn into m; suspend; end^
create or alter procedure o3 returns(m int) as declare procedure inn returns(m int) as begin m=1; suspend; end begin select m from inn into m; suspend; end^
select * from o1^ select * from o2^ select * from o3^
create procedure p1(b boolean = false) returns(r boolean) as begin r=b; suspend; end^ select * from p1^ select * from p1(true)^
create procedure p2(b d2 = true) returns(r boolean) as begin r=b; suspend; end^ select * from p2^ execute procedure p2^
create procedure p3 returns(r boolean) as begin execute procedure p1 returning_values r; suspend; execute procedure p2 returning_values r; suspend; end^ select * from p3^
create function g(b boolean = true) returns boolean as begin return b; end^ select g() from rdb$database^
create procedure w1(a double precision = 1.5e2, b numeric(38,2) = 1234567890123456.12, c date = '1.2.2020', d varchar(5) = 'x', e int = -3, f numeric(5,2)=-1.25) returns(x double precision, y numeric(38,2), z date, w varchar(5), v int, u numeric(5,2)) as begin x=a;y=b;z=c;w=d;v=e;u=f; suspend; end^
select * from w1^ select * from w1(2)^ select * from w1(2,3)^ execute procedure w1^
create procedure w2 returns(x double precision) as declare y numeric(38,2); declare z date; declare w varchar(5); declare v int; declare u numeric(5,2); begin execute procedure w1 returning_values x,y,z,w,v,u; suspend; end^ select * from w2^
create table lg(e varchar(60), n varchar(60))^ commit^
create trigger dt after any ddl statement as begin insert into lg values(rdb$get_context('DDL_TRIGGER','EVENT_TYPE')||' '||rdb$get_context('DDL_TRIGGER','OBJECT_TYPE'), rdb$get_context('DDL_TRIGGER','OBJECT_NAME')); end^ commit^
create or alter procedure o1 returns(m int) as begin m=1; suspend; end^ create or alter procedure o9 returns(m int) as begin m=1; suspend; end^
create or alter function g(b boolean = true) returns boolean as begin return b; end^ create or alter function g9 returns int as begin return 1; end^
create or alter exception ex 'a'^ create or alter exception ex 'b'^
create or alter trigger tt for test_1 before insert as begin end^ create or alter trigger tt for test_1 before insert as begin end^
create or alter package pp as begin procedure p; end^ create or alter package pp as begin procedure p; end^ create or alter package body pp as begin procedure p as begin end end^
comment on table test_1 is 'x'^ comment on procedure parameter o1.m is 'y'^ grant select on test_1 to public^ revoke select on test_1 from public^ grant execute on procedure o1 to public^ create role rr^ alter role rr set system privileges to use_gfix_utility^ grant rr to public^ create sequence sq^ commit^
create or alter sequence sq9 start with 3^ create or alter sequence sq9 increment by 2^
create or alter view vv as select f01 from test_1^ create or alter view vv as select f01 q from test_1^ recreate view vv as select f01 from test_1^ alter table test_1 add z int^ create index ix on test_1(z)^ drop index ix^ commit^
select * from lg^
