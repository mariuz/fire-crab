create table t(id int, a int); insert into t values(1,1); commit;
set term ^;
create package p1 as begin function f(a int) returns int; procedure p(a int) returns(r int); end^
create package body p1 as begin
 function h(a int) returns int as begin return a-5; end
 function f(a int) returns int as begin return h(a); end
 procedure q(a int) returns(r int) as begin r=h(a)*2; suspend; end
 procedure p(a int) returns(r int) as begin for select r from q(:a) into r do suspend; end
end^
create package p2 as begin function f(a int) returns int; procedure p(a int) returns(r int); end^
create package body p2 as begin
 function h(a int, b int=3) returns int;
 procedure q(a int) returns(r int);
 function f(a int) returns int as begin return h(a)+h(a,1); end
 procedure p(a int) returns(r int) as begin execute procedure q(a) returning_values r; suspend; end
 function h(a int, b int) returns int as begin return a*b; end
 procedure q(a int) returns(r int) as begin r=a+100; end
end^
create package p4 as begin function f returns int; end^
create package body p4 as begin function g(a int=4) returns int as begin return a; end function f returns int as begin return g(); end end^
set term ;^ commit;
select p1.f(9) from rdb$database; select * from p1.p(9); select p2.f(9) from rdb$database; select * from p2.p(9); select p4.f() from rdb$database;
select p1.h(9) from rdb$database; select * from p1.q(9); execute procedure p1.q(9); update t set a=p1.h(3);
set term ^; create procedure x as declare i int; begin i=p1.h(3); end^ create procedure x as begin execute procedure p1.q(3); end^ execute block as declare i int; begin i=p1.h(3); end^ set term ;^
set list on;
select rdb$package_name,rdb$function_name,rdb$private_flag,rdb$function_id,rdb$valid_blr,rdb$return_argument,rdb$system_flag,rdb$deterministic_flag,rdb$legacy_flag from rdb$functions where rdb$package_name is not null and rdb$system_flag=0 order by rdb$function_id;
select rdb$package_name,rdb$procedure_name,rdb$private_flag,rdb$procedure_id,rdb$valid_blr,rdb$procedure_type,rdb$procedure_inputs,rdb$procedure_outputs from rdb$procedures where rdb$package_name is not null and rdb$system_flag=0 order by rdb$procedure_id;
select rdb$package_name,rdb$function_name,rdb$argument_name,rdb$argument_position,cast(rdb$default_source as varchar(40)) d,rdb$field_source from rdb$function_arguments where rdb$package_name is not null and rdb$system_flag=0 order by 1,2,4;
select rdb$dependent_name,rdb$depended_on_name,rdb$field_name,rdb$dependent_type,rdb$depended_on_type,rdb$package_name from rdb$dependencies order by 1,2,3,4,5,6;
select rdb$user,rdb$relation_name,rdb$privilege,rdb$object_type from rdb$user_privileges where rdb$relation_name in('P1','P2','H','Q','Z') order by 1,2,3;
