set term ^;
create procedure f1(a int = 0xFF) returns(r int) as begin r=a;  suspend; end^
create procedure f2(b varchar(10) = q'[a'b]') returns(s varchar(10)) as begin s=b; suspend; end^
create procedure f3(c decfloat = 1e999) returns(t decfloat) as begin t=c; suspend; end^
create procedure f4(c int128 = -170141183460469231731687303715884105728) returns(t int128) as begin t=c; suspend; end^
set term ;^
create table e1(a int128, id2 computed by (170141183460469231731687303715884105727 - a));
commit; insert into e1 values(5); insert into e1 default values;  select * from e1;
select * from f1; select * from f2; select * from f3; select * from f4; select * from f1(2);
create table b4(c bigint check(c >= 0xF0000000)); commit; insert into b4 values(1); insert into b4 values(-268435457);
create table b2(c varchar(10) check(c <> q'[a'b]')); commit; insert into b2 values('1'); insert into b2 values('a''b');
commit; set blob all;
select rdb$relation_name as name, rdb$view_blr from rdb$relations where rdb$view_blr is not null and rdb$system_flag=0 order by 1;
