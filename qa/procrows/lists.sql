create table t(id int primary key,k numeric(9,2),d smallint,b bigint,s varchar(5),z date);
set term ^;
create procedure p00(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:a,:a) into r do suspend; end^
create procedure p01(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:a,1) into r do suspend; end^
create procedure p02(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:c,1) into r do suspend; end^
create procedure p03(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:a+1,:a) into r do suspend; end^
create procedure p04(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:a+1,:c) into r do suspend; end^
create procedure p05(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:c+1,1) into r do suspend; end^
create procedure p06(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:a*2,3) into r do suspend; end^
create procedure p07(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:a/2,3) into r do suspend; end^
create procedure p08(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:a-1,:n) into r do suspend; end^
create procedure p09(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:n+1,:a) into r do suspend; end^
create procedure p10(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:n*2,1.5) into r do suspend; end^
create procedure p11(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:n*:n,1) into r do suspend; end^
create procedure p12(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:f+1,2) into r do suspend; end^
create procedure p13(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:f,1) into r do suspend; end^
create procedure p14(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:s,1) into r do suspend; end^
create procedure p15(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:s+1,1) into r do suspend; end^
create procedure p16(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:s,:a) into r do suspend; end^
create procedure p17(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(-:a,1) into r do suspend; end^
create procedure p18(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(-:s,:s) into r do suspend; end^
create procedure p19(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:a+10000000000,:a) into r do suspend; end^
create procedure p20(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:c+10000000000,:c) into r do suspend; end^
create procedure p21(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(t.id+1,t.k) into r do suspend; end^
create procedure p22(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(t.id+1,:a,5) into r do suspend; end^
create procedure p23(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(t.k*2,1) into r do suspend; end^
create procedure p24(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(null,:a) into r do suspend; end^
create procedure p25(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(null,:a+1) into r do suspend; end^
create procedure p26(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(cast(:a as smallint),1) into r do suspend; end^
create procedure p27(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(cast(:a as smallint),:c) into r do suspend; end^
create procedure p28(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where s in(:a||'x','y') into r do suspend; end^
create procedure p29(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where s in(:v,'y') into r do suspend; end^
create procedure p31(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(abs(:a),1) into r do suspend; end^
create procedure p32(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(mod(:a,2),1) into r do suspend; end^
create procedure p33(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(coalesce(:a,1),2) into r do suspend; end^
create procedure p36(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(1,2,3000000000) into r do suspend; end^
create procedure p37(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where k in(:x,:a) into r do suspend; end^
create procedure p38(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where b in(:x+1,:x) into r do suspend; end^
create procedure p39(a int,c bigint,n numeric(9,2),f double precision,s smallint,v varchar(3),dt date) returns(r int) as declare x int; begin for select id from t where id in(:x,1) into r do suspend; end^
commit^
set blob all^ set list on^ select rdb$procedure_name,rdb$procedure_blr from rdb$procedures where rdb$procedure_name starting 'P' and rdb$system_flag=0 order by 1^
