#!/bin/bash
# THE LEGACY PLAN LINE - isc_info_sql_get_plan, what SET PLAN ON prints.
# This server answered an empty string to every statement; 308 files of
# the upstream suite have a plan in their expected output.
#
# It now says what it DOES for a SELECT over one stored table - NATURAL,
# INDEX (..), ORDER <index>, SORT above - in the engine's spelling. Two
# lists:
#
#   same     the engine's line and this server's are the same line;
#   differs  RECORDED: the two optimizers choose differently (or this
#            server describes nothing). Each is a line of the optimizer's
#            roadmap; the cell fails the day the two agree, to be promoted.
#
#   qa/serve-real-planline.sh [port]

set -u
HERE="$(dirname "$0")"
PORT="${1:-4762}"
T=$(mktemp -d /tmp/fc-planline.XXXXXX)
trap 'find "$T" -type f -delete; rmdir "$T" 2>/dev/null' EXIT
fail=0; ran=0; PRE=""
cat > "$T/setup.sql" <<'E'
create table t (id int primary key, a int, b varchar(10), c int);
create index t_a on t (a);
create descending index t_c_d on t (c);
create index t_ab on t (b, a);
insert into t values (1, 10, 'x', 5);
insert into t values (2, 20, 'y', 6);
insert into t values (3, 10, 'z', 7);
commit;
create table u (k int, v int);
insert into u values (1, 1);
commit;
E
run() { # <statement> -> "SAME" or the two lines
    printf '%sset planonly on;\n%s\n' "$PRE" "$1" > "$T/q.sql"
    bash "$HERE/probe.sh" planline "$PORT" "$T/setup.sql" "$T/q.sql" 2>&1 | /usr/bin/grep -v '^ *$'
}
same() {
    ran=$((ran + 1)); local out; out=$(run "$1")
    if [ "$(printf '%s\n' "$out" | head -1)" = SAME ] && printf '%s\n' "$out" | /usr/bin/grep -q 'PLAN \|Select Expression'; then
        echo "OK   $PRE$1 [$(printf '%s\n' "$out" | /usr/bin/grep 'PLAN \|-> ' | tail -1 | sed 's/^ *//')]"
    else echo "FAIL $1"; printf '%s\n' "$out" | sed 's/^/     /' | head -8; fail=1; fi
}
differs() {
    ran=$((ran + 1)); local out; out=$(run "$1")
    if [ "$(printf '%s\n' "$out" | head -1)" = SAME ]; then
        echo "FAIL $1 - THE TWO NOW AGREE; promote the cell"; fail=1
    elif printf '%s\n' "$out" | /usr/bin/grep -q 'SQLSTATE'; then
        echo "FAIL $1 - an error, not a plan"; printf '%s\n' "$out" | sed 's/^/     /' | head -8; fail=1
    else
        echo "OK   $PRE$1 (recorded: engine [$(printf '%s\n' "$out" | /usr/bin/grep -m1 'PLAN ' | sed 's/^ *//')], this server [$(printf '%s\n' "$out" | sed -n '/--- fire-crab/,$p' | /usr/bin/grep -m1 'PLAN ' | sed 's/^ *//')])"
    fi
}

same "select * from t;"
same "select * from t x;"
same "select * from t where id = 2;"
same "select * from t where a = 10;"
same "select * from t where a > 5 and a < 30;"
same "select * from t where a = 10 or id = 3;"
same "select * from t where a = 10 or a = 20;"
same "select * from t where c = 6;"
same "select * from t where b = 'x';"
same "select * from t order by id;"
same "select * from t order by a;"
same "select * from t order by c desc;"
same "select * from t order by c;"
same "select * from t order by b;"
same "select * from t order by b, a;"
same "select * from t where a = 10 order by b;"
same "select * from t where a = 10 order by id;"
same "select * from u;"
same "select * from u where k = 1;"
same "select * from u order by v;"
same "select * from rdb\$database;"
same "select rdb\$relation_name from rdb\$relations where rdb\$relation_name = 'T';"
same "select * from t where a between 1 and 15;"
same "select * from t where id = 1 and a = 10;"
same "select * from t where a <> 10;"

# a searched UPDATE / DELETE reads before it writes
same "update t set c = c where id = 2;"
same "update t set c = c;"
same "update t x set c = c where a = 10;"
same "delete from t where a = 20;"
same "delete from t;"
same "delete from u x where k = 5;"

# the optimizer's differences, one line each
differs "select * from t as x where x.a = 10;"       # a column qualified by the alias: no index
differs "select * from t where b = 'x' and a = 10;"  # the compound index that covers both
differs "select * from t where b starting with 'x';" # a prefix band
differs "select * from t where b like 'x%';"         # nothing described; the engine: a prefix band
differs "select * from t where a = 10 and c = 5;"    # two indexes at once
differs "select * from t where a > 5 order by a;"    # the ordered walk, bounded
differs "select id, a + 1 from t where c is null;"   # IS NULL through an index
differs "select * from t where a is null;"
differs "select * from t where a in (10, 20);"       # an IN list as bands
differs "select first 2 * from t order by id desc;"  # nothing described

# THE EXPLAINED PLAN (isc_info_sql_explain_plan), for the part of it that
# has no sort node: the tree is the engine's, line for line
PRE="set explain on; "
same "select * from t;"
same "select * from t x;"
same "select * from t where id = 2;"
same "select * from t where a = 10;"
same "select * from t where a > 5 and a < 30;"
same "select * from t where a > 5;"
same "select * from t where a = 10 or id = 3;"
same "select * from t where c = 6;"
same "select * from u where k = 1;"
same "select * from rdb\$database;"
same "select * from t where a <> 10;"
same "update t set c = c where id = 2;"
same "delete from t;"
# unanswered: a Sort node carries the engine's record and key lengths, a
# compound index its matched segment count
differs "select * from t order by id;"
differs "select * from t where a = 10 order by b;"
differs "select * from t where b = 'x';"
echo "ran $ran checks"
exit $fail
