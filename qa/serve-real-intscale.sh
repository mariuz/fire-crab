#!/bin/bash
# A FUNCTION THAT ANSWERS A WHOLE NUMBER, beside a decimal: CHAR_LENGTH(V) * 1.5,
# EXTRACT(YEAR FROM D) / 2.0, N / MOD(X, 4) - in the select list, a WHERE, an
# aggregate, a CASE and a GROUP BY, with the types the engine describes.
#
# Usage: qa/serve-real-intscale.sh [port]   (default 4908)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4908}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-intscale.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/intscale-*.fdb' EXIT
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
    a=$(run 3050 "$D/intscale-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/intscale-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

same "whole-number functions and decimals" 200 <<'SQL'
create table w(x int, b bigint, h int128, s smallint, n numeric(9,2), d double precision, v varchar(5)); insert into w values (7, 8, 9, 10, 2.5, 1.5, '3');
select mod(x, 90) / 8.000 from w; 
select mod(b, 90) / 8.000 from w; 
select mod(b, 90) * 8.000 from w; 
select mod(x, 90) + 8.5 from w; 
select mod(x, 4) - n from w;
select mod(x, 4) * n from w;
select mod(b, 5) / n from w;
select mod(s, 4) / 2 from w;
select mod(h, 4) / 2 from w;
select mod(h, 4) / 2.0 from w;
select abs(x) / 2.0 from w;
select char_length(v) / 2.0 from w;
select sign(x) / 2.0 from w;
select extract(year from date '2020-01-01') / 2.0 from w;
select coalesce(x, 1) / 2.0 from w;
select iif(x > 1, x, 2) / 2.0 from w;
select cast(x as int) / 2.0 from w;
select bin_and(x, 3) / 2.0 from w;
select datediff(day from date '2020-01-01' to date '2020-01-05') / 2.0 from w;
select trunc(n) / 2.0, round(n, 1) / 2.0, floor(n) / 2.0 from w;
select n / mod(x, 4) from w;
select 10.0 / mod(x, 4) from w;
select -mod(x, 4) / 2.0 from w;
select (x + 1) / 2.0, (x * n) / 2.0, (n / 2) / 2.0 from w;
select maxvalue(x, 3) / 2.0, minvalue(x, b) / 2.0 from w;
select sum(x) / 2.0, sum(mod(x, 4)) / 2.0, count(*) / 2.0, avg(x) / 2.0, max(x) / 2.0 from w;
select mod(n, 2) / 2.0 from w; select position('a' in 'ba') / 2.0 from w; select octet_length(v) * 1.5 from w; select x / 2.0 / 3.0 from w; select x / d, mod(x, 4) / d from w;
select mod(b, 90) * 9223372036854775807.0 from w; select char_length(v) * 1000000000000000000.5 from w; select mod(x, 4) + 1.55555 - extract(month from date '2020-05-01') from w;
select sum(mod(x, 4) * 1.5), avg(char_length(v) / 3.00) from w; select * from w where char_length(v) * 1.5 > 1.4; select case when x > 1 then mod(x, 4) / 2.0 else 1 end from w; select coalesce(mod(x, 4) / 2.0, n) from w;
select mod(x, 4) / 2.0 as q from w group by 1; select cast(mod(x, 4) / 2.0 as varchar(20)) || 'z' from w; select mod(null, 4) / 2.0 from w; select round(mod(x, 4) / 2.0, 0) from w; select (select max(k) from (select mod(x,4) k from w)) / 2.0 from w;
set sqlda_display on; select mod(x, 4) / 2.0, char_length(v) + 1.5, mod(s, 3) * 2.25, position('a' in 'ba') - n from w;
SQL
[ $fail = 0 ] && echo "PASS intscale" || echo "FAIL intscale"
exit $fail
