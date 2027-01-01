create sequence gen1; create table t1(id int not null, s varchar(5)); insert into t1 values (1,'a'); insert into t1 values (2,'b'); commit;
set term ^; create function ff(a int) returns int as begin return a+1; end^ create function fbad(a int) returns int as begin return a/0; end^ set term ;^
commit;
select id + gen_id(gen1, 1) from t1;
select gen_id(gen1, 0) from rdb$database;
select id + (next value for gen1), s from t1 order by id desc;
select +id, ff(id), ff(id)+1 as q from t1;
select +id, fbad(id) from t1;
select +id, current_user from t1;
select +id, 1/(id-1) from t1;
select +id, lag(id) over (order by id), first_value(s) over (order by id desc) from t1;
