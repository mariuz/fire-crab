create exception E1 'e'; create exception E2 'x @1 y @2';
create table T (ID integer, W integer, S varchar(20), D timestamp, B blob);
insert into T (ID, W, S) values (1, 10, 'ab'); insert into T (ID, W, S) values (2, null, 'cd'); insert into T (ID, W, S) values (3, 30, null); commit;
create table U (ID integer, TID integer); insert into U values (1, 1); insert into U values (2, 3); commit;
create domain DI as integer; create domain DS as varchar(20);
set term ^;
create function SEQNO returns integer as begin return 10; end^
create function BF (A integer) returns boolean as begin return A = 1; end^
create procedure P (I integer default 1) returns (A integer, B varchar(5)) as begin A = 1; B = 'x'; suspend; A = 2; B = null; suspend; end^
create procedure A01 returns (X integer) as begin X = iif(BF(1) and 1 = 1, SEQNO(), 0); suspend; end^
create procedure A02 returns (X integer) as begin if (SEQNO() NOT containing 'Z' and BF(1)) then X = 1; suspend; end^
create procedure A03 returns (X integer) as begin if (BF(1) or 'abc' containing 'B') then X = 1; suspend; end^
create procedure A04 returns (X integer) as begin select A from P(2) into X; suspend; end^
create procedure A06 returns (X integer) as begin select A from P rows 1 into X; suspend; end^
create procedure A07 as declare V integer; begin exception E1 (select B from P rows 1); end^
create procedure A08 as declare V integer; begin exception E2 using ('a', V); end^
create procedure A09 returns (X integer) as begin select max(iif(S = 'ab', W, null)), max(ID) from T into X, X; suspend; end^
create procedure A11 returns (X integer) as declare K char(8) character set octets; begin select RDB$DB_KEY from T where ID = 2 into K; select ID from T H where H.RDB$DB_KEY = :K into X; suspend; end^
create procedure A12 returns (X integer) as declare K char(8) character set octets; begin select RDB$DB_KEY from T where ID = 2 into K; select ID from T H where H.RDB$DB_KEY = :K for update with lock into X; suspend; end^
create procedure A13 returns (X integer) as declare K char(8) character set octets; begin for select H.RDB$DB_KEY, H.ID from T H order by H.ID into K, X do suspend; end^
create procedure A14 returns (X integer) as declare K char(8) character set octets; begin for select RDB$DB_KEY, ID from T into K, X do update T set W = W + 1 where RDB$DB_KEY = :K; suspend; end^
create procedure A15 returns (X integer) as begin update T P set P.W = P.W + (:X * 2) where P.ID = 1; suspend; end^
create procedure A16 returns (X integer) as begin update T P set P.W = SEQNO(), P.S = 'q' where P.ID = 1; X = row_count; suspend; end^
create procedure A17 returns (X integer) as begin for select ID from T as cursor C do begin update T set W = 1 where current of C; X = C.ID; suspend; end end^
create procedure A18 returns (X integer) as begin for select a.ID, b.TID from T a join U b on b.TID = a.ID as cursor C do begin X = C.TID; suspend; end end^
create procedure A19 returns (X integer) as begin for with I as (select 1 A from RDB$DATABASE) select A from I into X do suspend; end^
create procedure A21 (M integer) returns (X integer) as begin for with I as (select :M A, :M B from RDB$DATABASE) select A + B from I into X do suspend; end^
create procedure A23 returns (X integer) as begin select first 1 ID from T where S is not null order by ID desc into X; suspend; end^
create procedure A24 returns (Y varchar(40)) as declare M varchar(9) = 'm'; begin select first 1 :M || ' w=' || ID from T into Y; suspend; end^
create procedure A25 returns (X integer) as begin select a.ID from T a join U b on b.TID = a.ID and b.ID > 0 where a.W > 0 rows 1 into X; suspend; end^
create procedure A26 returns (X integer) as begin for select row_number() over (), ID from T into X, X do suspend; end^
create procedure A27 returns (X integer) as begin insert into U (ID, TID) select sign(ID), count(*) from T group by 1; X = row_count; suspend; end^
create procedure A28 returns (X double precision) as begin X = cast(1 + rand() * (2 - 1) as integer); suspend; end^
create procedure A29 returns (X integer) as begin X = iif(true = false, 1, 2); suspend; end^
create procedure A30 returns (X integer) as declare V varchar(9); begin V = coalesce(V, ''); X = coalesce(:X, (select W from T where ID = 1), 0); suspend; end^
create procedure A31 returns (X bigint) as begin X = iif(1 = 1, current_transaction, null) - current_transaction; suspend; end^
create procedure A32 returns (X integer) as begin execute statement ('select 1 from RDB$DATABASE where 1 = ?') (1) into X; suspend; end^
create procedure A33 (A type of DI default null, B DS = 'z') returns (X integer) as declare C type of DI = null; declare D type of column T.W; begin X = coalesce(A, 7); suspend; end^
create procedure A34 returns (X integer) as begin in autonomous transaction do insert into U values (9, 9); select count(*) from U where ID = 9 into X; suspend; end^
create procedure A35 returns (X integer) as begin X = 1; suspend; when any do begin X = gdscode; exception; end end^
create procedure A36 returns (X integer) as begin insert into U (ID) values (5) returning ID into X; suspend; end^
create procedure A37 returns (X integer) as begin select P.A from P(1) P join T on T.ID = P.A where T.ID = 1 into X; suspend; end^
create procedure A38 returns (X integer) as begin select max(X) from (select ID X from T where ID < 3) into X; suspend; end^
create procedure A39 returns (X integer) as begin select ID from T where W is not distinct from :X and ID in (select TID from U) or ID = 1 into X; suspend; end^
create procedure A40 returns (X varchar(9)) as begin select D1 || D2 from (select 'a' D1, left('bcd', position('c' in 'bcd')) D2 from RDB$DATABASE) into X; suspend; end^
create procedure A41 returns (X integer) as begin delete from U where current_timestamp > dateadd(-1 day to current_timestamp) and TID = 99; X = row_count; suspend; end^
create procedure A42 returns (X integer) as begin merge into U using (select 1 I from RDB$DATABASE) S on U.ID = S.I when matched then update set TID = 4; X = row_count; suspend; end^
create procedure A43 returns (X integer) as declare C cursor for (select ID from T order by ID); begin open C; fetch C into X; close C; suspend; end^
create procedure A44 returns (X integer) as begin select sum(ID) + count(*) * 2 from T into X; suspend; end^
create procedure A45 returns (X integer) as begin X = (select A from P rows 1); suspend; end^
create procedure A46 returns (X varchar(30)) as begin X = 'a' || coalesce(cast(null as integer), '<n>') || ascii_char(10) || x'0A'; suspend; end^
create procedure A47 returns (X integer) as declare function F1 (Z integer) returns boolean as begin return Z = 1; end begin if (F1(1)) then X = 1; suspend; end^
create procedure A48 returns (X integer) as declare function F1 returns integer deterministic as begin return rdb$get_context('SYSTEM', 'LOCK_TIMEOUT'); end begin X = F1(); suspend; end^
create procedure A50 returns (X integer) as begin for select ID from T H as cursor C do begin update T H set H.W = 1 where current of C; X = C.ID; suspend; end end^
create procedure A51 returns (X integer) as begin for select first 1 ID from T order by ID desc as cursor C do begin X = C.ID; suspend; end end^
create procedure A52 returns (X integer) as begin for select first 2 skip 1 a.ID, b.TID Q from T a left join U b on b.TID = a.ID where a.ID > 0 order by a.ID as cursor C do begin X = C.ID + C.Q; suspend; end end^
create procedure A53 returns (X integer) as declare N integer = 1; begin X = (select first 1 ID from T where ID > 1 order by ID desc); X = (select ID from T rows 1); X = (select first (:N) ID from T); X = (select ID from T where ID = 2 order by S, ID desc rows 1); suspend; end^
create procedure A54 returns (X integer) as begin select ID, W from T where not exists (select * from U where TID = T.ID) order by 1 rows 1 into X, X; suspend; end^
create procedure A55 returns (X integer) as begin X = iif(1 = 1, SEQNO(), 0) + case X when 1 then SEQNO() else null end; suspend; end^
create procedure A56 returns (X bigint) as begin X = coalesce(X, current_connection); suspend; end^
create view W6 as select count(*) C, max(W) M from T having count(*) > 0^
create view W7 as select x.ID, x.N from (select ID, count(*) N from T group by ID) x left join U on U.TID = x.ID^
create view W11 as select (select min(ID) from T) MI, (select max(ID) from T) MA from RDB$DATABASE^
create view W12 as select U.ID, cast(T.S as varchar(5)) || '.' S from U join T on T.ID = U.TID where T.S is not null^
create procedure APU1 (P1 integer) as begin for select ID from T as cursor CX do update T A set A.W = :P1 where current of CX; end^
create procedure APU2 (P1 integer) as begin for select ID from T as cursor CX do update T A set W = :P1 where current of CX; end^
create procedure AFW1 returns (R1 integer) as begin for select first 1 count(*) over () from T A join U B on A.ID = B.TID into :R1 do suspend; end^
create procedure AFW2 returns (R1 integer) as begin for select first 2 skip 1 row_number() over (order by B.ID) from T A join U B on A.ID = B.TID into :R1 do suspend; end^
create procedure AFW3 returns (R1 integer, R2 integer) as begin for select first 2 B.ID, sum(B.ID) over (partition by A.ID) from T A join U B on A.ID = B.TID order by B.ID desc into :R1, :R2 do suspend; end^
create procedure AFG1 returns (R1 integer, R2 integer) as begin for select first 1 A.ID, count(*) from T A join U B on A.ID = B.TID group by A.ID order by 2 desc into :R1, :R2 do suspend; end^
create trigger TR for T active before insert or update or delete position 0 as declare V varchar(30) = ''; begin if (inserting) then new.ID = coalesce(new.ID, 1); V = iif(not inserting, old.ID, new.ID) || iif(inserting, 'I', iif(updating, 'U', 'D')); end^
create trigger TR2 for T active before update as begin new.W = (select count(*) from U where U.TID = new.ID); end^
create trigger TC inactive on connect as begin if (rdb$get_context('SYSTEM', 'X') is null) then exit; end^
set term ;^
commit;
