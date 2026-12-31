create domain dn as int; create domain dc as int check(value>0); create domain dnn as int not null; create domain dcn as int check(value is not null);
create domain dv as varchar(5) not null; create domain dl as varchar(5) check (value in ('a','b') or value is null); create domain ddt as date check(value>date '2000-01-01');
create domain dn2 as numeric(9,2) check(value<10); create domain ddf as int default -5 check(value>0); create domain dfl as double precision check(value<10);
create domain dsm as smallint check (value between 1 and 10 and value<>5); create domain dch as char(4) check(value<>'abc'); create domain dd as numeric(9,2) default 5 not null;
create domain dts as timestamp check(value<timestamp '2030-01-01 00:00:00'); create domain dtu as varchar(6) character set utf8 check(char_length(value)<4);
create table t(a int, b dc, k dv, c char(3)); insert into t values(1,2,'x','q'); create table n(id int primary key); insert into n values(1); insert into n values(2); insert into n values(3); commit;
set term ^;
create function f0(a int) returns int as begin return 10/a; end^
create function f1(a dc) returns dn as begin return a*2; end^
create function f2(a int) returns dc as begin return a; end^
create function f3(a varchar(20)) returns dl as declare z dl; begin z=a; return z; end^
create function f4(a int not null) returns int as begin return a; end^
create function f5(a type of column t.c) returns varchar(20) as begin return a||'|'; end^
create function f6(a int) returns dsm as declare v dsm; begin v=a; return v; end^
create function f7(a int) returns dnn as begin if (a=1) then return a; end^
create function f8(a int) returns int as declare v dnn; begin if (a=1) then v=1; return v; end^
create function f9(a int) returns int as declare v dcn; begin if (a=1) then v=1; return v; end^
create function f11(a int) returns int as declare v ddf; begin if (a=1) then return 1; return v; end^
create function f12(a int) returns int as declare v ddf; begin if (a=1) then return 1; v=v+a; return v; end^
create function f13(a dv) returns int as begin return char_length(a); end^
create function f14(a ddt) returns date as begin return a+1; end^
create function f15(a dn2) returns numeric(9,3) as begin return a; end^
create function f16(a dfl) returns double precision as begin return a; end^
create function f17(a type of dc, b type of column t.b, c type of column t.k) returns varchar(30) as begin return a||b||coalesce(c,'none'); end^
create function f18(a int) returns int as declare v dc; begin select :a from rdb$database into v; return v; end^
create function f19(a int) returns int as declare v dc; begin for select :a from rdb$database into v do begin end return v; end^
create function f20(a int) returns numeric(9,2) as declare w dd; begin w=w+a; return w; end^
create function f21(a dts) returns timestamp as begin return a; end^
create function f23(a dtu) returns int as declare v dtu; begin v=a||'x'; return octet_length(v); end^
create function a1(a numeric(12,5)) returns int as declare v dn2=1; begin v=a; return 1; when any do return v*100; end^
create function a2(a numeric(12,5)) returns int as declare v dn2; begin v=a; return 1; end^
create function a4(a varchar(20)) returns int as declare v ddt; begin v=a; return 1; end^
create function a6(a varchar(20)) returns int as declare v dsm; begin v=a; return 1; end^
create function a7(a varchar(20)) returns int as declare v dch; begin v=a; return 1; end^
create function a8(a int) returns int as declare v dsm; begin v=a; return 1; when gdscode not_valid_for_var do return 5; end^
create function a9(a int) returns int as declare v dsm; begin begin v=a; when sqlstate '42000' do return -gdscode; end return 1; end^
create function a10(a dsm) returns int as begin return 1; when any do return 7; end^
create function g1(a int) returns int as begin
 return f0(a)+1; end^
create function g2(a int) returns int as begin
 return f2(a)+f1(a); end^
create function g3(a int) returns int as begin return f1(a); when any do return f8(a); end^
set term ;^
commit;
select f1(3),f2(4),f3('b'),f4(1),f5('ab'),f5(null),f6(6),f7(1),f8(1),f9(1),f11(1),f12(6) from rdb$database;
select f13('abc'),f14(date '2020-02-28'),f15(9.99),f16(1.5),f17(1,2,'z'),f17(-1,-2,null),f18(1),f19(2),f20(3) from rdb$database;
select f21('2020-01-01 10:00:00'),f23('ab') from rdb$database;
select f1(id),f6(id),f20(id) from n order by id;
select f1(-1) from rdb$database; select f2(-3) from rdb$database; select f3('c') from rdb$database; select f3(null) from rdb$database; select f4(null) from rdb$database;
select f6(5) from rdb$database; select f6(11) from rdb$database; select f6(99999) from rdb$database; select f7(2) from rdb$database; select f8(2) from rdb$database; select f9(2) from rdb$database;
select f11(2) from rdb$database; select f12(2) from rdb$database; select f12(9) from rdb$database; select f13(null) from rdb$database; select f13('123456') from rdb$database;
select f14('1999-01-01') from rdb$database; select f14(date '1999-01-01') from rdb$database; select f15(10.125) from rdb$database; select f15(9.996) from rdb$database; select f16(12.5) from rdb$database;
select f18(-1) from rdb$database; select f19(-1) from rdb$database; select f20(null) from rdb$database; select f21('2031-01-01 10:00:00') from rdb$database; select f23('abc') from rdb$database;
select a1(9.996) from rdb$database; select a1(50) from rdb$database; select a2(12.345) from rdb$database; select a2(9.996) from rdb$database; select a2(3) from rdb$database;
select a4('1999-1-2') from rdb$database; select a4('x') from rdb$database; select a6('12') from rdb$database; select a6('3') from rdb$database; select a7('abc') from rdb$database; select a7('abd') from rdb$database;
select a8(99),a9(99),a8(3) from rdb$database; select a10(50) from rdb$database;
select g1(0) from rdb$database; select g2(-1) from rdb$database; select g2(1) from rdb$database; select g3(-1) from rdb$database; select g3(1) from rdb$database;
insert into t(a,k) values(f1(-1),'q'); insert into t(a,k) select f1(-3),'r' from rdb$database; insert into t(a,k) select f1(id),'s' from n;
update t set a=f1(-5) where c='q'; update t set a=f2(-5); update t set a=f1(a); delete from t where a=f1(-1); select * from t order by a,k;
select count(*) from t where f1(-1)=1; select count(*) from t where f1(a)>1;
