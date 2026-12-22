#!/bin/bash
# A COMPUTED COLUMN TAKES ITS DECLARED FIELD TYPE, not the defining
# expression's natural type.
#
# The engine wraps a computed expression in a CAST to the column's
# RDB$RELATION_FIELDS descriptor (blr_cast to the field format), so the
# stored/returned value is ROUNDED to the column's scale, RANGE-CHECKED
# against its width, and DESCRIBED by its own wire type. fire-crab used
# to type and evaluate the raw expression, so an
#   INTEGER COMPUTED BY (ID / 3.0)
# answered 6.6 as an INT64 scale -1 (should be 7, LONG scale 0), a
#   SMALLINT COMPUTED BY (ID * 1000)
# returned 100000 with NO error (should raise 22003 overflow), and a
#   DOUBLE PRECISION COMPUTED BY (ID / 3.0)
# described as INT64 - corrupting a prepared client's binding.
#
# The fix injects the cast when a computed field is projected and
# describes it by the declared descriptor; the scaled->double conversion
# also now divides (CVT_get_double), matching the engine to the last
# bit. Held against the live engine: value AND SQLDA (sqltype + scale).
#
# Usage: qa/serve-real-computedtype.sh [port]   (default 4146)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4146}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
DB="$D/computedtype.fdb"
rm -f "$DB"
echo "create database '127.0.0.1/3050:$DB' user '$U' password '$P' page_size 8192 default character set NONE;" \
    | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1 || { echo "FAIL create $DB"; exit 1; }
"$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$DB" >/tmp/computedtype-build.log 2>&1 <<'SQL'
create table t (id integer,
  c_int  integer          computed by (id / 3.0),
  c_si   smallint         computed by (id * 1000),
  c_bi   bigint           computed by (id * 100000000000),
  d1     double precision computed by (id / 3.0),
  c_num  numeric(9,2)     computed by (id / 3.0),
  c_neg  integer          computed by (-id / 2.0),
  c_add  integer          computed by (id + 1));
commit;
insert into t (id) values (20);
insert into t (id) values (7);
commit;
create table ov (id integer, c_si smallint computed by (id * 1000));
commit;
insert into ov (id) values (100);
commit;
SQL
if grep -qi error /tmp/computedtype-build.log; then echo "FAIL building the fixture:"; sed 's/^/     /' /tmp/computedtype-build.log; exit 1; fi

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-computedtype.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0
val() { local r; r=$(printf 'set list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | sed 's/  */ /g' | grep -ivE '^$|SQL>'); \
    if printf '%s' "$r" | grep -qi 'failed\|error'; then echo "REFUSE $(printf '%s' "$r"|grep -oi 'SQLSTATE = [0-9]*'|head -1)"; else printf '%s' "$r" | tr '\n' '|'; fi; }
dsc() { printf 'set sqlda_display on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -i 'sqltype:' | head -1 | grep -o 'sqltype: [0-9]* [A-Za-z]* .*scale: [0-9-]*'; }
agree() { # <label> <sql>
    local ve vf de df
    ve=$(val "127.0.0.1/3050:$DB" "$2"); vf=$(val "127.0.0.1/$PORT:$DB" "$2")
    de=$(dsc "127.0.0.1/3050:$DB" "$2"); df=$(dsc "127.0.0.1/$PORT:$DB" "$2")
    if [ "$ve" = "$vf" ] && [ "$de" = "$df" ]; then echo "OK   $1 v[$ve] {$de}";
    else echo "FAIL $1"; echo "     eng v[$ve] {$de}"; echo "     fc  v[$vf] {$df}"; fail=1; fi
}
agree "INTEGER (20/3.0 -> 7)"        "select c_int from t where id=20;"
agree "INTEGER (7/3.0 -> 2)"         "select c_int from t where id=7;"
agree "SMALLINT (20000, fits)"       "select c_si from t where id=20;"
agree "BIGINT"                       "select c_bi from t where id=20;"
agree "DOUBLE (20/3.0)"              "select d1 from t where id=20;"
agree "NUMERIC(9,2) (6.60)"          "select c_num from t where id=20;"
agree "INTEGER negative (-20/2)"     "select c_neg from t where id=20;"
agree "INTEGER passthrough (id+1)"   "select c_add from t where id=20;"
agree "SMALLINT overflow raises"     "select c_si from ov where id=100;"

# A TEXT computed by literals is of the set the CREATE ran under: each
# server creates the column itself through a UTF8 attachment, and the
# stored field (length, set, characters) agrees - 2182 stores a UTF8
# VARCHAR(40) of 160 bytes, where fc stored NONE of 40 (gh_7810's E03)
utf8_field() { # <dsn> -> the stored field row of U8.E
    local f="$D/computedtype_u8_$2.fdb"; rm -f "$f"
    echo "create database '$1:$f' user '$U' password '$P' default character set NONE;" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -ch UTF8 -user "$U" -pas "$P" "$1:$f" 2>&1 <<'SQL' | sed 's/  */ /g' | grep -vE '^$' | tr '\n' '|'
create table u8 (id int, e computed by ('Is ' || iif(id = 1, 'one', 'other') || ' ? ==> ' || 'true'));
commit;
set list on;
select f.rdb$field_length l, f.rdb$character_set_id cs, f.rdb$character_length cl from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name = rf.rdb$field_source where rf.rdb$relation_name = 'U8' and rf.rdb$field_name = 'E';
insert into u8 (id) values (1);
select e collate unicode_ci r from u8;
SQL
    # ...and a NONE reader reads it through the stored UTF8 field, so the
    # collation still answers (fc expanded the literals in NONE: -204)
    printf 'set list on;\nselect e collate unicode_ci n from u8;\n' \
        | "$ISQL" -q -user "$U" -pas "$P" "$1:$f" 2>&1 | sed 's/  */ /g' | grep -vE '^$' | tr '\n' '|'
    rm -f "$f"
}
ue=$(utf8_field "127.0.0.1/3050" e); uf=$(utf8_field "127.0.0.1/$PORT" f)
if [ "$ue" = "$uf" ]; then echo "OK   text computed by literals is stored in the attachment's set [$ue]";
else echo "FAIL text computed by literals is stored in the attachment's set"; echo "     eng [$ue]"; echo "     fc  [$uf]"; fail=1; fi

# A DECLARED-TYPE computed column created through each server: the field
# row takes the declared type (a computed integer/DECFLOAT its precision),
# the BLR is the expression's own, and a read casts to the field - the
# width, the pad, the 22001 truncation (fc refused every typed computed
# column in CREATE TABLE, and read text/DECFLOAT/temporal ones untyped)
typed_side() { # <dsn> <tag> -> catalog | values | describe, one line each
    local f="$D/computedtype_ty_$2.fdb"; rm -f "$f"
    echo "create database '$1:$f' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -user "$U" -pas "$P" "$1:$f" 2>&1 <<'SQL' | sed 's/  */ /g' | grep -vE '^$|^BL [0-9a-f]+:[0-9a-f]+' | tr '\n' '|'
create table d (id integer, n numeric(9,2), s varchar(5),
  a integer computed by (id + 5), c varchar(6) computed by ('A' || id),
  e numeric(9,2) computed by (id / 3.0), f char(10) computed by ('qwert'), g smallint computed by (32767),
  h bigint computed by (9223372036854775807), i double precision computed by (id / 3.0), j date computed by (date '2024-01-02'),
  k timestamp computed by (timestamp '2024-01-02 03:04:05'), m decfloat(16) computed by (id),
  o varchar(10) character set utf8 computed by (s || '!'), q decimal(18,4) computed by (n * 2),
  r int128 computed by (id), t time computed by (time '01:02:03'), u varchar(3) computed by ('abcdef'));
commit;
insert into d(id, n, s) values (7, 1.25, 'xy');
commit;
set list on; set blob all;
select rf.rdb$field_name nm, f.rdb$field_type ft, f.rdb$field_length fl, f.rdb$field_scale sc, f.rdb$field_sub_type st, f.rdb$field_precision pr, f.rdb$character_set_id cs, f.rdb$character_length cl, f.rdb$computed_blr bl from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name = rf.rdb$field_source where rf.rdb$relation_name = 'D' order by rf.rdb$field_position;
select a, c, e, f, g, h, i, j, k, m, o, q, r, t from d;
select u from d;
set list off;
set sqlda_display on;
select a, c, e, f, g, j, m, o, q from d;
SQL
    rm -f "$f"
}
te=$(typed_side "127.0.0.1/3050" e); tf=$(typed_side "127.0.0.1/$PORT" f)
if [ "$te" = "$tf" ]; then echo "OK   declared-type computed columns created through each server agree (${#te} bytes)";
else echo "FAIL declared-type computed columns created through each server agree"
    diff <(printf '%s' "$te" | tr '|' '\n') <(printf '%s' "$tf" | tr '|' '\n') | head -12 | sed 's/^/     /'; fail=1; fi

# A COMPUTED COLUMN READ THROUGH A JOIN SIDE: its source is evaluated over
# that side's row through the field's type, and a side an outer join left
# without a row reads it NULL - a `COMPUTED BY (1)` too (2182 wraps the
# source in a DerivedExprNode over the field's own stream). fc refused
# every computed column of a join side (-206), and the BLR route read a
# padded side's constant as 1.
join_side() { # <dsn> <tag> -> the join's answers, one line
    local f="$D/computedtype_js_$2.fdb"; rm -f "$f"
    echo "create database '$1:$f' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -user "$U" -pas "$P" "$1:$f" 2>&1 <<'SQL' | sed 's/  */ /g' | grep -vE '^$' | tr '\n' '|'
create table t(id int, a int, c computed by (a * 2), k computed by (1), s varchar(10), u varchar(3) computed by (s || '!'));
create table r(id int, x varchar(5));
insert into t(id,a,s) values (1, 10, 'ab');
insert into t(id,a,s) values (2, null, null);
insert into r values (1, 'one');
insert into r values (3, 'three');
commit;
set list on;
select r.id, t.c, t.k, t.u from r left join t on t.id = r.id order by r.id;
select t.k from r left join t on t.id = r.id;
select 'x' tag, t.k from r left join t on t.id = r.id;
select r.x, c, k from r join t on t.id = r.id;
select t.id, t.c, r.x from t left join r on r.id = t.id order by t.id;
select r.id, t.k from r full join t on t.id = r.id order by r.id, t.id;
select * from r join t on t.id = r.id;
select t.c from rdb$database d left join t on 1=0;
select count(*) from r join t on t.c = 20;
select r.x from r join t on t.id = r.id where t.c > 5;
select t.k, sum(t.a) from r join t on t.id = r.id group by t.k;
set list off;
set sqlda_display on;
select t.c, t.k, t.u from r join t on t.id = r.id;
SQL
    rm -f "$f"
}
je=$(join_side "127.0.0.1/3050" e); jf=$(join_side "127.0.0.1/$PORT" f)
if [ "$je" = "$jf" ]; then echo "OK   computed columns read through a join side agree, a padded side NULL (${#je} bytes)";
else echo "FAIL computed columns read through a join side agree, a padded side NULL"
    diff <(printf '%s' "$je" | tr '|' '\n') <(printf '%s' "$jf" | tr '|' '\n') | head -12 | sed 's/^/     /'; fail=1; fi

# A VIEW OVER A TABLE WITH COMPUTED COLUMNS: a bare computed column is
# stored as the base FIELD it is (RDB$BASE_FIELD, context 1, no
# RDB$COMPUTED_BLR - measured on 2182), and a view's single-stream PLAN
# is compiled into its RDB$VIEW_BLR (blr_plan, last in the rse). fc
# refused both CREATE VIEWs (core_1036, core_0203).
view_side() { # <dsn> <tag> -> the views' rows and catalog, one line
    local f="$D/computedtype_vs_$2.fdb"; rm -f "$f"
    echo "create database '$1:$f' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -user "$U" -pas "$P" "$1:$f" 2>&1 <<'SQL' | sed -E 's/  */ /g; s/[0-9a-f]+:[0-9a-f]+$/BLOB/' | grep -vE '^$' | tr '\n' '|'
create table t(id int, a int, c computed by (a * 2), k computed by (1), u varchar(3) computed by ('z'));
create table r(id int, x int);
create index r_x on r(x);
commit;
create view v1 as select id, c as cx, k from t;
create view v2 as select t.id, t.c, r.id rid from r left join t on t.id = r.id;
create view v3 as select * from t where k = 1 plan (t natural);
create view v4 (n, m) as select id, u from t;
create view p1 as select * from r where id = 1 plan (r natural);
create view p3 as select id from r a where x > 0 plan (a index (r_x));
commit;
insert into t(id, a) values (1, 5); insert into r values (1, 1); insert into r values (2, 0);
set list on; set blob all;
select * from v1; select * from v2 order by rid; select * from v3; select * from v4; select * from p1; select * from p3;
select r.id, v1.k, v1.cx from r left join v1 on v1.id = r.id order by r.id;
select r.rdb$relation_name, r.rdb$field_name, r.rdb$base_field, r.rdb$view_context, f.rdb$computed_blr is null nb from rdb$relation_fields r join rdb$fields f on f.rdb$field_name = r.rdb$field_source where r.rdb$relation_name in ('V1', 'V2', 'V3', 'V4') order by 1, r.rdb$field_position;
select rdb$relation_name, rdb$view_blr from rdb$relations where rdb$relation_name in ('V3', 'P1', 'P3') order by 1;
SQL
    rm -f "$f"
}
ve=$(view_side "127.0.0.1/3050" e); vf=$(view_side "127.0.0.1/$PORT" f)
if [ "$ve" = "$vf" ]; then echo "OK   views over computed columns and with a PLAN agree, catalog and BLR (${#ve} bytes)";
else echo "FAIL views over computed columns and with a PLAN agree, catalog and BLR"
    diff <(printf '%s' "$ve" | tr '|' '\n') <(printf '%s' "$vf" | tr '|' '\n') | head -12 | sed 's/^/     /'; fail=1; fi

# ALTER TABLE ADD OF A COMPUTED COLUMN typed as CREATE TABLE types one:
# a DECLARED type, or the describe of an expression the narrow integer
# law does not reach (a CASE over a TIMESTAMP and CURRENT_TIMESTAMP, a
# text). fc refused every typed ADD and every such expression (core_4937).
alter_side() { # <dsn> <tag> -> catalog | values | describe, one line
    local f="$D/computedtype_al_$2.fdb"; rm -f "$f"
    echo "create database '$1:$f' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -user "$U" -pas "$P" "$1:$f" 2>&1 <<'SQL' | sed 's/  */ /g' | grep -vE '^$|^BL [0-9a-f]+:[0-9a-f]+' | tr '\n' '|'
create table a1(id int, tms timestamp, s varchar(5), c computed by (id * 2));
commit;
alter table a1 add occurred int computed by (case when tms < current_timestamp then 1 else 0 end);
alter table a1 add o2 computed by (case when tms < current_timestamp then 1 else 0 end);
alter table a1 add t1 varchar(8) computed by (s || '!');
alter table a1 add t2 computed by ('<' || s || '>');
alter table a1 add n1 numeric(9,2) computed by (id / 3.0);
alter table a1 add cc bigint computed by (c + 1);
commit;
insert into a1(id, tms, s) values (7, timestamp '2000-01-01 00:00:00', 'ab');
commit;
set list on; set blob all;
select rf.rdb$field_name nm, f.rdb$field_type ft, f.rdb$field_length fl, f.rdb$field_scale sc, f.rdb$field_sub_type st, f.rdb$field_precision pr, f.rdb$character_set_id cs, f.rdb$character_length cl, f.rdb$computed_blr bl from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name = rf.rdb$field_source where rf.rdb$relation_name = 'A1' order by rf.rdb$field_position;
select occurred, o2, t1, t2, n1, cc from a1;
set list off;
set sqlda_display on;
select occurred, o2, t1, t2, n1, cc from a1;
SQL
    rm -f "$f"
}
ae=$(alter_side "127.0.0.1/3050" e); af=$(alter_side "127.0.0.1/$PORT" f)
if [ "$ae" = "$af" ]; then echo "OK   computed columns ADDed by ALTER TABLE, typed and described, agree (${#ae} bytes)";
else echo "FAIL computed columns ADDed by ALTER TABLE, typed and described, agree"
    diff <(printf '%s' "$ae" | tr '|' '\n') <(printf '%s' "$af" | tr '|' '\n') | head -14 | sed 's/^/     /'; fail=1; fi

# ALTER <computed> COMPUTED BY (..): the column takes the new expression
# and the type it gives - a declared type is dropped (INTEGER (ID + 1) to
# (ID * 10) is a BIGINT on 2182) - its RDB$FIELDS row retyped in place
# (the same RDB$n) and one new format per ALTER; rows written before and
# after read through it; a STORED column is DYN 249 "Cannot add or remove
# COMPUTED from column". fc refused every one (core_6351).
alter_col_side() { # <dsn> <tag> -> catalog | format | values | error, one line
    local f="$D/computedtype_ac_$2.fdb"; rm -f "$f"
    echo "create database '$1:$f' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
    "$ISQL" -q -user "$U" -pas "$P" "$1:$f" 2>&1 <<'SQL' | sed -E 's/  */ /g; s/[0-9a-f]+:[0-9a-f]+$/BLOB/' | grep -vE '^$' | tr '\n' '|'
create table t1(id int, f1 int computed by (1), f2 varchar(20) computed by ('x'), f3 integer computed by (id + 1), s varchar(5));
commit;
insert into t1(id, s) values (7, 'ab');
commit;
alter table t1 alter f2 computed by ('id = ' || id);
alter table t1 alter f1 computed by (id * 2);
alter table t1 alter column f3 computed by (id * 10);
commit;
alter table t1 alter f2 computed by (s || '!' || f1);
commit;
insert into t1(id, s) values (8, 'cd');
commit;
set list on; set blob all;
select rf.rdb$field_name nm, rf.rdb$field_source fs, f.rdb$field_type ft, f.rdb$field_length fl, f.rdb$field_scale sc, f.rdb$field_sub_type st, f.rdb$field_precision pr, f.rdb$character_set_id cs, f.rdb$character_length cl, f.rdb$collation_id co, f.rdb$computed_source src, f.rdb$computed_blr blr from rdb$relation_fields rf join rdb$fields f on f.rdb$field_name = rf.rdb$field_source where rf.rdb$relation_name = 'T1' order by rf.rdb$field_position;
select rdb$format fm, rdb$field_id fid from rdb$relations where rdb$relation_name = 'T1';
select * from t1 order by id;
alter table t1 alter s computed by (id);
SQL
    rm -f "$f"
}
ce=$(alter_col_side "127.0.0.1/3050" e); cf=$(alter_col_side "127.0.0.1/$PORT" f)
if [ "$ce" = "$cf" ]; then echo "OK   ALTER <computed> COMPUTED BY retypes the field as 2182 does (${#ce} bytes)";
else echo "FAIL ALTER <computed> COMPUTED BY retypes the field as 2182 does"
    diff <(printf '%s' "$ce" | tr '|' '\n') <(printf '%s' "$cf" | tr '|' '\n') | head -14 | sed 's/^/     /'; fail=1; fi

# AN EXPRESSION INDEX OVER A COMPUTED COLUMN: the expression reads the
# column's own source, as a SELECT does (fc refused `COMPUTED BY (T)` over
# `T COMPUTED BY (S)`: core_4707, core_4673, core_5118). fc builds the
# indexes over committed rows and keeps them through later inserts; once
# fc has let the file go, 2182 READS THROUGH fc's KEYS (its plan names the
# index, so a wrong key byte is a missing row) and gfix walks them.
ix_db="$D/computedtype_ix.fdb"; rm -f "$ix_db"
echo "create database '127.0.0.1/$PORT:$ix_db' user '$U' password '$P';" | "$ISQL" -q -user "$U" -pas "$P" >/dev/null 2>&1
ix_out=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$ix_db" 2>&1 <<'SQL'
create table test2(id int primary key, s varchar(100), t computed by (s), u computed by (s || 'x'), n int, m computed by (n * 3));
commit;
insert into test2(id, s, n) values (1, 'abc', 1);
insert into test2(id, s, n) values (2, 'abd', 2);
commit;
create index test2_t on test2 computed by (t);
create index test2_u on test2 computed by (lpad(u, 10, 'z'));
create descending index test2_m on test2 computed by (m + 1);
commit;
insert into test2(id, s, n) values (3, 'abe', 3);
commit;
SQL
)

kill $srv 2>/dev/null; wait $srv 2>/dev/null; trap - EXIT
# ...now 2182 reads fc's file through those keys
if [ -n "$ix_out" ]; then echo "FAIL expression indexes over computed columns: fc refused"; printf '%s\n' "$ix_out" | head -4 | sed 's/^/     /'; fail=1
else
    chmod 666 "$ix_db" # the engine server opens fc's file read-write
    ix_read=$("$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/3050:$ix_db" 2>&1 <<'SQL' | sed 's/  */ /g' | grep -vE '^$' | tr '\n' '|'
set list on; set plan on;
select id from test2 where t = 'abd';
select id from test2 where lpad(u, 10, 'z') = 'zzzzzzabex';
select id from test2 where m + 1 = 4;
SQL
)
    ix_want='PLAN ("PUBLIC"."TEST2" INDEX ("PUBLIC"."TEST2_T"))|ID 2|PLAN ("PUBLIC"."TEST2" INDEX ("PUBLIC"."TEST2_U"))|ID 3|PLAN ("PUBLIC"."TEST2" INDEX ("PUBLIC"."TEST2_M"))|ID 1|'
    ix_v=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "$ix_db" 2>&1)
    if [ "$ix_read" = "$ix_want" ] && [ -z "$ix_v" ]; then echo "OK   2182 reads fc's expression indexes over computed columns, gfix clean";
    else echo "FAIL 2182 reads fc's expression indexes over computed columns, gfix clean"; echo "     got  [$ix_read]"; echo "     want [$ix_want]"; [ -n "$ix_v" ] && printf '%s\n' "$ix_v" | head -3 | sed 's/^/     gfix /'; fail=1; fi
fi
rm -f "$ix_db"
[ $fail = 0 ] && echo "PASS computedtype" || echo "FAIL computedtype"
exit $fail
