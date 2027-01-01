create table c9 (f1 varchar(3), cf computed by (f1 || f1));
alter table c9 alter cf type varchar(30) computed by (f1 || ' - ');
commit; select rf.rdb$field_name, f.rdb$field_length, f.rdb$character_length, f.rdb$character_set_id, f.rdb$collation_id from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name=rf.rdb$field_source where rdb$relation_name='C9';
insert into c9 values ('abc'); select cf from c9; set sqlda_display; select cf from c9; set sqlda_display off;
alter table c9 alter cf computed by (f1 || ' - ');
commit; select rf.rdb$field_name, f.rdb$field_length, f.rdb$character_length, f.rdb$character_set_id, f.rdb$collation_id from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name=rf.rdb$field_source where rdb$relation_name='C9';
alter table c9 alter cf type char(5) character set win1252 computed by (f1);
commit; select rf.rdb$field_name, f.rdb$field_length, f.rdb$character_length, f.rdb$character_set_id, f.rdb$collation_id from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name=rf.rdb$field_source where rdb$relation_name='C9';
alter table c9 add q computed by (nope+1);
create table c10 (a int, b computed by (c10.nope));
create table c11 (a int,
  b computed by (a + (select max(nope) from c9)));
create table c12 (a int, b computed by (b+1));
create table c13 (b computed by (a+1), a int);
