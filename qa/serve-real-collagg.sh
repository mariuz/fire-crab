#!/bin/bash
# MIN AND MAX OVER A TEXT THAT GETS ITS COLLATION FROM A COLUMN: through an
# expression (`MAX(IIF(ID < 3, CI, NULL))`), over a join, and in HAVING. The
# collation picks the extreme and decides the comparison with it; until
# v0.5.80 all of these were refused.
#
# Both servers run the same script over their own new database, the engine's
# output the only expectation.
#
# Usage: qa/serve-real-collagg.sh [port]   (default 4992)
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4992}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-collagg.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$D"/collagg-*.fdb' EXIT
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
    "$ISQL" -q -ch utf8 -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1 | sed 's/[[:space:]]*$//'
}
same() { # <label> <least lines>  (script on stdin)
    local sql a b
    sql=$(cat)
    a=$(run 3050 "$D/collagg-eng.fdb" <<< "$sql")
    b=$(run "$PORT" "$D/collagg-fc.fdb" <<< "$sql")
    if [ "$(printf '%s\n' "$a" | wc -l)" -lt "$2" ]; then echo "FAIL $1: the engine answered too little"; printf '%s\n' "$a" | head -5 | sed 's/^/     /'; fail=1
    elif [ "$a" = "$b" ]; then echo "OK   $1 [$(printf '%s\n' "$a" | wc -l) lines]"
    else echo "DIFF $1"; diff <(printf '%s\n' "$a") <(printf '%s\n' "$b") | head -12 | sed 's/^/     /'; fail=1; fi
}
same "extremes of expressions and joins" 40 <<'QSQL'
create table p(id int not null, tc varchar(5) collate unicode_ci, tn varchar(5)); create table n(id int, g int); commit;
insert into p values(1,'rio','rio'); insert into p values(2,'RIO','RIO'); insert into p values(3,'foo','foo'); insert into p values(4,null,null); insert into p values(5,'Zed','Zed'); insert into n select id, mod(id,2) from p; commit;
set list on;
select g from n join p on p.id=n.id group by g having max(p.tc)='RIO';
select g, max(p.tc) m from n join p on p.id=n.id group by g having max(p.tc)='zed';
select id from p group by id having max(iif(id<3,tc,null))='Rio';
select max(iif(id<4,tc,null)) m, min(iif(id<4,tc,null)) i from p;
select g, max(iif(p.id<4,p.tc,null)) m, min(p.tc) i from n join p on p.id=n.id group by g order by g;
select max(p.tc) m, min(p.tc) i, count(distinct p.tc) c from n join p on p.id=n.id;
select g from n join p on p.id=n.id group by g having max(p.tc) in ('ZED','x');
select g from n join p on p.id=n.id group by g having max(p.tc) > 'SAO';
select g from n join p on p.id=n.id group by g having min(p.tc) between 'F' and 'S';
select max(tc||'') m from p; select max(coalesce(tc,'A')) m from p group by mod(id,2) having max(coalesce(tc,'A'))='RIO';
select case when max(tc)='ZED' then 1 else 0 end x from p; select max(p.tc) over(partition by g) m from n join p on p.id=n.id order by p.id;
QSQL
same "extremes in HAVING" 20 <<'QSQL'
create table p(id int not null, tc varchar(5) collate unicode_ci, tn varchar(5)); create table n(id int, g int); commit;
insert into p values(1,'rio','rio'); insert into p values(2,'RIO','RIO'); insert into n values(1,1); insert into n values(2,0); commit;
set list on;
select g from n join p on p.id=n.id group by g having max(tc)='RIO';
select g, max(p.tc) from n join p on p.id=n.id group by g having max(p.tc)='RIO';
select g from n join p on p.id=n.id group by g having max(p.tn)='RIO';
select id from p group by id having max(p.tc)='RIO';
select id from p group by id having max(tc)='RIO';
select tc from p group by tc having tc='RIO';
QSQL
[ $fail = 0 ] && echo "PASS collagg" || echo "FAIL collagg"
exit $fail
