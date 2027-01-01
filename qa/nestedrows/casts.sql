create domain dm_int as int; create domain dm_pos as int check(value>0); create table test_1(f01 int); insert into test_1 values(5); insert into test_1 values(8); commit;
set term ^;
create procedure e1(a int,b int) returns(x int,y double precision) as begin x=a; y=b; suspend; end^
create procedure e2 returns(x int,y double precision) as begin execute procedure e1(1,2) returning_values (x,y); suspend; end^
create procedure e3 returns(x int,y double precision) as begin execute procedure e1(1,2) returning_values (:x,:y); suspend; end^
select * from e2^ select * from e3^
create procedure s1 returns(n rdb$field_name, u rdb$user) as begin n='bar'; u=current_user; suspend; end^
select * from s1^
create trigger tr1 active before alter role as declare c rdb$field_name; begin c = rdb$get_context('DDL_TRIGGER','OBJECT_NAME'); end^
create or alter procedure o1 returns(m int) as declare procedure inn returns(m int) as begin select max(f01) from test_1 into m; suspend; end begin select m from inn into m; suspend; end^
select * from o1^
create procedure o2 returns(m int) as declare procedure inn returns(m int) as begin m=1; suspend; m=2; suspend; end begin for select m from inn into m do suspend; for select i.m from inn as i order by 1 desc into m do suspend; end^
select * from o2^
create procedure c1(i type of dm_int) returns(o type of dm_int) as declare v type of dm_int; begin v=cast(i as type of dm_int); o=v+cast('4' as type of dm_pos)+cast('5' as type of column test_1.f01); suspend; end^
select * from c1(3)^
create procedure c2(i int) returns(o int) as begin o=cast(i as dm_int)+cast(i as dm_pos); suspend; end^
select * from c2(3)^ select * from c2(-3)^
create domain dm_nn as varchar(5) default 'x' not null^
create procedure c3(i varchar(9)) returns(o varchar(9), p varchar(99)) as begin o=cast(i as dm_nn)||'!'; suspend; o=cast(null as type of dm_nn); suspend; o=cast(null as dm_nn); suspend; when any do begin p=gdscode; suspend; end end^
select * from c3('ab')^ select * from c3('abcdefgh')^
create procedure c4 returns(o int) as begin for select cast(f01-5 as dm_pos) from test_1 order by f01 desc into o do suspend; end^
select * from c4^
