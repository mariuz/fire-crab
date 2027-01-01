create table w(id int, lvl int); insert into w values (1, 5); insert into w values (1, 7); commit;
create table c8 (id int, s computed by (coalesce((select sum(lvl) from w where w.id = c8.id), 0)), m computed by ((select max(lvl) from w where w.id = c8.id)), n computed by ((select count(*) from w where w.id = c8.id)), e computed by ((select first 1 lvl from w where w.id = c8.id)));
commit;
insert into c8(id) values (1); insert into c8(id) values (2); commit;
select * from c8;
select s from c8; select +s from c8; select m from c8; select n from c8; select e from c8;
