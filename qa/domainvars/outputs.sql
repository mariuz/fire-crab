create domain dp as int check(value>0); create domain dn as int not null; create domain dd as int default 7 not null; set term ^;
execute block returns(id integer not null) as begin end^
execute block returns(id integer not null) as begin if (1=0) then suspend; end^
execute block returns(id integer not null) as begin id=1; suspend; id=null; end^
execute block returns(id integer not null) as begin id=null; end^
execute block returns(id integer not null) as begin suspend; end^
execute block returns(id dp) as begin id=-1; end^
execute block returns(id dp) as begin id=1; suspend; id=-1; end^
create procedure p1 returns(b dn) as begin if (1=0) then suspend; end^
create procedure p2 returns(b dn) as begin end^
create procedure p3 returns(b dn) as begin b=1; suspend; b=null; end^
create procedure p4 returns(b dp) as begin b=1; suspend; b=-1; end^
create procedure p5 returns(a int, b dn) as begin a=1; end^
create procedure p6 returns(a int, b dn) as begin a=1; b=null; end^
create procedure p7 returns(a int, b dn) as begin a=1; if (1=0) then suspend; b=null; end^
create procedure p8 returns(b dp) as begin if (1=0) then suspend; b=-1; end^
create procedure p9 returns(b dn) as begin suspend; end^
create procedure pa returns(b dn) as begin b=1; suspend; b=null; exit; end^
create function f1 returns dn as begin end^
create function f2 returns int not null as begin if (1=0) then return 1; end^
select * from p1^ select * from p3^ select * from p4^ select * from p7^ select * from p8^ select * from p9^ select * from pa^ select count(*) from p3^
execute procedure p1^ execute procedure p2^ execute procedure p3^ execute procedure p4^ execute procedure p5^ execute procedure p6^ execute procedure p7^ execute procedure p8^ execute procedure p9^ execute procedure pa^
execute block returns(x int) as begin execute procedure p1 returning_values x; suspend; end^
execute block returns(x int) as begin for select b from p1 into x do suspend; x=5; suspend; end^
execute block returns(x int) as begin for select b from p3 into x do suspend; x=5; suspend; end^
execute block returns(x int) as begin execute procedure p2 returning_values x; suspend; end^
execute block returns(x int) as declare procedure i returns(b dn) as begin if (1=0) then suspend; end begin for select b from i into x do suspend; x=5; suspend; end^
execute block returns(x int) as declare procedure i returns(b dn) as begin end begin execute procedure i returning_values x; x=5; suspend; end^
create package k as begin procedure p returns(b dn); end^ create package body k as begin procedure p returns(b dn) as begin if (1=0) then suspend; end end^ select * from k.p^ execute procedure k.p^
select f1() from rdb$database^ select f2() from rdb$database^
