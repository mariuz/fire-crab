create table u(a int, b int, c varchar(10)); create index ub on u(b); create index uc on u(c); commit;
-- the statements
select * from u where b = 1 and c = '1';
select * from u where b = 1 and c = 'a' and a = 2;
select * from u where b = 1 or c = '1';
select * from u where b > 1 and c = '1';
select * from u where b = 1 or b is null;
