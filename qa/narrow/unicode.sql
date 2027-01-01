create collation win1252_unicode for win1252;
create collation w1_u for win1251 from external ('WIN1251_UNICODE');
create collation w1_ci for win1251 from external ('WIN1251_UNICODE') case insensitive;
create collation w1_ci_ai for win1252 from win1252_unicode pad space case insensitive accent insensitive;
create collation w1_num for win1252 from win1252_unicode pad space 'NUMERIC-SORT=1';
create collation w1_es for win1252 from win1252_unicode 'LOCALE=es_ES';
create collation nothing_unicode for win1252;
create collation w1_x for win1252 from external ('WIN1251_UNICODE');
commit;
set list on;
select rdb$collation_name, rdb$collation_id, rdb$character_set_id, rdb$collation_attributes, rdb$base_collation_name, cast(rdb$specific_attributes as varchar(200)) sp from rdb$collations where rdb$system_flag = 0 order by 1;
set list off;
create table t (id int, a varchar(8) character set win1252 collate win1252_unicode, b varchar(8) character set win1252 collate w1_ci_ai,
  c varchar(8) character set win1251 collate w1_ci, d varchar(8) character set win1252 collate w1_num, e varchar(8) character set win1252 collate w1_es);
commit;
set term ^;
execute block as
declare n int = 0; declare w varchar(8) character set win1252;
begin
  for select trim(x) from (select 'a' x from rdb$database union all select 'A' from rdb$database union all select 'ñ' from rdb$database union all select 'N' from rdb$database union all select 'nz' from rdb$database union all select 'é' from rdb$database union all select 'E' from rdb$database union all select 'ß' from rdb$database union all select 'ss' from rdb$database union all select 'a10' from rdb$database union all select 'a9' from rdb$database union all select 'a-b' from rdb$database) q into w do
  begin
    n = n + 1;
    insert into t (id, a, b, c, d, e) values (:n, :w, :w, iif(ascii_val(:w) < 128, :w, 'ж'), :w, :w);
  end
end^
set term ;^
commit;
select list(id) a from (select id from t order by a, id);
select list(id) b from (select id from t order by b, id);
select list(id) c from (select id from t order by c, id);
select list(id) d from (select id from t order by d, id);
select list(id) e from (select id from t order by e, id);
select count(distinct a), count(distinct b), count(distinct c), count(distinct d), count(distinct e) from t;
select id from t where b = 'A' order by id;
select id from t where b = 'n' order by id;
select id from t where b like 'e%' order by id;
select id from t where c containing 'A' order by id;
select id from t where c = 'Ж' order by id;
create unique index ua on t (a);
create index ib on t (b);
create index ic on t (c);
create index ie on t (e);
commit;
select id from t where a = 'a' order by id;
select id from t where b = 'n' order by id;
select id from t where c starting with 'A' order by id;
select id from t where e > 'n' order by id;
select b, count(*) from t group by b order by 2, 1;
select upper(a), lower(b) from t order by id;
