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

/// Is there anything for [guard_row] to do?
pub fn row_reads_like_sql(row: &[Value], descs: &[Descriptor]) -> bool {
    row.iter().zip(descs).any(|(v, d)| {
        (d.dtype, d.length) == (dtype::TEXT, NAME_WIDTH) && matches!(v, Value::Text(t) if reads_like_sql(t.trim_end()))
    })
}

/// A statement with its quoted names guarded; `None` where none needs it.
/// Literals and comments stay as they are.
pub fn guard_sql(sql: &str) -> Option<String> {
    if !sql.contains('"') {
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
                if i > 0 && matches!(b[i - 1], b'q' | b'Q') && alone(i - 1) && b.get(i + 1).is_some_and(u8::is_ascii) {
                    let close = match b[i + 1] {
                        b'{' => b'}',
                        b'(' => b')',
                        b'[' => b']',
                        b'<' => b'>',
                        c => c,
                    };
                    i = b[i + 2..].windows(2).position(|w| w == [close, b'\'']).map_or(b.len(), |n| i + n + 4);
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
    }
}
