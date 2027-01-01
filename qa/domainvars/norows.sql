create domain dn as int not null; create domain dp as int check(value>0); set term ^;
create procedure q1 returns(a int, b dn) as begin a=1; end^
create procedure q2 returns(a int, b dn) as begin a=1; if (1=0) then suspend; end^
create procedure q3(n int) returns(b dn) as begin if (n>0) then begin b=n; suspend; end end^
create procedure q4(n int) returns(a int, b dn) as begin a=1; if (n>0) then suspend; end^
create procedure q5 returns(b dn) as declare x int; begin for select 1 from rdb$database where 1=0 into b do suspend; end^
create procedure q6 returns(b dn) as declare x int; begin x=1/0; suspend; end^
create procedure q7 returns(b dn) as begin exit; suspend; end^
create procedure q8 returns(b dn) as begin if (1=0) then suspend; b = coalesce(b,1); end^
select * from q2^ select * from q3(0)^ select * from q3(1)^ select * from q4(0)^ select * from q4(1)^ select * from q5^ select * from q6^ select * from q7^ select * from q8^
select count(*) from q2^ select count(*) from q3(0) x join q3(1) y on 1=1^ select a.rdb$relation_id, p.b from rdb$database a left join q3(0) p on 1=1^ select exists(select 1 from q5) from rdb$database^
execute procedure q1^ execute procedure q3(0)^ execute procedure q4(0)^ execute procedure q5^ execute procedure q7^ execute procedure q8^
execute block returns(id int not null, k int) as begin k=1; end^
execute block returns(id int not null, k int) as begin k=1; if (1=0) then suspend; exit; end^
execute block returns(id int not null) as begin for select 1 from rdb$database where 1=0 into id do suspend; end^
execute block returns(id int not null) as begin for select rdb$relation_id from rdb$database into id do suspend; end^
create table t(i int)^ commit^
execute block returns(id int not null) as begin insert into t values(1); end^ select * from t^
create procedure w1 returns(b dn) as begin insert into t values(2); if (1=0) then suspend; end^
select * from w1^ select * from t^ execute procedure w1^ select * from t^
