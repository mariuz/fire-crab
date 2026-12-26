#!/bin/bash
# INNER JOIN ORDER for chains of three to five streams, against the engine's
# own PLAN. Each statement joins populated tables - 0 to 3000 rows, each
# with a unique, a plain or a low-selectivity (`V = MOD(ID, 7)`) index on
# one column or none - by plain equalities, in chains and stars, and
# `fcopt plan` must print the engine's line: the river the engine's
# findJoinOrder walks (indexed relationships, estimateCost's loop-against-
# hash pricing), the HASH formRiver builds onto a loop, and the rivers
# generateEquiJoin hashes together, the largest leading.
#
# The 200 statements are a sample of 700 generated ones (seeded), every one
# of which fcopt answered as the engine did; the page-count estimate they
# depend on is DPM_data_pages' (a slot whose page is EMPTY is not counted).
#
# The 100 after them carry a WHERE of one table's unindexed columns compared
# with literals: each a filter whose selectivity scales that table's cost
# and size (Retrieval::getInversion, applyFilters), copied onto every column
# its equalities make equal (distributeEqualities), a BETWEEN split into
# `>=` and `<=` first. A sample of the 217 of 900 generated ones fcopt
# answers; it answers none differently from the engine.
#
# The last 26 are TWO-table joins with such a WHERE, which the costed
# search now plans first; the older path printed a different plan for
# every one of them.
#
# The last 60 carry an ORDER BY of columns no index holds - in their own
# stream or, through the ON equalities, in another one - so no stream has
# a navigation candidate and the plan is the unsorted one under a SORT.
# A sample of the 387 of 1000 generated ones fcopt answers, none wrong.
#
# The last 60 filter an INDEXED column no ON joins on, in a stream with no
# index on its join columns: that index is the stream's one inversion
# candidate, used whatever it costs (makeInversion takes the first), priced
# by Retrieval's index scratch - an equality at the segment's selectivity,
# a bound toward 1 by 0.05, two bounds a between scan at 0.0025.
#
# The last 60 join the W tables - three columns, an index on the join
# column (plain, or a primary key with no statistics yet) and others on
# the filtered ones - with WHERE filters on those indexed columns. In
# makeInversion the join index wins and the filter's index is ANDed to it
# (`INDEX (J, F)`) when, its selectivity backed off to a square root, it
# still lowers the cost; a hashed stream is read through its own WHERE
# index, and a one-row table with one is hashed (InnerJoin's baseIndexes).
# A sample of 1000 generated ones fcopt answers, every one as the engine.
#
# The last 60 compare a JOIN column with a literal - written, or carried
# there by distributeEqualities from another column of its class. On an
# indexed join column the comparison is one more match of the join index's
# segment, not a filter. Under an aggregate the statement's conjuncts are
# distributed twice (once more as the inner rse's parent conjuncts), and
# a comparison against a literal is never deduplicated, so in a class of N
# columns each such comparison is N copies on every member - N factors in
# the stream's selectivity, N matches of its index. A sample of the 679
# generated ones this lets fcopt answer, every one as the engine.
#
# The last 60 filter a class whose ON equality no index serves - the
# filtered stream joins by a hash or a loop over a full scan. Counting
# the comparison's copies sizes that stream as the engine does: it was
# what fcopt had declined here ("sizes the filtered stream far smaller
# than its conjuncts' selectivities give, cause not found"). A sample of
# 941 more generated ones fcopt now answers, every one as the engine.
#
# The last 60 sort by a column an index can deliver - its own, or one the
# ON equalities make equal to it. Every stream's base retrieval is given
# the sort (InnerJoin::calculateStreamInfo), so a stream with such an index
# has a navigation candidate, a walk of the whole index, and
# applyNavigation takes it - adding its cost - unless the external sort is
# cheaper; a table that looks empty always walks. That changes the base
# costs the join order and the hash pricing read. A sample of the 464 of
# 1500 generated ones this lets fcopt answer, every one as the engine.
#
# The last 40 sort by an indexed column of the key's own stream, which
# the costed search now takes too: the same navigation candidates, priced
# the same way. A sample of the 95 more generated ones it answers, every
# one as the engine.
#
# The last 60 join the C tables, whose indexes are COMPOUND - (ID, V),
# unique (ID, V), (V, ID) - beside single-column and unindexed ones, with
# WHERE filters and ORDER BY keys. A compound index matched on its leading
# segment alone is priced with that segment's selectivity, and is never a
# unique match: the engine counts one only when every segment is equal
# (Retrieval::getInversionCandidates). A sample of the 347 of 1000
# generated ones this lets fcopt answer, every one as the engine.
#
# The last 60 match a compound index deeper than its leading segment, or
# filter one of its columns. Each segment matches while its column's class
# holds an active stream, and takes its own statistic (with none, a tenth
# of the previous selectivity); every segment equal on a unique index is a
# unique match. betterInversion prefers the index naming more streams, and
# with every stream active the match relates each stream it names to the
# tested one (InnerJoin::calculateStreamInfo), usable once all are active.
# A WHERE comparison on a leading column is that index's match; on a later
# one, nothing reaching the segments before it, a filter. A sample of the
# 266 more of 1000 generated ones this lets fcopt answer, all as the engine.
#
# The last 120 join by ONs of TWO equalities, some naming one column of a
# stream twice. Every computable conjunct naming a stream its index does
# not match is a filter on its selectivity (Retrieval::getInversion), and
# a river holding a hash join closes with a filter of the conjuncts no
# retrieval took - a hashed stream's with the streams before it - priced
# afresh, so a river under one row comes out at one (formRiver,
# applyLocalBoolean). A sample of the 432 of 1000 generated ones fcopt
# had declined or planned otherwise, now every one as the engine.
#
# The last 76 join TWO streams with no WHERE or one: these take the
# costed search too (it once took only filtered pairs), the older path
# kept for a decline - fcopt had hashed or declined every one. The last
# four are FIRST n: first-rows mode walks an unfiltered stream's ORDER
# index, prices a filtered one's walk to its first match, and with no
# ORDER BY reads each stream as one row (favorFirstRows). The last 73
# (and one FIRST n more) match a compound index past its leading
# segment with a WHERE
# comparison: an equality is a perfect segment, a bound the last one,
# moved toward its own selectivity by the REDUCE factor
# (Retrieval::getInversionCandidates); a conjunct on a later segment no
# match reaches stays a filter. The last 37 compare one column several
# times - often through its class, an equality beside a bound, two
# bounds of a side: an equality wins the scan type, a lower and an upper
# bound make a between scan, every comparison is one of the segment's
# matches (Retrieval::matchBoolean). The last 36 hold a stream with two
# indexed join columns, one of them compared in the WHERE: each index is
# walked with the streams in play, the WHERE's comparisons matches of the
# segments they reach, and makeInversion keeps the join index naming the
# most streams, ANDing the WHERE index in when it pays.
#
# The last 86 sort by an index the stream's own WHERE also matches. That
# walk's candidate has matches, so makeInversion leaves it out and, with
# no other index taken, returns nothing: getInversion builds on an empty
# candidate, multiplying the walk's selectivity in but never adding its
# index scan cost. A walk the external sort beats then costs the record
# fetches alone - cheap enough that the stream is often hashed - and a
# walk taken adds a leaf page per record; a table that looks empty walks
# at its full scan cost (Retrieval::getInversion, applyNavigation).
#
# The last 25 are led by a NAVIGATED stream: the search's first river, when
# it holds every stream, walks its lead's index (formRiver hands the sort
# to the first river only then) - `ORDER <nav>`, with the WHERE's own
# index beside it as `INDEX (...)` - and no SORT is left above the join;
# with the sort used, formRiver no longer swaps the sides of a hash so the
# smaller is hashed.
#
# The last 100 filter a W table's primary key - unique, with no statistics
# yet - by an equality, beside an index on its join column. A unique full
# equality beats any non-unique index (betterInversion), and makeInversion
# stops at one unique index: the join index is never taken, the stream
# depends on no other, and its ON equalities are filters. A sample of the
# 258 of 500 generated ones this lets fcopt answer, every one as the engine.
#
# The last 95 compare SEVERAL indexed columns of one stream in the WHERE.
# Each is a candidate of makeInversion, beside the join index: the best by
# betterInversion first, each next one - its selectivity backed off by a
# square root per index already taken - ANDed in while it lowers the cost
# (every one on a table of five rows or fewer), a unique one ending it. An
# ORDER BY walk on one of them is left out and starts the totals, as one
# index used; the inversion's selectivity is then its first index's own,
# or with more the running total, the walk's already in it - times the
# walk's again (Retrieval::makeInversion, getInversion).
#
# The last 50 are FIRST 3 versions of ORDER BY chains, in first-rows mode.
# With the sort pending, the search's first river looks at a single row only
# for a navigated lead; formRiver then clears the sort, so every later river
# is priced in full first-rows mode, its loops at one row each, and may loop
# where the first would hash (InnerJoin::estimateCost, formRiver).
#
# The last 80 sort E200R by V DESC, which a DESCENDING index (V) delivers
# beside an ascending (V, ID) of the same selectivity: the walk matches its
# WHERE range as an ascending index would, and of two candidates within 2%
# in cost - the join's own index or a WHERE's - the one leaving fewer
# segments unmatched wins (betterInversion), its depth the walk's (a range
# ends the match). Under the sort, or not; with FIRST 3, or not.
#
# The last 78 sort joins of the T tables, whose columns are of every width
# - SMALLINT, BIGINT, DOUBLE PRECISION, DATE, TIME, TIMESTAMP, NUMERIC,
# CHAR and VARCHAR - so the Sort's record lays out fields of mixed
# alignment.
#
# Then 478 more, checked through the server only. The last 10 are
# chains holding a FULL join: one of the first two streams, an outer river
# priced as its two LEFT halves summed (FullOuterJoin), joined to the
# streams after it as after a LEFT prefix; or one as the last link, the
# head LEFT JOIN T then T LEFT JOIN the head with the ON's index reaching
# the head's driving stream in each of its reads (alone where a WHERE on
# T swapped the join). Their explained trees are not answered yet. The 8
# before them are FULL joins under a WHERE that turns them as RseNode::pass1Source does:
# a boolean rejecting the left side's NULLs makes the join LEFT, one
# rejecting the right side's makes a LEFT join INNER and a FULL one LEFT
# with its sides swapped; an inner join's ON counts where that join is
# compiled as an RSE of its own (under an outer one). The 9 before them
# are outer chains with an INNER HEAD, LEFT joins after it, and an inner join
# after those: the head and its LEFT joins are one outer river, priced as
# the head's streams' reads multiplied (a hash once more by 0.001 a key)
# times the LEFT joins' reads; the inner join joins it in a loop or
# hashes with it as after a LEFT prefix. The 9 before them are
# outer chains whose preserved stream an index reads under the WHERE
# (`a0.id < 50`, `a0.v = 3`) and which hash: the river priced with that
# read - the table's cardinality times the matched segment's selectivity,
# `s` for an equality, `s + (1 - s) * 0.05` for a range. The 26 before
# them are
# outer chains with SEVERAL inner joins after the outer prefix, or one
# under a WHERE: round by round the streams an index reaches from the
# active ones (through the inner joins' equality classes) join the river
# in loops, grouped by the classes they share, smallest first; the rest
# are free rivers, all of them hashed with the greatest first - the
# WHERE's literal comparisons carried to every member of their class
# (twice under an aggregate). The 40 before them are
# outer chains with ONE inner join after a prefix of LEFT joins the engine
# keeps outer: the outer join is a river compiled first, and the stream
# joins it in a loop where its index reaches the river's columns, else
# the two HASH, the river of greater cardinality first. The 10 before
# them are outer
# chains with an inner join after a LEFT one whose ON rejects the LEFT's
# NULLs - the engine turns that LEFT join INNER when the inner join is
# compiled as an RSE of its own (a LEFT join follows it), so the chain is
# an inner head and the LEFT joins after it. The 97 before them are those
# outer chains with a WHERE on their inner head's streams - the head's
# own plan reads it, a LEFT pair's preserved side by its one-table
# retrieval (the index on `a0.id < 50`, as one table takes it). The 109
# before them are OUTER
# joins in chains of three or four streams - a sample of 300 generated, the
# shape the server plans: its inner joins all ahead of the first LEFT JOIN,
# no WHERE, the inner head planned and each LEFT JOIN wrapping what
# precedes it. The 96 before them join VIEWS -
# one table, one with a WHERE, a join of two - which the engine flattens
# into their base tables, each a stream named "<alias>" "<its name in the
# view>"; fcwire rewrites the statement that way before planning it. The
# 64 before them carry a WHERE beside a GROUP BY
# (with a HAVING, or not) or a lone MIN / MAX, whose plan line is fcwire's
# translation for opt, not `fcopt plan`'s. Planned as the grouping's sort - or the FIRST 1 a
# MIN / MAX navigates for - with an aggregate kept in the translation:
# under one, each literal comparison is copied once per
# distributeEqualities pass onto every member of its class.
#
# Then the EXPLAINED plans, fcwire serving a copy of the database: each
# tree it prints must be the engine's - Nested Loop Join over each stream's
# Full Scan or its Bitmap of the join index (Unique Scan, full or partial
# match), a Filter wherever a conjunct reaches a stream, Hash Join (keys:
# N, total key length: K) over its leader and a Record Buffer of each other
# input, nested where formRiver or generateEquiJoin nest them - and it may
# print no fewer than the floor. A WHERE's Filter sits over each stream it
# reaches (with the copies distributeEqualities makes), its indexes are
# the stream's Bitmap (`Bitmap And` when several are ANDed) with their
# bounds (`lower bound: a/n, upper bound: b/n`), and a buffered river of
# several streams - a loop or a hash join of them - is one Record Buffer
# over it. A Sort above the
# join carries its record and key lengths; a lead stream that walks its
# index for the sort is `Access By ID` over that index (no Bitmap), named
# by the walk's own bounds - down a descending index its lower and upper
# bounds trade places - with any other index's Bitmap nested under it.
# FIRST n under a sort refetches: First N Records over a Refetch over a
# Sort whose record holds only the keys and the record numbers. The
# Sort's data fields follow its flag bytes stream by stream in FROM order
# (not the plan's), each in field-id order from its type's alignment. A GROUP BY
# is an Aggregate over its Sort (none when a walk delivers the groups),
# under a Filter for its HAVING.
#
#   qa/join-order.sh
#
# Builds its own scratch database.

set -u
FCOPT="${FCOPT:-$(dirname "$0")/../target/release/fcopt}"
ISQL="${ISQL:-isql}"
U="${ISC_USER:-SYSDBA}"; P="${ISC_PASSWORD:-masterkey}"
D=/tmp/fbhandson
DB="$D/fc-joinorder.fdb"
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

mkdir -p "$D"; rm -f "$DB"
"$ISQL" -q -b -user "$U" -pas "$P" <<EOF >"$T/create.log" 2>&1 || { echo "FAIL create"; cat "$T/create.log"; exit 1; }
CREATE DATABASE '$DB' USER '$U' PASSWORD '$P' PAGE_SIZE 8192;
CREATE TABLE T0U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T0N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T0V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T0X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T5U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T5N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T5V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T5X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T10U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T10N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T10V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T10X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T20U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T20N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T20V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T20X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T50U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T50N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T50V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T50X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T100U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T100N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T100V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T100X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T200U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T200N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T200V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T200X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1000U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1000N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1000V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T1000X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T2000U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T2000N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T2000V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T2000X (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T3000U (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T3000N (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T3000V (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE T3000X (ID INTEGER NOT NULL, V INTEGER);
COMMIT;
INSERT INTO T1U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO T1N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO T1V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO T1X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO T5U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO T5N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO T5V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO T5X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO T10U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 10) G(X);
INSERT INTO T10N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 10) G(X);
INSERT INTO T10V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 10) G(X);
INSERT INTO T10X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 10) G(X);
INSERT INTO T20U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO T20N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO T20V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO T20X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO T50U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 50) G(X);
INSERT INTO T50N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 50) G(X);
INSERT INTO T50V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 50) G(X);
INSERT INTO T50X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 50) G(X);
INSERT INTO T100U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 100) G(X);
INSERT INTO T100N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 100) G(X);
INSERT INTO T100V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 100) G(X);
INSERT INTO T100X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 100) G(X);
INSERT INTO T200U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO T200N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO T200V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO T200X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO T1000U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1000) G(X);
INSERT INTO T1000N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1000) G(X);
INSERT INTO T1000V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1000) G(X);
INSERT INTO T1000X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 1000) G(X);
INSERT INTO T2000U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO T2000N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO T2000V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO T2000X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO T3000U SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 3000) G(X);
INSERT INTO T3000N SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 3000) G(X);
INSERT INTO T3000V SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 3000) G(X);
INSERT INTO T3000X SELECT X, MOD(X, 7) FROM GENERATE_SERIES(1, 3000) G(X);
COMMIT;
CREATE UNIQUE INDEX T0U_ID ON T0U (ID);
CREATE INDEX T0N_ID ON T0N (ID);
CREATE INDEX T0V_V ON T0V (V);
CREATE UNIQUE INDEX T1U_ID ON T1U (ID);
CREATE INDEX T1N_ID ON T1N (ID);
CREATE INDEX T1V_V ON T1V (V);
CREATE UNIQUE INDEX T5U_ID ON T5U (ID);
CREATE INDEX T5N_ID ON T5N (ID);
CREATE INDEX T5V_V ON T5V (V);
CREATE UNIQUE INDEX T10U_ID ON T10U (ID);
CREATE INDEX T10N_ID ON T10N (ID);
CREATE INDEX T10V_V ON T10V (V);
CREATE UNIQUE INDEX T20U_ID ON T20U (ID);
CREATE INDEX T20N_ID ON T20N (ID);
CREATE INDEX T20V_V ON T20V (V);
CREATE UNIQUE INDEX T50U_ID ON T50U (ID);
CREATE INDEX T50N_ID ON T50N (ID);
CREATE INDEX T50V_V ON T50V (V);
CREATE UNIQUE INDEX T100U_ID ON T100U (ID);
CREATE INDEX T100N_ID ON T100N (ID);
CREATE INDEX T100V_V ON T100V (V);
CREATE UNIQUE INDEX T200U_ID ON T200U (ID);
CREATE INDEX T200N_ID ON T200N (ID);
CREATE INDEX T200V_V ON T200V (V);
CREATE UNIQUE INDEX T1000U_ID ON T1000U (ID);
CREATE INDEX T1000N_ID ON T1000N (ID);
CREATE INDEX T1000V_V ON T1000V (V);
CREATE UNIQUE INDEX T2000U_ID ON T2000U (ID);
CREATE INDEX T2000N_ID ON T2000N (ID);
CREATE INDEX T2000V_V ON T2000V (V);
CREATE UNIQUE INDEX T3000U_ID ON T3000U (ID);
CREATE INDEX T3000N_ID ON T3000N (ID);
CREATE INDEX T3000V_V ON T3000V (V);
COMMIT;
CREATE TABLE W1D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W1P (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER, W INTEGER);
CREATE TABLE W1V (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W1X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W5D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W5P (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER, W INTEGER);
CREATE TABLE W5V (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W5X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W20D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W20P (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER, W INTEGER);
CREATE TABLE W20V (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W20X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W200D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W200P (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER, W INTEGER);
CREATE TABLE W200V (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W200X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W2000D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W2000P (ID INTEGER NOT NULL PRIMARY KEY, V INTEGER, W INTEGER);
CREATE TABLE W2000V (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE W2000X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
COMMIT;
INSERT INTO W1D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO W1P SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO W1V SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO W1X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO W5D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO W5P SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO W5V SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO W5X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO W20D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO W20P SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO W20V SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO W20X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO W200D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO W200P SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO W200V SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO W200X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO W2000D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO W2000P SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO W2000V SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO W2000X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
COMMIT;
CREATE INDEX W1D_ID ON W1D (ID);
CREATE INDEX W1D_V ON W1D (V);
CREATE INDEX W1D_W ON W1D (W);
CREATE INDEX W1P_V ON W1P (V);
CREATE INDEX W1P_W ON W1P (W);
CREATE INDEX W1V_V ON W1V (V);
CREATE INDEX W5D_ID ON W5D (ID);
CREATE INDEX W5D_V ON W5D (V);
CREATE INDEX W5D_W ON W5D (W);
CREATE INDEX W5P_V ON W5P (V);
CREATE INDEX W5P_W ON W5P (W);
CREATE INDEX W5V_V ON W5V (V);
CREATE INDEX W20D_ID ON W20D (ID);
CREATE INDEX W20D_V ON W20D (V);
CREATE INDEX W20D_W ON W20D (W);
CREATE INDEX W20P_V ON W20P (V);
CREATE INDEX W20P_W ON W20P (W);
CREATE INDEX W20V_V ON W20V (V);
CREATE INDEX W200D_ID ON W200D (ID);
CREATE INDEX W200D_V ON W200D (V);
CREATE INDEX W200D_W ON W200D (W);
CREATE INDEX W200P_V ON W200P (V);
CREATE INDEX W200P_W ON W200P (W);
CREATE INDEX W200V_V ON W200V (V);
CREATE INDEX W2000D_ID ON W2000D (ID);
CREATE INDEX W2000D_V ON W2000D (V);
CREATE INDEX W2000D_W ON W2000D (W);
CREATE INDEX W2000P_V ON W2000P (V);
CREATE INDEX W2000P_W ON W2000P (W);
CREATE INDEX W2000V_V ON W2000V (V);
COMMIT;
CREATE TABLE C1C (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C1Q (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C1R (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C1D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C1X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C5C (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C5Q (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C5R (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C5D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C5X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C20C (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C20Q (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C20R (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C20D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C20X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C200C (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C200Q (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C200R (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C200D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C200X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C2000C (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C2000Q (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C2000R (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE E200R (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE TA50 (ID INTEGER NOT NULL, S SMALLINT, B BIGINT, D DOUBLE PRECISION, DT DATE, TS TIMESTAMP, C3 CHAR(3), V5 VARCHAR(5), V12 VARCHAR(12));
CREATE TABLE TB200 (ID INTEGER NOT NULL, K INTEGER, S SMALLINT, B BIGINT, C1 CHAR(1), V3 VARCHAR(3), N NUMERIC(9,2), T TIME);
CREATE TABLE TC20 (ID INTEGER NOT NULL, K INTEGER, S SMALLINT, C2 CHAR(2), V7 VARCHAR(7), D DOUBLE PRECISION);
CREATE TABLE VT10 (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE VT200 (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE VT2000 (ID INTEGER NOT NULL, V INTEGER);
CREATE TABLE C2000D (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
CREATE TABLE C2000X (ID INTEGER NOT NULL, V INTEGER, W INTEGER);
COMMIT;
INSERT INTO C1C SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO C1Q SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO C1R SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO C1D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO C1X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 1) G(X);
INSERT INTO C5C SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO C5Q SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO C5R SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO C5D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO C5X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 5) G(X);
INSERT INTO C20C SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO C20Q SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO C20R SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO C20D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO C20X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 20) G(X);
INSERT INTO C200C SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO C200Q SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO C200R SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO C200D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO C200X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO C2000C SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO C2000Q SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO C2000R SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO C2000D SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO C2000X SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 2000) G(X);
INSERT INTO E200R SELECT X, MOD(X, 7), MOD(X, 13) FROM GENERATE_SERIES(1, 200) G(X);
INSERT INTO TA50 SELECT X, MOD(X,7), X*1000, X/3.0, DATE '2026-01-01' + X, TIMESTAMP '2026-01-01 00:00:00' + X, 'a'||MOD(X,9), 'v'||X, 'long'||X FROM GENERATE_SERIES(1,50) G(X);
INSERT INTO TB200 SELECT X, MOD(X,50)+1, MOD(X,11), X*7, 'c', 'w'||MOD(X,9), X/4.0, TIME '10:00:00' FROM GENERATE_SERIES(1,200) G(X);
INSERT INTO TC20 SELECT X, MOD(X,50)+1, MOD(X,5), 'z'||MOD(X,9), 'q'||X, X*1.5 FROM GENERATE_SERIES(1,20) G(X);
INSERT INTO VT10 SELECT X, MOD(X,7) FROM GENERATE_SERIES(1,10) G(X);
INSERT INTO VT200 SELECT X, MOD(X,7) FROM GENERATE_SERIES(1,200) G(X);
INSERT INTO VT2000 SELECT X, MOD(X,7) FROM GENERATE_SERIES(1,2000) G(X);
COMMIT;
CREATE INDEX C1C_IV ON C1C (ID, V);
CREATE UNIQUE INDEX C1Q_IV ON C1Q (ID, V);
CREATE INDEX C1R_VI ON C1R (V, ID);
CREATE INDEX C1D_ID ON C1D (ID);
CREATE INDEX C5C_IV ON C5C (ID, V);
CREATE UNIQUE INDEX C5Q_IV ON C5Q (ID, V);
CREATE INDEX C5R_VI ON C5R (V, ID);
CREATE INDEX C5D_ID ON C5D (ID);
CREATE INDEX C20C_IV ON C20C (ID, V);
CREATE UNIQUE INDEX C20Q_IV ON C20Q (ID, V);
CREATE INDEX C20R_VI ON C20R (V, ID);
CREATE INDEX C20D_ID ON C20D (ID);
CREATE INDEX C200C_IV ON C200C (ID, V);
CREATE UNIQUE INDEX C200Q_IV ON C200Q (ID, V);
CREATE INDEX C200R_VI ON C200R (V, ID);
CREATE INDEX C200D_ID ON C200D (ID);
CREATE INDEX C2000C_IV ON C2000C (ID, V);
CREATE UNIQUE INDEX C2000Q_IV ON C2000Q (ID, V);
CREATE INDEX C2000R_VI ON C2000R (V, ID);
CREATE INDEX C2000D_ID ON C2000D (ID);
CREATE INDEX E200R_VI ON E200R (V, ID);
CREATE DESCENDING INDEX E200R_VD ON E200R (V);
CREATE UNIQUE INDEX TA50_ID ON TA50 (ID);
CREATE INDEX TB200_K ON TB200 (K);
CREATE INDEX TC20_K ON TC20 (K);
CREATE UNIQUE INDEX VT10_ID ON VT10 (ID);
CREATE UNIQUE INDEX VT200_ID ON VT200 (ID);
CREATE INDEX VT2000_ID ON VT2000 (ID);
CREATE VIEW VV200 AS SELECT ID, V FROM VT200;
CREATE VIEW VV2000W AS SELECT ID, V FROM VT2000 WHERE V < 5;
CREATE VIEW VVJ AS SELECT A.ID, B.V FROM VT10 A JOIN VT200 B ON B.ID = A.ID;
COMMIT;
EOF

cat > "$T/q.txt" <<'EOF'
select count(*) from t100n a0 join t10n a1 on a1.id = a0.id join t1000u a2 on a2.id = a1.id
select count(*) from t1x a0 join t1000n a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id
select count(*) from t3000x a0 join t10x a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id
select count(*) from t50n a0 join t10x a1 on a1.id = a0.id join t3000x a2 on a2.id = a1.id
select count(*) from t10n a0 join t3000u a1 on a1.id = a0.id join t1000n a2 on a2.id = a1.id
select count(*) from t100u a0 join t1000x a1 on a1.id = a0.id join t3000x a2 on a2.id = a0.id
select count(*) from t1000u a0 join t3000x a1 on a1.id = a0.id join t3000u a2 on a2.id = a1.id
select count(*) from t1x a0 join t10x a1 on a1.id = a0.id join t10n a2 on a2.id = a1.id
select count(*) from t3000n a0 join t1n a1 on a1.id = a0.id join t1000x a2 on a2.id = a0.id
select count(*) from t10u a0 join t100n a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id
select count(*) from t3000u a0 join t10u a1 on a1.id = a0.id join t3000n a2 on a2.id = a0.id
select count(*) from t50u a0 join t3000n a1 on a1.id = a0.id join t100x a2 on a2.id = a1.id
select count(*) from t50u a0 join t50n a1 on a1.id = a0.id join t1000u a2 on a2.id = a1.id
select count(*) from t100x a0 join t3000x a1 on a1.id = a0.id join t1x a2 on a2.id = a1.id
select count(*) from t1000u a0 join t50u a1 on a1.id = a0.id join t3000u a2 on a2.id = a1.id
select count(*) from t1000x a0 join t10n a1 on a1.id = a0.id join t3000u a2 on a2.id = a0.id
select count(*) from t50u a0 join t100u a1 on a1.id = a0.id join t50n a2 on a2.id = a0.id
select count(*) from t10x a0 join t1u a1 on a1.id = a0.id join t10n a2 on a2.id = a1.id
select count(*) from t50x a0 join t1n a1 on a1.id = a0.id join t10u a2 on a2.id = a0.id
select count(*) from t3000n a0 join t50x a1 on a1.id = a0.id join t50u a2 on a2.id = a0.id
select count(*) from t10u a0 join t10n a1 on a1.id = a0.id join t100x a2 on a2.id = a1.id
select count(*) from t100n a0 join t1000n a1 on a1.id = a0.id join t50u a2 on a2.id = a0.id
select count(*) from t10u a0 join t50n a1 on a1.id = a0.id join t3000x a2 on a2.id = a1.id
select count(*) from t1x a0 join t50x a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id
select count(*) from t1u a0 join t100n a1 on a1.id = a0.id join t1000n a2 on a2.id = a0.id
select count(*) from t100u a0 join t1000x a1 on a1.id = a0.id join t10x a2 on a2.id = a0.id
select count(*) from t3000u a0 join t1000u a1 on a1.id = a0.id join t100u a2 on a2.id = a1.id
select count(*) from t10x a0 join t1n a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id
select count(*) from t100x a0 join t100n a1 on a1.id = a0.id join t3000n a2 on a2.id = a1.id
select count(*) from t50n a0 join t3000n a1 on a1.id = a0.id join t1u a2 on a2.id = a1.id
select count(*) from t1000u a0 join t100n a1 on a1.id = a0.id join t3000u a2 on a2.id = a1.id
select count(*) from t100x a0 join t10u a1 on a1.id = a0.id join t1000u a2 on a2.id = a0.id
select count(*) from t3000u a0 join t50x a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id
select count(*) from t10n a0 join t100n a1 on a1.id = a0.id join t50x a2 on a2.id = a0.id
select count(*) from t1000x a0 join t3000x a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id
select count(*) from t1x a0 join t3000x a1 on a1.id = a0.id join t10n a2 on a2.id = a0.id
select count(*) from t3000u a0 join t1000x a1 on a1.id = a0.id join t1000u a2 on a2.id = a0.id
select count(*) from t50u a0 join t1u a1 on a1.id = a0.id join t100u a2 on a2.id = a0.id
select count(*) from t100u a0 join t10n a1 on a1.id = a0.id join t50n a2 on a2.id = a0.id
select count(*) from t1000n a0 join t1000x a1 on a1.id = a0.id join t10n a2 on a2.id = a0.id
select count(*) from t50n a0 join t100u a1 on a1.id = a0.id join t3000u a2 on a2.id = a0.id
select count(*) from t10n a0 join t50u a1 on a1.id = a0.id join t50n a2 on a2.id = a1.id
select count(*) from t3000n a0 join t50u a1 on a1.id = a0.id join t1000u a2 on a2.id = a0.id
select count(*) from t1000x a0 join t1000n a1 on a1.id = a0.id join t100u a2 on a2.id = a1.id
select count(*) from t10u a0 join t50n a1 on a1.id = a0.id join t10n a2 on a2.id = a1.id
select count(*) from t50x a0 join t3000n a1 on a1.id = a0.id join t1000n a2 on a2.id = a1.id
select count(*) from t100n a0 join t50n a1 on a1.id = a0.id join t3000u a2 on a2.id = a1.id
select count(*) from t50n a0 join t1000n a1 on a1.id = a0.id join t100x a2 on a2.id = a1.id
select count(*) from t3000u a0 join t50u a1 on a1.id = a0.id join t100u a2 on a2.id = a1.id
select count(*) from t10n a0 join t1000u a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id
select count(*) from t100n a0 join t50u a1 on a1.id = a0.id join t10x a2 on a2.id = a0.id
select count(*) from t100x a0 join t1000n a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id
select count(*) from t100x a0 join t3000u a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id
select count(*) from t100x a0 join t50x a1 on a1.id = a0.id join t100n a2 on a2.id = a1.id
select count(*) from t50x a0 join t1000n a1 on a1.id = a0.id join t3000u a2 on a2.id = a1.id
select count(*) from t1000u a0 join t10x a1 on a1.id = a0.id join t50n a2 on a2.id = a1.id join t50u a3 on a3.id = a2.id
select count(*) from t10x a0 join t50n a1 on a1.id = a0.id join t10n a2 on a2.id = a0.id join t50u a3 on a3.id = a0.id
select count(*) from t50n a0 join t10n a1 on a1.id = a0.id join t100u a2 on a2.id = a1.id join t1000x a3 on a3.id = a2.id
select count(*) from t50n a0 join t1000x a1 on a1.id = a0.id join t100x a2 on a2.id = a0.id join t1u a3 on a3.id = a0.id
select count(*) from t100x a0 join t100n a1 on a1.id = a0.id join t10n a2 on a2.id = a1.id join t1u a3 on a3.id = a2.id
select count(*) from t3000x a0 join t3000u a1 on a1.id = a0.id join t1x a2 on a2.id = a1.id join t50u a3 on a3.id = a2.id
select count(*) from t1000n a0 join t3000x a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id join t3000n a3 on a3.id = a0.id
select count(*) from t10n a0 join t1u a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id join t50x a3 on a3.id = a2.id
select count(*) from t100u a0 join t10n a1 on a1.id = a0.id join t1n a2 on a2.id = a0.id join t1000x a3 on a3.id = a0.id
select count(*) from t1000u a0 join t100x a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id join t1x a3 on a3.id = a2.id
select count(*) from t100x a0 join t1000x a1 on a1.id = a0.id join t3000n a2 on a2.id = a1.id join t1x a3 on a3.id = a2.id
select count(*) from t1x a0 join t1000x a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id join t1u a3 on a3.id = a2.id
select count(*) from t50n a0 join t1x a1 on a1.id = a0.id join t100x a2 on a2.id = a0.id join t100u a3 on a3.id = a0.id
select count(*) from t50u a0 join t10x a1 on a1.id = a0.id join t1000u a2 on a2.id = a0.id join t1x a3 on a3.id = a0.id
select count(*) from t100x a0 join t50x a1 on a1.id = a0.id join t1000u a2 on a2.id = a1.id join t10x a3 on a3.id = a2.id
select count(*) from t50n a0 join t10n a1 on a1.id = a0.id join t100u a2 on a2.id = a0.id join t3000u a3 on a3.id = a0.id
select count(*) from t100u a0 join t10u a1 on a1.id = a0.id join t100x a2 on a2.id = a1.id join t50x a3 on a3.id = a2.id
select count(*) from t50x a0 join t1000u a1 on a1.id = a0.id join t3000x a2 on a2.id = a1.id join t1u a3 on a3.id = a2.id
select count(*) from t10x a0 join t1n a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id join t1u a3 on a3.id = a2.id
select count(*) from t1000x a0 join t1x a1 on a1.id = a0.id join t3000x a2 on a2.id = a1.id join t3000n a3 on a3.id = a2.id
select count(*) from t200n a0 join t20v a1 on a1.id = a0.v join t200u a2 on a2.v = a1.v join t200v a3 on a3.id = a0.id
select count(*) from t200v a0 join t1v a1 on a1.id = a0.id join t200u a2 on a2.id = a0.v join t1x a3 on a3.id = a1.v
select count(*) from t20x a0 join t20u a1 on a1.id = a0.id join t2000v a2 on a2.v = a0.id
select count(*) from t2000x a0 join t1u a1 on a1.id = a0.id join t20n a2 on a2.id = a1.id
select count(*) from t200v a0 join t2000u a1 on a1.v = a0.id join t1x a2 on a2.v = a1.id
select count(*) from t0n a0 join t200u a1 on a1.v = a0.v join t5u a2 on a2.id = a1.id
select count(*) from t1n a0 join t5n a1 on a1.id = a0.id join t5x a2 on a2.id = a0.id
select count(*) from t200v a0 join t0u a1 on a1.id = a0.v join t200x a2 on a2.v = a0.id join t2000n a3 on a3.id = a0.v
select count(*) from t5u a0 join t0u a1 on a1.v = a0.v join t5x a2 on a2.v = a0.id join t5n a3 on a3.v = a1.id
select count(*) from t20v a0 join t20x a1 on a1.id = a0.id join t5u a2 on a2.v = a1.id
select count(*) from t5x a0 join t0v a1 on a1.id = a0.v join t2000n a2 on a2.id = a0.v join t1v a3 on a3.id = a2.id join t20x a4 on a4.id = a1.id
select count(*) from t1x a0 join t20u a1 on a1.v = a0.id join t0v a2 on a2.v = a1.id
select count(*) from t1u a0 join t200u a1 on a1.id = a0.v join t2000x a2 on a2.id = a0.id join t2000n a3 on a3.v = a2.id
select count(*) from t0v a0 join t2000v a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id join t200n a3 on a3.id = a1.id
select count(*) from t0x a0 join t20x a1 on a1.v = a0.v join t2000x a2 on a2.v = a1.id join t200v a3 on a3.v = a2.id
select count(*) from t1u a0 join t2000x a1 on a1.id = a0.id join t0v a2 on a2.id = a1.v
select count(*) from t0x a0 join t1v a1 on a1.id = a0.v join t1n a2 on a2.v = a0.id
select count(*) from t20v a0 join t5x a1 on a1.v = a0.id join t2000x a2 on a2.v = a0.id join t20u a3 on a3.id = a1.v
select count(*) from t0x a0 join t0u a1 on a1.id = a0.id join t5x a2 on a2.id = a1.id join t2000u a3 on a3.id = a2.v
select count(*) from t2000u a0 join t20u a1 on a1.id = a0.id join t0u a2 on a2.id = a1.v
select count(*) from t2000u a0 join t5u a1 on a1.id = a0.id join t200n a2 on a2.v = a0.id join t5n a3 on a3.id = a2.id
select count(*) from t0n a0 join t5x a1 on a1.id = a0.id join t200u a2 on a2.id = a1.v
select count(*) from t1v a0 join t1x a1 on a1.v = a0.id join t200u a2 on a2.id = a0.id
select count(*) from t1v a0 join t20v a1 on a1.id = a0.id join t20n a2 on a2.id = a1.v join t2000x a3 on a3.id = a2.id
select count(*) from t20x a0 join t2000x a1 on a1.id = a0.id join t2000v a2 on a2.id = a0.v
select count(*) from t20u a0 join t200n a1 on a1.id = a0.id join t1u a2 on a2.id = a1.id
select count(*) from t0v a0 join t0u a1 on a1.id = a0.v join t2000u a2 on a2.id = a1.v
select count(*) from t0u a0 join t20u a1 on a1.v = a0.v join t0v a2 on a2.v = a0.id
select count(*) from t1v a0 join t1n a1 on a1.v = a0.id join t5x a2 on a2.v = a1.v
select count(*) from t0n a0 join t2000n a1 on a1.id = a0.id join t1x a2 on a2.id = a1.v
select count(*) from t0x a0 join t20x a1 on a1.v = a0.v join t2000v a2 on a2.id = a1.id join t20v a3 on a3.id = a1.v
select count(*) from t1u a0 join t0x a1 on a1.v = a0.id join t2000n a2 on a2.id = a0.v join t20u a3 on a3.id = a2.id join t20v a4 on a4.v = a2.id
select count(*) from t2000u a0 join t5v a1 on a1.id = a0.v join t20v a2 on a2.id = a0.v join t20u a3 on a3.v = a2.id join t0v a4 on a4.id = a1.id
select count(*) from t0u a0 join t2000x a1 on a1.id = a0.v join t20u a2 on a2.id = a0.id join t200x a3 on a3.id = a0.id
select count(*) from t2000v a0 join t5v a1 on a1.id = a0.id join t0v a2 on a2.v = a1.id join t5x a3 on a3.v = a0.v
select count(*) from t20u a0 join t200x a1 on a1.id = a0.id join t200v a2 on a2.id = a1.id join t2000u a3 on a3.id = a2.id join t0u a4 on a4.id = a3.id
select count(*) from t200u a0 join t5v a1 on a1.id = a0.id join t20n a2 on a2.id = a0.v
select count(*) from t20n a0 join t200v a1 on a1.v = a0.id join t1n a2 on a2.id = a0.v join t1x a3 on a3.id = a0.v
select count(*) from t5v a0 join t20x a1 on a1.id = a0.id join t1u a2 on a2.v = a1.id
select count(*) from t1u a0 join t5v a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.v join t20v a3 on a3.id = a2.id join t20n a4 on a4.v = a1.id
select count(*) from t200x a0 join t200v a1 on a1.id = a0.v join t5n a2 on a2.id = a0.id
select count(*) from t200u a0 join t2000u a1 on a1.v = a0.id join t2000n a2 on a2.v = a0.id
select count(*) from t0u a0 join t200x a1 on a1.v = a0.id join t20x a2 on a2.id = a0.id join t20n a3 on a3.v = a0.v
select count(*) from t0n a0 join t5v a1 on a1.v = a0.id join t20n a2 on a2.id = a0.id join t20v a3 on a3.id = a2.id
select count(*) from t0n a0 join t1n a1 on a1.v = a0.id join t20u a2 on a2.id = a0.id
select count(*) from t20u a0 join t20n a1 on a1.id = a0.id join t0v a2 on a2.v = a0.id join t0n a3 on a3.id = a2.v
select count(*) from t1u a0 join t200u a1 on a1.id = a0.id join t200x a2 on a2.id = a1.id
select count(*) from t1u a0 join t0n a1 on a1.v = a0.id join t0u a2 on a2.v = a1.v
select count(*) from t20x a0 join t2000v a1 on a1.id = a0.id join t5u a2 on a2.id = a0.id
select count(*) from t200v a0 join t5n a1 on a1.id = a0.id join t20x a2 on a2.id = a0.id join t2000x a3 on a3.id = a1.v
select count(*) from t20v a0 join t20u a1 on a1.id = a0.id join t0n a2 on a2.id = a1.id join t1u a3 on a3.v = a0.id
select count(*) from t0u a0 join t5v a1 on a1.v = a0.id join t2000v a2 on a2.id = a0.id
select count(*) from t1n a0 join t200u a1 on a1.id = a0.v join t2000x a2 on a2.id = a1.id join t1u a3 on a3.v = a2.id join t0v a4 on a4.id = a0.v
select count(*) from t5n a0 join t1x a1 on a1.v = a0.v join t2000u a2 on a2.id = a0.v join t1n a3 on a3.id = a1.id join t0u a4 on a4.id = a3.v
select count(*) from t2000x a0 join t200x a1 on a1.v = a0.v join t20n a2 on a2.v = a0.id join t1u a3 on a3.id = a0.id
select count(*) from t200n a0 join t0n a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id
select count(*) from t0u a0 join t1n a1 on a1.v = a0.id join t200n a2 on a2.id = a1.id
select count(*) from t1x a0 join t5v a1 on a1.v = a0.v join t20u a2 on a2.id = a1.v
select count(*) from t20u a0 join t200u a1 on a1.id = a0.id join t0n a2 on a2.id = a0.id
select count(*) from t5x a0 join t20v a1 on a1.v = a0.v join t2000v a2 on a2.id = a0.v join t2000u a3 on a3.v = a2.id
select count(*) from t2000x a0 join t20x a1 on a1.id = a0.id join t200n a2 on a2.id = a1.id
select count(*) from t5u a0 join t2000u a1 on a1.v = a0.id join t1x a2 on a2.id = a1.id join t0v a3 on a3.id = a1.v
select count(*) from t2000u a0 join t1v a1 on a1.v = a0.id join t200n a2 on a2.id = a1.id
select count(*) from t200x a0 join t5x a1 on a1.id = a0.id join t5n a2 on a2.v = a0.v
select count(*) from t5n a0 join t0v a1 on a1.id = a0.id join t2000n a2 on a2.id = a1.v
select count(*) from t20u a0 join t20n a1 on a1.id = a0.v join t5u a2 on a2.v = a0.v
select count(*) from t20n a0 join t1x a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id join t200n a3 on a3.id = a2.v
select count(*) from t0x a0 join t5n a1 on a1.id = a0.v join t200u a2 on a2.id = a0.v join t200v a3 on a3.v = a0.v
select count(*) from t200x a0 join t2000v a1 on a1.id = a0.id join t0x a2 on a2.v = a0.v join t20n a3 on a3.id = a2.id
select count(*) from t20x a0 join t1v a1 on a1.v = a0.v join t2000u a2 on a2.id = a0.v
select count(*) from t5v a0 join t20u a1 on a1.v = a0.id join t1x a2 on a2.id = a0.id join t2000n a3 on a3.id = a1.v
select count(*) from t20n a0 join t2000u a1 on a1.id = a0.id join t5x a2 on a2.id = a0.id
select count(*) from t200x a0 join t2000n a1 on a1.v = a0.id join t1v a2 on a2.id = a1.v
select count(*) from t20n a0 join t20u a1 on a1.id = a0.id join t1v a2 on a2.v = a1.id
select count(*) from t20x a0 join t2000v a1 on a1.id = a0.v join t20u a2 on a2.id = a1.v
select count(*) from t1u a0 join t0n a1 on a1.v = a0.id join t2000v a2 on a2.id = a1.id join t5x a3 on a3.id = a1.id
select count(*) from t0x a0 join t1x a1 on a1.id = a0.v join t5x a2 on a2.v = a1.id
select count(*) from t200n a0 join t2000n a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.v
select count(*) from t200v a0 join t0x a1 on a1.id = a0.id join t1v a2 on a2.id = a0.v
select count(*) from t200n a0 join t0v a1 on a1.id = a0.id join t1u a2 on a2.v = a0.id
select count(*) from t2000n a0 join t0v a1 on a1.id = a0.id join t0u a2 on a2.id = a0.id join t5x a3 on a3.id = a1.id
select count(*) from t1n a0 join t1x a1 on a1.v = a0.v join t2000n a2 on a2.v = a1.id
select count(*) from t5x a0 join t2000n a1 on a1.id = a0.id join t0v a2 on a2.v = a1.id
select count(*) from t2000v a0 join t5v a1 on a1.id = a0.id join t0n a2 on a2.v = a0.v
select count(*) from t0u a0 join t0v a1 on a1.id = a0.id join t5n a2 on a2.id = a0.id
select count(*) from t2000u a0 join t0v a1 on a1.id = a0.id join t20v a2 on a2.id = a0.id join t0u a3 on a3.id = a1.v
select count(*) from t5v a0 join t1x a1 on a1.v = a0.id join t200n a2 on a2.v = a1.id join t200v a3 on a3.v = a2.id join t20u a4 on a4.id = a2.v
select count(*) from t20v a0 join t0n a1 on a1.id = a0.v join t0v a2 on a2.id = a1.id join t5u a3 on a3.v = a0.v
select count(*) from t2000n a0 join t1x a1 on a1.id = a0.id join t2000x a2 on a2.id = a0.id
select count(*) from t0n a0 join t20n a1 on a1.id = a0.v join t20u a2 on a2.id = a1.id join t0u a3 on a3.id = a2.id join t200v a4 on a4.id = a0.id
select count(*) from t5n a0 join t200n a1 on a1.id = a0.id join t200v a2 on a2.id = a1.id
select count(*) from t200u a0 join t2000u a1 on a1.id = a0.id join t200n a2 on a2.id = a0.id
select count(*) from t5v a0 join t5u a1 on a1.id = a0.id join t2000u a2 on a2.id = a1.id join t0n a3 on a3.id = a0.id join t2000v a4 on a4.id = a0.id
select count(*) from t2000x a0 join t20v a1 on a1.id = a0.v join t200x a2 on a2.v = a1.id join t0x a3 on a3.id = a2.id
select count(*) from t5v a0 join t1v a1 on a1.id = a0.v join t200x a2 on a2.id = a0.v join t0u a3 on a3.v = a1.v
select count(*) from t200x a0 join t20u a1 on a1.id = a0.id join t1x a2 on a2.id = a1.id
select count(*) from t2000x a0 join t200u a1 on a1.v = a0.id join t0u a2 on a2.id = a1.id
select count(*) from t200n a0 join t200u a1 on a1.v = a0.id join t0u a2 on a2.id = a0.v join t5x a3 on a3.id = a2.id
select count(*) from t1v a0 join t20x a1 on a1.id = a0.id join t2000v a2 on a2.v = a1.v
select count(*) from t20x a0 join t5x a1 on a1.id = a0.v join t0n a2 on a2.v = a0.v
select count(*) from t2000n a0 join t5v a1 on a1.v = a0.id join t0n a2 on a2.id = a1.id join t20v a3 on a3.id = a0.id join t5n a4 on a4.id = a2.id
select count(*) from t20v a0 join t200u a1 on a1.id = a0.id join t200v a2 on a2.id = a1.id join t200n a3 on a3.v = a0.id
select count(*) from t5n a0 join t0n a1 on a1.v = a0.id join t200u a2 on a2.id = a0.id join t5x a3 on a3.v = a2.id
select count(*) from t200n a0 join t200u a1 on a1.id = a0.id join t0x a2 on a2.id = a0.id
select count(*) from t20u a0 join t2000n a1 on a1.v = a0.v join t5u a2 on a2.id = a0.id
select count(*) from t200x a0 join t5x a1 on a1.id = a0.id join t200n a2 on a2.id = a0.v
select count(*) from t2000x a0 join t1n a1 on a1.id = a0.id join t5x a2 on a2.id = a1.v join t0n a3 on a3.id = a0.id
select count(*) from t0x a0 join t20u a1 on a1.id = a0.v join t0u a2 on a2.id = a0.id join t20x a3 on a3.id = a0.v
select count(*) from t0x a0 join t2000x a1 on a1.v = a0.v join t20n a2 on a2.id = a1.id join t2000n a3 on a3.id = a2.v
select count(*) from t2000v a0 join t200x a1 on a1.id = a0.id join t1v a2 on a2.v = a1.id join t200n a3 on a3.id = a0.v
select count(*) from t1u a0 join t2000u a1 on a1.v = a0.id join t1v a2 on a2.id = a1.id join t200x a3 on a3.v = a2.id
select count(*) from t5x a0 join t1u a1 on a1.id = a0.id join t0v a2 on a2.id = a1.v join t200x a3 on a3.v = a2.id
select count(*) from t200n a0 join t1u a1 on a1.v = a0.id join t5x a2 on a2.id = a1.id
select count(*) from t5n a0 join t5x a1 on a1.id = a0.id join t20u a2 on a2.id = a1.id join t1v a3 on a3.id = a0.id join t2000x a4 on a4.v = a0.v
select count(*) from t20n a0 join t1v a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id
select count(*) from t1x a0 join t20v a1 on a1.id = a0.id join t0v a2 on a2.id = a0.id join t0x a3 on a3.id = a2.id join t200u a4 on a4.id = a1.id
select count(*) from t200v a0 join t0x a1 on a1.v = a0.id join t1n a2 on a2.v = a0.id
select count(*) from t200x a0 join t20x a1 on a1.id = a0.id join t5v a2 on a2.id = a1.id join t0n a3 on a3.v = a2.v
select count(*) from t2000u a0 join t0n a1 on a1.v = a0.id join t20x a2 on a2.v = a0.v join t1u a3 on a3.v = a1.v
select count(*) from t0v a0 join t1v a1 on a1.id = a0.id join t5x a2 on a2.id = a0.id join t5u a3 on a3.id = a0.id
select count(*) from t1u a0 join t5x a1 on a1.v = a0.v join t0v a2 on a2.id = a1.id join t1x a3 on a3.id = a0.id
select count(*) from t200x a0 join t20u a1 on a1.id = a0.id join t5v a2 on a2.id = a0.v join t1n a3 on a3.id = a0.id join t0x a4 on a4.id = a3.id
select count(*) from t0x a0 join t20v a1 on a1.id = a0.v join t5n a2 on a2.id = a1.id
select count(*) from t5n a0 join t5x a1 on a1.id = a0.v join t0u a2 on a2.id = a1.id join t20v a3 on a3.v = a1.id
select count(*) from t20x a0 join t0x a1 on a1.v = a0.v join t5x a2 on a2.v = a0.id join t20u a3 on a3.v = a1.v join t5u a4 on a4.v = a0.v
select count(*) from t0v a0 join t2000v a1 on a1.id = a0.v join t20x a2 on a2.id = a1.id where a0.id <= 5
select count(*) from t0x a0 join t20n a1 on a1.id = a0.id join t1n a2 on a2.id = a1.v where a0.v = 0 and a2.v >= 1 and a2.v between 2 and 5
select count(*) from t20n a0 join t0n a1 on a1.id = a0.id join t5v a2 on a2.id = a1.id join t2000x a3 on a3.id = a1.v where a3.v > 100 and a0.v > 2
select count(*) from t2000n a0 join t20n a1 on a1.id = a0.id join t0v a2 on a2.id = a1.id where a1.v > 2 and a1.v > 100
select count(*) from t2000x a0 join t2000n a1 on a1.id = a0.v join t2000u a2 on a2.id = a0.id where a2.v > 2
select count(*) from t20n a0 join t5n a1 on a1.id = a0.id join t1u a2 on a2.id = a1.id where a2.v >= 1 and a1.v = 3 and a0.v > 2
select count(*) from t1v a0 join t200n a1 on a1.v = a0.id join t20n a2 on a2.id = a1.id where a2.v <= 5
select count(*) from t0v a0 join t0u a1 on a1.v = a0.v join t200x a2 on a2.id = a1.id join t20n a3 on a3.v = a2.id join t0n a4 on a4.id = a2.id where a0.id > 100
select count(*) from t200u a0 join t1n a1 on a1.id = a0.id join t0n a2 on a2.id = a1.id join t1u a3 on a3.id = a1.id where a3.v > 2
select count(*) from t1u a0 join t2000u a1 on a1.id = a0.id join t1n a2 on a2.id = a0.id where a0.v = 3
select count(*) from t5v a0 join t2000x a1 on a1.id = a0.v join t1u a2 on a2.id = a1.id where a0.id >= 1
select count(*) from t20n a0 join t1x a1 on a1.id = a0.v join t5u a2 on a2.id = a0.v join t0u a3 on a3.id = a0.v where a3.v > 2
select count(*) from t0v a0 join t20x a1 on a1.v = a0.id join t20v a2 on a2.id = a0.v where a1.id > 100
select count(*) from t0x a0 join t200x a1 on a1.v = a0.id join t200n a2 on a2.id = a1.id where a2.v < 4
select count(*) from t20v a0 join t1u a1 on a1.id = a0.v join t20u a2 on a2.id = a1.id where a2.v = 0
select count(*) from t1x a0 join t5n a1 on a1.id = a0.id join t0u a2 on a2.id = a1.v join t20n a3 on a3.id = a2.id where a2.v = 3
select count(*) from t0u a0 join t1x a1 on a1.id = a0.id join t1u a2 on a2.id = a1.id join t2000v a3 on a3.v = a2.id where a0.v between 2 and 5 and a0.v = 3 and a3.id < 4
select count(*) from t1u a0 join t2000u a1 on a1.id = a0.v join t200n a2 on a2.id = a0.v where a2.v < 4 and a2.v = 3
select count(*) from t20x a0 join t2000v a1 on a1.v = a0.id join t20u a2 on a2.id = a0.id where a1.id = 0
select count(*) from t2000u a0 join t0x a1 on a1.id = a0.id join t200n a2 on a2.id = a1.v where a0.v > 100
select count(*) from t1x a0 join t200u a1 on a1.v = a0.id join t20x a2 on a2.id = a1.v where a0.v >= 1 and a2.v = 0
select count(*) from t5x a0 join t2000u a1 on a1.id = a0.id join t20v a2 on a2.v = a0.id where a0.v > 2
select count(*) from t20n a0 join t5u a1 on a1.id = a0.id join t5n a2 on a2.id = a1.id where a0.v = 0 and a0.v = 0 and a2.v < 4
select count(*) from t5n a0 join t2000v a1 on a1.v = a0.id join t20n a2 on a2.v = a0.id join t200n a3 on a3.id = a0.id where a3.v <= 5
select count(*) from t200u a0 join t1n a1 on a1.v = a0.id join t2000v a2 on a2.v = a1.id where a2.id <= 5
select count(*) from t0v a0 join t2000u a1 on a1.id = a0.id join t0u a2 on a2.v = a1.id where a1.v >= 1
select count(*) from t2000u a0 join t20n a1 on a1.id = a0.id join t0x a2 on a2.id = a0.id where a0.v = 0
select count(*) from t1u a0 join t0u a1 on a1.id = a0.id join t20u a2 on a2.v = a0.id where a1.v > 2
select count(*) from t1v a0 join t1n a1 on a1.v = a0.v join t200v a2 on a2.v = a1.v where a2.id > 2
select count(*) from t200n a0 join t1u a1 on a1.id = a0.id join t0u a2 on a2.id = a1.id where a2.v = 0
select count(*) from t200u a0 join t200x a1 on a1.id = a0.id join t1x a2 on a2.id = a1.id join t200n a3 on a3.id = a1.id where a0.v = 3 and a3.v = 0
select count(*) from t5x a0 join t0x a1 on a1.id = a0.id join t200v a2 on a2.v = a0.id where a2.id > 2
select count(*) from t20u a0 join t20x a1 on a1.id = a0.v join t2000u a2 on a2.id = a0.id where a2.v > 100
select count(*) from t200v a0 join t200u a1 on a1.id = a0.id join t0x a2 on a2.id = a0.v join t1n a3 on a3.id = a1.id where a2.v > 100
select count(*) from t0n a0 join t2000x a1 on a1.id = a0.id join t20n a2 on a2.id = a1.id join t1v a3 on a3.id = a1.id where a1.v <= 5
select count(*) from t20x a0 join t5v a1 on a1.id = a0.v join t5x a2 on a2.id = a0.v where a2.v > 100
select count(*) from t0v a0 join t200x a1 on a1.v = a0.id join t0x a2 on a2.v = a0.id join t20v a3 on a3.id = a1.v join t5x a4 on a4.v = a3.id where a1.id = 0
select count(*) from t0v a0 join t1x a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id where a1.v > 100
select count(*) from t200n a0 join t2000x a1 on a1.v = a0.id join t2000n a2 on a2.id = a1.id where a0.v = 3
select count(*) from t1v a0 join t1n a1 on a1.v = a0.v join t200u a2 on a2.id = a1.v where a2.v < 4
select count(*) from t2000u a0 join t5x a1 on a1.v = a0.id join t200v a2 on a2.v = a1.v where a0.v >= 1 and a1.id between 2 and 5 and a2.id < 4
select count(*) from t5n a0 join t1n a1 on a1.id = a0.id join t2000u a2 on a2.id = a1.id join t200v a3 on a3.v = a2.id where a2.v = 3 and a0.v between 2 and 5
select count(*) from t1n a0 join t5v a1 on a1.id = a0.id join t200n a2 on a2.id = a1.v join t1x a3 on a3.id = a1.id where a3.v > 100 and a0.v > 100 and a0.v <= 5 and a2.v = 3
select count(*) from t5v a0 join t1u a1 on a1.id = a0.id join t2000u a2 on a2.id = a1.id join t200v a3 on a3.id = a1.v join t200x a4 on a4.id = a0.id where a4.v < 4 and a2.v > 100
select count(*) from t2000n a0 join t1u a1 on a1.id = a0.id join t200u a2 on a2.id = a0.v join t2000x a3 on a3.v = a0.id join t1v a4 on a4.id = a0.id where a1.v <= 5
select count(*) from t20v a0 join t1n a1 on a1.id = a0.v join t200v a2 on a2.id = a0.v join t1u a3 on a3.v = a1.id where a1.v > 100
select count(*) from t2000n a0 join t0u a1 on a1.id = a0.id join t5u a2 on a2.id = a1.v where a0.v = 0 and a2.v between 2 and 5
select count(*) from t0x a0 join t1u a1 on a1.id = a0.id join t2000u a2 on a2.id = a1.v join t200u a3 on a3.id = a0.v where a3.v < 4
select count(*) from t20u a0 join t0u a1 on a1.id = a0.id join t2000u a2 on a2.id = a0.id join t1v a3 on a3.id = a0.id where a2.v = 0 and a1.v < 4 and a1.v <= 5
select count(*) from t5x a0 join t1v a1 on a1.id = a0.id join t2000x a2 on a2.id = a1.id where a2.v between 2 and 5 and a0.v > 2
select count(*) from t2000v a0 join t200u a1 on a1.id = a0.v join t200v a2 on a2.id = a1.v join t5n a3 on a3.v = a2.id where a0.id > 100 and a0.id < 4
select count(*) from t0x a0 join t5n a1 on a1.v = a0.id join t20v a2 on a2.v = a0.id where a2.id = 0
select count(*) from t200x a0 join t2000v a1 on a1.v = a0.v join t1n a2 on a2.id = a1.id join t200n a3 on a3.id = a0.id where a3.v = 0
select count(*) from t0n a0 join t5n a1 on a1.id = a0.id join t200n a2 on a2.id = a0.id where a1.v > 2
select count(*) from t20v a0 join t200n a1 on a1.v = a0.v join t5n a2 on a2.v = a1.v where a0.id >= 1
select count(*) from t1x a0 join t20x a1 on a1.v = a0.id join t20v a2 on a2.v = a1.v where a0.v < 4 and a0.v = 0
select count(*) from t2000n a0 join t20n a1 on a1.id = a0.id join t0v a2 on a2.id = a0.id join t2000u a3 on a3.v = a0.id where a0.v >= 1
select count(*) from t20v a0 join t2000x a1 on a1.v = a0.id join t20x a2 on a2.id = a0.v where a2.v <= 5
select count(*) from t1n a0 join t0u a1 on a1.id = a0.v join t2000v a2 on a2.id = a0.v join t5u a3 on a3.id = a0.id where a3.v between 2 and 5 and a1.v > 100
select count(*) from t20u a0 join t1n a1 on a1.id = a0.id join t2000u a2 on a2.id = a1.id join t0u a3 on a3.id = a2.id where a0.v between 2 and 5 and a2.v between 2 and 5 and a3.v = 3
select count(*) from t200u a0 join t20v a1 on a1.v = a0.id join t1u a2 on a2.id = a1.v where a0.v > 2 and a2.v = 0 and a1.id >= 1
select count(*) from t5x a0 join t200x a1 on a1.id = a0.id join t0n a2 on a2.v = a0.id join t0v a3 on a3.v = a1.id join t1v a4 on a4.id = a1.id where a1.v <= 5
select count(*) from t2000v a0 join t1v a1 on a1.id = a0.v join t20x a2 on a2.id = a1.v where a0.id = 3 and a2.v < 4
select count(*) from t0x a0 join t20u a1 on a1.id = a0.id join t2000u a2 on a2.id = a0.id where a1.v > 2 and a1.v > 2 and a0.v between 2 and 5 and a0.v between 2 and 5 and a2.v > 100
select count(*) from t20n a0 join t1x a1 on a1.v = a0.id join t5v a2 on a2.id = a0.id join t2000n a3 on a3.v = a2.v where a0.v between 2 and 5
select count(*) from t5u a0 join t200u a1 on a1.v = a0.id join t20u a2 on a2.id = a0.id where a0.v = 3
select count(*) from t2000x a0 join t200x a1 on a1.id = a0.id join t1v a2 on a2.id = a0.id join t2000v a3 on a3.id = a1.v where a0.v > 2
select count(*) from t2000n a0 join t2000v a1 on a1.id = a0.id join t200v a2 on a2.v = a1.id where a2.id >= 1
select count(*) from t5n a0 join t20u a1 on a1.id = a0.id join t0n a2 on a2.id = a0.id where a0.v <= 5
select count(*) from t200u a0 join t5u a1 on a1.id = a0.id join t5n a2 on a2.id = a1.id join t200n a3 on a3.id = a2.v where a1.v <= 5
select count(*) from t0x a0 join t5n a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id where a1.v < 4
select count(*) from t5v a0 join t20v a1 on a1.v = a0.id join t200x a2 on a2.id = a1.v join t0u a3 on a3.id = a1.v join t2000u a4 on a4.id = a3.v where a4.v <= 5 and a1.id < 4
select count(*) from t0n a0 join t0u a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id join t20u a3 on a3.id = a1.v where a2.v <= 5 and a0.v < 4
select count(*) from t200x a0 join t2000x a1 on a1.id = a0.id join t20x a2 on a2.id = a1.id where a1.v > 2 and a2.v <= 5
select count(*) from t2000v a0 join t0u a1 on a1.v = a0.id join t200v a2 on a2.id = a1.id join t5u a3 on a3.id = a2.id where a3.v <= 5 and a3.v > 100
select count(*) from t200v a0 join t2000v a1 on a1.v = a0.v join t5n a2 on a2.id = a0.id join t2000n a3 on a3.id = a1.v where a3.v < 4
select count(*) from t5x a0 join t20u a1 on a1.id = a0.id join t20x a2 on a2.v = a1.id where a0.v > 100 and a1.v between 2 and 5 and a2.id = 0
select count(*) from t200u a0 join t1n a1 on a1.id = a0.id join t1v a2 on a2.id = a0.v where a1.v >= 1
select count(*) from t5v a0 join t1u a1 on a1.id = a0.id join t0v a2 on a2.id = a0.id join t2000x a3 on a3.id = a1.id join t20n a4 on a4.id = a3.id where a4.v > 100 and a4.v = 3
select count(*) from t1v a0 join t1u a1 on a1.id = a0.v join t0x a2 on a2.id = a1.v where a0.id = 3
select count(*) from t200n a0 join t5n a1 on a1.v = a0.id join t20x a2 on a2.v = a0.id join t0x a3 on a3.id = a1.v where a3.v between 2 and 5 and a0.v = 0 and a0.v > 100
select count(*) from t1v a0 join t5v a1 on a1.id = a0.v join t200x a2 on a2.id = a1.v join t2000n a3 on a3.v = a1.id where a0.id = 0
select count(*) from t1x a0 join t20n a1 on a1.id = a0.id join t2000n a2 on a2.v = a0.id join t200v a3 on a3.v = a1.id where a1.v = 3
select count(*) from t2000v a0 join t200u a1 on a1.id = a0.v join t2000n a2 on a2.id = a0.v join t0x a3 on a3.v = a2.v where a0.id > 100
select count(*) from t0v a0 join t5x a1 on a1.id = a0.id join t2000n a2 on a2.id = a1.id where a2.v = 0 and a2.v = 0
select count(*) from t2000n a0 join t5x a1 on a1.id = a0.v join t2000v a2 on a2.v = a1.id where a1.v = 3 and a2.id < 4 and a2.id < 4
select count(*) from t2000v a0 join t200u a1 on a1.id = a0.v join t0x a2 on a2.v = a0.v join t2000x a3 on a3.id = a2.v where a2.id >= 1 and a1.v between 2 and 5
select count(*) from t0n a0 join t200v a1 on a1.v = a0.id join t2000v a2 on a2.v = a1.v join t20v a3 on a3.id = a0.id where a0.v > 100 and a0.v between 2 and 5 and a2.id <= 5 and a1.id = 3
select count(*) from t200v a0 join t1u a1 on a1.id = a0.id join t2000n a2 on a2.id = a1.id where a2.v <= 5
select count(*) from t200x a0 join t5n a1 on a1.id = a0.id join t2000n a2 on a2.id = a0.id join t20x a3 on a3.id = a0.v where a2.v = 3
select count(*) from t200n a0 join t1n a1 on a1.id = a0.id join t1v a2 on a2.id = a0.id where a1.v <= 5
select count(*) from t200v a0 join t200u a1 on a1.id = a0.id join t1x a2 on a2.v = a1.v join t0n a3 on a3.id = a1.v where a3.v <= 5
select count(*) from t2000x a0 join t200u a1 on a1.v = a0.v join t1x a2 on a2.id = a0.v where a2.v between 2 and 5 and a0.id = 3
select count(*) from t20x a0 join t5n a1 on a1.v = a0.v join t2000n a2 on a2.id = a1.id join t0n a3 on a3.id = a2.id where a3.v = 0
select count(*) from t0v a0 join t0x a1 on a1.id = a0.id join t2000u a2 on a2.id = a0.v join t5x a3 on a3.id = a0.id where a3.v >= 1
select count(*) from t5v a0 join t5n a1 on a1.v = a0.id join t2000u a2 on a2.id = a1.v join t0u a3 on a3.id = a0.id where a3.v >= 1 and a3.v >= 1
select count(*) from t200n a0 join t2000n a1 on a1.v = a0.id join t5u a2 on a2.v = a1.id join t1v a3 on a3.id = a2.id join t1n a4 on a4.v = a2.v where a0.v = 0
select count(*) from t20u a0 join t0n a1 on a1.id = a0.id join t1u a2 on a2.id = a0.v join t1v a3 on a3.id = a0.id join t200x a4 on a4.id = a2.id where a1.v > 100
select count(*) from t0n a0 join t0u a1 on a1.id = a0.id join t200v a2 on a2.v = a0.id where a2.id = 3 and a1.v > 2
select count(*) from t200u a0 join t0x a1 on a1.v = a0.id join t200n a2 on a2.id = a0.id where a2.v >= 1 and a1.id between 2 and 5
select count(*) from t20v a0 join t0v a1 on a1.id = a0.v where a0.id = 3
select count(*) from t2000u a0 join t20u a1 on a1.id = a0.id where a0.v between 1 and 3
select count(*) from t0x a0 join t20x a1 on a1.v = a0.v where a1.id between 1 and 3
select count(*) from t5x a0 join t1x a1 on a1.v = a0.id where a0.v between 1 and 3 and a1.id > 2
select count(*) from t1v a0 join t5n a1 on a1.id = a0.v where a1.v between 2 and 5
select count(*) from t20u a0 join t20v a1 on a1.v = a0.id where a0.v between 1 and 3 and a1.id between 2 and 5
select count(*) from t1u a0 join t0n a1 on a1.id = a0.id where a1.v between 1 and 3
select count(*) from t20v a0 join t0v a1 on a1.v = a0.v where a0.id between 2 and 5
select count(*) from t1x a0 join t0x a1 on a1.id = a0.id where a0.v between 2 and 5
select count(*) from t200x a0 join t200v a1 on a1.id = a0.id where a0.v > 2
select count(*) from t1v a0 join t5n a1 on a1.id = a0.id where a1.v > 2
select count(*) from t200u a0 join t20u a1 on a1.id = a0.id where a0.v between 1 and 3
select count(*) from t200v a0 join t5u a1 on a1.id = a0.v where a0.id between 1 and 3
select count(*) from t0x a0 join t5u a1 on a1.id = a0.id where a1.v between 2 and 5
select count(*) from t2000x a0 join t5n a1 on a1.v = a0.v where a0.id = 3
select count(*) from t0x a0 join t0n a1 on a1.v = a0.id where a0.v between 2 and 5
select count(*) from t0x a0 join t5x a1 on a1.v = a0.v where a1.id between 1 and 3
select count(*) from t5v a0 join t200u a1 on a1.id = a0.v where a1.v = 3
select count(*) from t20n a0 join t0n a1 on a1.v = a0.id where a0.v between 1 and 3
select count(*) from t20u a0 join t0u a1 on a1.id = a0.id where a0.v between 2 and 5
select count(*) from t1x a0 join t20n a1 on a1.id = a0.v where a0.id between 1 and 3 and a1.v between 2 and 5
select count(*) from t0u a0 join t20v a1 on a1.v = a0.id where a1.id < 4 and a0.v < 4
select count(*) from t5x a0 join t1u a1 on a1.v = a0.v where a0.id between 2 and 5
select count(*) from t200v a0 join t20v a1 on a1.v = a0.v where a0.id > 2
select count(*) from t1x a0 join t5x a1 on a1.id = a0.v where a1.v < 4
select count(*) from t1v a0 join t200u a1 on a1.id = a0.v where a1.v = 3 and a0.id < 4
select a0.id from t20u a0 join t5x a1 on a1.v = a0.v join t5u a2 on a2.v = a0.id join t0u a3 on a3.v = a2.v order by a0.v
select a0.id from t5x a0 join t200v a1 on a1.id = a0.id join t0u a2 on a2.v = a0.v order by a2.v desc
select a0.id from t1u a0 join t200v a1 on a1.v = a0.id join t1v a2 on a2.id = a1.id order by a0.v desc, a1.id
select a0.id from t1n a0 join t20n a1 on a1.id = a0.id join t1u a2 on a2.id = a1.id where a0.v > 2 and a1.v > 2 order by a2.v desc
select a0.id from t2000x a0 join t5u a1 on a1.id = a0.id join t20x a2 on a2.v = a0.id order by a2.id asc
select a0.id from t5x a0 join t1u a1 on a1.id = a0.id join t200n a2 on a2.id = a0.v where a2.v > 2 order by a2.v desc
select a0.id from t20n a0 join t1n a1 on a1.v = a0.id join t2000n a2 on a2.v = a1.v join t0v a3 on a3.v = a0.id join t5v a4 on a4.id = a3.id where a0.v between 2 and 5 order by a3.id
select a0.id from t200v a0 join t200n a1 on a1.id = a0.id join t20u a2 on a2.id = a1.id join t0v a3 on a3.id = a0.v where a2.v > 2 order by a1.v desc
select a0.id from t0n a0 join t0v a1 on a1.id = a0.id join t5v a2 on a2.v = a0.id join t20v a3 on a3.v = a1.v order by a2.id asc
select a0.id from t20n a0 join t20x a1 on a1.id = a0.id join t5u a2 on a2.id = a1.v where a2.v = 3 order by a0.v
select a0.id from t1x a0 join t200u a1 on a1.v = a0.id join t2000x a2 on a2.id = a0.v order by a1.v asc
select a0.id from t1x a0 join t0x a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id join t5v a3 on a3.id = a2.v order by a3.id desc
select a0.id from t2000u a0 join t1x a1 on a1.v = a0.v join t5x a2 on a2.id = a0.id order by a2.v, a0.v asc
select a0.id from t2000u a0 join t0u a1 on a1.id = a0.id join t1x a2 on a2.id = a1.v order by a0.v desc
select a0.id from t1u a0 join t1x a1 on a1.id = a0.id join t20u a2 on a2.id = a0.id where a0.v between 2 and 5 and a2.v < 4 order by a0.v asc, a2.v
select a0.id from t5u a0 join t0n a1 on a1.id = a0.id join t0x a2 on a2.v = a0.id order by a0.v asc
select a0.id from t1x a0 join t5n a1 on a1.id = a0.v join t200x a2 on a2.id = a1.v where a0.id < 4 order by a1.v desc
select a0.id from t5n a0 join t20v a1 on a1.v = a0.id join t200u a2 on a2.v = a0.id order by a1.id asc, a0.v asc
select a0.id from t20n a0 join t2000u a1 on a1.id = a0.id join t0x a2 on a2.id = a1.id where a0.v > 2 and a1.v = 3 order by a1.v desc
select a0.id from t200x a0 join t1u a1 on a1.id = a0.v join t5v a2 on a2.id = a0.id order by a2.id asc
select a0.id from t200n a0 join t5u a1 on a1.id = a0.v join t20u a2 on a2.id = a0.id join t0n a3 on a3.v = a2.id order by a2.v, a1.v asc
select a0.id from t2000v a0 join t20x a1 on a1.v = a0.id join t0u a2 on a2.id = a0.v join t20n a3 on a3.id = a2.id order by a0.id
select a0.id from t200x a0 join t1v a1 on a1.v = a0.id join t20x a2 on a2.id = a1.id where a2.v > 2 order by a1.id
select a0.id from t0x a0 join t2000x a1 on a1.v = a0.v join t5x a2 on a2.id = a0.id order by a1.id desc, a0.id
select a0.id from t20v a0 join t5u a1 on a1.v = a0.id join t5x a2 on a2.v = a0.id join t2000v a3 on a3.v = a0.v order by a1.v
select a0.id from t2000x a0 join t0n a1 on a1.v = a0.v join t200n a2 on a2.id = a0.id where a2.v < 4 order by a2.v desc
select a0.id from t0v a0 join t2000x a1 on a1.id = a0.id join t5n a2 on a2.v = a1.id order by a0.id
select a0.id from t1x a0 join t2000x a1 on a1.id = a0.id join t20n a2 on a2.id = a1.id join t0n a3 on a3.v = a0.id join t5v a4 on a4.id = a2.v order by a1.v asc
select a0.id from t20x a0 join t20u a1 on a1.id = a0.v join t5x a2 on a2.v = a0.v join t200v a3 on a3.id = a0.v where a1.v = 3 and a2.id > 2 order by a2.id asc, a1.v asc
select a0.id from t5v a0 join t20v a1 on a1.id = a0.id join t20n a2 on a2.id = a1.v join t5u a3 on a3.id = a2.id join t200x a4 on a4.id = a1.id where a4.v = 3 and a3.v > 2 order by a3.v, a4.id
select a0.id from t200x a0 join t200n a1 on a1.v = a0.id join t5u a2 on a2.id = a1.id join t1v a3 on a3.v = a0.id order by a2.v
select a0.id from t20v a0 join t5x a1 on a1.id = a0.v join t200n a2 on a2.id = a1.id where a0.id > 2 order by a0.id desc, a2.v
select a0.id from t0x a0 join t1x a1 on a1.id = a0.v join t5n a2 on a2.v = a0.v order by a1.v desc, a2.v
select a0.id from t2000n a0 join t1n a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id order by a0.v desc
select a0.id from t200v a0 join t200x a1 on a1.id = a0.id join t200u a2 on a2.v = a1.id join t1u a3 on a3.v = a2.id order by a1.id asc
select a0.id from t2000n a0 join t20u a1 on a1.v = a0.id join t200n a2 on a2.v = a1.id order by a0.v asc
select a0.id from t20x a0 join t200n a1 on a1.id = a0.id join t20v a2 on a2.v = a0.id join t2000x a3 on a3.id = a2.id order by a0.v asc
select a0.id from t0u a0 join t5n a1 on a1.id = a0.v join t200n a2 on a2.id = a0.id order by a2.v asc
select a0.id from t20v a0 join t20x a1 on a1.v = a0.id join t20u a2 on a2.id = a0.v where a2.v = 3 order by a0.id
select a0.id from t0x a0 join t0n a1 on a1.id = a0.id join t5u a2 on a2.id = a0.v join t2000v a3 on a3.id = a0.v where a2.v = 3 and a1.v between 2 and 5 order by a1.v
select a0.id from t1x a0 join t5u a1 on a1.id = a0.id join t20u a2 on a2.v = a0.id order by a1.v
select a0.id from t200n a0 join t200u a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id join t0x a3 on a3.v = a1.id order by a1.v desc
select a0.id from t200n a0 join t20u a1 on a1.id = a0.v join t0x a2 on a2.id = a0.v order by a1.v, a2.v desc
select a0.id from t5u a0 join t20v a1 on a1.id = a0.id join t2000n a2 on a2.v = a0.v join t2000x a3 on a3.id = a0.id order by a2.v
select a0.id from t0n a0 join t1x a1 on a1.v = a0.id join t200x a2 on a2.id = a1.id join t200v a3 on a3.v = a2.v order by a3.id asc
select a0.id from t1n a0 join t1u a1 on a1.id = a0.v join t200x a2 on a2.v = a0.id order by a2.id desc
select a0.id from t5u a0 join t2000v a1 on a1.v = a0.id join t5x a2 on a2.id = a1.v join t20n a3 on a3.id = a2.v order by a1.id, a3.v asc
select a0.id from t200u a0 join t200n a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.id join t5n a3 on a3.id = a0.id where a0.v = 3 and a3.v > 2 order by a0.v desc
select a0.id from t1x a0 join t5u a1 on a1.id = a0.id join t0x a2 on a2.id = a1.v where a2.v between 2 and 5 order by a2.id desc, a0.v asc
select a0.id from t20x a0 join t0u a1 on a1.v = a0.id join t2000n a2 on a2.v = a1.id join t5v a3 on a3.id = a2.v order by a0.id asc, a1.v
select a0.id from t20n a0 join t5x a1 on a1.id = a0.v join t2000x a2 on a2.id = a0.v order by a0.v asc
select a0.id from t5u a0 join t2000v a1 on a1.v = a0.id join t1n a2 on a2.id = a1.id order by a0.v asc
select a0.id from t5x a0 join t1v a1 on a1.v = a0.v join t5n a2 on a2.id = a0.v order by a0.id desc
select a0.id from t20u a0 join t1n a1 on a1.id = a0.id join t0x a2 on a2.v = a0.id order by a0.v desc
select a0.id from t5v a0 join t0v a1 on a1.v = a0.v join t200x a2 on a2.id = a0.id order by a2.v asc
select a0.id from t1x a0 join t200v a1 on a1.id = a0.id join t2000n a2 on a2.v = a0.id order by a0.id, a1.id desc
select a0.id from t0n a0 join t1v a1 on a1.id = a0.id join t1n a2 on a2.id = a1.v order by a0.v desc
select a0.id from t20x a0 join t5v a1 on a1.id = a0.v join t0x a2 on a2.id = a1.v order by a1.id asc
select a0.id from t2000u a0 join t20u a1 on a1.id = a0.v join t0u a2 on a2.id = a1.v join t5x a3 on a3.id = a1.id order by a2.v
select a0.id from t200x a0 join t5u a1 on a1.v = a0.id join t0n a2 on a2.v = a0.v order by a1.v asc
select count(*) from t5n a0 join t1v a1 on a1.id = a0.v join t1u a2 on a2.v = a1.id where a2.id < 4
select count(*) from t1u a0 join t0u a1 on a1.id = a0.id join t0x a2 on a2.id = a0.v join t0v a3 on a3.id = a2.id where a3.v > 2 and a2.v between 2 and 5
select count(*) from t0x a0 join t2000u a1 on a1.id = a0.v join t5x a2 on a2.id = a1.v join t20v a3 on a3.id = a2.id where a3.v >= 1
select count(*) from t0v a0 join t0u a1 on a1.v = a0.id join t5u a2 on a2.id = a1.id where a0.v < 4
select count(*) from t0u a0 join t20v a1 on a1.id = a0.v join t2000u a2 on a2.v = a0.id where a1.v = 0 and a2.id > 2
select count(*) from t2000v a0 join t5v a1 on a1.id = a0.id join t0x a2 on a2.v = a0.id where a1.v between 2 and 5
select count(*) from t0u a0 join t1v a1 on a1.id = a0.v join t0v a2 on a2.id = a0.id join t5v a3 on a3.id = a1.v join t200x a4 on a4.id = a0.v where a3.v > 2
select count(*) from t0v a0 join t20x a1 on a1.id = a0.id join t200u a2 on a2.v = a0.id join t200x a3 on a3.v = a2.id join t20v a4 on a4.id = a1.id where a0.v <= 5
select count(*) from t0u a0 join t200u a1 on a1.v = a0.v join t2000u a2 on a2.v = a1.v where a0.id = 0
select count(*) from t0v a0 join t5v a1 on a1.id = a0.id join t1n a2 on a2.id = a0.id join t200u a3 on a3.id = a1.id where a0.v <= 5
select count(*) from t200n a0 join t20n a1 on a1.v = a0.v join t5v a2 on a2.id = a1.v join t1v a3 on a3.id = a1.id where a2.v < 4
select count(*) from t0u a0 join t1u a1 on a1.id = a0.v join t5v a2 on a2.id = a1.v join t20u a3 on a3.v = a2.id join t2000n a4 on a4.id = a1.id where a3.id <= 5
select count(*) from t0u a0 join t0v a1 on a1.id = a0.id join t200v a2 on a2.id = a0.v join t20v a3 on a3.id = a2.id where a3.v >= 1 and a1.v > 2
select count(*) from t2000v a0 join t2000x a1 on a1.id = a0.id join t1u a2 on a2.v = a1.id join t2000n a3 on a3.v = a2.v join t2000u a4 on a4.v = a0.v where a2.id between 2 and 5 and a1.v > 2
select count(*) from t2000x a0 join t20v a1 on a1.id = a0.id join t200u a2 on a2.id = a1.id join t200n a3 on a3.id = a0.id where a1.v >= 1
select count(*) from t200v a0 join t2000n a1 on a1.id = a0.id join t5v a2 on a2.id = a0.id where a0.v < 4
select count(*) from t2000v a0 join t5x a1 on a1.id = a0.id join t200v a2 on a2.id = a0.v join t5v a3 on a3.id = a1.id where a2.v < 4 and a3.v <= 5
select count(*) from t200n a0 join t20u a1 on a1.id = a0.v join t1u a2 on a2.id = a0.id join t1x a3 on a3.v = a2.id join t20v a4 on a4.id = a1.id where a4.v <= 5
select count(*) from t5v a0 join t0n a1 on a1.id = a0.id join t1u a2 on a2.v = a0.id where a0.v <= 5
select count(*) from t1n a0 join t20u a1 on a1.id = a0.v join t0n a2 on a2.v = a1.id where a2.id = 0
select count(*) from t20v a0 join t5x a1 on a1.id = a0.id join t5u a2 on a2.v = a0.id join t2000n a3 on a3.v = a1.id where a0.v between 2 and 5
select count(*) from t5n a0 join t2000x a1 on a1.id = a0.id join t200v a2 on a2.id = a0.v join t200n a3 on a3.id = a2.id join t1x a4 on a4.id = a0.id where a2.v < 4
select count(*) from t0x a0 join t1v a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id join t200u a3 on a3.v = a0.id where a1.v < 4
select count(*) from t5v a0 join t2000n a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.id where a2.v < 4
select count(*) from t2000v a0 join t200n a1 on a1.v = a0.id join t0v a2 on a2.v = a0.id where a0.v >= 1
select count(*) from t20n a0 join t5n a1 on a1.id = a0.v join t1x a2 on a2.id = a1.id where a0.id < 4
select count(*) from t2000x a0 join t1u a1 on a1.v = a0.id join t0v a2 on a2.id = a0.id join t20x a3 on a3.id = a1.v where a1.id < 4
select count(*) from t2000u a0 join t20x a1 on a1.id = a0.id join t20n a2 on a2.v = a1.id where a2.id >= 1
select count(*) from t20n a0 join t5n a1 on a1.v = a0.v join t2000n a2 on a2.id = a1.id where a0.id = 0
select count(*) from t1n a0 join t200u a1 on a1.v = a0.v join t5u a2 on a2.id = a0.v where a0.id = 3
select count(*) from t0n a0 join t200v a1 on a1.id = a0.id join t1u a2 on a2.id = a0.v where a1.v = 0
select count(*) from t5n a0 join t0v a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.id where a2.v > 2
select count(*) from t200u a0 join t0v a1 on a1.id = a0.id join t20n a2 on a2.id = a0.id join t20v a3 on a3.id = a2.v join t1x a4 on a4.id = a1.id where a1.v between 2 and 5
select count(*) from t2000n a0 join t5v a1 on a1.id = a0.id join t20v a2 on a2.id = a0.id join t1n a3 on a3.id = a2.id where a1.v <= 5
select count(*) from t20u a0 join t20x a1 on a1.v = a0.id join t0n a2 on a2.v = a0.v join t200u a3 on a3.id = a1.id where a2.id <= 5
select count(*) from t20u a0 join t20n a1 on a1.v = a0.id join t2000x a2 on a2.id = a0.v where a1.id < 4
select count(*) from t200v a0 join t200u a1 on a1.id = a0.v join t2000u a2 on a2.v = a1.id where a2.id = 3
select count(*) from t200x a0 join t2000v a1 on a1.id = a0.v join t200v a2 on a2.v = a0.id where a1.v < 4
select count(*) from t1n a0 join t20v a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id join t5v a3 on a3.id = a2.v where a3.v = 0
select count(*) from t0x a0 join t1u a1 on a1.v = a0.id join t20u a2 on a2.v = a0.id where a1.id = 3 and a0.v >= 1
select count(*) from t5n a0 join t0n a1 on a1.id = a0.v join t0u a2 on a2.v = a1.v where a2.id > 2
select count(*) from t0v a0 join t5x a1 on a1.id = a0.v join t1x a2 on a2.v = a0.v join t200x a3 on a3.v = a1.id join t200v a4 on a4.id = a3.v where a4.v <= 5
select count(*) from t2000v a0 join t5x a1 on a1.id = a0.id join t1n a2 on a2.v = a1.id join t0u a3 on a3.v = a1.id where a0.v between 2 and 5
select count(*) from t2000u a0 join t0v a1 on a1.id = a0.id join t1n a2 on a2.id = a1.id where a1.v = 3
select count(*) from t200u a0 join t200v a1 on a1.id = a0.v join t0n a2 on a2.id = a0.id join t0u a3 on a3.v = a2.id where a3.id >= 1
select count(*) from t200n a0 join t200v a1 on a1.v = a0.v join t200x a2 on a2.v = a1.v join t2000u a3 on a3.v = a0.id where a3.id > 2
select count(*) from t1n a0 join t200u a1 on a1.id = a0.v join t0u a2 on a2.v = a0.id join t2000v a3 on a3.id = a2.v where a3.v > 2
select count(*) from t0u a0 join t0n a1 on a1.v = a0.id join t5u a2 on a2.v = a0.id where a2.id = 3
select count(*) from t2000x a0 join t0n a1 on a1.v = a0.v join t1x a2 on a2.id = a0.v join t1v a3 on a3.id = a1.v where a1.id = 3
select count(*) from t20x a0 join t2000u a1 on a1.id = a0.v join t20v a2 on a2.id = a1.id where a2.v = 0
select count(*) from t5v a0 join t1x a1 on a1.id = a0.id join t1v a2 on a2.id = a1.id join t200v a3 on a3.id = a0.id where a3.v = 0 and a2.v = 0
select count(*) from t200u a0 join t2000n a1 on a1.id = a0.v join t200n a2 on a2.v = a1.v where a2.id > 2
select count(*) from t20u a0 join t200n a1 on a1.id = a0.v join t200x a2 on a2.v = a1.id where a0.id >= 1
select count(*) from t5v a0 join t20n a1 on a1.v = a0.id join t2000v a2 on a2.id = a1.id where a2.v <= 5
select count(*) from t0u a0 join t2000n a1 on a1.id = a0.v join t2000v a2 on a2.id = a0.id where a2.v < 4
select count(*) from t200n a0 join t5n a1 on a1.id = a0.v join t20u a2 on a2.v = a1.id join t0n a3 on a3.id = a2.id where a0.id = 3
select count(*) from t200n a0 join t200x a1 on a1.id = a0.id join t0v a2 on a2.id = a1.id join t200u a3 on a3.v = a1.id join t1x a4 on a4.id = a0.id where a3.id < 4 and a2.v = 3
select count(*) from t0n a0 join t2000u a1 on a1.id = a0.v join t2000n a2 on a2.id = a1.id where a0.id = 3
select count(*) from t1n a0 join t200u a1 on a1.v = a0.id join t0v a2 on a2.id = a1.v where a2.v <= 5
select count(*) from t1n a0 join t2000v a1 on a1.id = a0.v join t0n a2 on a2.id = a1.id join t200x a3 on a3.v = a1.id join t20v a4 on a4.v = a2.id where a1.v > 2
select count(*) from w1d a0 join w5p a1 on a1.id = a0.id join w1p a2 on a2.id = a0.id join w2000p a3 on a3.id = a1.id where a0.w > 2 and a3.w = 0
select count(*) from w1v a0 join w1d a1 on a1.id = a0.id join w200d a2 on a2.id = a1.id join w1p a3 on a3.id = a1.id where a2.v >= 1 and a1.w = 3
select count(*) from w20x a0 join w2000d a1 on a1.id = a0.id join w5d a2 on a2.id = a0.id where a2.v < 4 and a1.w = 3
select count(*) from w1p a0 join w200p a1 on a1.id = a0.id join w1d a2 on a2.id = a0.id where a1.w < 4 and a2.v >= 1
select count(*) from w1p a0 join w5d a1 on a1.id = a0.id join w1d a2 on a2.id = a1.id where a1.w < 4
select count(*) from w2000d a0 join w5d a1 on a1.id = a0.id join w1d a2 on a2.id = a0.id where a0.v <= 5 and a1.v between 2 and 5
select count(*) from w5d a0 join w1x a1 on a1.id = a0.id join w5p a2 on a2.id = a1.id join w20p a3 on a3.id = a2.id where a0.v = 0
select count(*) from w20x a0 join w1d a1 on a1.id = a0.id join w1x a2 on a2.id = a1.id where a1.v = 3 and a2.w between 2 and 5
select count(*) from w5p a0 join w1d a1 on a1.id = a0.id join w2000d a2 on a2.id = a1.id join w5d a3 on a3.id = a1.id where a3.v > 2 and a1.v < 4
select count(*) from w5p a0 join w1x a1 on a1.id = a0.id join w1d a2 on a2.id = a0.id where a2.v < 4
select count(*) from w5d a0 join w5v a1 on a1.id = a0.id join w1p a2 on a2.id = a0.id where a0.v < 4
select count(*) from w5p a0 join w1x a1 on a1.id = a0.id join w5d a2 on a2.id = a1.id where a0.v <= 5 and a2.w <= 5
select count(*) from w1d a0 join w1p a1 on a1.id = a0.id join w1d a2 on a2.id = a1.id where a0.v >= 1 and a1.w between 2 and 5
select count(*) from w2000p a0 join w5p a1 on a1.id = a0.id join w1d a2 on a2.id = a0.id join w1x a3 on a3.id = a0.id where a0.v = 0 and a2.v <= 5
select count(*) from w5p a0 join w5d a1 on a1.id = a0.id join w1p a2 on a2.id = a1.id where a1.w = 0
select count(*) from w1p a0 join w1d a1 on a1.id = a0.id join w1p a2 on a2.id = a1.id where a0.w = 0 and a1.w = 0
select count(*) from w5x a0 join w5d a1 on a1.id = a0.id join w5p a2 on a2.id = a1.id join w200d a3 on a3.id = a2.id where a1.w between 2 and 5 and a3.w = 0
select count(*) from w200p a0 join w1d a1 on a1.id = a0.id join w2000p a2 on a2.id = a1.id join w1x a3 on a3.id = a1.id where a0.w > 2 and a1.w < 4
select count(*) from w1v a0 join w5d a1 on a1.id = a0.id join w2000p a2 on a2.id = a0.id join w2000p a3 on a3.id = a0.id where a1.w < 4 and a3.w <= 5
select count(*) from w5p a0 join w5x a1 on a1.id = a0.id join w1d a2 on a2.id = a0.id join w20p a3 on a3.id = a1.id where a2.v = 0 and a1.w = 0
select count(*) from w1v a0 join w1p a1 on a1.id = a0.id join w5d a2 on a2.id = a1.id where a2.w < 4 and a0.w = 3
select count(*) from w1d a0 join w1d a1 on a1.id = a0.id join w200d a2 on a2.id = a1.id where a2.v <= 5 and a1.w between 2 and 5
select count(*) from w1d a0 join w1p a1 on a1.id = a0.id join w1d a2 on a2.id = a1.id where a2.v = 3 and a0.v between 2 and 5
select count(*) from w200v a0 join w200d a1 on a1.id = a0.id join w20d a2 on a2.id = a1.id where a0.v < 4
select count(*) from w5d a0 join w1v a1 on a1.id = a0.id where a1.w = 3 and a0.v < 4
select count(*) from w200v a0 join w20d a1 on a1.id = a0.id join w5d a2 on a2.id = a1.id where a1.v < 4 and a0.v <= 5
select count(*) from w2000v a0 join w2000d a1 on a1.id = a0.id join w200x a2 on a2.id = a1.id join w5d a3 on a3.id = a0.id where a3.v between 2 and 5
select count(*) from w1p a0 join w20x a1 on a1.id = a0.id join w20p a2 on a2.id = a0.id where a0.v between 2 and 5
select count(*) from w20d a0 join w5p a1 on a1.id = a0.id where a0.v > 2
select count(*) from w1v a0 join w5v a1 on a1.id = a0.id join w20d a2 on a2.id = a0.id where a2.v > 2 and a1.v > 2
select count(*) from w1v a0 join w5d a1 on a1.id = a0.id where a1.v between 2 and 5 and a0.v <= 5
select count(*) from w2000x a0 join w200p a1 on a1.id = a0.id where a0.w < 4 and a1.w > 2
select count(*) from w20p a0 join w200x a1 on a1.id = a0.id join w20x a2 on a2.id = a0.id where a0.w <= 5
select count(*) from w2000d a0 join w5p a1 on a1.id = a0.id join w20v a2 on a2.id = a1.id where a1.v <= 5
select count(*) from w2000x a0 join w20p a1 on a1.id = a0.id join w20p a2 on a2.id = a1.id where a1.w = 0 and a2.w <= 5
select count(*) from w200p a0 join w2000v a1 on a1.id = a0.id join w5p a2 on a2.id = a0.id where a2.v >= 1
select count(*) from w1p a0 join w20x a1 on a1.id = a0.id join w200v a2 on a2.id = a0.id where a0.w < 4
select count(*) from w5d a0 join w200v a1 on a1.id = a0.id where a0.v <= 5
select count(*) from w2000v a0 join w200d a1 on a1.id = a0.id join w2000p a2 on a2.id = a0.id where a2.w = 3
select count(*) from w2000v a0 join w1p a1 on a1.id = a0.id join w5d a2 on a2.id = a1.id join w1d a3 on a3.id = a1.id where a0.v < 4
select count(*) from w5d a0 join w200d a1 on a1.id = a0.id join w200v a2 on a2.id = a0.id where a1.w >= 1
select count(*) from w5p a0 join w200v a1 on a1.id = a0.id where a1.v >= 1
select count(*) from w5d a0 join w5d a1 on a1.id = a0.id join w200v a2 on a2.id = a1.id join w2000p a3 on a3.id = a1.id where a1.v <= 5
select count(*) from w1d a0 join w20v a1 on a1.id = a0.id where a0.w < 4 and a1.v <= 5
select count(*) from w1p a0 join w5d a1 on a1.id = a0.id join w20x a2 on a2.id = a0.id where a1.v >= 1
select count(*) from w5p a0 join w20d a1 on a1.id = a0.id join w20v a2 on a2.id = a1.id where a2.w < 4
select count(*) from w200p a0 join w1p a1 on a1.id = a0.id join w20p a2 on a2.id = a1.id where a2.v <= 5
select count(*) from w20x a0 join w2000d a1 on a1.id = a0.id where a0.w <= 5
select count(*) from w20d a0 join w20d a1 on a1.id = a0.id where a1.w = 3
select count(*) from w2000p a0 join w20d a1 on a1.id = a0.id join w20d a2 on a2.id = a1.id where a2.v < 4
select count(*) from w20d a0 join w5p a1 on a1.id = a0.id join w1d a2 on a2.id = a1.id join w2000p a3 on a3.id = a1.id where a1.w = 3 and a3.w = 3
select count(*) from w20p a0 join w1d a1 on a1.id = a0.id where a1.w >= 1
select count(*) from w2000x a0 join w1v a1 on a1.id = a0.id where a0.v = 0
select count(*) from w5x a0 join w5p a1 on a1.id = a0.id join w200d a2 on a2.id = a1.id where a0.w = 0
select count(*) from w2000d a0 join w5p a1 on a1.id = a0.id join w200p a2 on a2.id = a0.id join w2000p a3 on a3.id = a2.id where a0.v between 2 and 5
select count(*) from w2000d a0 join w20v a1 on a1.id = a0.id join w5p a2 on a2.id = a1.id join w1p a3 on a3.id = a2.id where a0.w >= 1
select count(*) from w200x a0 join w2000d a1 on a1.id = a0.id where a1.w = 0 and a0.w > 2
select count(*) from w20p a0 join w200v a1 on a1.id = a0.id join w2000v a2 on a2.id = a1.id where a1.w <= 5
select count(*) from w200p a0 join w5p a1 on a1.id = a0.id join w1d a2 on a2.id = a0.id where a1.w > 2
select count(*) from w1p a0 join w1d a1 on a1.id = a0.id join w20d a2 on a2.id = a0.id where a2.v > 2
select count(*) from t200x a0 join t5u a1 on a1.id = a0.id join t20u a2 on a2.id = a0.id where a0.v >= 1 and a0.id = 0
select count(*) from t5n a0 join t20u a1 on a1.v = a0.id join t2000n a2 on a2.v = a1.id where a2.v = 0
select count(*) from t20u a0 join t5v a1 on a1.id = a0.v join t1n a2 on a2.id = a0.id join t2000n a3 on a3.v = a1.v join t0u a4 on a4.id = a3.id where a4.id >= 1 and a4.v = 0
select count(*) from t0n a0 join t200n a1 on a1.v = a0.v join t200v a2 on a2.id = a0.id where a0.id < 4
select count(*) from t2000n a0 join t200n a1 on a1.v = a0.id join t5u a2 on a2.v = a0.id where a2.id between 2 and 5 and a0.id < 4
select count(*) from t2000u a0 join t200u a1 on a1.id = a0.id join t5n a2 on a2.v = a1.v join t5x a3 on a3.id = a2.id join t1n a4 on a4.id = a2.id where a4.id <= 5 and a4.v < 4
select count(*) from t5v a0 join t20n a1 on a1.id = a0.id join t20v a2 on a2.id = a0.v where a2.v >= 1 and a2.id > 2 and a1.id > 2
select count(*) from t1v a0 join t5u a1 on a1.id = a0.id join t2000n a2 on a2.v = a0.v where a1.id <= 5 and a2.id = 3
select count(*) from t1n a0 join t1u a1 on a1.v = a0.id join t200v a2 on a2.id = a1.id join t0v a3 on a3.v = a0.v join t2000n a4 on a4.id = a1.id where a2.id >= 1 and a4.v > 2 and a0.v > 2
select count(*) from t200n a0 join t0n a1 on a1.id = a0.v join t0v a2 on a2.id = a1.id join t0x a3 on a3.v = a1.id join t1n a4 on a4.id = a3.id where a2.id <= 5
select count(*) from t2000u a0 join t2000n a1 on a1.id = a0.id join t20n a2 on a2.v = a1.id join t5u a3 on a3.id = a0.v where a1.id between 2 and 5 and a3.id = 0 and a3.v > 2
select count(*) from t200v a0 join t5x a1 on a1.id = a0.v join t200n a2 on a2.id = a0.id join t0x a3 on a3.id = a0.v where a0.v = 0
select count(*) from t0n a0 join t2000x a1 on a1.v = a0.id join t2000u a2 on a2.id = a1.id where a1.v <= 5
select count(*) from t20v a0 join t1v a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id join t2000u a3 on a3.id = a0.v where a3.id > 2 and a1.v = 0
select count(*) from t1n a0 join t1v a1 on a1.v = a0.v join t20x a2 on a2.id = a0.id where a1.id > 2 and a1.id between 2 and 5 and a0.v = 3 and a2.v >= 1
select count(*) from t0u a0 join t2000u a1 on a1.id = a0.v join t0n a2 on a2.id = a0.id where a1.id >= 1 and a0.id <= 5
select count(*) from t5v a0 join t20u a1 on a1.id = a0.v join t200n a2 on a2.id = a0.id where a1.id = 0
select count(*) from t1v a0 join t200u a1 on a1.id = a0.id join t20n a2 on a2.id = a0.v where a0.id between 2 and 5 and a2.v = 3 and a1.v = 0 and a1.v = 3
select count(*) from t5v a0 join t0u a1 on a1.id = a0.v join t2000v a2 on a2.id = a0.v where a1.v between 2 and 5 and a2.id < 4
select count(*) from t200x a0 join t5v a1 on a1.v = a0.id join t5x a2 on a2.v = a1.v where a0.v = 3 and a2.v <= 5
select count(*) from t0u a0 join t1n a1 on a1.id = a0.id join t5x a2 on a2.id = a0.v join t5n a3 on a3.id = a2.id where a1.id < 4
select count(*) from t1u a0 join t200n a1 on a1.v = a0.v join t0v a2 on a2.id = a1.id where a2.id between 2 and 5
select count(*) from t5u a0 join t20n a1 on a1.v = a0.id where a1.v > 2
select count(*) from t2000v a0 join t1v a1 on a1.v = a0.id join t5n a2 on a2.id = a1.id where a1.v < 4 and a0.v = 3 and a0.id >= 1
select count(*) from t0x a0 join t200n a1 on a1.id = a0.id join t5n a2 on a2.id = a1.id join t1n a3 on a3.id = a2.id join t2000v a4 on a4.v = a0.id where a4.v < 4 and a1.id >= 1
select count(*) from t2000n a0 join t200v a1 on a1.v = a0.v where a1.v > 2 and a1.id between 2 and 5
select count(*) from t2000x a0 join t1n a1 on a1.id = a0.id join t200n a2 on a2.id = a1.id where a1.id > 2 and a2.id < 4
select count(*) from t1n a0 join t20v a1 on a1.id = a0.id join t5u a2 on a2.id = a1.id where a0.v <= 5 and a1.id between 2 and 5
select count(*) from t20u a0 join t200v a1 on a1.v = a0.id join t5x a2 on a2.id = a1.id where a2.v = 3 and a0.id = 0 and a0.v >= 1
select count(*) from t20u a0 join t5u a1 on a1.id = a0.id join t5x a2 on a2.id = a0.id join t1v a3 on a3.id = a1.id where a2.id = 3 and a2.v >= 1
select count(*) from t0v a0 join t200v a1 on a1.id = a0.v join t0u a2 on a2.id = a0.v where a1.id = 0 and a2.v <= 5 and a0.id > 100 and a0.id <= 5
select count(*) from t200v a0 join t0n a1 on a1.id = a0.v where a1.id between 2 and 5 and a1.v >= 1
select count(*) from t0n a0 join t5x a1 on a1.id = a0.id join t2000u a2 on a2.v = a0.v join t5u a3 on a3.id = a2.id where a3.id between 2 and 5
select count(*) from t2000v a0 join t20u a1 on a1.id = a0.v join t5u a2 on a2.id = a0.v join t1v a3 on a3.v = a1.id where a1.id between 2 and 5
select count(*) from t2000x a0 join t20n a1 on a1.id = a0.id join t0v a2 on a2.id = a1.id join t1v a3 on a3.v = a2.v join t200x a4 on a4.id = a3.id where a2.v < 4
select count(*) from t2000n a0 join t0n a1 on a1.id = a0.id join t20n a2 on a2.id = a0.id join t1n a3 on a3.id = a0.v join t0u a4 on a4.id = a3.v where a2.v < 4 and a0.v > 2
select count(*) from t1n a0 join t5v a1 on a1.v = a0.id join t200v a2 on a2.id = a1.v join t20v a3 on a3.v = a0.id where a3.v >= 1
select count(*) from t2000v a0 join t1n a1 on a1.v = a0.id join t0v a2 on a2.v = a1.id join t0x a3 on a3.id = a2.id where a2.v >= 1
select count(*) from t1u a0 join t1n a1 on a1.id = a0.v join t200v a2 on a2.id = a0.id join t5n a3 on a3.id = a0.id where a1.id >= 1 and a3.id >= 1
select count(*) from t20u a0 join t20x a1 on a1.id = a0.id join t5u a2 on a2.id = a0.v join t5x a3 on a3.id = a0.id where a2.id <= 5 and a2.v = 0
select count(*) from t2000v a0 join t1n a1 on a1.id = a0.id where a1.id > 2
select count(*) from t2000u a0 join t20u a1 on a1.v = a0.id join t1u a2 on a2.id = a0.id where a1.id >= 1 and a0.id between 2 and 5
select count(*) from t200x a0 join t5v a1 on a1.v = a0.v join t0v a2 on a2.id = a1.v join t20u a3 on a3.id = a2.v where a2.v < 4 and a2.id < 4
select count(*) from t1u a0 join t0v a1 on a1.id = a0.id join t0u a2 on a2.id = a0.v where a2.v > 100 and a0.v = 3 and a1.id >= 1 and a1.id >= 1
select count(*) from t5u a0 join t0n a1 on a1.id = a0.v join t5n a2 on a2.id = a0.id join t1n a3 on a3.id = a2.id where a0.id > 2
select count(*) from t1v a0 join t5x a1 on a1.id = a0.v join t20v a2 on a2.id = a0.v where a0.v > 2
select count(*) from t20n a0 join t20u a1 on a1.v = a0.id join t1v a2 on a2.id = a0.id where a0.id > 2
select count(*) from t200v a0 join t20v a1 on a1.v = a0.id join t20u a2 on a2.id = a1.id where a1.v between 2 and 5 and a1.id <= 5 and a0.v = 3
select count(*) from t20u a0 join t20v a1 on a1.id = a0.id join t0v a2 on a2.v = a0.v where a0.id <= 5 and a0.v < 4
select count(*) from t0u a0 join t2000v a1 on a1.v = a0.id join t1u a2 on a2.id = a1.id where a1.v = 3 and a2.v between 2 and 5
select count(*) from t1u a0 join t2000v a1 on a1.v = a0.id join t200u a2 on a2.v = a0.v join t0u a3 on a3.id = a1.v where a1.v <= 5 and a1.id between 2 and 5
select count(*) from t5n a0 join t20x a1 on a1.id = a0.id where a0.id < 4 and a1.v = 0
select count(*) from t1v a0 join t20x a1 on a1.id = a0.id join t1u a2 on a2.id = a1.v join t20v a3 on a3.v = a2.v where a2.id between 2 and 5
select count(*) from t5u a0 join t20v a1 on a1.id = a0.id join t20n a2 on a2.v = a0.id where a1.v = 3 and a1.id = 0
select count(*) from t5u a0 join t0n a1 on a1.id = a0.id join t0v a2 on a2.id = a0.id join t2000v a3 on a3.id = a0.id where a2.id > 2
select count(*) from t0n a0 join t1v a1 on a1.id = a0.id join t1n a2 on a2.id = a0.id where a1.id > 2
select count(*) from t0v a0 join t0u a1 on a1.v = a0.id join t20v a2 on a2.v = a1.id join t1n a3 on a3.id = a1.id where a2.v = 3 and a2.id = 0
select count(*) from t20n a0 join t0u a1 on a1.id = a0.v join t20v a2 on a2.id = a0.v join t5u a3 on a3.id = a0.id join t200x a4 on a4.id = a1.id where a3.id > 2 and a4.v > 2
select count(*) from t5u a0 join t20x a1 on a1.id = a0.v join t5x a2 on a2.id = a0.id join t0x a3 on a3.id = a2.v where a0.id <= 5
select count(*) from t2000u a0 join t5v a1 on a1.id = a0.id join t200x a2 on a2.v = a0.id where a2.v = 3 and a2.id >= 1
select count(*) from t0x a0 join t200u a1 on a1.id = a0.v join t5v a2 on a2.v = a0.id join t1x a3 on a3.id = a1.v where a2.id between 2 and 5 and a1.v between 2 and 5
select count(*) from t0v a0 join t1v a1 on a1.id = a0.id join t200x a2 on a2.id = a1.id where a1.id < 4 and a0.id = 0
select a0.id from t20x a0 join t200v a1 on a1.id = a0.id join t2000x a2 on a2.id = a0.id join t20u a3 on a3.id = a1.v where a1.id between 2 and 5 order by a2.id, a0.v asc
select a0.id from t200v a0 join t2000v a1 on a1.v = a0.id join t0u a2 on a2.v = a1.id where a0.id = 3 order by a2.v desc, a1.id desc
select count(*) from t5x a0 join t2000v a1 on a1.id = a0.v join t20x a2 on a2.v = a0.id where a0.v > 2
select count(*) from t5x a0 join t20x a1 on a1.v = a0.id join t1v a2 on a2.id = a0.v join t0x a3 on a3.id = a0.v join t5n a4 on a4.v = a3.id where a1.v <= 5 and a1.id = 0 and a3.v > 2
select count(*) from t0x a0 join t200x a1 on a1.id = a0.v join t0v a2 on a2.id = a0.id join t200n a3 on a3.id = a1.id where a1.v >= 1 and a0.id > 100 and a3.v = 3
select count(*) from t2000x a0 join t1u a1 on a1.v = a0.id join t1n a2 on a2.id = a1.id join t2000u a3 on a3.v = a2.id where a2.v = 0 and a1.v > 100
select count(*) from t5x a0 join t1x a1 on a1.id = a0.id join t20x a2 on a2.v = a1.id join t20u a3 on a3.id = a2.v where a2.v between 2 and 5
select count(*) from t200x a0 join t1u a1 on a1.v = a0.id join t2000v a2 on a2.id = a0.id join t20x a3 on a3.id = a2.id where a2.id >= 1 and a0.id > 2 and a3.id < 4 and a3.id <= 5
select count(*) from t0n a0 join t1n a1 on a1.id = a0.id join t1v a2 on a2.v = a1.v join t200v a3 on a3.id = a0.v join t0v a4 on a4.id = a3.id where a0.v > 2
select count(*) from t2000v a0 join t2000x a1 on a1.id = a0.v join t200u a2 on a2.v = a1.id where a0.v > 2 and a0.id = 3
select a0.id from t5x a0 join t200u a1 on a1.v = a0.id join t0n a2 on a2.v = a1.v where a1.v < 4 and a2.v between 2 and 5 order by a1.v desc
select count(*) from t0x a0 join t200v a1 on a1.id = a0.v join t200x a2 on a2.id = a1.id join t5n a3 on a3.id = a2.id join t2000u a4 on a4.id = a0.v where a0.id = 0 and a0.v = 0
select count(*) from t5u a0 join t200v a1 on a1.id = a0.v join t20n a2 on a2.id = a0.v where a2.id = 0
select count(*) from t20u a0 join t1x a1 on a1.v = a0.v where a0.id = 3 and a0.v = 3
select count(*) from t20v a0 join t200u a1 on a1.v = a0.v join t1x a2 on a2.id = a0.id join t5x a3 on a3.v = a1.id where a2.v between 2 and 5 and a2.id between 2 and 5
select count(*) from t2000x a0 join t1n a1 on a1.v = a0.v join t20x a2 on a2.v = a1.id join t200x a3 on a3.id = a1.id where a0.v = 0 and a2.v = 0
select a0.id from t0u a0 join t1n a1 on a1.id = a0.v join t20u a2 on a2.id = a1.id join t0x a3 on a3.v = a2.id where a3.v between 2 and 5 order by a1.v
select count(*) from t20x a0 join t1x a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id join t2000u a3 on a3.id = a2.id where a1.id = 0
select a0.id from t5u a0 join t2000n a1 on a1.v = a0.id join t20u a2 on a2.v = a0.v join t0x a3 on a3.id = a0.id where a2.v < 4 and a3.id between 2 and 5 order by a2.v asc
select count(*) from t200v a0 join t2000u a1 on a1.id = a0.v join t5x a2 on a2.v = a1.id join t1x a3 on a3.v = a1.v join t5n a4 on a4.v = a0.v where a3.v < 4
select count(*) from t5u a0 join t1u a1 on a1.v = a0.v join t0u a2 on a2.v = a0.v where a1.id between 2 and 5 and a1.v < 4 and a2.id > 2
select a0.id from t0v a0 join t0x a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id where a1.id between 2 and 5 and a2.v between 2 and 5 order by a1.id desc, a2.v desc
select count(*) from t1v a0 join t0v a1 on a1.id = a0.id join t0n a2 on a2.id = a1.id where a0.id > 100
select a0.id from t200u a0 join t0u a1 on a1.id = a0.id join t2000v a2 on a2.id = a0.id where a1.v < 4 and a2.id > 2 order by a0.v desc
select a0.id from t200n a0 join t5n a1 on a1.id = a0.id join t2000x a2 on a2.v = a0.v join t20x a3 on a3.id = a2.id where a0.v between 2 and 5 and a3.id = 3 order by a2.v desc
select count(*) from t20n a0 join t200x a1 on a1.id = a0.id join t1v a2 on a2.id = a0.v where a0.v = 0 and a2.id >= 1
select count(*) from t0u a0 join t20x a1 on a1.id = a0.id join t5u a2 on a2.id = a0.v join t20v a3 on a3.id = a2.v where a1.v = 3 and a3.v > 2 and a3.id = 3
select a0.id from t200v a0 join t200u a1 on a1.v = a0.id join t1v a2 on a2.v = a1.id where a0.id = 3 and a1.v between 2 and 5 order by a1.v asc
select a0.id from t5u a0 join t5n a1 on a1.v = a0.id join t20u a2 on a2.v = a0.id join t1n a3 on a3.id = a1.id where a1.v between 2 and 5 and a0.v between 2 and 5 order by a3.v asc
select count(*) from t200v a0 join t0v a1 on a1.id = a0.id join t200n a2 on a2.v = a0.id where a0.id between 2 and 5 and a1.id between 2 and 5 and a2.v >= 1
select count(*) from t200x a0 join t1u a1 on a1.v = a0.id join t2000x a2 on a2.v = a1.v join t20x a3 on a3.id = a0.v join t1x a4 on a4.id = a2.id where a1.v >= 1
select count(*) from t200n a0 join t200v a1 on a1.v = a0.v join t20n a2 on a2.v = a0.v where a1.id = 3 and a0.v > 2
select count(*) from t2000x a0 join t2000n a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id where a1.v = 3 and a1.v > 2 and a0.id <= 5
select a0.id from t1u a0 join t0x a1 on a1.v = a0.v join t20v a2 on a2.id = a0.id where a1.v between 2 and 5 order by a0.v asc, a1.id desc
select a0.id from t2000v a0 join t20v a1 on a1.id = a0.id join t0v a2 on a2.id = a1.v where a1.id between 2 and 5 and a2.id = 3 order by a1.id desc
select count(*) from t20x a0 join t2000v a1 on a1.v = a0.id join t1x a2 on a2.v = a1.id where a0.v = 3 and a1.id <= 5
select count(*) from t2000x a0 join t2000v a1 on a1.v = a0.id join t0u a2 on a2.v = a1.id where a2.v = 3 and a0.id > 100 and a0.v >= 1 and a1.id > 100
select a0.id from t0x a0 join t1v a1 on a1.v = a0.v join t5u a2 on a2.id = a0.v join t200n a3 on a3.id = a0.id join t0v a4 on a4.id = a0.id where a4.id < 4 and a1.id > 2 order by a2.v asc
select count(*) from t1u a0 join t5v a1 on a1.v = a0.id join t200n a2 on a2.v = a1.id join t20v a3 on a3.id = a1.v where a2.v between 2 and 5 and a2.v > 2 and a3.id = 3
select count(*) from t5v a0 join t0x a1 on a1.v = a0.id join t20v a2 on a2.v = a0.v where a2.id > 100 and a1.id > 2 and a1.v <= 5
select a0.id from t5x a0 join t5n a1 on a1.id = a0.id join t5v a2 on a2.id = a1.id where a0.v < 4 and a2.id < 4 order by a0.v asc
select count(*) from t5u a0 join t1x a1 on a1.v = a0.id join t0x a2 on a2.id = a0.v join t200u a3 on a3.v = a1.id join t200n a4 on a4.v = a1.id where a1.id > 2 and a1.id <= 5
select count(*) from t20u a0 join t200u a1 on a1.id = a0.v join t2000u a2 on a2.v = a0.v where a1.id < 4 and a1.v between 2 and 5
select a0.id from t20v a0 join t200x a1 on a1.id = a0.id join t2000v a2 on a2.id = a0.id join t1n a3 on a3.id = a0.id where a0.id = 3 order by a3.v asc
select a0.id from t1v a0 join t1x a1 on a1.id = a0.id join t20x a2 on a2.id = a0.v where a0.id = 3 and a2.id < 4 order by a2.v asc
select count(*) from t20n a0 join t5n a1 on a1.id = a0.id join t20v a2 on a2.id = a1.id join t0x a3 on a3.id = a2.id join t2000v a4 on a4.v = a2.v where a1.id <= 5 and a1.v between 2 and 5 and a3.v = 0 and a3.id > 2
select count(*) from t0x a0 join t0n a1 on a1.id = a0.id join t20v a2 on a2.id = a0.id where a0.v <= 5 and a0.id < 4 and a1.v between 2 and 5
select count(*) from t1x a0 join t0u a1 on a1.v = a0.id join t2000v a2 on a2.id = a0.id where a1.id <= 5 and a1.v >= 1
select a0.id from t2000x a0 join t1x a1 on a1.id = a0.v join t0x a2 on a2.id = a0.id join t200x a3 on a3.id = a1.id where a3.id between 2 and 5 order by a2.v asc, a3.v
select count(*) from t2000v a0 join t200u a1 on a1.v = a0.id join t200v a2 on a2.id = a0.id where a2.id < 4 and a2.id < 4
select count(*) from t200v a0 join t20v a1 on a1.id = a0.id join t0u a2 on a2.v = a0.v where a0.id <= 5 and a1.id > 2
select a0.id from t2000v a0 join t5x a1 on a1.id = a0.id join t1u a2 on a2.id = a0.v where a0.id = 3 and a2.v = 3 order by a0.id desc
select a0.id from t2000n a0 join t200v a1 on a1.v = a0.id join t2000v a2 on a2.id = a0.v join t5u a3 on a3.v = a0.v where a3.v < 4 order by a3.v desc
select a0.id from t200n a0 join t200x a1 on a1.id = a0.v join t0v a2 on a2.id = a0.v where a2.id between 2 and 5 and a1.v = 3 order by a1.v desc
select count(*) from t200x a0 join t1n a1 on a1.id = a0.id join t0v a2 on a2.id = a1.v where a2.id <= 5 and a1.v = 0
select count(*) from t5x a0 join t2000u a1 on a1.v = a0.v join t20v a2 on a2.v = a0.id join t1x a3 on a3.v = a1.id join t200n a4 on a4.id = a0.id where a0.v > 2 and a2.v <= 5 and a2.id = 0 and a1.v < 4
select a0.id from t200x a0 join t2000x a1 on a1.id = a0.v join t2000n a2 on a2.id = a1.v join t1x a3 on a3.id = a1.v where a1.id > 2 and a0.id > 2 order by a2.v asc
select a0.id from t1n a0 join t2000u a1 on a1.v = a0.id join t200u a2 on a2.v = a0.id join t20u a3 on a3.id = a2.v join t5x a4 on a4.v = a2.id where a4.id = 3 and a2.v = 3 order by a3.v asc
select a0.id from t20n a0 join t200v a1 on a1.id = a0.v join t2000n a2 on a2.id = a1.id where a2.v > 2 order by a1.id desc
select a0.id from t0v a0 join t2000v a1 on a1.id = a0.v join t20v a2 on a2.id = a1.id join t5x a3 on a3.id = a2.id join t5u a4 on a4.v = a3.id where a1.id between 2 and 5 order by a2.id desc
select a0.id from t0n a0 join t200n a1 on a1.id = a0.v join t2000x a2 on a2.id = a0.v join t5u a3 on a3.v = a2.id where a1.v > 2 and a0.v between 2 and 5 order by a2.id, a3.v
select a0.id from t20x a0 join t200n a1 on a1.id = a0.id join t20u a2 on a2.id = a0.v order by a0.id
select a0.id from t1v a0 join t0x a1 on a1.id = a0.v join t5u a2 on a2.id = a1.id order by a1.id asc, a0.id
select a0.id from t1u a0 join t20x a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id where a0.v > 2 order by a2.v asc, a1.v desc
select a0.id from t1u a0 join t1x a1 on a1.id = a0.id join t5u a2 on a2.v = a0.v join t2000u a3 on a3.v = a2.v join t20u a4 on a4.v = a1.id order by a4.v asc
select a0.id from t0v a0 join t5u a1 on a1.id = a0.id join t200u a2 on a2.id = a1.id order by a0.id
select a0.id from t20x a0 join t2000n a1 on a1.id = a0.v join t1x a2 on a2.id = a0.v where a1.v between 2 and 5 and a2.v = 3 order by a2.id desc, a0.id asc
select a0.id from t0v a0 join t1v a1 on a1.id = a0.v join t1u a2 on a2.id = a1.v order by a1.id
select a0.id from t20u a0 join t200v a1 on a1.v = a0.id join t0x a2 on a2.id = a0.id where a1.id > 2 order by a2.id desc, a1.id asc
select a0.id from t5x a0 join t1v a1 on a1.v = a0.id join t1n a2 on a2.id = a1.id order by a2.v asc, a1.id asc
select a0.id from t200u a0 join t200x a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id order by a1.id asc
select a0.id from t0u a0 join t5u a1 on a1.v = a0.id join t5v a2 on a2.id = a1.id order by a1.v, a0.v
select a0.id from t200x a0 join t1u a1 on a1.id = a0.id join t1n a2 on a2.id = a0.v where a1.v > 2 order by a0.id
select a0.id from t2000v a0 join t1n a1 on a1.v = a0.id join t1u a2 on a2.id = a0.v join t5v a3 on a3.id = a1.id join t5u a4 on a4.v = a1.id order by a3.id asc
select a0.id from t0n a0 join t200u a1 on a1.v = a0.id join t5u a2 on a2.id = a1.id where a0.v between 2 and 5 and a2.v > 2 order by a2.v desc, a1.v asc
select a0.id from t0n a0 join t200u a1 on a1.id = a0.id join t5u a2 on a2.id = a1.id join t1u a3 on a3.id = a2.v join t5n a4 on a4.id = a3.v order by a3.v desc, a0.v
select a0.id from t0v a0 join t0n a1 on a1.id = a0.id join t2000x a2 on a2.v = a0.id order by a2.v asc
select a0.id from t1u a0 join t0u a1 on a1.v = a0.id join t20x a2 on a2.v = a0.id where a0.v < 4 order by a1.v
select a0.id from t1u a0 join t200x a1 on a1.id = a0.id join t5u a2 on a2.v = a0.id order by a0.v asc, a2.v asc
select a0.id from t200n a0 join t200u a1 on a1.v = a0.v join t0n a2 on a2.id = a0.v where a2.v between 2 and 5 order by a0.v asc
select a0.id from t200x a0 join t20u a1 on a1.id = a0.id join t2000x a2 on a2.id = a1.v order by a0.id, a1.v desc
select a0.id from t0n a0 join t200n a1 on a1.id = a0.v join t20v a2 on a2.id = a1.id order by a0.v asc
select a0.id from t200v a0 join t0x a1 on a1.id = a0.v join t20x a2 on a2.id = a0.v order by a2.id asc
select a0.id from t1n a0 join t2000x a1 on a1.id = a0.id join t0x a2 on a2.v = a1.id order by a1.id desc, a2.v asc
select a0.id from t20v a0 join t20x a1 on a1.id = a0.id join t200x a2 on a2.v = a0.id join t20u a3 on a3.id = a2.id join t200u a4 on a4.id = a1.id where a2.v between 2 and 5 order by a2.v, a0.id
select a0.id from t20n a0 join t5x a1 on a1.v = a0.id join t2000x a2 on a2.id = a1.v order by a2.id asc, a0.v desc
select a0.id from t20v a0 join t1n a1 on a1.id = a0.id join t0x a2 on a2.v = a0.id order by a0.id
select a0.id from t2000v a0 join t0x a1 on a1.v = a0.id join t0u a2 on a2.id = a1.v order by a1.v asc, a2.v desc
select a0.id from t1u a0 join t0v a1 on a1.id = a0.id join t1n a2 on a2.id = a0.id join t200x a3 on a3.v = a1.v order by a0.v, a1.id desc
select a0.id from t2000v a0 join t5x a1 on a1.id = a0.id join t2000x a2 on a2.v = a0.id join t1u a3 on a3.id = a0.id join t1n a4 on a4.id = a3.v where a4.v > 2 and a3.v between 2 and 5 order by a0.id asc
select a0.id from t200x a0 join t0x a1 on a1.id = a0.id join t0u a2 on a2.id = a0.id order by a1.id asc
select a0.id from t1v a0 join t2000u a1 on a1.id = a0.id join t5x a2 on a2.id = a1.id where a2.v = 3 and a1.v < 4 order by a0.id asc
select a0.id from t5u a0 join t1u a1 on a1.id = a0.v join t1x a2 on a2.id = a1.id where a1.v = 3 and a0.v > 2 order by a2.id desc
select a0.id from t5v a0 join t20n a1 on a1.v = a0.id join t1v a2 on a2.id = a0.v join t0x a3 on a3.v = a1.id order by a3.id desc, a2.id asc
select a0.id from t0n a0 join t1v a1 on a1.id = a0.id join t2000n a2 on a2.id = a1.id join t5v a3 on a3.id = a0.id order by a1.id desc
select a0.id from t20x a0 join t5v a1 on a1.v = a0.id join t0x a2 on a2.id = a0.id where a2.v > 2 and a1.id between 2 and 5 order by a0.id
select a0.id from t5u a0 join t0v a1 on a1.id = a0.id join t20n a2 on a2.v = a1.v where a0.v > 2 order by a1.id, a0.v
select a0.id from t0x a0 join t2000u a1 on a1.id = a0.id join t20x a2 on a2.id = a0.id join t20n a3 on a3.v = a0.id order by a0.v desc, a3.v
select a0.id from t20v a0 join t0n a1 on a1.v = a0.id join t5n a2 on a2.id = a0.id join t1v a3 on a3.id = a2.id order by a0.id
select a0.id from t1x a0 join t5x a1 on a1.id = a0.v join t2000n a2 on a2.id = a0.id join t200v a3 on a3.v = a0.id join t200u a4 on a4.id = a0.id order by a0.id asc
select a0.id from t0x a0 join t1x a1 on a1.id = a0.v join t0u a2 on a2.id = a1.id order by a1.id
select a0.id from t1n a0 join t5x a1 on a1.v = a0.id join t0u a2 on a2.id = a1.id join t2000u a3 on a3.v = a0.id join t200n a4 on a4.v = a3.id where a4.v between 2 and 5 and a0.v < 4 order by a1.v
select a0.id from t5n a0 join t0u a1 on a1.id = a0.v join t1x a2 on a2.v = a1.id join t20u a3 on a3.v = a2.id where a3.v = 3 and a0.v = 3 order by a2.v desc
select a0.id from t1x a0 join t5n a1 on a1.v = a0.v join t5x a2 on a2.v = a1.id join t20n a3 on a3.id = a0.v where a0.v = 3 order by a2.v, a1.v desc
select a0.id from t2000n a0 join t5u a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id join t20x a3 on a3.id = a2.id join t5x a4 on a4.v = a3.id order by a3.id desc
select a0.id from t0v a0 join t1n a1 on a1.id = a0.id join t1u a2 on a2.v = a0.id join t5v a3 on a3.id = a0.id order by a3.id desc, a0.id desc
select a0.id from t2000n a0 join t2000x a1 on a1.id = a0.id join t5n a2 on a2.id = a0.v join t2000u a3 on a3.v = a0.v join t1x a4 on a4.id = a2.id where a2.v between 2 and 5 and a4.id > 2 order by a3.v, a0.v asc
select a0.id from t5v a0 join t0x a1 on a1.id = a0.v join t5u a2 on a2.v = a0.id join t1u a3 on a3.v = a2.id where a1.v > 2 order by a1.id
select a0.id from t2000n a0 join t0u a1 on a1.v = a0.id join t5n a2 on a2.v = a1.id join t20u a3 on a3.id = a2.id join t20v a4 on a4.v = a0.id where a4.id < 4 order by a1.v desc, a4.id desc
select a0.id from t200x a0 join t20v a1 on a1.id = a0.id join t2000u a2 on a2.id = a0.id where a0.v = 3 and a1.id > 2 order by a1.id, a0.id asc
select a0.id from t1v a0 join t0n a1 on a1.id = a0.id join t20n a2 on a2.v = a1.id where a1.v between 2 and 5 order by a1.v, a2.v desc
select a0.id from t5u a0 join t0v a1 on a1.id = a0.id join t5x a2 on a2.id = a1.id where a0.v > 2 order by a1.id asc, a0.v asc
select a0.id from t0n a0 join t20v a1 on a1.v = a0.v join t5v a2 on a2.v = a0.id where a1.id between 2 and 5 and a2.id > 2 order by a0.v asc, a1.id desc
select a0.id from t20x a0 join t0x a1 on a1.id = a0.id join t5u a2 on a2.id = a0.id order by a1.id asc
select a0.id from t2000x a0 join t2000u a1 on a1.id = a0.id join t20n a2 on a2.id = a1.id order by a0.id desc, a2.v
select a0.id from t200u a0 join t2000n a1 on a1.id = a0.v join t0x a2 on a2.v = a0.id where a1.v = 3 and a0.v between 2 and 5 order by a0.v desc, a1.v asc
select a0.id from t0v a0 join t200v a1 on a1.id = a0.v join t20u a2 on a2.id = a0.id order by a1.id asc
select a0.id from t2000n a0 join t20v a1 on a1.id = a0.id join t200x a2 on a2.id = a0.v join t1x a3 on a3.id = a1.v join t0u a4 on a4.v = a1.v order by a4.v asc
select a0.id from t0n a0 join t20u a1 on a1.v = a0.v join t200v a2 on a2.id = a1.id join t20n a3 on a3.v = a0.id order by a0.id desc
select a0.id from t2000n a0 join t5x a1 on a1.id = a0.id join t1v a2 on a2.id = a0.v join t2000v a3 on a3.v = a2.id order by a3.v asc
select a0.id from t5v a0 join t200v a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.id join t20n a3 on a3.id = a0.id where a1.id > 2 and a3.v = 3 order by a1.id asc, a2.v desc
select a0.id from t0x a0 join t200u a1 on a1.id = a0.id join t0n a2 on a2.v = a1.id order by a1.id asc, a2.v
select a0.id from t200v a0 join t20v a1 on a1.id = a0.id join t20u a2 on a2.v = a0.id join t1v a3 on a3.v = a2.id join t2000n a4 on a4.id = a2.v order by a1.v
select a0.id from t2000v a0 join t0n a1 on a1.id = a0.id join t200n a2 on a2.id = a1.v order by a1.id desc, a2.v
select a0.id from t5v a0 join t1x a1 on a1.v = a0.id join t1n a2 on a2.v = a1.v join t20u a3 on a3.id = a0.v order by a3.id asc
select a0.id from t0u a0 join t20u a1 on a1.id = a0.v join t20x a2 on a2.id = a1.v order by a0.id desc
select a0.id from t200v a0 join t200u a1 on a1.id = a0.id join t1v a2 on a2.v = a0.v join t0n a3 on a3.v = a0.id order by a2.id, a0.v
select a0.id from t20x a0 join t5n a1 on a1.id = a0.id join t20n a2 on a2.v = a1.v join t0u a3 on a3.id = a2.id where a1.v = 3 and a2.v = 3 order by a2.id
select a0.id from t20n a0 join t0n a1 on a1.id = a0.v join t2000v a2 on a2.id = a1.v join t2000u a3 on a3.v = a2.v order by a0.id desc
select a0.id from t5n a0 join t1n a1 on a1.id = a0.id join t0n a2 on a2.v = a0.id join t20n a3 on a3.id = a1.id order by a3.id desc, a2.v desc
select a0.id from t0n a0 join t200u a1 on a1.v = a0.v join t0v a2 on a2.id = a0.id where a2.id between 2 and 5 and a0.v = 3 order by a0.id desc, a2.id asc
select a0.id from t20n a0 join t5u a1 on a1.id = a0.v join t0n a2 on a2.id = a0.v join t200n a3 on a3.id = a1.v where a1.v > 2 order by a0.id desc
select a0.id from t200u a0 join t1n a1 on a1.v = a0.id join t5x a2 on a2.id = a0.v where a0.v > 2 order by a1.id
select a0.id from t20v a0 join t5n a1 on a1.id = a0.id join t0v a2 on a2.v = a1.v where a0.id > 2 and a2.id between 2 and 5 order by a0.v asc
select a0.id from t5v a0 join t20u a1 on a1.v = a0.id join t1x a2 on a2.id = a0.id where a1.v = 3 order by a1.id asc, a2.id asc
select a0.id from t20u a0 join t2000u a1 on a1.id = a0.id join t20n a2 on a2.id = a0.id order by a2.id desc, a0.v desc
select a0.id from t5n a0 join t200v a1 on a1.id = a0.v join t20n a2 on a2.id = a0.id order by a0.id desc
select a0.id from t2000x a0 join t0v a1 on a1.id = a0.id join t200v a2 on a2.id = a0.id join t20u a3 on a3.v = a2.id where a3.v between 2 and 5 and a0.v < 4 order by a1.id desc, a3.id asc
select a0.id from t1n a0 join t2000v a1 on a1.id = a0.id join t20u a2 on a2.v = a0.id order by a1.v, a2.v asc
select a0.id from t0n a0 join t5u a1 on a1.id = a0.id join t5n a2 on a2.id = a0.v join t20n a3 on a3.id = a2.id where a1.v = 3 order by a1.id
select a0.id from t0u a0 join t5v a1 on a1.id = a0.id join t20v a2 on a2.v = a0.id where a0.v > 2 order by a0.id
select a0.id from t0x a0 join t0n a1 on a1.id = a0.v join t20u a2 on a2.v = a1.id order by a2.id
select a0.id from t2000v a0 join t1u a1 on a1.v = a0.id join t5v a2 on a2.id = a1.id order by a0.id, a2.v asc
select a0.id from t0x a0 join t5n a1 on a1.id = a0.v join t20v a2 on a2.v = a0.v order by a0.v desc, a1.id
select a0.id from t5v a0 join t2000u a1 on a1.v = a0.id join t0v a2 on a2.id = a1.id join t1v a3 on a3.v = a0.id order by a0.v asc
select a0.id from t0x a0 join t5v a1 on a1.id = a0.id join t200n a2 on a2.v = a0.v order by a1.v desc
select a0.id from t5u a0 join t1x a1 on a1.v = a0.v join t20u a2 on a2.v = a1.v where a2.v < 4 order by a0.v asc, a2.id desc
select a0.id from t5v a0 join t0u a1 on a1.v = a0.v join t2000u a2 on a2.v = a1.v join t0n a3 on a3.id = a0.v where a0.id < 4 order by a2.id asc, a0.id
select a0.id from t0x a0 join t0u a1 on a1.v = a0.id join t0v a2 on a2.id = a1.id join t0n a3 on a3.v = a0.v join t20u a4 on a4.v = a0.v order by a3.id asc, a0.id desc
select a0.id from t2000v a0 join t20n a1 on a1.id = a0.v join t1u a2 on a2.v = a1.id join t5n a3 on a3.id = a1.id order by a2.id desc
select a0.id from t2000u a0 join t0u a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.id join t200n a3 on a3.id = a2.id join t20v a4 on a4.v = a2.id order by a4.v, a1.v
select a0.id from t1v a0 join t200x a1 on a1.v = a0.id join t200v a2 on a2.id = a1.id order by a0.v, a1.id desc
select a0.id from t0x a0 join t0v a1 on a1.v = a0.v join t0n a2 on a2.id = a1.v join t1v a3 on a3.v = a1.id join t1u a4 on a4.id = a2.id order by a4.id asc, a0.id asc
select a0.id from t5x a0 join t0v a1 on a1.id = a0.v join t5u a2 on a2.id = a0.id join t1u a3 on a3.v = a1.id where a1.id > 2 order by a1.v asc, a2.v asc
select a0.id from t0u a0 join t2000v a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.v order by a0.id asc, a2.v
select a0.id from t1n a0 join t20v a1 on a1.id = a0.v join t0v a2 on a2.id = a1.id order by a0.id
select a0.id from t5x a0 join t5u a1 on a1.v = a0.id join t200n a2 on a2.id = a1.id where a2.v = 3 order by a2.id desc
select a0.id from t0n a0 join t200v a1 on a1.v = a0.id join t5n a2 on a2.id = a0.id where a0.v = 3 and a1.id > 2 order by a1.v
select count(*) from c200x a0 join c5c a1 on a1.id = a0.id join c200c a2 on a2.v = a0.v where a1.w = 3
select count(*) from c1d a0 join c2000r a1 on a1.id = a0.id join c20r a2 on a2.id = a0.v
select count(*) from c1r a0 join c200x a1 on a1.id = a0.id join c5r a2 on a2.v = a1.v join c200q a3 on a3.id = a0.id
select count(*) from c2000q a0 join c20x a1 on a1.id = a0.v join c5q a2 on a2.id = a0.v
select count(*) from c200c a0 join c2000d a1 on a1.v = a0.id join c5d a2 on a2.id = a1.id
select a1.id from c2000d a0 join c5x a1 on a1.id = a0.id join c5c a2 on a2.id = a0.id join c2000c a3 on a3.id = a0.id where a0.w = 0 order by a1.id
select count(*) from c20q a0 join c20r a1 on a1.id = a0.id join c1x a2 on a2.id = a1.id
select count(*) from c20q a0 join c1x a1 on a1.v = a0.id join c20c a2 on a2.v = a0.id
select a0.id from c20d a0 join c2000q a1 on a1.id = a0.id join c200x a2 on a2.v = a0.id where a0.w between 2 and 5 order by a0.v
select a0.id from c5r a0 join c5x a1 on a1.id = a0.id join c200x a2 on a2.v = a1.v order by a0.v
select count(*) from c5c a0 join c5q a1 on a1.id = a0.id join c1d a2 on a2.v = a0.id join c20c a3 on a3.id = a2.v
select count(*) from c200c a0 join c200q a1 on a1.id = a0.id join c1x a2 on a2.v = a0.id where a2.id < 4
select a1.id from c20x a0 join c2000c a1 on a1.id = a0.id join c200x a2 on a2.id = a0.v join c200c a3 on a3.id = a0.id where a0.v > 2 order by a1.v
select count(*) from c20r a0 join c2000q a1 on a1.id = a0.id join c1c a2 on a2.id = a1.id where a0.w < 4
select count(*) from c2000q a0 join c5q a1 on a1.v = a0.id join c2000q a2 on a2.id = a0.id join c200x a3 on a3.id = a1.v where a3.v between 2 and 5
select count(*) from c20c a0 join c20d a1 on a1.id = a0.id join c20d a2 on a2.id = a0.id where a1.w between 2 and 5
select count(*) from c200x a0 join c200r a1 on a1.id = a0.id join c20d a2 on a2.id = a0.id where a0.w = 3
select count(*) from c5d a0 join c200q a1 on a1.id = a0.id join c2000q a2 on a2.id = a0.id where a1.w > 2
select a0.id from c2000c a0 join c2000q a1 on a1.id = a0.id join c2000x a2 on a2.id = a1.id order by a0.v
select a2.id from c1x a0 join c200r a1 on a1.id = a0.id join c2000r a2 on a2.id = a1.id order by a2.id desc
select count(*) from c1c a0 join c5x a1 on a1.id = a0.id join c20d a2 on a2.id = a0.id join c200r a3 on a3.id = a1.v where a3.w = 3
select count(*) from c200x a0 join c5x a1 on a1.id = a0.id join c200r a2 on a2.id = a0.v where a0.id between 2 and 5
select count(*) from c5q a0 join c200q a1 on a1.id = a0.id join c1c a2 on a2.id = a1.id join c2000r a3 on a3.id = a2.id where a2.w < 4
select a2.id from c200x a0 join c5c a1 on a1.v = a0.v join c200d a2 on a2.id = a0.id order by a2.id
select a2.id from c1x a0 join c200x a1 on a1.id = a0.id join c5d a2 on a2.id = a0.v order by a2.id
select a1.id from c20d a0 join c20d a1 on a1.v = a0.v join c1d a2 on a2.id = a0.id where a1.id = 0 order by a1.id desc
select a1.id from c5x a0 join c2000d a1 on a1.id = a0.v where a0.v = 0 order by a1.id desc
select a1.id from c2000d a0 join c2000d a1 on a1.id = a0.id join c2000x a2 on a2.id = a1.v where a1.v between 2 and 5 order by a1.id
select count(*) from c20q a0 join c1d a1 on a1.id = a0.id join c5q a2 on a2.id = a0.id join c2000r a3 on a3.id = a2.id
select a1.id from c20q a0 join c200x a1 on a1.v = a0.id join c1q a2 on a2.v = a1.id order by a1.v
select count(*) from c5x a0 join c5r a1 on a1.id = a0.v join c5d a2 on a2.id = a0.id
select a0.id from c1r a0 join c5q a1 on a1.id = a0.v join c1q a2 on a2.id = a1.id where a0.w = 0 order by a0.v desc
select count(*) from c200r a0 join c2000q a1 on a1.id = a0.id join c2000d a2 on a2.id = a1.id where a2.w < 4
select count(*) from c5x a0 join c2000c a1 on a1.v = a0.id join c2000d a2 on a2.id = a1.v
select count(*) from c200d a0 join c1r a1 on a1.v = a0.id join c20x a2 on a2.id = a1.v
select count(*) from c5d a0 join c200x a1 on a1.id = a0.v join c20r a2 on a2.v = a0.id
select count(*) from c5c a0 join c20q a1 on a1.id = a0.v join c20c a2 on a2.id = a1.id join c2000x a3 on a3.v = a0.v
select a0.id from c5x a0 join c200q a1 on a1.id = a0.v join c2000x a2 on a2.id = a0.id where a0.id = 0 and a1.w = 3 order by a0.v desc
select count(*) from c20r a0 join c2000r a1 on a1.id = a0.v join c5r a2 on a2.id = a0.v
select count(*) from c2000d a0 join c5r a1 on a1.v = a0.v join c5q a2 on a2.id = a1.v
select count(*) from c200c a0 join c2000d a1 on a1.id = a0.id join c5q a2 on a2.v = a1.id
select a0.id from c2000d a0 join c200r a1 on a1.id = a0.id join c200x a2 on a2.id = a0.v order by a0.id desc
select a2.id from c1d a0 join c1d a1 on a1.id = a0.v join c2000x a2 on a2.v = a0.id order by a2.v
select count(*) from c20x a0 join c20r a1 on a1.id = a0.id join c2000d a2 on a2.id = a1.id
select count(*) from c200x a0 join c5q a1 on a1.id = a0.id where a0.w > 2
select a2.id from c200q a0 join c2000r a1 on a1.v = a0.id join c20r a2 on a2.v = a0.id order by a2.v desc
select count(*) from c2000c a0 join c200c a1 on a1.id = a0.id join c1r a2 on a2.v = a0.id
select count(*) from c2000r a0 join c20x a1 on a1.id = a0.v join c5d a2 on a2.v = a1.id where a1.v = 3
select count(*) from c2000r a0 join c5d a1 on a1.id = a0.id join c200x a2 on a2.id = a0.id where a2.v = 0
select count(*) from c200x a0 join c20q a1 on a1.id = a0.id join c20c a2 on a2.v = a1.id
select a2.id from c1x a0 join c1x a1 on a1.id = a0.id join c200c a2 on a2.id = a1.id order by a2.id desc
select a2.id from c200x a0 join c1x a1 on a1.id = a0.v join c200c a2 on a2.id = a1.id order by a2.v
select count(*) from c200c a0 join c2000d a1 on a1.v = a0.v join c2000d a2 on a2.id = a1.id where a2.v = 3
select count(*) from c2000d a0 join c200r a1 on a1.id = a0.v join c200d a2 on a2.id = a0.id where a2.v = 3
select count(*) from c200x a0 join c5d a1 on a1.v = a0.id join c200q a2 on a2.v = a0.id where a2.w = 0
select count(*) from c1q a0 join c2000d a1 on a1.id = a0.id join c200r a2 on a2.id = a1.id
select a3.id from c20c a0 join c200x a1 on a1.v = a0.id join c2000r a2 on a2.id = a0.id join c5x a3 on a3.v = a0.id order by a3.id desc
select count(*) from c2000d a0 join c20x a1 on a1.id = a0.id join c5r a2 on a2.v = a0.v
select count(*) from c5d a0 join c200r a1 on a1.id = a0.v join c20q a2 on a2.id = a1.id where a0.id between 2 and 5
select a1.id from c5d a0 join c1r a1 on a1.id = a0.v join c5r a2 on a2.v = a0.v where a0.w between 2 and 5 order by a1.id
select count(*) from c1r a0 join c200d a1 on a1.v = a0.id join c1r a2 on a2.id = a0.v
select count(*) from c2000c a0 join c5r a1 on a1.id = a0.id join c5q a2 on a2.id = a1.id join c2000q a3 on a3.v = a0.id where a3.v between 2 and 5
select count(*) from c2000q a0 join c20x a1 on a1.id = a0.v join c1q a2 on a2.id = a0.id
select count(*) from c5r a0 join c5q a1 on a1.id = a0.v join c20x a2 on a2.id = a0.id where a1.w < 4
select count(*) from c20r a0 join c5c a1 on a1.id = a0.v join c2000d a2 on a2.v = a0.id where a2.w = 3
select count(*) from c1x a0 join c200r a1 on a1.id = a0.id join c200d a2 on a2.id = a1.v where a1.w = 0
select count(*) from c5x a0 join c2000r a1 on a1.v = a0.v join c1c a2 on a2.id = a1.id where a0.w = 0
select count(*) from c5r a0 join c20r a1 on a1.id = a0.id join c20q a2 on a2.id = a0.v
select count(*) from c20d a0 join c1r a1 on a1.v = a0.v join c20q a2 on a2.v = a0.id join c5d a3 on a3.id = a2.id
select count(*) from c5q a0 join c200d a1 on a1.id = a0.id join c1x a2 on a2.id = a0.v where a2.v between 2 and 5
select count(*) from c200r a0 join c1x a1 on a1.v = a0.v join c5d a2 on a2.id = a0.id where a2.w < 4 and a1.w = 3
select a2.id from c20q a0 join c2000c a1 on a1.id = a0.v join c5r a2 on a2.id = a1.id where a0.v < 4 order by a2.id desc
select a0.id from c200d a0 join c20r a1 on a1.id = a0.id join c1d a2 on a2.v = a1.v order by a0.id
select count(*) from c200q a0 join c5d a1 on a1.v = a0.id join c5d a2 on a2.id = a1.id where a0.id = 0
select a2.id from c200q a0 join c1x a1 on a1.id = a0.v join c200x a2 on a2.v = a0.id join c1c a3 on a3.id = a2.v where a3.w = 0 order by a2.v
select a0.id from c20x a0 join c5q a1 on a1.id = a0.id join c5q a2 on a2.v = a1.v join c1r a3 on a3.id = a0.id order by a0.id
select a1.id from c200d a0 join c20c a1 on a1.v = a0.id join c1d a2 on a2.id = a1.id order by a1.v desc
select count(*) from c20x a0 join c20c a1 on a1.v = a0.id join c5q a2 on a2.id = a0.id where a0.v > 2 and a1.v = 0
select count(*) from c1d a0 join c5d a1 on a1.id = a0.id join c200c a2 on a2.v = a0.v where a2.v = 0
select count(*) from c2000d a0 join c2000r a1 on a1.id = a0.id join c20c a2 on a2.id = a1.v join c20d a3 on a3.id = a0.id
select count(*) from c1c a0 join c1c a1 on a1.v = a0.v join c20c a2 on a2.v = a1.id where a1.w = 3
select count(*) from c200r a0 join c20q a1 on a1.id = a0.id where a0.id = 0
select count(*) from c20q a0 join c20q a1 on a1.id = a0.id join c200q a2 on a2.id = a1.v
select a0.id from c20q a0 join c2000q a1 on a1.id = a0.v join c2000x a2 on a2.id = a0.v join c200q a3 on a3.v = a2.v where a2.v = 0 order by a0.v
select count(*) from c200c a0 join c2000x a1 on a1.id = a0.v join c1x a2 on a2.id = a0.id where a1.v > 2
select count(*) from c5d a0 join c5r a1 on a1.id = a0.id join c2000r a2 on a2.v = a1.v
select count(*) from c200r a0 join c20q a1 on a1.v = a0.id join c1c a2 on a2.v = a1.id where a1.w = 0
select a1.id from c200r a0 join c2000c a1 on a1.id = a0.v join c2000q a2 on a2.id = a0.id order by a1.v desc
select a2.id from c5c a0 join c2000q a1 on a1.id = a0.id join c1c a2 on a2.v = a1.v join c1x a3 on a3.id = a2.id order by a2.id
select count(*) from c2000c a0 join c20q a1 on a1.v = a0.id join c200r a2 on a2.v = a1.id join c2000q a3 on a3.v = a0.v
select count(*) from c200c a0 join c1x a1 on a1.id = a0.v join c5c a2 on a2.v = a0.id
select a2.id from c20c a0 join c2000q a1 on a1.id = a0.id join c200x a2 on a2.id = a1.id where a0.id < 4 and a1.w = 3 order by a2.id desc
select count(*) from c5d a0 join c1r a1 on a1.id = a0.v join c2000d a2 on a2.id = a1.id where a0.v < 4
select a2.id from c1q a0 join c2000x a1 on a1.id = a0.id join c200d a2 on a2.id = a1.id where a0.id = 3 order by a2.v desc
select a1.id from c2000r a0 join c5d a1 on a1.v = a0.id join c2000d a2 on a2.v = a1.id where a0.id < 4 order by a1.id desc
select count(*) from c5x a0 join c5d a1 on a1.v = a0.id join c5r a2 on a2.id = a0.id where a1.v < 4
select count(*) from c1q a0 join c1r a1 on a1.v = a0.id join c20x a2 on a2.v = a1.id
select count(*) from c20q a0 join c2000q a1 on a1.id = a0.id join c1q a2 on a2.id = a1.v join c5d a3 on a3.id = a2.id
select a0.id from c200d a0 join c1r a1 on a1.v = a0.v join c20r a2 on a2.id = a0.id where a1.v = 0 order by a0.id desc
select count(*) from c200r a0 join c20q a1 on a1.id = a0.id join c5q a2 on a2.id = a0.v where a1.w = 3
select count(*) from c5r a0 join c2000c a1 on a1.v = a0.id join c1x a2 on a2.id = a1.id where a2.w < 4 and a1.w < 4
select a1.id from c2000q a0 join c200r a1 on a1.id = a0.id join c5d a2 on a2.v = a0.v where a1.w between 2 and 5 order by a1.v desc
select count(*) from c5x a0 join c5c a1 on a1.v = a0.v join c20q a2 on a2.id = a0.id where a1.v < 4
select count(*) from c5c a0 join c5r a1 on a1.id = a0.id join c20x a2 on a2.id = a0.id join c2000d a3 on a3.v = a1.v
select count(*) from c200q a0 join c2000c a1 on a1.id = a0.v join c5r a2 on a2.id = a0.id
select count(*) from c2000x a0 join c1q a1 on a1.id = a0.v join c1d a2 on a2.id = a0.id where a1.id between 2 and 5
select count(*) from c20r a0 join c200r a1 on a1.v = a0.v join c2000x a2 on a2.id = a0.id where a2.w between 2 and 5
select a0.id from c1c a0 join c2000d a1 on a1.v = a0.v join c200x a2 on a2.v = a0.id order by a0.id desc
select count(*) from c20r a0 join c20d a1 on a1.id = a0.id join c1d a2 on a2.v = a0.v
select count(*) from c20r a0 join c200d a1 on a1.id = a0.id join c200x a2 on a2.id = a0.v where a1.v = 3
select count(*) from c200q a0 join c2000d a1 on a1.id = a0.id where a0.id < 4 and a1.w > 2
select count(*) from c200q a0 join c5x a1 on a1.v = a0.id join c5c a2 on a2.v = a1.id where a2.v = 3
select count(*) from c1q a0 join c1c a1 on a1.id = a0.id join c2000q a2 on a2.id = a1.v where a0.w between 2 and 5
select count(*) from c20r a0 join c2000q a1 on a1.id = a0.id join c5r a2 on a2.id = a1.id join c2000r a3 on a3.id = a2.id where a3.id = 3
select a0.id from c20r a0 join c20q a1 on a1.id = a0.id join c2000q a2 on a2.id = a0.v order by a0.id desc
select count(*) from c20r a0 join c5c a1 on a1.id = a0.v where a1.w > 2 and a0.v between 2 and 5
select count(*) from c5d a0 join c200q a1 on a1.id = a0.id join c1r a2 on a2.id = a0.id where a1.id > 2
select count(*) from c200d a0 join c2000r a1 on a1.id = a0.v join c200x a2 on a2.v = a0.id join c20c a3 on a3.v = a2.v where a0.id = 0
select count(*) from c1c a0 join c1d a1 on a1.id = a0.v join c5x a2 on a2.id = a0.id
select a1.id from c200r a0 join c1q a1 on a1.id = a0.id join c1x a2 on a2.id = a0.v join c5x a3 on a3.v = a0.v order by a1.v desc
select count(*) from c20c a0 join c2000c a1 on a1.v = a0.id and a1.id = a0.v join c2000q a2 on a2.id = a1.id and a2.v = a1.v
select count(*) from c20x a0 join c1x a1 on a1.v = a0.id join c5r a2 on a2.id = a0.v and a2.id = a0.v
select count(*) from c5x a0 join c200d a1 on a1.v = a0.id and a1.id = a0.v join c2000c a2 on a2.v = a1.id and a2.v = a1.id where a2.v between 2 and 5
select a0.id from c1d a0 join c1c a1 on a1.id = a0.id join c1c a2 on a2.id = a1.id and a2.id = a0.v order by a0.id desc
select count(*) from c20d a0 join c2000q a1 on a1.v = a0.id and a1.id = a0.id join c200q a2 on a2.id = a1.id and a2.id = a1.id
select count(*) from c5c a0 join c5q a1 on a1.id = a0.id join c5d a2 on a2.v = a1.id and a2.v = a1.id join c1c a3 on a3.id = a1.id
select a0.id from c200d a0 join c200x a1 on a1.v = a0.id and a1.v = a0.v join c20c a2 on a2.id = a1.v and a2.id = a0.id join c2000d a3 on a3.id = a1.id and a3.id = a1.v order by a0.id
select count(*) from c1r a0 join c20d a1 on a1.v = a0.id and a1.v = a0.v join c1d a2 on a2.id = a0.id and a2.id = a0.v join c1d a3 on a3.id = a0.id where a3.v > 2
select a1.id from c1c a0 join c200d a1 on a1.id = a0.v and a1.v = a0.id join c5d a2 on a2.id = a0.v join c20x a3 on a3.id = a2.id order by a1.v desc
select a0.id from c20q a0 join c20x a1 on a1.v = a0.id and a1.id = a0.id join c20x a2 on a2.id = a0.id and a2.v = a0.id order by a0.v desc
select count(*) from c20r a0 join c20q a1 on a1.v = a0.id and a1.id = a0.v join c20r a2 on a2.v = a0.id
select a2.id from c1d a0 join c2000r a1 on a1.id = a0.id and a1.id = a0.v join c5q a2 on a2.id = a1.v order by a2.id desc
select count(*) from c2000d a0 join c5q a1 on a1.v = a0.id and a1.v = a0.id join c200r a2 on a2.id = a1.v join c200c a3 on a3.id = a0.id and a3.v = a1.id
select count(*) from c200d a0 join c2000x a1 on a1.id = a0.id join c200c a2 on a2.id = a0.id and a2.id = a1.id
select count(*) from c1x a0 join c2000x a1 on a1.id = a0.v join c20d a2 on a2.id = a1.id and a2.v = a1.id
select count(*) from c1d a0 join c20c a1 on a1.v = a0.v and a1.id = a0.v join c1c a2 on a2.v = a0.id where a2.w < 4 and a0.w between 2 and 5
select count(*) from c2000r a0 join c1r a1 on a1.id = a0.v join c200d a2 on a2.v = a1.id and a2.v = a1.id
select count(*) from c2000d a0 join c1d a1 on a1.v = a0.v and a1.v = a0.id join c5x a2 on a2.v = a1.id
select count(*) from c5q a0 join c5d a1 on a1.id = a0.v and a1.id = a0.v join c200c a2 on a2.id = a0.id and a2.id = a0.id
select count(*) from c2000q a0 join c200x a1 on a1.v = a0.id and a1.id = a0.v join c20r a2 on a2.id = a0.id join c1c a3 on a3.id = a0.id and a3.id = a0.id where a2.w between 2 and 5
select a0.id from c20c a0 join c2000x a1 on a1.v = a0.id and a1.v = a0.v join c2000x a2 on a2.v = a1.id order by a0.id
select count(*) from c200x a0 join c1r a1 on a1.id = a0.v and a1.id = a0.v join c2000c a2 on a2.id = a0.id and a2.id = a0.v
select count(*) from c20c a0 join c1c a1 on a1.v = a0.id join c2000c a2 on a2.v = a0.id and a2.id = a0.id
select a2.id from c2000q a0 join c200r a1 on a1.v = a0.v and a1.v = a0.v join c1q a2 on a2.v = a1.v and a2.id = a1.id join c20q a3 on a3.id = a2.v and a3.v = a2.id where a3.w = 0 order by a2.id desc
select count(*) from c5r a0 join c20x a1 on a1.id = a0.id and a1.v = a0.v join c20r a2 on a2.v = a1.id
select count(*) from c200q a0 join c2000d a1 on a1.id = a0.id and a1.v = a0.id join c20c a2 on a2.id = a0.id
select count(*) from c200q a0 join c200c a1 on a1.id = a0.v join c20r a2 on a2.id = a1.id and a2.id = a1.v join c1c a3 on a3.v = a2.v and a3.id = a2.id
select count(*) from c2000c a0 join c1r a1 on a1.id = a0.id join c200d a2 on a2.v = a1.id and a2.v = a1.id
select count(*) from c20x a0 join c2000r a1 on a1.id = a0.v and a1.v = a0.id join c20x a2 on a2.v = a0.id and a2.id = a0.id join c1x a3 on a3.id = a2.v
select a1.id from c2000d a0 join c2000c a1 on a1.id = a0.id and a1.v = a0.id join c200d a2 on a2.id = a0.v and a2.v = a0.v order by a1.id
select a0.id from c20d a0 join c20x a1 on a1.id = a0.v and a1.id = a0.id join c20x a2 on a2.id = a0.id and a2.id = a0.id order by a0.v desc
select count(*) from c1x a0 join c5d a1 on a1.v = a0.id and a1.id = a0.id join c1x a2 on a2.id = a1.v join c5d a3 on a3.id = a1.v
select a1.id from c200r a0 join c1r a1 on a1.id = a0.v and a1.id = a0.v join c2000q a2 on a2.v = a1.id and a2.v = a1.id order by a1.v desc
select a1.id from c20c a0 join c5r a1 on a1.id = a0.id join c1r a2 on a2.id = a1.v and a2.v = a1.v where a1.w between 2 and 5 order by a1.id desc
select count(*) from c200d a0 join c200c a1 on a1.id = a0.v and a1.id = a0.v join c200d a2 on a2.id = a0.id and a2.v = a1.v
select count(*) from c5c a0 join c20r a1 on a1.id = a0.v join c2000d a2 on a2.v = a0.v join c2000q a3 on a3.id = a0.id and a3.v = a0.v
select count(*) from c200d a0 join c1d a1 on a1.id = a0.id and a1.id = a0.id join c200d a2 on a2.v = a1.id join c5c a3 on a3.id = a1.v and a3.v = a1.id
select a1.id from c5c a0 join c1q a1 on a1.v = a0.v and a1.id = a0.v join c20r a2 on a2.id = a1.v join c2000d a3 on a3.v = a1.id order by a1.v
select a0.id from c1d a0 join c200r a1 on a1.id = a0.id and a1.id = a0.v where a0.w < 4 order by a0.v
select count(*) from c5d a0 join c200r a1 on a1.id = a0.v and a1.id = a0.v join c1x a2 on a2.v = a1.id and a2.v = a1.v
select count(*) from c2000r a0 join c1r a1 on a1.id = a0.v join c200x a2 on a2.id = a1.id and a2.v = a1.id
select a1.id from c5d a0 join c1r a1 on a1.id = a0.v join c1q a2 on a2.id = a1.id and a2.v = a1.id order by a1.id
select count(*) from c1r a0 join c1q a1 on a1.id = a0.id and a1.id = a0.id join c200x a2 on a2.id = a0.id
select a1.id from c200d a0 join c5c a1 on a1.v = a0.v join c1d a2 on a2.id = a1.id and a2.id = a1.v order by a1.v desc
select count(*) from c2000q a0 join c5x a1 on a1.id = a0.id and a1.v = a0.v join c20c a2 on a2.id = a0.id
select count(*) from c1d a0 join c20c a1 on a1.id = a0.id and a1.v = a0.id join c1x a2 on a2.id = a1.id and a2.id = a0.v join c200d a3 on a3.v = a0.id and a3.id = a0.id
select count(*) from c20d a0 join c2000x a1 on a1.v = a0.v join c5q a2 on a2.v = a0.v and a2.id = a0.id
select count(*) from c20x a0 join c5r a1 on a1.v = a0.id and a1.id = a0.v join c200c a2 on a2.id = a0.v where a2.w < 4
select count(*) from c200d a0 join c2000x a1 on a1.v = a0.id join c1q a2 on a2.v = a0.v and a2.id = a0.id where a2.w = 0
select a0.id from c5c a0 join c200x a1 on a1.id = a0.id and a1.id = a0.id join c200q a2 on a2.id = a1.v where a1.v between 2 and 5 and a2.w = 3 order by a0.id
select count(*) from c20x a0 join c20r a1 on a1.v = a0.id join c2000x a2 on a2.v = a1.v and a2.id = a1.v
select count(*) from c20x a0 join c200d a1 on a1.v = a0.id and a1.id = a0.id join c5r a2 on a2.v = a1.id
select a0.id from c5d a0 join c20r a1 on a1.id = a0.id and a1.id = a0.v join c20d a2 on a2.v = a0.id order by a0.v desc
select count(*) from c20d a0 join c5r a1 on a1.v = a0.id and a1.id = a0.id join c20x a2 on a2.id = a0.v
select count(*) from c1x a0 join c5d a1 on a1.id = a0.v and a1.id = a0.id join c2000q a2 on a2.id = a1.v join c1r a3 on a3.id = a0.id and a3.id = a1.v where a3.w between 2 and 5
select count(*) from c5d a0 join c200q a1 on a1.v = a0.id join c1c a2 on a2.id = a1.v and a2.id = a1.v where a1.w < 4 and a2.id = 3
select count(*) from c200d a0 join c2000d a1 on a1.id = a0.id join c5q a2 on a2.id = a0.v and a2.id = a0.v
select count(*) from c2000d a0 join c2000q a1 on a1.id = a0.id and a1.v = a0.id join c1c a2 on a2.id = a0.id and a2.v = a0.v
select a2.id from c2000r a0 join c200d a1 on a1.id = a0.v and a1.id = a0.id join c2000x a2 on a2.id = a0.v join c20x a3 on a3.id = a1.id and a3.v = a1.v order by a2.v
select count(*) from c1d a0 join c1d a1 on a1.id = a0.id join c5q a2 on a2.v = a1.v and a2.v = a1.id
select count(*) from c5r a0 join c20c a1 on a1.id = a0.id join c1q a2 on a2.v = a0.id join c5d a3 on a3.v = a0.id and a3.v = a0.id
select count(*) from c5q a0 join c5x a1 on a1.v = a0.v join c2000q a2 on a2.id = a1.id and a2.id = a1.v join c200d a3 on a3.v = a1.id
select count(*) from c2000x a0 join c5q a1 on a1.id = a0.v and a1.v = a0.id join c200q a2 on a2.id = a1.v and a2.id = a1.v
select a0.id from c5x a0 join c2000q a1 on a1.v = a0.id join c5c a2 on a2.id = a1.v and a2.id = a1.id where a0.w < 4 order by a0.v
select count(*) from c20x a0 join c1q a1 on a1.id = a0.id join c200r a2 on a2.id = a0.id and a2.id = a0.v
select count(*) from c2000d a0 join c200x a1 on a1.v = a0.id join c1r a2 on a2.id = a1.id join c2000q a3 on a3.id = a1.id and a3.v = a1.id
select count(*) from c2000d a0 join c2000d a1 on a1.id = a0.v and a1.id = a0.v join c5d a2 on a2.id = a0.id and a2.id = a0.v join c200d a3 on a3.id = a1.v where a1.id < 4
select count(*) from c5d a0 join c2000c a1 on a1.v = a0.id join c2000r a2 on a2.v = a1.v join c1r a3 on a3.v = a2.v and a3.id = a2.id
select count(*) from c5c a0 join c1d a1 on a1.v = a0.v and a1.v = a0.id join c1d a2 on a2.id = a0.id
select count(*) from c200c a0 join c20x a1 on a1.v = a0.id join c5x a2 on a2.v = a0.id join c5c a3 on a3.v = a0.id and a3.id = a0.v
select a0.id from c1q a0 join c5d a1 on a1.id = a0.id and a1.id = a0.id join c20x a2 on a2.id = a1.id order by a0.v
select count(*) from c2000r a0 join c5q a1 on a1.v = a0.id and a1.id = a0.v join c20r a2 on a2.id = a0.id
select count(*) from c20r a0 join c20q a1 on a1.id = a0.v and a1.v = a0.id join c5c a2 on a2.id = a1.id where a1.w < 4
select a1.id from c1c a0 join c5r a1 on a1.v = a0.id join c2000r a2 on a2.id = a0.id and a2.id = a0.v order by a1.v desc
select count(*) from c200x a0 join c5c a1 on a1.id = a0.v join c20x a2 on a2.v = a1.id and a2.id = a1.v where a0.id < 4
select a0.id from c1x a0 join c2000d a1 on a1.id = a0.id and a1.id = a0.v join c1r a2 on a2.id = a0.id order by a0.v
select count(*) from c1q a0 join c1q a1 on a1.v = a0.v join c5x a2 on a2.id = a1.id and a2.id = a1.id
select count(*) from c1q a0 join c2000q a1 on a1.id = a0.id join c1x a2 on a2.id = a1.id and a2.id = a1.id
select count(*) from c200d a0 join c20d a1 on a1.id = a0.v join c5d a2 on a2.v = a0.id and a2.v = a1.id
select count(*) from c2000q a0 join c5c a1 on a1.v = a0.v join c1c a2 on a2.v = a1.id and a2.v = a1.v
select count(*) from c20r a0 join c2000c a1 on a1.id = a0.v and a1.id = a0.v where a0.v > 2 and a1.w > 2
select count(*) from c200d a0 join c20d a1 on a1.v = a0.id join c2000q a2 on a2.id = a0.id and a2.id = a0.id
select count(*) from c200d a0 join c20x a1 on a1.id = a0.id and a1.v = a0.v where a1.id = 0
select a0.id from c200d a0 join c20d a1 on a1.v = a0.id and a1.v = a0.v join c1r a2 on a2.id = a0.id and a2.id = a0.v order by a0.id
select a3.id from c200c a0 join c5c a1 on a1.id = a0.id join c200c a2 on a2.id = a0.id join c20c a3 on a3.v = a1.id and a3.v = a1.id order by a3.id desc
select count(*) from c5c a0 join c20r a1 on a1.v = a0.id and a1.v = a0.v join c200q a2 on a2.v = a1.id
select count(*) from c20c a0 join c20d a1 on a1.id = a0.id join c5d a2 on a2.id = a1.id and a2.id = a0.id where a0.w > 2
select count(*) from c20c a0 join c200d a1 on a1.id = a0.id and a1.v = a0.id join c5q a2 on a2.v = a0.id
select count(*) from c20d a0 join c20q a1 on a1.id = a0.id and a1.id = a0.v join c5q a2 on a2.id = a1.id where a0.id = 0
select count(*) from c2000d a0 join c1d a1 on a1.id = a0.id join c2000q a2 on a2.v = a0.v and a2.v = a0.id where a2.w < 4
select count(*) from c200d a0 join c200c a1 on a1.id = a0.v and a1.v = a0.id join c1c a2 on a2.id = a0.id join c5q a3 on a3.id = a0.id
select count(*) from c2000r a0 join c1d a1 on a1.v = a0.id join c5q a2 on a2.v = a0.v and a2.v = a0.v where a1.w > 2
select count(*) from c1d a0 join c5q a1 on a1.v = a0.id and a1.v = a0.id join c20d a2 on a2.v = a1.v
select count(*) from c1d a0 join c1r a1 on a1.v = a0.id and a1.v = a0.v join c20d a2 on a2.v = a1.id and a2.v = a1.v
select a2.id from c1x a0 join c200x a1 on a1.id = a0.v join c2000c a2 on a2.id = a0.id and a2.id = a0.id where a1.w = 3 order by a2.id
select count(*) from c200c a0 join c2000c a1 on a1.id = a0.v and a1.v = a0.v join c20x a2 on a2.v = a0.id
select count(*) from c5q a0 join c5q a1 on a1.id = a0.id join c200r a2 on a2.v = a0.id and a2.v = a0.v
select count(*) from c1d a0 join c200x a1 on a1.id = a0.v join c2000d a2 on a2.v = a1.v and a2.id = a1.v join c20x a3 on a3.id = a0.id and a3.id = a0.v
select count(*) from c5x a0 join c20q a1 on a1.id = a0.v and a1.id = a0.v join c5r a2 on a2.id = a1.id and a2.v = a1.v
select count(*) from c1x a0 join c5q a1 on a1.v = a0.id and a1.v = a0.v join c1x a2 on a2.id = a0.id and a2.id = a1.id
select count(*) from c5q a0 join c200d a1 on a1.id = a0.id and a1.id = a0.id join c200q a2 on a2.id = a0.id and a2.v = a0.v where a0.w > 2
select count(*) from c1q a0 join c5q a1 on a1.id = a0.id and a1.id = a0.id join c20c a2 on a2.v = a1.id and a2.v = a1.v
select a1.id from c200x a0 join c5d a1 on a1.v = a0.id and a1.id = a0.id join c1r a2 on a2.v = a1.v order by a1.v
select count(*) from c5c a0 join c1x a1 on a1.v = a0.v and a1.v = a0.v join c200r a2 on a2.id = a1.id join c5x a3 on a3.id = a1.id where a1.id < 4
select count(*) from c1q a0 join c200r a1 on a1.v = a0.id and a1.v = a0.v join c1c a2 on a2.id = a0.id and a2.v = a1.id
select a0.id from c200c a0 join c200x a1 on a1.id = a0.id join c5x a2 on a2.v = a0.v and a2.v = a0.v order by a0.v desc
select a1.id from c2000q a0 join c20x a1 on a1.id = a0.id and a1.v = a0.v join c2000c a2 on a2.id = a0.id join c20q a3 on a3.id = a2.v order by a1.id
select a0.id from c2000c a0 join c2000c a1 on a1.id = a0.id join c1d a2 on a2.id = a1.id and a2.v = a1.id where a2.w between 2 and 5 order by a0.v
select a2.id from c5r a0 join c200c a1 on a1.id = a0.id join c200q a2 on a2.v = a1.id and a2.v = a1.id order by a2.v
select count(*) from c1d a0 join c20x a1 on a1.v = a0.v and a1.v = a0.v join c5d a2 on a2.id = a1.id and a2.id = a1.id
select count(*) from c20q a0 join c20x a1 on a1.id = a0.id and a1.v = a0.id join c200q a2 on a2.id = a0.v and a2.v = a0.id where a0.w = 3
select count(*) from c1q a0 join c1x a1 on a1.v = a0.v and a1.id = a0.id where a0.w between 2 and 5
select a2.id from c1q a0 join c5q a1 on a1.id = a0.v join c5r a2 on a2.v = a1.id and a2.v = a0.v where a0.w < 4 order by a2.v desc
select a3.id from c200x a0 join c20x a1 on a1.v = a0.id and a1.id = a0.v join c5q a2 on a2.id = a0.id and a2.id = a0.v join c1q a3 on a3.id = a1.id and a3.id = a1.v where a2.w > 2 order by a3.v desc
select count(*) from c20c a0 join c5r a1 on a1.v = a0.id and a1.id = a0.id join c1x a2 on a2.id = a0.v and a2.id = a0.id where a2.v > 2
select count(*) from c20r a0 join c1c a1 on a1.id = a0.id and a1.id = a0.v join c2000d a2 on a2.id = a0.v
select count(*) from c20d a0 join c2000d a1 on a1.id = a0.id and a1.id = a0.v join c5c a2 on a2.id = a1.v and a2.v = a1.v join c2000x a3 on a3.id = a2.v and a3.v = a2.v
select a3.id from c1q a0 join c200c a1 on a1.id = a0.id and a1.id = a0.id join c5q a2 on a2.v = a0.id join c5r a3 on a3.v = a0.v and a3.v = a0.v order by a3.v
select a1.id from c5d a0 join c5r a1 on a1.v = a0.id and a1.v = a0.v join c1c a2 on a2.id = a1.id and a2.v = a0.v order by a1.v
select count(*) from c2000r a0 join c200c a1 on a1.id = a0.id and a1.id = a0.v join c1d a2 on a2.v = a1.v and a2.id = a1.v
select count(*) from c20x a0 join c20d a1 on a1.id = a0.v
select a0.id from c2000d a0 join c5r a1 on a1.id = a0.id order by a0.v
select count(*) from c200x a0 join c2000q a1 on a1.id = a0.id
select count(*) from c5q a0 join c2000q a1 on a1.id = a0.v
select a0.id from c2000q a0 join c2000r a1 on a1.id = a0.id order by a0.v desc
select a0.id from c20d a0 join c200x a1 on a1.id = a0.id order by a0.v desc
select count(*) from c2000r a0 join c2000r a1 on a1.id = a0.v
select a0.id from c20c a0 join c5r a1 on a1.id = a0.id order by a0.v
select a0.id from c5r a0 join c200q a1 on a1.id = a0.id order by a0.id desc
select a0.id from c20c a0 join c20r a1 on a1.id = a0.id order by a0.id desc
select count(*) from c200d a0 join c20d a1 on a1.v = a0.id
select a1.id from c5d a0 join c20c a1 on a1.v = a0.id order by a1.v
select a1.id from c200d a0 join c200x a1 on a1.id = a0.id order by a1.v
select a0.id from c200x a0 join c2000q a1 on a1.id = a0.id order by a0.id
select count(*) from c20x a0 join c5r a1 on a1.v = a0.id
select a0.id from c2000c a0 join c200x a1 on a1.id = a0.id order by a0.v desc
select count(*) from c200c a0 join c20x a1 on a1.id = a0.id
select a0.id from c20c a0 join c2000r a1 on a1.id = a0.id order by a0.v
select count(*) from c20c a0 join c2000r a1 on a1.id = a0.id
select a0.id from c200c a0 join c200x a1 on a1.v = a0.id order by a0.id desc
select count(*) from c5x a0 join c20q a1 on a1.id = a0.id
select count(*) from c20x a0 join c20d a1 on a1.id = a0.v
select count(*) from c5r a0 join c2000q a1 on a1.id = a0.id
select count(*) from c200r a0 join c200d a1 on a1.v = a0.v
select count(*) from c5q a0 join c5c a1 on a1.id = a0.id and a1.v = a0.id
select a1.id from c5x a0 join c5q a1 on a1.id = a0.v and a1.v = a0.v order by a1.id
select count(*) from c2000d a0 join c200q a1 on a1.v = a0.id
select count(*) from c5c a0 join c20d a1 on a1.v = a0.id and a1.id = a0.id where a0.w < 4
select count(*) from c20x a0 join c200r a1 on a1.v = a0.v and a1.v = a0.id
select a0.id from c200q a0 join c5c a1 on a1.id = a0.id order by a0.id
select count(*) from c5d a0 join c200q a1 on a1.id = a0.id and a1.v = a0.id
select a0.id from c20d a0 join c2000r a1 on a1.id = a0.v and a1.v = a0.id order by a0.v desc
select count(*) from c20q a0 join c20x a1 on a1.v = a0.id
select count(*) from c5q a0 join c5x a1 on a1.id = a0.id and a1.v = a0.v
select a0.id from c20c a0 join c20r a1 on a1.v = a0.id and a1.id = a0.id order by a0.v
select count(*) from c5q a0 join c5q a1 on a1.id = a0.v
select a0.id from c1d a0 join c200r a1 on a1.id = a0.id and a1.id = a0.v where a0.w < 4 order by a0.v
select count(*) from c200q a0 join c20x a1 on a1.id = a0.id and a1.id = a0.id
select a0.id from c2000d a0 join c5d a1 on a1.id = a0.id and a1.id = a0.v order by a0.v
select count(*) from c1c a0 join c5c a1 on a1.v = a0.v and a1.v = a0.id
select a0.id from c1c a0 join c5r a1 on a1.v = a0.v and a1.id = a0.id order by a0.v desc
select count(*) from c5c a0 join c20d a1 on a1.id = a0.v and a1.id = a0.v
select count(*) from c5r a0 join c20c a1 on a1.id = a0.id and a1.v = a0.id
select count(*) from c2000x a0 join c20r a1 on a1.v = a0.id and a1.v = a0.id where a1.v = 0
select count(*) from c200d a0 join c5d a1 on a1.id = a0.v and a1.v = a0.v
select count(*) from c20r a0 join c2000r a1 on a1.v = a0.id and a1.v = a0.v
select count(*) from c200d a0 join c1d a1 on a1.id = a0.v and a1.id = a0.id
select a1.id from c200r a0 join c2000d a1 on a1.id = a0.v and a1.v = a0.id where a1.w > 2 order by a1.v
select count(*) from c200d a0 join c1d a1 on a1.id = a0.id and a1.id = a0.id where a1.id < 4
select count(*) from c2000r a0 join c20c a1 on a1.id = a0.id
select count(*) from c1q a0 join c1x a1 on a1.v = a0.v and a1.id = a0.id where a0.w between 2 and 5
select count(*) from c5c a0 join c2000x a1 on a1.id = a0.id and a1.id = a0.v
select count(*) from c200d a0 join c200x a1 on a1.id = a0.id
select count(*) from c2000q a0 join c2000c a1 on a1.v = a0.id
select count(*) from c20d a0 join c2000q a1 on a1.v = a0.id
select a1.id from c2000x a0 join c200d a1 on a1.v = a0.v and a1.v = a0.id order by a1.id desc
select a1.id from c5r a0 join c200q a1 on a1.v = a0.v order by a1.v desc
select count(*) from c200x a0 join c20c a1 on a1.id = a0.v
select count(*) from c1c a0 join c20q a1 on a1.v = a0.id and a1.id = a0.id where a0.w = 0
select count(*) from c1r a0 join c20x a1 on a1.v = a0.id and a1.id = a0.v
select a1.id from c20x a0 join c20c a1 on a1.v = a0.v and a1.v = a0.id order by a1.id
select a1.id from c5c a0 join c5x a1 on a1.id = a0.id order by a1.v desc
select count(*) from c200d a0 join c20r a1 on a1.id = a0.v and a1.id = a0.id
select count(*) from c200r a0 join c20x a1 on a1.id = a0.v
select count(*) from c2000q a0 join c200x a1 on a1.id = a0.v and a1.id = a0.v where a0.w < 4
select count(*) from c2000d a0 join c20x a1 on a1.id = a0.id and a1.v = a0.v
select a0.id from c200x a0 join c2000d a1 on a1.id = a0.id order by a0.v desc
select count(*) from c20q a0 join c5c a1 on a1.v = a0.id
select count(*) from c20c a0 join c200q a1 on a1.id = a0.id and a1.id = a0.id where a1.id > 2
select count(*) from c200d a0 join c20x a1 on a1.id = a0.id and a1.v = a0.v where a1.id = 0
select count(*) from c1c a0 join c20r a1 on a1.id = a0.id and a1.v = a0.v where a0.w = 0
select count(*) from c20r a0 join c2000c a1 on a1.id = a0.v and a1.id = a0.v where a0.v > 2 and a1.w > 2
select a1.id from c2000r a0 join c1x a1 on a1.id = a0.id and a1.id = a0.v order by a1.id
select count(*) from c5x a0 join c5q a1 on a1.id = a0.v and a1.v = a0.v where a1.w between 2 and 5 and a0.id = 0
select a0.id from c200x a0 join c5x a1 on a1.id = a0.v and a1.id = a0.v where a0.id between 2 and 5 order by a0.id desc
select a1.id from c200r a0 join c20q a1 on a1.id = a0.id and a1.id = a0.id where a1.id between 2 and 5 and a0.id between 2 and 5 order by a1.id desc
select first 1 a0.id from c2000d a0 join c5r a1 on a1.id = a0.id order by a0.id
select first 3 a0.id from c200x a0 join c2000q a1 on a1.id = a0.id order by a1.id
select first 5 a1.id from c20x a0 join c20d a1 on a1.id = a0.v
select first 1 a1.id from c2000r a0 join c200c a1 on a1.id = a0.id join c20d a2 on a2.id = a1.v
select count(*) from c5q a0 join c2000r a1 on a1.id = a0.v join c20r a2 on a2.id = a1.id where a0.id > 2 and a2.id = 3
select count(*) from c1r a0 join c5c a1 on a1.v = a0.v join c20d a2 on a2.id = a1.id where a0.v < 4
select a2.id from c2000r a0 join c1d a1 on a1.id = a0.id join c200c a2 on a2.v = a0.id where a1.v between 2 and 5 and a2.id between 2 and 5 order by a2.v desc
select count(*) from c5x a0 join c2000r a1 on a1.id = a0.id join c1c a2 on a2.id = a1.id where a1.v > 2 and a0.w between 2 and 5
select count(*) from c20q a0 join c1x a1 on a1.id = a0.v join c1r a2 on a2.id = a0.id where a0.v < 4
select count(*) from c200x a0 join c200q a1 on a1.v = a0.id join c1x a2 on a2.v = a1.id join c2000c a3 on a3.id = a2.id where a0.id = 3
select count(*) from c5d a0 join c200q a1 on a1.id = a0.v join c2000q a2 on a2.id = a1.id where a0.v = 0 and a1.v < 4
select count(*) from c20q a0 join c2000c a1 on a1.v = a0.id join c5d a2 on a2.id = a1.id join c20d a3 on a3.v = a0.id where a2.v = 3 and a3.v between 2 and 5
select count(*) from c200c a0 join c200c a1 on a1.v = a0.id join c200c a2 on a2.id = a1.v where a1.w = 3 and a2.v > 2
select count(*) from c5r a0 join c200c a1 on a1.id = a0.id join c2000r a2 on a2.v = a0.id join c2000d a3 on a3.id = a2.id where a2.id = 0 and a1.v between 2 and 5
select a3.id from c5q a0 join c2000r a1 on a1.id = a0.id join c5c a2 on a2.id = a1.v join c5q a3 on a3.id = a2.id where a1.id > 2 order by a3.v
select a0.id from c5q a0 join c20c a1 on a1.id = a0.id join c1c a2 on a2.v = a1.id where a1.v = 0 and a0.w = 0 order by a0.id
select a2.id from c5c a0 join c1r a1 on a1.id = a0.id join c1r a2 on a2.v = a1.v join c2000r a3 on a3.v = a2.id where a0.id = 3 order by a2.id desc
select count(*) from c200q a0 join c20r a1 on a1.id = a0.id join c200q a2 on a2.id = a0.v where a2.id < 4 and a0.w = 3
select a1.id from c20q a0 join c5q a1 on a1.id = a0.id join c5r a2 on a2.v = a1.v where a2.id < 4 order by a1.id desc
select count(*) from c2000c a0 join c1r a1 on a1.v = a0.v join c5d a2 on a2.id = a1.id where a1.id > 2
select count(*) from c1r a0 join c5r a1 on a1.id = a0.v join c1x a2 on a2.id = a1.id where a1.v < 4
select count(*) from c20r a0 join c2000r a1 on a1.id = a0.id join c1q a2 on a2.id = a0.id where a2.v < 4
select count(*) from c2000c a0 join c200x a1 on a1.id = a0.id join c200x a2 on a2.id = a0.id where a0.v > 2
select count(*) from c200r a0 join c2000c a1 on a1.v = a0.id join c200r a2 on a2.v = a1.v where a0.v > 2
select count(*) from c2000x a0 join c5r a1 on a1.id = a0.v where a1.v between 2 and 5
select count(*) from c200c a0 join c1q a1 on a1.v = a0.id join c200q a2 on a2.id = a1.id where a1.v = 3
select count(*) from c2000q a0 join c1x a1 on a1.id = a0.v where a0.id between 2 and 5
select count(*) from c1r a0 join c1r a1 on a1.id = a0.id join c200d a2 on a2.id = a1.v where a2.w between 2 and 5 and a1.id between 2 and 5
select a1.id from c200q a0 join c20c a1 on a1.id = a0.v join c200r a2 on a2.id = a0.id join c20q a3 on a3.v = a0.v where a3.id < 4 and a0.w > 2 order by a1.v desc
select count(*) from c1q a0 join c2000x a1 on a1.v = a0.id join c20c a2 on a2.id = a1.id where a2.v between 2 and 5 and a0.v > 2
select count(*) from c1d a0 join c200r a1 on a1.id = a0.id join c2000q a2 on a2.id = a1.v where a2.v > 2
select count(*) from c2000q a0 join c200x a1 on a1.id = a0.v where a1.id between 2 and 5 and a0.id between 2 and 5
select count(*) from c5r a0 join c2000c a1 on a1.v = a0.id join c200q a2 on a2.v = a0.v where a0.id between 2 and 5
select count(*) from c5d a0 join c1c a1 on a1.v = a0.id join c1r a2 on a2.id = a1.id where a2.v < 4
select count(*) from c1d a0 join c1d a1 on a1.id = a0.id join c2000c a2 on a2.v = a0.v join c20q a3 on a3.id = a1.id where a2.id > 2
select count(*) from c20c a0 join c2000r a1 on a1.id = a0.id join c200q a2 on a2.v = a0.id where a2.id > 2
select count(*) from c2000x a0 join c200q a1 on a1.v = a0.v join c1r a2 on a2.id = a1.id where a1.v = 0
select count(*) from c2000x a0 join c20c a1 on a1.id = a0.id join c2000d a2 on a2.id = a1.id where a1.v < 4
select count(*) from c20q a0 join c2000q a1 on a1.id = a0.v join c2000c a2 on a2.id = a1.v where a0.id < 4
select a0.id from c1d a0 join c200r a1 on a1.id = a0.id join c1c a2 on a2.id = a0.id join c200q a3 on a3.id = a0.id where a0.id < 4 and a3.v < 4 order by a0.id desc
select a1.id from c200c a0 join c20r a1 on a1.v = a0.id join c1x a2 on a2.id = a1.id join c5x a3 on a3.v = a2.v where a2.id between 2 and 5 and a3.v between 2 and 5 order by a1.v
select count(*) from c2000r a0 join c20r a1 on a1.id = a0.v join c200q a2 on a2.v = a1.v join c5x a3 on a3.id = a2.v where a3.w between 2 and 5 and a0.id > 2
select count(*) from c5d a0 join c200c a1 on a1.v = a0.id where a1.id > 2
select count(*) from c200c a0 join c1c a1 on a1.id = a0.v join c5c a2 on a2.id = a1.id where a1.w > 2 and a0.id = 3
select count(*) from c1x a0 join c1q a1 on a1.v = a0.id join c5c a2 on a2.id = a1.id and a2.v = a1.v where a1.v < 4
select count(*) from c5c a0 join c2000c a1 on a1.id = a0.id join c2000d a2 on a2.v = a1.id and a2.v = a1.id where a1.v > 2
select count(*) from c20c a0 join c1c a1 on a1.v = a0.id join c20x a2 on a2.v = a0.v and a2.v = a0.v join c1q a3 on a3.id = a2.v where a0.w < 4 and a1.id < 4
select a0.id from c200r a0 join c2000q a1 on a1.id = a0.id where a1.v = 3 order by a0.v desc
select count(*) from c200r a0 join c5r a1 on a1.id = a0.id and a1.id = a0.id join c200r a2 on a2.id = a1.id and a2.v = a1.v where a0.v between 2 and 5 and a2.w > 2
select count(*) from c20d a0 join c200d a1 on a1.id = a0.id and a1.id = a0.id join c1c a2 on a2.v = a0.id and a2.v = a0.v join c5c a3 on a3.v = a2.id where a1.v between 2 and 5 and a2.v = 0
select a1.id from c20d a0 join c200x a1 on a1.id = a0.v and a1.v = a0.id join c5q a2 on a2.v = a0.id and a2.v = a0.id join c20c a3 on a3.v = a1.id where a2.id < 4 order by a1.id desc
select count(*) from c200r a0 join c5c a1 on a1.id = a0.id where a1.v > 2 and a0.v = 3
select count(*) from c200r a0 join c200r a1 on a1.id = a0.id join c200c a2 on a2.id = a0.id where a2.v > 2 and a1.v < 4
select count(*) from c5q a0 join c2000q a1 on a1.v = a0.id and a1.v = a0.id join c200q a2 on a2.v = a1.v where a2.id = 3
select count(*) from c20r a0 join c200c a1 on a1.id = a0.v where a0.id = 0 and a1.id = 3
select a0.id from c2000d a0 join c2000r a1 on a1.id = a0.id and a1.id = a0.id join c200d a2 on a2.id = a0.id and a2.v = a0.id where a2.v < 4 and a1.v < 4 order by a0.v desc
select count(*) from c5q a0 join c1q a1 on a1.id = a0.v join c200c a2 on a2.id = a0.id join c5d a3 on a3.id = a2.id and a3.v = a0.id where a1.id > 2
select count(*) from c200c a0 join c1q a1 on a1.id = a0.id and a1.id = a0.v join c200r a2 on a2.v = a1.id and a2.v = a1.v join c2000q a3 on a3.v = a2.id where a3.id = 3
select count(*) from c2000d a0 join c200q a1 on a1.id = a0.id join c2000r a2 on a2.id = a1.id join c1q a3 on a3.v = a2.v where a0.id between 2 and 5 and a2.w < 4
select count(*) from c2000d a0 join c200c a1 on a1.id = a0.id and a1.id = a0.id join c5x a2 on a2.v = a0.v and a2.id = a0.id join c1c a3 on a3.id = a1.id where a1.v < 4 and a2.id < 4
select count(*) from c5q a0 join c2000c a1 on a1.id = a0.id join c5c a2 on a2.v = a1.id and a2.id = a1.id where a0.v = 0 and a1.w = 3
select count(*) from c5r a0 join c2000d a1 on a1.id = a0.id join c5c a2 on a2.id = a0.id where a2.v = 0
select a1.id from c2000r a0 join c1c a1 on a1.v = a0.v join c20d a2 on a2.v = a1.id where a2.w > 2 and a0.id between 2 and 5 order by a1.id desc
select count(*) from c200r a0 join c200q a1 on a1.id = a0.v join c20q a2 on a2.id = a1.v join c1r a3 on a3.id = a0.v and a3.id = a1.id where a3.v between 2 and 5
select count(*) from c2000q a0 join c20c a1 on a1.id = a0.v and a1.id = a0.id join c2000q a2 on a2.id = a1.id and a2.id = a1.v where a2.v < 4
select count(*) from c1c a0 join c200r a1 on a1.id = a0.id where a1.v > 2
select count(*) from c1r a0 join c2000r a1 on a1.v = a0.id and a1.id = a0.id where a0.v > 2
select count(*) from c20d a0 join c2000q a1 on a1.id = a0.id join c2000r a2 on a2.id = a0.v and a2.id = a0.id join c5r a3 on a3.id = a2.v and a3.id = a2.v where a0.v > 2
select count(*) from c20r a0 join c200r a1 on a1.v = a0.v and a1.id = a0.id where a0.id = 3
select a2.id from c20x a0 join c5c a1 on a1.id = a0.id and a1.id = a0.id join c2000q a2 on a2.id = a0.id and a2.id = a0.v where a1.w = 0 and a2.v = 0 order by a2.v desc
select count(*) from c1c a0 join c200d a1 on a1.id = a0.v and a1.v = a0.id join c1r a2 on a2.id = a0.v join c2000r a3 on a3.id = a2.v where a0.v = 0
select count(*) from c20q a0 join c2000d a1 on a1.id = a0.id join c1r a2 on a2.v = a0.v where a0.v > 2 and a2.v > 2
select a0.id from c5r a0 join c1q a1 on a1.v = a0.id join c2000r a2 on a2.id = a0.v where a2.v > 2 and a1.w > 2 order by a0.v
select count(*) from c20c a0 join c5q a1 on a1.id = a0.id join c1r a2 on a2.id = a0.id where a0.v between 2 and 5
select count(*) from c20x a0 join c200x a1 on a1.id = a0.id join c5r a2 on a2.v = a1.id and a2.v = a1.id where a0.id < 4 and a2.id < 4
select count(*) from c2000c a0 join c5r a1 on a1.id = a0.id and a1.id = a0.id join c20d a2 on a2.id = a1.id and a2.v = a1.v where a0.v < 4
select count(*) from c200c a0 join c1q a1 on a1.id = a0.id join c2000r a2 on a2.id = a0.v and a2.id = a0.id where a1.v = 3
select first 2 a0.id from c200x a0 join c2000q a1 on a1.id = a0.id where a1.v > 2
select count(*) from t2000v a0 join t0x a1 on a1.v = a0.v join t200n a2 on a2.id = a0.id join t0v a3 on a3.id = a0.id where a1.id = 0 and a1.v > 2 and a0.id > 2 and a3.id > 100 and a3.id = 3
select count(*) from t0u a0 join t1x a1 on a1.v = a0.v join t2000v a2 on a2.v = a1.v where a0.v = 0 and a0.v = 3
select count(*) from t1v a0 join t200v a1 on a1.id = a0.v join t5n a2 on a2.v = a1.id where a0.id < 4 and a1.id <= 5 and a2.v < 4
select count(*) from t200n a0 join t0u a1 on a1.v = a0.id join t5u a2 on a2.v = a1.id where a0.v < 4 and a1.v between 2 and 5 and a1.v = 0 and a2.v = 0
select count(*) from t2000x a0 join t0v a1 on a1.id = a0.id join t200u a2 on a2.id = a0.id join t0n a3 on a3.v = a2.v where a3.v <= 5 and a0.v >= 1 and a0.v < 4 and a1.id < 4 and a1.id = 0
select count(*) from t20v a0 join t20u a1 on a1.v = a0.v join t200x a2 on a2.id = a0.id join t5v a3 on a3.v = a0.id where a1.v = 0 and a1.v <= 5 and a0.id > 100
select count(*) from t2000n a0 join t0v a1 on a1.id = a0.id join t20x a2 on a2.id = a0.id join t5v a3 on a3.v = a1.id where a1.id between 2 and 5 and a1.id > 100 and a2.id > 2 and a2.id > 2
select count(*) from t200n a0 join t5v a1 on a1.id = a0.id join t1v a2 on a2.id = a0.id join t2000v a3 on a3.v = a0.id where a2.id = 3 and a2.id = 0
select count(*) from t2000v a0 join t5x a1 on a1.id = a0.v join t1u a2 on a2.v = a1.id where a2.v > 100 and a0.id = 0 and a1.v > 100 and a1.id >= 1
select count(*) from t2000x a0 join t5u a1 on a1.id = a0.v join t0x a2 on a2.id = a0.v join t2000v a3 on a3.id = a1.id where a3.id < 4 and a3.id <= 5 and a2.id > 100
select count(*) from t1n a0 join t1v a1 on a1.id = a0.id join t2000x a2 on a2.id = a1.id where a2.id > 100 and a1.id between 2 and 5 and a0.v >= 1
select count(*) from t200n a0 join t200v a1 on a1.id = a0.id join t200x a2 on a2.v = a0.id where a2.id >= 1 and a1.id between 2 and 5 and a1.id > 2
select a0.id from t5u a0 join t5n a1 on a1.v = a0.id join t2000u a2 on a2.v = a0.id where a2.v > 2 and a1.v = 3 order by a0.v asc, a2.v desc
select a0.id from t20u a0 join t200n a1 on a1.v = a0.id join t20n a2 on a2.v = a1.v where a2.v = 3 and a1.v < 4 order by a1.v desc
select a0.id from t2000x a0 join t2000u a1 on a1.id = a0.id join t200u a2 on a2.id = a0.id join t1n a3 on a3.v = a2.id where a3.v > 2 and a0.id = 3 order by a2.v desc
select a0.id from t200n a0 join t5v a1 on a1.id = a0.id join t20x a2 on a2.v = a0.id join t2000u a3 on a3.id = a1.id join t200v a4 on a4.id = a3.id where a2.v = 3 and a4.id between 2 and 5 order by a1.id, a4.v asc
select count(*) from t5n a0 join t20u a1 on a1.id = a0.id join t0u a2 on a2.id = a0.id join t1n a3 on a3.id = a0.id where a2.id between 2 and 5 and a0.id < 4
select count(*) from t20u a0 join t0n a1 on a1.id = a0.id join t1u a2 on a2.id = a0.id where a1.id = 0 and a1.v between 2 and 5 and a0.id = 3 and a0.v <= 5
select count(*) from t200x a0 join t5u a1 on a1.v = a0.v join t2000u a2 on a2.id = a1.v where a2.id > 2 and a2.v <= 5 and a0.v between 2 and 5 and a0.id >= 1
select count(*) from t5x a0 join t1x a1 on a1.v = a0.id join t0u a2 on a2.id = a1.v where a1.v = 0 and a2.id between 2 and 5 and a2.v = 0
select count(*) from t0v a0 join t20v a1 on a1.id = a0.v join t1v a2 on a2.v = a0.id where a0.v = 3 and a0.id <= 5 and a2.v = 0 and a2.id < 4
select count(*) from t200v a0 join t1n a1 on a1.id = a0.id join t0v a2 on a2.v = a1.id join t5n a3 on a3.id = a0.v where a0.v <= 5 and a3.id = 0 and a3.v between 2 and 5
select count(*) from t1n a0 join t0v a1 on a1.v = a0.id join t1x a2 on a2.v = a0.id join t20v a3 on a3.id = a0.id where a1.v = 3 and a0.id >= 1 and a0.v = 0
select count(*) from t0u a0 join t5v a1 on a1.v = a0.id join t2000v a2 on a2.v = a0.id join t0x a3 on a3.v = a1.v where a3.v > 2 and a3.id < 4 and a0.id between 2 and 5 and a0.v between 2 and 5
select count(*) from t20n a0 join t0n a1 on a1.v = a0.id join t2000u a2 on a2.id = a1.id join t1x a3 on a3.id = a2.id where a1.id > 2 and a2.id = 0 and a2.v > 2
select count(*) from t5n a0 join t2000u a1 on a1.id = a0.v join t20n a2 on a2.v = a0.id where a0.id >= 1 and a2.id > 2 and a2.v = 3
select count(*) from t20u a0 join t5n a1 on a1.v = a0.id join t20v a2 on a2.id = a1.id where a1.id = 0 and a1.v < 4 and a0.id <= 5
select count(*) from t20x a0 join t20u a1 on a1.id = a0.v join t1x a2 on a2.v = a1.id where a1.id < 4 and a1.v between 2 and 5 and a0.v <= 5 and a0.id <= 5
select count(*) from c20c a0 join c2000d a1 on a1.id = a0.id join c200c a2 on a2.id = a0.id where a1.id < 4 and a0.id = 3
select count(*) from c5c a0 join c5q a1 on a1.id = a0.id join c20q a2 on a2.id = a1.id where a1.id between 2 and 5 and a2.id = 0
select count(*) from c2000q a0 join c1d a1 on a1.v = a0.v join c1r a2 on a2.v = a1.id join c20r a3 on a3.id = a2.v where a2.v > 2 and a1.id = 0
select count(*) from c5x a0 join c1r a1 on a1.v = a0.id join c20r a2 on a2.id = a0.id where a2.id = 0 and a1.v < 4
select count(*) from c200r a0 join c2000c a1 on a1.v = a0.id join c5c a2 on a2.id = a1.v where a2.id = 3 and a0.id = 0
select a0.id from c20x a0 join c1x a1 on a1.id = a0.id join c20c a2 on a2.id = a1.id join c5x a3 on a3.id = a0.id where a0.id = 0 and a3.id < 4 order by a0.id desc
select count(*) from c2000d a0 join c20d a1 on a1.id = a0.v join c1d a2 on a2.id = a1.id where a1.id between 2 and 5 and a2.id < 4
select a1.id from c20r a0 join c20d a1 on a1.id = a0.id where a1.id between 2 and 5 and a0.id > 2 order by a1.v
select count(*) from c5r a0 join c200x a1 on a1.id = a0.id and a1.v = a0.v join c5q a2 on a2.id = a1.id where a2.id between 2 and 5 and a0.id < 4
select a0.id from c2000d a0 join c2000c a1 on a1.v = a0.id join c2000c a2 on a2.v = a1.id where a1.id > 2 and a2.id = 3 order by a0.id desc
select a2.id from c200r a0 join c2000d a1 on a1.v = a0.v join c2000x a2 on a2.id = a0.id where a1.v between 2 and 5 order by a2.v desc
select count(*) from c20q a0 join c5q a1 on a1.id = a0.id join c2000q a2 on a2.id = a1.v where a1.id = 0
select count(*) from c200q a0 join c2000x a1 on a1.id = a0.v join c200c a2 on a2.id = a0.id join c20c a3 on a3.id = a0.id where a2.id > 2
select a2.id from c20q a0 join c5x a1 on a1.v = a0.v join c2000q a2 on a2.id = a0.id where a2.id between 2 and 5 and a1.v > 2 order by a2.v
select count(*) from c1r a0 join c20d a1 on a1.id = a0.id join c5d a2 on a2.id = a0.v join c1q a3 on a3.id = a0.id where a2.id < 4
select count(*) from c2000c a0 join c1q a1 on a1.v = a0.id join c20x a2 on a2.id = a0.v join c5q a3 on a3.v = a0.id where a3.w < 4 and a0.id = 3
select a1.id from c20r a0 join c1r a1 on a1.id = a0.id join c5r a2 on a2.id = a0.v where a0.v = 3 order by a1.v desc
select count(*) from c2000r a0 join c5c a1 on a1.id = a0.v join c1r a2 on a2.v = a1.v where a1.id > 2
select a0.id from c1q a0 join c1c a1 on a1.v = a0.v join c20r a2 on a2.id = a0.id where a2.id > 2 order by a0.id desc
select count(*) from c20r a0 join c5c a1 on a1.id = a0.v join c5x a2 on a2.id = a0.id where a0.v > 2
select count(*) from c200d a0 join c2000r a1 on a1.id = a0.id join c200x a2 on a2.id = a1.v where a2.id = 0 and a0.v between 2 and 5
select count(*) from c5q a0 join c2000x a1 on a1.id = a0.v and a1.v = a0.id join c20c a2 on a2.id = a1.id and a2.v = a1.id join c5r a3 on a3.v = a1.id and a3.id = a1.v where a3.v = 3
select count(*) from c20c a0 join c20r a1 on a1.id = a0.id join c1d a2 on a2.id = a1.v and a2.id = a0.v join c200q a3 on a3.v = a1.id and a3.id = a1.v where a3.id = 3
select count(*) from c200c a0 join c20q a1 on a1.v = a0.id and a1.id = a0.id join c2000r a2 on a2.id = a1.id and a2.v = a1.id where a1.v = 3
select count(*) from c200r a0 join c200q a1 on a1.id = a0.v and a1.id = a0.id join c2000r a2 on a2.id = a0.id and a2.v = a1.id where a2.v between 2 and 5
select count(*) from c2000x a0 join c20c a1 on a1.v = a0.id and a1.id = a0.v where a0.v = 3
select count(*) from c2000c a0 join c20q a1 on a1.id = a0.id join c2000x a2 on a2.id = a1.id and a2.id = a1.v join c5x a3 on a3.id = a0.id and a3.id = a0.v where a0.id < 4
select count(*) from c1r a0 join c5q a1 on a1.v = a0.id join c5d a2 on a2.id = a1.id join c20x a3 on a3.v = a2.id where a1.w < 4 and a2.id between 2 and 5
select count(*) from c5d a0 join c5r a1 on a1.id = a0.id and a1.v = a0.id join c5c a2 on a2.id = a1.id where a1.v < 4
select count(*) from c5r a0 join c5x a1 on a1.id = a0.id join c5r a2 on a2.v = a1.id and a2.id = a0.v where a0.v = 0 and a1.id between 2 and 5
select count(*) from c5x a0 join c200r a1 on a1.id = a0.v and a1.v = a0.id join c2000c a2 on a2.v = a1.id where a0.id between 2 and 5
select count(*) from c1c a0 join c5d a1 on a1.id = a0.id and a1.id = a0.v where a0.v between 2 and 5
select count(*) from c200x a0 join c2000q a1 on a1.v = a0.v join c200c a2 on a2.id = a0.v join c1c a3 on a3.v = a1.id and a3.id = a1.v where a1.id = 0 and a2.w = 0
select count(*) from c20q a0 join c5x a1 on a1.id = a0.id join c1q a2 on a2.id = a1.id and a2.v = a1.v where a2.id between 2 and 5
select a0.id from c200d a0 join c1r a1 on a1.v = a0.id and a1.v = a0.v join c2000r a2 on a2.v = a1.id and a2.v = a1.v where a0.v between 2 and 5 order by a0.v desc
select count(*) from c5q a0 join c1c a1 on a1.id = a0.v and a1.v = a0.id join c2000q a2 on a2.v = a1.v join c20q a3 on a3.id = a1.id where a1.v = 3 and a0.w between 2 and 5
select count(*) from c5r a0 join c20c a1 on a1.v = a0.id and a1.v = a0.id join c1q a2 on a2.id = a0.id and a2.v = a0.v join c200x a3 on a3.id = a2.id where a2.id = 0 and a0.id > 2
select a1.id from c200c a0 join c200q a1 on a1.v = a0.v join c2000c a2 on a2.v = a1.id and a2.id = a1.id where a1.id < 4 order by a1.v desc
select count(*) from c1c a0 join c1q a1 on a1.id = a0.id join c200r a2 on a2.id = a1.id and a2.v = a1.v where a1.v between 2 and 5 and a0.v > 2
select count(*) from c5r a0 join c5q a1 on a1.id = a0.v and a1.v = a0.v join c200r a2 on a2.id = a0.v and a2.id = a0.id where a0.id < 4
select count(*) from c5r a0 join c2000r a1 on a1.v = a0.id join c5q a2 on a2.id = a0.v where a0.w = 0 and a2.id > 2
select count(*) from c200r a0 join c2000r a1 on a1.v = a0.v and a1.v = a0.id join c5x a2 on a2.id = a1.id join c5q a3 on a3.v = a0.v where a1.v = 0
select a0.id from c2000q a0 join c200q a1 on a1.id = a0.id join c1d a2 on a2.id = a1.v where a0.id > 2 order by a0.v desc
select count(*) from c5q a0 join c2000q a1 on a1.id = a0.id and a1.id = a0.v join c1r a2 on a2.id = a0.v where a1.id = 0
select count(*) from c20d a0 join c1c a1 on a1.v = a0.v join c1q a2 on a2.id = a1.id and a2.v = a1.v where a2.id > 2
select a0.id from t2000x a0 join t0n a1 on a1.v = a0.id join t5x a2 on a2.v = a1.id join t200u a3 on a3.v = a2.v where a0.v = 3 and a3.v = 3 order by a1.id
select a0.id from t5n a0 join t20x a1 on a1.id = a0.id join t20u a2 on a2.id = a1.v where a1.id < 4 and a2.v between 2 and 5 order by a1.id
select a0.id from t0n a0 join t2000x a1 on a1.id = a0.id join t0u a2 on a2.id = a0.v where a0.v > 2 order by a0.v asc
select a0.id from t0n a0 join t0x a1 on a1.id = a0.v join t200u a2 on a2.v = a1.v join t1u a3 on a3.id = a0.v where a1.id between 2 and 5 and a3.v < 4 order by a0.v asc
select a0.id from t2000u a0 join t1n a1 on a1.id = a0.v join t0v a2 on a2.v = a1.v join t0u a3 on a3.v = a0.id where a0.v > 2 order by a0.v
select a0.id from t2000u a0 join t5x a1 on a1.id = a0.id join t5v a2 on a2.id = a0.id join t5u a3 on a3.v = a2.id join t2000v a4 on a4.id = a1.id where a4.id = 3 order by a4.id asc
select a0.id from t0n a0 join t200v a1 on a1.id = a0.v join t2000v a2 on a2.v = a1.id where a2.id < 4 and a1.id = 3 order by a1.id asc
select a0.id from t2000n a0 join t5x a1 on a1.v = a0.id join t1u a2 on a2.id = a0.id join t20u a3 on a3.id = a1.id join t0u a4 on a4.v = a0.id where a0.v > 2 and a4.v = 3 order by a1.v
select a0.id from t200x a0 join t0u a1 on a1.v = a0.v join t5u a2 on a2.id = a0.v join t0v a3 on a3.id = a2.id join t1u a4 on a4.id = a2.id where a2.v > 2 and a3.id > 2 order by a3.id asc
select a0.id from t5u a0 join t0u a1 on a1.id = a0.id join t200v a2 on a2.v = a1.v join t20v a3 on a3.id = a1.id where a3.id between 2 and 5 and a2.id = 3 order by a1.id
select a0.id from t2000v a0 join t2000u a1 on a1.id = a0.id join t5n a2 on a2.v = a0.v where a0.id between 2 and 5 and a2.v = 3 order by a2.v
select a0.id from t200u a0 join t0u a1 on a1.v = a0.id join t0v a2 on a2.v = a1.id join t5x a3 on a3.v = a0.id where a1.v = 3 and a2.id < 4 order by a1.v asc
select a0.id from t2000u a0 join t2000n a1 on a1.v = a0.id join t5v a2 on a2.id = a0.v where a1.v > 2 and a2.id > 2 order by a1.v asc
select a0.id from t1v a0 join t0v a1 on a1.id = a0.v join t5n a2 on a2.id = a0.id join t20u a3 on a3.v = a0.v join t1u a4 on a4.id = a1.v where a2.v < 4 and a3.v between 2 and 5 order by a1.id asc
select a0.id from t5v a0 join t5n a1 on a1.id = a0.id join t20x a2 on a2.v = a1.id join t200v a3 on a3.v = a2.v where a0.id > 2 and a2.v > 2 order by a0.id asc
select a0.id from t1n a0 join t0u a1 on a1.id = a0.v join t0v a2 on a2.id = a0.id where a2.id between 2 and 5 and a1.v < 4 order by a2.id
select a0.id from t1v a0 join t0u a1 on a1.v = a0.v join t200n a2 on a2.id = a1.id join t2000v a3 on a3.id = a0.id where a1.v between 2 and 5 order by a1.v
select a0.id from t0v a0 join t20v a1 on a1.id = a0.v join t2000n a2 on a2.id = a1.v join t1n a3 on a3.v = a2.id where a2.v > 2 and a1.id = 3 order by a1.id asc
select a0.id from t2000v a0 join t2000n a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id where a1.v = 3 and a2.v between 2 and 5 order by a2.v
select a0.id from t1x a0 join t0v a1 on a1.id = a0.id join t2000n a2 on a2.id = a1.id where a0.id < 4 order by a0.id asc
select a0.id from t20u a0 join t200v a1 on a1.id = a0.v join t2000v a2 on a2.v = a1.id join t2000x a3 on a3.v = a1.id where a2.id = 3 and a1.id = 3 order by a0.v
select a0.id from t5u a0 join t20v a1 on a1.v = a0.v join t1n a2 on a2.v = a1.v where a2.v < 4 and a1.id = 3 order by a0.v
select a0.id from t200v a0 join t200x a1 on a1.id = a0.v join t0v a2 on a2.id = a1.v where a0.id < 4 and a1.id between 2 and 5 order by a1.id asc
select a0.id from t5u a0 join t1v a1 on a1.id = a0.v join t200x a2 on a2.id = a0.id where a1.id < 4 and a2.id > 2 order by a2.id asc
select a0.id from t5v a0 join t20v a1 on a1.id = a0.v join t5u a2 on a2.v = a1.id join t200v a3 on a3.id = a0.id where a2.v < 4 order by a1.id asc
select a0.id from t20u a0 join t0n a1 on a1.v = a0.id join t2000v a2 on a2.v = a1.id join t1v a3 on a3.id = a1.id where a1.v = 3 and a3.id < 4 order by a0.id
select a0.id from t2000v a0 join t20v a1 on a1.id = a0.id join t2000u a2 on a2.v = a1.id join t20n a3 on a3.id = a1.id where a1.id > 2 and a2.v > 2 order by a2.v asc
select a0.id from t1u a0 join t2000x a1 on a1.id = a0.id join t1n a2 on a2.v = a1.id where a0.v between 2 and 5 and a2.v > 2 order by a2.v
select a0.id from t2000u a0 join t200u a1 on a1.id = a0.id join t0u a2 on a2.id = a0.v where a0.v < 4 order by a0.v
select a0.id from t20n a0 join t200u a1 on a1.id = a0.id join t5u a2 on a2.id = a0.id join t200n a3 on a3.id = a1.v where a1.v > 2 order by a1.v
select a0.id from t2000n a0 join t2000u a1 on a1.v = a0.id join t200n a2 on a2.id = a1.v where a1.v > 2 and a0.v < 4 order by a1.v asc
select a0.id from t200u a0 join t5v a1 on a1.id = a0.id join t0v a2 on a2.id = a0.id where a1.id = 3 and a0.v < 4 order by a2.id asc
select a0.id from t5v a0 join t1u a1 on a1.id = a0.id join t20u a2 on a2.v = a1.id join t200x a3 on a3.id = a1.id where a1.v between 2 and 5 and a0.id between 2 and 5 order by a0.id
select a0.id from t20u a0 join t1n a1 on a1.v = a0.id join t5n a2 on a2.v = a0.v join t2000n a3 on a3.id = a0.v where a1.v > 2 and a3.v between 2 and 5 order by a0.id
select a0.id from t2000v a0 join t200n a1 on a1.id = a0.id join t200v a2 on a2.id = a0.id where a0.id < 4 and a1.v > 2 order by a2.id
select a0.id from t20n a0 join t1n a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.v join t0u a3 on a3.v = a0.id where a1.v = 3 and a3.v between 2 and 5 order by a3.v
select a0.id from t200n a0 join t20n a1 on a1.v = a0.id join t0u a2 on a2.v = a0.id where a1.v < 4 and a0.v > 2 order by a2.v
select a0.id from t0n a0 join t200v a1 on a1.id = a0.id join t5x a2 on a2.v = a1.id join t1v a3 on a3.id = a1.v where a1.id between 2 and 5 and a3.id between 2 and 5 order by a1.id asc
select a0.id from t1u a0 join t20x a1 on a1.id = a0.id join t1v a2 on a2.v = a1.id join t1x a3 on a3.v = a0.id where a1.id > 2 order by a1.id
select a0.id from t2000v a0 join t0u a1 on a1.id = a0.id join t0n a2 on a2.v = a1.id where a2.v < 4 and a1.v between 2 and 5 order by a2.v
select a0.id from t20v a0 join t5u a1 on a1.id = a0.id join t20u a2 on a2.id = a0.id where a2.v = 3 and a0.id > 2 order by a0.id
select a0.id from t5x a0 join t20v a1 on a1.id = a0.id join t1v a2 on a2.v = a1.id where a1.id between 2 and 5 order by a0.id asc
select a0.id from t20u a0 join t2000x a1 on a1.id = a0.id join t5v a2 on a2.id = a0.id join t5x a3 on a3.id = a1.v where a2.id > 2 order by a2.id
select a0.id from t5n a0 join t0u a1 on a1.id = a0.v join t20v a2 on a2.id = a0.id join t200u a3 on a3.v = a0.id where a0.v < 4 order by a0.v asc
select a0.id from t0v a0 join t1u a1 on a1.v = a0.v join t20u a2 on a2.v = a0.id where a1.v > 2 and a2.v < 4 order by a1.v
select a0.id from t200n a0 join t200x a1 on a1.id = a0.v join t20n a2 on a2.id = a0.v where a1.id > 2 order by a1.id
select a0.id from t200x a0 join t5u a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id join t2000u a3 on a3.v = a0.id where a2.id > 2 and a3.v = 3 order by a3.v
select a0.id from t20u a0 join t2000v a1 on a1.id = a0.v join t1x a2 on a2.id = a0.id join t20v a3 on a3.id = a0.id where a0.v > 2 and a3.id < 4 order by a3.id asc
select a0.id from t1v a0 join t2000v a1 on a1.id = a0.id join t200n a2 on a2.id = a1.id join t5n a3 on a3.v = a2.id where a0.id > 2 order by a3.v
select a0.id from t2000n a0 join t20u a1 on a1.v = a0.id join t5x a2 on a2.id = a0.id where a2.id < 4 order by a2.id
select a0.id from t5v a0 join t200u a1 on a1.id = a0.id join t200v a2 on a2.id = a0.v where a0.id > 2 order by a0.id
select a0.id from t5u a0 join t20u a1 on a1.v = a0.v join t20v a2 on a2.v = a1.v where a0.v < 4 order by a1.v asc
select a0.id from t2000v a0 join t0u a1 on a1.v = a0.id join t200v a2 on a2.id = a0.id join t2000n a3 on a3.v = a2.v join t1n a4 on a4.v = a2.v where a3.v = 3 and a0.id > 2 order by a4.v
select a0.id from t2000u a0 join t2000v a1 on a1.v = a0.v join t1u a2 on a2.v = a1.v join t2000n a3 on a3.id = a0.id join t20v a4 on a4.id = a2.id where a3.v > 2 and a0.v < 4 order by a2.v asc
select a0.id from t0n a0 join t20x a1 on a1.v = a0.id join t5v a2 on a2.v = a0.id join t2000v a3 on a3.id = a1.v where a1.v < 4 and a0.v < 4 order by a1.v asc
select a0.id from t1v a0 join t20n a1 on a1.id = a0.id join t20v a2 on a2.id = a1.id where a1.v = 3 and a2.id < 4 order by a0.id
select a0.id from t2000n a0 join t2000u a1 on a1.id = a0.id join t2000v a2 on a2.v = a0.v where a2.id < 4 and a0.v between 2 and 5 order by a0.v asc
select a0.id from t20x a0 join t2000v a1 on a1.id = a0.id join t2000n a2 on a2.id = a0.id join t200n a3 on a3.id = a1.id join t20v a4 on a4.id = a0.v where a2.v = 3 and a1.id between 2 and 5 order by a1.id
select a0.id from t20u a0 join t200v a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id where a0.v < 4 and a1.id between 2 and 5 order by a2.id
select a0.id from t2000x a0 join t20v a1 on a1.id = a0.id join t20n a2 on a2.id = a0.id join t200v a3 on a3.id = a0.v where a1.id between 2 and 5 order by a0.id asc
select a0.id from t20v a0 join t0n a1 on a1.v = a0.v join t200v a2 on a2.id = a0.v where a2.id between 2 and 5 and a0.id between 2 and 5 order by a1.v asc
select a1.id from c1d a0 join c200q a1 on a1.v = a0.id join c5r a2 on a2.v = a0.v where a0.id < 4 order by a1.v
select a0.id from c20x a0 join c5c a1 on a1.id = a0.v join c20d a2 on a2.id = a0.id where a0.id between 2 and 5 and a1.w = 3 order by a0.id
select a2.id from c2000d a0 join c2000q a1 on a1.id = a0.id join c2000x a2 on a2.id = a1.id where a0.id > 2 and a1.id between 2 and 5 order by a2.id
select a3.id from c2000q a0 join c1c a1 on a1.id = a0.v join c200d a2 on a2.id = a0.v join c2000x a3 on a3.id = a0.v where a1.w < 4 and a2.id = 3 order by a3.id
select a2.id from c2000d a0 join c5q a1 on a1.v = a0.id join c20c a2 on a2.v = a0.id where a0.id = 0 order by a2.v
select a0.id from c1q a0 join c2000c a1 on a1.v = a0.id join c5c a2 on a2.v = a0.id where a0.id = 0 order by a0.id
select a0.id from c2000q a0 join c20d a1 on a1.id = a0.id join c2000d a2 on a2.v = a0.v where a1.id = 3 and a0.v > 2 order by a0.id
select a0.id from c2000x a0 join c20c a1 on a1.id = a0.v where a0.id between 2 and 5 and a1.id = 0 order by a0.v
select a2.id from c5r a0 join c200d a1 on a1.v = a0.id join c2000x a2 on a2.v = a1.id where a1.id between 2 and 5 order by a2.v
select a0.id from c2000r a0 join c20d a1 on a1.id = a0.id join c5d a2 on a2.id = a0.id where a1.id = 3 and a2.v between 2 and 5 order by a0.id
select a1.id from c200x a0 join c2000c a1 on a1.id = a0.id where a0.v = 0 and a1.id < 4 order by a1.id
select a3.id from c1q a0 join c5x a1 on a1.id = a0.v join c20r a2 on a2.id = a0.id join c200c a3 on a3.v = a2.id where a3.id = 0 order by a3.id
select a2.id from c200d a0 join c5r a1 on a1.id = a0.id join c1d a2 on a2.v = a1.v where a2.v between 2 and 5 and a1.v < 4 order by a2.v
select a0.id from c5r a0 join c5q a1 on a1.id = a0.id join c1r a2 on a2.id = a1.id where a2.id < 4 order by a0.id
select a1.id from c5c a0 join c5q a1 on a1.v = a0.id and a1.id = a0.id where a1.id between 2 and 5 order by a1.v
select a1.id from c2000d a0 join c2000c a1 on a1.id = a0.id and a1.id = a0.v where a0.id > 2 and a1.v between 2 and 5 order by a1.id
select a1.id from c1d a0 join c2000x a1 on a1.id = a0.id and a1.v = a0.v join c1d a2 on a2.id = a0.id join c1d a3 on a3.id = a1.v where a1.v = 3 order by a1.v
select a0.id from c5q a0 join c200d a1 on a1.id = a0.id join c5x a2 on a2.id = a0.id join c200c a3 on a3.v = a0.id and a3.v = a0.v where a3.w = 0 and a0.v < 4 order by a0.id
select a2.id from c2000r a0 join c200r a1 on a1.id = a0.id join c2000c a2 on a2.id = a1.id and a2.v = a1.id where a1.w < 4 and a0.id < 4 order by a2.v
select a0.id from c2000c a0 join c5q a1 on a1.id = a0.id join c200x a2 on a2.id = a1.id join c200r a3 on a3.v = a0.v where a2.id > 2 order by a0.id
select a0.id from c2000c a0 join c5q a1 on a1.id = a0.id and a1.id = a0.v join c200q a2 on a2.v = a1.v where a0.w < 4 and a1.id = 3 order by a0.id
select a0.id from c5d a0 join c2000c a1 on a1.v = a0.id and a1.id = a0.id join c1c a2 on a2.v = a1.v and a2.v = a1.v where a1.id between 2 and 5 order by a0.id
select a2.id from c1c a0 join c5x a1 on a1.v = a0.id join c5q a2 on a2.id = a1.v where a0.id = 3 order by a2.id
select a1.id from c5q a0 join c20r a1 on a1.id = a0.id where a0.v = 3 and a1.v = 3 order by a1.v
select a2.id from c2000x a0 join c5q a1 on a1.id = a0.id and a1.id = a0.v join c200r a2 on a2.v = a0.v join c20r a3 on a3.id = a0.v and a3.id = a0.id where a0.id = 3 and a2.w between 2 and 5 order by a2.v
select a1.id from c2000c a0 join c2000r a1 on a1.id = a0.id order by a1.v
select a1.id from c2000r a0 join c1c a1 on a1.id = a0.v join c200d a2 on a2.id = a1.v where a1.v = 3 order by a1.id
select a1.id from c1q a0 join c200c a1 on a1.id = a0.id join c200r a2 on a2.v = a0.id where a0.id between 2 and 5 and a1.w between 2 and 5 order by a1.id
select a2.id from c5c a0 join c1d a1 on a1.id = a0.id join c2000q a2 on a2.id = a1.id where a2.id < 4 order by a2.id
select a0.id from c2000r a0 join c20c a1 on a1.id = a0.id order by a0.v
select a1.id from c5c a0 join c2000c a1 on a1.v = a0.id where a1.id between 2 and 5 and a0.v = 0 order by a1.id
select a0.id from c20c a0 join c200c a1 on a1.id = a0.id join c200r a2 on a2.v = a1.v join c1c a3 on a3.id = a0.id where a0.id < 4 order by a0.id
select a2.id from c20q a0 join c5q a1 on a1.id = a0.v join c5q a2 on a2.id = a0.id where a2.id = 0 order by a2.id
select a2.id from c20d a0 join c20x a1 on a1.id = a0.id join c1r a2 on a2.id = a0.id order by a2.v
select a0.id from c1d a0 join c20r a1 on a1.id = a0.v join c20c a2 on a2.id = a1.v where a2.id = 0 order by a0.id
select a1.id from c5q a0 join c1q a1 on a1.id = a0.id where a1.id < 4 order by a1.id
select a2.id from c20c a0 join c1c a1 on a1.id = a0.id join c20q a2 on a2.id = a1.id where a2.w < 4 order by a2.id
select a2.id from c200c a0 join c20q a1 on a1.id = a0.id join c20q a2 on a2.id = a0.id order by a2.id
select a0.id from c1r a0 join c200c a1 on a1.v = a0.id join c5r a2 on a2.id = a1.v order by a0.v
select a2.id from c20r a0 join c5x a1 on a1.id = a0.id join c200r a2 on a2.v = a0.v order by a2.v
select a2.id from c20d a0 join c20q a1 on a1.v = a0.id join c1r a2 on a2.id = a1.id and a2.id = a1.v order by a2.v
select a0.id from c20q a0 join c2000r a1 on a1.id = a0.id and a1.v = a0.v join c1q a2 on a2.id = a0.id and a2.v = a0.v order by a0.id
select a1.id from c200d a0 join c2000r a1 on a1.id = a0.id and a1.v = a0.v join c20d a2 on a2.id = a1.id order by a1.id
select a2.id from c2000c a0 join c200r a1 on a1.v = a0.id join c20c a2 on a2.id = a0.id order by a2.id
select a3.id from c2000q a0 join c5c a1 on a1.v = a0.id join c20r a2 on a2.id = a0.v and a2.id = a0.id join c2000r a3 on a3.id = a1.id where a0.id > 2 order by a3.v
select a1.id from c20r a0 join c20q a1 on a1.v = a0.v order by a1.id
select a0.id from t1u a0 join t200u a1 on a1.id = a0.id join t0n a2 on a2.id = a0.id where a1.v > 2 order by a2.id asc
select a0.id from t0n a0 join t200v a1 on a1.id = a0.v join t20u a2 on a2.id = a1.v join t5n a3 on a3.id = a1.id order by a1.v asc
select a0.id from t5u a0 join t0n a1 on a1.v = a0.id join t2000x a2 on a2.id = a1.v where a0.v between 2 and 5 and a1.v between 2 and 5 order by a1.id asc
select a0.id from t0v a0 join t20u a1 on a1.id = a0.v join t5v a2 on a2.v = a1.id order by a1.id asc
select count(*) from t1n a0 join w20d a1 on a1.w = a0.v join w2000p a2 on a2.v = a0.v where a2.id = 4 and a1.id between 2 and 5
select count(*) from w20p a0 join w20v a1 on a1.id = a0.w join t200v a2 on a2.id = a1.w join w20p a3 on a3.v = a0.v where a3.id = 4 and a0.id = 3
select count(*) from w1v a0 join w2000p a1 on a1.w = a0.v join w20v a2 on a2.id = a1.v join w2000v a3 on a3.id = a1.v where a1.id = 0
select count(*) from t20n a0 join t200u a1 on a1.id = a0.id join w2000p a2 on a2.v = a0.id join w1v a3 on a3.w = a0.id where a2.id = 0
select count(*) from w1v a0 join w1p a1 on a1.v = a0.id join w200p a2 on a2.w = a0.v where a1.id = 2
select count(*) from w2000v a0 join w200p a1 on a1.v = a0.v join w1d a2 on a2.v = a0.id join t20v a3 on a3.id = a1.w where a1.id = 5
select a1.id from w1d a0 join t20u a1 on a1.id = a0.w join w2000p a2 on a2.v = a1.v where a2.id = 3 and a0.id = 3 order by a1.id
select count(*) from t5u a0 join t1u a1 on a1.v = a0.v join w20d a2 on a2.id = a0.v join w2000p a3 on a3.v = a2.w where a3.id = 5
select count(*) from t2000n a0 join w2000p a1 on a1.w = a0.id join w2000p a2 on a2.w = a0.v join w20v a3 on a3.v = a0.id where a2.id = 3
select a3.id from t5u a0 join w2000p a1 on a1.w = a0.v join t20v a2 on a2.v = a1.v join w2000p a3 on a3.v = a2.id where a3.id = 4 order by a3.v
select a0.id from w20p a0 join t200v a1 on a1.id = a0.v join t200u a2 on a2.id = a0.id where a0.id = 4 and a2.v > 2 order by a0.id
select count(*) from w2000p a0 join w20v a1 on a1.id = a0.w join w2000v a2 on a2.w = a1.w join t20n a3 on a3.v = a2.w where a0.id = 0
select count(*) from t5u a0 join t200v a1 on a1.id = a0.v join w1d a2 on a2.id = a0.id join w2000p a3 on a3.w = a0.v where a3.id = 1
select count(*) from w20p a0 join t20u a1 on a1.id = a0.v join w20p a2 on a2.w = a0.w join t5u a3 on a3.id = a1.id where a2.id = 1
select a0.id from t2000n a0 join t200n a1 on a1.id = a0.id join w1d a2 on a2.w = a0.v join w200p a3 on a3.w = a2.w where a3.id = 3 order by a0.v
select count(*) from w1v a0 join w1d a1 on a1.id = a0.id join w1p a2 on a2.v = a0.id where a2.id = 2
select a0.id from w20p a0 join t200n a1 on a1.id = a0.w join w20v a2 on a2.w = a1.v where a0.id = 1 order by a0.v
select count(*) from w200p a0 join w200v a1 on a1.v = a0.v join t20n a2 on a2.id = a0.id join t200v a3 on a3.id = a1.v where a0.id = 0
select a2.id from w1d a0 join t1u a1 on a1.v = a0.v join w200p a2 on a2.v = a1.v join t2000n a3 on a3.v = a2.id where a2.id = 2 order by a2.w
select count(*) from w20p a0 join t200u a1 on a1.v = a0.v join t20u a2 on a2.v = a1.id join w20p a3 on a3.w = a2.id where a0.id = 4
select count(*) from w2000p a0 join w200p a1 on a1.w = a0.id join w200v a2 on a2.id = a0.w join w20p a3 on a3.v = a2.id where a3.id = 0
select count(*) from w20v a0 join w20p a1 on a1.w = a0.v join w1v a2 on a2.w = a1.v join t1u a3 on a3.v = a1.w where a1.id = 4
select count(*) from w20d a0 join w2000p a1 on a1.v = a0.w join w200v a2 on a2.v = a0.id join w1v a3 on a3.id = a1.w where a1.id = 5 and a2.v between 2 and 5
select count(*) from w200p a0 join w20v a1 on a1.id = a0.w join w1p a2 on a2.v = a1.w where a2.id = 1
select a1.id from t200v a0 join w1d a1 on a1.id = a0.v join w200p a2 on a2.w = a0.v where a2.id = 4 order by a1.v
select count(*) from t20v a0 join w200v a1 on a1.v = a0.id join w2000p a2 on a2.w = a1.w join t20n a3 on a3.v = a0.id where a2.id = 1 and a0.v between 2 and 5
select count(*) from w200v a0 join w1p a1 on a1.v = a0.v join t200u a2 on a2.id = a1.w where a1.id = 1
select a1.id from w200p a0 join t20u a1 on a1.id = a0.id join t2000u a2 on a2.v = a0.v join t20n a3 on a3.v = a0.v where a0.id = 2 and a1.id > 2 order by a1.v
select count(*) from w2000p a0 join w200p a1 on a1.w = a0.v join w20v a2 on a2.v = a0.w where a1.id = 4
select a2.id from w1p a0 join t2000u a1 on a1.id = a0.v join w20p a2 on a2.w = a1.id where a0.id = 2 order by a2.v
select count(*) from t2000u a0 join w1v a1 on a1.v = a0.id join w200p a2 on a2.v = a1.w where a2.id = 3
select count(*) from t20v a0 join w20p a1 on a1.w = a0.id join t2000u a2 on a2.id = a0.v join w2000v a3 on a3.v = a1.v where a1.id = 3
select count(*) from w20v a0 join w20p a1 on a1.v = a0.id join t20n a2 on a2.v = a1.w where a1.id = 5
select count(*) from w200p a0 join w20p a1 on a1.id = a0.v join t200n a2 on a2.id = a0.v where a0.id = 4
select count(*) from t1u a0 join w200p a1 on a1.w = a0.id join w1v a2 on a2.w = a0.id join w200v a3 on a3.w = a2.w where a1.id = 3
select count(*) from w1d a0 join w1p a1 on a1.v = a0.v join w2000v a2 on a2.id = a1.w where a1.id = 1 and a2.v = 3
select count(*) from w1d a0 join t20v a1 on a1.v = a0.v join w1p a2 on a2.w = a1.v where a2.id = 5
select a2.id from w200d a0 join t2000n a1 on a1.id = a0.id join t1u a2 on a2.v = a1.id join w20p a3 on a3.v = a0.v where a3.id = 4 order by a2.id
select count(*) from w2000p a0 join w20p a1 on a1.v = a0.v join t2000u a2 on a2.v = a0.v join w1v a3 on a3.w = a2.v where a0.id = 4
select a2.id from t1n a0 join w20p a1 on a1.v = a0.v join w200v a2 on a2.w = a0.v where a1.id = 1 order by a2.w
select count(*) from w200p a0 join w2000p a1 on a1.id = a0.v join w1d a2 on a2.w = a0.v join w200d a3 on a3.id = a2.v where a0.id = 0
select count(*) from w1v a0 join t2000n a1 on a1.v = a0.id join w20p a2 on a2.v = a0.id where a2.id = 5
select count(*) from t20u a0 join t2000n a1 on a1.v = a0.id join w200p a2 on a2.v = a1.id where a2.id = 1 and a1.v = 3
select count(*) from w20d a0 join w20p a1 on a1.v = a0.id join t1n a2 on a2.v = a0.id where a1.id = 2
select count(*) from w20p a0 join w2000v a1 on a1.id = a0.v join t200u a2 on a2.id = a0.id where a0.id = 2
select count(*) from w2000p a0 join w200d a1 on a1.w = a0.v join t200n a2 on a2.id = a1.w where a0.id = 5 and a0.id = 3
select count(*) from t5u a0 join w1p a1 on a1.v = a0.v join t200n a2 on a2.id = a0.id where a1.id = 5
select a0.id from t1u a0 join w1p a1 on a1.w = a0.id join w200p a2 on a2.w = a0.v join t20v a3 on a3.id = a2.v where a1.id = 2 order by a0.v
select count(*) from t5u a0 join t20n a1 on a1.id = a0.id join w1p a2 on a2.w = a1.v where a2.id = 2
select a2.id from t200v a0 join w2000v a1 on a1.v = a0.v join w2000p a2 on a2.v = a0.v where a2.id = 1 order by a2.v
select count(*) from t1u a0 join w2000p a1 on a1.w = a0.id join w1v a2 on a2.id = a0.id join t20v a3 on a3.id = a0.v where a1.id = 5 and a3.v = 3
select a2.id from w2000d a0 join w200p a1 on a1.v = a0.id join w200v a2 on a2.w = a0.v where a1.id = 5 order by a2.id
select count(*) from w1p a0 join w1p a1 on a1.v = a0.w join w20p a2 on a2.v = a0.v where a0.id = 0
select count(*) from w20p a0 join t1u a1 on a1.v = a0.w join t20n a2 on a2.id = a0.id where a0.id = 0
select a1.id from t200u a0 join t2000u a1 on a1.v = a0.v join w20v a2 on a2.v = a0.v join w1p a3 on a3.v = a2.w where a3.id = 3 order by a1.v
select count(*) from t5u a0 join w200p a1 on a1.v = a0.id join w20d a2 on a2.w = a0.v join w20v a3 on a3.id = a2.id where a1.id = 0
select count(*) from w1d a0 join t200n a1 on a1.id = a0.v join w2000v a2 on a2.w = a0.w join w2000p a3 on a3.v = a1.v where a3.id = 5 and a2.id > 2
select count(*) from t1n a0 join w1p a1 on a1.w = a0.id join w20d a2 on a2.w = a1.w where a1.id = 4 and a1.id > 2
select a1.id from w2000d a0 join w2000p a1 on a1.v = a0.id join t20v a2 on a2.v = a1.v join w20p a3 on a3.v = a1.v where a3.id = 3 order by a1.v
select a2.id from w20p a0 join w200d a1 on a1.id = a0.v join w1p a2 on a2.id = a1.w where a0.id = 4 and a2.v between 2 and 5 order by a2.id
select a2.id from w1p a0 join w2000p a1 on a1.v = a0.w join t1u a2 on a2.id = a0.v where a0.id = 0 order by a2.v
select count(*) from w2000p a0 join t200n a1 on a1.v = a0.w join t200v a2 on a2.v = a0.w where a0.id = 4
select count(*) from w200v a0 join t200n a1 on a1.v = a0.id join t1n a2 on a2.v = a0.w join w200p a3 on a3.w = a1.id where a3.id = 0 and a0.v between 2 and 5
select count(*) from w2000v a0 join w20v a1 on a1.v = a0.v join w20v a2 on a2.w = a1.v join w200p a3 on a3.w = a0.id where a3.id = 0
select count(*) from w20p a0 join w1d a1 on a1.id = a0.id join w2000d a2 on a2.v = a0.id join w2000p a3 on a3.w = a2.id where a3.id = 3 and a0.w between 2 and 5
select a2.id from w1p a0 join w200v a1 on a1.w = a0.v join t5u a2 on a2.id = a1.id join t200n a3 on a3.v = a2.id where a0.id = 4 and a3.id > 2 order by a2.v
select count(*) from w2000p a0 join t5u a1 on a1.id = a0.w join w20p a2 on a2.w = a0.w join w20v a3 on a3.id = a2.w where a2.id = 1 and a0.id between 2 and 5
select count(*) from t2000u a0 join w200p a1 on a1.v = a0.v join t200v a2 on a2.v = a1.id where a1.id = 1
select count(*) from w2000p a0 join t1n a1 on a1.v = a0.v join w2000d a2 on a2.w = a0.id join w200d a3 on a3.w = a2.v where a0.id = 5
select count(*) from w20p a0 join w20d a1 on a1.id = a0.w join t20n a2 on a2.v = a0.v join w1v a3 on a3.id = a2.id where a0.id = 3
select count(*) from t20n a0 join t20n a1 on a1.v = a0.v join w20p a2 on a2.w = a1.v join t1n a3 on a3.id = a1.id where a2.id = 4
select count(*) from w200p a0 join t20u a1 on a1.id = a0.id join t1u a2 on a2.v = a0.v where a0.id = 3
select count(*) from t20v a0 join w200d a1 on a1.id = a0.v join w20p a2 on a2.v = a1.v where a2.id = 0
select count(*) from w1d a0 join t200n a1 on a1.id = a0.v join w20v a2 on a2.w = a1.v join w1p a3 on a3.w = a0.v where a3.id = 2 and a1.v = 3
select count(*) from w2000v a0 join t20u a1 on a1.id = a0.id join w2000p a2 on a2.w = a0.id join w200d a3 on a3.v = a1.v where a2.id = 3
select a0.id from w2000d a0 join w20p a1 on a1.id = a0.v join w200v a2 on a2.id = a1.v where a1.id = 2 order by a0.v
select a1.id from w2000d a0 join t20u a1 on a1.id = a0.v join w200p a2 on a2.v = a1.id where a2.id = 1 order by a1.id
select count(*) from t1u a0 join w1v a1 on a1.w = a0.v join w1p a2 on a2.w = a1.v where a2.id = 3
select count(*) from w2000p a0 join w2000v a1 on a1.w = a0.v join t20u a2 on a2.v = a0.v where a0.id = 2 and a0.id > 2
select a0.id from w200d a0 join w200v a1 on a1.v = a0.id join w1p a2 on a2.v = a1.w where a2.id = 2 and a0.v > 2 order by a0.w
select count(*) from t1u a0 join w20p a1 on a1.v = a0.v join w20v a2 on a2.w = a0.id where a1.id = 5 and a0.id > 2
select a3.id from w2000v a0 join w20d a1 on a1.id = a0.v join w200d a2 on a2.id = a1.id join w2000p a3 on a3.w = a1.w where a3.id = 1 and a1.id = 3 order by a3.v
select count(*) from t1n a0 join w200d a1 on a1.id = a0.v join t20n a2 on a2.id = a0.v join w2000p a3 on a3.v = a1.w where a3.id = 0
select count(*) from w200p a0 join t2000n a1 on a1.v = a0.v join t1u a2 on a2.id = a1.id join t20n a3 on a3.v = a0.w where a0.id = 4
select count(*) from w20p a0 join t200n a1 on a1.id = a0.v join w2000p a2 on a2.v = a1.v join t200n a3 on a3.v = a1.v where a2.id = 1 and a0.v > 2
select count(*) from w1p a0 join t1n a1 on a1.id = a0.v join t20v a2 on a2.id = a1.v where a0.id = 5 and a1.v between 2 and 5
select count(*) from t2000n a0 join w200p a1 on a1.id = a0.v join t2000n a2 on a2.id = a1.id join w2000p a3 on a3.v = a0.id where a3.id = 0
select count(*) from t200u a0 join t5u a1 on a1.v = a0.id join t20n a2 on a2.v = a1.id join w1p a3 on a3.w = a2.id where a3.id = 0
select count(*) from w200p a0 join w2000d a1 on a1.v = a0.v join w2000p a2 on a2.v = a1.w join w2000v a3 on a3.id = a1.id where a2.id = 5
select a0.id from w200d a0 join w20p a1 on a1.v = a0.v join w200d a2 on a2.id = a0.w join t200v a3 on a3.id = a1.v where a1.id = 1 order by a0.id
select count(*) from w20p a0 join t2000n a1 on a1.v = a0.w join w1p a2 on a2.v = a1.v join w1d a3 on a3.id = a1.id where a2.id = 2
select count(*) from w1v a0 join w1v a1 on a1.w = a0.id join w2000p a2 on a2.w = a1.v join w1v a3 on a3.id = a1.v where a2.id = 2
select a1.id from w20p a0 join w1p a1 on a1.id = a0.v join w1d a2 on a2.id = a0.w join t200u a3 on a3.id = a0.v where a0.id = 1 and a1.v between 2 and 5 order by a1.id
select count(*) from w1v a0 join w1p a1 on a1.w = a0.w join w1d a2 on a2.w = a1.w where a1.id = 0 and a0.v = 3
select a0.id from w20p a0 join w200v a1 on a1.w = a0.w join t200u a2 on a2.id = a0.id where a0.id = 1 order by a0.id
select count(*) from w2000d a0 join w20d a1 on a1.v = a0.w join w2000p a2 on a2.w = a1.v join w200p a3 on a3.id = a2.v where a2.id = 4
select a2.id from t20n a0 join w2000d a1 on a1.id = a0.id join t1u a2 on a2.id = a1.v join w200p a3 on a3.v = a2.v where a3.id = 2 order by a2.id
select a1.id from t2000n a0 join w200p a1 on a1.w = a0.id join w1p a2 on a2.id = a1.v where a1.id = 2 order by a1.v
select a0.id from w20p a0 join w1v a1 on a1.w = a0.v join w200v a2 on a2.v = a1.w join t200u a3 on a3.id = a0.v where a0.id = 5 order by a0.id
select count(*) from w1v a0 join t1n a1 on a1.v = a0.w join t200v a2 on a2.v = a0.id join w20p a3 on a3.v = a2.id where a3.id = 2
select count(*) from t200v a0 join w2000p a1 on a1.v = a0.v join t20v a2 on a2.v = a1.w join w1d a3 on a3.w = a2.v where a1.id = 2 and a0.v between 2 and 5
select a2.id from t1u a0 join w2000p a1 on a1.v = a0.v join w2000d a2 on a2.id = a0.v where a1.id = 5 and a0.v > 2 order by a2.w
select count(*) from w20d a0 join w20p a1 on a1.w = a0.id join t20v a2 on a2.v = a1.v join w1d a3 on a3.v = a0.v where a1.id = 5 and a2.v = 3
select count(*) from w1p a0 join w200d a1 on a1.v = a0.w join w1d a2 on a2.w = a0.v join w20v a3 on a3.v = a0.w where a0.id = 4 and a0.v > 2
select count(*) from w2000p a0 join w1p a1 on a1.id = a0.w join w1d a2 on a2.v = a0.w where a1.id = 0 and a1.w between 2 and 5
select a0.id from w200p a0 join w20p a1 on a1.v = a0.id join t20u a2 on a2.v = a1.v where a0.id = 4 and a0.w > 2 order by a0.w
select count(*) from w2000p a0 join w200v a1 on a1.w = a0.v join w1d a2 on a2.id = a1.v where a0.id = 2 and a0.v between 2 and 5
select count(*) from t1u a0 join w2000p a1 on a1.id = a0.v join w200v a2 on a2.w = a1.id where a1.id = 0 and a1.v = 3
select count(*) from t20u a0 join w20p a1 on a1.w = a0.id join t2000n a2 on a2.id = a1.w where a1.id = 4 and a2.id between 2 and 5
select a1.id from t2000u a0 join w20p a1 on a1.w = a0.v join t200u a2 on a2.id = a1.v where a1.id = 0 and a2.id > 2 order by a1.id
select count(*) from w20v a0 join w20p a1 on a1.w = a0.v join w2000p a2 on a2.v = a1.v where a1.id = 3 and a1.v between 2 and 5
select a1.id from w200d a0 join w20p a1 on a1.v = a0.id join t200u a2 on a2.id = a1.w where a1.id = 5 and a2.id = 3 order by a1.id
select count(*) from w200v a0 join w1p a1 on a1.id = a0.w join w20d a2 on a2.v = a0.w where a1.id = 3 and a1.v > 2
select count(*) from w1d a0 join w2000v a1 on a1.v = a0.v join w2000p a2 on a2.v = a0.id join w20d a3 on a3.v = a1.id where a2.id = 1 and a2.v between 2 and 5
select count(*) from t5u a0 join w20p a1 on a1.w = a0.v join w2000d a2 on a2.w = a0.id join w2000v a3 on a3.v = a2.w where a1.id = 4 and a0.v = 3
select count(*) from w200p a0 join w200d a1 on a1.v = a0.v join w1p a2 on a2.w = a0.w where a0.id = 3 and a2.w = 3
select a0.id from t1u a0 join w1p a1 on a1.v = a0.v join w20d a2 on a2.id = a1.v join w1v a3 on a3.id = a2.w where a1.id = 3 and a2.id > 2 order by a0.v
select a1.id from w2000d a0 join w2000p a1 on a1.v = a0.id join w20p a2 on a2.id = a1.id join w200d a3 on a3.id = a2.w where a2.id = 1 and a2.v = 3 order by a1.w
select count(*) from t200v a0 join w20p a1 on a1.id = a0.id join w20d a2 on a2.w = a0.id where a1.id = 1 and a2.v between 2 and 5
select count(*) from w2000d a0 join t1u a1 on a1.v = a0.v join w1p a2 on a2.id = a0.w join t200v a3 on a3.v = a1.id where a2.id = 1 and a0.id between 2 and 5
select count(*) from w1d a0 join t5u a1 on a1.v = a0.v join w2000p a2 on a2.id = a0.w join t20v a3 on a3.id = a2.w where a2.id = 3 and a2.v > 2
select count(*) from w2000p a0 join t5u a1 on a1.id = a0.v join w200v a2 on a2.id = a0.v where a0.id = 4 and a2.id = 3
select count(*) from w20v a0 join t20v a1 on a1.v = a0.w join w2000d a2 on a2.v = a0.w join w2000p a3 on a3.id = a2.id where a3.id = 1 and a0.w between 2 and 5
select a0.id from w200p a0 join t2000n a1 on a1.id = a0.v join w20d a2 on a2.id = a0.v join w1d a3 on a3.v = a1.id where a0.id = 4 and a1.id between 2 and 5 order by a0.v
select a3.id from w200p a0 join t2000u a1 on a1.id = a0.id join w1p a2 on a2.id = a0.v join t2000u a3 on a3.v = a0.id where a2.id = 0 and a2.v > 2 order by a3.id
select count(*) from w1d a0 join t20v a1 on a1.v = a0.v join w200p a2 on a2.v = a1.id where a2.id = 1 and a1.id between 2 and 5
select count(*) from w2000p a0 join t20n a1 on a1.v = a0.id join w20p a2 on a2.id = a0.v where a2.id = 4 and a1.v = 3
select count(*) from w1p a0 join t5u a1 on a1.id = a0.w join t2000u a2 on a2.id = a0.id where a0.id = 4 and a0.v between 2 and 5
select count(*) from w1d a0 join t20v a1 on a1.id = a0.id join t1n a2 on a2.v = a1.id join w2000p a3 on a3.w = a0.id where a3.id = 4 and a0.id = 3
select count(*) from w20d a0 join w2000p a1 on a1.w = a0.v join w200v a2 on a2.w = a0.v where a1.id = 3 and a0.v = 3
select a1.id from t200u a0 join w200p a1 on a1.w = a0.id join w20v a2 on a2.id = a0.v where a1.id = 5 and a1.v between 2 and 5 order by a1.id
select a2.id from w2000p a0 join t20v a1 on a1.v = a0.v join w1v a2 on a2.id = a1.id where a0.id = 0 and a0.v > 2 order by a2.w
select a0.id from t20n a0 join w2000p a1 on a1.w = a0.id join w1v a2 on a2.v = a1.id join t200n a3 on a3.id = a1.v where a1.id = 0 and a3.id = 3 order by a0.v
select count(*) from w2000d a0 join t5u a1 on a1.v = a0.id join w1p a2 on a2.id = a0.v where a2.id = 1 and a1.v between 2 and 5
select a1.id from w200v a0 join w20p a1 on a1.w = a0.id join w1d a2 on a2.v = a0.w where a1.id = 2 and a1.w = 3 order by a1.w
select count(*) from w200p a0 join w1d a1 on a1.id = a0.w join w200d a2 on a2.id = a0.w join t200u a3 on a3.id = a2.v where a0.id = 5 and a0.v = 3
select a0.id from w2000p a0 join w200v a1 on a1.v = a0.v join t2000u a2 on a2.id = a0.v join w1p a3 on a3.v = a1.w where a0.id = 4 and a2.id between 2 and 5 order by a0.w
select a2.id from w200p a0 join t200n a1 on a1.id = a0.w join w200d a2 on a2.w = a1.id join w200d a3 on a3.id = a1.v where a0.id = 5 and a0.v between 2 and 5 order by a2.w
select count(*) from w2000p a0 join w2000v a1 on a1.id = a0.w join w1d a2 on a2.w = a0.w join t20v a3 on a3.v = a2.id where a0.id = 1 and a0.w between 2 and 5
select count(*) from w20d a0 join t200n a1 on a1.id = a0.v join w200p a2 on a2.w = a1.id join w1p a3 on a3.w = a1.v where a2.id = 4 and a2.v between 2 and 5
select a1.id from w1p a0 join w1v a1 on a1.v = a0.id join t1n a2 on a2.v = a0.w where a0.id = 4 and a0.v between 2 and 5 order by a1.v
select count(*) from w2000p a0 join w1d a1 on a1.v = a0.w join t20v a2 on a2.id = a1.v join t200u a3 on a3.id = a2.id where a0.id = 2 and a3.id = 3
select count(*) from t200v a0 join w2000p a1 on a1.id = a0.v join t200n a2 on a2.id = a1.v join w2000d a3 on a3.id = a0.v where a1.id = 3 and a3.v between 2 and 5
select a0.id from w2000v a0 join w1d a1 on a1.v = a0.id join w2000p a2 on a2.v = a1.w where a2.id = 2 and a2.w = 3 order by a0.w
select count(*) from w200p a0 join t20n a1 on a1.v = a0.w join w200d a2 on a2.w = a0.w where a0.id = 5 and a1.v between 2 and 5
select count(*) from w200p a0 join t1n a1 on a1.id = a0.v join w1d a2 on a2.v = a0.id where a0.id = 3 and a0.v = 3
select a1.id from t200n a0 join w200d a1 on a1.w = a0.id join w1p a2 on a2.v = a1.id join w20p a3 on a3.v = a0.v where a2.id = 3 and a2.v between 2 and 5 order by a1.w
select a1.id from w2000d a0 join w200v a1 on a1.v = a0.w join w200p a2 on a2.id = a1.v join w20d a3 on a3.v = a0.id where a2.id = 0 and a2.w between 2 and 5 order by a1.id
select a1.id from t2000n a0 join w200v a1 on a1.v = a0.id join w2000p a2 on a2.w = a1.w join w1v a3 on a3.v = a1.id where a2.id = 3 and a2.v = 3 order by a1.w
select a0.id from t200n a0 join t2000n a1 on a1.v = a0.id join w20p a2 on a2.w = a0.v join t5u a3 on a3.v = a0.v where a2.id = 3 and a3.v > 2 order by a0.id
select count(*) from t2000u a0 join w20p a1 on a1.v = a0.id join t20v a2 on a2.id = a0.v join w1v a3 on a3.w = a2.id where a1.id = 3 and a1.w between 2 and 5
select a0.id from w20d a0 join w200v a1 on a1.id = a0.w join w200p a2 on a2.w = a0.id join t200v a3 on a3.id = a2.id where a2.id = 1 and a0.id > 2 order by a0.w
select count(*) from w2000v a0 join w20d a1 on a1.v = a0.w join w1p a2 on a2.v = a1.id where a2.id = 5 and a2.v > 2
select count(*) from w2000d a0 join w200p a1 on a1.w = a0.v join t2000u a2 on a2.v = a0.w where a1.id = 1 and a0.v = 3
select count(*) from w2000p a0 join w200v a1 on a1.w = a0.w join t20n a2 on a2.id = a1.v join w1p a3 on a3.v = a0.w where a0.id = 2 and a1.w > 2
select count(*) from w20p a0 join t20u a1 on a1.v = a0.id join w2000v a2 on a2.w = a0.w join w200v a3 on a3.id = a0.v where a0.id = 0 and a3.id > 2
select count(*) from t200v a0 join t1u a1 on a1.id = a0.v join w20p a2 on a2.v = a0.v where a2.id = 4 and a2.v > 2
select count(*) from w1v a0 join w200p a1 on a1.w = a0.w join t2000u a2 on a2.id = a0.id join t200u a3 on a3.v = a1.w where a1.id = 2 and a0.w between 2 and 5
select a1.id from w1p a0 join w200v a1 on a1.v = a0.w join w2000d a2 on a2.w = a1.v join w200v a3 on a3.v = a0.v where a0.id = 0 and a0.v > 2 order by a1.w
select a0.id from w2000d a0 join t20n a1 on a1.id = a0.w join w20p a2 on a2.w = a0.id where a2.id = 2 and a2.w between 2 and 5 order by a0.w
select count(*) from t200v a0 join w200d a1 on a1.id = a0.v join t20n a2 on a2.v = a1.w join w2000p a3 on a3.v = a1.w where a3.id = 3 and a3.v > 2
select count(*) from w1p a0 join w1v a1 on a1.w = a0.v join t2000u a2 on a2.id = a1.id join t1n a3 on a3.v = a2.v where a0.id = 2 and a1.w = 3
select count(*) from t2000n a0 join w1d a1 on a1.id = a0.id join t2000u a2 on a2.v = a0.v join w200p a3 on a3.w = a1.id where a3.id = 2 and a0.id > 2
select count(*) from t20v a0 join w1p a1 on a1.v = a0.v join w2000d a2 on a2.id = a0.v where a1.id = 2 and a0.v between 2 and 5
select count(*) from w1p a0 join t200u a1 on a1.id = a0.v join t1u a2 on a2.v = a0.id where a0.id = 3 and a1.id = 3
select count(*) from w20p a0 join t20n a1 on a1.id = a0.w join t20v a2 on a2.id = a1.v join t200u a3 on a3.id = a1.id where a0.id = 2 and a1.id = 3
select count(*) from w200p a0 join w200v a1 on a1.v = a0.v join w200v a2 on a2.id = a0.id join w20p a3 on a3.id = a2.id where a3.id = 0 and a1.v = 3
select count(*) from t20v a0 join w1p a1 on a1.id = a0.v join w1d a2 on a2.w = a0.v where a1.id = 4 and a2.id = 3
select a2.id from w1v a0 join w20p a1 on a1.w = a0.id join w1v a2 on a2.v = a0.w where a1.id = 5 and a1.w = 3 order by a2.w
select count(*) from w20d a0 join t20u a1 on a1.id = a0.w join w1p a2 on a2.id = a1.id where a2.id = 5 and a2.v = 3
select a0.id from w20d a0 join w20p a1 on a1.w = a0.w join t2000n a2 on a2.id = a0.w where a1.id = 4 and a2.id = 3 order by a0.v
select count(*) from w1d a0 join w200p a1 on a1.v = a0.v join w20p a2 on a2.id = a0.v join w200p a3 on a3.id = a0.v where a2.id = 0 and a0.w > 2
select a2.id from w20p a0 join w20v a1 on a1.id = a0.w join t200n a2 on a2.id = a0.id join t1n a3 on a3.id = a2.v where a0.id = 4 and a0.v > 2 order by a2.id
select count(*) from w20p a0 join w200d a1 on a1.w = a0.v join w2000v a2 on a2.w = a0.id where a0.id = 2 and a0.w between 2 and 5
select count(*) from w1p a0 join t20u a1 on a1.id = a0.v join w20p a2 on a2.w = a1.id where a2.id = 4 and a2.v = 3
select count(*) from t20n a0 join w1p a1 on a1.id = a0.v join t200u a2 on a2.v = a1.w where a1.id = 0 and a2.v > 2
select count(*) from w2000p a0 join w2000p a1 on a1.w = a0.w join t200v a2 on a2.id = a1.w where a1.id = 3 and a0.w > 2
select count(*) from w2000d a0 join w1v a1 on a1.w = a0.w join w1p a2 on a2.id = a0.id where a2.id = 5 and a2.v between 2 and 5
select a2.id from w2000p a0 join w1v a1 on a1.w = a0.id join t20v a2 on a2.v = a0.id join t2000u a3 on a3.v = a1.v where a0.id = 1 and a0.w between 2 and 5 order by a2.id
select count(*) from w20p a0 join t5u a1 on a1.v = a0.v join w2000d a2 on a2.w = a0.w where a0.id = 0 and a0.w = 3
select count(*) from t200u a0 join t20n a1 on a1.id = a0.v join w1p a2 on a2.id = a0.id join w1p a3 on a3.v = a0.id where a3.id = 2 and a3.w = 3
select a2.id from t200n a0 join w200v a1 on a1.v = a0.id join w2000p a2 on a2.id = a1.id join w2000d a3 on a3.w = a1.v where a2.id = 0 and a2.v = 3 order by a2.w
select count(*) from t20v a0 join w200p a1 on a1.id = a0.v join w200d a2 on a2.w = a1.v where a1.id = 4 and a1.v between 2 and 5
select count(*) from w2000d a0 join w1p a1 on a1.id = a0.v join t1u a2 on a2.id = a0.v where a1.id = 0 and a0.id = 3
select a2.id from w200v a0 join w20p a1 on a1.v = a0.id join t200n a2 on a2.v = a0.id join w1d a3 on a3.id = a0.id where a1.id = 1 and a0.id = 3 order by a2.v
select count(*) from w2000p a0 join w20v a1 on a1.v = a0.w join t20u a2 on a2.v = a1.id where a0.id = 2 and a1.v between 2 and 5
select count(*) from w200p a0 join t2000n a1 on a1.v = a0.w join t2000u a2 on a2.v = a1.v where a0.id = 3 and a1.v = 3
select a2.id from w2000p a0 join t200v a1 on a1.id = a0.id join w20d a2 on a2.v = a0.v where a0.id = 1 and a0.v between 2 and 5 order by a2.v
select count(*) from w200p a0 join w20p a1 on a1.w = a0.v join w2000d a2 on a2.v = a0.id join t200u a3 on a3.id = a1.id where a0.id = 3 and a1.w = 3
select a2.id from w1v a0 join w2000p a1 on a1.v = a0.w join w2000p a2 on a2.v = a0.id where a1.id = 0 and a1.w > 2 order by a2.w
select count(*) from w2000p a0 join w2000p a1 on a1.v = a0.id join w2000p a2 on a2.w = a1.v where a1.id = 0 and a1.w > 2
select a0.id from w200p a0 join t1n a1 on a1.id = a0.v join t200n a2 on a2.v = a0.w where a0.id = 5 and a2.v = 3 order by a0.v
select count(*) from t2000n a0 join w2000p a1 on a1.w = a0.id join w20d a2 on a2.id = a0.id where a1.id = 5 and a2.id = 3
select count(*) from t20n a0 join w200p a1 on a1.v = a0.v join w1d a2 on a2.w = a0.v join w2000p a3 on a3.id = a0.id where a1.id = 5 and a2.w > 2
select count(*) from w200d a0 join w200p a1 on a1.w = a0.w join w1v a2 on a2.id = a1.id join t20v a3 on a3.v = a2.id where a1.id = 0 and a1.w = 3
select first 3 a0.id from c2000d a0 join c2000c a1 on a1.v = a0.id join c2000c a2 on a2.v = a1.id where a1.id > 2 and a2.id = 3 order by a0.id desc
select first 3 a0.id from c20d a0 join c5x a1 on a1.id = a0.id where a1.v between 2 and 5 order by a0.v desc
select first 3 a2.id from c200c a0 join c200q a1 on a1.id = a0.id join c1x a2 on a2.id = a0.id where a1.v < 4 order by a2.id
select first 3 a1.id from c1q a0 join c200c a1 on a1.id = a0.id join c200r a2 on a2.v = a0.id where a0.id between 2 and 5 and a1.w between 2 and 5 order by a1.id
select first 3 a1.id from c200r a0 join c20d a1 on a1.v = a0.id join c1q a2 on a2.v = a1.id join c200d a3 on a3.v = a2.id where a3.w between 2 and 5 and a1.w = 0 order by a1.v desc
select first 3 a2.id from c200r a0 join c20r a1 on a1.id = a0.id join c200q a2 on a2.id = a1.id order by a2.v
select first 3 a1.id from c20q a0 join c200x a1 on a1.v = a0.id join c1q a2 on a2.v = a1.id order by a1.v
select first 3 a2.id from c200d a0 join c2000x a1 on a1.v = a0.v join c5r a2 on a2.v = a0.id order by a2.id
select first 3 a0.id from c2000r a0 join c1x a1 on a1.id = a0.id join c5d a2 on a2.v = a1.v join c2000r a3 on a3.id = a0.id where a2.w between 2 and 5 and a0.id between 2 and 5 order by a0.id
select first 3 a1.id from c5x a0 join c5r a1 on a1.v = a0.v join c200q a2 on a2.v = a0.id order by a1.id desc
select first 3 a2.id from c2000x a0 join c1c a1 on a1.id = a0.id join c200d a2 on a2.id = a0.v where a0.id between 2 and 5 order by a2.v desc
select first 3 a0.id from c200x a0 join c5r a1 on a1.v = a0.id join c200q a2 on a2.v = a0.id order by a0.id
select first 3 a2.id from c1q a0 join c5r a1 on a1.id = a0.v join c20x a2 on a2.v = a1.id join c1q a3 on a3.id = a2.id where a0.id > 2 and a2.w between 2 and 5 order by a2.id desc
select first 3 a1.id from c1x a0 join c1r a1 on a1.id = a0.id join c5d a2 on a2.v = a0.v where a0.id = 0 and a1.id = 0 order by a1.id desc
select first 3 a1.id from c200r a0 join c2000q a1 on a1.v = a0.v where a1.id between 2 and 5 and a0.v > 2 order by a1.v desc
select first 3 a0.id from c20c a0 join c5r a1 on a1.id = a0.id order by a0.v
select first 3 a1.id from c1r a0 join c20c a1 on a1.id = a0.id order by a1.id desc
select first 3 a1.id from c20c a0 join c1d a1 on a1.v = a0.v join c20r a2 on a2.id = a1.id join c20x a3 on a3.id = a1.v where a3.v between 2 and 5 order by a1.id
select first 3 a0.id from c20c a0 join c20r a1 on a1.id = a0.id order by a0.id desc
select first 3 a2.id from c1x a0 join c200x a1 on a1.id = a0.id join c5d a2 on a2.id = a0.v order by a2.id
select first 3 a1.id from c2000r a0 join c5d a1 on a1.v = a0.id join c2000d a2 on a2.v = a1.id where a0.id < 4 order by a1.id desc
select first 3 a0.id from c20x a0 join c200c a1 on a1.id = a0.v join c200d a2 on a2.id = a1.id where a0.w = 0 and a2.v > 2 order by a0.id
select first 3 a0.id from c1r a0 join c20x a1 on a1.id = a0.id where a0.w < 4 order by a0.v
select first 3 a2.id from c200x a0 join c5c a1 on a1.v = a0.v join c200d a2 on a2.id = a0.id order by a2.id
select first 3 a0.id from c2000q a0 join c20d a1 on a1.id = a0.id join c2000d a2 on a2.v = a0.v where a1.id = 3 and a0.v > 2 order by a0.id
select first 3 a1.id from c1c a0 join c1x a1 on a1.id = a0.id join c2000q a2 on a2.v = a1.id where a0.id = 0 and a1.v > 2 order by a1.id desc
select first 3 a1.id from c2000r a0 join c5x a1 on a1.v = a0.id join c2000r a2 on a2.id = a0.id join c5d a3 on a3.id = a1.id where a2.w = 0 order by a1.id desc
select first 3 a1.id from c5x a0 join c200q a1 on a1.id = a0.id join c1x a2 on a2.v = a0.v order by a1.id
select first 3 a0.id from c200x a0 join c2000q a1 on a1.id = a0.id order by a0.id
select first 3 a1.id from c200q a0 join c20c a1 on a1.id = a0.v join c200r a2 on a2.id = a0.id join c20q a3 on a3.v = a0.v where a3.id < 4 and a0.w > 2 order by a1.v desc
select first 3 a0.id from c5c a0 join c20q a1 on a1.v = a0.id join c1r a2 on a2.id = a0.id order by a0.id desc
select first 3 a1.id from c20r a0 join c1r a1 on a1.id = a0.id join c5r a2 on a2.id = a0.v where a0.v = 3 order by a1.v desc
select first 3 a1.id from c2000r a0 join c200c a1 on a1.id = a0.v where a1.w < 4 order by a1.id
select first 3 a2.id from c2000d a0 join c200d a1 on a1.id = a0.id join c20r a2 on a2.id = a1.v where a1.id = 0 and a0.w = 0 order by a2.v desc
select first 3 a0.id from c1c a0 join c2000d a1 on a1.v = a0.v join c200x a2 on a2.v = a0.id order by a0.id desc
select first 3 a0.id from c20c a0 join c2000r a1 on a1.id = a0.id order by a0.v
select first 3 a2.id from c5c a0 join c2000q a1 on a1.id = a0.id join c1c a2 on a2.v = a1.v join c1x a3 on a3.id = a2.id order by a2.id
select first 3 a2.id from c5r a0 join c200d a1 on a1.v = a0.id join c2000x a2 on a2.v = a1.id where a1.id between 2 and 5 order by a2.v
select first 3 a2.id from c5d a0 join c1d a1 on a1.v = a0.id join c2000d a2 on a2.id = a1.v join c200d a3 on a3.v = a0.id where a2.id < 4 order by a2.v desc
select first 3 a0.id from c20r a0 join c2000x a1 on a1.v = a0.id join c1x a2 on a2.id = a1.v where a0.id = 3 order by a0.v
select first 3 a2.id from c5x a0 join c1d a1 on a1.id = a0.id join c20c a2 on a2.v = a1.v join c5r a3 on a3.id = a2.v where a0.id between 2 and 5 order by a2.id
select first 3 a0.id from c200q a0 join c20d a1 on a1.id = a0.id join c200r a2 on a2.id = a0.v order by a0.id desc
select first 3 a2.id from c1q a0 join c1q a1 on a1.v = a0.id join c20d a2 on a2.id = a1.id order by a2.v
select first 3 a1.id from c200r a0 join c2000c a1 on a1.id = a0.v join c2000q a2 on a2.id = a0.id order by a1.v desc
select first 3 a2.id from c1c a0 join c2000r a1 on a1.v = a0.id join c200q a2 on a2.id = a0.v order by a2.id desc
select first 3 a0.id from c200x a0 join c5r a1 on a1.id = a0.id join c1x a2 on a2.v = a0.id where a2.v = 3 and a0.id = 3 order by a0.v
select first 3 a1.id from c2000c a0 join c2000r a1 on a1.id = a0.id join c1x a2 on a2.id = a0.id where a0.id > 2 order by a1.v
select first 3 a2.id from c20r a0 join c5x a1 on a1.id = a0.id join c200r a2 on a2.v = a0.v order by a2.v
select first 3 a1.id from c5c a0 join c2000q a1 on a1.v = a0.id join c20x a2 on a2.id = a0.id where a0.v = 0 order by a1.id
select first 3 a2.id from c1q a0 join c5c a1 on a1.v = a0.id join c20c a2 on a2.id = a1.v where a2.v = 0 and a0.id > 2 order by a2.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v < 50 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v < 50 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v > 20 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v > 20 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v between 10 and 90 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v between 10 and 90 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v = 7 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v = 7 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.id = 4 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.id = 4 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.id = 4 and a0.v < 80 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.id = 4 and a0.v < 80 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v < 50 and a1.id > 2 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.id = a0.id where a0.v < 50 and a1.id > 2 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v < 50 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v < 50 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v > 20 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v > 20 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v between 10 and 90 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v between 10 and 90 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v = 7 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v = 7 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.id = 4 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.id = 4 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.id = 4 and a0.v < 80 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.id = 4 and a0.v < 80 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v < 50 and a1.id > 2 order by a0.v desc
select first 3 a0.id from e200r a0 join c20q a1 on a1.v = a0.v where a0.v < 50 and a1.id > 2 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v < 50 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v < 50 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v > 20 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v > 20 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v between 10 and 90 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v between 10 and 90 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v = 7 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v = 7 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.id = 4 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.id = 4 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.id = 4 and a0.v < 80 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.id = 4 and a0.v < 80 order by a0.v desc
select a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v < 50 and a1.id > 2 order by a0.v desc
select first 3 a0.id from e200r a0 join c2000r a1 on a1.id = a0.id where a0.v < 50 and a1.id > 2 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v < 50 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v < 50 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v > 20 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v > 20 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v between 10 and 90 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v between 10 and 90 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v >= 5 and a0.v <= 60 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v = 7 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v = 7 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.id = 4 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.id = 4 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.id = 4 and a0.v < 80 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.id = 4 and a0.v < 80 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v < 50 and a1.id > 2 order by a0.v desc
select first 3 a0.id from e200r a0 join c5d a1 on a1.v = a0.id where a0.v < 50 and a1.id > 2 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id join c20q a2 on a2.id = a1.id order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id join c20q a2 on a2.id = a1.id where a0.v < 50 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id join c20q a2 on a2.id = a1.id where a0.v > 20 order by a0.v desc
select a0.id from e200r a0 join c5d a1 on a1.id = a0.id join c20q a2 on a2.id = a1.id where a0.v between 10 and 90 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v join c20q a2 on a2.id = a1.id order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v join c20q a2 on a2.id = a1.id where a0.v < 50 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v join c20q a2 on a2.id = a1.id where a0.v > 20 order by a0.v desc
select a0.id from e200r a0 join c20q a1 on a1.v = a0.v join c20q a2 on a2.id = a1.id where a0.v between 10 and 90 order by a0.v desc
select a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.s from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.s from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.s from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.id, a1.s from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.id, a1.s from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.id, a1.s from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a1.c1, a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a1.c1, a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a1.c1, a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.v5 from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.v5 from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.v5 from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a1.v3, a1.n from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a1.v3, a1.n from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a1.v3, a1.n from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.b, a0.d from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.b, a0.d from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.b, a0.d from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.dt, a0.ts from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.dt, a0.ts from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.dt, a0.ts from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.c3, a1.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a0.c3, a1.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a0.c3, a1.id from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a1.t, a1.b from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id
select a1.t, a1.b from ta50 a0 join tb200 a1 on a1.k = a0.id order by a1.s
select a1.t, a1.b from ta50 a0 join tb200 a1 on a1.k = a0.id order by a0.id desc
select a0.id from tb200 a0 join ta50 a1 on a1.id = a0.k order by a0.id
select a0.id from tb200 a0 join ta50 a1 on a1.id = a0.k order by a1.s
select a0.id from tb200 a0 join ta50 a1 on a1.id = a0.k order by a0.id desc
select a0.s from tb200 a0 join ta50 a1 on a1.id = a0.k order by a0.id
select a0.s from tb200 a0 join ta50 a1 on a1.id = a0.k order by a1.s
select a0.s from tb200 a0 join ta50 a1 on a1.id = a0.k order by a0.id desc
select a0.id, a1.s from tb200 a0 join ta50 a1 on a1.id = a0.k order by a0.id
select a0.id, a1.s from tb200 a0 join ta50 a1 on a1.id = a0.k order by a1.s
select a0.id, a1.s from tb200 a0 join ta50 a1 on a1.id = a0.k order by a0.id desc
select a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.s from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.s from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.s from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.id, a1.s from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.id, a1.s from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.id, a1.s from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a1.c1, a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a1.c1, a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a1.c1, a0.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.v5 from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.v5 from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.v5 from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a1.v3, a1.n from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a1.v3, a1.n from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a1.v3, a1.n from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.b, a0.d from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.b, a0.d from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.b, a0.d from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.dt, a0.ts from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.dt, a0.ts from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.dt, a0.ts from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.c3, a1.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a0.c3, a1.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a0.c3, a1.id from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a1.t, a1.b from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id
select a1.t, a1.b from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a1.s
select a1.t, a1.b from ta50 a0 join tb200 a1 on a1.k = a0.id join tc20 a2 on a2.k = a0.id order by a0.id desc
select a0.id from tc20 a0 join ta50 a1 on a1.id = a0.k order by a0.id
select a0.id from tc20 a0 join ta50 a1 on a1.id = a0.k order by a1.s
select a0.id from tc20 a0 join ta50 a1 on a1.id = a0.k order by a0.id desc
select a0.s from tc20 a0 join ta50 a1 on a1.id = a0.k order by a0.id
select a0.s from tc20 a0 join ta50 a1 on a1.id = a0.k order by a1.s
select a0.s from tc20 a0 join ta50 a1 on a1.id = a0.k order by a0.id desc
select a0.id, a1.s from tc20 a0 join ta50 a1 on a1.id = a0.k order by a0.id
select a0.id, a1.s from tc20 a0 join ta50 a1 on a1.id = a0.k order by a1.s
select a0.id, a1.s from tc20 a0 join ta50 a1 on a1.id = a0.k order by a0.id desc
EOF

# The grouped statements: their plan line is the SERVER's (fcwire translates
# the grouping for opt), so they are compared through fcwire below, not
# through `fcopt plan`
cat > "$T/qx.txt" <<'EOF'
select a0.v, count(*) from c200r a0 join c5d a1 on a1.id = a0.id where a0.id < 50 group by a0.v
select a0.v, max(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a0.id < 50 group by a0.v having count(*) > 1
select max(a1.id) from c200r a0 join c5d a1 on a1.id = a0.id where a0.id < 50
select min(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a0.id < 50
select a0.v, count(*) from c200r a0 join c5d a1 on a1.id = a0.id where a1.v = 3 group by a0.v
select a0.v, max(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a1.v = 3 group by a0.v having count(*) > 1
select max(a1.id) from c200r a0 join c5d a1 on a1.id = a0.id where a1.v = 3
select min(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a1.v = 3
select a0.v, count(*) from c200r a0 join c5d a1 on a1.id = a0.id where a0.v between 2 and 5 group by a0.v
select a0.v, max(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a0.v between 2 and 5 group by a0.v having count(*) > 1
select max(a1.id) from c200r a0 join c5d a1 on a1.id = a0.id where a0.v between 2 and 5
select min(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a0.v between 2 and 5
select a0.v, count(*) from c200r a0 join c5d a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9 group by a0.v
select a0.v, max(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9 group by a0.v having count(*) > 1
select max(a1.id) from c200r a0 join c5d a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9
select min(a0.id) from c200r a0 join c5d a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9
select a1.w, count(*) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.id < 50 group by a1.w
select a1.w, max(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.id < 50 group by a1.w having count(*) > 1
select max(a1.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.id < 50
select min(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.id < 50
select a1.w, count(*) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.v = 3 group by a1.w
select a1.w, max(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.v = 3 group by a1.w having count(*) > 1
select max(a1.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.v = 3
select min(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.v = 3
select a1.w, count(*) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.v between 2 and 5 group by a1.w
select a1.w, max(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.v between 2 and 5 group by a1.w having count(*) > 1
select max(a1.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.v between 2 and 5
select min(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a0.v between 2 and 5
select a1.w, count(*) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.id > 7 and a0.w < 9 group by a1.w
select a1.w, max(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.id > 7 and a0.w < 9 group by a1.w having count(*) > 1
select max(a1.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.id > 7 and a0.w < 9
select min(a0.id) from c20q a0 join c2000r a1 on a1.v = a0.v where a1.id > 7 and a0.w < 9
select a2.v, count(*) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.id < 50 group by a2.v
select a2.v, max(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.id < 50 group by a2.v having count(*) > 1
select max(a1.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.id < 50
select min(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.id < 50
select a2.v, count(*) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.v = 3 group by a2.v
select a2.v, max(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.v = 3 group by a2.v having count(*) > 1
select max(a1.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.v = 3
select min(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.v = 3
select a2.v, count(*) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.v between 2 and 5 group by a2.v
select a2.v, max(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.v between 2 and 5 group by a2.v having count(*) > 1
select max(a1.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.v between 2 and 5
select min(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a0.v between 2 and 5
select a2.v, count(*) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.id > 7 and a0.w < 9 group by a2.v
select a2.v, max(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.id > 7 and a0.w < 9 group by a2.v having count(*) > 1
select max(a1.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.id > 7 and a0.w < 9
select min(a0.id) from c5d a0 join c200r a1 on a1.id = a0.id join c20q a2 on a2.id = a1.v where a1.id > 7 and a0.w < 9
select a0.w, count(*) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.id < 50 group by a0.w
select a0.w, max(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.id < 50 group by a0.w having count(*) > 1
select max(a1.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.id < 50
select min(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.id < 50
select a0.w, count(*) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.v = 3 group by a0.w
select a0.w, max(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.v = 3 group by a0.w having count(*) > 1
select max(a1.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.v = 3
select min(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.v = 3
select a0.w, count(*) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.v between 2 and 5 group by a0.w
select a0.w, max(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.v between 2 and 5 group by a0.w having count(*) > 1
select max(a1.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.v between 2 and 5
select min(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a0.v between 2 and 5
select a0.w, count(*) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9 group by a0.w
select a0.w, max(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9 group by a0.w having count(*) > 1
select max(a1.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9
select min(a0.id) from c2000r a0 join c20q a1 on a1.id = a0.id where a1.id > 7 and a0.w < 9
select count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id
select count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id where a0.v < 3
select count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id
select a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id where a0.v < 3
select a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vv200 a0 join vt10 a1 on a1.id = a0.id
select count(*) from vv200 a0 join vt10 a1 on a1.id = a0.id where a0.v < 3
select count(*) from vv200 a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vv200 a0 join vt10 a1 on a1.id = a0.id
select a0.id from vv200 a0 join vt10 a1 on a1.id = a0.id where a0.v < 3
select a0.id from vv200 a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vv200 a0 join vt10 a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vv200 a0 join vt10 a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vv200 a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vv200 a0 join vt10 a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vv200 a0 join vt10 a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vv200 a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vv2000w a0 join vt10 a1 on a1.id = a0.id
select count(*) from vv2000w a0 join vt10 a1 on a1.id = a0.id where a0.v < 3
select count(*) from vv2000w a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vv2000w a0 join vt10 a1 on a1.id = a0.id
select a0.id from vv2000w a0 join vt10 a1 on a1.id = a0.id where a0.v < 3
select a0.id from vv2000w a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vv2000w a0 join vt10 a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vv2000w a0 join vt10 a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vv2000w a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vv2000w a0 join vt10 a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vv2000w a0 join vt10 a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vv2000w a0 join vt10 a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vt200 a0 join vv2000w a1 on a1.id = a0.id
select count(*) from vt200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3
select count(*) from vt200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vt200 a0 join vv2000w a1 on a1.id = a0.id
select a0.id from vt200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3
select a0.id from vt200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vt200 a0 join vv2000w a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vt200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vt200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vt200 a0 join vv2000w a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vt200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vt200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vvj a0 join vt2000 a1 on a1.id = a0.id
select count(*) from vvj a0 join vt2000 a1 on a1.id = a0.id where a0.v < 3
select count(*) from vvj a0 join vt2000 a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vvj a0 join vt2000 a1 on a1.id = a0.id
select a0.id from vvj a0 join vt2000 a1 on a1.id = a0.id where a0.v < 3
select a0.id from vvj a0 join vt2000 a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vvj a0 join vt2000 a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vvj a0 join vt2000 a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vvj a0 join vt2000 a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vvj a0 join vt2000 a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vvj a0 join vt2000 a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vvj a0 join vt2000 a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vt10 a0 join vvj a1 on a1.id = a0.id
select count(*) from vt10 a0 join vvj a1 on a1.id = a0.id where a0.v < 3
select count(*) from vt10 a0 join vvj a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vt10 a0 join vvj a1 on a1.id = a0.id
select a0.id from vt10 a0 join vvj a1 on a1.id = a0.id where a0.v < 3
select a0.id from vt10 a0 join vvj a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vt10 a0 join vvj a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vt10 a0 join vvj a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vt10 a0 join vvj a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vt10 a0 join vvj a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vt10 a0 join vvj a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vt10 a0 join vvj a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vv200 a0 join vv2000w a1 on a1.id = a0.id
select count(*) from vv200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3
select count(*) from vv200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9
select a0.id from vv200 a0 join vv2000w a1 on a1.id = a0.id
select a0.id from vv200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3
select a0.id from vv200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9
select a1.v, count(*) from vv200 a0 join vv2000w a1 on a1.id = a0.id group by a1.v
select a1.v, count(*) from vv200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vv200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vv200 a0 join vv2000w a1 on a1.id = a0.id order by a0.v
select first 3 a0.id from vv200 a0 join vv2000w a1 on a1.id = a0.id where a0.v < 3 order by a0.v
select first 3 a0.id from vv200 a0 join vv2000w a1 on a1.id = a0.id where a1.id between 2 and 9 order by a0.v
select count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id
select count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a0.v < 3
select count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a1.id between 2 and 9
select a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id
select a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a0.v < 3
select a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a1.id between 2 and 9
select a1.v, count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id group by a1.v
select a1.v, count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a0.v < 3 group by a1.v
select a1.v, count(*) from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a1.id between 2 and 9 group by a1.v
select first 3 a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id order by a0.v
select first 3 a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a0.v < 3 order by a0.v
select first 3 a0.id from vt10 a0 join vv200 a1 on a1.id = a0.id join vt2000 a2 on a2.id = a1.id where a1.id between 2 and 9 order by a0.v
select a0.id from t0n a0 join t50x a1 on a1.v = a0.id left join t10u a2 on a2.id = a0.id
select a0.id from t0u a0 left join t5u a1 on a1.id = a0.id left join t200n a2 on a2.v = a0.id
select a0.id from t0v a0 left join t200v a1 on a1.id = a0.id left join t5u a2 on a2.v = a1.id
select a0.id from t0v a0 left join t50u a1 on a1.v = a0.id left join t200u a2 on a2.v = a0.id
select a0.id from t0x a0 left join t3000x a1 on a1.id = a0.id left join t1000n a2 on a2.id = a1.id
select a0.id from t1000n a0 left join t1u a1 on a1.id = a0.id left join t0x a2 on a2.id = a1.id
select a0.id from t1000u a0 left join t1v a1 on a1.id = a0.id left join t20v a2 on a2.id = a0.id
select a0.id from t1000u a0 left join t1x a1 on a1.v = a0.id left join t2000x a2 on a2.id = a1.id
select a0.id from t1000u a0 left join t2000n a1 on a1.id = a0.id left join t1x a2 on a2.id = a1.id
select a0.id from t1000v a0 left join t10x a1 on a1.id = a0.id left join t20u a2 on a2.id = a0.id left join t50u a3 on a3.id = a2.id
select a0.id from t1000v a0 left join t20n a1 on a1.id = a0.id left join t5x a2 on a2.id = a0.id
select a0.id from t1000v a0 left join t50v a1 on a1.id = a0.id left join t50n a2 on a2.v = a0.id
select a0.id from t100u a0 join t2000x a1 on a1.v = a0.id left join t200v a2 on a2.v = a0.id
select a0.id from t100u a0 left join t100u a1 on a1.v = a0.id left join t50x a2 on a2.id = a1.id
select a0.id from t100v a0 left join t1n a1 on a1.id = a0.id left join t50n a2 on a2.id = a0.id
select a0.id from t100v a0 left join t2000n a1 on a1.v = a0.id left join t1v a2 on a2.id = a0.id left join t10v a3 on a3.v = a2.id
select a0.id from t100v a0 left join t50n a1 on a1.id = a0.id left join t20v a2 on a2.id = a1.id
select a0.id from t100x a0 left join t200u a1 on a1.id = a0.id left join t50n a2 on a2.v = a0.id
select a0.id from t10n a0 join t100x a1 on a1.id = a0.id left join t200u a2 on a2.id = a1.id left join t2000u a3 on a3.v = a0.id
select a0.id from t10u a0 left join t100n a1 on a1.id = a0.id left join t5u a2 on a2.id = a0.id
select a0.id from t10x a0 left join t50n a1 on a1.id = a0.id left join t1n a2 on a2.v = a1.id left join t3000v a3 on a3.v = a0.id
select a0.id from t1v a0 join t200x a1 on a1.v = a0.id left join t3000n a2 on a2.id = a1.id left join t20v a3 on a3.id = a0.id
select a0.id from t1v a0 left join t1u a1 on a1.id = a0.id left join t2000n a2 on a2.v = a1.id
select a0.id from t1v a0 left join t2000v a1 on a1.id = a0.id left join t20u a2 on a2.id = a1.id left join t100x a3 on a3.id = a2.id
select a0.id from t1v a0 left join t2000x a1 on a1.id = a0.id left join t20v a2 on a2.id = a1.id left join t2000x a3 on a3.id = a2.id
select a0.id from t1x a0 left join t100u a1 on a1.id = a0.id left join t1x a2 on a2.id = a0.id
select a0.id from t2000u a0 join t10n a1 on a1.id = a0.id left join t100u a2 on a2.id = a0.id
select a0.id from t2000v a0 left join t1000u a1 on a1.id = a0.id left join t5n a2 on a2.id = a1.id
select a0.id from t2000x a0 left join t50u a1 on a1.id = a0.id left join t100u a2 on a2.id = a0.id left join t1n a3 on a3.id = a0.id
select a0.id from t2000x a0 left join t5x a1 on a1.v = a0.id left join t5v a2 on a2.id = a0.id
select a0.id from t200u a0 left join t10n a1 on a1.v = a0.id left join t0n a2 on a2.v = a0.id left join t3000u a3 on a3.id = a1.id
select a0.id from t200u a0 left join t3000x a1 on a1.v = a0.id left join t200v a2 on a2.id = a1.id
select a0.id from t200x a0 join t0v a1 on a1.id = a0.id left join t200x a2 on a2.v = a1.id left join t10n a3 on a3.v = a2.id
select a0.id from t200x a0 join t50n a1 on a1.v = a0.id left join t0u a2 on a2.v = a0.id
select a0.id from t200x a0 left join t1n a1 on a1.id = a0.id left join t100x a2 on a2.id = a0.id
select a0.id from t20n a0 join t200x a1 on a1.v = a0.id left join t2000x a2 on a2.v = a0.id
select a0.id from t20u a0 join t200x a1 on a1.id = a0.id left join t2000v a2 on a2.id = a0.id
select a0.id from t20u a0 left join t100n a1 on a1.id = a0.id left join t0v a2 on a2.id = a0.id left join t1v a3 on a3.v = a1.id
select a0.id from t20u a0 left join t10u a1 on a1.id = a0.id left join t10n a2 on a2.id = a1.id
select a0.id from t20u a0 left join t5u a1 on a1.id = a0.id left join t100u a2 on a2.v = a1.id
select a0.id from t20v a0 left join t1v a1 on a1.v = a0.id left join t3000x a2 on a2.id = a0.id left join t20n a3 on a3.id = a0.id
select a0.id from t20x a0 left join t200v a1 on a1.v = a0.id left join t3000n a2 on a2.id = a0.id
select a0.id from t3000n a0 left join t50u a1 on a1.id = a0.id left join t5v a2 on a2.v = a0.id
select a0.id from t3000u a0 left join t1n a1 on a1.id = a0.id left join t10u a2 on a2.id = a1.id
select a0.id from t3000u a0 left join t3000v a1 on a1.v = a0.id left join t5x a2 on a2.id = a0.id left join t2000v a3 on a3.id = a0.id
select a0.id from t3000v a0 left join t1n a1 on a1.v = a0.id left join t5x a2 on a2.id = a1.id left join t5u a3 on a3.id = a2.id
select a0.id from t3000x a0 left join t1n a1 on a1.v = a0.id left join t2000x a2 on a2.id = a1.id
select a0.id from t3000x a0 left join t5n a1 on a1.v = a0.id left join t1000n a2 on a2.id = a0.id
select a0.id from t50u a0 join t1x a1 on a1.id = a0.id left join t1000v a2 on a2.v = a1.id left join t10x a3 on a3.v = a2.id
select a0.id from t5n a0 left join t5n a1 on a1.v = a0.id left join t5n a2 on a2.id = a1.id left join t2000n a3 on a3.v = a2.id
select a0.id from t5u a0 left join t100v a1 on a1.id = a0.id left join t5x a2 on a2.id = a1.id
select a0.id from t5v a0 join t1n a1 on a1.id = a0.id join t1x a2 on a2.id = a1.id left join t2000x a3 on a3.id = a1.id
select a0.id from t5v a0 left join t1n a1 on a1.id = a0.id left join t1000n a2 on a2.id = a0.id
select a0.id from t5v a0 left join t5n a1 on a1.id = a0.id left join t2000v a2 on a2.id = a1.id
select a0.id from t5x a0 left join t3000u a1 on a1.id = a0.id left join t2000v a2 on a2.id = a1.id
select count(*) from t0u a0 join t0u a1 on a1.id = a0.id left join t200u a2 on a2.id = a0.id
select count(*) from t0u a0 left join t1000u a1 on a1.id = a0.id left join t10n a2 on a2.id = a1.id
select count(*) from t0u a0 left join t10x a1 on a1.v = a0.id left join t1000v a2 on a2.id = a1.id
select count(*) from t0v a0 left join t100x a1 on a1.v = a0.id left join t5u a2 on a2.id = a0.id
select count(*) from t0x a0 left join t1000n a1 on a1.v = a0.id left join t200u a2 on a2.v = a1.id
select count(*) from t1000u a0 join t50x a1 on a1.v = a0.id left join t100u a2 on a2.id = a1.id
select count(*) from t1000u a0 left join t3000u a1 on a1.id = a0.id left join t20n a2 on a2.id = a0.id
select count(*) from t1000v a0 join t0u a1 on a1.id = a0.id left join t10u a2 on a2.v = a1.id
select count(*) from t1000v a0 join t2000u a1 on a1.id = a0.id left join t200n a2 on a2.id = a0.id
select count(*) from t1000v a0 left join t100x a1 on a1.id = a0.id left join t50n a2 on a2.id = a1.id
select count(*) from t1000v a0 left join t20v a1 on a1.id = a0.id left join t50x a2 on a2.id = a1.id
select count(*) from t100n a0 join t20n a1 on a1.v = a0.id left join t10n a2 on a2.id = a0.id
select count(*) from t100u a0 left join t10n a1 on a1.v = a0.id left join t1n a2 on a2.id = a1.id left join t200u a3 on a3.id = a0.id
select count(*) from t100u a0 left join t3000v a1 on a1.id = a0.id left join t20v a2 on a2.v = a1.id left join t2000n a3 on a3.id = a2.id
select count(*) from t100v a0 join t10x a1 on a1.id = a0.id left join t5n a2 on a2.v = a1.id
select count(*) from t100v a0 left join t0x a1 on a1.id = a0.id left join t20n a2 on a2.v = a1.id
select count(*) from t10n a0 left join t0v a1 on a1.id = a0.id left join t50x a2 on a2.id = a0.id
select count(*) from t10u a0 join t200n a1 on a1.v = a0.id left join t5n a2 on a2.v = a0.id
select count(*) from t10x a0 join t2000n a1 on a1.id = a0.id left join t1x a2 on a2.id = a1.id
select count(*) from t1n a0 join t50v a1 on a1.v = a0.id left join t100u a2 on a2.id = a0.id
select count(*) from t1n a0 left join t50u a1 on a1.id = a0.id left join t50x a2 on a2.id = a1.id left join t10x a3 on a3.v = a2.id
select count(*) from t1v a0 left join t5v a1 on a1.id = a0.id left join t3000u a2 on a2.id = a0.id
select count(*) from t1x a0 left join t1000x a1 on a1.id = a0.id left join t1n a2 on a2.v = a1.id
select count(*) from t1x a0 left join t100x a1 on a1.id = a0.id left join t1000v a2 on a2.id = a0.id
select count(*) from t2000n a0 join t0x a1 on a1.v = a0.id join t2000n a2 on a2.v = a1.id left join t1000n a3 on a3.v = a0.id
select count(*) from t2000n a0 join t10x a1 on a1.id = a0.id left join t5x a2 on a2.id = a1.id
select count(*) from t2000n a0 left join t0u a1 on a1.id = a0.id left join t10u a2 on a2.id = a0.id left join t100n a3 on a3.id = a1.id
select count(*) from t2000n a0 left join t100v a1 on a1.v = a0.id left join t2000v a2 on a2.id = a0.id
select count(*) from t2000u a0 join t3000v a1 on a1.id = a0.id left join t50u a2 on a2.id = a1.id
select count(*) from t200n a0 join t200v a1 on a1.v = a0.id join t200x a2 on a2.v = a1.id left join t20x a3 on a3.v = a0.id
select count(*) from t200n a0 left join t1u a1 on a1.id = a0.id left join t100x a2 on a2.id = a1.id left join t1n a3 on a3.id = a2.id
select count(*) from t200v a0 left join t3000v a1 on a1.v = a0.id left join t50u a2 on a2.v = a1.id
select count(*) from t20u a0 join t5v a1 on a1.v = a0.id left join t10v a2 on a2.id = a0.id
select count(*) from t20u a0 left join t200n a1 on a1.id = a0.id left join t200x a2 on a2.id = a1.id left join t200n a3 on a3.id = a0.id
select count(*) from t20u a0 left join t5n a1 on a1.id = a0.id left join t10v a2 on a2.id = a1.id left join t100u a3 on a3.id = a0.id
select count(*) from t3000n a0 join t10v a1 on a1.id = a0.id left join t200n a2 on a2.id = a1.id
select count(*) from t3000u a0 join t100x a1 on a1.id = a0.id left join t20v a2 on a2.v = a0.id
select count(*) from t3000v a0 left join t0x a1 on a1.id = a0.id left join t100v a2 on a2.id = a0.id
select count(*) from t3000v a0 left join t20u a1 on a1.id = a0.id left join t1x a2 on a2.id = a1.id
select count(*) from t3000x a0 left join t20v a1 on a1.id = a0.id left join t0u a2 on a2.id = a1.id left join t0x a3 on a3.v = a1.id
select count(*) from t50n a0 join t1v a1 on a1.id = a0.id left join t3000n a2 on a2.id = a1.id
select count(*) from t50n a0 left join t0n a1 on a1.v = a0.id left join t1v a2 on a2.id = a0.id
select count(*) from t50n a0 left join t1u a1 on a1.v = a0.id left join t100v a2 on a2.id = a1.id
select count(*) from t50u a0 left join t1v a1 on a1.id = a0.id left join t20u a2 on a2.id = a0.id
select count(*) from t50u a0 left join t2000v a1 on a1.id = a0.id left join t200v a2 on a2.id = a1.id
select count(*) from t50v a0 join t2000n a1 on a1.id = a0.id left join t20u a2 on a2.id = a0.id
select count(*) from t50x a0 join t50n a1 on a1.v = a0.id left join t0v a2 on a2.id = a1.id
select count(*) from t5n a0 join t0n a1 on a1.id = a0.id left join t200n a2 on a2.id = a0.id left join t10n a3 on a3.id = a1.id
select count(*) from t5n a0 join t0n a1 on a1.id = a0.id left join t50v a2 on a2.id = a1.id
select count(*) from t5u a0 left join t3000n a1 on a1.id = a0.id left join t100v a2 on a2.id = a1.id
select count(*) from t5v a0 left join t3000x a1 on a1.v = a0.id left join t1v a2 on a2.id = a0.id
select count(*) from t5v a0 left join t5u a1 on a1.id = a0.id left join t1000x a2 on a2.id = a1.id
select count(*) from t5x a0 left join t10u a1 on a1.id = a0.id left join t3000x a2 on a2.v = a1.id
select count(*) from t5x a0 left join t2000u a1 on a1.id = a0.id left join t0u a2 on a2.id = a1.id
select a0.id from t0n a0 left join t100u a1 on a1.v = a0.id left join t1000n a2 on a2.id = a1.id where a0.id < 50
select a0.id from t0u a0 join t10x a1 on a1.v = a0.id left join t10n a2 on a2.id = a0.id where a0.id < 50
select a0.id from t0u a0 left join t0x a1 on a1.id = a0.id left join t1u a2 on a2.id = a1.id where a0.v = 3
select a0.id from t0v a0 join t5x a1 on a1.id = a0.id left join t2000n a2 on a2.id = a0.id where a0.id < 50
select a0.id from t0x a0 left join t200v a1 on a1.id = a0.id left join t200v a2 on a2.id = a0.id where a0.v = 3
select a0.id from t1000x a0 left join t0u a1 on a1.id = a0.id left join t5v a2 on a2.id = a1.id where a0.id < 50
select a0.id from t1000x a0 left join t20x a1 on a1.id = a0.id left join t5u a2 on a2.v = a1.id left join t1000x a3 on a3.v = a0.id where a0.v = 3
select a0.id from t100n a0 join t20u a1 on a1.v = a0.id left join t100v a2 on a2.id = a0.id where a0.id < 50
select a0.id from t100n a0 left join t50n a1 on a1.v = a0.id left join t100u a2 on a2.id = a1.id left join t2000n a3 on a3.id = a2.id where a0.id < 50
select a0.id from t100v a0 left join t200v a1 on a1.v = a0.id left join t200x a2 on a2.v = a1.id left join t0u a3 on a3.id = a2.id where a0.v = 3
select a0.id from t100x a0 left join t10v a1 on a1.v = a0.id left join t3000u a2 on a2.v = a1.id where a0.v = 3
select a0.id from t10n a0 left join t200n a1 on a1.v = a0.id left join t0u a2 on a2.v = a0.id where a0.id < 50
select a0.id from t10u a0 left join t1000x a1 on a1.v = a0.id left join t100n a2 on a2.id = a1.id left join t200v a3 on a3.id = a2.id where a0.v = 3
select a0.id from t10x a0 left join t2000u a1 on a1.id = a0.id left join t5u a2 on a2.id = a0.id where a0.id < 50
select a0.id from t1n a0 left join t200u a1 on a1.id = a0.id left join t10v a2 on a2.v = a0.id where a0.v = 3
select a0.id from t1u a0 left join t50x a1 on a1.v = a0.id left join t20x a2 on a2.v = a1.id where a0.v = 3
select a0.id from t1v a0 join t1n a1 on a1.id = a0.id left join t1x a2 on a2.v = a1.id where a0.v = 3
select a0.id from t2000u a0 join t1000u a1 on a1.id = a0.id left join t1x a2 on a2.id = a1.id where a0.id < 50
select a0.id from t2000u a0 join t5x a1 on a1.id = a0.id left join t0v a2 on a2.id = a1.id where a0.v = 3
select a0.id from t2000v a0 join t5n a1 on a1.v = a0.id left join t1000x a2 on a2.id = a0.id where a0.id < 50
select a0.id from t2000x a0 join t100n a1 on a1.v = a0.id left join t50u a2 on a2.id = a0.id where a0.id < 50
select a0.id from t200n a0 join t200x a1 on a1.id = a0.id left join t50x a2 on a2.v = a0.id where a0.id < 50
select a0.id from t200n a0 left join t10u a1 on a1.id = a0.id left join t20u a2 on a2.v = a1.id left join t20x a3 on a3.id = a2.id where a0.id < 50
select a0.id from t200v a0 left join t3000v a1 on a1.id = a0.id left join t10v a2 on a2.id = a0.id left join t200v a3 on a3.id = a0.id where a0.v = 3
select a0.id from t200x a0 join t0x a1 on a1.id = a0.id left join t100v a2 on a2.id = a1.id where a0.v = 3
select a0.id from t200x a0 left join t100u a1 on a1.id = a0.id left join t100n a2 on a2.id = a0.id where a0.id < 50
select a0.id from t20n a0 left join t1000x a1 on a1.id = a0.id left join t10u a2 on a2.id = a1.id where a0.v = 3
select a0.id from t20u a0 left join t1000x a1 on a1.id = a0.id left join t0x a2 on a2.id = a0.id left join t20u a3 on a3.id = a0.id where a0.id < 50
select a0.id from t20u a0 left join t50n a1 on a1.id = a0.id left join t20n a2 on a2.id = a0.id where a0.id < 50
select a0.id from t20v a0 join t100v a1 on a1.id = a0.id left join t2000v a2 on a2.v = a0.id where a0.id < 50
select a0.id from t20v a0 left join t200u a1 on a1.id = a0.id left join t200u a2 on a2.id = a1.id where a0.v = 3
select a0.id from t20x a0 join t10n a1 on a1.id = a0.id left join t10x a2 on a2.v = a1.id where a0.id < 50
select a0.id from t20x a0 left join t2000x a1 on a1.id = a0.id left join t1x a2 on a2.id = a1.id where a0.v = 3
select a0.id from t3000n a0 join t3000u a1 on a1.id = a0.id left join t0v a2 on a2.v = a0.id where a0.id < 50
select a0.id from t3000u a0 left join t1000v a1 on a1.id = a0.id left join t200v a2 on a2.id = a0.id where a0.id < 50
select a0.id from t3000v a0 left join t0v a1 on a1.id = a0.id left join t5v a2 on a2.v = a1.id left join t5x a3 on a3.v = a2.id where a0.id < 50
select a0.id from t3000v a0 left join t100u a1 on a1.v = a0.id left join t2000v a2 on a2.id = a1.id left join t2000v a3 on a3.id = a1.id where a0.v = 3
select a0.id from t3000v a0 left join t20u a1 on a1.v = a0.id left join t1000n a2 on a2.id = a1.id left join t50x a3 on a3.id = a0.id where a0.v = 3
select a0.id from t3000x a0 left join t1u a1 on a1.id = a0.id left join t10u a2 on a2.id = a1.id where a0.id < 50
select a0.id from t50n a0 left join t0x a1 on a1.id = a0.id left join t200x a2 on a2.id = a1.id left join t2000n a3 on a3.id = a0.id where a0.id < 50
select a0.id from t50n a0 left join t1000x a1 on a1.id = a0.id left join t1000v a2 on a2.v = a0.id where a0.v = 3
select a0.id from t50n a0 left join t2000u a1 on a1.id = a0.id left join t3000x a2 on a2.id = a0.id where a0.id < 50
select a0.id from t50x a0 left join t3000x a1 on a1.id = a0.id left join t2000n a2 on a2.id = a1.id where a0.v = 3
select a0.id from t5n a0 join t1000v a1 on a1.v = a0.id left join t0v a2 on a2.id = a1.id where a0.id < 50
select a0.id from t5u a0 join t5n a1 on a1.id = a0.id left join t1n a2 on a2.v = a0.id left join t100v a3 on a3.id = a2.id where a0.id < 50
select a0.id from t5u a0 left join t2000n a1 on a1.id = a0.id left join t200v a2 on a2.id = a0.id left join t2000v a3 on a3.id = a2.id where a0.v = 3
select a0.id from t5x a0 join t50n a1 on a1.id = a0.id left join t1x a2 on a2.v = a0.id left join t1u a3 on a3.v = a2.id where a0.v = 3
select count(*) from t0n a0 join t2000v a1 on a1.id = a0.id left join t5x a2 on a2.v = a1.id where a0.id < 50
select count(*) from t0n a0 left join t1x a1 on a1.id = a0.id left join t200n a2 on a2.v = a0.id where a0.v = 3
select count(*) from t0u a0 join t2000n a1 on a1.id = a0.id left join t5u a2 on a2.v = a0.id where a0.v = 3
select count(*) from t0u a0 left join t2000v a1 on a1.id = a0.id left join t1v a2 on a2.v = a0.id left join t10v a3 on a3.id = a1.id where a0.v = 3
select count(*) from t0u a0 left join t2000v a1 on a1.v = a0.id left join t0x a2 on a2.id = a1.id where a0.v = 3
select count(*) from t0x a0 left join t20n a1 on a1.v = a0.id left join t10u a2 on a2.id = a0.id where a0.id < 50
select count(*) from t1000u a0 left join t2000n a1 on a1.id = a0.id left join t3000u a2 on a2.id = a0.id where a0.id < 50
select count(*) from t1000x a0 join t10v a1 on a1.v = a0.id left join t2000v a2 on a2.id = a1.id where a0.v = 3
select count(*) from t100n a0 left join t0n a1 on a1.v = a0.id left join t5x a2 on a2.id = a0.id where a0.v = 3
select count(*) from t100n a0 left join t1000x a1 on a1.v = a0.id left join t1000n a2 on a2.id = a1.id left join t20n a3 on a3.id = a0.id where a0.id < 50
select count(*) from t100n a0 left join t200v a1 on a1.id = a0.id left join t50x a2 on a2.v = a0.id where a0.id < 50
select count(*) from t100u a0 join t5v a1 on a1.id = a0.id left join t200v a2 on a2.v = a1.id left join t10n a3 on a3.v = a2.id where a0.v = 3
select count(*) from t10n a0 left join t0x a1 on a1.id = a0.id left join t0v a2 on a2.id = a0.id left join t1000x a3 on a3.id = a2.id where a0.v = 3
select count(*) from t10n a0 left join t10n a1 on a1.v = a0.id left join t1u a2 on a2.id = a1.id left join t20u a3 on a3.id = a2.id where a0.id < 50
select count(*) from t10x a0 join t100x a1 on a1.id = a0.id left join t3000x a2 on a2.v = a0.id where a0.id < 50
select count(*) from t1n a0 left join t1000u a1 on a1.id = a0.id left join t0n a2 on a2.id = a1.id where a0.v = 3
select count(*) from t1n a0 left join t5x a1 on a1.id = a0.id left join t50u a2 on a2.id = a0.id where a0.id < 50
select count(*) from t1u a0 left join t20n a1 on a1.id = a0.id left join t10u a2 on a2.v = a0.id where a0.v = 3
select count(*) from t1x a0 join t100n a1 on a1.id = a0.id left join t10u a2 on a2.id = a0.id left join t200n a3 on a3.id = a1.id where a0.v = 3
select count(*) from t1x a0 left join t10v a1 on a1.id = a0.id left join t0v a2 on a2.v = a1.id where a0.v = 3
select count(*) from t2000n a0 join t50v a1 on a1.id = a0.id left join t3000x a2 on a2.id = a1.id where a0.id < 50
select count(*) from t2000n a0 left join t1000x a1 on a1.v = a0.id left join t20v a2 on a2.id = a1.id left join t5n a3 on a3.id = a2.id where a0.id < 50
select count(*) from t2000v a0 join t20v a1 on a1.id = a0.id left join t10u a2 on a2.id = a0.id where a0.id < 50
select count(*) from t200n a0 left join t2000x a1 on a1.v = a0.id left join t0u a2 on a2.id = a1.id where a0.id < 50
select count(*) from t200u a0 left join t5v a1 on a1.id = a0.id left join t1000x a2 on a2.id = a0.id where a0.id < 50
select count(*) from t200v a0 join t100u a1 on a1.id = a0.id left join t1000n a2 on a2.id = a1.id where a0.v = 3
select count(*) from t200v a0 join t100x a1 on a1.id = a0.id join t3000n a2 on a2.v = a1.id left join t10x a3 on a3.v = a1.id where a0.v = 3
select count(*) from t200v a0 left join t2000x a1 on a1.id = a0.id left join t1x a2 on a2.v = a1.id where a0.id < 50
select count(*) from t200v a0 left join t200u a1 on a1.id = a0.id left join t50v a2 on a2.id = a0.id left join t50x a3 on a3.id = a2.id where a0.id < 50
select count(*) from t200v a0 left join t5x a1 on a1.v = a0.id left join t3000x a2 on a2.id = a1.id where a0.v = 3
select count(*) from t200x a0 left join t1000v a1 on a1.id = a0.id left join t0u a2 on a2.id = a1.id where a0.id < 50
select count(*) from t200x a0 left join t2000x a1 on a1.id = a0.id left join t20v a2 on a2.id = a1.id where a0.id < 50
select count(*) from t200x a0 left join t50v a1 on a1.v = a0.id left join t0u a2 on a2.id = a1.id where a0.v = 3
select count(*) from t20n a0 left join t1000n a1 on a1.id = a0.id left join t200n a2 on a2.id = a0.id where a0.v = 3
select count(*) from t20n a0 left join t10u a1 on a1.v = a0.id left join t10v a2 on a2.v = a1.id where a0.v = 3
select count(*) from t20n a0 left join t2000x a1 on a1.id = a0.id left join t5u a2 on a2.id = a0.id where a0.v = 3
select count(*) from t20v a0 join t1000v a1 on a1.v = a0.id left join t1000n a2 on a2.id = a1.id where a0.id < 50
select count(*) from t20v a0 left join t1x a1 on a1.id = a0.id left join t50x a2 on a2.id = a0.id where a0.v = 3
select count(*) from t3000u a0 left join t1000x a1 on a1.id = a0.id left join t0u a2 on a2.v = a1.id where a0.v = 3
select count(*) from t3000v a0 join t5n a1 on a1.v = a0.id left join t0u a2 on a2.v = a1.id left join t5u a3 on a3.v = a2.id where a0.id < 50
select count(*) from t3000x a0 join t50u a1 on a1.id = a0.id left join t3000x a2 on a2.v = a1.id where a0.v = 3
select count(*) from t50x a0 join t200v a1 on a1.id = a0.id left join t100u a2 on a2.v = a1.id where a0.id < 50
select count(*) from t50x a0 left join t0n a1 on a1.id = a0.id left join t10x a2 on a2.id = a0.id left join t0x a3 on a3.v = a1.id where a0.id < 50
select count(*) from t50x a0 left join t3000n a1 on a1.v = a0.id left join t200v a2 on a2.id = a1.id where a0.id < 50
select count(*) from t5n a0 left join t3000x a1 on a1.id = a0.id left join t50x a2 on a2.v = a0.id left join t5n a3 on a3.v = a1.id where a0.v = 3
select count(*) from t5v a0 join t200u a1 on a1.id = a0.id join t20x a2 on a2.id = a0.id left join t3000n a3 on a3.id = a1.id where a0.v = 3
select count(*) from t5v a0 join t50u a1 on a1.id = a0.id left join t1x a2 on a2.id = a0.id where a0.id < 50
select count(*) from t5v a0 left join t50n a1 on a1.id = a0.id left join t10v a2 on a2.id = a1.id left join t0n a3 on a3.id = a1.id where a0.id < 50
select count(*) from t5x a0 left join t100u a1 on a1.id = a0.id left join t20u a2 on a2.v = a1.id where a0.id < 50
select count(*) from t5x a0 left join t100x a1 on a1.v = a0.id left join t100u a2 on a2.id = a1.id left join t5n a3 on a3.id = a0.id where a0.id < 50
select a0.id from t100n a0 left join t5u a1 on a1.v = a0.id join t20u a2 on a2.id = a1.id left join t100n a3 on a3.v = a0.id
select a0.id from t100x a0 left join t3000v a1 on a1.id = a0.id join t3000v a2 on a2.v = a1.id left join t1000n a3 on a3.id = a2.id
select a0.id from t1v a0 left join t5n a1 on a1.id = a0.id join t200v a2 on a2.id = a1.id left join t2000n a3 on a3.id = a0.id where a0.v = 3
select a0.id from t2000u a0 left join t1v a1 on a1.id = a0.id join t10n a2 on a2.id = a1.id left join t20n a3 on a3.v = a2.id
select a0.id from t5x a0 left join t3000x a1 on a1.v = a0.id join t1u a2 on a2.id = a1.id left join t2000v a3 on a3.id = a1.id
select count(*) from t0v a0 left join t5v a1 on a1.id = a0.id join t50x a2 on a2.id = a1.id left join t1000v a3 on a3.id = a0.id
select count(*) from t100v a0 left join t3000v a1 on a1.id = a0.id join t1x a2 on a2.id = a1.id left join t2000v a3 on a3.v = a1.id
select count(*) from t1v a0 left join t3000v a1 on a1.v = a0.id join t200v a2 on a2.v = a1.id left join t0n a3 on a3.id = a1.id where a0.id < 50
select count(*) from t200x a0 left join t50u a1 on a1.id = a0.id join t5v a2 on a2.id = a1.id left join t20v a3 on a3.v = a1.id where a0.v = 3
select count(*) from t20u a0 left join t50u a1 on a1.id = a0.id join t3000u a2 on a2.id = a1.id left join t1000v a3 on a3.id = a0.id
select a0.id from t0v a0 left join t20u a1 on a1.id = a0.id join t5n a2 on a2.id = a0.id where a0.id < 50
select a0.id from t1000n a0 left join t1x a1 on a1.v = a0.id left join t10x a2 on a2.id = a0.id join t200n a3 on a3.id = a0.id
select a0.id from t1000u a0 left join t1x a1 on a1.v = a0.id join t3000u a2 on a2.id = a0.id
select a0.id from t1000v a0 left join t0x a1 on a1.id = a0.id join t20u a2 on a2.v = a0.id left join t3000v a3 on a3.v = a1.id
select a0.id from t100n a0 left join t1000x a1 on a1.id = a0.id join t1000v a2 on a2.v = a1.id
select a0.id from t100n a0 left join t2000u a1 on a1.id = a0.id left join t1x a2 on a2.v = a0.id join t3000x a3 on a3.id = a1.id
select a0.id from t100v a0 left join t5n a1 on a1.v = a0.id left join t2000u a2 on a2.id = a1.id join t100u a3 on a3.id = a0.id where a0.v = 3
select a0.id from t10n a0 left join t5x a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id
select a0.id from t1n a0 left join t200v a1 on a1.id = a0.id join t1000n a2 on a2.id = a1.id
select a0.id from t2000n a0 left join t5u a1 on a1.id = a0.id join t50v a2 on a2.v = a1.id where a0.v = 3
select a0.id from t200n a0 left join t5n a1 on a1.id = a0.id join t10v a2 on a2.v = a1.id
select a0.id from t200u a0 left join t50v a1 on a1.v = a0.id join t0v a2 on a2.v = a1.id
select a0.id from t200u a0 left join t5v a1 on a1.v = a0.id join t20u a2 on a2.id = a1.id where a0.id < 50
select a0.id from t200u a0 left join t5x a1 on a1.id = a0.id join t10v a2 on a2.id = a1.id
select a0.id from t200x a0 left join t3000x a1 on a1.v = a0.id join t1000u a2 on a2.id = a0.id
select a0.id from t200x a0 left join t50v a1 on a1.v = a0.id join t10x a2 on a2.v = a1.id
select a0.id from t20u a0 left join t200u a1 on a1.id = a0.id left join t100n a2 on a2.v = a1.id join t2000n a3 on a3.v = a2.id
select a0.id from t20x a0 left join t0v a1 on a1.id = a0.id join t0u a2 on a2.id = a0.id
select a0.id from t3000n a0 left join t1x a1 on a1.id = a0.id join t100n a2 on a2.id = a0.id left join t1u a3 on a3.id = a0.id
select a0.id from t3000u a0 left join t20x a1 on a1.id = a0.id left join t20x a2 on a2.id = a0.id join t1000u a3 on a3.id = a2.id
select a0.id from t3000x a0 left join t10u a1 on a1.id = a0.id join t100u a2 on a2.id = a0.id left join t3000x a3 on a3.v = a1.id where a0.v = 3
select a0.id from t50x a0 left join t3000v a1 on a1.id = a0.id join t20n a2 on a2.id = a0.id left join t20x a3 on a3.id = a2.id
select a0.id from t5u a0 left join t100u a1 on a1.id = a0.id left join t0v a2 on a2.id = a0.id join t1000n a3 on a3.id = a0.id where a0.id < 50
select a0.id from t5u a0 left join t20n a1 on a1.v = a0.id join t100n a2 on a2.id = a1.id
select a0.id from t5v a0 left join t5n a1 on a1.id = a0.id left join t10x a2 on a2.v = a0.id join t100n a3 on a3.id = a2.id
select count(*) from t0x a0 left join t50x a1 on a1.id = a0.id left join t20v a2 on a2.id = a0.id join t1000x a3 on a3.v = a1.id
select count(*) from t1000n a0 left join t20x a1 on a1.id = a0.id left join t100u a2 on a2.v = a1.id join t1000u a3 on a3.id = a1.id where a0.id < 50
select count(*) from t100x a0 left join t100n a1 on a1.id = a0.id join t50n a2 on a2.id = a1.id
select count(*) from t10n a0 left join t1000v a1 on a1.id = a0.id join t5x a2 on a2.id = a1.id
select count(*) from t10x a0 left join t10v a1 on a1.v = a0.id left join t50u a2 on a2.id = a0.id join t100n a3 on a3.id = a1.id where a0.v = 3
select count(*) from t1u a0 left join t1v a1 on a1.id = a0.id left join t1v a2 on a2.id = a1.id join t3000n a3 on a3.id = a1.id where a0.v = 3
select count(*) from t2000u a0 left join t3000u a1 on a1.v = a0.id join t1000u a2 on a2.id = a0.id left join t10n a3 on a3.v = a2.id
select count(*) from t2000v a0 left join t20v a1 on a1.v = a0.id join t1000n a2 on a2.id = a1.id where a0.v = 3
select count(*) from t2000v a0 left join t20x a1 on a1.v = a0.id join t20n a2 on a2.id = a0.id
select count(*) from t200n a0 left join t200v a1 on a1.id = a0.id join t10u a2 on a2.id = a0.id where a0.id < 50
select count(*) from t200x a0 left join t1n a1 on a1.id = a0.id left join t200n a2 on a2.v = a1.id join t0v a3 on a3.v = a2.id where a0.id < 50
select count(*) from t3000u a0 left join t50x a1 on a1.id = a0.id join t50v a2 on a2.id = a0.id left join t50v a3 on a3.id = a0.id
select count(*) from t50n a0 left join t2000x a1 on a1.v = a0.id left join t5n a2 on a2.v = a0.id join t0x a3 on a3.v = a1.id
select count(*) from t50u a0 left join t2000x a1 on a1.id = a0.id join t10u a2 on a2.id = a1.id where a0.v = 3
select count(*) from t5u a0 left join t20v a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id
select a0.id from t0v a0 left join t2000v a1 on a1.id = a0.id join t20u a2 on a2.v = a1.id where a0.id < 50
select a0.id from t0v a0 left join t3000n a1 on a1.id = a0.id join t200x a2 on a2.id = a0.id where a0.id < 50
select a0.id from t0x a0 left join t1000u a1 on a1.v = a0.id left join t10n a2 on a2.id = a1.id join t20u a3 on a3.v = a0.id where a0.v = 3
select a0.id from t100u a0 left join t10x a1 on a1.v = a0.id join t2000v a2 on a2.id = a1.id join t1x a3 on a3.v = a2.id
select a0.id from t100x a0 left join t1000v a1 on a1.id = a0.id join t1x a2 on a2.id = a0.id left join t20n a3 on a3.v = a0.id where a0.v = 3
select a0.id from t10v a0 left join t0n a1 on a1.id = a0.id join t1v a2 on a2.id = a0.id join t1000u a3 on a3.id = a0.id
select a0.id from t200v a0 left join t10u a1 on a1.id = a0.id join t1000x a2 on a2.id = a0.id where a0.id < 50
select a0.id from t200x a0 left join t0x a1 on a1.id = a0.id left join t200n a2 on a2.id = a1.id join t3000u a3 on a3.v = a1.id where a0.id < 50
select a0.id from t200x a0 left join t20x a1 on a1.id = a0.id left join t2000v a2 on a2.v = a1.id join t1000x a3 on a3.v = a2.id where a0.id < 50
select a0.id from t20n a0 left join t50n a1 on a1.v = a0.id join t200u a2 on a2.v = a0.id where a0.v = 3
select a0.id from t20x a0 left join t0x a1 on a1.v = a0.id left join t3000x a2 on a2.id = a0.id join t200u a3 on a3.v = a2.id where a0.id < 50
select a0.id from t3000n a0 left join t20n a1 on a1.v = a0.id join t3000x a2 on a2.id = a0.id where a0.v = 3
select count(*) from t0n a0 left join t10v a1 on a1.id = a0.id left join t20n a2 on a2.id = a0.id join t200u a3 on a3.v = a1.id where a0.v = 3
select count(*) from t0x a0 left join t20n a1 on a1.v = a0.id join t0x a2 on a2.id = a1.id where a0.id < 50
select count(*) from t0x a0 left join t3000n a1 on a1.id = a0.id join t100v a2 on a2.id = a0.id left join t20x a3 on a3.id = a1.id where a0.id < 50
select count(*) from t1000v a0 left join t5u a1 on a1.v = a0.id join t0n a2 on a2.id = a1.id join t1000n a3 on a3.id = a1.id
select count(*) from t100u a0 left join t1000x a1 on a1.v = a0.id left join t5u a2 on a2.id = a0.id join t1x a3 on a3.v = a2.id where a0.v = 3
select count(*) from t10n a0 left join t10v a1 on a1.id = a0.id join t0x a2 on a2.id = a1.id where a0.v = 3
select count(*) from t10v a0 left join t1x a1 on a1.v = a0.id join t0u a2 on a2.v = a0.id where a0.id < 50
select count(*) from t1x a0 left join t2000x a1 on a1.v = a0.id join t1000v a2 on a2.id = a0.id join t50v a3 on a3.id = a0.id where a0.v = 3
select count(*) from t200x a0 left join t100n a1 on a1.id = a0.id left join t1n a2 on a2.v = a0.id join t100x a3 on a3.v = a0.id where a0.id < 50
select count(*) from t200x a0 left join t5v a1 on a1.id = a0.id left join t1000n a2 on a2.v = a1.id join t10x a3 on a3.v = a2.id where a0.v = 3
select count(*) from t20x a0 left join t50n a1 on a1.id = a0.id join t20n a2 on a2.id = a1.id join t10n a3 on a3.id = a2.id where a0.v = 3
select count(*) from t3000x a0 left join t100v a1 on a1.id = a0.id join t2000v a2 on a2.id = a1.id where a0.id < 50
select count(*) from t50v a0 left join t10x a1 on a1.v = a0.id join t1n a2 on a2.id = a1.id join t1000v a3 on a3.v = a0.id where a0.id < 50
select count(*) from t50x a0 left join t10x a1 on a1.id = a0.id join t200v a2 on a2.id = a0.id left join t10n a3 on a3.id = a1.id where a0.id < 50
select a0.id from t1000n a0 left join t200u a1 on a1.v = a0.id left join t1000x a2 on a2.id = a0.id join t1x a3 on a3.v = a2.id where a0.id < 50
select a0.id from t10n a0 left join t100u a1 on a1.id = a0.id join t50v a2 on a2.id = a0.id where a0.id < 50
select a0.id from t10u a0 left join t200x a1 on a1.v = a0.id join t0x a2 on a2.v = a1.id where a0.id < 50
select a0.id from t10v a0 left join t100v a1 on a1.id = a0.id join t100v a2 on a2.id = a1.id where a0.v = 3
select a0.id from t200u a0 left join t200x a1 on a1.v = a0.id left join t1000n a2 on a2.v = a1.id join t200u a3 on a3.v = a2.id where a0.id < 50
select a0.id from t5u a0 left join t3000x a1 on a1.id = a0.id join t50v a2 on a2.id = a1.id where a0.id < 50
select count(*) from t10n a0 left join t100n a1 on a1.id = a0.id join t3000x a2 on a2.v = a1.id where a0.id < 50
select count(*) from t10v a0 left join t2000n a1 on a1.v = a0.id join t200v a2 on a2.id = a0.id left join t10x a3 on a3.id = a1.id where a0.v = 3
select count(*) from t2000n a0 left join t200u a1 on a1.id = a0.id join t0x a2 on a2.id = a1.id where a0.id < 50
select a0.id from t10x a0 join t0x a1 on a1.id = a0.id left join t50u a2 on a2.id = a0.id join t1u a3 on a3.id = a0.id where a0.id < 50
select a0.id from t200v a0 join t0v a1 on a1.v = a0.id left join t0x a2 on a2.id = a0.id join t1000x a3 on a3.v = a0.id where a0.v = 3
select a0.id from t200x a0 join t1000x a1 on a1.id = a0.id left join t100x a2 on a2.v = a0.id join t20u a3 on a3.v = a2.id where a0.id < 50
select a0.id from t3000u a0 join t200x a1 on a1.id = a0.id left join t0v a2 on a2.id = a0.id join t1v a3 on a3.v = a2.id
select a0.id from t3000x a0 join t1000n a1 on a1.id = a0.id left join t100x a2 on a2.id = a1.id join t10v a3 on a3.id = a2.id
select count(*) from t100n a0 join t20v a1 on a1.v = a0.id left join t2000x a2 on a2.v = a1.id join t5x a3 on a3.id = a1.id where a0.v = 3
select count(*) from t50n a0 join t3000u a1 on a1.id = a0.id left join t50n a2 on a2.v = a1.id join t20x a3 on a3.id = a1.id
select count(*) from t50n a0 join t50n a1 on a1.v = a0.id left join t5x a2 on a2.id = a1.id join t2000n a3 on a3.id = a2.id where a0.v = 3
select count(*) from t5u a0 join t3000n a1 on a1.id = a0.id left join t2000u a2 on a2.id = a1.id join t200v a3 on a3.id = a2.id
select a0.id, a1.id from t0v a0 full join t200v a1 on a1.id = a0.id where a0.id = 7 and a1.id < 50
select a0.id, a1.id from t1000u a0 full join t3000x a1 on a1.id = a0.v where a0.id = 7 and a1.id < 50
select a0.id, a1.id from t10n a0 full join t100v a1 on a1.id = a0.id where a0.v between 2 and 9 and a1.id < 50
select a0.id from t0v a0 full join t3000n a1 on a1.id = a0.v left join t5n a2 on a2.id = a1.v where a0.v between 2 and 9
select a0.id from t0v a0 left join t20x a1 on a1.v = a0.id full join t3000v a2 on a2.v = a1.id where a0.id < 50
select a0.id from t0x a0 full join t1000u a1 on a1.v = a0.id full join t50v a2 on a2.id = a1.id where a1.v = 3
select a0.id from t0x a0 full join t3000u a1 on a1.v = a0.id join t0n a2 on a2.id = a0.v where a1.v = 3
select a0.id from t0x a0 join t10n a1 on a1.v = a0.id full join t1n a2 on a2.id = a0.id where a0.id < 50
select a0.id from t200u a0 full join t3000n a1 on a1.id = a0.id left join t0v a2 on a2.id = a1.v
select a0.id from t2000x a0 left join t10n a1 on a1.id = a0.v full join t10x a2 on a2.id = a0.id where a1.id < 50
select a0.id from t20v a0 left join t10u a1 on a1.id = a0.id full join t10v a2 on a2.id = a0.v
select a0.id from t20u a0 full join t2000x a1 on a1.v = a0.id left join t2000v a2 on a2.id = a1.v where a2.id is null
select a0.id from t20u a0 full join t10x a1 on a1.v = a0.id join t5x a2 on a2.id = a0.id
select a0.id from t200x a0 join t100u a1 on a1.id = a0.id full join t0u a2 on a2.id = a1.v where a1.v = 3
select a0.id from t3000n a0 full join t10n a1 on a1.id = a0.id full join t2000u a2 on a2.id = a0.id
select a0.id from t200x a0 full join t1000v a1 on a1.v = a0.id join t100u a2 on a2.id = a0.id where a2.v = 3
select a0.id from t0v a0 full join t2000x a1 on a1.id = a0.id full join t1v a2 on a2.v = a0.id where a0.id is null
select a0.id from t5v a0 join t200n a1 on a1.id = a0.v full join t10x a2 on a2.v = a0.id
EOF

# the engine's plans, one PREPARE each, in one session
{ echo "SET PLANONLY ON;"; sed 's/$/;/' "$T/q.txt"; } | "$ISQL" -q -user "$U" -pas "$P" "$DB" 2>&1 \
    | grep '^PLAN ' > "$T/engine.txt"
n=$(wc -l < "$T/q.txt"); m=$(wc -l < "$T/engine.txt")
[ "$n" = "$m" ] || { echo "FAIL the engine answered $m plans for $n statements"; exit 1; }

ok=0; bad=0; i=0
while IFS= read -r q; do
    i=$((i + 1))
    want=$(sed -n "${i}p" "$T/engine.txt")
    got=$("$FCOPT" plan "$DB" "$q" 2>&1 | head -1)
    if [ "$got" = "$want" ]; then
        ok=$((ok + 1))
    else
        bad=$((bad + 1))
        echo "DIFF $q"
        echo "     engine: $want"
        echo "     fcopt:  $got"
    fi
done < "$T/q.txt"
echo "OK   $ok of $n join orders as the engine plans them"

# THE EXPLAINED PLANS: fcwire serves a copy of the database, and each
# statement's explained tree (isql's SET EXPLAIN, each statement echoed
# ahead of its own) must be the engine's wherever fcwire prints one; the
# ones it prints may not fall below XFLOOR.
XFLOOR=2177
FCWIRE="${FCWIRE:-$(dirname "$0")/../target/release/fcwire}"
XPORT="${FC_XPORT:-4641}"
cp "$DB" "$T/x.fdb"
"$FCWIRE" serve "127.0.0.1:$XPORT" "$U" "$P" >"$T/serve.log" 2>&1 & srv=$!
trap 'kill $srv 2>/dev/null; rm -rf "$T"' EXIT
for _ in $(seq 100); do (exec 3<>"/dev/tcp/127.0.0.1/$XPORT") 2>/dev/null && break; sleep 0.05; done
kill -0 $srv 2>/dev/null || { echo "FAIL fcwire is not running - port $XPORT already in use?"; exit 1; }
cat "$T/q.txt" "$T/qx.txt" > "$T/qall.txt"
nx=$(wc -l < "$T/qx.txt"); nall=$((n + nx))
# the grouped statements' plan lines, the engine's against fcwire's
plans() { # <database> <out>
    { echo "SET PLANONLY ON;"; sed 's/$/;/' "$T/qx.txt"; } | "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 | grep '^PLAN ' > "$2"
}
plans "$DB" "$T/pe.txt"; plans "127.0.0.1/$XPORT:$T/x.fdb" "$T/pf.txt"
pok=0; pbad=0; i=0
while IFS= read -r q; do
    i=$((i + 1))
    want=$(sed -n "${i}p" "$T/pe.txt"); got=$(sed -n "${i}p" "$T/pf.txt")
    if [ -n "$want" ] && [ "$got" = "$want" ]; then
        pok=$((pok + 1))
    else
        pbad=$((pbad + 1)); echo "DIFF server plan $q"; echo "     engine: $want"; echo "     fcwire: $got"
    fi
done < "$T/qx.txt"
echo "OK   $pok of $nx statements the server plans as the engine does (grouped, views, outer chains)"
explained() { # <database> <out>: one line per statement, its tree joined by |
    { echo "SET EXPLAIN ON; SET PLANONLY ON; SET ECHO ON;"; sed 's/$/;/' "$T/qall.txt"; } |
        "$ISQL" -q -user "$U" -pas "$P" "$1" 2>&1 |
        awk '/;$/ && tolower($0) ~ /^select / { if (n++) print r; r = ""; next }
             n && NF { r = r "|" $0 } END { if (n) print r }' > "$2"
}
explained "$DB" "$T/xe.txt"
explained "127.0.0.1/$XPORT:$T/x.fdb" "$T/xf.txt"
[ "$(wc -l < "$T/xe.txt")" = "$nall" ] && [ "$(wc -l < "$T/xf.txt")" = "$nall" ] ||
    { echo "FAIL explained: $(wc -l < "$T/xe.txt") and $(wc -l < "$T/xf.txt") answers for $nall statements"; exit 1; }
xok=0; xbad=0; i=0
while IFS= read -r q; do
    i=$((i + 1))
    want=$(sed -n "${i}p" "$T/xe.txt"); got=$(sed -n "${i}p" "$T/xf.txt")
    case "$got" in *"Select Expression"*) ;; *) continue ;; esac
    if [ "$got" = "$want" ]; then
        xok=$((xok + 1))
    else
        xbad=$((xbad + 1))
        echo "DIFF explained $q"
        echo "     engine: $want"
        echo "     fcwire: $got"
    fi
done < "$T/qall.txt"
echo "OK   $xok of $nall explained as the engine explains them ($xbad otherwise, floor $XFLOOR)"
[ "$xok" -ge "$XFLOOR" ] || echo "FAIL explained: $xok below the floor $XFLOOR"
[ "$bad" = 0 ] && [ "$pbad" = 0 ] && [ "$xbad" = 0 ] && [ "$xok" -ge "$XFLOOR" ]
