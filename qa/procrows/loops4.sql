create table t(id int primary key,k int); create table x(id int primary key,n int); create table y(id int primary key,n int);
insert into t values(1,1); insert into t values(2,1); insert into t values(3,1); insert into x values(100,1);commit;
set term ^;
execute block as declare i int; declare j int; begin for select id from t into i do begin j=(select count(*) from x); insert into x values(:i,:j); end end^
select '1',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x) from t into i,j do begin insert into x values(:i,:j); j=1; end end^
select '2',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x where x.id<>t.id+50) from t into i,j do begin insert into x values(:i,:j); end end^
select '3',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id from t into i do begin j=(select count(*) from x where x.id<>:i+50); insert into x values(:i,:j); end end^
select '4',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x where x.id<>:i+50) from t into i,j do begin insert into x values(:i,:j); end end^
select '5',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x where x.id<>:i+50) from t into i,j do begin insert into y values(:i,(select count(*) from x)); insert into x values(:i,:j); end end^
select '6',x.* from x^ select * from y^ rollback^
execute block as declare i int; declare j int; begin insert into x values(50,1); for select id from t into i do begin j=(select count(*) from x where x.id<>:i+50); insert into x values(:i,:j); end end^
select '7',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id from t into i do begin j=(select count(*) from x where x.id<>:i+50); insert into x values(:i,:j); when any do begin j=1; end end end^
select '8',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select count(*) from x where x.id<>:i+50) from t into i,j do begin insert into x values(:i,:j);  when any do begin j=1; end end end^
select '9',x.* from x^ rollback^
execute block as declare i int; declare j int; begin for select id,(select sum(n) from x where x.id<>t.id+50) from t into i,j do begin update x set n=n+1; insert into y values(:i,:j);  end end^
select 'a',y.* from y^ rollback^
execute block as declare i int; declare j int; begin for select id,(select sum(n) from x where x.id<>t.id+50) from t into i,j do begin execute statement 'update x set n=n+1'; insert into y values(:i,:j);  end end^
select 'b',y.* from y^ rollback^
execute block as declare i int; declare j int; declare c cursor for (select id,(select sum(n) from x where x.id<>t.id+50) s from t); begin open c; fetch c into i,j; while(row_count>0) do begin update x set n=n+1; insert into y values(:i,:j); fetch c into i,j; end end^
select 'c',y.* from y^ rollback^
