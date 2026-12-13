#!/bin/bash
# serve-real-hybrid.sh [port] - RUST REPLACING PARTS OF THE C++ ENGINE: the
# real Firebird engine, relinked with fire-crab functions in place of its
# own (crates/hybrid, qa/hybrid-engine.sh), runs a workload - and the same
# engine with FC_HYBRID=off (the C++ throughout) is the control.
#
# What must hold: the two runs print the SAME bytes; the replaced
# functions were really called (their counter is in FC_HYBRID_LOG) and
# never fell back to the C++; the database the hybrid wrote validates
# clean (gfix -v -full, itself run on the hybrid); and the control reads
# the hybrid's database to the same answers.
#
# No fcwire and no server here (the port argument is the sweep's, unused).
# SKIPs when the hybrid root is not built (qa/hybrid-engine.sh).
set -u
HERE="$(cd "$(dirname "$0")/.." && pwd)"
ROOT="${FC_HYBRID_ROOT:-$HERE/target/hybrid-root}"
TAG="${1:-0}"
[ -f "$ROOT/plugins/libEngine14.so" ] && [ -x "$ROOT/bin/isql" ] || { echo "SKIP the hybrid engine is not built (qa/hybrid-engine.sh)"; exit 0; }
D="/tmp/fbhandson"; mkdir -p "$D"
W="$(mktemp -d "/tmp/fc-hybrid-$TAG-XXXXXX")"
trap 'rm -rf "$W" "$D/hybrid-$TAG-on.fdb" "$D/hybrid-$TAG-off.fdb"' EXIT
export FIREBIRD="$ROOT"
fail=0; ran=0
ok() { ran=$((ran + 1)); echo "OK   $1"; }
bad() { ran=$((ran + 1)); echo "FAIL $1"; fail=1; }

script() { # <database>
    printf "CREATE DATABASE '%s' DEFAULT CHARACTER SET UTF8;
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, S VARCHAR(200), N NUMERIC(12,2), B BLOB SUB_TYPE TEXT, P CHAR(400));
CREATE INDEX T_S ON T (S);
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INTEGER = 1; BEGIN WHILE (I <= 5000) DO BEGIN
  INSERT INTO T VALUES (:I, RPAD('row ' || :I, MOD(:I, 150) + 5, 'x'), :I * 1.25,
    IIF(MOD(:I, 50) = 0, RPAD('blob', 3000, 'b'), NULL), IIF(MOD(:I, 9) = 0, NULL, 'p' || :I));
  I = I + 1; END END^
SET TERM ;^
COMMIT;
UPDATE T SET S = S || '!' WHERE MOD(ID, 3) = 0;
UPDATE T SET P = NULL WHERE MOD(ID, 4) = 0;
DELETE FROM T WHERE MOD(ID, 7) = 0;
COMMIT;
SET TRANSACTION SNAPSHOT;
SELECT COUNT(*) FROM T WHERE ID < 0;
SET TERM ^;
EXECUTE BLOCK AS BEGIN
  IN AUTONOMOUS TRANSACTION DO UPDATE T SET N = N + 1000, S = 'later ' || ID WHERE MOD(ID, 11) = 0;
  IN AUTONOMOUS TRANSACTION DO UPDATE T SET P = 'changed twice' WHERE MOD(ID, 22) = 0;
END^
SET TERM ;^
SELECT 'the snapshot still reads the versions before', COUNT(*), SUM(N), SUM(CHAR_LENGTH(S)), COUNT(P) FROM T;
COMMIT;
SELECT 'and after it', COUNT(*), SUM(N), SUM(CHAR_LENGTH(S)), COUNT(P) FROM T;
%s" "$1" "$QUERIES"
}
QUERIES="SELECT COUNT(*), SUM(N), SUM(CHAR_LENGTH(S)), SUM(CHAR_LENGTH(B)), MIN(S), MAX(S), COUNT(P) FROM T;
SELECT HASH(LIST(ID || S || COALESCE(TRIM(P), '-'), ',')) FROM (SELECT FIRST 800 ID, S, P FROM T ORDER BY ID DESC);
SELECT COUNT(*) FROM T WHERE S STARTING WITH 'row 4';
SELECT COUNT(*), COUNT(DISTINCT RDB\$FIELD_NAME) FROM RDB\$RELATION_FIELDS;
SELECT FIRST 5 ID, CHAR_LENGTH(S), N, CHAR_LENGTH(B) FROM T WHERE B IS NOT NULL ORDER BY ID;
"

echo "--- 1. the workload on the hybrid, and on the same engine with the C++ throughout"
for mode in on off; do
    script "$D/hybrid-$TAG-$mode.fdb" | FC_HYBRID=$mode FC_HYBRID_LOG="$W/count.$mode" timeout -s KILL 300 "$ROOT/bin/isql" -q -user SYSDBA > "$W/out.$mode" 2>&1
done
if grep -q "Statement failed\|SQLSTATE" "$W/out.on"; then bad "1 the hybrid ran the workload"; sed 's/^/     /' "$W/out.on" | head -8
else ok "1 the hybrid ran the workload [$(grep -c . "$W/out.on") lines]"; fi
if [ -s "$W/out.on" ] && cmp -s "$W/out.on" "$W/out.off"; then ok "1 Rust and C++ print the same bytes"
else bad "1 Rust and C++ print the same bytes"; diff "$W/out.on" "$W/out.off" | head -10 | sed 's/^/     /'; fi

echo "--- 2. the replaced functions really ran"
calls=$(sed -n 's/^Compressor::unpack calls=\([0-9]*\).*/\1/p' "$W/count.on" 2>/dev/null); fell=$(sed -n 's/^Compressor::unpack .*fell_back=\([0-9]*\).*/\1/p' "$W/count.on" 2>/dev/null)
if [ "${calls:-0}" -ge 10000 ]; then ok "2 Compressor::unpack ran in Rust [at least 10000 calls]"; else bad "2 Compressor::unpack ran in Rust [calls=${calls:-none}]"; fi
if [ "${fell:-x}" = "0" ]; then ok "2 ...and never handed a record back to the C++"; else bad "2 ...and never handed a record back to the C++ [fell_back=${fell:-none}]"; fi
for fn in "Difference::make 300" "Difference::apply 300" "IndexNode::writeNode 5000" "IndexNode::getNodeSize 5000" "IndexNode::computePrefix 5000" \
    "IndexJumpNode::readJumpNode 1000" "IndexJumpNode::writeJumpNode 1000" "IndexJumpNode::getJumpNodeSize 1000"; do
    set -- $fn
    c=$(sed -n "s/^$1 calls=\([0-9]*\) fell_back=0\$/\1/p" "$W/count.on" 2>/dev/null)
    if [ "${c:-0}" -ge "$2" ]; then ok "2 $1 ran in Rust, no fallback [at least $2 calls]"; else bad "2 $1 ran in Rust, no fallback [$(grep "^$1 " "$W/count.on" 2>/dev/null)]"; fi
done
# Compressor::pack: Rust decides the runs itself and compares them with the
# object's; a call "fell back" when they differ - a compressor the engine
# truncated to cut a record into fragments, which this workload makes few of
pc=$(sed -n 's/^Compressor::pack calls=\([0-9]*\) .*/\1/p' "$W/count.on" 2>/dev/null); pf=$(sed -n 's/^Compressor::pack .*fell_back=\([0-9]*\)$/\1/p' "$W/count.on" 2>/dev/null)
if [ "${pc:-0}" -ge 5000 ] && [ "${pf:-$pc}" -le $(( ${pc:-0} / 50 )) ]; then ok "2 Compressor::pack wrote the records from Rust, its own run list agreeing [at least 5000 calls, at most 1 in 50 on another list]"
else bad "2 Compressor::pack wrote the records from Rust, its own run list agreeing [$(grep "^Compressor::pack " "$W/count.on" 2>/dev/null)]"; fi
if [ ! -e "$W/count.off" ]; then ok "2 with FC_HYBRID=off no call is counted"; else bad "2 with FC_HYBRID=off no call is counted [$(cat "$W/count.off")]"; fi

echo "--- 3. the database the hybrid wrote"
v=$(FC_HYBRID_LOG="$W/count.v" "$ROOT/bin/gfix" -v -full -user SYSDBA "$D/hybrid-$TAG-on.fdb" 2>&1)
u=$(sed -n 's/^Compressor::getUnpackedLength calls=\([0-9]*\) fell_back=0$/\1/p' "$W/count.v" 2>/dev/null)
if [ "${u:-0}" -ge 3000 ]; then ok "3 ...asking Rust for every record's length [Compressor::getUnpackedLength, at least 3000 calls]"; else bad "3 ...asking Rust for every record's length [$(grep "^Compressor::getUnpackedLength " "$W/count.v" 2>/dev/null)]"; fi
if [ -z "$v" ]; then ok "3 gfix -v -full, run on the hybrid, finds nothing"; else bad "3 gfix -v -full, run on the hybrid, finds nothing"; echo "$v" | head -5 | sed 's/^/     /'; fi
printf '%s' "$QUERIES" | FC_HYBRID=off "$ROOT/bin/isql" -q -user SYSDBA "$D/hybrid-$TAG-on.fdb" > "$W/cross.cpp" 2>&1
printf '%s' "$QUERIES" | FC_HYBRID=on "$ROOT/bin/isql" -q -user SYSDBA "$D/hybrid-$TAG-off.fdb" > "$W/cross.rust" 2>&1
if [ -s "$W/cross.cpp" ] && cmp -s "$W/cross.cpp" "$W/cross.rust"; then ok "3 each reads the database the other wrote, to the same answers"
else bad "3 each reads the database the other wrote, to the same answers"; diff "$W/cross.cpp" "$W/cross.rust" | head -8 | sed 's/^/     /'; fi
b=$(FC_HYBRID=on "$ROOT/bin/gbak" -b -user SYSDBA "$D/hybrid-$TAG-on.fdb" "$W/h.fbk" 2>&1; FC_HYBRID=off "$ROOT/bin/gbak" -c -user SYSDBA "$W/h.fbk" "$W/h.fdb" 2>&1)
r=$(printf '%s' "$QUERIES" | FC_HYBRID=off "$ROOT/bin/isql" -q -user SYSDBA "$W/h.fdb" 2>&1)
if [ -z "$b" ] && [ "$r" = "$(cat "$W/cross.cpp")" ]; then ok "3 a backup taken on the hybrid restores on the C++ to the same answers"
else bad "3 a backup taken on the hybrid restores on the C++ to the same answers"; echo "$b" | head -4 | sed 's/^/     /'; fi

echo "ran $ran checks"
if [ "$ran" -lt 18 ]; then echo "FAIL only $ran checks ran; 18 were measured"; fail=1; fi
exit $fail
