create table t(id int, a int); commit;
set term ^;
create procedure p(a int, b int = 5) returns(r int) as begin r=a*100+b; suspend; end^
create function f(a int, b int = 7) returns int as begin return a*10+b; end^
create procedure e1 returns(x int) as begin select r from p(b => 1) into x; suspend; end^
create procedure e2 returns(x int) as begin select r from p(a => 1, zz => 1) into x; suspend; end^
create procedure e3 returns(x int) as begin
  x = f(a => 1, a => 2); suspend; end^
create procedure e4 returns(x int) as begin
  execute procedure p(default) returning_values x; suspend; end^
create procedure e5 returns(x int) as begin x = f(1, zz => 2); end^
create view v1 as select f(b => 1) x from rdb$database^
create view v2 as select f(b => 1, a => 3) x, p.r from p(a => 2)^
create trigger tr for t before insert as begin new.a = f(a => new.id); end^
create procedure s1 returns(x int) as
declare procedure sp(a int, b int = 3) returns(r int) as begin r = a*10+b; suspend; end
declare function sf(a int, b int = 3) returns int as begin return a*10+b; end
begin
 execute procedure sp(b => 1, a => 2) returning_values x; suspend;
 execute procedure sp(1, default) returning_values x; suspend;
 x = sf(a => 4); suspend;
 x = sf(4, b => 2); suspend;
 x = sf(4, default); suspend;
 select r from sp(a => 6) into x; suspend;
end^
set term ;^
commit;
select * from v2; insert into t(id) values(5) returning a; select * from s1;
select rdb$dependent_name, rdb$depended_on_name, rdb$field_name, rdb$depended_on_type from rdb$dependencies where rdb$dependent_name not starting 'RDB$' order by 1,2,3;
set blob all; set list on;
select rdb$view_blr from rdb$relations where rdb$relation_name='V2';
select rdb$procedure_blr from rdb$procedures where rdb$procedure_name='S1';
