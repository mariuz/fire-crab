create table t(id int primary key,k int,n int); create table l(id int,m int); create table x(id int primary key,k int,n int);
insert into t values(1,1,1); insert into t values(2,1,1);commit;
set term ^;
create procedure ps(a int) returns(o int) as begin o=a; suspend; o=3; suspend; end^
set term ;^
create view vj as select id from t where exists(select 1 from ps(t.id) p where p.o=t.id);
create view vk as select id from t where id in (select o from ps(2));
create view vq as select o from ps(1) union select o from ps(2);
create view vu as select o from ps(1) union all select o from ps(2);
commit;
select * from vj;
select * from vk;
select * from vq;
select * from vu;
select count(*) from vu;
select o from vu where o>1 order by 1;

insert into l select id,(select sum(o) from ps(t.id)) from t;
insert into l select id,m from l;
select * from l;
