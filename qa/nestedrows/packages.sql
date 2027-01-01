create domain dm_int as int; create domain dm_pos as int check(value>0); create table test_1(f01 int); insert into test_1 values(5); insert into test_1 values(8); commit;
set term ^;
create package pk as begin function is_end() returns boolean; function n(a int) returns int; procedure p(i_x int) returns(o_z int); end^
create package body pk as begin
 function n(a int) returns int as begin if (not is_end()) then return a; return case when is_end() then 1 else 2 end; end
 procedure p(i_x int) returns(o_z int) as begin o_z=pk.n(i_x)+pk.n(1)+dbl(3); suspend; end
 function is_end() returns boolean as begin return false; end
end^
create function dbl(a int) returns int as begin return a*2; end^
create package body pk as begin
 function n(a int) returns int as begin if (not is_end()) then return a; return case when is_end() then 1 else 2 end; end
 procedure p(i_x int) returns(o_z int) as begin o_z=pk.n(i_x)+pk.n(1)+dbl(3); suspend; end
 function is_end() returns boolean as begin return false; end
end^
comment on procedure parameter pk.p.i_x is 'in x'^ comment on procedure parameter pk.p.o_z is 'out z'^ comment on function parameter pk.n.a is 'arg a'^ comment on procedure parameter pk.p.nope is 'x'^ comment on function parameter dbl.a is 'plain'^
set term ;^ commit; set list on;
select rdb$parameter_name,cast(rdb$description as varchar(20)) d from rdb$procedure_parameters where rdb$package_name='PK' order by 1; select rdb$function_name,rdb$argument_name,cast(rdb$description as varchar(20)) d from rdb$function_arguments where rdb$system_flag=0 and rdb$argument_name is not null order by 1;
set list off;
set term ^;
recreate package body pk as begin function n(a bigint) returns int as begin return a; end procedure p(i_x int) returns(o_z int) as begin end function is_end() returns boolean as begin return false; end end^
create or alter package body pk as begin function n(a int) returns int as begin return a; end procedure p(i_x int) returns(o_z int) as begin end end^
create or alter package body pk as begin function n(a int) returns int as begin return zz(a); end procedure p(i_x int) returns(o_z int) as begin end end^
create package pz as begin procedure a; procedure a; end^
create or alter package pz as begin function a returns int; function a returns int; end^
recreate package pz as begin procedure a; function a returns int; procedure a; end^
alter package pk as begin procedure a; procedure a; end^
recreate package body nope as begin end^
create domain dx as date check(value between date '01.01.1900' and date '31.12.2100')^ create domain dy as timestamp default timestamp '01.02.2003 10:00' check (value > '1.1.2000')^
create table tdx(a dx)^ insert into tdx values('5.6.2020')^ insert into tdx values('5.6.1820')^ select * from tdx^
