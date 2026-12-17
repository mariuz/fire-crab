#!/bin/bash
# WINDOW functions - an aggregate with an OVER clause, answered on every
# input row: `<agg>(arg) OVER ( [PARTITION BY ...] )`. The rows are
# bucketed by the PARTITION BY keys (NULLs bucket together, as GROUP BY
# does), each bucket folded by the same machinery a grouped aggregate
# uses, and every row in a bucket answered that bucket's value - one row
# per INPUT row, not per bucket. `OVER ()` is one bucket of the whole
# result. The value's describe is the aggregate's own (COUNT -> BIGINT,
# MIN/MAX -> the source type, SUM/AVG widened at the source scale), named
# by the function unless aliased - the SAME contract a bare aggregate has.
#
# node-firebird drives fire-crab; isql-created twin answers the same query
# from the live engine; the row sets must be identical. Covered: the
# whole-partition AGGREGATE window - COUNT/SUM/MIN/MAX/AVG, integer /
# NUMERIC / text sources, one- and two-column partitions, `OVER ()`,
# several windows in one select, a window beside plain columns and an
# expression, a WHERE before the window, a NULL partition key, ORDER BY on
# the window column, COUNT(DISTINCT) OVER - and the RANKING functions
# ROW_NUMBER / RANK / DENSE_RANK OVER ( [PARTITION BY ...] ORDER BY ... ),
# with ties (RANK gaps, DENSE_RANK does not), DESC and text ordering, a
# partition, and a ranking beside an aggregate window in one select; and
# the RUNNING aggregate `<agg> OVER ( [PARTITION BY ...] ORDER BY ... )`
# under the default RANGE frame, where rows tying on the ORDER BY keys
# SHARE the cumulative value; and the NAVIGATION functions LAG / LEAD -
# `LAG(arg [, offset [, default]]) OVER ( [PARTITION BY ...] ORDER BY ...)`
# - reading a row `offset` positions back (LAG) or forward (LEAD), the
# default (else NULL) off the partition's ends, describing as the
# argument's own type; and the VALUE functions FIRST_VALUE / LAST_VALUE /
# NTH_VALUE, reading a frame row under the default RANGE frame -
# FIRST_VALUE the partition's first row, LAST_VALUE the current row's last
# peer, NTH_VALUE(n) the nth frame row (NULL if fewer); and an aggregate
# with an EXPLICIT `ROWS` frame - `<agg> OVER (ORDER BY ... ROWS BETWEEN
# <start> AND <end>)` and the `ROWS <start>` shorthand - a PHYSICAL-row
# moving window (bounds UNBOUNDED PRECEDING / n PRECEDING / CURRENT ROW /
# n FOLLOWING / UNBOUNDED FOLLOWING), clamped at the partition ends, an
# empty frame folding no rows (COUNT 0, the rest NULL). A VALUE function
# also takes an explicit `ROWS` frame - FIRST_VALUE the frame's first row,
# LAST_VALUE its last (so `ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED
# FOLLOWING` is the partition's last value), NTH_VALUE(n) the nth from the
# frame start.
#
# SCOPE. An AGGREGATE window with no ORDER BY is the whole-partition
# frame; with one and no explicit frame it is a RUNNING aggregate (default
# RANGE, peers share); an explicit `ROWS` frame is a physical moving
# window; an explicit `RANGE` frame is a VALUE window over a single
# INTEGER order key (ASC or DESC), the bounds measured in the key's own
# values (peers fall in naturally). A VALUE function takes an explicit
# `ROWS` frame too. A `RANGE` frame over a numeric/temporal key, a `RANGE`
# frame on a value function, a `GROUPS` frame, and a frame on a
# ranking/navigation function are later slices (refused).
#
# A WINDOW INSIDE A ROW SOURCE IS SERVED: a derived table, a CTE level, a
# union BRANCH, a VIEW, a scalar or IN subquery, a derived table on a
# JOIN's side, an INSERT ... SELECT and a FOR SELECT all fold a windowed
# projection, every one of them measured against the engine. What is still
# refused is a window whose OWN row source is not a single relation - over
# a JOIN directly, over a derived table WRAPPING a join, or over the rows
# of a RECURSIVE CTE - because the fold hangs off `Plan::Project` and
# `Plan::Join` carries no `windows` at all; and a window mixed with GROUP
# BY. Those are recorded by `known_diff` below, which FAILS if they ever
# start agreeing. A `?` inside a window is refused by BOTH servers (the
# engine with -804), so only the message text differs.
# Every ROW_NUMBER / LAG / LEAD / NTH / ROWS-frame check uses a
# TOTAL order - a tie leaves the row sequence unpinned, so only a total
# order is differentially deterministic.
#
# A named WINDOW clause - `... OVER w ... WINDOW w AS (<spec>)` - is
# rewritten to the inline `OVER (<spec>)` form before planning, so every
# window shape above works through a name too. A window that REFERENCES
# another window (`w2 AS (w1 ORDER BY x)`) is a later slice (refused).
#
# A FILTER on a window aggregate - `<agg>(x) FILTER (WHERE c) OVER (...)` -
# is rewritten to `<agg>(CASE WHEN c THEN x END) OVER (...)`, folding only
# the matching rows of each window frame; a FILTER on a ranking or
# navigation window refuses.
#
#   qa/serve-real-window.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4767}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
fail=0; ran=0
mkdir -p "$D"
if ! command -v node >/dev/null 2>&1 || ! node -e 'require("node-firebird")' >/dev/null 2>&1; then
    echo "SKIP: node-firebird not available"; exit 0
fi
mkdb() { rm -f "$1"; "$ISQL" -q -b -user "$U" -pas "$P" <<EOF >/dev/null 2>&1
CREATE DATABASE '$1' USER '$U' PASSWORD '$P' PAGE_SIZE 8192;
CREATE TABLE T (ID INTEGER, G INTEGER, H INTEGER, V INTEGER, N92 NUMERIC(9,2), NM VARCHAR(10));
COMMIT;
INSERT INTO T VALUES (1,10,1,5,1.50,'aa'); INSERT INTO T VALUES (2,10,1,3,2.50,'bb');
INSERT INTO T VALUES (3,20,1,9,5.00,'cc'); INSERT INTO T VALUES (4,20,2,9,1.00,'dd');
INSERT INTO T VALUES (5,30,2,1,2.00,'ee'); INSERT INTO T VALUES (6,30,2,7,3.00,NULL);
INSERT INTO T VALUES (7,NULL,NULL,4,NULL,'gg');
INSERT INTO T VALUES (8,NULL,3,6,4.00,'hh');
INSERT INTO T VALUES (9,40,3,9,6.00,'ii');
COMMIT;
CREATE TABLE T2 (K INTEGER);
CREATE VIEW VW AS SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) AS R FROM T;
COMMIT;
EOF
    chmod 666 "$1" 2>/dev/null
}
A="$D/fc-window-a.fdb"; B="$D/fc-window-b.fdb"
mkdb "$A"; mkdb "localhost:$B"

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-window-$PORT.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$A" "$B"' EXIT
i=0; while [ $i -lt 20 ]; do command -v nc >/dev/null && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break; i=$((i+1)); sleep 0.1; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire not running - port $PORT in use?"; exit 1; }

query() { # <sql> <host> <port> <db>
    timeout 25 env FC_Q="$1" FC_HOST="$2" FC_PORT="$3" FC_DB="$4" node -e '
      process.on("uncaughtException",()=>{console.log("CONN_ERR");process.exit(0);});
      const F=require("node-firebird");
      F.attach({host:process.env.FC_HOST,port:+process.env.FC_PORT,database:process.env.FC_DB,
                user:"SYSDBA",password:"masterkey"},(e,db)=>{
        if(e){console.log("CONN_ERR");process.exit(0);}
        db.query(process.env.FC_Q,(e2,r)=>{
          if(e2){console.log("ERR "+(e2.message||"").split("\n")[0].slice(0,44));db.detach();process.exit(0);}
          console.log(JSON.stringify(Array.isArray(r)?r:(r?[r]:[])));
          db.detach();process.exit(0);});});' 2>/dev/null
}
both() { # <label> <sql>
    local a b
    a=$(query "$2" 127.0.0.1 "$PORT" "$A")
    b=$(query "$2" 127.0.0.1 "$REAL" "$B")
    ran=$((ran + 1))
    if [ "$a" = "$b" ]; then echo "OK   $1: $a"
    else echo "DIFF $1"; echo "     fcwire: $a"; echo "     engine: $b"; fail=1; fi
}
# A RECORDED DIVERGENCE THAT EXPIRES BY ITSELF. The cell passes only while
# the two servers still DISAGREE and FAILS the moment they agree, so a
# later fix cannot leave a stale "known difference" standing in the gate.
# The engine must actually ANSWER for the record to mean anything: two
# servers that both fail to connect are the vacuous shape, not a
# divergence, and a control that agrees by erroring measures nothing.
known_diff() { # <label> <sql>
    local a b
    a=$(query "$2" 127.0.0.1 "$PORT" "$A")
    b=$(query "$2" 127.0.0.1 "$REAL" "$B")
    ran=$((ran + 1))
    if [ "$a" = "$b" ]; then
        echo "DIFF $1: the recorded divergence is GONE (both answer ${a:0:50}) - promote this cell to both()"
        fail=1
    elif [ -z "$b" ] || [ "$b" = "CONN_ERR" ] || [ "$a" = "CONN_ERR" ]; then
        echo "DIFF $1: VACUOUS - a server never answered (engine=${b:0:30} fcwire=${a:0:30})"
        fail=1
    else
        echo "OK   $1: recorded (engine ${b:0:44} / fcwire ${a:0:32})"
    fi
}

both "COUNT(*) OVER ()"        "SELECT ID, COUNT(*) OVER () C FROM T ORDER BY ID"
both "SUM OVER (PARTITION)"    "SELECT ID, SUM(V) OVER (PARTITION BY G) S FROM T ORDER BY ID"
both "MAX OVER (PARTITION)"    "SELECT ID, MAX(V) OVER (PARTITION BY G) M FROM T ORDER BY ID"
both "AVG OVER (PARTITION)"    "SELECT ID, AVG(V) OVER (PARTITION BY G) A FROM T ORDER BY ID"
both "MIN text OVER"           "SELECT ID, MIN(NM) OVER (PARTITION BY G) M FROM T ORDER BY ID"
both "SUM numeric OVER"        "SELECT ID, SUM(N92) OVER (PARTITION BY G) S FROM T ORDER BY ID"
both "COUNT(col) OVER"         "SELECT ID, COUNT(NM) OVER (PARTITION BY G) C FROM T ORDER BY ID"
both "two-column partition"    "SELECT ID, SUM(V) OVER (PARTITION BY G, H) S FROM T ORDER BY ID"
both "two windows"             "SELECT ID, SUM(V) OVER (PARTITION BY G) S, COUNT(*) OVER () C FROM T ORDER BY ID"
both "window + plain + expr"   "SELECT ID, V, V*2 D, AVG(V) OVER (PARTITION BY G) A FROM T ORDER BY ID"
both "WHERE then window"       "SELECT ID, SUM(V) OVER (PARTITION BY G) S FROM T WHERE ID>2 ORDER BY ID"
both "NULL partition key"      "SELECT ID, COUNT(*) OVER (PARTITION BY G) C FROM T ORDER BY ID"
both "ORDER BY window column"  "SELECT ID, SUM(V) OVER (PARTITION BY G) S FROM T ORDER BY S, ID"
both "no alias -> named SUM"   "SELECT SUM(V) OVER (PARTITION BY G) FROM T ORDER BY 1"
both "COUNT(DISTINCT) OVER"    "SELECT ID, COUNT(DISTINCT V) OVER (PARTITION BY G) C FROM T ORDER BY ID"
both "AVG numeric OVER ()"     "SELECT ID, AVG(N92) OVER () A FROM T ORDER BY ID"
# --- ranking functions (ROW_NUMBER / RANK / DENSE_RANK) ---
both "ROW_NUMBER total order"  "SELECT ID, ROW_NUMBER() OVER (ORDER BY V, ID) R FROM T ORDER BY ID"
both "RANK ties + gaps"        "SELECT ID, RANK() OVER (ORDER BY V) R FROM T ORDER BY V, ID"
both "DENSE_RANK ties no gap"  "SELECT ID, DENSE_RANK() OVER (ORDER BY V) R FROM T ORDER BY V, ID"
both "ROW_NUMBER PARTITION"    "SELECT ID, G, ROW_NUMBER() OVER (PARTITION BY G ORDER BY V, ID) R FROM T ORDER BY ID"
both "RANK PARTITION"          "SELECT ID, G, RANK() OVER (PARTITION BY G ORDER BY V) R FROM T ORDER BY G, V, ID"
both "DENSE_RANK PARTITION"    "SELECT ID, G, DENSE_RANK() OVER (PARTITION BY G ORDER BY V) R FROM T ORDER BY G, V, ID"
both "RANK DESC"               "SELECT ID, RANK() OVER (ORDER BY V DESC) R FROM T ORDER BY V DESC, ID"
both "ROW_NUMBER text order"   "SELECT ID, ROW_NUMBER() OVER (ORDER BY NM, ID) R FROM T ORDER BY ID"
both "ranking + agg window"    "SELECT ID, G, RANK() OVER (PARTITION BY G ORDER BY V) R, SUM(V) OVER (PARTITION BY G) S FROM T ORDER BY G, V, ID"
both "ranking no alias name"   "SELECT ROW_NUMBER() OVER (ORDER BY ID) FROM T ORDER BY 1"
# --- running (ordered) aggregates, default RANGE frame (peers share) ---
both "running SUM (peers)"     "SELECT ID, SUM(V) OVER (ORDER BY V) S FROM T ORDER BY V, ID"
both "running COUNT (peers)"   "SELECT ID, COUNT(*) OVER (ORDER BY V) C FROM T ORDER BY V, ID"
both "running AVG (peers)"     "SELECT ID, AVG(V) OVER (ORDER BY V) A FROM T ORDER BY V, ID"
both "running MAX (peers)"     "SELECT ID, MAX(V) OVER (ORDER BY V) M FROM T ORDER BY V, ID"
both "running SUM PARTITION"   "SELECT ID, G, SUM(V) OVER (PARTITION BY G ORDER BY V) S FROM T ORDER BY G, V, ID"
both "running SUM DESC"        "SELECT ID, SUM(V) OVER (ORDER BY V DESC) S FROM T ORDER BY V DESC, ID"
both "running numeric SUM"     "SELECT ID, G, SUM(N92) OVER (PARTITION BY G ORDER BY V) S FROM T ORDER BY G, V, ID"
both "running + whole + rank"  "SELECT ID, G, SUM(V) OVER (PARTITION BY G ORDER BY V) RS, SUM(V) OVER (PARTITION BY G) TS, RANK() OVER (PARTITION BY G ORDER BY V) RK FROM T ORDER BY G, V, ID"
# --- navigation functions (LAG / LEAD) ---
both "LAG(V)"                  "SELECT ID, LAG(V) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LAG(V,2)"                "SELECT ID, LAG(V,2) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LAG(V,1,-9) default"     "SELECT ID, LAG(V,1,-9) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LEAD(V)"                 "SELECT ID, LEAD(V) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LEAD(V,1,-9) default"    "SELECT ID, LEAD(V,1,-9) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LAG partition"           "SELECT ID, G, LAG(V) OVER (PARTITION BY G ORDER BY ID) L FROM T ORDER BY G, ID"
both "LAG text arg"            "SELECT ID, LAG(NM) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LAG expression arg"      "SELECT ID, LAG(V*2) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LAG + LEAD + ranking"    "SELECT ID, LAG(V) OVER (ORDER BY ID) LA, LEAD(V) OVER (ORDER BY ID) LE, ROW_NUMBER() OVER (ORDER BY ID) RN FROM T ORDER BY ID"
# --- value functions (FIRST_VALUE / LAST_VALUE / NTH_VALUE), default frame ---
both "FIRST_VALUE"             "SELECT ID, FIRST_VALUE(V) OVER (ORDER BY V, ID) F FROM T ORDER BY V, ID"
both "LAST_VALUE peers"        "SELECT ID, V, LAST_VALUE(V) OVER (ORDER BY V) L FROM T ORDER BY V, ID"
both "LAST_VALUE(ID) peers"    "SELECT ID, V, LAST_VALUE(ID) OVER (ORDER BY V) L FROM T ORDER BY V, ID"
both "NTH_VALUE(V,2)"          "SELECT ID, NTH_VALUE(V,2) OVER (ORDER BY V, ID) N FROM T ORDER BY V, ID"
both "FIRST_VALUE partition"   "SELECT ID, G, FIRST_VALUE(V) OVER (PARTITION BY G ORDER BY V, ID) F FROM T ORDER BY G, V, ID"
both "LAST_VALUE partition"    "SELECT ID, G, LAST_VALUE(V) OVER (PARTITION BY G ORDER BY V) L FROM T ORDER BY G, V, ID"
both "FIRST_VALUE text"        "SELECT ID, FIRST_VALUE(NM) OVER (ORDER BY V, ID) F FROM T ORDER BY V, ID"
both "value fns + LAG"         "SELECT ID, FIRST_VALUE(V) OVER (ORDER BY ID) F, LAST_VALUE(V) OVER (ORDER BY ID) L, NTH_VALUE(V,2) OVER (ORDER BY ID) N, LAG(V) OVER (ORDER BY ID) LG FROM T ORDER BY ID"
# --- explicit ROWS frames on aggregate windows (physical moving window) ---
both "ROWS 1 PREC..1 FOLL"     "SELECT ID, SUM(V) OVER (ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING) M FROM T ORDER BY V, ID"
both "ROWS 2 PREC..CURRENT"    "SELECT ID, SUM(V) OVER (ORDER BY V, ID ROWS BETWEEN 2 PRECEDING AND CURRENT ROW) M FROM T ORDER BY V, ID"
both "ROWS UNBOUNDED PREC"     "SELECT ID, SUM(V) OVER (ORDER BY V, ID ROWS UNBOUNDED PRECEDING) M FROM T ORDER BY V, ID"
both "ROWS COUNT window"       "SELECT ID, COUNT(*) OVER (ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING) C FROM T ORDER BY V, ID"
both "ROWS future (empty end)" "SELECT ID, SUM(V) OVER (ORDER BY V, ID ROWS BETWEEN 1 FOLLOWING AND 2 FOLLOWING) M FROM T ORDER BY V, ID"
both "ROWS shorthand 1 PREC"   "SELECT ID, G, SUM(V) OVER (PARTITION BY G ORDER BY V, ID ROWS 1 PRECEDING) M FROM T ORDER BY G, V, ID"
both "ROWS CR..UNB FOLLOWING"  "SELECT ID, MAX(V) OVER (ORDER BY V, ID ROWS BETWEEN CURRENT ROW AND UNBOUNDED FOLLOWING) M FROM T ORDER BY V, ID"
both "ROWS AVG numeric moving" "SELECT ID, G, AVG(N92) OVER (PARTITION BY G ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) M FROM T ORDER BY G, V, ID"
# --- value functions with an explicit ROWS frame ---
both "LAST_VALUE whole part"   "SELECT ID, LAST_VALUE(V) OVER (ORDER BY V, ID ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING) L FROM T ORDER BY V, ID"
both "FIRST_VALUE 1P..CR"      "SELECT ID, FIRST_VALUE(V) OVER (ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) F FROM T ORDER BY V, ID"
both "LAST_VALUE CR..1F"       "SELECT ID, LAST_VALUE(V) OVER (ORDER BY V, ID ROWS BETWEEN CURRENT ROW AND 1 FOLLOWING) L FROM T ORDER BY V, ID"
both "NTH_VALUE CR..UF"        "SELECT ID, NTH_VALUE(V,2) OVER (ORDER BY V, ID ROWS BETWEEN CURRENT ROW AND UNBOUNDED FOLLOWING) N FROM T ORDER BY V, ID"
both "LAST_VALUE partition fr" "SELECT ID, G, LAST_VALUE(V) OVER (PARTITION BY G ORDER BY V, ID ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING) L FROM T ORDER BY G, V, ID"
both "NTH_VALUE empty frame"   "SELECT ID, NTH_VALUE(V,3) OVER (ORDER BY V, ID ROWS BETWEEN CURRENT ROW AND 1 FOLLOWING) N FROM T ORDER BY V, ID"
# --- explicit RANGE frames (value window over an integer key) ---
both "RANGE 2 PREC..CURRENT"   "SELECT ID, SUM(V) OVER (ORDER BY V RANGE BETWEEN 2 PRECEDING AND CURRENT ROW) S FROM T ORDER BY V, ID"
both "RANGE 2 PREC..2 FOLL"    "SELECT ID, COUNT(*) OVER (ORDER BY V RANGE BETWEEN 2 PRECEDING AND 2 FOLLOWING) C FROM T ORDER BY V, ID"
both "RANGE CURRENT..3 FOLL"   "SELECT ID, SUM(V) OVER (ORDER BY V RANGE BETWEEN CURRENT ROW AND 3 FOLLOWING) S FROM T ORDER BY V, ID"
both "RANGE shorthand 1 PREC"  "SELECT ID, SUM(V) OVER (ORDER BY V RANGE 1 PRECEDING) S FROM T ORDER BY V, ID"
both "RANGE DESC 2 PREC..CR"   "SELECT ID, SUM(V) OVER (ORDER BY V DESC RANGE BETWEEN 2 PRECEDING AND CURRENT ROW) S FROM T ORDER BY V DESC, ID"
both "RANGE partition"         "SELECT ID, G, SUM(V) OVER (PARTITION BY G ORDER BY V RANGE BETWEEN 1 PRECEDING AND 1 FOLLOWING) S FROM T ORDER BY G, V, ID"
both "RANGE MAX 1P..1F"        "SELECT ID, MAX(V) OVER (ORDER BY V RANGE BETWEEN 1 PRECEDING AND 1 FOLLOWING) M FROM T ORDER BY V, ID"
# --- named WINDOW clause (rewritten to inline OVER (spec)) ---
both "named window"            "SELECT ID, SUM(V) OVER w S FROM T WINDOW w AS (PARTITION BY G) ORDER BY ID"
both "named two refs"          "SELECT ID, SUM(V) OVER w S, COUNT(*) OVER w C FROM T WINDOW w AS (PARTITION BY G ORDER BY V, ID) ORDER BY ID"
both "named two windows"       "SELECT ID, SUM(V) OVER w1 A, SUM(V) OVER w2 B FROM T WINDOW w1 AS (PARTITION BY G), w2 AS () ORDER BY ID"
both "named window ranking"    "SELECT ID, G, RANK() OVER w R FROM T WINDOW w AS (PARTITION BY G ORDER BY V) ORDER BY G, V, ID"
both "named + inline mix"      "SELECT ID, SUM(V) OVER w A, MAX(V) OVER (PARTITION BY G) B FROM T WINDOW w AS () ORDER BY ID"
both "named window ROWS frame" "SELECT ID, SUM(V) OVER w S FROM T WINDOW w AS (ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) ORDER BY V, ID"
# --- FILTER on a window aggregate (rewritten to a CASE argument) ---
both "FILTER OVER partition"   "SELECT ID, SUM(V) FILTER (WHERE V>5) OVER (PARTITION BY G) S FROM T ORDER BY ID"
both "FILTER COUNT* OVER"      "SELECT ID, COUNT(*) FILTER (WHERE V>5) OVER (PARTITION BY G) C FROM T ORDER BY ID"
both "FILTER OVER ()"          "SELECT ID, SUM(V) FILTER (WHERE V>5) OVER () S FROM T ORDER BY ID"
both "FILTER running"          "SELECT ID, SUM(V) FILTER (WHERE V>3) OVER (ORDER BY V, ID) S FROM T ORDER BY V, ID"
both "FILTER ROWS frame"       "SELECT ID, SUM(V) FILTER (WHERE V>3) OVER (ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND CURRENT ROW) S FROM T ORDER BY V, ID"
both "FILTER named window"     "SELECT ID, SUM(V) FILTER (WHERE V>5) OVER w S FROM T WINDOW w AS (PARTITION BY G) ORDER BY ID"


# --- EXPLICIT RANGE FRAMES AND THE NULL ORDERING KEY -------------------------
# The explicit-RANGE arm built each row's frame by FILTERING the partition
# on key VALUE, and got the NULL key wrong twice over: it dropped every
# NULL-key row from every other row's frame even when that side's bound
# was UNBOUNDED, and hard-wired a NULL-key row's own frame to its NULL
# peers without ever consulting the bounds. `RANGE BETWEEN UNBOUNDED
# PRECEDING AND UNBOUNDED FOLLOWING` - the whole partition by definition -
# answered 2,2,7,7,7,7,7,7,7 over a nine-row partition holding a two-row
# NULL peer group, where every row is 9. The SUMs went with the counts, so
# this was corrupted DATA and not merely a miscount.
#
# The engine's laws, measured: UNBOUNDED is ABSOLUTE (the partition edge,
# whatever the NULLness - there is no NULL/non-NULL barrier); a NULL key
# never satisfies a VALUE bound of a non-NULL row; an OFFSET bound on a
# NULL CURRENT key degenerates BY SIDE to that row's peer group, while an
# UNBOUNDED bound on the same row does not; peers are equality on the
# ORDER BY tuple with NULL not distinct from NULL, and CURRENT ROW under
# RANGE reaches through the LAST peer.
#
# The tell that localised it: `OVER (ORDER BY G)` - the implicit default
# frame, which is positional - AGREED, while the semantically identical
# `OVER (ORDER BY G RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW)`
# did not. Both are checked below so the two paths cannot drift apart.
for f in "UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING" \
         "UNBOUNDED PRECEDING AND CURRENT ROW" \
         "UNBOUNDED PRECEDING AND 2 FOLLOWING" \
         "2 PRECEDING AND UNBOUNDED FOLLOWING" \
         "CURRENT ROW AND UNBOUNDED FOLLOWING" \
         "1 PRECEDING AND 1 FOLLOWING" \
         "CURRENT ROW AND CURRENT ROW" \
         "1 FOLLOWING AND 3 FOLLOWING" \
         "3 PRECEDING AND 1 PRECEDING"; do
    both "COUNT RANGE $f" "SELECT ID, COUNT(*) OVER (ORDER BY G RANGE BETWEEN $f) C FROM T ORDER BY ID"
    both "SUM   RANGE $f" "SELECT ID, SUM(V) OVER (ORDER BY G RANGE BETWEEN $f) S FROM T ORDER BY ID"
done
both "RANGE over a DESC key" \
    "SELECT ID, COUNT(*) OVER (ORDER BY G DESC RANGE BETWEEN UNBOUNDED PRECEDING AND 2 FOLLOWING) C FROM T ORDER BY ID"
both "RANGE inside a PARTITION" \
    "SELECT ID, COUNT(*) OVER (PARTITION BY H ORDER BY G RANGE BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING) C FROM T ORDER BY ID"
# the two controls that must keep agreeing with each other
both "the implicit default frame"  "SELECT ID, COUNT(*) OVER (ORDER BY G) C FROM T ORDER BY ID"
both "the ROWS frame, untouched"   "SELECT ID, COUNT(*) OVER (ORDER BY G ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING) C FROM T ORDER BY ID"

# --- LAG/LEAD's DEFAULT IS CAST TO THE ARGUMENT'S TYPE ------------------------
# The default was handed to the evaluator RAW, so the announced descriptor
# was stamped onto whatever the literal happened to be and the client read
# the MANTISSA: LAG(<INTEGER>, 1, 2.5) answered 25 where the engine
# answers 3, LAG(<NUMERIC(9,2)>, 1, 7) answered 0.07 for 7.00, and
# LAG(<INTEGER>, 1, '12') answered 0 for 12. The describe was
# byte-identical throughout - only the number was wrong, which is why a
# describe comparison alone would have passed it.
#
# Ordinary CAST semantics, all measured: half away from zero into an
# integer target, rescale up into a scaled one, a parsable string parses,
# and the default NEVER widens the result.
both "default 2.5 into INTEGER"  "SELECT ID, LAG(V,1,2.5) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "default 2.4 rounds down"   "SELECT ID, LAG(V,1,2.4) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "default 3.5 rounds up"     "SELECT ID, LAG(V,1,3.5) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "default -2.5 away from zero" "SELECT ID, LAG(V,1,-2.5) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "default 0.125 truncates to 0" "SELECT ID, LAG(V,1,0.125) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "a parsable string default" "SELECT ID, LAG(V,1,'12') OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "an approximate default"    "SELECT ID, LAG(V,1,1.9e0) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "integer default into NUMERIC(9,2)" "SELECT ID, LAG(N92,1,7) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "scaled default into NUMERIC(9,2)"  "SELECT ID, LAG(N92,1,7.125) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "a text argument and default" "SELECT ID, LAG(NM,1,'zz') OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "the default must NOT widen"  "SELECT ID, LAG(V,1,CAST(9 AS BIGINT)) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "no default, the control"     "SELECT ID, LAG(V,1) OVER (ORDER BY ID) L FROM T ORDER BY ID"
both "LEAD takes the same rule"    "SELECT ID, LEAD(V,1,2.5) OVER (ORDER BY ID) L FROM T ORDER BY ID"

# --- a window is a VALUE, and composes like one -------------------------
# parse_window_item deliberately requires the OVER's parentheses to close
# at the very end of what it is given, which made a window legal ONLY as
# a whole select item: `ROW_NUMBER() OVER (ORDER BY ID)` worked and
# `... + 1` - an everyday idiom - refused. Each call is now lifted out of
# the expression, folded as its own column, and replaced by a reference
# to that column, so the expression is ordinary and knows nothing about
# windows. Note the enclosing-call shapes (COALESCE/CAST/ABS): the OVER
# sits at paren depth 1 there, and a depth-0 search silently declines to
# see it - which is exactly how the first cut of this failed.
both "window + 1"              "SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) + 1 R FROM T ORDER BY ID"
both "window * 2"              "SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) * 2 R FROM T ORDER BY ID"
both "a negated window"        "SELECT ID, -ROW_NUMBER() OVER (ORDER BY ID) R FROM T ORDER BY ID"
both "COALESCE over a window"  "SELECT ID, COALESCE(SUM(V) OVER (PARTITION BY G), 0) R FROM T ORDER BY ID"
both "CASE over a window"      "SELECT ID, CASE WHEN ROW_NUMBER() OVER (ORDER BY ID) > 2 THEN 1 ELSE 0 END R FROM T ORDER BY ID"
both "CAST of a window"        "SELECT ID, CAST(ROW_NUMBER() OVER (ORDER BY ID) AS VARCHAR(4)) R FROM T ORDER BY ID"
both "a function over a window" "SELECT ID, ABS(-ROW_NUMBER() OVER (ORDER BY ID)) R FROM T ORDER BY ID"
both "a window concatenated"   "SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) || 'x' R FROM T ORDER BY ID"
both "TWO windows in one expression" \
    "SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) - ROW_NUMBER() OVER (ORDER BY V) R FROM T ORDER BY ID"
both "a window beside a plain column" \
    "SELECT ID, V + 1 P, SUM(V) OVER () S FROM T ORDER BY ID"
both "control: the bare window still works" \
    "SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) R FROM T ORDER BY ID"

# --- the distribution rankings ------------------------------------------
# Both are defined over the PEER GROUP rather than the row, so every tie
# answers the same value - which is what separates them from ROW_NUMBER
# and is why the tie cases below are the ones that matter. Both describe
# as DOUBLE (480 len 8), not as the whole numbers the other rankings give.
both "PERCENT_RANK"            "SELECT ID, PERCENT_RANK() OVER (ORDER BY V) R FROM T ORDER BY ID"
both "CUME_DIST"               "SELECT ID, CUME_DIST() OVER (ORDER BY V) R FROM T ORDER BY ID"
both "PERCENT_RANK, partitioned" "SELECT ID, PERCENT_RANK() OVER (PARTITION BY G ORDER BY V) R FROM T ORDER BY ID"
both "CUME_DIST, partitioned"  "SELECT ID, CUME_DIST() OVER (PARTITION BY G ORDER BY V) R FROM T ORDER BY ID"
both "PERCENT_RANK over TIES"  "SELECT ID, PERCENT_RANK() OVER (ORDER BY G) R FROM T ORDER BY ID"
both "CUME_DIST over TIES"     "SELECT ID, CUME_DIST() OVER (ORDER BY G) R FROM T ORDER BY ID"
both "PERCENT_RANK, no ORDER BY" "SELECT ID, PERCENT_RANK() OVER () R FROM T ORDER BY ID"
both "CUME_DIST, no ORDER BY"  "SELECT ID, CUME_DIST() OVER () R FROM T ORDER BY ID"
both "a distribution ranking composed" \
    "SELECT ID, CUME_DIST() OVER (ORDER BY V) * 100 R FROM T ORDER BY ID"

# --- A WINDOW INSIDE A ROW SOURCE ---------------------------------------
# The window fold existed only for the TOP-LEVEL cursor. `branch_rows_res`
# - the row-source spine every nested shape draws from (a derived table, a
# CTE level, a union branch, a view, a subquery, INSERT ... SELECT, a FOR
# SELECT loop) - REFUSED a windowed `Plan::Project` outright, with a
# comment naming "a derived table or a CTE level" as a deliberately later
# slice. `EvalErr::Unsupported` renders as a bare `42000 / Dynamic SQL
# Error`, and the failure mode was invisible in the usual places: the
# statement PREPARED, BOTH levels PLANNED (the trace shows the outer
# projection and the inner `SUM(ID) OVER (ORDER BY DEPT_ID)` one after the
# other), and the fetch was ENTERED - the inner rows simply had no source.
# There was no "prepare refused" line to grep for, which is why reading
# the planner for it three times found nothing.
#
# The fix hands those callers the SAME fold the batch fetch uses
# ([fold_project_windows]: scan, fold each window over its partition, and
# only THEN sort - the order is load-bearing), so there is still exactly
# one implementation. The streaming twin (`branch_rows_each`) DELEGATES
# here rather than growing a second one: a fold must see the whole
# partition before it can answer any row, so a windowed projection is a
# blocking shape, which is what the collecting path is for.
both "control: derived, no window" "SELECT SUM(W) AS N FROM (SELECT V AS W FROM T WHERE ID<=3) Z"
both "derived, running SUM"        "SELECT W FROM (SELECT SUM(V) OVER (ORDER BY G, ID) AS W FROM T WHERE ID<=3) Z ORDER BY 1"
both "derived, PARTITION BY"       "SELECT W FROM (SELECT SUM(V) OVER (PARTITION BY G) AS W FROM T) Z ORDER BY 1"
both "derived, ROW_NUMBER"         "SELECT R FROM (SELECT ROW_NUMBER() OVER (ORDER BY ID) AS R FROM T) Z ORDER BY 1"
both "derived, LAG"                "SELECT L FROM (SELECT LAG(V) OVER (ORDER BY ID) AS L FROM T) Z ORDER BY 1"
both "derived, RANK ties"          "SELECT R FROM (SELECT RANK() OVER (ORDER BY V) AS R FROM T) Z ORDER BY 1"
both "derived, two windows"        "SELECT A, B FROM (SELECT SUM(V) OVER (PARTITION BY G) AS A, COUNT(*) OVER () AS B FROM T) Z ORDER BY A, B"
both "derived, window + plain col" "SELECT ID, W FROM (SELECT ID, SUM(V) OVER (PARTITION BY G) AS W FROM T) Z ORDER BY ID"
both "derived, ROWS frame"         "SELECT M FROM (SELECT SUM(V) OVER (ORDER BY V, ID ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING) AS M FROM T) Z ORDER BY 1"
both "derived + outer WHERE"       "SELECT W FROM (SELECT ID, SUM(V) OVER (PARTITION BY G) AS W FROM T) Z WHERE W>5 ORDER BY 1"
both "derived + outer ORDER BY"    "SELECT ID, W FROM (SELECT ID, ROW_NUMBER() OVER (ORDER BY V, ID) AS W FROM T) Z ORDER BY W DESC"
both "derived + outer DISTINCT"    "SELECT DISTINCT W FROM (SELECT SUM(V) OVER (PARTITION BY G) AS W FROM T) Z ORDER BY 1"
both "derived + outer FIRST 3"     "SELECT FIRST 3 W FROM (SELECT ROW_NUMBER() OVER (ORDER BY ID) AS W FROM T) Z ORDER BY 1"
both "derived + outer aggregate"   "SELECT SUM(W) AS N FROM (SELECT SUM(V) OVER (PARTITION BY G) AS W FROM T) Z"
both "derived + outer GROUP BY"    "SELECT W, COUNT(*) C FROM (SELECT SUM(V) OVER (PARTITION BY G) AS W FROM T) Z GROUP BY W ORDER BY W"
both "derived over derived"        "SELECT W FROM (SELECT W FROM (SELECT ROW_NUMBER() OVER (ORDER BY ID) AS W FROM T) Y) Z ORDER BY 1"
both "a CTE level"                 "WITH C AS (SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) AS R FROM T) SELECT ID, R FROM C ORDER BY ID"
both "a CTE joined to itself"      "WITH C AS (SELECT ID, SUM(V) OVER (PARTITION BY G) AS W FROM T) SELECT X.ID, Y.W FROM C X JOIN C Y ON Y.ID=X.ID ORDER BY X.ID"
both "a union BRANCH"              "SELECT ROW_NUMBER() OVER (ORDER BY ID) R FROM T UNION ALL SELECT 99 FROM RDB\$DATABASE ORDER BY 1"
both "both union branches"         "SELECT ROW_NUMBER() OVER (ORDER BY ID) R FROM T UNION ALL SELECT COUNT(*) OVER () FROM T ORDER BY 1"
both "a VIEW carrying a window"    "SELECT R FROM VW ORDER BY 1"
both "a VIEW, filtered"            "SELECT ID, R FROM VW WHERE R>6 ORDER BY ID"
both "a scalar subquery"           "SELECT (SELECT MAX(W) FROM (SELECT SUM(V) OVER (PARTITION BY G) AS W FROM T) Z) AS N FROM RDB\$DATABASE"
both "an IN subquery"              "SELECT ID FROM T WHERE ID IN (SELECT R FROM (SELECT ROW_NUMBER() OVER (ORDER BY ID) AS R FROM T) Z) ORDER BY ID"
both "an EXISTS subquery"          "SELECT ID FROM T WHERE EXISTS (SELECT 1 FROM (SELECT ROW_NUMBER() OVER (ORDER BY ID) AS R FROM T) Z WHERE Z.R=T.ID) ORDER BY ID"
both "a JOIN's derived SIDE"       "SELECT A.ID, Z.W FROM T A JOIN (SELECT ID, SUM(V) OVER (PARTITION BY G) AS W FROM T) Z ON Z.ID=A.ID ORDER BY A.ID"
both "a LEFT JOIN's derived side"  "SELECT A.ID, Z.W FROM T A LEFT JOIN (SELECT ID, SUM(V) OVER (PARTITION BY G) AS W FROM T WHERE ID<5) Z ON Z.ID=A.ID ORDER BY A.ID"
# the streaming spine (`branch_rows_each`) delegates to the fold above
both "a FOR SELECT loop"           "EXECUTE BLOCK RETURNS (R INTEGER) AS BEGIN FOR SELECT ROW_NUMBER() OVER (ORDER BY ID) FROM T INTO :R DO SUSPEND; END"
# A THIRD path, and NOT the row-source spine: a `FOR SELECT` whose source
# is a derived table CARRYING a window never reaches the spine at all. The
# PSQL body is split TEXTUALLY first, and the trace says `split_query
# failed` followed by `prepare refused` - it dies at PREPARE. Three
# controls separate it from the window work: `FOR SELECT` over a derived
# table with NO window works (above), `FOR SELECT` with a window DIRECTLY
# works (above), and a plain `SELECT` of this very derived table works
# (above) - only the COMBINATION defeats the splitter. Recorded rather
# than fixed here: it is a parser slice and a refusal, so it ranks below
# any wrong answer, and folding a parser rewrite into this change would
# put every measurement above back in question.
both "FOR SELECT+derived+window (split_query) (agrees since the PSQL grammar round of 2026-09-27)" "EXECUTE BLOCK RETURNS (R INTEGER) AS BEGIN FOR SELECT W FROM (SELECT SUM(V) OVER (PARTITION BY G) AS W FROM T) Z INTO :R DO SUSPEND; END"
# INSERT ... SELECT draws from the same spine: the write is compared, and
# then the TABLE is read back, which is where a refused source shows up as
# an empty table rather than as an error
both "INSERT..SELECT a window"     "INSERT INTO T2 SELECT ROW_NUMBER() OVER (ORDER BY ID) FROM T"
both "T2 after INSERT..SELECT"     "SELECT K FROM T2 ORDER BY 1"

# --- STILL REFUSED: a window whose SOURCE is not one relation -----------
# The fold hangs off `Plan::Project`, so a window over a JOIN, over a
# derived table wrapping a join, or over a RECURSIVE CTE's rows has no
# node to hang from - `Plan::Join` has no `windows` field. The engine
# answers all four; fire-crab refuses, which is law-safe and ranks below
# any wrong answer. Recorded here so the day one starts agreeing, the
# gate says so instead of quietly passing.
both       "window OVER a join"        "SELECT A.ID, SUM(A.V) OVER (PARTITION BY A.G) S FROM T A JOIN T B ON B.ID=A.ID ORDER BY A.ID"
both       "window over a joined derived" "SELECT W FROM (SELECT SUM(A.V) OVER (PARTITION BY A.G) AS W FROM T A JOIN T B ON B.ID=A.ID) Z ORDER BY 1"
# (a derived table over the walk plans since 2026-12-17)
both       "window inside a RECURSIVE CTE" "WITH RECURSIVE R AS (SELECT 1 AS L FROM RDB\$DATABASE UNION ALL SELECT L+1 FROM R WHERE L<3) SELECT L FROM (SELECT L, ROW_NUMBER() OVER (ORDER BY L) N FROM R) Z ORDER BY L"
both       "window mixed with GROUP BY"   "SELECT G, SUM(V) S, COUNT(*) OVER () C FROM T GROUP BY G ORDER BY G"
# both servers REFUSE a `?` in a window - only the message differs (the
# engine adds "SQL error code = -804"), so this records a message gap and
# not a capability one
known_diff "a ? inside a window (msg)"    "SELECT ID, SUM(V+?) OVER () S FROM T ORDER BY ID"
# and the shapes that worked BEFORE this change, kept as controls so the
# fix cannot be credited with them: a window OVER a plain CTE, over a
# derived UNION, and inside a selectable procedure all already agreed
both "control: window over a CTE"  "WITH C AS (SELECT ID, V FROM T) SELECT ID, SUM(V) OVER () S FROM C ORDER BY ID"
both "control: window over union"  "SELECT ID, ROW_NUMBER() OVER (ORDER BY ID) R FROM (SELECT ID FROM T UNION ALL SELECT 99 FROM RDB\$DATABASE) Z ORDER BY ID"
both "control: recursive CTE, outside" "WITH RECURSIVE R AS (SELECT 1 AS L FROM RDB\$DATABASE UNION ALL SELECT L+1 FROM R WHERE L<3) SELECT L, ROW_NUMBER() OVER (ORDER BY L) N FROM R ORDER BY L"

echo "ran $ran checks"
exit $fail
