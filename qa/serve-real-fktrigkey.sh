#!/bin/bash
# A `BEFORE UPDATE` TRIGGER THAT MOVES A KEY IS AN UPDATE OF THAT KEY.
#
# The UPDATE planner narrows a table's foreign-key partnerships to the
# ones whose key columns the statement's SET LIST names - "an update
# leaving a key untouched can violate nothing". A BEFORE trigger writing
# `NEW.<key>` is no part of the SET list, so under one the narrowing
# dropped the very partnership the row was about to break:
#
#   CREATE TRIGGER TP_BU FOR TP BEFORE UPDATE AS BEGIN NEW.ID = 55; END
#   UPDATE TP SET Z = 9 WHERE ID = 1;      -- a child holds 1
#
# was performed here - the parent became 55, the child kept 1, an ORPHAN,
# no check and no ON UPDATE action - where the engine refuses 23000 (or
# cascades). Recorded 2026-09 in the ledger with "nothing in any gate
# holds it"; re-measured live 2026-12-12; this gate holds it. Both
# directions: the parent's key moved by its trigger, and the CHILD's
# foreign key moved by its own.
#
#   qa/serve-real-fktrigkey.sh [port]
set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4692}"
REAL="${FC_REAL_PORT:-3050}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D="/tmp/fbhandson"
ENG="$D/fktrigkey-eng-$PORT.fdb"; FC="$D/fktrigkey-fc-$PORT.fdb"
mkdir -p "$D"; rm -f "$ENG" "$FC"
printf "CREATE DATABASE '127.0.0.1/%s:%s' USER '%s' PASSWORD '%s';
CREATE TABLE TP (ID INTEGER NOT NULL PRIMARY KEY, Z INTEGER);
CREATE TABLE TC (ID INTEGER NOT NULL PRIMARY KEY, PID INTEGER, CONSTRAINT FTC FOREIGN KEY (PID) REFERENCES TP (ID));
INSERT INTO TP VALUES (1, 0);INSERT INTO TP VALUES (2, 0);INSERT INTO TC VALUES (10, 1);
CREATE TABLE UP (ID INTEGER NOT NULL PRIMARY KEY, Z INTEGER);
CREATE TABLE UC (ID INTEGER NOT NULL PRIMARY KEY, PID INTEGER, CONSTRAINT FUC FOREIGN KEY (PID) REFERENCES UP (ID) ON UPDATE CASCADE);
INSERT INTO UP VALUES (1, 0);INSERT INTO UP VALUES (2, 0);INSERT INTO UC VALUES (10, 1);INSERT INTO UC VALUES (11, 2);
CREATE TABLE SP (ID INTEGER NOT NULL PRIMARY KEY, Z INTEGER);
CREATE TABLE SC (ID INTEGER NOT NULL PRIMARY KEY, PID INTEGER, CONSTRAINT FSC FOREIGN KEY (PID) REFERENCES SP (ID) ON UPDATE SET NULL);
INSERT INTO SP VALUES (1, 0);INSERT INTO SC VALUES (10, 1);
CREATE TABLE NP (ID INTEGER NOT NULL PRIMARY KEY, Z INTEGER);
CREATE TABLE NC (ID INTEGER NOT NULL PRIMARY KEY, PID INTEGER, CONSTRAINT FNC FOREIGN KEY (PID) REFERENCES NP (ID));
INSERT INTO NP VALUES (1, 0);INSERT INTO NP VALUES (2, 0);INSERT INTO NC VALUES (10, 1);
CREATE TABLE KP (ID INTEGER NOT NULL PRIMARY KEY);
CREATE TABLE KC (ID INTEGER NOT NULL PRIMARY KEY, PID INTEGER, Z INTEGER, CONSTRAINT FKC FOREIGN KEY (PID) REFERENCES KP (ID));
INSERT INTO KP VALUES (1);INSERT INTO KP VALUES (2);INSERT INTO KC VALUES (10, 1, 0);INSERT INTO KC VALUES (11, 1, 0);
CREATE TABLE AP (ID INTEGER NOT NULL PRIMARY KEY, Z INTEGER);
CREATE TABLE AC (ID INTEGER NOT NULL PRIMARY KEY, PID INTEGER, CONSTRAINT FAC FOREIGN KEY (PID) REFERENCES AP (ID));
INSERT INTO AP VALUES (1, 0);INSERT INTO AC VALUES (10, 1);
CREATE TABLE LOGT (N INTEGER);
COMMIT;
SET TERM ^;
CREATE TRIGGER TP_BU FOR TP BEFORE UPDATE AS BEGIN NEW.ID = 55; END^
CREATE TRIGGER UP_BU FOR UP BEFORE UPDATE AS BEGIN NEW.ID = NEW.ID + 100; END^
CREATE TRIGGER SP_BU FOR SP BEFORE UPDATE AS BEGIN NEW.ID = NEW.ID + 100; END^
CREATE TRIGGER NP_BU FOR NP BEFORE UPDATE AS BEGIN IF (NEW.Z = 7) THEN NEW.ID = NEW.ID + 100; END^
CREATE TRIGGER KC_BU FOR KC BEFORE UPDATE AS BEGIN IF (NEW.Z = 7) THEN NEW.PID = 99; IF (NEW.Z = 8) THEN NEW.PID = 2; IF (NEW.Z = 9) THEN NEW.PID = NULL; END^
CREATE TRIGGER AP_AU FOR AP AFTER UPDATE AS BEGIN INSERT INTO LOGT VALUES (NEW.Z); END^
SET TERM ;^
COMMIT;\n" "$REAL" "$ENG" "$U" "$P" | "$ISQL" -q -b > "/tmp/fktrigkey-build-$PORT.log" 2>&1
[ -s "$ENG" ] || { echo "FAIL fixture not created"; sed 's/^/   /' "/tmp/fktrigkey-build-$PORT.log"; exit 1; }
cp "$ENG" "$FC"; chmod 666 "$FC"
"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" > "/tmp/fc-serve-fktrigkey-$PORT.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$ENG" "$FC" "/tmp/fktrigkey-build-$PORT.log"' EXIT
i=0; while [ $i -lt 20 ]; do
    kill -0 $srv 2>/dev/null || break
    ( exec 3<>"/dev/tcp/127.0.0.1/$PORT" ) 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $PORT already in use?"; exit 1; }

fail=0; ran=0
run() { printf 'SELECT '"'"'SENTINEL'"'"' AS S FROM RDB$DATABASE;\n%s\n' "$2" \
    | timeout -s KILL 30 "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | tr -d '\r' \
    | grep -a -v '^$' | sed -E 's/  */ /g; s/ *$//' | tr '\n' '|'; }
both() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-70)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# the same, and the engine's side must carry this text: a cell whose
# point is THE RAISE does not pass because both sides answered
raises() { # <label> <sql> [<what the engine's output must contain>]
    ran=$((ran + 1))
    local e c want="${3:-SQLSTATE = 22012}"
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "${e#*"$want"}" = "$e" ]; then echo "FAIL $1 - THE ENGINE DOES NOT RAISE [$want]: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [raises]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# ...and its mirror: the engine must ANSWER (no SQLSTATE at all)
answers() { # <label> <sql>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); c=$(run "127.0.0.1/$PORT:$FC" "$2")
    if [ "${e#*SENTINEL}" = "$e" ]; then echo "FAIL $1 [the cell never ran: $e]"; fail=1
    elif [ "${e#*SQLSTATE}" != "$e" ]; then echo "FAIL $1 - THE ENGINE RAISES: [$e]"; fail=1
    elif [ "$c" = "$e" ]; then echo "OK   $1 [$(printf '%s' "${e#*SENTINEL|}" | cut -c1-60)]"
    else echo "DIFF $1"; echo "     eng: [$e]"; echo "     fc:  [$c]"; fail=1; fi
}
# a RECORDED boundary: both sides pinned; a cell that starts to agree FAILS
rec() { # <label> <sql> <engine> <this server>
    ran=$((ran + 1))
    local e c
    e=$(run "127.0.0.1/$REAL:$ENG" "$2"); e=${e#*SENTINEL|}; c=$(run "127.0.0.1/$PORT:$FC" "$2"); c=${c#*SENTINEL|}
    if [ "$e" != "$3" ]; then echo "FAIL $1 - THE ENGINE ANSWERS [$e], not the pinned [$3]"; fail=1
    elif [ "$c" = "$e" ]; then echo "FAIL $1 - now agrees; promote the cell"; fail=1
    elif [ "$c" != "$4" ]; then echo "FAIL $1 - this server answers [$c], not the recorded [$4]"; fail=1
    else echo "OK   $1 (recorded)"; fi
}

echo "--- 1 the PARENT's key, moved by its BEFORE trigger: checked as the engine checks it"
raises "1 no rule: a child holds the old key - refused (it made an orphan)" "UPDATE TP SET Z = 9 WHERE ID = 1;" "SQLSTATE = 23000"
both   "1 ...and nothing moved" "SELECT ID, Z FROM TP ORDER BY ID; SELECT ID, PID FROM TC;"
answers "1 CONTROL a parent no child holds moves" "UPDATE TP SET Z = 9 WHERE ID = 2; SELECT ID, Z FROM TP ORDER BY ID;"
both   "1 the conditional trigger: the branch that leaves the key alone" "UPDATE NP SET Z = 5 WHERE ID = 1; SELECT ID, Z FROM NP ORDER BY ID;"
answers "1 ...the branch that moves an unreferenced key" "UPDATE NP SET Z = 7 WHERE ID = 2; SELECT ID, Z FROM NP ORDER BY ID;"
raises "1 ...and the one that moves a referenced key" "UPDATE NP SET Z = 7 WHERE ID = 1;" "SQLSTATE = 23000"
both   "1 ...leaves parent and child as they were" "SELECT ID, Z FROM NP ORDER BY ID; SELECT ID, PID FROM NC;"

echo "--- 2 ...and the ON UPDATE action follows the trigger's key"
answers "2 CASCADE: the child follows to the trigger's value (it kept the old one)" "UPDATE UP SET Z = 9 WHERE ID = 1; SELECT ID, Z FROM UP ORDER BY ID; SELECT ID, PID FROM UC ORDER BY ID;"
answers "2 CASCADE over every row of a multi-row statement" "UPDATE UP SET Z = 3; SELECT ID, Z FROM UP ORDER BY ID; SELECT ID, PID FROM UC ORDER BY ID;"
answers "2 SET NULL" "UPDATE SP SET Z = 9 WHERE ID = 1; SELECT ID, Z FROM SP; SELECT ID, PID FROM SC;"

echo "--- 3 the CHILD's foreign key, moved by its own BEFORE trigger"
raises "3 to a parent that does not exist - refused" "UPDATE KC SET Z = 7 WHERE ID = 10;" "SQLSTATE = 23000"
both   "3 ...and the row is as it was" "SELECT ID, PID, Z FROM KC ORDER BY ID;"
answers "3 to a parent that exists" "UPDATE KC SET Z = 8 WHERE ID = 10; SELECT ID, PID, Z FROM KC ORDER BY ID;"
answers "3 to NULL" "UPDATE KC SET Z = 9 WHERE ID = 11; SELECT ID, PID, Z FROM KC ORDER BY ID;"
answers "3 CONTROL the branch that leaves the key alone" "UPDATE KC SET Z = 1 WHERE ID = 10; SELECT ID, PID, Z FROM KC ORDER BY ID;"

echo "--- 4 CONTROL an AFTER trigger changes nothing about the key"
answers "4 an UPDATE of a non-key column on a referenced parent, AFTER trigger firing" "UPDATE AP SET Z = 4 WHERE ID = 1; SELECT ID, Z FROM AP; SELECT N FROM LOGT; SELECT ID, PID FROM AC;"

echo "--- panic check"
ran=$((ran + 1))
if grep -aq 'panicked at' "/tmp/fc-serve-fktrigkey-$PORT.log"; then echo "FAIL the server PANICKED"; fail=1
elif ! kill -0 $srv 2>/dev/null; then echo "FAIL the server is gone"; fail=1
else echo "OK   no panic and the server is still up"; fi
echo "ran $ran checks"
# the floor is the MEASURED count on the 2026-12-12 binary
if [ "$ran" -lt 17 ]; then echo "FAIL only $ran checks ran (floor 17) - cells went missing"; fail=1; fi
exit $fail
