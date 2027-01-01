create collation c_cz_ci for win1250 from pxw_csy case insensitive;
create collation c_cz_ai for win1250 from pxw_csy case insensitive accent insensitive;
create collation c_cz_nopad for win1250 from pxw_csy no pad;
create collation c_es for iso8859_1 from es_es 'SPECIALS-FIRST=1';
create collation c_es0 for iso8859_1 from es_es 'SPECIALS-FIRST=0;DISABLE-COMPRESSIONS=0';
create collation c_de_ci for iso8859_1 from de_de case insensitive;
create collation c_de_ci2 for iso8859_1 from de_de case insensitive accent insensitive;
create collation c_de_ex for iso8859_1 from de_de 'DISABLE-EXPANSIONS=1';
create collation c_de_bad for iso8859_1 from de_de 'FOO=1';
create collation c_de_ml for iso8859_1 from de_de case insensitive 'MULTI-LEVEL=1';
create collation c_w for win1252 from win1252 case insensitive;
create collation c_db for dos437 from db_deu437 case insensitive;
create collation c_db2 for dos437 from db_deu437 no pad;
create collation c_x for win1252 from pxw_intl case insensitive accent insensitive;
create collation c_e for system.win1252 from external ('PXW_INTL') case insensitive;
create collation c_ee for win1252 from external ('NOSUCH');
commit;
set list on;
select rdb$collation_name, rdb$collation_id, rdb$character_set_id, rdb$collation_attributes, rdb$base_collation_name, cast(rdb$specific_attributes as varchar(200)) sp from rdb$collations where rdb$system_flag = 0 order by 1;
set list off;
recreate table t1 (id int, a varchar(10) character set win1250 collate c_cz_ci, b varchar(10) character set win1250 collate c_cz_ai, c varchar(10) character set win1250 collate c_cz_nopad, d varchar(10) character set iso8859_1 collate c_es, e varchar(10) character set iso8859_1 collate c_es0, f varchar(10) character set iso8859_1 collate c_de_ci, g varchar(10) character set iso8859_1 collate c_de_ci2, h varchar(10) character set iso8859_1 collate c_de_ex, i varchar(10) character set win1252 collate c_x);
commit;
set term ^;
execute block as
declare n int = 0; declare w varchar(10) character set octets;
begin
  for select x from (select x'61' x from rdb$database union all select x'41' from rdb$database union all select x'E1' from rdb$database union all select x'C1' from rdb$database union all select x'6368' from rdb$database union all select x'4348' from rdb$database union all select x'68' from rdb$database union all select x'69' from rdb$database union all select x'DF' from rdb$database union all select x'7373' from rdb$database union all select x'5353' from rdb$database union all select x'612D62' from rdb$database union all select x'6162' from rdb$database union all select x'6120' from rdb$database union all select x'6C6C' from rdb$database union all select x'6C7A' from rdb$database union all select x'E4' from rdb$database union all select x'6165' from rdb$database) q into w do
  begin
    n = n + 1;
    insert into t1 values (:n, :w, :w, :w, :w, :w, :w, :w, :w, :w);
  end
end^
set term ;^
commit;
select list(id) a from (select id from t1 order by a, id);
select list(id) b from (select id from t1 order by b, id);
select list(id) c from (select id from t1 order by c, id);
select list(id) d from (select id from t1 order by d, id);
select list(id) e from (select id from t1 order by e, id);
select list(id) f from (select id from t1 order by f, id);
select list(id) g from (select id from t1 order by g, id);
select list(id) h from (select id from t1 order by h, id);
select list(id) i from (select id from t1 order by i, id);
select count(distinct a), count(distinct b), count(distinct c), count(distinct d), count(distinct e), count(distinct f), count(distinct g), count(distinct h), count(distinct i) from t1;
select id from t1 where a = 'A' order by id;
select id from t1 where b = 'A' order by id;
select id from t1 where b like 'A%' order by id;
select id from t1 where a like 'a%' order by id;
select id from t1 where a starting with 'C' order by id;
select id from t1 where a containing 'H' order by id;
select id from t1 where g containing 'S' order by id;
select id from t1 where c = 'a' order by id;
select id from t1 where i in ('a', 'SS') order by id;
select id from t1 where a = (select max(a) from t1) order by id;
select b, count(*) from t1 where id in (1, 2, 5, 6, 10, 11) group by b order by b;
select min(a), max(a), min(id) from t1 where id in (1, 2, 5, 6, 10, 11);
create unique index u1 on t1 (b);
create index i2 on t1 (b);
create descending index i3 on t1 (g);
create index i4 on t1 (a, id);
commit;
select id from t1 where b = 'A' order by id;
select id from t1 where g < 'b' order by id;
select id from t1 where a = 'CH' and id > 2 order by id;
select id from t1 where b starting with 'A' order by id;
select id from t1 order by b, id;
select id from t1 where a collate c_cz_ai = 'a' order by id;
select id from t1 where a collate pxw_csy = 'a' order by id;
select a from t1 where id < 5 order by a collate pxw_hun;
select replace(a, 'A', 'x'), position('A' in a), position('A' in b) from t1 where id < 5;
select trim(leading 'A' from b), upper(b), lower(b) from t1 where id < 5;
create table bad1 (a varchar(5) character set win1252 collate win_cz);
create table bad2 (a varchar(5) character set win1252 collate nope);
set term ^;
create procedure p returns (i int) as begin for select id from t1 where a = 'A' order by id into i do suspend; end^
execute block returns (i int) as declare x varchar(5) character set win1250 collate win_cz_ci_ai = 'a'; begin if (x = 'A') then i = 1; suspend; end^
set term ;^
commit;
select * from p;
