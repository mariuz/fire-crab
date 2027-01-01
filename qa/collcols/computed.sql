create domain dm varchar(5) character set iso8859_1 collate de_de;
create table a (x dm, y dm collate fr_fr, k dm collate pt_br, e varchar(3) character set iso8859_1 collate es_es, p computed by (x||y), r computed by (x||'a'), l computed by (k||x), m computed by (e||x), n computed by ('a'||x), o computed by (coalesce(y,x)));
commit; create unique index ik on a(k); commit;
insert into a(k,x,y) values ('B','b','b'); insert into a(k,x) values ('b','B');
select rf.rdb$field_name, rf.rdb$collation_id, f.rdb$collation_id from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name=rf.rdb$field_source where rf.rdb$relation_name='A' order by 1;
select * from a order by p, l;
drop index ik; commit;
