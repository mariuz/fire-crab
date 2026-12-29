//! THE REQUEST THAT READS A TABLE FOR A BACKUP.
//!
//! `gbak -b host:db` reads a table's rows with one BLR request it builds
//! itself (`backup.epp`, `ReadRelationReq::compile`): a loop over the
//! relation BY ID, a send of every stored field BY ID with its null flag,
//! and one more send whose last parameter says the rows are over.
//!
//! ```text
//! begin
//!   message 0: <a parameter per field> <a short per field> <short: eof>
//!   for (rse 1 (rid <relation> 0) end)
//!     send 0 begin eof := 1; (fid 0 <n>) -> parameter2 0 <i> <null i>; .. end
//!   send 0 eof := 0
//! end
//! ```
//!
//! A parallel worker's (`gbak -par n`) first receives two longs, and keeps the
//! rows of the pointer pages from the one up to the other.
//!
//! [parse] takes that shape and nothing else. The request machine beside it
//! reads the catalog, whole relations at a time and a value at a time; a
//! table is read page by page here, over the image the request was started
//! on, and a field goes to the wire as the bytes it is stored in: the
//! message has the column's own type, and an attachment without a character
//! set is given a text as it is.

use super::*;
use fire_crab_ods::format::dtype;

pub(super) struct Dump {
    rel: u16,
    /// the message the rows are sent as
    pub(super) msg: u8,
    fields: Vec<MsgField>,
    /// each field: its id, its parameter, its null flag's
    sends: Vec<(u16, u16, u16)>,
    eof: u16,
    /// a worker of a parallel backup: only some pointer pages' rows
    pub(super) part: bool,
}

/// A parameter of the message, by the type its column has in a record.
#[derive(Clone, Copy, PartialEq, Debug)]
struct MsgField {
    dtype: u8,
    scale: i8,
    /// a text's bytes; 0 for the others, which have one length each
    length: u16,
}

fn u8_of(b: &[u8], i: &mut usize) -> Option<u8> {
    *i += 1;
    b.get(*i - 1).copied()
}

fn u16_of(b: &[u8], i: &mut usize) -> Option<u16> {
    Some(u16::from_le_bytes([u8_of(b, i)?, u8_of(b, i)?]))
}

/// `want`, exactly here
fn is(b: &[u8], i: &mut usize, want: &[u8]) -> Option<()> {
    let ok = b.get(*i..*i + want.len()) == Some(want);
    *i += want.len();
    ok.then_some(())
}

fn field(b: &[u8], i: &mut usize) -> Option<MsgField> {
    let code = u8_of(b, i)?;
    let (dtype, scaled, sized) = match code {
        14 => (dtype::TEXT, false, true),
        37 => (dtype::VARYING, false, true),
        7 => (dtype::SHORT, true, false),
        8 => (dtype::LONG, true, false),
        9 => (dtype::QUAD, true, false),
        16 => (dtype::INT64, true, false),
        26 => (dtype::INT128, true, false),
        10 => (dtype::REAL, false, false),
        27 => (dtype::DOUBLE, false, false),
        12 => (dtype::SQL_DATE, false, false),
        13 => (dtype::SQL_TIME, false, false),
        35 => (dtype::TIMESTAMP, false, false),
        28 => (dtype::SQL_TIME_TZ, false, false),
        29 => (dtype::TIMESTAMP_TZ, false, false),
        23 => (dtype::BOOLEAN, false, false),
        24 => (dtype::DEC64, false, false),
        25 => (dtype::DEC128, false, false),
        _ => return None,
    };
    let scale = if scaled { u8_of(b, i)? as i8 } else { 0 };
    let length = if sized { u16_of(b, i)? } else { 0 };
    Some(MsgField { dtype, scale, length })
}

/// `blr_dbkey 0` against the first key of the pointer page parameter `p`
/// names: `MAKE_DBKEY(<relation>, 0, 0, <parameter>)`
fn page_bound(b: &[u8], i: &mut usize, op: u8, rel: u16, p: u16) -> Option<()> {
    is(b, i, &[op, 22, 0, 186, 10])?;
    is(b, i, b"MAKE_DBKEY")?;
    is(b, i, &[4, 21, 8, 0])?;
    is(b, i, &u32::from(rel).to_le_bytes())?;
    is(b, i, &[21, 8, 0, 0, 0, 0, 0, 21, 8, 0, 0, 0, 0, 0, 25, 0])?;
    is(b, i, &p.to_le_bytes())
}

/// gbak's request, or None for any other
pub(super) fn parse(b: &[u8]) -> Option<Dump> {
    let i = &mut 0usize;
    is(b, i, &[4, 2])?;
    let part = is(b, &mut i.clone(), &[4, 0, 2, 0, 8, 0, 8, 0, 4]).is_some();
    if part {
        *i += 8;
    }
    let msg = u8::from(part);
    is(b, i, &[4, msg])?;
    let count = u16_of(b, i)?;
    let fields: Vec<MsgField> = (0..count).map(|_| field(b, i)).collect::<Option<_>>()?;
    if part {
        is(b, i, &[12, 0])?;
    }
    is(b, i, &[7, 67, 1, 75])?;
    let rel = u16_of(b, i)?;
    is(b, i, &[0])?;
    if part {
        is(b, i, &[71, 58])?;
        page_bound(b, i, 50, rel, 0)?;
        page_bound(b, i, 51, rel, 1)?;
    }
    is(b, i, &[255, 14, msg, 2, 1, 21, 7, 0, 1, 0, 25, msg])?;
    let eof = u16_of(b, i)?;
    let short = |n: u16| fields.get(n as usize).is_some_and(|f| *f == MsgField { dtype: dtype::SHORT, scale: 0, length: 0 });
    let mut sends = Vec::new();
    while b.get(*i) == Some(&1) {
        is(b, i, &[1, 24, 0])?;
        let id = u16_of(b, i)?;
        is(b, i, &[41, msg])?;
        let (at, null) = (u16_of(b, i)?, u16_of(b, i)?);
        if at >= count || !short(null) {
            return None;
        }
        sends.push((id, at, null));
    }
    is(b, i, &[255, 14, msg, 1, 21, 7, 0, 0, 0, 25, msg])?;
    is(b, i, &eof.to_le_bytes())?;
    is(b, i, &[255, 76])?;
    (*i == b.len() && short(eof)).then_some(Dump { rel, msg, fields, sends, eof, part })
}

impl Dump {
    /// The table read: its name, for the access check; None for what has no
    /// stored rows. (gbak reads a global temporary table too: its own, empty.)
    pub(super) fn relation(&self, db: &Database) -> Option<String> {
        let columns = db.columns("RDB$RELATIONS");
        let at = |n: &str| columns.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
        let (id, name, kind) = (at("RDB$RELATION_ID")?, at("RDB$RELATION_NAME")?, at("RDB$RELATION_TYPE")?);
        let mut found = None;
        for_each_record(db, 6, &select_formats(db, "RDB$RELATIONS", 6), usize::MAX, |v| {
            if v.get(id) == Some(&Value::Int(i64::from(self.rel))) {
                if let (Some(Value::Text(n)), None | Some(Value::Null | Value::Int(0 | 4 | 5))) = (v.get(name), v.get(kind)) {
                    found = Some(n.trim_end().to_string());
                }
            }
        });
        found.filter(|_| self.rel >= 128)
    }

    /// Has the message a text? Only an attachment without a character set
    /// is sent one as it is stored.
    pub(super) fn has_text(&self) -> bool {
        self.sends.iter().any(|(_, at, _)| {
            self.fields.get(*at as usize).is_some_and(|f| matches!(f.dtype, dtype::TEXT | dtype::VARYING))
        })
    }

    /// The message, each parameter as `xdr_datum` writes it: `value` is
    /// what a parameter holds, None for a null (and what is not assigned)
    fn message(&self, more: bool, value: &dyn Fn(u16) -> Result<Option<Vec<u8>>, String>) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        for (n, f) in self.fields.iter().enumerate() {
            let n = n as u16;
            if n == self.eof {
                out.extend_from_slice(&i32::from(more).to_be_bytes());
            } else if let Some((id, ..)) = self.sends.iter().find(|(_, _, null)| *null == n) {
                let null = more && value(*id)?.is_none();
                out.extend_from_slice(&(if null { -1i32 } else { 0 }).to_be_bytes());
            } else {
                let v = match self.sends.iter().find(|(_, at, _)| *at == n) {
                    Some((id, ..)) if more => value(*id)?,
                    _ => None,
                };
                put(&mut out, f, v.as_deref());
            }
        }
        Ok(out)
    }
}

/// The bytes a value of this type has in a record.
fn stored_len(f: &MsgField) -> usize {
    match f.dtype {
        dtype::TEXT => f.length as usize,
        dtype::VARYING => f.length as usize + 2,
        dtype::SHORT => 2,
        dtype::BOOLEAN => 1,
        dtype::LONG | dtype::REAL | dtype::SQL_DATE | dtype::SQL_TIME => 4,
        dtype::TIMESTAMP_TZ => 12,
        dtype::INT128 | dtype::DEC128 => 16,
        _ => 8,
    }
}

fn put(out: &mut Vec<u8>, f: &MsgField, v: Option<&[u8]>) {
    let zero;
    let v = match v {
        Some(v) => v,
        None => {
            zero = vec![0u8; stored_len(f)];
            &zero[..]
        }
    };
    let reversed = |out: &mut Vec<u8>, b: &[u8]| out.extend(b.iter().rev());
    match f.dtype {
        dtype::TEXT => out.extend_from_slice(v),
        dtype::VARYING => {
            let n = u16::from_le_bytes([v[0], v[1]]).min(f.length);
            out.extend_from_slice(&u32::from(n).to_be_bytes());
            out.extend_from_slice(&v[2..2 + n as usize]);
        }
        dtype::SHORT => out.extend_from_slice(&i32::from(i16::from_le_bytes([v[0], v[1]])).to_be_bytes()),
        dtype::BOOLEAN => out.push(v[0]),
        dtype::QUAD => out.extend_from_slice(&quad_wire(v)),
        dtype::TIMESTAMP => v.chunks(4).for_each(|p| reversed(out, p)),
        // a time zone's number is a short of its own, in four bytes
        dtype::SQL_TIME_TZ | dtype::TIMESTAMP_TZ => {
            let zone = v.len() - 4;
            v[..zone].chunks(4).for_each(|p| reversed(out, p));
            out.extend_from_slice(&[0, 0, v[zone + 1], v[zone]]);
        }
        _ => reversed(out, v),
    }
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

/// The request running: where it is in the table.
pub(super) struct Reader {
    dump: Rc<Dump>,
    image: std::sync::Arc<fire_crab_ods::Image>,
    formats: Vec<(u8, Vec<Descriptor>)>,
    pages: Vec<u32>,
    page: usize,
    slot: usize,
    done: bool,
}

impl Reader {
    /// `from` and `to`: the pointer pages of a parallel worker
    pub(super) fn start(dump: &Rc<Dump>, db: &Database, bounds: Option<(i64, i64)>) -> Result<Reader, String> {
        let name = dump.relation(db).ok_or("no such table")?;
        let image = db.bytes();
        let formats = select_formats(db, &name, dump.rel);
        let newest = formats.iter().max_by_key(|(n, _)| *n).ok_or("no format")?;
        // the message must be laid out as the record is
        for (id, at, _) in &dump.sends {
            let d = newest.1.get(*id as usize).filter(|d| d.offset != 0).ok_or("a field that is not stored")?;
            let f = dump.fields.get(*at as usize).ok_or("no such parameter")?;
            let same = match d.dtype {
                dtype::BLOB | dtype::ARRAY | dtype::QUAD => f.dtype == dtype::QUAD,
                dtype::TEXT => f.dtype == d.dtype && f.length == d.length,
                dtype::VARYING => f.dtype == d.dtype && f.length + 2 == d.length,
                _ => f.dtype == d.dtype && f.scale == d.scale,
            };
            if !same {
                return Err(format!("field {id} is asked for as another type"));
            }
        }
        let per_pp = fire_crab_ods::format::data_pages_per_pp(db.page_size) as i64;
        let mut pages = scanned_pages(&image, db.page_size, dump.rel);
        if let Some((from, to)) = bounds {
            pages.retain(|no| {
                fire_crab_ods::page_at(&image, db.page_size, *no)
                    .and_then(DataPage::decode)
                    .is_some_and(|p| (from..to).contains(&(i64::from(p.sequence) / per_pp)))
            });
        }
        db.reserve_relation_read(dump.rel);
        Ok(Reader { dump: dump.clone(), image, formats, pages, page: 0, slot: 0, done: false })
    }

    /// Up to `want` more messages; the last one of all says the rows are over.
    pub(super) fn next(&mut self, db: &Database, want: usize, out: &mut Vec<(i32, Vec<u8>)>) -> Result<(), String> {
        let dump = self.dump.clone();
        let image = self.image.clone();
        let view = ReadView::of(db, &image);
        let Some((newest_no, newest)) = self.formats.iter().max_by_key(|(n, _)| *n) else {
            return Err("no format".into());
        };
        let start = out.len();
        while self.page < self.pages.len() {
            if let Some(dp) = fire_crab_ods::page_at(&image, db.page_size, self.pages[self.page]).and_then(DataPage::decode) {
                for r in dp.records().skip(self.slot) {
                    self.slot += 1;
                    let Some((record, format)) = view.version(&image, db.page_size, &r) else {
                        if view.limbo.get() != 0 {
                            return Err(ExecErr::Eval(EvalErr::RecInLimbo(view.limbo.get())).to_string());
                        }
                        continue;
                    };
                    // a row stored before the table was altered is sent as it
                    // is read now
                    let record = if format == *newest_no {
                        record
                    } else {
                        let old = self.formats.iter().find(|(n, _)| *n == format).ok_or("a record of an unknown format")?;
                        upgrade_image(&record, &old.1, newest, db, dump.rel, *newest_no).map_err(|e| e.to_string())?
                    };
                    let value = |id: u16| -> Result<Option<Vec<u8>>, String> {
                        let n = id as usize;
                        if record.get(n / 8).is_none_or(|b| b & (1 << (n % 8)) != 0) {
                            return Ok(None);
                        }
                        let d = &newest[n];
                        let bytes = record
                            .get(d.offset as usize..d.offset as usize + d.length as usize)
                            .ok_or("a record shorter than its format")?;
                        if matches!(d.dtype, dtype::BLOB | dtype::ARRAY) {
                            let (rel, num) = decode_blob_id(bytes);
                            privs::note_blob_sent(rel, num);
                        }
                        Ok(Some(bytes.to_vec()))
                    };
                    out.push((i32::from(dump.msg), dump.message(true, &value)?));
                    if out.len() - start >= want {
                        return Ok(());
                    }
                }
            }
            self.page += 1;
            self.slot = 0;
        }
        if !self.done {
            self.done = true;
            out.push((i32::from(dump.msg), dump.message(false, &|_| Ok(None))?));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// one INTEGER (field 0) and one BLOB (field 1) of relation 128, as
    /// gbak wrote it
    fn request(part: bool) -> Vec<u8> {
        let m = u8::from(part);
        let mut b = vec![4, 2];
        if part {
            b.extend([4, 0, 2, 0, 8, 0, 8, 0]);
        }
        b.extend([4, m, 5, 0, 9, 0, 8, 0, 7, 0, 7, 0, 7, 0]);
        if part {
            b.extend([12, 0]);
        }
        b.extend([7, 67, 1, 75, 128, 0, 0]);
        if part {
            b.extend([71, 58]);
            for (op, p) in [(50u8, 0u8), (51, 1)] {
                b.extend([op, 22, 0, 186, 10]);
                b.extend(b"MAKE_DBKEY");
                b.extend([4, 21, 8, 0, 128, 0, 0, 0, 21, 8, 0, 0, 0, 0, 0, 21, 8, 0, 0, 0, 0, 0, 25, 0, p, 0]);
            }
        }
        b.extend([255, 14, m, 2, 1, 21, 7, 0, 1, 0, 25, m, 4, 0]);
        b.extend([1, 24, 0, 1, 0, 41, m, 0, 0, 2, 0, 1, 24, 0, 0, 0, 41, m, 1, 0, 3, 0]);
        b.extend([255, 14, m, 1, 21, 7, 0, 0, 0, 25, m, 4, 0, 255, 76]);
        b
    }

    #[test]
    fn only_that_request_is_taken() {
        for part in [false, true] {
            let b = request(part);
            let d = parse(&b).expect("gbak's request");
            assert_eq!((d.rel, d.part, d.eof, d.msg), (128, part, 4, u8::from(part)));
            assert_eq!(d.sends, vec![(1, 0, 2), (0, 1, 3)]);
            // cut short anywhere, or with one byte more, it is another
            assert!((0..b.len()).all(|n| parse(&b[..n]).is_none()));
            assert!(parse(&[b.as_slice(), &[0]].concat()).is_none());
        }
    }

    #[test]
    fn a_message_is_laid_out_as_xdr_does() {
        let d = parse(&request(false)).unwrap();
        let row = |id: u16| Ok((id == 0).then(|| 7i32.to_le_bytes().to_vec()));
        assert_eq!(
            d.message(true, &row).unwrap(),
            [&[0u8; 8][..], &[0, 0, 0, 7], &[255; 4], &[0; 4], &[0, 0, 0, 1]].concat()
        );
        assert_eq!(d.message(false, &row).unwrap(), vec![0u8; 24]);
        let one = |dtype, length, v: &[u8]| {
            let mut out = Vec::new();
            put(&mut out, &MsgField { dtype, scale: 0, length }, Some(v));
            out
        };
        assert_eq!(one(dtype::VARYING, 5, &[2, 0, b'a', b'b', 9, 9, 9]), [0, 0, 0, 2, b'a', b'b', 0, 0]);
        assert_eq!(one(dtype::TEXT, 3, b"abc"), [b'a', b'b', b'c', 0]);
        assert_eq!(one(dtype::SHORT, 0, &(-2i16).to_le_bytes()), (-2i32).to_be_bytes());
        assert_eq!(one(dtype::BOOLEAN, 0, &[1]), [1, 0, 0, 0]);
        assert_eq!(one(dtype::SQL_TIME_TZ, 0, &[1, 0, 0, 0, 2, 3, 0, 0]), [0, 0, 0, 1, 0, 0, 3, 2]);
        assert_eq!(one(dtype::TIMESTAMP, 0, &[1, 0, 0, 0, 2, 0, 0, 0]), [0, 0, 0, 1, 0, 0, 0, 2]);
    }
}
