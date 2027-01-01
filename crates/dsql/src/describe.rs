//! What a SELECT's columns are, for a statement only this compiler reads: the
//! names, the source and the type of each (`DsqlDescMaker`, `MAKE_desc`).

use super::*;

/// One output column.
#[derive(Clone, Debug)]
pub struct SelectItem {
    /// the client's name for it
    pub alias: String,
    /// its own name: the source column's, or the operation's
    pub field: String,
    /// the relation or procedure it is read from, the column there, and the
    /// alias that stands for that relation
    pub source: Option<(String, String, Option<String>)>,
    /// None for a bare NULL, and for a source column of no type the compiler
    /// knows: the catalog has it
    pub of: Option<TypeSpec>,
    /// a blob: its subtype and character set
    pub blob: Option<(i16, u16)>,
    /// it may be NULL whatever it reads
    pub nullable: bool,
    /// the columns it reads, whose NULL makes it NULL
    pub reads: Vec<(String, String)>,
    /// an exact number's NUMERIC / DECIMAL subtype, where what it reads does
    /// not give it
    pub subtype: Option<i16>,
}

/// The columns of a whole SELECT, or None where one of them is of a type this
/// compiler does not know.
pub fn describe_select(sql: &str) -> Option<Vec<SelectItem>> {
    let text = format!("{};", sql.trim().trim_end_matches(';'));
    let toks = lex(&text)?;
    let more = recursive_members(&toks);
    let mut p = view_parser(&toks, &more);
    p.insert_src = true;
    if p.kw("WITH") {
        let _ = p.kw("RECURSIVE");
        p.parse_cte()?;
    }
    let list = p.i + 1;
    if !p.kw("SELECT") {
        return None;
    }
    let TrigStmt::ForSel(one) = p.select_stmt(false)? else { return None };
    if p.i != toks.len() || p.ctes.iter().any(|c| !c.4) {
        return None;
    }
    let names = std::mem::take(&mut p.item_names);
    if names.len() != one.col_vals.len() {
        return None;
    }
    let words = first_words(toks.get(list..)?);
    names
        .into_iter()
        .enumerate()
        .map(|(i, alias)| {
            let item = p.describe_item(&one, i, alias, &words);
            if item.is_none() && std::env::var("FC_EXEC_SELECT_TRACE").is_ok() {
                eprintln!("[dsql] column {} undescribed: {:?}", i + 1, one.col_vals[i]);
            }
            item
        })
        .collect()
}

/// The word each item of a select list starts with.
fn first_words(toks: &[Tok]) -> Vec<String> {
    let word = |t: Option<&Tok>| match t {
        Some(Tok::Ident(x)) => x.clone(),
        _ => String::new(),
    };
    let mut i = usize::from(matches!(word(toks.first()).as_str(), "DISTINCT" | "ALL"));
    while matches!(word(toks.get(i)).as_str(), "FIRST" | "SKIP") {
        i += 2;
    }
    let mut out = vec![word(toks.get(i))];
    let mut depth = 0i32;
    for (k, t) in toks.iter().enumerate().skip(i) {
        match t {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Comma if depth == 0 => out.push(word(toks.get(k + 1))),
            Tok::Ident(w) if depth == 0 && w == "FROM" && word(toks.get(k.wrapping_sub(1))) != "DISTINCT" => break,
            _ => {}
        }
    }
    out
}

/// A computed number's subtype, where it is not its operands'.
fn subtype_of(v: &Val, written: Option<&str>) -> Option<i16> {
    match v {
        Val::Cast(_, inner) if matches!(**inner, Val::ValueIf(..) | Val::Decode(..)) && written != Some("CAST") => None,
        Val::Cast(Dsc::Num(_, scale), _) => Some(i16::from(*scale != 0)),
        Val::SysFn(name, _) if matches!(name.as_str(), "ROUND" | "TRUNC" | "ABS" | "MOD" | "MAXVALUE" | "MINVALUE") => None,
        Val::SysFn(..) | Val::Div(..) | Val::Extract(..) | Val::StrLen(..) => Some(0),
        _ => None,
    }
}

/// What an item's NULL depends on.
#[derive(Default)]
struct Nulls {
    always: bool,
    reads: Vec<(String, String)>,
}

impl<'a> P<'a> {
    fn describe_item(&self, one: &ForSel, i: usize, alias: Option<String>, words: &[String]) -> Option<SelectItem> {
        let v = &one.col_vals[i];
        let written = (words.len() == one.col_vals.len()).then(|| words[i].as_str());
        let plain = |field: String, of| SelectItem {
            alias: alias.clone().unwrap_or_else(|| field.clone()),
            field,
            source: None,
            of,
            nullable: true,
            reads: Vec::new(),
            blob: None,
            subtype: None,
        };
        if one.union_.is_some() {
            let of = spec_of_branch(self.union_branch_dsc(v)?)?;
            return Some(plain(String::new(), Some(of)));
        }
        if let Some((relation, column, by)) = self.source_of(one, v) {
            let of = self.typed_value(v, one, 0).and_then(|v| self.union_branch_dsc(&v)).and_then(spec_of_branch);
            return Some(SelectItem {
                source: Some((relation.clone(), column.clone(), by)),
                nullable: false,
                reads: vec![(relation, column.clone())],
                ..plain(column, of)
            });
        }
        let field = self.item_name(one, v, written)?;
        if *v == Val::Null {
            return Some(plain(field, None));
        }
        let mut nulls = Nulls::default();
        self.nulls_of(one, v, &mut nulls)?;
        if let Some(blob) = self.list_of(one, v) {
            return Some(SelectItem { blob: Some(blob), ..plain(field, None) });
        }
        let of = spec_of_branch(self.union_branch_dsc(&self.typed_value(v, one, 0)?)?)?;
        Some(SelectItem {
            nullable: nulls.always,
            reads: nulls.reads,
            subtype: subtype_of(v, written),
            ..plain(field, Some(of))
        })
    }

    /// What a system function answers (SysFunction.cpp's make functions), and
    /// what else is a value of a type of its own.
    pub(crate) fn function_dsc(&self, v: &Val) -> Option<BranchDsc> {
        use BranchDsc::{Approx, Boolean, Date, DecFloat, Exact, Text, Timestamp, TimestampTz};
        let text = |v: &Val| match self.union_branch_dsc(v)? {
            Text { chars, cs, .. } => Some((chars, cs)),
            _ => None,
        };
        let constant = |v: &Val| match v {
            Val::Int(n) => u16::try_from(*n).ok(),
            _ => None,
        };
        let varying = |chars: u32, cs: u16| {
            let chars = u16::try_from(chars).ok()?;
            (u32::from(chars) * u32::from(charset_bpc(cs)) <= 32765).then_some(Text { varying: true, chars, cs })
        };
        let (name, args) = match v {
            Val::SysFn(name, args) => (name.as_str(), args),
            Val::GenId(..) | Val::GenId2(_) => return Some(Exact(blr::INT64, 0)),
            Val::UserName | Val::CurrentRole => return varying(63, 4),
            Val::Trim(_, _, v) => {
                let (chars, cs) = text(v)?;
                return varying(chars.into(), cs);
            }
            Val::Substring(v, _, n) => {
                let (chars, cs) = text(v)?;
                return varying(constant(n).map_or(chars, |n| n.min(chars)).into(), cs);
            }
            _ => return None,
        };
        let of = |i: usize| self.union_branch_dsc(args.get(i)?);
        match name {
            "ACOS" | "ACOSH" | "ASIN" | "ASINH" | "ATAN" | "ATANH" | "ATAN2" | "COS" | "COSH" | "COT" | "SIN" | "SINH" | "TAN" | "TANH" | "PI" | "RAND" => {
                Some(Approx(true))
            }
            "EXP" | "LN" | "LOG" | "LOG10" | "POWER" | "SQRT" => {
                let (mut decimal, mut double) = (false, false);
                for i in 0..args.len() {
                    let k = of(i)?;
                    decimal |= matches!(k, DecFloat(_) | Exact(26, _));
                    double |= matches!(k, Approx(_));
                }
                Some(if decimal && !double { DecFloat(true) } else { Approx(true) })
            }
            "CEIL" | "CEILING" | "FLOOR" => match of(0)? {
                Exact(blr::SHORT, _) => Some(Exact(blr::LONG, 0)),
                Exact(blr::LONG | blr::INT64, _) => Some(Exact(blr::INT64, 0)),
                Exact(wide, _) => Some(Exact(wide, 0)),
                DecFloat(_) => Some(DecFloat(true)),
                Approx(_) => Some(Approx(true)),
                _ => None,
            },
            "ROUND" | "TRUNC" => match of(0)? {
                Exact(t, sc) => Some(Exact(t, if args.len() == 1 { 0 } else { sc })),
                k @ (Approx(_) | DecFloat(_)) => Some(k),
                _ => None,
            },
            "SIGN" | "ASCII_VAL" => Some(Exact(blr::SHORT, 0)),
            "POSITION" | "UNICODE_VAL" => Some(Exact(blr::LONG, 0)),
            "HASH" => Some(Exact(blr::INT64, 0)),
            "RDB$ROLE_IN_USE" | "RDB$SYSTEM_PRIVILEGE" => Some(Boolean),
            "MAXVALUE" | "MINVALUE" => {
                let refs: Vec<&Val> = args.iter().collect();
                dsc_to_branch(self.unify_branches_typed(&refs, Self::union_branch_dsc)?)
            }
            "BIN_AND" | "BIN_OR" | "BIN_XOR" | "BIN_NOT" => {
                let mut widest = blr::LONG;
                for i in 0..args.len() {
                    match of(i)? {
                        Exact(blr::SHORT | blr::LONG, 0) => {}
                        Exact(blr::INT64, 0) if widest == blr::LONG => widest = blr::INT64,
                        Exact(blr::INT64, 0) => {}
                        Exact(26, 0) => widest = 26,
                        _ => return None,
                    }
                }
                Some(Exact(widest, 0))
            }
            "BIN_SHL" | "BIN_SHR" | "BIN_SHL_ROT" | "BIN_SHR_ROT" => match (of(0)?, of(1)?) {
                (Exact(26, 0), Exact(_, 0)) => Some(Exact(26, 0)),
                (Exact(_, 0), Exact(_, 0)) => Some(Exact(blr::INT64, 0)),
                _ => None,
            },
            "DATEADD" => match of(2)? {
                k @ (Date | BranchDsc::Time | Timestamp | BranchDsc::TimeTz | TimestampTz) => Some(k),
                _ => None,
            },
            "DATEDIFF" => match args.first()? {
                Val::Int(8) => Some(Exact(blr::INT64, -1)),
                Val::Int(_) => Some(Exact(blr::INT64, 0)),
                _ => None,
            },
            "FIRST_DAY" | "LAST_DAY" => match of(1)? {
                k @ (Date | Timestamp | TimestampTz) => Some(k),
                _ => None,
            },
            "ASCII_CHAR" => Some(Text { varying: false, chars: 1, cs: 0 }),
            "GEN_UUID" | "CHAR_TO_UUID" => Some(Text { varying: false, chars: 16, cs: 1 }),
            "UUID_TO_CHAR" => Some(Text { varying: false, chars: 36, cs: 2 }),
            "LEFT" | "RIGHT" | "REVERSE" => {
                let (chars, cs) = text(args.first()?)?;
                varying(chars.into(), cs)
            }
            "LPAD" | "RPAD" => {
                let (_, cs) = text(args.first()?)?;
                varying(constant(args.get(1)?)?.into(), cs)
            }
            "REPLACE" => {
                let (chars, cs) = text(args.first()?)?;
                let wide = |v: &Val| match text(v)? {
                    (n, c) if c == cs || matches!(v, Val::Str(t) if t.is_ascii()) => Some(i64::from(n)),
                    _ => None,
                };
                let (chars, find, new) = (i64::from(chars), wide(args.get(1)?)?, wide(args.get(2)?)?);
                let most = if find == 0 { chars } else { chars.max(chars + chars / find * (new - find)) };
                varying(u32::try_from(most).ok()?, cs)
            }
            _ => None,
        }
    }

    /// The map entry an aggregate's or a window's column stands for.
    fn entry_of<'b>(&self, one: &'b ForSel, v: &Val) -> Option<&'b MapEntry> {
        let Val::Fid(c, slot) = v else { return None };
        let map = match one.windows.iter().find(|w| w.ctx == *c) {
            Some(w) => &w.map,
            None if one.aggregate && one.agg_ctx == *c => &one.map,
            None => return None,
        };
        map.get(*slot as usize)
    }

    /// A LIST is a text blob in its value's character set.
    fn list_of(&self, one: &ForSel, v: &Val) -> Option<(i16, u16)> {
        let MapEntry::List(_, of, ..) = self.entry_of(one, v)? else { return None };
        match self.union_branch_dsc(&self.typed_value(of, one, 0)?)? {
            BranchDsc::Text { cs, .. } => Some((1, cs)),
            _ => Some((1, 2)),
        }
    }

    /// The source column a value is, the relation's own name, and the alias.
    fn source_of(&self, one: &ForSel, v: &Val) -> Option<(String, String, Option<String>)> {
        if let Some(MapEntry::Key(k)) = self.entry_of(one, v) {
            return self.source_of(one, k);
        }
        let (Val::Field(ctx, column), false) = (v, matches!(v, Val::Field(_, n) if of_record(n))) else { return None };
        let at = ctx.checked_sub(self.base)? as usize;
        let st = self.streams.get(at)?;
        if st.series.is_some() {
            return None;
        }
        if st.name.is_empty() && st.derived.is_none() {
            let (from, around) = self.streams[..at].iter().enumerate().rev().find(|(_, s)| s.derived.is_some())?;
            let (_, inner, ..) = around.derived.as_ref()?.joins.get(at - from - 1)?;
            return Some((inner.name.clone(), column.clone(), around.alias.clone()));
        }
        Some((st.name.clone(), column.clone(), st.alias.clone()))
    }

    /// The name the engine gives an expression (`setParameterName`).
    fn item_name(&self, one: &ForSel, v: &Val, written: Option<&str>) -> Option<String> {
        if let Some(e) = self.entry_of(one, v) {
            return match e {
                MapEntry::Key(k) => self.item_name(one, k, written),
                MapEntry::Agg(verb, _) => aggregate_name(*verb).map(str::to_string),
                MapEntry::Fn(name, _) => Some(name.clone()),
                MapEntry::List(..) => Some("LIST".into()),
                _ => None,
            };
        }
        let name = match v {
            Val::Field(_, n) => n,
            Val::DerivedWrap(_, e) | Val::DerivedWrapN(_, e) => return self.item_name(one, e, None),
            Val::Add(..) => "ADD",
            Val::Sub(..) => "SUBTRACT",
            Val::Mul(..) => "MULTIPLY",
            Val::Div(..) => "DIVIDE",
            Val::Neg(_) => "",
            Val::Concat(..) => "CONCATENATION",
            Val::Cast(_, inner) if matches!(**inner, Val::ValueIf(..) | Val::Decode(..)) => match written? {
                "CAST" => "CAST",
                "DECODE" => "DECODE",
                _ => "CASE",
            },
            Val::Cast(..) | Val::ToNamed(..) => "CAST",
            Val::ValueIf(..) | Val::Decode(..) if written == Some("DECODE") => "DECODE",
            Val::ValueIf(..) | Val::Decode(..) => "CASE",
            Val::Coalesce(_) => "COALESCE",
            Val::Upper(_) => "UPPER",
            Val::Lower(_) => "LOWER",
            Val::Extract(..) => "EXTRACT",
            Val::StrLen(1, _) => "CHAR_LENGTH",
            Val::StrLen(2, _) => "OCTET_LENGTH",
            Val::StrLen(0, _) => "BIT_LENGTH",
            Val::Substring(..) => "SUBSTRING",
            Val::Trim(..) => "TRIM",
            Val::BoolVal(_) => "BOOL",
            Val::GenId(..) => "GEN_ID",
            Val::GenId2(_) => "NEXT_VALUE",
            Val::CurrentDate => "CURRENT_DATE",
            Val::CurrentTime => "CURRENT_TIME",
            Val::CurrentTimestamp => "CURRENT_TIMESTAMP",
            Val::ClockPrec(verb, _) => match *verb {
                blr::CURRENT_TIME2 => "CURRENT_TIME",
                blr::CURRENT_TIMESTAMP2 => "CURRENT_TIMESTAMP",
                blr::LOCAL_TIME => "LOCALTIME",
                _ => "LOCALTIMESTAMP",
            },
            Val::UserName => "USER",
            Val::CurrentRole => "ROLE",
            Val::AtTz(..) => "AT",
            Val::CurrentConnection => "CURRENT_CONNECTION",
            Val::CurrentTransaction => "CURRENT_TRANSACTION",
            Val::Fn(n, _) | Val::PkgFn(_, n, _) | Val::SysFn(n, _) => n,
            Val::ScalarSub(s) if s.union_.is_none() => match (&s.expr, &s.agg) {
                (Some(e), _) => return self.item_name(one, e, None),
                (None, Some((verb, ..))) => aggregate_name(*verb)?,
                (None, None) => return self.item_name(one, s.col.as_ref()?, None),
            },
            Val::Null | Val::Int(_) | Val::Int64(_) | Val::Dec(..) | Val::DoubleLit(_) | Val::Int128Lit(..) | Val::Str(_) | Val::Bool(_)
            | Val::TemporalLit(_) => "CONSTANT",
            _ => return None,
        };
        Some(name.to_string())
    }

    fn nulls_of(&self, one: &ForSel, v: &Val, out: &mut Nulls) -> Option<()> {
        match self.entry_of(one, v) {
            Some(MapEntry::Key(k)) => return self.nulls_of(one, k, out),
            Some(MapEntry::Agg(blr::AGG_COUNT | blr::AGG_COUNT2 | blr::AGG_COUNT_DISTINCT, _)) => return Some(()),
            Some(MapEntry::Fn(name, _)) if !matches!(name.as_str(), "LAG" | "LEAD" | "FIRST_VALUE" | "LAST_VALUE" | "NTH_VALUE") => return Some(()),
            Some(_) => {
                out.always = true;
                return Some(());
            }
            None => {}
        }
        match v {
            Val::Null | Val::ScalarSub(_) | Val::Fid(..) | Val::BoolVal(_) | Val::Fn(..) | Val::PkgFn(..) => out.always = true,
            Val::Field(..) => match self.source_of(one, v) {
                Some((relation, column, _)) => out.reads.push((relation, column)),
                None => out.always = true,
            },
            Val::DerivedWrap(_, e) | Val::DerivedWrapN(_, e) => self.nulls_of(one, e, out)?,
            Val::ValueIf(_, a, b) => {
                self.nulls_of(one, a, out)?;
                self.nulls_of(one, b, out)?;
            }
            Val::Decode(_, _, results) => {
                out.always = true;
                for r in results {
                    self.nulls_of(one, r, out)?;
                }
            }
            v if is_leaf_val(v) => {}
            v => {
                let mut ok = true;
                map_children(v, &mut |c| {
                    ok &= self.nulls_of(one, c, out).is_some();
                    Some(c.clone())
                });
                return ok.then_some(());
            }
        }
        Some(())
    }
}

fn aggregate_name(verb: u8) -> Option<&'static str> {
    Some(match verb {
        blr::AGG_COUNT | blr::AGG_COUNT2 | blr::AGG_COUNT_DISTINCT => "COUNT",
        blr::AGG_MAX => "MAX",
        blr::AGG_MIN => "MIN",
        blr::AGG_TOTAL | blr::AGG_TOTAL_DISTINCT => "SUM",
        blr::AGG_AVERAGE | blr::AGG_AVERAGE_DISTINCT => "AVG",
        _ => return None,
    })
}

fn spec_of_branch(k: BranchDsc) -> Option<TypeSpec> {
    let zoned = |blr_type, length| TypeSpec { blr_type, length, scale: 0, charset: None };
    match k {
        BranchDsc::TimeTz => Some(zoned(28, 8)),
        BranchDsc::TimestampTz => Some(zoned(29, 12)),
        k => spec_of(branch_dsc_to_dsc(k)?),
    }
}
