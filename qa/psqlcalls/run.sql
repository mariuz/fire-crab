create exception E1 'e'; create exception E2 'x @1 y @2';
create table T (ID integer, W integer, S varchar(20), D timestamp, B blob);
insert into T (ID, W, S) values (1, 10, 'ab'); insert into T (ID, W, S) values (2, null, 'cd'); insert into T (ID, W, S) values (3, 30, null); commit;
create table U (ID integer, TID integer); insert into U values (1, 1); insert into U values (2, 3); commit;
create domain DI as integer; create domain DS as varchar(20);
set term ^;
create function SEQNO returns integer as begin return 10; end^
create function BF (A integer) returns boolean as begin return A = 1; end^
create procedure P (I integer default 1) returns (A integer, B varchar(5)) as begin A = 1; B = 'x'; suspend; A = 2; B = null; suspend; end^
create function ADDW (A integer, B integer) returns integer as begin return A + B; end^
create function NULLF returns integer as begin return null; end^
create function NMF (A varchar(9)) returns varchar(9) as begin return A; end^
create function WRF (A integer) returns integer as begin insert into U values (:A, 88); return A; end^
create sequence G^
create function NEXTG returns integer as begin return gen_id(G, 1); end^
create procedure PW (I integer) as begin insert into U values (:I, 55); end^
set term ;^ 
commit;
set heading off;
set term ^; create procedure Z1 returns (X integer, Y varchar(40)) as begin if (SEQNO() containing '1') then X = 1; suspend; end^ set term ;^
commit;
select 'case 1' from RDB$DATABASE; select * from Z1; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z2 returns (X integer, Y varchar(40)) as begin if (BF(1) or 'abc' containing 'Z') then X = 1; suspend; end^ set term ;^
commit;
select 'case 2' from RDB$DATABASE; select * from Z2; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z3 returns (X integer, Y varchar(40)) as begin update T set W = SEQNO() where ID = 1; X = row_count; suspend; end^ set term ;^
commit;
select 'case 3' from RDB$DATABASE; select * from Z3; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z4 returns (X integer, Y varchar(40)) as begin update T set W = SEQNO() + ID where BF(ID); X = row_count; suspend; end^ set term ;^
commit;
select 'case 4' from RDB$DATABASE; select * from Z4; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z5 returns (X integer, Y varchar(40)) as begin update T set W = ADDW(ID, W); X = row_count; suspend; end^ set term ;^
commit;
select 'case 5' from RDB$DATABASE; select * from Z5; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z6 returns (X integer, Y varchar(40)) as begin insert into T (ID, W) values (SEQNO(), ADDW(1, 2)); X = row_count; suspend; end^ set term ;^
commit;
select 'case 6' from RDB$DATABASE; select * from Z6; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z7 returns (X integer, Y varchar(40)) as begin insert into T (ID, W) select SEQNO() + ID, ADDW(ID, 2) from T; X = row_count; suspend; end^ set term ;^
commit;
select 'case 7' from RDB$DATABASE; select * from Z7; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z8 returns (X integer, Y varchar(40)) as begin delete from T where BF(ID); X = row_count; suspend; end^ set term ;^
commit;
select 'case 8' from RDB$DATABASE; select * from Z8; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z9 returns (X integer, Y varchar(40)) as begin delete from T where W = SEQNO(); X = row_count; suspend; end^ set term ;^
commit;
select 'case 9' from RDB$DATABASE; select * from Z9; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z10 returns (X integer, Y varchar(40)) as begin select W from T where ID = ADDW(0, 1) into X; suspend; end^ set term ;^
commit;
select 'case 10' from RDB$DATABASE; select * from Z10; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z11 returns (X integer, Y varchar(40)) as begin select max(ADDW(ID, 1)) from T into X; suspend; end^ set term ;^
commit;
select 'case 11' from RDB$DATABASE; select * from Z11; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z12 returns (X integer, Y varchar(40)) as begin select ADDW(ID, W) from T where ID = 1 into X; suspend; end^ set term ;^
commit;
select 'case 12' from RDB$DATABASE; select * from Z12; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z13 returns (X integer, Y varchar(40)) as begin for select ID, ADDW(ID, 5) from T where not BF(ID) order by ID into X, X do suspend; end^ set term ;^
commit;
select 'case 13' from RDB$DATABASE; select * from Z13; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z14 returns (X integer, Y varchar(40)) as begin X = ADDW((select max(ID) from T), 1); suspend; end^ set term ;^
commit;
select 'case 14' from RDB$DATABASE; select * from Z14; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z15 returns (X integer, Y varchar(40)) as begin X = ADDW(ADDW(1, 2), SEQNO()); suspend; end^ set term ;^
commit;
select 'case 15' from RDB$DATABASE; select * from Z15; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z16 returns (X integer, Y varchar(40)) as begin while (ADDW(coalesce(X, 0), 0) < 3) do begin X = coalesce(X, 0) + 1; insert into U values (:X, 100); end suspend; end^ set term ;^
commit;
select 'case 16' from RDB$DATABASE; select * from Z16; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z17 returns (X integer, Y varchar(40)) as begin in autonomous transaction do insert into U values (SEQNO(), 77); select count(*) from U where TID = 77 into X; suspend; end^ set term ;^
commit;
select 'case 17' from RDB$DATABASE; select * from Z17; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z18 returns (X integer, Y varchar(40)) as begin if (BF(2)) then exception E1; X = SEQNO(); insert into U values (1, 78); suspend; end^ set term ;^
commit;
select 'case 18' from RDB$DATABASE; select * from Z18; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z19 returns (X integer, Y varchar(40)) as begin X = SEQNO(); insert into U values (1, 78); exception E2 using (ADDW(1, 1), 'b'); when any do begin X = gdscode; suspend; end end^ set term ;^
commit;
select 'case 19' from RDB$DATABASE; select * from Z19; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z20 returns (X integer, Y varchar(40)) as begin execute statement ('select ' || SEQNO() || ' from RDB$DATABASE') into X; suspend; end^ set term ;^
commit;
select 'case 20' from RDB$DATABASE; select * from Z20; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z21 returns (X integer, Y varchar(40)) as begin execute statement ('insert into U values (?, ?)') (SEQNO(), ADDW(1, 1)); X = row_count; suspend; end^ set term ;^
commit;
select 'case 21' from RDB$DATABASE; select * from Z21; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z22 returns (X integer, Y varchar(40)) as begin execute procedure PW(SEQNO()); X = SEQNO(); suspend; end^ set term ;^
commit;
select 'case 22' from RDB$DATABASE; select * from Z22; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z23 returns (X integer, Y varchar(40)) as begin execute procedure PW(ADDW(1, 2)); select count(*) from U where TID = 55 into X; suspend; end^ set term ;^
commit;
select 'case 23' from RDB$DATABASE; select * from Z23; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z24 returns (X integer, Y varchar(40)) as begin rdb$set_context('USER_SESSION', 'A', SEQNO()); X = rdb$get_context('USER_SESSION', 'A'); insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 24' from RDB$DATABASE; select * from Z24; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z25 returns (X integer, Y varchar(40)) as begin X = NEXTG(); insert into U values (:X, NEXTG()); suspend; end^ set term ;^
commit;
select 'case 25' from RDB$DATABASE; select * from Z25; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z26 returns (X integer, Y varchar(40)) as begin X = iif(BF(1), SEQNO(), 0); insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 26' from RDB$DATABASE; select * from Z26; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z27 returns (X integer, Y varchar(40)) as begin X = case when BF(3) then 1 when ADDW(1, 1) = 2 then 5 end; insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 27' from RDB$DATABASE; select * from Z27; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z28 returns (X integer, Y varchar(40)) as begin X = WRF(3); suspend; end^ set term ;^
commit;
select 'case 28' from RDB$DATABASE; select * from Z28; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z29 returns (X integer, Y varchar(40)) as begin Y = 'a' || SEQNO() || upper(NMF('x')); insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 29' from RDB$DATABASE; select * from Z29; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z30 returns (X integer, Y varchar(40)) as begin X = coalesce(NULLF(), SEQNO()); insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 30' from RDB$DATABASE; select * from Z30; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z31 returns (X integer, Y varchar(40)) as begin X = cast(NMF('5') as integer); insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 31' from RDB$DATABASE; select * from Z31; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z32 returns (X integer, Y varchar(40)) as begin if (NMF('q') in ('q', 'z') and ADDW(1, 1) between 1 and 3) then X = 1; insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 32' from RDB$DATABASE; select * from Z32; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z33 returns (X integer, Y varchar(40)) as begin if (exists(select * from T where ID = ADDW(0, 1))) then X = 1; insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 33' from RDB$DATABASE; select * from Z33; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z34 returns (X integer, Y varchar(40)) as begin merge into U using (select ADDW(0, 1) I from RDB$DATABASE) S on U.ID = S.I when matched then update set TID = SEQNO(); X = row_count; suspend; end^ set term ;^
commit;
select 'case 34' from RDB$DATABASE; select * from Z34; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z35 returns (X integer, Y varchar(40)) as begin update or insert into U (ID, TID) values (SEQNO(), 5) matching (ID); X = row_count; suspend; end^ set term ;^
commit;
select 'case 35' from RDB$DATABASE; select * from Z35; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z36 returns (X integer, Y varchar(40)) as begin insert into U (ID) values (SEQNO()) returning ADDW(ID, 1) into X; suspend; end^ set term ;^
commit;
select 'case 36' from RDB$DATABASE; select * from Z36; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z37 returns (X integer, Y varchar(40)) as begin for select ID from T as cursor C do begin update T set W = SEQNO() where current of C; X = C.ID; suspend; end end^ set term ;^
commit;
select 'case 37' from RDB$DATABASE; select * from Z37; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z38 returns (X integer, Y varchar(40)) as begin select first 1 ID from T order by ADDW(ID, 1) desc into X; insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 38' from RDB$DATABASE; select * from Z38; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
set term ^; create procedure Z39 returns (X integer, Y varchar(40)) as begin select ADDW(ID, 1), count(*) from T where ID = 1 group by 1 into X, X; insert into U values (1, 1); suspend; end^ set term ;^
commit;
select 'case 39' from RDB$DATABASE; select * from Z39; select 'T', T.ID, T.W from T; select 'U', U.* from U; rollback;
delete from U where TID in (77, 1000);
commit;
