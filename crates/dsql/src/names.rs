//! Names in BLR. A server hands this crate statements whose awkward quoted
//! names (`"No."`, `"a,b"`) are GUARDED - each ASCII character written as
//! U+F0000 plus itself, `fire_crab_ods::names` - and BLR has the name as
//! it is.

const BASE: u32 = 0xF_0000;

/// A guarded name, or a text with such names in it, as written outside; a
/// guarded quote inside a text with quotes of its own is a doubled one.
pub fn bare(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.as_bytes().windows(3).any(|w| w[0] == 0xF3 && w[1] == 0xB0 && w[2] < 0x82) {
        return std::borrow::Cow::Borrowed(text);
    }
    let sql = text.contains('"');
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let c = match (c as u32).checked_sub(BASE).filter(|n| *n < 128) {
            Some(n) => n as u8 as char,
            None => {
                out.push(c);
                continue;
            }
        };
        if c == '"' && sql {
            out.push(c);
        }
        out.push(c);
    }
    std::borrow::Cow::Owned(out)
}

/// The bytes a character of a statement took in the text the client sent.
pub fn width(c: char) -> u32 {
    match (c as u32).checked_sub(BASE) {
        Some(0x22) => 2,
        Some(0..=127) => 1,
        _ => c.len_utf8() as u32,
    }
}

/// A length byte and a name.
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

#[cfg(test)]
mod tests {
    use super::PutName;

    #[test]
    fn a_guarded_name_is_written_as_it_is() {
        let guarded: String = "a.\"".chars().map(|c| char::from_u32(super::BASE + c as u32).unwrap()).collect();
        let mut out = Vec::new();
        out.put_name(&guarded);
        out.put_name("ID");
        assert_eq!(out, b"\x03a.\"\x02ID");
        assert_eq!(super::bare(&format!("\"{guarded}\"")), "\"a.\"\"\"");
    }
}
