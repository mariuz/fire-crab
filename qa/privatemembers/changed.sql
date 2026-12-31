create table t(id int); commit;
set term ^;
create package p1 as begin function f(a int) returns int; procedure p(a int) returns(r int); end^
create package body p1 as begin
 function h(a int) returns int as begin return a-5; end
 function f(a int) returns int as begin return h(a); end
 procedure q(a int) returns(r int) as begin r=h(a)*2; suspend; end
 procedure p(a int) returns(r int) as begin for select r from q(:a) into r do suspend; end
end^
set term ;^ commit; set list on;
drop package body p1; commit;
select rdb$function_name,rdb$private_flag from rdb$functions where rdb$package_name='P1';
select rdb$procedure_name,rdb$private_flag from rdb$procedures where rdb$package_name='P1';
select count(*) from rdb$function_arguments where rdb$package_name='P1'; select count(*) from rdb$fields where rdb$system_flag=0;
select count(*) from rdb$dependencies where rdb$dependent_name='P1';
set term ^;
create package body p1 as begin
 function g(a int, b int = 2) returns int as begin return a*b; end
 function f(a int) returns int as begin return g(a)+g(a,3); end
 procedure p(a int) returns(r int) as begin r=g(a); insert into t values(:r); end
end^
set term ;^ commit;
select rdb$function_name,rdb$private_flag,rdb$function_id from rdb$functions where rdb$package_name='P1' order by 3;
select rdb$procedure_name,rdb$private_flag,rdb$procedure_id from rdb$procedures where rdb$package_name='P1' order by 3;
select p1.f(9) from rdb$database; execute procedure p1.p(4); select * from t;
drop package p1; commit;
select count(*) from rdb$functions where rdb$package_name='P1'; select count(*) from rdb$fields where rdb$system_flag=0;
