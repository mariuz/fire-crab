#!/bin/bash
# BLOBS PAST A HOLE. A blob id names its data page by SEQUENCE (dpm.epp
# DPM_get: pointer page sequence / dp_per_pp, slot sequence % dp_per_pp).
# A page released from the middle of a table leaves its slot empty and the
# pages after it keep their numbers. The reader took the sequence'th page
# that is THERE, so after a purge of old rows 199 of 299 blobs were
# "invalid BLOB ID" (found 2026-12-19; every version before v0.4.4).
#
#   - the pages freed by the engine's sweep, and by fire-crab's own
#   - the hole filled again through fire-crab
#   each read by both servers, row by row
#
#   qa/serve-real-blobhole.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"; GFIX="${GFIX:-gfix}"
PORT="${1:-4864}"; REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
E="$D/fc-blobhole-e.fdb"; F="$D/fc-blobhole-f.fdb"; T="$D/fc-blobhole-$PORT"
LOG="/tmp/fc-serve-blobhole-$PORT.log"
mkdir -p "$D"; fail=0; ran=0
rm -f "$E" "$F"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >"$LOG" 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$E" "$F" "$T".*' EXIT
i=0; until (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; do i=$((i + 1)); [ $i -lt 50 ] || { echo "FAIL fcwire is not listening on $PORT"; exit 1; }; sleep 0.1; done
check() { ran=$((ran + 1)); if [ "$2" = "$3" ]; then echo "OK   $1"; else
    echo "DIFF $1"; echo "     got:  [$2]"; echo "     want: [$3]"; fail=1; fi; }
on() { timeout -s KILL 90 "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$1:$2" 2>&1; }

"$ISQL" -q -b -user "$U" -pas "$P" >/dev/null 2>&1 <<EOF || { echo "FAIL scratch database"; exit 1; }
CREATE DATABASE '127.0.0.1/$REAL:$E' PAGE_SIZE 8192;
CREATE TABLE BL (ID INTEGER, B BLOB SUB_TYPE TEXT);
COMMIT;
SET TERM ^;
EXECUTE BLOCK AS DECLARE I INT = 0; BEGIN WHILE (I < 600) DO BEGIN INSERT INTO BL VALUES (:I, LPAD('row ' || :I, 900, 'x')); I = I + 1; END END^
SET TERM ;^
COMMIT;
EOF
"$GFIX" -user "$U" -pas "$P" -shut full -force 0 "127.0.0.1/$REAL:$E" >/dev/null 2>&1
cp "$E" "$F"; chmod 666 "$F"
"$GFIX" -user "$U" -pas "$P" -online "127.0.0.1/$REAL:$E" >/dev/null 2>&1
"$GFIX" -user "$U" -pas "$P" -online "127.0.0.1/$PORT:$F" >/dev/null 2>&1

# a row, its blob and whether the blob is the row's own
rows() { # <port> <file>: "<rows> rows, <n> with their own blob"
    echo "SET LIST ON; SELECT ID, B FROM BL ORDER BY ID;" | on "$1" "$2" |
        awk '/^ID /{id=$2; n++} /row [0-9]+ *$/{ if ($NF == id) ok++ } /Statement failed/{bad++}
             END {printf "%d rows, %d with their own blob, %d errors", n, ok, bad}'
}
free_middle() { # <port> <file>
    echo "DELETE FROM BL WHERE ID BETWEEN 100 AND 400; COMMIT;" | on "$1" "$2"
    timeout -s KILL 90 "$GFIX" -user "$U" -pas "$P" -sweep "127.0.0.1/$1:$2" 2>&1
}
# the empty slots among the used ones of BL's pointer page: without one the
# cells below would pass on the broken reader too
holes() { python3 - "$1" <<'PY'
import struct, sys
b = open(sys.argv[1], 'rb').read(); ps = struct.unpack_from('<H', b, 16)[0]
n = 0
for o in range(0, len(b), ps):
    if b[o] == 4 and struct.unpack_from('<H', b, o + 26)[0] == 128:
        c = struct.unpack_from('<H', b, o + 24)[0]
        s = struct.unpack_from('<%dI' % c, b, o + 32)
        n += sum(1 for i, p in enumerate(s) if p == 0 and any(s[i:]))
print('holes' if n else 'no hole')
PY
}
WANT="299 rows, 299 with their own blob, 0 errors"

check "the engine frees the middle" "$(free_middle "$REAL" "$E")" ""
"$GFIX" -user "$U" -pas "$P" -shut full -force 0 "127.0.0.1/$REAL:$E" >/dev/null 2>&1
cp "$E" "$T.h"; chmod 666 "$T.h"
"$GFIX" -user "$U" -pas "$P" -online "127.0.0.1/$REAL:$E" >/dev/null 2>&1
"$GFIX" -user "$U" -pas "$P" -online "127.0.0.1/$PORT:$T.h" >/dev/null 2>&1
check "... which leaves a hole" "$(holes "$T.h")" "holes"
check "... the engine reads the rest" "$(rows "$REAL" "$E")" "$WANT"
check "... and so does fire-crab" "$(rows "$PORT" "$T.h")" "$WANT"

check "fire-crab frees the middle" "$(free_middle "$PORT" "$F")" ""
check "... and reads the rest" "$(rows "$PORT" "$F")" "$WANT"

FILL="SET TERM ^; EXECUTE BLOCK AS DECLARE I INT = 1000; BEGIN WHILE (I < 1200) DO BEGIN INSERT INTO BL VALUES (:I, LPAD('row ' || :I, 900, 'x')); I = I + 1; END END^ COMMIT^"
WANT="499 rows, 499 with their own blob, 0 errors"
echo "$FILL" | on "$PORT" "$T.h" >"$T.o"; check "the hole is filled through fire-crab" "$(cat "$T.o")" ""
check "... which reads old and new" "$(rows "$PORT" "$T.h")" "$WANT"
echo "$FILL" | on "$PORT" "$F" >"$T.o"; check "its own hole too" "$(cat "$T.o")" ""
check "... and reads old and new" "$(rows "$PORT" "$F")" "$WANT"

# the engine over what fire-crab wrote
kill $srv 2>/dev/null; wait $srv 2>/dev/null
check "the engine reads the engine-freed file" "$(rows "$REAL" "$T.h")" "$WANT"
check "the engine reads the fire-crab-freed file" "$(rows "$REAL" "$F")" "$WANT"
check "gfix finds nothing in it" "$("$GFIX" -user "$U" -pas "$P" -v -full "127.0.0.1/$REAL:$F" 2>&1)" ""
echo "ran $ran checks"
[ $ran = 13 ] || { echo "FAIL expected 13 checks"; fail=1; }
exit $fail
