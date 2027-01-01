create domain dm integer default 7 check (value > 0);
create table src (id integer, amt integer); insert into src values (1,10); insert into src values (2,20); insert into src values (3,30); create table tr (id integer, n integer); create table t (x integer); insert into t values (77);
create exception ex1 'boom'; commit;
set term ^;
create trigger tr1 for tr before insert as declare temporary table w (k integer) unique index w1 (k); declare c integer; begin insert into w select id from src; insert into w values (new.id); select sum(k) from w into c; new.n = c; end^
create procedure f1 returns (n integer, m integer) as declare temporary table t (id integer, v integer); begin insert into t select id, amt from src; for select t.id, s.amt from t join src s on s.id = t.id + 1 order by 1 into n, m do suspend; for select a.id, b.v from t a left join t b on b.id = a.id - 1 order by 1 desc into n, m do suspend; select count(*), sum(v) from t into n, m; suspend; end^
create procedure f2 returns (n integer, m integer) as declare temporary table t (id integer, v integer); declare procedure add1 (a integer, b integer) as begin insert into t values (:a, :b); end declare function cnt returns integer as declare r integer; begin select count(*) from t into r; return r; end begin execute procedure add1(1, 2); execute procedure add1(3, 4); n = cnt(); select sum(v) from t into m; suspend; end^
create procedure f3 returns (n integer, m integer) as declare temporary table t (id integer); begin insert into t values (1); insert into t values (1); exception ex1; suspend; end^
create procedure f4 returns (n integer, m integer) as declare temporary table t (id integer not null) unique descending index i (id); begin n=0; end^
create procedure f5 returns (n integer, m integer) as declare temporary table t (id integer, g integer); declare i integer = 0; begin while (i < 20) do begin i = i + 1; insert into t values (:i, mod(:i, 3)); end for select g, count(*) from t group by g having sum(id) > 50 order by g into n, m do suspend; for select distinct g, 0 from t order by 1 into n, m do suspend; merge into t using src s on t.id = s.id when matched then update set g = s.amt when not matched then insert (id, g) values (s.id, s.amt); for select id, g from t where g >= 10 into n, m do suspend; delete from t where id in (select id from src); select count(*), min(id) from t into n, m; suspend; end^
create procedure f6 returns (n integer, m integer) as declare temporary table t (id integer, g integer); begin insert into t (id, g) values (1, 2) returning id + 5, g into n, m; suspend; update t set id = 9 returning old.id, new.id into n, m; suspend; delete from t returning id, g into n, m; suspend; n = null; select count(*) from t into n; suspend; end^
create procedure f7 (d integer) returns (n integer) as declare temporary table t (id integer); declare x integer; begin insert into t values (:d); if (d > 0) then begin for select n from f7(:d - 1) into x do insert into t values (:x + 10); end for select id from t into n do suspend; end^
create function g1 (x integer) returns integer as declare temporary table t (id integer) unique index i(id); begin insert into t values (:x); insert into t values (2); return (select sum(id) from t); end^
create package pk as begin procedure p1 returns (n integer); function f(x integer) returns integer; end^
create package body pk as begin procedure p1 returns (n integer) as declare temporary table t (id integer); begin insert into t values (5); insert into t values (f(6)); for select id from t into n do suspend; end function f(x integer) returns integer as declare temporary table t (z date, q integer); begin insert into t (q) values (:x * 2); return (select q from t); end end^
create procedure h1 returns (n integer) as declare temporary table t (id integer); begin insert into t values (1); insert into t values (2); begin insert into t values (3); update t set id = id * 2; exception ex1; when exception ex1 do select sum(id) from t into n; end suspend; for select id from t into n do suspend; end^
create procedure h2 returns (n integer) as declare temporary table t (id integer); declare c cursor for (select id from t order by id desc); begin insert into t values (1); insert into t values (2); open c; fetch c into n; suspend; fetch c into n; suspend; close c; end^
set term ;^
set list on;
insert into tr (id) values (9); insert into tr (id) values (2); select * from tr;
select * from f1; select * from f2; select * from f3; select * from f5; select * from f6; select * from f7(2);
select g1(id) from src where id = 3; select g1(id) from src where id = 2; select * from pk.p1; select * from h1; select * from h2;
set term ^;
execute block returns (n integer) as declare temporary table t (id integer, v varchar(10) character set utf8); begin insert into t values (1, 'e'); insert into t values (2, 'b'); for select id from t where v > 'a' into n do suspend; end^
execute block as declare local temporary table t (id integer); begin insert into t values (1); insert into src select id + 50, 0 from t; end^
set term ;^
select * from src; select * from t;
commit;
select rdb$dependent_name, rdb$depended_on_name, rdb$field_name, rdb$depended_on_type from rdb$dependencies order by 1,2,3,4;
