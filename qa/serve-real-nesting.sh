#!/bin/bash
# STATEMENTS NESTED DEEP. The engine takes 512 BEGIN .. END in one another
# and refuses more; IF, WHILE and WHEN have no limit there. Here a body is
# walked recursively, and a stack that overflows ends the SERVER, with every
# connection (upstream's core_4884 did it to v0.5.86): so the engine's limit,
# in the engine's words, and this server's own - 2000 statements in one
# another, a loop counted twice - with the server alive after each.
#
# Usage: qa/serve-real-nesting.sh [port]   (default 4919)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4919}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
FC_SRV_TRACE=1 "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-nesting.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/nesting-*.fdb' EXIT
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
    a=$(run 3050 "$D/nesting-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/nesting-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}

gen() {
python3 - <<'P'
def block(b): return "execute block returns (n int) as begin\n" + b + "\nsuspend; end^\n"
def nest(d): return "begin\n" * d + "n = 1;\n" + "end\n" * d
o = "set term ^;\n"
for d in (511, 512, 8000): o += block(nest(d))
for d in (511, 2000): o += block("begin\n" * d + "n = 1;" + "when any do n = 2; end\n" * d)
o += block("for select 1 from rdb$database into n do\n" * 250 + "n = 1;")
for d in (513, 1990):
    o += block("if (1 = 1) then\n" * d + "n = 1;") + block("if (n = 1) then n = 2; else\n" * d + "n = 3;")
o += block("if (1 = 1) then begin\n" * 300 + "while (n is null) do for select 1 from rdb$database into n do if (1 = 1) then\n" * 80 + "n = 1;\n" + "end\n" * 300)
o += block("n = case when 1 = 1 then 1 else 2 end;\n" * 1500 + "if (n = 1) then n = 2; if (n = 2) then n = 3; else n = 4;\n" * 3000)
o += "create procedure p returns (n int) as " + nest(513) + "^\ncreate or alter trigger tr on connect as declare n int; " + nest(513) + "^\n"
o += "create function f returns int as declare n int; " + nest(513) + "^\ncreate procedure p2 returns (n int) as " + nest(512) + "^\n"
o += "recreate package pk as begin end^\ncreate package body pk as begin procedure q as declare n int; " + nest(513) + " end^\n"
o += "create procedure p3 as declare procedure s as declare n int; " + nest(513) + " begin end^\nalter procedure p2 returns (n int) as " + nest(513) + "^\n"
print(o + "set term ;^\nselect rdb$procedure_name from rdb$procedures where rdb$system_flag = 0;")
P
}
same "the engine's limit, and nests it takes" 60 <<< "$(gen)"
run "$PORT" "$D/nesting-fc.fdb" >/dev/null 2>&1 <<< "$(python3 -c '
print("set term ^;")
for w in ("if (1 = 1) then", "while (1 = 1) do", "for select 1 from rdb$database into n do", "if (n = 1) then n = 2; else"):
    for d in (990, 2100, 20000): print("execute block returns (n int) as begin\n" + (w + "\n") * d + "exit; end^")
')"
kill -0 $srv 2>/dev/null && echo "OK   the server lives after nests of 20000" || { echo "FAIL the server ended"; fail=1; }
[ $fail = 0 ] && echo "PASS nesting" || echo "FAIL nesting"
exit $fail
