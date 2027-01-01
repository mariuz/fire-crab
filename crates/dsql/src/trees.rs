//! Derived tables and CTEs of any shape: a whole select, a UNION or a
//! recursion standing as a stream.
//!
//! The engine numbers what is inside a derived table where the derived table
//! itself stands, and the names of all around it go before a relation's own in
//! its alias text: `"K" "M" "PUBLIC"."T"`. A recursion takes two contexts, the
//! secondary one first; then come its members, those that do not read the CTE
//! before those that do (`pass1RecursiveCte`).

use super::*;
use std::cell::RefCell;
use std::rc::Rc;

/// A derived table's body, read as a select of its own.
#[derive(Clone)]
pub(crate) struct Tree {
    /// the contexts it takes, its own included
    pub(crate) span: u8,
    /// the contexts an expression over its columns depends on
    /// (`ctx_main_derived_contexts`); a recursion's is its own
    pub(crate) contexts: Vec<u8>,
    body: Rc<Body>,
    /// a CTE's: what is inside goes under that name, whatever the reference
    /// is called
    pub(crate) cte: Option<String>,
}

enum Body {
    Select(ForSel),
    Recursion { secondary: u8, ctx: u8, anchors: Part, members: Part },
}

/// The members of one side of a recursion, each with its values; two or more
/// are a UNION ALL of their own.
struct Part {
    union: Option<u8>,
    each: Vec<(Member, Vec<Val>)>,
}

enum Member {
    Select(ForSel),
    /// it reads nothing but the CTE: a blr_rse of no streams
    Itself { first: Option<Val>, skip: Option<Val>, filter: Option<Bool> },
}

impl PartialEq for Tree {
    fn eq(&self, other: &Tree) -> bool {
        Rc::ptr_eq(&self.body, &other.body)
    }
}

impl std::fmt::Debug for Tree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Tree({} contexts)", self.span)
    }
}

thread_local! {
    /// the names of the derived tables around what is emitted now, joined as
    /// the alias text has them
    static AROUND: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// An alias text's name under those around it.
pub(crate) fn under_names(own: Option<&str>) -> Option<String> {
    AROUND.with(|a| match (&*a.borrow(), own) {
        (Some(around), Some(own)) => Some(format!("{around}\" \"{own}")),
        (Some(around), None) => Some(around.clone()),
        (None, own) => own.map(str::to_string),
    })
}

pub(crate) fn inside_derived() -> bool {
    AROUND.with(|a| a.borrow().is_some())
}

/// The derived table `name` as a stream, of `cursor`'s select if of any.
pub(crate) fn emit_tree(out: &mut Vec<u8>, tree: &Tree, name: Option<&str>, cursor: Option<&str>) {
    let cte = tree.cte.as_ref().map(|c| cursor.map_or(c.clone(), |cursor| format!("{cursor}\" \"{c}")));
    let inner = under_names(cte.as_deref().or(name));
    let before = AROUND.with(|a| a.replace(inner));
    match &*tree.body {
        Body::Select(f) => emit_for_rse(out, f),
        Body::Recursion { secondary, ctx, anchors, members } => {
            out.extend_from_slice(&[blr::RSE, 1, 0xB9, *ctx, *secondary, 2]); // blr_recurse
            emit_part(out, anchors);
            emit_part(out, members);
            out.push(blr::END);
        }
    }
    AROUND.with(|a| a.replace(before));
}

fn emit_part(out: &mut Vec<u8>, part: &Part) {
    if let Some(ctx) = part.union {
        out.extend_from_slice(&[blr::RSE, 1, blr::UNION, ctx, part.each.len() as u8]);
    }
    for (member, values) in &part.each {
        match member {
            Member::Select(f) => emit_for_rse(out, f),
            Member::Itself { first, skip, filter } => {
                out.extend_from_slice(&[blr::RSE, 0]);
                for (verb, v) in [(blr::FIRST, first), (blr::SKIP, skip)] {
                    if let Some(v) = v {
                        out.push(verb);
                        emit_val(out, v);
                    }
                }
                if let Some(b) = filter {
                    out.push(blr::BOOLEAN);
                    emit_bool(out, b);
                }
                out.push(blr::END);
            }
        }
        emit_values(out, values);
    }
    if let Some(ctx) = part.union {
        out.push(blr::END);
        let slots: Vec<Val> = (0..part.each[0].1.len()).map(|i| Val::Fid(ctx, i as u16)).collect();
        emit_values(out, &slots);
    }
}

fn emit_values(out: &mut Vec<u8>, values: &[Val]) {
    out.push(blr::MAP);
    out.extend_from_slice(&(values.len() as u16).to_le_bytes());
    for (i, v) in values.iter().enumerate() {
        out.extend_from_slice(&(i as u16).to_le_bytes());
        emit_val(out, v);
    }
}

/// A member of a recursive CTE that reads the CTE, rewritten as the engine does
/// (`pass1RseIsRecursive`): the CTE is taken out of the FROM, the condition it
/// was joined on goes to the WHERE.
#[derive(Debug)]
pub(crate) struct RecMember {
    pub(crate) cte: String,
    /// where its SELECT is and where it ends, in the statement
    pub(crate) at: usize,
    end: usize,
    toks: Vec<Tok>,
    /// the name its columns are read by
    alias: String,
    /// the other sources of its FROM
    sources: usize,
    /// not a form that is known here
    refused: bool,
}

/// The index past the parenthesis that opens at `i`.
fn past(t: &[Tok], i: usize) -> Option<usize> {
    let mut depth = 0;
    for (j, tok) in t.iter().enumerate().skip(i) {
        match tok {
            Tok::LParen => depth += 1,
            Tok::RParen => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
    }
    None
}

fn word(t: Option<&Tok>, w: &str) -> bool {
    matches!(t, Some(Tok::Ident(x)) if x == w)
}

/// The places in `range`, outside parentheses, of a token that is `wanted`.
fn places(t: &[Tok], range: std::ops::Range<usize>, wanted: impl Fn(&Tok) -> bool) -> Vec<usize> {
    let mut depth = 0;
    let mut out = Vec::new();
    for j in range {
        match &t[j] {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            tok if depth == 0 && wanted(tok) => out.push(j),
            _ => {}
        }
    }
    out
}

fn is_word(tok: &Tok, words: &[&str]) -> bool {
    matches!(tok, Tok::Ident(w) if words.contains(&w.as_str()))
}

/// Every such member of the statement.
pub(crate) fn recursive_members(t: &[Tok]) -> Vec<RecMember> {
    let mut out = Vec::new();
    for k in 1..t.len() {
        if !(word(t.get(k), "RECURSIVE") && word(t.get(k - 1), "WITH")) {
            continue;
        }
        let mut i = k + 1;
        while let Some(Tok::Ident(name)) = t.get(i) {
            i += 1;
            if matches!(t.get(i), Some(Tok::LParen)) {
                let Some(next) = past(t, i) else { break };
                i = next;
            }
            if !word(t.get(i), "AS") || !matches!(t.get(i + 1), Some(Tok::LParen)) {
                break;
            }
            let Some(next) = past(t, i + 1) else { break };
            let body = i + 2..next - 1;
            let mut starts = vec![body.start];
            let unions = places(t, body.clone(), |x| is_word(x, &["UNION"]));
            starts.extend(unions.iter().map(|u| u + 1 + word(t.get(u + 1), "ALL") as usize));
            for (m, &at) in starts.iter().enumerate() {
                let end = unions.get(m).copied().unwrap_or(body.end);
                out.extend(member(t, name, at, end));
            }
            i = next;
            if !matches!(t.get(i), Some(Tok::Comma)) {
                break;
            }
            i += 1;
        }
    }
    out
}

/// `<cte> [[AS] alias]` and nothing more.
fn names_it(src: &[Tok], cte: &str) -> Option<String> {
    match src {
        [Tok::Ident(n)] if n == cte => Some(n.clone()),
        [Tok::Ident(n), Tok::Ident(a)] if n == cte && a != "AS" => Some(a.clone()),
        [Tok::Ident(n), Tok::Ident(w), Tok::Ident(a)] if n == cte && w == "AS" => Some(a.clone()),
        _ => None,
    }
}

fn member(t: &[Tok], cte: &str, at: usize, end: usize) -> Option<RecMember> {
    const AFTER: [&str; 10] = ["WHERE", "GROUP", "HAVING", "PLAN", "ORDER", "ROWS", "OFFSET", "FETCH", "WINDOW", "FOR"];
    let from = *places(t, at..end, |x| is_word(x, &["FROM"])).first()?;
    let after = places(t, from..end, |x| is_word(x, &AFTER)).first().copied().unwrap_or(end);
    let commas = places(t, from + 1..after, |x| matches!(x, Tok::Comma));
    let mut items: Vec<Vec<Tok>> = Vec::new();
    let (mut alias, mut joined, mut refused, mut sources) = (None::<String>, None::<Vec<Tok>>, false, 0);
    let mut start = from + 1;
    for stop in commas.iter().copied().chain([after]) {
        let src = &t[start..stop];
        start = stop + 1;
        if let Some(a) = names_it(src, cte) {
            refused |= alias.replace(a).is_some();
            continue;
        }
        // (source, the join before it, its condition)
        let joins = places(src, 0..src.len(), |x| is_word(x, &["JOIN"]));
        sources += 1 + joins.len();
        let mut parts: Vec<(Vec<Tok>, Vec<Tok>, Vec<Tok>)> = Vec::new();
        let mut head = Vec::new();
        let mut s = 0;
        for j in joins.iter().copied().chain([src.len()]) {
            // the words before JOIN belong to it
            let mut e = j;
            while j < src.len() && e > s && is_word(&src[e - 1], &["INNER", "LEFT", "RIGHT", "FULL", "OUTER", "CROSS", "NATURAL"]) {
                e -= 1;
            }
            let own = &src[s..e];
            let on = places(own, 0..own.len(), |x| is_word(x, &["ON", "USING"])).first().copied();
            let (source, cond) = own.split_at(on.unwrap_or(own.len()));
            parts.push((std::mem::take(&mut head), source.to_vec(), cond.to_vec()));
            if j < src.len() {
                head = src[e..=j].to_vec();
                s = j + 1;
            }
        }
        if let Some(k) = parts.iter().position(|p| names_it(&p.1, cte).is_some()) {
            sources -= 1;
            refused |= alias.replace(names_it(&parts[k].1, cte)?).is_some();
            refused |= parts.iter().skip(k + 1).any(|p| names_it(&p.1, cte).is_some());
            // (not in an outer join, nor in one around)
            let inner = |p: &(Vec<Tok>, Vec<Tok>, Vec<Tok>)| p.0.iter().all(|x| is_word(x, &["INNER", "JOIN"]));
            refused |= !parts.iter().skip(k.max(1)).all(inner);
            let step = k.max(1);
            let cond = std::mem::take(&mut parts.get_mut(step)?.2);
            match cond.split_first() {
                Some((w, rest)) if is_word(w, &["ON"]) => joined = Some(rest.to_vec()),
                _ => refused = true,
            }
            if k == 0 {
                parts[1].0.clear();
            }
            parts.remove(k);
        }
        items.push(parts.into_iter().flat_map(|(a, b, c)| a.into_iter().chain(b).chain(c)).collect());
    }
    let alias = alias?;
    let mut toks = t[at..from].to_vec();
    for (i, item) in items.into_iter().enumerate() {
        toks.push(if i == 0 { Tok::Ident("FROM".into()) } else { Tok::Comma });
        toks.extend(item);
    }
    let filter = word(t.get(after), "WHERE") && after < end;
    let rest = match places(t, after + filter as usize..end, |x| is_word(x, &AFTER)).first() {
        Some(r) => *r,
        None => end,
    };
    let mut conds: Vec<Vec<Tok>> = Vec::new();
    if filter {
        conds.push(t[after + 1..rest].to_vec());
    }
    conds.extend(joined);
    let both = conds.len() > 1;
    for (i, c) in conds.into_iter().enumerate() {
        toks.push(Tok::Ident(if i == 0 { "WHERE" } else { "AND" }.into()));
        if both {
            toks.push(Tok::LParen);
        }
        toks.extend(c);
        if both {
            toks.push(Tok::RParen);
        }
    }
    // an ORDER BY or a limit after the last member is the whole CTE's, and the
    // engine drops it
    let order = places(t, rest..end, |x| is_word(x, &["ORDER", "ROWS", "OFFSET", "FETCH"])).first().copied().unwrap_or(end);
    toks.extend_from_slice(&t[rest..order]);
    Some(RecMember { cte: cte.to_string(), at, end: order, toks, alias, sources, refused })
}

impl<'a> P<'a> {
    fn no_stream(&self) -> Stream {
        Stream {
            name: String::new(),
            alias: None,
            derived: None,
            sub: self.in_sub,
            cur: None,
            proc_args: None,
            series: None,
            using: Vec::new(),
            inner: false,
        }
    }

    /// A derived table's or a CTE's select of any shape, `self.i` on its
    /// SELECT and left at the parenthesis that closes it. `names` are its
    /// columns', where it lists them; `cte` is the name of a CTE.
    pub(crate) fn tree_body(&mut self, names: Option<Vec<String>>, cte: Option<&str>) -> Option<Stream> {
        // (in a subquery the contexts are laid anew once all is read)
        if self.in_sub || self.sub.is_some() {
            return None;
        }
        let around = std::mem::take(&mut self.streams);
        let base = self.base;
        self.base = base.checked_add(u8::try_from(around.len()).ok()?)?;
        let saved = (self.merge_scope.take(), self.join_scope.take(), self.outer.take(), self.host.take());
        let lists = (std::mem::take(&mut self.around), std::mem::take(&mut self.agg_map), std::mem::take(&mut self.win_found));
        let modes = (std::mem::take(&mut self.agg_mode), self.win_cap.take(), self.agg_fid_ctx, self.insert_src, self.cursor_src.take());
        let itself = self.itself.take();
        // (subqueries are read where there is an outer scope at all)
        self.outer = saved.2.map(|_| 0);
        let open = self.open_ctes.len();
        self.open_ctes.extend(cte.map(str::to_string));
        // (nothing looks past the parenthesis that closes it)
        let whole = self.t;
        self.t = &whole[..self.close_ahead()];
        let r = match cte {
            Some(c) if self.more.iter().any(|m| m.cte == c && m.at >= self.i && m.at < self.close_ahead()) => {
                self.recursion_tree(names, c)
            }
            _ => self.select_tree(names),
        };
        self.t = whole;
        self.open_ctes.truncate(open);
        self.itself = itself;
        self.streams = around;
        self.base = base;
        self.sub = None;
        (self.merge_scope, self.join_scope, self.outer, self.host) = saved;
        (self.around, self.agg_map, self.win_found) = lists;
        (self.agg_mode, self.win_cap, self.agg_fid_ctx, self.insert_src, self.cursor_src) = modes;
        let (mut tree, cols) = r?;
        // (one that is no recursion goes by the reference's name: measured)
        tree.cte = cte.filter(|_| matches!(*tree.body, Body::Recursion { .. })).map(str::to_string);
        if !matches!(self.t.get(self.i), Some(Tok::RParen)) {
            return None;
        }
        if cols.iter().enumerate().any(|(i, c)| cols[..i].iter().any(|d| d.0 == c.0)) {
            return None; // one name twice: the engine's -104
        }
        Some(Stream {
            derived: Some(Box::new(Derived {
                wher: None,
                cols,
                inner_alias: None,
                proc_args: None,
                first: None,
                skip: None,
                sort: Vec::new(),
                project: None,
                agg: None,
                wins: Vec::new(),
                union: None,
                tree: Some(tree),
                joins: Vec::new(),
            })),
            // (a name no reference has; a trigger's own row is what has none)
            name: " derived".into(),
            ..self.no_stream()
        })
    }

    /// The parenthesis that closes what `self.i` is in.
    fn close_ahead(&self) -> usize {
        let mut depth = 0;
        for (j, tok) in self.t.iter().enumerate().skip(self.i) {
            match tok {
                Tok::LParen => depth += 1,
                Tok::RParen if depth == 0 => return j,
                Tok::RParen => depth -= 1,
                _ => {}
            }
        }
        self.t.len()
    }

    fn select_tree(&mut self, names: Option<Vec<String>>) -> Option<(Tree, Vec<(String, DCol)>)> {
        let end = self.close_ahead();
        if !self.kw("SELECT") {
            return None;
        }
        let union = !places(self.t, self.i..end, |x| is_word(x, &["UNION"])).is_empty();
        let stmt = if union {
            self.item_names.clear();
            self.union_of_selects(false, true)?
        } else {
            self.union_branch = true;
            self.select_stmt(false)?
        };
        let TrigStmt::ForSel(sel) = stmt else { return None };
        let (names, streams) = (self.names_of(names, sel.col_vals.len())?, self.streams.len());
        let contexts = self.contexts_of(&sel);
        if sel.lock {
            return None;
        }
        let whole = |f: &ForSel| std::iter::once(&f.stream).chain(f.joins.iter().map(|j| &j.1)).any(stream_has_subq);
        if whole(&sel) {
            return None;
        }
        let mut cols = Vec::with_capacity(names.len());
        if sel.union_.is_none() {
            self.note_types(&sel);
        }
        for (name, v) in names.into_iter().zip(&sel.col_vals) {
            let v = match v {
                Val::Field(..) | Val::Fid(..) | Val::DerivedWrap(..) | Val::DerivedWrapN(..) => v.clone(),
                // (the engine makes a UNION of one where there is a subquery)
                v if val_has_subq(v) => return None,
                v if contexts.is_empty() => v.clone(),
                v => Val::DerivedWrapN(contexts.clone(), Box::new(v.clone())),
            };
            cols.push((name, DCol::Fid(v)));
        }
        // (an aggregate's context is a number, not a stream)
        let top = contexts.iter().copied().max().map_or(0, |c| (c + 1).saturating_sub(self.base));
        let tree = Tree { span: u8::try_from(streams).ok()?.max(top), contexts, body: Rc::new(Body::Select(*sel)), cte: None };
        Some((tree, cols))
    }

    /// The names of the columns: those listed, else the items' own.
    fn names_of(&mut self, listed: Option<Vec<String>>, n: usize) -> Option<Vec<String>> {
        let own = std::mem::take(&mut self.item_names);
        let names = match listed {
            Some(l) => l,
            None => own.into_iter().collect::<Option<Vec<_>>>()?,
        };
        (names.len() == n).then_some(names)
    }

    /// `PASS1_expand_contexts` over what a select reads.
    fn contexts_of(&self, f: &ForSel) -> Vec<u8> {
        if let Some(u) = &f.union_ {
            return vec![u.ctx];
        }
        if !f.windows.is_empty() {
            return f.windows.iter().map(|w| w.ctx).collect();
        }
        if f.aggregate {
            return vec![f.agg_ctx];
        }
        let mut out = Vec::new();
        for (st, ctx) in std::iter::once((&f.stream, f.ctx)).chain(f.joins.iter().map(|j| (&j.1, j.2))) {
            match st.derived.as_deref() {
                None => out.push(ctx),
                Some(Derived { tree: Some(t), .. }) => out.extend(&t.contexts),
                Some(d) if d.agg.is_some() => out.push(ctx + 1),
                Some(d) if !d.wins.is_empty() => out.extend(d.wins.iter().map(|w| w.ctx)),
                Some(d) if d.union.is_some() => out.push(ctx),
                Some(d) => out.extend(ctx..=ctx + d.joins.len() as u8),
            }
        }
        out.sort_unstable();
        out
    }

    /// The types of an aggregate's and of windows' slots, for who reads them.
    fn note_types(&mut self, f: &ForSel) {
        let maps = f.windows.iter().map(|w| (w.ctx, w.map.len())).chain(f.aggregate.then_some((f.agg_ctx, f.map.len())));
        let slots: Vec<(u8, u16)> = maps.flat_map(|(c, n)| (0..n as u16).map(move |i| (c, i))).collect();
        for (c, i) in slots {
            let found = self.typed_value(&Val::Fid(c, i), f, 0).and_then(|v| self.union_branch_dsc(&v));
            if let Some(d) = found {
                self.fid_types.insert((c, i), d);
            }
        }
    }

    /// One member of a recursion, `self.i` past its SELECT.
    fn plain_member(&mut self) -> Option<ForSel> {
        self.union_branch = true;
        let TrigStmt::ForSel(f) = self.select_stmt(false)? else { return None };
        Some(*f)
    }

    fn recursion_tree(&mut self, names: Option<Vec<String>>, cte: &str) -> Option<(Tree, Vec<(String, DCol)>)> {
        let base = self.base;
        let end = self.close_ahead();
        let (secondary, ctx) = (base, base.checked_add(1)?);
        let mut streams = vec![self.no_stream(), self.no_stream()];
        let unions = places(self.t, self.i..end, |x| is_word(x, &["UNION"]));
        if unions.iter().any(|u| !word(self.t.get(u + 1), "ALL")) {
            return None;
        }
        let more = self.more;
        let members: Vec<&RecMember> = more.iter().filter(|m| m.cte == cte && m.at >= self.i && m.at < end).collect();
        let anchors = (unions.len() + 1).checked_sub(members.len()).filter(|n| *n > 0)?;
        // (each after the last that does not read the CTE)
        if members.iter().any(|m| m.refused) || members.first()?.at < *unions.get(anchors - 1)? {
            return None;
        }
        let part = |p: &P<'a>, n: usize, streams: &mut Vec<Stream>| -> Option<u8> {
            (n > 1).then(|| {
                streams.push(p.no_stream());
                base + streams.len() as u8 - 1
            })
        };
        let union = part(self, anchors, &mut streams);
        let mut each: Vec<(Member, Vec<Val>)> = Vec::new();
        let mut typed: Vec<Vec<Val>> = Vec::new();
        let mut wraps: Vec<Vec<u8>> = Vec::new();
        let mut names_found = None;
        for k in 0..anchors {
            if !self.kw("SELECT") {
                return None;
            }
            self.base = base.checked_add(u8::try_from(streams.len()).ok()?)?;
            let f = self.plain_member()?;
            if k == 0 {
                names_found = Some(self.names_of(names.clone(), f.col_vals.len())?);
            }
            typed.push(f.col_vals.iter().map(|v| self.typed_value(v, &f, 0)).collect::<Option<_>>()?);
            wraps.push(self.derived_contexts());
            self.end_streams(&f, &mut streams);
            let values = f.col_vals.clone();
            each.push((Member::Select(f), values));
            if !self.kw("UNION") || !self.kw("ALL") {
                return None;
            }
        }
        let names = names_found?;
        let n = names.len();
        if typed.iter().any(|t| t.len() != n) {
            return None;
        }
        let mut common = typed.clone();
        self.base = base;
        // (a column's type is its stream's)
        std::mem::swap(&mut self.streams, &mut streams);
        self.unify_union(&mut common)?;
        let mut own = Vec::new();
        for (i, name) in names.iter().enumerate() {
            let slot = Val::Fid(ctx, i as u16);
            if let Some(d) = self.union_branch_dsc(&common[0][i]) {
                self.fid_types.insert((ctx, i as u16), d);
            }
            own.push((name.clone(), slot));
        }
        std::mem::swap(&mut self.streams, &mut streams);
        let anchors = Part { union, each };
        let union = part(self, members.len(), &mut streams);
        let mut each: Vec<(Member, Vec<Val>)> = Vec::new();
        for m in &members {
            self.base = base.checked_add(u8::try_from(streams.len()).ok()?)?;
            self.itself = Some((m.alias.clone(), own.clone(), m.sources));
            let t = std::mem::replace(&mut self.t, &m.toks);
            self.i = 0;
            let r = self.reading_member(m, &mut streams);
            let whole = self.i == self.t.len();
            self.t = t;
            self.itself = None;
            self.i = m.end;
            let (member, values, types, wrap) = r.filter(|_| whole)?;
            if values.len() != n {
                return None;
            }
            typed.push(types);
            wraps.push(wrap);
            each.push((member, values));
        }
        self.i = members.last()?.end;
        self.base = base;
        self.rec_trailer()?;
        self.streams = streams;
        let mut members = Part { union, each };
        let mut anchors = anchors;
        // every value in the type of all the members'
        let mut common = typed.clone();
        self.unify_union(&mut common)?;
        let all = anchors.each.iter_mut().chain(members.each.iter_mut());
        for (((_, values), (is, was)), wrap) in all.zip(common.iter().zip(&typed)).zip(&wraps) {
            cast_to_common(values, is, was, wrap)?;
        }
        let cols = own.into_iter().map(|(name, v)| (name, DCol::Fid(v))).collect();
        let span = u8::try_from(self.streams.len()).ok()?;
        let body = Rc::new(Body::Recursion { secondary, ctx, anchors, members });
        Some((Tree { span, contexts: vec![ctx], body, cte: None }, cols))
    }

    /// The streams of a member just read are numbered: so is its aggregate,
    /// which is a number and not a stream.
    fn end_streams(&mut self, f: &ForSel, all: &mut Vec<Stream>) {
        let start = self.base as usize - all.len();
        all.append(&mut self.streams);
        let top = self.contexts_of(f).into_iter().max().map_or(0, |c| c as usize + 1);
        while start + all.len() < top {
            all.push(self.no_stream());
        }
    }

    /// The contexts of this select's derived tables.
    fn derived_contexts(&self) -> Vec<u8> {
        self.streams
            .iter()
            .enumerate()
            .filter(|(_, s)| s.derived.as_ref().is_some_and(|d| d.tree.is_none()))
            .map(|(i, _)| i as u8 + self.base)
            .collect()
    }

    #[allow(clippy::type_complexity)]
    fn reading_member(&mut self, m: &RecMember, streams: &mut Vec<Stream>) -> Option<(Member, Vec<Val>, Vec<Val>, Vec<u8>)> {
        if !self.kw("SELECT") {
            return None;
        }
        if m.sources > 0 {
            let f = self.plain_member()?;
            if f.aggregate || !f.windows.is_empty() || f.distinct {
                return None;
            }
            let typed = f.col_vals.iter().map(|v| self.typed_value(v, &f, 0)).collect::<Option<_>>()?;
            let wrap = self.derived_contexts();
            self.end_streams(&f, streams);
            let values = f.col_vals.clone();
            return Some((Member::Select(f), values, typed, wrap));
        }
        self.streams.clear();
        let first = if self.kw("FIRST") { Some(self.limit_operand()?) } else { None };
        let skip = if self.kw("SKIP") { Some(self.limit_operand()?) } else { None };
        let _ = self.kw("ALL");
        let mut values = Vec::new();
        loop {
            let v = self.any_val()?;
            if contains_winref(&v) || val_has_subq(&v) {
                return None;
            }
            values.push(v);
            if self.kw("AS") || matches!(self.t.get(self.i), Some(Tok::Ident(a)) if a != "WHERE" && !is_keyword(a)) {
                self.i += 1;
            }
            if !matches!(self.t.get(self.i), Some(Tok::Comma)) {
                break;
            }
            self.i += 1;
        }
        let filter = if self.kw("WHERE") { Some(self.bool_or()?) } else { None };
        if filter.as_ref().is_some_and(|b| count_subqs_bool_opt(&Some(Box::new(b.clone()))) > 1) {
            return None; // (in the order they are read here)
        }
        streams.append(&mut self.streams);
        Some((Member::Itself { first, skip, filter }, values.clone(), values, Vec::new()))
    }

    /// A column of the CTE that the member read now reads, where no source of
    /// its own has the name.
    pub(crate) fn field_of_itself(&self, qualifier: Option<&str>, name: &str, found: Option<&Val>) -> Option<Option<Val>> {
        let (alias, cols, sources) = self.itself.as_ref()?;
        let own = cols.iter().find(|c| c.0 == name).map(|c| c.1.clone());
        match qualifier {
            Some(q) if q == alias => {
                // (a subquery's own table by that name comes first)
                let nearer = self.sub.is_some_and(|s| {
                    let st = &self.streams[s];
                    st.alias.as_deref().map_or(st.derived.is_none() && st.goes_by(q), |a| a == q)
                });
                (!nearer).then_some(own)
            }
            Some(_) => None,
            None => match found {
                None => own.map(Some),
                // in both: the engine's 42702
                Some(Val::Field(c, _)) if own.is_some() && ((c - self.base) as usize) < *sources => Some(None),
                _ => None,
            },
        }
    }
}

/// A member's values in the types of the whole: each that is not of its
/// column's is cast. `was` are the values' types as found, `is` those wanted.
pub(crate) fn cast_to_common(values: &mut [Val], is: &[Val], was: &[Val], derived: &[u8]) -> Option<()> {
    for ((v, is), was) in values.iter_mut().zip(is).zip(was) {
        if is == was {
            continue;
        }
        let Val::Cast(d, _) = is else { return None };
        let cast = Val::Cast(*d, Box::new(v.clone()));
        // (a derived table's column is cast as an expression of that table)
        *v = match v {
            Val::Field(c, _) if derived.contains(c) => Val::DerivedWrap(*c, Box::new(cast)),
            _ => cast,
        };
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn procedure(select: &str) -> Option<Vec<u8>> {
        compile_procedure(&format!("create procedure p returns (a int, b int) as begin for {select} into a, b do suspend; end"))
    }

    #[test]
    fn a_recursion_takes_two_contexts_and_then_its_members_streams() {
        let (rse, _) = compile_view_statement(
            "with recursive n as (select 1 i from t1 union all select i + 1 from n where i < 9) select z.q from (select i * 3 q from n) z",
            1,
        )
        .unwrap();
        // measured: blr_rse 1 (z) blr_rse 1 (n) blr_rse 1 blr_recurse 2, 1
        assert_eq!(rse[..10], [blr::VERSION5, blr::RSE, 1, blr::RSE, 1, blr::RSE, 1, 0xB9, 2, 1]);
        // the member reads nothing but the recursion: blr_rse 0
        assert!(rse.windows(3).any(|w| w == [blr::RSE, 0, blr::BOOLEAN]));
    }

    #[test]
    fn derived_tables_of_any_shape_are_read() {
        let int = Some(TypeSpec { blr_type: blr::LONG, length: 4, scale: 0, charset: None });
        set_catalog_typed(vec![("T1".into(), vec![("ID".into(), int.clone()), ("P".into(), int)])]);
        for select in [
            "select x.a, y.b from (select id a from (select id, p from t1) q) x join (select first 2 id b from t1 order by id desc) y on y.b > x.a order by 1, 2",
            "select x.a, y.b from (select id a from t1) x join (select id b from t1 order by id desc) y on y.b > x.a",
            "select z.q, 1 from (with recursive n as (select 1 i from t1 union all select i + 1 from n where i < 9) select i * 3 q from n) z",
            "with m as (select id, p from t1), k as (select m.id, x.c from m left join (select p, count(*) c from t1 group by p) x on x.p = m.id) select id, coalesce(c, 0) from k",
        ] {
            assert!(procedure(select).is_some(), "{select}");
        }
        set_catalog(Vec::new());
    }

    #[test]
    fn a_cte_nobody_reads_and_a_recursion_read_twice_are_refused() {
        for select in [
            "with m as (select id from t1), k as (select id from t1) select id, 1 from m",
            "with recursive n as (select id from t1 union all select n.id from n, n m where n.id = m.id) select id, 1 from n",
        ] {
            assert!(procedure(select).is_none(), "{select}");
        }
    }
}
