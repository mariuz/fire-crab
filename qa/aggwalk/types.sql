create table n(id int, a int, b bigint); insert into n values(1,2,3); commit; set term ^;
create function cb(p int) returns bigint as begin return p*2; end^ create function cn(p int) returns numeric(18,2) as begin return p*2; end^ create function ci(p int) returns int as begin return p*2; end^
create function cd(p int) returns double precision as begin return p*2; end^ create function c1(p int) returns int128 as begin return p*2; end^ create function cf(p int) returns decfloat(16) as begin return p*2; end^
set term ;^ commit; set sqlda_display on;
select sum(cb(a)), sum(cn(a)), sum(ci(a)), sum(cd(a)), sum(c1(a)), sum(cf(a)) from n; select avg(cb(a)), avg(cn(a)), avg(ci(a)), avg(cd(a)), avg(c1(a)), avg(cf(a)) from n; select max(cb(a)), sum(cb(a)+1), sum(cb(a)*2), sum(cb(a)+b) , avg(cb(a)*2) from n; select sum(b), sum(b+1), sum(cb(1)), sum(coalesce(cb(a),0)) from n;
select sum(x) from (select cb(a) x from n);
select cn(a)*2, -cn(a), abs(cn(a)), cn(a)+1, cn(a)/2, cb(a)*2 from n;
