#!/bin/bash
# DDL THE UPSTREAM SUITE WRITES and this server refused, each one many
# tests' first failure (the rerun of the 908 routine files):
#
#   1. CREATE DOMAIN the way a dump writes it - `AS` and the type on
#      separate lines, DEFAULT / NOT NULL / CHECK each on its own (75
#      refusals: the word `AS` was only read before a SPACE);
#   2. COMMENT ON [PROCEDURE | FUNCTION] PARAMETER <routine>.<name>
#      (23) - the RDB$PROCEDURE_PARAMETERS / RDB$FUNCTION_ARGUMENTS row,
#      procedures looked through before functions when no kind is
#      written, and the three "not found" answers (DYN 146 / 278 / 279);
#   3. `1.` - a point with no digit after it: blr_long in a routine, an
#      exact numeric of scale 0 in a select list. (That a bare variable
#      in an INSERT's VALUES is refused, the engine's -206, is pinned by
#      the compiler's own test: the two errors are not spelled alike.)
#   4. GRANT / REVOKE of a DDL privilege - CREATE, ALTER ANY, DROP ANY,
#      ALL over a kind of object, to users and roles, WITH GRANT OPTION:
#      the RDB$USER_PRIVILEGES rows (letter, SQL$ name, object type,
#      schema). The whole statement was refused. What this does NOT
#      cover: the SQL$ class's ACL and any enforcement (TODO.md).
#   5. COMPUTED BY over exact numerics WITH A SCALE - `(new_salary /
#      old_salary) * 100`, the employee script's SALARY_HISTORY, which
#      failed the setup of 18 tests: the result's scale, storage, sub
#      type and precision by the engine's rules, over a 21-expression
#      matrix, and the values the columns then read.
#
# One qa/probe.sh run per section: the fixture built by the engine, the
# statements run on both, results and catalog rows compared.
#
#   qa/serve-real-ddltail.sh [port]

set -u
HERE="$(dirname "$0")"
PORT="${1:-4761}"
T=$(mktemp -d /tmp/fc-ddltail.XXXXXX)
trap 'find "$T" -type f -delete; rmdir "$T" 2>/dev/null' EXIT
fail=0
section() { # <name> <errors expected> ; setup on fd 3, query on fd 4
    local name=$1 want=$2 out
    cat <&3 > "$T/setup.sql"; cat <&4 > "$T/query.sql"
    out=$(bash "$HERE/probe.sh" "ddltail-$name" "$PORT" "$T/setup.sql" "$T/query.sql" 2>&1)
    if [ "$(printf '%s\n' "$out" | /usr/bin/grep -c '^SAME$')" = 1 ] && [ "$(printf '%s\n' "$out" | /usr/bin/grep -c "SQLSTATE")" = "$want" ]; then
        echo "OK   $name ($(printf '%s\n' "$out" | wc -l) lines the same)"
    else
        echo "DIFF $name"; printf '%s\n' "$out" | head -60; fail=1
    fi
}

section domains 2 3<<'E' 4<<'Q'
create table zz (a int);
E
CREATE DOMAIN D_KEY AS
INTEGER;
CREATE DOMAIN D_LIST_ID AS
VARCHAR(1000);
CREATE DOMAIN DMN_BOOL AS
SMALLINT
DEFAULT 0;
CREATE DOMAIN DMN_PRICE AS
DOUBLE PRECISION
DEFAULT 0
CHECK (Value >= 0);
CREATE DOMAIN DOM$BLOB AS
BLOB SUB_TYPE 0 SEGMENT SIZE 1024;
CREATE DOMAIN DOM$BOOLEAN AS
SMALLINT
DEFAULT 0
NOT NULL
CHECK (VALUE IN (0,1));
CREATE DOMAIN DOM$CURRENT_TIMESTAMP AS
TIMESTAMP
DEFAULT CURRENT_TIMESTAMP
NOT NULL;
CREATE DOMAIN DOM$ABONENT AS
NUMERIC(9,0)
CHECK (CHAR_LENGTH(VALUE) IN (8, 9));
CREATE DOMAIN DOM$INN AS
VARCHAR(20)
CHECK (CHAR_LENGTH(VALUE) = 10 OR CHAR_LENGTH(VALUE) = 12);
CREATE DOMAIN DMN_DOCNAME AS
VARCHAR(20) CHARACTER SET WIN1251;
CREATE DOMAIN DOM$STATE AS
SMALLINT
DEFAULT 0
NOT NULL
CHECK ((VALUE >= 0) AND (VALUE <= 11));
create domain d_tab	as
	integer;
commit;
set list on;
select rdb$field_name, rdb$field_type, rdb$field_length, rdb$field_scale, rdb$field_sub_type, rdb$null_flag,
       cast(rdb$default_source as varchar(60)) d, cast(rdb$validation_source as varchar(80)) v,
       rdb$character_set_id, rdb$segment_length
  from rdb$fields where rdb$system_flag = 0 and rdb$field_name not starting with 'RDB$' order by 1;
create table u (b dom$boolean, s dom$state, p dmn_price, i dom$inn);
insert into u (p, i) values (1.5, '1234567890');
insert into u (b, s, p, i) values (2, 0, 1, '1234567890');
insert into u (b, s, p, i) values (1, 3, -1, '1234567890');
select * from u;
Q

section parameter-comments 4 3<<'E' 4<<'Q'
set term ^;
create procedure sp_01 (a_01 int, a_02 int) returns (o_01 int) as begin o_01 = a_01; suspend; end^
create function fn_01 (x int, y int) returns int as begin return x; end^
set term ;^
E
comment on parameter sp_01.a_01 is 'INPUT par. ''a_01'', mech = 0';
comment on parameter sp_01.o_01 is 'out';
comment on procedure parameter sp_01.a_02 is 'second';
comment on parameter fn_01.x is 'fx';
comment on function parameter fn_01.y is 'fy';
comment on parameter sp_01.nosuch is 'x';
comment on parameter nosuch.a is 'x';
comment on function parameter sp_01.a_01 is 'x';
comment on procedure parameter fn_01.x is 'x';
comment on parameter sp_01.a_02 is null;
commit;
set list on;
select rdb$parameter_name, cast(rdb$description as varchar(60)) d from rdb$procedure_parameters where rdb$procedure_name = 'SP_01' order by 1;
select rdb$argument_name, cast(rdb$description as varchar(60)) d from rdb$function_arguments where rdb$function_name = 'FN_01' order by rdb$argument_position;
Q

section literals 0 3<<'E' 4<<'Q'
create table ts (s varchar(40));
E
set term ^;
create function f3 (v double precision) returns double precision as begin return 1. / abs(v - cast(v as int) + 1); end^
create function f4 returns int as begin return 7. / 2; end^
create procedure a12 as declare s varchar(10) = 'x'; begin insert into ts (s) values (rpad(:s, 6, 'y')); end^
set term ;^
commit;
select f3(2.5), f4() from rdb$database;
execute procedure a12;
select * from ts;
select 1., 7./2, 1.0, 3. * 2 from rdb$database;
Q
section ddl-privileges 0 3<<'E' 4<<'Q'
create role r1;
E
grant create table to user u1;
grant create procedure to u2;
grant create function to u2 with grant option;
grant create role to u01;
grant create package to role r1;
grant alter any table to u1;
grant drop any view to u1;
grant all privileges table to u4;
revoke create procedure from u2;
revoke grant option for create function from u2;
grant alter database to u5;
grant create schema to u6;
grant create table to r1;
grant create table to r1;
grant alter any sequence to u1, user u2, role r1 with grant option;
grant drop any generator to u1;
grant all character set to u3;
grant create collation to u3;
grant create filter to u3;
grant drop database to u3;
grant create exception to public;
grant alter any domain to u9;
revoke alter any domain from u9;
revoke grant option for alter any sequence from u2;
grant alter any role to u3;
grant drop any schema to u3;
revoke all table from u4;
commit;
set list on;
select rdb$user, rdb$grantor, rdb$privilege, rdb$grant_option, rdb$relation_name, rdb$field_name, rdb$user_type, rdb$object_type, rdb$relation_schema_name
  from rdb$user_privileges where rdb$relation_name starting with 'SQL$' and rdb$user <> 'SYSDBA'
 order by rdb$user, rdb$relation_name, rdb$privilege;
Q
section computed-scaled 0 3<<'E' 4<<'Q'
CREATE DOMAIN EMPNO AS SMALLINT;
CREATE DOMAIN CHANGE_DATE AS TIMESTAMP DEFAULT 'NOW' NOT NULL;
CREATE DOMAIN OLD_SALARY AS NUMERIC(10,2) DEFAULT 0 NOT NULL;
CREATE DOMAIN NEW_SALARY AS DOUBLE PRECISION;
CREATE DOMAIN UPDATER_ID AS VARCHAR(20) NOT NULL;
E
create table m (s numeric(4,2), l numeric(9,3), q numeric(10,2), q2 numeric(18,4), h numeric(38,2), i int, b bigint, sm smallint, d decimal(9,2),
 c01 computed by (q/q), c02 computed by ((q/q) * 100), c03 computed by (q*q), c04 computed by (q+q), c05 computed by (q-i),
 c06 computed by (s*s), c07 computed by (s+s), c08 computed by (s/i), c09 computed by (l*i), c10 computed by (l+l), c11 computed by (l/l),
 c12 computed by (q+l), c13 computed by (q*b), c14 computed by (h+q), c15 computed by (h*i), c16 computed by (s*sm), c17 computed by (s+1),
 c20 computed by (d*d), c21 computed by (d+i), c22 computed by (q2-q), c25 computed by (q*100));
commit;
select rf.rdb$field_name n, f.rdb$field_type t, f.rdb$field_length l, f.rdb$field_scale s, f.rdb$field_sub_type st, f.rdb$field_precision p from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name = rf.rdb$field_source where rf.rdb$relation_name = 'M' and rf.rdb$field_name starting with 'C' order by 1;
insert into m (s, l, q, q2, h, i, b, sm, d) values (1.25, 3.125, 1234.56, 77.1234, 99.99, 7, 5000000000, 3, 10.50);
insert into m (s, l, q, q2, h, i, b, sm, d) values (-2.50, 100.001, 0.07, 1.0001, -5.25, -3, 2, -2, 0.33);
insert into m (i) values (1);
set list on;
select * from m;
CREATE TABLE SALARY_HISTORY (
    EMPNO           EMPNO                       ,
    CHANGE_DATE     CHANGE_DATE                         ,
    OLD_SALARY      OLD_SALARY                                ,
    NEW_SALARY      OLD_SALARY                                ,
    PERCENT_CHANGE  COMPUTED BY ((new_salary/old_salary) * 100),
    UPDATER_ID      UPDATER_ID                               
);
insert into salary_history (empno, change_date, old_salary, new_salary, updater_id) values (1, '2020-01-02', 1000, 1100.50, 'x');
select * from salary_history;
Q
# 6. CREATE COLLATION's catalog row: the name CANONICAL (a bare name_coll
#    was stored as written, and no COLLATE found it - the first statement
#    OLTP-EMUL's schema trips on), and FROM a derived collation taking
#    that one's attributes and base.
section collations 0 3<<'E' 4<<'Q'
create table zz (a int);
E
create collation name_coll for utf8 from unicode case insensitive;
create collation "Mixed" for utf8 from unicode_ci;
create collation c3 for utf8 from unicode_ci_ai;
create collation c4 for utf8 from unicode_ci accent insensitive no pad;
commit;
select rdb$collation_name, rdb$collation_attributes, rdb$base_collation_name, rdb$character_set_id from rdb$collations where rdb$system_flag = 0 order by 1;
drop collation name_coll;
commit;
select rdb$collation_name from rdb$collations where rdb$system_flag = 0 order by 1;
Q
echo "ran 6 sections"
exit $fail
