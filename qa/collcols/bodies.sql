set term ^; create procedure p returns (a int) as declare x varchar(5) character set utf8 collate unicode_ci = 'B'; begin a = iif(x like 'b%',1,0); suspend; end^
create procedure p1 returns (a int) as declare x varchar(5) character set utf8 collate unicode_ci = 'B'; begin if (x like 'b') then a = 7; suspend; end^
create procedure p2 returns (a int) as declare x varchar(5) character set utf8 collate unicode_ci = 'B'; begin if (x = 'b') then a = 7; suspend; end^
set term ;^
select * from p; select * from p1; select * from p2;
