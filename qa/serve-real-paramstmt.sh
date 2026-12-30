#!/bin/bash
# PARAMETERS ANYWHERE IN A STATEMENT (paramstmt.py, some 17,000 answers):
# `N > ? * 2` over eight column types and nineteen values, SET and WHERE and
# HAVING with parameters of their own, `INSERT .. SELECT ID, ? .. WHERE I = ?`,
# `I IN (? * 1, 3)`, and arithmetic over a `?` inside a subquery, nested ones
# too. Every answer, every write read back and every description of a
# parameter has to be the engine's, and a DOUBLE copied from table to table the
# same one. So have a text beside texts in COALESCE, IIF, NULLIF and CASE (its
# length counts), and long and blank-padded texts into number columns. What this server does not serve yet is
# "refused" - allowed, and counted, so that it can only become less.
#
# And a text into a DOUBLE: the engine adds the digits up one by one, so one
# of 17 digits and more ends a last bit away from the nearest double.
#
# Usage: qa/serve-real-paramstmt.sh [port]   (default 4753)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4753}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
REFUSED=157
here=$(cd "$(dirname "$0")" && pwd)
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-paramstmt.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/paramstmt-*' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0

if [ -n "${FCPY:-}" ]; then
    "$FCPY" "$here/paramstmt.py" 3050 "$D/paramstmt-e.fdb" > "$D/paramstmt-a" 2>&1 &
    "$FCPY" "$here/paramstmt.py" "$PORT" "$D/paramstmt-f.fdb" > "$D/paramstmt-b" 2>&1
    wait $!
    n=$(wc -l < "$D/paramstmt-a")
    if [ "$n" -lt 16000 ] || [ "$n" != "$(wc -l < "$D/paramstmt-b")" ]; then
        echo "FAIL parameters: $n answers from the engine, $(wc -l < "$D/paramstmt-b") here"; fail=1
        tail -2 "$D/paramstmt-a"; tail -2 "$D/paramstmt-b"
    else
        for k in P V Q D T L; do
            paste -d $'\x01' "$D/paramstmt-a" "$D/paramstmt-b" | grep -a "^$k " > "$D/paramstmt-k"
            awk -F $'\x01' '$1 != $2 && $2 !~ / refused$/ { print "     engine: " $1; print "     here:   " $2 }' "$D/paramstmt-k" > "$D/paramstmt-d"
            if [ -s "$D/paramstmt-d" ]; then echo "DIFF parameters, $k lines"; head -20 "$D/paramstmt-d" | cut -c1-220; fail=1
            else echo "OK   parameters, $k lines [$(wc -l < "$D/paramstmt-k")]"; fi
        done
        r=$(paste -d $'\x01' "$D/paramstmt-a" "$D/paramstmt-b" | awk -F $'\x01' '$1 != $2 && $2 ~ / refused$/' | wc -l)
        if [ "$r" -gt "$REFUSED" ]; then echo "DIFF $r answers refused, at most $REFUSED expected"; fail=1
        else echo "OK   refused: $r of $n"; fi
    fi
else echo "SKIP parameters: no FCPY"; fi

run() { # <port> <file>
    rm -f "$2"
    {   echo "create database '127.0.0.1/$1:$2' user '$U' password '$P' default character set utf8;"
        echo "create table t(id int, d double precision, v varchar(60)); commit;"
        i=0
        for x in 0.99999999999999999 0.9999999999999999 1.1000000000000000888 123456789012345678901234567890.5 \
                 3.14159265358979323846 2.71828182845904523536e-5 1e22 1e23 9007199254740993 4.9e-322 1.7976931348623157e308 \
                 0.1 12345.678901234567890123 -0.30000000000000000001 5e-1 7e0; do
            i=$((i + 1))
            echo "insert into t values($i, '$x', '$x');"
            echo "insert into t select $i + 100, cast(v as double precision), v from t where id = $i;"
        done
        echo "commit; set list on; select id, cast(cast(d as decfloat(34)) as varchar(50)) x from t order by id;"
        echo "select t.id from t join t u on u.id = t.id + 100 and u.d <> t.d;"
    } | "$ISQL" -q 2>&1 | grep -av '^After line'
}
run 3050 "$D/paramstmt-e.fdb" > "$D/paramstmt-a"
run "$PORT" "$D/paramstmt-f.fdb" > "$D/paramstmt-b"
if [ "$(wc -l < "$D/paramstmt-a")" -lt 60 ]; then echo "FAIL texts into a DOUBLE: the engine answered too little"; fail=1
elif cmp -s "$D/paramstmt-a" "$D/paramstmt-b"; then echo "OK   texts into a DOUBLE [$(wc -l < "$D/paramstmt-a") lines]"
else echo "DIFF texts into a DOUBLE"; diff "$D/paramstmt-a" "$D/paramstmt-b" | head -20; fail=1; fi

[ $fail = 0 ] && echo "OK   paramstmt: all served as the engine"
exit $fail
