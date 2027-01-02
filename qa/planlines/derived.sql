create table t(a int primary key, b int); create table u(a int, b int); create view v as select a, b from t; commit;
-- the statements
select b from u union all select a from t;
select b from u union all select a from t rows 3;
select b from u union select a from t;
select b from u union select a from t order by 1;
select distinct b from u union select a from u;
select first 1 b from u union select a from u;
select b from v;
select distinct b from v;
select b from v rows 1;
select b from v where a = 1;
select v.b, u.b from v join u on u.a = v.a;
select b from u where b in (select b from t);
select b from u where exists (select 1 from t where t.a = u.a);
select b from u where b in (select b from t) rows 1;
