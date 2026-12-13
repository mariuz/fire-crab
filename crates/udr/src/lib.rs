//! RUST INSIDE THE C++ ENGINE.
//!
//! A registry of pieces of fire-crab, each callable by NAME with TEXT
//! arguments and a text answer, and the C entry point a Firebird UDR
//! module calls them through (`cpp/udr.cpp`, built by `qa/udr-build.sh`
//! into `libfcudr.so`). Loaded into the real engine it is one SQL
//! function,
//!
//! ```sql
//! CREATE FUNCTION FC_CALL (NAME VARCHAR(63), A1 VARCHAR(2000), A2 VARCHAR(2000), A3 VARCHAR(2000))
//!     RETURNS VARCHAR(2000) EXTERNAL NAME 'fcudr!fc_call' ENGINE UDR;
//! ```
//!
//! so the engine itself runs the Rust code, in its own statements, beside
//! its own implementation and over its own data:
//!
//! ```sql
//! SELECT COUNT(*) FROM T WHERE FC_CALL('upper', S, NULL, NULL) IS DISTINCT FROM UPPER(S);
//! ```
//!
//! The same registry is what `fire-crab-cxx`'s tests compare against the
//! C++ snippets, so a piece added here is testable from both directions.
//!
//! # Adding a piece
//! One line in [PIECES] and a function `fn(&[Option<&str>]) -> Answer`.
//! `Ok(None)` is SQL NULL; `Err` raises in the engine with that text.

use fire_crab_ods::decfloat::{self, Dec};
use fire_crab_ods::format::{render_double, Value};
use fire_crab_ods::{decmath, intl, sqz, tz};

/// A piece's answer: text, SQL NULL, or an error raised in the caller.
pub type Answer = Result<Option<String>, String>;
type Piece = fn(&[Option<&str>]) -> Answer;

/// (name, arguments, what it is) - the whole vocabulary.
pub const PIECES: &[(&str, &str, &str, Piece)] = &[
    ("list", "", "the names of the pieces, comma separated", p_list),
    ("upper", "text", "intl::simple_case, upper - the engine's UPPER over UTF8", p_upper),
    ("lower", "text", "intl::simple_case, lower - the engine's LOWER over UTF8", p_lower),
    ("date.render", "days", "format::Value::Date -> YYYY-MM-DD", p_date_render),
    ("time.render", "units", "format::Value::Time -> HH:MM:SS.ffff", p_time_render),
    ("double.render", "double", "format::render_double - CAST(d AS VARCHAR)", p_double_render),
    ("int128.render", "integer, scale", "format::Value::Int128 -> text", p_int128_render),
    ("dec34.canon", "text", "decfloat::parse -> to_string", p_dec_canon),
    ("df.add", "a, b", "decfloat::add", p_df_add),
    ("df.sub", "a, b", "decfloat::sub", p_df_sub),
    ("df.mul", "a, b", "decfloat::mul", p_df_mul),
    ("df.div", "a, b", "decfloat::div", p_df_div),
    ("df.sqrt", "a", "decmath::sqrt", p_df_sqrt),
    ("df.ln", "a", "decmath::ln", p_df_ln),
    ("df.exp", "a", "decmath::exp", p_df_exp),
    ("df.log10", "a", "decmath::log10", p_df_log10),
    ("df.pow", "a, b", "decmath::pow", p_df_pow),
    ("df.cmp", "a, b", "decfloat::cmp -> -1 / 0 / 1", p_df_cmp),
    ("sqz.pack", "hex", "sqz::pack - record RLE compression, hex in / hex out", p_sqz_pack),
    ("sqz.unpack", "hex", "sqz::unpack", p_sqz_unpack),
    ("sqz.runs", "record hex", "sqz::store_runs - the length the record is stored at and its run list (none = raw)", p_sqz_runs),
    ("sqz.unpacked_length", "compressed hex", "sqz::unpacked_length", p_sqz_unpacked_length),
    ("diff.apply", "differences hex, record hex", "tra::apply_differences - a back version from its delta", p_diff_apply),
    ("diff.make", "record hex, record hex", "tra::make_differences - the delta that turns the first into the second; NULL when it does not fit", p_diff_make),
    ("btn.node", "leaf 0/1, kind (0 node, 1 end of level, 2 end of bucket), prefix, key suffix hex, record number, page number", "btr::node_header + read_node - an index node as written, and read back", p_btn_node),
    ("btn.prefix", "previous key hex, key hex", "btr::compute_prefix", p_btn_prefix),
    ("btn.jump", "prefix, key data hex, offset", "btr::jump_node_header + read_jump_node - a jump node as written, and read back", p_btn_jump),
    ("tz.id", "zone name", "tz::zone_id - the engine's time zone id", p_tz_id),
    ("tz.name", "zone id", "tz::zone_text", p_tz_name),
];

/// Call a piece by name. An unknown name is an error naming it.
pub fn call(name: &str, args: &[Option<&str>]) -> Answer {
    match PIECES.iter().find(|p| p.0 == name) {
        Some(p) => (p.3)(args),
        None => Err(format!("fire-crab has no piece named '{}' (FC_CALL('list') names them)", name)),
    }
}

fn arg<'a>(a: &[Option<&'a str>], i: usize) -> Option<&'a str> {
    a.get(i).copied().flatten()
}

fn num<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.trim().parse::<T>().map_err(|_| format!("not a number: '{}'", s))
}

fn dec(s: &str) -> Result<Dec, String> {
    decfloat::parse(s.trim()).ok_or_else(|| format!("not a DECFLOAT: '{}'", s))
}

fn p_list(_: &[Option<&str>]) -> Answer {
    Ok(Some(PIECES.iter().map(|p| p.0).collect::<Vec<_>>().join(",")))
}

fn p_upper(a: &[Option<&str>]) -> Answer {
    Ok(arg(a, 0).map(|s| intl::simple_case(s, true)))
}

fn p_lower(a: &[Option<&str>]) -> Answer {
    Ok(arg(a, 0).map(|s| intl::simple_case(s, false)))
}

fn p_date_render(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    Ok(Some(Value::Date(num::<i32>(s)?).render()))
}

fn p_time_render(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    Ok(Some(Value::Time(num::<u32>(s)?).render()))
}

fn p_double_render(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    Ok(Some(render_double(num::<f64>(s)?)))
}

fn p_int128_render(a: &[Option<&str>]) -> Answer {
    let (Some(v), Some(sc)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    Ok(Some(Value::Int128(num::<i128>(v)?, num::<i8>(sc)?).render()))
}

fn p_dec_canon(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    Ok(Some(decfloat::to_string(&dec(s)?)))
}

fn df2(a: &[Option<&str>], f: fn(&Dec, &Dec) -> Dec) -> Answer {
    let (Some(x), Some(y)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    Ok(Some(decfloat::to_string(&f(&dec(x)?, &dec(y)?))))
}

fn p_df_add(a: &[Option<&str>]) -> Answer { df2(a, decfloat::add) }
fn p_df_sub(a: &[Option<&str>]) -> Answer { df2(a, decfloat::sub) }
fn p_df_mul(a: &[Option<&str>]) -> Answer { df2(a, decfloat::mul) }
fn p_df_div(a: &[Option<&str>]) -> Answer { df2(a, decfloat::div) }

fn math(r: Result<Dec, decmath::MathErr>) -> Answer {
    match r {
        Ok(d) => Ok(Some(decfloat::to_string(&d))),
        Err(e) => Err(format!("decfloat {:?}", e)),
    }
}

fn df1m(a: &[Option<&str>], f: fn(&Dec) -> Result<Dec, decmath::MathErr>) -> Answer {
    let Some(x) = arg(a, 0) else { return Ok(None) };
    math(f(&dec(x)?))
}

fn p_df_sqrt(a: &[Option<&str>]) -> Answer { df1m(a, decmath::sqrt) }
fn p_df_ln(a: &[Option<&str>]) -> Answer { df1m(a, decmath::ln) }
fn p_df_exp(a: &[Option<&str>]) -> Answer { df1m(a, decmath::exp) }
fn p_df_log10(a: &[Option<&str>]) -> Answer { df1m(a, decmath::log10) }

fn p_df_pow(a: &[Option<&str>]) -> Answer {
    let (Some(x), Some(y)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    math(decmath::pow(&dec(x)?, &dec(y)?))
}

fn p_df_cmp(a: &[Option<&str>]) -> Answer {
    let (Some(x), Some(y)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    Ok(Some((decfloat::cmp(&dec(x)?, &dec(y)?) as i32).to_string()))
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("not hex: '{}'", s));
    }
    Ok((0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{:02X}", x)).collect()
}

fn p_sqz_pack(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    Ok(Some(hex(&sqz::pack(&unhex(s)?))))
}

fn p_sqz_unpack(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    match sqz::unpack(&unhex(s)?) {
        Some(b) => Ok(Some(hex(&b))),
        None => Err("decompression error".into()),
    }
}

fn p_diff_apply(a: &[Option<&str>]) -> Answer {
    let (Some(d), Some(r)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    match fire_crab_ods::tra::apply_differences(&unhex(d)?, &unhex(r)?) {
        Some(b) => Ok(Some(hex(&b))),
        None => Err("bad difference record".into()),
    }
}

fn p_diff_make(a: &[Option<&str>]) -> Answer {
    let (Some(r1), Some(r2)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    Ok(fire_crab_ods::tra::make_differences(&unhex(r1)?, &unhex(r2)?).map(|d| hex(&d)))
}

fn p_btn_node(a: &[Option<&str>]) -> Answer {
    let need = |i: usize| arg(a, i).ok_or_else(|| format!("btn.node: argument {} is missing", i + 1));
    let leaf = num::<i64>(need(0)?)? != 0;
    let kind = num::<i64>(need(1)?)?;
    let suffix = unhex(need(3)?)?;
    let (prefix, recno, page) = (num::<u16>(need(2)?)?, num::<i64>(need(4)?)?, num::<i64>(need(5)?)? as u32);
    // setEndLevel() zeroes the node
    let (prefix, suffix, recno, page) = if kind == 1 { (0, Vec::new(), 0, 0) } else { (prefix, suffix, recno, page) };
    let (head, n) = fire_crab_ods::btr::node_header(leaf, kind == 1, kind == 2, prefix, suffix.len() as u16, recno, page);
    let mut node = head[..n].to_vec();
    if kind != 1 {
        node.extend_from_slice(&suffix);
    }
    let back = fire_crab_ods::btr::read_node(&node, 0, leaf).ok_or("the node does not read back")?;
    Ok(Some(format!(
        "{}:{}:{},{},{},{},{}{},{}",
        node.len(),
        hex(&node),
        back.prefix,
        back.length,
        back.record_number,
        back.page_number,
        back.is_end_bucket as u8,
        back.is_end_level as u8,
        back.next_at
    )))
}

fn p_sqz_runs(a: &[Option<&str>]) -> Answer {
    let Some(h) = arg(a, 0) else { return Ok(None) };
    let (len, runs) = fire_crab_ods::sqz::store_runs(&unhex(h)?);
    Ok(Some(format!("{}:{}", len, runs.iter().map(|r| r.to_string()).collect::<Vec<_>>().join(","))))
}

fn p_sqz_unpacked_length(a: &[Option<&str>]) -> Answer {
    let Some(h) = arg(a, 0) else { return Ok(None) };
    Ok(Some(fire_crab_ods::sqz::unpacked_length(&unhex(h)?).to_string()))
}

fn p_btn_jump(a: &[Option<&str>]) -> Answer {
    let need = |i: usize| arg(a, i).ok_or_else(|| format!("btn.jump: argument {} is missing", i + 1));
    let (prefix, data, offset) = (num::<u16>(need(0)?)?, unhex(need(1)?)?, num::<u16>(need(2)?)?);
    let (head, n) = fire_crab_ods::btr::jump_node_header(prefix, data.len() as u16, offset);
    let mut node = head[..n].to_vec();
    node.extend_from_slice(&data);
    let back = fire_crab_ods::btr::read_jump_node(&node, 0).ok_or("the jump node does not read back")?;
    Ok(Some(format!(
        "{}:{}:{},{},{},{}",
        fire_crab_ods::btr::jump_node_size(prefix, data.len() as u16),
        hex(&node),
        back.prefix,
        back.length,
        back.offset,
        back.next_at
    )))
}

fn p_btn_prefix(a: &[Option<&str>]) -> Answer {
    let (Some(p), Some(k)) = (arg(a, 0), arg(a, 1)) else { return Ok(None) };
    Ok(Some(fire_crab_ods::btr::compute_prefix(&unhex(p)?, &unhex(k)?).to_string()))
}

fn p_tz_id(a: &[Option<&str>]) -> Answer {
    Ok(arg(a, 0).and_then(|s| tz::zone_id(s.trim())).map(|z| z.to_string()))
}

fn p_tz_name(a: &[Option<&str>]) -> Answer {
    let Some(s) = arg(a, 0) else { return Ok(None) };
    Ok(Some(tz::zone_text(num::<u16>(s)?)))
}

/// The UDR's way in (see `cpp/udr.cpp`). Arguments are (pointer, length)
/// pairs, a NULL pointer being SQL NULL. Returns 0 with the answer in
/// `out`, 1 for a NULL answer, -1 with a message in `out`. A panic in a
/// piece is caught here: it must not unwind into the engine.
///
/// # Safety
/// `name`/`args[i]` must point at `name_len`/`lens[i]` readable bytes and
/// `out` at `cap` writable ones.
#[no_mangle]
pub unsafe extern "C" fn fc_udr_call(
    name: *const u8,
    name_len: usize,
    args: *const *const u8,
    lens: *const usize,
    argc: usize,
    out: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32 {
    let put = |s: &str| {
        let mut n = s.len().min(cap);
        while !s.is_char_boundary(n) {
            n -= 1;
        }
        std::ptr::copy_nonoverlapping(s.as_ptr(), out, n);
        *out_len = n;
    };
    let text = |p: *const u8, n: usize| -> Result<&str, String> {
        std::str::from_utf8(std::slice::from_raw_parts(p, n)).map_err(|_| "an argument is not UTF-8".to_string())
    };
    let run = || -> Answer {
        let name = text(name, name_len)?.trim_end();
        let mut a: Vec<Option<&str>> = Vec::with_capacity(argc);
        for i in 0..argc {
            let p = *args.add(i);
            a.push(if p.is_null() { None } else { Some(text(p, *lens.add(i))?) });
        }
        match std::panic::catch_unwind(|| call(name, &a)) {
            Ok(r) => r,
            Err(_) => Err(format!("fire-crab piece '{}' panicked", name)),
        }
    };
    match run() {
        Ok(Some(s)) if s.len() > cap => {
            put(&format!("the answer is {} bytes, FC_CALL returns at most {}", s.len(), cap));
            -1
        }
        Ok(Some(s)) => {
            put(&s);
            0
        }
        Ok(None) => 1,
        Err(e) => {
            put(&e);
            -1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_answer() {
        assert_eq!(call("upper", &[Some("abc ß")]), Ok(Some("ABC ß".into())));
        assert_eq!(call("upper", &[None]), Ok(None));
        assert_eq!(call("df.add", &[Some("1.10"), Some("2.2")]), Ok(Some("3.30".into())));
        assert_eq!(call("sqz.unpack", &[call("sqz.pack", &[Some("00000000000000FF")]).unwrap().as_deref()]),
            Ok(Some("00000000000000FF".into())));
        assert!(call("nope", &[]).is_err());
        assert!(call("list", &[]).unwrap().unwrap().contains("df.pow"));
    }

    #[test]
    fn names_are_unique() {
        let mut n: Vec<&str> = PIECES.iter().map(|p| p.0).collect();
        n.sort();
        n.dedup();
        assert_eq!(n.len(), PIECES.len());
    }
}
