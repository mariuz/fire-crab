//! NAMES THAT READ LIKE SQL. A quoted identifier may hold anything -
//! `"No."`, `"Price (EUR)"`, `"Last, First"` - and a statement is taken
//! apart as text in a great many places, where that dot, bracket or comma
//! would be the statement's own. Such a name travels inside this process
//! GUARDED: each of its ASCII characters stands as a private-use character
//! of plane 15 ([BASE] + the character), so nothing in it is punctuation, a
//! keyword or a letter to fold. An ordinary name is its own guarded form.
//!
//! The rule for where: a statement is guarded as it arrives ([guard_sql]),
//! a catalog row's names as they are read ([guard_row]); a name is BARE
//! again in a catalog row, a stored source, BLR and whatever a client sees
//! ([bare]). Both are idempotent, and both cost a scan where there is
//! nothing to do.

use crate::format::{dtype, Value};
use crate::Descriptor;
use std::borrow::Cow;

/// U+F0000, the first of the characters a guarded name is written in.
const BASE: u32 = 0xF_0000;

/// Would this name be misread inside a statement's text? Any that is no
/// plain word would, somewhere (a mapping's `*` is no name).
fn reads_like_sql(name: &str) -> bool {
    name != "*" && name.bytes().any(|c| c.is_ascii() && !(c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$')))
}

/// The form a name (without its quotes) travels in.
pub fn guard(name: &str) -> Cow<'_, str> {
    if !reads_like_sql(name) {
        return Cow::Borrowed(name);
    }
    Cow::Owned(name.chars().map(guarded).collect())
}

fn guarded(c: char) -> char {
    if c.is_ascii() {
        char::from_u32(BASE + c as u32).unwrap_or(c)
    } else {
        c
    }
}

fn is_guarded(s: &str) -> bool {
    // U+F0000..U+F007F: F3 B0 80 xx and F3 B0 81 xx
    s.as_bytes().windows(3).any(|w| w[0] == 0xF3 && w[1] == 0xB0 && w[2] < 0x82)
}

/// Is this text plain ASCII as it was written, whatever its names?
pub fn plain_ascii(text: &str) -> bool {
    text.is_ascii() || text.chars().all(|c| c.is_ascii() || unguarded(c).is_some())
}

/// The ASCII character a guarded one stands for.
fn unguarded(c: char) -> Option<char> {
    (c as u32).checked_sub(BASE).filter(|n| *n < 128).map(|n| n as u8 as char)
}

/// How many bytes of the client's UTF-8 statement a character took: a
/// guarded quote was written twice.
pub fn written_width(c: char) -> usize {
    match unguarded(c) {
        Some('"') => 2,
        Some(_) => 1,
        None => c.len_utf8(),
    }
}

/// A name, or a text with names in it, as it is written outside. In a text
/// with quotes of its own a guarded quote is one inside quotes: doubled.
pub fn bare(text: &str) -> Cow<'_, str> {
    if !is_guarded(text) {
        return Cow::Borrowed(text);
    }
    let sql = text.contains('"');
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match unguarded(c) {
            Some(c) => {
                if c == '"' && sql {
                    out.push(c);
                }
                out.push(c);
            }
            None => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// [bare], of a string that is kept.
pub fn bare_string(text: String) -> String {
    match bare(&text) {
        Cow::Owned(t) => t,
        Cow::Borrowed(_) => text,
    }
}

/// [bare] of bytes on their way out; what is no UTF-8 holds no such name.
pub fn bare_bytes(bytes: &[u8]) -> Cow<'_, [u8]> {
    match std::str::from_utf8(bytes).map(bare) {
        Ok(Cow::Owned(t)) => Cow::Owned(t.into_bytes()),
        _ => Cow::Borrowed(bytes),
    }
}

/// The length byte and the name, as BLR has it.
pub trait PutName {
    fn put_name(&mut self, name: &str);
}

impl PutName for Vec<u8> {
    fn put_name(&mut self, name: &str) {
        let name = bare(name);
        self.push(name.len() as u8);
        self.extend_from_slice(name.as_bytes());
    }
}

/// The width of a name's column: CHAR(63) in UTF-8.
const NAME_WIDTH: u16 = 252;

/// The names of a row of the catalog, guarded - not its other texts (an
/// exception's message, an entry point).
pub fn guard_row(mut row: Vec<Value>, descs: &[Descriptor]) -> Vec<Value> {
    for (v, d) in row.iter_mut().zip(descs) {
        if let (Value::Text(t), dtype::TEXT, NAME_WIDTH) = (v, d.dtype, d.length) {
            // (a CHAR's padding is not the name's)
            if let Cow::Owned(g) = guard(t.trim_end()) {
                *t = g;
            }
        }
    }
    row
}

/// A catalog column and the names looked for in it, asked of a row's stored
/// bytes: most rows of a catalog are another object's, and decoding them is
/// what a walk of it costs.
pub struct NameKey<'a> {
    at: usize,
    /// where the name stands in the row; `None` where only the decoded row
    /// can tell (a name of other characters, a column that is no CHAR)
    bytes: Option<std::ops::Range<usize>>,
    names: &'a [&'a str],
}

impl<'a> NameKey<'a> {
    pub fn of(descs: &[Descriptor], at: usize, names: &'a [&'a str]) -> NameKey<'a> {
        let plain = |n: &&str| n.is_ascii() && !n.ends_with(|c: char| c.is_ascii_whitespace());
        let bytes = descs
            .get(at)
            .filter(|d| names.iter().all(plain) && d.dtype == dtype::TEXT && names.iter().all(|n| n.len() < d.length as usize))
            .map(|d| d.offset as usize..d.offset as usize + d.length as usize);
        NameKey { at, bytes, names }
    }

    /// False: the row's column holds none of the names.
    pub fn may_be(&self, image: &[u8]) -> bool {
        let Some(range) = &self.bytes else { return true };
        if image.get(self.at / 8).is_none_or(|b| b & (1 << (self.at % 8)) != 0) {
            return false; // NULL
        }
        let Some(field) = image.get(range.clone()) else { return true };
        self.names.iter().any(|n| field.starts_with(n.as_bytes()) && field[n.len()].is_ascii_whitespace())
    }
}

/// Is there anything for [guard_row] to do?
pub fn row_reads_like_sql(row: &[Value], descs: &[Descriptor]) -> bool {
    row.iter().zip(descs).any(|(v, d)| {
        (d.dtype, d.length) == (dtype::TEXT, NAME_WIDTH) && matches!(v, Value::Text(t) if reads_like_sql(t.trim_end()))
    })
}

/// The q-string whose quote is at `quote` (`q'{it's}'`): where its text is,
/// and the place after it. `None` where it never closes.
pub fn q_string(sql: &str, quote: usize) -> Option<(std::ops::Range<usize>, usize)> {
    let open = sql.get(quote + 1..)?.chars().next().filter(|c| !c.is_whitespace())?;
    let close = match open {
        '{' => '}',
        '(' => ')',
        '[' => ']',
        '<' => '>',
        c => c,
    };
    let start = quote + 1 + open.len_utf8();
    let end = start + sql[start..].find(&format!("{close}'"))?;
    Some((start..end, end + close.len_utf8() + 1))
}

/// A statement with its quoted names guarded, and the quotes inside a
/// q-string, which would end it where a statement is taken apart; `None`
/// where none needs it. Other literals and comments stay as they are.
pub fn guard_sql(sql: &str) -> Option<String> {
    if !sql.contains('"') && !sql.contains("q'") && !sql.contains("Q'") {
        return None;
    }
    let b = sql.as_bytes();
    let mut out = String::new();
    let (mut i, mut from) = (0, 0);
    while i < b.len() {
        match b[i] {
            b'\'' => {
                // q'{..}' ends at its own bracket
                let alone = |at: usize| at == 0 || !(b[at - 1].is_ascii_alphanumeric() || matches!(b[at - 1], b'_' | b'$'));
                if i > 0 && matches!(b[i - 1], b'q' | b'Q') && alone(i - 1) {
                    let Some((text, end)) = q_string(sql, i) else { break };
                    if sql[text.clone()].contains('\'') {
                        out.push_str(&sql[from..text.start]);
                        out.extend(sql[text.clone()].chars().map(|c| if c == '\'' { guarded(c) } else { c }));
                        from = text.end;
                    }
                    i = end;
                } else {
                    i = b[i + 1..].iter().position(|c| *c == b'\'').map_or(b.len(), |n| i + n + 2);
                }
            }
            b'-' if b.get(i + 1) == Some(&b'-') => {
                i = b[i..].iter().position(|c| *c == b'\n').map_or(b.len(), |n| i + n + 1);
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i = b[i + 2..].windows(2).position(|w| w == b"*/").map_or(b.len(), |n| i + n + 4);
            }
            b'"' => {
                let mut end = i + 1;
                loop {
                    match b[end..].iter().position(|c| *c == b'"') {
                        Some(n) if b.get(end + n + 1) == Some(&b'"') => end += n + 2,
                        Some(n) => {
                            end += n;
                            break;
                        }
                        None => return (!out.is_empty()).then(|| out + &sql[from..]),
                    }
                }
                let name = sql[i + 1..end].replace("\"\"", "\"");
                if let Cow::Owned(g) = guard(name.trim_end_matches(' ')) {
                    out.push_str(&sql[from..=i]);
                    out.push_str(&g);
                    from = end;
                }
                i = end + 1;
            }
            _ => i += 1,
        }
    }
    (from > 0).then(|| out + &sql[from..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_goes_out_as_it_came() {
        for n in ["No.", "a,b", "(", "a\"b'c", " a", "--", "/*", "Pr\u{e9}s (x)", "a join b on c", "?", "x:y", "My Table", "a-b"] {
            let g = guard(n);
            assert_ne!(g, n);
            assert!(!g.is_ascii());
            assert_eq!(guard(&g), g, "guarding twice is guarding once");
            assert_eq!(bare(&g), n);
        }
        for n in ["ID", "Mixed", "RDB$FIELDS", "Pr\u{e9}s", "*", ""] {
            assert_eq!(guard(n), n);
            assert_eq!(bare(n), n);
        }
    }

    #[test]
    fn only_names_of_a_statement_are_guarded() {
        assert_eq!(guard_sql("select 'a.b', \"ab\" from t"), None);
        assert_eq!(guard_sql("select 1.5 -- \"a.b\"\n/* \"a.b\" */, q'{\"a.b\"}' from t"), None);
        let sql = "select \"a.b\", 'x.y', t.\"c\"\"d\" /* \"e.f\" */ from \"g,h\" t";
        let g = guard_sql(sql).unwrap();
        assert!(g.contains("'x.y', t.\"") && g.contains("/* \"e.f\" */"));
        assert_eq!(g.matches('.').count(), 3);
        assert_eq!(bare(&g), sql);
        assert_eq!(guard_sql(&g), None);
        let sql = "select q'{it's}', Q'\u{394}a''b\u{394}', q'[x]', 'q''{y}' from t";
        let g = guard_sql(sql).unwrap();
        assert_eq!(g.matches('\'').count(), 10);
        assert_eq!(bare(&g), sql);
        assert_eq!(guard_sql(&g), None);
    }
}

#[cfg(test)]
mod name_key_tests {
    use super::*;

    fn row(name: Option<&str>) -> Vec<u8> {
        let mut image = vec![if name.is_none() { 2u8 } else { 0 }, 0, 0, 0];
        image.extend_from_slice(b"12345678");
        let mut field = name.unwrap_or("").as_bytes().to_vec();
        field.resize(NAME_WIDTH as usize, b' ');
        image.extend(field);
        image
    }

    #[test]
    fn a_row_is_passed_over_only_when_it_holds_none_of_the_names() {
        let d = |dtype, offset, length| Descriptor { dtype, offset, length, scale: 0, sub_type: 4, flags: 0 };
        let descs = [d(dtype::INT64, 4, 8), d(dtype::TEXT, 12, NAME_WIDTH)];
        let may = |names: &[&str], name| NameKey::of(&descs, 1, names).may_be(&row(name));
        assert!(may(&["T1"], Some("T1")));
        assert!(may(&["X", "T1"], Some("T1")));
        assert!(may(&["a b"], Some("a b")));
        assert!(!may(&["T1"], Some("T10")));
        assert!(!may(&["T10"], Some("T1")));
        assert!(!may(&["T1"], Some("t1")));
        assert!(!may(&["T1"], None));
        assert!(!may(&[], Some("T1")));
        // (the decoded row tells)
        assert!(may(&["É"], Some("T1")));
    }
}
