create table c3 (i decimal(15,2)); insert into c3 values (1.5); commit;
select i+999999999999.99 from c3; select +i+999999999999.99 from c3;
create table c4 (i decimal(15,2), j computed by (i+9999999.99));
create table c5 (i decimal(15,2), j computed by (i+99999999.99));
create table c6 (i decimal(15,2), j computed by (i+2147483648));
create table c7 (i decimal(15,2), j computed by (999999999999.99));
create table c8 (i decimal(15,2), j computed by (i*99999999.99));
commit; insert into c8(i) values (2); select * from c8;
