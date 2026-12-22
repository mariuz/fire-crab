//! The OUTBOUND attachment of `EXECUTE STATEMENT .. ON EXTERNAL`: a
//! client of the wire protocol, as the engine's EDS provider is one
//! (jrd/extds/IscDS.cpp over the remote provider).
//!
//! The engine opens a real attachment for the data source, as the user
//! (and role) the statement names, so the text runs in a session and a
//! transaction of its own: its CURRENT_CONNECTION, its MON$ATTACHMENTS
//! row, its locks against the caller's. Doing the same here - a
//! loopback connection to this server, or to any server a DSN names -
//! is what gives every one of those its meaning for free.
//!
//! Protocol 13, Srp256 with Arc4 (what [crate::login] speaks). Values
//! come back typed where the caller can use the type (integers with
//! their scale, doubles) and as text otherwise: the caller assigns them
//! to typed variables, which cast from text exactly as the engine's
//! message coercion does.

const OP_OPEN_BLOB2: i32 = 56;
const OP_GET_SEGMENT: i32 = 36;
const OP_CLOSE_BLOB: i32 = 39;

use crate::{
    XdrWriter, OP_ALLOCATE_STATEMENT, OP_COMMIT, OP_EXECUTE, OP_FETCH, OP_FETCH_RESPONSE,
    OP_FREE_STATEMENT, OP_PREPARE_STATEMENT, OP_RESPONSE, OP_ROLLBACK, OP_TRANSACTION,
    DSQL_DROP, SQL_DIALECT_3,
};
use std::io::{Read, Write};

/// One status-vector argument, as the wire carries it.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// isc_arg_gds (1), and isc_arg_warning (18) which starts a warning
    Gds(i32),
    Warning(i32),
    /// isc_arg_number (4)
    Num(i32),
    /// isc_arg_string (2), cstring (3), interpreted (5), sql_state (19)
    Str(String),
    SqlState(String),
}

/// What went wrong: the other server's status vector, or the
/// connection itself (no vector to give).
#[derive(Clone, Debug)]
pub enum ExtErr {
    Status(Vec<Arg>),
    Io(String),
}

impl From<std::io::Error> for ExtErr {
    fn from(e: std::io::Error) -> Self {
        ExtErr::Io(e.to_string())
    }
}

/// A fetched value.
#[derive(Clone, Debug, PartialEq)]
pub enum ExtVal {
    Null,
    /// an exact number: digits and the scale (SMALLINT .. BIGINT,
    /// NUMERIC/DECIMAL up to 18 digits)
    Int(i64, i8),
    Double(f64),
    /// everything else, as the server renders it to text: CHAR keeps
    /// its blanks, a BOOLEAN reads TRUE / FALSE
    Text(String),
    /// a BOOLEAN, read back from its text
    Bool(bool),
    /// a blob's content, read whole (the engine's EDS copies it into a
    /// blob of the caller's)
    Blob(Vec<u8>),
    /// (a blob's id, until its content is read)
    BlobId([u8; 8]),
}

/// A parameter value.
#[derive(Clone, Debug)]
pub enum ExtParam {
    Null,
    Int(i64, i8),
    Double(f64),
    Text(String),
}

/// Where in the statement's life a failure came: the engine's
/// "Execute statement error at <where>" names it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    Attach,
    Start,
    Prepare,
    Execute,
    Fetch,
    Commit,
    Rollback,
}

impl Stage {
    pub fn engine_name(self) -> &'static str {
        match self {
            Stage::Attach => "attach",
            Stage::Start => "isc_start_transaction",
            Stage::Prepare => "isc_dsql_prepare",
            Stage::Execute => "isc_dsql_execute2",
            Stage::Fetch => "isc_dsql_fetch",
            Stage::Commit => "isc_commit_transaction",
            Stage::Rollback => "isc_rollback_transaction",
        }
    }
}

/// What one statement gave back.
#[derive(Debug)]
pub enum Outcome {
    /// a statement with no result set
    Done,
    /// a query's rows (all of them: a FOR loop walks them afterwards)
    Rows(Vec<Vec<ExtVal>>),
}

/// The column (or parameter) shape the describe announced.
#[derive(Clone, Copy, Debug)]
struct Var {
    sqltype: i32,
    scale: i32,
    length: i32,
}

/// An open attachment to a data source.
pub struct ExtConn {
    att: crate::Attachment,
    /// the transaction now open on it, if any
    pub tr: Option<i32>,
}

/// The data source a DSN names: host and port (None: the server this
/// runs in) and the database. `localhost:` with no port is the default
/// port's server - for the engine itself; for this server, itself -
/// which [split_dsn]'s caller decides.
pub fn split_dsn(dsn: &str) -> (Option<(String, Option<u16>)>, String) {
    let d = dsn.trim();
    // inet://host[:port]/path, inet4://, inet6://
    for scheme in ["inet://", "inet4://", "inet6://"] {
        if let Some(rest) = d.strip_prefix(scheme) {
            let (hp, path) = match rest.find('/') {
                Some(i) => (&rest[..i], &rest[i + 1..]),
                None => (rest, ""),
            };
            let (h, p) = match hp.rsplit_once(':') {
                Some((h, p)) if !h.ends_with(']') || hp.starts_with('[') => (h, p.parse().ok()),
                _ => (hp, None),
            };
            let h = h.trim_start_matches('[').trim_end_matches(']');
            return (Some((h.to_string(), p)), path.to_string());
        }
    }
    // host[/port]:path - a drive letter (one character) is not a host
    if let Some(i) = d.find(':') {
        if i > 1 {
            let hp = &d[..i];
            let path = &d[i + 1..];
            let (h, p) = match hp.split_once('/') {
                Some((h, p)) => (h, p.parse().ok()),
                None => (hp, None),
            };
            return (Some((h.to_string(), p)), path.to_string());
        }
    }
    (None, d.to_string())
}

fn ioerr(m: &str) -> ExtErr {
    ExtErr::Io(m.to_string())
}

impl ExtConn {
    /// Attach as `user` / `password`, with `role` when one is named, in
    /// the connection character set `lc_ctype` (the caller's: the
    /// engine's EDS attaches in its own attachment's).
    pub fn connect(
        host: &str,
        port: u16,
        path: &str,
        user: &str,
        password: &str,
        role: Option<&str>,
        lc_ctype: &str,
        ext_call_depth: u32,
    ) -> Result<ExtConn, ExtErr> {
        let mut rnd = [0u8; 32];
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            let _ = f.read_exact(&mut rnd);
        }
        let att = crate::login_full(host, port, path, user, password, role, lc_ctype, ext_call_depth, &rnd, &[13])?;
        Ok(ExtConn { att, tr: None })
    }

    fn send(&mut self, w: &XdrWriter) -> Result<(), ExtErr> {
        let ct = self.att.enc.transform(w.finish());
        self.att.stream.write_all(&ct)?;
        Ok(())
    }
    fn int(&mut self) -> Result<i32, ExtErr> {
        let mut b = [0u8; 4];
        self.att.stream.read_exact(&mut b)?;
        let p = self.att.dec.transform(&b);
        Ok(i32::from_be_bytes([p[0], p[1], p[2], p[3]]))
    }
    fn raw(&mut self, n: usize) -> Result<Vec<u8>, ExtErr> {
        let mut b = vec![0u8; n];
        self.att.stream.read_exact(&mut b)?;
        Ok(self.att.dec.transform(&b))
    }
    fn bytes(&mut self) -> Result<Vec<u8>, ExtErr> {
        let n = self.int()? as usize;
        let pad = (4 - n % 4) % 4;
        let mut d = self.raw(n + pad)?;
        d.truncate(n);
        Ok(d)
    }

    /// An op_response: (handle, data), or the status it failed with.
    fn response(&mut self) -> Result<(i32, Vec<u8>), ExtErr> {
        let op = self.int()?;
        if op != OP_RESPONSE {
            return Err(ioerr(&format!("expected op_response, got op {op}")));
        }
        let handle = self.int()?;
        self.int()?;
        self.int()?; // blob id
        let data = self.bytes()?;
        let st = read_status(&mut |want_str| {
            if want_str {
                self.bytes().map(Some)
            } else {
                self.int().map(|v| {
                    // (smuggled through: an int as four bytes)
                    Some(v.to_be_bytes().to_vec())
                })
            }
        })?;
        if st.iter().any(|a| matches!(a, Arg::Gds(c) if *c != 0)) {
            return Err(ExtErr::Status(st));
        }
        Ok((handle, data))
    }

    /// Start a transaction with this TPB.
    pub fn start(&mut self, tpb: &[u8]) -> Result<(), ExtErr> {
        let mut w = XdrWriter::default();
        w.int(OP_TRANSACTION).int(self.att.handle).bytes(tpb);
        self.send(&w)?;
        self.tr = Some(self.response()?.0);
        Ok(())
    }

    /// Commit (or roll back) the open transaction.
    pub fn end(&mut self, commit: bool) -> Result<(), ExtErr> {
        let Some(tr) = self.tr.take() else { return Ok(()) };
        let mut w = XdrWriter::default();
        w.int(if commit { OP_COMMIT } else { OP_ROLLBACK }).int(tr);
        self.send(&w)?;
        self.response()?;
        Ok(())
    }

    /// Run one statement in the open transaction: prepare, execute with
    /// the parameters, fetch every row of a query. A failure says at
    /// which stage it came.
    pub fn run(&mut self, sql: &str, params: &[ExtParam]) -> Result<Outcome, (Stage, ExtErr)> {
        let tr = self.tr.ok_or((Stage::Execute, ioerr("no transaction")))?;
        let mut w = XdrWriter::default();
        w.int(OP_ALLOCATE_STATEMENT).int(self.att.handle);
        self.send(&w).map_err(|e| (Stage::Prepare, e))?;
        let stmt = self.response().map_err(|e| (Stage::Prepare, e))?.0;
        let r = self.run_in(tr, stmt, sql, params);
        // the statement is freed whatever happened to it
        let mut w = XdrWriter::default();
        w.int(OP_FREE_STATEMENT).int(stmt).int(DSQL_DROP);
        if self.send(&w).is_ok() {
            let _ = self.response();
        }
        r
    }

    fn run_in(&mut self, tr: i32, stmt: i32, sql: &str, params: &[ExtParam]) -> Result<Outcome, (Stage, ExtErr)> {
        let mut w = XdrWriter::default();
        w.int(OP_PREPARE_STATEMENT)
            .int(tr)
            .int(stmt)
            .int(SQL_DIALECT_3)
            .str(sql)
            .bytes(DESCRIBE)
            .int(65535);
        self.send(&w).map_err(|e| (Stage::Prepare, e))?;
        let (_, info) = self.response().map_err(|e| (Stage::Prepare, e))?;
        let d = parse_info(&info).ok_or((Stage::Prepare, ioerr("could not read the describe")))?;
        // a transaction verb is the caller's to say, not the text's: EDS
        // refuses one at its prepare (isc_eds_tran_ctrl, measured)
        if matches!(d.stmt_type, 9..=11) {
            return Err((Stage::Prepare, ExtErr::Status(vec![Arg::Gds(335544986)])));
        }
        if d.bind.len() != params.len() {
            // the engine's own check (EDS: "Input parameters mismatch")
            return Err((Stage::Prepare, ExtErr::Status(vec![Arg::Gds(335544573)])));
        }

        // the input message: each parameter in a shape of its own value's
        let (in_blr, in_msg) = encode_params(params);
        let mut w = XdrWriter::default();
        w.int(OP_EXECUTE).int(stmt).int(tr);
        if params.is_empty() {
            w.bytes(&[]).int(0).int(0);
        } else {
            w.bytes(&in_blr).int(0).int(1);
        }
        let mut buf = w.finish().to_vec();
        buf.extend_from_slice(&in_msg);
        let ct = self.att.enc.transform(&buf);
        self.att.stream.write_all(&ct).map_err(|e| (Stage::Execute, e.into()))?;
        self.response().map_err(|e| (Stage::Execute, e))?;

        // a query (select, select for update) has rows to fetch
        if !matches!(d.stmt_type, 1 | 12) || d.select.is_empty() {
            return Ok(Outcome::Done);
        }
        let blr = out_blr(&d.select);
        let mut rows = Vec::new();
        'all: loop {
            let mut w = XdrWriter::default();
            w.int(OP_FETCH).int(stmt).bytes(&blr).int(0).int(200);
            self.send(&w).map_err(|e| (Stage::Fetch, e))?;
            let mut got = 0;
            loop {
                let op = self.int().map_err(|e| (Stage::Fetch, e))?;
                if op == OP_RESPONSE {
                    // the fetch failed: the op_response's status says why
                    self.int().and_then(|_| self.int()).and_then(|_| self.int()).map_err(|e| (Stage::Fetch, e))?;
                    self.bytes().map_err(|e| (Stage::Fetch, e))?;
                    let st = read_status(&mut |s| if s { self.bytes().map(Some) } else { self.int().map(|v| Some(v.to_be_bytes().to_vec())) })
                        .map_err(|e| (Stage::Fetch, e))?;
                    return Err((Stage::Fetch, ExtErr::Status(st)));
                }
                if op != OP_FETCH_RESPONSE {
                    return Err((Stage::Fetch, ioerr("fetch: unexpected op")));
                }
                let status = self.int().map_err(|e| (Stage::Fetch, e))?;
                let messages = self.int().map_err(|e| (Stage::Fetch, e))?;
                if status == 100 {
                    break 'all;
                }
                if messages == 0 {
                    if got == 0 {
                        break 'all;
                    }
                    break;
                }
                let row = self.read_row(&d.select).map_err(|e| (Stage::Fetch, e))?;
                rows.push(row);
                got += 1;
            }
        }
        // the blobs, read once the cursor is done
        for row in rows.iter_mut() {
            for v in row.iter_mut() {
                if let ExtVal::BlobId(id) = v {
                    let id = *id;
                    *v = ExtVal::Blob(self.read_blob(tr, &id).map_err(|e| (Stage::Fetch, e))?);
                }
            }
        }
        Ok(Outcome::Rows(rows))
    }

    /// A blob's whole content: open, every segment, close.
    fn read_blob(&mut self, tr: i32, id: &[u8; 8]) -> Result<Vec<u8>, ExtErr> {
        let mut w = XdrWriter::default();
        w.int(OP_OPEN_BLOB2).bytes(&[]).int(tr);
        let mut buf = w.finish().to_vec();
        buf.extend_from_slice(id);
        let ct = self.att.enc.transform(&buf);
        self.att.stream.write_all(&ct)?;
        let blob = self.response()?.0;
        let mut out = Vec::new();
        loop {
            let mut w = XdrWriter::default();
            w.int(OP_GET_SEGMENT).int(blob).int(32767).bytes(&[]);
            self.send(&w)?;
            // the object is the segment state: 2 = isc_segstr_eof
            let op = self.int()?;
            if op != OP_RESPONSE {
                return Err(ioerr("get_segment: expected op_response"));
            }
            let state = self.int()?;
            self.int()?;
            self.int()?;
            let data = self.bytes()?;
            let st = read_status(&mut |s| if s { self.bytes().map(Some) } else { self.int().map(|v| Some(v.to_be_bytes().to_vec())) })?;
            if st.iter().any(|a| matches!(a, Arg::Gds(c) if *c != 0)) {
                return Err(ExtErr::Status(st));
            }
            // the data is segments, each a two-byte length and its bytes
            let mut i = 0;
            while i + 2 <= data.len() {
                let n = u16::from_le_bytes([data[i], data[i + 1]]) as usize;
                out.extend_from_slice(&data[i + 2..(i + 2 + n).min(data.len())]);
                i += 2 + n;
            }
            if state == 2 || data.is_empty() {
                break;
            }
        }
        let mut w = XdrWriter::default();
        w.int(OP_CLOSE_BLOB).int(blob);
        self.send(&w)?;
        self.response()?;
        Ok(out)
    }

    fn read_row(&mut self, cols: &[Var]) -> Result<Vec<ExtVal>, ExtErr> {
        let n = cols.len();
        let map_len = n.div_ceil(8).div_ceil(4) * 4;
        let nulls = self.raw(map_len)?;
        let mut row = Vec::with_capacity(n);
        for (i, c) in cols.iter().enumerate() {
            if nulls[i / 8] >> (i % 8) & 1 != 0 {
                row.push(ExtVal::Null);
                continue;
            }
            row.push(match out_kind(c) {
                Kind::Int => {
                    let b = self.raw(8)?;
                    ExtVal::Int(i64::from_be_bytes(b[..8].try_into().unwrap()), c.scale as i8)
                }
                Kind::Double => {
                    let b = self.raw(8)?;
                    ExtVal::Double(f64::from_be_bytes(b[..8].try_into().unwrap()))
                }
                Kind::Blob => {
                    let b = self.raw(8)?;
                    ExtVal::BlobId(b[..8].try_into().unwrap())
                }
                Kind::Text(_) => {
                    let d = self.bytes()?;
                    let t = String::from_utf8_lossy(&d).into_owned();
                    if c.sqltype & !1 == 32764 {
                        ExtVal::Bool(t.trim().eq_ignore_ascii_case("TRUE"))
                    } else {
                        ExtVal::Text(t)
                    }
                }
            });
        }
        Ok(row)
    }

    /// op_detach; a failure is no one's business by then.
    pub fn close(mut self) {
        let _ = self.end(false);
        let _ = self.att.detach();
    }
}

/// Read a status vector, items until isc_arg_end. `next(true)` reads a
/// string, `next(false)` an int (as four big-endian bytes).
fn read_status(next: &mut dyn FnMut(bool) -> Result<Option<Vec<u8>>, ExtErr>) -> Result<Vec<Arg>, ExtErr> {
    let int = |v: Option<Vec<u8>>| -> i32 {
        v.map(|b| i32::from_be_bytes([b[0], b[1], b[2], b[3]])).unwrap_or(0)
    };
    let mut out = Vec::new();
    loop {
        let t = int(next(false)?);
        match t {
            0 => break,
            1 => out.push(Arg::Gds(int(next(false)?))),
            18 => out.push(Arg::Warning(int(next(false)?))),
            4 => out.push(Arg::Num(int(next(false)?))),
            19 => out.push(Arg::SqlState(String::from_utf8_lossy(&next(true)?.unwrap_or_default()).into_owned())),
            _ => out.push(Arg::Str(String::from_utf8_lossy(&next(true)?.unwrap_or_default()).into_owned())),
        }
    }
    // a clean response is a lone isc_arg_gds 0
    Ok(out)
}

/// The engine's rendering of a status vector, one message a line as
/// `<code> : <text>` (fb_interpret, what EDS puts in its error) -
/// warnings and the SQLSTATE left out.
pub fn render_status(st: &[Arg]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < st.len() {
        if let Arg::Gds(code) = st[i] {
            i += 1;
            let mut args: Vec<String> = Vec::new();
            while let Some(a) = st.get(i) {
                match a {
                    Arg::Str(s) => args.push(s.clone()),
                    Arg::Num(n) => args.push(n.to_string()),
                    Arg::SqlState(_) => {}
                    _ => break,
                }
                i += 1;
            }
            let text = crate::msgtext::MESSAGES
                .iter()
                .find(|(c, _)| *c as i32 == code)
                .map(|(_, t)| *t)
                .unwrap_or("");
            let mut t = text.to_string();
            for (k, a) in args.iter().enumerate().rev() {
                t = t.replace(&format!("@{}", k + 1), a);
            }
            out.push_str(&format!("{} : {}\n", code, t));
        } else {
            i += 1;
        }
    }
    out
}

// isc_info_sql_* items asked at prepare: the statement type, then both
// sections' types, scales and lengths
const DESCRIBE: &[u8] = &[
    21, // stmt_type
    4, 7, 9, 11, 12, 13, 14, 8, // select: describe_vars, sqlda_seq, type, sub_type, scale, length, describe_end
    5, 7, 9, 11, 12, 13, 14, 8, // bind: the same
    1,  // end
];

struct Describe {
    stmt_type: i32,
    select: Vec<Var>,
    bind: Vec<Var>,
}

fn parse_info(b: &[u8]) -> Option<Describe> {
    let mut d = Describe { stmt_type: 0, select: Vec::new(), bind: Vec::new() };
    let mut section = 0u8;
    let mut cur: Option<Var> = None;
    let mut i = 0;
    let num = |b: &[u8], at: usize| -> Option<(i32, usize)> {
        let n = u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]) as usize;
        let mut v: i64 = 0;
        for k in 0..n {
            v |= (*b.get(at + 2 + k)? as i64) << (8 * k);
        }
        // sign-extend
        if n > 0 && n < 8 && v >> (8 * n - 1) & 1 == 1 {
            v -= 1 << (8 * n);
        }
        Some((v as i32, at + 2 + n))
    };
    let push = |d: &mut Describe, section: u8, v: Var| {
        if section == 4 {
            d.select.push(v)
        } else {
            d.bind.push(v)
        }
    };
    while i < b.len() {
        let item = b[i];
        i += 1;
        match item {
            1 => break,
            2 => return None, // truncated
            21 => {
                let (v, n) = num(b, i)?;
                d.stmt_type = v;
                i = n;
            }
            4 | 5 => section = item,
            7 => {
                let (_, n) = num(b, i)?; // the count
                i = n;
            }
            9 => {
                if let Some(v) = cur.take() {
                    push(&mut d, section, v);
                }
                let (_, n) = num(b, i)?;
                i = n;
                cur = Some(Var { sqltype: 0, scale: 0, length: 0 });
            }
            11 | 12 | 13 | 14 => {
                let (v, n) = num(b, i)?;
                i = n;
                if let Some(c) = cur.as_mut() {
                    match item {
                        11 => c.sqltype = v,
                        13 => c.scale = v,
                        14 => c.length = v,
                        _ => {}
                    }
                }
            }
            8 => {
                if let Some(v) = cur.take() {
                    push(&mut d, section, v);
                }
            }
            _ => {
                // an item this does not ask: its length says how far
                let (_, n) = num(b, i)?;
                i = n;
            }
        }
    }
    Some(d)
}

enum Kind {
    Int,
    Double,
    Text(u16),
    Blob,
}

/// How a column is asked for in the fetch message.
fn out_kind(c: &Var) -> Kind {
    match c.sqltype & !1 {
        500 | 496 | 580 => Kind::Int,
        482 | 480 => Kind::Double,
        // room for four bytes a character whatever the describe counted
        452 | 448 => Kind::Text((c.length.max(1) as i64 * 4).min(32765) as u16),
        // a BOOLEAN is TRUE / FALSE; dates, times, INT128, DECFLOAT
        // and a blob's text as the server writes them
        32764 => Kind::Text(5),
        520 => Kind::Blob,
        _ => Kind::Text(256),
    }
}

/// The fetch message's BLR: each column in its [out_kind], each with a
/// null indicator.
fn out_blr(cols: &[Var]) -> Vec<u8> {
    let mut blr: Vec<u8> = vec![5, 2, 4, 0];
    blr.extend_from_slice(&((cols.len() * 2) as u16).to_le_bytes());
    for c in cols {
        match out_kind(c) {
            Kind::Int => blr.extend_from_slice(&[16, c.scale as i8 as u8]),
            Kind::Double => blr.push(27),
            Kind::Blob => blr.extend_from_slice(&[9, 0]), // blr_quad
            Kind::Text(len) => {
                blr.push(37);
                blr.extend_from_slice(&len.to_le_bytes());
            }
        }
        blr.extend_from_slice(&[7, 0]);
    }
    blr.extend_from_slice(&[255, 76]);
    blr
}

/// The input message: its BLR and its XDR data (null bitmap, then the
/// values that are not null).
fn encode_params(params: &[ExtParam]) -> (Vec<u8>, Vec<u8>) {
    let mut blr: Vec<u8> = vec![5, 2, 4, 0];
    blr.extend_from_slice(&((params.len() * 2) as u16).to_le_bytes());
    let mut data = Vec::new();
    let map_len = params.len().div_ceil(8).div_ceil(4) * 4;
    let mut map = vec![0u8; map_len];
    for (i, p) in params.iter().enumerate() {
        match p {
            ExtParam::Int(_, s) => blr.extend_from_slice(&[16, *s as u8]),
            ExtParam::Double(_) => blr.push(27),
            ExtParam::Text(t) => {
                blr.push(37);
                blr.extend_from_slice(&(t.len().clamp(1, 32765) as u16).to_le_bytes());
            }
            ExtParam::Null => {
                map[i / 8] |= 1 << (i % 8);
                blr.extend_from_slice(&[37, 1, 0]);
            }
        }
        blr.extend_from_slice(&[7, 0]);
    }
    blr.extend_from_slice(&[255, 76]);
    data.extend_from_slice(&map);
    for p in params {
        match p {
            ExtParam::Int(v, _) => data.extend_from_slice(&v.to_be_bytes()),
            ExtParam::Double(v) => data.extend_from_slice(&v.to_be_bytes()),
            ExtParam::Text(t) => {
                let b = t.as_bytes();
                data.extend_from_slice(&(b.len() as i32).to_be_bytes());
                data.extend_from_slice(b);
                data.extend(std::iter::repeat_n(0u8, (4 - b.len() % 4) % 4));
            }
            ExtParam::Null => {}
        }
    }
    (blr, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsn_forms() {
        assert_eq!(split_dsn("localhost:/tmp/a.fdb"), (Some(("localhost".into(), None)), "/tmp/a.fdb".into()));
        assert_eq!(split_dsn("127.0.0.1/4601:/tmp/a.fdb"), (Some(("127.0.0.1".into(), Some(4601))), "/tmp/a.fdb".into()));
        assert_eq!(split_dsn("inet4://127.0.0.1//tmp/a.fdb"), (Some(("127.0.0.1".into(), None)), "/tmp/a.fdb".into()));
        assert_eq!(split_dsn("inet6://[::1]:3050//tmp/a.fdb"), (Some(("::1".into(), Some(3050))), "/tmp/a.fdb".into()));
        assert_eq!(split_dsn("/tmp/a.fdb"), (None, "/tmp/a.fdb".into()));
        assert_eq!(split_dsn("employee"), (None, "employee".into()));
    }

    #[test]
    fn status_text() {
        let st = vec![Arg::Gds(335544569), Arg::Gds(335544436), Arg::Num(-206), Arg::Gds(335544578), Arg::Gds(335544382), Arg::Str("\"NOPE\"".into())];
        let t = render_status(&st);
        assert!(t.starts_with("335544569 : Dynamic SQL Error\n335544436 : SQL error code = -206\n"), "{t}");
        assert!(t.ends_with("335544382 : \"NOPE\"\n"), "{t}");
    }
}
