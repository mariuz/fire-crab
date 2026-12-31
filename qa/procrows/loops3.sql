create table t(id int primary key,k int); create table x(id int primary key,n int); create table y(id int primary key,n int);
insert into t values(1,1); insert into t values(2,1); insert into t values(3,1); insert into x values(100,1);commit;
set term ^;
execute block as declare i int; declare j int; begin for select id,(select count(*) from x) from t into i,j do insert into x values(:i,:j); end^
select * from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select sum(n) from x) from t into i,j do begin update x set n=n+10; insert into y values(:i,:j); end end^
select * from y^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x) from t into i,j do begin insert into x values(:i,:j); insert into y values(:i,(select count(*) from x)); end end^
select * from x^ select * from y^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x) from t into i,j do begin insert into x values(:i,:j+(select count(*) from x)); end end^
select * from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x) from t into i,j do begin j=j+(select count(*) from x); insert into x values(:i,:j); end end^
select * from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x) from t order by id into i,j do begin insert into x values(:i,:j+(select count(*) from x)); end end^
select * from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x where x.id<>t.id) from t where id>1 into i,j do begin insert into x values(:i,:j+(select count(*) from x)); end end^
select * from x^ rollback^
execute block as declare i int; declare j int; begin for select id from t where (select count(*) from x)<3 into i do begin insert into x values(:i,(select count(*) from x)); end end^
select * from x^ rollback^
execute block as declare i int; declare j int; begin for select id from x into i do begin insert into x values(:i+1,(select count(*) from x)); end end^
select * from x^ rollback^
set term ;^
