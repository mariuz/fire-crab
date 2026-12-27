#!/bin/bash
# METADATA LARGER THAN A PAGE: sources, BLR and descriptions of level 1 and 2 blobs.
#
#   qa/serve-real-bigmeta.sh [port]
set -u
trap '' PIPE
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"; GBAK="${GBAK:-gbak}"
REAL="${FC_REAL_PORT:-3050}"; PORT="${1:-4997}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson; W=$(mktemp -d); LOG="/tmp/fc-bigmeta-$PORT.log"
fail=0; ran=0
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 & srv=$!
sleep 1
sql() { timeout -k 2 90 "$ISQL" -q -user "$U" -password "$P" "$@" 2>&1; }
same() { # <name> <engine file> <our file>
    ran=$((ran + 1))
    if cmp -s "$2" "$3" && [ -s "$2" ]; then echo "OK   $1"
    else echo "DIFF $1"; diff "$2" "$3" | head -20; fail=1; fi; }
clean() { # <name> <file>: the engine's own validation
    ran=$((ran + 1)); local out; out=$("$GFIX" -v -full -user "$U" -password "$P" "127.0.0.1/$REAL:$2" 2>&1)
    if [ -z "$out" ]; then echo "OK   $1"; else echo "DIFF $1: $out"; fail=1; fi; }
python3 - > "$W/a.sql" <<'E'
print("set term ^;")
for name,n in (("P7",7000),("P9",9000),("P40",40000),("P70",70000)):
    print(f"create procedure {name} returns (r int) as begin")
    k=0; out=[]
    while sum(map(len,out))<n: out.append(f"  r = {k}; /* filler line {k:06d} abcdefghij */\n"); k+=1
    print("".join(out)+"  suspend; end^")
print("create table wide ("+", ".join(f"col_{i:04d} varchar(20) default 'dflt{i}' not null" for i in range(600))+")^")
print("create view vbig as select "+", ".join(f"col_{i:04d} || '{'x'*60}' as c{i}" for i in range(250))+" from wide^")
print("comment on table wide is '"+"z"*40000+"'^")
print("set term ;^\ncommit;")
E
cat > "$W/b.sql" <<'E'
set list on;
select rdb$procedure_name n, octet_length(rdb$procedure_source) s, hash(rdb$procedure_source) h, octet_length(rdb$procedure_blr) b, hash(rdb$procedure_blr) hb from rdb$procedures where rdb$system_flag=0 order by 1;
select rdb$relation_name n, octet_length(rdb$view_source) s, hash(rdb$view_source) h, octet_length(rdb$view_blr) b, hash(rdb$view_blr) hb, octet_length(rdb$description) d, octet_length(rdb$runtime) rt from rdb$relations where rdb$system_flag=0 order by 1;
select r from p70;
insert into wide default values;
select col_0599 from wide;
select char_length(c249) from vbig;
drop procedure p70; drop view vbig; commit;
select count(*) from rdb$procedures where rdb$system_flag=0;
E
for w in "eng:$REAL" "fc:$PORT"; do F="$D/fc-bigmeta-$PORT-${w%:*}.fdb"; rm -f "$F"; DB="127.0.0.1/${w#*:}:$F"
    echo "create database '$DB' page_size 8192;" | sql; chmod 666 "$F" 2>/dev/null
    for q in a b; do sql "$DB" -i "$W/$q.sql" > "$W/$q.${w%:*}"; done; echo done >> "$W/a.${w%:*}"; done
same "routines, a view, a comment and a 600-column table past one page are stored" "$W/a.eng" "$W/a.fc"
same "... read back the same, run, and drop" "$W/b.eng" "$W/b.fc"
F="$D/fc-bigmeta-$PORT-fc.fdb"; clean "... and the engine validates the file" "$F"
for w in eng fc; do echo "select octet_length(rdb\$procedure_source), hash(rdb\$procedure_source) from rdb\$procedures where rdb\$procedure_name='P40'; select r from p40;" | sql "127.0.0.1/$REAL:$D/fc-bigmeta-$PORT-$w.fdb" > "$W/x.$w"; done
same "... reads a 40 KB source from it and runs the procedure" "$W/x.eng" "$W/x.fc"

ran=$((ran + 1))
if kill -0 $srv 2>/dev/null && ! grep -aq 'panicked at' "$LOG"; then echo "OK   the server is still running, with no panic"
else echo "DIFF the server died or panicked: $LOG"; fail=1; fi
kill $srv 2>/dev/null; rm -rf "$W"; rm -f "$D"/fc-bigmeta-*-$PORT*.f??
echo "ran $ran checks"
if [ "$ran" -lt 5 ]; then echo "FAIL only $ran checks ran (floor 5)"; fail=1; fi
exit $fail
