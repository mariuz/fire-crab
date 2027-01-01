create table s (i integer, u varchar(12) character set utf8 collate unicode_ci, d varchar(12) character set iso8859_1 collate de_de, n varchar(12) character set win1250 collate win_cz_ci_ai, a varchar(12) character set utf8 collate unicode_ci_ai, w varchar(3000) character set utf8);
commit;
set term ^; execute block as declare i integer = 0; declare t varchar(12) character set utf8; begin
 while (i < 400) do begin
  t = decode(mod(i*7, 23), 0, 'a', 1, 'A', 2, 'ä', 3, 'ß', 4, 'ss', 5, 'co-op', 6, 'coop', 7, 'CO-OP', 8, null, 9, '', 10, 'a ', 11, 'Ä', 12, 'e', 13, 'é', 14, 'É', 15, 'ch', 16, 'c', 17, 'h', 18, 'CH', 19, 'x-', 20, '-x', 21, 'x', 'Z');
  insert into s values (:i, :t, :t, :t, :t, :t); i = i + 1; end end^ set term ;^
commit;
create view k as select u, d, n, a, min(i) i from s where i < 46 group by u, d, n, a;
select first 30 i, u from s order by u, i; select first 30 i, d from s order by d desc, i; select first 30 i, n from s order by n nulls last, i desc; select first 30 i, a from s order by a desc nulls first, i;
select first 30 skip 100 i, u, d from s order by d, u desc, i;
select list(i) from (select i from s order by u, d, i rows 60); select list(i) from (select i, w from s order by n, i rows 60);
select count(distinct u), count(distinct d), count(distinct n), count(distinct a), count(distinct i) from s;
select count(distinct u collate unicode), count(distinct upper(d)), count(distinct d || 'x') from s;
select count(*) from s group by u; select count(*), max(i) from s group by d; select count(*) from s group by n; select count(*) from s group by a, d;
select count(*) from s x join s y on x.u = y.u; select count(*) from s x join s y on x.d = y.d; select count(*) from s x join s y on x.n = y.n; select count(*) from s x join s y on x.a = y.a;
select count(*), count(y.i) from s x left join s y on x.d = y.d and y.i < 40; select count(*), count(x.i) from s x right join s y on x.u = y.u and x.i < 9;
select count(*), count(x.i), count(y.i) from (select * from s where i < 30) x full join (select * from s where i > 380) y on x.n = y.n;
select count(*) from s x join s y on x.u = y.a; select count(*) from s x join s y on x.u collate unicode = y.u; select count(*) from s x join s y on upper(x.d) = y.d;
select x.i, y.i from s x join s y on x.d = y.d and x.i < 12 and y.i between 30 and 70 order by 1, 2;
select i, rank() over (order by u) r, dense_rank() over (order by d) e, count(*) over (partition by n) c from s where i < 50 order by i;
select count(*) from s where d in (select d from s where i < 9); select count(*) from s x where not exists (select 1 from s y where y.a = x.a and y.i > 390);
