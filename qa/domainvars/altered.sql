create domain dc as int check(value>0); create domain dz as int; create table n(id int); insert into n values(1); insert into n values(2); commit;
set term ^; create function f1(a dc) returns int as begin return a; end^ create function f2(a int) returns dz as declare v dz; begin v=a; return v; end^
create procedure p(a dc) returns(r dz) as declare v dz; begin r=v; suspend; r=a; suspend; end^ set term ;^ commit;
select f1(3),f2(-3) from rdb$database; select f1(-3) from rdb$database; select * from p(1);
alter domain dc drop constraint; commit; select f1(-3) from rdb$database; select * from p(-1);
alter domain dc add check(value>100); commit; select f1(3) from rdb$database; select f1(300) from rdb$database; select * from p(3); select * from p(300); select sum(f1(id+100)) from n; select sum(f1(id)) from n;
alter domain dc type bigint; commit; select f1(200) from rdb$database; 
alter domain dz set default 8; alter domain dz set not null; commit; select f2(null) from rdb$database; select f2(4) from rdb$database; select * from p(300);
alter domain dz drop not null; alter domain dz drop default; alter domain dz add check(value<>7); commit; select f2(7) from rdb$database; select f2(null) from rdb$database; select * from p(300);
alter domain dz to dy; commit; select f2(7) from rdb$database; select f2(6) from rdb$database;
