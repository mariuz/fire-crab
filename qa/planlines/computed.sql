create table t(a int, b int, x computed by (a+b));
create index t_x on t computed by (x);
create index t_y on t computed by (a*b);
commit;
-- the statements
select a from t where x = 1;
select a from t where a+b = 1;
select a from t where (a+b) = 1;
select a from t where a*b = 1;
select a from t where b*a = 1;
select a from t order by x;
select a from t order by a+b;
