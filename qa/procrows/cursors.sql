set term ^;
create procedure pn returns(o int) as begin o=1; suspend; o=null; suspend; o=3; suspend; end^
create procedure ps(a int) returns(o int) as begin o=a; suspend; end^
create procedure c1 as declare c cursor for (select o from pn); begin open c; end^
create procedure c2 as declare c cursor for (select o from pn z); begin open c; end^
create procedure c3 as declare c cursor for (select o from ps(3)); begin open c; end^
create procedure c4 as declare c cursor for (select o from ps(3) z); begin open c; end^
create procedure c5 as declare i int; begin for select o from pn into i as cursor c do i=1; end^
create procedure c6 as declare i int; begin for select o from ps(1) z into i as cursor c do i=1; end^
create procedure c7 as declare c cursor for (select z.o,y.o oo from ps(3) z join pn y on y.o=z.o); begin open c; end^
set term ;^
commit; set blob all; set list on; select rdb$procedure_name,rdb$procedure_blr from rdb$procedures where rdb$procedure_name starting 'C' order by 1;
