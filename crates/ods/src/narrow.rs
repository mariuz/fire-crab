//! THE NARROW COLLATIONS: the single-byte ones the engine's `intl` library
//! carries its own tables for (`DB_*`, `PDOX_*`, `PXW_*`, `WIN_*`, `xx_XX`),
//! converted from `src/intl/lc_narrow.cpp`.
//!
//! A table gives every byte a PRIMARY weight (the letter), a SECONDARY (the
//! accent, and in most the case) and a TERTIARY. Two marks say that a byte is
//! not one letter: an EXPANSION stands for two (`ß` for `ss`), a COMPRESSION
//! begins a pair that is one (`ch` in Czech). Both marks together are a
//! SPECIAL: it weighs nothing where it stands, and decides only between
//! strings that are the same without it.
//!
//! The tables are `narrow.txt`, written by `qa/narrow-tables.py` from the
//! engine's headers.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const TABLES: &str = include_str!("narrow.txt");

#[derive(Clone, Copy, PartialEq, Debug)]
struct Entry {
    primary: u8,
    secondary: u8,
    tertiary: u8,
    expand: bool,
    compress: bool,
}

struct Table {
    name: &'static str,
    /// the Paradox and dBase drivers of the DOS sets (`FAMILY1`), which take
    /// no attributes at all
    plain: bool,
    /// secondaries are compared from the end (French)
    reverse: bool,
    order: [Entry; 256],
    upper: [u8; 256],
    lower: [u8; 256],
    /// the character, and the second of the two it stands for
    expansions: Vec<(u8, u8)>,
    pairs: Vec<([u8; 2], Entry)>,
}

fn table(line: &'static str) -> Option<Table> {
    let f: Vec<&'static str> = line.split(' ').collect();
    let bytes = |t: &str| -> Option<Vec<u8>> {
        let t = t.trim_end_matches('.');
        (0..t.len() / 2).map(|i| u8::from_str_radix(t.get(2 * i..2 * i + 2)?, 16).ok()).collect()
    };
    let entry = |b: &[u8]| Entry {
        primary: b[0],
        secondary: b[1],
        tertiary: b[2] & 7,
        expand: b[2] & 0x40 != 0,
        compress: b[2] & 0x80 != 0,
    };
    let [name, family, reverse, order, upper, lower, expansions, pairs] = f[..] else { return None };
    let order: Vec<Entry> = bytes(order)?.chunks_exact(3).map(entry).collect();
    Some(Table {
        name,
        plain: family == "1",
        reverse: reverse == "1",
        order: order.try_into().ok()?,
        upper: bytes(upper)?.try_into().ok()?,
        lower: bytes(lower)?.try_into().ok()?,
        expansions: bytes(expansions)?.chunks_exact(2).map(|c| (c[0], c[1])).collect(),
        pairs: bytes(pairs)?.chunks_exact(5).map(|c| ([c[0], c[1]], entry(&c[2..]))).collect(),
    })
}

fn tables() -> &'static HashMap<&'static str, Table> {
    static READ: OnceLock<HashMap<&'static str, Table>> = OnceLock::new();
    READ.get_or_init(|| TABLES.lines().filter_map(table).map(|t| (t.name, t)).collect())
}

/// A table with the attributes of one collation (`TextTypeImpl`).
pub struct Narrow {
    name: &'static str,
    charset: u8,
    attributes: i64,
    specific: String,
    table: &'static Table,
    /// TEXTTYPE_reverse_secondary, ignore_specials, secondary_insensitive,
    /// tertiary_insensitive, specials_first, disable_compressions,
    /// disable_expansions
    reverse: bool,
    no_specials: bool,
    no_secondary: bool,
    no_tertiary: bool,
    specials_first: bool,
    no_pairs: bool,
    no_expansions: bool,
    /// what a primary is raised by where specials come first
    special_sum: i32,
    letter_sum: i32,
    /// the byte that stands for all a pattern cannot tell from this one
    /// (`LC_NARROW_canonical`), where the collation folds at all
    canonical: Option<[u8; 256]>,
    /// bytes of key a byte of text may take
    weight: u32,
}

/// What `get_coltab_entry` keeps between two calls.
struct Scan<'a> {
    rest: &'a [u8],
    waiting: Option<Entry>,
    special: bool,
}

impl Narrow {
    /// None for attributes the driver does not accept, and for a collation
    /// whose sort key says more than its equality (MULTI-LEVEL=1 over a
    /// folding one), which is not keyed here.
    fn new(name: &str, charset: u8, attributes: i64, specific: &str) -> Option<Narrow> {
        let (n, levels) = Narrow::made(name, charset, attributes, specific)?;
        (!(levels && attributes & 6 != 0)).then_some(n)
    }

    /// The one the driver makes, and whether MULTI-LEVEL is asked for.
    fn made(name: &str, charset: u8, attributes: i64, specific: &str) -> Option<(Narrow, bool)> {
        let table = tables().get(name)?;
        let (mut no_pairs, mut no_expansions, mut first, mut levels) = (false, false, false, false);
        for (key, value) in crate::ddl::parse_specific_attributes(specific)? {
            let on = match value.as_str() {
                "0" => false,
                "1" => true,
                _ => return None,
            };
            match key.as_str() {
                "DISABLE-COMPRESSIONS" => no_pairs = on,
                "DISABLE-EXPANSIONS" => no_expansions = on,
                "SPECIALS-FIRST" => first = on,
                "MULTI-LEVEL" => levels = on,
                _ => return None,
            }
        }
        let (ci, ai) = (attributes & 2 != 0, attributes & 4 != 0);
        if table.plain && (ci || ai || !specific.is_empty()) {
            return None;
        }
        let special = |e: &Entry| e.expand && e.compress;
        let letter = |e: &Entry| !(e.expand && !no_expansions || e.compress && !no_pairs);
        let most_special = table.order.iter().filter(|e| special(e)).map(|e| e.primary as i32).max().unwrap_or(0);
        let pairs = table.pairs.iter().filter(|_| !no_pairs).map(|p| p.1.primary as i32);
        let letters = table.order.iter().filter(|e| !special(e) && letter(e)).map(|e| e.primary as i32);
        let weights: Vec<i32> = pairs.chain(letters).collect();
        let (least, most) = (*weights.iter().min()?, *weights.iter().max()?);
        let room = most_special > 0 && most + most_special - 1 <= 255;
        if specific.contains("SPECIALS-FIRST") && !room {
            return None;
        }
        let mut n = Narrow {
            name: table.name,
            charset,
            attributes,
            specific: specific.to_string(),
            table,
            reverse: table.reverse,
            no_specials: ci || ai || table.plain && table.reverse,
            no_secondary: ai,
            no_tertiary: ci,
            specials_first: first,
            no_pairs,
            no_expansions,
            special_sum: if first { least - 1 } else { 0 },
            letter_sum: if first { most_special - 1 } else { 0 },
            canonical: None,
            weight: 0,
        };
        if ci || ai {
            let (specials, letters) = if room { (least - 1, most_special - 1) } else { (0, 0) };
            let code = |b: usize| {
                let e = &table.order[b];
                let primary = e.primary as i32 + if special(e) { specials } else { letters };
                match (ai, ci) {
                    (true, true) => primary & 0xFF,
                    (false, _) => primary << 8 | e.secondary as i32,
                    _ => primary << 8 | e.tertiary as i32,
                }
            };
            // (what means something in a pattern stands for its class)
            let marks = (0..128usize).filter(|b| (*b as u8).is_ascii_punctuation());
            let by_rank: Vec<usize> = [b'%', b'_'].map(usize::from).into_iter().chain(marks).chain(0..256).collect();
            let mut of: HashMap<i32, u8> = HashMap::new();
            for b in by_rank {
                of.entry(code(b)).or_insert(b as u8);
            }
            n.canonical = Some(std::array::from_fn(|b| of[&code(b)]));
        }
        let second = table.order.iter().any(|e| e.secondary != 0) && !(ai && !levels);
        let third = table.order.iter().any(|e| e.tertiary != 0) && !(ci && !levels);
        n.weight = 1 + second as u32 + third as u32;
        Some((n, levels))
    }

    fn special(&self, e: &Entry) -> bool {
        e.expand && e.compress
    }

    fn second_of(&self, b: u8) -> Entry {
        let c = self.table.expansions.iter().find(|x| x.0 == b).map_or(0, |x| x.1);
        self.table.order[c as usize]
    }

    fn pair(&self, at: &[u8]) -> Option<Entry> {
        let two = at.get(..2)?;
        self.table.pairs.iter().find(|p| p.0 == two).map(|p| p.1)
    }

    fn trimmed<'a>(&self, text: &'a [u8]) -> &'a [u8] {
        let end = if self.attributes & 1 != 0 { text.iter().rposition(|b| *b != b' ').map_or(0, |p| p + 1) } else { text.len() };
        &text[..end]
    }

    /// `LC_NARROW_string_to_key`; `partial` is INTL_KEY_PARTIAL, what every
    /// string that starts with this one begins its key with.
    pub fn key(&self, text: &[u8], partial: bool) -> Vec<u8> {
        self.key_of(text, partial, false)
    }

    /// A key of what [Narrow::compare] answers. The engine's own says less
    /// where nothing but an expansion tells two strings apart: under
    /// DE_DE, folding case and accent, 'ß' and 'ss' have one key (and are
    /// one value to a sort and to an index) and are not equal.
    pub fn compare_key(&self, text: &[u8]) -> Vec<u8> {
        self.key_of(text, false, true)
    }

    fn key_of(&self, text: &[u8], partial: bool, compares: bool) -> Vec<u8> {
        let text = self.trimmed(text);
        let mut waits = Vec::new();
        let mut first: Vec<u8> = Vec::with_capacity(text.len() * 2);
        let (mut second, mut third, mut specials) = (Vec::new(), Vec::new(), Vec::new());
        let mut put = |e: &Entry, sum: i32, waiting: bool| {
            if e.primary != 0 {
                first.push((e.primary as i32 + sum) as u8);
            }
            if e.secondary != 0 {
                second.push(e.secondary);
            }
            if e.tertiary != 0 {
                third.push(e.tertiary);
            }
            if compares {
                waits.push(1 + waiting as u8);
            }
        };
        let mut i = 0;
        while i < text.len() {
            let b = text[i];
            let e = &self.table.order[b as usize];
            if self.special(e) {
                if self.specials_first {
                    put(e, self.special_sum, false);
                } else if e.primary != 0 && !self.no_specials {
                    specials.extend([(i + 1) as u8, e.primary]);
                }
            } else if !(e.expand && !self.no_expansions || e.compress && !self.no_pairs) {
                put(e, self.letter_sum, false);
            } else if e.expand {
                put(e, self.letter_sum, true);
                put(&self.second_of(b), self.letter_sum, false);
            } else {
                let more = i + 1 < text.len();
                let pair = self.pair(&text[i..]);
                // (the first half of a pair may yet begin one)
                if !partial || more {
                    put(&pair.unwrap_or(*e), self.letter_sum, false);
                }
                i += pair.is_some() as usize;
            }
            i += 1;
        }
        if partial {
            return first;
        }
        if !self.no_secondary {
            if self.reverse {
                second.reverse();
            }
            first.extend(second);
        }
        if !self.no_tertiary {
            first.extend(third);
        }
        first.extend(waits);
        if !specials.is_empty() {
            first.push(0);
            first.extend(specials);
        }
        first
    }

    fn next(&self, s: &mut Scan) -> Option<(Entry, i32)> {
        if let Some(e) = s.waiting.take() {
            s.rest = &s.rest[1..];
            return Some((e, self.letter_sum));
        }
        while let Some(&b) = s.rest.first() {
            let e = self.table.order[b as usize];
            if self.special(&e) {
                s.rest = &s.rest[1..];
                if self.specials_first {
                    return Some((e, self.special_sum));
                }
                s.special = true;
                continue;
            }
            if e.expand && !self.no_expansions {
                s.waiting = Some(self.second_of(b));
                return Some((e, self.letter_sum));
            }
            let pair = if e.compress && !self.no_pairs { self.pair(s.rest) } else { None };
            s.rest = &s.rest[1 + pair.is_some() as usize..];
            return Some((pair.unwrap_or(e), self.letter_sum));
        }
        None
    }

    /// `LC_NARROW_compare`: the first primary that differs; then the first
    /// secondary (in French the last), the first tertiary, which of the two
    /// has an expansion, and where the specials are.
    pub fn compare(&self, a: &[u8], b: &[u8]) -> core::cmp::Ordering {
        use core::cmp::Ordering::{Equal, Greater, Less};
        let (a, b) = (self.trimmed(a), self.trimmed(b));
        let scan = |rest| Scan { rest, waiting: None, special: false };
        let (mut x, mut y) = (scan(a), scan(b));
        let (mut second, mut third, mut fourth) = (Equal, Equal, Equal);
        loop {
            let ((p, ps), (q, qs)) = match (self.next(&mut x), self.next(&mut y)) {
                (Some(p), Some(q)) => (p, q),
                (Some(_), None) => return Greater,
                (None, Some(_)) => return Less,
                (None, None) => break,
            };
            let by = (p.primary as i32 + ps).cmp(&(q.primary as i32 + qs));
            if by != Equal {
                return by;
            }
            if !self.no_secondary && p.secondary != q.secondary {
                if self.reverse || second == Equal {
                    second = p.secondary.cmp(&q.secondary);
                }
            } else if !self.no_tertiary && p.tertiary != q.tertiary {
                if third == Equal {
                    third = p.tertiary.cmp(&q.tertiary);
                }
            } else if x.waiting.is_some() != y.waiting.is_some() && fourth == Equal {
                fourth = if x.waiting.is_some() { Greater } else { Less };
            }
        }
        let by = second.then(third).then(fourth);
        if by == Equal && (x.special || y.special) && !self.no_specials && !self.specials_first {
            return self.by_specials(a, b);
        }
        by
    }

    /// `special_scan`: one before the other's is less, and any is more than
    /// none.
    fn by_specials(&self, a: &[u8], b: &[u8]) -> core::cmp::Ordering {
        use core::cmp::Ordering::{Equal, Greater, Less};
        let marks = |t: &[u8]| -> Vec<(usize, u8)> {
            let all = t.iter().enumerate().map(|(i, b)| (i, self.table.order[*b as usize]));
            all.filter(|(_, e)| self.special(e)).map(|(i, e)| (i, e.primary)).collect()
        };
        let (a, b) = (marks(a), marks(b));
        for i in 0.. {
            match (a.get(i), b.get(i)) {
                (None, None) => break,
                (Some(_), None) => return Greater,
                (None, Some(_)) => return Less,
                (Some(x), Some(y)) if x != y => return x.cmp(y),
                _ => {}
            }
        }
        Equal
    }

    pub fn charset(&self) -> u8 {
        self.charset
    }

    pub fn folds(&self) -> bool {
        self.canonical.is_some()
    }

    pub fn ignores_accents(&self) -> bool {
        self.no_secondary
    }

    pub fn pads(&self) -> bool {
        self.attributes & 1 != 0
    }

    /// The value's bytes in the collation's set; None where it has a
    /// character the set has not.
    pub fn bytes(&self, text: &str) -> Option<Vec<u8>> {
        crate::intl::encode_text(self.charset, text).ok().flatten()
    }

    fn mapped(&self, text: &str, by: &[u8; 256]) -> String {
        let one = |c: char| -> Option<String> {
            match self.bytes(c.encode_utf8(&mut [0; 4]))?[..] {
                [b] => crate::intl::decode_text(self.charset, &[by[b as usize]]),
                _ => None,
            }
        };
        text.chars().map(|c| one(c).unwrap_or_else(|| c.to_string())).collect()
    }

    /// `UPPER` and `LOWER`, by the collation's own tables: `é` is `E` in
    /// `PXW_INTL`.
    pub fn cased(&self, text: &str, upper: bool) -> String {
        self.mapped(text, if upper { &self.table.upper } else { &self.table.lower })
    }

    /// What a pattern is matched over.
    pub fn canonical(&self, text: &str) -> String {
        match &self.canonical {
            Some(c) => self.mapped(text, c),
            None => text.to_string(),
        }
    }

    /// `LC_NARROW_key_length`
    pub fn key_length(&self, length: u32) -> u32 {
        let mut n = self.weight * length.max(2);
        if !self.table.expansions.is_empty() {
            n += (((length as f64 + 1.0).log10() + 2.0) as u32) * 4 * self.weight;
        }
        n
    }
}

/// Every collation made, by number: as many as distinct ones met.
const MAX: usize = 1024;
static RULES: [OnceLock<Narrow>; MAX] = [const { OnceLock::new() }; MAX];
static MADE: Mutex<usize> = Mutex::new(0);

pub fn rule(n: u16) -> &'static Narrow {
    RULES[n as usize].get().expect("a number [number] gave")
}

/// The number of a collation over one of the tables.
pub fn number(name: &str, charset: u8, attributes: i64, specific: &str) -> Option<u16> {
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let same = |r: &Narrow| r.name == name && r.charset == charset && r.attributes == attributes && r.specific == specific;
    if let Some(i) = (0..*made).find(|i| RULES[*i].get().is_some_and(same)) {
        return Some(i as u16);
    }
    if *made == MAX {
        return None;
    }
    let _ = RULES[*made].set(Narrow::new(name, charset, attributes, specific)?);
    *made += 1;
    Some(*made as u16 - 1)
}

/// Does the driver of a collation take these attributes? None when it has no
/// driver of this family.
pub fn valid(name: &str, attributes: i64, specific: &str) -> Option<bool> {
    tables().get(name).map(|_| Narrow::made(name, 0, attributes, specific).is_some())
}

/// The built-in ones, by ttype.
pub fn built_in(ttype: u16) -> Option<u16> {
    static BUILT_IN: OnceLock<HashMap<u16, u16>> = OnceLock::new();
    let all = BUILT_IN.get_or_init(|| {
        let of = |c: &crate::catalog_remaining::SysCollation| {
            let specific = c.specific.map_or(String::new(), |s| s.to_string());
            Some(((c.coll_id as u16) << 8 | c.cs_id as u16, number(c.name, c.cs_id as u8, c.attrs as i64, &specific)?))
        };
        crate::catalog_remaining::SYS_COLLATIONS.iter().filter(|c| c.coll_id != 0).filter_map(of).collect()
    });
    all.get(&ttype).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_is_read() {
        assert_eq!(tables().len(), TABLES.lines().count());
        // as many as the engine's list has, but for the two that are their
        // set's own order there
        let named = crate::catalog_remaining::SYS_COLLATIONS.iter().filter(|c| tables().contains_key(c.name)).count();
        assert_eq!(named, tables().len());
    }

    /// The order of the bytes of a key is the order of the strings.
    #[test]
    fn a_key_sorts_as_the_comparison() {
        for c in crate::catalog_remaining::SYS_COLLATIONS.iter().filter(|c| tables().contains_key(c.name)) {
            let n = rule(built_in((c.coll_id as u16) << 8 | c.cs_id as u16).unwrap());
            for a in 33..=255u8 {
                for b in [a.wrapping_add(1).max(33), b'e', b'S'] {
                    let (x, y) = ([b'c', a, b'h'], [b'c', b, b'h']);
                    assert_eq!(n.compare(&x, &y), n.compare_key(&x).cmp(&n.compare_key(&y)), "{} {a} {b}", c.name);
                    // (the engine's: the same, or one key for the two)
                    let by = n.key(&x, false).cmp(&n.key(&y, false));
                    assert!(by.is_eq() || by == n.compare(&x, &y), "{} {a} {b}", c.name);
                }
            }
            for pair in [[&b"\xDF"[..], b"ss"], [b"a\xDFb", b"assb"], [b"\xE6", b"ae"], [b"\xC6a", b"aea"]] {
                let [x, y] = pair;
                assert_eq!(n.compare(x, y), n.compare_key(x).cmp(&n.compare_key(y)), "{} {pair:?}", c.name);
            }
        }
    }

    fn pxw_intl() -> &'static Narrow {
        rule(built_in(0x0135).unwrap())
    }

    /// `SELECT S FROM K ORDER BY S` on the engine, and its keys' bytes.
    #[test]
    fn the_engines_order() {
        let want: [&[u8]; 16] = [
            b"a", b"\xE1", b"A", b"a-b", b"ab", b"aB", b"Ab", b"ab-", b"a\xE9", b"b", b"e", b"\xE9", b"ss", b"\xDF", b"st", b"z",
        ];
        let mut got = want;
        got.sort_by(|x, y| pxw_intl().compare(x, y));
        assert_eq!(got, want);
        got.sort_by_key(|x| pxw_intl().key(x, false));
        assert_eq!(got, want);
        assert_eq!(pxw_intl().compare(b"a ", b"a"), core::cmp::Ordering::Equal);
        assert_eq!(pxw_intl().key(b"a  ", false), pxw_intl().key(b"a", false));
        // primaries alone begin the key of all that starts with it
        assert!(pxw_intl().key(b"ab", true).starts_with(&pxw_intl().key(b"a", true)));
        assert_eq!(pxw_intl().key(b"\xDF", true).len(), 2);
    }

    /// UPPER takes the accent off, LOWER leaves it (UNICODE_VAL over the
    /// engine's).
    #[test]
    fn the_collations_own_case() {
        assert_eq!(pxw_intl().cased("éÿßƒa", true), "EYßƒA");
        assert_eq!(pxw_intl().cased("éÉßZ", false), "ééßz");
    }
}
