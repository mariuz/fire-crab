//! `coll` - the narrow collation driver, converted from the engine's
//! own `src/intl/lc_narrow.cpp` with the PXW_INTL tables transcribed
//! (by script, not by hand) from `src/intl/collations/pw1252intl.h`.
//!
//! A COLLATION is not an ordering hint: it is a KEY FUNCTION and a
//! COMPARE FUNCTION, and both live here exactly as the engine runs
//! them. `string_to_key` flattens a string into weight bytes that
//! collate bytewise - all the PRIMARY weights first (case and accents
//! erased: 'a', 'A' and 'á' share primary 80), then the SECONDARY
//! weights (lowercase 2 before uppercase 7, each accent its own), then
//! - after a 0x00 marker - any SPECIALS as (position, weight) pairs.
//! `compare` is the streaming form with the engine's tiebreak chain:
//! first primary difference decides; else the FIRST secondary
//! difference, saved while the scan continues; else the expansion
//! quandary ('ß' against "ss": both spell primaries s,s - the side
//! whose 's' came out of an expansion loses, LDRV_TIEBREAK); else the
//! positional special scan. PXW_INTL itself: pad-space (trailing 0x20
//! stripped), 9 live expansions (ä Ä ö Ö ß þ Þ ü Ü), NO compressions,
//! no tertiary weights - and NO specials: its punctuation carries a
//! plain primary in place (probed live: 'a-b' < 'ab' because the
//! dash's 60 sorts before 'b''s 81 at position two, and the two are
//! NOT equal), so the special machinery here is the driver's, kept
//! faithful for the PXW tables that do use it.
//!
//! Every constant below is the engine's: FIRST_PRIMARY = 15 (1 tertiary
//! slot + 12 secondaries + gaps), and the table rows are (primary,
//! secondary, tertiary, is_expand, is_compress) per byte.

const PXW_INTL_ORDER: [(u8, u8, u8, u8, u8); 256] = [
    (15, 0, 0, 0, 0), (16, 0, 0, 0, 0), (17, 0, 0, 0, 0), (18, 0, 0, 0, 0),
    (19, 0, 0, 0, 0), (20, 0, 0, 0, 0), (21, 0, 0, 0, 0), (22, 0, 0, 0, 0),
    (23, 0, 0, 0, 0), (24, 0, 0, 0, 0), (25, 0, 0, 0, 0), (26, 0, 0, 0, 0),
    (27, 0, 0, 0, 0), (28, 0, 0, 0, 0), (29, 0, 0, 0, 0), (30, 0, 0, 0, 0),
    (31, 0, 0, 0, 0), (32, 0, 0, 0, 0), (33, 0, 0, 0, 0), (34, 0, 0, 0, 0),
    (35, 0, 0, 0, 0), (36, 0, 0, 0, 0), (37, 0, 0, 0, 0), (38, 0, 0, 0, 0),
    (39, 0, 0, 0, 0), (40, 0, 0, 0, 0), (41, 0, 0, 0, 0), (42, 0, 0, 0, 0),
    (43, 0, 0, 0, 0), (44, 0, 0, 0, 0), (45, 0, 0, 0, 0), (46, 0, 0, 0, 0),
    (47, 0, 0, 0, 0), (48, 0, 0, 0, 0), (49, 0, 0, 0, 0), (50, 0, 0, 0, 0),
    (51, 0, 0, 0, 0), (52, 0, 0, 0, 0), (53, 0, 0, 0, 0), (54, 0, 0, 0, 0),
    (55, 0, 0, 0, 0), (56, 0, 0, 0, 0), (57, 0, 0, 0, 0), (58, 0, 0, 0, 0),
    (59, 0, 0, 0, 0), (60, 0, 0, 0, 0), (61, 0, 0, 0, 0), (62, 0, 0, 0, 0),
    (63, 0, 0, 0, 0), (64, 0, 0, 0, 0), (65, 0, 0, 0, 0), (66, 0, 0, 0, 0),
    (67, 0, 0, 0, 0), (68, 0, 0, 0, 0), (69, 0, 0, 0, 0), (70, 0, 0, 0, 0),
    (71, 0, 0, 0, 0), (72, 0, 0, 0, 0), (73, 0, 0, 0, 0), (74, 0, 0, 0, 0),
    (75, 0, 0, 0, 0), (76, 0, 0, 0, 0), (77, 0, 0, 0, 0), (78, 0, 0, 0, 0),
    (79, 0, 0, 0, 0), (80, 7, 0, 0, 0), (81, 3, 0, 0, 0), (82, 4, 0, 0, 0),
    (83, 4, 0, 0, 0), (84, 7, 0, 0, 0), (85, 3, 0, 0, 0), (86, 3, 0, 0, 0),
    (87, 3, 0, 0, 0), (88, 7, 0, 0, 0), (89, 3, 0, 0, 0), (90, 3, 0, 0, 0),
    (91, 3, 0, 0, 0), (92, 3, 0, 0, 0), (93, 4, 0, 0, 0), (94, 8, 0, 0, 0),
    (95, 3, 0, 0, 0), (96, 3, 0, 0, 0), (97, 3, 0, 0, 0), (98, 3, 0, 0, 0),
    (99, 3, 0, 0, 0), (100, 6, 0, 0, 0), (101, 3, 0, 0, 0), (102, 3, 0, 0, 0),
    (103, 3, 0, 0, 0), (104, 5, 0, 0, 0), (105, 3, 0, 0, 0), (108, 0, 0, 0, 0),
    (109, 0, 0, 0, 0), (110, 0, 0, 0, 0), (111, 0, 0, 0, 0), (112, 0, 0, 0, 0),
    (113, 0, 0, 0, 0), (80, 2, 0, 0, 0), (81, 2, 0, 0, 0), (82, 2, 0, 0, 0),
    (83, 2, 0, 0, 0), (84, 2, 0, 0, 0), (85, 2, 0, 0, 0), (86, 2, 0, 0, 0),
    (87, 2, 0, 0, 0), (88, 2, 0, 0, 0), (89, 2, 0, 0, 0), (90, 2, 0, 0, 0),
    (91, 2, 0, 0, 0), (92, 2, 0, 0, 0), (93, 2, 0, 0, 0), (94, 2, 0, 0, 0),
    (95, 2, 0, 0, 0), (96, 2, 0, 0, 0), (97, 2, 0, 0, 0), (98, 2, 0, 0, 0),
    (99, 2, 0, 0, 0), (100, 2, 0, 0, 0), (101, 2, 0, 0, 0), (102, 2, 0, 0, 0),
    (103, 2, 0, 0, 0), (104, 2, 0, 0, 0), (105, 2, 0, 0, 0), (114, 0, 0, 0, 0),
    (115, 0, 0, 0, 0), (116, 0, 0, 0, 0), (117, 0, 0, 0, 0), (118, 0, 0, 0, 0),
    (121, 0, 0, 0, 0), (122, 0, 0, 0, 0), (123, 0, 0, 0, 0), (124, 0, 0, 0, 0),
    (125, 0, 0, 0, 0), (126, 0, 0, 0, 0), (127, 0, 0, 0, 0), (128, 0, 0, 0, 0),
    (129, 0, 0, 0, 0), (130, 0, 0, 0, 0), (131, 0, 0, 0, 0), (132, 0, 0, 0, 0),
    (133, 0, 0, 0, 0), (134, 0, 0, 0, 0), (135, 0, 0, 0, 0), (136, 0, 0, 0, 0),
    (137, 0, 0, 0, 0), (138, 0, 0, 0, 0), (139, 0, 0, 0, 0), (140, 0, 0, 0, 0),
    (141, 0, 0, 0, 0), (142, 0, 0, 0, 0), (143, 0, 0, 0, 0), (144, 0, 0, 0, 0),
    (145, 0, 0, 0, 0), (146, 0, 0, 0, 0), (147, 0, 0, 0, 0), (148, 0, 0, 0, 0),
    (149, 0, 0, 0, 0), (150, 0, 0, 0, 0), (151, 0, 0, 0, 0), (152, 0, 0, 0, 0),
    (153, 0, 0, 0, 0), (154, 0, 0, 0, 0), (155, 0, 0, 0, 0), (156, 0, 0, 0, 0),
    (157, 0, 0, 0, 0), (158, 0, 0, 0, 0), (159, 0, 0, 0, 0), (160, 0, 0, 0, 0),
    (161, 0, 0, 0, 0), (162, 0, 0, 0, 0), (163, 0, 0, 0, 0), (164, 0, 0, 0, 0),
    (165, 0, 0, 0, 0), (166, 0, 0, 0, 0), (167, 0, 0, 0, 0), (168, 0, 0, 0, 0),
    (169, 0, 0, 0, 0), (170, 0, 0, 0, 0), (171, 0, 0, 0, 0), (172, 0, 0, 0, 0),
    (173, 0, 0, 0, 0), (174, 0, 0, 0, 0), (175, 0, 0, 0, 0), (176, 0, 0, 0, 0),
    (177, 0, 0, 0, 0), (178, 0, 0, 0, 0), (179, 0, 0, 0, 0), (180, 0, 0, 0, 0),
    (181, 0, 0, 0, 0), (182, 0, 0, 0, 0), (183, 0, 0, 0, 0), (184, 0, 0, 0, 0),
    (80, 9, 0, 0, 0), (80, 8, 0, 0, 0), (80, 10, 0, 0, 0), (80, 11, 0, 0, 0),
    (80, 12, 0, 1, 0), (107, 0, 0, 0, 0), (120, 0, 0, 0, 0), (82, 5, 0, 0, 0),
    (84, 10, 0, 0, 0), (84, 9, 0, 0, 0), (84, 11, 0, 0, 0), (84, 8, 0, 0, 0),
    (88, 10, 0, 0, 0), (88, 9, 0, 0, 0), (88, 11, 0, 0, 0), (88, 8, 0, 0, 0),
    (83, 5, 0, 0, 0), (93, 5, 0, 0, 0), (94, 10, 0, 0, 0), (94, 9, 0, 0, 0),
    (94, 11, 0, 0, 0), (94, 12, 0, 0, 0), (94, 14, 0, 1, 0), (185, 0, 0, 0, 0),
    (94, 13, 0, 0, 0), (100, 8, 0, 0, 0), (100, 7, 0, 0, 0), (100, 9, 0, 0, 0),
    (100, 10, 0, 1, 0), (104, 6, 0, 0, 0), (99, 4, 0, 1, 0), (98, 4, 0, 1, 0),
    (80, 4, 0, 0, 0), (80, 3, 0, 0, 0), (80, 5, 0, 0, 0), (80, 6, 0, 0, 0),
    (80, 12, 0, 1, 0), (106, 0, 0, 0, 0), (119, 0, 0, 0, 0), (82, 3, 0, 0, 0),
    (84, 5, 0, 0, 0), (84, 4, 0, 0, 0), (84, 6, 0, 0, 0), (84, 3, 0, 0, 0),
    (88, 5, 0, 0, 0), (88, 4, 0, 0, 0), (88, 6, 0, 0, 0), (88, 3, 0, 0, 0),
    (83, 3, 0, 0, 0), (93, 3, 0, 0, 0), (94, 4, 0, 0, 0), (94, 3, 0, 0, 0),
    (94, 5, 0, 0, 0), (94, 6, 0, 0, 0), (94, 14, 0, 1, 0), (186, 0, 0, 0, 0),
    (94, 7, 0, 0, 0), (100, 4, 0, 0, 0), (100, 3, 0, 0, 0), (100, 5, 0, 0, 0),
    (100, 10, 0, 1, 0), (104, 4, 0, 0, 0), (99, 4, 0, 1, 0), (104, 3, 0, 0, 0),
];

const PXW_INTL_EXPAND: [(u8, u8, u8); 11] = [(228, 97, 101), (196, 65, 69), (246, 111, 101), (214, 79, 69), (223, 115, 115), (254, 116, 104), (222, 84, 72), (252, 117, 101), (220, 85, 69), (198, 65, 69), (230, 97, 101)];


/// The on-wire ttype for `WIN1252 COLLATE PXW_INTL`: collation 1 in the
/// high byte, charset 53 in the low (probed off a live descriptor).
pub const TTYPE_PXW_INTL: u16 = 0x0135;

/// Can this server reproduce the ORDER and the EQUALITY the collation
/// in this ttype defines?
///
/// A charset's DEFAULT collation (id 0 - `UCS_BASIC` for UTF8,
/// `WIN1252` for WIN1252, and so on) orders by the stored bytes, which
/// is what every plain comparison here already does. `PXW_INTL` is the
/// one real collation converted (the key builder above). Everything
/// else is ICU-backed in the engine - `UNICODE`, `UNICODE_CI`,
/// `UNICODE_CI_AI`, the language-specific WIN1252/ISO8859 collations -
/// and its order is the Unicode Collation Algorithm's:
/// `'apple' < 'Ápple' < 'banana'` under UNICODE where the bytes say
/// otherwise, and `'apple' = 'APPLE'` under UNICODE_CI where the bytes
/// say they differ. The THREE ROOT ones over UTF8 are answered from
/// the UCA itself ([icu_key], [icu_strength_of_ttype]); a
/// language-tailored one, and every ICU collation over a narrow
/// charset, still has no table here.
///
/// A caller that ORDERS, GROUPS, DEDUPLICATES or COMPARES text asks
/// this first and REFUSES when the answer is false. Answering by bytes
/// would be a wrong answer with no sign of it - the rows come back in
/// the wrong order, or a row is missing from a filter - and this file's
/// rule is that a refusal is better than a guess.
pub fn keyable_ttype(ttype: u16) -> bool {
    crate::intl::collation_id(ttype as i16) == 0 || ttype == TTYPE_PXW_INTL || ttype == TTYPE_UCS_BASIC
}

/// UTF8's `UCS_BASIC` (collation 1): code-point order with trailing blanks
/// TRIMMED - 'a' = 'a ' < 'a<TAB>' - which is the plain value comparison
/// here, where UTF8's default pads with blanks instead (measured on 2196)
pub const TTYPE_UCS_BASIC: u16 = 0x0104;

fn expand_of(b: u8) -> (u8, u8) {
    for &(c, e1, e2) in PXW_INTL_EXPAND.iter() {
        if c == b {
            return (e1, e2);
        }
    }
    (b, 0)
}

/// `LC_NARROW_string_to_key` for PXW_INTL. `partial` is the engine's
/// INTL_KEY_PARTIAL - primaries only, what a STARTING WITH range and an
/// index prefix probe use; the full key (INTL_KEY_SORT/UNIQUE - the
/// same bytes for this family) appends secondaries and the special
/// trailer.
pub fn pxw_intl_key(bytes: &[u8], partial: bool) -> Vec<u8> {
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == 0x20 {
        end -= 1; // texttype_pad_option: trailing blanks are not keyed
    }
    let inp = &bytes[..end];
    let mut prim = Vec::with_capacity(inp.len());
    let mut sec: Vec<u8> = Vec::new();
    let mut spec: Vec<u8> = Vec::new();
    for (i, &b) in inp.iter().enumerate() {
        let (p, s, _t, ex, co) = PXW_INTL_ORDER[b as usize];
        if ex == 1 && co == 1 {
            // a SPECIAL: no weight in place - position and weight in
            // the trailer (specials_first is off for PXW_INTL)
            spec.push((i + 1) as u8);
            spec.push(p);
        } else if ex == 1 {
            // an expansion emits TWO entries: the char's own (an 's'
            // with the expansion's secondary) then ExpCh2's
            let (_e1, e2) = expand_of(b);
            if p != 0 {
                prim.push(p);
            }
            if s != 0 {
                sec.push(s);
            }
            let (p2, s2, _, _, _) = PXW_INTL_ORDER[e2 as usize];
            if p2 != 0 {
                prim.push(p2);
            }
            if s2 != 0 {
                sec.push(s2);
            }
        } else {
            // plain (PXW_INTL has no compressions; a lone IsCompress
            // would fall through to its own entry exactly like this)
            if p != 0 {
                prim.push(p);
            }
            if s != 0 {
                sec.push(s);
            }
        }
    }
    if partial {
        return prim;
    }
    let mut out = prim;
    out.extend_from_slice(&sec);
    if !spec.is_empty() {
        out.push(0);
        out.extend_from_slice(&spec);
    }
    out
}

/// One collation element from the stream - `get_coltab_entry`.
/// Advances past specials (flagging them), holds an expansion's second
/// element as `waiting`, and reports whether THIS element came with a
/// waiting one (the quandary flag).
struct ColStream<'a> {
    inp: &'a [u8],
    pos: usize,
    waiting: Option<u8>,
    have_special: bool,
}

impl<'a> ColStream<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        let mut end = bytes.len();
        while end > 0 && bytes[end - 1] == 0x20 {
            end -= 1;
        }
        ColStream { inp: &bytes[..end], pos: 0, waiting: None, have_special: false }
    }

    /// (primary, secondary, this-side-has-waiting) or None at end.
    fn next(&mut self) -> Option<(u8, u8, bool)> {
        if let Some(w) = self.waiting.take() {
            self.pos += 1; // now step past the expansion char itself
            let (p, s, _, _, _) = PXW_INTL_ORDER[w as usize];
            return Some((p, s, false));
        }
        while self.pos < self.inp.len() {
            let b = self.inp[self.pos];
            let (p, s, _t, ex, co) = PXW_INTL_ORDER[b as usize];
            if ex == 1 && co == 1 {
                self.pos += 1;
                self.have_special = true;
                continue;
            }
            if ex == 1 {
                let (_e1, e2) = expand_of(b);
                // the char's own entry now, ExpCh2's next call; the
                // position advances when the waiting one is served
                self.waiting = Some(e2);
                return Some((p, s, true));
            }
            self.pos += 1;
            return Some((p, s, false));
        }
        None
    }
}

/// `LC_NARROW_compare` for PXW_INTL: the engine's tiebreak chain.
pub fn pxw_intl_compare(a: &[u8], b: &[u8]) -> core::cmp::Ordering {
    use core::cmp::Ordering;
    let mut sa = ColStream::new(a);
    let mut sb = ColStream::new(b);
    let mut save_secondary = 0i32;
    let mut save_quandary = 0i32;
    loop {
        let ea = sa.next();
        let eb = sb.next();
        match (ea, eb) {
            (Some((pa, seca, wa)), Some((pb, secb, wb))) => {
                if pa != pb {
                    return (pa as i32).cmp(&(pb as i32));
                }
                if seca != secb {
                    if save_secondary == 0 {
                        save_secondary = seca as i32 - secb as i32;
                    }
                } else if wa != wb && save_quandary == 0 {
                    // expand_before is NOT set for LDRV_TIEBREAK: the
                    // side still owing an expansion element sorts AFTER
                    save_quandary = if wa { 1 } else { -1 };
                }
            }
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => {
                if save_secondary != 0 {
                    return save_secondary.cmp(&0);
                }
                if save_quandary != 0 {
                    return save_quandary.cmp(&0);
                }
                if sa.have_special || sb.have_special {
                    return special_scan(a, b);
                }
                return Ordering::Equal;
            }
        }
    }
}

/// The positional special compare: strings whose weights tie entirely
/// are ordered by WHERE their specials sit, then by the specials'
/// weights; a special beats its absence, an EARLIER special sorts
/// FIRST (`special_scan`, converted line for line).
fn special_scan(a: &[u8], b: &[u8]) -> core::cmp::Ordering {
    use core::cmp::Ordering;
    let trim = |x: &[u8]| {
        let mut end = x.len();
        while end > 0 && x[end - 1] == 0x20 {
            end -= 1;
        }
        end
    };
    let (mut i1, mut i2) = (0usize, 0usize);
    let (l1, l2) = (trim(a), trim(b));
    let (mut x1, mut x2) = (0usize, 0usize); // index1/index2
    loop {
        while i1 < l1 {
            let (_, _, _, ex, co) = PXW_INTL_ORDER[a[i1] as usize];
            if ex == 1 && co == 1 {
                break;
            }
            i1 += 1;
            x1 += 1;
        }
        while i2 < l2 {
            let (_, _, _, ex, co) = PXW_INTL_ORDER[b[i2] as usize];
            if ex == 1 && co == 1 {
                break;
            }
            i2 += 1;
            x2 += 1;
        }
        match (i1 < l1, i2 < l2) {
            (false, false) => return Ordering::Equal,
            (true, false) => return Ordering::Greater,
            (false, true) => return Ordering::Less,
            (true, true) => {}
        }
        if x1 != x2 {
            // the string whose special sits EARLIER sorts first
            return x1.cmp(&x2);
        }
        let p1 = PXW_INTL_ORDER[a[i1] as usize].0;
        let p2 = PXW_INTL_ORDER[b[i2] as usize].0;
        if p1 != p2 {
            return p1.cmp(&p2);
        }
        i1 += 1;
        i2 += 1;
        x1 += 1;
        x2 += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cmp::Ordering;

    // WIN1252 spellings of the probe strings
    const A_ACUTE: &[u8] = &[0xE1]; // á
    const E_ACUTE: &[u8] = &[0xE9]; // é
    const SHARP_S: &[u8] = &[0xDF]; // ß

    #[test]
    fn the_engines_order_probed_live() {
        // SELECT S FROM K ORDER BY S on the live engine answered:
        // a á A a-b ab aB Ab ab- aé b e é ss ß st z
        let want: Vec<&[u8]> = vec![
            b"a", A_ACUTE, b"A", b"a-b", b"ab", b"aB", b"Ab", b"ab-",
            &[0x61, 0xE9], b"b", b"e", E_ACUTE, b"ss", SHARP_S, b"st", b"z",
        ];
        let mut got = want.clone();
        got.sort_by(|x, y| pxw_intl_compare(x, y));
        assert_eq!(got, want, "compare disagrees with the engine's ORDER BY");
        // and the KEYS collate bytewise to the SAME order
        let mut by_key = want.clone();
        by_key.sort_by_key(|x| pxw_intl_key(x, false));
        assert_eq!(by_key, want, "keys disagree with the engine's ORDER BY");
    }

    #[test]
    fn pad_case_and_expansion_probes() {
        // 'a ' = 'a' (pad space), 'a' <> 'A' (secondary), probed
        assert_eq!(pxw_intl_compare(b"a ", b"a"), Ordering::Equal);
        assert_ne!(pxw_intl_compare(b"a", b"A"), Ordering::Equal);
        assert_eq!(pxw_intl_compare(b"a", b"A"), Ordering::Less);
        // ss < ß (the expansion quandary; probed), ß < st (primary)
        assert_eq!(pxw_intl_compare(b"ss", SHARP_S), Ordering::Less);
        assert_eq!(pxw_intl_compare(SHARP_S, b"st"), Ordering::Less);
        // 'a-b' <> 'ab': the dash is a WEIGHTED character in PXW_INTL
        // (no specials in this table at all), probed 'ne'
        assert_ne!(pxw_intl_compare(b"a-b", b"ab"), Ordering::Equal);
        assert_eq!(pxw_intl_compare(b"a-b", b"ab"), Ordering::Less);
    }

    #[test]
    fn keys_have_the_engines_shape() {
        // primaries first, then secondaries: 'a' and 'A' share the
        // primary and differ in the trailing secondary byte
        let ka = pxw_intl_key(b"a", false);
        let ku = pxw_intl_key(b"A", false);
        assert_eq!(ka.len(), 2);
        assert_eq!(ka[0], ku[0]);
        assert_ne!(ka[1], ku[1]);
        // the PARTIAL key is the primaries alone - what a STARTING
        // range probes - so 'ab' extends 'a' byte-for-byte
        let pa = pxw_intl_key(b"a", true);
        let pab = pxw_intl_key(b"ab", true);
        assert_eq!(pa.len(), 1);
        assert!(pab.starts_with(&pa));
        // 'ß' expands: two primaries from one byte
        assert_eq!(pxw_intl_key(SHARP_S, true).len(), 2);
        // trailing blanks are not keyed
        assert_eq!(pxw_intl_key(b"a  ", false), pxw_intl_key(b"a", false));
    }
}


const PXW_INTL_UPPER: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95,
    96, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
    80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191,
    192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207,
    208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223,
    65, 65, 65, 195, 196, 197, 198, 199, 69, 69, 69, 69, 73, 73, 73, 73,
    208, 209, 79, 79, 79, 213, 214, 247, 216, 85, 85, 85, 220, 89, 222, 89,
];

const PXW_INTL_LOWER: [u8; 256] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
    16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
    48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
    64, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 91, 92, 93, 94, 95,
    96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
    128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143,
    144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159,
    160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175,
    176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 215, 248, 249, 250, 251, 252, 253, 254, 223,
    224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
    240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255,
];

/// PXW_INTL's OWN case mapping - the collation's ToUpper/ToLower
/// conversion tables, transcribed by script from pw1252intl.h and
/// validated byte-for-byte against the live engine (UNICODE_VAL over
/// one-byte collated rows). This is the Paradox ACCENT-STRIPPING
/// convention: UPPER('é') is 'E' and UPPER('ÿ') is 'Y' where the
/// default collation answers 'É' and 'Ÿ'; 'ß' and 'ƒ' are untouched
/// (and unlike the default collation, NOTHING raises - the tables are
/// total). Byte in, byte out, in the WIN1252 codepage.
pub fn pxw_intl_case(b: u8, upper: bool) -> u8 {
    if upper {
        PXW_INTL_UPPER[b as usize]
    } else {
        PXW_INTL_LOWER[b as usize]
    }
}

#[cfg(test)]
mod case_tests {
    use super::*;

    #[test]
    fn the_paradox_accent_stripping_convention() {
        // probed live: UPPER strips the accent, LOWER keeps it
        assert_eq!(pxw_intl_case(0xE9, true), b'E'); // é -> E
        assert_eq!(pxw_intl_case(0xE9, false), 0xE9); // lower(é) = é
        assert_eq!(pxw_intl_case(0xC9, false), 0xE9); // lower(É) = é - only UPPER strips
        assert_eq!(pxw_intl_case(0xFF, true), b'Y'); // ÿ -> Y
        // ß and ƒ have no pairs here, and nothing raises
        assert_eq!(pxw_intl_case(0xDF, true), 0xDF);
        assert_eq!(pxw_intl_case(0x83, true), 0x83);
        // plain ASCII is plain case
        assert_eq!(pxw_intl_case(b'a', true), b'A');
        assert_eq!(pxw_intl_case(b'Z', false), b'z');
    }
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
/// Only UTF8 is claimed. A narrow charset (`WIN1252`, `ISO8859_1`)
/// carries its ICU collations too, but its values live in this
/// server's byte-carrier spelling and would have to be decoded to
/// real text before a UCA key means anything - a later slice, and a
/// refusal until then.
pub fn icu_strength_of_ttype(ttype: u16) -> Option<Strength> {
    if crate::intl::charset_id(ttype as i16) != crate::intl::CS_UTF8 {
        return None;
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

/// `INTL_string_to_key` for the ICU family: the UCA sort key, whose
/// MEMCMP order is the collation's order - the same contract
/// [pxw_intl_key] has, which is why every caller wraps both the same
/// way.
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
        2..=4 => TTYPE_UTF8_UNICODE,
        _ => ttype | SORT_FORM,
    }
}

/// Marks a ttype as the full-strength form of a user collation (whose ids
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
        // a narrow charset's ICU collation is not claimed
        assert_eq!(icu_strength_of_ttype(0x0235), None);
        assert_eq!(icu_strength_of_ttype(TTYPE_PXW_INTL), None);
        // ...and the sort ttype is UNICODE itself
        assert_eq!(icu_strength_of_ttype(TTYPE_UTF8_UNICODE), Some(Strength::Tertiary));
    }

    /// An ICU collation is NOT byte-keyable: grouping and deduplication
    /// still refuse (the surviving SPELLING of a merged group is the
    /// engine's unstable sort's pick - measured, unpinnable).
    #[test]
    fn icu_is_not_byte_keyable() {
        assert!(keyable_ttype(0x0004));
        assert!(keyable_ttype(TTYPE_PXW_INTL));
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
