create table t1(a decfloat(16), b varchar(20), c int128, d bigint); commit; insert into t1 values (1,'it''s',3,4);commit;
set term ^;
create procedure q1 returns(a varchar(20)) as begin a = q'{it's}'; suspend; end^
create procedure q2 returns(a bigint) as begin a = 0xF0000000; suspend; a = 0x0F0000000; suspend; a=0xFFFFFFFFFFFFFFFF; suspend; end^
create procedure q3 returns(a int128) as begin a = -170141183460469231731687303715884105728; suspend; end^
create procedure q4 returns(a decfloat(16)) as begin a = -9.99E+384; suspend; end^
create procedure q5 returns(a boolean) as begin select true from t1 into a; suspend; end^
create procedure q6 returns(a boolean) as begin select d>3 from t1 where b = q'(it's)' into a; suspend; end^
create procedure q7 returns(a int128) as begin a = 0x80000000000000000000000000000000; suspend; a = 9223372036854775808; suspend; end^
set term ;^
commit;
select * from q1; select * from q2; select * from q3; select * from q4; select * from q5; select * from q6; select * from q7;
set blob all;
select rdb$procedure_name as name, rdb$procedure_blr from rdb$procedures where rdb$procedure_name starting 'Q' order by 1;
