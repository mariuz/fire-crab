#!/bin/bash
# MERGE THROUGH THE COMPILED EXECUTOR, and beside it: random statements
# (merge-random.py) over tables with and without keys, triggers, checks and
# computed columns - matched, not matched by target and by source, several
# branches of a kind - as statements and in blocks with RETURNING; the order
# and the names of a RETURNING's rows; names both sides have; what a statement
# that fails counts; and 20,000 rows in seconds.
#
# Usage: qa/serve-real-mergewalk.sh [port]   (default 4725)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4725}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-mergewalk.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/mergewalk-*.fdb' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
run() { # <port> <file>  (script on stdin)
    rm -f "$2"
    echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;" | "$ISQL" -q || return
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -avE '^[A-Z$_]+ +[0-9a-f]+:[0-9a-f]+$' # (blob ids)
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/mergewalk-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/mergewalk-fc.fdb" <<< "$sql")
    local bad
    bad=$(gfix -v -full -user "$U" -pas "$P" "127.0.0.1/3050:$D/mergewalk-fc.fdb" 2>&1)
    if [ -n "$bad" ]; then echo "FAIL $1: gfix finds fault"; printf '%s\n' "$bad" | head -5; fail=1; fi
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}


same 'random statements' 9000 < <(python3 "$(dirname "$0")/merge-random.py" 1 300)
same 'random statements in blocks' 9000 < <(python3 "$(dirname "$0")/merge-random.py" 2 300 body)

same 'the order and the names of what RETURNING gives' 60 <<'Q'
create table t(id int, v int); create table src(id int, v int); create table p(id int primary key, v int); create table same_rows(id int, v int); commit;
insert into t values(1,1); insert into t values(2,2); insert into t values(7,7); insert into p select * from t; insert into same_rows values(1, 5); insert into same_rows values(1, 5); insert into same_rows values(1, 6);
insert into src values(7,20); insert into src values(2,40); insert into src values(5,40); commit;
merge into t using src on t.id = src.id when matched and t.v > 2 then update set v = 3 when matched then delete returning new.v, old.v; rollback;
merge into t using src on t.id = src.id when not matched then insert values(3,4) when matched then delete returning new.v; rollback;
merge into t using src on t.id = src.id when not matched by source then update set v = 9 when matched then delete returning new.v, old.v; rollback;
merge into t using src on t.id = src.id when not matched by source and t.v > 5 then update set v = 9 when not matched by source then delete returning new.v, old.v; rollback;
merge into p t using src on t.id = src.id when not matched by source then update set v = 9 when matched then update set v = src.v returning t.id, new.v, old.v, src.v; rollback;
merge into p t using src on t.id = src.id when not matched by source then delete when not matched then insert values(src.id, 2) when matched then update set v = src.v returning t.id, new.v, old.v, src.v; rollback;
merge into t using src on t.id = src.id when not matched by source then delete when matched then update set v = 3 returning new.v, old.v; rollback;
merge into same_rows t using src on t.id + 1 = src.id when matched then update set v = t.v + 1 returning t.id, new.v, old.v; select * from same_rows; rollback;
merge into same_rows t using src on t.id = src.id when not matched by source then update set v = t.v + 1 returning t.id, new.v, old.v; select * from same_rows; rollback;
Q

same 'a name both sides have' 25 <<'Q'
create table t(id int, v int, w int); create table src(id int, v int, z int); commit; insert into t values(1,1,1); insert into src values(1,2,3); commit;
merge into t using src on t.id = src.id when matched then update set v = v + 1;
merge into t using src on t.id = src.id when matched and v > 0 then update set v = 1;
merge into t using src on t.id = id when matched then update set v = 1;
merge into t a using (select id, v from src) b on a.id = b.id when matched then update set v = v;
merge into t using src on t.id = src.id when matched and w > 0 then update set v = z + w; select * from t;
merge into t using src on t.id = src.id + 1 when not matched then insert (id, v) values (id, v); select * from t; 
Q

same 'branches the interpreter runs, and CURRENT_CONNECTION' 40 <<'Q'
create table t(id int, v int, w int); create table src(id int, v int, z int); commit; insert into t values(1,1,1); insert into src values(1,2,3); commit;
merge into t a using src b on a.id = b.id when matched and 'q' <> 'r' then update set v = 5; select * from t; 
merge into t a using src b on a.id = b.id when matched and z in (3) then update set v = 6; select * from t; 
merge into t a using src b on a.id = b.id when matched then update set v = current_connection * 0; select * from t; 
merge into t a using src b on a.id = b.id when matched then update set w = -z; select * from t; 
merge into t a using src b on a.id = b.id + 1 when not matched and z > 0 then insert (id, v) values (id, z + current_connection * 0); select * from t; 
merge into t a using (select id, z, 'x' as c from src) b on a.id = b.id when matched and c = 'x' then update set w = z * 7 + current_connection * 0; select * from t; 
set term ^; create procedure pc returns (a bigint, b int) as begin a = current_connection - current_connection; b = 0; if (current_connection > 0) then b = 1; insert into t(id) select current_connection * 0 + 77 from rdb$database; suspend; end^
create trigger tt for t before insert as begin new.w = iif(current_connection > 0, 5, 6); end^ set term ;^ commit;
select * from pc; insert into t(id) values (1000); select * from t order by id; select current_connection - (select mon$attachment_id from mon$attachments where mon$attachment_id = current_connection) from rdb$database;
Q

same 'conditions of every kind, and views' 60 <<'Q'
create table t(id int, v int, s varchar(10)); create table src(id int, v int, s varchar(10)); create view w as select id, v, s from t where v < 1000 with check option; commit; insert into t values(1,1,'a'); insert into t values(2,2,'b'); insert into t values(2,3,'c'); insert into src values(1,2,'A'); insert into src values (2, 7, 'c'); commit;
merge into t using src on t.id = src.id when matched and upper(t.s) = src.s then update set v = 50 returning t.id, new.v, old.v; select * from t; rollback;
merge into t using src on t.id = src.id when matched and t.v * 2 > src.v - 2 then update set v = t.v + src.v returning t.id, new.v, old.v; select * from t; rollback;
merge into t using src on t.id = src.id when matched and t.v in (select v + 1 from src) then update set v = 50 returning t.id, new.v, old.v; select * from t; rollback;
merge into t using src on t.id = src.id when matched and exists (select 1 from src x where x.v = t.v) then delete returning old.id, old.v; select * from t; rollback;
merge into t using src on t.id = src.id when matched and t.s || 'x' like '%bx' then update set s = upper(t.s) when matched then delete returning old.id, new.s; select * from t; rollback;
merge into t using src on t.id = src.id + 5 when not matched by source and mod(t.id, 2) = 0 or char_length(t.s) > 4 then update set v = -t.v returning old.id, new.v; select * from t; rollback;
merge into w using src on w.id = src.id when matched then update set v = w.v + src.v; select * from t; rollback;
merge into w using src on w.id = src.id when matched then update set v = w.v * 900; select * from t; rollback;
merge into w using src on w.id = src.id + 5 when not matched then insert values (src.id, src.v, src.s) when not matched by source then update set v = 9; select * from t; rollback;
set term ^; create trigger wu for w before update as begin update t set v = new.v + 1 where id = old.id and v = old.v; end^ set term ;^ commit;
merge into w using src on w.id = src.id when matched then update set v = w.v + src.v; select * from t; rollback;
merge into w using src on w.id = src.id when matched and w.v > 2 then update set v = w.v * 9; select * from t; rollback;
merge into w using src on w.id = src.id + 5 when not matched by source then update set v = 9; select * from t; rollback;
Q

same 'a name a branch cannot see' 90 <<'Q'
create table t(id int, v int, w int); create table src(id int, v int, z int); commit; insert into t values(1,1,1); insert into src values(1,2,3); commit;
merge into t using src on t.id = src.id + 1 when not matched then insert (id, v) values (src.id, t.w);
merge into t a using src on a.id = src.id + 1 when not matched then insert (id, v) values (src.id, a.w);
merge into t a using src on a.id = src.id + 1 when not matched and a.v > 1 then insert (id, v) values (src.id, 1);
merge into t a using src on a.id = src.id + 1 when not matched
 then insert (id, v) values (src.id, w);
merge into t a using src b on a.id = b.id + 1 when not matched by source and z > 1 then delete;
merge into t a using src b on a.id = b.id + 1 when not matched by source then update set v = z;
merge into t a using src b on a.id = b.id + 1 when not matched by source and b.z > 1 then delete;
merge into t a using src b on a.id = b.id + 1 when not matched by source then update set v = b.v;
merge into t a using src b on a.id = b.id + 1 when not matched by source then update set v = v + 1;
merge into t a using src b on a.id = b.id + 1 when matched and w > z then update set v = q;
merge into t a using src b on a.id = b.id when matched and q > 1 then update set v = 1;
merge into t a using src b on a.id = b.id + 1 when not matched then insert (id) values (q);
merge into t a using src b on a.id = b.id when matched and a.v is not null and not z between 5 and 6 then update set v = null, w = b.v + z; select * from t;
merge into t a using src b on a.id = b.id when matched and a.v is null and z in (3) and 'q' <> 'r' then update set v = current_connection * 0, w = -z; select * from t;
merge into t using src on t.id = src.id + 1 when not matched then insert (id, v) values (id, v); select * from t; 
rollback;
merge into t using src on t.id = src.id + 1 when not matched then insert (id, v) values (id, v+z); select * from t; 
rollback;
merge into t using src on t.id = src.id + 1 when not matched and v > 1 then insert (id, v) values (src.id, src.v); select * from t; 
rollback;
merge into t using src on t.id = src.id + 1 when not matched and w > 1 then insert (id, v) values (src.id, src.v); select * from t; 
rollback;
merge into t using src on t.id = src.id + 1 when not matched then insert (id, v) values (src.id, w); select * from t; 
rollback;
merge into t using src on t.id = src.id + 1 when not matched by source and v > 0 then update set v = w + v; select * from t;
Q

same 'the rows counted before a statement failed' 20 <<'Q'
create table t(id int, v int); create unique index ti on t(id); create table src(id int, v int check (v < 90)); create table c(id int, v int check (v < 25)); commit;
insert into t values(1,1); insert into t values(2,2); insert into src values(5,20); insert into src values(6,30); insert into src values(2,40); commit; set count on;
insert into t select id, v from src; insert into c select id, v from src; insert into c select id, v from src where v < 25;
merge into t using src on t.id = src.id + 100 when not matched then insert (id) values (src.id);
merge into c using src on c.id = src.id when not matched then insert values (src.id, src.v);
merge into t using src on t.id = src.id when matched then update set v = 1/0 when not matched then insert values (src.id, src.v);
select * from t; select * from c;
Q

rm -f "$D/mergewalk-fc.fdb"
took=$( { echo "create database '127.0.0.1/$PORT:$D/mergewalk-fc.fdb' user '$U' password '$P'; create table t(id int primary key, v int); create table s(id int, v int); commit;
set term ^; execute block as declare i int = 0; begin while (i < 20000) do begin i = i + 1; insert into s values(:i, :i); if (mod(i, 2) = 0) then insert into t values(:i, 0); end end^ set term ;^ commit;
set stats on; merge into t using s on t.id = s.id when matched then update set v = s.v when not matched then insert values(s.id, s.v); set stats off; set heading off; select 'sum', count(*), sum(v) from t;"; } |
    "$ISQL" -q 2>&1 | awk '/^Elapsed/ {t = $4} /^sum/ {print $2, $3, (t < 8) ? "fast" : "slow " t}')
if [ "$took" = "20000 200010000 fast" ]; then echo "OK   20,000 rows"; else echo "FAIL 20,000 rows: $took"; fail=1; fi

# (through the driver, parameters anywhere: the answers and the rows left)
if [ -x "${FCPY:-}" ]; then
    e=$("$FCPY" "$(dirname "$0")/merge-params.py" 3050 "$D/mergewalk-eng.fdb" 2>/dev/null)
    c=$("$FCPY" "$(dirname "$0")/merge-params.py" "$PORT" "$D/mergewalk-fc.fdb" 2>/dev/null)
    if [ "$(printf '%s\n' "$e" | wc -l)" -ge 16 ] && [ "$e" = "$c" ]; then echo "OK   parameters [$(printf '%s\n' "$e" | wc -l) lines]"
    else echo "DIFF parameters"; diff <(printf '%s\n' "$e") <(printf '%s\n' "$c") | head -12 | sed 's/^/     /'; fail=1; fi
else echo "SKIP parameters: no FCPY"; fi

[ $fail = 0 ] && echo "PASS mergewalk"
exit $fail
