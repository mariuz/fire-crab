//! `coll` - what a text type's collation is to the rest of the server: the
//! rule it compares, sorts, matches and cases by ([Strength]), for the ICU
//! ones ([crate::icucoll]) and the engine's own narrow tables
//! ([crate::narrow]) alike.

/// Is this ttype's order the plain comparison of its values? So it is for a
/// charset's DEFAULT collation (id 0), for UTF8's `UCS_BASIC`, and for
/// the two whose entry in the engine's list is the default's. Any other
/// answers through its rule ([icu_strength_of_ttype]), and one with no rule
/// here is refused: by bytes its rows would come back in the wrong order, or
/// be missing from a filter.
pub fn keyable_ttype(ttype: u16) -> bool {
    crate::intl::collation_id(ttype as i16) == 0 || ttype == TTYPE_UCS_BASIC || is_default_twin(ttype)
}

/// UTF8's `UCS_BASIC` (collation 1): code-point order with trailing blanks
/// TRIMMED - 'a' = 'a ' < 'a<TAB>' - which is the plain value comparison
/// here, where UTF8's default pads with blanks instead (measured on 2196)
pub const TTYPE_UCS_BASIC: u16 = 0x0104;

/// `NXT_ESP` over NEXT and `PDOX_ASCII` over DOS437: in the engine's list
/// each has the entry of its set's default.
pub fn is_default_twin(ttype: u16) -> bool {
    matches!(ttype, 0x0513 | 0x010a)
}

// ---------------------------------------------------------------------
// THE ICU-BACKED COLLATIONS
//
// `UNICODE`, `UNICODE_CI` and `UNICODE_CI_AI` are the engine's
// ICU-backed collations over the root locale, and their order is the
// Unicode Collation Algorithm's. There is no way to convert that: it is
// a data table (`allkeys_CLDR.txt`, tailored) that the engine gets from
// libicu and this server gets from `icu_collator` - the one dependency
// in the workspace, and the reason these three stopped being refusals.
//
// TWO LAWS, both probed against the live engine (2026-08-27, over
// `apple/APPLE/Ápple/ápple` in three columns):
//
//   1. ORDER BY is FULL STRENGTH for all three. `ORDER BY <UNICODE>`,
//      `ORDER BY <UNICODE_CI>` and `ORDER BY <UNICODE_CI_AI>` all
//      answered the same `1 2 4 3` - the tertiary order. A CI collation
//      does not make a sort unstable; it makes an EQUALITY loose.
//   2. EQUALITY and GROUPING follow the collation's own strength.
//      `= 'APPLE'` took one row under UNICODE, two under UNICODE_CI,
//      four under UNICODE_CI_AI; `GROUP BY` made four / two / one
//      groups over the same four rows.
//
// So a caller keys with [Strength::Tertiary] when it is ORDERING and
// with the collation's own strength when it is COMPARING, GROUPING or
// DEDUPLICATING - and both are the same sort key, cut at a different
// level.

pub use crate::icucoll::Strength;

/// The strength of a named ICU collation, or `None` when this server
/// has no table for it.
///
/// Only the three ROOT-locale collations are answered. A
/// language-specific one (`DE_DE`, `ES_ES_CI_AI`, `PT_BR`) is a
/// TAILORING of the root table and would need its locale data threaded
/// through, and a `CREATE COLLATION ... 'NUMERIC-SORT=1'` changes the
/// table again - both keep refusing, which is this file's rule when it
/// cannot reproduce an order exactly.
pub fn icu_strength(name: &str) -> Option<Strength> {
    match name {
        "UNICODE" => Some(Strength::Tertiary),
        "UNICODE_CI" => Some(Strength::Secondary),
        "UNICODE_CI_AI" => Some(Strength::Primary),
        _ => None,
    }
}

/// The ttype every UTF8 ICU collation SORTS by: `UNICODE` over UTF8
/// (collation 2, charset 4). Not a fudge - the measured law is that a
/// sort is FULL STRENGTH whatever the column's own collation is, so
/// ordering under `UNICODE_CI` IS ordering under `UNICODE`, and a sort
/// key stamped with this ttype says exactly that.
pub const TTYPE_UTF8_UNICODE: u16 = 0x0204;

/// The strength of the collation a TTYPE names, or `None` when this
/// server cannot reproduce it.
///
/// The ids are the engine's BUILT-IN UTF8 collations, fixed in
/// `RDB$COLLATIONS` at database creation and never renumbered (the
/// same table [crate::intl] and the DDL writer already spell the other
/// way round): 0 `UTF8`, 1 `UCS_BASIC`, 2 `UNICODE`, 3 `UNICODE_CI`,
/// 4 `UNICODE_CI_AI`.
///
/// Over a single-byte set it is the engine's own table of weights
/// ([crate::narrow]).
pub fn icu_strength_of_ttype(ttype: u16) -> Option<Strength> {
    if crate::intl::charset_id(ttype as i16) != crate::intl::CS_UTF8 {
        return if ttype >> 8 == 0 {
            None
        } else if ttype & SORT_FORM != 0 {
            narrow_of_ttype(ttype & !SORT_FORM, true)
        } else {
            narrow_of_ttype(ttype, false)
        };
    }
    match crate::intl::collation_id(ttype as i16) {
        2 => Some(Strength::Tertiary),
        3 => Some(Strength::Secondary),
        4 => Some(Strength::Primary),
        0 | 1 => None,
        _ => USER.with(|u| {
            u.borrow().iter().find(|c| c.ttype == ttype & !SORT_FORM).map(|c| if ttype & SORT_FORM != 0 { c.sort } else { c.rule })
        }),
    }
}

/// (a user collation over such a set may be an ICU one: `WIN1251_UNICODE`)
fn narrow_of_ttype(ttype: u16, sort: bool) -> Option<Strength> {
    match crate::narrow::built_in(ttype).map(Strength::of_narrow) {
        Some(n) if sort => Some(n.by_key()),
        Some(n) => Some(n),
        None => USER.with(|u| u.borrow().iter().find(|c| c.ttype == ttype).map(|c| if sort { c.sort } else { c.rule })),
    }
}

/// The id of a narrow collation by its name, in its own set.
pub fn narrow_id(charset: u8, name: &str) -> Option<u8> {
    let c = crate::catalog_remaining::SYS_COLLATIONS.iter().find(|c| c.name == name && c.cs_id == charset as i64)?;
    let id = c.coll_id as u8;
    let known = crate::narrow::built_in((id as u16) << 8 | charset as u16).is_some();
    (known || is_default_twin((id as u16) << 8 | charset as u16)).then_some(id)
}

/// A narrow collation's name, by ttype.
pub fn narrow_name(ttype: u16) -> Option<&'static str> {
    let all = crate::catalog_remaining::SYS_COLLATIONS.iter();
    all.filter(|c| c.cs_id == (ttype & 0xFF) as i64 && c.coll_id == (ttype >> 8) as i64).map(|c| c.name).find(|n| narrow_id(ttype as u8, n).is_some())
}

/// `INTL_string_to_key` for the ICU family: the UCA sort key, whose
/// MEMCMP order is the collation's order; a narrow collation's key has the
/// same contract, which is why every caller wraps both the same way.
///
/// TRAILING BLANKS ARE NOT KEYED (`texttype_pad_option`, probed:
/// `'apple' = 'apple '` and the two land in ONE group). Everything
/// else is the value, LEADING blanks included - a leading space is a
/// real collation element under the root table's non-ignorable
/// variable weighting, and `' apple'` sorted before `'app le'` on the
/// live engine, which is what ICU4X's default gives.
/// A `0x00` TERMINATOR closes the key. UCA key bytes are never zero
/// (asserted below), so appending the same byte to both sides keeps
/// the order right where one key is a PREFIX of the other - and it
/// keeps the key out of reach of the blank-stripping every ordinary
/// text compare in this server does, which would otherwise eat a
/// trailing `0x20` weight.
pub fn icu_key(text: &str, strength: Strength) -> Vec<u8> {
    strength.key(text)
}

/// Two strings under an ICU collation - what comparing their [icu_key]s
/// answers, without building either.
pub fn icu_cmp(a: &str, b: &str, strength: Strength) -> core::cmp::Ordering {
    strength.compare(a, b)
}

/// The ttype a collated column SORTS by: [TTYPE_UTF8_UNICODE] for the three
/// built-in ICU collations, and a user collation's own full-strength form
/// (its locale, padding and numeric rule stay) with the high bit set.
pub fn sort_ttype(ttype: u16) -> u16 {
    match crate::intl::collation_id(ttype as i16) {
        _ if crate::intl::charset_id(ttype as i16) != crate::intl::CS_UTF8 => {
            if icu_strength_of_ttype(ttype).is_some() { ttype | SORT_FORM } else { ttype }
        }
        2..=4 => TTYPE_UTF8_UNICODE,
        _ => ttype | SORT_FORM,
    }
}

/// The ttype that says which values are one to a DISTINCT and to a unique
/// index: both go by the key, which is the comparison's for all but a
/// narrow collation.
pub fn distinct_ttype(ttype: u16) -> u16 {
    if icu_strength_of_ttype(ttype).is_some_and(|s| s.narrow().is_some()) { ttype | SORT_FORM } else { ttype }
}

/// Marks a ttype as the sort form of a narrow collation, or as the full-strength form of a user collation (whose ids
/// are 126 and down, so the bit is free).
pub const SORT_FORM: u16 = 0x8000;

thread_local! {
    /// The attachment's user collations over UTF8 this server can key: the
    /// ttype and its rule. A connection is a thread, and it sets them from
    /// the catalog ([set_user_collations]).
    static USER: std::cell::RefCell<Vec<UserCollation>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A user collation this server can key.
#[derive(Clone, Debug, PartialEq)]
pub struct UserCollation {
    pub name: String,
    pub ttype: u16,
    /// what it compares by, and what it sorts by
    pub rule: Strength,
    pub sort: Strength,
}

/// Whether they are others than before.
pub fn set_user_collations(list: &[UserCollation]) -> bool {
    USER.with(|u| {
        let mut u = u.borrow_mut();
        let other = u.as_slice() != list;
        if other {
            *u = list.to_vec();
        }
        other
    })
}

/// A user collation's id in its character set, by name.
pub fn user_collation_id(charset: u8, name: &str) -> Option<u8> {
    USER.with(|u| u.borrow().iter().find(|c| crate::intl::charset_id(c.ttype as i16) == charset && c.name == name).map(|c| (c.ttype >> 8) as u8))
}

/// A user collation's name, by ttype.
pub fn user_collation_name(ttype: u16) -> Option<String> {
    USER.with(|u| u.borrow().iter().find(|c| c.ttype == ttype & !SORT_FORM).map(|c| c.name.clone()))
}

#[cfg(test)]
mod icu_tests {
    use super::*;

    fn order(strength: Strength, mut v: Vec<(i32, &str)>) -> Vec<i32> {
        v.sort_by(|a, b| icu_key(a.1, strength).cmp(&icu_key(b.1, strength)).then(a.0.cmp(&b.0)));
        v.into_iter().map(|x| x.0).collect()
    }

    /// The live engine's `ORDER BY U, ID` over the probe fixture.
    #[test]
    fn tertiary_key_order_matches_the_engine() {
        let rows = vec![
            (1, "apple"),
            (2, "apple "),
            (3, "app le"),
            (4, "appl"),
            (5, ""),
            (6, " apple"),
            (7, "APPLE "),
        ];
        assert_eq!(order(Strength::Tertiary, rows), vec![5, 6, 3, 4, 1, 2, 7]);
    }

    /// The engine's `ORDER BY <any of the three>, ID` over
    /// apple/APPLE/Ápple/ápple: `1 2 4 3` at EVERY strength, because a
    /// sort is always full-strength.
    #[test]
    fn every_icu_collation_sorts_at_full_strength() {
        let rows = vec![(1, "apple"), (2, "APPLE"), (3, "Ápple"), (4, "ápple")];
        assert_eq!(order(Strength::Tertiary, rows), vec![1, 2, 4, 3]);
    }

    /// ...but EQUALITY is cut at the collation's own strength.
    #[test]
    fn equality_follows_the_collations_strength() {
        let k = |s: &str, st| icu_key(s, st);
        // UNICODE: only the exact one
        assert_ne!(k("apple", Strength::Tertiary), k("APPLE", Strength::Tertiary));
        // UNICODE_CI: case folds, the accent does not
        assert_eq!(k("apple", Strength::Secondary), k("APPLE", Strength::Secondary));
        assert_ne!(k("apple", Strength::Secondary), k("ápple", Strength::Secondary));
        // UNICODE_CI_AI: both fold
        assert_eq!(k("apple", Strength::Primary), k("Ápple", Strength::Primary));
    }

    /// Trailing blanks are the PAD and are not keyed; a leading one is
    /// part of the value.
    #[test]
    fn trailing_blanks_are_the_pad() {
        assert_eq!(icu_key("apple", Strength::Tertiary), icu_key("apple   ", Strength::Tertiary));
        assert_ne!(icu_key("apple", Strength::Tertiary), icu_key(" apple", Strength::Tertiary));
    }

    /// The terminator is only sound because no WEIGHT byte is zero.
    #[test]
    fn key_bytes_are_never_zero() {
        for s in ["", " ", "apple", "Ápple", "ß", "æ", "日本語", "a\u{0}b", "\u{10FFFF}"] {
            for st in [Strength::Primary, Strength::Secondary, Strength::Tertiary] {
                let k = icu_key(s, st);
                assert_eq!(k.last(), Some(&0u8), "{s:?}");
                assert!(!k[..k.len() - 1].contains(&0u8), "{s:?} {st:?} {k:?}");
            }
        }
    }

    #[test]
    fn only_the_three_root_collations_are_claimed() {
        assert_eq!(icu_strength("UNICODE"), Some(Strength::Tertiary));
        assert_eq!(icu_strength("UNICODE_CI"), Some(Strength::Secondary));
        assert_eq!(icu_strength("UNICODE_CI_AI"), Some(Strength::Primary));
        assert_eq!(icu_strength("DE_DE"), None);
        assert_eq!(icu_strength("UCS_BASIC"), None);
    }
}

#[cfg(test)]
mod icu_ttype_tests {
    use super::*;

    #[test]
    fn the_utf8_builtin_ids_map_to_their_strengths() {
        assert_eq!(icu_strength_of_ttype(0x0004), None); // UTF8 (default)
        assert_eq!(icu_strength_of_ttype(0x0104), None); // UCS_BASIC
        assert_eq!(icu_strength_of_ttype(0x0204), Some(Strength::Tertiary));
        assert_eq!(icu_strength_of_ttype(0x0304), Some(Strength::Secondary));
        assert_eq!(icu_strength_of_ttype(0x0404), Some(Strength::Primary));
        assert_eq!(icu_strength_of_ttype(0x0235).and_then(|s| s.narrow()).map(|n| n.charset()), Some(53));
        // ...and the sort ttype is UNICODE itself
        assert_eq!(icu_strength_of_ttype(TTYPE_UTF8_UNICODE), Some(Strength::Tertiary));
    }

    /// An ICU collation is NOT byte-keyable: grouping and deduplication
    /// still refuse (the surviving SPELLING of a merged group is the
    /// engine's unstable sort's pick - measured, unpinnable).
    #[test]
    fn icu_is_not_byte_keyable() {
        assert!(keyable_ttype(0x0004));
        assert!(!keyable_ttype(0x0135));
        assert!(!keyable_ttype(0x0204));
        assert!(!keyable_ttype(0x0304));
    }
}

// ---------------------------------------------------------------------
// THE CANONICAL FORM - what a PATTERN MATCH runs over
//
// A collation decides `LIKE`, `STARTING WITH`, `CONTAINING` and
// `SIMILAR TO` too, and NOT through its sort key: the engine converts
// both the value and the pattern to the collation's CANONICAL FORM and
// runs the ordinary matcher over that (`CanonicalConverter`,
// jrd/intl_classes.h:112 -> `TextType::canonical`). For the ICU family
// that conversion is `Utf16Collation::normalize`
// (common/unicode_util.cpp:2077), and it is short enough to quote:
//
//   if (attributes & TEXTTYPE_ATTR_CASE_INSENSITIVE)
//   {
//       upper-case the string;
//       if (attributes & TEXTTYPE_ATTR_ACCENT_INSENSITIVE)
//           run the CiAi transliterator;
//   }
//
// So the three root collations canonicalise three ways, and the first
// of them costs nothing at all:
//
//   * `UNICODE` has neither attribute - the canonical form IS the
//     string, so its LIKE is the plain code-point match every
//     uncollated column already gets;
//   * `UNICODE_CI` upper-cases (ICU's `u_strToUpper` at the root
//     locale, which is Unicode's full uppercase - `ß` becomes `SS`);
//   * `UNICODE_CI_AI` upper-cases and then transliterates, by a rule
//     the engine spells out (unicode_util.cpp:326):
//         ::NFD; ::[:Nonspacing Mark:] Remove; ::NFC;
//         Ð > D;  Ø > O;  Ŀ > L;  Ł > L;
//     - the four specials being the letters whose accent is not a
//     combining mark (Ð, Ø, Ŀ, Ł), added for CORE-4136/CORE-4739.

/// The four letters the engine's CiAi transliterator maps by hand,
/// because stripping combining marks cannot reach them.
const CIAI_SPECIALS: [(char, char); 4] =
    [('\u{00d0}', 'D'), ('\u{00d8}', 'O'), ('\u{013f}', 'L'), ('\u{0141}', 'L')];

/// `TextType::canonical` for the ICU family: the form a PATTERN MATCH
/// compares, for both the value and the pattern.
///
/// A pattern's wildcards survive it - `%` and `_` are unchanged by
/// upper-casing, by decomposition and by mark removal - which is what
/// lets the caller canonicalise the pattern once at prepare and match
/// per row. The LENGTH may change (`ß` upper-cases to two characters),
/// and it changes the same way on both sides, so `_` matches one
/// CANONICAL character - the engine's behaviour too.
pub fn icu_canonical(text: &str, strength: Strength) -> String {
    if let Some(n) = strength.narrow() {
        return n.canonical(text);
    }
    // no attributes: the canonical form is the string itself
    if !strength.folds() {
        text.to_string()
    } else if !strength.ignores_accents() {
        crate::intl::simple_case(text, true)
    } else {
        ciai(&crate::intl::simple_case(text, true))
    }
}

/// The engine's accent-blind transliteration (`utf8Normalize`): decompose,
/// drop the nonspacing marks, compose.
pub fn ciai(upper: &str) -> String {
    use icu_normalizer::{ComposingNormalizerBorrowed, DecomposingNormalizerBorrowed};
    use icu_properties::{props::GeneralCategory, CodePointMapData};
    let nfd = DecomposingNormalizerBorrowed::new_nfd().normalize(upper);
    let gc = CodePointMapData::<GeneralCategory>::new();
    let stripped: String = nfd
        .chars()
        .filter(|c| gc.get(*c) != GeneralCategory::NonspacingMark)
        .collect();
    let nfc = ComposingNormalizerBorrowed::new_nfc().normalize(&stripped);
    if nfc.chars().any(|c| CIAI_SPECIALS.iter().any(|(from, _)| *from == c)) {
        nfc.chars()
            .map(|c| {
                CIAI_SPECIALS
                    .iter()
                    .find(|(from, _)| *from == c)
                    .map_or(c, |(_, to)| *to)
            })
            .collect()
    } else {
        nfc.into_owned()
    }
}

#[cfg(test)]
mod canonical_tests {
    use super::*;

    #[test]
    fn unicode_canonicalises_to_itself() {
        for s in ["apple", "Ápple", "ß", "ﬁ"] {
            assert_eq!(icu_canonical(s, Strength::Tertiary), s);
        }
    }

    #[test]
    fn ci_upper_cases() {
        assert_eq!(icu_canonical("apple", Strength::Secondary), "APPLE");
        assert_eq!(icu_canonical("Ápple", Strength::Secondary), "ÁPPLE");
        // the SIMPLE mapping, which is the engine's: `u_toupper` code
        // point by code point (unicode_util.cpp:691), so 'ß' - whose
        // full mapping is two characters - stays itself
        assert_eq!(icu_canonical("straße", Strength::Secondary), "STRAßE");
        assert_eq!(icu_canonical("ﬁx", Strength::Secondary), "ﬁX");
        // ...while a character WITH a one-to-one pair maps
        assert_eq!(icu_canonical("ς", Strength::Secondary), "Σ");
    }

    #[test]
    fn ci_ai_strips_the_marks_too() {
        assert_eq!(icu_canonical("Ápple", Strength::Primary), "APPLE");
        assert_eq!(icu_canonical("ápple", Strength::Primary), "APPLE");
        assert_eq!(icu_canonical("çedilla", Strength::Primary), "CEDILLA");
        // a decomposed spelling reaches the same place as a composed one
        assert_eq!(
            icu_canonical("A\u{0301}pple", Strength::Primary),
            icu_canonical("Ápple", Strength::Primary)
        );
    }

    /// The four the transliterator maps by hand: their accent is part
    /// of the letter, not a combining mark, so NFD leaves it alone.
    #[test]
    fn the_four_specials() {
        assert_eq!(icu_canonical("Ð", Strength::Primary), "D");
        assert_eq!(icu_canonical("ø", Strength::Primary), "O");
        assert_eq!(icu_canonical("Ŀ", Strength::Primary), "L");
        assert_eq!(icu_canonical("ł", Strength::Primary), "L");
        // ...and at CI they keep their own identity
        assert_eq!(icu_canonical("ø", Strength::Secondary), "Ø");
    }

    /// A pattern's wildcards are not letters and survive every step.
    #[test]
    fn wildcards_survive() {
        for st in [Strength::Secondary, Strength::Primary] {
            assert_eq!(icu_canonical("a%_b", st), "A%_B");
        }
    }
}
