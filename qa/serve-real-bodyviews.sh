#!/bin/bash
# WHAT A STORED BODY READS FROM A RELATION THAT HAS NO PAGES: views of nine
# shapes, and the virtual relations. The routines are the ENGINE's own, stored
# BLR and all, in a database it built: their BLR was run over the view as if
# it were a table, and answered no rows (v0.5.7 and before).
#
#   qa/serve-real-bodyviews.sh [port]
#
# Needs the real engine on 3050.
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; PORT="${1:-4199}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; ENG="$D/bodyviews-eng-$PORT.fdb"; FC="$D/bodyviews-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"; T=$(mktemp -d)
VIEWS="vp vj vg vd vo vt vu vv vs"
VIRTUAL='rdb$time_zones rdb$config rdb$keywords mon$database mon$attachments sec$users'
{ echo "create database '127.0.0.1/$REAL:$ENG';"
  cat <<'SQL'
create table t (id int, x int); create table u (id int); commit;
insert into t values (1, 5); insert into t values (2, 6); insert into u values (1); insert into u values (7); commit;
create view vp as select id from t where id > 1;
create view vj (a, b) as select t.id, u.id from t join u on u.id = t.id;
create view vg (x, c) as select x, count(*) from t group by x;
create view vd as select distinct id from t;
create view vo as select first 1 id from t order by id desc;
create view vt (a) as select z.id from (select id from t) z;
create view vu (id) as select id from t union all select id from u;
create view vv as select id from vu;
create view vs (a) as select (select max(id) from u) from t;
create table l (v bigint); commit;
set term ^;
create procedure s_exists returns (v bigint) as begin v = 0; if (exists (select 1 from vu)) then v = 1; suspend; end^
create procedure s_join returns (v bigint) as begin for select v.id from vu v join t on t.id = v.id order by v.id into :v do suspend; end^
create procedure s_outer returns (v bigint) as begin for select v.id from t left join vp v on v.id = t.id order by t.id into :v do suspend; end^
create procedure s_write as begin insert into l select id from vu; insert into l (v) values ((select count(*) from vg)); end^
create trigger tt for t after update as declare n int; begin select count(*) from vu into :n; insert into l values (:n); end^
SQL
  for v in $VIEWS; do echo "create procedure c_$v returns (v bigint) as begin select count(*) from $v into :v; suspend; end^ create procedure f_$v returns (v bigint) as begin for select 1 from $v into :v do suspend; end^ create function n_$v returns bigint as begin return (select count(*) from $v); end^"; done
  i=0; for v in $VIRTUAL; do i=$((i + 1)); echo "create procedure q$i returns (v bigint) as begin select count(*) from $v into :v; if (v > 1) then v = 1; suspend; end^ create function m$i returns bigint as begin return (select sign(count(*)) from $v); end^"; done
  echo "commit^"; } | "$ISQL" -q -user "$U" -pas "$P" >"$T/build" 2>&1
[ -s "$ENG" ] && [ ! -s "$T/build" ] || { echo "FAIL building the fixture"; head -5 "$T/build"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"/tmp/fc-serve-bodyviews-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$ENG" "$FC"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0; ran=0
ask() { printf 'set heading off;\n%s\n' "$2" | timeout 60 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | sed 's/  */ /g; s/^ //; s/ $//' | grep -v '^$' | paste -sd'|'; }
same() { # <label> <sql>
    local e f; ran=$((ran + 1)); e=$(ask "127.0.0.1/$REAL:$ENG" "$2"); f=$(ask "127.0.0.1/$PORT:$FC" "$2")
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    if [ "$e" = "$f" ]; then echo "OK   $1 [$e]"; else echo "DIFF $1"; echo "     engine: $e"; echo "     fc:     $f"; fail=1; fi
}
for v in $VIEWS; do
    same "$v: a count into a variable" "select v from c_$v;"
    same "$v: a loop" "select count(*) from f_$v;"
    same "$v: a function" "select n_$v() from rdb\$database;"
done
same "an EXISTS" "select v from s_exists;"
same "a view joined to a table" "select v from s_join;"
same "a view on the outer side" "select v from s_outer;"
same "a body that writes from views" "execute procedure s_write; select v from l order by v; delete from l; commit;"
same "a trigger" "update t set x = x where id = 1; select v from l; rollback;"
i=0; for v in $VIRTUAL; do i=$((i + 1))
    same "$v in a procedure" "select v from q$i;"
    same "$v in a function" "select m$i() from rdb\$database;"
done
echo "ran $ran checks"
exit $fail
