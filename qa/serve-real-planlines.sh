#!/bin/bash
# THE PLAN LINES, AND THE ROWS AN INDEX GIVES.
#
#   1. `SET PLANONLY` over statements of every kind a PLAN line is composed
#      for here (crates/wire/src/plan_lines.rs, crates/opt/src/retrieval.rs):
#      the index choice for one table, sorts and navigation, derived tables,
#      views, unions, subqueries and semi-joins, computed columns, partial,
#      boolean and expression indexes. Each file of qa/planlines is a fixture
#      the engine makes, then statements both servers plan over their own
#      copy of it: every line must be the engine's.
#   2. the same over statements made at random (qa/planlines/statements.py),
#      on tables of 0, 3, 40 and 3000 rows: the choice turns on the numbers.
#      ...and over joins made at random (qa/planlines/joins.py) of tables of
#      1 to 20000 rows: inner, outer and crossed ones, lists, trees in
#      parentheses. The order of the tables, loops or hashes, and the index
#      of each (crates/opt/src/rivers.rs) are the engine's; and THE ROWS of
#      such joins over small tables.
#   3. THE ROWS of conditions made at random (qa/planlines/rows.py) over
#      single, compound, descending and expression indexes of every type of
#      column: an index read by too narrow a part of its keys loses rows and
#      says nothing (crates/exe/src/bands.rs).
#   4. a result of more columns than one answer describes, and indexes this
#      server makes with a condition that is a boolean column.
#
#   qa/serve-real-planlines.sh [port]

set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
PORT="${1:-4867}"
T=$(mktemp -d /tmp/fc-planlines.XXXXXX)
trap 'find "$T" -type f -delete; rmdir "$T" 2>/dev/null' EXIT
fail=0
ask() { # <name> <least lines> <what a line counted has> [option]: $T/setup.sql, $T/query.sql
    local out n
    out=$(PROBE_CH=UTF8 PROBE_DBCS=UTF8 bash "$HERE/probe.sh" "planlines-$1" "$PORT" "$T/setup.sql" "$T/query.sql" 2>&1)
    n=$(printf '%s\n' "$out" | /usr/bin/grep -cE "$3")
    if printf '%s\n' "$out" | /usr/bin/grep -q '^SAME$' && [ "$n" -ge "$2" ] && ! printf '%s\n' "$out" | /usr/bin/grep -q 'SQLSTATE'; then
        echo "OK   $1 ($n lines the same)"
    else
        printf '%s\n' "$out" > "/tmp/fbhandson/probe/planlines-$1.out"
        echo "DIFF $1 ($n lines, see /tmp/fbhandson/probe/planlines-$1.out)"
        printf '%s\n' "$out" | sed -n '/^--- engine/,/^--- fire-crab/p' > "$T/a"; printf '%s\n' "$out" | sed -n '/^--- fire-crab/,$p' > "$T/b"
        diff "$T/a" "$T/b" | head -20; fail=1
    fi
}
halves() { # <file>: before and after the line that says so
    sed -n '/^-- the statements$/q;p' "$1" > "$T/setup.sql"; sed '1,/^-- the statements$/d' "$1" > "$T/query.sql"
}
plans() { halves "$1"; sed -i '1i set planonly;' "$T/query.sql"; }

for f in scans:100 keys:4 queries:40 derived:12 computed:6 partial:14 boolean:3 views:45 unions:40 joined:25; do
    plans "$HERE/planlines/${f%:*}.sql"; ask "${f%:*}" "${f#*:}" '^ *PLAN '
done
for r in 0:14 3:14 40:17 3000:14 3000:18; do
    python3 "$HERE/planlines/statements.py" "${r%:*}" "${r#*:}" > "$T/all.sql"
    plans "$T/all.sql"; ask "statements-${r%:*}-${r#*:}" 200 '^ *PLAN '
done
for s in 31 32 33 34; do
    python3 "$HERE/planlines/joins.py" 120 "$s" chains > "$T/all.sql"
    sed -n '/^-- settle$/q;p' "$T/all.sql" > "$T/setup.sql"; sed '1,/^-- settle$/d' "$T/all.sql" > "$T/query.sql"
    ask "joins-$s" 120 '^ *PLAN '
done
python3 "$HERE/planlines/joins.py" 150 41 chains rows > "$T/all.sql"
sed -n '/^-- settle$/q;p' "$T/all.sql" > "$T/setup.sql"; sed '1,/^-- settle$/d' "$T/all.sql" > "$T/query.sql"
ask joined-rows 150 '^ *[0-9]+( |$)'
for s in 1 5 11 18 23; do
    python3 "$HERE/planlines/rows.py" "$s" 300 > "$T/all.sql"
    halves "$T/all.sql"; ask "rows-$s" 250 'Records affected'
done

: > "$T/setup.sql"
python3 - > "$T/query.sql" <<'E2'
n = 700
print('create table wide(' + ', '.join(f'a_column_with_a_long_name_{i} int default {i}' for i in range(n)) + ');')
print('commit; insert into wide default values; commit; set list on; select * from wide; set list off;')
print('create table b(id int, flag boolean, v int); commit;')
for i in range(40):
    print(f"insert into b values({i}, {['true', 'false', 'null'][i % 3]}, {i % 7});")
print('''commit;
create index b_yes on b(v) where flag;
create index b_no on b(id) where not flag;
create index b_is on b(v, id) where flag is true;
commit;
set plan on;
select id from b where v = 3 and flag order by id;
select v from b where id = 4 and not flag;
select id from b where v = 2 and flag is true order by id;
update b set flag = not flag where id < 20;
select id from b where v = 3 and flag order by id;
select v from b where id = 3 and not flag;''')
E2
ask made-here 700 '^ *(A_COLUMN|PLAN)'
[ $fail = 0 ] && echo "PASS plan lines and the rows of an index"
exit $fail
