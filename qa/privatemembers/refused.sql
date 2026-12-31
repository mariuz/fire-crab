set term ^;
create package h1 as begin function f(a int) returns int; procedure p(a int=8) returns(r int); function d(a int, b int=5) returns int; end^
create package body h1 as begin
 function f(a int) returns int as begin return hidden(a); end
 function hidden(a int) returns int as begin return a; end
 procedure p(a int) returns(r int) as begin r=1; suspend; end
 function d(a int, b int) returns int as begin return a*b; end
end^
create package body h1 as begin
 function f(a int) returns int as begin return d(a)+d(a,2); end
 procedure p(a int) returns(r int) as begin r=a; suspend; end
 function d(a int, b int) returns int as begin return a*b; end
end^
select h1.f(2) from rdb$database^
create package h2 as begin function f(a int) returns int; end^
create package body h2 as begin
 procedure q(a int, b int = 4) returns(r int) as begin r=a*b; suspend; end
 function f(a int) returns int as declare x int; begin execute procedure q(a) returning_values x; return x+(select sum(r) from q(:a)); end
end^
select h2.f(2) from rdb$database^
create package h3 as begin procedure a1; end^
create package body h3 as begin
 procedure b1 as begin execute procedure a1; end
 procedure a1 as declare n int; begin n=1; if (n=2) then execute procedure b1; end
end^
execute procedure h3.a1^
create package h4 as begin function fa(n int) returns int; end^
create package body h4 as begin
 function fa(n int) returns int;
 function fa(n int) returns int as begin return 1; end
end^
create package body h4 as begin
 function fb(n int) returns int;
 function fa(n int) returns int as begin return case when n=0 then 1 else h4.fb(n-1)+1 end; end
 function fb(m int) returns int as begin return m; end
end^
create package body h4 as begin
 function fb(n int) returns int;
 function fa(n int) returns int as begin return case when n=0 then 1 else h4.fb(n-1)+1 end; end
 function fb(n bigint) returns int as begin return n; end
end^
create package body h4 as begin
 function fb(n int) returns int;
 function fa(n int) returns int as begin return case when n=0 then 1 else h4.fb(n-1)+1 end; end
 function fb(n int=3) returns int as begin return n; end
end^
create package h6 as begin function fa(n int) returns int; end^
create package body h6 as begin
 function fb(n int=5) returns int;
 function fa(n int) returns int as begin return case when n=0 then fb() else h6.fb(n-1)+1 end; end
 function fb(n int) returns int as begin return case when n<=1 then n*10 when n=5 then 7 else n end; end
end^
select h6.fa(3) from rdb$database^
create package h5 as begin procedure a1; end^
create package body h5 as begin
 procedure b1; procedure b1;
 procedure a1 as begin end
 procedure b1 as begin end
end^
create package body h5 as begin end^
create package body h5 as begin procedure a1 as begin end procedure b1(x int) as begin end procedure b1(x int) as begin end end^
 create procedure p1(a int default 5, b int=6, c varchar(9)=  'X  y', d int  default   -7, e int = null) as begin end^
create function f1(a int
  default
 5, b date default current_date) returns int as begin return 1; end^
create package k as begin procedure p(a int default 5, b int=6); function f(a int  =  2) returns int; end^
create table t(a int default 5, b int  default   -7)^ create domain d as int default   3^
create procedure p2 as begin execute procedure nosuch(3); end^
create function f2 returns int as begin execute procedure nosuch(3); return 1; end^
create function f3 returns int as begin return nosuch(3); end^
create procedure p3 as declare i int; begin i=nosuch(3)+1; end^
create procedure p4 as declare i int; begin i=k.nosuch(3)+1; end^
create procedure p5 as declare i int; begin execute procedure k.nosuch(3); end^
create procedure p6 as declare i int; begin select a from nosuch into i; end^
create trigger tr for t before insert as begin execute procedure nosuch(3); end^
create trigger tr for t before insert as begin new.a=nosuch(3); end^
alter procedure p1 as begin execute procedure nosuch(3); end^
create or alter procedure p1 as begin execute procedure nosuch(3); end^
create or alter function f1 returns int as begin return nosuch(3); end^
recreate procedure p1 as begin execute procedure nosuch(3); end^
create package body k as begin procedure p(a int, b int) as begin execute procedure nosuch(3); end function f(a int) returns int as begin return 1; end end^
create package body k as begin procedure p(a int, b int) as begin end function f(a int) returns int as begin return nosuch(1); end end^
create package body k as begin procedure p(a int, b int) as begin end function f(a int) returns int as begin return a+(select first 1 r from k.zz(1)); end end^
set term ;^
commit;
set list on;
select '['||cast(rdb$default_source as varchar(80))||']' d from rdb$procedure_parameters where rdb$system_flag=0;
select '['||cast(rdb$default_source as varchar(80))||']' d from rdb$function_arguments where rdb$system_flag=0 and rdb$default_source is not null;
select '['||cast(rdb$default_source as varchar(80))||']' d from rdb$relation_fields where rdb$relation_name='T';
select '['||cast(rdb$default_source as varchar(80))||']' d from rdb$fields where rdb$field_name='D';
