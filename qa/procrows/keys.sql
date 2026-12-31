create table t(id int primary key,k numeric(9,2),d smallint,b bigint); create index tk on t(k); create desc index td on t(d); create index tb on t(b); create table l(q int,id int,n int);
set term ^;
execute block as declare i int=0; begin while(i<2000) do begin insert into t values(:i,mod(:i,300)/4.0,iif(mod(:i,7)=0,null,mod(:i,50)),10000000000+mod(:i,90)); i=i+1; end end^
commit^
create procedure show(q int,a numeric(12,3),b numeric(12,3),c bigint) returns(w varchar(10),n int,s int,f int) as declare x int; begin
 w='in k'; n=0; f=null; s=0; for select id from t where k in(:a,:b,:c) into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='in d'; n=0; f=null; s=0; for select id from t where d in(:a,:b,:c,:a) into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='in id'; n=0; f=null; s=0; for select id from t where id in(:c,:b,:a) into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='in b'; n=0; f=null; s=0; for select id from t where b in(:c+10000000000,:c) into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='btw k'; n=0; f=null; s=0; for select id from t where k between :a and :b order by id into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='btw d'; n=0; f=null; s=0; for select id from t where d between :a and :b order by id into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='btw id'; n=0; f=null; s=0; for select id from t where id between :a and :c order by id into x do begin n=n+1; s=mod(s*7+x,1000003); f=coalesce(f,x); end suspend;
 w='not in'; select count(*),sum(id),min(id) from t where d not in(:a,:b) into n,s,f; suspend;
 w='not btw'; select count(*),sum(id),min(id) from t where d not between :a and :b into n,s,f; suspend;
 w='sum in'; select count(*),sum(id),min(id) from t where d in(:a,:b) and k between :a and :c into n,s,f; suspend;
 w='or'; select count(*),sum(id),min(id) from t where d in(:a,:b) or id in(:a,:c) into n,s,f; suspend;
end^
create procedure wr(a int,b int) returns(n int,s int) as begin
 update t set d=:b where id in(:a,:b,1500); update t set k=:a where d=:b and id between :a and :b+60; delete from t where id in(:a+1,:b+1);
 select count(*),sum(id) from t where d in(:a,:b) into n,s; suspend;
 select count(*),sum(id) from t where k in(:a,:b) into n,s; suspend;
 select count(*),sum(id) from t where id in(:a,:a+1,:b,:b+1) into n,s; suspend;
 select count(*),sum(id) from t where d between :a and :b into n,s; suspend;
 for select id from t where d in(:b,:a) into n do begin update t set d=:a where id=:n+1; insert into l values(1,:n,:n); end
 select count(*),sum(id) from l into n,s; suspend;
 insert into t values(90000,:a,:b,:a); select count(*),sum(id) from t where d in(:b,:a) into n,s; suspend;
end^
set term ;^
commit;
select * from show(1,2.25,3,40);
select * from show(1,2,2,2);
select * from show(1,null,5,7);
select * from show(1,5,null,7);
select * from show(1,2.333,4.001,70);
select * from show(1,9,3,1);
select * from show(1,-1,999999,99999999999);
select * from show(1,40000,-40000,0);
select * from wr(3,20); rollback;
select * from wr(20,3); rollback;
select t.id,(select count(*) from t y where y.id in(t.id,t.d)),(select count(*) from t y where y.d between t.d and t.k) from t where t.id between 5 and 9;
select sum((select count(*) from t y where y.b in(t.b,t.k))) from t where t.id<40;
