#!/bin/bash
# EXCEPTION <name> - with a message, with USING, alone in a handler - and WHEN
# EXCEPTION <name>, in procedures that write: which handler runs, what the
# block undoes, what leaves the procedure and with which words. After a handler
# has run, every WHEN ANY behind it in the block runs too (the engine's walk
# does not stop). Both servers run the same script, the engine's output the
# only expectation; then 100 random procedures and 100 random blocks.
#
# Not here, where the engine goes wrong itself once a second handler runs: a
# SUSPEND in a handler loses its row, after a LEAVE the next error is not caught.
#
# Usage: qa/serve-real-raise.sh [port]   (default 4984)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4984}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-raise.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/raise-*.fdb' EXIT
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
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//' | grep -vE '^[A-Z$_]+ +[0-9a-f]+:[0-9a-f]+$' # (blob ids)
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/raise-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/raise-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "exceptions raised, caught, raised again" 100 <<'SQL'
create table t(id int not null primary key, k int);
insert into t values (1,1);
create exception boom 'boom'; create exception bam 'bam @1 @2'; create exception "low" 'q';
create table l(s varchar(60));
set term ^;
create procedure q1 as begin begin update t set k = 5 where id = 1; exception boom; when any do update t set k = k + 1; end end^
create procedure q2 as declare i int = 1; begin while (i < 3) do begin begin update t set k = 5 where id = 1; exception boom; when any do update t set k = k + 1; end i = i + 1; end end^
create procedure q3 as declare x int; begin begin exception boom; when any do x = 5; end update t set k = :x; end^
create procedure q4 as begin update t set k = 77; begin exception boom; when exception bam do update t set k = 8; when exception boom do insert into l values ('boom'); when any do insert into l values ('any'); end end^
create procedure q5 as begin update t set k = 78; begin exception boom; when exception bam do update t set k = 8; end end^
create procedure q6 as begin update t set k = 79; begin begin exception boom; when exception boom do begin insert into l values ('in'); exception; end end when exception boom do insert into l values ('out'); end exception; insert into l values ('none'); end^
create procedure q7 as begin update t set k = 80; begin exception bam using (1, 'x'); when exception bam, exception boom do insert into l values ('bam'); end end^
create procedure q8 as declare i int = 0; begin while (i < 5) do begin i = i + 1; begin if (i = 2) then exception boom 'message ' || i; if (i = 4) then exception "low"; insert into l values (:i); when exception "low" do leave; when any do insert into l values ('any' || :i); end end insert into l values ('end'); end^
create procedure q9 as begin update t set k = 81; begin exception boom 'x' || (1/0); when exception boom do insert into l values ('boom'); when any do insert into l values ('div'); end end^
create procedure r1 as begin update t set k = 82; exception boom 'own text'; end^
create procedure r2 as begin insert into l values ('r2'); begin execute procedure r1; when exception boom do insert into l values ('from r1'); end execute procedure r1; end^
create procedure r3 as begin begin exception boom; when any do begin begin exception bam; when any do insert into l values ('inner'); end exception; insert into l values ('after'); end end end^
create procedure r4 as begin begin insert into t values (1, 1); when exception boom do insert into l values ('boom'); when any do insert into l values ('key'); end end^
create procedure r5 returns (a int) as begin a = 1; suspend; begin a = 2; suspend; exception boom; when exception boom do begin a = 3; suspend; end end a = 4; suspend; exception bam using (3); end^
set term ;^
commit;
execute procedure q1; select * from t; select * from l; delete from l; commit;
execute procedure q2; select * from t; select * from l; delete from l; commit;
execute procedure q3; select * from t; select * from l; delete from l; commit;
execute procedure q4; select * from t; select * from l; delete from l; commit;
execute procedure q5; select * from t; select * from l; delete from l; commit;
execute procedure q6; select * from t; select * from l; delete from l; commit;
execute procedure q7; select * from t; select * from l; delete from l; commit;
execute procedure q8; select * from t; select * from l; delete from l; commit;
execute procedure q9; select * from t; select * from l; delete from l; commit;
execute procedure r1; select * from t; select * from l; delete from l; commit;
execute procedure r2; select * from t; select * from l; delete from l; commit;
execute procedure r3; select * from t; select * from l; delete from l; commit;
execute procedure r4; select * from t; select * from l; delete from l; commit;
select * from r5; select sum(a) from r5 where a < 4;
SQL
same "several handlers of one block" 40 <<'SQL'
create exception boom 'boom'; create exception bam 'bam';
create table l(s varchar(60));
set term ^;
create procedure a1 as begin exception boom; when exception boom do insert into l values ('1'); when any do insert into l values ('2'); end^
create procedure a2 as begin exception boom; when any do insert into l values ('1'); when exception boom do insert into l values ('2'); end^
create procedure a3 as begin exception boom; when any do insert into l values ('1'); when any do insert into l values ('2'); end^
create procedure a4 as begin exception boom; when exception boom do insert into l values ('1'); when exception boom do insert into l values ('2'); when exception bam do insert into l values ('3'); end^
create procedure a5 as begin exception boom; when exception boom do begin insert into l values ('1'); exit; end when any do insert into l values ('2'); end^
create procedure a6 as begin exception boom; when exception boom do begin insert into l values ('1'); exception bam; end when any do insert into l values ('2'); end^
create procedure a7 as declare i int; begin i = 1/0; when gdscode arith_except do insert into l values ('1'); when sqlstate '22012' do insert into l values ('2'); when any do insert into l values ('3'); end^
create procedure b1 as begin begin exception boom; when exception boom do begin insert into l values ('1'); exit; end when any do insert into l values ('2'); end insert into l values ('3'); end^
create procedure b3 as begin begin exception boom; when exception boom do begin insert into l values ('1'); end when any do begin insert into l values ('2'); exception; end end insert into l values ('3'); end^
create procedure b4 as begin begin exception boom; when exception bam, any do insert into l values ('1'); when any do begin insert into l values ('2'); exit; end when any do insert into l values ('4'); end insert into l values ('3'); end^
create procedure b6 as begin begin insert into l values ('0'); exception boom; when exception boom do begin insert into l values ('1'); end when any do begin insert into l values ('2'); exception bam; end end insert into l values ('3'); end^
set term ;^
commit;
select 'a1' from rdb$database; execute procedure a1; select * from l; rollback;
select 'a2' from rdb$database; execute procedure a2; select * from l; rollback;
select 'a3' from rdb$database; execute procedure a3; select * from l; rollback;
select 'a4' from rdb$database; execute procedure a4; select * from l; rollback;
select 'a5' from rdb$database; execute procedure a5; select * from l; rollback;
select 'a6' from rdb$database; execute procedure a6; select * from l; rollback;
select 'a7' from rdb$database; execute procedure a7; select * from l; rollback;
select 'b1' from rdb$database; execute procedure b1; select * from l; rollback;
select 'b3' from rdb$database; execute procedure b3; select * from l; rollback;
select 'b4' from rdb$database; execute procedure b4; select * from l; rollback;
select 'b6' from rdb$database; execute procedure b6; select * from l; rollback;
SQL
# the generator of bodykeys, its errors user exceptions
gen() { sed -n "/^gen() {/,/^P$/p" "$(dirname "$0")/serve-real-bodykeys.sh" | sed '1d;$d' |
    sed "s/x = 1\/0; when any do x = 5;/exception boom; when exception boom do x = 5; when any do x = 6;/" | python3 - "$1" "$2"; }
same "100 random procedures" 5000 <<< "$(gen 7 100)"
# the same as EXECUTE BLOCK: one that writes in a loop is compiled
same "100 random blocks" 4000 <<< "$(gen 21 100 | sed -E 's/^create procedure (p[0-9]+) as/execute block as/; /^execute procedure p[0-9]+;$/d')"
served=$(grep -c 'exe_proc_write served' /tmp/fc-serve-raise.log)
[ "$served" -ge 140 ] && echo "OK   the compiled route ran them" || { echo "FAIL only $served ran on the compiled route"; fail=1; }
[ $fail = 0 ] && echo "PASS raise" || echo "FAIL raise"
exit $fail
