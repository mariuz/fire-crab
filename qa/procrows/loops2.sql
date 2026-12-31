create table t(id int primary key,k int); create table x(id int primary key,n int); create table y(id int primary key,n int);
insert into t values(1,1); insert into t values(2,1); insert into t values(3,1); insert into x values(100,1);commit;
insert into x select id+10,(select count(*) from x) from t; select * from x; rollback;
insert into x select id+10,(select sum(n) from x) from t; select * from x; rollback;
insert into x select id+10,(select count(*) from x where x.id<>t.id) from t order by id desc; select * from x; rollback;
insert into y select id+10,(select count(*) from y) from t; select * from y; rollback;
insert into x values(5,(select count(*) from x)); select * from x; rollback;
set term ^;
execute block as begin insert into x select id+10,(select count(*) from x) from t; end^
select * from x^ rollback^
execute block as declare i int; begin for select id from t into i do insert into x values(:i,(select count(*) from x)); end^
select * from x^ rollback^
execute block as declare i int; begin for select id,(select count(*) from x) from t into i,i do insert into x values(:i+20*(select count(*) from x),:i); end^
select * from x^ rollback^
create trigger xb for x before insert as begin insert into y values(new.id,1); end^
commit^
insert into x select id+10,(select count(*) from y) from t^ select * from x^ rollback^
set term ;^
