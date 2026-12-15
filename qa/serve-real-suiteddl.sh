#!/bin/bash
# DDL SPELLINGS THE UPSTREAM SUITE WRITES and this server refused - each
# found as the FIRST refusal of some test in a whole run of
# qa/upstream-qa.sh, each one statement shape:
#
#   1. a COLUMN's key or reference naming its index:
#      `ID INT PRIMARY KEY USING INDEX T_PK`, `.. UNIQUE USING ASC INDEX
#      ..`, `.. REFERENCES P ON DELETE CASCADE USING DESC INDEX T_FK`
#      (the table-level clauses already read it) - 115 refusals;
#   2. a QUOTED domain as a column's type: `P "position"`, the employee
#      sample's own `"POSITION" "POSITION"`.
#
# Each section is one qa/probe.sh run: the fixture built by the engine,
# the statements run on both, the catalog read back and compared.
#
#   qa/serve-real-suiteddl.sh [port]

set -u
HERE="$(dirname "$0")"
PORT="${1:-4750}"
T=$(mktemp -d /tmp/fc-suiteddl.XXXXXX)
trap 'find "$T" -type f -delete; rmdir "$T" 2>/dev/null' EXIT
fail=0
section() { # <name> <errors expected> ; setup on fd 3, query on fd 4
    # (two sides that agree by ERRORING prove nothing: the number of
    # errors in the common output is part of the check)
    local name=$1 want=$2 out
    cat <&3 > "$T/setup.sql"; cat <&4 > "$T/query.sql"
    out=$(bash "$HERE/probe.sh" "suiteddl-$name" "$PORT" "$T/setup.sql" "$T/query.sql" 2>&1)
    if [ "$(printf '%s\n' "$out" | /usr/bin/grep -c '^SAME$')" = 1 ] && [ "$(printf '%s\n' "$out" | /usr/bin/grep -c "SQLSTATE")" = "$want" ]; then
        echo "OK   $name ($(printf '%s\n' "$out" | wc -l) lines the same)"
    else
        echo "DIFF $name"; printf '%s\n' "$out" | head -60; fail=1
    fi
}

section using-index 1 3<<'E' 4<<'Q'
recreate table tmain(id int primary key using index tmain_pk, x int);
recreate table tdetl(id int primary key using index tdetl_pk, pid int references tmain using index tdetl_fk, y int, z int);
E
recreate table qmain(id int primary key using index qmain_pk, x int);
recreate table qdetl(id int primary key using index qdetl_pk, pid int references qmain using index qdetl_fk, y int, z int);
recreate table qd2(id int, pid int references qmain on delete cascade using desc index qd2_fk);
recreate table qn(x int primary key using descending index qn_x, y int not null unique using asc index qn_y);
recreate table qc(id int constraint qc_pk primary key using index qc_pk_i, u int constraint qc_uk unique using index qc_uk_i);
commit;
insert into qmain values (1, 1); insert into qdetl values (1, 1, 0, 0); insert into qd2 values (1, 1); commit;
delete from qmain; commit;
select count(*) from qdetl; select count(*) from qd2;
select trim(rdb$index_name) i, trim(rdb$relation_name) r, rdb$unique_flag u, rdb$index_type t, trim(rdb$foreign_key) fk from rdb$indices where rdb$system_flag = 0 order by 2, 1;
select trim(rdb$constraint_name) c, trim(rdb$constraint_type) t, trim(rdb$index_name) i from rdb$relation_constraints where rdb$relation_name starting with 'Q' or rdb$relation_name starting with 'T' order by rdb$relation_name, 2, 3, 1;
Q

section quoted-domain 0 3<<'E' 4<<'Q'
create domain empno as varchar(10); create domain "position" as int; create domain "Mixed Dom" as smallint default 3;
E
create table e2 ( a empno, "position" "position" );
create table e3 ( a empno, p "position" not null, q "Mixed Dom", "Mixed Dom" "Mixed Dom" );
commit;
insert into e3 (a, p) values ('x', 5);
select * from e3;
select trim(rdb$relation_name) r, trim(rdb$field_name) f, trim(rdb$field_source) s, rdb$null_flag n from rdb$relation_fields where rdb$system_flag = 0 order by 1, rdb$field_position;
Q
echo "ran 2 sections"
exit $fail
