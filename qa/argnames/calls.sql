create table t(id int, a int); insert into t values(1,10); insert into t values(2,20); commit;
set term ^;
create procedure p(a int, b int = 5, c varchar(10) = 'x') returns(r int, s varchar(20)) as begin r=a*100+b; s=c; suspend; end^
create function f(a int, b int = 7) returns int as begin return a*10+b; end^
create package k as begin procedure q(a int = 1, b int = 2) returns(r int); function g(a int = 3, b int = 4) returns int; end^
create package body k as begin procedure q(a int, b int) returns(r int) as begin r=a*10+b; suspend; end function g(a int, b int) returns int as begin return a*10+b; end end^
set term ;^
commit;
select * from p(1);
select * from p(a => 1);
select * from p(1, default, 'z');
select * from p(1, c => 'z');
select * from p(c => 'q', a => 3);
select * from p(b => 2, a => default);
select * from p(b => 2);
select * from p(a => 1, a => 2);
select * from p(a => 1, zz => 2);
select * from p(a => 1, 2);
select * from p(default);
select * from k.q;
select * from k.q(b => 9);
select * from k.q(default, 8);
execute procedure p(1, default, 'w');
execute procedure p(c => 'e', a => 4);
execute procedure p(b => 1);
execute procedure k.q(b => 3);
select f(1), f(a => 1), f(b => 1, a => 2), f(1, default), f(2, b => 3) from rdb$database;
select f(b => 1) from rdb$database;
select f(a => 1, x => 1) from rdb$database;
select k.g(), k.g(b => 1), k.g(default, 9) from rdb$database;
select t.id, p.r from t, p(a => t.a) p;
select t.id, p.r from t left join p(b => t.id, a => t.a) p on 1=1;
set term ^;
execute block returns(x int, y varchar(20)) as begin for select r, s from p(c => 'bl', a => 7) into x, y do suspend; execute procedure p(a => 8, c => 'ep') returning_values x, y; suspend; x = f(b => 2, a => 1); suspend; x = f(1, default); suspend; end^
create procedure u returns(x int) as begin for select r from p(a => 9) into x do suspend; select r from p(1, default, 'a') into x; suspend; x = k.g(b => 5); suspend; execute procedure k.q(b => 6) returning_values x; suspend; end^
set term ;^
commit;
select * from u;
select rdb$depended_on_name, rdb$field_name, rdb$depended_on_type from rdb$dependencies where rdb$dependent_name='U' order by 1,2;
