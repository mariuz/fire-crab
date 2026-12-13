#!/bin/bash
# qa/udr-build.sh [root] - build libfcudr.so (Rust inside the C++ engine,
# crates/udr) and lay out a PRIVATE Firebird root that loads it.
#
# The UDR directory of an installed Firebird belongs to root. An EMBEDDED
# engine takes its root from $FIREBIRD, so a directory of symlinks to the
# installed one, with a plugins/udr of its own, runs the real engine with
# the module loaded and needs no privilege:
#
#     qa/udr-build.sh                       # prints the root it made
#     FIREBIRD=<root> isql -user SYSDBA /tmp/fbhandson/x.fdb
#     SQL> CREATE FUNCTION FC_CALL ... EXTERNAL NAME 'fcudr!fc_call' ENGINE UDR;
#
# For a SERVER, copy target/release/libfcudr.so into its plugins/udr.
#
#   FIREBIRD_HOME  the installed Firebird   (default /opt/firebird)
#   CXX            the compiler             (default g++)
set -eu
cd "$(dirname "$0")/.."
FB="${FIREBIRD_HOME:-/opt/firebird}"
ROOT="${1:-$PWD/target/udr-root}"
CXX="${CXX:-g++}"
[ -f "$FB/include/firebird/UdrCppEngine.h" ] || { echo "no Firebird headers under $FB/include (set FIREBIRD_HOME)" >&2; exit 1; }
cargo build --release -p fire-crab-udr >&2
SO="$PWD/target/release/libfcudr.so"
"$CXX" -std=c++17 -O1 -g -fPIC -shared -I "$FB/include" crates/udr/cpp/udr.cpp \
    target/release/libfire_crab_udr.a -lpthread -ldl -lm -o "$SO"
rm -rf "$ROOT"; mkdir -p "$ROOT/plugins/udr"
for f in "$FB"/*; do
    case "$(basename "$f")" in
        plugins|firebird.log|*.lck) ;;
        *) ln -s "$f" "$ROOT/" ;;
    esac
done
for f in "$FB"/plugins/*; do
    case "$(basename "$f")" in
        udr) ;;
        # a COPY: `$(this)` in it must name THIS root's plugins directory
        udr_engine.conf) cp "$f" "$ROOT/plugins/" ;;
        *) ln -s "$f" "$ROOT/plugins/" ;;
    esac
done
for f in "$FB"/plugins/udr/*; do ln -s "$f" "$ROOT/plugins/udr/"; done
cp "$SO" "$ROOT/plugins/udr/"
echo "$ROOT"
