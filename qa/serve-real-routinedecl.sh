#!/bin/bash
# HOW A ROUTINE'S DECLARATIONS ARE WRITTEN, and four statement shapes -
# each the first refusal of many upstream tests (a rerun of the 908
# failing files that define routines: 634 distinct refused routines,
# 299 of them before any statement):
#
#   1. a parameter, a return value or a local typed by a DOMAIN's name,
#      by `TYPE OF <domain>`, by `TYPE OF COLUMN <rel>.<col>`, and one
#      declared `NOT NULL` - in procedures, functions and EXECUTE BLOCK.
#      The BLR keeps the writing (blr_domain_name / blr_column_name /
#      blr_not_nullable), the catalog row keeps it too (FIELD_SOURCE,
#      MECHANISM, RELATION_NAME / FIELD_NAME, NULL_FLAG), and a
#      domain's NOT NULL and CHECK hold the argument as it arrives;
#   3. `EXECUTE STATEMENT .. WITH AUTONOMOUS | COMMON TRANSACTION`, with
#      and without parameters and INTO (blr_exec_stmt_tran_clone 1 | 2);
#   4. an aggregate over an EXPRESSION in a scalar subselect
#      (`(select sum(a / b) from t)`);
#   2. `WHEN .. DO` closing the routine's OWN block; a function called
#      as a statement (`RDB$SET_CONTEXT(..);`); `INSERT INTO T VALUES`
#      with no column list in a procedure; `SELECT FIRST (n) .. INTO`.
#
# Each section is one qa/probe.sh run - the fixture built by the engine,
# the statements run on both, results and catalog compared - and then
# THE ENGINE READS BOTH FILES' stored BLR: the bytes this server wrote
# must be the bytes the engine wrote.
#
#   qa/serve-real-routinedecl.sh [port]

set -u
HERE="$(dirname "$0")"
PORT="${1:-4760}"
ISQL="${ISQL:-/opt/firebird/bin/isql}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
T=$(mktemp -d /tmp/fc-routinedecl.XXXXXX)
trap 'find "$T" -type f -delete; rmdir "$T" 2>/dev/null; find /tmp/fbhandson/probe -name "routinedecl-*.fdb" -delete 2>/dev/null' EXIT
fail=0
blr_of() { # <file>: every user routine's BLR, as the engine prints it
    printf 'set blob all; set list on;\nselect rdb$trigger_name n, rdb$trigger_blr b from rdb$triggers where rdb$system_flag = 0 order by 1;\nselect rdb$procedure_name n, rdb$procedure_blr b from rdb$procedures where rdb$system_flag = 0 order by 1;\nselect rdb$function_name n, rdb$function_blr b from rdb$functions where rdb$system_flag = 0 order by 1;\n' |
        timeout -s KILL 60 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$1" 2>&1 | /usr/bin/grep -v '^B  '
}
section() { # <name> <errors expected> ; setup on fd 3, query on fd 4
    local name=$1 want=$2 out
    cat <&3 > "$T/setup.sql"; cat <&4 > "$T/query.sql"
    out=$(PROBE_KEEP=1 bash "$HERE/probe.sh" "routinedecl-$name" "$PORT" "$T/setup.sql" "$T/query.sql" 2>&1)
    if [ "$(printf '%s\n' "$out" | /usr/bin/grep -c '^SAME$')" = 1 ] && [ "$(printf '%s\n' "$out" | /usr/bin/grep -c "SQLSTATE")" = "$want" ]; then
        echo "OK   $name ($(printf '%s\n' "$out" | wc -l) lines the same)"
    else
        echo "DIFF $name"; printf '%s\n' "$out" | head -60; fail=1
    fi
    blr_of "/tmp/fbhandson/probe/routinedecl-$name-eng.fdb" > "$T/eng.blr"
    blr_of "/tmp/fbhandson/probe/routinedecl-$name-fc.fdb" > "$T/fc.blr"
    if [ "$(/usr/bin/grep -c blr_eoc "$T/eng.blr")" -ge "$3" ] && cmp -s "$T/eng.blr" "$T/fc.blr"; then
        echo "OK   $name stored BLR ($(/usr/bin/grep -c blr_eoc "$T/eng.blr") routines, $(wc -l < "$T/eng.blr") lines the same)"
    else
        echo "DIFF $name stored BLR"; diff "$T/eng.blr" "$T/fc.blr" | head -40; fail=1
    fi
}

section declarations 4 13 3<<'E' 4<<'Q'
create domain d_date as date;
create domain d_vc10 as varchar(10);
create domain dm_boo as boolean;
create domain dm_nn as integer not null;
create domain d_chk as integer check (value > 0);
create domain d_def as integer default 7;
create table test (id int, sv varchar(10));
create table t (a int, b int);
insert into test values (1, 'one');
E
set term ^;
create procedure a1 (pdate d_date) returns (o d_date) as begin o = pdate; suspend; end^
create procedure a2 returns (text d_vc10) as begin text = '12345'; suspend; end^
create procedure a3 returns (b dm_boo) as begin b = true; suspend; end^
create procedure a4 (x dm_nn) returns (y int) as begin y = x + 1; suspend; end^
create procedure a5 (x int not null) returns (y int not null) as begin y = x; suspend; end^
create procedure a6 (a type of column test.sv) returns (id int, sw type of column test.sv) as begin sw = a; id = 1; suspend; end^
create procedure a7 (a type of d_vc10) returns (r int, w dm_boo, q d_def) as declare v type of column test.id; declare w2 dm_boo = true; declare k d_def; begin v = 5; r = v; w = w2; q = k; suspend; end^
create procedure a8 (x d_chk) returns (y int) as begin y = x; suspend; end^
create function f2 (a d_vc10) returns d_date as begin return cast('2020-01-02' as date); end^
create function f3 (a type of column test.sv, b int not null) returns type of d_vc10 as begin return a; end^
create procedure b1 returns (x int) as begin x = 1 / 0; suspend; when any do begin x = 2; suspend; end end^
create procedure b2 returns (r varchar(20)) as begin rdb$set_context('USER_SESSION', 'A', 'set'); r = rdb$get_context('USER_SESSION', 'A'); suspend; end^
create procedure b4 as begin begin end when any do begin end end^
set term ;^
commit;
select * from a1('2021-03-04');
select * from a2;
select * from a3;
select * from a4(41);
select * from a4(null);
select * from a5(5);
select * from a5(null);
select * from a6('abc');
select * from a7('z');
select * from a8(3);
select * from a8(-3);
select f2('x') from rdb$database;
select f3('q', 1) from rdb$database;
select f3('q', null) from rdb$database;
select * from b1;
select * from b2;
execute procedure b4;
set term ^;
execute block returns (u varchar(10)) as declare v_usr d_vc10 = 'x'; declare n dm_nn; begin u = v_usr; suspend; end^
set term ;^
select trim(rdb$procedure_name) p, trim(rdb$parameter_name) n, rdb$parameter_type t, trim(rdb$field_source) src, rdb$null_flag nf, rdb$parameter_mechanism m, trim(rdb$relation_name) r, trim(rdb$field_name) f from rdb$procedure_parameters where rdb$system_flag = 0 order by 1, 3, rdb$parameter_number;
select trim(rdb$function_name) p, trim(rdb$argument_name) n, rdb$argument_position t, trim(rdb$field_source) src, rdb$null_flag nf, rdb$argument_mechanism m, trim(rdb$relation_name) r, trim(rdb$field_name) f from rdb$function_arguments where rdb$system_flag = 0 order by 1, 3;
select count(*) from rdb$fields where rdb$field_name starting with 'RDB$' and rdb$system_flag = 0;
Q

section statements 0 3 3<<'E' 4<<'Q'
create domain d_date as date;
create domain d_vc10 as varchar(10);
create domain dm_boo as boolean;
create domain dm_nn as integer not null;
create domain d_chk as integer check (value > 0);
create domain d_def as integer default 7;
create table test (id int, sv varchar(10));
create table t (a int, b int);
insert into test values (1, 'one');
E
set term ^;
create procedure c1 returns (x int) as begin insert into t values (1, 2); insert into t values (3, 4); select first (1) a from t into x; suspend; select first 1 skip 1 b from t into x; suspend; end^
create procedure c6 returns (x int) as declare k int = 1; begin select first (:k) skip (:k) a from t order by a into x; suspend; when sqlcode -901, gdscode arith_except do x = -1; when any do begin x = -2; suspend; end end^
create function c7 (a int) returns int as begin return 10 / a; when any do return -1; end^
set term ;^
commit;
select * from c1;
select * from c6;
select c7(5), c7(0) from rdb$database;
select * from t order by a;
select trim(rdb$procedure_name) p, cast(rdb$procedure_source as varchar(300)) s from rdb$procedures where rdb$system_flag = 0 order by 1;
Q
section triggers 0 2 3<<'E' 4<<'Q'
create table t (a int, b int);
create table log (n int, s varchar(20));
E
set term ^;
create trigger t_bi for t before insert as declare v int = 7; begin new.b = coalesce(new.b, v + new.a); when any do new.b = -1; end^
create trigger t_ai for t after insert as declare c int; begin c = 10 / new.a; insert into log values (:c, 'ok'); when gdscode arith_except do begin insert into log values (new.a, 'caught'); end end^
set term ;^
commit;
insert into t (a) values (5);
insert into t (a) values (0);
update t set b = 1 where a = 5;
select * from t order by a;
select * from log order by n;
select trim(rdb$trigger_name) n, cast(rdb$trigger_source as varchar(300)) s from rdb$triggers where rdb$system_flag = 0 order by 1;
Q
section exec-statement 0 3 3<<'E' 4<<'Q'
create table t (a int, b int);
create table log (n int, s varchar(20));
insert into t values (1, 10);
insert into t values (2, 20);
E
set term ^;
create procedure e1 returns (n int) as begin execute statement 'insert into log values (1, ''auto'')' with autonomous transaction; execute statement 'select count(*) from log' into n; suspend; end^
create procedure e2 returns (x int) as declare s varchar(60) = 'select max(b) from t'; begin execute statement (s) with common transaction into x; suspend; execute statement s with autonomous transaction into x; suspend; end^
create procedure e3 (k int) returns (x int) as begin execute statement ('update t set b = b + ? where a = ?') (100, k) with autonomous transaction; select b from t where a = :k into x; suspend; end^
set term ;^
commit;
select * from e1;
rollback;
select * from log;
select * from e2;
select * from e3(2);
rollback;
select * from t order by a;
Q
section subselect-aggregates 0 4 3<<'E' 4<<'Q'
create table t (a int, b int);
insert into t values (1, 10);
insert into t values (2, 20);
insert into t values (7, 3);
E
set term ^;
create function q2 returns double precision as begin return (select sum(a / b) from t); end^
create function q6 (k int) returns bigint as begin return (select count(a + b) from t where a >= :k); end^
create procedure q7 returns (m int, n numeric(18,2)) as begin m = (select max(a * b + 1) from t); n = (select avg(b - a) from t where b > 10); suspend; end^
create function q8 returns int as begin return (select min(abs(a - 5)) from t); end^
set term ;^
commit;
select q2(), q6(2), q8() from rdb$database;
select * from q7;
Q
echo "ran 5 sections"
exit $fail
