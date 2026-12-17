#!/bin/bash
# THE FIXED-ANSWER FALLBACK MUST NEVER REACH A CLIENT.
#
# When this server cannot plan a statement it falls back to
# Plan::Scalar(FIXED_ANSWER) - one row, one column, the value 4242. That
# exists so the wire pipeline still round-trips during development, but as
# an ANSWER it is the worst possible outcome: a client cannot tell it from
# a real result, so an unsupported query looks like it succeeded and
# returned nonsense.
#
# The hazard has had to be cut off five times so far, once per surface:
# procedures (Inc150), views (Inc153), unions (Inc154), result modifiers
# (Inc161) and conditional expressions (Inc164). Each time it was found by
# accident. This gate looks for it on purpose.
#
# A sixth surface joined them: the LEXER'S WHITESPACE CLASS. A statement
# does not have to be planned wrong to be honoured wrong - it only has to
# be SPLIT wrong, and a VERTICAL TAB was splitting statements the engine
# refuses outright.
#
# Two properties are checked over every query below:
#
#   1. a query the server SUPPORTS must not contain 4242 in its answer;
#   2. a query it does NOT support must RAISE - an error, not a row.
#
# The second is the one that catches a new fallback path: any statement
# whose shape this server declines should reach the client as a SQL error.
# A case that answers 4242 fails here whichever list it is in.
#
#   qa/serve-real-nofallback.sh [port]

set -u
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
ISQL="${ISQL:-isql}"
PORT="${1:-4540}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
DB="$D/fc-nofallback.fdb"

mkdir -p "$D"; rm -f "$DB"
"$ISQL" -q -b -user "$U" -pas "$P" <<EOF >/dev/null 2>&1 || { echo "FAIL create"; exit 1; }
CREATE DATABASE '$DB' USER '$U' PASSWORD '$P' PAGE_SIZE 8192;
CREATE TABLE T (ID INTEGER NOT NULL PRIMARY KEY, A INTEGER, S VARCHAR(10), N NUMERIC(9,2));
CREATE TABLE U2 (ID INTEGER NOT NULL PRIMARY KEY, W INTEGER);
COMMIT;
INSERT INTO T VALUES (1, 10, 'x', 12.50);
INSERT INTO T VALUES (2, 20, 'y', 1.25);
INSERT INTO T VALUES (3, NULL, NULL, NULL);
INSERT INTO U2 VALUES (1, 100);
COMMIT;
CREATE VIEW V AS SELECT ID, A FROM T;
CREATE VIEW VJ AS SELECT T.ID, U2.W FROM T JOIN U2 ON U2.ID = T.ID;
COMMIT;
SET TERM ^;
CREATE PROCEDURE GEN (N INTEGER) RETURNS (K INTEGER) AS
DECLARE VARIABLE I INTEGER;
BEGIN
  I = 1;
  WHILE (I <= N) DO
  BEGIN
    K = I; SUSPEND; I = I + 1;
  END
END^
/* A body outside the interpreted surface. This used to be a plain
   EXECUTE STATEMENT, which is now CONVERTED - the gate caught that by
   failing, which is what a recorded refusal is for. The shape moved to
   the far side of the same statement: ON EXTERNAL DATA SOURCE needs a
   whole external-connection subsystem, so this stays a refusal for as
   long as the point of the check does. */
CREATE PROCEDURE UNSUP RETURNS (R INTEGER) AS
DECLARE VARIABLE C INTEGER;
BEGIN
  EXECUTE STATEMENT 'SELECT 1 FROM RDB\$DATABASE'
    ON EXTERNAL DATA SOURCE 'nosuchhost:/nosuch.fdb'
    AS USER 'SYSDBA' PASSWORD 'masterkey'
    INTO :C;
  R = C;
END^
SET TERM ;^
COMMIT;
EOF

"$FCWIRE" serve "127.0.0.1:$PORT" "$U" "$P" >/tmp/fc-serve-nofb.log 2>&1 &
srv=$!
trap 'kill $srv 2>/dev/null; rm -f "$DB"' EXIT
i=0; while [ $i -lt 20 ]; do
    command -v nc >/dev/null 2>&1 && nc -z 127.0.0.1 "$PORT" 2>/dev/null && break
    i=$((i + 1)); sleep 0.1
done
# The readiness probe above answers "SOMETHING is listening", not "OUR
# server is listening". If the port was already taken, fcwire exited at
# bind and every check below runs against the OTHER server - a gate that
# reports success while measuring nothing. Fatal, not a warning.
kill -0 $srv 2>/dev/null || {
    echo "FAIL fcwire is not running - port $PORT already in use? (see the server log)"
    exit 1
}

fail=0
ask() { printf 'SET HEADING OFF;\n%s;\n' "$1" |
        "$ISQL" -q -b -user "$U" -pas "$P" "127.0.0.1/$PORT:$DB" 2>&1 | tr -s ' \n' ' '; }
# the same statement straight at the engine, on the SAME file
eng() { printf 'SET HEADING OFF;\n%s;\n' "$1" |
        "$ISQL" -q -b -user "$U" -pas "$P" "$DB" 2>&1 | tr -s ' \n' ' '; }

# a query the server ANSWERS: the answer must not be the fallback, and it
# must match the engine
answers() { # <sql>
    out=$(ask "$1")
    en=$(printf 'SET HEADING OFF;\n%s;\n' "$1" |
         "$ISQL" -q -b -user "$U" -pas "$P" "$DB" 2>&1 | tr -s ' \n' ' ')
    case "$out" in
        *4242*) echo "DIFF FALLBACK LEAKED: [$1] answered [$out]"; fail=1; return ;;
    esac
    if [ "$out" = "$en" ]; then
        echo "OK   answers, no fallback: $1"
    else
        echo "DIFF [$1] engine=[$en] fc=[$out]"; fail=1
    fi
}
# a query the server does NOT support: it must RAISE, never answer
refuses() { # <sql>
    out=$(ask "$1")
    case "$out" in
        *4242*)
            echo "DIFF FALLBACK LEAKED: [$1] answered [$out] instead of raising"; fail=1 ;;
        *"Statement failed"*|*error*|*ERROR*)
            echo "OK   refuses cleanly: $1" ;;
        *) echo "DIFF [$1] answered [$out] instead of raising"; fail=1 ;;
    esac
}
# the ENGINE refuses it too, and so must fire-crab. Only the FACT of the
# refusal is compared: the engine spells the whole -104 Token unknown
# and fc answers the generic Dynamic SQL Error, which is the recorded
# boundary for EVERY token this server's grammar does not know (a fourth
# dotted name part, a `#`, a `~`). The label carries the shape because
# the statement itself holds an unprintable character.
both_refuse() { # <label> <sql>
    en=$(eng "$2")
    case "$en" in
        *"Statement failed"*) ;;
        *) echo "DIFF $1 - the ENGINE accepted it, so the case is wrong: [$en]"; fail=1; return ;;
    esac
    out=$(ask "$2")
    case "$out" in
        *4242*) echo "DIFF FALLBACK LEAKED: $1 answered [$out]"; fail=1 ;;
        *"Statement failed"*) echo "OK   both refuse: $1" ;;
        *) echo "DIFF $1 - the engine refuses it but fc answered [$out]"; fail=1 ;;
    esac
}

# --- supported, across every surface -----------------------------------
answers "SELECT A FROM T ORDER BY ID"
answers "SELECT COUNT(*) FROM T"
answers "SELECT A + 1 FROM T ORDER BY ID"
answers "SELECT A || S FROM T WHERE ID = 1"
answers "SELECT CAST(A AS BIGINT) FROM T ORDER BY ID"
answers "SELECT COALESCE(A, 0) FROM T ORDER BY ID"
answers "SELECT NULLIF(A, 10) FROM T ORDER BY ID"
answers "SELECT IIF(A > 15, 1, 0) FROM T ORDER BY ID"
answers "SELECT DISTINCT A FROM T ORDER BY 1"
answers "SELECT FIRST 2 ID FROM T ORDER BY ID"
answers "SELECT ID FROM T ORDER BY ID ROWS 2"
answers "SELECT ID FROM T UNION ALL SELECT ID FROM U2 ORDER BY 1"
answers "SELECT ID, A FROM V ORDER BY ID"
answers "SELECT ID FROM T WHERE ID IN (SELECT ID FROM U2)"
answers "SELECT ID FROM T WHERE EXISTS (SELECT 1 FROM U2 WHERE U2.ID = T.ID)"
answers "SELECT ID FROM T WHERE A > (SELECT MIN(W) FROM U2)"
answers "SELECT K FROM GEN(3)"
answers "SELECT FIRST 2 K FROM GEN(5)"
answers "SELECT SUM(A) FROM T"
answers "SELECT A, COUNT(*) FROM T GROUP BY A ORDER BY 1"
answers "SELECT T.ID, U2.W FROM T JOIN U2 ON U2.ID = T.ID"
answers "SELECT N + 1.25 FROM T WHERE ID = 1"
answers "SELECT ID FROM T WHERE S LIKE 'x%'"
answers "EXECUTE PROCEDURE GEN 1"
# built-in scalar functions joined the surface (serve-real-functions.sh
# is their gate; these two used to sit in the unsupported list below)
answers "SELECT UPPER(S) FROM T ORDER BY ID"
answers "SELECT SUBSTRING(S FROM 1 FOR 1) FROM T ORDER BY ID"
answers "SELECT ID FROM T WHERE UPPER(S) = 'X' ORDER BY ID"
answers "SELECT CASE WHEN A > 1 THEN 1 ELSE 0 END FROM T ORDER BY ID"
answers "SELECT A FROM T WHERE CASE WHEN A > 1 THEN 1 ELSE 0 END = 1 ORDER BY ID"
answers "SELECT EXTRACT(YEAR FROM CURRENT_DATE) FROM T WHERE ID = 1"
answers "SELECT AVG(A) FROM T"
answers "SELECT COUNT(DISTINCT A) FROM T"
answers "SELECT MIN(S) FROM T"

# a view over a join - ANSWERED since R7 made a view a row source rather
# than a rewrite against base tables. It stays here rather than moving to
# its own gate because the point is unchanged: a view has a relation id
# and NO records, so the one thing this must never do is fall through to
# a scan of its empty storage and call the result an answer.
answers "SELECT ID, W FROM VJ"
answers "SELECT COUNT(*) FROM VJ"

# --- NOT supported: each must raise ------------------------------------
#
# THESE WERE ONE-SIDED, AND ONE OF THEM HAD GONE STALE UNNOTICED.
# `refuses` asks fire-crab alone: it says "this server raises" and never
# checks that the ENGINE raises too, so a shape fire-crab later learned
# to answer CORRECTLY reads here as a failure for ever. That is what
# happened to the aggregate-union line below - it demanded a refusal the
# engine does not make, and reported a DIFF on every run, on every
# binary, for as long as it stood.
#
# So each case that the engine also rejects now goes through
# `both_refuse`, which asserts the ENGINE's refusal first and fails the
# case if the engine accepts it. Measured 2026-09-17, all thirteen of
# the old `refuses` lines, against the live engine on this fixture:
# eleven raise on both, one answers on both (converted), one is a real
# gap (kept, annotated).
both_refuse "a PSQL body outside the interpreted surface" "EXECUTE PROCEDURE UNSUP"
both_refuse "a procedure that does not exist" "EXECUTE PROCEDURE NOSUCHPROC"
both_refuse "COALESCE with one argument" "SELECT COALESCE(A) FROM T"
both_refuse "NULLIF with one argument" "SELECT NULLIF(A) FROM T"
both_refuse "IIF with no branches" "SELECT IIF(A > 1) FROM T"
both_refuse "UPPER with no argument" "SELECT UPPER() FROM T"
both_refuse "LEFT with one argument" "SELECT LEFT(S) FROM T"
both_refuse "DISTINCT before FIRST" "SELECT DISTINCT FIRST 2 A FROM T"
both_refuse "SKIP before FIRST" "SELECT SKIP 1 FIRST 2 ID FROM T"
both_refuse "union branches of different widths" "SELECT ID FROM T UNION ALL SELECT ID, W FROM U2"
both_refuse "rollback to a savepoint never set" "ROLLBACK TO NOSUCHPOINT"

# STALE, NOW CONVERTED: an aggregate branch in a union is not an error
# at all. Measured, engine and fire-crab alike: `SELECT COUNT(*) FROM T
# UNION ALL SELECT ID FROM U2` answers [3 1] on both, and so do its
# neighbours (UNION distinct, SUM, a grouped COUNT, a literal branch).
# This line was written when unions were a fallback hazard; fire-crab
# learned to answer them and nobody unrecorded the assertion, which a
# one-sided check cannot notice.
answers "SELECT COUNT(*) FROM T UNION ALL SELECT ID FROM U2"

# THAT GAP IS CLOSED, AND THE EXPIRY DATE IS WHY THIS LINE SAYS SO.
# It was recorded here as a refusal with the engine's own answers beside
# it - "kept as a refusal ... so it carries an expiry date" - and the
# next slice made a selectable procedure a BOUND ROW SOURCE, so the
# ordinary projection, filter, sort and fold now run over it. EVERY
# SHAPE THAT WAS LISTED HERE AGREES WITH THE ENGINE NOW - EXCEPT THE
# JOIN, which is recorded again below rather than quietly dropped:
#
#     SELECT K FROM GEN(5) WHERE K > 2          both [3 4 5]
#     SELECT K FROM GEN(5) ORDER BY K DESC      both [5 4 3 2 1]
#     SELECT COUNT(*) FROM GEN(5)               both [5]
#     SELECT K, COUNT(*) FROM GEN(5) GROUP BY K both, 5 rows
#     SELECT K FROM (SELECT K FROM GEN(5)) ...  both [3 4 5]
#
# so they are ANSWERS cells now - which also compare the values against
# the engine, where a `refuses` line only ever asked this server.
answers "SELECT K FROM GEN(5) WHERE K > 2"
answers "SELECT K FROM GEN(5) ORDER BY K DESC"
answers "SELECT COUNT(*) FROM GEN(5)"
answers "SELECT K, COUNT(*) FROM GEN(5) GROUP BY K"
answers "SELECT K FROM (SELECT K FROM GEN(5)) DT WHERE K > 2"
# ...and the unaliased/aliased controls beside them, so a regression in
# the binding shows up here rather than only in serve-real-describe
answers "SELECT K FROM GEN(5)"
answers "SELECT G.K FROM GEN(5) G WHERE G.K > 2"

# STILL A GAP, and it keeps its expiry date: a procedure JOINED to a
# table. The bound-source route hands a FROM with a join to
# plan_join_bound, which this slice did not follow through, so all three
# spellings still refuse where the engine answers. Measured on this
# fixture, 2026-09-17:
#
#     SELECT G.K, T.S FROM GEN(3) G JOIN T ON T.ID = G.K
#                                      engine [1 x 2 y 3 <null>], fc raises
#     SELECT T.S, G.K FROM T JOIN GEN(3) G ON T.ID = G.K
#                                      engine [x 1 y 2 <null> 3],  fc raises
#     ... the same with a WHERE        engine [2 3],               fc raises
#
# A law-safe refusal rather than a wrong answer, which is why it is
# recorded here instead of being left to a comment nobody re-measures.
# (answers since 2026-12-17: a procedure on either side of a join is
# read as a derived table over the call - qa/serve-real-procjoin.sh)
answers "SELECT G.K, T.S FROM GEN(3) G JOIN T ON T.ID = G.K"

# ...AND THE SAME ROOT REFUSES A CALL INSIDE A SUBQUERY. All four of
# these fail in ONE place: `parse_table_ref` deliberately answers None
# for a procedure call ("split_proc_call owns it, qualified or not",
# pinned by its own unit tests), so `parse_from` answers None for any
# FROM holding one - and a join never reaches plan_join_bound while
# `corr_scan_span`, which does `parse_from(table_s)?` per side, declines
# every correlated/scalar subquery. Measured on this fixture 2026-09-17:
#
#   SELECT 1 FROM RDB$DATABASE WHERE EXISTS (SELECT 1 FROM GEN(3))
#                                       engine [1],       fc raises
#   SELECT ID FROM T WHERE ID IN (SELECT K FROM GEN(3))
#                                       engine [1 2 3],   fc raises
#   SELECT (SELECT MAX(K) FROM GEN(3)) FROM RDB$DATABASE
#                                       engine [3],       fc raises
#
# WHY THE OBVIOUS FIX IS WRONG, so the next attempt does not spend the
# time twice: rewriting `FROM GEN(3) G` into the derived table
# `FROM (SELECT * FROM GEN(3)) G` would make every path work, because a
# derived side is already supported everywhere - but a derived table
# MUST bind an alias, and the engine's describe for an UNALIASED call in
# a join is relation GEN with binding alias "" (measured), where the
# rewrite would report GEN. That is a silent describe corruption of the
# kind TableRef's own doc warns about. A procedure side has to be a
# first-class side (rel_alias None when unaliased), not a derived table.
refuses "SELECT 1 X FROM RDB\$DATABASE WHERE EXISTS (SELECT 1 FROM GEN(3))"
refuses "SELECT ID FROM T WHERE ID IN (SELECT K FROM GEN(3))"
refuses "SELECT (SELECT MAX(K) FROM GEN(3)) M FROM RDB\$DATABASE"

# --- the lexer's whitespace class --------------------------------------
# THE ENGINE'S LEXER KNOWS FIVE WHITESPACE CHARACTERS - space, TAB, LF,
# FF (0x0C) and CR - and calls every other character Rust calls
# whitespace a -104 Token unknown. This server does not lex: it finds
# clause keywords on IDENTIFIER boundaries and trims items with
# str::trim, whose class is the UNICODE one, so such a character quietly
# separated two tokens and the statement was HONOURED. That is this
# gate's law 2 exactly - a statement the server must not honour reaching
# the client as a row - which is why the lexer's class is pinned here.
VT=$(printf '\013'); FF=$(printf '\014')
NBSP=$(printf '\302\240'); LSEP=$(printf '\342\200\250')
PSEP=$(printf '\342\200\251'); EMSP=$(printf '\342\200\203')
both_refuse "VERTICAL TAB 0x0B as a separator" "SELECT ID${VT}FROM T"
both_refuse "NBSP U+00A0 as a separator"       "SELECT ID${NBSP}FROM T"
both_refuse "LINE SEPARATOR U+2028"            "SELECT ID${LSEP}FROM T"
both_refuse "PARAGRAPH SEPARATOR U+2029"       "SELECT ID${PSEP}FROM T"
both_refuse "EM SPACE U+2003"                  "SELECT ID${EMSP}FROM T"
both_refuse "a VERTICAL TAB inside a WRITE"    "INSERT INTO T${VT}(ID) VALUES (6)"
# ... and the refused write must not be THERE. Read back through the
# ENGINE, out of the very file fire-crab served.
n6=$(eng "SELECT COUNT(*) FROM T WHERE ID = 6" | tr -dc '0-9')
if [ "$n6" = "0" ]; then
    echo "OK   the refused INSERT wrote nothing (engine reads fc's file)"
else
    echo "DIFF the refused INSERT COMMITTED a row: COUNT = [$n6]"; fail=1
fi
# the class must not be over-tightened either: FF really is whitespace
# to both sides, and inside a string literal ANY character is legal.
# The literal case is the SINGLE-BYTE one on purpose - a MULTI-BYTE
# literal is a separate, pre-existing divergence over isql (fc truncates
# 'aéb' to 'aé' and drops the connection on an NBSP), and pinning it
# here would hide it in a gate about the lexer.
answers "SELECT ID${FF}FROM T ORDER BY ID"
answers "SELECT 'a${VT}b' FROM T WHERE ID = 1"

# --- teeth -------------------------------------------------------------
# the fallback must be reachable AT ALL for this gate to mean anything:
# a shape far outside the surface should still not answer 4242
for weird in "SELECT A FROM T WHERE DECODE(A, 1, 2) = 2" \
             "SELECT A FROM T WHERE CAST(A AS VARCHAR(5)) = '1'" \
             "SELECT CURRENT_TIME FROM T" \
             "SELECT A FROM T GROUP BY A HAVING COUNT(*) > 99 ORDER BY 1 ROWS 1 TO 2"; do
    out=$(ask "$weird")
    case "$out" in
        *4242*) echo "DIFF FALLBACK LEAKED on an unsupported shape: [$weird] -> [$out]"; fail=1 ;;
        *) echo "OK   unsupported shape did not answer the fallback: $weird" ;;
    esac
done

# --- a refusal must be a CLEAN error, and must not kill the session ----
# A refusal used to be raised mid-cursor: the prepare was answered and the
# error arrived during the fetch, which some clients report as
# "request synchronization error" and follow by dropping the connection -
# and a dropped connection is what libfbclient segfaults on. A refused
# statement now fails at PREPARE, which is where the engine fails an
# unsupported one, so the client gets a plain SQL error and carries on.
# (the refused probe was LIST(S) until the LIST chunk shipped it - an
# explicit PLAN clause until that chunk; a PLAN naming a missing index -
# the engine's error cites a BLR offset - is the standing refusal now)
out=$(printf 'SET HEADING OFF;\nSELECT A FROM T WHERE ID = 1 PLAN (T INDEX (NO_SUCH_INDEX));\nSELECT A FROM T ORDER BY ID;\nSELECT COUNT(*) FROM T;\n' |
      "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$DB" 2>&1)
flat=$(printf '%s' "$out" | tr -s ' \n' ' ')
case "$flat" in
    *"synchronization error"*)
        echo "DIFF a refusal desynced the connection: [$flat]"; fail=1 ;;
    *"Statement failed"*) echo "OK   a refusal is a clean SQL error" ;;
    *) echo "DIFF a refusal produced [$flat]"; fail=1 ;;
esac
# the two statements AFTER the refusal must still have been answered
# the values from the two statements AFTER the refusal must be there -
# checked as a count of answered rows rather than a brittle glob
after=$(printf 'SET HEADING OFF;\nSELECT A FROM T WHERE ID = 1 PLAN (T INDEX (NO_SUCH_INDEX));\nSELECT A FROM T WHERE A IS NOT NULL ORDER BY ID;\n' |
        "$ISQL" -q -user "$U" -pas "$P" "127.0.0.1/$PORT:$DB" 2>&1 |
        grep -cE '^ *[0-9]+ *$')
if [ "$after" -ge 2 ]; then
    echo "OK   teeth: the session survived the refusal and answered $after more rows"
else
    echo "DIFF the session answered $after rows after a refusal, want 2 or more"; fail=1
fi
# and the refusal must carry a SQL error code, not a protocol one
case "$flat" in
    *"SQLSTATE = 42000"*) echo "OK   teeth: the refusal carries SQLSTATE 42000 (a SQL error)" ;;
    *) echo "DIFF the refusal's SQLSTATE is not 42000: [$flat]"; fail=1 ;;
esac

exit $fail
