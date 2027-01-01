set list on;
create table g (id integer, n integer); create exception ex1 'boom'; commit;
set term ^;
create procedure a1 returns (id integer) as declare temporary table t (id integer); begin insert into t values (-1); in autonomous transaction do begin insert into t select -2 * id from t; end for select id from t into id do suspend; end^
create procedure a3 (i smallint) returns (f int128, s int128) as declare temporary table t (id smallint, f int128); begin if (i > 1) then f = i * (select f from a3(:i - 1)); else f = i; insert into t values (:i, :f); s = (select sum(f) from t); suspend; end^
create procedure a4 returns (k char(8) character set octets, n integer, s integer) as declare temporary table t (id integer); declare procedure p (v integer) returns (k char(8) character set octets) as begin insert into t values (:v) returning rdb$db_key into k; suspend; end declare function c returns integer as declare r integer; begin select count(*) from t into r; return r; end begin insert into t values (1); execute procedure p(2) returning_values k; n = c(); select sum(id) from t into s; k = null; suspend; end^
create procedure a5 returns (b boolean, c boolean) as declare temporary table t (b boolean, n integer); begin insert into t values (false, 3) returning not b, n > 2 and not b into b, c; suspend; end^
set term ;^
commit; select * from a1;
set term ^;
create trigger trs on transaction commit as declare temporary table t (id integer); declare procedure p (v integer) as begin insert into t values (:v); end begin execute procedure p(3); insert into t values (4); insert into g select id, 100 from t; rdb$set_context('USER_SESSION', 'N', (select sum(id) from t)); end^
create function f1 returns integer as declare temporary table t (id integer); begin insert into t values (rdb$set_context('USER_SESSION', 'A', 'xyz')); return (select id from t); end^
create procedure a6 returns (v varchar(20), n integer) as declare temporary table t (v varchar(20), n integer); begin insert into t values (rdb$get_context('USER_SESSION', 'A'), rdb$set_context('USER_TRANSACTION', 'B', 7)); select v, n from t into v, n; suspend; v = rdb$get_context('USER_TRANSACTION', 'B'); suspend; end^
set term ;^
commit;
select id, n from g; select rdb$get_context('USER_SESSION', 'N') n from rdb$database;
select * from a3(33); select * from a4; select * from a5; select f1() from rdb$database; select * from a6;
commit; select count(*), sum(id) from g;
drop trigger trs; commit;
set term ^;
create trigger tre on transaction commit as declare temporary table t (id integer); begin insert into t values (4); if (exists (select 1 from g where id = -5)) then exception ex1; end^
set term ;^
commit; insert into g values (-5, 1); commit; rollback; select count(*) from g;
set term ^;
execute block returns (n integer) as declare temporary table t (b boolean); declare procedure p returns (x char(8) character set octets) as declare local temporary table i (f boolean); begin insert into i values (false) returning not f into x; suspend; end declare q boolean; begin execute procedure p returning_values q; n = 1; suspend; end^
set term ;^
