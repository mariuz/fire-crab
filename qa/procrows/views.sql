create table t(id int primary key,k int,n int); create domain dm as numeric(9,2);
set term ^;
create procedure ps(a int) returns(o int,n numeric(9,2),s varchar(5)) as begin o=a; suspend; end^
create package pk as begin procedure pp(a int) returns(o int); end^
create package body pk as begin procedure pp(a int) returns(o int) as begin o=a; suspend; end end^
set term ;^
set term ^;
create procedure pn returns(o int) as begin o=7; suspend; end^
set term ;^
create view v0 as select o,n,s from ps(4) where o>1;
create view v1 as select t.id,p.o,p.n+1 x from t join ps(t.id) p on p.o<3;
create view v3 as select p.o from pk.pp(2) p;
create view v5(a,b) as select t.id,p.s from t left join ps(t.id) p on p.o=t.id;
create view v6 as select ps.o from ps(1);
create view v7 as select z.o,z.x from (select o,n x from ps(3)) z;
create view v8 as select o from ps(1) union all select id from t;
create view v9 as select id,(select sum(o) from ps(t.id)) s from t;
create view va as select * from ps(2);
create view vb as select p.*, t.k from t, ps(t.id) p;
create view vc(m) as select max(o) from ps(4);
create view vd as select distinct o from ps(4) p;
create view ve as select first 1 o from ps(4) order by o;
create view vf(a,b) as select o,count(*) from ps(4) group by o;
create view vg as select upper(s) u, o from ps(3) as p;
create view vh as select o from pk.pp(3);
create view vi as select pp.o from pk.pp(3);
create view vj as select id from t where exists(select 1 from ps(t.id) p where p.o=t.id);
create view vk as select id from t where id in (select o from ps(2));
create view vl as select v.o, t.id from v0 v join t on t.id=v.o;
create view vm as select z.x from (select p.o x from ps(3) p where p.o>1) z;
create view vn as select z.x from (select o x from pn) z;
create view vo as select o from pn;
create view vq as select o from ps(1) union select o from ps(2);
create view vr(a) as select o+1 from ps(1) with check option;
create view vt as select o+1 from ps(1);
commit; set list on; set blob all;
select v.rdb$view_name,v.rdb$relation_name,v.rdb$view_context,'|'||v.rdb$context_name||'|' cn,v.rdb$context_type,v.rdb$package_name,v.rdb$relation_schema_name,v.rdb$schema_name from rdb$view_relations v order by 1,3;
select rdb$dependent_name,rdb$depended_on_name,rdb$field_name,rdb$dependent_type,rdb$depended_on_type,rdb$package_name from rdb$dependencies where rdb$dependent_name starting 'V' order by 1,2,3,4,5;
select rf.rdb$relation_name,rf.rdb$field_name,rf.rdb$base_field,rf.rdb$view_context,rf.rdb$field_source,rf.rdb$update_flag,f.rdb$computed_blr,f.rdb$field_type,f.rdb$field_length,f.rdb$field_scale,f.rdb$field_sub_type,f.rdb$computed_source,f.rdb$field_precision from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name=rf.rdb$field_source where rf.rdb$relation_name starting 'V' order by 1,rf.rdb$field_position;
select rdb$relation_name,rdb$dbkey_length,rdb$view_blr from rdb$relations where rdb$relation_name starting 'V' order by 1;
set list off;
insert into t values(1,1,1); insert into t values(2,1,1);commit;
select 'v0' n, x.* from v0 x;
select 'v1' n, x.* from v1 x;
select 'v3' n, x.* from v3 x;
select 'v5' n, x.* from v5 x;
select 'v6' n, x.* from v6 x;
select 'v7' n, x.* from v7 x;
select 'v8' n, x.* from v8 x;
select 'v9' n, x.* from v9 x;
select 'va' n, x.* from va x;
select 'vb' n, x.* from vb x;
select 'vc' n, x.* from vc x;
select 'vd' n, x.* from vd x;
select 've' n, x.* from ve x;
select 'vf' n, x.* from vf x;
select 'vg' n, x.* from vg x;
select 'vh' n, x.* from vh x;
select 'vi' n, x.* from vi x;
select 'vj' n, x.* from vj x;
select 'vk' n, x.* from vk x;
select 'vl' n, x.* from vl x;
select 'vm' n, x.* from vm x;
select 'vn' n, x.* from vn x;
select 'vo' n, x.* from vo x;
select 'vq' n, x.* from vq x;
commit; drop view v3; drop view vh; drop view vi; drop package pk; commit;
