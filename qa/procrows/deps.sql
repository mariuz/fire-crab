create table t(id int primary key,n int); create table u(id int,n int); insert into t values(1,1); insert into u values(1,5);
commit;
create view w1(id,s,z) as select id,(select sum(n) from u where u.id=t.id),n+1 from t;
set term ^; create procedure ps(a int) returns(o int) as begin o=a; suspend; end^ set term ;^
commit;
create view w3(o) as select o from ps(1) union all select id from t;
commit;
select trim(rdb$dependent_name) a,trim(rdb$depended_on_name) b,trim(rdb$field_name) c,rdb$dependent_type d,rdb$depended_on_type e from rdb$dependencies order by 1,2,3;
select 'v8',x.* from w3 x;
select 1,x.* from w3 x;
select x.*,'v8' from w3 x;
select 'v8',o from w3 x;
select 'v8',o from ps(1);
select 'é' from t; select substring('abc' from id),char_length('abc'||s),octet_length('a'||s) from t;
drop table u; commit; alter table u drop n; commit; alter table t drop s; commit; drop view w3; commit; drop table t; commit;
drop view w1; commit; drop table u; commit;
select count(*) from rdb$dependencies;
