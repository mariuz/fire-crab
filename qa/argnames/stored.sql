set term ^;
create procedure p(a int, b int = 5) returns(r int) as begin r=a*100+b; suspend; end^
create function f(a int, b int = 7) returns int as begin return a*10+b; end^
set term ;^
create table t(id int, a int default 3); commit; insert into t values (1, 2);
create view w1 as select f(3, 1) x, p.r from p(2);
create view w2(x, r) as select f(3, 1), p.r from p(2);
create view w3 as select p.r from p(a => 2);
create view w4 as select f(b => 1, a => 3) x from rdb$database;
create view w5 as select id from t where f(b => a, a => id) = 12;
create view w6 as select t.id, p.r from t join p(b => t.id, a => t.a) p on p.r > 0;
select * from w1; select * from w2; select * from w3; select * from w4; select * from w5; select * from w6;
insert into t(id, a) values (f(b => 1, a => 2), default); update t set a = f(a => a), id = default where id = 21; select * from t;
set term ^;
create function rr(a int, b int = 2) returns int as begin if (a <= 0) then return b; return rr(b => b + 1, a => a - 1); end^
create package pk as begin function g(a int, b int = 4) returns int; procedure q(a int = 1, b int = 2) returns (r int); end^
create package body pk as begin
 function h(z int, y int) returns int as begin return z - y; end
 function g(a int, b int) returns int as begin return a * 10 + b; end
 procedure q(a int, b int) returns (r int) as begin r = g(b => a, a => b); suspend; r = pk.g(a => 2); suspend; end
end^
set term ;^
select rr(b => 4, a => 3) from rdb$database; select * from pk.q; select * from pk.q(b => 7);
select rdb$dependent_name, rdb$depended_on_name, rdb$field_name, rdb$depended_on_type from rdb$dependencies where rdb$dependent_name not starting 'RDB$' order by 1,2,3;
create view x2 as select z.r from (select r from p(a => 4)) z;
set blob all; set list on;
select rdb$view_name, rdb$relation_name, rdb$context_name, rdb$view_context, rdb$context_type, rdb$package_name from rdb$view_relations order by 1,3;
select rdb$view_blr from rdb$relations where rdb$view_blr is not null order by rdb$relation_name;
select rdb$function_blr from rdb$functions where rdb$function_name = 'RR';
