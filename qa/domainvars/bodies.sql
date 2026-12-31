create domain dc as int check(value>0); create domain dnn as int not null; create domain dd as numeric(9,2) default 5 not null; create domain ds as smallint check(value<100);
create table t(id int, a int, b int); create table l(id int, w varchar(20)); commit;
set term ^;
create trigger tb for t before insert or update as declare v dc; declare w dd; begin if (new.b=1) then v=new.a; if (new.b=2) then w=null; new.a=new.a+w; end^
create trigger ta for t after insert as declare v dc; begin if (new.b=3) then begin v=-1; end insert into l values(new.id,'after'); end^
create package pk as begin function h(a dc) returns dc; function f(a dc) returns int; procedure p(a dc) returns(r dc); procedure q(a int) returns(r dnn); end^
create package body pk as begin
 function h(a dc) returns dc as begin return a-5; end
 function f(a dc) returns int as begin return h(a); end
 procedure p(a dc) returns(r dc) as begin r=a-5; suspend; end
 procedure q(a int) returns(r dnn) as declare v dc; begin if (a>0) then v=a; r=v; suspend; end
end^
set term ;^ commit;
insert into t values(1,10,0); insert into t values(2,10,1); insert into t values(3,-10,1); insert into t values(4,10,2); insert into t values(5,10,3); update t set b=1; update t set a=-1,b=1; select * from t order by id; select * from l order by id;
select pk.f(9) from rdb$database; select pk.f(4) from rdb$database; select pk.f(-4) from rdb$database; select * from pk.p(9); select * from pk.p(4); execute procedure pk.p(-4); execute procedure pk.q(1); execute procedure pk.q(-1);
set term ^;
execute block returns(r dc) as begin r=-1; suspend; end^
execute block returns(r dnn) as begin suspend; end^
execute block as declare v dc; begin v=-1; end^
execute block returns(r dc) as declare v dd; begin r=v; suspend; r=-1; suspend; end^
execute block returns(r dc) as begin for select a-14 from t order by id desc into r do suspend; end^
execute block returns(z int) as declare procedure q(a dc) returns(b dc) as begin b=a-5; suspend; end begin execute procedure q(-1) returning_values z; suspend; end^
execute block returns(z int) as declare procedure q(a dc) returns(b dc) as begin b=a-5; suspend; end begin execute procedure q(1) returning_values z; suspend; end^
execute block returns(z int) as declare function q(a dc) returns dc as begin return a-5; end begin z=q(1); suspend; end^
execute block returns(z int) as declare function q(a dc) returns dc as declare w ds; begin w=a; return a-5; end begin z=q(10); suspend; z=q(100); suspend; end^
execute block returns(z int) as declare function q(a dc) returns dc as begin return a-5; end begin z=q(-1); suspend; when any do begin z=sqlcode; suspend; end end^
execute block returns(z int, y varchar(10)) as declare v dc=3; begin z=v; v=null; y=coalesce(v,'null'); suspend; v=0; when any do begin z=v; y=sqlstate; suspend; end end^
execute block returns(z int) as declare v dc; declare i int=3; begin while (i>-2) do begin v=i; z=v; suspend; i=i-1; end end^
execute block returns(z int) as begin insert into t values(6,-3,1); suspend; end^
execute block returns(z int) as begin insert into t values(7,7,0); z=pk.f(1); suspend; end^
set term ;^ select * from t order by id; commit;
