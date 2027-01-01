create table lg(e varchar(60), n varchar(60)); commit;
set term ^;
create procedure a1(a double precision = 1.5e2) returns(x double precision) as begin x=a; suspend; end^ select * from a1^
create procedure a2(b numeric(18,2) = 1234567890123456.12) returns(x numeric(18,2)) as begin x=b; suspend; end^ select * from a2^
create procedure a3(b date = '1.2.2020') returns(x date) as begin x=b; suspend; end^ select * from a3^
create procedure a4(b date = date '2020-02-03') returns(x date) as begin x=b; suspend; end^ select * from a4^
create procedure a5(b numeric(5,2) = -1.25) returns(x numeric(5,2)) as begin x=b; suspend; end^ select * from a5^
create procedure a6(b bigint = 12345678901) returns(x bigint) as begin x=b; suspend; end^ select * from a6^
create procedure a7(b timestamp = 'now') returns(x int) as begin x=extract(year from b)/3000; suspend; end^ select * from a7^
create procedure a8(b double precision = 5) returns(x double precision) as begin x=b/2; suspend; end^ select * from a8^
create trigger dt after any ddl statement as declare a varchar(50); begin a=rdb$get_context('DDL_TRIGGER','EVENT_TYPE'); insert into lg values(:a, rdb$get_context('DDL_TRIGGER','OBJECT_NAME'));  insert into lg values(rdb$get_context('DDL_TRIGGER','EVENT_TYPE')||'-'||rdb$get_context('DDL_TRIGGER','OBJECT_TYPE'), rdb$get_context('DDL_TRIGGER','DDL_EVENT')); end^ commit^
create table b1(z int)^ drop table b1^ commit^
select * from lg^
create procedure n1 returns(x double precision,y bigint,z numeric(9,3)) as declare procedure i(a double precision=2.5e0,b bigint=-99999999999,c numeric(9,3)=-0.125) returns(x double precision,y bigint,z numeric(9,3)) as begin x=a;y=b;z=c;suspend; end begin execute procedure i returning_values x,y,z; suspend; for select x,y,z from i(1) into x,y,z do suspend; end^ select * from n1^
create table cx(k varchar(20), v varchar(60))^ commit^
create trigger d2 before any ddl statement as begin insert into cx values('S', rdb$get_context('DDL_TRIGGER','SCHEMA_NAME')); insert into cx values('O', rdb$get_context('DDL_TRIGGER','OLD_OBJECT_NAME')||'>'||rdb$get_context('DDL_TRIGGER','NEW_OBJECT_NAME')); insert into cx values(rdb$get_context('DDL_TRIGGER','OBJECT_NAME'),rdb$get_context('DDL_TRIGGER','DDL_EVENT')); end^ commit^
create domain dm int^ alter domain dm to dn^ create role rx^ drop role rx^ create table c1(a int)^ alter table c1 alter a to b^ create index i1 on c1(b)^ alter index i1 inactive^ create mapping mm using plugin srp from any user to user^ drop mapping mm^ create collation co for utf8 from unicode^ drop collation co^ create exception e1 'x'^ alter character set utf8 set default collation unicode^ create sequence s1^ alter sequence s1 restart with 5^ alter sequence s1 increment by 2^ commit^
select * from cx^
select rdb$get_context('DDL_TRIGGER','EVENT_TYPE') from rdb$database^
create trigger d3 before alter sequence as begin exception e1; end^ commit^
alter sequence s1 restart with 7^ set generator s1 to 4^ alter domain dn set default 5^ alter domain dn drop default^
create or alter trigger tn for c1 before insert as begin end^
select rdb$get_context('DDL_TRIGGER','NOPE') from rdb$database^
create table r2(a int)^
select * from cx^ select * from lg^
