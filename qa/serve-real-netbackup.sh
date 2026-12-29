#!/bin/bash
# `gbak -b host:db`: A BACKUP OVER THE NETWORK, by gbak's own requests (not
# `-se`). One database is backed up through both servers and the two files are
# compared BYTE FOR BYTE, the server's address and the clock aside: every type
# with its least, greatest and null values, texts in four character sets, rows
# stored before an ALTER, empty blobs, computed columns, a view, a temporary
# table, more blobs than a connection has handles; and the engine's employee,
# with its arrays. Then with `-par 3`, whose workers each read some pages, and
# the engine restores what this server wrote.
#
# Usage: qa/serve-real-netbackup.sh [port]   (default 4909)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GBAK="${GBAK:-gbak}"
PORT="${1:-4909}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
T=$(mktemp -d)
FC_SRV_TRACE= "$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-netbackup.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"; rm -f "$D"/netbackup-*.fdb' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }
fail=0
backup() { # <port> <database> <file> [gbak's switches]
    local p=$1 db=$2 f=$3 bare=${#2}; shift 3
    # The address is in the file, and what follows the end in its last block
    # is left from the block before: both addresses must be as long. The
    # sweep's ports are not all as long as 3050; slashes make up for it.
    while [ $((${#p} + ${#db})) -lt $((6 + bare)) ]; do db="/$db"; done
    "$GBAK" -b "$@" -user "$U" -pas "$P" "127.0.0.1/$p:$db" "$f" 2>&1
}
alike() { # <label> <file> <file> <least bytes>
    python3 - "$@" "$PORT" <<'PY'
import re, sys
label, a, b, least, port = sys.argv[1:6]
def read(f):
    b = open(f, 'rb').read()
    b = re.sub(rb'127\.0\.0\.1/\d+:/+', lambda m: b'@' * len(m.group()), b)
    return re.sub(rb'[A-Z][a-z]{2} [A-Z][a-z]{2} [ \d]\d \d\d:\d\d:\d\d \d{4}', b'CLOCK', b, count=1)
try: x, y = read(a), read(b)
except OSError as e: print('FAIL %s: %s' % (label, e)); sys.exit(1)
if len(x) < int(least): print('FAIL %s: the engine wrote only %d bytes' % (label, len(x))); sys.exit(1)
if x == y: print('OK   %s [%d bytes]' % (label, len(x))); sys.exit(0)
n = next((i for i, (p, q) in enumerate(zip(x, y)) if p != q), min(len(x), len(y)))
print('DIFF %s: at byte %d of %d and %d' % (label, n, len(x), len(y)))
print('     eng', x[max(0, n - 20):n + 40]); print('     fc ', y[max(0, n - 20):n + 40]); sys.exit(1)
PY
    [ $? = 0 ] || fail=1
}
both() { # <label> <database> <least bytes>
    local e f
    e=$(backup 3050 "$2" "$T/eng.fbk"); f=$(backup "$PORT" "$2" "$T/fc.fbk")
    [ "$e" = "$f" ] || { echo "DIFF $1: gbak said"; printf '%s\n' "$f" | head -4 | sed 's/^/     /'; fail=1; }
    alike "$1" "$T/eng.fbk" "$T/fc.fbk" "$3"
    rm -f "$T/par.fbk"
    f=$(backup "$PORT" "$2" "$T/par.fbk" -par 3)
    [ "$e" = "$f" ] || { echo "DIFF $1, three workers: gbak said"; printf '%s\n' "$f" | head -4 | sed 's/^/     /'; fail=1; }
}
sums() { # <database file>: the rows of what was restored
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/3050:$1" <<'SQL' 2>&1 | grep -vE '^(B[TB]|ARR) +[0-9a-f]+:[0-9a-f]+$'
set list on; select * from a order by id; select * from old order by id;
select count(*), sum(char_length(t)), sum(id), min(t || ''), max(t || '') from many;
SQL
}

TY="$D/netbackup-types.fdb"; rm -f "$TY"
sed "s#@DB@#$TY#; s#SYSDBA#$U#; s#masterkey#$P#" <<'SQL' | "$ISQL" -q -ch utf8
create database '127.0.0.1/3050:@DB@' user SYSDBA password 'masterkey' default character set utf8;
create domain dn as numeric(18,4);
create table a (id int, s smallint, b bigint, i128 int128, n9 numeric(9,2), n38 decimal(38,5), f float, d double precision, dt date, tm time, ts timestamp, ttz time with time zone, tstz timestamp with time zone, bo boolean, d16 decfloat(16), d34 decfloat(34), c char(5), cu char(3) character set win1252, co char(4) character set octets, v varchar(20), vw varchar(9) character set iso8859_1, bt blob sub_type text, bb blob, dm dn, cmp computed by (id*2));
create table old (id int, x smallint);
create table emp (id int);
create view vv as select id from a;
create global temporary table gt (id int) on commit preserve rows;
commit;
insert into a (id) values (null);
insert into a (id,s,b,i128,n9,n38,f,d,dt,tm,ts,ttz,tstz,bo,d16,d34,c,cu,co,v,vw,bt,bb,dm) values (-1,-32768,-9223372036854775808,-170141183460469231731687303715884105728,-1234567.89,-99999999999999999999.12345,-1.5e10,2.2e-300,'1858-11-16','23:59:59.9999','9999-12-31 23:59:59.9999','10:11:12.1314 Europe/Bucharest','2026-12-29 10:11:12 -03:30',true,-1.234567890123456e-300,'-Infinity','aé','é€ü',x'00FF10','ăîșț','ñç','text é',x'0001FF',-0.0001);
insert into a (id,s,b,i128,n9,f,d,bo,c,v,bt,bb) values (2147483647,32767,9223372036854775807,170141183460469231731687303715884105727,0.01,0,0,false,'','','','');
insert into old values (1,2); insert into old values (3,null);
commit;
alter table old alter x type varchar(10); alter table old add y int default 7 not null; alter table old add z date;
commit;
insert into old (id,x) values (5,'new');
commit;
create table many (id int not null primary key, t blob sub_type text); commit;
insert into many select n, iif(mod(n, 50) = 0, '', 'blob ' || n) from generate_series(1, 34000) as g(n); commit;
SQL
gfix -h 1234 -user "$U" -pas "$P" "127.0.0.1/3050:$TY"
both "every type, old rows, 34,000 blobs" "$TY" 1000000
want=$(sums "$TY")
for f in fc par; do
    R="$D/netbackup-$f.fdb"; rm -f "$R"
    said=$("$GBAK" -c -user "$U" -pas "$P" "$T/$f.fbk" "127.0.0.1/3050:$R" 2>&1); got=$(sums "$R")
    if [ -z "$said" ] && [ "$got" = "$want" ] && [ "$(printf '%s\n' "$want" | wc -l)" -gt 80 ]; then echo "OK   the engine restores it ($f) [$(printf '%s\n' "$got" | wc -l) lines]"
    else echo "DIFF the engine restores it ($f) $said"; diff <(printf '%s\n' "$want") <(printf '%s\n' "$got") | head -10 | sed 's/^/     /'; fail=1; fi
done
EMP="$D/netbackup-emp.fdb"; rm -f "$EMP"
"$GBAK" -b -user "$U" -pas "$P" 127.0.0.1/3050:employee "$T/emp.fbk" && "$GBAK" -c -user "$U" -pas "$P" "$T/emp.fbk" "127.0.0.1/3050:$EMP"
both "employee, with its arrays" "$EMP" 50000
[ $fail = 0 ] && echo "PASS" || echo "FAIL"
exit $fail
