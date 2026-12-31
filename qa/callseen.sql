update t set k=5 where 2>(select cnt() from rdb$database)
delete from t where 2>(select cnt() from rdb$database)
insert into t(id,k) select id+10,7 from s t where 2>(select cnt() from rdb$database)
update t set k=5 where 2>(select cnf(t.id) from rdb$database)
delete from t where 2>(select cnf(t.id) from rdb$database)
insert into t(id,k) select id+10,7 from s t where 2>(select cnf(t.id) from rdb$database)
update t set k=5 where 2>(select cnf(1) from rdb$database)
delete from t where 2>(select cnf(1) from rdb$database)
insert into t(id,k) select id+10,7 from s t where 2>(select cnf(1) from rdb$database)
update t set k=5 where 2>(select max(cnt()) from s)
delete from t where 2>(select max(cnt()) from s)
insert into t(id,k) select id+10,7 from s t where 2>(select max(cnt()) from s)
update t set k=5 where 2>(select cnt()+max(id)-3 from s)
delete from t where 2>(select cnt()+max(id)-3 from s)
insert into t(id,k) select id+10,7 from s t where 2>(select cnt()+max(id)-3 from s)
update t set k=5 where 2>(select first 1 cnt() from s)
delete from t where 2>(select first 1 cnt() from s)
insert into t(id,k) select id+10,7 from s t where 2>(select first 1 cnt() from s)
update t set k=5 where exists(select 1 from s where cnt()<2)
delete from t where exists(select 1 from s where cnt()<1)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from s where cnt()<2)
update t set k=5 where exists(select 1 from s where cnt()<2 and s.id=t.id)
delete from t where exists(select 1 from s where cnt()<1 and s.id=t.id)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from s where cnt()<2 and s.id=t.id)
update t set k=5 where exists(select 1 from s where cnf(t.id)<2)
delete from t where exists(select 1 from s where cnf(t.id)<2)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from s where cnf(t.id)<2)
update t set k=5 where id in (select cnt()+1 from s)
delete from t where id in (select cnt()+1 from s)
insert into t(id,k) select id+10,7 from s t where id in (select cnt()+1 from s)
update t set k=5 where id in (select id+cnt() from s)
delete from t where id in (select id+cnt() from s)
insert into t(id,k) select id+10,7 from s t where id in (select id+cnt() from s)
update t set k=5 where id-1 in (select cnt() from rdb$database)
delete from t where id-1 in (select cnt() from rdb$database)
insert into t(id,k) select id+10,7 from s t where id-1 in (select cnt() from rdb$database)
update t set k=5 where id-1=any(select cnt() from s)
delete from t where id-1=any(select cnt() from s)
insert into t(id,k) select id+10,7 from s t where id-1=any(select cnt() from s)
update t set k=5 where id>all(select cnt() from s)
delete from t where id>all(select cnt() from s)
insert into t(id,k) select id+10,7 from s t where id>all(select cnt() from s)
update t set k=5 where singular(select 1 from rdb$database where cnt()<2)
delete from t where singular(select 1 from rdb$database where cnt()<1)
insert into t(id,k) select id+10,7 from s t where singular(select 1 from rdb$database where cnt()<2)
update t set k=5 where 2>(select r from q(1))
delete from t where 2>(select r from q(1))
insert into t(id,k) select id+10,7 from s t where 2>(select r from q(1))
update t set k=5 where 2>(select r from q(t.id))
delete from t where 2>(select r from q(t.id))
insert into t(id,k) select id+10,7 from s t where 2>(select r from q(t.id))
update t set k=5 where exists(select 1 from q(1) where r<2)
delete from t where exists(select 1 from q(1) where r<2)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from q(1) where r<2)
update t set k=5 where exists(select 1 from q(t.id) where r<2)
delete from t where exists(select 1 from q(t.id) where r<2)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from q(t.id) where r<2)
update t set k=5 where id-1 in (select r from q(1))
delete from t where id-1 in (select r from q(1))
insert into t(id,k) select id+10,7 from s t where id-1 in (select r from q(1))
update t set k=5 where id-1 in (select r from q(t.id))
delete from t where id-1 in (select r from q(t.id))
insert into t(id,k) select id+10,7 from s t where id-1 in (select r from q(t.id))
update t set k=5 where id-1=(select max(r) from q(1))
delete from t where id-1=(select max(r) from q(1))
insert into t(id,k) select id+10,7 from s t where id-1=(select max(r) from q(1))
update t set k=5 where id-1=(select r from q(1) where r<9)
delete from t where id-1=(select r from q(1) where r<9)
insert into t(id,k) select id+10,7 from s t where id-1=(select r from q(1) where r<9)
update t set k=5 where cnt()<2
delete from t where cnt()<1
insert into t(id,k) select id+10,7 from s t where cnt()<2
update t set k=5 where cnf(id)<2
delete from t where cnf(id)<2
insert into t(id,k) select id+10,7 from s t where cnf(id)<2
update t set k=5 where cnt()<2 and id in (select id from s)
delete from t where cnt()<1 and id in (select id from s)
insert into t(id,k) select id+10,7 from s t where cnt()<2 and id in (select id from s)
update t set k=5 where cnt()+(select max(id) from s)<5
delete from t where cnt()+(select max(id) from s)<5
insert into t(id,k) select id+10,7 from s t where cnt()+(select max(id) from s)<5
update t set k=5 where iif((select cnt() from rdb$database)<2,1,0)=1
delete from t where iif((select cnt() from rdb$database)<2,1,0)=1
insert into t(id,k) select id+10,7 from s t where iif((select cnt() from rdb$database)<2,1,0)=1
update t set k=5 where (select r from q(1))+cnt()<3
delete from t where (select r from q(1))+cnt()<3
insert into t(id,k) select id+10,7 from s t where (select r from q(1))+cnt()<3
update t set k=5 where exists(select 1 from s cross join q(1) where r<2)
delete from t where exists(select 1 from s cross join q(1) where r<2)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from s cross join q(1) where r<2)
update t set k=5 where exists(select 1 from s cross join q(1) where r<2 and s.id=t.id)
delete from t where exists(select 1 from s cross join q(1) where r<2 and s.id=t.id)
insert into t(id,k) select id+10,7 from s t where exists(select 1 from s cross join q(1) where r<2 and s.id=t.id)
update t set k=(select cnt() from rdb$database)
update t set k=(select cnt() from rdb$database) where id>1
insert into t(id,k) select t.id+10,(select cnt() from rdb$database) from s t
update t set n=0, k=(select cnt() from rdb$database) where exists(select 1 from s where s.id=t.id)
update t set k=cnt()+(select max(id) from s)
update t set k=cnt()+(select max(id) from s) where id>1
insert into t(id,k) select t.id+10,cnt()+(select max(id) from s) from s t
update t set n=0, k=cnt()+(select max(id) from s) where exists(select 1 from s where s.id=t.id)
update t set k=(select r from q(1))
update t set k=(select r from q(1)) where id>1
insert into t(id,k) select t.id+10,(select r from q(1)) from s t
update t set n=0, k=(select r from q(1)) where exists(select 1 from s where s.id=t.id)
update t set k=(select max(r) from q(t.id))
update t set k=(select max(r) from q(t.id)) where id>1
insert into t(id,k) select t.id+10,(select max(r) from q(t.id)) from s t
update t set n=0, k=(select max(r) from q(t.id)) where exists(select 1 from s where s.id=t.id)
update t set k=(select count(*) from s where cnt()<2)
update t set k=(select count(*) from s where cnt()<2) where id>1
insert into t(id,k) select t.id+10,(select count(*) from s where cnt()<2) from s t
update t set n=0, k=(select count(*) from s where cnt()<2) where exists(select 1 from s where s.id=t.id)
update t set k=(select count(*) from s where cnt()<2 and s.id=t.id)
update t set k=(select count(*) from s where cnt()<2 and s.id=t.id) where id>1
insert into t(id,k) select t.id+10,(select count(*) from s where cnt()<2 and s.id=t.id) from s t
update t set n=0, k=(select count(*) from s where cnt()<2 and s.id=t.id) where exists(select 1 from s where s.id=t.id)
update t set k=iif(exists(select 1 from s where cnt()<2),1,0)
update t set k=iif(exists(select 1 from s where cnt()<2),1,0) where id>1
insert into t(id,k) select t.id+10,iif(exists(select 1 from s where cnt()<2),1,0) from s t
update t set n=0, k=iif(exists(select 1 from s where cnt()<2),1,0) where exists(select 1 from s where s.id=t.id)
update t set k=iif(cnt()<2,(select max(id) from s),0)
update t set k=iif(cnt()<2,(select max(id) from s),0) where id>1
insert into t(id,k) select t.id+10,iif(cnt()<2,(select max(id) from s),0) from s t
update t set n=0, k=iif(cnt()<2,(select max(id) from s),0) where exists(select 1 from s where s.id=t.id)
update t set k=iif(id-1 in (select cnt() from s),1,0)
update t set k=iif(id-1 in (select cnt() from s),1,0) where id>1
insert into t(id,k) select t.id+10,iif(id-1 in (select cnt() from s),1,0) from s t
update t set n=0, k=iif(id-1 in (select cnt() from s),1,0) where exists(select 1 from s where s.id=t.id)
update t set k=iif(id-1 in (select r from q(1)),1,0)
update t set k=iif(id-1 in (select r from q(1)),1,0) where id>1
insert into t(id,k) select t.id+10,iif(id-1 in (select r from q(1)),1,0) from s t
update t set n=0, k=iif(id-1 in (select r from q(1)),1,0) where exists(select 1 from s where s.id=t.id)
update t set k=(select count(*) from t x where x.k is not null)*100+(select count(*) from t x where cnt()<2)
update t set k=(select count(*) from t x where x.k is not null)*100+(select count(*) from t x where cnt()<2) where id>1
insert into t(id,k) select t.id+10,(select count(*) from t x where x.k is not null)*100+(select count(*) from t x where cnt()<2) from s t
update t set n=0, k=(select count(*) from t x where x.k is not null)*100+(select count(*) from t x where cnt()<2) where exists(select 1 from s where s.id=t.id)
update t set k=(select cnt() from s where s.id=t.id)
update t set k=(select cnt() from s where s.id=t.id) where id>1
insert into t(id,k) select t.id+10,(select cnt() from s where s.id=t.id) from s t
update t set n=0, k=(select cnt() from s where s.id=t.id) where exists(select 1 from s where s.id=t.id)
update t set k=(select first 1 cnt()+k from s order by id)
update t set k=(select first 1 cnt()+k from s order by id) where id>1
insert into t(id,k) select t.id+10,(select first 1 cnt()+k from s order by id) from s t
update t set n=0, k=(select first 1 cnt()+k from s order by id) where exists(select 1 from s where s.id=t.id)
update t set k=5 where cnt() in (select id from s)
delete from t where cnt() in (select id from s)
insert into t(id,k) select id+10,7 from s t where cnt() in (select id from s)
update t set k=5 where cnt()+1 in (select id from s)
delete from t where cnt()+1 in (select id from s)
insert into t(id,k) select id+10,7 from s t where cnt()+1 in (select id from s)
update t set k=5 where id in (select id from s where cnt()<2)
delete from t where id in (select id from s where cnt()<2)
insert into t(id,k) select id+10,7 from s t where id in (select id from s where cnt()<2)
update t set k=5 where id in (select id from si where cnt()<2)
delete from t where id in (select id from si where cnt()<2)
insert into t(id,k) select id+10,7 from s t where id in (select id from si where cnt()<2)
update t set k=5 where id in (select max(cnt())+1 from s)
delete from t where id in (select max(cnt())+1 from s)
insert into t(id,k) select id+10,7 from s t where id in (select max(cnt())+1 from s)
update t set k=5 where id not in (select cnt()+1 from s)
delete from t where id not in (select cnt()+1 from s)
insert into t(id,k) select id+10,7 from s t where id not in (select cnt()+1 from s)
update t set k=5 where id<>all(select cnt()+1 from s)
delete from t where id<>all(select cnt()+1 from s)
insert into t(id,k) select id+10,7 from s t where id<>all(select cnt()+1 from s)
update t set k=5 where id>all(select cnt() from s where id=1)
delete from t where id>all(select cnt() from s where id=1)
insert into t(id,k) select id+10,7 from s t where id>all(select cnt() from s where id=1)
update t set k=5 where id<any(select cnt()+2 from s)
delete from t where id<any(select cnt()+2 from s)
insert into t(id,k) select id+10,7 from s t where id<any(select cnt()+2 from s)
update t set k=5 where id in (select cnt()+1 from s) or id=4
delete from t where id in (select cnt()+1 from s) or id=4
insert into t(id,k) select id+10,7 from s t where id in (select cnt()+1 from s) or id=4
update t set k=5 where not id in (select cnt()+1 from s)
delete from t where not id in (select cnt()+1 from s)
insert into t(id,k) select id+10,7 from s t where not id in (select cnt()+1 from s)
update t set k=5 where not exists(select 1 from s where cnt()>1)
delete from t where not exists(select 1 from s where cnt()>1)
insert into t(id,k) select id+10,7 from s t where not exists(select 1 from s where cnt()>1)
update t set k=5 where not exists(select 1 from s where cnt()>1 and s.id=t.id)
delete from t where not exists(select 1 from s where cnt()>1 and s.id=t.id)
insert into t(id,k) select id+10,7 from s t where not exists(select 1 from s where cnt()>1 and s.id=t.id)
update t set k=5 where id in (select cnt()+1 from s where s.id<9)
delete from t where id in (select cnt()+1 from s where s.id<9)
insert into t(id,k) select id+10,7 from s t where id in (select cnt()+1 from s where s.id<9)
update t set k=5 where id in (select cnt()+1 from s) and cnt()<9
delete from t where id in (select cnt()+1 from s) and cnt()<9
insert into t(id,k) select id+10,7 from s t where id in (select cnt()+1 from s) and cnt()<9
update t set k=5 where id+cnt()*0 in (select cnt()+1 from s)
delete from t where id+cnt()*0 in (select cnt()+1 from s)
insert into t(id,k) select id+10,7 from s t where id+cnt()*0 in (select cnt()+1 from s)
update t set k=5 where t.id in (select cnf(t.id) from s)
delete from t where t.id in (select cnf(t.id) from s)
insert into t(id,k) select id+10,7 from s t where t.id in (select cnf(t.id) from s)
update t set k=5 where id-1 in (select cnt() from s group by id)
delete from t where id-1 in (select cnt() from s group by id)
insert into t(id,k) select id+10,7 from s t where id-1 in (select cnt() from s group by id)
update t set k=5 where id-1 in (select distinct cnt() from s)
delete from t where id-1 in (select distinct cnt() from s)
insert into t(id,k) select id+10,7 from s t where id-1 in (select distinct cnt() from s)
update t set k=5 where 2>(select count(*) from s where s.id=t.id and cnt()<2)
delete from t where 2>(select count(*) from s where s.id=t.id and cnt()<2)
insert into t(id,k) select id+10,7 from s t where 2>(select count(*) from s where s.id=t.id and cnt()<2)
update t set k=5 where 2>(select cnt() from s where s.id=t.id)
delete from t where 2>(select cnt() from s where s.id=t.id)
insert into t(id,k) select id+10,7 from s t where 2>(select cnt() from s where s.id=t.id)
update t set k=5 where 2>(select cnt() from si where si.id=t.id)
delete from t where 2>(select cnt() from si where si.id=t.id)
insert into t(id,k) select id+10,7 from s t where 2>(select cnt() from si where si.id=t.id)
update t set k=5 where 1=(select count(*) from s where s.id=t.id and cnt()<2)
delete from t where 1=(select count(*) from s where s.id=t.id and cnt()<2)
insert into t(id,k) select id+10,7 from s t where 1=(select count(*) from s where s.id=t.id and cnt()<2)
update t set k=5 where 2>(select max((select cnt() from rdb$database)) from s)
delete from t where 2>(select max((select cnt() from rdb$database)) from s)
insert into t(id,k) select id+10,7 from s t where 2>(select max((select cnt() from rdb$database)) from s)
update t set k=5 where 2>(select (select cnt() from rdb$database) from si where si.id=t.id)
delete from t where 2>(select (select cnt() from rdb$database) from si where si.id=t.id)
insert into t(id,k) select id+10,7 from s t where 2>(select (select cnt() from rdb$database) from si where si.id=t.id)
update t set k=5 where 2>coalesce((select cnt() from rdb$database),0)
delete from t where 2>coalesce((select cnt() from rdb$database),0)
insert into t(id,k) select id+10,7 from s t where 2>coalesce((select cnt() from rdb$database),0)
update t set k=5 where 2>(select r from q(1))+(select cnt() from rdb$database)
delete from t where 2>(select r from q(1))+(select cnt() from rdb$database)
insert into t(id,k) select id+10,7 from s t where 2>(select r from q(1))+(select cnt() from rdb$database)
update t set k=5 where id-1 in (select r from q(1) where r<5)
delete from t where id-1 in (select r from q(1) where r<5)
insert into t(id,k) select id+10,7 from s t where id-1 in (select r from q(1) where r<5)
update t set k=5 where (select r from q(1)) in (select id-1 from s)
delete from t where (select r from q(1)) in (select id-1 from s)
insert into t(id,k) select id+10,7 from s t where (select r from q(1)) in (select id-1 from s)
update t set k=5 where n is not null and 2>(select cnt() from rdb$database) and cnt()<3
delete from t where n is not null and 2>(select cnt() from rdb$database) and cnt()<3
insert into t(id,k) select id+10,7 from s t where n is not null and 2>(select cnt() from rdb$database) and cnt()<3
