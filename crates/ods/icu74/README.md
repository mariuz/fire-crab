# The engine's collation tables

`collation-74.2.blob` holds ICU 74.2's root collation and every locale's
tailoring (CLDR 44), in ICU4X's blob format. The tables ICU4X compiles in
come from a newer CLDR, whose primary weights are other bytes: a key built
from them orders ASCII the same and is never the key an engine index holds.

Built with `icu4x-datagen` 2.3.0 from the ICU project's own export
(<https://github.com/unicode-org/icu/releases/tag/release-74-2>,
`icuexportdata_release-74-2.zip`):

1. unpack the export into `exp/`;
2. the 74.2 export predates `compressible_bytes`, and ICU4X's default for it
   is a later version's. Read them off ICU 74.2 itself and append them:
   `gcc -o comp compressible-bytes.c -l:libicui18n.so.74 -l:libicuuc.so.74 &&
   ./comp >> exp/collation/unihan/root_standard_prim.toml`
3. `icu4x-datagen --format blob --icuexport-root exp --cldr-tag 44.0.0
   --collation-root-han unihan --deduplication maximal -l full
   -m CollationRootV1 CollationTailoringV1 CollationDiacriticsV1
   CollationJamoV1 CollationReorderingV1 CollationMetadataV1
   CollationSpecialPrimariesV1 -o collation-74.2.blob`

The data is Unicode, Inc.'s, under the Unicode License v3
(<https://www.unicode.org/license.txt>).

`src/icucoll.rs` reads it; its tests hold keys taken from ICU 74.2.
