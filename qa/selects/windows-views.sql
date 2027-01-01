create table tlog_done(id int, old_id int, new_id int, op char(3), rec_vers int, snap_no int, dts timestamp, who varchar(20));
commit;
create view w1 as select d.old_id, dense_rank()over(order by d.rec_vers) as rk from (select d.id, d.old_id, d.rec_vers from tlog_done d) d;
create view w2 as select d.old_id, dense_rank()over(order by d.rec_vers) as rk, d.rec_vers as rv from (select d.id, d.old_id, d.rec_vers from tlog_done d) d order by d.id;
create view w3 as select d.old_id, d.rec_vers as rv from (select d.id, d.old_id, d.rec_vers from tlog_done d) d order by d.id;
create view w4 as select d.old_id, d.rec_vers as rv from tlog_done d order by d.id;
create view w5 as select d.old_id, dense_rank()over(order by d.rec_vers) as rk from tlog_done d order by d.id;
create view w6 as
    select
         d.old_id
        ,d.new_id
        ,d.op
        ,dense_rank()over(order by d.rec_vers) as rec_vers_rank
        ,dense_rank()over(order by d.snap_no) as snap_no_rank
        ,d.rec_vers as rec_vers_value
        ,d.snap_no as snap_no_value
        ,dts
    from (
        select
             d.id
            ,d.old_id
            ,d.new_id
            ,d.op
            ,d.rec_vers
            ,d.snap_no
            ,d.dts
        from tlog_done d
        where d.who starting with 'worker' and d.op in ( 'ins', 'upd', 'del' )
    ) d
    order by d.id;
commit;
insert into tlog_done values(1,1,2,'ins',5,6,null,'worker1'); insert into tlog_done values(2,1,2,'upd',4,5,null,'worker1');
select * from w6; select * from w5; select * from w1; select * from w2;
select rdb$view_name, rdb$relation_name, rdb$context_name, rdb$view_context, rdb$context_type from rdb$view_relations order by 1,4;
select rdb$relation_name, rdb$field_name, rdb$field_source, rdb$base_field, rdb$view_context from rdb$relation_fields where rdb$relation_name starting 'W' order by 1, rdb$field_position;
set blob all;
select rdb$view_blr from rdb$relations where rdb$relation_name = 'W2';
select rdb$view_blr from rdb$relations where rdb$relation_name = 'W5';
