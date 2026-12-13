# Testing one engine inside the other

The differential gates under `qa/` put a wire between the two engines: the
same SQL goes to Firebird and to `fcwire`, and the answers are compared.
That checks whole statements. These two tools check PIECES, in one
process, with nothing in between:

| direction | crate | what runs where |
|---|---|---|
| C++ inside Rust | `crates/cxx` (`fire-crab-cxx`) | Firebird's own C++ - snippets over its headers, its client library, the embedded engine - linked into a Rust test binary |
| Rust inside C++ | `crates/udr` (`fire-crab-udr`) | pieces of fire-crab behind a UDR function, `FC_CALL`, that the real Firebird engine calls from its own SQL |

Both speak one vocabulary: a piece has a NAME, takes TEXT arguments (a
missing one is SQL NULL) and answers text, NULL, or an error. The Rust
pieces are the registry in `crates/udr/src/lib.rs` (`PIECES`); the C++
ones are the snippets in `crates/cxx/cpp/snippets/`. A name present on
both sides (`date.render`, `time.render`, `dec34.canon`, `int128.render`)
is a pair that can be compared directly.

## C++ inside Rust: `fire-crab-cxx`

```rust
use fire_crab_cxx as cxx;

// a C++ snippet, by name
cxx::call("date.render", &[Some("0")])?;            // Some("1858-11-17")

// the embedded C++ engine, attached in THIS process - no server
let eng = cxx::Engine::scratch()?;                  // a database of its own
eng.eval("SQRT(CAST(2 AS DECFLOAT(34)))")?;         // the engine's answer, as text
eng.exec("CREATE TABLE T (ID INTEGER)")?;
eng.query("SELECT * FROM T")?.lines();
```

An error carries the engine's status vector: its gds codes, then its text
(`[335544321,335544778] arithmetic exception, ... Integer divide by zero`).

**Adding a piece of C++.** Drop a file in `crates/cxx/cpp/snippets/`:

```cpp
#include "../fc_cxx.h"
FC_CXX_SNIPPET(time_render, "time.render")
{
    unsigned h, m, s, f;
    fccxx::util()->decodeTime((ISC_TIME) fccxx::need_int(a, 0), &h, &m, &s, &f);
    char b[32];
    snprintf(b, sizeof b, "%02u:%02u:%02u.%04u", h, m, s, f);
    return std::string(b);
}
```

`build.rs` compiles every file there with the Firebird headers and links
`libfbclient`; the snippet registers itself, nothing is declared in Rust.
`fccxx::master()` and `fccxx::util()` are the client library's interfaces,
which is the engine's own date, time, DECFLOAT, INT128 and time-zone
code.

### Engine-internal C++ (`cpp/internal/`)

The engine library exports one symbol, so `Jrd::Compressor`, or anything
else under `src/jrd`, `src/dsql` or `src/common`, cannot be called through
it. An internal snippet is instead compiled AS THE ENGINE IS - the tree's
generated headers, C++20, no RTTI, its platform defines - and linked with
the engine's own OBJECTS:

```sh
qa/fbsrc-build.sh ../firebird ~/work/fb-internal     # once, about 15 minutes
FIREBIRD_BUILD=~/work/fb-internal/src-tree cargo test -p fire-crab-cxx
```

`qa/fbsrc-build.sh` copies the Firebird source OUT of its checkout (which
stays untouched), configures and builds it there, and leaves
`temp/Release/libfcengine.a`: every object of the engine plugin's own link
line and the static libraries it links, as one archive. With
`FIREBIRD_BUILD` set, `build.rs` compiles `cpp/internal/*.cpp` too and
[`internal()`](../crates/cxx/src/lib.rs) is true; without it those
snippets are simply absent and their tests skip.

```cpp
#include "../fc_cxx_internal.h"
#include "../jrd/sqz.h"                      // any header of the source tree

FC_CXX_INTERNAL_SNIPPET(sqz_unpack, "sqz.unpack")
{
    const std::string in = fccxx::unhex(fccxx::need(a, 0));
    const ULONG n = Jrd::Compressor::getUnpackedLength((ULONG) in.size(), (const UCHAR*) in.data());
    std::string out(n, '\0');
    Jrd::Compressor::unpack((ULONG) in.size(), (const UCHAR*) in.data(), n, (UCHAR*) out.data());
    return fccxx::hex(out);
}
```

Two things make engine code runnable with no database behind it:

- an engine exception (`Firebird::Exception`: a `status_exception`, a
  `BadAlloc`) becomes the snippet's `Err`, with the engine's text;
- a `BUGCHECK` marks the current thread's DATABASE as damaged before it
  raises, and a snippet has none - that was a NULL dereference. The link
  wraps `ERR_bugcheck`, `ERR_soft_bugcheck`, `ERR_bugcheck_msg`,
  `ERR_corrupt` and `ERR_error` (`-Wl,--wrap`), so each is an ordinary
  `Err` naming the check: `engine BUGCHECK 179 (sqz.cpp:502)`.

What is still out of reach is code that needs a live `thread_db`,
attachment or transaction (the B-tree, the optimizer, DPM): a snippet
would have to build that context first. Pure units - compression, record
differences, conversions, key encoding given its descriptors - are in
reach now.

**`tests/internal.rs`** runs `src/jrd/sqz.cpp` beside its Rust conversion
over 412 record-shaped byte strings: each side unpacks what the other
packed, the two pack to the SAME BYTES, and Rust applies the difference
records `Difference::make` produces. Its first run changed the
conversion: `sqz::pack` compressed runs from 3 equal bytes and never
wrote the 32-bit run form, where the engine compresses only from 8 and
writes `-2` past 65535 - a valid stream, but not the engine's bytes on
112 of the 412 records. It is the engine's algorithm now, byte for byte.

**The tests** (`cargo test -p fire-crab-cxx`) ask both sides the same
question - 4705 cells: dates across years 1 to 9999, times, DECFLOAT text,
INT128 text at seven scales, and the embedded engine's UPPER / LOWER,
DECFLOAT `+ - * /`, SQRT, LN, EXP, LOG10, POWER, DOUBLE text and time zone
ids against the Rust pieces. On their first run they found that
`Value::Int128` at a positive scale multiplied in `i128` and overflowed
(a panic in debug, a wrapped number in release) where the engine appends
the zeros as text.

**From a shell**, `target/release/fccxx`:

```
fccxx names                          the C++ snippets and the Rust pieces
fccxx pair dec34.canon 1.2300E+5     both sides, and SAME or DIFF
fccxx call date.render 61387         a C++ snippet
fccxx piece df.sqrt 2                a Rust piece
fccxx eval "1/0" "UPPER('x')"        SQL expressions on the embedded C++ engine
fccxx sql /tmp/x.fdb "SELECT ..."    statements on a database file, embedded
```

Built on a box with no Firebird the crate still compiles: `available()`
is false, every call is an `Err`, and the tests skip.
`FIREBIRD_INCLUDE` / `FIREBIRD_LIB` name another install than
`/opt/firebird`.

## Rust inside C++: `fire-crab-udr`

```sh
qa/udr-build.sh          # libfcudr.so, and a private Firebird root that loads it
```

The UDR directory of an installed Firebird belongs to root. An embedded
engine takes its root from `$FIREBIRD`, so the script lays out a directory
of symlinks to the installed one with a `plugins/udr` of its own
(`target/udr-root`): the real engine, the module loaded, no privilege
needed. For a server, copy `target/release/libfcudr.so` into its
`plugins/udr`.

```sql
-- FIREBIRD=target/udr-root isql -user SYSDBA /tmp/fbhandson/x.fdb
CREATE FUNCTION FC_CALL (NAME VARCHAR(63) CHARACTER SET UTF8,
    A1 VARCHAR(2000) CHARACTER SET UTF8, A2 VARCHAR(2000) CHARACTER SET UTF8,
    A3 VARCHAR(2000) CHARACTER SET UTF8)
  RETURNS VARCHAR(2000) CHARACTER SET UTF8
  EXTERNAL NAME 'fcudr!fc_call' ENGINE UDR;

SELECT FC_CALL('list', NULL, NULL, NULL) FROM RDB$DATABASE;

-- the engine's operator beside the Rust one, over the engine's own rows
SELECT COUNT(*) FROM N
 WHERE CAST(A + B AS VARCHAR(2000)) IS DISTINCT FROM FC_CALL('df.add', A, B, NULL);
```

A NULL argument is NULL to the piece, a NULL answer is SQL NULL, and an
error raises in the engine as one of its own (`WHEN ANY` catches it). A
panic in a piece is caught at the boundary and raised the same way; it
never unwinds into the engine. Being an ordinary function, a Rust piece
can sit wherever an engine expression can: a COMPUTED BY column, a CHECK
constraint, an expression index the optimizer then uses.

**Adding a piece of Rust.** One line in `PIECES` and a function
`fn(&[Option<&str>]) -> Answer` in `crates/udr/src/lib.rs`; rebuild with
`qa/udr-build.sh`. No C++ and no DDL changes.

**The gate**, `qa/serve-real-udr.sh` (30 cells, part of the sweep; it
SKIPs when the module is not built): the engine counts the rows where its
own answer and the Rust piece's differ - DECFLOAT `+ - * /`, SQRT, LN,
LOG10, EXP, POWER and comparison, UPPER / LOWER, DATE, TIME and DOUBLE
text, all 638 time zone ids - then the module's manners and the three
places above.
