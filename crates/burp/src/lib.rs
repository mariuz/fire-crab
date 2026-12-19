//! The gbak backup format ("burp", `src/burp/`), write side: producing
//! a `.fbk` the REAL `gbak -c` restores.
//!
//! The format is a stream of MAJOR RECORDS (one byte each, burp.h:84),
//! most carrying an attribute list - `[att byte][u8 length][data]`,
//! numbers 4-byte little-endian ("as in VAX", backup.epp:put_int32) -
//! terminated by `att_end` (0). `rec_relation_end` and `rec_end` are
//! BARE record bytes with no attributes at all. The order of battle is
//! documented in burp.h:133-176 and was pinned against a real FB6
//! `.fbk` byte by byte (an annotated parse of the whole file, not a
//! sample).
//!
//! DATA rows are the interesting part. `rec_data` carries the row in
//! gbak's TRANSPORTABLE encoding: the message XDR-canonicalized
//! (numbers big-endian, a VARCHAR as a 4-byte length + bytes padded to
//! 4, one 4-byte null indicator PER FIELD trailing the values -
//! canonical.cpp), then RLE-compressed with the same positive-literal /
//! negative-repeat scheme the record codec uses - `fire_crab_ods::sqz`
//! emits a stream gbak's `decompress` accepts.
//!
//! FAIL-CLOSED BY SURFACE: a database holding anything this writer
//! cannot carry - a view, a trigger, a procedure, a generator, a blob
//! or unsupported column type - refuses the WHOLE backup. A backup
//! missing tables it should have is worse than no backup: the client
//! holds a file it believes is its data.

use fire_crab_ods::format::{dtype, flag_bytes, Descriptor};

/// The major record bytes this writer emits (burp.h:84).
mod rec {
    pub const BURP: u8 = 0;
    pub const DATABASE: u8 = 1;
    pub const GLOBAL_FIELD: u8 = 2;
    pub const RELATION: u8 = 3;
    pub const FIELD: u8 = 4;
    pub const INDEX: u8 = 5;
    pub const DATA: u8 = 6;
    pub const BLOB: u8 = 7;
    pub const RELATION_DATA: u8 = 8;
    pub const RELATION_END: u8 = 9;
    /// an ARRAY's slice, after its row's rec_data (23)
    pub const ARRAY: u8 = 23;
    /// one RDB$FIELD_DIMENSIONS row (24)
    pub const FIELD_DIMENSIONS: u8 = 24;
    /// one RDB$USER_PRIVILEGES row (22)
    pub const USER_PRIVILEGE: u8 = 22;
    pub const END: u8 = 10;
    pub const PHYSICAL_DB: u8 = 14;
    pub const VIEW: u8 = 11;
    pub const TRIGGER: u8 = 13;
    pub const PROCEDURE: u8 = 27;
    pub const PROCEDURE_PRM: u8 = 28;
    pub const GENERATOR: u8 = 26;
    pub const EXCEPTION: u8 = 30;
    pub const FUNCTION: u8 = 15;
    pub const FUNCTION_ARG: u8 = 16;
    pub const FUNCTION_END: u8 = 17;
    pub const SQL_ROLES: u8 = 36;
    pub const MAPPING: u8 = 37;
    pub const PUB_TABLE: u8 = 41;
    pub const FILTER: u8 = 20;
    pub const FILES: u8 = 25;
    pub const PACKAGE: u8 = 38;
    pub const REL_CONSTRAINT: u8 = 31;
    pub const REF_CONSTRAINT: u8 = 32;
    pub const CHK_CONSTRAINT: u8 = 33;
    pub const SCHEMA: u8 = 42;
}

/// One attribute-carrying record under construction.
struct Rec<'a> {
    out: &'a mut Vec<u8>,
}

impl<'a> Rec<'a> {
    fn new(out: &'a mut Vec<u8>, rec: u8) -> Rec<'a> {
        out.push(rec);
        Rec { out }
    }
    fn int(self, att: u8, v: i32) -> Self {
        self.out.push(att);
        self.out.push(4);
        self.out.extend_from_slice(&v.to_le_bytes());
        self
    }
    fn byte(self, att: u8, v: u8) -> Self {
        self.out.push(att);
        self.out.push(1);
        self.out.push(v);
        self
    }
    /// a BLOB-carrying attribute: att, 0x04, the int32 byte count,
    /// then the RAW bytes out-of-band (put_blr_blob/put_source_blob -
    /// the reference trigger record's att 2 reads exactly so)
    fn blob(mut self, att: u8, bytes: &[u8]) -> Self {
        self.out.push(att);
        self.out.push(4);
        self.out.extend_from_slice(&(bytes.len() as i32).to_le_bytes());
        self.out.extend_from_slice(bytes);
        self
    }

    fn int64(mut self, att: u8, v: i64) -> Self {
        self.out.push(att);
        self.out.push(8);
        self.out.extend_from_slice(&v.to_le_bytes());
        self
    }

    fn text(self, att: u8, s: &str) -> Self {
        let b = s.as_bytes();
        let n = b.len().min(255);
        self.out.push(att);
        self.out.push(n as u8);
        self.out.extend_from_slice(&b[..n]);
        self
    }
    fn bytes(self, att: u8, b: &[u8]) -> Self {
        let n = b.len().min(255);
        self.out.push(att);
        self.out.push(n as u8);
        self.out.extend_from_slice(&b[..n]);
        self
    }

    fn end(self) {
        self.out.push(0); // att_end
    }
}

/// A column the writer carries: everything both the metadata records
/// and the row encoder need.
struct Col {
    /// an ARRAY column's element type and bounds (RDB$FIELDS +
    /// RDB$FIELD_DIMENSIONS); None for a scalar
    array: Option<fire_crab_ods::ddl::ArrayShape>,
    /// the column's RDB$FIELDS row - what the field records say beyond
    /// the descriptor (sub_type, precision, character length, charset,
    /// collation, a computed expression)
    cat: Option<FieldCat>,
    /// a COLUMN-level DEFAULT (RDB$RELATION_FIELDS): the BLR and the
    /// NUL-terminated source
    col_default: Option<(Vec<u8>, Vec<u8>)>,
    /// COMPUTED BY: metadata only - no bytes in the data records
    computed: bool,
    /// RDB$RELATION_FIELDS.RDB$UPDATE_FLAG (0 for a computed column)
    update_flag: i32,
    name: String,
    /// att 22 - the field id rec_blob's field number points at
    field_id: i32,
    /// the ORIGINAL descriptor index - the record image's null bitmap
    /// is bit-per-descriptor in CREATION order, and the emitted column
    /// order is not that (blobs come first)
    bitmap_bit: usize,
    /// the invented domain name (RDB$1, RDB$2, ... - gbak restore binds
    /// columns to domains by NAME WITHIN THE FILE, so consistency is
    /// all that matters)
    source: String,
    /// true when `source` is a user-NAMED domain carried whole - the
    /// invented-domain emission skips it
    named_domain: bool,
    position: u16,
    desc: Descriptor,
    /// RDB$RELATION_FIELDS.RDB$NULL_FLAG - carried as the same three
    /// pieces the engine writes: att 38 on the field record, and an
    /// INTEG "NOT NULL" rel_constraint + chk_constraint pair
    not_null: bool,
}

/// RDB$FIELDS.RDB$FIELD_TYPE for a descriptor's dtype - the values the
/// catalog stores and the burp records carry.
/// A column's catalog spelling for the field records: (RDB$FIELD_TYPE,
/// RDB$FIELD_LENGTH, the att 9 value - a blob's sub_type, else the
/// scale -, RDB$FIELD_SUB_TYPE, whether it is text). An ARRAY column
/// speaks for its ELEMENT: gbak writes fld_type / fld_length of the
/// element and the dimensions apart (measured: JOB.LANGUAGE_REQ is
/// type 37, length 15, one dimension).
fn col_catalog_type(c: &Col) -> (i32, i32, i32, i32, bool) {
    // (RDB$FIELD_TYPE, RDB$FIELD_LENGTH, RDB$FIELD_SUB_TYPE, RDB$FIELD_SCALE, text?)
    if let Some(sh) = &c.array {
        let (t, len, text_like) = match sh.dtype {
            dtype::TEXT => (14, sh.length as i32, true),
            dtype::VARYING => (37, sh.length as i32 - 2, true),
            dtype::SHORT => (7, 2, false),
            dtype::LONG => (8, 4, false),
            dtype::INT64 => (16, 8, false),
            dtype::REAL => (10, 4, false),
            dtype::DOUBLE => (27, 8, false),
            dtype::SQL_DATE => (12, 4, false),
            dtype::SQL_TIME => (13, 4, false),
            dtype::TIMESTAMP => (35, 8, false),
            _ => (0, sh.length as i32, false),
        };
        return (t, len, sh.sub_type as i32, sh.scale as i32, text_like);
    }
    let sub = if c.desc.dtype == dtype::BLOB { c.desc.sub_type as i32 } else { 0 };
    let scale = if c.desc.dtype == dtype::BLOB { 0 } else { c.desc.scale as i32 };
    // RDB$FIELD_LENGTH from the catalog row when it is at hand; the
    // descriptor's VARYING length carries the 2-byte count the catalog's
    // does not (measured: VARCHAR(10) is RDB$FIELD_LENGTH 10, restored
    // as VARCHAR(12) when the descriptor's 12 rode in att 10)
    let len = match c.cat.as_ref().and_then(|k| k.length) {
        Some(l) => l as i32,
        None if c.desc.dtype == dtype::VARYING => c.desc.length as i32 - 2,
        None => c.desc.length as i32,
    };
    (
        rdb_field_type(&c.desc).unwrap_or(0),
        len,
        sub,
        scale,
        matches!(c.desc.dtype, dtype::TEXT | dtype::VARYING),
    )
}

/// The canonical (XDR) form of an array slice, element by element, the
/// way gbak's transportable backup writes it (common/xdr.cpp xdr_datum):
/// text is opaque padded to 4; varying is its count as a 4-byte short
/// then the bytes padded to 4; short/long/date/time are 4-byte
/// big-endian; int64, double and timestamp 8 bytes big-endian.
fn xdr_slice(sh: &fire_crab_ods::ddl::ArrayShape, data: &[u8]) -> Option<Vec<u8>> {
    let elen = sh.length as usize;
    if elen == 0 || data.len() % elen != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(data.len() + data.len() / 2 + 4);
    // the canonical slice opens with its RAW length as a big-endian long
    // (measured: `12 40 00 00 00 | 00 00 00 55 | ...` for 5 x VARCHAR(15),
    // raw 85 bytes) - without it the restore reads the first element's
    // count from the wrong word ("expected length 15, actual 16")
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let pad4 = |out: &mut Vec<u8>| {
        while out.len() % 4 != 0 {
            out.push(0);
        }
    };
    for e in data.chunks(elen) {
        match sh.dtype {
            dtype::TEXT => {
                out.extend_from_slice(e);
                pad4(&mut out);
            }
            dtype::VARYING => {
                let n = u16::from_le_bytes([e[0], e[1]]) as usize;
                let n = n.min(elen - 2);
                out.extend_from_slice(&(n as i16 as i32).to_be_bytes());
                out.extend_from_slice(&e[2..2 + n]);
                pad4(&mut out);
            }
            dtype::SHORT => {
                let v = i16::from_le_bytes([e[0], e[1]]) as i32;
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::LONG | dtype::SQL_DATE | dtype::SQL_TIME | dtype::REAL => {
                let v = u32::from_le_bytes(e[..4].try_into().ok()?);
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::INT64 | dtype::DOUBLE => {
                let v = u64::from_le_bytes(e[..8].try_into().ok()?);
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::TIMESTAMP => {
                let d = u32::from_le_bytes(e[..4].try_into().ok()?);
                let t = u32::from_le_bytes(e[4..8].try_into().ok()?);
                out.extend_from_slice(&d.to_be_bytes());
                out.extend_from_slice(&t.to_be_bytes());
            }
            _ => return None,
        }
    }
    Some(out)
}

/// An array blob's content: the slice header (iad) and the element
/// bytes after it - dimensions as (lower, upper), the element length,
/// and the data.
fn array_blob_parts(content: &[u8]) -> Option<(Vec<(i32, i32)>, usize, &[u8])> {
    if content.len() < 40 || content[0] != 1 {
        return None;
    }
    let ndims = content[1] as usize;
    let elem_len = u16::from_le_bytes([content[4], content[5]]) as usize;
    let hlen = u16::from_le_bytes([content[6], content[7]]) as usize;
    let count = u32::from_le_bytes(content[8..12].try_into().ok()?) as usize;
    if hlen < 16 + 24 * ndims.max(1) || content.len() < hlen {
        return None;
    }
    let mut dims = Vec::with_capacity(ndims);
    for i in 0..ndims {
        let at = 16 + 24 * i;
        let lo = i32::from_le_bytes(content[at + 16..at + 20].try_into().ok()?);
        let hi = i32::from_le_bytes(content[at + 20..at + 24].try_into().ok()?);
        dims.push((lo, hi));
    }
    let end = (hlen + count * elem_len).min(content.len());
    Some((dims, elem_len, &content[hlen..end]))
}

fn rdb_field_type(d: &Descriptor) -> Option<i32> {
    Some(match d.dtype {
        dtype::SHORT => 7,
        dtype::LONG => 8,
        dtype::INT64 => 16,
        dtype::INT128 => 26,
        dtype::REAL => 10,
        dtype::DOUBLE => 27,
        dtype::SQL_DATE => 12,
        dtype::SQL_TIME => 13,
        dtype::TIMESTAMP => 35,
        dtype::BOOLEAN => 23,
        dtype::TEXT => 14,
        dtype::VARYING => 37,
        dtype::BLOB => 261,
        _ => return None,
    })
}

/// A column's RDB$FIELDS row, the way gbak's field records spell it.
#[derive(Clone, Debug, Default)]
struct FieldCat {
    /// RDB$FIELD_LENGTH as stored: a VARCHAR's byte length WITHOUT its
    /// 2-byte count (the descriptor's length carries it)
    length: Option<i64>,
    sub_type: Option<i64>,
    precision: Option<i64>,
    char_len: Option<i64>,
    charset: Option<i64>,
    collation: Option<i64>,
    segment_length: Option<i64>,
    /// COMPUTED BY: the BLR and the NUL-terminated source
    computed: Option<(Vec<u8>, Vec<u8>)>,
}

/// Every RDB$FIELDS row by name.
fn read_field_cats(image: &fire_crab_ods::Image, page_size: usize) -> std::collections::HashMap<String, FieldCat> {
    let mut out = std::collections::HashMap::new();
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FIELDS") else { return out };
    let Some(frel) = fire_crab_ods::resolve_relation(image, page_size, "RDB$FIELDS") else { return out };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    for r in &rows {
        let int = |n: &str| match at(n).and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Int(v)) => Some(*v),
            _ => None,
        };
        let blob = |n: &str, nul: bool| -> Option<Vec<u8>> {
            match at(n).and_then(|i| r.values.get(i)) {
                Some(fire_crab_ods::format::Value::Blob(_, num)) => {
                    fire_crab_blb::read_blob_content(image, page_size, frel, *num).map(|mut d| {
                        if nul {
                            d.push(0);
                        }
                        d
                    })
                }
                _ => None,
            }
        };
        let Some(fire_crab_ods::format::Value::Text(name)) = at("RDB$FIELD_NAME").and_then(|i| r.values.get(i)) else { continue };
        let computed = blob("RDB$COMPUTED_BLR", false).map(|b| (b, blob("RDB$COMPUTED_SOURCE", true).unwrap_or_default()));
        out.insert(
            name.trim_end().to_string(),
            FieldCat {
                length: int("RDB$FIELD_LENGTH"),
                sub_type: int("RDB$FIELD_SUB_TYPE"),
                precision: int("RDB$FIELD_PRECISION"),
                char_len: int("RDB$CHARACTER_LENGTH"),
                charset: int("RDB$CHARACTER_SET_ID"),
                collation: int("RDB$COLLATION_ID"),
                segment_length: int("RDB$SEGMENT_LENGTH"),
                computed,
            },
        );
    }
    out
}

/// The owner every global field record names (att_field_owner_name 45,
/// measured on the engine's stream: `2d 06 SYSDBA` closes each domain).
const OWNER_NAME: &str = "SYSDBA";

/// One RDB$USER_PRIVILEGES row the backup carries.
struct UPrivilege {
    user: String,
    grantor: String,
    privilege: String,
    grant_option: Option<i64>,
    /// RDB$RELATION_SCHEMA_NAME as stored - absent for a privilege on a
    /// schema itself (object type 38), and the engine writes no att 10
    /// then; stamping one made the restore look for a schema-qualified
    /// object it could not find, and both USAGE ON SCHEMA grants vanished
    schema: Option<String>,
    object: String,
    field: Option<String>,
    user_type: i64,
    object_type: i64,
}

/// Every RDB$USER_PRIVILEGES row that has a grantor, in catalog order
/// (gbak: `WITH X.RDB$GRANTOR NOT MISSING`).
fn read_user_privileges(image: &fire_crab_ods::Image, page_size: usize) -> Vec<UPrivilege> {
    let mut out = Vec::new();
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$USER_PRIVILEGES") else { return out };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    for r in &rows {
        let text = |n: &str| match at(n).and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        let int = |n: &str| match at(n).and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Int(v)) => Some(*v),
            _ => None,
        };
        let Some(grantor) = text("RDB$GRANTOR") else { continue };
        let (Some(user), Some(privilege), Some(object)) = (text("RDB$USER"), text("RDB$PRIVILEGE"), text("RDB$RELATION_NAME")) else { continue };
        out.push(UPrivilege {
            user,
            grantor,
            privilege,
            grant_option: int("RDB$GRANT_OPTION"),
            schema: text("RDB$RELATION_SCHEMA_NAME"),
            object,
            field: text("RDB$FIELD_NAME"),
            user_type: int("RDB$USER_TYPE").unwrap_or(8),
            object_type: int("RDB$OBJECT_TYPE").unwrap_or(0),
        });
    }
    out
}

/// RDB$SCHEMAS: a schema's security class and owner.
fn schema_class_owner(image: &fire_crab_ods::Image, page_size: usize, schema: &str) -> (Option<String>, Option<String>) {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$SCHEMAS") else { return (None, None) };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    for r in &rows {
        let text = |n: &str| match at(n).and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        if text("RDB$SCHEMA_NAME").as_deref() == Some(schema) {
            return (text("RDB$SECURITY_CLASS"), text("RDB$OWNER_NAME"));
        }
    }
    (None, None)
}

/// RDB$SECURITY_CLASS and RDB$OWNER_NAME of one row of a system table,
/// found by its name column.
fn table_class_owner(
    image: &fire_crab_ods::Image,
    page_size: usize,
    table: &str,
    name_col: &str,
    name: &str,
) -> (Option<String>, Option<String>) {
    let Some((cols, rows)) = sys_rows(image, page_size, table) else { return (None, None) };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    for r in &rows {
        let text = |n: &str| match at(n).and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        if text(name_col).as_deref() == Some(name) {
            return (text("RDB$SECURITY_CLASS"), text("RDB$OWNER_NAME"));
        }
    }
    (None, None)
}

/// The RDB$FIELD_SOURCE a column points at, as stored (a named domain or
/// the engine's RDB$n).
fn orig_source_name(image: &fire_crab_ods::Image, page_size: usize, rel: &str, col: &str) -> String {
    column_source_of(image, page_size, rel, col).unwrap_or_default()
}

/// Per column of a relation: the column-level DEFAULT (BLR, NUL-terminated
/// source) and the update flag, from RDB$RELATION_FIELDS.
struct ColMeta {
    name: String,
    default: Option<(Vec<u8>, Vec<u8>)>,
    update_flag: i32,
}

fn relation_field_meta(image: &fire_crab_ods::Image, page_size: usize, rel: &str) -> Vec<ColMeta> {
    let mut out = Vec::new();
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$RELATION_FIELDS") else { return out };
    let Some(rfrel) = fire_crab_ods::resolve_relation(image, page_size, "RDB$RELATION_FIELDS") else { return out };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    for r in &rows {
        let text = |n: &str| match at(n).and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        if text("RDB$RELATION_NAME").as_deref() != Some(rel) {
            continue;
        }
        let Some(name) = text("RDB$FIELD_NAME") else { continue };
        let blob = |n: &str, nul: bool| -> Option<Vec<u8>> {
            match at(n).and_then(|i| r.values.get(i)) {
                Some(fire_crab_ods::format::Value::Blob(_, num)) => {
                    fire_crab_blb::read_blob_content(image, page_size, rfrel, *num).map(|mut d| {
                        if nul {
                            d.push(0);
                        }
                        d
                    })
                }
                _ => None,
            }
        };
        let default = blob("RDB$DEFAULT_VALUE", false).map(|b| (b, blob("RDB$DEFAULT_SOURCE", true).unwrap_or_default()));
        let update_flag = match at("RDB$UPDATE_FLAG").and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Int(v)) => *v as i32,
            _ => 1,
        };
        out.push(ColMeta { name, default, update_flag });
    }
    out
}

/// XDR-encode one row (canonical.cpp seen from its output): values in
/// field order, then one 4-byte null indicator per field.
fn xdr_row(image: &[u8], cols: &[Col], nulls_at: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    // THE BITMAP BIT IS THE DESCRIPTOR INDEX, NOT THE EMITTED INDEX -
    // with blobs sorted first the two part company, and reading the
    // wrong bit made a NULL blob look live (quad 0:0, "unreadable")
    let null = |bit: usize| {
        image.get(nulls_at + bit / 8).is_some_and(|b| b & (1 << (bit % 8)) != 0)
    };
    for c in cols.iter() {
        if c.computed {
            continue; // no bytes: gbak's message leaves a computed field out
        }
        let off = c.desc.offset as usize;
        let is_null = null(c.bitmap_bit);
        match c.desc.dtype {
            dtype::SHORT => {
                let v = if is_null || image.len() < off + 2 {
                    0
                } else {
                    i16::from_le_bytes([image[off], image[off + 1]]) as i32
                };
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::LONG => {
                let v = if is_null || image.len() < off + 4 {
                    0
                } else {
                    i32::from_le_bytes(image[off..off + 4].try_into().ok()?)
                };
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::INT64 => {
                let v = if is_null || image.len() < off + 8 {
                    0
                } else {
                    i64::from_le_bytes(image[off..off + 8].try_into().ok()?)
                };
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::VARYING => {
                // stored: u16 LE length + bytes; XDR: u32 BE length +
                // bytes padded to 4
                let (len, bytes): (usize, &[u8]) = if is_null || image.len() < off + 2 {
                    (0, &[])
                } else {
                    let n = u16::from_le_bytes([image[off], image[off + 1]]) as usize;
                    let end = (off + 2 + n).min(image.len());
                    (end - off - 2, &image[off + 2..end])
                };
                out.extend_from_slice(&(len as u32).to_be_bytes());
                out.extend_from_slice(bytes);
                out.extend(std::iter::repeat(0u8).take((4 - len % 4) % 4));
            }
            dtype::TEXT => {
                // fixed n bytes, padded to 4 (xdr opaque)
                let n = c.desc.length as usize;
                if is_null || image.len() < off + n {
                    out.extend(std::iter::repeat(b' ').take(n));
                } else {
                    out.extend_from_slice(&image[off..off + n]);
                }
                out.extend(std::iter::repeat(0u8).take((4 - n % 4) % 4));
            }
            // the wider scalar types, canonical XDR (common/xdr.cpp
            // xdr_datum): 4-byte and 8-byte quantities big-endian, a
            // timestamp as its two longs, a boolean as one opaque byte
            // padded to four
            dtype::REAL | dtype::SQL_DATE | dtype::SQL_TIME => {
                let v = if is_null || image.len() < off + 4 {
                    0
                } else {
                    u32::from_le_bytes(image[off..off + 4].try_into().ok()?)
                };
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::DOUBLE => {
                let v = if is_null || image.len() < off + 8 {
                    0
                } else {
                    u64::from_le_bytes(image[off..off + 8].try_into().ok()?)
                };
                out.extend_from_slice(&v.to_be_bytes());
            }
            dtype::TIMESTAMP => {
                let (d, t) = if is_null || image.len() < off + 8 {
                    (0u32, 0u32)
                } else {
                    (
                        u32::from_le_bytes(image[off..off + 4].try_into().ok()?),
                        u32::from_le_bytes(image[off + 4..off + 8].try_into().ok()?),
                    )
                };
                out.extend_from_slice(&d.to_be_bytes());
                out.extend_from_slice(&t.to_be_bytes());
            }
            dtype::BOOLEAN => {
                let v = if is_null || image.len() < off + 1 { 0 } else { image[off] };
                out.extend_from_slice(&[v, 0, 0, 0]);
            }
            dtype::BLOB | dtype::ARRAY => {
                // the QUAD, canonicalized as two big-endian longs of its
                // two stored little-endian words - measured: the first
                // blob of relation 128 rides as 00000080 00000000
                let (hi, lo) = if is_null || image.len() < off + 8 {
                    (0u32, 0u32)
                } else {
                    (
                        u32::from_le_bytes(image[off..off + 4].try_into().ok()?),
                        u32::from_le_bytes(image[off + 4..off + 8].try_into().ok()?),
                    )
                };
                out.extend_from_slice(&hi.to_be_bytes());
                out.extend_from_slice(&lo.to_be_bytes());
            }
            _ => return None,
        }
    }
    for c in cols.iter() {
        if c.computed {
            continue;
        }
        let flag: u32 = if null(c.bitmap_bit) { 0xffff_ffff } else { 0 };
        out.extend_from_slice(&flag.to_be_bytes());
    }
    Some(out)
}

/// A `ctime`-shaped stamp, UTC (the same deviation the service
/// timestamps state: fire-crab has no timezone database).
fn backup_date(now_secs: i64) -> String {
    // civil-from-days, Howard Hinnant's algorithm
    let days = now_secs.div_euclid(86400);
    let rem = now_secs.rem_euclid(86400);
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let wd = (days + 4).rem_euclid(7); // 1970-01-01 was a Thursday
    const WD: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MO: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:2} {:02}:{:02}:{:02} {}",
        WD[wd as usize],
        MO[(m - 1) as usize],
        d,
        h,
        mi,
        s,
        y
    )
}

/// What the backup REFUSED and why - one line for the service trace.
#[derive(Debug)]
pub struct Refused(pub String);

/// Write a `.fbk` of the database image. `db_path` and `fbk_path` are
/// carried in the header attributes exactly as gbak carries them;
/// `now_secs` stamps the backup date.
pub fn write_backup(
    image: &fire_crab_ods::Image,
    page_size: usize,
    db_path: &str,
    fbk_path: &str,
    now_secs: i64,
) -> Result<Vec<u8>, Refused> {
    write_backup_verbose(image, page_size, db_path, fbk_path, now_secs, &mut Vec::new())
}

/// [write_backup] with gbak's own commentary: every line the engine's
/// `-v` stream prints for the work THIS writer performs is pushed to
/// `log`, phrased from the live captures (the message text carries the
/// `gbak:` prefix on the wire - fbsvcmgr trims the framing space, the
/// gbak client does not). The category headers are UNCONDITIONAL, as
/// the engine's are - "writing functions" prints over an empty set -
/// which is honest here because the surface check above refuses any
/// database where those sets are NOT empty. Per-record lines print only
/// for records actually written; this writer emits no privilege
/// records, so no privilege lines - the one difference from the
/// engine's stream on the same source, and the gate's recorded filter.
pub fn write_backup_verbose(
    image: &fire_crab_ods::Image,
    page_size: usize,
    db_path: &str,
    fbk_path: &str,
    now_secs: i64,
    log: &mut Vec<String>,
) -> Result<Vec<u8>, Refused> {
    let head = image
        .page(0)
        .and_then(fire_crab_ods::header::HeaderPage::decode)
        .ok_or_else(|| Refused("not a database image".into()))?;

    // THE SURFACE CHECK, first and fail-closed: anything present that
    // this writer cannot carry refuses the whole backup. Each check
    // resolves its system relation and its RDB$SYSTEM_FLAG column BY
    // NAME - relation ids and field positions are ODS facts the check
    // must read, not guess (RDB$GENERATORS is relation 20, not the 10
    // a first guess said, and the gate caught it).
    // (the surface check's last tenant, shadows, rides now -
    // read_shadow_files refuses the non-shadow RDB$FILES shapes typed)
    // CONSTRAINTS are checked by TYPE: NOT NULL and PRIMARY KEY ride the
    // file; UNIQUE / FOREIGN KEY / CHECK constraints are their own
    // slices (an FK needs cross-table restore ordering, a UNIQUE
    // constraint is more than its index - dropping either silently
    // changes what the schema MEANS).
    let constraints = read_constraints(image, page_size)?;
    // the RDB$CHECK_CONSTRAINTS rows ride verbatim, catalog order
    let chk_rows: Vec<(String, String)> = sys_rows(image, page_size, "RDB$CHECK_CONSTRAINTS")
        .map(|(ccols, crows)| {
            let cat = |n: &str| {
                ccols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i)
            };
            let (Some(cn), Some(tn)) = (cat("RDB$CONSTRAINT_NAME"), cat("RDB$TRIGGER_NAME"))
            else {
                return Vec::new();
            };
            crows
                .iter()
                .filter_map(|r| {
                    let c = text_opt(r, Some(cn))?;
                    let t = text_opt(r, Some(tn))?;
                    // system tables' own constraints stay home
                    if c.starts_with("RDB$") { None } else { Some((c, t)) }
                })
                .collect()
        })
        .unwrap_or_default();
    let triggers = read_triggers(image, page_size)?;
    let procedures = read_procedures(image, page_size)?;
    let functions = read_functions(image, page_size)?;
    let packages = read_packages(image, page_size)?;
    // ...and the INDEXES, per relation, segments in order
    let indexes = read_indexes(image, page_size)?;
    // ...and USER DOMAINS: this writer invents its column sources
    // (RDB$1, RDB$2, ...), so a named domain would restore as a plain
    // type - the data right, the schema silently changed. Refuse.
    if let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FIELDS") {
        let name_at = cols
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case("RDB$FIELD_NAME"))
            .map(|(_, i)| *i);
        for r in &rows {
            if let Some(fire_crab_ods::format::Value::Text(t)) =
                name_at.and_then(|i| r.values.get(i))
            {
                let t = t.trim_end();
                // (named domains RIDE now - read_named_domains carries
                // them whole, refusing DEFAULT/CHECK/computed/array)
                // a COMMENT on an invented RDB$n domain cannot follow
                // the renumbering a restore performs - refuse typed
                if t.starts_with("RDB$")
                    && catalog_description(image, page_size, "RDB$FIELDS", &[("RDB$FIELD_NAME", t)])
                        .is_some()
                {
                    return Err(Refused(format!(
                        "domain {}: a COMMENT on an invented domain is outside this backup's surface",
                        t
                    )));
                }
            }
        }
    }
    let all_rels: Vec<(u16, String, bool, i64)> = user_tables(image, page_size)?;
    let user_rels: Vec<(u16, String)> = all_rels
        .iter()
        .filter(|(_, _, v, _)| !v)
        .map(|(i, n, _, _)| (*i, n.clone()))
        .collect();
    let view_rels: Vec<(u16, String)> = all_rels
        .iter()
        .filter(|(_, _, v, _)| *v)
        .map(|(i, n, _, _)| (*i, n.clone()))
        .collect();

    let mut out = Vec::new();
    // --- rec_burp: the program attributes, pinned against FB6 ---------
    Rec::new(&mut out, rec::BURP)
        .int(2, 12) // att_backup_format - version 12
        .int(4, 1) // att_backup_compress
        .int(5, 1) // att_backup_transportable
        .int(6, 262_144) // att_backup_blksize
        .int(8, 1) // att_backup_volume
        .text(7, fbk_path) // att_backup_file
        .text(1, &backup_date(now_secs)) // att_backup_date
        .end();
    // --- rec_physical_db ----------------------------------------------
    Rec::new(&mut out, rec::PHYSICAL_DB)
        .int(14, 3) // SQL dialect
        .int(5, page_size as i32) // att_page_size
        .int(8, 20_000) // att_sweep_interval (gbak snapshots the default)
        .int(12, i32::from(head.flags & fire_crab_ods::header::hdr_flags::FORCE_WRITE != 0))
        .text(1, db_path) // att_file_name
        .end();
    // --- rec_database ---------------------------------------------------
    // the DEFAULT publication's two flags ride HERE (atts 20/21) - the
    // system row itself never gets a record, measured
    let (pub_active, pub_auto, pub_tables) = default_publication(image, page_size);
    Rec::new(&mut out, rec::DATABASE)
        .text(11, "NONE") // att_database_dfl_charset
        .byte(20, pub_active)
        .byte(21, pub_auto)
        .end();
    // --- rec_schema: PUBLIC ----------------------------------------------
    log.push("gbak:writing schemas".into());
    log.push("gbak:writing schema \"PUBLIC\"".into());
    {
        // att 5 the schema's security class, att 6 its owner (measured on
        // the engine's stream: `PUBLIC SQL$249 SYSDBA`)
        let (sclass, sowner) = schema_class_owner(image, page_size, "PUBLIC");
        let mut sr = Rec::new(&mut out, rec::SCHEMA).text(1, "PUBLIC");
        if let Some(c) = &sclass {
            sr = sr.text(5, c);
        }
        if let Some(o) = &sowner {
            sr = sr.text(6, o);
        }
        sr.end();
    }

    // --- the relations' columns, and their invented domains --------------
    let field_cats = read_field_cats(image, page_size);
    let mut rel_cols: Vec<(u16, String, Vec<Col>)> = Vec::new();
    let mut next_source = 1usize;
    // the highest real RDB$<n> a column keeps - the invented names
    // (parameters, arguments, view expressions) continue past it
    let mut real_max = 0usize;
    for (id, name) in &user_rels {
        let formats = fire_crab_ods::relation_formats(image, page_size, *id);
        let descs = formats
            .iter()
            .max_by_key(|(n, _)| *n)
            .map(|(_, d)| d.clone())
            .ok_or_else(|| Refused(format!("relation {} has no format", name)))?;
        let names = fire_crab_ods::catalog::relation_columns(image, page_size, name);
        if names.len() != descs.len() {
            return Err(Refused(format!(
                "relation {}: {} columns, {} descriptors - a computed or dropped column shape",
                name,
                names.len(),
                descs.len()
            )));
        }
        let not_nulls = not_null_columns(image, page_size, name);
        let col_meta = relation_field_meta(image, page_size, name);
        let mut cols = Vec::new();
        // THE DESCRIPTOR IS THE COLUMN'S FIELD ID, NOT ITS POSITION: a
        // gbak-restored table numbers its fields in restore order
        // (PROJ_DEPT_BUDGET: FISCAL_YEAR is position 0, field id 1;
        // PROJECTED_BUDGET position 4, field id 0), so a walk that paired
        // the i-th name with the i-th descriptor read the wrong type
        for (i, nm) in names.iter().enumerate() {
            let fid = nm.field_id as usize;
            let d = descs.get(fid).ok_or_else(|| {
                Refused(format!("relation {}: column {} has field id {} beyond its format", name, nm.name, fid))
            })?;
            // an ARRAY column rides as its element type plus dimensions
            // (gbak's fld_type / fld_dimensions / fld_ranges)
            let array = if d.dtype == dtype::ARRAY {
                Some(fire_crab_ods::ddl::array_shape(image, page_size, name, &names[i].name).ok_or_else(|| {
                    Refused(format!("relation {}: array column {} has no shape in the catalog", name, names[i].name))
                })?)
            } else {
                None
            };
            if rdb_field_type(d).is_none() && array.is_none() {
                return Err(Refused(format!(
                    "relation {}: column {} has a type outside this backup's surface",
                    name, names[i].name
                )));
            }
            // a column bound to a user-NAMED domain keeps the real
            // name through the file; invented RDB$n only for the rest
            let orig = column_source_of(image, page_size, name, &names[i].name);
            // AN AUTO-DOMAIN KEEPS ITS OWN NAME, as the engine's gbak writes
            // it (and the restore keeps it): inventing RDB$1, RDB$2, .. in
            // table-then-column order named them the file's way only while
            // the catalog rows sat in that order - a reused RDB$RELATIONS
            // slot (CUSTOMER ahead of PHONE_LIST) restored CUSTOMER.CUSTOMER
            // as RDB$10 where the engine's backup of the SAME file kept it
            // RDB$15 (measured)
            let (source, named_domain) = match orig {
                Some(o) if !o.starts_with("RDB$") => (o, true),
                Some(o) if o["RDB$".len()..].parse::<usize>().is_ok() => {
                    let n: usize = o["RDB$".len()..].parse().unwrap_or(0);
                    real_max = real_max.max(n);
                    (o, false)
                }
                _ => {
                    let s = format!("RDB${}", next_source);
                    next_source += 1;
                    (s, false)
                }
            };
            let computed = d.offset == 0 && d.length != 0;
            let meta = col_meta.iter().find(|m| m.name == names[i].name);
            cols.push(Col {
                array,
                cat: field_cats.get(&orig_source_name(image, page_size, name, &names[i].name)).cloned(),
                col_default: meta.and_then(|m| m.default.clone()),
                computed,
                update_flag: meta.map(|m| m.update_flag).unwrap_or(1),
                name: names[i].name.clone(),
                // the field id follows CREATION order - the reference
                // file's ID column keeps id 1 though its record comes
                // after the blobs'
                field_id: (fid + 1) as i32,
                bitmap_bit: fid,
                source,
                named_domain,
                position: names[i].position,
                desc: d.clone(),
                not_null: not_nulls.iter().any(|n| n == &names[i].name),
            });
        }
        // BLOBS FIRST - the measured field-record order of a real file
        // (TXT pos 1, BIN pos 2, ID pos 0), which the DATA rows follow:
        // blob quads lead the XDR row and the null flags keep the same
        // order. Stable within each group, so positions stay readable.
        cols.sort_by_key(|c| (c.desc.dtype != dtype::BLOB, c.position));
        rel_cols.push((*id, name.clone(), cols));
    }

    // the procedure parameters' invented domains continue the same
    // counter the table columns draw from; the assignment is kept so
    // the rec 28 records can name them
    next_source = next_source.max(real_max + 1);
    let mut param_domains: Vec<(String, String, String)> = Vec::new(); // (proc, param, RDB$n)
    for pr in &procedures {
        for pp in &pr.params {
            param_domains.push((pr.name.clone(), pp.name.clone(), format!("RDB${}", next_source)));
            next_source += 1;
        }
    }

    // ...and the function arguments' invented domains continue it too
    let mut fnarg_domains: Vec<(String, i64, String)> = Vec::new(); // (func, position, RDB$n)
    for fu in &functions {
        for a in &fu.args {
            if a.inline {
                continue; // a LEGACY arg types itself, no domain
            }
            fnarg_domains.push((fu.name.clone(), a.position, format!("RDB${}", next_source)));
            next_source += 1;
        }
    }

    // the VIEWS read early: an EXPRESSION column's invented domain
    // must ride the domain section below, so the counter assigns now
    let mut views = read_views(image, page_size, &view_rels, &rel_cols)?;
    for v in views.iter_mut() {
        for f in v.fields.iter_mut() {
            if f.base_field.is_empty() {
                f.source = format!("RDB${}", next_source);
                next_source += 1;
            }
        }
    }

    // --- rec_global_field: one per column, in file order ------------------
    log.push("gbak:writing domains".into());
    // the user-NAMED domains lead, real names and all - measured atts:
    // 48,1,8,10,9,11,[38 null],[35 desc],[44 prec | 41/42/43 for text]
    let named_domains = read_named_domains(image, page_size)?;
    for nd in &named_domains {
        log.push(format!("gbak:    writing domain \"PUBLIC\".\"{}\"", nd.name));
        let mut r = Rec::new(&mut out, rec::GLOBAL_FIELD)
            .text(48, "PUBLIC")
            .text(1, &nd.name)
            .int(8, nd.field_type as i32)
            .int(10, nd.length as i32)
            // att 9 is RDB$FIELD_SUB_TYPE and att 11 RDB$FIELD_SCALE (burp.h:
            // type 8, sub_type 9, length 10, scale 11) - the two rode
            // swapped for a long time, which is how every NUMERIC restored
            // as a plain BIGINT
            .int(9, nd.sub_type as i32)
            .int(11, nd.scale as i32);
        if nd.not_null {
            r = r.int(38, 1);
        }
        if let Some((blr, src)) = &nd.default {
            r = r.blob(15, blr); // att_field_default_value
            if !src.is_empty() {
                r = r.blob(39, src); // att_field_default_source2
            }
        }
        if let Some((blr, src)) = &nd.check {
            r = r.blob(20, blr); // att_field_validation_blr
            if !src.is_empty() {
                r = r.blob(36, src); // att_field_validation_source2
            }
        }
        if let Some(d) = &nd.desc {
            r = r.blob(35, d);
        }
        let r = if matches!(nd.field_type, 14 | 37) {
            r.int(41, nd.char_len.unwrap_or(nd.length) as i32)
                .int(42, 0)
                .int(43, 0)
        } else {
            r.int(44, nd.precision.unwrap_or(0) as i32)
        };
        // att_field_security_class 25 (`19 07 SQL$470`) then the owner:
        // a named domain without its class is one the engine's restore
        // grants USAGE on to PUBLIC in "adding missing privileges"
        let r = match table_class_owner(image, page_size, "RDB$FIELDS", "RDB$FIELD_NAME", &nd.name).0 {
            Some(c) => r.text(25, &c),
            None => r,
        };
        r.text(45, OWNER_NAME).end();
    }
    // the engine walks RDB$FIELDS in physical row order (`FOR X IN
    // RDB$FIELDS WITH X.RDB$SYSTEM_FLAG NE 1`), and the restore hands each
    // record without a class a fresh SQL$n in arrival order - so the
    // invented domains ride in catalog row order, not table-then-column
    // order (RDB$2/RDB$3 and RDB$10/RDB$11 swapped classes under the latter)
    let field_row_order: std::collections::HashMap<String, usize> = sys_rows(image, page_size, "RDB$FIELDS")
        .map(|(cols, rows)| {
            let at = cols.iter().find(|(c, _)| c.eq_ignore_ascii_case("RDB$FIELD_NAME")).map(|(_, i)| *i);
            rows.iter()
                .enumerate()
                .filter_map(|(i, r)| text_opt(r, at).map(|n| (n, i)))
                .collect()
        })
        .unwrap_or_default();
    let mut invented: Vec<&Col> = rel_cols
        .iter()
        .flat_map(|(_, _, cols)| cols.iter())
        .filter(|c| !c.named_domain)
        .collect();
    invented.sort_by_key(|c| field_row_order.get(&c.source).copied().unwrap_or(usize::MAX));
    {
        for c in invented {
            log.push(format!("gbak:    writing domain \"PUBLIC\".\"{}\"", c.source));
            let (t, dlen, dsub, dscale, text_like) = col_catalog_type(c);
            let cat = c.cat.as_ref();
            let is_blob = c.desc.dtype == dtype::BLOB;
            // att 9 RDB$FIELD_SUB_TYPE as the catalog stores it (NUMERIC 1 /
            // DECIMAL 2 on an exact numeric, a blob's 0/1, else 0), att 11
            // RDB$FIELD_SCALE
            let sub9 = if is_blob { dsub } else { cat.and_then(|k| k.sub_type).map(|v| v as i32).unwrap_or(dsub) };
            let mut r = Rec::new(&mut out, rec::GLOBAL_FIELD)
                .text(48, "PUBLIC")
                .text(1, &c.source)
                .int(8, t)
                .int(10, dlen)
                .int(9, sub9)
                .int(11, dscale);
            // a COMPUTED BY column: its expression (att_field_computed_blr 18,
            // att_field_computed_source2 37) rides on the domain
            if let Some((blr, src)) = cat.and_then(|k| k.computed.as_ref()) {
                r = r.blob(18, blr);
                if !src.is_empty() {
                    r = r.blob(37, src);
                }
            }
            if is_blob {
                r = r.int(12, cat.and_then(|k| k.segment_length).map(|v| v as i32).unwrap_or(80));
            }
            // an array domain carries its dimension count (att_field_dimensions
            // 29) - gbak's write_global_fields order (RDB$DIMENSIONS before
            // NULL_FLAG / CHARACTER_LENGTH)
            if let Some(sh) = &c.array {
                r = r.int(29, sh.dims.len() as i32);
            }
            // then, each only when the catalog has it (gbak: `if
            // (!X.<col>.NULL)`): character length, charset, collation,
            // precision
            let text_kind = matches!(c.desc.dtype, dtype::VARYING | dtype::TEXT) || (c.desc.dtype == dtype::ARRAY && text_like);
            if text_kind {
                r = r.int(41, cat.and_then(|k| k.char_len).map(|v| v as i32).unwrap_or(dlen));
            }
            if let Some(cs) = cat.and_then(|k| k.charset) {
                r = r.int(42, cs as i32);
            } else if text_kind || (is_blob && c.desc.sub_type == 1) {
                r = r.int(42, 0);
            }
            if let Some(co) = cat.and_then(|k| k.collation) {
                r = r.int(43, co as i32);
            } else if text_kind || (is_blob && c.desc.sub_type == 1) {
                r = r.int(43, 0);
            }
            match cat {
                Some(k) => {
                    if let Some(pr) = k.precision {
                        r = r.int(44, pr as i32);
                    }
                }
                None => {
                    if !text_kind && !is_blob {
                        r = r.int(44, 0);
                    }
                }
            }
            r.text(45, OWNER_NAME).end();
        }
    }

    // ... and one per procedure parameter, the same record family
    let param_cats = read_field_cats(image, page_size);
    for pr in &procedures {
        for pp in &pr.params {
            let dom = param_domains
                .iter()
                .find(|(a, b, _)| a == &pr.name && b == &pp.name)
                .map(|(_, _, d)| d.clone())
                .unwrap_or_default();
            log.push(format!("gbak:    writing domain \"PUBLIC\".\"{}\"", dom));
            let mut r = Rec::new(&mut out, rec::GLOBAL_FIELD)
                .text(48, "PUBLIC")
                .text(1, &dom)
                .int(8, pp.field_type as i32)
                .int(10, pp.length as i32)
                .int(9, pp.sub_type as i32)
                .int(11, pp.scale as i32);
            // 41 character length, 42 charset, 43 collation, 44 precision -
            // each only where RDB$FIELDS has it (a CHAR(5) parameter's
            // record reads `41 5, 42 0, 45 SYSDBA`: no collation, no
            // precision; a NUMERIC's reads `44 12`)
            match param_cats.get(&pp.source) {
                Some(k) => {
                    if let Some(v) = k.char_len {
                        r = r.int(41, v as i32);
                    }
                    if let Some(v) = k.charset {
                        r = r.int(42, v as i32);
                    }
                    if let Some(v) = k.collation {
                        r = r.int(43, v as i32);
                    }
                    if let Some(v) = k.precision {
                        r = r.int(44, v as i32);
                    }
                }
                None => {
                    if matches!(pp.field_type, 14 | 37) {
                        r = r.int(41, pp.length as i32).int(42, 0);
                    } else {
                        r = r.int(44, pp.precision.unwrap_or(0) as i32);
                    }
                }
            }
            r.text(45, OWNER_NAME).end();
        }
    }

    // ... and one per function argument - the argument row's own type
    // columns are NULL in a real catalog (measured), the domain is the
    // type, so the invented domain carries the resolved facts
    for fu in &functions {
        for a in &fu.args {
            if a.inline {
                continue;
            }
            let dom = fnarg_domains
                .iter()
                .find(|(n, p, _)| n == &fu.name && *p == a.position)
                .map(|(_, _, d)| d.clone())
                .unwrap_or_default();
            log.push(format!("gbak:    writing domain \"PUBLIC\".\"{}\"", dom));
            let r = Rec::new(&mut out, rec::GLOBAL_FIELD)
                .text(48, "PUBLIC")
                .text(1, &dom)
                .int(8, a.field_type as i32)
                .int(10, a.length as i32)
                .int(9, 0)
                .int(11, a.scale as i32);
            if a.field_type == 37 || a.field_type == 14 {
                r.int(41, a.length as i32).int(42, 0).int(43, 0).text(45, OWNER_NAME).end()
            } else {
                r.int(44, 0).text(45, OWNER_NAME).end()
            }
        }
    }

    // ... and one per EXPRESSION view column, carrying the
    // expression's own resolved type
    for v in &views {
        for f in &v.fields {
            if !f.base_field.is_empty() {
                continue;
            }
            log.push(format!("gbak:    writing domain \"PUBLIC\".\"{}\"", f.source));
            let mut r = Rec::new(&mut out, rec::GLOBAL_FIELD)
                .text(48, "PUBLIC")
                .text(1, &f.source)
                .int(8, f.ftype)
                .int(10, f.length)
                .int(9, f.sub_type)
                .int(11, f.scale);
            if let Some(cb) = &f.computed_blr {
                r = r.blob(18, cb);
            }
            if f.ftype == 37 || f.ftype == 14 {
                r.int(41, f.length).int(42, 0).int(43, 0).text(45, OWNER_NAME).end()
            } else {
                r.int(44, f.precision.unwrap_or(0) as i32).text(45, OWNER_NAME).end()
            }
        }
    }

    // --- per relation: rec_relation + fields + end -----------------------
    // RDB$FIELD_DIMENSIONS, one record per dimension of each array domain,
    // right after the global fields (gbak's write_field_dimensions; no
    // verbose line of its own)
    for (_, _, cols) in &rel_cols {
        let mut by_pos: Vec<&Col> = cols.iter().filter(|c| c.array.is_some()).collect();
        by_pos.sort_by_key(|c| c.position);
        for c in by_pos {
            if let Some(sh) = &c.array {
                for (i, (lo, hi)) in sh.dims.iter().enumerate() {
                    // the schema attribute leads (measured: `18 30 06 PUBLIC 01 05
                    // RDB$4 1d.. 20.. 21..`) - without it the restored row has
                    // no RDB$SCHEMA_NAME and the extractor prints `[]`
                    Rec::new(&mut out, rec::FIELD_DIMENSIONS)
                        .text(48, "PUBLIC")
                        .text(1, &c.source)
                        .int(29, i as i32) // RDB$DIMENSION counts from 0
                        .int(32, *lo) // att_field_range_low
                        .int(33, *hi) // att_field_range_high
                        .end();
                }
            }
        }
    }
    log.push("gbak:writing shadow files".into());
    for (path, shadow, flags) in read_shadow_files(image, page_size)? {
        log.push(format!("gbak:    writing shadow file \"{}\"", path));
        Rec::new(&mut out, rec::FILES)
            .text(1, &path)
            .int(2, 0) // att_file_sequence
            .int(3, 0) // att_file_start
            .int(4, 0) // att_file_length
            .int(5, flags as i32)
            .int(6, shadow as i32)
            .end();
    }
    log.push("gbak:writing character sets".into());
    log.push("gbak:writing collations".into());
    log.push("gbak:writing tables".into());
    // ONE PASS IN CATALOG ORDER, views in place: gbak's write_relations
    // walks RDB$RELATIONS and writes a view where it finds it, so a
    // view created between two tables restores between them (measured:
    // PHONE_LIST is relation 132 in the engine's restore of this
    // database, PROJECT 133 - the previous tables-then-views order
    // shifted every id after it)
    for (rid, rname, is_view, _) in &all_rels {
        if *is_view {
            let Some(v) = views.iter().find(|v| &v.name == rname) else { continue };
            log.push(format!("gbak:    writing view \"PUBLIC\".\"{}\"", v.name));
            // measured order on the engine's view record: 21 1 2 16 8 14 12 18
            // - the security class rides after the flags, the owner after
            // the source
            let (vclass, vowner) = table_class_owner(image, page_size, "RDB$RELATIONS", "RDB$RELATION_NAME", &v.name);
            let mut vr = Rec::new(&mut out, rec::RELATION)
                .text(21, "PUBLIC")
                .text(1, &v.name)
                .blob(2, &v.blr)
                .int(16, 1);
            if let Some(c) = &vclass {
                vr = vr.text(8, c);
            }
            vr = vr.blob(14, &v.source);
            if let Some(o) = &vowner {
                vr = vr.text(12, o);
            }
            vr = vr.int(18, 1); // relation type: view
            if let Some(d) = catalog_description(
                image,
                page_size,
                "RDB$RELATIONS",
                &[("RDB$RELATION_NAME", &v.name)],
            ) {
                vr = vr.blob(13, &d);
            }
            vr.end();
            for (i, f) in v.fields.iter().enumerate() {
                log.push(format!("gbak:         writing column \"{}\"", f.name));
                let r = Rec::new(&mut out, rec::FIELD)
                    .text(1, &f.name)
                    .text(48, "PUBLIC")
                    .text(2, &f.source)
                    .int(13, f.position as i32)
                    .int(8, f.ftype)
                    .int(10, f.length)
                    .int(9, 0)
                    .int(11, f.scale)
                    // att_field_number - what the restore derives the
                    // relation's RDB$FIELD_ID from; without it the field
                    // vector sizes to ZERO and every column vanishes
                    .int(22, (i + 1) as i32);
                let r = match catalog_description(
                    image,
                    page_size,
                    "RDB$RELATION_FIELDS",
                    &[("RDB$RELATION_NAME", &v.name), ("RDB$FIELD_NAME", &f.name)],
                ) {
                    Some(d) => r.blob(35, &d),
                    None => r,
                };
                if f.base_field.is_empty() {
                    // an EXPRESSION column, the measured shape: read-only,
                    // context 0, computed_flag 1, and NO base-field att
                    r.int(34, 0).int(4, 0).int(23, 1).end();
                } else {
                    r.int(34, 1) // att_field_update_flag
                        .int(4, f.view_context as i32) // att_view_context
                        .text(3, &f.base_field)
                        .end();
                }
            }
            for (rel, ctx, cname) in &v.contexts {
                Rec::new(&mut out, rec::VIEW)
                    .text(20, "PUBLIC")
                    .text(8, rel)
                    .int(9, *ctx as i32)
                    .text(10, cname)
                    .int(11, 0)
                    .end();
            }
            out.push(rec::RELATION_END);
            continue;
        }
        let Some((_, name, cols)) = rel_cols.iter().find(|(id, ..)| id == rid) else { continue };
        log.push(format!("gbak:    writing table \"PUBLIC\".\"{}\"", name));
        for c in cols.iter() {
            log.push(format!("gbak:         writing column \"{}\"", c.name));
        }
        let rtype = all_rels
            .iter()
            .find(|(_, n, ..)| n == name)
            .map(|t| t.3)
            .unwrap_or(0);
        let mut r = Rec::new(&mut out, rec::RELATION)
            .text(21, "PUBLIC")
            .text(1, name)
            .int(16, 1); // att_relation_flags (pinned from the reference file)
        // att_relation_security_class 8 and att_relation_owner_name 12
        // (`08 07 SQL$565 0c 06 SYSDBA` on the engine's record) - without
        // them the restore hands the table a fresh SQL$DEFAULTn class, and
        // two tables' default classes swapped on the restored sample
        let (rclass, rowner) = table_class_owner(image, page_size, "RDB$RELATIONS", "RDB$RELATION_NAME", name);
        if let Some(c) = &rclass {
            r = r.text(8, c);
        }
        if let Some(o) = &rowner {
            r = r.text(12, o);
        }
        if rtype == 2 {
            // the EXTERNAL FILE path verbatim (att 17, measured
            // between owner and type on a real record)
            if let Some(path) = catalog_text(
                image,
                page_size,
                "RDB$RELATIONS",
                "RDB$RELATION_NAME",
                name,
                "RDB$EXTERNAL_FILE",
            ) {
                r = r.text(17, &path);
            }
        }
        let mut r = r.int(18, rtype as i32); // relation type: 0 persistent, 2 external, 4/5 GTT
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$RELATIONS",
            &[("RDB$RELATION_NAME", name)],
        ) {
            r = r.blob(13, &d); // att_relation_description2
        }
        r.end();
        for c in cols.iter() {
            // att 9 / att 11 - see the global-field record above, and
            // the recorded defect there
            let att9 = if c.desc.dtype == dtype::BLOB {
                c.desc.sub_type as i32
            } else {
                c.desc.scale as i32
            };
            let (lt, llen, lsub, lscale, ltext) = col_catalog_type(c);
            let _ = att9;
            let is_blob = c.desc.dtype == dtype::BLOB;
            let lsub = if is_blob { lsub } else { c.cat.as_ref().and_then(|k| k.sub_type).map(|v| v as i32).unwrap_or(lsub) };
            let mut r = Rec::new(&mut out, rec::FIELD)
                .text(1, &c.name)
                .text(48, "PUBLIC")
                .text(2, &c.source)
                .int(13, c.position as i32)
                .int(8, lt)
                .int(10, llen)
                .int(9, lsub)
                .int(11, lscale)
                .int(22, c.field_id)
                .int(24, 0)
                .int(34, c.update_flag);
            if c.not_null {
                // att 38 - the field-level NULL_FLAG the reference file
                // carries on its NOT NULL column
                r = r.int(38, 1);
            }
            if let Some(d) = catalog_description(
                image,
                page_size,
                "RDB$RELATION_FIELDS",
                &[("RDB$RELATION_NAME", name), ("RDB$FIELD_NAME", &c.name)],
            ) {
                r = r.blob(35, &d); // att_field_description2
            }
            let mut r = match c.desc.dtype {
                dtype::VARYING | dtype::TEXT => r.int(42, 0).int(43, 0),
                dtype::ARRAY if ltext => r.int(42, 0).int(43, 0),
                dtype::BLOB if c.desc.sub_type == 1 => r.int(42, 0).int(43, 0),
                _ => r.int(43, 0),
            };
            // a COLUMN-level DEFAULT: its BLR (att_field_default_value 15)
            // and source (att_field_default_source 39)
            if let Some((blr, src)) = &c.col_default {
                r = r.blob(15, blr);
                if !src.is_empty() {
                    r = r.blob(39, src);
                }
            }
            // a computed column is flagged (att_field_computed_flag 23)
            if c.computed {
                r = r.int(23, 1);
            }
            // an array field: its dimension count and per-dimension bounds
            // (gbak's FLD_array block, after the character set)
            if let Some(sh) = &c.array {
                r = r.int(29, sh.dims.len() as i32);
                for (lo, hi) in &sh.dims {
                    r = r.int(32, *lo).int(33, *hi); // att_field_range_low / _high
                }
            }
            r.end();
        }
        out.push(rec::RELATION_END);
    }

    // --- the VIEWS: relation records with the two blobs, their fields
    // referencing the BASE columns' domains (or the expression
    // domains minted above), and the context records

    // --- per relation: the data ------------------------------------------
    log.push("gbak:writing types".into());
    log.push("gbak:writing filters".into());
    for fl in read_filters(image, page_size)? {
        log.push(format!("gbak:    writing filter \"{}\"", fl.name));
        let mut r = Rec::new(&mut out, rec::FILTER)
            .text(6, &fl.name)
            .text(8, &fl.module)
            .text(9, &fl.entrypoint)
            .int(10, fl.input_sub_type as i32)
            .int(11, fl.output_sub_type as i32);
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$FILTERS",
            &[("RDB$FUNCTION_NAME", &fl.name)],
        ) {
            r = r.blob(12, &d); // att_filter_description2
        }
        r.end();
    }
    log.push("gbak:writing id generators".into());
    for g in read_generators(image, page_size)? {
        log.push(format!(
            "gbak:    writing generator \"PUBLIC\".\"{}\" value {}",
            g.name, g.value
        ));
        let mut r = Rec::new(&mut out, rec::GENERATOR)
            .text(10, "PUBLIC")
            .text(1, &g.name)
            // the engine writes the value TWICE - backup.epp puts
            // att_gen_value_int64 both inside and after its
            // !gbl_sw_meta guard, and the reference bytes carry both
            .int64(3, g.value)
            .int64(3, g.value);
        if let Some(sc) = &g.sec_class {
            r = r.text(5, sc);
        }
        if let Some(ow) = &g.owner {
            r = r.text(6, ow);
        }
        if let Some(init) = g.init {
            r = r.int64(8, init);
        }
        r = r.int(9, g.increment);
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$GENERATORS",
            &[("RDB$GENERATOR_NAME", &g.name)],
        ) {
            r = r.blob(4, &d); // att_gen_description2
        }
        r.end();
    }
    log.push("gbak:writing exceptions".into());
    for (name, msg) in read_exceptions(image, page_size)? {
        log.push(format!("gbak:writing exception \"PUBLIC\".\"{}\"", name));
        let mut r = Rec::new(&mut out, rec::EXCEPTION)
            .text(8, "PUBLIC")
            .text(1, &name)
            .text(2, &msg);
        // att_exception_security_class 6 / att_exception_owner_name 7 -
        // without an owner the engine's restore treats the exception as
        // ownerless and grants USAGE to PUBLIC in its "adding missing
        // privileges" phase, a grant the original file never had
        let (xclass, xowner) = table_class_owner(image, page_size, "RDB$EXCEPTIONS", "RDB$EXCEPTION_NAME", &name);
        if let Some(c) = xclass {
            r = r.text(6, &c);
        }
        if let Some(o) = xowner {
            r = r.text(7, &o);
        }
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$EXCEPTIONS",
            &[("RDB$EXCEPTION_NAME", &name)],
        ) {
            r = r.blob(4, &d); // att_exception_description2
        }
        r.end();
    }
    log.push("gbak:writing functions".into());
    for fu in &functions {
        log.push(match &fu.package {
            Some((pk, _)) => format!(
                "gbak:    writing function \"PUBLIC\".\"{}\".\"{}\"",
                pk, fu.name
            ),
            None => format!("gbak:    writing function \"PUBLIC\".\"{}\"", fu.name),
        });
        // att order is the engine's own, annotated off a real record:
        // schema(23), name(1), return_arg(6), type(8) - NULL prints 0 -
        // query_name(7) empty, blr(13), source(14), valid(15),
        // debug(16), secclass(17), owner(18), legacy(19),
        // deterministic(20), aggregate(24)
        let mut r = Rec::new(&mut out, rec::FUNCTION).text(23, "PUBLIC");
        if let Some((pk, _)) = &fu.package {
            r = r.text(11, pk);
        }
        r = r
            .text(1, &fu.name)
            .int(6, fu.return_arg as i32)
            .int(8, 0)
            .text(7, "");
        if let Some((_, pv)) = &fu.package {
            r = r.int(12, *pv as i32);
        }
        // an EXTERNAL function: module (4, legacy) / entry point (5) /
        // engine (10, UDR) verbatim - and NO blr or source, the
        // measured record shape
        if let Some(m) = &fu.module {
            r = r.text(4, m);
        }
        if let Some(e) = &fu.entrypoint {
            r = r.text(5, e);
        }
        if let Some(en) = &fu.engine {
            r = r.text(10, en);
        }
        if !fu.blr.is_empty() {
            r = r.blob(13, &fu.blr);
        }
        if !fu.source.is_empty() {
            r = r.blob(14, &fu.source);
        }
        if let Some(v) = fu.valid_blr {
            r = r.int(15, v as i32);
        }
        if let Some(d) = &fu.debug {
            r = r.blob(16, d);
        }
        if let Some(sc) = &fu.sec_class {
            r = r.text(17, sc);
        }
        if let Some(ow) = &fu.owner {
            r = r.text(18, ow);
        }
        if let Some(v) = fu.legacy {
            r = r.int(19, v as i32);
        }
        if let Some(v) = fu.deterministic {
            r = r.int(20, v as i32);
        }
        if let Some(v) = fu.aggregate {
            r = r.int(24, v as i32);
        }
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$FUNCTIONS",
            &[("RDB$FUNCTION_NAME", &fu.name)],
        ) {
            r = r.blob(9, &d); // att_function_description2
        }
        r.end();
        for a in &fu.args {
            log.push(match &fu.package {
                Some((pk, _)) => format!(
                    "gbak:    writing argument for function \"PUBLIC\".\"{}\".\"{}\"",
                    pk, fu.name
                ),
                None => format!(
                    "gbak:    writing argument for function \"PUBLIC\".\"{}\"",
                    fu.name
                ),
            });
            let dom = fnarg_domains
                .iter()
                .find(|(n, p, _)| n == &fu.name && *p == a.position)
                .map(|(_, _, d)| d.clone())
                .unwrap_or_default();
            // the zeroed type quintet mirrors the engine's unconditional
            // put_int32 of NULL catalog columns - the domain is the type
            let mut ar = Rec::new(&mut out, rec::FUNCTION_ARG).text(21, "PUBLIC");
            if let Some((pk, _)) = &fu.package {
                ar = ar.text(10, pk);
            }
            // a LEGACY arg's record carries its mechanism and type
            // INLINE (measured); a domain-sourced arg the zeroed
            // quintet the engine's own writer puts
            ar = ar
                .text(1, &fu.name)
                .int(2, a.position as i32)
                .int(3, a.mech.unwrap_or(0) as i32);
            if a.inline {
                ar = ar
                    .int(4, a.field_type as i32)
                    .int(5, a.scale as i32)
                    .int(6, a.length as i32)
                    .int(7, a.sub_type as i32);
                if let Some(pr) = a.precision {
                    ar = ar.int(9, pr as i32);
                }
            } else {
                ar = ar.int(4, 0).int(5, 0).int(6, 0).int(7, 0);
            }
            if let Some(an) = &a.name {
                ar = ar.text(11, an);
            }
            if !a.inline {
                ar = ar.text(22, "PUBLIC").text(12, &dom);
            }
            if let Some((blr, src)) = &a.default {
                ar = ar.blob(13, blr);
                if !src.is_empty() {
                    ar = ar.blob(14, src);
                }
            }
            if let Some(nf) = a.null_flag {
                ar = ar.int(16, nf as i32);
            }
            if let Some(am) = a.arg_mech {
                ar = ar.int(17, am as i32);
            }
            ar.end();
        }
        // rec_function_end - a bare byte, closing the args like
        // rec_procedure_end closes the params
        out.push(rec::FUNCTION_END);
    }
    log.push("gbak:writing stored procedures".into());
    for pr in &procedures {
        log.push(match &pr.package {
            Some((pk, _)) => format!(
                "gbak:writing stored procedure \"PUBLIC\".\"{}\".\"{}\"",
                pk, pr.name
            ),
            None => format!("gbak:writing stored procedure \"PUBLIC\".\"{}\"", pr.name),
        });
        let mut r = Rec::new(&mut out, rec::PROCEDURE).text(20, "PUBLIC");
        if let Some((pk, _)) = &pr.package {
            r = r.text(16, pk);
        }
        r = r
            .text(1, &pr.name)
            .int(2, pr.inputs)
            .int(3, pr.outputs)
            .blob(7, &pr.source)
            .blob(8, &pr.blr)
            .int(11, pr.ptype);
        if let Some(v) = pr.valid_blr {
            r = r.int(12, v);
        }
        if let Some(d) = &pr.debug {
            r = r.blob(13, d);
        }
        if let Some((_, pv)) = &pr.package {
            r = r.int(17, *pv as i32);
        }
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$PROCEDURES",
            &[("RDB$PROCEDURE_NAME", &pr.name)],
        ) {
            r = r.blob(5, &d); // att_procedure_description2
        }
        r.end();
        for pp in &pr.params {
            log.push(format!(
                "gbak:writing parameter \"{}\" for stored procedure",
                pp.name
            ));
            let dom = param_domains
                .iter()
                .find(|(a, b, _)| a == &pr.name && b == &pp.name)
                .map(|(_, _, d)| d.clone())
                .unwrap_or_default();
            let mut r = Rec::new(&mut out, rec::PROCEDURE_PRM)
                .text(1, &pp.name)
                .int(2, pp.number)
                .int(3, pp.ptype)
                .text(14, "PUBLIC")
                .text(4, &dom);
            if let Some((blr, src)) = &pp.default {
                r = r.blob(7, blr);
                if !src.is_empty() {
                    r = r.blob(8, src);
                }
            }
            r = r.int(11, 0);
            if let Some(d) = catalog_description(
                image,
                page_size,
                "RDB$PROCEDURE_PARAMETERS",
                &[("RDB$PROCEDURE_NAME", &pr.name), ("RDB$PARAMETER_NAME", &pp.name)],
            ) {
                r = r.blob(6, &d); // att_procedureprm_description2
            }
            r.end();
        }
        // rec_procedure_end - a bare byte, like relation_end; without
        // it the engine's reader walks the next record as this
        // procedure's trigger messages (measured desync)
        out.push(29);
    }
    log.push("gbak:writing packages".into());
    for pk in &packages {
        log.push(format!("gbak:writing package \"PUBLIC\".\"{}\"", pk.name));
        let mut r = Rec::new(&mut out, rec::PACKAGE)
            .text(10, "PUBLIC")
            .text(1, &pk.name)
            .blob(2, &pk.header)
            .blob(3, &pk.body)
            .int(4, pk.valid_body as i32);
        if let Some(sc) = &pk.sec_class {
            r = r.text(5, sc);
        }
        if let Some(ow) = &pk.owner {
            r = r.text(6, ow);
        }
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$PACKAGES",
            &[("RDB$PACKAGE_NAME", &pk.name)],
        ) {
            r = r.blob(7, &d); // att_package_description
        }
        r.end();
    }
    let tips = fire_crab_ods::tra::TipChain::read(image, page_size);
    // THE DATA PHASE WALKS THE RELATIONS IN REVERSE CREATION ORDER -
    // burp prepends each relation to its list and the data pass walks
    // the list head-first (a 3-table probe: metadata A,B,C; data
    // C,B,A). The restore maps blocks by name, so only the bytes'
    // ORDER carries the engine's shape - and the verbose stream shows
    // it.
    // views join the reverse walk with EMPTY blocks - the reference
    // file carries a relation_data + relation_end pair for a view and
    // the verbose stream stays silent about it
    let mut data_walk: Vec<(u16, &str, bool)> = rel_cols
        .iter()
        .map(|(id, n, _)| (*id, n.as_str(), false))
        .chain(views.iter().map(|v| {
            let id = view_rels
                .iter()
                .find(|(_, n)| n == &v.name)
                .map(|(i, _)| *i)
                .unwrap_or(u16::MAX);
            (id, v.name.as_str(), true)
        }))
        .collect();
    data_walk.sort_by_key(|(id, ..)| *id);
    for (_, vname, is_view) in data_walk.iter().rev() {
        if !*is_view {
            continue; // tables take the full block in the loop below
        }
        Rec::new(&mut out, rec::RELATION_DATA)
            .text(21, "PUBLIC")
            .text(1, vname)
            .end();
        out.push(rec::RELATION_END);
    }
    for (id, name, cols) in rel_cols.iter().rev() {
        Rec::new(&mut out, rec::RELATION_DATA)
            .text(21, "PUBLIC")
            .text(1, name)
            .end();
        // THE INDEXES, before the data - the reference file's own order
        // (burp.h:146: "<rel attributes> <gen id> <indices> <data>").
        // Attributes pinned from a real PK+two-index file: name(1),
        // segment count(2), inactive(3), unique(4), one att 5 PER
        // SEGMENT in key order, index type(7).
        for ix in indexes.iter().filter(|i| &i.relation == name) {
            log.push(format!("gbak:    writing index \"PUBLIC\".\"{}\"", ix.name));
            let mut r = Rec::new(&mut out, rec::INDEX)
                .text(1, &ix.name)
                .int(2, ix.segments.len() as i32)
                .int(3, 0)
                .int(4, i32::from(ix.unique));
            for seg in &ix.segments {
                r = r.text(5, seg);
            }
            r = r.int(7, ix.itype);
            if let Some((blr, src)) = &ix.expression {
                if !src.is_empty() {
                    r = r.blob(10, src); // att_index_expression_source
                }
                r = r.blob(11, blr); // att_index_expression_blr
            }
            if let Some(partner) = &ix.foreign {
                r = r.text(14, "PUBLIC").text(8, partner);
            }
            if let Some(d) = catalog_description(
                image,
                page_size,
                "RDB$INDICES",
                &[("RDB$INDEX_NAME", &ix.name)],
            ) {
                r = r.blob(9, &d); // att_index_description2
            }
            r.end();
        }
        // every format the relation has ever had, and which of them is
        // the newest - a record written under an older one is re-laid
        // into the CURRENT format in FIELD-ID order before its bytes are
        // read ([relay_image]). The emitted column order (blobs first,
        // then position) is not that order: relaying against it permuted
        // SALES on the restored sample and refused rows that were fine
        let old_formats = fire_crab_ods::relation_formats(image, page_size, *id);
        let newest_format_no = old_formats.iter().map(|(n, _)| *n).max().unwrap_or(0);
        let descs: Vec<Descriptor> = old_formats
            .iter()
            .find(|(n, _)| *n == newest_format_no)
            .map(|(_, d)| d.clone())
            .unwrap_or_else(|| cols.iter().map(|c| c.desc.clone()).collect());
        let rows = match tips.as_ref() {
            // THE LIMBO LAW RIDES THE BACKUP TOO: the engine's gbak
            // dies on "record from transaction N is stuck in limbo"
            // rather than writing a file that silently lacks the rows
            // nobody has adjudicated yet
            Some(t) => {
                fire_crab_ods::tra::visible_rows_2pc(image, page_size, *id, &descs, t, true)
                    .map_err(|tx| {
                        Refused(format!("record from transaction {} is stuck in limbo", tx))
                    })?
            }
            None => Vec::new(),
        };
        log.push(format!("gbak:    writing data for table \"PUBLIC\".\"{}\"", name));
        // the null bitmap sits at the front of the record image
        let nulls_at = 0usize;
        let _ = flag_bytes(cols.len());
        // A RECORD OLDER THAN ITS RELATION IS RE-LAID FIRST. `cols`
        // describes the NEWEST format; a record written before an
        // `ALTER ... TYPE` carries its own offsets, widths and SCALE, so
        // reading its bytes at these offsets writes a wrong value into
        // the file the client will restore from. Measured 2026-09-03:
        // an `INTEGER` -> `BIGINT` ALTER made the two pre-ALTER rows
        // restore as `0`, and an `INTEGER` -> `NUMERIC(9,2)` one made
        // them restore as their raw mantissas. [relay_image] converts
        // them, and answers `None` for a shape it cannot carry - which
        // REFUSES the backup, the same fail-closed law the rest of this
        // surface follows, rather than writing the wrong number.
        let relaid: Vec<Vec<u8>> = rows
            .iter()
            .map(|row| {
                if row.format == newest_format_no {
                    return Ok(row.image.clone());
                }
                let old = old_formats
                    .iter()
                    .find(|(n, _)| *n == row.format)
                    .map(|(_, d)| d.as_slice())
                    .ok_or_else(|| {
                        Refused(format!(
                            "relation {}: a record in format {}, which the file does not describe",
                            name, row.format
                        ))
                    })?;
                fire_crab_ods::format::relay_image(&row.image, old, &descs).ok_or_else(|| {
                    Refused(format!(
                        "relation {}: a record in the older format {} carries a field \
                         this backup cannot re-lay into the current one - a column ADDED \
                         after it was written (whose value lives in the format's DEFAULT \
                         section), or a type change outside the exact-numeric family",
                        name, row.format
                    ))
                })
            })
            .collect::<Result<_, Refused>>()?;
        for img in relaid.iter() {
            let xdr = xdr_row(img, cols, nulls_at)
                .ok_or_else(|| Refused(format!("relation {}: a row failed to encode", name)))?;
            Rec::new(&mut out, rec::DATA)
                .int(1, xdr.len() as i32) // att_data_length
                .int(17, xdr.len() as i32); // att_xdr_length
            // (Rec::int returns self; the record stays OPEN - data has
            // no att_end, the compressed block follows the data tag)
            out.push(2); // att_data_data
            out.extend_from_slice(&fire_crab_ods::sqz::pack_rle3(&xdr));
            // THE ROW'S BLOBS, each a rec_blob directly after its row
            // (put_data's own order). A NULL blob writes NO record -
            // "It will be restored as null" (backup.epp) - and its quad
            // above was zeros with the flag set.
            for c in cols.iter() {
                if c.desc.dtype != dtype::BLOB {
                    continue;
                }
                let is_null = img
                    .get(nulls_at + c.bitmap_bit / 8)
                    .is_some_and(|b| b & (1 << (c.bitmap_bit % 8)) != 0);
                let off = c.desc.offset as usize;
                if is_null || img.len() < off + 8 {
                    continue;
                }
                let rel_word = u16::from_le_bytes([img[off], img[off + 1]]);
                let recno = ((img[off + 3] as u64) << 32)
                    | u32::from_le_bytes(img[off + 4..off + 8].try_into().unwrap()) as u64;
                let blob = fire_crab_blb::read_blob(image, page_size, rel_word, recno)
                    .map_err(|e| {
                        Refused(format!("relation {}: blob {}:{} unreadable: {}", name, rel_word, recno, e))
                    })?;
                // segments() deframes SEGMENTED blobs; a STREAM blob's
                // raw bytes carry no frames, so it ships as one chunk
                // (the engine rechunks streams by max_segment itself
                // and says so in put_data's own comment)
                let is_stream = blob.header.is_stream();
                let segments: Vec<Vec<u8>> = if is_stream {
                    let c = blob.content();
                    if c.is_empty() { Vec::new() } else { vec![c] }
                } else {
                    blob.segments().map(|s| s.to_vec()).collect()
                };
                let max_seg = segments.iter().map(|s| s.len()).max().unwrap_or(0);
                if max_seg > u16::MAX as usize {
                    return Err(Refused(format!(
                        "relation {}: a blob segment larger than 64K",
                        name
                    )));
                }
                Rec::new(&mut out, rec::BLOB)
                    .int(3, c.field_id) // att_blob_field_number
                    .int(6, max_seg as i32) // att_blob_max_segment
                    .int(5, segments.len() as i32) // att_blob_number_segments
                    .int(4, i32::from(is_stream)); // att_blob_type
                // att_blob_data: a BARE tag, then u16 LE length + bytes
                // per segment - NO att_end on this record at all
                out.push(7);
                for seg in &segments {
                    out.extend_from_slice(&(seg.len() as u16).to_le_bytes());
                    out.extend_from_slice(seg);
                }
            }
            // ARRAYS: a rec_array per non-null array (gbak's put_array):
            // the field number, the dimension count, per dimension its
            // bounds, then att_blob_data with the raw slice length and -
            // the transportable form gbak writes by default - att_xdr_array
            // with the canonical slice
            for c in cols.iter() {
                let Some(sh) = &c.array else { continue };
                let is_null = img
                    .get(nulls_at + c.bitmap_bit / 8)
                    .is_some_and(|b| b & (1 << (c.bitmap_bit % 8)) != 0);
                let off = c.desc.offset as usize;
                if is_null || img.len() < off + 8 {
                    continue;
                }
                let rel_word = u16::from_le_bytes([img[off], img[off + 1]]);
                let recno = ((img[off + 3] as u64) << 32)
                    | u32::from_le_bytes(img[off + 4..off + 8].try_into().unwrap()) as u64;
                if rel_word == 0 && recno == 0 {
                    continue;
                }
                let blob = fire_crab_blb::read_blob(image, page_size, rel_word, recno)
                    .map_err(|e| Refused(format!("relation {}: array {}:{} unreadable: {}", name, rel_word, recno, e)))?;
                let content = blob.content();
                let (dims, _elen, data) = array_blob_parts(&content)
                    .ok_or_else(|| Refused(format!("relation {}: array {} has no slice header", name, c.name)))?;
                let xdr = xdr_slice(sh, data)
                    .ok_or_else(|| Refused(format!("relation {}: array {} element type outside the XDR surface", name, c.name)))?;
                let mut r = Rec::new(&mut out, rec::ARRAY)
                    .int(3, c.field_id) // att_blob_field_number
                    .int(14, dims.len() as i32); // att_array_dimensions
                for (lo, hi) in &dims {
                    r = r.int(15, *lo).int(16, *hi);
                }
                drop(r);
                out.push(7); // att_blob_data
                out.extend_from_slice(&(data.len() as u32).to_le_bytes());
                if !data.is_empty() {
                    out.push(18); // att_xdr_array
                    out.extend_from_slice(&(xdr.len() as u32).to_le_bytes());
                    out.extend_from_slice(&xdr);
                }
            }
        }
        log.push(format!("gbak:{} records written", rows.len()));
        out.push(rec::RELATION_END);
    }

    log.push("gbak:writing triggers".into());
    for t in &triggers {
        log.push(format!(
            "gbak:    writing trigger \"PUBLIC\".\"{}\"",
            t.name
        ));
        let mut r = Rec::new(&mut out, rec::TRIGGER)
            .text(20, "PUBLIC")
            .text(4, &t.name)
            .text(5, &t.relation)
            .int(6, t.sequence)
            .int(1, t.ttype as i32)
            .blob(2, &t.blr)
            .blob(10, &t.source)
            .int(8, t.system_flag)
            .int(9, t.inactive);
        if let Some(fl) = t.flags {
            r = r.int(12, fl);
        }
        if let Some(v) = t.valid_blr {
            r = r.int(13, v);
        }
        if let Some(d) = &t.debug {
            r = r.blob(14, d);
        }
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$TRIGGERS",
            &[("RDB$TRIGGER_NAME", &t.name)],
        ) {
            r = r.blob(11, &d); // att_trig_description2
        }
        r.end();
    }
    log.push("gbak:writing trigger messages".into());
    // --- rec_user_privilege: every RDB$USER_PRIVILEGES row with a grantor,
    // in catalog order (gbak's write_user_privileges, between the trigger
    // messages and the security classes). Measured record: user (1),
    // grantor (2), privilege (3), grant option (4) when not null, the
    // object's schema (10), the object (5), the field (6) when not null,
    // user type (7), object type (8).
    for pr in read_user_privileges(image, page_size) {
        log.push(format!("gbak:    writing privilege for user \"{}\"", pr.user));
        let mut r = Rec::new(&mut out, rec::USER_PRIVILEGE)
            .text(1, &pr.user)
            .text(2, &pr.grantor)
            .text(3, &pr.privilege);
        if let Some(g) = pr.grant_option {
            r = r.int(4, g as i32);
        }
        if let Some(sch) = &pr.schema {
            r = r.text(10, sch);
        }
        r = r.text(5, &pr.object);
        if let Some(f) = &pr.field {
            r = r.text(6, f);
        }
        r.int(7, pr.user_type as i32).int(8, pr.object_type as i32).end();
    }
    log.push("gbak:writing security classes".into());
    log.push("gbak:writing table constraints".into());
    // --- the table constraints, in CATALOG ROW ORDER (the engine's own
    // file order - a NOT NULL created before the PRIMARY KEY rides
    // before it). The names are the catalog's real ones now, not
    // invented: the PRIMARY KEY names its INDEX through att 6, and a
    // NOT NULL is a rel_constraint + chk_constraint pair whose second
    // record names the COLUMN.
    // ALL the rel_constraint rows first, then the ref_constraint
    // rows, then the chk_constraint rows - three blocks, the engine's
    // own file order (the reference file's NOT NULL chk pairs sit
    // AFTER the FK's ref record, not beside their rel rows)
    for c in &constraints {
        log.push(format!("gbak:writing constraint \"PUBLIC\".\"{}\"", c.name));
        let type_name = match &c.kind {
            UConsKind::PrimaryKey => "PRIMARY KEY",
            UConsKind::NotNull => "NOT NULL",
            UConsKind::Unique => "UNIQUE",
            UConsKind::Check => "CHECK",
            UConsKind::ForeignKey { .. } => "FOREIGN KEY",
        };
        let mut r = Rec::new(&mut out, rec::REL_CONSTRAINT)
            .text(7, "PUBLIC")
            .text(1, &c.name)
            .text(2, type_name)
            .text(3, &c.relation)
            .text(4, "NO")
            .text(5, "NO");
        if !matches!(c.kind, UConsKind::NotNull | UConsKind::Check) {
            r = r.text(6, &c.index);
        }
        r.end();
    }

    log.push("gbak:writing referential constraints".into());
    for c in &constraints {
        if let UConsKind::ForeignKey { uq_constraint, match_option, update_rule, delete_rule } =
            &c.kind
        {
            Rec::new(&mut out, rec::REF_CONSTRAINT)
                .text(6, "PUBLIC")
                .text(1, &c.name)
                .text(7, "PUBLIC")
                .text(2, uq_constraint)
                .text(3, match_option)
                .text(4, update_rule)
                .text(5, delete_rule)
                .end();
        }
    }
    log.push("gbak:writing check constraints".into());
    // EVERY RDB$CHECK_CONSTRAINTS row, in catalog row order - a NOT
    // NULL's names its COLUMN, a CHECK's its two CHECK_<n> triggers,
    // a referential action's the partner trigger (the reference file
    // interleaves them exactly as the catalog stores them)
    for (cname, tname) in &chk_rows {
        Rec::new(&mut out, rec::CHK_CONSTRAINT)
            .text(3, "PUBLIC")
            .text(1, cname)
            .text(2, tname)
            .end();
    }
    log.push("gbak:writing SQL roles".into());
    for (name, owner, block) in read_roles(image, page_size)? {
        log.push(format!("gbak:    writing SQL role: \"{}\"", name));
        let mut r = Rec::new(&mut out, rec::SQL_ROLES)
            .text(1, &name)
            .text(2, &owner);
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$ROLES",
            &[("RDB$ROLE_NAME", &name)],
        ) {
            r = r.blob(3, &d); // att_role_description
        }
        r.bytes(4, &block).end();
    }
    log.push("gbak:writing names mapping".into());
    for m in read_mappings(image, page_size)? {
        log.push(format!("gbak:    writing map for \"{}\"", m.name));
        let mut r = Rec::new(&mut out, rec::MAPPING)
            .text(1, &m.name)
            .text(2, &m.using_);
        if let Some(pl) = &m.plugin {
            r = r.text(3, pl);
        }
        if let Some(db) = &m.db {
            r = r.text(5, db);
        }
        r = r.text(6, &m.from_type).text(7, &m.from).int(8, m.to_type as i32);
        if let Some(to) = &m.to {
            r = r.text(9, to);
        }
        if let Some(d) = catalog_description(
            image,
            page_size,
            "RDB$AUTH_MAPPING",
            &[("RDB$MAP_NAME", &m.name)],
        ) {
            r = r.blob(10, &d);
        }
        r.end();
    }
    log.push("gbak:writing publications".into());
    for (pubname, tname) in &pub_tables {
        log.push(format!(
            "gbak:    writing publication for table \"PUBLIC\".\"{}\"",
            tname
        ));
        Rec::new(&mut out, rec::PUB_TABLE)
            .text(1, pubname)
            .text(2, tname)
            .text(3, "PUBLIC")
            .end();
    }
    log.push("gbak:writing constants".into());
    out.push(rec::END);
    // gbak pads its last block with zeros; 512 is what the reference
    // file's tail shows
    while out.len() % 512 != 0 {
        out.push(0);
    }
    Ok(out)
}

/// One user index, as the writer carries it.
struct UIndex {
    name: String,
    relation: String,
    unique: bool,
    /// RDB$INDEX_TYPE: 1 = descending
    itype: i32,
    /// segment field names, in key order
    segments: Vec<String>,
    /// the PARTNER index of a FOREIGN KEY's index (RDB$FOREIGN_KEY)
    foreign: Option<String>,
    /// an EXPRESSION index: (BLR verbatim, NUL-terminated source)
    expression: Option<(Vec<u8>, Vec<u8>)>,
}

#[derive(PartialEq)]
enum UConsKind {
    PrimaryKey,
    NotNull,
    Unique,
    Check,
    /// referenced-constraint name + MATCH/UPDATE/DELETE rules, spelled
    /// the way RDB$REF_CONSTRAINTS stores them ("FULL", "RESTRICT")
    ForeignKey {
        uq_constraint: String,
        match_option: String,
        update_rule: String,
        delete_rule: String,
    },
}

/// One table constraint, in catalog row order - which IS the file
/// order the engine writes.
struct UCons {
    kind: UConsKind,
    name: String,
    relation: String,
    /// the PRIMARY KEY's index name (att 6)
    index: String,
    /// the NOT NULL's column (RDB$CHECK_CONSTRAINTS' trigger-name slot)
    column: String,
}

/// The user constraints, typed: PRIMARY KEY rides the file, NOT NULL is
/// carried separately, and anything else refuses the backup whole.
fn read_constraints(image: &fire_crab_ods::Image, page_size: usize) -> Result<Vec<UCons>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$RELATION_CONSTRAINTS") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let (Some(name_at), Some(type_at), Some(rel_at)) = (
        at("RDB$CONSTRAINT_NAME"),
        at("RDB$CONSTRAINT_TYPE"),
        at("RDB$RELATION_NAME"),
    ) else {
        return Ok(Vec::new());
    };
    let index_at = at("RDB$INDEX_NAME");
    let text = |r: &fire_crab_ods::tra::VisibleRow, i: usize| match r.values.get(i) {
        Some(fire_crab_ods::format::Value::Text(t)) => t.trim_end().to_string(),
        _ => String::new(),
    };
    // NOT NULL constraints name their COLUMN through the check-
    // constraints table: for a NOT NULL, RDB$TRIGGER_NAME carries the
    // field name, not a trigger's
    let col_of: Vec<(String, String)> = sys_rows(image, page_size, "RDB$CHECK_CONSTRAINTS")
        .map(|(ccols, crows)| {
            let cat = |n: &str| {
                ccols
                    .iter()
                    .find(|(c, _)| c.eq_ignore_ascii_case(n))
                    .map(|(_, i)| *i)
            };
            let (Some(cn), Some(tn)) = (cat("RDB$CONSTRAINT_NAME"), cat("RDB$TRIGGER_NAME"))
            else {
                return Vec::new();
            };
            let t = |r: &fire_crab_ods::tra::VisibleRow, i: usize| match r.values.get(i) {
                Some(fire_crab_ods::format::Value::Text(t)) => t.trim_end().to_string(),
                _ => String::new(),
            };
            crows.iter().map(|r| (t(r, cn), t(r, tn))).collect()
        })
        .unwrap_or_default();
    // the FK half of the pair: RDB$REF_CONSTRAINTS names the
    // REFERENCED constraint and the rules
    let refs: Vec<(String, String, String, String, String)> =
        sys_rows(image, page_size, "RDB$REF_CONSTRAINTS")
            .map(|(rcols, rrows)| {
                let rat = |n: &str| {
                    rcols
                        .iter()
                        .find(|(c, _)| c.eq_ignore_ascii_case(n))
                        .map(|(_, i)| *i)
                };
                let t = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
                    .and_then(|i| r.values.get(i))
                {
                    Some(fire_crab_ods::format::Value::Text(t)) => t.trim_end().to_string(),
                    _ => String::new(),
                };
                let (cn, uq, mo, ur, dr) = (
                    rat("RDB$CONSTRAINT_NAME"),
                    rat("RDB$CONST_NAME_UQ"),
                    rat("RDB$MATCH_OPTION"),
                    rat("RDB$UPDATE_RULE"),
                    rat("RDB$DELETE_RULE"),
                );
                rrows
                    .iter()
                    .map(|r| (t(r, cn), t(r, uq), t(r, mo), t(r, ur), t(r, dr)))
                    .collect()
            })
            .unwrap_or_default();
    // CATALOG ROW ORDER IS THE FILE ORDER: the engine writes its
    // rel_constraint records straight off RDB$RELATION_CONSTRAINTS, so
    // a NOT NULL created before the PRIMARY KEY rides before it - the
    // verbose stream showed the order and the file agrees
    let mut out = Vec::new();
    for r in &rows {
        let rel = text(r, rel_at);
        if rel.starts_with("RDB$") || rel.starts_with("SEC$") || rel.starts_with("MON$") {
            continue; // a system table's own constraints
        }
        let kind = text(r, type_at);
        let name = text(r, name_at);
        match kind.as_str() {
            "CHECK" => out.push(UCons {
                name,
                kind: UConsKind::Check,
                relation: rel,
                index: String::new(),
                column: String::new(),
            }),
            "UNIQUE" => out.push(UCons {
                name,
                kind: UConsKind::Unique,
                relation: rel,
                index: index_at.map(|i| text(r, i)).unwrap_or_default(),
                column: String::new(),
            }),
            "FOREIGN KEY" => {
                let rf = refs
                    .iter()
                    .find(|(n, ..)| n == &name)
                    .ok_or_else(|| {
                        Refused(format!("FK {} has no RDB$REF_CONSTRAINTS row", name))
                    })?;
                // every rule rides now - a CASCADE's enforcement is a
                // system trigger, and the trigger records ride too
                out.push(UCons {
                    name,
                    kind: UConsKind::ForeignKey {
                        uq_constraint: rf.1.clone(),
                        match_option: rf.2.clone(),
                        update_rule: rf.3.clone(),
                        delete_rule: rf.4.clone(),
                    },
                    relation: rel,
                    index: index_at.map(|i| text(r, i)).unwrap_or_default(),
                    column: String::new(),
                });
            }
            "NOT NULL" => out.push(UCons {
                column: col_of
                    .iter()
                    .find(|(c, _)| c == &name)
                    .map(|(_, f)| f.clone())
                    .unwrap_or_default(),
                name,
                kind: UConsKind::NotNull,
                relation: rel,
                index: String::new(),
            }),
            "PRIMARY KEY" => out.push(UCons {
                name,
                kind: UConsKind::PrimaryKey,
                relation: rel,
                index: index_at.map(|i| text(r, i)).unwrap_or_default(),
                column: String::new(),
            }),
            other => {
                return Err(Refused(format!(
                    "a {} constraint is outside this backup's surface",
                    other
                )))
            }
        }
    }
    Ok(out)
}

/// The user indexes with their segments, key order preserved. An FK
/// index or an inactive one refuses - both are states this file format
/// slice cannot say.
fn read_indexes(image: &fire_crab_ods::Image, page_size: usize) -> Result<Vec<UIndex>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$INDICES") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let (Some(name_at), Some(rel_at)) = (at("RDB$INDEX_NAME"), at("RDB$RELATION_NAME")) else {
        return Ok(Vec::new());
    };
    let uniq_at = at("RDB$UNIQUE_FLAG");
    let type_at = at("RDB$INDEX_TYPE");
    let inactive_at = at("RDB$INDEX_INACTIVE");
    let fk_at = at("RDB$FOREIGN_KEY");
    let expr_at = at("RDB$EXPRESSION_BLR");
    let expr_src_at = at("RDB$EXPRESSION_SOURCE");
    let cond_at = at("RDB$CONDITION_BLR");
    let flag_at = at("RDB$SYSTEM_FLAG");
    let irel = fire_crab_ods::resolve_relation(image, page_size, "RDB$INDICES");
    let text = |r: &fire_crab_ods::tra::VisibleRow, i: usize| match r.values.get(i) {
        Some(fire_crab_ods::format::Value::Text(t)) => t.trim_end().to_string(),
        _ => String::new(),
    };
    let num = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i.and_then(|i| r.values.get(i)) {
        Some(fire_crab_ods::format::Value::Int(n)) => *n,
        _ => 0,
    };
    // segments: index name -> (position, field)
    let mut segs: Vec<(String, i64, String)> = Vec::new();
    if let Some((scols, srows)) = sys_rows(image, page_size, "RDB$INDEX_SEGMENTS") {
        let sat = |n: &str| scols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
        if let (Some(ix_at), Some(fld_at)) = (sat("RDB$INDEX_NAME"), sat("RDB$FIELD_NAME")) {
            let pos_at = sat("RDB$FIELD_POSITION");
            for r in &srows {
                segs.push((text(r, ix_at), num(r, pos_at), text(r, fld_at)));
            }
        }
    }
    let mut out = Vec::new();
    for r in &rows {
        let system = matches!(
            flag_at.and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Int(n)) if *n != 0
        );
        let rel = text(r, rel_at);
        if system || rel.starts_with("RDB$") || rel.starts_with("SEC$") || rel.starts_with("MON$")
        {
            continue;
        }
        let name = text(r, name_at);
        // an FK's index carries its PARTNER index name (att 8 + the
        // schema att 14, both in the reference bytes)
        let foreign = match fk_at.and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        if num(r, inactive_at) != 0 {
            return Err(Refused(format!(
                "index {} is inactive - a state this backup cannot say",
                name
            )));
        }
        if matches!(
            cond_at.and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Blob(..))
        ) {
            return Err(Refused(format!(
                "index {} is PARTIAL (a WHERE condition) - outside this backup's surface",
                name
            )));
        }
        // an EXPRESSION index rides whole: its BLR and source verbatim
        let blob_of = |i: Option<usize>, nul: bool| -> Option<Vec<u8>> {
            match (irel, i.and_then(|i| r.values.get(i))) {
                (Some(rel), Some(fire_crab_ods::format::Value::Blob(_, num))) => {
                    fire_crab_blb::read_blob_content(image, page_size, rel, *num).map(|mut d| {
                        if nul {
                            d.push(0);
                        }
                        d
                    })
                }
                _ => None,
            }
        };
        let expression = blob_of(expr_at, false)
            .map(|b| (b, blob_of(expr_src_at, true).unwrap_or_default()));
        let mut mine: Vec<(i64, String)> = segs
            .iter()
            .filter(|(ix, _, _)| ix == &name)
            .map(|(_, p, f)| (*p, f.clone()))
            .collect();
        mine.sort_by_key(|(p, _)| *p);
        out.push(UIndex {
            name,
            relation: rel,
            unique: num(r, uniq_at) != 0,
            itype: num(r, type_at) as i32,
            segments: mine.into_iter().map(|(_, f)| f).collect(),
            foreign,
            expression,
        });
    }
    Ok(out)
}

/// The NOT NULL columns of one relation - RDB$RELATION_FIELDS rows
/// whose RDB$NULL_FLAG is 1, matched by name.
fn not_null_columns(image: &fire_crab_ods::Image, page_size: usize, rel_name: &str) -> Vec<String> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$RELATION_FIELDS") else {
        return Vec::new();
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let (Some(rel_at), Some(fld_at), Some(null_at)) = (
        at("RDB$RELATION_NAME"),
        at("RDB$FIELD_NAME"),
        at("RDB$NULL_FLAG"),
    ) else {
        return Vec::new();
    };
    rows.iter()
        .filter(|r| {
            matches!(r.values.get(rel_at), Some(fire_crab_ods::format::Value::Text(t)) if t.trim_end() == rel_name)
                && matches!(r.values.get(null_at), Some(fire_crab_ods::format::Value::Int(1)))
        })
        .filter_map(|r| match r.values.get(fld_at) {
            Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        })
        .collect()
}

/// A system relation's rows plus its column-name -> value-index map -
/// what every surface check reads.
fn sys_rows(
    image: &fire_crab_ods::Image,
    page_size: usize,
    rel_name: &str,
) -> Option<(Vec<(String, usize)>, Vec<fire_crab_ods::tra::VisibleRow>)> {
    let id = fire_crab_ods::resolve_relation(image, page_size, rel_name)?;
    // a SYSTEM relation's formats are not in RDB$FORMATS - they come
    // from the sysfmt bootstrap, the same split the server reads by
    let formats = fire_crab_ods::sysfmt::system_relation_formats(image, page_size, rel_name)?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n)?;
    let tips = fire_crab_ods::tra::TipChain::read(image, page_size)?;
    let cols = fire_crab_ods::catalog::relation_columns(image, page_size, rel_name)
        .into_iter()
        .enumerate()
        .map(|(i, c)| (c.name, i))
        .collect();
    Some((
        cols,
        fire_crab_ods::tra::visible_rows(image, page_size, id, descs, &tips),
    ))
}

/// USER rows in a system relation: rows whose RDB$SYSTEM_FLAG is 0 or
/// NULL. What the surface checks count.
fn user_rows_in(image: &fire_crab_ods::Image, page_size: usize, rel_name: &str) -> u64 {
    let Some((cols, rows)) = sys_rows(image, page_size, rel_name) else {
        return 0;
    };
    let flag_at = cols
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("RDB$SYSTEM_FLAG"))
        .map(|(_, i)| *i);
    rows.iter()
        .filter(|r| {
            !matches!(
                flag_at.and_then(|i| r.values.get(i)),
                Some(fire_crab_ods::format::Value::Int(n)) if *n != 0
            )
        })
        .count() as u64
}

/// One user SEQUENCE as the backup carries it: the catalog row plus
/// the CURRENT VALUE out of the generator vector (`gen::read` - the
/// value is not a catalog column).
struct UGen {
    name: String,
    value: i64,
    init: Option<i64>,
    increment: i32,
    sec_class: Option<String>,
    owner: Option<String>,
}

/// One RDB$TRIGGERS row as the backup carries it - the CONSTRAINT
/// triggers (system flag 3 = CHECK, 4 = referential action); a USER
/// trigger (flag 0/NULL) never reaches here, the surface check
/// refuses it upstream.
struct UTrig {
    /// the PSQL source-to-BLR map (att 14) - user triggers carry one
    debug: Option<Vec<u8>>,
    name: String,
    relation: String,
    sequence: i32,
    ttype: i64,
    blr: Vec<u8>,
    /// the source text; the file carries it NUL-terminated
    source: Vec<u8>,
    system_flag: i32,
    inactive: i32,
    flags: Option<i32>,
    valid_blr: Option<i32>,
}

fn read_triggers(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UTrig>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$TRIGGERS") else {
        return Ok(Vec::new());
    };
    let trel = fire_crab_ods::resolve_relation(image, page_size, "RDB$TRIGGERS")
        .ok_or_else(|| Refused("no RDB$TRIGGERS relation".into()))?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Blob(_, num)) => {
            fire_crab_blb::read_blob_content(image, page_size, trel, *num)
        }
        _ => None,
    };
    let mut out = Vec::new();
    for r in &rows {
        let flag = int(r, at("RDB$SYSTEM_FLAG")).unwrap_or(0);
        if flag == 1 {
            continue; // real system triggers never ride (the engine's filter)
        }
        let Some(name) = text_opt(r, at("RDB$TRIGGER_NAME")) else { continue };
        let blr = blob(r, at("RDB$TRIGGER_BLR")).ok_or_else(|| {
            Refused(format!("trigger {}: its BLR blob is unreadable", name))
        })?;
        let mut source = blob(r, at("RDB$TRIGGER_SOURCE")).unwrap_or_default();
        source.push(0); // the file carries the text NUL-terminated
        let debug = blob(r, at("RDB$DEBUG_INFO"));
        out.push(UTrig {
            debug,
            relation: text_opt(r, at("RDB$RELATION_NAME")).unwrap_or_default(),
            sequence: int(r, at("RDB$TRIGGER_SEQUENCE")).unwrap_or(0) as i32,
            ttype: int(r, at("RDB$TRIGGER_TYPE")).unwrap_or(0),
            system_flag: flag as i32,
            inactive: int(r, at("RDB$TRIGGER_INACTIVE")).unwrap_or(0) as i32,
            flags: int(r, at("RDB$FLAGS")).map(|v| v as i32),
            valid_blr: int(r, at("RDB$VALID_BLR")).map(|v| v as i32),
            name,
            blr,
            source,
        });
    }
    Ok(out)
}

/// One VIEW as the backup carries it: the two blobs verbatim, the
/// fields with their base/context links, the FROM contexts.
struct UView {
    name: String,
    blr: Vec<u8>,
    /// NUL-terminated
    source: Vec<u8>,
    fields: Vec<UViewField>,
    contexts: Vec<(String, i64, String)>, // (relation, context, context name)
}

struct UViewField {
    name: String,
    position: i64,
    /// empty for an EXPRESSION column (no base - the measured record
    /// carries computed_flag 1 and NO att 3)
    base_field: String,
    view_context: i64,
    /// the writer-invented domain: the BASE column's for a plain view
    /// field, a fresh one carrying the EXPRESSION's own type otherwise
    source: String,
    ftype: i32,
    length: i32,
    scale: i32,
    sub_type: i32,
    /// the expression's BLR off the domain (expression columns only)
    computed_blr: Option<Vec<u8>>,
    precision: Option<i64>,
}

fn read_views(
    image: &fire_crab_ods::Image,
    page_size: usize,
    view_rels: &[(u16, String)],
    rel_cols: &[(u16, String, Vec<Col>)],
) -> Result<Vec<UView>, Refused> {
    if view_rels.is_empty() {
        return Ok(Vec::new());
    }
    let (rcols, rrows) = sys_rows(image, page_size, "RDB$RELATIONS")
        .ok_or_else(|| Refused("RDB$RELATIONS is unreadable".into()))?;
    let rat = |n: &str| rcols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let rels_rel = fire_crab_ods::resolve_relation(image, page_size, "RDB$RELATIONS")
        .ok_or_else(|| Refused("no RDB$RELATIONS".into()))?;
    let blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Blob(_, num)) => {
            fire_crab_blb::read_blob_content(image, page_size, rels_rel, *num)
        }
        _ => None,
    };
    // contexts, per view
    let vctx: Vec<(String, String, i64, String)> =
        sys_rows(image, page_size, "RDB$VIEW_RELATIONS")
            .map(|(vc, vr)| {
                let vat = |n: &str| {
                    vc.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i)
                };
                let vint = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
                    .and_then(|i| r.values.get(i))
                {
                    Some(fire_crab_ods::format::Value::Int(n)) => *n,
                    _ => 0,
                };
                vr.iter()
                    .filter_map(|r| {
                        Some((
                            text_opt(r, vat("RDB$VIEW_NAME"))?,
                            text_opt(r, vat("RDB$RELATION_NAME"))?,
                            vint(r, vat("RDB$VIEW_CONTEXT")),
                            text_opt(r, vat("RDB$CONTEXT_NAME")).unwrap_or_default(),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
    // fields, per view, off RDB$RELATION_FIELDS
    let (fcols, frows) = sys_rows(image, page_size, "RDB$RELATION_FIELDS")
        .ok_or_else(|| Refused("RDB$RELATION_FIELDS is unreadable".into()))?;
    let fat = |n: &str| fcols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let fint = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => *n,
        _ => 0,
    };
    let mut out = Vec::new();
    for (_, vname) in view_rels {
        let vrow = rrows
            .iter()
            .find(|r| text_opt(r, rat("RDB$RELATION_NAME")).as_deref() == Some(vname))
            .ok_or_else(|| Refused(format!("view {}: no catalog row", vname)))?;
        let blr = blob(vrow, rat("RDB$VIEW_BLR"))
            .ok_or_else(|| Refused(format!("view {}: its BLR blob is unreadable", vname)))?;
        let mut source = blob(vrow, rat("RDB$VIEW_SOURCE")).unwrap_or_default();
        source.push(0);
        let contexts: Vec<(String, i64, String)> = vctx
            .iter()
            .filter(|(v, ..)| v == vname)
            .map(|(_, r, c, n)| (r.clone(), *c, n.clone()))
            .collect();
        let mut fields = Vec::new();
        for fr in &frows {
            if text_opt(fr, fat("RDB$RELATION_NAME")).as_deref() != Some(vname) {
                continue;
            }
            let Some(fname) = text_opt(fr, fat("RDB$FIELD_NAME")) else { continue };
            let base = text_opt(fr, fat("RDB$BASE_FIELD")).unwrap_or_default();
            if base.is_empty() {
                // an EXPRESSION column: no base - its type AND its
                // expression live on its OWN RDB$n domain (measured;
                // A*2 promotes to BIGINT on the domain, and the
                // expression itself is the domain's COMPUTED_BLR,
                // subtype 2 - without it the engine answers "cannot
                // access column" to the restored view)
                let src = text_opt(fr, fat("RDB$FIELD_SOURCE")).unwrap_or_default();
                let f = field_type_of(image, page_size, &src).ok_or_else(|| {
                    Refused(format!(
                        "view {}: expression column {}: its domain {} is unreadable",
                        vname, fname, src
                    ))
                })?;
                if f.0 == 261 {
                    return Err(Refused(format!(
                        "view {}: a BLOB-typed expression column is outside this backup's surface",
                        vname
                    )));
                }
                let (computed_blr, precision) =
                    domain_computed_of(image, page_size, &src);
                let computed_blr = Some(computed_blr.ok_or_else(|| {
                    Refused(format!(
                        "view {}: expression column {}: its domain {} carries no expression",
                        vname, fname, src
                    ))
                })?);
                fields.push(UViewField {
                    name: fname,
                    position: fint(fr, fat("RDB$FIELD_POSITION")),
                    base_field: String::new(),
                    view_context: 0,
                    source: String::new(), // minted by the caller
                    ftype: f.0 as i32,
                    length: f.1 as i32,
                    scale: f.2 as i32,
                    sub_type: f.3 as i32,
                    computed_blr,
                    precision,
                });
                continue;
            }
            let ctx = fint(fr, fat("RDB$VIEW_CONTEXT"));
            // the BASE column, through the context's relation
            let base_rel = contexts
                .iter()
                .find(|(_, c, _)| *c == ctx)
                .map(|(r, ..)| r.clone())
                .ok_or_else(|| Refused(format!("view {}: context {} unknown", vname, ctx)))?;
            let bc = rel_cols
                .iter()
                .find(|(_, n, _)| n == &base_rel)
                .and_then(|(_, _, cols)| cols.iter().find(|c| c.name == base))
                .ok_or_else(|| {
                    Refused(format!("view {}: base column {}.{} not carried", vname, base_rel, base))
                })?;
            fields.push(UViewField {
                name: fname,
                position: fint(fr, fat("RDB$FIELD_POSITION")),
                base_field: base,
                view_context: ctx,
                source: bc.source.clone(),
                ftype: rdb_field_type(&bc.desc).unwrap_or(8),
                length: bc.desc.length as i32,
                scale: bc.desc.scale as i32,
                sub_type: bc.desc.sub_type as i32,
                computed_blr: None,
                precision: None,
            });
        }
        fields.sort_by_key(|f| f.position);
        out.push(UView { name: vname.clone(), blr, source, fields, contexts });
    }
    Ok(out)
}

/// One stored procedure as the backup carries it, blobs verbatim.
struct UProc {
    name: String,
    inputs: i32,
    outputs: i32,
    /// NUL-terminated, the file's own convention
    source: Vec<u8>,
    blr: Vec<u8>,
    /// RDB$DEBUG_INFO, the source map
    debug: Option<Vec<u8>>,
    /// RDB$PROCEDURE_TYPE: 1 = selectable, 2 = executable
    ptype: i32,
    valid_blr: Option<i32>,
    /// (package name, RDB$PRIVATE_FLAG) when the procedure is a member
    package: Option<(String, i64)>,
    params: Vec<UProcParam>,
}

struct UProcParam {
    name: String,
    number: i32,
    /// 0 = input, 1 = output
    ptype: i32,
    /// the param's type, read off its RDB$FIELDS row
    field_type: i64,
    length: i64,
    scale: i64,
    sub_type: i64,
    /// RDB$FIELD_PRECISION of the parameter's domain (None where NULL)
    precision: Option<i64>,
    /// RDB$FIELD_SOURCE as stored - the catalog row the parameter's
    /// attributes come from (the WRITTEN domain name is renumbered)
    source: String,
    /// DEFAULT: (value BLR, NUL-terminated `= 7` source) - dropping it
    /// silently would change every argument-less call after a restore
    default: Option<(Vec<u8>, Vec<u8>)>,
}

/// A user PSQL function off the source catalog: header facts, the two
/// blobs verbatim, and its arguments re-typed through their RDB$n
/// domains (the argument row's own FIELD_TYPE columns are NULL in a
/// real catalog - the facts live on the domain, measured).
struct UFunc {
    name: String,
    /// (package name, RDB$PRIVATE_FLAG) when the function is a member
    package: Option<(String, i64)>,
    /// an EXTERNAL function: legacy UDF module name (att 4)
    module: Option<String>,
    /// an EXTERNAL function's entry point (att 5) - the legacy symbol,
    /// or the UDR 'module!function' external name
    entrypoint: Option<String>,
    /// a UDR function's engine name (att 10)
    engine: Option<String>,
    return_arg: i64,
    valid_blr: Option<i64>,
    legacy: Option<i64>,
    deterministic: Option<i64>,
    aggregate: Option<i64>,
    sec_class: Option<String>,
    owner: Option<String>,
    source: Vec<u8>,
    blr: Vec<u8>,
    debug: Option<Vec<u8>>,
    args: Vec<UFnArg>,
}

struct UFnArg {
    position: i64,
    name: Option<String>,
    null_flag: Option<i64>,
    arg_mech: Option<i64>,
    /// RDB$MECHANISM - a LEGACY arg's by-value(0)/by-reference(1)
    mech: Option<i64>,
    /// a LEGACY arg: the type facts live INLINE on the row, no domain
    inline: bool,
    precision: Option<i64>,
    field_type: i64,
    length: i64,
    scale: i64,
    sub_type: i64,
    /// DEFAULT: (value BLR, NUL-terminated `= 42` source)
    default: Option<(Vec<u8>, Vec<u8>)>,
}

fn read_functions(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UFunc>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FUNCTIONS") else {
        return Ok(Vec::new());
    };
    let frel = fire_crab_ods::resolve_relation(image, page_size, "RDB$FUNCTIONS")
        .ok_or_else(|| Refused("no RDB$FUNCTIONS relation".into()))?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Blob(_, num)) => {
            fire_crab_blb::read_blob_content(image, page_size, frel, *num)
        }
        _ => None,
    };
    let args_of = |fn_name: &str, pkg: Option<&str>| -> Result<Vec<UFnArg>, Refused> {
        let Some((acols, arows)) = sys_rows(image, page_size, "RDB$FUNCTION_ARGUMENTS")
        else {
            return Ok(Vec::new());
        };
        let aat = |n: &str| {
            acols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i)
        };
        let aint = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
            .and_then(|i| r.values.get(i))
        {
            Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
            _ => None,
        };
        let has_blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| {
            matches!(
                i.and_then(|i| r.values.get(i)),
                Some(fire_crab_ods::format::Value::Blob(..))
            )
        };
        let mut out = Vec::new();
        for r in &arows {
            if text_opt(r, aat("RDB$FUNCTION_NAME")).as_deref() != Some(fn_name)
                || text_opt(r, aat("RDB$PACKAGE_NAME")).as_deref() != pkg
            {
                continue;
            }
            if matches!(aint(r, aat("RDB$SYSTEM_FLAG")), Some(f) if f != 0) {
                continue;
            }
            let arel = fire_crab_ods::resolve_relation(image, page_size, "RDB$FUNCTION_ARGUMENTS");
            let blob_of = |i: Option<usize>, nul: bool| -> Option<Vec<u8>> {
                match (arel, i.and_then(|i| r.values.get(i))) {
                    (Some(rel), Some(fire_crab_ods::format::Value::Blob(_, num))) => {
                        fire_crab_blb::read_blob_content(image, page_size, rel, *num).map(|mut d| {
                            if nul {
                                d.push(0);
                            }
                            d
                        })
                    }
                    _ => None,
                }
            };
            let default = blob_of(aat("RDB$DEFAULT_VALUE"), false)
                .map(|b| (b, blob_of(aat("RDB$DEFAULT_SOURCE"), true).unwrap_or_default()));
            let src = text_opt(r, aat("RDB$FIELD_SOURCE")).unwrap_or_default();
            // a LEGACY arg carries its type INLINE on the row - no
            // domain to resolve (FIELD_SOURCE is NULL, measured)
            let (f, inline) = if src.is_empty() {
                (
                    (
                        aint(r, aat("RDB$FIELD_TYPE")).unwrap_or(0),
                        aint(r, aat("RDB$FIELD_LENGTH")).unwrap_or(0),
                        aint(r, aat("RDB$FIELD_SCALE")).unwrap_or(0),
                        aint(r, aat("RDB$FIELD_SUB_TYPE")).unwrap_or(0),
                    ),
                    true,
                )
            } else {
                (
                    field_type_of(image, page_size, &src).ok_or_else(|| {
                        Refused(format!(
                            "function {}: argument domain {} is unreadable",
                            fn_name, src
                        ))
                    })?,
                    false,
                )
            };
            // a BLOB-typed argument would need quad plumbing the minted
            // domains do not speak yet - refuse, typed
            if f.0 == 261 {
                return Err(Refused(format!(
                    "function {}: a BLOB-typed argument is outside this backup's surface",
                    fn_name
                )));
            }
            out.push(UFnArg {
                position: aint(r, aat("RDB$ARGUMENT_POSITION")).unwrap_or(0),
                name: text_opt(r, aat("RDB$ARGUMENT_NAME")),
                null_flag: aint(r, aat("RDB$NULL_FLAG")),
                arg_mech: aint(r, aat("RDB$ARGUMENT_MECHANISM")),
                mech: aint(r, aat("RDB$MECHANISM")),
                inline,
                precision: aint(r, aat("RDB$FIELD_PRECISION")),
                field_type: f.0,
                length: f.1,
                scale: f.2,
                sub_type: f.3,
                default,
            });
        }
        out.sort_by_key(|a| a.position);
        Ok(out)
    };
    let mut out = Vec::new();
    for r in &rows {
        if matches!(int(r, at("RDB$SYSTEM_FLAG")), Some(f) if f != 0) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$FUNCTION_NAME")) else { continue };
        let package = text_opt(r, at("RDB$PACKAGE_NAME"))
            .map(|p| (p, int(r, at("RDB$PRIVATE_FLAG")).unwrap_or(0)));
        // MODULE_NAME/ENTRYPOINT is a legacy UDF, ENGINE_NAME a UDR:
        // the DECLARATION rides (names verbatim, no BLR) - the CODE
        // stays outside the file, exactly the engine's own carriage
        let module = text_opt(r, at("RDB$MODULE_NAME"));
        let entrypoint = text_opt(r, at("RDB$ENTRYPOINT"));
        let engine = text_opt(r, at("RDB$ENGINE_NAME"));
        let external = module.is_some() || engine.is_some();
        let blr = match blob(r, at("RDB$FUNCTION_BLR")) {
            Some(b) => b,
            None if external => Vec::new(),
            None => {
                return Err(Refused(format!(
                    "function {}: its BLR blob is unreadable",
                    name
                )))
            }
        };
        let mut source = blob(r, at("RDB$FUNCTION_SOURCE")).unwrap_or_default();
        if !external || !source.is_empty() {
            source.push(0);
        }
        let args = args_of(&name, package.as_ref().map(|(p, _)| p.as_str()))?;
        out.push(UFunc {
            return_arg: int(r, at("RDB$RETURN_ARGUMENT")).unwrap_or(0),
            valid_blr: int(r, at("RDB$VALID_BLR")),
            module,
            entrypoint,
            engine,
            legacy: int(r, at("RDB$LEGACY_FLAG")),
            deterministic: int(r, at("RDB$DETERMINISTIC_FLAG")),
            aggregate: int(r, at("RDB$AGGREGATE_FLAG")),
            sec_class: text_opt(r, at("RDB$SECURITY_CLASS")),
            owner: text_opt(r, at("RDB$OWNER_NAME")),
            debug: blob(r, at("RDB$DEBUG_INFO")),
            name,
            package,
            source,
            blr,
            args,
        });
    }
    Ok(out)
}

fn read_procedures(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UProc>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$PROCEDURES") else {
        return Ok(Vec::new());
    };
    let prel = fire_crab_ods::resolve_relation(image, page_size, "RDB$PROCEDURES")
        .ok_or_else(|| Refused("no RDB$PROCEDURES relation".into()))?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Blob(_, num)) => {
            fire_crab_blb::read_blob_content(image, page_size, prel, *num)
        }
        _ => None,
    };
    // the parameters, keyed by procedure name
    let params_of = |proc_name: &str, pkg: Option<&str>| -> Result<Vec<UProcParam>, Refused> {
        let Some((pcols, prows)) = sys_rows(image, page_size, "RDB$PROCEDURE_PARAMETERS")
        else {
            return Ok(Vec::new());
        };
        let pat = |n: &str| {
            pcols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i)
        };
        let pint = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
            .and_then(|i| r.values.get(i))
        {
            Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
            _ => None,
        };
        let mut out = Vec::new();
        for r in &prows {
            if text_opt(r, pat("RDB$PROCEDURE_NAME")).as_deref() != Some(proc_name)
                || text_opt(r, pat("RDB$PACKAGE_NAME")).as_deref() != pkg
            {
                continue;
            }
            let Some(name) = text_opt(r, pat("RDB$PARAMETER_NAME")) else { continue };
            let pprel =
                fire_crab_ods::resolve_relation(image, page_size, "RDB$PROCEDURE_PARAMETERS");
            let blob_of = |i: Option<usize>, nul: bool| -> Option<Vec<u8>> {
                match (pprel, i.and_then(|i| r.values.get(i))) {
                    (Some(rel), Some(fire_crab_ods::format::Value::Blob(_, num))) => {
                        fire_crab_blb::read_blob_content(image, page_size, rel, *num).map(|mut d| {
                            if nul {
                                d.push(0);
                            }
                            d
                        })
                    }
                    _ => None,
                }
            };
            let default = blob_of(pat("RDB$DEFAULT_VALUE"), false)
                .map(|b| (b, blob_of(pat("RDB$DEFAULT_SOURCE"), true).unwrap_or_default()));
            let src = text_opt(r, pat("RDB$FIELD_SOURCE")).unwrap_or_default();
            let f = field_type_of(image, page_size, &src).ok_or_else(|| {
                Refused(format!("parameter {}: its domain {} is unreadable", name, src))
            })?;
            out.push(UProcParam {
                name,
                number: pint(r, pat("RDB$PARAMETER_NUMBER")).unwrap_or(0) as i32,
                ptype: pint(r, pat("RDB$PARAMETER_TYPE")).unwrap_or(0) as i32,
                field_type: f.0,
                length: f.1,
                scale: f.2,
                sub_type: f.3,
                precision: read_field_cats(image, page_size).get(&src).and_then(|k| k.precision),
                source: src.clone(),
                default,
            });
        }
        out.sort_by_key(|p| (p.ptype, p.number));
        Ok(out)
    };
    let mut out = Vec::new();
    for r in &rows {
        // SYSTEM procedures (flag 1 - the RDB$BLOB_UTIL/PROFILER/SQL
        // packages) never ride, exactly the engine's filter; a USER
        // procedure living in a package refuses typed - packages are
        // their own record family
        if matches!(int(r, at("RDB$SYSTEM_FLAG")), Some(f) if f != 0) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$PROCEDURE_NAME")) else { continue };
        let package = text_opt(r, at("RDB$PACKAGE_NAME"))
            .map(|p| (p, int(r, at("RDB$PRIVATE_FLAG")).unwrap_or(0)));
        let blr = blob(r, at("RDB$PROCEDURE_BLR")).ok_or_else(|| {
            Refused(format!("procedure {}: its BLR blob is unreadable", name))
        })?;
        let mut source = blob(r, at("RDB$PROCEDURE_SOURCE")).unwrap_or_default();
        source.push(0);
        let params = params_of(&name, package.as_ref().map(|(p, _)| p.as_str()))?;
        out.push(UProc {
            inputs: int(r, at("RDB$PROCEDURE_INPUTS")).unwrap_or(0) as i32,
            outputs: int(r, at("RDB$PROCEDURE_OUTPUTS")).unwrap_or(0) as i32,
            ptype: int(r, at("RDB$PROCEDURE_TYPE")).unwrap_or(2) as i32,
            valid_blr: int(r, at("RDB$VALID_BLR")).map(|v| v as i32),
            name,
            source,
            blr,
            debug: blob(r, at("RDB$DEBUG_INFO")),
            package,
            params,
        });
    }
    Ok(out)
}

/// A user-NAMED domain off RDB$FIELDS: name, type facts, NOT NULL,
/// and its COMMENT. Domain DEFAULTs, CHECKs, computed expressions and
/// array dimensions refuse typed - each changes what the domain MEANS
/// beyond its type.
struct UNamedDomain {
    name: String,
    field_type: i64,
    length: i64,
    scale: i64,
    sub_type: i64,
    precision: Option<i64>,
    char_len: Option<i64>,
    not_null: bool,
    desc: Option<Vec<u8>>,
    /// DEFAULT: (value BLR, NUL-terminated source text)
    default: Option<(Vec<u8>, Vec<u8>)>,
    /// CHECK: (validation BLR, NUL-terminated source text)
    check: Option<(Vec<u8>, Vec<u8>)>,
}

fn read_named_domains(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UNamedDomain>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FIELDS") else {
        return Ok(Vec::new());
    };
    let frel = fire_crab_ods::resolve_relation(image, page_size, "RDB$FIELDS")
        .ok_or_else(|| Refused("no RDB$FIELDS relation".into()))?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let has_blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| {
        matches!(
            i.and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Blob(..))
        )
    };
    let mut out = Vec::new();
    for r in &rows {
        if matches!(int(r, at("RDB$SYSTEM_FLAG")), Some(f) if f != 0) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$FIELD_NAME")) else { continue };
        if name.starts_with("RDB$") || name.starts_with("SEC$") || name.starts_with("MON$") {
            continue;
        }
        for (col, what) in [
            ("RDB$COMPUTED_BLR", "a COMPUTED expression"),
            ("RDB$MISSING_VALUE", "a MISSING value"),
        ] {
            if has_blob(r, at(col)) {
                return Err(Refused(format!(
                    "domain {}: {} is outside this backup's surface",
                    name, what
                )));
            }
        }
        if int(r, at("RDB$DIMENSIONS")).unwrap_or(0) != 0 {
            return Err(Refused(format!(
                "domain {}: array dimensions are outside this backup's surface",
                name
            )));
        }
        let ft = int(r, at("RDB$FIELD_TYPE")).unwrap_or(0);
        if !matches!(ft, 7 | 8 | 16 | 14 | 37) {
            return Err(Refused(format!(
                "domain {}: field type {} is outside this backup's surface",
                name, ft
            )));
        }
        let desc = match at("RDB$DESCRIPTION").and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Blob(_, num)) => {
                fire_crab_blb::read_blob_content(image, page_size, frel, *num).map(|mut d| {
                    d.push(0);
                    d
                })
            }
            _ => None,
        };
        let blob_of = |col: &str, nul: bool| -> Option<Vec<u8>> {
            match at(col).and_then(|i| r.values.get(i)) {
                Some(fire_crab_ods::format::Value::Blob(_, num)) => {
                    fire_crab_blb::read_blob_content(image, page_size, frel, *num).map(|mut d| {
                        if nul {
                            d.push(0);
                        }
                        d
                    })
                }
                _ => None,
            }
        };
        // a DEFAULT or CHECK rides whole: the engine's own BLR verbatim
        // beside its source text - nothing recompiles
        let default = match (blob_of("RDB$DEFAULT_VALUE", false), blob_of("RDB$DEFAULT_SOURCE", true)) {
            (Some(b), Some(src)) => Some((b, src)),
            (Some(b), None) => Some((b, Vec::new())),
            _ => None,
        };
        let check = match (blob_of("RDB$VALIDATION_BLR", false), blob_of("RDB$VALIDATION_SOURCE", true)) {
            (Some(b), Some(src)) => Some((b, src)),
            (Some(b), None) => Some((b, Vec::new())),
            _ => None,
        };
        out.push(UNamedDomain {
            field_type: ft,
            length: int(r, at("RDB$FIELD_LENGTH")).unwrap_or(0),
            scale: int(r, at("RDB$FIELD_SCALE")).unwrap_or(0),
            sub_type: int(r, at("RDB$FIELD_SUB_TYPE")).unwrap_or(0),
            precision: int(r, at("RDB$FIELD_PRECISION")),
            char_len: int(r, at("RDB$CHARACTER_LENGTH")),
            not_null: int(r, at("RDB$NULL_FLAG")).unwrap_or(0) != 0,
            desc,
            default,
            check,
            name,
        });
    }
    Ok(out)
}

/// A column's ORIGINAL RDB$FIELD_SOURCE off RDB$RELATION_FIELDS - the
/// binding a named-domain column keeps through the file.
fn column_source_of(
    image: &fire_crab_ods::Image,
    page_size: usize,
    rel: &str,
    col: &str,
) -> Option<String> {
    let (cols, rows) = sys_rows(image, page_size, "RDB$RELATION_FIELDS")?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    rows.iter()
        .find(|r| {
            text_opt(r, at("RDB$RELATION_NAME")).as_deref() == Some(rel)
                && text_opt(r, at("RDB$FIELD_NAME")).as_deref() == Some(col)
        })
        .and_then(|r| text_opt(r, at("RDB$FIELD_SOURCE")))
}

/// A catalog row's RDB$DESCRIPTION blob (a COMMENT), NUL-terminated
/// like every carried source blob - matched on every (column, value)
/// pair given.
fn catalog_description(
    image: &fire_crab_ods::Image,
    page_size: usize,
    rel_name: &str,
    keys: &[(&str, &str)],
) -> Option<Vec<u8>> {
    let (cols, rows) = sys_rows(image, page_size, rel_name)?;
    let rel = fire_crab_ods::resolve_relation(image, page_size, rel_name)?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let desc_at = at("RDB$DESCRIPTION")?;
    for r in &rows {
        if keys.iter().all(|(col, val)| text_opt(r, at(col)).as_deref() == Some(*val)) {
            if let Some(fire_crab_ods::format::Value::Blob(_, num)) = r.values.get(desc_at) {
                let mut d = fire_crab_blb::read_blob_content(image, page_size, rel, *num)?;
                d.push(0);
                return Some(d);
            }
            return None;
        }
    }
    None
}

/// One text column off a catalog row matched by key column = value.
fn catalog_text(
    image: &fire_crab_ods::Image,
    page_size: usize,
    rel_name: &str,
    key_col: &str,
    key_val: &str,
    want_col: &str,
) -> Option<String> {
    let (cols, rows) = sys_rows(image, page_size, rel_name)?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    rows.iter()
        .find(|r| text_opt(r, at(key_col)).as_deref() == Some(key_val))
        .and_then(|r| text_opt(r, at(want_col)))
}

/// A domain's COMPUTED_BLR blob and precision off its RDB$FIELDS row.
fn domain_computed_of(
    image: &fire_crab_ods::Image,
    page_size: usize,
    domain: &str,
) -> (Option<Vec<u8>>, Option<i64>) {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FIELDS") else {
        return (None, None);
    };
    let Some(frel) = fire_crab_ods::resolve_relation(image, page_size, "RDB$FIELDS") else {
        return (None, None);
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    for r in &rows {
        if text_opt(r, at("RDB$FIELD_NAME")).as_deref() == Some(domain) {
            let blr = match at("RDB$COMPUTED_BLR").and_then(|i| r.values.get(i)) {
                Some(fire_crab_ods::format::Value::Blob(_, num)) => {
                    fire_crab_blb::read_blob_content(image, page_size, frel, *num)
                }
                _ => None,
            };
            let prec = match at("RDB$FIELD_PRECISION").and_then(|i| r.values.get(i)) {
                Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
                _ => None,
            };
            return (blr, prec);
        }
    }
    (None, None)
}

/// A domain's (type, length, scale, sub_type) off its RDB$FIELDS row.
fn field_type_of(
    image: &fire_crab_ods::Image,
    page_size: usize,
    domain: &str,
) -> Option<(i64, i64, i64, i64)> {
    let (cols, rows) = sys_rows(image, page_size, "RDB$FIELDS")?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    for r in &rows {
        if text_opt(r, at("RDB$FIELD_NAME")).as_deref() == Some(domain) {
            return Some((
                int(r, at("RDB$FIELD_TYPE"))?,
                int(r, at("RDB$FIELD_LENGTH")).unwrap_or(0),
                int(r, at("RDB$FIELD_SCALE")).unwrap_or(0),
                int(r, at("RDB$FIELD_SUB_TYPE")).unwrap_or(0),
            ));
        }
    }
    None
}

/// A user PACKAGE off the source catalog: the header and body sources
/// verbatim (members ride as ordinary procedure/function records with
/// their package attribute - the engine's own layout).
struct UPack {
    name: String,
    header: Vec<u8>,
    body: Vec<u8>,
    valid_body: i64,
    sec_class: Option<String>,
    owner: Option<String>,
}

fn read_packages(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UPack>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$PACKAGES") else {
        return Ok(Vec::new());
    };
    let prel = fire_crab_ods::resolve_relation(image, page_size, "RDB$PACKAGES")
        .ok_or_else(|| Refused("no RDB$PACKAGES relation".into()))?;
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let blob = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Blob(_, num)) => {
            fire_crab_blb::read_blob_content(image, page_size, prel, *num)
        }
        _ => None,
    };
    let mut out = Vec::new();
    for r in &rows {
        if matches!(int(r, at("RDB$SYSTEM_FLAG")), Some(f) if f != 0) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$PACKAGE_NAME")) else { continue };
        if !matches!(
            at("RDB$SQL_SECURITY").and_then(|i| r.values.get(i)),
            None | Some(fire_crab_ods::format::Value::Null)
        ) {
            return Err(Refused(format!(
                "package {}: SQL SECURITY is outside this backup's surface",
                name
            )));
        }
        let mut header = blob(r, at("RDB$PACKAGE_HEADER_SOURCE")).unwrap_or_default();
        header.push(0);
        let mut body = blob(r, at("RDB$PACKAGE_BODY_SOURCE")).unwrap_or_default();
        body.push(0);
        out.push(UPack {
            valid_body: int(r, at("RDB$VALID_BODY_FLAG")).unwrap_or(1),
            sec_class: text_opt(r, at("RDB$SECURITY_CLASS")),
            owner: text_opt(r, at("RDB$OWNER_NAME")),
            name,
            header,
            body,
        });
    }
    Ok(out)
}

/// The SHADOW files off RDB$FILES: path, shadow number, flags. A
/// non-shadow row (a secondary database file, sequence > 0) refuses
/// typed - a multi-file database is not this writer's to carry.
fn read_shadow_files(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<(String, i64, i64)>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FILES") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let mut out = Vec::new();
    for r in &rows {
        let Some(path) = text_opt(r, at("RDB$FILE_NAME")) else { continue };
        let shadow = int(r, at("RDB$SHADOW_NUMBER")).unwrap_or(0);
        let flags = int(r, at("RDB$FILE_FLAGS")).unwrap_or(0);
        let seq = int(r, at("RDB$FILE_SEQUENCE")).unwrap_or(0);
        if shadow == 0 || flags != 1 || seq != 0 {
            return Err(Refused(format!(
                "file {} is not a plain shadow - outside this backup's surface",
                path
            )));
        }
        out.push((path, shadow, flags));
    }
    Ok(out)
}

/// A BLOB FILTER declaration off RDB$FILTERS - like a legacy UDF,
/// the names and subtypes ARE the declaration; the code stays outside.
struct UFilter {
    name: String,
    module: String,
    entrypoint: String,
    input_sub_type: i64,
    output_sub_type: i64,
}

fn read_filters(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UFilter>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$FILTERS") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let mut out = Vec::new();
    for r in &rows {
        if matches!(int(r, at("RDB$SYSTEM_FLAG")), Some(f) if f != 0) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$FUNCTION_NAME")) else { continue };
        out.push(UFilter {
            module: text_opt(r, at("RDB$MODULE_NAME")).unwrap_or_default(),
            entrypoint: text_opt(r, at("RDB$ENTRYPOINT")).unwrap_or_default(),
            input_sub_type: int(r, at("RDB$INPUT_SUB_TYPE")).unwrap_or(0),
            output_sub_type: int(r, at("RDB$OUTPUT_SUB_TYPE")).unwrap_or(0),
            name,
        });
    }
    Ok(out)
}

/// The DEFAULT publication's state off RDB$PUBLICATIONS - the system
/// row itself never rides (the engine filters SYSTEM_FLAG), its two
/// flags travel on the DATABASE record (atts 20/21, measured), and
/// its included tables as rec 41 rows.
fn default_publication(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> (u8, u8, Vec<(String, String)>) {
    let mut active = 0u8;
    let mut auto = 0u8;
    if let Some((cols, rows)) = sys_rows(image, page_size, "RDB$PUBLICATIONS") {
        let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
        for r in &rows {
            if text_opt(r, at("RDB$PUBLICATION_NAME")).as_deref() == Some("RDB$DEFAULT") {
                if let Some(fire_crab_ods::format::Value::Int(v)) =
                    at("RDB$ACTIVE_FLAG").and_then(|i| r.values.get(i))
                {
                    active = (*v != 0) as u8;
                }
                if let Some(fire_crab_ods::format::Value::Int(v)) =
                    at("RDB$AUTO_ENABLE").and_then(|i| r.values.get(i))
                {
                    auto = (*v != 0) as u8;
                }
            }
        }
    }
    let mut tables = Vec::new();
    if let Some((cols, rows)) = sys_rows(image, page_size, "RDB$PUBLICATION_TABLES") {
        let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
        for r in &rows {
            if let (Some(p), Some(t)) = (
                text_opt(r, at("RDB$PUBLICATION_NAME")),
                text_opt(r, at("RDB$TABLE_NAME")),
            ) {
                tables.push((p, t));
            }
        }
    }
    (active, auto, tables)
}

/// A security-name MAPPING off RDB$AUTH_MAPPING - every column of
/// the row, verbatim (the record's att_map series).
struct UMapping {
    name: String,
    using_: String,
    plugin: Option<String>,
    db: Option<String>,
    from_type: String,
    from: String,
    to_type: i64,
    to: Option<String>,
}

fn read_mappings(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UMapping>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$AUTH_MAPPING") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let mut out = Vec::new();
    for r in &rows {
        if matches!(
            at("RDB$SYSTEM_FLAG").and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Int(n)) if *n != 0
        ) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$MAP_NAME")) else { continue };
        let to_type = match at("RDB$MAP_TO_TYPE").and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Int(n)) => *n,
            _ => 0,
        };
        out.push(UMapping {
            using_: text_opt(r, at("RDB$MAP_USING")).unwrap_or_default(),
            plugin: text_opt(r, at("RDB$MAP_PLUGIN")),
            db: text_opt(r, at("RDB$MAP_DB")),
            from_type: text_opt(r, at("RDB$MAP_FROM_TYPE")).unwrap_or_default(),
            from: text_opt(r, at("RDB$MAP_FROM")).unwrap_or_default(),
            to_type,
            to: text_opt(r, at("RDB$MAP_TO")),
            name,
        });
    }
    Ok(out)
}

/// The user SQL ROLES: name, owner, and the CHAR(8) OCTETS
/// system-privilege block VERBATIM (an OCTETS column decodes one char
/// per byte - reversible - so the bits survive the Value::Text trip).
fn read_roles(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<(String, String, [u8; 8])>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$ROLES") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let mut out = Vec::new();
    for r in &rows {
        if matches!(
            at("RDB$SYSTEM_FLAG").and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Int(n)) if *n != 0
        ) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$ROLE_NAME")) else { continue };
        let mut block = [0u8; 8];
        if let Some(fire_crab_ods::format::Value::Text(t)) =
            at("RDB$SYSTEM_PRIVILEGES").and_then(|i| r.values.get(i))
        {
            for (i, c) in t.chars().take(8).enumerate() {
                block[i] = (c as u32).min(0xFF) as u8;
            }
        }
        out.push((name, text_opt(r, at("RDB$OWNER_NAME")).unwrap_or_default(), block));
    }
    Ok(out)
}

/// The user EXCEPTIONS: name and message text (RDB$MESSAGE is a
/// plain VARCHAR - the record's att 2 is an ordinary text attribute,
/// not a framed blob).
fn read_exceptions(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<(String, String)>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$EXCEPTIONS") else {
        return Ok(Vec::new());
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let mut out = Vec::new();
    for r in &rows {
        if matches!(
            at("RDB$SYSTEM_FLAG").and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Int(n)) if *n != 0
        ) {
            continue;
        }
        let Some(name) = text_opt(r, at("RDB$EXCEPTION_NAME")) else { continue };
        out.push((name, text_opt(r, at("RDB$MESSAGE")).unwrap_or_default()));
    }
    Ok(out)
}

fn read_generators(
    image: &fire_crab_ods::Image,
    page_size: usize,
) -> Result<Vec<UGen>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$GENERATORS") else {
        return Err(Refused("RDB$GENERATORS is unreadable".into()));
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let (name_at, id_at) = match (at("RDB$GENERATOR_NAME"), at("RDB$GENERATOR_ID")) {
        (Some(n), Some(i)) => (n, i),
        _ => return Err(Refused("RDB$GENERATORS has no name/id columns".into())),
    };
    let flag_at = at("RDB$SYSTEM_FLAG");
    let init_at = at("RDB$INITIAL_VALUE");
    let inc_at = at("RDB$GENERATOR_INCREMENT");
    let sec_at = at("RDB$SECURITY_CLASS");
    let own_at = at("RDB$OWNER_NAME");
    let int = |r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>| match i
        .and_then(|i| r.values.get(i))
    {
        Some(fire_crab_ods::format::Value::Int(n)) => Some(*n),
        _ => None,
    };
    let mut out = Vec::new();
    for r in &rows {
        if matches!(flag_at.and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Int(n)) if *n != 0)
        {
            continue;
        }
        let (Some(name), Some(id)) = (text_opt(r, Some(name_at)), int(r, Some(id_at))) else {
            return Err(Refused("a generator row is missing its name or id".into()));
        };
        out.push(UGen {
            name,
            value: fire_crab_ods::gen::read(image, page_size, id),
            init: int(r, init_at),
            increment: int(r, inc_at).unwrap_or(1) as i32,
            sec_class: text_opt(r, sec_at),
            owner: text_opt(r, own_at),
        });
    }
    // the reference file carries them in creation order, which is the
    // storage order an append-only system relation walks
    Ok(out)
}

fn text_opt(r: &fire_crab_ods::tra::VisibleRow, i: Option<usize>) -> Option<String> {
    match i.and_then(|i| r.values.get(i)) {
        Some(fire_crab_ods::format::Value::Text(t)) => Some(t.trim_end().to_string()),
        _ => None,
    }
}

/// The user TABLES - and only tables: a VIEW in the list refuses the
/// backup (its "rows" are a query, and writing it as a table would
/// restore a table where a view was - the right rows today, the wrong
/// database from then on).
fn user_tables(image: &fire_crab_ods::Image, page_size: usize) -> Result<Vec<(u16, String, bool, i64)>, Refused> {
    let Some((cols, rows)) = sys_rows(image, page_size, "RDB$RELATIONS") else {
        return Err(Refused("RDB$RELATIONS is unreadable".into()));
    };
    let at = |n: &str| cols.iter().find(|(c, _)| c.eq_ignore_ascii_case(n)).map(|(_, i)| *i);
    let (name_at, id_at) = match (at("RDB$RELATION_NAME"), at("RDB$RELATION_ID")) {
        (Some(n), Some(i)) => (n, i),
        _ => return Err(Refused("RDB$RELATIONS has no name/id columns".into())),
    };
    let type_at = at("RDB$RELATION_TYPE");
    let flag_at = at("RDB$SYSTEM_FLAG");
    let mut out = Vec::new();
    for r in &rows {
        let system = matches!(
            flag_at.and_then(|i| r.values.get(i)),
            Some(fire_crab_ods::format::Value::Int(n)) if *n != 0
        );
        if system {
            continue;
        }
        let name = match r.values.get(name_at) {
            Some(fire_crab_ods::format::Value::Text(t)) => t.trim_end().to_string(),
            _ => continue,
        };
        let id = match r.values.get(id_at) {
            Some(fire_crab_ods::format::Value::Int(n)) => *n as u16,
            _ => continue,
        };
        // relation type 0 = persistent table, 1 = VIEW, 2 = EXTERNAL
        // (definition + path carried, the DATA lives in the external
        // file and never rides - the engine's own layout), 4/5 = GTT
        let rtype = match type_at.and_then(|i| r.values.get(i)) {
            Some(fire_crab_ods::format::Value::Int(t)) => *t,
            _ => 0,
        };
        if rtype == 3 {
            return Err(Refused(format!(
                "relation {} is not a persistent table - outside this backup's surface",
                name
            )));
        }
        out.push((id, name, rtype == 1, rtype));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_date_is_ctime_shaped() {
        // Fri Aug  7 22:46:20 2026 - the reference file's own stamp
        assert_eq!(backup_date(1786142780), "Fri Aug  7 22:46:20 2026");
        // single-digit day pads with a space, as ctime does
        assert_eq!(backup_date(1767229200), "Thu Jan  1 01:00:00 2026");
    }

    #[test]
    fn xdr_rows_are_big_endian_with_trailing_null_flags() {
        // a record image: null bitmap (4 bytes, no nulls), ID=1 @4,
        // VARCHAR "one" @8 (u16 len + bytes)
        let mut img = vec![0u8; 4];
        img.extend_from_slice(&1i32.to_le_bytes());
        img.extend_from_slice(&3u16.to_le_bytes());
        img.extend_from_slice(b"one");
        let cols = vec![
            Col {
                array: None,
                cat: None,
                col_default: None,
                computed: false,
                update_flag: 1,
                name: "ID".into(),
                field_id: 1,
                bitmap_bit: 0,
                source: "RDB$1".into(),
                named_domain: false,
                position: 0,
                desc: Descriptor { dtype: dtype::LONG, scale: 0, length: 4, sub_type: 0, flags: 0, offset: 4 },
                not_null: false,
            },
            Col {
                array: None,
                cat: None,
                col_default: None,
                computed: false,
                update_flag: 1,
                name: "V".into(),
                field_id: 2,
                bitmap_bit: 1,
                source: "RDB$2".into(),
                named_domain: false,
                position: 1,
                desc: Descriptor { dtype: dtype::VARYING, scale: 0, length: 10, sub_type: 0, flags: 0, offset: 8 },
                not_null: false,
            },
        ];
        let xdr = xdr_row(&img, &cols, 0).unwrap();
        // the reference row, decompressed from the engine's own fbk:
        // 00000001 00000003 "one" 00 | 00000000 00000000
        assert_eq!(
            xdr,
            [
                0, 0, 0, 1, // ID, big-endian
                0, 0, 0, 3, b'o', b'n', b'e', 0, // VARCHAR: BE len, bytes, pad
                0, 0, 0, 0, 0, 0, 0, 0, // two null flags
            ]
        );
        // and NULL: the flag goes 0xFFFFFFFF, the varchar slot SHRINKS
        // to its empty length word - XDR is self-describing, so a null
        // row is SHORTER, not zero-padded to the full slot
        let mut img2 = img.clone();
        img2[0] = 0b10; // field 1 (V) null
        let xdr2 = xdr_row(&img2, &cols, 0).unwrap();
        assert_eq!(xdr2.len(), 16);
        assert_eq!(&xdr2[4..8], &[0, 0, 0, 0]); // empty varchar
        assert_eq!(&xdr2[8..12], &[0, 0, 0, 0]); // ID not null
        assert_eq!(&xdr2[12..16], &[0xff, 0xff, 0xff, 0xff]);
    }
}

// ===================================================================
// THE READ SIDE: a .fbk - the engine's or this crate's own - decoded
// back into tables and rows, for `isc_action_svc_restore`.
//
// The reader is TOLERANT OF ATTRIBUTES and STRICT ABOUT RECORDS. An
// attribute it does not know is skipped by its own length - the
// grammar is self-describing, and that is how the engine's restore
// survives files from newer engines. A RECORD type it does not know
// cannot be skipped (some records are bare, some carry raw payloads),
// and mis-stepping the walk turns everything after into nonsense - so
// an unknown record refuses the WHOLE restore. Records this slice
// understands but does not carry (privileges) are parsed and set
// aside; records that would change what the database MEANS if dropped
// (indexes, triggers, generators, views) refuse.

/// One value out of a data row, as the XDR carries it.
#[derive(Clone, Debug, PartialEq)]
pub enum RVal {
    Null,
    Int(i64),
    /// text bytes, exactly as stored (CHAR keeps its padding)
    Bytes(Vec<u8>),
    /// a blob's SEGMENTS, filled by the rec_blob that follows the row -
    /// a non-null blob starts as an empty segment list (which is also
    /// what a non-null EMPTY blob legitimately stays). `stream` is the
    /// rec_blob's att 4 - the restored blob keeps its kind.
    Blob { stream: bool, segments: Vec<Vec<u8>> },
    /// a value copied into its slot VERBATIM in the engine's native
    /// (little-endian) layout: DATE, TIME, TIMESTAMP, FLOAT, DOUBLE,
    /// BOOLEAN, INT128 - decoded off the XDR by type
    Raw(Vec<u8>),
    /// an ARRAY column's value: the elements in native layout (the
    /// rec_array that follows the row fills them; a non-null array
    /// starts empty), with the slice's per-dimension bounds
    Array { raw: Vec<u8>, dims: Vec<(i32, i32)> },
}

/// One restored column.
pub struct RCol {
    pub name: String,
    /// RDB$FIELD_TYPE: 7 smallint, 8 integer, 16 int64, 14 text,
    /// 37 varying, 261 blob
    pub field_type: i32,
    pub length: u16,
    pub scale: i8,
    /// for a blob, att 9 carries the SUB_TYPE where scale would sit
    pub sub_type: i16,
    /// att 13 - the TRUE column position: field records arrive
    /// blobs-first, so file order is not declaration order
    pub position: i32,
    /// att 22 - what a rec_blob's field number points at
    pub field_id: i32,
    pub not_null: bool,
    /// att 2 when it names a user domain - the column binds by name
    pub domain: Option<String>,
    /// att 2 as stored - the global field (named or RDB$n) whose facts
    /// (precision, character length, charset, dimensions, COMPUTED BY)
    /// complete this column's type
    pub source: String,
    /// att 29 - an ARRAY column's dimension count (0 for a scalar)
    pub dims: i32,
    /// att 23 - a COMPUTED BY column (its expression rides on the source
    /// global field)
    pub computed: bool,
    /// a column-level DEFAULT: att 15 (value BLR) and att 39 (the
    /// NUL-terminated `DEFAULT ...` source), int32-framed blobs
    pub default: Option<(Vec<u8>, Vec<u8>)>,
}

/// What a global-field record says beyond its type/length/scale/sub_type:
/// the facts a column completes its declaration from.
#[derive(Default, Clone)]
pub struct RDomainFacts {
    pub name: String,
    /// att 9
    pub sub_type: Option<i64>,
    /// att 44
    pub precision: Option<i64>,
    /// att 41
    pub char_len: Option<i64>,
    /// att 42 / 43
    pub charset: Option<i64>,
    pub collation: Option<i64>,
    /// att 12 - a blob's segment length
    pub segment_length: Option<i64>,
    /// att 29
    pub dims: i64,
    /// att 18 (BLR) + att 37 (NUL-terminated source) of a COMPUTED BY
    pub computed: Option<(Vec<u8>, Vec<u8>)>,
}

/// One RDB$USER_PRIVILEGES row the backup carries (rec_user_privilege),
/// exactly as stored - the restore writes it back verbatim.
#[derive(Clone)]
pub struct RPrivilege {
    pub user: String,
    pub grantor: String,
    pub privilege: String,
    pub grant_option: Option<i64>,
    pub schema: Option<String>,
    pub object: String,
    pub field: Option<String>,
    pub user_type: i64,
    pub object_type: i64,
}

/// One restored index.
pub struct RIndex {
    pub name: String,
    pub unique: bool,
    pub descending: bool,
    /// att 7 as stored (RDB$INDEX_TYPE: 0 ascending, 1 descending) -
    /// the engine's restore writes it back even where CREATE would
    /// leave NULL (every constraint index reads 0 after a restore)
    pub index_type: Option<i64>,
    pub segments: Vec<String>,
    /// a FOREIGN KEY index's PARTNER index name (att 8) - such an
    /// index is built by the FK application, not the index backfill
    pub foreign: Option<String>,
    /// an EXPRESSION index: (BLR verbatim, source text)
    pub expression: Option<(Vec<u8>, String)>,
}

/// One restored table.
pub struct RTable {
    pub name: String,
    /// RDB$RELATION_TYPE off the file: 0 persistent, 1 view,
    /// 2 external, 4/5 GTT
    pub rtype: i64,
    /// an EXTERNAL table's file path (att 17), verbatim
    pub ext_file: Option<String>,
    pub cols: Vec<RCol>,
    pub rows: Vec<Vec<RVal>>,
    pub indexes: Vec<RIndex>,
    /// the index name the PRIMARY KEY constraint points at, if one does
    pub pk_index: Option<String>,
    /// a VIEW's compiled body and source, verbatim - `Some` makes this
    /// relation a view, restored through the catalog rather than pages
    pub view_blr: Option<Vec<u8>>,
    pub view_source: Option<Vec<u8>>,
    /// (name, source domain, base field, context, position)
    pub view_fields: Vec<(String, String, String, i64, i64, bool)>,
    /// (base relation, context id, context name)
    pub view_contexts: Vec<(String, i64, String)>,
}

/// What a .fbk holds, as far as this slice carries it.
pub struct Restored {
    pub page_size: Option<u32>,
    /// att_backup_format from rec_burp - "backup version is N"
    pub format: Option<i64>,
    /// global-field (domain) names, in file order - what the engine's
    /// verbose restore lists as "restoring domain"
    pub domains: Vec<String>,
    /// indexes into `tables` in the order their DATA blocks appear -
    /// the engine writes them in reverse creation order, and its
    /// verbose restore narrates that order
    pub data_order: Vec<usize>,
    pub tables: Vec<RTable>,
    /// user sequences: name, CURRENT value, initial value, increment -
    /// the current value comes off the generator vector, not the
    /// catalog, and the restore writes it back there
    pub generators: Vec<RGen>,
    /// UNIQUE constraints: (constraint name, table, index name)
    pub uniques: Vec<(String, String, String)>,
    /// FOREIGN KEY constraints, applied AFTER every table exists
    pub fks: Vec<RFk>,
    /// every keyed constraint's (name, table, index) - PRIMARY KEY and
    /// UNIQUE alike - what an RFk's `uq_constraint` resolves through
    pub uq_map: Vec<(String, String, String)>,
    /// CHECK constraints: (constraint name, table)
    pub checks: Vec<(String, String)>,
    /// the RDB$CHECK_CONSTRAINTS rows verbatim: (constraint, trigger-
    /// or-column name) - NOT NULL folding reads it, and the CHECK/FK
    /// application maps constraints to their carried triggers by it
    pub chk_rows: Vec<(String, String)>,
    /// the carried constraint triggers, file order
    pub triggers: Vec<RTrigger>,
    /// (domain name, RDB$FIELD_TYPE, length, scale, sub_type) off the
    /// global-field records - what types a procedure parameter
    pub domain_types: Vec<(String, i64, i64, i64, i64)>,
    /// the carried procedures, file order
    pub procedures: Vec<RProc>,
    /// the user exceptions: (name, message), file order
    pub exceptions: Vec<(String, String)>,
    /// the carried PSQL functions, file order
    pub functions: Vec<RFunc>,
    /// the user SQL roles: (name, SYSTEM PRIVILEGES block), file order
    pub roles: Vec<(String, Vec<u8>)>,
    /// domains carrying a COMPUTED expression (an expression view
    /// column's), by name
    pub domain_computed: Vec<(String, Vec<u8>)>,
    /// the COMMENTS: (family, name, sub-name or empty, text), file order
    pub descriptions: Vec<(String, String, String, String)>,
    /// the user-NAMED domains, file order
    pub named_domains: Vec<RNamedDomain>,
    /// the carried packages, file order
    pub packages: Vec<RPackage>,
    /// the security-name mappings, file order
    pub mappings: Vec<RMapping>,
    /// the DEFAULT publication's flags off the database record
    pub default_pub_active: bool,
    pub default_pub_auto: bool,
    /// (publication, table) rows, file order
    pub pub_tables: Vec<(String, String)>,
    /// the BLOB FILTER declarations, file order
    pub filters: Vec<RFilter>,
    /// the SHADOW files: (path, shadow number), file order
    pub shadows: Vec<(String, i64)>,
    /// privilege records seen and set aside - the count keeps the
    /// omission visible in the trace instead of silent
    pub privileges_skipped: u64,
    /// the grantee of each privilege record, in stream order - the
    /// restore narrates one "restoring privilege for user" line per record
    pub privilege_users: Vec<String>,
    /// the privilege records themselves, stream order
    pub privileges: Vec<RPrivilege>,
    /// per global field, its completing facts
    pub domain_facts: Vec<RDomainFacts>,
    /// rec_field_dimensions rows: (global field, dimension 0-based,
    /// lower bound, upper bound), stream order
    pub dimensions: Vec<(String, i64, i64, i64)>,
    /// the NOT NULL constraints by name: (constraint, table, column) -
    /// the restore writes the file's INTEG_<n> names, not fresh ones
    pub not_null_names: Vec<(String, String, String)>,
}

/// One restored FOREIGN KEY.
pub struct RFk {
    pub name: String,
    pub table: String,
    /// the FK's own index name
    pub index: String,
    /// the referenced PRIMARY KEY / UNIQUE constraint's name
    pub uq_constraint: String,
    /// RDB$UPDATE_RULE / RDB$DELETE_RULE as the file spells them
    pub update_rule: String,
    pub delete_rule: String,
}

/// One carried stored procedure.
/// A user-NAMED domain off the file - the type facts ride in
/// [Restored::domain_types] under the same name.
pub struct RNamedDomain {
    pub name: String,
    pub not_null: bool,
    pub char_len: Option<i64>,
    pub precision: Option<i64>,
    /// DEFAULT: (value BLR verbatim, source text)
    pub default: Option<(Vec<u8>, String)>,
    /// CHECK: (validation BLR verbatim, source text)
    pub check: Option<(Vec<u8>, String)>,
}

/// A BLOB FILTER declaration off the file.
pub struct RFilter {
    pub name: String,
    pub module: String,
    pub entrypoint: String,
    pub input_sub_type: i64,
    pub output_sub_type: i64,
}

/// A security-name MAPPING off the file, every column verbatim.
pub struct RMapping {
    pub name: String,
    pub using_: String,
    pub plugin: Option<String>,
    pub db: Option<String>,
    pub from_type: String,
    pub from: String,
    pub to_type: i64,
    pub to: Option<String>,
}

/// A package off the file: name and its two sources verbatim (the
/// members arrive as ordinary procedure/function records tagged with
/// the package attribute).
pub struct RPackage {
    pub name: String,
    pub header: Vec<u8>,
    pub body: Vec<u8>,
}

pub struct RProc {
    pub name: String,
    /// (package name, RDB$PRIVATE_FLAG) when the procedure is a member
    pub package: Option<(String, i64)>,
    pub inputs: i32,
    pub outputs: i32,
    pub source: Vec<u8>,
    pub blr: Vec<u8>,
    /// RDB$DEBUG_INFO, the source map
    pub debug: Option<Vec<u8>>,
    /// 1 = selectable, 2 = executable
    pub ptype: i32,
    pub params: Vec<RProcParam>,
}

pub struct RProcParam {
    /// DEFAULT: (value BLR verbatim, `= 7` source text)
    pub default: Option<(Vec<u8>, String)>,
    pub name: String,
    pub number: i32,
    /// 0 = input, 1 = output
    pub ptype: i32,
    /// the domain (RDB$n) its type lives under
    pub source: String,
}

/// One carried trigger row (a CHECK's or a referential action's).
/// A function off the file: the two blobs verbatim, the args by
/// position with their domain names (re-typed at restore through the
/// carried global-field records).
pub struct RFunc {
    pub name: String,
    /// (package name, RDB$PRIVATE_FLAG) when the function is a member
    pub package: Option<(String, i64)>,
    /// EXTERNAL: legacy module (att 4), entry point (att 5), UDR
    /// engine (att 10) - the declaration rides, the code stays out
    pub module: Option<String>,
    pub entrypoint: Option<String>,
    pub engine: Option<String>,
    pub return_arg: i64,
    pub deterministic: i64,
    pub source: Vec<u8>,
    pub blr: Vec<u8>,
    pub debug: Option<Vec<u8>>,
    pub args: Vec<RFnArg>,
}

pub struct RFnArg {
    pub position: i64,
    pub name: Option<String>,
    /// empty for a LEGACY arg - its type rides inline below
    pub source: String,
    /// (field_type, scale, length, sub_type, precision) off the record
    /// - meaningful when `source` is empty
    pub inline_type: (i64, i64, i64, i64, i64),
    /// RDB$MECHANISM (att 3)
    pub mech: i64,
    pub null_flag: bool,
    /// DEFAULT: (value BLR verbatim, `= 42` source text)
    pub default: Option<(Vec<u8>, String)>,
}

pub struct RTrigger {
    /// the PSQL source-to-BLR map, when the file carries one
    pub debug: Option<Vec<u8>>,
    pub name: String,
    pub relation: String,
    pub sequence: i32,
    pub ttype: i64,
    pub blr: Vec<u8>,
    /// NUL-terminated in the file; stored without the terminator
    pub source: Vec<u8>,
    pub system_flag: i32,
    pub inactive: i32,
    pub flags: Option<i32>,
    pub valid_blr: Option<i32>,
}

/// One restored sequence.
pub struct RGen {
    pub name: String,
    pub value: i64,
    pub init: Option<i64>,
    pub increment: i64,
}

/// One parsed attribute.
struct Att {
    tag: u8,
    data: Vec<u8>,
}

impl Att {
    fn int(&self) -> i64 {
        // SIGN-EXTENDED by the attribute's width: put_int32 writes
        // negatives (a filter's OUTPUT_SUB_TYPE -4, a NUMERIC scale)
        // and a plain LE accumulate read them as 4 billion
        let mut v: i64 = 0;
        for (k, b) in self.data.iter().enumerate().take(8) {
            v |= (*b as i64) << (8 * k);
        }
        match self.data.len() {
            1 => v as i8 as i64,
            2 => v as i16 as i64,
            4 => v as i32 as i64,
            _ => v,
        }
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.data).into_owned()
    }
}

/// Read one attribute list (up to att_end). Tolerant: unknown tags ride
/// along with their data for the caller to pick from.
/// [read_atts] for records whose listed tags are int32-framed blobs
/// (a COMMENT's description2, for one). The blob atts come back
/// separately as (tag, raw bytes).
#[allow(clippy::type_complexity)]
fn read_atts_blob(
    f: &[u8],
    at: &mut usize,
    blob_tags: &[u8],
) -> Result<(Vec<Att>, Vec<(u8, Vec<u8>)>), Refused> {
    let mut atts = Vec::new();
    let mut blobs = Vec::new();
    loop {
        let tag = *f.get(*at).ok_or_else(|| Refused("truncated record".into()))?;
        *at += 1;
        if tag == 0 {
            break;
        }
        let len = *f.get(*at).ok_or_else(|| Refused("truncated attribute".into()))? as usize;
        *at += 1;
        let data = f
            .get(*at..*at + len)
            .ok_or_else(|| Refused("truncated attribute".into()))?
            .to_vec();
        *at += len;
        if blob_tags.contains(&tag) {
            let mut n: i64 = 0;
            for (k, b) in data.iter().enumerate().take(8) {
                n |= (*b as i64) << (8 * k);
            }
            let n = n as usize;
            let raw = f
                .get(*at..*at + n)
                .ok_or_else(|| Refused("truncated blob attribute".into()))?
                .to_vec();
            *at += n;
            blobs.push((tag, raw));
        } else {
            atts.push(Att { tag, data });
        }
    }
    Ok((atts, blobs))
}

fn read_atts(f: &[u8], at: &mut usize) -> Result<Vec<Att>, Refused> {
    let mut out = Vec::new();
    loop {
        let tag = *f.get(*at).ok_or_else(|| Refused("truncated attribute list".into()))?;
        *at += 1;
        if tag == 0 {
            return Ok(out);
        }
        let len = *f.get(*at).ok_or_else(|| Refused("truncated attribute".into()))? as usize;
        *at += 1;
        let data = f
            .get(*at..*at + len)
            .ok_or_else(|| Refused("attribute data past the end".into()))?
            .to_vec();
        *at += len;
        out.push(Att { tag, data });
    }
}

fn att<'a>(atts: &'a [Att], tag: u8) -> Option<&'a Att> {
    atts.iter().find(|a| a.tag == tag)
}

/// Decode one XDR row (the transportable encoding, big-endian, null
/// indicators trailing - the exact mirror of [xdr_row]).
fn xdr_decode(xdr: &[u8], cols: &[RCol]) -> Result<Vec<RVal>, Refused> {
    // the stream is in the field records' ARRIVAL order (the columns as
    // held), the record's own descriptor layout - read sequentially, one
    // value then, after all values, one null indicator per stored field
    let mut vals = Vec::with_capacity(cols.len());
    let mut at = 0usize;
    let take = |at: &mut usize, n: usize| -> Result<Vec<u8>, Refused> {
        let d = xdr
            .get(*at..*at + n)
            .ok_or_else(|| Refused("a data row ended mid-field".into()))?
            .to_vec();
        *at += n;
        Ok(d)
    };
    for c in cols {
        if c.computed {
            vals.push(RVal::Null);
            continue;
        }
        if c.dims > 0 {
            let _ = take(&mut at, 8)?;
            vals.push(RVal::Array { raw: Vec::new(), dims: Vec::new() });
            continue;
        }
        let v = match c.field_type {
            7 | 8 => {
                let b = take(&mut at, 4)?;
                RVal::Int(i32::from_be_bytes(b.try_into().unwrap()) as i64)
            }
            16 => {
                let b = take(&mut at, 8)?;
                RVal::Int(i64::from_be_bytes(b.try_into().unwrap()))
            }
            10 | 12 | 13 => {
                let b = take(&mut at, 4)?;
                RVal::Raw(u32::from_be_bytes(b.try_into().unwrap()).to_le_bytes().to_vec())
            }
            27 => {
                let b = take(&mut at, 8)?;
                RVal::Raw(u64::from_be_bytes(b.try_into().unwrap()).to_le_bytes().to_vec())
            }
            9 | 35 => {
                let b = take(&mut at, 8)?;
                let d = u32::from_be_bytes(b[..4].try_into().unwrap());
                let t = u32::from_be_bytes(b[4..].try_into().unwrap());
                let mut v = d.to_le_bytes().to_vec();
                v.extend_from_slice(&t.to_le_bytes());
                RVal::Raw(v)
            }
            23 => {
                let b = take(&mut at, 4)?;
                RVal::Raw(vec![b[0]])
            }
            26 => {
                let b = take(&mut at, 16)?;
                let mut v = Vec::with_capacity(16);
                for w in b.chunks(4).rev() {
                    v.extend_from_slice(&u32::from_be_bytes(w.try_into().unwrap()).to_le_bytes());
                }
                RVal::Raw(v)
            }
            37 => {
                let b = take(&mut at, 4)?;
                let n = u32::from_be_bytes(b.try_into().unwrap()) as usize;
                if n > c.length as usize {
                    return Err(Refused("a varchar longer than its column".into()));
                }
                let d = take(&mut at, n)?;
                at += (4 - n % 4) % 4;
                RVal::Bytes(d)
            }
            14 => {
                let n = c.length as usize;
                let d = take(&mut at, n)?;
                at += (4 - n % 4) % 4;
                RVal::Bytes(d)
            }
            261 => {
                let _ = take(&mut at, 8)?;
                RVal::Blob { stream: false, segments: Vec::new() }
            }
            _ => return Err(Refused("a field type outside this restore's surface".into())),
        };
        vals.push(v);
    }
    for (v, c) in vals.iter_mut().zip(cols.iter()) {
        if c.computed {
            continue;
        }
        let b = take(&mut at, 4)?;
        if u32::from_be_bytes(b.try_into().unwrap()) != 0 {
            *v = RVal::Null;
        }
    }
    Ok(vals)
}

/// The canonical XDR slice back into native element bytes for a column
/// of `count` elements: the inverse of [xdr_slice]. The slice opens with
/// its raw length (a BE long, skipped); then per element by the column's
/// type - text opaque padded to 4, varying a BE count + bytes padded (the
/// native element is a LE u16 count + bytes in a slot of length+2),
/// short/long/date/time/float one BE long, int64/double one BE hyper,
/// timestamp two BE longs, boolean one byte padded.
fn unxdr_slice(xdr: &[u8], c: &RCol, count: usize) -> Result<Vec<u8>, Refused> {
    let mut at = 4usize.min(xdr.len());
    let take = |at: &mut usize, n: usize| -> Result<Vec<u8>, Refused> {
        let d = xdr.get(*at..*at + n).ok_or_else(|| Refused("an array slice ended mid-element".into()))?.to_vec();
        *at += n;
        Ok(d)
    };
    let mut out = Vec::new();
    for _ in 0..count {
        match c.field_type {
            14 => {
                let n = c.length as usize;
                out.extend_from_slice(&take(&mut at, n)?);
                at += (4 - n % 4) % 4;
            }
            37 => {
                let n = u32::from_be_bytes(take(&mut at, 4)?.try_into().unwrap()) as usize;
                if n > c.length as usize {
                    return Err(Refused("an array element longer than its column".into()));
                }
                let d = take(&mut at, n)?;
                at += (4 - n % 4) % 4;
                out.extend_from_slice(&(n as u16).to_le_bytes());
                out.extend_from_slice(&d);
                out.extend(std::iter::repeat(0u8).take(c.length as usize - n));
            }
            7 => {
                let v = i32::from_be_bytes(take(&mut at, 4)?.try_into().unwrap());
                out.extend_from_slice(&(v as i16).to_le_bytes());
            }
            8 | 10 | 12 | 13 => {
                let v = u32::from_be_bytes(take(&mut at, 4)?.try_into().unwrap());
                out.extend_from_slice(&v.to_le_bytes());
            }
            16 | 27 => {
                let v = u64::from_be_bytes(take(&mut at, 8)?.try_into().unwrap());
                out.extend_from_slice(&v.to_le_bytes());
            }
            9 | 35 => {
                let b = take(&mut at, 8)?;
                out.extend_from_slice(&u32::from_be_bytes(b[..4].try_into().unwrap()).to_le_bytes());
                out.extend_from_slice(&u32::from_be_bytes(b[4..].try_into().unwrap()).to_le_bytes());
            }
            23 => {
                let b = take(&mut at, 4)?;
                out.push(b[0]);
            }
            t => return Err(Refused(format!("array element type {} is outside this restore's surface", t))),
        }
    }
    Ok(out)
}

/// Read a whole .fbk.
pub fn read_backup(f: &[u8]) -> Result<Restored, Refused> {
    let mut at = 0usize;
    let mut out = Restored {
        page_size: None,
        format: None,
        domains: Vec::new(),
        data_order: Vec::new(),
        tables: Vec::new(),
        generators: Vec::new(),
        uniques: Vec::new(),
        fks: Vec::new(),
        uq_map: Vec::new(),
        checks: Vec::new(),
        chk_rows: Vec::new(),
        triggers: Vec::new(),
        domain_types: Vec::new(),
        procedures: Vec::new(),
        exceptions: Vec::new(),
        functions: Vec::new(),
        roles: Vec::new(),
        domain_computed: Vec::new(),
        descriptions: Vec::new(),
        named_domains: Vec::new(),
        packages: Vec::new(),
        mappings: Vec::new(),
        default_pub_active: false,
        default_pub_auto: false,
        pub_tables: Vec::new(),
        filters: Vec::new(),
        shadows: Vec::new(),
        privileges_skipped: 0,
        privilege_users: Vec::new(),
        privileges: Vec::new(),
        domain_facts: Vec::new(),
        dimensions: Vec::new(),
        not_null_names: Vec::new(),
    };
    // (schema, source name) -> not-null flag learned from constraints
    let mut current_rel: Option<usize> = None; // index into out.tables (metadata phase)
    let mut data_rel: Option<usize> = None; // index (data phase)
    // constraint pairs: name -> table, and name -> column
    let mut cons_table: Vec<(String, String)> = Vec::new();
    let mut cons_column: Vec<(String, String)> = Vec::new();
    // field-record not-null (att 38) rides the column directly
    loop {
        let r = *f.get(at).ok_or_else(|| Refused("no rec_end - a truncated backup".into()))?;
        at += 1;
        match r {
            rec::BURP => {
                let atts = read_atts(f, &mut at)?;
                // transportable is the only encoding this reader speaks;
                // a non-transportable file's data is in the WRITER's
                // byte order and must refuse rather than misread
                if let Some(a) = att(&atts, 5) {
                    if a.int() == 0 {
                        return Err(Refused("a non-transportable backup".into()));
                    }
                }
                if let Some(a) = att(&atts, 4) {
                    if a.int() == 0 {
                        return Err(Refused("an uncompressed backup".into()));
                    }
                }
                out.format = att(&atts, 2).map(|a| a.int());
            }
            rec::PHYSICAL_DB => {
                let atts = read_atts(f, &mut at)?;
                out.page_size = att(&atts, 5).map(|a| a.int() as u32);
            }
            rec::DATABASE => {
                let atts = read_atts(f, &mut at)?;
                // the DEFAULT publication's flags (atts 20/21)
                out.default_pub_active = att(&atts, 20).map(|a| a.int()).unwrap_or(0) != 0;
                out.default_pub_auto = att(&atts, 21).map(|a| a.int()).unwrap_or(0) != 0;
            }
            rec::SCHEMA => {
                let _ = read_atts(f, &mut at)?;
            }
            rec::FILES => {
                let atts = read_atts(f, &mut at)?;
                let path = att(&atts, 1)
                    .map(|a| a.text())
                    .ok_or_else(|| Refused("a file record with no name".into()))?;
                let shadow = att(&atts, 6).map(|a| a.int()).unwrap_or(0);
                let flags = att(&atts, 5).map(|a| a.int()).unwrap_or(0);
                let seq = att(&atts, 2).map(|a| a.int()).unwrap_or(0);
                if shadow == 0 || flags != 1 || seq != 0 {
                    return Err(Refused(format!(
                        "file {} is not a plain shadow - outside this restore's surface",
                        path
                    )));
                }
                out.shadows.push((path, shadow));
            }
            rec::FILTER => {
                let (atts, blobs) = read_atts_blob(f, &mut at, &[7, 12])?;
                let name = att(&atts, 6)
                    .map(|a| a.text())
                    .ok_or_else(|| Refused("a filter with no name".into()))?;
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == 12) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "filter".into(),
                        name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.filters.push(RFilter {
                    module: att(&atts, 8).map(|a| a.text()).unwrap_or_default(),
                    entrypoint: att(&atts, 9).map(|a| a.text()).unwrap_or_default(),
                    input_sub_type: att(&atts, 10).map(|a| a.int()).unwrap_or(0),
                    output_sub_type: att(&atts, 11).map(|a| a.int()).unwrap_or(0),
                    name,
                });
            }
            rec::PUB_TABLE => {
                let atts = read_atts(f, &mut at)?;
                out.pub_tables.push((
                    att(&atts, 1)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("a publication table with no publication".into()))?,
                    att(&atts, 2)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("a publication table with no table".into()))?,
                ));
            }
            rec::GLOBAL_FIELD => {
                // the column types arrive re-derived from the field
                // records; the domain NAME is kept for the verbose
                // stream's "restoring domain" lines, and the TYPE for
                // the procedure parameters that reference the domain.
                // Walked BY HAND: default (15), description (16),
                // missing (17), computed blr/source (18/19) and
                // validation blr/source (20/21) are int32-framed
                // blobs - an EXPRESSION view column's domain carries
                // its expression as computed_blr, and the generic
                // walker desynced on the first one (measured)
                let mut atts: Vec<Att> = Vec::new();
                let mut computed: Option<Vec<u8>> = None;
                let mut computed_src: Option<Vec<u8>> = None;
                let mut dom_desc: Option<Vec<u8>> = None;
                let mut dom_default_blr: Option<Vec<u8>> = None;
                let mut dom_default_src: Option<Vec<u8>> = None;
                let mut dom_check_blr: Option<Vec<u8>> = None;
                let mut dom_check_src: Option<Vec<u8>> = None;
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated domain record".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated domain attribute".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated domain attribute".into()))?
                        .to_vec();
                    at += len;
                    if matches!(tag, 15..=21 | 35 | 36 | 37 | 39) {
                        let mut n: i64 = 0;
                        for (k, b) in data.iter().enumerate().take(8) {
                            n |= (*b as i64) << (8 * k);
                        }
                        let n = n as usize;
                        let raw = f
                            .get(at..at + n)
                            .ok_or_else(|| Refused("truncated domain blob".into()))?
                            .to_vec();
                        at += n;
                        match tag {
                            18 => computed = Some(raw),
                            37 => computed_src = Some(raw),
                            35 => dom_desc = Some(raw),
                            15 => dom_default_blr = Some(raw),
                            39 => dom_default_src = Some(raw),
                            20 => dom_check_blr = Some(raw),
                            36 => dom_check_src = Some(raw),
                            _ => {} // missing values set aside
                        }
                        continue;
                    }
                    atts.push(Att { tag, data });
                }
                if let Some(a) = att(&atts, 1) {
                    let name = a.text();
                    // a user-NAMED domain rides whole: kept with its
                    // NOT NULL, char length and COMMENT for
                    // create_domain to rebuild by name
                    if !name.starts_with("RDB$") {
                        let strip = |v: Option<Vec<u8>>| {
                            v.map(|mut d| {
                                if d.last() == Some(&0) {
                                    d.pop();
                                }
                                String::from_utf8_lossy(&d).into_owned()
                            })
                        };
                        out.named_domains.push(RNamedDomain {
                            name: name.clone(),
                            not_null: att(&atts, 38).map(|a| a.int()).unwrap_or(0) != 0,
                            char_len: att(&atts, 41).map(|a| a.int()),
                            precision: att(&atts, 44).map(|a| a.int()),
                            default: dom_default_blr
                                .take()
                                .map(|b| (b, strip(dom_default_src.take()).unwrap_or_default())),
                            check: dom_check_blr
                                .take()
                                .map(|b| (b, strip(dom_check_src.take()).unwrap_or_default())),
                        });
                        if let Some(d) = &dom_desc {
                            let mut d = d.clone();
                            if d.last() == Some(&0) {
                                d.pop();
                            }
                            out.descriptions.push((
                                "domain".into(),
                                name.clone(),
                                String::new(),
                                String::from_utf8_lossy(&d).into_owned(),
                            ));
                        }
                    }
                    out.domain_facts.push(RDomainFacts {
                        name: name.clone(),
                        sub_type: att(&atts, 9).map(|a| a.int()),
                        precision: att(&atts, 44).map(|a| a.int()),
                        char_len: att(&atts, 41).map(|a| a.int()),
                        charset: att(&atts, 42).map(|a| a.int()),
                        collation: att(&atts, 43).map(|a| a.int()),
                        segment_length: att(&atts, 12).map(|a| a.int()),
                        dims: att(&atts, 29).map(|a| a.int()).unwrap_or(0),
                        computed: computed.clone().map(|b| (b, computed_src.clone().unwrap_or_default())),
                    });
                    out.domain_types.push((
                        name.clone(),
                        att(&atts, 8).map(|a| a.int()).unwrap_or(0),
                        att(&atts, 10).map(|a| a.int()).unwrap_or(0),
                        // scale is att 11, sub_type att 9 (burp.h) - the
                        // tuple's consumers read (.., scale, sub_type)
                        att(&atts, 11).map(|a| a.int()).unwrap_or(0),
                        att(&atts, 9).map(|a| a.int()).unwrap_or(0),
                    ));
                    if let Some(cb) = computed {
                        out.domain_computed.push((name.clone(), cb));
                    }
                    out.domains.push(name);
                }
            }
            rec::FUNCTION => {
                // BLR (13), source (14), debug (16) and description2
                // (9) are int32-framed blobs - walked by hand, like
                // the procedure record
                let mut fn_desc: Option<Vec<u8>> = None;
                let mut fu = RFunc {
                    name: String::new(),
                    package: None,
                    module: None,
                    entrypoint: None,
                    engine: None,
                    return_arg: 0,
                    deterministic: 0,
                    source: Vec::new(),
                    blr: Vec::new(),
                    debug: None,
                    args: Vec::new(),
                };
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated function record".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated function attribute".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated function attribute".into()))?
                        .to_vec();
                    at += len;
                    let as_int = |d: &[u8]| {
                        let mut v: i64 = 0;
                        for (k, b) in d.iter().enumerate().take(8) {
                            v |= (*b as i64) << (8 * k);
                        }
                        v
                    };
                    match tag {
                        9 | 13 | 14 | 16 => {
                            let n = as_int(&data) as usize;
                            let raw = f
                                .get(at..at + n)
                                .ok_or_else(|| Refused("truncated function blob".into()))?
                                .to_vec();
                            at += n;
                            match tag {
                                13 => fu.blr = raw,
                                14 => {
                                    fu.source = raw;
                                    if fu.source.last() == Some(&0) {
                                        fu.source.pop();
                                    }
                                }
                                16 => fu.debug = Some(raw),
                                9 => fn_desc = Some(raw),
                                _ => {} // old descriptions set aside
                            }
                        }
                        // MODULE_NAME (4), ENTRYPOINT (5), ENGINE_NAME
                        // (10): the EXTERNAL declaration, verbatim
                        4 => fu.module = Some(String::from_utf8_lossy(&data).into_owned()),
                        5 => fu.entrypoint = Some(String::from_utf8_lossy(&data).into_owned()),
                        10 => fu.engine = Some(String::from_utf8_lossy(&data).into_owned()),
                        1 => fu.name = String::from_utf8_lossy(&data).into_owned(),
                        11 => {
                            let pk = String::from_utf8_lossy(&data).into_owned();
                            fu.package = Some((pk, fu.package.take().map(|(_, v)| v).unwrap_or(0)));
                        }
                        12 => {
                            let v = as_int(&data);
                            fu.package = Some((
                                fu.package.take().map(|(n, _)| n).unwrap_or_default(),
                                v,
                            ));
                        }
                        6 => fu.return_arg = as_int(&data),
                        20 => fu.deterministic = as_int(&data),
                        2 | 3 | 7 | 8 | 15 | 17 | 18 | 19 | 21 | 22 | 23 | 24 => {}
                        other => {
                            return Err(Refused(format!(
                                "function {}: attribute {} is outside this restore's surface",
                                fu.name, other
                            )));
                        }
                    }
                }
                if let Some(d) = fn_desc {
                    let mut d = d;
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "function".into(),
                        fu.name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.functions.push(fu);
            }
            rec::FUNCTION_ARG => {
                // DEFAULT blobs (13/14) and the description (20) are
                // int32-framed; a DEFAULT refuses typed - the restore
                // does not write argument defaults yet
                let mut position = 0i64;
                let mut aname: Option<String> = None;
                let mut fname = String::new();
                let mut source = String::new();
                let mut null_flag = false;
                let mut mech = 0i64;
                let mut it = (0i64, 0i64, 0i64, 0i64, 0i64);
                let mut def_blr: Option<Vec<u8>> = None;
                let mut def_src: Option<Vec<u8>> = None;
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated function argument".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated function argument".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated function argument".into()))?
                        .to_vec();
                    at += len;
                    let as_int = |d: &[u8]| {
                        let mut v: i64 = 0;
                        for (k, b) in d.iter().enumerate().take(8) {
                            v |= (*b as i64) << (8 * k);
                        }
                        v
                    };
                    match tag {
                        13 | 14 | 20 => {
                            let n = as_int(&data) as usize;
                            let raw = f
                                .get(at..at + n)
                                .ok_or_else(|| Refused("truncated argument blob".into()))?
                                .to_vec();
                            at += n;
                            match tag {
                                13 => def_blr = Some(raw),
                                14 => def_src = Some(raw),
                                _ => {} // description set aside
                            }
                        }
                        1 => fname = String::from_utf8_lossy(&data).into_owned(),
                        2 => position = as_int(&data),
                        11 => aname = Some(String::from_utf8_lossy(&data).into_owned()),
                        12 => source = String::from_utf8_lossy(&data).into_owned(),
                        16 => null_flag = as_int(&data) != 0,
                        3 => mech = as_int(&data),
                        4 => it.0 = as_int(&data),
                        5 => it.1 = as_int(&data),
                        6 => it.2 = as_int(&data),
                        7 => it.3 = as_int(&data),
                        9 => it.4 = as_int(&data),
                        8 | 10 | 15 | 17 | 21 | 22 => {}
                        other => {
                            return Err(Refused(format!(
                                "function {}: argument attribute {} is outside this restore's surface",
                                fname, other
                            )));
                        }
                    }
                }
                let fu = out.functions.last_mut().ok_or_else(|| {
                    Refused(format!("an argument for {} with no function before it", fname))
                })?;
                let strip = |v: Option<Vec<u8>>| {
                    v.map(|mut d| {
                        if d.last() == Some(&0) {
                            d.pop();
                        }
                        String::from_utf8_lossy(&d).into_owned()
                    })
                };
                let default = def_blr.map(|b| (b, strip(def_src).unwrap_or_default()));
                fu.args.push(RFnArg {
                    position,
                    name: aname,
                    source,
                    inline_type: it,
                    mech,
                    null_flag,
                    default,
                });
            }
            rec::FUNCTION_END => {}
            rec::PROCEDURE => {
                // BLR (8), source (7), descriptions (4/5) and debug
                // info (13) are int32-framed blobs - walked by hand,
                // like the trigger record
                let mut proc_desc: Option<Vec<u8>> = None;
                let mut pr = RProc {
                    name: String::new(),
                    package: None,
                    inputs: 0,
                    outputs: 0,
                    source: Vec::new(),
                    blr: Vec::new(),
                    debug: None,
                    ptype: 2,
                    params: Vec::new(),
                };
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated procedure record".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated procedure attribute".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated procedure attribute".into()))?
                        .to_vec();
                    at += len;
                    let as_int = |d: &[u8]| {
                        let mut v: i64 = 0;
                        for (k, b) in d.iter().enumerate().take(8) {
                            v |= (*b as i64) << (8 * k);
                        }
                        v
                    };
                    match tag {
                        4 | 5 | 7 | 8 | 13 => {
                            let n = as_int(&data) as usize;
                            let raw = f
                                .get(at..at + n)
                                .ok_or_else(|| Refused("truncated procedure blob".into()))?
                                .to_vec();
                            at += n;
                            match tag {
                                8 => pr.blr = raw,
                                13 => pr.debug = Some(raw),
                                7 => {
                                    pr.source = raw;
                                    if pr.source.last() == Some(&0) {
                                        pr.source.pop();
                                    }
                                }
                                5 => proc_desc = Some(raw),
                                _ => {} // the old description set aside
                            }
                        }
                        1 => pr.name = String::from_utf8_lossy(&data).into_owned(),
                        2 => pr.inputs = as_int(&data) as i32,
                        3 => pr.outputs = as_int(&data) as i32,
                        11 => pr.ptype = as_int(&data) as i32,
                        16 => {
                            let pk = String::from_utf8_lossy(&data).into_owned();
                            pr.package = Some((pk, pr.package.take().map(|(_, v)| v).unwrap_or(0)));
                        }
                        17 => {
                            let v = as_int(&data);
                            pr.package = Some((
                                pr.package.take().map(|(n, _)| n).unwrap_or_default(),
                                v,
                            ));
                        }
                        6 => {
                            // att_procedure_source (the pre-source2
                            // spelling): TEXT framed like any other
                        }
                        9 | 10 | 12 | 20 => {} // security/owner/valid/schema
                        other => {
                            return Err(Refused(format!(
                                "procedure {}: attribute {} is outside this restore's surface",
                                pr.name, other
                            )));
                        }
                    }
                }
                if let Some(d) = proc_desc {
                    let mut d = d;
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "procedure".into(),
                        pr.name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.procedures.push(pr);
            }
            rec::PROCEDURE_PRM => {
                const DESC_TAG: u8 = 6;
                let (atts, blobs) = read_atts_blob(f, &mut at, &[5, DESC_TAG, 7, 8])?;
                let parent = out
                    .procedures
                    .last()
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) { d.pop(); }
                    out.descriptions.push((
                        "procedure_prm".into(),
                        parent,
                        att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                let pr = out.procedures.last_mut().ok_or_else(|| {
                    Refused("a procedure parameter outside a procedure".into())
                })?;
                let strip = |v: Option<&Vec<u8>>| {
                    v.map(|d| {
                        let mut d = d.clone();
                        if d.last() == Some(&0) {
                            d.pop();
                        }
                        String::from_utf8_lossy(&d).into_owned()
                    })
                };
                let default = blobs
                    .iter()
                    .find(|(t, _)| *t == 7)
                    .map(|(_, b)| {
                        (
                            b.clone(),
                            strip(blobs.iter().find(|(t, _)| *t == 8).map(|(_, b)| b))
                                .unwrap_or_default(),
                        )
                    });
                pr.params.push(RProcParam {
                    default,
                    name: att(&atts, 1)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("a parameter with no name".into()))?,
                    number: att(&atts, 2).map(|a| a.int()).unwrap_or(0) as i32,
                    ptype: att(&atts, 3).map(|a| a.int()).unwrap_or(0) as i32,
                    source: att(&atts, 4).map(|a| a.text()).unwrap_or_default(),
                });
            }
            rec::TRIGGER => {
                // its BLR and SOURCE attributes carry an int32 byte
                // count and the RAW bytes OUT-OF-BAND, so the generic
                // attribute walk cannot read this record
                let mut trig_desc: Option<Vec<u8>> = None;
                let mut tr = RTrigger {
                    debug: None,
                    name: String::new(),
                    relation: String::new(),
                    sequence: 0,
                    ttype: 0,
                    blr: Vec::new(),
                    source: Vec::new(),
                    system_flag: 0,
                    inactive: 0,
                    flags: None,
                    valid_blr: None,
                };
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated trigger record".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated trigger attribute".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated trigger attribute".into()))?
                        .to_vec();
                    at += len;
                    let as_int = |d: &[u8]| {
                        let mut v: i64 = 0;
                        for (k, b) in d.iter().enumerate().take(8) {
                            v |= (*b as i64) << (8 * k);
                        }
                        v
                    };
                    match tag {
                        2 | 7 | 10 | 11 | 14 => {
                            let n = as_int(&data) as usize;
                            let raw = f
                                .get(at..at + n)
                                .ok_or_else(|| Refused("truncated trigger blob".into()))?
                                .to_vec();
                            at += n;
                            match tag {
                                2 => tr.blr = raw,
                                10 => {
                                    tr.source = raw;
                                    if tr.source.last() == Some(&0) {
                                        tr.source.pop();
                                    }
                                }
                                14 => tr.debug = Some(raw),
                                11 => trig_desc = Some(raw),
                                _ => {} // old-style descriptions set aside
                            }
                        }
                        4 => tr.name = String::from_utf8_lossy(&data).into_owned(),
                        5 => tr.relation = String::from_utf8_lossy(&data).into_owned(),
                        6 => tr.sequence = as_int(&data) as i32,
                        1 => tr.ttype = as_int(&data),
                        16 => tr.ttype = as_int(&data),
                        8 => tr.system_flag = as_int(&data) as i32,
                        9 => tr.inactive = as_int(&data) as i32,
                        12 => tr.flags = Some(as_int(&data) as i32),
                        13 => tr.valid_blr = Some(as_int(&data) as i32),
                        20 => {} // schema name: PUBLIC
                        other => {
                            return Err(Refused(format!(
                                "trigger {}: attribute {} is outside this restore's surface",
                                tr.name, other
                            )));
                        }
                    }
                }
                if let Some(d) = trig_desc {
                    let mut d = d;
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "trigger".into(),
                        tr.name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.triggers.push(tr);
            }
            rec::EXCEPTION => {
                const DESC_TAG: u8 = 4;
                let (atts, blobs) = read_atts_blob(f, &mut at, &[DESC_TAG])?;
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) { d.pop(); }
                    out.descriptions.push((
                        "exception".into(),
                        att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.exceptions.push((
                    att(&atts, 1)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("an exception with no name".into()))?,
                    att(&atts, 2).map(|a| a.text()).unwrap_or_default(),
                ));
            }
            rec::PACKAGE => {
                // header (2), body (3) and description (7) sources are
                // int32-framed blobs - walked by hand
                let mut pk_desc: Option<Vec<u8>> = None;
                let mut pk = RPackage {
                    name: String::new(),
                    header: Vec::new(),
                    body: Vec::new(),
                };
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated package record".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated package attribute".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated package attribute".into()))?
                        .to_vec();
                    at += len;
                    let as_int = |d: &[u8]| {
                        let mut v: i64 = 0;
                        for (k, b) in d.iter().enumerate().take(8) {
                            v |= (*b as i64) << (8 * k);
                        }
                        v
                    };
                    match tag {
                        2 | 3 | 7 => {
                            let n = as_int(&data) as usize;
                            let raw = f
                                .get(at..at + n)
                                .ok_or_else(|| Refused("truncated package blob".into()))?
                                .to_vec();
                            at += n;
                            match tag {
                                2 => {
                                    pk.header = raw;
                                    if pk.header.last() == Some(&0) {
                                        pk.header.pop();
                                    }
                                }
                                3 => {
                                    pk.body = raw;
                                    if pk.body.last() == Some(&0) {
                                        pk.body.pop();
                                    }
                                }
                                7 => pk_desc = Some(raw),
                                _ => {}
                            }
                        }
                        1 => pk.name = String::from_utf8_lossy(&data).into_owned(),
                        8 | 9 => {
                            return Err(Refused(format!(
                                "package {}: SQL SECURITY is outside this restore's surface",
                                pk.name
                            )));
                        }
                        4 | 5 | 6 | 10 => {} // valid body/secclass/owner/schema
                        other => {
                            return Err(Refused(format!(
                                "package {}: attribute {} is outside this restore's surface",
                                pk.name, other
                            )));
                        }
                    }
                }
                if let Some(d) = pk_desc {
                    let mut d = d;
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "package".into(),
                        pk.name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.packages.push(pk);
            }
            rec::MAPPING => {
                const DESC_TAG: u8 = 10;
                let (atts, blobs) = read_atts_blob(f, &mut at, &[DESC_TAG])?;
                let name = att(&atts, 1)
                    .map(|a| a.text())
                    .ok_or_else(|| Refused("a mapping with no name".into()))?;
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "mapping".into(),
                        name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.mappings.push(RMapping {
                    using_: att(&atts, 2).map(|a| a.text()).unwrap_or_default(),
                    plugin: att(&atts, 3).map(|a| a.text()),
                    db: att(&atts, 5).map(|a| a.text()),
                    from_type: att(&atts, 6).map(|a| a.text()).unwrap_or_default(),
                    from: att(&atts, 7).map(|a| a.text()).unwrap_or_default(),
                    to_type: att(&atts, 8).map(|a| a.int()).unwrap_or(0),
                    to: att(&atts, 9).map(|a| a.text()),
                    name,
                });
            }
            rec::SQL_ROLES => {
                const DESC_TAG: u8 = 3;
                let (atts, blobs) = read_atts_blob(f, &mut at, &[DESC_TAG])?;
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) { d.pop(); }
                    out.descriptions.push((
                        "role".into(),
                        att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.roles.push((
                    att(&atts, 1)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("a role with no name".into()))?,
                    att(&atts, 4).map(|a| a.data.clone()).unwrap_or_default(),
                ));
            }
            rec::GENERATOR => {
                const DESC_TAG: u8 = 4;
                let (atts, blobs) = read_atts_blob(f, &mut at, &[DESC_TAG])?;
                let name = att(&atts, 1)
                    .map(|a| a.text())
                    .ok_or_else(|| Refused("a generator with no name".into()))?;
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) { d.pop(); }
                    out.descriptions.push((
                        "generator".into(),
                        name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.generators.push(RGen {
                    value: att(&atts, 3).map(|a| a.int()).unwrap_or(0),
                    init: att(&atts, 8).map(|a| a.int()),
                    increment: att(&atts, 9).map(|a| a.int()).unwrap_or(1),
                    name,
                });
            }
            rec::RELATION => {
                // a VIEW's record carries its BLR (att 2) and SOURCE
                // (att 14) as int32-framed blobs - walked by hand
                let mut name = String::new();
                let mut rtype = 0i64;
                let mut ext_file: Option<String> = None;
                let mut view_blr: Option<Vec<u8>> = None;
                let mut view_source: Option<Vec<u8>> = None;
                let mut rel_desc: Option<Vec<u8>> = None;
                loop {
                    let tag = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated relation record".into()))?;
                    at += 1;
                    if tag == 0 {
                        break;
                    }
                    let len = *f
                        .get(at)
                        .ok_or_else(|| Refused("truncated relation attribute".into()))?
                        as usize;
                    at += 1;
                    let data = f
                        .get(at..at + len)
                        .ok_or_else(|| Refused("truncated relation attribute".into()))?
                        .to_vec();
                    at += len;
                    let as_int = |d: &[u8]| {
                        let mut v: i64 = 0;
                        for (k, b) in d.iter().enumerate().take(8) {
                            v |= (*b as i64) << (8 * k);
                        }
                        v
                    };
                    match tag {
                        2 | 3 | 13 | 14 | 34 => {
                            let n = as_int(&data) as usize;
                            let raw = f
                                .get(at..at + n)
                                .ok_or_else(|| Refused("truncated relation blob".into()))?
                                .to_vec();
                            at += n;
                            match tag {
                                2 => view_blr = Some(raw),
                                13 => {
                                    let mut d = raw;
                                    if d.last() == Some(&0) {
                                        d.pop();
                                    }
                                    rel_desc = Some(d);
                                }
                                14 => {
                                    let mut src = raw;
                                    if src.last() == Some(&0) {
                                        src.pop();
                                    }
                                    view_source = Some(src);
                                }
                                _ => {} // ext descriptions set aside
                            }
                        }
                        1 => name = String::from_utf8_lossy(&data).into_owned(),
                        // att 18 is RDB$RELATION_TYPE: 0 = persistent,
                        // 1 = view, 2 = EXTERNAL, 4/5 = GTT - carried
                        18 => {
                            rtype = as_int(&data);
                            if rtype == 3 {
                                return Err(Refused(format!(
                                    "relation {}: relation type {} is outside this restore's surface",
                                    name, rtype
                                )));
                            }
                        }
                        // att 17: an EXTERNAL table's file path
                        17 => ext_file = Some(String::from_utf8_lossy(&data).into_owned()),
                        8 | 12 | 16 | 21 => {} // security/owner/flags/schema
                        other => {
                            return Err(Refused(format!(
                                "relation {}: attribute {} is outside this restore's surface",
                                name, other
                            )));
                        }
                    }
                }
                if name.is_empty() {
                    return Err(Refused("a relation with no name".into()));
                }
                if let Some(d) = rel_desc {
                    out.descriptions.push((
                        "relation".into(),
                        name.clone(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                out.tables.push(RTable {
                    name,
                    rtype,
                    ext_file,
                    cols: Vec::new(),
                    rows: Vec::new(),
                    indexes: Vec::new(),
                    pk_index: None,
                    view_blr,
                    view_source,
                    view_fields: Vec::new(),
                    view_contexts: Vec::new(),
                });
                current_rel = Some(out.tables.len() - 1);
            }
            rec::VIEW => {
                let atts = read_atts(f, &mut at)?;
                let t = current_rel
                    .ok_or_else(|| Refused("a view context outside a relation".into()))?;
                out.tables[t].view_contexts.push((
                    att(&atts, 8)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("a view context with no relation".into()))?,
                    att(&atts, 9).map(|a| a.int()).unwrap_or(0),
                    att(&atts, 10).map(|a| a.text()).unwrap_or_default(),
                ));
            }
            29 => {
                // rec_procedure_end: a bare byte, like relation_end
            }
            rec::FIELD => {
                const DESC_TAG: u8 = 35;
                // blobs on a local field: the description (35) and a
                // column-level DEFAULT's BLR (15) + source (39) - the
                // latter two unframed once desynced the whole stream at
                // SALES.ORDER_STATUS `DEFAULT 'new'`
                let (atts, blobs) = read_atts_blob(f, &mut at, &[DESC_TAG, 15, 39])?;
                let t = current_rel.ok_or_else(|| Refused("a field outside a relation".into()))?;
                let ftype = att(&atts, 8)
                    .map(|a| a.int() as i32)
                    .ok_or_else(|| Refused("a field with no type".into()))?;
                if !matches!(ftype, 7 | 8 | 9 | 10 | 12 | 13 | 14 | 16 | 23 | 26 | 27 | 35 | 37 | 261) {
                    return Err(Refused(format!(
                        "field type {} is outside this restore's surface",
                        ftype
                    )));
                }
                if let Some((_, d)) = blobs.iter().find(|(tg, _)| *tg == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) {
                        d.pop();
                    }
                    out.descriptions.push((
                        "field".into(),
                        out.tables[t].name.clone(),
                        att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                if out.tables[t].view_blr.is_some() {
                    // a VIEW's field: kept with its base/context links,
                    // not as a stored column
                    out.tables[t].view_fields.push((
                        att(&atts, 1)
                            .map(|a| a.text())
                            .ok_or_else(|| Refused("a field with no name".into()))?,
                        att(&atts, 2).map(|a| a.text()).unwrap_or_default(),
                        att(&atts, 3).map(|a| a.text()).unwrap_or_default(),
                        att(&atts, 4).map(|a| a.int()).unwrap_or(1),
                        att(&atts, 13).map(|a| a.int()).unwrap_or(0),
                        att(&atts, 23).map(|a| a.int()).unwrap_or(0) != 0,
                    ));
                    continue;
                }
                let n = out.tables[t].cols.len();
                out.tables[t].cols.push(RCol {
                    name: att(&atts, 1)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("a field with no name".into()))?,
                    field_type: ftype,
                    length: att(&atts, 10).map(|a| a.int() as u16).unwrap_or(0),
                    // burp.h: att 9 is RDB$FIELD_SUB_TYPE, att 11
                    // RDB$FIELD_SCALE - the two rode swapped here (and in
                    // the writer) for a long time; a NUMERIC(9,2) read
                    // back as scale 1
                    scale: if ftype == 261 {
                        0
                    } else {
                        att(&atts, 11).map(|a| a.int() as i8).unwrap_or(0)
                    },
                    sub_type: att(&atts, 9).map(|a| a.int() as i16).unwrap_or(0),
                    position: att(&atts, 13).map(|a| a.int() as i32).unwrap_or(n as i32),
                    field_id: att(&atts, 22).map(|a| a.int() as i32).unwrap_or((n + 1) as i32),
                    not_null: att(&atts, 38).map(|a| a.int() == 1).unwrap_or(false),
                    domain: att(&atts, 2)
                        .map(|a| a.text())
                        .filter(|d| !d.starts_with("RDB$")),
                    source: att(&atts, 2).map(|a| a.text()).unwrap_or_default(),
                    dims: att(&atts, 29).map(|a| a.int() as i32).unwrap_or(0),
                    computed: att(&atts, 23).map(|a| a.int() != 0).unwrap_or(false),
                    default: blobs.iter().find(|(tg, _)| *tg == 15).map(|(_, blr)| {
                        (
                            blr.clone(),
                            blobs.iter().find(|(tg, _)| *tg == 39).map(|(_, d)| d.clone()).unwrap_or_default(),
                        )
                    }),
                });
            }
            rec::FIELD_DIMENSIONS => {
                // `48 PUBLIC, 1 name, 29 dim (0-based), 32 low, 33 high`
                let atts = read_atts(f, &mut at)?;
                out.dimensions.push((
                    att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                    att(&atts, 29).map(|a| a.int()).unwrap_or(0),
                    att(&atts, 32).map(|a| a.int()).unwrap_or(1),
                    att(&atts, 33).map(|a| a.int()).unwrap_or(1),
                ));
            }
            rec::ARRAY => {
                // `3 field number, 14 dims, (15 low, 16 high) per dim,
                // then BARE 7 + u32 LE raw length + raw slice, BARE 18 +
                // u32 LE XDR length + the canonical slice` - no att_end.
                // The XDR slice is what is decoded (the raw one is the
                // writing machine's byte order); it opens with its raw
                // length as a big-endian long.
                let t = data_rel.ok_or_else(|| Refused("an array outside relation data".into()))?;
                let mut field_no: i64 = 0;
                let mut dims: Vec<(i32, i32)> = Vec::new();
                let mut lo: Option<i32> = None;
                let mut raw_len: Option<usize> = None;
                let mut xdr: Option<Vec<u8>> = None;
                loop {
                    let tag = *f.get(at).ok_or_else(|| Refused("truncated array record".into()))?;
                    at += 1;
                    if tag == 7 || tag == 18 {
                        // 7 is the raw slice's LENGTH alone (a bare u32, no
                        // bytes follow it); 18 is the XDR slice's length
                        // and then the slice itself
                        let lb = f.get(at..at + 4).ok_or_else(|| Refused("truncated array slice".into()))?;
                        let n = u32::from_le_bytes([lb[0], lb[1], lb[2], lb[3]]) as usize;
                        at += 4;
                        if tag == 7 {
                            raw_len = Some(n);
                            continue;
                        }
                        let d = f.get(at..at + n).ok_or_else(|| Refused("an array slice past the end".into()))?.to_vec();
                        at += n;
                        xdr = Some(d);
                        break;
                    }
                    let len = *f.get(at).ok_or_else(|| Refused("truncated array record".into()))? as usize;
                    at += 1;
                    let a = Att {
                        tag,
                        data: f.get(at..at + len).ok_or_else(|| Refused("truncated array record".into()))?.to_vec(),
                    };
                    at += len;
                    match a.tag {
                        3 => field_no = a.int(),
                        15 => lo = Some(a.int() as i32),
                        16 => dims.push((lo.take().unwrap_or(1), a.int() as i32)),
                        _ => {}
                    }
                }
                let table = &mut out.tables[t];
                let col = table
                    .cols
                    .iter()
                    .position(|c| c.field_id as i64 == field_no)
                    .ok_or_else(|| Refused("an array for an unknown field".into()))?;
                let count: usize = dims.iter().map(|(l, h)| (*h - *l + 1).max(0) as usize).product();
                let native = match &xdr {
                    Some(x) => unxdr_slice(x, &table.cols[col], count)?,
                    None => return Err(Refused("an array record without its XDR slice".into())),
                };
                if let Some(n) = raw_len {
                    if n != native.len() {
                        return Err(Refused(format!(
                            "an array slice of {} bytes where the record says {}",
                            native.len(),
                            n
                        )));
                    }
                }
                let row = table
                    .rows
                    .last_mut()
                    .ok_or_else(|| Refused("an array before any row".into()))?;
                match row.get_mut(col) {
                    Some(RVal::Array { raw: r, dims: d }) => {
                        *r = native;
                        *d = dims;
                    }
                    _ => return Err(Refused("an array for a non-array value".into())),
                }
            }
            rec::RELATION_END => {
                current_rel = None;
                data_rel = None;
            }
            rec::RELATION_DATA => {
                let atts = read_atts(f, &mut at)?;
                let name = att(&atts, 1)
                    .map(|a| a.text())
                    .ok_or_else(|| Refused("relation data with no name".into()))?;
                data_rel = out.tables.iter().position(|t| t.name == name);
                match data_rel {
                    Some(i) => out.data_order.push(i),
                    None => {
                        return Err(Refused(format!("data for an unknown relation {}", name)))
                    }
                }
            }
            rec::INDEX => {
                let t = data_rel
                    .ok_or_else(|| Refused("an index outside relation data".into()))?;
                const DESC_TAG: u8 = 9;
                let (atts, blobs) = read_atts_blob(f, &mut at, &[DESC_TAG, 10, 11, 12, 13])?;
                if blobs.iter().any(|(t, _)| *t == 13) {
                    return Err(Refused(
                        "a PARTIAL index (a WHERE condition) is outside this restore's surface"
                            .into(),
                    ));
                }
                let strip = |v: Option<&Vec<u8>>| {
                    v.map(|d| {
                        let mut d = d.clone();
                        if d.last() == Some(&0) {
                            d.pop();
                        }
                        String::from_utf8_lossy(&d).into_owned()
                    })
                };
                let expression = blobs.iter().find(|(t, _)| *t == 11).map(|(_, b)| {
                    (
                        b.clone(),
                        strip(blobs.iter().find(|(t, _)| *t == 10).map(|(_, b)| b))
                            .unwrap_or_default(),
                    )
                });
                if let Some((_, d)) = blobs.iter().find(|(t, _)| *t == DESC_TAG) {
                    let mut d = d.clone();
                    if d.last() == Some(&0) { d.pop(); }
                    out.descriptions.push((
                        "index".into(),
                        att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                        String::new(),
                        String::from_utf8_lossy(&d).into_owned(),
                    ));
                }
                let _ = &blobs;
                let segments: Vec<String> = atts
                    .iter()
                    .filter(|a| a.tag == 5)
                    .map(|a| a.text())
                    .collect();
                if segments.is_empty() && expression.is_none() {
                    return Err(Refused("an index with no segments".into()));
                }
                let itype = att(&atts, 7).map(|a| a.int()).unwrap_or(0);
                if !matches!(itype, 0 | 1) {
                    return Err(Refused("an expression index is outside this restore's surface".into()));
                }
                out.tables[t].indexes.push(RIndex {
                    name: att(&atts, 1)
                        .map(|a| a.text())
                        .ok_or_else(|| Refused("an index with no name".into()))?,
                    unique: att(&atts, 4).map(|a| a.int() == 1).unwrap_or(false),
                    descending: itype == 1,
                    index_type: att(&atts, 7).map(|a| a.int()),
                    segments,
                    foreign: att(&atts, 8).map(|a| a.text()),
                    expression,
                });
            }
            rec::DATA => {
                let t = data_rel.ok_or_else(|| Refused("data outside relation data".into()))?;
                // att_data_length, att_xdr_length, then the raw block
                let mut lens = [0i64; 2];
                for slot in lens.iter_mut() {
                    let tag = *f.get(at).ok_or_else(|| Refused("truncated data record".into()))?;
                    let len = *f.get(at + 1).ok_or_else(|| Refused("truncated data record".into()))? as usize;
                    let a = Att {
                        tag,
                        data: f
                            .get(at + 2..at + 2 + len)
                            .ok_or_else(|| Refused("truncated data record".into()))?
                            .to_vec(),
                    };
                    at += 2 + len;
                    *slot = a.int();
                    let _ = tag;
                }
                let want = lens[1] as usize; // att_xdr_length
                if *f.get(at).ok_or_else(|| Refused("truncated data record".into()))? != 2 {
                    return Err(Refused("a data record without att_data_data".into()));
                }
                at += 1;
                // the RLE stream: positive = literals, negative = repeat
                let mut xdr = Vec::with_capacity(want);
                while xdr.len() < want {
                    let c = *f.get(at).ok_or_else(|| Refused("a data row ended mid-stream".into()))?;
                    at += 1;
                    if c < 128 {
                        let d = f
                            .get(at..at + c as usize)
                            .ok_or_else(|| Refused("a data row ended mid-run".into()))?;
                        xdr.extend_from_slice(d);
                        at += c as usize;
                    } else {
                        let b = *f.get(at).ok_or_else(|| Refused("a data row ended mid-repeat".into()))?;
                        at += 1;
                        xdr.extend(std::iter::repeat(b).take(256 - c as usize));
                    }
                }
                let row = xdr_decode(&xdr, &out.tables[t].cols)?;
                out.tables[t].rows.push(row);
            }
            rec::BLOB => {
                // attributes until the BARE att_blob_data tag (7), then
                // u16 LE length + bytes per segment - no att_end at all
                let t = data_rel.ok_or_else(|| Refused("a blob outside relation data".into()))?;
                let mut field_no: i64 = 0;
                let mut nseg: i64 = 0;
                let mut stream = false;
                loop {
                    let tag = *f.get(at).ok_or_else(|| Refused("truncated blob record".into()))?;
                    at += 1;
                    if tag == 7 {
                        break;
                    }
                    let len = *f.get(at).ok_or_else(|| Refused("truncated blob record".into()))? as usize;
                    at += 1;
                    let a = Att {
                        tag,
                        data: f
                            .get(at..at + len)
                            .ok_or_else(|| Refused("truncated blob record".into()))?
                            .to_vec(),
                    };
                    at += len;
                    match a.tag {
                        3 => field_no = a.int(),
                        5 => nseg = a.int(),
                        4 => stream = a.int() == 1,
                        _ => {}
                    }
                }
                let mut segments = Vec::with_capacity(nseg.max(0) as usize);
                for _ in 0..nseg {
                    let lb = f
                        .get(at..at + 2)
                        .ok_or_else(|| Refused("a blob ended mid-segment".into()))?;
                    let n = u16::from_le_bytes([lb[0], lb[1]]) as usize;
                    at += 2;
                    let d = f
                        .get(at..at + n)
                        .ok_or_else(|| Refused("a blob segment past the end".into()))?
                        .to_vec();
                    at += n;
                    segments.push(d);
                }
                // the blob belongs to the LAST row, at the column whose
                // field id the record names
                let table = &mut out.tables[t];
                let col = table
                    .cols
                    .iter()
                    .position(|c| c.field_id as i64 == field_no)
                    .ok_or_else(|| Refused("a blob for an unknown field".into()))?;
                let row = table
                    .rows
                    .last_mut()
                    .ok_or_else(|| Refused("a blob before any row".into()))?;
                match row.get_mut(col) {
                    Some(RVal::Blob { stream: st, segments: sg }) => {
                        *st = stream;
                        *sg = segments;
                    }
                    _ => return Err(Refused("a blob for a non-blob value".into())),
                }
            }
            rec::REL_CONSTRAINT => {
                let atts = read_atts(f, &mut at)?;
                let kind = att(&atts, 2).map(|a| a.text()).unwrap_or_default();
                let cname = att(&atts, 1).map(|a| a.text()).unwrap_or_default();
                let table = att(&atts, 3).map(|a| a.text()).unwrap_or_default();
                match kind.trim() {
                    "NOT NULL" => cons_table.push((cname, table)),
                    "PRIMARY KEY" => {
                        let index = att(&atts, 6).map(|a| a.text()).unwrap_or_default();
                        if let Some(t) = out.tables.iter_mut().find(|t| t.name == table) {
                            t.pk_index = Some(index.clone());
                        }
                        out.uq_map.push((cname, table, index));
                    }
                    "UNIQUE" => {
                        let index = att(&atts, 6).map(|a| a.text()).unwrap_or_default();
                        out.uq_map.push((cname.clone(), table.clone(), index.clone()));
                        out.uniques.push((cname, table, index));
                    }
                    "CHECK" => {
                        out.checks.push((cname, table));
                    }
                    "FOREIGN KEY" => {
                        let index = att(&atts, 6).map(|a| a.text()).unwrap_or_default();
                        // the rules arrive in the rec 32 that follows;
                        // uq_constraint is patched there
                        out.fks.push(RFk {
                            name: cname,
                            table,
                            index,
                            uq_constraint: String::new(),
                            update_rule: String::new(),
                            delete_rule: String::new(),
                        });
                    }
                    other => {
                        // UNIQUE / FOREIGN KEY / CHECK are their own
                        // slices - dropping one silently changes what
                        // the schema means
                        return Err(Refused(format!(
                            "a {} constraint is outside this restore's surface",
                            other
                        )));
                    }
                }
            }
            rec::REF_CONSTRAINT => {
                let atts = read_atts(f, &mut at)?;
                let cname = att(&atts, 1).map(|a| a.text()).unwrap_or_default();
                let uq = att(&atts, 2).map(|a| a.text()).unwrap_or_default();
                let update = att(&atts, 4).map(|a| a.text()).unwrap_or_default();
                let delete = att(&atts, 5).map(|a| a.text()).unwrap_or_default();
                match out.fks.iter_mut().find(|k| k.name == cname) {
                    Some(k) => {
                        k.uq_constraint = uq;
                        k.update_rule = update;
                        k.delete_rule = delete;
                    }
                    None => {
                        return Err(Refused(format!(
                            "a referential record for unknown FK {}",
                            cname
                        )))
                    }
                }
            }
            rec::CHK_CONSTRAINT => {
                let atts = read_atts(f, &mut at)?;
                let cname = att(&atts, 1).map(|a| a.text()).unwrap_or_default();
                let col = att(&atts, 2).map(|a| a.text()).unwrap_or_default();
                cons_column.push((cname.clone(), col.clone()));
                out.chk_rows.push((cname, col));
            }
            22 => {
                // rec_user_privilege: parsed and set aside. GRANTs are
                // access metadata, not data; the count keeps the
                // omission visible.
                let atts = read_atts(f, &mut at)?;
                out.privileges_skipped += 1;
                out.privilege_users
                    .push(att(&atts, 1).map(|a| a.text()).unwrap_or_default());
                out.privileges.push(RPrivilege {
                    user: att(&atts, 1).map(|a| a.text()).unwrap_or_default(),
                    grantor: att(&atts, 2).map(|a| a.text()).unwrap_or_default(),
                    privilege: att(&atts, 3).map(|a| a.text()).unwrap_or_default(),
                    grant_option: att(&atts, 4).map(|a| a.int()),
                    schema: att(&atts, 10).map(|a| a.text()),
                    object: att(&atts, 5).map(|a| a.text()).unwrap_or_default(),
                    field: att(&atts, 6).map(|a| a.text()),
                    user_type: att(&atts, 7).map(|a| a.int()).unwrap_or(8),
                    object_type: att(&atts, 8).map(|a| a.int()).unwrap_or(0),
                });
            }
            rec::END => break,
            other => {
                return Err(Refused(format!(
                    "record type {} is outside this restore's surface",
                    other
                )));
            }
        }
    }
    // fold the NOT NULL constraint pairs onto the columns
    for (cname, table) in &cons_table {
        let Some(col) = cons_column.iter().find(|(n, _)| n == cname).map(|(_, c)| c) else {
            continue;
        };
        if let Some(t) = out.tables.iter_mut().find(|t| &t.name == table) {
            if let Some(c) = t.cols.iter_mut().find(|c| &c.name == col) {
                c.not_null = true;
            }
        }
        out.not_null_names.push((cname.clone(), table.clone(), col.clone()));
    }
    Ok(out)
}

#[cfg(test)]
mod read_tests {
    use super::*;

    /// The round trip is the unit test: what the writer produces, the
    /// reader decodes - tables, types, rows, NULLs and NOT NULL alike.
    #[test]
    fn the_reader_decodes_what_the_writer_wrote() {
        // a synthetic fbk via the writer's own building blocks
        let mut f = Vec::new();
        Rec::new(&mut f, rec::BURP).int(2, 12).int(4, 1).int(5, 1).end();
        Rec::new(&mut f, rec::PHYSICAL_DB).int(5, 8192).end();
        Rec::new(&mut f, rec::DATABASE).text(11, "NONE").end();
        Rec::new(&mut f, rec::RELATION).text(21, "PUBLIC").text(1, "T").end();
        Rec::new(&mut f, rec::FIELD)
            .text(1, "ID")
            .int(13, 0)
            .int(8, 8)
            .int(10, 4)
            .int(9, 0)
            .int(38, 1)
            .end();
        Rec::new(&mut f, rec::FIELD)
            .text(1, "V")
            .int(13, 1)
            .int(8, 37)
            .int(10, 10)
            .int(9, 0)
            .end();
        f.push(rec::RELATION_END);
        Rec::new(&mut f, rec::RELATION_DATA).text(21, "PUBLIC").text(1, "T").end();
        let xdr: Vec<u8> = vec![
            0, 0, 0, 1, // ID = 1
            0, 0, 0, 3, b'o', b'n', b'e', 0, // V = 'one'
            0, 0, 0, 0, 0, 0, 0, 0, // not null
        ];
        Rec::new(&mut f, rec::DATA)
            .int(1, xdr.len() as i32)
            .int(17, xdr.len() as i32);
        f.push(2);
        f.extend_from_slice(&fire_crab_ods::sqz::pack_rle3(&xdr));
        f.push(rec::RELATION_END);
        f.push(rec::END);

        let r = read_backup(&f).unwrap();
        assert_eq!(r.page_size, Some(8192));
        assert_eq!(r.tables.len(), 1);
        let t = &r.tables[0];
        assert_eq!(t.name, "T");
        assert_eq!(t.cols.len(), 2);
        assert!(t.cols[0].not_null, "att 38 carries NOT NULL");
        assert!(!t.cols[1].not_null);
        assert_eq!(t.rows.len(), 1);
        assert_eq!(t.rows[0][0], RVal::Int(1));
        assert_eq!(t.rows[0][1], RVal::Bytes(b"one".to_vec()));

        // indexes and the PRIMARY KEY constraint ride the file: one
        // rec_index inside relation data, the PK rel_constraint naming
        // its index at the tail
        let mut f2 = Vec::new();
        Rec::new(&mut f2, rec::BURP).int(2, 12).int(4, 1).int(5, 1).end();
        Rec::new(&mut f2, rec::RELATION).text(21, "PUBLIC").text(1, "K").end();
        Rec::new(&mut f2, rec::FIELD).text(1, "ID").int(13, 0).int(8, 8).int(10, 4).int(9, 0).end();
        f2.push(rec::RELATION_END);
        Rec::new(&mut f2, rec::RELATION_DATA).text(21, "PUBLIC").text(1, "K").end();
        Rec::new(&mut f2, rec::INDEX)
            .text(1, "RDB$PRIMARY1")
            .int(2, 1)
            .int(3, 0)
            .int(4, 1)
            .text(5, "ID")
            .int(7, 0)
            .end();
        f2.push(rec::RELATION_END);
        Rec::new(&mut f2, rec::REL_CONSTRAINT)
            .text(7, "PUBLIC")
            .text(1, "INTEG_2")
            .text(2, "PRIMARY KEY")
            .text(3, "K")
            .text(4, "NO")
            .text(5, "NO")
            .text(6, "RDB$PRIMARY1")
            .end();
        f2.push(rec::END);
        let r2 = read_backup(&f2).unwrap();
        assert_eq!(r2.tables[0].indexes.len(), 1);
        assert!(r2.tables[0].indexes[0].unique);
        assert_eq!(r2.tables[0].indexes[0].segments, vec!["ID".to_string()]);
        assert_eq!(r2.tables[0].pk_index.as_deref(), Some("RDB$PRIMARY1"));

        // an unknown RECORD refuses whole - mis-stepping the walk would
        // turn everything after into nonsense
        let mut bad = f.clone();
        let end = bad.len() - 1;
        bad[end] = 13; // rec_trigger where rec_end was
        assert!(read_backup(&bad).is_err());
    }
}

#[cfg(test)]
mod trigger_tests {
    use super::*;

    #[test]
    fn a_trigger_record_walks_and_round_trips() {
        // the reference record's shape: schema, name, relation,
        // sequence, type, BLR (int32-framed + raw), source2 (the same,
        // NUL-terminated), system flag, inactive, flags, valid_blr
        let mut f = Vec::new();
        Rec::new(&mut f, rec::BURP).int(2, 12).int(4, 1).int(5, 1).end();
        Rec::new(&mut f, rec::PHYSICAL_DB).int(5, 8192).end();
        let blr: &[u8] = &[5, 2, 8, 52, 76];
        Rec::new(&mut f, rec::TRIGGER)
            .text(20, "PUBLIC")
            .text(4, "CHECK_1")
            .text(5, "CHILD")
            .int(6, 0)
            .int(1, 1)
            .blob(2, blr)
            .blob(10, b"CHECK (X > 0)\0")
            .int(8, 3)
            .int(9, 0)
            .int(12, 1)
            .int(13, 1)
            .end();
        f.push(rec::END);
        let r = read_backup(&f).expect("parses");
        assert_eq!(r.triggers.len(), 1);
        let t = &r.triggers[0];
        assert_eq!(t.name, "CHECK_1");
        assert_eq!(t.relation, "CHILD");
        assert_eq!(t.ttype, 1);
        assert_eq!(t.blr, blr);
        // the NUL terminator is the FILE's, not the source's
        assert_eq!(t.source, b"CHECK (X > 0)");
        assert_eq!(t.system_flag, 3);
        assert_eq!((t.flags, t.valid_blr), (Some(1), Some(1)));
    }

    #[test]
    fn a_user_trigger_rides_with_its_debug_map() {
        // ~~user triggers refuse~~ - they ride now, the debug map
        // (att 14, the PSQL source-to-BLR map) carried beside the BLR
        let mut f = Vec::new();
        Rec::new(&mut f, rec::BURP).int(2, 12).int(4, 1).int(5, 1).end();
        Rec::new(&mut f, rec::TRIGGER)
            .text(4, "TR_USER")
            .text(5, "T")
            .int(1, 1)
            .blob(2, &[5, 2, 76])
            .int(8, 0)
            .blob(14, &[1, 2, 3])
            .end();
        f.push(rec::END);
        let r = read_backup(&f).expect("parses");
        assert_eq!(r.triggers.len(), 1);
        assert_eq!(r.triggers[0].system_flag, 0);
        assert_eq!(r.triggers[0].debug.as_deref(), Some(&[1u8, 2, 3][..]));
    }
}
