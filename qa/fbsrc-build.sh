#!/bin/bash
# qa/fbsrc-build.sh <firebird source> [dest] - a CONFIGURED AND BUILT copy
# of the Firebird source tree, for fire-crab-cxx's engine-internal C++
# snippets (crates/cxx/cpp/internal/, docs/cross-engine-testing.md).
#
# The engine library exports one symbol, so a snippet that calls
# `Jrd::Compressor` or anything else under src/jrd has to be compiled with
# the tree's generated headers and linked with the engine's own OBJECTS.
# This makes both, OUTSIDE the source checkout (which is left untouched):
#
#     qa/fbsrc-build.sh ../firebird ~/work/fb-internal      # ~15 minutes, once
#     FIREBIRD_BUILD=~/work/fb-internal/src-tree cargo test -p fire-crab-cxx
#
# What it leaves in <dest>/src-tree: the configured tree (autoconfig.h),
# the whole build under temp/ and gen/, and temp/Release/libfcengine.a -
# every object of the engine plugin's own link line plus the static
# libraries it links (common, decFloat, re2, libcds), as ONE archive.
#
# Needs autoconf, automake, libtoolize, cmake, a C++20 compiler and the ICU
# headers. libtommath and libtomcrypt are built from the tree's own copies.
set -eu
SRC="$(cd "${1:?usage: fbsrc-build.sh <firebird source> [dest]}" && pwd)"
DEST="${2:-$HOME/work/fb-internal}"
JOBS="${JOBS:-$(nproc)}"
mkdir -p "$DEST"; DEST="$(cd "$DEST" && pwd)"
T="$DEST/src-tree"
if [ ! -f "$T/configure.ac" ]; then
    echo "copying $SRC -> $T" >&2
    mkdir -p "$T"
    if [ -e "$SRC/.git" ]; then
        (cd "$SRC" && git ls-files -z | grep -zv '^vcpkg/\|^android/\|^doc/' | tar --null -T - -cf -) | tar -C "$T" -xf -
    else
        cp -a "$SRC/." "$T/"
    fi
fi
cd "$T"
if [ ! -f src/include/gen/autoconfig.h ]; then
    echo "configuring (log: $DEST/configure.log)" >&2
    ./autogen.sh --with-builtin-tommath --with-builtin-tomcrypt --enable-binreloc > "$DEST/configure.log" 2>&1
fi
# the bundled libtommath's makefile calls `libtool`; configure generated one
mkdir -p "$DEST/bin"; ln -sf "$T/libtool" "$DEST/bin/libtool"
if [ ! -f gen/Release/firebird/plugins/libEngine14.so ]; then
    echo "building with -j$JOBS (log: $DEST/make.log)" >&2
    PATH="$DEST/bin:$PATH" make -j"$JOBS" > "$DEST/make.log" 2>&1 || { tail -20 "$DEST/make.log" >&2; exit 1; }
fi
# the engine plugin's own link line names its objects
LINE="$(grep -a -- '-o [^ ]*/plugins/libEngine14\.so ' "$DEST/make.log" | grep -a -- '-shared' | tail -1)"
[ -n "$LINE" ] || { echo "the engine's link line is not in $DEST/make.log (remove gen/Release/firebird/plugins/libEngine14.so and run again)" >&2; exit 1; }
printf '%s\n' $LINE | grep '\.o$' > "$DEST/engine-objects.txt"
A="$T/temp/Release/libfcengine.a"
rm -f "$A"
{
    echo "create $A"
    sed 's/^/addmod /' "$DEST/engine-objects.txt"
    for l in common.a libdecFloat.a libre2.a libcds.a; do echo "addlib $T/temp/Release/$l"; done
    echo save; echo end
} | ar -M
echo "$(wc -l < "$DEST/engine-objects.txt") engine objects -> $A" >&2
echo "$T"
