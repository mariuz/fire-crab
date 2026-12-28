#!/bin/bash
# Blocks that write many wide rows. The compiled route keeps what a request
# wrote until the request ends: long data packed, and past 512 MB of text the
# request goes to the source interpreter, which writes each row as it goes. Both
# servers run the same script; then the most memory the server ever held.
# (200,000 rows of a VARCHAR(32000) ended it once: upstream's core_2966.)
#
# Usage: qa/serve-real-widerows.sh [port]   (default 4989)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4989}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-widerows.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/widerows-*.fdb' EXIT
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
    a=$(run 3050 "$D/widerows-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/widerows-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "varying text: 60,000 rows, changed and undone" 12 <<'SQL'
create table t(id int not null primary key, col varchar(8000)); commit;
set term ^;
execute block as declare i int = 0; begin while (i < 60000) do begin insert into t values (:i, mod(:i, 10)); i = i + 1; end end^
execute block as declare i int = 0; begin while (i < 3000) do begin update t set col = col || lpad('x', mod(:i, 700), 'yz') where id = :i; i = i + 1; begin delete from t where id = :i + 10000; if (mod(i, 2) = 0) then i = i + 1 / 0; when any do i = i + 1; end end end^
set term ;^
commit;
select count(*), sum(char_length(col)), sum(hash(col)) from t;
select char_length(col), count(*) from t where id < 40 group by 1;
SQL
same "padded text past what is kept: 100,000 rows" 3 <<'SQL'
create table t(id int, col char(8000)); commit;
set term ^;
execute block as declare i int = 0; begin while (i < 100000) do begin insert into t values (:i, mod(:i, 10)); i = i + 1; end end^
set term ;^
commit;
select count(*), sum(id), sum(cast(substring(col from 1 for 10) as int)) from t;
SQL
grep -q 'exe_proc_write served' /tmp/fc-serve-widerows.log && echo "OK   the compiled route ran the first ones" || { echo "FAIL none ran on the compiled route"; fail=1; }
top=$(awk '/VmHWM/{print int($2/1024)}' "/proc/$srv/status")
[ "$top" -lt 1500 ] && echo "OK   the server stayed under 1500 MB" || { echo "FAIL the server held $top MB"; fail=1; }
echo "     (at most $top MB)"
[ $fail = 0 ] && echo "PASS widerows" || echo "FAIL widerows"
exit $fail
