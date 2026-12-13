#!/bin/bash
# qa/hybrid-engine.sh <built firebird tree> [root] - A HYBRID ENGINE: the
# real Firebird engine with parts of it REPLACED by fire-crab's Rust
# (crates/hybrid), and a Firebird root that runs it.
#
#     qa/fbsrc-build.sh ../firebird ~/work/fb-internal        # once
#     qa/hybrid-engine.sh ~/work/fb-internal/src-tree         # prints the root
#     FIREBIRD=<root> <root>/bin/isql -user SYSDBA /tmp/fbhandson/x.fdb
#
# libEngine14.so is relinked from the engine's own objects - the link line
# of the Firebird build, unchanged - plus libfire_crab_hybrid.a and one
# `-Wl,--wrap=<symbol>` per replaced C++ function, so every call to it from
# the rest of the engine runs the Rust one. The root is the tree's own
# (gen/Release/firebird) by symlink, with this plugin in place of its.
#
#   FC_HYBRID=off       in the engine's environment: the C++ throughout
#   FC_HYBRID_LOG=file  the replaced functions' call counts, as they grow
set -eu
T="$(cd "${1:?usage: hybrid-engine.sh <built firebird tree> [root]}" && pwd)"
cd "$(dirname "$0")/.."
ROOT="${2:-$PWD/target/hybrid-root}"
OBJS="$T/../engine-objects.txt"
[ -f "$OBJS" ] || { echo "no $OBJS - run qa/fbsrc-build.sh" >&2; exit 1; }
cargo build --release -p fire-crab-hybrid >&2
A="$PWD/target/release/libfire_crab_hybrid.a"
WRAPS=""
for s in $(strings -a "$A" | grep -a '^_Z[A-Za-z0-9_]*|' | cut -d'|' -f1 | sort -u); do WRAPS="$WRAPS -Wl,--wrap=$s"; done
[ -n "$WRAPS" ] || { echo "no replaced symbols found in $A" >&2; exit 1; }
rm -rf "$ROOT"; mkdir -p "$ROOT/plugins"
for f in "$T"/gen/Release/firebird/*; do
    case "$(basename "$f")" in plugins|firebird.log|*.lck) ;; *) ln -s "$f" "$ROOT/" ;; esac
done
for f in "$T"/gen/Release/firebird/plugins/*; do
    case "$(basename "$f")" in libEngine14.so) ;; *) ln -s "$f" "$ROOT/plugins/" ;; esac
done
# shellcheck disable=SC2046,SC2086
g++ -static-libstdc++ -Wl,--version-script,"$T/gen/fbplugin.vers" -shared -Wl,-soname,libEngine14.so \
    '-Wl,-rpath,$ORIGIN/../lib' $WRAPS -o "$ROOT/plugins/libEngine14.so" \
    $(cat "$OBJS") "$A" "$T/temp/Release/common.a" \
    -L"$T/gen/Release/firebird/lib" -L"$T/temp/Release" -lm -ldecFloat -ltommath -lre2 -lcds -lfbclient -ltommath -ltomcrypt \
    -lpthread -ldl
echo "replaced:$(echo "$WRAPS" | sed 's/ -Wl,--wrap=/ /g')" >&2
echo "$ROOT"
