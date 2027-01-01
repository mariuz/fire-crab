create domain dm integer default 7 check (value > 0); create domain dn integer not null;
create table src (id integer, amt integer); insert into src values (1,10); insert into src values (2,20); commit;
set term ^;
create procedure c1 returns (n integer) as declare temporary table t (id integer) unique index i1 (id); begin insert into t values (1); insert into t values (1); n=1; suspend; end^
create procedure c2 returns (n integer) as declare temporary table t (id integer not null); begin insert into t values (null); n=1; suspend; end^
create procedure c3 (v integer) returns (n integer) as declare temporary table t (id dm, k integer); begin insert into t values (:v, 1); insert into t (k) values (2); for select coalesce(id, -99) from t into n do suspend; end^
create procedure c4 returns (n integer) as declare temporary table t (id dn); begin insert into t values (null); n=1; suspend; end^
create procedure c5 (d integer) returns (n integer, c integer) as declare temporary table t (id integer); declare x integer; begin insert into t values (:d); if (d > 0) then execute procedure c5(d-1) returning_values x, x; select min(id), count(*) from t into n, c; suspend; end^
create procedure c6 returns (n integer) as declare temporary table t (id integer); begin insert into t values (1); begin insert into t values (2); exception; when any do begin end end select count(*) from t into n; suspend; begin insert into t values (2); insert into t values (1/0); when any do begin end end select count(*) from t into n; suspend; end^
create procedure c7 returns (n integer) as declare temporary table t (id integer); begin insert into t values (1); insert into t values (2); update t set id = id + 1; n = row_count; suspend; delete from t where id = 2; n = row_count; suspend; for select id from t into n do suspend; insert into t select id + 10 from t; for select id from t order by id desc into n do suspend; end^
create procedure c9 returns (n integer) as declare temporary table t (id varchar(3)); begin insert into t values ('abcd'); suspend; end^
create procedure d1 returns (n varchar(50)) as declare temporary table t (id integer, v varchar(10)) unique index i1 (id, v); begin insert into t values (1, 'a'); insert into t values (1, null); insert into t values (1, null); update t set v = 'a', id=1; suspend; end^
create procedure d2 returns (n integer) as declare temporary table t (id integer) unique index i1 (id); begin insert into t values (null); insert into t values (null); select count(*) from t into n; suspend; insert into t values (5); update or insert into t values (5) matching (id); merge into t using src s on t.id = s.id when not matched then insert values (s.id) ; for select id from t order by id into n do suspend; end^
create function e1(x integer) returns integer as declare temporary table t (id integer); declare r integer; begin insert into t values (:x); insert into t select id from src; select sum(id) from t into r; return r; end^
create procedure d3 returns (n integer) as declare temporary table t (id integer); declare i integer = 0; begin while (i < 3) do begin i = i + 1; insert into t values (:i); end for select id from t into n do begin delete from t where id = :n + 1; insert into t values (:n + 100); suspend; if (n > 300) then leave; end select count(*) from t into n; suspend; end^
set term ;^
set list on;
select * from c1;
select * from c2;
select * from c3(1);
select * from c3(-1);
select * from c4;
select * from c5(3);
select * from c6;
select * from c7;
select * from c9;
select * from d1;
select * from d2;
select * from d3;
select e1(id) from src; execute procedure c7; commit;
select * from c7;
