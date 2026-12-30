//! Record formats: RDB$FORMATS descriptors and record-image decoding.
//!
//! A format is the array of `Ods::Descriptor`s (ods.h:1023, 12 bytes
//! each) describing one shape of a relation's records: dtype, scale,
//! length and the field's byte offset inside the unpacked record
//! image. User relations store their formats in RDB$FORMATS as a blob
//! (`u16 count` + descriptors — met.epp:1057-1064); system relations
//! do NOT (met.epp:1038), their formats are compiled into the engine
//! (relations.h/fields.h) — which is exactly the engine's own
//! bootstrap, mirrored here by [FORMATS_TABLE_FORMAT].
//!
//! The record image starts with the null bitmap — `FLAG_BYTES(count)`
//! bytes (val.h:42), bit N set = field N is NULL — and the stored
//! descriptor offsets already point past it.

use crate::data::{flags, RecordHeader};
use crate::pointer::relation_data_pages;
use crate::{u16_at, u32_at, u64_at, DataPage};

/// dtype constants, dsc_pub.h:45-67.
pub mod dtype {
    /// dtype_unknown - never a stored column's dtype; used for the
    /// SQL_NULL bind slot a `? IS NULL` predicate describes
    pub const UNKNOWN: u8 = 0;
    pub const TEXT: u8 = 1;
    pub const VARYING: u8 = 3;
    pub const SHORT: u8 = 8;
    pub const LONG: u8 = 9;
    pub const QUAD: u8 = 10;
    pub const REAL: u8 = 11;
    pub const DOUBLE: u8 = 12;
    pub const SQL_DATE: u8 = 14;
    pub const SQL_TIME: u8 = 15;
    pub const TIMESTAMP: u8 = 16;
    pub const BLOB: u8 = 17;
    /// an ARRAY column: the record holds the array blob's id (8 bytes,
    /// aligned like a long - align.h type_alignments[dtype_array]; dsc_pub.h dtype_array 18)
    pub const ARRAY: u8 = 18;
    pub const INT64: u8 = 19;
    pub const BOOLEAN: u8 = 21;
    pub const DEC64: u8 = 22;
    pub const DEC128: u8 = 23;
    pub const INT128: u8 = 24;
    pub const SQL_TIME_TZ: u8 = 25;
    pub const TIMESTAMP_TZ: u8 = 26;
    pub const EX_TIME_TZ: u8 = 27;
    pub const EX_TIMESTAMP_TZ: u8 = 28;
}

/// `Ods::Descriptor` (ods.h:1023): the on-disk field descriptor.
#[derive(Clone, Copy, Debug)]
pub struct Descriptor {
    pub dtype: u8,
    pub scale: i8,
    pub length: u16,
    pub sub_type: i16,
    pub flags: u16,
    pub offset: u32,
}

impl Descriptor {
    /// Decode one 12-byte descriptor (offsets pinned ods.h:1034-1039).
    pub fn decode(b: &[u8]) -> Option<Descriptor> {
        if b.len() < 12 {
            return None;
        }
        Some(Descriptor {
            dtype: b[0],
            scale: b[1] as i8,
            length: u16_at(b, 2),
            sub_type: u16_at(b, 4) as i16,
            flags: u16_at(b, 6),
            offset: u32_at(b, 8),
        })
    }
}

/// Parse an RDB$DESCRIPTOR format blob: `u16 count` then `count`
/// descriptors (met.epp:1057-1064). The trailing default-value section
/// is [parse_format_defaults] - it is NOT ignorable, and the comment
/// that used to say so here ("as are defaults by the engine's readers
/// of old rows") was wrong: the engine materialises those defaults for
/// every record stored before the field existed.
pub fn parse_format_blob(b: &[u8]) -> Option<Vec<Descriptor>> {
    if b.len() < 2 {
        return None;
    }
    let count = u16_at(b, 0) as usize;
    let mut descs = Vec::with_capacity(count);
    for i in 0..count {
        descs.push(Descriptor::decode(b.get(2 + i * 12..2 + i * 12 + 12)?)?);
    }
    Some(descs)
}

/// THE DEFAULTS A FORMAT CARRIES, for the fields a record older than it
/// does not have at all.
///
/// `ALTER TABLE T ADD B INTEGER DEFAULT 7 NOT NULL` rewrites NOT ONE
/// ROW. It mints a format, and it writes the default INTO that format
/// so every record still stored behind it reads 7 rather than NULL -
/// which is what a NOT NULL column added to a populated table has to
/// mean, since there is nowhere else the value could come from.
///
/// The section sits after the descriptors and describes itself:
///
/// ```text
///   u16 count, count * 12 descriptor bytes,      <- [parse_format_blob]
///   u16 default_count,
///   per default:  u16 field_index
///                 12 bytes of Descriptor         <- the DEFAULT's own
///                 descriptor.length bytes of value
/// ```
///
/// Measured, from an engine-built database (`ALTER TABLE MIN1 ADD B
/// INTEGER DEFAULT 7 NOT NULL` over a two-row table, format 2, the
/// whole 46-byte blob):
///
/// ```text
///   0200                          two fields
///   0900 0400 0000 0000 0400 0000   ID  LONG len 4 at offset 4
///   0900 0400 0000 0000 0800 0000   B   LONG len 4 at offset 8
///   0100                          ONE default
///   0100                            for field 1
///   0900 0400 0000 0000 0000 0000   its own descriptor: LONG len 4
///   0700 0000                       the value: 7
/// ```
///
/// THE DEFAULT'S DESCRIPTOR IS ITS OWN and need not match the field's:
/// a `VARCHAR(5) DEFAULT 'zz'` field is VARYING len 22 while its
/// default is TEXT len 2, so the value must be CONVERTED into the
/// field, never copied over it.
///
/// A NULLABLE `ADD C INTEGER DEFAULT 5` contributes NO entry - measured
/// on the same table, where the format carrying both B and C still says
/// `default_count = 1` - and the engine duly reads NULL for C on the old
/// rows. So the law is exactly "apply what the section lists", with no
/// NOT NULL special case anywhere.
pub fn parse_format_defaults(b: &[u8]) -> Vec<(usize, Value)> {
    let mut out = Vec::new();
    if b.len() < 2 {
        return out;
    }
    let count = u16_at(b, 0) as usize;
    let descs = parse_format_blob(b).unwrap_or_default();
    let mut at = 2 + count * 12;
    if b.len() < at + 2 {
        return out; // a format with no section at all
    }
    let defaults = u16_at(b, at) as usize;
    at += 2;
    for _ in 0..defaults {
        if b.len() < at + 14 {
            return out;
        }
        let field = u16_at(b, at) as usize;
        at += 2;
        let Some(desc) = Descriptor::decode(&b[at..at + 12]) else {
            return out;
        };
        at += 12;
        let len = desc.length as usize;
        let Some(bytes) = b.get(at..at + len) else {
            return out;
        };
        at += len;
        // decoded through [decode_field] rather than a second copy of
        // the type rules: the value is laid behind a zeroed null bitmap
        // so field 0 reads NOT NULL, and the descriptor is moved to sit
        // on top of it
        let head = flag_bytes(1);
        let mut image = vec![0u8; head];
        image.extend_from_slice(bytes);
        let mut d = desc;
        d.offset = head as u32;
        // A TEXT DEFAULT IS AS LONG AS ITS VALUE, and the CHAR rule
        // must not be applied to it: `VARCHAR(5) CHARACTER SET UTF8
        // DEFAULT 'zz'` stores its default as TEXT of TWO bytes, and
        // reading two bytes as a UTF8 CHAR column divides by four
        // bytes-per-character and yields the EMPTY STRING. The width
        // rule belongs to the FIELD, not to the default: a CHAR field's
        // default IS padded to the field's byte width (measured), so
        // there the division is right and here it is not. Decide by the
        // field's own dtype.
        let is_char_field = descs.get(field).map(|f| f.dtype) == Some(dtype::TEXT);
        let v = if d.dtype == dtype::TEXT && !is_char_field {
            let cs = crate::intl::charset_id(d.sub_type);
            let text = if crate::intl::byte_carrier(cs) {
                crate::intl::carrier_decode(bytes)
            } else {
                crate::intl::decode_text(cs, bytes)
                    .unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
            };
            Value::Text(text)
        } else {
            decode_field(&image, &d, 0)
        };
        out.push((field, v));
    }
    out
}

/// `FLAG_BYTES(n)` (val.h:42) with BITS_PER_LONG = 32: size of the
/// null bitmap at the start of the record image.
pub fn flag_bytes(count: usize) -> usize {
    ((count + 32) & !31) >> 3
}

/// The engine's hardcoded format for RDB$FORMATS itself (relation 8;
/// relations.h:180-184): RDB$RELATION_ID smallint, RDB$FORMAT
/// smallint, RDB$DESCRIPTOR blob. Offsets follow the engine's layout
/// rules: null bitmap (4 bytes for 3 fields), then aligned fields.
pub const REL_FORMATS: u16 = 8;
pub fn formats_table_format() -> Vec<Descriptor> {
    let d = |dtype, length, offset| Descriptor {
        dtype,
        scale: 0,
        length,
        sub_type: 0,
        flags: 0,
        offset,
    };
    vec![
        d(dtype::SHORT, 2, 4), // RDB$RELATION_ID
        d(dtype::SHORT, 2, 6), // RDB$FORMAT
        d(dtype::QUAD, 8, 8),  // RDB$DESCRIPTOR (blob id)
    ]
}

/// A decoded field value, rendered close to the engine's own text
/// conventions where that is cheap and exact.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Text(String),
    Int(i64),
    /// scaled exact numeric rendered with its decimals (raw, scale)
    Scaled(i64, i8),
    Double(f64),
    /// FLOAT (4-byte REAL). Kept apart from `Double` because the two
    /// PRINT differently - the engine renders a single at 8 significant
    /// digits and a double at 16 - and the stored width is the only
    /// thing that says which (1.5 is exactly representable either way)
    Float(f32),
    /// the RESULT of ROUND over an approximate value: the engine's evlRound
    /// builds an EXACT INT64 of scale -n (0 for n <= 0) while the describe
    /// keeps DOUBLE / FLOAT. It reads as a double wherever a double is
    /// consumed (arithmetic, comparison, a conditional, a UNION) and as
    /// the exact (raw, scale) where the runtime value shows through - a
    /// CAST to text, `||`, a store (`CAST(ROUND(dp, 2) AS VARCHAR)` is
    /// '2.68', measured). A NEGATIVE places count keeps a POSITIVE scale,
    /// rendered as the raw digits followed by that many zeros:
    /// `CAST(ROUND(45.7e0, -2) AS VARCHAR)` is '000', 145.045 gives '100'.
    Rounded(i64, i8),
    Bool(bool),
    /// SQL_DATE: days since the Modified Julian Day epoch (1858-11-17)
    Date(i32),
    /// SQL_TIME: units of 1/10000 second since midnight
    Time(u32),
    /// SQL_TIMESTAMP: (date days, time units) as above
    Timestamp(i32, u32),
    /// blob/quad id: (relation, record number)
    Blob(u16, u64),
    /// 128-bit exact numeric (raw value, scale) - NUMERIC/DECIMAL(38)
    Int128(i128, i8),
    /// DECFLOAT(16): the raw IEEE 754-2008 decimal64 bits (LE-loaded)
    DecFloat16(u64),
    /// DECFLOAT(34): the raw decimal128 bits (LE-loaded)
    DecFloat34(u128),
    /// TIME WITH TIME ZONE: (UTC time units, zone id)
    TimeTz(u32, u16),
    /// TIMESTAMP WITH TIME ZONE: (UTC date days, UTC time units, zone id)
    TimestampTz(i32, u32, u16),
    /// present but not yet decodable (time-zone types)
    Unsupported(&'static str),
    /// a POISON: an exact-numeric value that, presented through a newer
    /// format's scale, overflows the target. It flows through unread
    /// slots (a row a filter excludes never touches it) and RAISES
    /// `22003` only where it is CONSUMED - output, a comparison, an
    /// aggregate, a sort key - which is exactly where the engine raises
    /// (lazily, at presentation of a surviving row), never eagerly at
    /// decode. See [present_field].
    OutOfRange,
}

impl Value {
    pub fn render(&self) -> String {
        match self {
            Value::Null => "<null>".into(),
            Value::Text(s) => s.clone(),
            Value::Int(i) => i.to_string(),
            Value::Scaled(raw, scale) => render_scaled(*raw, *scale),
            Value::Double(d) => render_double(*d),
            Value::Float(f) => render_float(*f),
            Value::Rounded(raw, scale) if *scale > 0 => format!("{}{}", raw, "0".repeat(*scale as usize)),
            Value::Rounded(raw, scale) => render_scaled(*raw, *scale),
            // the engine's own text for a boolean (CVT, and what a CAST to
            // VARCHAR, LIKE, POSITION and SUBSTRING all see): upper case
            // THE ENGINE SPELLS A BOOLEAN IN CAPITALS EVERYWHERE it
            // renders one - `CAST(B AS VARCHAR(10))`, `B||'x'` and the
            // text a LIKE pattern is matched against are all TRUE/FALSE
            // - and this arm said "true" while SIX hand-written twins in
            // the wire crate said "TRUE".  The one that disagreed is the
            // one the pattern matcher uses, so `B LIKE 'T%'` answered
            // NOTHING where the engine answers the row: a silent wrong
            // answer, not a refusal.
            Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
            Value::Date(d) => render_date(*d),
            Value::Time(t) => render_time(*t),
            Value::Timestamp(d, t) => format!("{} {}", render_date(*d), render_time(*t)),
            Value::Blob(rel, num) => format!("<blob {}:{}>", rel, num),
            Value::Int128(v, scale) => render_scaled_i128(*v, *scale),
            // a NaN keeps its FORM in its text - `sNaN`, `-NaN` - which
            // the decoded value no longer carries (measured on 2182:
            // `MAXVALUE(<stored sNaN>, 1) || 'x'` is sNaNx)
            Value::DecFloat16(b) => match crate::decfloat::decode_dec64(*b) {
                crate::decfloat::Dec::Nan { neg, signaling, payload } => {
                    nan_text(neg, signaling, payload)
                }
                d => crate::decfloat::to_string(&d),
            },
            Value::DecFloat34(b) => match crate::decfloat::decode_dec128(*b) {
                crate::decfloat::Dec::Nan { neg, signaling, payload } => {
                    nan_text(neg, signaling, payload)
                }
                d => crate::decfloat::to_string(&d),
            },
            Value::TimeTz(t, zone) => render_time_tz(*t, *zone),
            Value::TimestampTz(d, t, zone) => render_timestamp_tz(*d, *t, *zone),
            Value::Unsupported(t) => format!("<{}>", t),
            Value::OutOfRange => "<out-of-range>".into(),
        }
    }
}

/// A DECFLOAT NaN's text by its form: `NaN`, `sNaN`, `-NaN`, `-sNaN`.
fn nan_text(neg: bool, signalling: bool, payload: u128) -> String {
    format!(
        "{}{}NaN{}",
        if neg { "-" } else { "" },
        if signalling { "s" } else { "" },
        if payload == 0 { String::new() } else { payload.to_string() }
    )
}

/// An approximate value as the engine prints it: 8 SIGNIFICANT digits for
/// a FLOAT and 16 for a DOUBLE (`render_double`),
/// trailing zeros kept, scientific outside the range where a fixed form
/// stays that precise - C's `%#.16g` (`dsc.cpp`'s double conversion),
/// probed against isql:
///
/// | value | text |
/// |---|---|
/// | 1.5 | `1.500000000000000` |
/// | 0 | `0.000000000000000` |
/// | 123456789.25 | `123456789.2500000` |
/// | 1e20 | `1.000000000000000e+20` |
/// | 1e-7 | `1.000000000000000e-07` |
///
/// Rust's `{}` prints the shortest round-tripping form (`1.5`), which is
/// a different string for the same number - and this text is what a CAST
/// to VARCHAR and a `||` concatenation both produce.
pub fn render_float(f: f32) -> String {
    render_approx(f as f64, 8)
}

/// See [render_float] - a DOUBLE carries 16.
pub fn render_double(d: f64) -> String {
    render_approx(d, 16)
}

fn render_approx(d: f64, p: i32) -> String {
    let P = p; // significant digits
    // THE ENGINE SPELLS A NON-FINITE DOUBLE IN LOWER CASE AND SHORT:
    // `nan`, `inf`, `-inf`.  Measured 2026-09-20 through CAST to VARCHAR
    // and to CHAR (where it pads to `inf       `), and it is NOT
    // cosmetic - `CAST(? AS VARCHAR(30)) = 'inf'` is 1 on the engine and
    // was 0 here, and `CHAR_LENGTH` of it is 3 and not 8.  The refuter
    // counted ELEVEN routers the text reaches, two of them row-mutating
    // (a stored VARCHAR column and a trigger's computed text).
    if d.is_nan() {
        return "nan".into();
    }
    if d.is_infinite() {
        return if d < 0.0 { "-inf".into() } else { "inf".into() };
    }
    if d == 0.0 {
        return format!("{:.*}", (P - 1) as usize, 0.0);
    }
    // the decimal exponent %g decides the form with - taken from the
    // ROUNDED value, so 9.9999...e-5 does not straddle the boundary
    let sci = format!("{:.*e}", (P - 1) as usize, d);
    let exp: i32 = sci.rsplit('e').next().and_then(|e| e.parse().ok()).unwrap_or(0);
    if exp < -4 || exp >= P {
        // Rust writes `1.5e20`; C writes `1.5e+20` with at least two
        // exponent digits
        let (mantissa, _) = sci.split_once('e').unwrap_or((sci.as_str(), "0"));
        let sign = if exp < 0 { '-' } else { '+' };
        return format!("{}e{}{:02}", mantissa, sign, exp.abs());
    }
    // (the point stays where no digit follows it: `1234567890123456.`)
    let places = (P - 1 - exp).max(0) as usize;
    format!("{:.*}{}", places, d, if places == 0 { "." } else { "" })
}

fn render_scaled(raw: i64, scale: i8) -> String {
    render_scaled_i128(raw as i128, scale)
}

fn render_scaled_i128(raw: i128, scale: i8) -> String {
    if scale >= 0 {
        // positive scale multiplies (rare). As TEXT - the digits and
        // then the zeros - because the product need not fit: i128::MAX at
        // scale 2 overflowed here (a panic in a debug build, a wrapped
        // number in a release one; found 2026-12-13 by fire-crab-cxx's
        // int128 cells against the engine's Int128::toString).
        // (zero too: the engine's text of 0 at scale 2 is `000`)
        return format!("{}{}", raw, "0".repeat(scale as usize));
    }
    let digits = (-scale) as usize;
    let sign = if raw < 0 { "-" } else { "" };
    let abs = raw.unsigned_abs();
    let pow = 10u128.pow(digits as u32);
    format!(
        "{}{}.{:0width$}",
        sign,
        abs / pow,
        abs % pow,
        width = digits
    )
}

/// Modified Julian Day epoch used by SQL_DATE: day 0 = 1858-11-17.
fn render_date(days: i32) -> String {
    // civil-from-days (Howard Hinnant's algorithm), shifted to the
    // Firebird epoch: 1858-11-17 is 40587 days before 1970-01-01.
    let z = days as i64 - 40587 + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{:04}-{:02}-{:02}", y, m, d)
}

/// SQL_TIME is in units of 1/10000 second.
fn render_time(t: u32) -> String {
    let s = t / 10_000;
    format!(
        "{:02}:{:02}:{:02}.{:04}",
        s / 3600,
        (s / 60) % 60,
        s % 60,
        t % 10_000
    )
}

/// One day in SQL_TIME units (1/10000 s).
const DAY_UNITS: i64 = 24 * 60 * 60 * 10_000;

/// TIME WITH TIME ZONE, as the engine prints it: the LOCAL time in the
/// value's zone, then the zone text. Convertible zones (offsets, GMT)
/// are exact; a named zone without tzdata rules is rendered VISIBLY
/// unconverted - never a silently wrong local time.
fn render_time_tz(utc: u32, zone: u16) -> String {
    // a region's TIME sits on the engine's base date (2020-01-01)
    match crate::tz::time_displacement(zone, utc) {
        Some(disp) => {
            let local = (utc as i64 + disp as i64 * 600_000).rem_euclid(DAY_UNITS);
            format!("{} {}", render_time(local as u32), crate::tz::zone_text(zone))
        }
        None => format!("<tz {} {}>", render_time(utc), crate::tz::zone_text(zone)),
    }
}

/// TIMESTAMP WITH TIME ZONE: local date and time (day carry applied),
/// then the zone text - same conversion policy as [render_time_tz].
fn render_timestamp_tz(date: i32, utc: u32, zone: u16) -> String {
    // the instant is known, so a named zone converts through its rules
    match crate::tz::displacement_at(zone, date, utc) {
        Some(disp) => {
            let t = utc as i64 + disp as i64 * 600_000;
            let local_date = date as i64 + t.div_euclid(DAY_UNITS);
            let local_time = t.rem_euclid(DAY_UNITS);
            format!(
                "{} {} {}",
                render_date(local_date as i32),
                render_time(local_time as u32),
                crate::tz::zone_text(zone)
            )
        }
        None => format!(
            "<tz {} {} {}>",
            render_date(date),
            render_time(utc),
            crate::tz::zone_text(zone)
        ),
    }
}

/// Decode one field from an unpacked record image.
/// The RAW bytes of a character field - what `decode_field` would turn
/// into a `Value::Text`, before any UTF-8 interpretation. Needed for
/// `CHARACTER SET OCTETS` columns, whose bytes are not text at all: the
/// security database's `PLG$VERIFIER` and `PLG$SALT` are binary, and
/// reading them as a lossy string silently replaces every byte above
/// 0x7F. Returns None for NULL, for a truncated image, or for a
/// non-character dtype.
pub fn field_bytes(image: &[u8], desc: &Descriptor, index: usize) -> Option<Vec<u8>> {
    if image
        .get(index / 8)
        .map(|b| b & (1 << (index % 8)) != 0)
        .unwrap_or(true)
    {
        return None; // NULL
    }
    let at = desc.offset as usize;
    let len = desc.length as usize;
    let f = image.get(at..at + len)?;
    match desc.dtype {
        dtype::TEXT => Some(f.to_vec()),
        dtype::VARYING => {
            let n = (u16_at(f, 0) as usize).min(len.saturating_sub(2));
            Some(f[2..2 + n].to_vec())
        }
        _ => None,
    }
}

pub fn decode_field(image: &[u8], desc: &Descriptor, index: usize) -> Value {
    if desc.offset >= KEY_OFFSET {
        return Value::Null; // ([key_descriptor]: the reader fills it)
    }
    // null bitmap: bit `index`, set = NULL
    if image
        .get(index / 8)
        .map(|b| b & (1 << (index % 8)) != 0)
        .unwrap_or(true)
    {
        return Value::Null;
    }
    let at = desc.offset as usize;
    let len = desc.length as usize;
    let Some(f) = image.get(at..at + len) else {
        return Value::Unsupported("truncated");
    };
    match desc.dtype {
        // A CHAR is stored blank-padded to its full BYTE length, and its
        // DECLARED width is in characters - twenty bytes for a UTF8
        // CHAR(5). Handing back all twenty is what made every CHAR value
        // in a UTF8 database wrong on the wire, on rows the ENGINE had
        // written; [crate::intl::fit_char] cuts it to the five the
        // engine returns. In a single-byte set the two are the same
        // number and this is the identity it always was.
        dtype::TEXT => {
            // A CHAR is blank-padded (0x20) to its full byte length, and
            // only the first char_len CHARACTERS are the value. Trim the
            // padding as BYTES before decoding, so a wide CHAR does not
            // UTF8-validate hundreds of trailing spaces: 0x20 is a
            // one-byte character that never appears inside a multibyte
            // sequence, so dropping trailing 0x20 bytes drops exactly the
            // trailing space characters, and `fit_char` pads back to
            // char_len - the engine's own output is padded too, so the
            // trim-then-pad is an identity on what it returns.
            let end = f.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1);
            // a TABLED single-byte set (WIN1252, ISO8859_1) decodes by
            // its codepage - a 0xE9 is 'é', not an invalid-UTF8 byte the
            // lossy read replaced (which destroyed the stored value:
            // OCTET_LENGTH counted the replacement's three bytes)
            let cs = crate::intl::charset_id(desc.sub_type);
            // a BYTE-CARRIER set (NONE/OCTETS/ASCII) decodes one char per
            // byte - lossless, where the lossy-UTF8 read destroyed the
            // high bytes of engine-written rows
            let text = if crate::intl::byte_carrier(cs) {
                crate::intl::carrier_decode(&f[..end])
            } else {
                crate::intl::decode_text(cs, &f[..end])
                    .unwrap_or_else(|| String::from_utf8_lossy(&f[..end]).into_owned())
            };
            Value::Text(crate::intl::fit_char(
                &text,
                crate::intl::char_length(desc.dtype, desc.length, desc.sub_type),
            ))
        }
        dtype::VARYING => {
            let n = (u16_at(f, 0) as usize).min(len.saturating_sub(2));
            let cs = crate::intl::charset_id(desc.sub_type);
            Value::Text(if crate::intl::byte_carrier(cs) {
                crate::intl::carrier_decode(&f[2..2 + n])
            } else {
                crate::intl::decode_text(cs, &f[2..2 + n])
                    .unwrap_or_else(|| String::from_utf8_lossy(&f[2..2 + n]).into_owned())
            })
        }
        dtype::SHORT => scaled_or_int(u16_at(f, 0) as i16 as i64, desc.scale),
        dtype::LONG => scaled_or_int(u32_at(f, 0) as i32 as i64, desc.scale),
        dtype::INT64 => scaled_or_int(u64_at(f, 0) as i64, desc.scale),
        dtype::REAL => Value::Float(f32::from_le_bytes([f[0], f[1], f[2], f[3]])),
        dtype::DOUBLE => Value::Double(f64::from_le_bytes(f[0..8].try_into().unwrap())),
        dtype::BOOLEAN => Value::Bool(f[0] != 0),
        dtype::SQL_DATE => Value::Date(u32_at(f, 0) as i32),
        dtype::SQL_TIME => Value::Time(u32_at(f, 0)),
        dtype::TIMESTAMP => Value::Timestamp(u32_at(f, 0) as i32, u32_at(f, 4)),
        dtype::BLOB | dtype::QUAD | dtype::ARRAY => {
            // bid (RecordNumber.h:63-71, little-endian branch):
            // u16 relation, u8 reserved, u8 number_up, u32 number
            let rel = u16_at(f, 0);
            let num = ((f[3] as u64) << 32) | u32_at(f, 4) as u64;
            Value::Blob(rel, num)
        }
        // TZ types store UTC + zone id (ISC_TIME_TZ/ISC_TIMESTAMP_TZ);
        // the EX variants append an offset the engine computes at bind
        // time - never stored, but decoded the same if ever seen
        dtype::SQL_TIME_TZ | dtype::EX_TIME_TZ => Value::TimeTz(u32_at(f, 0), u16_at(f, 4)),
        dtype::TIMESTAMP_TZ | dtype::EX_TIMESTAMP_TZ => {
            Value::TimestampTz(u32_at(f, 0) as i32, u32_at(f, 4), u16_at(f, 8))
        }
        dtype::INT128 => {
            Value::Int128(i128::from_le_bytes(f[0..16].try_into().unwrap()), desc.scale)
        }
        dtype::DEC64 => Value::DecFloat16(u64::from_le_bytes(f[0..8].try_into().unwrap())),
        dtype::DEC128 => Value::DecFloat34(u128::from_le_bytes(f[0..16].try_into().unwrap())),
        _ => Value::Unsupported("dtype?"),
    }
}

fn scaled_or_int(raw: i64, scale: i8) -> Value {
    if scale == 0 {
        Value::Int(raw)
    } else {
        Value::Scaled(raw, scale)
    }
}

/// Is this a dtype whose stored bytes are a MANTISSA and whose
/// descriptor carries the scale?
fn exact_int(t: u8) -> bool {
    matches!(t, dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::INT128)
}

/// Move a mantissa between decimal scales, rounding HALF AWAY FROM ZERO
/// where digits are lost - the engine's `CVT` rule. Measured against
/// Firebird 6, 2026-09-03, by ALTERing a populated `NUMERIC(9,2)` column
/// to `INTEGER` and reading the old rows back: `7.55` -> `8`,
/// `7.45` -> `7`, `7.50` -> `8`, `8.50` -> `9` (so not banker's),
/// `-7.50` -> `-8`, `-0.51` -> `-1`. `None` on an i128 overflow, which
/// the caller must not turn into a wrong number.
fn rescale_mantissa(raw: i128, from: i8, to: i8) -> Option<i128> {
    if from == to {
        return Some(raw);
    }
    let shift = from as i32 - to as i32;
    if shift > 0 {
        raw.checked_mul(10i128.checked_pow(shift as u32)?)
    } else {
        let pow = 10i128.checked_pow((-shift) as u32)?;
        let q = raw / pow;
        let r = raw % pow;
        Some(if 2 * r.unsigned_abs() >= pow as u128 { q + raw.signum() } else { q })
    }
}

/// RE-LAY A RECORD IMAGE stored under `old` into `new`'s layout -
/// `None` when some field cannot be carried, so a caller that must not
/// write a wrong value can refuse instead.
///
/// `ALTER TABLE T ALTER c TYPE ...` mints a format and rewrites NOT ONE
/// ROW, so a relation holds records of several shapes at once and the
/// bytes of an old one sit at that format's offsets, with that format's
/// width and that format's SCALE. A reader that lays them at the newest
/// format's offsets reads neighbouring bytes; one that keeps the offset
/// but takes the new scale reads the right mantissa as the wrong number.
/// The engine does neither: it reads each field through the record's own
/// format and `MOV_move`s it into the one it is presenting through
/// (jrd/vio.cpp).
///
/// MEASURED, 2026-09-03, on this server's own logical backup of an
/// engine-built file - `INTEGER` rows 700 and 7, `ALTER ... TYPE
/// BIGINT`, then two more rows - restored by the REAL `gbak -c` and read
/// by the ENGINE: the two pre-ALTER rows came back `0` and `0`, where
/// the engine's backup of the same file restores them as `700` and `7`.
/// The backup is what survives, so it is the worst place for this.
///
/// WHAT IT CARRIES: a field whose descriptor did not change (the bytes,
/// verbatim, which is what every same-format field is), and an exact
/// numeric whose width or SCALE changed (converted, [rescale_mantissa]).
/// WHAT IT REFUSES: a field the old format did not have at all (its
/// value lives in the newest format's stored DEFAULT section, which this
/// does not read), and any other descriptor change. `None`, never a
/// guess.
pub fn relay_image(image: &[u8], old: &[Descriptor], new: &[Descriptor]) -> Option<Vec<u8>> {
    let mut len = flag_bytes(new.len());
    for d in new.iter() {
        if d.offset != 0 {
            len = len.max(d.offset as usize + d.length as usize);
        }
    }
    let mut out = vec![0u8; len];
    for i in 0..new.len() {
        out[i / 8] |= 1 << (i % 8); // every field NULL until it is laid
    }
    for (fid, n) in new.iter().enumerate() {
        if n.offset == 0 {
            continue; // a computed field has no stored bytes
        }
        // A FIELD THE OLD FORMAT NEVER HAD: its value lives in the
        // NEWEST format's stored DEFAULT section, which this does not
        // read, so it refuses rather than laying a zero. Before that,
        // the caller wrote the bytes at this offset out of an image
        // that ends before it - measured 2026-09-03, `ALTER TABLE AC
        // ADD DFT INTEGER DEFAULT 99 NOT NULL` over a populated table:
        // the backup SUCCEEDED and the real `gbak -c` then refused each
        // pre-ALTER row with `validation error for column
        // "PUBLIC"."AC"."DFT", value "*** null ***"` / `warning --
        // record could not be restored`, so the restored database was
        // SHORT TWO ROWS and nothing said so. The engine's own backup
        // of the same file restores all three, with the format's `99`.
        let o = old.get(fid)?;
        if o.offset == 0 {
            continue;
        }
        if image.len() <= fid / 8 || image[fid / 8] & (1 << (fid % 8)) != 0 {
            continue; // NULL stays NULL
        }
        let (from, to, w) = (o.offset as usize, n.offset as usize, n.length as usize);
        if o.dtype == n.dtype && o.length == n.length && o.scale == n.scale {
            if image.len() < from + w {
                if std::env::var("FC_SRV_TRACE").is_ok() {
                    eprintln!("[relay] field {} short: image {} bytes, needs {}..{}", fid, image.len(), from, from + w);
                }
                return None;
            }
            out[to..to + w].copy_from_slice(&image[from..from + w]);
            out[fid / 8] &= !(1 << (fid % 8));
            continue;
        }
        if !exact_int(o.dtype) || !exact_int(n.dtype) {
            if std::env::var("FC_SRV_TRACE").is_ok() {
                let shape = |d: &[Descriptor]| d.iter().map(|x| (x.dtype, x.length, x.offset)).collect::<Vec<_>>();
                eprintln!("[relay] field {} changes shape: {:?} -> {:?}; old {:?} new {:?}", fid, (o.dtype, o.length, o.scale), (n.dtype, n.length, n.scale), shape(old), shape(new));
            }
            return None;
        }
        let v = match decode_field(image, o, fid) {
            Value::Int(x) => (x as i128, 0i8),
            Value::Scaled(x, sc) => (x as i128, sc),
            Value::Int128(x, sc) => (x, sc),
            _ => return None,
        };
        let m = rescale_mantissa(v.0, v.1, n.scale)?;
        let bytes = match n.dtype {
            dtype::SHORT => i16::try_from(m).ok()?.to_le_bytes().to_vec(),
            dtype::LONG => i32::try_from(m).ok()?.to_le_bytes().to_vec(),
            dtype::INT64 => i64::try_from(m).ok()?.to_le_bytes().to_vec(),
            _ => m.to_le_bytes().to_vec(),
        };
        if bytes.len() != w || out.len() < to + w {
            return None;
        }
        out[to..to + w].copy_from_slice(&bytes);
        out[fid / 8] &= !(1 << (fid % 8));
    }
    Some(out)
}

/// A RECORD IMAGE from its values - [decode_record] the other way: the
/// null-flag bytes, then each field at its descriptor's offset. `None`
/// when a value is not of its field's kind or does not fit it (this
/// converts nothing: the caller hands the field's own kind), and for a
/// dtype outside the list below - never a guess at the bytes.
///
/// Laid like the engine's record: a NULL field's bit set and its bytes
/// zero, a CHAR blank-padded to its byte length, a VARCHAR as its
/// length word and its bytes.
pub fn encode_record(descs: &[Descriptor], values: &[Value]) -> Option<Vec<u8>> {
    let mut len = flag_bytes(descs.len());
    for d in descs {
        if d.offset != 0 {
            len = len.max(d.offset as usize + d.length as usize);
        }
    }
    let mut out = vec![0u8; len];
    // Record::nullify(): the whole flag area is ones - the bits past the
    // last field too - and a field's bit is cleared as it gets a value
    out[..descs.len().div_ceil(8)].fill(0xff);
    for (fid, d) in descs.iter().enumerate() {
        let v = values.get(fid).unwrap_or(&Value::Null);
        if matches!(v, Value::Null) {
            continue;
        }
        out[fid / 8] &= !(1 << (fid % 8));
        if d.offset == 0 {
            return None; // a value for a field with no bytes (computed)
        }
        let (at, w) = (d.offset as usize, d.length as usize);
        let exact = |v: &Value| match v {
            Value::Int(x) if d.scale == 0 => Some(*x),
            Value::Scaled(x, sc) if *sc == d.scale => Some(*x),
            _ => None,
        };
        let text = |s: &str| -> Option<Vec<u8>> {
            let cs = crate::intl::charset_id(d.sub_type);
            if crate::intl::byte_carrier(cs) {
                crate::intl::carrier_encode(s)
            } else {
                match crate::intl::encode_text(cs, s) {
                    Ok(Some(b)) => Some(b),
                    // not a tabled set: UTF8 alone stores the string's own bytes
                    Ok(None) if cs == 4 => Some(s.as_bytes().to_vec()),
                    _ => None,
                }
            }
        };
        let bytes: Vec<u8> = match (d.dtype, v) {
            (dtype::SHORT, v) => i16::try_from(exact(v)?).ok()?.to_le_bytes().to_vec(),
            (dtype::LONG, v) => i32::try_from(exact(v)?).ok()?.to_le_bytes().to_vec(),
            (dtype::INT64, v) => exact(v)?.to_le_bytes().to_vec(),
            (dtype::DOUBLE, Value::Double(x)) => x.to_le_bytes().to_vec(),
            (dtype::BOOLEAN, Value::Bool(b)) => vec![*b as u8],
            (dtype::SQL_DATE, Value::Date(x)) => x.to_le_bytes().to_vec(),
            (dtype::SQL_TIME, Value::Time(x)) => x.to_le_bytes().to_vec(),
            (dtype::TIMESTAMP, Value::Timestamp(x, t)) => {
                let mut b = x.to_le_bytes().to_vec();
                b.extend_from_slice(&t.to_le_bytes());
                b
            }
            (dtype::TEXT, Value::Text(s)) => {
                // the value's trailing blanks are the padding's
                let mut b = text(s.trim_end_matches(' '))?;
                if b.len() > w {
                    return None;
                }
                b.resize(w, b' ');
                b
            }
            (dtype::VARYING, Value::Text(s)) => {
                let t = text(s)?;
                if t.len() + 2 > w {
                    return None;
                }
                let mut b = (t.len() as u16).to_le_bytes().to_vec();
                b.extend_from_slice(&t);
                b
            }
            _ => return None,
        };
        if bytes.len() > w || out.len() < at + bytes.len() {
            return None;
        }
        out[at..at + bytes.len()].copy_from_slice(&bytes);
    }
    Some(out)
}

/// A RECORD'S KEY AS A FIELD. `RDB$DB_KEY` is no field of a format: the
/// engine makes it from the relation's id and the record's number
/// (RecordKeyNode::execute). A reader that wants it puts [key_descriptor]
/// past the newest format's last field and fills the slot with
/// [record_key]; no record byte lies at this offset.
const KEY_OFFSET: u32 = 0xFFFF_0000;

/// CHAR(8) CHARACTER SET OCTETS, of the relation `rel`.
pub fn key_descriptor(rel: u16) -> Descriptor {
    Descriptor { dtype: dtype::TEXT, scale: 0, length: 8, sub_type: 1, flags: 0, offset: KEY_OFFSET | rel as u32 }
}

/// The relation whose record key this descriptor stands for.
pub fn key_relation(d: &Descriptor) -> Option<u16> {
    (d.offset >= KEY_OFFSET).then_some(d.offset as u16)
}

/// The eight bytes of a record's key (RecordNumber::bid_encode): the
/// relation's id, the high byte of the 40-bit number, its low four bytes -
/// the number counted from ONE.
pub fn record_key(rel: u16, recno: u64) -> Value {
    let n = recno + 1;
    let mut b = [0u8; 8];
    b[..2].copy_from_slice(&rel.to_le_bytes());
    b[3] = (n >> 32) as u8;
    b[4..].copy_from_slice(&(n as u32).to_le_bytes());
    Value::Text(crate::intl::carrier_decode(&b))
}

/// [record_key] read back: the relation and the record number.
pub fn key_record(key: &str) -> Option<(u16, u64)> {
    let b: Vec<u8> = key.chars().map(|c| u8::try_from(c as u32).ok()).collect::<Option<_>>()?;
    let b: [u8; 8] = b.try_into().ok()?;
    let n = (b[3] as u64) << 32 | u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as u64;
    Some((u16::from_le_bytes([b[0], b[1]]), n.checked_sub(1)?))
}

/// Decode a whole record image against a format.
pub fn decode_record(image: &[u8], descs: &[Descriptor]) -> Vec<Value> {
    descs
        .iter()
        .enumerate()
        .map(|(i, d)| decode_field(image, d, i))
        .collect()
}

// ---- record location and blob assembly (ods.cpp formulas) ----------

/// `Ods::dataPagesPerPP` (ods.cpp:87): slots per pointer page — each
/// data page needs a 32-bit pointer plus 8 control bits, rounded down
/// to a multiple of 8.
pub fn data_pages_per_pp(page_size: usize) -> u64 {
    (((page_size - 32) * 8 / (32 + 8)) & !7) as u64
}

/// `Ods::maxRecsPerDP` (ods.cpp:98): the record-number density.
pub fn max_recs_per_dp(page_size: usize) -> u64 {
    ((page_size - 28) / (4 + 13)) as u64
}

/// Locate a record by its 40-bit record number: number -> (data page
/// sequence, line) -> page via the relation's pointer pages.
pub fn locate_record<'a>(
    file: &'a crate::Image,
    page_size: usize,
    relation: u16,
    recno: u64,
) -> Option<RecordHeader<'a>> {
    let (dp_no, line) = crate::dpm::page_of(file, page_size, relation, recno)?;
    let dp = DataPage::decode(crate::page_at(file, page_size, dp_no)?)?;
    dp.record(line)
}

/// Read a materialized blob's full data by its id. Handles level 0
/// (data inline in the blob record after the blh header, ods.h:969)
/// and level 1 (blh_page vector of blob pages). Segmented blobs store
/// `u16 length` prefixes inside the data stream; `segmented = true`
/// strips them, concatenating segment payloads like BLB_get_data.
pub fn read_blob(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    recno: u64,
    segmented: bool,
) -> Option<Vec<u8>> {
    // A blob slot IS the blh struct (dpm.epp:2491 lays it down in
    // place of a record header), so fetch the raw slot bytes.
    let (dp_no, line) = crate::dpm::page_of(file, page_size, relation, recno)?;
    let dp = DataPage::decode(crate::page_at(file, page_size, dp_no)?)?;
    let b = dp.slot_bytes(line)?;
    if b.len() < 28 || u16_at(b, 10) & flags::BLOB == 0 {
        return None;
    }
    let level = b[27]; // blh_level @27
    let length = u64_at(b, 16) as usize; // blh_length @16 (incl. the
                                         // segment prefixes for
                                         // segmented blobs)

    let raw = match level {
        0 => b.get(28..)?.to_vec(),
        1 => {
            // blh_page vector of blob data pages (blob_page, ods.h:271:
            // 16-byte pag + lead 4 + sequence 4 + blp_length u16 + pad)
            let mut out = Vec::with_capacity(length + 64);
            let mut at = 28;
            while at + 4 <= b.len() {
                let pageno = u32_at(b, at);
                at += 4;
                if pageno == 0 {
                    break;
                }
                let page = crate::page_at(file, page_size, pageno)?;
                let blp_length = u16_at(page, 24) as usize;
                out.extend_from_slice(page.get(28..28 + blp_length)?);
            }
            out
        }
        _ => return None, // level 2 not needed yet — say so, don't guess
    };

    if !segmented {
        return Some(raw[..length.min(raw.len())].to_vec());
    }
    // strip [u16 len][payload] segment framing
    let mut out = Vec::with_capacity(length);
    let mut at = 0usize;
    while at + 2 <= raw.len() && out.len() < length {
        let seg = u16_at(&raw, at) as usize;
        at += 2;
        out.extend_from_slice(raw.get(at..at + seg)?);
        at += seg;
    }
    Some(out)
}

/// Read a blob's CONTENT with the right framing, decided by the blob
/// itself: segmented blobs carry `[u16 length]` prefixes to strip,
/// stream-mode blobs (`rhd_stream_blob`, ods.h:1012 - `blh_flags`
/// aliases the record flags word) are raw bytes.
pub fn read_blob_content(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    recno: u64,
) -> Option<Vec<u8>> {
    // (by the page's own sequence: a page released from the middle leaves
    // its slot empty, and those after it keep their numbers)
    let (dp_no, line) = crate::dpm::page_of(file, page_size, relation, recno)?;
    let dp = DataPage::decode(crate::page_at(file, page_size, dp_no)?)?;
    let b = dp.slot_bytes(line)?;
    if b.len() < 12 || u16_at(b, 10) & flags::BLOB == 0 {
        return None;
    }
    let stream = u16_at(b, 10) & flags::STREAM_BLOB != 0;
    read_blob(file, page_size, relation, recno, !stream)
}

/// Bootstrap: read every (relation_id, format#, descriptors) row from
/// RDB$FORMATS using its hardcoded system format, then parse each
/// descriptor blob. Returns matches for `relation`.
/// THE DEFAULTS EACH OF A RELATION'S FORMATS CARRIES - the sibling of
/// [relation_formats], reading the same catalog rows for the section
/// [parse_format_defaults] describes. Kept apart rather than widening
/// that function's return type, which nearly two hundred call sites
/// destructure.
pub fn relation_format_defaults(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
) -> Vec<(u8, Vec<(usize, Value)>)> {
    scan_formats(file, page_size, relation, true)
        .into_iter()
        .map(|(n, _, d)| (n, d))
        .collect()
}

/// The NEWEST format's default section, RAW: (field index, the
/// default's own descriptor, its value bytes) - what an ALTER that
/// mints the next format must carry forward, since a record stored
/// before a defaulted NOT NULL field existed reads that field from the
/// newest format's section, whatever else changed since (measured: the
/// engine's format 4 of `P` still lists the defaults format 2 and 3
/// added, after a nullable `ADD W` that contributed none).
pub fn newest_format_default_section(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
) -> Vec<(u16, Descriptor, Vec<u8>)> {
    let sys = formats_table_format();
    let tips = crate::tra::TipChain::read(file, page_size);
    let mut best: Option<(i64, Vec<u8>)> = None;
    for dp_no in relation_data_pages(file, page_size, REL_FORMATS) {
        let Some(dp) = crate::page_at(file, page_size, dp_no).and_then(DataPage::decode) else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = crate::data::catalog_image(file, page_size, &r, tips.as_ref()) else {
                continue;
            };
            let row = decode_record(&image, &sys);
            let (Value::Int(rel_id), Value::Int(fmt_no), Value::Blob(_, blob_recno)) =
                (&row[0], &row[1], &row[2])
            else {
                continue;
            };
            if *rel_id as u16 != relation || best.as_ref().is_some_and(|(n, _)| *n >= *fmt_no) {
                continue;
            }
            if let Some(blob) = read_blob(file, page_size, REL_FORMATS, *blob_recno, true) {
                best = Some((*fmt_no, blob));
            }
        }
    }
    let Some((_, b)) = best else { return Vec::new() };
    let mut out = Vec::new();
    if b.len() < 2 {
        return out;
    }
    let mut at = 2 + u16_at(&b, 0) as usize * 12;
    if b.len() < at + 2 {
        return out;
    }
    let n = u16_at(&b, at) as usize;
    at += 2;
    for _ in 0..n {
        let Some(desc) = b.get(at + 2..at + 14).and_then(Descriptor::decode) else {
            return out;
        };
        let field = u16_at(&b, at);
        at += 14;
        let Some(v) = b.get(at..at + desc.length as usize) else {
            return out;
        };
        at += desc.length as usize;
        out.push((field, desc, v.to_vec()));
    }
    out
}

pub fn relation_formats(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
) -> Vec<(u8, Vec<Descriptor>)> {
    scan_formats(file, page_size, relation, false)
        .into_iter()
        .map(|(n, descs, _)| (n, descs))
        .collect()
}

/// The NEWEST format of a relation as its raw `RDB$DESCRIPTOR` blob
/// bytes (descriptors and default section both), with its number - what
/// a statement collapsing several format versions into one re-stores
/// under a new number ([crate::ddl::squash_formats]).
pub fn newest_format_blob(file: &crate::Image, page_size: usize, relation: u16) -> Option<(u8, Vec<u8>)> {
    let sys = formats_table_format();
    let tips = crate::tra::TipChain::read(file, page_size);
    let mut best: Option<(u8, Vec<u8>)> = None;
    for dp_no in relation_data_pages(file, page_size, REL_FORMATS) {
        let Some(dp) = crate::page_at(file, page_size, dp_no).and_then(DataPage::decode) else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = crate::data::catalog_image(file, page_size, &r, tips.as_ref()) else {
                continue;
            };
            let row = decode_record(&image, &sys);
            let (Value::Int(rel_id), Value::Int(fmt_no), Value::Blob(_, blob_recno)) = (&row[0], &row[1], &row[2]) else {
                continue;
            };
            if *rel_id as u16 != relation || best.as_ref().is_some_and(|(n, _)| *n as i64 >= *fmt_no) {
                continue;
            }
            if let Some(blob) = read_blob(file, page_size, REL_FORMATS, *blob_recno, true) {
                best = Some((*fmt_no as u8, blob));
            }
        }
    }
    best
}

/// RDB$FORMATS read for one relation - memoised ([crate::memo]): it is a
/// walk of every RDB$FORMATS data page and a blob read per format, asked
/// at every execution of a compiled request (a fifth of a body's lookup
/// step), and its answer changes only when those pages do.
fn scan_formats(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    want_defaults: bool,
) -> Vec<(u8, Vec<Descriptor>, Vec<(usize, Value)>)> {
    let key = format!("{}:{}", relation, want_defaults);
    crate::memo::memo(file, "format::scan_formats", &key, || scan_formats_uncached(file, page_size, relation, want_defaults))
}

fn scan_formats_uncached(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    want_defaults: bool,
) -> Vec<(u8, Vec<Descriptor>, Vec<(usize, Value)>)> {
    let sys = formats_table_format();
    let mut found = Vec::new();
    let tips = crate::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, REL_FORMATS) {
        let Some(dp) = crate::page_at(file, page_size, dp_no)
            .and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = crate::data::catalog_image(file, page_size, &r, tips.as_ref()) else {
                continue;
            };
            let row = decode_record(&image, &sys);
            let (Value::Int(rel_id), Value::Int(fmt_no), Value::Blob(_, blob_recno)) =
                (&row[0], &row[1], &row[2])
            else {
                continue;
            };
            if *rel_id as u16 != relation {
                continue;
            }
            if let Some(blob) = read_blob(file, page_size, REL_FORMATS, *blob_recno, true) {
                if let Some(descs) = parse_format_blob(&blob) {
                    let defs =
                        if want_defaults { parse_format_defaults(&blob) } else { Vec::new() };
                    found.push((*fmt_no as u8, descs, defs));
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod encode_tests {
    use super::*;

    #[test]
    fn a_record_key_reads_back_as_its_relation_and_number() {
        // the engine's bytes for the first record of relation 128
        assert_eq!(record_key(128, 0), Value::Text("\u{80}\0\0\0\u{1}\0\0\0".into()));
        for (rel, recno) in [(0, 0), (128, 0), (0x1234, 0xFFFF_FFFE), (65535, 0xFFFF_FFFF), (300, (1 << 40) - 2)] {
            let Value::Text(k) = record_key(rel, recno) else { panic!() };
            assert_eq!(k.chars().count(), 8);
            assert_eq!(key_record(&k), Some((rel, recno)));
        }
        // eight bytes of a number zero, seven bytes, no byte at all
        assert_eq!(key_record(&"\0".repeat(8)), None);
        assert_eq!(key_record("1234567"), None);
        assert_eq!(key_record("1234567\u{100}"), None);
        assert_eq!(key_relation(&key_descriptor(300)), Some(300));
    }

    #[test]
    fn a_record_image_decodes_to_the_values_it_was_made_of() {
        let d = |dtype, scale, length, sub_type, offset| Descriptor { dtype, scale, length, sub_type, flags: 0, offset };
        let descs = vec![
            d(dtype::LONG, 0, 4, 0, 4),
            d(dtype::VARYING, 0, 12, 0, 8),
            d(dtype::LONG, -2, 4, 0, 20),
            d(dtype::TEXT, 0, 6, 0, 24),
            d(dtype::INT64, 0, 8, 0, 32),
            d(dtype::DOUBLE, 0, 8, 0, 40),
            d(dtype::BOOLEAN, 0, 1, 0, 48),
            d(dtype::TIMESTAMP, 0, 8, 0, 52),
            d(dtype::SHORT, 0, 2, 0, 60),
        ];
        let row = vec![
            Value::Int(-7),
            Value::Text("ab c".into()),
            Value::Scaled(12345, -2),
            Value::Text("xy    ".into()),
            Value::Int(9_000_000_000),
            Value::Double(-0.125),
            Value::Bool(true),
            Value::Timestamp(60000, 123456),
            Value::Null,
        ];
        let image = encode_record(&descs, &row).unwrap();
        assert_eq!(image.len(), 62);
        assert_eq!((image[0], image[1]), (0, 0xff), "the ninth field's NULL bit, and the unused ones as Record::nullify leaves them");
        assert_eq!(decode_record(&image, &descs), row);
        // what does not fit or is not the field's kind is no image at all
        let bad = |fid: usize, v: Value| {
            let mut r = row.clone();
            r[fid] = v;
            encode_record(&descs, &r)
        };
        assert!(bad(0, Value::Int(1 << 40)).is_none());
        assert!(bad(1, Value::Text("eleven chars".into())).is_none());
        assert!(bad(2, Value::Int(5)).is_none());
        assert!(bad(3, Value::Text("seven c".into())).is_none());
        assert!(bad(5, Value::Int(1)).is_none());
        assert!(bad(8, Value::Int(70000)).is_none());
    }
}

#[cfg(test)]
mod tests {

    /// THE ENGINE SPELLS A NON-FINITE DOUBLE IN LOWER CASE AND SHORT.
    /// Measured 2026-09-20 against the live engine through CAST to
    /// VARCHAR and to CHAR, and it is not cosmetic: `CAST(? AS
    /// VARCHAR(30)) = 'inf'` is TRUE on the engine and was FALSE here,
    /// `CHAR_LENGTH` of it is 3 and not 8, and the refuter counted
    /// eleven routers the text reaches, two of them row-mutating.
    #[test]
    fn a_non_finite_double_renders_the_way_the_engine_spells_it() {
        assert_eq!(render_double(f64::NAN), "nan");
        assert_eq!(render_double(f64::INFINITY), "inf");
        assert_eq!(render_double(f64::NEG_INFINITY), "-inf");
        assert_eq!(render_float(f32::NAN), "nan");
        assert_eq!(render_float(f32::INFINITY), "inf");
        assert_eq!(render_float(f32::NEG_INFINITY), "-inf");
        // ...and a FINITE value is untouched by the rule
        assert_eq!(render_double(2.5), "2.500000000000000");
        assert_eq!(render_double(0.0), "0.000000000000000");
    }

    #[test]
    fn reads_the_default_section_the_engine_wrote() {
        use super::Value;
        // VERBATIM from an engine-built database (isql BLOBDUMP of
        // RDB$FORMATS.RDB$DESCRIPTOR):
        //   CREATE TABLE MIN1 (ID INTEGER);  two rows;
        //   ALTER TABLE MIN1 ADD B INTEGER DEFAULT 7 NOT NULL;
        //   ALTER TABLE MIN1 ADD C INTEGER DEFAULT 5;        -- NULLABLE
        let fmt1: &[u8] = &[
            0x01, 0x00, 0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
        ];
        let fmt2: &[u8] = &[
            0x02, 0x00, 0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
            0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x01, 0x00,
            0x01, 0x00, 0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x07, 0x00, 0x00, 0x00,
        ];
        let fmt3: &[u8] = &[
            0x03, 0x00, 0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
            0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x09, 0x00,
            0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x00, 0x00, 0x00, 0x01, 0x00, 0x01, 0x00,
            0x09, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07, 0x00,
            0x00, 0x00,
        ];
        // the ORIGINAL format has no section at all
        assert_eq!(super::parse_format_blob(fmt1).unwrap().len(), 1);
        assert!(super::parse_format_defaults(fmt1).is_empty());
        // ...the ALTER's format carries one, for field 1, holding 7
        assert_eq!(super::parse_format_blob(fmt2).unwrap().len(), 2);
        assert_eq!(super::parse_format_defaults(fmt2), vec![(1usize, Value::Int(7))]);
        // ...and adding a NULLABLE defaulted column adds NO entry, which
        // is exactly why the engine reads 7 for B and NULL for C on a
        // row stored before either existed
        assert_eq!(super::parse_format_blob(fmt3).unwrap().len(), 3);
        assert_eq!(super::parse_format_defaults(fmt3), vec![(1usize, Value::Int(7))]);
    }

    #[test]
    fn renders_doubles_the_way_the_engine_prints_them() {
        // 16 SIGNIFICANT digits, trailing zeros kept, scientific outside
        // the fixed range - C's `%#.16g`. Every line probed against isql.
        let r = super::render_double;
        assert_eq!(r(1.5), "1.500000000000000");
        assert_eq!(r(0.1), "0.1000000000000000");
        assert_eq!(r(-0.5), "-0.5000000000000000");
        assert_eq!(r(0.0), "0.000000000000000");
        assert_eq!(r(123456789.25), "123456789.2500000");
        assert_eq!(r(1e20), "1.000000000000000e+20");
        assert_eq!(r(1e-7), "1.000000000000000e-07");
        // Rust's own `{}` would print "1.5" and "0" here - the shortest
        // round-tripping form, which is a DIFFERENT STRING for the same
        // number, and this text is what CAST AS VARCHAR and `||` produce
        assert_ne!(r(1.5), format!("{}", 1.5));
        // a FLOAT is the same rule at 8 significant digits, and that
        // difference is the only reason the two Value variants exist -
        // 1.5 is exactly representable either way, so nothing about the
        // NUMBER says which width stored it
        let f = super::render_float;
        assert_eq!(f(1.5), "1.5000000");
        assert_eq!(f(-1.5), "-1.5000000");
        assert_eq!(f(4.0), "4.0000000");
        assert_eq!(f(0.0), "0.0000000");
        assert_ne!(f(1.5), r(1.5));
    }
    use super::*;

    #[test]
    fn descriptor_layout_matches_ods_h() {
        // distinct value at every offset pinned by ods.h:1034-1039
        let b = [9u8, 0xFE, 4, 0, 1, 0, 0x34, 0x12, 8, 0, 0, 0];
        let d = Descriptor::decode(&b).unwrap();
        assert_eq!(d.dtype, 9);
        assert_eq!(d.scale, -2);
        assert_eq!(d.length, 4);
        assert_eq!(d.sub_type, 1);
        assert_eq!(d.flags, 0x1234);
        assert_eq!(d.offset, 8);
    }

    #[test]
    fn flag_bytes_matches_val_h() {
        // FLAG_BYTES(n) = ((n + 32) & ~31) >> 3
        assert_eq!(flag_bytes(1), 4);
        assert_eq!(flag_bytes(3), 4);
        assert_eq!(flag_bytes(31), 4);
        assert_eq!(flag_bytes(32), 8);
        assert_eq!(flag_bytes(33), 8);
    }

    #[test]
    fn record_image_decode_with_nulls() {
        // 2 fields: LONG @4, VARYING(6) @8; field 1 NULL
        let descs = vec![
            Descriptor {
                dtype: dtype::LONG,
                scale: 0,
                length: 4,
                sub_type: 0,
                flags: 0,
                offset: 4,
            },
            Descriptor {
                dtype: dtype::VARYING,
                scale: 0,
                length: 8,
                sub_type: 0,
                flags: 0,
                offset: 8,
            },
        ];
        let mut image = vec![0u8; 16];
        image[0] = 0b10; // field 1 null
        image[4..8].copy_from_slice(&42u32.to_le_bytes());
        let row = decode_record(&image, &descs);
        assert_eq!(row[0], Value::Int(42));
        assert_eq!(row[1], Value::Null);
    }

    #[test]
    fn char_decode_trims_padding_and_refits() {
        // A CHAR is blank-padded (0x20) to its full byte length; decode
        // trims the padding as bytes before UTF8-decoding and pads back to
        // char_len, which must equal taking the first char_len characters
        // of the whole padded image. Field @4 so the flag byte is @0.
        let field = |dtype, length, sub_type, bytes: &[u8]| {
            let d = Descriptor { dtype, scale: 0, length, sub_type, flags: 0, offset: 4 };
            let mut image = vec![0u8; 4 + length as usize];
            image[4..4 + bytes.len()].copy_from_slice(bytes);
            // pad the remainder with 0x20, as the engine stores a CHAR
            for b in image[4 + bytes.len()..].iter_mut() {
                *b = b' ';
            }
            decode_field(&image, &d, 0)
        };
        // UTF8 CHAR(5) = 20 bytes: narrow content pads to five chars
        assert_eq!(field(dtype::TEXT, 20, 4, b"ab"), Value::Text("ab   ".into()));
        // UTF8 CHAR(5): five-char wide content fills exactly, no padding
        assert_eq!(
            field(dtype::TEXT, 20, 4, "\u{e4}bcde".as_bytes()),
            Value::Text("\u{e4}bcde".into())
        );
        // NONE CHAR(5) = 5 bytes: same rule, single-byte set
        assert_eq!(field(dtype::TEXT, 5, 0, b"ab"), Value::Text("ab   ".into()));
        // an all-blank field is five spaces, not empty
        assert_eq!(field(dtype::TEXT, 5, 0, b""), Value::Text("     ".into()));
    }

    #[test]
    fn scaled_dates_times_render() {
        assert_eq!(render_scaled(123456789, -4), "12345.6789");
        assert_eq!(render_scaled(-101, -2), "-1.01");
        assert_eq!(render_date(0), "1858-11-17"); // the MJD epoch
        assert_eq!(render_date(40587), "1970-01-01");
        assert_eq!(
            render_time(36_000_000 + 600_000 + 10_000 + 42),
            "01:01:01.0042"
        );
    }

    /// A RECORD OLDER THAN ITS RELATION, RE-LAID FOR THE BACKUP.
    ///
    /// [relay_image] is what stands between a stale-format row and the
    /// `.fbk` a client restores from. Measured 2026-09-03 on this
    /// server's own logical backup: before it existed, `INTEGER` rows 700
    /// and 7 followed by `ALTER ... TYPE BIGINT` restored as `0` and `0`
    /// (the bytes read at the WIDER field's offset), and the same rows
    /// under `ALTER ... TYPE NUMERIC(9,2)` restored as their raw
    /// mantissas beside converted ones.
    #[test]
    fn an_older_format_is_relaid_for_the_backup() {
        let d = |dtype: u8, scale: i8, length: u16, offset: u32| Descriptor {
            dtype,
            scale,
            length,
            sub_type: 0,
            flags: 0,
            offset,
        };
        // two fields, one null byte: ID LONG @4, N LONG @8
        let old = vec![d(dtype::LONG, 0, 4, 4), d(dtype::LONG, 0, 4, 8)];
        let mut img = vec![0u8; 12];
        img[4..8].copy_from_slice(&1i32.to_le_bytes());
        img[8..12].copy_from_slice(&700i32.to_le_bytes());

        // (a) THE WIDENING that the old code read at the wrong offset:
        // N becomes BIGINT, which moves to an 8-aligned offset
        let wide = vec![d(dtype::LONG, 0, 4, 4), d(dtype::INT64, 0, 8, 8)];
        let out = relay_image(&img, &old, &wide).expect("a widening re-lays");
        assert_eq!(decode_record(&out, &wide), vec![Value::Int(1), Value::Int(700)]);

        // (b) THE SCALE CHANGE: the mantissa is CONVERTED, not reused
        let scaled = vec![d(dtype::LONG, 0, 4, 4), d(dtype::LONG, -2, 4, 8)];
        let out = relay_image(&img, &old, &scaled).expect("a scale change re-lays");
        assert_eq!(
            decode_record(&out, &scaled),
            vec![Value::Int(1), Value::Scaled(70000, -2)]
        );

        // (c) THE NARROWING, at the engine's measured rule (half away
        // from zero): 7.55 stored at scale -2 presented at scale 0 is 8
        let from2 = vec![d(dtype::LONG, 0, 4, 4), d(dtype::LONG, -2, 4, 8)];
        let mut i2 = vec![0u8; 12];
        i2[4..8].copy_from_slice(&1i32.to_le_bytes());
        i2[8..12].copy_from_slice(&755i32.to_le_bytes());
        let out = relay_image(&i2, &from2, &old).expect("a narrowing re-lays");
        assert_eq!(decode_record(&out, &old), vec![Value::Int(1), Value::Int(8)]);
        i2[8..12].copy_from_slice(&(-750i32).to_le_bytes());
        let out = relay_image(&i2, &from2, &old).unwrap();
        assert_eq!(decode_record(&out, &old), vec![Value::Int(1), Value::Int(-8)]);

        // (d) A NULL STAYS NULL, and does not take a converted value
        let mut nul = img.clone();
        nul[0] |= 0b10; // field 1 null
        let out = relay_image(&nul, &old, &scaled).unwrap();
        assert_eq!(decode_record(&out, &scaled), vec![Value::Int(1), Value::Null]);

        // (e) IT REFUSES rather than guessing: a field the old format
        // never had (its value lives in the newest format's DEFAULT
        // section, which this does not read) and a cross-family change
        let added = vec![
            d(dtype::LONG, 0, 4, 4),
            d(dtype::LONG, 0, 4, 8),
            d(dtype::LONG, 0, 4, 12),
        ];
        assert!(relay_image(&img, &old, &added).is_none());
        let to_text = vec![d(dtype::LONG, 0, 4, 4), d(dtype::TEXT, 0, 4, 8)];
        assert!(relay_image(&img, &old, &to_text).is_none());
        // ...and a converted value too wide for the target's bytes
        let mut big = vec![0u8; 12];
        big[4..8].copy_from_slice(&1i32.to_le_bytes());
        big[8..12].copy_from_slice(&2000000000i32.to_le_bytes());
        let narrow = vec![d(dtype::LONG, 0, 4, 4), d(dtype::SHORT, 0, 2, 8)];
        assert!(relay_image(&big, &old, &narrow).is_none());

        // (f) AN UNCHANGED FORMAT is a byte-for-byte identity
        assert_eq!(relay_image(&img, &old, &old).unwrap(), img);
    }

    /// A BOOLEAN RENDERS IN CAPITALS, and this test exists because the
    /// one arm that said otherwise was the one a LIKE pattern reads:
    /// `B LIKE 'T%'` answered NOTHING where the engine answers the row,
    /// while `CAST(B AS VARCHAR(5))` - which goes through a hand-written
    /// twin in the wire crate - said TRUE all along.
    #[test]
    fn a_boolean_renders_in_capitals() {
        assert_eq!(Value::Bool(true).render(), "TRUE");
        assert_eq!(Value::Bool(false).render(), "FALSE");
    }

    /// A rescale that keeps the storage word is judged against THAT word:
    /// SMALLINT 32000 read as NUMERIC(4,2) is 3200000, past i16, and the
    /// engine raises 22003 at the read (measured on 2182) - it wrapped to
    /// -112.64 here. A value that fits is re-expressed.
    #[test]
    fn a_rescale_is_judged_by_the_new_storage_word() {
        let d = |dtype: u8, scale: i8, length: u16| Descriptor { dtype, scale, length, sub_type: 0, flags: 0, offset: 4 };
        let (s, n42) = (d(dtype::SHORT, 0, 2), d(dtype::SHORT, -2, 2));
        assert_eq!(present_field(&Value::Int(32000), &s, &n42), Some(Value::OutOfRange));
        assert_eq!(present_field(&Value::Int(327), &s, &n42), Some(Value::Scaled(32700, -2)));
        let (i, n92) = (d(dtype::LONG, 0, 4), d(dtype::LONG, -2, 4));
        assert_eq!(present_field(&Value::Int(30000000), &i, &n92), Some(Value::OutOfRange));
        assert_eq!(present_field(&Value::Int(-21474836), &i, &n92), Some(Value::Scaled(-2147483600, -2)));
        let n182 = d(dtype::INT64, -2, 8);
        assert_eq!(present_field(&Value::Int(30000000), &i, &n182), Some(Value::Scaled(3000000000, -2)));
    }

    #[test]
    fn per_page_formulas_match_ods_cpp() {
        // 8K pages: ((8192-32)*8/40) & ~7 = 1632; (8192-28)/17 = 480
        assert_eq!(data_pages_per_pp(8192), 1632);
        assert_eq!(max_recs_per_dp(8192), 480);
    }
}


/// The exact-numeric dtypes: a change of `RDB$FIELD_SCALE` between two
/// formats moves the stored mantissa, and only these carry one.
pub fn is_exact_dtype(t: u8) -> bool {
    matches!(t, dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::INT128)
}

/// Move an exact integer from scale `from` to scale `to`. Scaling UP
/// multiplies (an overflow of the 128-bit accumulator is None - out of
/// range for any target); scaling DOWN drops decimals, ROUNDING half
/// AWAY FROM ZERO (the engine's rule, measured: 8.55 -> 8.6, 8.50 -> 9,
/// -7.55 -> -7.6), never truncating.
fn rescale_present(raw: i128, from: i8, to: i8) -> Option<i128> {
    let e = from as i32 - to as i32;
    if e >= 0 {
        raw.checked_mul(10i128.checked_pow(e as u32)?)
    } else {
        let p = 10i128.checked_pow((-e) as u32)?;
        let q = raw / p;
        let r = raw % p;
        Some(if 2 * r.unsigned_abs() >= p as u128 { q + raw.signum() } else { q })
    }
}

/// One field of a record STORED under `stored`, shown as the `newest`
/// format describes it. Three conversions the engine's accepted ALTER
/// matrix reaches, each measured against it:
///
/// * an exact-numeric column whose SCALE changed is re-expressed at the
///   new scale (the raw mantissa travels); a value that no longer fits
///   the target becomes [Value::OutOfRange], a POISON that raises 22003
///   only where it is consumed - the engine raises lazily, at the
///   presentation of a surviving row, so an eager `Err` here would
///   over-raise on a row a filter excludes (F2).
/// * a `DATE` presented through a `TIMESTAMP` keeps its day and takes
///   midnight (F3) - without this the old row read the epoch.
/// * a `CHAR` presented through a WIDER `CHAR` re-pads to the new width
///   (F4), so `CHAR_LENGTH`/`OCTET_LENGTH` and concatenation see it.
///
/// Everything else - a non-exact numeric with an unchanged type, a type
/// change with no rule - is `None`, left as the record carries it.
pub fn present_field(v: &Value, stored: &Descriptor, newest: &Descriptor) -> Option<Value> {
    // an exact or FLOAT value under a DOUBLE PRECISION descriptor - an
    // ALTER ... TYPE DOUBLE PRECISION over rows stored before it (the
    // engine's MOV: INTEGER 7 reads 7.000000000000000, NUMERIC(9,2) 12.34
    // reads 12.34)
    if newest.dtype == dtype::DOUBLE && stored.dtype != dtype::DOUBLE {
        return match v {
            Value::Int(n) => Some(Value::Double(*n as f64)),
            Value::Scaled(r, s) => Some(Value::Double(*r as f64 / 10f64.powi(-(*s as i32)))),
            Value::Float(f) => Some(Value::Double(*f as f64)),
            _ => None,
        };
    }
    // a VARCHAR value under a CHAR descriptor pads to the new width, as
    // the engine's MOV into CHAR does ('ab' -> 'ab    ' for CHAR(6)); a
    // CHAR value under a VARCHAR keeps its pad (measured: CHAR(3) 'x'
    // retyped to VARCHAR(4) reads 'x  ', CHAR_LENGTH 3)
    if stored.dtype == dtype::VARYING && newest.dtype == dtype::TEXT {
        let nw = crate::intl::char_length(newest.dtype, newest.length, newest.sub_type);
        return match v {
            Value::Text(t) => Some(Value::Text(crate::intl::fit_char(t, nw))),
            _ => None,
        };
    }
    // a number, a date or a truth value under a text descriptor: its text
    // (the engine's MOV: 2.50, 2020-01-02, TRUE), a CHAR padded
    if matches!(newest.dtype, dtype::TEXT | dtype::VARYING) && !matches!(stored.dtype, dtype::TEXT | dtype::VARYING) {
        let text = match v {
            Value::Null | Value::Text(_) | Value::Blob(..) | Value::Unsupported(_) | Value::OutOfRange => return None,
            v => v.render(),
        };
        let nw = crate::intl::char_length(newest.dtype, newest.length, newest.sub_type);
        return Some(Value::Text(if newest.dtype == dtype::TEXT { crate::intl::fit_char(&text, nw) } else { text }));
    }
    if stored.dtype == dtype::SQL_DATE && newest.dtype == dtype::TIMESTAMP {
        return match v {
            Value::Date(d) => Some(Value::Timestamp(*d, 0)),
            _ => None,
        };
    }
    if stored.dtype == dtype::TEXT && newest.dtype == dtype::TEXT {
        let sw = crate::intl::char_length(stored.dtype, stored.length, stored.sub_type);
        let nw = crate::intl::char_length(newest.dtype, newest.length, newest.sub_type);
        if nw != sw {
            if let Value::Text(t) = v {
                let mut t = crate::intl::fit_char(t, nw);
                // (a CHAR of OCTETS is filled with zero bytes)
                if crate::intl::charset_id(newest.sub_type) == crate::intl::CS_OCTETS && nw > sw {
                    t = t.chars().take(sw).chain(std::iter::repeat_n('\0', nw - sw)).collect();
                }
                return Some(Value::Text(t));
            }
        }
        return None;
    }
    if stored.scale == newest.scale
        || !is_exact_dtype(stored.dtype)
        || !is_exact_dtype(newest.dtype)
    {
        return None;
    }
    let (raw, from) = match v {
        Value::Int(n) => (*n as i128, 0i8),
        Value::Scaled(r, s) => (*r as i128, *s),
        Value::Int128(r, s) => (*r, *s),
        _ => return None,
    };
    let to = newest.scale;
    let Some(n) = rescale_present(raw, from, to) else {
        return Some(Value::OutOfRange);
    };
    if newest.dtype == dtype::INT128 {
        if n.checked_abs().map_or(true, |a| a >= 10i128.pow(38)) {
            return Some(Value::OutOfRange);
        }
        Some(Value::Int128(n, to))
    } else {
        // the rescaled mantissa must fit the NEW type's storage word, not
        // just an i64 - the declared precision does not bound what the
        // record holds, the word does (measured on 2182: SMALLINT 32000
        // retyped to NUMERIC(4,2), INTEGER 30000000 to NUMERIC(9,2) and
        // NUMERIC(3,1) 3276.7 to NUMERIC(4,2) each raise 22003 "numeric
        // value is out of range" when the row is read, SUM too)
        let fits = match newest.dtype {
            dtype::SHORT => i16::try_from(n).is_ok(),
            dtype::LONG => i32::try_from(n).is_ok(),
            _ => i64::try_from(n).is_ok(),
        };
        match i64::try_from(n) {
            Ok(m) if fits => Some(if to == 0 { Value::Int(m) } else { Value::Scaled(m, to) }),
            _ => Some(Value::OutOfRange),
        }
    }
}

/// A whole decoded record, presented through `newest` - [present_field]
/// per field. The two descriptor lists are indexed by FIELD ID, and a
/// record's own format is a PREFIX of the newest one (a dropped id is
/// never reused), so a field the newest format does not describe is left
/// alone. An overflow becomes [Value::OutOfRange] in its slot (F2), not
/// an error: the raise waits until the value is consumed.
pub fn present_through(mut values: Vec<Value>, stored: &[Descriptor], newest: &[Descriptor]) -> Vec<Value> {
    for (fid, v) in values.iter_mut().enumerate() {
        let (Some(s), Some(n)) = (stored.get(fid), newest.get(fid)) else { continue };
        if let Some(nv) = present_field(v, s, n) {
            *v = nv;
        }
    }
    values
}

/// Extend a record STORED under a shorter format up to `newest_len`
/// fields: each field the newest format has and the record's own did not
/// takes the newest format's stored DEFAULT (where `ALTER TABLE ... ADD
/// <col> DEFAULT <x> NOT NULL` put it instead of rewriting every row),
/// or NULL where the format lists none. A field id is never reused once
/// dropped, so a field the old format lacks is always one past its end.
pub fn fill_format_defaults(mut values: Vec<Value>, newest_len: usize, defaults: &[(usize, Value)]) -> Vec<Value> {
    while values.len() < newest_len {
        let fid = values.len();
        values.push(
            defaults
                .iter()
                .find(|(i, _)| *i == fid)
                .map(|(_, v)| v.clone())
                .unwrap_or(Value::Null),
        );
    }
    values
}

/// Present a record whose bytes are `image` and whose own format number
/// is `format`, through the relation's NEWEST format: decode under the
/// record's own descriptors, present the changed columns (scale, DATE ->
/// TIMESTAMP, CHAR width), then fill the newest format's defaults for
/// fields added after this record was written. An overflow rides as
/// [Value::OutOfRange] in its slot; the consumer raises.
pub fn present_record(
    image: &[u8],
    format: u8,
    formats: &[(u8, Vec<Descriptor>)],
    newest_defaults: &[(usize, Value)],
) -> Vec<Value> {
    let newest: &[Descriptor] = formats
        .iter()
        .max_by_key(|(n, _)| *n)
        .map(|(_, d)| d.as_slice())
        .unwrap_or(&[]);
    let stored: &[Descriptor] = formats
        .iter()
        .find(|(n, _)| *n == format)
        .map(|(_, d)| d.as_slice())
        .unwrap_or(newest);
    let values = present_through(decode_record(image, stored), stored, newest);
    fill_format_defaults(values, newest.len(), newest_defaults)
}

/// Reads a user table's rows as they are now: each under the format it was
/// stored in, presented through the newest ([present_record]). An index
/// built from rows read any other way holds wrong keys for every row an
/// `ALTER TABLE` came after.
pub struct RowReader {
    formats: Vec<(u8, Vec<Descriptor>)>,
    defaults: Vec<(usize, Value)>,
}

impl RowReader {
    /// `descs` are the newest format's descriptors, for a system table: it
    /// has no RDB$FORMATS row, and all its rows are of that one format.
    pub fn of(file: &crate::Image, page_size: usize, rel: u16, descs: &[Descriptor]) -> RowReader {
        let mut formats = relation_formats(file, page_size, rel);
        if formats.is_empty() {
            formats.push((0, descs.to_vec()));
        }
        // a file of one format has no row that lacks a field
        let defaults = match formats.len() {
            0 | 1 => Vec::new(),
            _ => relation_format_defaults(file, page_size, rel)
                .into_iter()
                .max_by_key(|(n, _)| *n)
                .map(|(_, d)| d)
                .unwrap_or_default(),
        };
        RowReader { formats, defaults }
    }

    pub fn present(&self, image: &[u8], format: u8) -> Vec<Value> {
        present_record(image, format, &self.formats, &self.defaults)
    }

    /// The row a catalog reader sees at `r` ([crate::data::catalog_version]).
    pub fn row(
        &self,
        file: &crate::Image,
        page_size: usize,
        r: &crate::data::RecordHeader,
        tips: Option<&crate::tra::TipChain>,
    ) -> Option<Vec<Value>> {
        crate::data::catalog_version(file, page_size, r, tips).map(|(image, format)| self.present(&image, format))
    }
}

/// [present_record] for a reader that will look at SOME fields only:
/// a field id whose `wanted` entry is false (or past its end) is not
/// decoded and reads as NULL. A scan that counts rows or tests one
/// column decoded and freed every other one of every row - two thirds
/// of a `COUNT(*)` over a 20,000-row table. The engine's own record
/// stays bytes until a field is asked for (EVL_field); this is the
/// nearest a decoded row comes to that.
pub fn present_record_wanted(
    image: &[u8],
    format: u8,
    formats: &[(u8, Vec<Descriptor>)],
    newest_defaults: &[(usize, Value)],
    wanted: &[bool],
) -> Vec<Value> {
    let newest: &[Descriptor] = formats
        .iter()
        .max_by_key(|(n, _)| *n)
        .map(|(_, d)| d.as_slice())
        .unwrap_or(&[]);
    let stored: &[Descriptor] = formats
        .iter()
        .find(|(n, _)| *n == format)
        .map(|(_, d)| d.as_slice())
        .unwrap_or(newest);
    let decoded: Vec<Value> = stored
        .iter()
        .enumerate()
        .map(|(i, d)| if wanted.get(i).copied().unwrap_or(false) { decode_field(image, d, i) } else { Value::Null })
        .collect();
    let values = present_through(decoded, stored, newest);
    fill_format_defaults(values, newest.len(), newest_defaults)
}
