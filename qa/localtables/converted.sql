set term ^;
create procedure a1 (s varchar(20)) returns (n integer) as declare temporary table t (id integer, d date, f double precision, k numeric(5,2), x int128, y decfloat(16)); begin insert into t (id) values (:s); n = 1; suspend; end^
create procedure a2 (s varchar(20)) returns (n date) as declare temporary table t (id integer, d date, f double precision, k numeric(5,2), x int128, y decfloat(16)); begin insert into t (d) values (:s); select d from t into n; suspend; end^
create procedure a3 (s varchar(20)) returns (n numeric(5,2)) as declare temporary table t (id integer, d date, f double precision, k numeric(5,2), x int128, y decfloat(16)); begin insert into t (k) values (:s); select k from t into n; suspend; end^
create procedure a4 (s varchar(20)) returns (n varchar(40)) as declare temporary table t (id smallint, d date, f float, k numeric(5,2), x int128, y decfloat(16)); begin insert into t (f, y, x) values (:s, :s, :s); select f || '|' || y || '|' || x from t into n; suspend; end^
create procedure a5 (s integer) returns (n varchar(40)) as declare temporary table t (id smallint, c varchar(3), u char(5)); begin insert into t (id, c, u) values (:s, :s, :s); select id || c || u || '|' from t into n; suspend; end^
set term ;^
select * from a1('12'); select * from a1('12a'); select * from a2('2020-01-02'); select * from a2('2020-13-02'); select * from a3('1.255'); select * from a3('1000000'); select * from a3('zz');
select * from a4('1.5'); select * from a4('x'); select * from a5(12); select * from a5(1234); select * from a5(99999);
select * from a4('-.5'); select * from a4('0.1'); select * from a4('123456.789'); select * from a4('7.'); select * from a4('1a');
select * from a1('-x'); select * from a1(' 7 '); select * from a1(''); select * from a1('1.'); select * from a1('.5'); 
