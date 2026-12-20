#!/bin/bash
# THE TYPE OF A COMPUTED VALUE IN A CASE, beside the engine: CASE, IIF, NULLIF
# and COALESCE cast to the type their branches share, so a wrong type is a wrong
# answer (NUMERIC(9,2) squared has four decimals; cast to two it is rounded).
# The stored BLR is compared byte by byte, then the rows it makes.
#
#   qa/serve-real-casetypes.sh [port]
#
# Needs the real engine on 3050.

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4195}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
ENG="$D/casetypes-eng.fdb"; FC="$D/casetypes-fc.fdb"; LOG="/tmp/fc-serve-casetypes-$PORT.log"
mkdir -p "$D"; rm -f "$ENG" "$FC"
built=$("$ISQL" -q -user "$U" -pas "$P" 2>&1 <<SQL
create database '127.0.0.1/3050:$ENG' user '$U' password '$P' page_size 8192;
create table t (id int, x int, n numeric(9,2), b bigint, d double precision, f float, s2 smallint, dt date, f16 decfloat(16), i1 int128, s varchar(10));
create table l (k int, v varchar(60));
commit;
insert into t values (1, 7, 1.25, 4000000000, 2.5, 1.5, -3, date '2026-01-02', 1.5, 12, 'abc');
insert into t values (2, -8, -3.33, -5, -0.5, -2, 4, date '2025-12-31', -2.25, -7, 'de');
insert into t (id) values (3);
commit;
SQL
)
[ -z "$built" ] && [ -f "$ENG" ] || { echo "FAIL building the fixture: $built"; exit 1; }
cp "$ENG" "$FC" && chmod 666 "$FC"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null' EXIT
i=0; while [ $i -lt 50 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
ask() { printf 'set list on;\n%s\n' "$2" | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep -v '^$'; }
both() { e=$(ask "127.0.0.1/3050:$ENG" "$1"); f=$(ask "127.0.0.1/$PORT:$FC" "$1"); ran=$((ran + 1)); }
verdict() { if [ "$e" = "$f" ]; then echo "OK   $1"; else echo "DIFF $1"; printf '     engine: %s\n     fc:     %s\n' "${e//$'\n'/ | }" "${f//$'\n'/ | }"; fail=1; fi; }
same() { # <label> <sql>: the engine answers rows, and fc the same
    both "$2"
    case "$e" in *SQLSTATE*|"") echo "FAIL $1: the engine does not answer: $e"; fail=1; return ;; esac
    verdict "$1"
}

n=0
while IFS='|' read -r x; do
    n=$((n + 1)); w=""
    for form in "case when id > 1 then # else id end" "nullif(#, 1)" "iif(id = 1, #, null)" "case id when 1 then # else null end"; do
        w="$w insert into l (k, v) select id, ${form//#/$x} from t;"
    done
    same "$x" "set term ^; create procedure p$n as begin $w end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(8000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; delete from l; execute procedure p$n; select * from l order by k, v; commit;"
done <<'Q'
-id
-d
-f
-s2
-(id + 1)
-null
x + 1
x * id
x / 2
s2 + s2
n + 1
n * 2
n * n
n / n
n * n * n
-(n * n)
1.5 * n
b + b
b * b
b * n
b / 2
i1 * 2
d + 1
f + 1
id + d
n * d
abs(s2)
abs(x)
abs(b)
abs(n)
abs(d)
mod(x, 3)
mod(b, 3)
mod(n, 3)
mod(d, 2)
char_length(s)
char_length(s) + 1
octet_length(s)
extract(year from dt)
extract(month from dt) * 2
dt - date '2025-01-01'
f16
f16 + 1
f16 + f16
-f16
cast(id as decfloat(34))
Q
# a date's own forms (no number may stand beside it)
for x in "dt + 1" "dt - 1" "1 + dt"; do n=$((n + 1)); same "$x" "delete from l; set term ^; create procedure p$n as begin insert into l (k, v) select id, nullif($x, dt) from t; insert into l (k, v) select id, iif(id = 1, $x, null) from t; end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(8000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; execute procedure p$n; select * from l order by k, v; commit;"; done
# a COALESCE inside a CASE: this one was answered wrong (1.56 for 1.5625)
for x in "n * n" "b * n" "n / n" "abs(x)" "mod(x, 3)" "char_length(s)" "x + 1"; do n=$((n + 1)); same "coalesce($x, 0) in a case" "delete from l; set term ^; create procedure p$n as begin insert into l (k, v) select id, case when id < 3 then coalesce($x, 0) else 0 end from t; end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(8000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; execute procedure p$n; select * from l order by k, v; commit;"; done
# a text beside a number, a moment or a boolean: a VARCHAR wide enough for both
for x in id s2 b n i1 d f f16 5 1.5 dt "cast(dt as timestamp)" "time '10:20:30'"; do n=$((n + 1)); same "$x beside a text" "delete from l; set term ^; create procedure p$n as begin insert into l (k, v) select id, case when id = 1 then $x else s end from t; insert into l (k, v) select id, iif(id = 2, 'a rather long text here', $x) from t; insert into l (k, v) select id, case when id < 3 then coalesce(s, $x) else 'none' end from t; end^ set term ;^ commit; select hex_encode(cast(rdb\$procedure_blr as varchar(8000) character set octets)) h from rdb\$procedures where rdb\$procedure_name = 'P$n'; execute procedure p$n; select * from l order by k, v; commit;"; done
same "a CASE WHEN EXISTS among the items, in a trigger" "delete from l; set term ^; create trigger tl for t before update as begin insert into l (k, v) select id, case when exists (select 1 from t z where z.id = t.id - 1) then -t.id else t.id end from t; end^ set term ;^ commit; update t set x = x where id = 1; select * from l order by k, v; rollback; drop trigger tl; commit;"

kill $srv; wait $srv 2>/dev/null
gf=$("${GFIX:-gfix}" -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$FC" 2>&1)
ran=$((ran + 1)); if [ -z "$gf" ]; then echo "OK   gfix -v -full finds nothing"; else echo "DIFF gfix: $gf"; fail=1; fi
echo "ran $ran checks"
exit $fail
