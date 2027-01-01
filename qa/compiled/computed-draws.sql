create sequence g1;
set term ^; create procedure sp1(a int) returns(val int) as begin val = a * 2; suspend; end^ set term ;^
create table c7 (id int, v computed by ((select val from sp1(c7.id))));
create table c6 (id int, v computed by ((select val from sp1(id+1) where val > 0)), w computed by ((select max(val) from sp1(c6.id) )));
create table c5 (id int, g computed by (gen_id(g1,1)), x int);
commit;
insert into c7 values (1); insert into c6 values (1);  insert into c6 values (5); insert into c5 values (1,2); insert into c5 values (2,3); commit;
select * from c7; select * from c6; select * from c6 where v > 5; select * from c5; select id from c5; select gen_id(g1,0) from rdb$database; select g, x from c5 where x > 2;select gen_id(g1,0) from rdb$database;
select count(*) from c5; select max(g) from c5; select gen_id(g1,0) from rdb$database;update c5 set x = g; select x from c5; select gen_id(g1,0) from rdb$database;
