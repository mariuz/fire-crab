create domain dn as int; create domain dc as int check(value>0); create domain dnn as int not null; create domain dd as numeric(9,2) default 5 not null; create domain dt as varchar(10) character set utf8;
create domain ds as smallint check(value<100);
create table t(a int, b dc, k dt not null, c char(3)); insert into t values(1,2,'x','q'); create table n(id int primary key); insert into n values(1); insert into n values(2); insert into n values(-3); create table w(a int, b dc, c dnn); create sequence g; commit;
set term ^;
create procedure p1(a dn, b dc, c dd, e dt, f type of dn, g type of column t.b, h type of column t.k) returns (r dn, s dc, u type of dt, x dd) as declare v dc; declare w dd; begin v=a; r=v; s=b; u=e; x=w+c; suspend; end^
create procedure p2(a dc) returns(r dc) as begin for select id from n where id>=:a order by id into r do suspend; end^
create procedure p3(a int) returns(r dc) as begin for select id from n where id>=:a order by id desc into r do suspend; end^
create procedure p4(a int) returns(r dnn, s dc) as begin if (a=1) then suspend; r=1; s=a; suspend; end^
create procedure p5(a int) returns(r dnn) as begin if (a=1) then r=1; end^
create procedure p6(a int, "b c" dc) returns(r dc) as declare "v w" dc; begin "v w"=a; r="b c"-a; suspend; end^
create procedure p7(a dc) returns(r int) as begin insert into w(a,b,c) values(:a,:a,1); update w set a=a+:a where b=:a; select count(*) from w into r; suspend; end^
create procedure p8(a int) returns(r dc) as begin insert into w(a,c) values(:a,1); r=a; suspend; end^
create procedure p9(a int) returns(r dc) as begin insert into w(a,c) values(:a,1) returning a into r; suspend; end^
create procedure p10(a int) returns(r dc) as begin execute procedure p5(a) returning_values r; r=a; suspend; when any do begin r=77; suspend; end end^
create procedure p11(a int) returns(r dc) as declare c cursor for (select id from n order by id); begin open c; fetch c into r; while (row_count=1) do begin suspend; fetch c into r; end close c; end^
create procedure p12(a int) returns(r ds) as begin r=gen_id(g,a); suspend; end^
create procedure p13(a int) returns(r dc) as begin execute statement ('select cast(? as int) from rdb$database') (a) into r; suspend; end^
create procedure p14(a dc) returns(r int) as begin if (a>3) then begin r=a; suspend; end else for select r from p14(:a-1) into r do suspend; end^
create procedure p15(a int) returns(r int) as begin execute procedure p7(a) returning_values r; suspend; end^
create procedure p16(a int) returns(r dd) as begin suspend; r=a; suspend; r=null; suspend; end^
create procedure p17(a dc=3, b dd=null) returns(r int) as begin r=a+b; suspend; end^
set term ;^ commit;
select * from p1(1,2,3,'x',4,-5,null); select * from p1(-1,2,3,'x',4,5,'z'); select * from p1(1,-2,3,'x',4,5,'z'); select * from p1(1,2,null,'x',4,5,'z'); select * from p1(null,null,3.456,null,null,null,null); select * from p1(1,2,3,'12345678901',1,1,null); execute procedure p1(1,2,3,'x',4,5,null);
select * from p2(1); select * from p2(-1); select * from p3(1); select * from p3(-3);
select * from p4(1); select * from p4(-2); select * from p4(3); execute procedure p5(1); execute procedure p5(2);
select * from p6(1,5); select * from p6(-1,5); select * from p6(1,-5); select * from p6(6,5); execute procedure p6(6,5); execute procedure p6(-1,5);
execute procedure p7(2); execute procedure p7(-2); execute procedure p8(4); execute procedure p8(-4); execute procedure p9(5); execute procedure p9(-5); select * from w order by 1;
execute procedure p10(1); execute procedure p10(-1); execute procedure p10(2); select * from p11(1); execute procedure p12(50); execute procedure p12(60); select gen_id(g,0) from rdb$database;
execute procedure p13(3); execute procedure p13(-3); execute procedure p14(5); execute procedure p14(3); execute procedure p15(3); execute procedure p15(-3); select * from p16(1); execute procedure p17; execute procedure p17(1,2); execute procedure p17(-1,2);
select n.id, p.r from n, p2(n.id) p where n.id>0; select n.id, (select sum(r) from p2(n.id)) from n where n.id>0;
insert into w(a,c) select r,2 from p2(1); insert into w(a,c) select r,2 from p2(-1); select * from w order by 1;
select r from p6(1,-5) union all select r from p2(1); create view v as select r from p2(1); commit; select * from v;
