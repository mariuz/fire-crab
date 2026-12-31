create table t(id int primary key,n int); insert into t values(1,5); insert into t values(2,6); commit;
set term ^;
create procedure ps(a int) returns(o int) as begin o=a; suspend; end^
create function fs(a int) returns int as begin return (select n from t where id=:a); end^
set term ;^
commit;
create view v8 as select o from ps(1) union all select id from t; create view v9 as select id,fs(id) f from t; create index tn on t(n); commit;
drop procedure ps; drop function fs; drop index tn; commit;
select x.* from v8 x; update t set n=fs(id)+1; select * from t where n>5; select * from v9; commit;
insert into t values(3,9); update t set n=fs(id)+1; select * from t; drop view v8; drop procedure ps; drop view v9; drop function fs; commit; select count(*) from rdb$dependencies;
