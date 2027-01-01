//! THE ICU COLLATIONS, key for key.
//!
//! The engine opens ICU 74.2's collators (`UnicodeUtil::Utf16Collation::create`,
//! common/unicode_util.cpp) and files `ucol_getSortKey`'s bytes in its
//! indexes, so a key here has to be those bytes and not merely sort like
//! them. ICU4X carries the same algorithm; three things stand between its
//! keys and ICU's:
//!
//!   * THE TABLES. ICU4X compiles in a newer CLDR, whose weights are other
//!     bytes. This reads ICU 74.2's own export (`icu74/README.md`).
//!   * THE FRAMING. ICU4X leaves the separator each level ends with; ICU
//!     drops it ([frame]).
//!   * NORMALIZATION. ICU collates with it off - except in the locales
//!     [NORMALIZING] names - and then takes combining marks in the order
//!     they are written; ICU4X always reorders them. A COMBINING GRAPHEME
//!     JOINER between two marks that are out of order stops that and has
//!     no weight of its own ([keep_mark_order]).
//!
//! Measured against ICU 74.2 (2026-12-27): `a<c>b` for every code point at
//! every strength is the same key but for 20 characters, all given a
//! decomposition after Unicode 15.1.

use icu_collator::options::{CollatorOptions, Strength as Level};
use icu_collator::preferences::CollationNumericOrdering;
use icu_collator::provider::*;
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_normalizer::provider::{Baked, NormalizerNfdDataV1, NormalizerNfdTablesV1};
use icu_provider::buf::AsDeserializingBufferProvider;
use icu_provider::prelude::*;
use std::borrow::Cow;
use std::sync::{Mutex, OnceLock};

static BLOB: &[u8] = include_bytes!("../icu74/collation-74.2.blob");

/// The languages whose ICU collator normalizes (`UCOL_NORMALIZATION_MODE`
/// on, read off every locale ICU 74.2 lists).
const NORMALIZING: &[&str] = &[
    "as", "bn", "bo", "el", "fa", "gu", "he", "hi", "ig", "km", "kn", "kok", "mr", "my", "or", "pa", "ps", "si", "ta", "te",
    "th", "vi", "wo", "yi", "yo",
];

/// The locales whose table ICU4X's fallback does not find where ICU does
/// (every one ICU 74.2 lists compared over 12,000 strings; the others agree
/// but for a few strings of piled-up marks): not keyed here.
const UNTABLED: &[&str] = &["uz_Arab", "uz_Cyrl", "az_Cyrl", "hi_Latn", "pa_Arab", "en_US_POSIX"];

struct Tables(icu_provider_blob::BlobDataProvider);

macro_rules! from_blob {
    ($($marker:ty)*) => {$(
        impl DataProvider<$marker> for Tables {
            /// The locale's own table or its nearest parent's
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                let mut at = icu_locale_fallback::LocaleFallbacker::new()
                    .for_config(<$marker>::INFO.fallback_config)
                    .fallback_for(*req.id.locale);
                loop {
                    let id = DataIdentifierBorrowed::for_marker_attributes_and_locale(req.id.marker_attributes, at.get());
                    let mut metadata = DataRequestMetadata::default();
                    metadata.silent = true;
                    match self.0.as_deserializing().load(DataRequest { id, metadata }) {
                        Ok(r) => return Ok(r),
                        Err(e) if at.get().is_unknown() => return Err(e),
                        Err(_) => at.step(),
                    };
                }
            }
        }
    )*};
}
from_blob!(CollationRootV1 CollationTailoringV1 CollationDiacriticsV1 CollationJamoV1 CollationReorderingV1
    CollationMetadataV1 CollationSpecialPrimariesV1);

macro_rules! compiled_in {
    ($($marker:ty)*) => {$(
        impl DataProvider<$marker> for Tables {
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                Baked.load(req)
            }
        }
    )*};
}
compiled_in!(NormalizerNfdDataV1 NormalizerNfdTablesV1);

/// What a collation is made of - the part of it that decides keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    /// `CASE INSENSITIVE` / `ACCENT INSENSITIVE`
    pub ci: bool,
    pub ai: bool,
    /// `PAD SPACE`: trailing blanks are no part of the value
    pub pad: bool,
    /// `NUMERIC-SORT=1`: digits compare as numbers, at identical strength
    pub numeric: bool,
    /// `DISABLE-COMPRESSIONS=1`: no contraction of the locale's applies
    pub apart: bool,
    /// `LOCALE`, as ICU spells it (`cs_CZ`); empty is the root's
    pub locale: String,
    /// the SORT collator (full strength, nothing folded), where false is
    /// the COMPARE one
    pub sort: bool,
}

struct Rule {
    shape: Shape,
    normalizes: bool,
    collator: CollatorBorrowed<'static>,
}

const MAX_RULES: usize = 1024;
/// Every rule made, by number. A rule is never dropped: there are as many as
/// distinct collation shapes met, a handful in any one server.
static RULES: [OnceLock<Rule>; MAX_RULES] = [const { OnceLock::new() }; MAX_RULES];
static MADE: Mutex<usize> = Mutex::new(3);

/// A collation this server can key: how deep it looks before it calls two
/// strings equal, and by which table. The three constants are the built-in
/// UTF8 collations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Strength(u16);

#[allow(non_upper_case_globals)]
impl Strength {
    /// Base letters only: `a` = `A` = `á` = `Á` (UNICODE_CI_AI).
    pub const Primary: Strength = Strength(0);
    /// Accents count, case does not: `a` = `A`, `a` < `á` (UNICODE_CI).
    pub const Secondary: Strength = Strength(1);
    /// Case counts too: `a` < `A` < `á` < `Á` (UNICODE, and the order
    /// every one of the three SORTS by).
    pub const Tertiary: Strength = Strength(2);

    /// What a narrow collation sorts by.
    pub fn by_key(self) -> Strength {
        Strength(self.0 | BY_KEY)
    }

    /// The narrow collation this is, where it is one ([crate::narrow]).
    pub fn narrow(self) -> Option<&'static crate::narrow::Narrow> {
        (self.0 & NARROW != 0).then(|| crate::narrow::rule(self.0 & !(NARROW | BY_KEY)))
    }

    pub fn of_narrow(number: u16) -> Strength {
        Strength(number | NARROW)
    }
}

/// Marks the number of a narrow collation.
const NARROW: u16 = 0x4000;

/// Marks a narrow collation's SORT form: two strings of one key are one
/// string ([crate::narrow::Narrow::compare_key]).
const BY_KEY: u16 = 0x2000;

/// ICU's locale name in BCP 47's spelling.
fn locale_of(name: &str) -> Option<icu_locale_core::Locale> {
    if UNTABLED.iter().any(|u| name.starts_with(u)) || !(name.is_empty() || crate::ddl::icu_locale_valid(name) == Some(true)) {
        return None;
    }
    if name.is_empty() {
        return Some(icu_locale_core::Locale::UNKNOWN);
    }
    icu_locale_core::Locale::try_from_str(&name.replace('_', "-")).ok()
}

impl Rule {
    fn new(shape: Shape) -> Option<Rule> {
        static TABLES: OnceLock<Option<Tables>> = OnceLock::new();
        let tables = TABLES
            .get_or_init(|| icu_provider_blob::BlobDataProvider::try_new_from_static_blob(BLOB).ok().map(Tables))
            .as_ref()?;
        let locale = locale_of(&shape.locale)?;
        let mut prefs: CollatorPreferences = (&locale).into();
        if shape.numeric {
            prefs.numeric_ordering = Some(CollationNumericOrdering::True);
        }
        let mut options = CollatorOptions::default();
        options.strength = Some(match (shape.numeric, shape.sort, shape.ci, shape.ai) {
            (true, ..) => Level::Identical,
            (_, false, true, true) => Level::Primary,
            (_, false, true, false) => Level::Secondary,
            _ => Level::Tertiary,
        });
        let made: &'static Collator = Box::leak(Box::new(Collator::try_new_unstable(tables, prefs, options).ok()?));
        let normalizes = NORMALIZING.contains(&shape.locale.split('_').next().unwrap_or(""));
        Some(Rule { shape, normalizes, collator: made.as_borrowed() })
    }

    /// The value as ICU is given it, where that is not the value itself.
    fn given<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut t = Cow::Borrowed(if self.shape.pad { text.trim_end_matches(' ') } else { text });
        // `Utf16Collation::normalize`, which the numeric compare runs first:
        // its strength is identical, so the folding is done by hand
        if self.shape.numeric && !self.shape.sort && self.shape.ci {
            let up = crate::intl::simple_case(&t, true);
            t = Cow::Owned(if self.shape.ai { crate::coll::ciai(&up) } else { up });
        }
        t
    }

    fn levels(&self) -> usize {
        match (self.shape.numeric, self.shape.sort, self.shape.ci, self.shape.ai) {
            (true, ..) => 4,
            (_, false, true, true) => 1,
            (_, false, true, false) => 2,
            _ => 3,
        }
    }

    /// `ucol_getSortKey`, its closing 00 included.
    fn sort_key(&self, given: &str) -> Vec<u8> {
        let raw = |t: &str| {
            let mut k: Vec<u8> = Vec::with_capacity(t.len() * 2 + 8);
            let _ = self.collator.write_sort_key_to(t, &mut k);
            k
        };
        let kept = self.keep_mark_order(given);
        let mut out = frame(&raw(&kept), self.levels()).0;
        if self.shape.numeric {
            // the identical level: the text itself, whatever was put in it
            let whole = raw(given);
            let at = frame(&whole, 4).1;
            out.push(1);
            out.extend_from_slice(whole.get(at + 1..).unwrap_or_default());
        }
        out.push(0);
        out
    }

    fn keep_mark_order<'a>(&self, t: &'a str) -> Cow<'a, str> {
        if self.shape.apart {
            // a suppressed contraction takes a composed letter's with it
            // (`c` + caron, which is how a tailoring names it), so every
            // character is taken apart and nothing touches its neighbour
            let nfd = icu_normalizer::DecomposingNormalizerBorrowed::new_nfd();
            let mut o = String::with_capacity(t.len() * 3);
            let mut buf = [0u8; 4];
            let whole = if self.normalizes { nfd.normalize(t) } else { Cow::Borrowed(t) };
            for c in whole.chars() {
                for part in nfd.normalize(c.encode_utf8(&mut buf)).chars() {
                    if !o.is_empty() {
                        o.push(JOINER);
                    }
                    o.push(part);
                }
            }
            return Cow::Owned(o);
        }
        if self.normalizes {
            return Cow::Borrowed(t);
        }
        keep_mark_order(t)
    }

    fn compare(&self, a: &str, b: &str) -> core::cmp::Ordering {
        let (a, b) = (self.given(a), self.given(b));
        if a == b {
            return core::cmp::Ordering::Equal;
        }
        if !self.shape.numeric {
            let (x, y) = (self.keep_mark_order(&a), self.keep_mark_order(&b));
            return self.collator.compare(&x, &y);
        }
        self.sort_key(&a).cmp(&self.sort_key(&b))
    }
}

/// COMBINING GRAPHEME JOINER: no weight, and nothing reorders across it.
const JOINER: char = '\u{34F}';

/// A joiner before every mark whose combining class is lower than the one
/// before it - the pairs normalization would swap.
fn keep_mark_order(t: &str) -> Cow<'_, str> {
    use icu_normalizer::properties::{CanonicalDecompositionBorrowed, Decomposed};
    use icu_properties::props::CanonicalCombiningClass as Class;
    // no character below U+0300 is a mark, so no pair starts there
    if !t.chars().any(|c| c >= '\u{300}') {
        return Cow::Borrowed(t);
    }
    let classes = icu_properties::CodePointMapData::<Class>::new();
    let class = |c: char| classes.get(c).to_icu4c_value();
    let parts = CanonicalDecompositionBorrowed::new();
    let ends = |c: char| {
        // the first and the last class of the character taken apart
        let (mut first, mut last) = (c, c);
        loop {
            match parts.decompose(first) {
                Decomposed::Singleton(x) | Decomposed::Expansion(x, _) => first = x,
                Decomposed::Default => break,
            }
        }
        loop {
            match parts.decompose(last) {
                Decomposed::Singleton(x) | Decomposed::Expansion(_, x) => last = x,
                Decomposed::Default => break,
            }
        }
        (class(first), class(last))
    };
    let mut out: Option<String> = None;
    let mut before = 0u8;
    for (at, c) in t.char_indices() {
        let (first, last) = ends(c);
        if first != 0 && before > first {
            out.get_or_insert_with(|| t[..at].to_string()).push(JOINER);
        }
        if let Some(o) = &mut out {
            o.push(c);
        }
        before = last;
    }
    out.map_or(Cow::Borrowed(t), Cow::Owned)
}

/// ICU4X's levels with the separator each one ends with taken off: ICU's
/// key, its closing 00 left to the caller. A level is `01 <weights> 01`
/// there, the primary its weights alone, and no weight byte is 01. Answers
/// too where the levels end.
fn frame(key: &[u8], levels: usize) -> (Vec<u8>, usize) {
    let one = |from: usize| key[from..].iter().position(|b| *b == 1).map_or(key.len(), |p| from + p);
    let mut out = Vec::with_capacity(key.len() + 1);
    let mut at = one(0);
    out.extend_from_slice(&key[..at]);
    for _ in 1..levels {
        let from = (at + 1).min(key.len());
        let to = one(from);
        out.push(1);
        out.extend_from_slice(&key[from..to]);
        at = (to + 1).min(key.len());
    }
    (out, at)
}

impl Strength {
    /// Is `text`'s SORT key also the key of what equals it - so that an
    /// index in sort order answers an equality at one key? Otherwise the
    /// equal values are the ones whose keys begin with [Self::base_key],
    /// where there is one.
    pub fn sorts_as_it_compares(self) -> bool {
        self.narrow().is_some() || !self.folds()
    }

    /// `NUMERIC-SORT=1`.
    pub fn numeric(self) -> bool {
        self.0 > 2 && self.narrow().is_none() && RULES[self.0 as usize].get().is_some_and(|r| r.shape.numeric)
    }

    /// The primary level of a value's key and the 01 after it, which every
    /// value equal under this (folding) rule begins its SORT key with.
    /// `None` for a value of no primary weight, and for a rule that folds
    /// the text itself before it is keyed.
    pub fn base_key(self, text: &str) -> Option<Vec<u8>> {
        if self.narrow().is_some() {
            return None;
        }
        if self == Strength::Primary || self == Strength::Secondary {
            // (no table is needed to know the shape of these two)
        } else if RULES[self.0 as usize].get().is_none_or(|r| r.shape.numeric) {
            return None;
        }
        let mut key = self.key(text);
        let at = key.iter().position(|b| *b <= 1).filter(|at| *at > 0)?;
        key.truncate(at);
        key.push(1);
        Some(key)
    }

    /// The primary weights every value STARTING with `text` keys by first,
    /// whatever the rule folds. Only for plain ASCII under the root's own
    /// order: a locale contracts (`ch`), NUMERIC-SORT weighs a number whole.
    pub fn prefix_key(self, text: &str) -> Option<Vec<u8>> {
        if let Some(n) = self.narrow() {
            return Some(n.key(&n.bytes(text)?, true)).filter(|k| !k.is_empty());
        }
        if !text.bytes().all(|b| (b' '..0x7F).contains(&b)) {
            return None;
        }
        if self.0 > 2 && RULES[self.0 as usize].get().is_none_or(|r| r.shape.numeric || r.shape.apart || !r.shape.locale.is_empty()) {
            return None;
        }
        let mut key = self.key(text);
        let at = key.iter().position(|b| *b <= 1).filter(|at| *at > 0)?;
        key.truncate(at);
        Some(key)
    }

    /// The rule of a shape, or `None` for a locale with no table.
    pub fn of(shape: Shape) -> Option<Strength> {
        // a sort folds nothing, so its shape says nothing of folding
        let shape = if shape.sort { Shape { ci: false, ai: false, ..shape } } else { shape };
        let plain = shape.pad && !shape.numeric && !shape.apart && shape.locale.is_empty();
        if plain {
            return Some(match (shape.ci, shape.ai) {
                (true, true) => Strength::Primary,
                (true, false) => Strength::Secondary,
                _ => Strength::Tertiary,
            });
        }
        let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = (3..*made).find(|i| RULES[*i].get().is_some_and(|r| r.shape == shape)) {
            return Some(Strength(i as u16));
        }
        if *made == MAX_RULES {
            return None;
        }
        let rule = Rule::new(shape)?;
        let _ = RULES[*made].set(rule);
        *made += 1;
        Some(Strength(*made as u16 - 1))
    }

    fn rule(self) -> &'static Rule {
        RULES[self.0 as usize].get_or_init(|| {
            let (ci, ai) = (self.0 < 2, self.0 == 0);
            Rule::new(Shape { ci, ai, pad: true, numeric: false, apart: false, locale: String::new(), sort: false })
                .expect("ICU 74.2's root collation")
        })
    }

    /// Does it call strings equal that are not the same string - by case,
    /// or by case and accent?
    pub fn folds(self) -> bool {
        if let Some(n) = self.narrow() {
            return n.folds();
        }
        match self {
            Strength::Primary | Strength::Secondary => true,
            Strength::Tertiary => false,
            _ => self.rule().shape.ci,
        }
    }

    pub fn ignores_accents(self) -> bool {
        match self.narrow() {
            Some(n) => n.ignores_accents(),
            None => self == Strength::Primary || (self.0 > 2 && self.rule().shape.ai),
        }
    }

    /// `texttype_pad_option`
    pub fn pads(self) -> bool {
        self.0 < 3 || self.narrow().map_or_else(|| self.rule().shape.pad, |n| n.pads())
    }

    /// The bytes the engine's index holds for the value, its closing 00
    /// included. They compare as the collation does.
    pub fn key(self, text: &str) -> Vec<u8> {
        if let Some(n) = self.narrow() {
            let bytes = n.bytes(text).unwrap_or_else(|| text.as_bytes().to_vec());
            let mut key = if self.0 & BY_KEY != 0 { n.key(&bytes, false) } else { n.compare_key(&bytes) };
            // (as ICU's end: a key is then no text with blanks to lose)
            key.push(0);
            return key;
        }
        let rule = self.rule();
        rule.sort_key(&rule.given(text))
    }

    pub fn compare(self, a: &str, b: &str) -> core::cmp::Ordering {
        if let Some(n) = self.narrow() {
            return match (n.bytes(a), n.bytes(b)) {
                (Some(a), Some(b)) if self.0 & BY_KEY != 0 => n.key(&a, false).cmp(&n.key(&b, false)),
                (Some(a), Some(b)) => n.compare(&a, &b),
                _ => a.cmp(b),
            };
        }
        self.rule().compare(a, b)
    }
}

impl Strength {
    /// `UPPER` and `LOWER` under the collation.
    pub fn cased(self, text: &str, upper: bool) -> String {
        match self.narrow() {
            Some(n) => n.cased(text, upper),
            None => crate::intl::simple_case(text, upper),
        }
    }
}

/// The compare rule and the sort rule of a user collation over UTF8, from
/// its catalog row. `None` is one this server cannot key: a base with no ICU
/// attributes, tables of another ICU, an attribute it does not know.
pub fn user_rules(attributes: i64, specific: Option<&str>) -> Option<(Strength, Strength)> {
    let mut shape = Shape {
        ci: attributes & 2 != 0,
        ai: attributes & 4 != 0,
        pad: attributes & 1 != 0,
        numeric: false,
        apart: false,
        locale: String::new(),
        sort: false,
    };
    let mut version = false;
    for (key, value) in crate::ddl::parse_specific_attributes(specific?)? {
        match key.as_str() {
            "ICU-VERSION" if value == "74.2" => version = true,
            "COLL-VERSION" => {}
            "NUMERIC-SORT" => shape.numeric = value == "1",
            "DISABLE-COMPRESSIONS" => shape.apart = value == "1",
            "LOCALE" => shape.locale = value,
            _ => return None,
        }
    }
    if !version {
        return None;
    }
    let sort = Strength::of(Shape { sort: true, ..shape.clone() })?;
    Some((Strength::of(shape)?, sort))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(k: &[u8]) -> String {
        k.iter().map(|b| format!("{b:02X}")).collect()
    }

    fn rule(attributes: i64, more: &str) -> Strength {
        user_rules(attributes, Some(&format!("COLL-VERSION=153.121;ICU-VERSION=74.2{more}"))).unwrap().0
    }

    /// `ucol_getSortKey` of ICU 74.2 at the root (`und` over "a<c>b")
    #[test]
    fn the_keys_are_icus() {
        assert_eq!(hex(&Strength::Primary.key("a\u{b5}b")), "2A602A032C00");
        assert_eq!(hex(&Strength::Secondary.key("a\u{1}b")), "2A2C010600");
        assert_eq!(hex(&Strength::Tertiary.key("a\u{1}b")), "2A2C0106010600");
        // out of canonical order, and kept
        assert_eq!(hex(&Strength::Secondary.key("\u{332}\u{335}")), "0182B200");
        assert_eq!(hex(&Strength::Secondary.key("\u{335}\u{332}")), "01B28200");
        assert_eq!(hex(&Strength::Tertiary.key("n\u{30c}\u{329}")), "44014590A8010700");
    }

    #[test]
    fn built_in_shapes_are_the_constants() {
        assert_eq!(rule(3, ""), Strength::Secondary);
        assert_eq!(rule(7, ""), Strength::Primary);
        assert_eq!(rule(1, ""), Strength::Tertiary);
        assert_ne!(rule(0, ""), Strength::Tertiary);
        assert_eq!(user_rules(1, None), None);
        assert_eq!(user_rules(1, Some("COLL-VERSION=1;ICU-VERSION=63.1")), None);
    }

    #[test]
    fn compare_agrees_with_the_keys() {
        let words = ["", "a", "A", "a ", "\u{e1}", "a10", "a9", "A9", "ch", "cz", "h", "\u{10d}", "\u{335}\u{332}", "\u{332}\u{335}"];
        for r in [rule(3, ""), rule(7, ""), rule(0, ""), rule(1, ";NUMERIC-SORT=1"), rule(3, ";NUMERIC-SORT=1"), rule(3, ";LOCALE=cs_CZ"), rule(1, ";LOCALE=cs_CZ;DISABLE-COMPRESSIONS=1")] {
            for a in words {
                for b in words {
                    assert_eq!(r.compare(a, b), r.key(a).cmp(&r.key(b)), "{a:?} {b:?} {:?}", r.rule().shape);
                }
            }
        }
        use core::cmp::Ordering::*;
        assert_eq!(rule(1, ";NUMERIC-SORT=1").compare("a9", "a10"), Less);
        assert_eq!(rule(1, "").compare("a9", "a10"), Greater);
        assert_eq!(rule(3, ";NUMERIC-SORT=1").compare("A9", "a9"), Equal);
        assert_eq!(rule(1, ";LOCALE=cs_CZ").compare("ch", "cz"), Greater);
        assert_eq!(rule(1, ";LOCALE=cs_CZ;DISABLE-COMPRESSIONS=1").compare("ch", "cz"), Less);
        assert_eq!(rule(0, "").compare("a", "a "), Less);
        assert_eq!(rule(1, "").compare("a", "a "), Equal);
    }
}
