//! Tables a routine's body declares (`DECLARE LOCAL TEMPORARY TABLE`,
//! `blr_dcl_local_table`): in no catalog and no page, their rows private to
//! one execution of the body.
//!
//! The parser gives each a NAME no identifier can be (longer than 63
//! characters) made of its place and of all it is declared as; what the
//! executor asks of a relation by name - its columns, its formats - is then
//! answered from the declaration. The relation ID is one execution's: it
//! names the rows in the request's overlay, and lasts as long as the frame.

use super::*;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub(crate) const DECLARE_TABLE: u8 = 218;
pub(crate) const TABLE: u8 = 220;
pub(crate) const OUTER_MAP: u8 = 221;
/// blr_auto_trans
pub(crate) const AUTO_TRANS: u8 = 187;
/// blr_dcl_local_table's clauses
const FORMAT: u8 = 1;
const DECLARED_KIND: u8 = 2;
const FIELD_NAMES: u8 = 3;
const INDEX: u8 = 4;

const PREFIX: &str = "<declared local temporary table ";
/// The relation ids of the tables in use, past any of a file's: from the
/// engine's first one (an RDB$DB_KEY shows it), and a second half below.
const FIRST_ID: u16 = 0xF000;
const HALF: u16 = 0x800;

pub(crate) struct LocalIndex {
    pub name: String,
    pub unique: bool,
    pub descending: bool,
    pub fields: Vec<usize>,
}

pub(crate) struct LocalTable {
    /// name, type, NOT NULL (the column's own: a domain gives its type alone,
    /// neither its NOT NULL, its CHECK nor its default - measured)
    pub columns: Vec<(String, MsgSlot, bool)>,
    pub indexes: Vec<LocalIndex>,
    pub descs: Vec<fire_crab_ods::Descriptor>,
}

static DECLARED: RwLock<Option<HashMap<String, Arc<LocalTable>>>> = RwLock::new(None);

thread_local! {
    /// the tables of the routines running, the innermost last
    static RUNNING: std::cell::RefCell<Vec<(Arc<str>, u16)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// the tables of the body around the nested one about to be parsed
    static AROUND: std::cell::RefCell<Option<Vec<(u16, Arc<str>)>>> = const { std::cell::RefCell::new(None) };
}

pub(crate) fn is_local(name: &str) -> bool {
    name.len() > 63 && name.starts_with(PREFIX)
}

pub(crate) fn is_local_id(rel: u16) -> bool {
    rel >= FIRST_ID
}

pub(crate) fn declared(name: &str) -> Option<Arc<LocalTable>> {
    if !is_local(name) {
        return None;
    }
    DECLARED.read().ok()?.as_ref()?.get(name).cloned()
}

fn running(name: &str) -> Option<u16> {
    RUNNING.with(|r| r.borrow().iter().rev().find(|t| *t.0 == *name).map(|t| t.1))
}

pub(crate) fn resolve_relation(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Option<u16> {
    match is_local(name) {
        true => running(name),
        false => fire_crab_ods::resolve_relation(file, page_size, name),
    }
}

pub(crate) fn relation_columns(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Vec<fire_crab_ods::catalog::RelationColumn> {
    let Some(t) = declared(name) else { return fire_crab_ods::relation_columns(file, page_size, name) };
    t.columns
        .iter()
        .enumerate()
        .map(|(i, c)| fire_crab_ods::catalog::RelationColumn { name: c.0.clone(), field_id: i as u16, position: i as u16 })
        .collect()
}

/// The running tables from `mark` up.
pub(crate) fn frame_mark() -> usize {
    RUNNING.with(|r| r.borrow().len())
}

/// A table of the frame begins: an id no running one has.
pub(crate) fn begin(name: &Arc<str>) -> Result<u16, String> {
    RUNNING.with(|r| {
        let mut r = r.borrow_mut();
        let id = match r.len() as u16 {
            n if r.len() < HALF as usize => FIRST_ID + HALF + n,
            n if r.len() < 2 * HALF as usize => FIRST_ID + n - HALF,
            _ => return Err("this many declared tables in use unconverted".into()),
        };
        r.push((name.clone(), id));
        Ok(id)
    })
}

/// The frame that began at `mark` is over; the ids of its tables.
pub(crate) fn end(mark: usize) -> Vec<u16> {
    RUNNING.with(|r| {
        let mut r = r.borrow_mut();
        let mark = mark.min(r.len());
        r.drain(mark..).map(|t| t.1).collect()
    })
}

/// A request's tables go with it, however it ends.
pub(crate) struct Ends(pub usize);
impl Drop for Ends {
    fn drop(&mut self) {
        end(self.0);
    }
}

/// The descriptor a column of this type has.
fn descriptor(s: &MsgSlot) -> fire_crab_ods::Descriptor {
    use fire_crab_ods::format::dtype;
    let (dt, length) = match s.dtype {
        blr::DT_TEXT | blr::DT_TEXT2 => (dtype::TEXT, s.length),
        blr::DT_VARYING | blr::DT_VARYING2 => (dtype::VARYING, s.length.saturating_add(2)),
        _ => {
            let d = msgslot_desc(s);
            (d.dtype, d.len as u16)
        }
    };
    let blob = s.dtype == blr::DT_BLOB2;
    let text = matches!(dt, dtype::TEXT | dtype::VARYING);
    fire_crab_ods::Descriptor {
        dtype: dt,
        // (a text blob's set is where a number has its scale)
        scale: if blob { s.ttype as u8 as i8 } else { s.scale },
        length,
        sub_type: if text { s.ttype as i16 } else if blob { s.blob_sub as i16 } else { 0 },
        flags: 0,
        offset: 0,
    }
}

/// What a body's parser knows of the tables its code names.
#[derive(Default)]
pub(crate) struct Locals {
    /// by number
    tables: Vec<(u16, Arc<str>)>,
    /// the contexts that stand on one
    contexts: HashMap<u8, Arc<LocalTable>>,
    /// those of the body around this one
    around: Option<Vec<(u16, Arc<str>)>>,
    /// the body asks for a context variable
    pub asks_context: bool,
    /// how many blocks with handlers are open
    pub handled: u32,
    /// ...and writes a table of the database's
    pub reaches: bool,
}

impl Locals {
    pub fn new() -> Locals {
        Locals { around: AROUND.with(|a| a.borrow_mut().take()), ..Default::default() }
    }

    /// `parse` reads a body nested in this one.
    pub fn nested<T>(&self, parse: impl FnOnce() -> T) -> T {
        AROUND.with(|a| *a.borrow_mut() = Some(self.tables.clone()));
        let out = parse();
        AROUND.with(|a| a.borrow_mut().take());
        out
    }
}

impl P<'_> {
    /// blr_dcl_local_table, the verb taken.
    pub(crate) fn declared_table(&mut self) -> Result<Stmt, String> {
        let number = self.u16()?;
        let (mut types, mut names, mut indexes) = (Vec::new(), Vec::new(), Vec::new());
        loop {
            match self.u8()? {
                FORMAT => {
                    for _ in 0..self.u16()? {
                        let not_null = self.b.get(self.i) == Some(&20);
                        types.push((self.msg_slot()?, not_null));
                        self.rule = None;
                    }
                }
                DECLARED_KIND => {}
                FIELD_NAMES => {
                    for _ in 0..self.u16()? {
                        names.push(self.counted_name()?);
                    }
                }
                INDEX => {
                    let name = self.counted_name()?;
                    let (flags, segments) = (self.u8()?, self.u8()?);
                    let fields = (0..segments).map(|_| self.u16().map(|f| f as usize)).collect::<Result<Vec<_>, _>>()?;
                    indexes.push(LocalIndex { name, unique: flags & 1 != 0, descending: flags & 2 != 0, fields });
                }
                blr::END => break,
                other => return Err(format!("blr_dcl_local_table clause {} unconverted", other)),
            }
        }
        if types.len() != names.len() || indexes.iter().any(|i| i.fields.iter().any(|f| *f >= types.len())) {
            return Err("a declared table whose columns do not match".into());
        }
        let descs = types.iter().map(|t| descriptor(&t.0)).collect();
        let columns: Vec<_> = names.into_iter().zip(types).map(|(n, (t, not_null))| (n, t, not_null)).collect();
        let text = format!("{:?}{:?}", columns, indexes.iter().map(|i| (&i.name, i.unique, i.descending, &i.fields)).collect::<Vec<_>>());
        let hash = |seed: u8| {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (seed, &text).hash(&mut h);
            h.finish()
        };
        let name: Arc<str> = format!("{PREFIX}{}.{number} {:016x}{:016x}>", self.locals.around.is_some() as u8, hash(0), hash(1)).into();
        let mut all = DECLARED.write().map_err(|_| "the declared tables are lost")?;
        all.get_or_insert_with(Default::default).entry(name.to_string()).or_insert_with(|| Arc::new(LocalTable { columns, indexes, descs }));
        drop(all);
        self.locals.tables.push((number, name.clone()));
        // (the source interpreter knows none)
        self.ahead = true;
        Ok(Stmt::Declared(name))
    }

    /// blr_outer_map, the verb taken: the tables of the body around this one
    /// by the numbers they have here.
    pub(crate) fn outer_map(&mut self) -> Result<Stmt, String> {
        loop {
            match self.u8()? {
                3 => {
                    let (outer, inner) = (self.u16()?, self.u16()?);
                    let around = self.locals.around.as_ref().ok_or("an outer table of a body that is not nested")?;
                    let name = around.iter().find(|t| t.0 == outer).map(|t| t.1.clone()).ok_or("an outer table that is not declared")?;
                    self.locals.tables.push((inner, name));
                }
                blr::END => break,
                other => return Err(format!("blr_outer_map clause {} (an outer variable or parameter) unconverted", other)),
            }
        }
        self.ahead = true;
        Ok(Stmt::Begin(Vec::new()))
    }

    /// blr_local_table_id, the verb taken: the table and its context.
    pub(crate) fn local_table_id(&mut self) -> Result<(String, u8), String> {
        let number = self.u16()?;
        let _alias = self.counted_name()?;
        let context = self.u8()?;
        let name = self.locals.tables.iter().find(|t| t.0 == number).map(|t| t.1.to_string()).ok_or("a declared table that is not there")?;
        self.stands_on(context, &name);
        Ok((name, context))
    }

    /// `context` is a record of `relation`, where that is a declared table.
    pub(crate) fn stands_on(&mut self, context: u8, relation: &str) {
        match declared(relation) {
            Some(t) => self.locals.contexts.insert(context, t),
            None => self.locals.contexts.remove(&context),
        };
    }

    /// The column blr_fid names of a declared table.
    pub(crate) fn local_column(&self, context: u8, field: u16) -> Result<Option<String>, String> {
        let Some(t) = self.locals.contexts.get(&context) else { return Ok(None) };
        t.columns.get(field as usize).map(|c| Some(c.0.clone())).ok_or_else(|| "a column a declared table has not got".into())
    }

    /// IN AUTONOMOUS TRANSACTION DO, the verb taken: in a body nothing else
    /// runs, over its own tables alone - which every transaction of the
    /// attachment sees and none commits - a statement like any other. Not
    /// under a handler (an error takes nothing back that such a transaction
    /// did to the table: measured), nor where transactions have triggers.
    pub(crate) fn autonomous(&mut self) -> Result<Stmt, String> {
        const LEFT: &str = "a transaction of its own over the database's tables - unconverted";
        if self.u8()? != 0 || !(self.ahead || self.locals.around.is_some()) || self.locals.handled > 0 || self.transaction_triggers() {
            return Err(LEFT.into());
        }
        let (reached, calls) = (std::mem::take(&mut self.locals.reaches), self.calls.len());
        let inner = self.stmt()?;
        let reaches = std::mem::replace(&mut self.locals.reaches, reached);
        let calls = self.calls.len() > calls || format!("{inner:?}").contains("Function(") || format!("{inner:?}").contains("Call");
        if reaches || calls || views::relations_read(&inner).iter().any(|r| !is_local(r)) {
            self.locals.reaches |= reaches;
            return Err(LEFT.into());
        }
        Ok(Stmt::Begin(vec![inner]))
    }

    fn transaction_triggers(&self) -> bool {
        const START: i64 = 8194;
        let Some((file, page_size)) = self.names else { return true };
        let kinds = catalog_rows(file, page_size, "RDB$TRIGGERS", &[], &["RDB$TRIGGER_TYPE"]);
        kinds.iter().any(|r| matches!(r[0], Value::Int(START..=8196)))
    }

    /// The context functions change and read what the attachment keeps: in a
    /// body that another reader may run again after this one, they are its.
    pub(crate) fn context_allowed(&self, nested: bool) -> Result<(), String> {
        match self.locals.asks_context && !nested && !self.ahead && self.locals.around.is_none() {
            true => Err("RDB$GET_CONTEXT or RDB$SET_CONTEXT - unconverted".into()),
            false => Ok(()),
        }
    }

    /// Does a write of this relation change what others see? One to a table
    /// of the body's own does not; to one of the body's around it, it does.
    pub(crate) fn writes_to(&mut self, relation: &str) {
        let own = is_local(relation) && self.locals.around.is_some() == relation[PREFIX.len()..].starts_with('1');
        self.writes |= !own;
        self.locals.reaches |= !is_local(relation);
    }

    /// The store or the loop about to be read writes a declared table.
    pub(crate) fn store_is_local(&self) -> bool {
        self.b.get(self.i) == Some(&TABLE)
    }
}

impl Exec<'_> {
    /// blr_dcl_local_table: an empty table of this execution's.
    pub(crate) fn begin_table(&mut self, name: &Arc<str>) -> Result<(), String> {
        let rel = begin(name)?;
        self.overlay.insert(rel, Default::default());
        self.forget_table(rel, name);
        Ok(())
    }

    fn forget_table(&mut self, rel: u16, name: &str) {
        self.tables.remove(name);
        self.keys.retain(|k, _| k.0 != rel);
        self.keys_asked.retain(|k, _| k.0 != rel);
        self.written_keys.retain(|k, _| k.0 != rel);
    }

    /// The tables of the frame that began at `mark` go; the names they stood
    /// for are another frame's again.
    pub(crate) fn end_tables(&mut self, mark: usize) {
        let over = end(mark);
        if over.is_empty() {
            return;
        }
        self.tables.retain(|n, _| !is_local(n));
        for rel in over {
            self.overlay.remove(&rel);
            self.forget_table(rel, "");
        }
    }

    /// Where the next record of a declared table goes.
    pub(crate) fn next_local(&self, rel: u16) -> u64 {
        self.overlay.get(&rel).and_then(|o| o.last_key_value()).map_or(0, |(n, _)| n + 1)
    }

    /// A declared table's rows, in the order they were stored.
    pub(crate) fn local_rows(&self, rel: u16, keep: Option<&Keep>) -> Vec<RowHit> {
        let written = self.overlay.get(&rel);
        written
            .into_iter()
            .flatten()
            .filter_map(|(recno, row)| Some((recno, row.as_ref()?)))
            .filter(|(_, row)| keep.is_none_or(|k| k.keeps(row)))
            .map(|(recno, row)| RowHit { row: (**row).clone(), recno: *recno, txn: WRITTEN_TXN })
            .collect()
    }

    /// [Exec::writable] of a declared table.
    pub(crate) fn writable_local(&self, t: &LocalTable) -> Result<std::rc::Rc<Writable>, String> {
        let slots = t
            .columns
            .iter()
            .zip(&t.descs)
            .map(|((_, slot, _), d)| slot_of(d).or_else(|| Some(slot.clone())))
            .collect();
        let (mut unique, mut index_names) = (Vec::new(), Vec::new());
        for (id, ix) in t.indexes.iter().enumerate().filter(|(_, ix)| ix.unique) {
            let id = u8::try_from(id).map_err(|_| "a declared table of this many indexes unconverted")?;
            let mut segs = Vec::new();
            for f in &ix.fields {
                let d = &t.descs[*f];
                let itype = fire_crab_ods::ddl::index_itype(d).ok_or("a unique index over such a column of a declared table unconverted")?;
                segs.push((*f, itype, d.scale, fire_crab_ods::intl::charset_id(d.sub_type)));
            }
            unique.push(PlainIndex { id, segs, descending: ix.descending, unique: true, foreign: false });
            index_names.push((id, format!("\"{}\"", ix.name), None));
        }
        let fixed = |f: usize| t.descs[f].dtype == fire_crab_ods::format::dtype::TEXT;
        Ok(std::rc::Rc::new(Writable {
            slots,
            plain_store: true,
            defaults: Vec::new(),
            identity: Vec::new(),
            not_null: t.columns.iter().enumerate().filter(|(_, c)| c.2).map(|(i, _)| i).collect(),
            unique,
            foreign: Vec::new(),
            referred: Vec::new(),
            triggers: Vec::new(),
            quoted: String::new(),
            columns: t.columns.iter().enumerate().map(|(i, c)| (i, c.0.clone(), fixed(i))).collect(),
            index_names,
        }))
    }
}

/// RDB$SET_CONTEXT (`true`) and RDB$GET_CONTEXT, as the server answers them.
type ContextFunction = fn(bool, &[Value]) -> Result<Value, String>;
static CONTEXT: std::sync::OnceLock<ContextFunction> = std::sync::OnceLock::new();

/// Set what answers the context functions.
pub fn set_context_functions(f: ContextFunction) {
    CONTEXT.get_or_init(|| f);
}

pub(crate) fn context_function(set: bool, args: &[Value]) -> Result<Value, String> {
    CONTEXT.get().ok_or("the context functions without a server - unconverted")?(set, args)
}
