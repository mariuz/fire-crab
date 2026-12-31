//! BLR request execution - the conversion of `src/jrd/exe.cpp`'s
//! statement looper and the `src/jrd/recsrc/` record sources (the
//! Volcano iterator tree the paper's execution chapter describes).
//!
//! THE ORACLE IS THE ENGINE RUNNING THE SAME BYTES. A procedure's
//! compiled BLR sits verbatim in `RDB$PROCEDURE_BLR` - the blob
//! `fire-crab-dsql` already matches byte-for-byte from the SQL text.
//! This crate picks that blob up and EXECUTES it against the database
//! file through `fire-crab-ods` (the committed-visibility scan), and
//! `SELECT * FROM <proc>` on the C++ engine must produce the identical
//! rows: SQL -> (fcdsql) BLR -> (fcexe) rows, every arrow checked
//! against the original.
//!
//! Slice 1 executes the `FOR SELECT ... DO SUSPEND` wrapper the dsql
//! crate emits for parameterless procedures over ONE stream: messages,
//! declares, stall, labels, the for-loop over an rse (relation +
//! boolean), assignments, and the twin sends. The record source is the
//! sequential scan (`FullTableScan` + the `VIO_get` visibility rule,
//! already converted as `fire_crab_ods::visible_rows`) under a
//! filter (`FilteredStream` - the boolean evaluated with the engine's
//! three-valued logic). Everything else REFUSES - an unknown verb is
//! an error, never a guess, exactly the dsql crate's rule facing the
//! other direction.

use fire_crab_ods::{
    decode_record, read_blob_content, relation_columns, relation_data_pages,
    resolve_relation, system_relation_formats, visible_rows, DataPage, TipChain,
    Value,
};
use fire_crab_ods::sortrec::{self, SlotDesc, TieField};

/// The BLR verbs this executor understands - `blr.h` values. The
/// numbers are the same table `fire-crab-dsql` emits from; this crate
/// keeps its own copy because the two crates face opposite directions
/// (one writes the bytes, one runs them) and must not be able to
/// drift in lockstep by sharing a constant.
pub mod cvt_datetime;
mod joins;
mod views;
pub use views::{expand_views, number_texts, place_procedures, reads_one_of, view_names, ViewsRead};

mod blr {
    pub const ASSIGNMENT: u8 = 1;
    pub const WRITELOCK: u8 = 179;
    pub const BEGIN: u8 = 2;
    pub const DECLARE: u8 = 3;
    pub const MESSAGE: u8 = 4;
    pub const VERSION5: u8 = 5;
    pub const FOR: u8 = 7;
    pub const ERASE: u8 = 5;
    pub const STORE: u8 = 15;
    pub const DBKEY: u8 = 22;
    /// the record's transaction, a BIGINT
    pub const RECORD_VERSION2: u8 = 209;
    pub const DEFAULT: u8 = 212;
    pub const DEFAULT2: u8 = 232;
    /// ..2: a second statement, over the record written - RETURNING
    pub const STORE2: u8 = 19;
    pub const MODIFY2: u8 = 172;
    pub const MODIFY: u8 = 10;
    pub const INTERNAL_INFO: u8 = 177;
    /// the clock keywords; the last four are followed by a precision
    pub const CURRENT_DATE: u8 = 160;
    pub const CURRENT_TIMESTAMP: u8 = 161;
    pub const CURRENT_TIME: u8 = 162;
    pub const CURRENT_TIMESTAMP2: u8 = 168;
    pub const CURRENT_TIME2: u8 = 169;
    pub const LOCAL_TIMESTAMP: u8 = 214;
    pub const LOCAL_TIME: u8 = 215;
    pub const MARKS: u8 = 217;
    pub const START_SAVEPOINT: u8 = 134;
    pub const END_SAVEPOINT: u8 = 135;
    pub const RECEIVE: u8 = 12;
    pub const SEND: u8 = 14;
    pub const LABEL: u8 = 17;
    pub const LOOP: u8 = 9;
    pub const FOR_RANGE: u8 = 230;
    pub const CONTINUE_LOOP: u8 = 197;
    pub const LEAVE: u8 = 18;
    pub const ABORT: u8 = 128;
    pub const INIT_VARIABLE: u8 = 184;
    pub const COLUMN_NAME: u8 = 21;
    pub const GDS_CODE: u8 = 0;
    pub const LITERAL: u8 = 21;
    pub const ADD: u8 = 34;
    pub const SUBTRACT: u8 = 35;
    pub const MULTIPLY: u8 = 36;
    pub const DIVIDE: u8 = 37;
    pub const NEGATE: u8 = 38;
    pub const CONCATENATE: u8 = 39;
    pub const SUBSTRING: u8 = 40;
    pub const VIA: u8 = 43;
    pub const GEN_ID: u8 = 101;
    pub const UPCASE: u8 = 103;
    pub const LOWCASE: u8 = 181;
    pub const STRLEN: u8 = 182;
    pub const TRIM: u8 = 183;
    pub const VALUE_IF: u8 = 105;
    pub const CAST: u8 = 131;
    /// blr_bool_as_value (201): a boolean in value position (a
    /// comparison, LIKE, IN, IS NULL... as a select item) - UNKNOWN
    /// evaluates to NULL
    pub const BOOL_AS_VALUE: u8 = 201;
    pub const COALESCE: u8 = 202;
    pub const DECODE: u8 = 203;
    pub const FIELD: u8 = 23;
    pub const FID: u8 = 24;
    pub const PARAMETER: u8 = 25;
    pub const VARIABLE: u8 = 26;
    pub const PARAMETER2: u8 = 41;
    /// blr_equiv (46): null-SAFE equality - IS TRUE / FALSE against
    /// the boolean literal, IS [NOT] DISTINCT FROM (NULL operands
    /// compare instead of spreading UNKNOWN)
    pub const EQUIV: u8 = 46;
    pub const EQL: u8 = 47;
    pub const NEQ: u8 = 48;
    pub const GTR: u8 = 49;
    pub const GEQ: u8 = 50;
    pub const LSS: u8 = 51;
    pub const LEQ: u8 = 52;
    pub const MATCHING: u8 = 54;
    pub const STARTING: u8 = 55;
    pub const BETWEEN: u8 = 56;
    pub const OR: u8 = 57;
    pub const AND: u8 = 58;
    /// blr_if statement (verb 8, distinct from the DT_LONG dtype use)
    pub const IF_STMT: u8 = 8;
    pub const NOT: u8 = 59;
    pub const ANY: u8 = 60;
    pub const MISSING: u8 = 61;
    pub const UNIQUE: u8 = 62;
    pub const LIKE: u8 = 63;
    pub const IN_LIST: u8 = 64;
    pub const RSE: u8 = 67;
    /// 76 doubles as blr_eoc - position disambiguates: union stands
    /// in a stream slot, eoc at the top level
    pub const UNION: u8 = 76;
    pub const FIRST: u8 = 68;
    pub const PROJECT: u8 = 69;
    pub const BOOLEAN: u8 = 71;
    pub const RELATION: u8 = 74;
    pub const MAP: u8 = 77;
    pub const GROUP_BY: u8 = 78;
    pub const AGGREGATE: u8 = 79;
    pub const AGG_COUNT: u8 = 83;
    pub const AGG_MAX: u8 = 84;
    pub const AGG_MIN: u8 = 85;
    pub const AGG_TOTAL: u8 = 86;
    pub const AGG_AVERAGE: u8 = 87;
    pub const AGG_COUNT2: u8 = 93;
    pub const AGG_COUNT_DISTINCT: u8 = 94;
    pub const JOIN_TYPE: u8 = 80;
    pub const RS_STREAM: u8 = 119;
    // blr_join_type operands (blr.h): inner 0, left 1, right 2, full 3
    pub const LEFT: u8 = 1;
    pub const RIGHT: u8 = 2;
    pub const FULL: u8 = 3;
    pub const SINGULAR: u8 = 127;
    pub const PLAN: u8 = 139;
    pub const ANSI_ANY: u8 = 151;
    pub const WINDOW: u8 = 195;
    pub const FUNCTION: u8 = 100;
    pub const FUNCTION2: u8 = 194;
    pub const PARTITION_BY: u8 = 196;
    pub const AGG_FUNCTION: u8 = 199;
    pub const RECURSE: u8 = 185;
    pub const GEN_ID2: u8 = 210;
    pub const WINDOW_WIN: u8 = 211;
    // blr_window_win subcodes
    pub const WW_PARTITION: u8 = 1;
    pub const WW_ORDER: u8 = 2;
    pub const WW_MAP: u8 = 3;
    pub const WW_EXTENT_UNIT: u8 = 4;
    pub const WW_FRAME_BOUND: u8 = 5;
    pub const WW_FRAME_VALUE: u8 = 6;
    pub const ANSI_ALL: u8 = 158;
    pub const DERIVED_EXPR: u8 = 191;
    pub const SEQUENTIAL: u8 = 142;
    pub const INDICES: u8 = 144;
    pub const AT_TZ: u8 = 216;
    pub const RETRIEVE: u8 = 145;
    pub const RELATION2: u8 = 146;
    pub const TABLE_VALUE_FUN: u8 = 229;
    /// a selectable procedure as a stream: name, (alias,) context, inputs
    pub const PROCEDURE: u8 = 124;
    pub const PROCEDURE2: u8 = 133;
    /// ...of a package, its name first
    pub const PROCEDURE3: u8 = 192;
    pub const PROCEDURE4: u8 = 198;
    /// schema, package, name, alias, context - the engine's form for a
    /// SYSTEM relation everywhere (and for every relation inside a
    /// subroutine body, which this executor does not run)
    pub const RELATION3: u8 = 148;
    pub const SKIP: u8 = 175;
    pub const END: u8 = 255;
    pub const EOC: u8 = 76;
    pub const NULL: u8 = 45;
    pub const STALL: u8 = 155;
    pub const BLOCK: u8 = 129;
    pub const ERROR_HANDLER: u8 = 130;
    /// a blr_error_handler condition: WHEN ANY
    pub const DEFAULT_CODE: u8 = 4;
    pub const EXCEPTION: u8 = 2;
    pub const RAISE: u8 = 5;
    pub const EXCEPTION_MSG: u8 = 6;
    pub const EXCEPTION_PARAMS: u8 = 7;
    pub const EXCEPTION2: u8 = 9;
    pub const SORT: u8 = 70;
    pub const ASCENDING: u8 = 72;
    pub const DESCENDING: u8 = 73;
    // message-descriptor dtypes (blr.h dtype language)
    pub const DT_SHORT: u8 = 7;
    pub const DT_LONG: u8 = 8;
    pub const DT_INT64: u8 = 16;
    pub const DT_INT128: u8 = 26;
    pub const DT_TEXT: u8 = 14;
    pub const DT_TEXT2: u8 = 15;
    pub const DT_VARYING: u8 = 37;
    pub const DT_VARYING2: u8 = 38;
    pub const DT_SQL_DATE: u8 = 12;
    pub const DT_SQL_TIME: u8 = 13;
    pub const DT_TIMESTAMP: u8 = 35;
    pub const DT_DOUBLE: u8 = 27;
    pub const DT_BOOL: u8 = 23;
    pub const DT_DEC64: u8 = 24;
    pub const DT_DEC128: u8 = 25;
    pub const DT_FLOAT: u8 = 10;
    /// blr_blob2 (17): sub_type word, ttype word - the id travels, the
    /// content stays in the pages (slice 38)
    pub const DT_BLOB2: u8 = 17;
    /// blr_sql_time_tz (28) / blr_timestamp_tz (29): the dtype byte alone
    pub const DT_TIME_TZ: u8 = 28;
    pub const DT_TIMESTAMP_TZ: u8 = 29;
}

/// One slot of a message: its BLR dtype and, for text, the declared
/// byte length. The message is the request's wire contract - EXE_send
/// copies the slots out in declaration order.
#[derive(Clone, Debug)]
pub struct MsgSlot {
    pub dtype: u8,
    pub length: u16,
    #[allow(dead_code)]
    pub scale: i8,
    /// a text slot's ttype (the charset-carrying twins' u16; 0 = NONE
    /// for the plain forms) - what turns `length`, a BYTE count, into
    /// the character count an assignment is measured against. A blob
    /// slot's ttype word rides here too; its subtype rides `blob_sub`.
    pub ttype: u16,
    /// a blr_blob2 slot's SUB_TYPE word (text vs binary); 0 for every
    /// other dtype - carried, never interpreted here
    pub blob_sub: u16,
}

/// A value expression the looper can evaluate - the slice-1 subset of
/// the engine's expression nodes.
#[derive(Clone, Debug)]
pub enum Expr {
    /// blr_derived_expr: a value of a derived table's, and the streams it is
    /// of - NULL where none of them has a row (an outer join's missing side).
    /// A plain column is NULL there by itself and is not wrapped.
    Derived(Vec<u8>, Box<Expr>),
    /// blr_default, blr_default2: a column's default (the relation, the field), NULL
    /// where it has none
    ColumnDefault(String, String),
    /// blr_field: context + field name, resolved to the record's
    /// field id when the stream binds
    Field(u8, String),
    /// blr_variable
    Variable(u16),
    /// blr_parameter2 read as a VALUE: (message, value slot) - the
    /// null companion travels with the buffer, not the expression
    Parameter(u8, u16),
    /// blr_fid: an aggregate output slot (context, position)
    Fid(u8, u16),
    /// blr_literal, already decoded to a Value
    Literal(Value),
    /// blr_add/subtract/multiply/divide/concatenate - the arithmetic
    /// verb and both operands; NULL propagates, integer division
    /// truncates toward zero, divide-by-zero is a runtime ERROR
    Arith(u8, Box<Expr>, Box<Expr>),
    /// blr_negate
    Negate(Box<Expr>),
    /// blr_gen_id / blr_gen_id2: read-and-advance a generator - the
    /// step expression for GEN_ID, the sequence's own increment for
    /// NEXT VALUE FOR. The advance lands in an IN-MEMORY overlay:
    /// consecutive reads in one execution see it, the FILE is never
    /// written (fcexe is a harness; the wire server excludes
    /// generator-writing requests from the BLR path and lets its
    /// persisting interpreter serve them)
    GenId(String, Option<Box<Expr>>),
    /// blr_upcase / blr_lowcase - ASCII case mapping (the charset
    /// layer waits with internationalization)
    CaseMap(bool, Box<Expr>),
    /// blr_strlen: the length-type byte (1 = CHAR_LENGTH, 2 =
    /// OCTET_LENGTH) and the operand
    StrLen(u8, Box<Expr>),
    /// blr_substring(value, start, length) - the start is 0-BASED,
    /// compiled as the reference compiler's unfolded subtract
    Substr(Box<Expr>, Box<Expr>, Box<Expr>),
    /// blr_trim: where (0 both, 1 leading, 2 trailing), spec 0 =
    /// spaces (spec 1, trim-by-character, is unconverted)
    Trim(u8, Box<Expr>),
    /// blr_cast: convert to the carried descriptor's type - range
    /// checks error (never wrap), text width overflows error (never
    /// silently truncate), NULL passes through
    Cast(MsgSlot, Box<Expr>),
    /// blr_at_tz (216): `<operand> AT TIME ZONE <zone>`, the zone None
    /// for AT LOCAL - a zoned output (TIME-ish in, TIME TZ; anything
    /// else, TIMESTAMP TZ), the UTC instant placed by the SESSION ZONE
    /// when the operand carries none
    AtTz(Box<Expr>, Option<Box<Expr>>),
    /// blr_coalesce: the first non-NULL of the counted operands
    Coalesce(Vec<Expr>),
    /// blr_decode: the simple CASE - an operand, the counted
    /// condition values, the counted results (one extra = ELSE);
    /// a NULL operand matches nothing and takes the else
    Decode(Box<Expr>, Vec<Expr>, Vec<Expr>),
    /// blr_value_if(cond, then, else) - the conditional value CASE
    /// compiles to (under a unifying cast)
    ValueIf(Box<Bool>, Box<Expr>, Box<Expr>),
    /// blr_via(singular-rse, value, else): the scalar subselect -
    /// one row binds and the value evaluates, none and the else
    /// does, more than one is the engine's sing_err
    Via(Box<Rse>, Box<Expr>, Box<Expr>),
    /// blr_function2: a call to another user FUNCTION - (package name
    /// (empty for a plain function), function name, argument expressions).
    /// Run by fetching the callee's BLR and executing it recursively.
    Function(String, String, Vec<Expr>),
    /// blr_sys_function: the engine's built-in scalar functions by NAME
    /// over their arguments ([sys_fn]); a name outside the converted set
    /// fails the run
    SysFn(String, Vec<Expr>),
    /// blr_bool_as_value: a boolean in value position - UNKNOWN
    /// evaluates to NULL
    BoolAsValue(Box<Bool>),
    /// blr_null
    Null,
    /// blr_internal_info 5: ROW_COUNT - the records the last statement
    /// fetched, or changed when it was a writing one ([Affected])
    RowCount,
    /// blr_internal_info 1: CURRENT_CONNECTION ([set_connection])
    Connection,
    /// a clock keyword: its verb and precision ([clock_value])
    Clock(u8, u8),
    /// blr_internal_info 3, 4, 7: GDSCODE, SQLCODE, SQLSTATE of the error
    /// the handler around it is dealing with
    ErrInfo(u8),
    /// blr_internal_info 6 in a trigger: what fired it - 1 INSERT,
    /// 2 UPDATE, 3 DELETE (INSERTING / UPDATING / DELETING compare it)
    TriggerAction,
    /// blr_invoke_function of a nested routine ([SubRoutine])
    SubFunction(String, Vec<Expr>),
}

/// A boolean node - evaluated with the engine's three-valued logic
/// (`Option<bool>`, `None` = UNKNOWN; a filter keeps only `Some(true)`).
#[derive(Clone, Debug)]
pub enum Bool {
    /// the stream of this context stands on no record
    NoRecord(u8),
    Cmp(u8, Expr, Expr),
    And(Box<Bool>, Box<Bool>),
    Or(Box<Bool>, Box<Bool>),
    Not(Box<Bool>),
    Missing(Expr),
    /// blr_in_list: operand = any of the u16-counted values (3VL:
    /// no match beside a NULL comparand is UNKNOWN, not false)
    InList(Expr, Vec<Expr>),
    /// blr_between: lo <= v AND v <= hi, three-valued
    Between(Expr, Expr, Expr),
    /// blr_like: SQL LIKE - % any run, _ one character
    Like(Expr, Expr),
    /// blr_starting: STARTING WITH - a plain prefix test
    Starting(Expr, Expr),
    /// blr_any: EXISTS - the rse yields at least one row (the
    /// correlated outer frames stay on the stack during the scan)
    Any(Box<Rse>),
    /// blr_unique: SINGULAR - exactly one row
    UniqueRse(Box<Rse>),
    /// blr_ansi_any / blr_ansi_all: the quantified comparison - a
    /// wrapper rse whose single stream IS the subquery and whose
    /// boolean is the comparison; `all` flips the quantifier
    Quantified { all: bool, rse: Box<Rse> },
}

/// One sort key of an rse's blr_sort clause: the expression and its
/// direction (true = descending).
#[derive(Clone, Debug)]
pub struct SortKey {
    pub expr: Expr,
    pub desc: bool,
    /// an explicit NULLS FIRST (Some(true)) / NULLS LAST (Some(false)) -
    /// blr_nullsfirst / blr_nullslast (178 / 180) before the direction;
    /// None is the engine's default (low: first ascending, last descending)
    pub nulls: Option<bool>,
}

/// One aggregate-map entry: the output slot and what fills it - an
/// aggregate verb over an optional operand, or a plain value (a
/// group key passed through).
#[derive(Clone, Debug)]
pub enum MapItem {
    Agg(u8, Option<Expr>),
    /// blr_agg_function: a statistical aggregate by NAME over its
    /// arguments (VAR_SAMP(x), CORR(y, x) ..) - [stat_kind]
    Fn(String, Vec<Expr>),
    /// blr_agg_list / blr_agg_list_distinct: LIST([DISTINCT] value,
    /// delimiter) with its WITHIN GROUP ordering (blr EB) when written
    List { distinct: bool, value: Expr, delim: Expr, order: Vec<SortKey> },
    /// blr_agg_function with the WITHIN GROUP ordering (blr EB): the
    /// ordered-set percentiles (slice 72) - the direct arguments (the
    /// fraction first) and the single sort key - and the
    /// hypothetical-set verbs (slice 73: RANK / DENSE_RANK /
    /// PERCENT_RANK / CUME_DIST) - one direct argument per sort key,
    /// the keys carrying their NULLS placement
    Hypo { name: String, args: Vec<Expr>, order: Vec<SortKey> },
    Value(Expr),
}

/// A blr_aggregate stream: its own context over an inner rse, the
/// group keys, and the map - the AggregatedStream of recsrc/.
#[derive(Clone, Debug)]
pub struct Aggregate {
    pub context: u8,
    pub source: Box<Rse>,
    pub group_by: Vec<Expr>,
    pub map: Vec<(u16, MapItem)>,
}

/// The most bindings one inner join may BUILD before it gives up.
///
/// This executor materialises a join step by step, holding every binding
/// of a step at once. A join that multiplies (100,000 rows of 123 values
/// joined to themselves three ways is ~6.6e10 bindings, upstream
/// core_4798) grew until the kernel ended the server, and every other
/// attachment with it. Past this many the statement is refused instead,
/// and the wire's BLR route declines it.
pub const JOIN_BINDINGS_MAX: usize = 2_000_000;

fn join_budget(n: usize) -> Result<(), String> {
    if n > JOIN_BINDINGS_MAX {
        return Err(format!("a join of more than {} bindings", JOIN_BINDINGS_MAX));
    }
    Ok(())
}

/// One relation stream of a join: catalog name and context (the
/// alias is display-only - context is the binding).
#[derive(Clone, Debug)]
pub struct JoinStream {
    pub name: String,
    pub context: u8,
}

/// One side of a join: a relation, or a NESTED join - chains
/// left-nest (the inner rs_stream stands as the outer's first
/// stream, exactly the shape the dsql crate emits).
#[derive(Clone, Debug)]
pub enum JoinSource {
    Rel(JoinStream),
    Nested(Box<Stream>),
}

/// A join's kind - blr_join_type's operand; INNER when the
/// sub-clause is absent.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum JoinKind {
    Inner,
    Left,
    Right,
    Full,
}

/// One item of a window's map: an aggregate verb, a named window
/// function (ROW_NUMBER / RANK / DENSE_RANK ride blr_agg_function),
/// or a passthrough value.
#[derive(Clone, Debug)]
pub enum WinItem {
    Agg(u8, Option<Expr>),
    Fn(String, Vec<Expr>),
    Value(Expr),
}

/// One frame bound: 0 = PRECEDING, 1 = FOLLOWING, 2 = CURRENT ROW;
/// a PRECEDING/FOLLOWING bound without a value is UNBOUNDED.
#[derive(Clone, Debug)]
pub struct FrameBound {
    pub kind: u8,
    pub value: Option<Expr>,
}

/// A v4 frame extent: the unit (0 = RANGE, 1 = ROWS) and the two
/// bounds (a missing second bound means CURRENT ROW).
#[derive(Clone, Debug)]
pub struct Frame {
    pub unit: u8,
    pub start: FrameBound,
    pub end: FrameBound,
}

/// One window of a blr_window stream: its context, partition keys,
/// ORDER keys, map and optional v4 frame. The remap fids after the
/// partition keys are bookkeeping (they name the keys' own map
/// slots) and parse away.
#[derive(Clone, Debug)]
pub struct Win {
    pub context: u8,
    pub partition: Vec<Expr>,
    pub order: Vec<SortKey>,
    pub map: Vec<(u16, WinItem)>,
    pub frame: Option<Frame>,
}

/// The stream slot of an rse: a plain relation scan, an aggregate
/// over an inner rse, a join (blr_rs_stream) - the NestedLoopJoin /
/// FullOuterJoin of recsrc/ - or a DERIVED TABLE: a nested rse
/// standing where a stream would, its bindings passing through
/// (the inner stream's context IS what outer references name).
#[derive(Clone, Debug)]
pub enum Stream {
    Relation { name: String, context: u8 },
    Aggregate(Aggregate),
    Join { streams: Vec<JoinSource>, kind: JoinKind, on: Option<Bool> },
    Derived(Box<Rse>),
    /// blr_union: its own context, per-branch (rse, positional map) -
    /// branches concatenate in order (ALL; the distinct form rides
    /// the outer rse's blr_project over the union's fids)
    Union { context: u8, branches: Vec<(Rse, Vec<(u16, Expr)>)> },
    /// blr_table_value_fun, GENERATE_SERIES (GenSeriesFunctionScan): the
    /// start, the limit and the step, and the one column - its scale, and
    /// whether it is an INT128
    Series { context: u8, args: Box<[Expr; 3]>, wide: bool, scale: i8 },
    /// blr_procedure, blr_procedure2 (ProcedureScan): a stored procedure's
    /// rows, its outputs in slots once [views::place_procedures] has found it
    Procedure { name: String, context: u8, args: Vec<Expr> },
    /// blr_recurse: the recursion tower - its own context, a
    /// SECONDARY recursive-context byte, an ANCHOR branch (a real
    /// rse + map) and a STREAM-LESS recursive branch whose boolean
    /// and map read the recursion's own output by fid; the member's
    /// own FIRST / SKIP apply per wave (slice 47)
    Recurse {
        context: u8,
        anchor: Box<Rse>,
        anchor_map: Vec<(u16, Expr)>,
        rec_boolean: Option<Bool>,
        rec_map: Vec<(u16, Expr)>,
        rec_first: Option<Expr>,
        rec_skip: Option<Expr>,
    },
    /// blr_window: the inner rse and the windows over it - every
    /// source row survives (a window is an aggregate that KEEPS its
    /// rows), each window's context binding a slot-row of computed
    /// values the body reads by fid
    Window { source: Box<Rse>, windows: Vec<Win> },
}

/// The record-selection expression of a blr_for: one stream, the
/// optional clauses - FullTableScan (or AggregatedStream) under
/// FilteredStream under SortedStream under SkipRowsStream under
/// FirstRowsStream, the Volcano tower in the engine's own order
/// (sort, then skip, then first).
#[derive(Clone, Debug)]
pub struct Rse {
    pub stream: Stream,
    pub boolean: Option<Bool>,
    pub sort: Vec<SortKey>,
    pub first: Option<Expr>,
    pub skip: Option<Expr>,
    /// blr_project: DISTINCT - the projected expressions; rows
    /// dedupe on them with NULL equal to NULL (set semantics)
    pub project: Vec<Expr>,
    /// blr_plan (T INDEX (names)): retrieve through the named
    /// indexes - the BitmapTableScan; empty = none/NATURAL
    pub plan_indices: Vec<String>,
    /// blr_singular: at most one row - a second is a genuine error
    pub singular: bool,
    /// blr_writelock (SELECT .. WITH LOCK): every row the cursor fetches
    /// is taken by the transaction ([Exec::writelock])
    pub lock: bool,
}

/// A statement node of the looper's subset.
#[derive(Clone, Debug)]
pub enum Stmt {
    /// a CHECK constraint's trigger finding its condition not met
    CheckViolated,
    /// blr_abort of a user exception: its name, and its message or the values
    /// of its USING - or, without one, the error a handler is dealing with
    /// raised again
    Raise(Option<(String, Raised)>),
    /// blr_init_variable: the variable takes its column's default, or NULL
    InitVariable(u16),
    Begin(Vec<Stmt>),
    /// blr_label: the number only matters to blr_leave, which slice 1
    /// does not execute - kept for the day it does
    Label(u8, Box<Stmt>),
    /// blr_for over an rse, carrying an optional enclosing blr_label (a
    /// FOR SELECT with LEAVE/CONTINUE is wrapped in one): a leave for that
    /// label ends the loop, a continue moves to the next row.
    For(Option<u8>, Rse, Box<Stmt>),
    /// blr_send: message number + the statement filling it
    Send(u8, Box<Stmt>),
    /// blr_assignment: source expression into a target
    Assign(Expr, Target),
    /// blr_stall - the scheduling point between EXE_start and the
    /// first EXE_receive; a no-op for this synchronous executor
    Stall,
    /// blr_leave: exit the enclosing block/loop carrying the given label.
    /// A FUNCTION's `RETURN e` compiles to assign-var0, send message 1,
    /// then `leave 0` out of the body wrapper - so running up to the leave
    /// and unwinding to its label is exactly the return.
    Leave(u8),
    /// blr_if: condition, then-statement, optional else-statement (a
    /// missing else is a bare blr_end byte in the else slot). A NULL
    /// (UNKNOWN) condition takes the else, as the engine does.
    If(Bool, Box<Stmt>, Option<Box<Stmt>>),
    /// blr_loop, carrying its enclosing blr_label's number: repeat the body
    /// until a blr_leave for this label exits it (WHILE compiles to
    /// label N / loop / begin{ if(cond, body, leave N) }). A
    /// blr_continue_loop for this label restarts the next iteration.
    Loop(u8, Box<Stmt>),
    /// blr_for_range, carrying its enclosing blr_label: `FOR <var> =
    /// <from> TO | DOWNTO <to> [BY <by>] DO <body>`
    ForRange { label: Option<u8>, var: u16, from: Expr, to: Expr, by: Option<Expr>, down: bool, body: Box<Stmt> },
    /// blr_continue_loop: label byte - skip to the next iteration of the
    /// loop carrying that label.
    Continue(u8),
    /// blr_block: a statement with its error handlers (`BEGIN ... WHEN
    /// ANY DO ... END`). Each handler is a blr_error_handler: its
    /// conditions and the statement that runs when one of them matches
    /// an error the block's statement raised.
    Block(Box<Stmt>, Vec<(Vec<Condition>, Stmt)>),
    /// blr_modify under its writing loop: the relation, the context of
    /// the row the loop is on, and the assignments to the new record
    /// (source expression, field name).
    /// `ahead`: an assignment holds a subquery, so the loop works out every
    /// row's values before it writes the first ([Exec::ready])
    /// `ret`: what RETURNING assigns of the record written.
    Modify { relation: String, org: u8, new: u8, sets: Vec<(Expr, String)>, ahead: bool, ret: Vec<(Expr, Target)> },
    /// blr_start_savepoint .. blr_end_savepoint: what the statement
    /// wrote is undone when it ends in an error.
    Savepoint(Box<Stmt>),
    /// what a MERGE does to each pair its loop makes: the branches, whose
    /// writes are of the loop's own target. The parser's wrapper, no
    /// statement of the BLR
    /// (`true`: a branch holds a subquery)
    Merge(Box<Stmt>, bool),
    /// [Stmt::Modify] or [Stmt::Erase] of the record a loop AROUND it
    /// stands on: `.. WHERE CURRENT OF`
    Positioned(Box<Stmt>),
    /// blr_store: a new record of the relation from its assignments
    /// (source expression, field name) - `INSERT .. VALUES`.
    Store { relation: String, context: u8, sets: Vec<(Expr, String)>, ret: Vec<(Expr, Target)> },
    /// blr_erase under its writing loop: the row the loop is on.
    Erase { relation: String, context: u8, ret: Vec<(Expr, Target)> },
    /// blr_invoke_procedure of a nested routine ([SubRoutine]): its
    /// name, the argument values, what its outputs are assigned to
    CallSub(String, Vec<Expr>, Vec<Target>),
    /// blr_cursor_stmt, open: the declared cursor's number and its query -
    /// with its columns as statements, for the walks that ask what is read
    Open(u16, bool, Box<Rse>, Box<Stmt>),
    /// ...close
    Close(u16),
    /// ...fetch, the next row: the assignments of it
    /// - and, scrolling, which way, whether the cursor may, and how far
    Fetch(u16, Option<(u8, bool, Box<Expr>)>, Vec<Stmt>),
}

/// An explicit cursor of a body, open.
struct OpenCursor {
    /// (the rows are those of the moment it was opened)
    rows: std::vec::IntoIter<Vec<StreamFrame>>,
    /// the row it stands on
    at: Option<Vec<StreamFrame>>,
    /// a FETCH found no more: the engine still writes the last row then
    ended: bool,
    /// the variables its query reads, as they were then: the engine reads
    /// them as it fetches, so one that changed is not for this executor
    given: Vec<(u16, Value)>,
    /// ...and the parameters, if it reads any
    input: Option<Vec<Value>>,
    /// each row is judged as it is fetched, so many of them
    judged: Option<(Box<Rse>, usize)>,
    /// SKIP: so many of them are passed over yet
    passed: usize,
    /// declared SCROLL
    scroll: Option<Scroll>,
    /// WITH LOCK: the relation and its context, each row taken as it is
    /// fetched
    lock: Option<(String, u8)>,
    /// its query, while what is written under it may show in the rows still
    /// to come ([Exec::catch_up])
    rse: Option<Box<Rse>>,
    /// ...which it never does
    settled: bool,
    /// how much this request had written when it was last looked at
    looked: usize,
    /// the records it has been on
    seen: Vec<u64>,
    /// the row it stands on as it was fetched
    stood: Option<Vec<StreamFrame>>,
    /// a record stored since: met when the others are through
    stored: bool,
}

/// A SCROLL cursor's rows, all of them read by its first FETCH, and where
/// it stands: before them (-1), on one, or past them
#[derive(Default)]
struct Scroll {
    rows: Option<Vec<Vec<StreamFrame>>>,
    at: i64,
}

/// [Exec::how_fetched]
struct Walk {
    /// all read into a sort by the first row
    sorted: bool,
    /// the column whose index gives the order
    along: Option<String>,
    /// an index serves the condition
    by_index: bool,
    /// FIRST n, SKIP n
    asked: usize,
    passed: usize,
    /// the query of every record the reading comes to: the index's part of
    /// the condition alone
    all: Rse,
}

/// [Exec::as_fetched]
enum Fetched {
    /// all of them when it is opened
    AtOnce,
    /// one after another, each judged by the variables of the moment; so
    /// many of those that pass
    OneByOne(Vec<Vec<StreamFrame>>, usize, usize),
}

/// FETCH from a cursor that is not open (`isc_cursor_not_open`).
pub const CURSOR_NOT_OPEN: &str = "Cursor is not open";

/// `.. WHERE CURRENT OF` a declared cursor that is on no row
pub const NO_CURRENT_RECORD: &str = "no current record for fetch operation";

/// A FETCH in a direction a cursor not declared SCROLL does not take; the
/// word follows
pub const INVALID_FETCH: &str = "Fetch option is invalid for a non-scrollable cursor: ";

/// The variables a query names, and does it name a parameter?
fn read_by(rse: &Rse) -> (Vec<u16>, bool) {
    let text = format!("{:?}", rse);
    let mut vars: Vec<u16> = text
        .split("Variable(")
        .skip(1)
        .filter_map(|s| s[..s.find(|c: char| !c.is_ascii_digit())?].parse().ok())
        .collect();
    vars.sort_unstable();
    vars.dedup();
    (vars, text.contains("Parameter"))
}

/// The variables a statement gives a value.
fn assigned_in(s: &Stmt, out: &mut std::collections::HashSet<u16>) {
    let mut to = |t: &Target| {
        if let Target::Variable(n) = t {
            out.insert(*n);
        }
    };
    match s {
        Stmt::Assign(_, t) => to(t),
        Stmt::CallSub(_, _, targets) => targets.iter().for_each(to),
        Stmt::Modify { ret, .. } | Stmt::Store { ret, .. } | Stmt::Erase { ret, .. } => ret.iter().for_each(|(_, t)| to(t)),
        Stmt::Open(..) | Stmt::Close(_) => {}
        Stmt::InitVariable(n) => {
            out.insert(*n);
        }
        Stmt::ForRange { var, body, .. } => {
            out.insert(*var);
            assigned_in(body, out);
        }
        Stmt::Begin(list) | Stmt::Fetch(_, _, list) => list.iter().for_each(|x| assigned_in(x, out)),
        Stmt::Label(_, x) | Stmt::For(_, _, x) | Stmt::Send(_, x) | Stmt::Loop(_, x) | Stmt::Savepoint(x) | Stmt::Merge(x, _) | Stmt::Positioned(x) => {
            assigned_in(x, out)
        }
        Stmt::If(_, then, els) => {
            assigned_in(then, out);
            els.iter().for_each(|x| assigned_in(x, out));
        }
        Stmt::Block(x, handlers) => {
            assigned_in(x, out);
            handlers.iter().for_each(|(_, h)| assigned_in(h, out));
        }
        Stmt::CheckViolated | Stmt::Raise(_) | Stmt::Stall | Stmt::Leave(_) | Stmt::Continue(_) => {}
    }
}

/// What a loop's own text says of how it is read ([Exec::reading_of]).
struct LoopFacts {
    /// the body writes, or calls what may
    writes: bool,
    /// a function is called for its rows, or the body is its own write
    outside: bool,
    /// one relation, its conditions reading nothing but its rows
    simple: bool,
    /// a condition names a variable the body gives a value
    moving: bool,
    /// the body has a SUSPEND
    suspends: bool,
    /// nothing in the query but tables, and conditions on their rows
    walks: bool,
    /// the condition, less the subqueries worked out once for the loop
    again: std::sync::Arc<str>,
    /// one relation, whatever its condition calls or its body writes
    one: bool,
    /// the routines the query calls
    calls: Vec<Callee>,
}

fn loop_facts(rse: &Rse, body: &Stmt) -> LoopFacts {
    let text = format!("{:?}", rse);
    // (a derived table is an Rse, an EXISTS and its like hold one)
    let walks = !["Function(", "Procedure {", "GenId(", "Any(", "UniqueRse(", "Quantified {", "Via("].iter().any(|w| text.contains(w));
    let body_text = format!("{:?}", body);
    let own_write = matches!(body, Stmt::Modify { .. } | Stmt::Erase { .. } | Stmt::Merge(..) | Stmt::Store { .. });
    let outside = own_write || rse.lock || text.contains("Function(") || text.contains("Procedure {");
    let one = matches!(rse.stream, Stream::Relation { .. })
        && !rse.singular
        && rse.first.is_none()
        && rse.skip.is_none()
        && rse.project.is_empty();
    let simple = !outside && one;
    let calls = calls_in(&text);
    let mut assigned = Default::default();
    assigned_in(body, &mut assigned);
    // (a subquery's value that is the loop's own does not move)
    let mut w = FieldWalker::default();
    rse.boolean.iter().for_each(|b| w.boolean(b));
    let rest = w.fixed.iter().fold(text, |t, f| t.replace(f.as_str(), ""));
    let moving = rest.split("Variable(").skip(1).any(|x| x.split(')').next().and_then(|n| n.parse().ok()).is_some_and(|n| assigned.contains(&n)));
    let again = rse.boolean.as_ref().map_or(String::new(), |b| format!("{:?}", b));
    let again = w.fixed.iter().fold(again, |t, f| t.replace(f.as_str(), ""));
    // (a UNION's value moves with what the body writes, too, where a SUSPEND
    // shows it that)
    let writes = ["Modify", "Erase", "Merge(", "Store {", "CallSub("].iter().any(|w| body_text.contains(w));
    let suspends = body_text.contains("Send(");
    let moving = moving || writes && suspends && again.contains("Union {");
    let again = again.into();
    LoopFacts { outside, simple, moving, suspends, writes, walks, again, one, calls }
}

/// A routine that a request calls: a function of a nested declaration, a
/// stored function (`PKG.F`), or a stored procedure whose rows are read.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Callee {
    Nested(String),
    Function(String),
    Procedure(String),
}

/// The routines called in what a debug text shows.
fn calls_in(text: &str) -> Vec<Callee> {
    let mut calls = Vec::new();
    for (i, _) in text.match_indices("Function(\"") {
        let mut names = text[i + "Function(".len()..].split('"').skip(1).step_by(2);
        let first = names.next().unwrap_or_default().to_string();
        calls.push(match (text[..i].ends_with("Sub"), names.next().unwrap_or_default()) {
            (true, _) => Callee::Nested(first),
            (false, name) if first.is_empty() => Callee::Function(name.to_string()),
            (false, name) => Callee::Function(format!("{first}.{name}")),
        });
    }
    for (i, verb) in text.match_indices("Procedure { name: ") {
        calls.push(Callee::Procedure(quoted_debug(&text[i + verb.len()..]).unwrap_or_default()));
    }
    calls
}

/// The string a debug text begins with.
fn quoted_debug(text: &str) -> Option<String> {
    let rest = text.strip_prefix('"')?;
    let end = rest.find('"')?;
    (!rest[..end].contains('\\')).then(|| rest[..end].to_string())
}

/// A record's version: the request's own, erased (`Some(None)`), or none of
/// its writing.
type Written = Option<Option<std::sync::Arc<Vec<Value>>>>;

/// What a request has written: by relation, by record ([Exec::overlay]).
type Overlay = std::collections::BTreeMap<u16, std::collections::BTreeMap<u64, Option<std::sync::Arc<Vec<Value>>>>>;

/// How the engine goes through a loop's rows. A record is fetched, and
/// judged, when the loop comes to it - by the variables of then, but as the
/// record was when the loop began: what changed under the savepoint the loop
/// runs in is read from the undo log (get_undo_data). A SUSPEND merges that
/// savepoint away (EXE_receive), and the loop goes on over the records as
/// they are at that moment.
///
/// The rows are collected here before the first turn; the rest is laid over
/// them ([Exec::next_row]).
#[derive(Default)]
struct Reading {
    rel: u16,
    /// the rows collected are the rows, whatever the body does
    fixed: bool,
    /// a condition moves with the body: each record is judged again
    moving: bool,
    /// the record it stands on
    at: Option<u64>,
    /// the records changed since the last SUSPEND
    pending: std::collections::BTreeSet<u64>,
    /// those further on changed before it, as they were at it
    shown: std::collections::BTreeMap<u64, Written>,
    /// what the first change of a record replaced
    before: std::collections::HashMap<u64, Written>,
    /// the records the condition passed over when the loop began, where it moves
    others: std::collections::BTreeMap<u64, StreamFrame>,
    /// the values of the condition's subqueries that read no outer row
    /// ([Exec::via]): worked out once for the loop, whatever its body does to
    /// their tables and variables
    values: std::collections::HashMap<usize, (Vec<Value>, Value)>,
    /// [LoopFacts::again]: a table read in it is read anew for each row
    again: Option<std::sync::Arc<str>>,
    /// where a subquery is worked out anew for each row (a UNION's): what the
    /// request had written when the loop began, or at the last SUSPEND - the
    /// tables it reads are as they were then
    image: Option<Overlay>,
    /// the rows an index gives in its order, each judged as it is come to
    /// ([Exec::as_fetched]), and how many are still asked for
    ahead: Option<(std::vec::IntoIter<Vec<StreamFrame>>, usize)>,
    /// the subqueries whose routines read what the body writes, asked once
    once: Option<Box<Once>>,
}

/// The subqueries of a loop's condition that read nothing of its row and call
/// a routine that reads what the body writes: worked out once for the loop,
/// over the tables as they were when it began ([Exec::once_for_loop]).
struct Once {
    /// by address, with the answer where it is one for all rows
    nodes: std::collections::HashMap<usize, Option<Value>>,
    /// those to be true now as well
    again: Vec<usize>,
    start: Box<Seen>,
}

/// A subquery standing in a condition, as [FieldWalker::nodes] finds it.
struct Node {
    at: usize,
    /// a scalar one is run at each row where it reads of the row; an EXISTS or
    /// an IN may be hashed
    scalar: bool,
    /// the contexts it reads, and those the arguments of each call in it read
    reads: std::collections::HashSet<u8>,
    calls: Vec<std::collections::HashSet<u8>>,
    /// a subquery in it calls, too
    deeper: bool,
    /// of an IN or its like: the contexts of what is looked for, where the
    /// engine hashes the rest, and whether the comparison calls: a row the
    /// hash finds is compared again, by the values of now
    row: Option<(std::collections::HashSet<u8>, bool)>,
    /// the contexts its equalities read
    equal: std::collections::HashSet<u8>,
}

impl Reading {
    /// Does the loop read the relation `named` beyond what is laid over its rows?
    fn meets(&self, named: &str) -> bool {
        !self.fixed && self.image.is_none() && self.again.as_ref().is_some_and(|a| a.contains(named))
    }

    fn changed(&mut self, recno: u64, before: &Written) {
        if !self.fixed && self.at < Some(recno) {
            self.pending.insert(recno);
            self.before.entry(recno).or_insert_with(|| before.clone());
        }
    }
}

/// Whether an index of the table serves a loop's condition.
enum Served {
    No,
    /// these of the conjuncts
    By(Vec<Bool>),
    /// a form this executor does not know the engine's choice for
    Unknown,
}

/// `DECLARE PROCEDURE` / `DECLARE FUNCTION` in a body's declarations
/// (blr_subproc_decl / blr_subfunc_decl): a request of its own inside
/// the one that declares it, which alone can call it.
pub struct SubRoutine {
    pub name: String,
    pub function: bool,
    pub request: Request,
    /// each input's default
    pub defaults: Vec<Option<Expr>>,
}

/// What an `EXCEPTION <name>` says beside the name.
#[derive(Clone, Debug)]
pub enum Raised {
    Plain,
    /// its message
    Message(Expr),
    /// USING: the values of the message's `@1`, `@2` ..
    Values(Vec<Expr>),
}

/// What a blr_error_handler catches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    /// blr_default_code - WHEN ANY
    Any,
    /// blr_exception2 - WHEN EXCEPTION <name>, of the body's own schema
    Exception(String),
    /// blr_gds_code: the first code of the error, by its symbol
    Gds(String),
    /// blr_sql_code
    Sql(i16),
    /// blr_sql_state
    State(String),
}

/// What an error is to a client: the symbol of its first code, that code,
/// its SQLCODE, and the SQLSTATE of all of it.
pub type Identity = (&'static str, i32, i32, &'static str);

thread_local! {
    static IDENTITY: std::cell::Cell<Option<fn(&str) -> Option<Identity>>> = const { std::cell::Cell::new(None) };
}

/// The caller's reading of this executor's errors, which a handler of a
/// code asks; none for an error it does not know.
pub fn set_error_identity(f: fn(&str) -> Option<Identity>) {
    IDENTITY.with(|i| i.set(Some(f)));
}

fn identity_of(e: &str) -> Result<Identity, String> {
    IDENTITY.with(|i| i.get()).and_then(|f| f(e)).ok_or_else(|| "a handler of a code, for an error whose codes are not known here - unconverted".into())
}

impl Condition {
    /// BlockNode::testAndFixupError
    fn holds(&self, e: &str) -> Result<bool, String> {
        Ok(match self {
            Condition::Any => true,
            Condition::Exception(name) => user_exception(e).is_some_and(|(n, _)| n == name),
            Condition::Gds(symbol) => identity_of(e)?.0.eq_ignore_ascii_case(symbol),
            Condition::Sql(code) => identity_of(e)?.2 == i32::from(*code),
            Condition::State(state) => identity_of(e)?.3 == state,
        })
    }
}

/// The error of an `EXCEPTION <name>`: the name follows, and after a
/// [NAMED] the message, where the statement gives one.
const USER_EXCEPTION: &str = "exception ";
const NAMED: char = '\u{1}';
/// The message of an exception this executor does not put together (USING, a
/// text that is not ASCII): one that leaves the request is the source path's.
pub const MESSAGE_NOT_FORMED: &str = "\u{2}";

/// Added to an error a user's trigger left: the engine names the trigger,
/// and this executor does not know where in it that was.
pub const IN_TRIGGER: &str = " -At trigger of the user's";

/// The name of the user exception this error is, and its own message.
pub fn user_exception(e: &str) -> Option<(&str, Option<&str>)> {
    let e = e.strip_suffix(IN_TRIGGER).unwrap_or(e).strip_prefix(USER_EXCEPTION)?;
    Some(match e.split_once(NAMED) {
        Some((name, message)) => (name, Some(message)),
        None => (e, None),
    })
}

/// The errors this executor RAISES as the engine raises them at run
/// time, as opposed to the ones that say it does not run a request
/// ("... unconverted") - only the first kind can be caught by a
/// procedure's WHEN handler. A refusal passing through a handler would
/// turn "not converted" into an answer.
///
/// The list is every class a caller surfaces as the engine's own error
/// (the wire server's `BlrProcOutcome::Runtime` / `FnBlrOutcome::Runtime`
/// arms): one of those left out would pass an error THROUGH a WHEN ANY
/// that the engine's handler catches, and the caller would then report
/// it as the statement's error - a wrong answer, which is what the
/// `psqlerrors` gate caught for "integer overflow" when this list was
/// two entries long. Any other error is not surfaced by a caller (it
/// falls back to another route), so letting it through is safe.
const CHECK_VIOLATED: &str = "check_constraint";
/// The error of an INT128-TYPED value narrowed into an integer that
/// cannot hold it - `isc_arith_except` + `isc_exception_integer_overflow`
/// (`Int128::overflow`), where an INT64 one narrowed is *numeric value
/// is out of range* and a sum past BIGINT the bare integer overflow.
pub const INT128_NARROWED: &str = "integer overflow of an INT128 narrowed";
const FLOAT_DIVIDE_BY_ZERO: &str = "arithmetic exception, numeric overflow, or string truncation -Floating-point divide by zero.  The code attempted to divide a floating-point value by zero.";

/// What is at a record's head when a server's request first writes it
/// (`Exec::head_for_write`).
enum Head {
    /// the version the request read, under these - the data of each
    /// version the record goes back to as a dead one over it is backed
    /// out (none: it IS the head)
    Read(Vec<Vec<u8>>),
    /// the transaction's own version of an earlier statement, as it is
    Own(Vec<Value>),
}

/// A statement ran past its timeout (see [set_deadline]). NO HANDLER
/// CATCHES IT, so it is not an [is_runtime_error]: the engine lets no
/// WHEN block answer isc_cancelled.
pub const TIMED_OUT: &str = "statement timeout expired";

thread_local! {
    static DEADLINE: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
    /// what the last request that timed out had sent by then
    static INTERRUPTED: std::cell::RefCell<Vec<(u8, Vec<Value>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// the attachment's id
    static CONNECTION: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// The attachment whose requests this thread runs, for CURRENT_CONNECTION.
pub fn set_connection(id: Option<i64>) {
    CONNECTION.with(|c| c.set(id));
}

thread_local! {
    /// what the body of the request run last did: rows inserted, updated,
    /// deleted (not a trigger's, nor a called routine's)
    static MERGED: std::cell::Cell<(i32, i32, i32)> = const { std::cell::Cell::new((0, 0, 0)) };
}

thread_local! {
    static LOOP_ROWS: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
}

/// The rows the loops of the requests of this thread have served since it was
/// last set to `to` (Cursor.cpp, `req_records_selected`); what a function or a
/// trigger reads is its own request's.
pub fn loop_rows(to: i32) -> i32 {
    LOOP_ROWS.with(|c| c.replace(to))
}

/// [merge_counts] starts again.
pub fn no_counts() {
    MERGED.with(|m| m.set((0, 0, 0)));
}

/// The rows inserted, updated and deleted by the statements that stood in the
/// body of the writing request run last.
pub fn merge_counts() -> (i32, i32, i32) {
    MERGED.with(|m| m.get())
}

/// What a request that ended in [TIMED_OUT] had sent before it: the rows
/// its client is owed ahead of the error.
///
/// (And of a request with nested routines that ended in ANY error: no
/// other route runs such a body again to recover its rows.)
pub fn take_interrupted_sends() -> Vec<(u8, Vec<Value>)> {
    INTERRUPTED.with(|i| i.take())
}

/// The moment the running statement must end by; `None` for no limit. The
/// server sets it per statement (`DsqlRequest::setupTimer`).
pub fn set_deadline(at: Option<std::time::Instant>) {
    DEADLINE.with(|d| d.set(at));
}

/// Has the running statement's time run out? What every row and loop
/// iteration asks - the engine's `thread_db::checkCancelState`.
///
/// The server's own reasons to end a statement - a cancel, the memory it
/// may use - are asked here too, through [set_interrupt_poll].
pub fn timed_out() -> bool {
    DEADLINE.with(|d| d.get()).is_some_and(|at| std::time::Instant::now() >= at)
        || INTERRUPT_POLL.with(|p| p.get()).is_some_and(|f| f())
}

thread_local! {
    static INTERRUPT_POLL: std::cell::Cell<Option<fn() -> bool>> = const { std::cell::Cell::new(None) };
}

/// What [timed_out] asks besides the clock; per thread, so per connection.
pub fn set_interrupt_poll(f: Option<fn() -> bool>) {
    INTERRUPT_POLL.with(|p| p.set(f));
}

/// The engine's `isc_deadlock` / `isc_update_conflict` /
/// `isc_concurrent_transaction`, as a writing request raises it: this,
/// then the number of the transaction whose committed version the
/// reader's snapshot does not see.
pub const UPDATE_CONFLICT: &str = "update conflicts with concurrent update: concurrent transaction number is ";

/// isc_range_for_by_should_be_positive
/// isc_merge_dup_update
pub const MERGE_DUP: &str = "Multiple source records cannot match the same target during MERGE";
pub const RANGE_BY_NOT_POSITIVE: &str = "Range-based FOR BY argument must be positive";
/// isc_argmustbe_exact_range_for
pub const RANGE_NOT_EXACT: &str = "Arguments for range-based FOR must be exact numeric types";

/// A text past the width it is moved into; the width and the text's own
/// length follow (`2, actual 3`).
pub const TRUNCATED: &str = "string right truncation: expected length ";

/// A constraint's error, or a user exception: those whose text the server
/// takes from here ([IN_TRIGGER]).
fn names_a_record(e: &str) -> bool {
    e.starts_with("violation of ") || e.starts_with("attempt to store duplicate ") || e.starts_with("validation error ") || e.starts_with(USER_EXCEPTION)
}

pub fn is_runtime_error(e: &str) -> bool {
    matches!(e, CURSOR_NOT_OPEN | NO_CURRENT_RECORD | "integer divide by zero" | "integer overflow" | "numeric value is out of range" | "multiple rows in singleton select" | SERIES_STEP_ZERO)
        || e.starts_with("conversion error from string ")
        || e.starts_with(INVALID_FETCH)
        || e.starts_with("MOD by zero")
        // a write's (execute_writing; no reading request raises them)
        || e.starts_with("violation of PRIMARY or UNIQUE KEY constraint ")
        || e.starts_with("violation of FOREIGN KEY constraint ")
        || e.starts_with("attempt to store duplicate value ")
        || e.starts_with("validation error for column ")
        || e.starts_with("Operation violates CHECK constraint ")
        || e.starts_with(FLOAT_DIVIDE_BY_ZERO)
        || e.starts_with(USER_EXCEPTION)
        // an INT128 value its target cannot hold (Int128::toInt64 /
        // toInteger): isc_arith_except with the integer overflow
        || e == INT128_NARROWED
        || e.starts_with(TRUNCATED)
        || e == RANGE_BY_NOT_POSITIVE
        || e == RANGE_NOT_EXACT
        // a record changed and committed after the reader's snapshot began
        || e.starts_with(UPDATE_CONFLICT)
        // what a built-in function is given that the engine answers with
        // a data exception (class 22): a negative count or pad length, a
        // DATEADD out of range. The text is this executor's, the error is
        // one a handler catches all the same
        || e.contains(": the engine's 22")
}

/// An assignment target.
#[derive(Clone, Debug)]
pub enum Target {
    Variable(u16),
    /// blr_parameter: (message, slot)
    Parameter(u8, u16),
    /// blr_parameter2: (message, value slot, null-flag slot)
    Parameter2(u8, u16, u16),
    /// blr_field under a blr_modify: a field of the new record. Only the
    /// parser holds one - [Stmt::Modify] carries the assignments apart.
    Field(u8, String),
}

/// A parsed request: the message formats and the body.
pub struct Request {
    pub messages: Vec<(u8, Vec<MsgSlot>)>,
    pub declares: usize,
    /// the declared descriptor of each PSQL variable (by number), so an
    /// assignment can coerce its source to the variable's scale - the
    /// engine's implicit conversion (a NUMERIC value into an INTEGER
    /// variable rounds; into a finer NUMERIC rescales exactly)
    pub var_slots: Vec<Option<MsgSlot>>,
    pub body: Stmt,
    /// GEN_ID / NEXT VALUE FOR appears in the body: executing this
    /// request ADVANCES generator state (in-memory here; a caller
    /// that must persist should route around this executor)
    pub uses_generators: bool,
    /// the body holds a writing statement ([parse_writing] only): it
    /// runs through [execute_writing], against an overlay
    pub writes: bool,
    /// every statement of `body` in the order a walk meets them, with
    /// the offset of its verb in the BLR ([statement_offsets])
    pub order: Vec<(u32, std::mem::Discriminant<Stmt>)>,
    /// the routines the body declares
    pub subs: Vec<std::sync::Arc<SubRoutine>>,
    /// the stored procedures it calls ([Call]); the caller finds each and adds
    /// it to `subs`, under its name after an [IN_STORED]
    pub calls: Vec<Call>,
    /// it reads the rows of a stored procedure ([Stream::Procedure])
    pub streamed: bool,
    /// read by [parse_writing]
    pub may_write: bool,
    /// it holds what nothing else runs in a body - a [Stream::Series], a
    /// subquery in an UPDATE's assignments: its errors are whole, and placed,
    /// from here
    pub only_here: bool,
    /// what a run would work out of the tree anew each time
    pub kept: TreeFacts,
}

/// WHAT A REQUEST'S TREE SAYS, worked out by its first run: every node is on
/// the heap under `body` and is never changed, so its address names it for
/// as long as the request is there.
#[derive(Default)]
pub struct TreeFacts(std::sync::OnceLock<KeptFacts>);

struct KeptFacts {
    fields: std::sync::Arc<SortFields>,
    whole: std::sync::Arc<std::collections::HashSet<u8>>,
    /// each loop's, and the text of what it reads
    loops: std::sync::Arc<LoopsKept>,
    /// [Shape::or_in_nodes]
    or_in: Vec<usize>,
}

type LoopsKept = std::collections::HashMap<usize, (std::sync::Arc<LoopFacts>, std::sync::Arc<str>)>;

/// The text a store under a loop is judged by ([Exec::open_rses]).
fn reads_of(rse: &Rse) -> std::sync::Arc<str> {
    match &rse.stream {
        // (one group: its one row comes after all it reads)
        Stream::Aggregate(a) if a.group_by.is_empty() => "".into(),
        _ => format!("{:?}", rse).into(),
    }
}

impl Request {
    fn kept(&self) -> &KeptFacts {
        self.kept.0.get_or_init(|| {
            let mut w = FieldWalker { loops: Some(Default::default()), ..Default::default() };
            w.stmt(&self.body);
            KeptFacts {
                fields: std::sync::Arc::new(SortFields { names: w.exact, slots: w.out.slots }),
                whole: std::sync::Arc::new(w.whole),
                loops: std::sync::Arc::new(w.loops.unwrap_or_default()),
                or_in: shape(self).or_in_nodes,
            }
        })
    }

    fn needs(&self) -> std::rc::Rc<RequestNeeds> {
        let k = self.kept();
        std::rc::Rc::new(RequestNeeds { fields: k.fields.clone(), whole: k.whole.clone(), masks: Default::default() })
    }

    /// Nothing else runs it: its errors are whole, and placed, from here.
    pub fn runs_only_here(&self) -> bool {
        self.only_here || self.subs.iter().any(|s| !s.name.starts_with(IN_STORED))
    }
}

/// An `EXECUTE PROCEDURE` in a body: the procedure (`P`, `PKG.P`), how many
/// arguments it is given and how many outputs are taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub name: String,
    pub given: usize,
    pub taken: usize,
}

// ---------------------------------------------------------------- parse

struct P<'a> {
    /// [Request::calls]
    calls: Vec<Call>,
    b: &'a [u8],
    i: usize,
    /// the request reads-and-advances a generator somewhere
    uses_generators: bool,
    /// [parse_writing]: the writing statements are admitted
    allow_writes: bool,
    /// a writing statement was parsed
    writes: bool,
    /// every rse parsed so far - how a writing loop tells that its
    /// source and its assignments hold no subquery
    rses: usize,
    /// inside a blr_modify's statement: the context whose fields an
    /// assignment may target (the NEW record)
    field_target: Option<u8>,
    /// a trigger's BLR: context 1 is the NEW record, whose fields an
    /// assignment may target anywhere, and blr_internal_info 6 is known
    trigger: bool,
    /// THE STATEMENTS IN THE ORDER THEY WERE MET, each with the offset of
    /// its verb in the BLR and (once parsed) its kind - the order a walk
    /// of the finished tree meets them in too ([statement_offsets]), which
    /// is how a statement finds its place in the source: the debug blob
    /// maps BLR offsets to lines (`fb_dbg_map_src2blr`).
    order: Vec<(u32, Option<std::mem::Discriminant<Stmt>>)>,
    /// the entries of `order` whose statements are being parsed
    open: Vec<usize>,
    /// the loops around the statement being parsed that stand on ONE
    /// relation's record: (context, relation) - what a positioned
    /// blr_modify / blr_erase may name
    loops: Vec<(u8, String)>,
    /// the contexts of the series opened so far ([Stream::Series]): a field
    /// of one is read by slot, there being no relation to find it in
    series: Vec<u8>,
    /// [Request::streamed]
    streamed: bool,
    /// blr_dcl_cursor: number, query, columns
    cursors: Vec<(u16, bool, Rse, Vec<Stmt>)>,
    /// a [Stmt::Modify] with `ahead` was read
    ahead: bool,
    /// under `IF (ROW_COUNT = 0) THEN`, the second half of an UPDATE OR INSERT
    upsert: bool,
    /// under a MERGE's loop: its writes are positioned on the loop's target
    merging: bool,
}

impl<'a> P<'a> {
    /// The version byte, and the header Firebird 6 may put after it
    /// (`blr_flags`: tag, word length, bytes, ..., blr_end -
    /// `BlrReader::parseHeader`): code restored from a backup older than
    /// schemas carries one, and its names then have no schema.
    fn version5(&mut self) -> Result<bool, String> {
        if self.u8()? != blr::VERSION5 {
            return Ok(false);
        }
        self.i += fire_crab_ods::blr::flags_len(self.b.get(self.i..).unwrap_or(&[]));
        Ok(true)
    }

    fn u8(&mut self) -> Result<u8, String> {
        let v = *self.b.get(self.i).ok_or("BLR ends early")?;
        self.i += 1;
        Ok(v)
    }
    fn u16(&mut self) -> Result<u16, String> {
        let lo = self.u8()? as u16;
        let hi = self.u8()? as u16;
        Ok(lo | (hi << 8))
    }
    fn counted_name(&mut self) -> Result<String, String> {
        let n = self.u8()? as usize;
        let s = self
            .b
            .get(self.i..self.i + n)
            .ok_or("name ends early")?
            .to_vec();
        self.i += n;
        // (a text of names - `"PUBLIC"."T"` - is not one)
        let name = String::from_utf8(s).map_err(|_| "name not utf8")?;
        Ok(if name.starts_with('"') { name } else { fire_crab_ods::names::guard(&name).into_owned() })
    }

    /// One message-descriptor dtype - the subset the dsql crate emits
    /// for INTEGER/SMALLINT/BIGINT/VARCHAR outputs.
    fn msg_slot(&mut self) -> Result<MsgSlot, String> {
        let dtype = self.u8()?;
        Ok(match dtype {
            blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 | blr::DT_INT128 => MsgSlot {
                dtype,
                length: 0,
                scale: self.u8()? as i8,
                ttype: 0,
                blob_sub: 0,
            },
            blr::DT_TEXT | blr::DT_VARYING => MsgSlot {
                dtype,
                length: self.u16()?,
                scale: 0,
                ttype: 0,
                blob_sub: 0,
            },
            // the charset-carrying twins: u16 ttype, then the length
            blr::DT_TEXT2 | blr::DT_VARYING2 => {
                let ttype = self.u16()?;
                MsgSlot { dtype, length: self.u16()?, scale: 0, ttype, blob_sub: 0 }
            }
            // the temporal kinds carry no length, scale or set
            blr::DT_SQL_DATE | blr::DT_SQL_TIME | blr::DT_TIMESTAMP => {
                MsgSlot { dtype, length: 0, scale: 0, ttype: 0, blob_sub: 0 }
            }
            // ...and so do the approximate ones (slice 5)
            blr::DT_DOUBLE | blr::DT_FLOAT | blr::DT_BOOL | blr::DT_DEC64 | blr::DT_DEC128 => {
                MsgSlot { dtype, length: 0, scale: 0, ttype: 0, blob_sub: 0 }
            }
            // blr_blob2: the sub_type word and the ttype word
            blr::DT_BLOB2 => {
                let sub = self.u16()?;
                let ttype = self.u16()?;
                MsgSlot { dtype, length: 0, scale: 0, ttype, blob_sub: sub }
            }
            // the zoned clocks: the dtype byte alone
            blr::DT_TIME_TZ | blr::DT_TIMESTAMP_TZ => {
                MsgSlot { dtype, length: 0, scale: 0, ttype: 0, blob_sub: 0 }
            }
            other => return Err(format!("message dtype {} unconverted", other)),
        })
    }

    /// A positional map: u16 count, then (u16 slot, value) pairs.
    fn map_pairs(&mut self) -> Result<Vec<(u16, Expr)>, String> {
        let n = self.u16()? as usize;
        let mut map = Vec::new();
        for _ in 0..n {
            let slot = self.u16()?;
            map.push((slot, self.expr()?));
        }
        Ok(map)
    }

    /// A window map: u16 count, then (u16 slot, item) - items are
    /// aggregate verbs, blr_agg_function names, or passthroughs.
    fn win_map(&mut self) -> Result<Vec<(u16, WinItem)>, String> {
        let mn = self.u16()? as usize;
        let mut map = Vec::new();
        for _ in 0..mn {
            let slot = self.u16()?;
            let item = match self.b.get(self.i) {
                Some(&blr::AGG_COUNT) => {
                    self.i += 1;
                    WinItem::Agg(blr::AGG_COUNT, None)
                }
                Some(&v @ (blr::AGG_MAX | blr::AGG_MIN | blr::AGG_TOTAL
                    | blr::AGG_AVERAGE | blr::AGG_COUNT2)) => {
                    self.i += 1;
                    WinItem::Agg(v, Some(self.expr()?))
                }
                Some(&blr::AGG_FUNCTION) => {
                    self.i += 1;
                    let name = self.counted_name()?;
                    let argc = self.u8()? as usize;
                    let mut args = Vec::new();
                    for _ in 0..argc {
                        args.push(self.expr()?);
                    }
                    WinItem::Fn(name, args)
                }
                _ => WinItem::Value(self.expr()?),
            };
            map.push((slot, item));
        }
        Ok(map)
    }

    /// A sort-key list: count byte + direction-tagged expressions.
    fn sort_keys(&mut self) -> Result<Vec<SortKey>, String> {
        let sn = self.u8()? as usize;
        let mut order = Vec::new();
        for _ in 0..sn {
            // (a window's NULLS placement: its frames and peers read these
            // keys - unconverted)
            let desc = match self.u8()? {
                blr::ASCENDING => false,
                blr::DESCENDING => true,
                other => return Err(format!("sort direction {} unconverted", other)),
            };
            order.push(SortKey { expr: self.expr()?, desc, nulls: None });
        }
        Ok(order)
    }

    /// A percentile's WITHIN GROUP ordering (slice 72): as [sort_keys]
    /// but a NULLS FIRST / LAST byte (B2/B4) parses and is IGNORED -
    /// NULLs drop out of the ordered set before it sorts, so the
    /// placement changes no answer (P72N). The hypothetical verbs
    /// must NOT use this (their NULL law reads the placement).
    fn sort_keys_ignoring_nulls(&mut self) -> Result<Vec<SortKey>, String> {
        let sn = self.u8()? as usize;
        let mut order = Vec::new();
        for _ in 0..sn {
            let mut d = self.u8()?;
            if d == 0xB2 || d == 0xB4 {
                d = self.u8()?;
            }
            let desc = match d {
                blr::ASCENDING => false,
                blr::DESCENDING => true,
                other => return Err(format!("sort direction {} unconverted", other)),
            };
            order.push(SortKey { expr: self.expr()?, desc, nulls: None });
        }
        Ok(order)
    }

    /// A hypothetical-set aggregate's WITHIN GROUP ordering (slice
    /// 73): as [sort_keys] but a NULLS FIRST / LAST byte (B2/B4) is
    /// KEPT - where a NULL key places against the hypothetical row is
    /// the placement's law ([hypo_cmp]).
    fn sort_keys_with_nulls(&mut self) -> Result<Vec<SortKey>, String> {
        let sn = self.u8()? as usize;
        let mut order = Vec::new();
        for _ in 0..sn {
            let mut d = self.u8()?;
            let nulls = match d {
                0xB2 => Some(true),
                0xB4 => Some(false),
                _ => None,
            };
            if nulls.is_some() {
                d = self.u8()?;
            }
            let desc = match d {
                blr::ASCENDING => false,
                blr::DESCENDING => true,
                other => return Err(format!("sort direction {} unconverted", other)),
            };
            order.push(SortKey { expr: self.expr()?, desc, nulls });
        }
        Ok(order)
    }

    /// One blr_rs_stream node: stream count, the sources (relations
    /// or NESTED rs_streams - chains left-nest), the optional
    /// join_type and ON boolean, its end.
    /// blr_relation3 after its verb: (name, context) for a relation in schema
    /// SYSTEM, or PUBLIC (a subroutine's body names its tables so); any other
    /// schema is unconverted.
    fn relation3(&mut self) -> Result<(String, u8), String> {
        let schema = self.counted_name()?;
        let package = self.counted_name()?;
        let name = self.counted_name()?;
        let _alias = self.counted_name()?;
        let context = self.u8()?;
        if !matches!(schema.as_str(), "SYSTEM" | "PUBLIC") || !package.is_empty() {
            return Err("relation3 outside schemas SYSTEM and PUBLIC unconverted".into());
        }
        Ok((name, context))
    }

    /// blr_procedure and its like, the verb taken.
    fn procedure(&mut self, verb: u8) -> Result<Stream, String> {
        let mut name = self.counted_name()?.trim_end().to_string();
        if matches!(verb, blr::PROCEDURE3 | blr::PROCEDURE4) {
            name = format!("{name}.{}", self.counted_name()?.trim_end());
        }
        if matches!(verb, blr::PROCEDURE2 | blr::PROCEDURE4) {
            self.counted_name()?;
        }
        let context = self.u8()?;
        let n = self.u16()?;
        let args = (0..n).map(|_| self.expr()).collect::<Result<_, _>>()?;
        self.streamed = true;
        Ok(Stream::Procedure { name, context, args })
    }

    /// blr_table_value_fun, its verb taken.
    fn series(&mut self) -> Result<Stream, String> {
        if self.u8()? != 2 {
            return Err("a table value function other than GENERATE_SERIES unconverted".into());
        }
        let context = self.u8()?;
        let _alias = self.counted_name()?;
        if self.u16()? != 3 {
            return Err("GENERATE_SERIES without its three arguments".into());
        }
        let args = Box::new([self.expr()?, self.expr()?, self.expr()?]);
        let (columns, dtype, scale) = (self.u16()?, self.u8()?, self.u8()? as i8);
        let _column = self.counted_name()?;
        if columns != 1 || !matches!(dtype, 16 | 26) || !(-38..=0).contains(&scale) {
            return Err("a series of another column unconverted".into());
        }
        self.series.push(context);
        Ok(Stream::Series { context, args, wide: dtype == 26, scale })
    }

    /// One of the streams that a join, or the FROM of an rse, lists.
    fn join_source(&mut self) -> Result<JoinSource, String> {
        Ok(match self.u8()? {
            blr::RELATION => {
                let name = self.counted_name()?;
                let context = self.u8()?;
                JoinSource::Rel(JoinStream { name, context })
            }
            blr::RELATION2 => {
                let name = self.counted_name()?;
                let _alias = self.counted_name()?;
                let context = self.u8()?;
                JoinSource::Rel(JoinStream { name, context })
            }
            blr::RELATION3 => {
                let (name, context) = self.relation3()?;
                JoinSource::Rel(JoinStream { name, context })
            }
            blr::RS_STREAM => JoinSource::Nested(Box::new(self.rs_stream()?)),
            blr::TABLE_VALUE_FUN => JoinSource::Nested(Box::new(self.series()?)),
            v @ (blr::PROCEDURE | blr::PROCEDURE2 | blr::PROCEDURE3 | blr::PROCEDURE4) => JoinSource::Nested(Box::new(self.procedure(v)?)),
            // a select of its own: a MERGE's source
            blr::RSE => {
                let rse = self.rse_body()?;
                JoinSource::Nested(Box::new(Stream::Derived(Box::new(rse))))
            }
            other => return Err(format!("join stream verb {} unconverted", other)),
        })
    }

    fn rs_stream(&mut self) -> Result<Stream, String> {
        let n = self.u8()? as usize;
        let mut streams = Vec::new();
        for _ in 0..n {
            streams.push(self.join_source()?);
        }
        let mut on = None;
        let mut kind = JoinKind::Inner;
        loop {
            match self.u8()? {
                blr::BOOLEAN => on = Some(self.boolean()?),
                blr::JOIN_TYPE => {
                    kind = match self.u8()? {
                        blr::LEFT => JoinKind::Left,
                        blr::RIGHT => JoinKind::Right,
                        blr::FULL => JoinKind::Full,
                        other => {
                            return Err(format!("join type {} unconverted", other))
                        }
                    };
                }
                blr::END => break,
                other => return Err(format!("join clause {} unconverted", other)),
            }
        }
        if kind != JoinKind::Inner && streams.len() != 2 {
            return Err("outer join over more than two streams unconverted".into());
        }
        Ok(Stream::Join { streams, kind, on })
    }

    fn expr(&mut self) -> Result<Expr, String> {
        match self.u8()? {
            blr::FIELD => {
                let ctx = self.u8()?;
                let name = self.counted_name()?;
                if self.series.contains(&ctx) {
                    return Ok(Expr::Fid(ctx, 0));
                }
                Ok(Expr::Field(ctx, name))
            }
            // (a field by the name it is written with: [Exec::field_entry])
            blr::DBKEY => Ok(Expr::Field(self.u8()?, DB_KEY.into())),
            blr::RECORD_VERSION2 => Ok(Expr::Field(self.u8()?, RECORD_VERSION.into())),
            blr::VARIABLE => Ok(Expr::Variable(self.u16()?)),
            blr::PARAMETER2 => {
                let msg = self.u8()?;
                let val = self.u16()?;
                let _null = self.u16()?;
                Ok(Expr::Parameter(msg, val))
            }
            blr::FID => {
                let ctx = self.u8()?;
                Ok(Expr::Fid(ctx, self.u16()?))
            }
            verb @ (blr::DEFAULT | blr::DEFAULT2) => {
                // (PUBLIC, which the compiler leaves unnamed)
                if verb == blr::DEFAULT2 && !self.counted_name()?.is_empty() {
                    return Err("the default of another schema's column unconverted".into());
                }
                // (the source interpreter reads no DEFAULT among values)
                self.ahead = true;
                Ok(Expr::ColumnDefault(self.counted_name()?, self.counted_name()?))
            }
            blr::NULL => Ok(Expr::Null),
            verb @ (blr::CURRENT_DATE | blr::CURRENT_TIME) => Ok(Expr::Clock(verb, 0)),
            verb @ blr::CURRENT_TIMESTAMP => Ok(Expr::Clock(verb, 3)),
            verb @ (blr::CURRENT_TIMESTAMP2 | blr::CURRENT_TIME2 | blr::LOCAL_TIMESTAMP | blr::LOCAL_TIME) => match self.u8()? {
                p @ 0..=3 => Ok(Expr::Clock(verb, p)),
                p => Err(format!("time precision {} unconverted", p)),
            },
            // INFO_TYPE_GDSCODE, _SQLCODE, _SQLSTATE: a literal, as every kind is
            blr::INTERNAL_INFO if matches!(self.b.get(self.i + 3), Some(3 | 4 | 7)) => match self.expr()? {
                Expr::Literal(Value::Int(kind @ (3 | 4 | 7))) => Ok(Expr::ErrInfo(kind as u8)),
                _ => Err("blr_internal_info of no literal unconverted".into()),
            },
            blr::INTERNAL_INFO => match self.expr()? {
                // InternalInfoNode: INFO_TYPE_ROWS_AFFECTED = 5
                Expr::Literal(Value::Int(5)) => Ok(Expr::RowCount),
                // INFO_TYPE_CONNECTION_ID, where the caller has told it
                Expr::Literal(Value::Int(1)) if CONNECTION.with(|c| c.get()).is_some() => Ok(Expr::Connection),
                // INFO_TYPE_TRIGGER_ACTION
                Expr::Literal(Value::Int(6)) if self.trigger => Ok(Expr::TriggerAction),
                _ => Err("blr_internal_info other than ROW_COUNT unconverted".into()),
            },
            blr::BOOL_AS_VALUE => Ok(Expr::BoolAsValue(Box::new(self.boolean()?))),
            blr::CAST => {
                let slot = self.msg_slot()?;
                Ok(Expr::Cast(slot, Box::new(self.expr()?)))
            }
            blr::AT_TZ => {
                let operand = Box::new(self.expr()?);
                let has_zone = self.u8()?;
                let zone = match has_zone {
                    0 => None,
                    1 => Some(Box::new(self.expr()?)),
                    _ => return Err(format!("at_tz flag {} unconverted", has_zone)),
                };
                Ok(Expr::AtTz(operand, zone))
            }
            blr::COALESCE => {
                let n = self.u8()? as usize;
                let mut ops = Vec::new();
                for _ in 0..n {
                    ops.push(self.expr()?);
                }
                Ok(Expr::Coalesce(ops))
            }
            blr::GEN_ID => {
                self.uses_generators = true;
                let name = self.counted_name()?;
                Ok(Expr::GenId(name, Some(Box::new(self.expr()?))))
            }
            blr::GEN_ID2 => {
                self.uses_generators = true;
                Ok(Expr::GenId(self.counted_name()?, None))
            }
            blr::UPCASE => Ok(Expr::CaseMap(true, Box::new(self.expr()?))),
            blr::LOWCASE => Ok(Expr::CaseMap(false, Box::new(self.expr()?))),
            blr::STRLEN => {
                let kind = self.u8()?;
                Ok(Expr::StrLen(kind, Box::new(self.expr()?)))
            }
            blr::SUBSTRING => Ok(Expr::Substr(
                Box::new(self.expr()?),
                Box::new(self.expr()?),
                Box::new(self.expr()?),
            )),
            blr::TRIM => {
                let wher = self.u8()?;
                let spec = self.u8()?;
                if spec != 0 {
                    return Err("TRIM by character unconverted".into());
                }
                Ok(Expr::Trim(wher, Box::new(self.expr()?)))
            }
            blr::DECODE => {
                let operand = Box::new(self.expr()?);
                let n = self.u8()? as usize;
                let mut conds = Vec::new();
                for _ in 0..n {
                    conds.push(self.expr()?);
                }
                let m = self.u8()? as usize;
                let mut results = Vec::new();
                for _ in 0..m {
                    results.push(self.expr()?);
                }
                Ok(Expr::Decode(operand, conds, results))
            }
            blr::VALUE_IF => Ok(Expr::ValueIf(
                Box::new(self.boolean()?),
                Box::new(self.expr()?),
                Box::new(self.expr()?),
            )),
            blr::VIA => {
                let rse = self.rse_entry()?;
                let value = Box::new(self.expr()?);
                let els = Box::new(self.expr()?);
                Ok(Expr::Via(Box::new(rse), value, els))
            }
            blr::DERIVED_EXPR => {
                let n = self.u8()? as usize;
                let streams = (0..n).map(|_| self.u8()).collect::<Result<Vec<u8>, _>>()?;
                Ok(match self.expr()? {
                    column @ (Expr::Field(..) | Expr::Fid(..) | Expr::Null) => column,
                    value => Expr::Derived(streams, Box::new(value)),
                })
            }
            v @ (blr::ADD | blr::SUBTRACT | blr::MULTIPLY | blr::DIVIDE
            | blr::CONCATENATE) => Ok(Expr::Arith(
                v,
                Box::new(self.expr()?),
                Box::new(self.expr()?),
            )),
            blr::NEGATE => Ok(Expr::Negate(Box::new(self.expr()?))),
            blr::LITERAL => {
                let s = self.msg_slot()?;
                // a BINARY literal (`x'4100'`) keeps its set, so that what it
                // meets is compared with the zero fill ([Exec::is_octets])
                let octets = (s.dtype == blr::DT_TEXT2 && s.ttype == 1 && s.length > 0).then(|| s.clone());
                let literal = Expr::Literal(match s.dtype {
                    blr::DT_SHORT => {
                        let v = self.u16()? as i16;
                        scaled(v as i64, s.scale)
                    }
                    blr::DT_LONG => {
                        let mut raw = [0u8; 4];
                        for byte in raw.iter_mut() {
                            *byte = self.u8()?;
                        }
                        scaled(i32::from_le_bytes(raw) as i64, s.scale)
                    }
                    blr::DT_INT64 => {
                        let mut raw = [0u8; 8];
                        for byte in raw.iter_mut() {
                            *byte = self.u8()?;
                        }
                        scaled(i64::from_le_bytes(raw), s.scale)
                    }
                    blr::DT_TEXT | blr::DT_VARYING | blr::DT_TEXT2
                    | blr::DT_VARYING2 => {
                        let n = s.length as usize;
                        let bytes = self
                            .b
                            .get(self.i..self.i + n)
                            .ok_or("literal ends early")?
                            .to_vec();
                        self.i += n;
                        Value::Text(
                            String::from_utf8(bytes)
                                .map_err(|_| "literal not utf8")?,
                        )
                    }
                    blr::DT_BOOL => Value::Bool(self.u8()? != 0),
                    // the temporal literals: the MJD day, 1/10000 s ticks
                    blr::DT_SQL_DATE => {
                        let b = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        Value::Date(i32::from_le_bytes(b))
                    }
                    blr::DT_SQL_TIME => {
                        let b = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        Value::Time(u32::from_le_bytes(b))
                    }
                    blr::DT_TIMESTAMP => {
                        let d = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        let t = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        Value::Timestamp(i32::from_le_bytes(d), u32::from_le_bytes(t))
                    }
                    // the zoned temporal literals (slice 70): the UTC
                    // instant plus the zone id, bit for bit as the
                    // compiler stored them (a TIMESTAMP's time reads
                    // SIGNED - year 1 +14:00 keeps a negative time)
                    blr::DT_TIME_TZ => {
                        let t = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        let z = [self.u8()?, self.u8()?];
                        Value::TimeTz(u32::from_le_bytes(t), u16::from_le_bytes(z))
                    }
                    blr::DT_TIMESTAMP_TZ => {
                        let d = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        let t = [self.u8()?, self.u8()?, self.u8()?, self.u8()?];
                        let z = [self.u8()?, self.u8()?];
                        Value::TimestampTz(
                            i32::from_le_bytes(d),
                            u32::from_le_bytes(t),
                            u16::from_le_bytes(z),
                        )
                    }
                    // blr_double: a COUNTED STRING, the literal's source text
                    // (dsql emits `1e0` / `0.1e0` spelled as written) - read
                    // as the engine's IEEE conversion of the decimal text
                    27 => {
                        let n = self.u16()? as usize;
                        let bytes = self.b.get(self.i..self.i + n).ok_or("literal ends early")?.to_vec();
                        self.i += n;
                        let text = String::from_utf8(bytes).map_err(|_| "literal not utf8")?;
                        Value::Double(fire_crab_ods::decfloat::cvt_text_to_double(&text).flatten().ok_or_else(|| format!("a double literal {:?} unconverted", text))?)
                    }
                    other => return Err(format!("literal dtype {} unconverted", other)),
                });
                Ok(match octets {
                    Some(slot) => Expr::Cast(slot, Box::new(literal)),
                    None => literal,
                })
            }
            blr::FUNCTION => {
                // blr_function: a PLAIN (non-packaged) user function -
                // counted name, an argument COUNT BYTE, then the arguments.
                // No package: an empty package string resolves the plain
                // function, the same slot a bare sibling name would take.
                let name = self.counted_name()?;
                let argc = self.u8()? as usize;
                let mut args = Vec::with_capacity(argc);
                for _ in 0..argc {
                    args.push(self.expr()?);
                }
                Ok(Expr::Function(String::new(), name, args))
            }
            // blr_subfunc: the same from inside a nested routine
            208 => {
                let name = self.counted_name()?;
                let mut args = Vec::new();
                for _ in 0..self.u8()? {
                    args.push(self.expr()?);
                }
                Ok(Expr::SubFunction(name, args))
            }
            224 => {
                let name = self.sub_routine_id()?;
                let mut args = Vec::new();
                loop {
                    match self.u8()? {
                        blr::END => break,
                        3 => {
                            for _ in 0..self.u16()? {
                                args.push(self.expr()?);
                            }
                        }
                        other => return Err(format!("blr_invoke_function clause {} unconverted", other)),
                    }
                }
                Ok(Expr::SubFunction(name, args))
            }
            blr::FUNCTION2 => {
                // blr_function2: counted package + counted name, an argument
                // COUNT BYTE, then that many argument expressions
                let pkg = self.counted_name()?;
                let name = self.counted_name()?;
                let argc = self.u8()? as usize;
                let mut args = Vec::with_capacity(argc);
                for _ in 0..argc {
                    args.push(self.expr()?);
                }
                Ok(Expr::Function(pkg, name, args))
            }
            159 => {
                // blr_extract: the part's code, then the temporal. Carried
                // as a system function of two arguments, the part a literal
                let part = self.u8()?;
                if !matches!(part, 0..=9 | 13) {
                    return Err("EXTRACT of a time zone part unconverted".into());
                }
                let arg = self.expr()?;
                Ok(Expr::SysFn("EXTRACT".into(), vec![Expr::Literal(Value::Int(part as i64)), arg]))
            }
            186 => {
                // blr_sys_function: counted name, counted arguments
                let name = self.counted_name()?;
                let n = self.u8()? as usize;
                let mut args = Vec::with_capacity(n);
                for _ in 0..n {
                    args.push(self.expr()?);
                }
                Ok(Expr::SysFn(name, args))
            }
            other => Err(format!("value verb {} unconverted", other)),
        }
    }

    fn boolean(&mut self) -> Result<Bool, String> {
        let verb = self.u8()?;
        Ok(match verb {
            blr::EQL | blr::NEQ | blr::GTR | blr::GEQ | blr::LSS | blr::LEQ | blr::EQUIV => {
                Bool::Cmp(verb, self.expr()?, self.expr()?)
            }
            blr::AND => Bool::And(Box::new(self.boolean()?), Box::new(self.boolean()?)),
            blr::OR => Bool::Or(Box::new(self.boolean()?), Box::new(self.boolean()?)),
            blr::NOT => Bool::Not(Box::new(self.boolean()?)),
            // (of a record: a MERGE's test for a source nothing matched)
            blr::MISSING if self.b.get(self.i) == Some(&blr::DBKEY) => {
                self.i += 1;
                Bool::NoRecord(self.u8()?)
            }
            blr::MISSING => Bool::Missing(self.expr()?),
            blr::IN_LIST => {
                let v = self.expr()?;
                let n = self.u16()? as usize;
                let mut list = Vec::new();
                for _ in 0..n {
                    list.push(self.expr()?);
                }
                Bool::InList(v, list)
            }
            blr::BETWEEN => Bool::Between(self.expr()?, self.expr()?, self.expr()?),
            blr::LIKE => Bool::Like(self.expr()?, self.expr()?),
            blr::STARTING => Bool::Starting(self.expr()?, self.expr()?),
            blr::ANY => Bool::Any(Box::new(self.rse_entry()?)),
            blr::UNIQUE => Bool::UniqueRse(Box::new(self.rse_entry()?)),
            v @ (blr::ANSI_ANY | blr::ANSI_ALL) => {
                if self.u8()? != blr::RSE {
                    return Err("quantified predicate without an rse".into());
                }
                Bool::Quantified {
                    all: v == blr::ANSI_ALL,
                    rse: Box::new(self.rse_body()?),
                }
            }
            other => return Err(format!("boolean verb {} unconverted", other)),
        })
    }

    /// A blr_for's source: `[blr_singular] blr_rse <body>`.
    fn rse_entry(&mut self) -> Result<Rse, String> {
        let singular = if self.b.get(self.i) == Some(&blr::SINGULAR) {
            self.i += 1;
            true
        } else {
            false
        };
        if self.u8()? != blr::RSE {
            return Err("for source is not blr_rse - unconverted".into());
        }
        let mut rse = self.rse_body()?;
        rse.singular = singular;
        Ok(rse)
    }

    /// The rse proper: stream count onward (the tag already consumed).
    fn rse_body(&mut self) -> Result<Rse, String> {
        self.rses += 1;
        let streams = self.u8()?;
        // `FROM A, B`: an inner join, whose condition the WHERE holds
        let listed = streams > 1;
        let stream = if listed {
            let streams = (0..streams).map(|_| self.join_source()).collect::<Result<_, _>>()?;
            Stream::Join { streams, kind: JoinKind::Inner, on: None }
        } else if streams == 0 {
            return Err("an rse of no stream unconverted".into());
        } else {
            match self.u8()? {
            blr::RELATION => {
                let name = self.counted_name()?;
                let context = self.u8()?;
                Stream::Relation { name, context }
            }
            blr::RELATION2 => {
                let name = self.counted_name()?;
                let _alias = self.counted_name()?;
                let context = self.u8()?;
                Stream::Relation { name, context }
            }
            blr::RELATION3 => {
                let (name, context) = self.relation3()?;
                Stream::Relation { name, context }
            }
            blr::RS_STREAM => self.rs_stream()?,
            blr::TABLE_VALUE_FUN => self.series()?,
            v @ (blr::PROCEDURE | blr::PROCEDURE2 | blr::PROCEDURE3 | blr::PROCEDURE4) => self.procedure(v)?,
            blr::RSE => {
                // a derived table: an rse standing in the stream slot
                Stream::Derived(Box::new(self.rse_body()?))
            }
            blr::WINDOW => {
                if self.u8()? != blr::RSE {
                    return Err("window source is not an rse".into());
                }
                let source = Box::new(self.rse_body()?);
                let n = self.u8()? as usize;
                let mut windows = Vec::new();
                for _ in 0..n {
                    match self.u8()? {
                        // the v3 window: ctx, partition keys + remap
                        // fids, sort, map - no frame
                        blr::PARTITION_BY => {
                            let context = self.u8()?;
                            let pn = self.u8()? as usize;
                            let mut partition = Vec::new();
                            for _ in 0..pn {
                                partition.push(self.expr()?);
                            }
                            for _ in 0..pn {
                                let _ = self.expr()?; // remap fids
                            }
                            if self.u8()? != blr::SORT {
                                return Err("window without a sort clause unconverted".into());
                            }
                            let order = self.sort_keys()?;
                            if self.u8()? != blr::MAP {
                                return Err("window without blr_map unconverted".into());
                            }
                            let map = self.win_map()?;
                            windows.push(Win {
                                context,
                                partition,
                                order,
                                map,
                                frame: None,
                            });
                        }
                        // the v4 framed window: subcoded clauses with
                        // its OWN blr_end
                        blr::WINDOW_WIN => {
                            let context = self.u8()?;
                            let mut partition = Vec::new();
                            let mut order = Vec::new();
                            let mut map = Vec::new();
                            let mut unit = 0u8;
                            let mut start: Option<FrameBound> = None;
                            let mut end: Option<FrameBound> = None;
                            loop {
                                match self.u8()? {
                                    blr::WW_PARTITION => {
                                        let pn = self.u8()? as usize;
                                        for _ in 0..pn {
                                            partition.push(self.expr()?);
                                        }
                                        for _ in 0..pn {
                                            let _ = self.expr()?;
                                        }
                                    }
                                    blr::WW_ORDER => order = self.sort_keys()?,
                                    blr::WW_MAP => map = self.win_map()?,
                                    blr::WW_EXTENT_UNIT => unit = self.u8()?,
                                    blr::WW_FRAME_BOUND => {
                                        let which = self.u8()?;
                                        let kind = self.u8()?;
                                        let b = FrameBound { kind, value: None };
                                        if which == 1 {
                                            start = Some(b);
                                        } else {
                                            end = Some(b);
                                        }
                                    }
                                    blr::WW_FRAME_VALUE => {
                                        let which = self.u8()?;
                                        let v = self.expr()?;
                                        let slot = if which == 1 { &mut start } else { &mut end };
                                        match slot {
                                            Some(b) => b.value = Some(v),
                                            None => {
                                                return Err(
                                                    "frame value before its bound".into()
                                                )
                                            }
                                        }
                                    }
                                    blr::END => break,
                                    other => {
                                        return Err(format!(
                                            "window subcode {} unconverted",
                                            other
                                        ))
                                    }
                                }
                            }
                            let start = start.ok_or("framed window without a start bound")?;
                            // a single bound implies CURRENT ROW as
                            // the second (the dsql-probed law)
                            let end = end.unwrap_or(FrameBound { kind: 2, value: None });
                            windows.push(Win {
                                context,
                                partition,
                                order,
                                map,
                                frame: Some(Frame { unit, start, end }),
                            });
                        }
                        other => {
                            return Err(format!("window verb {} unconverted", other))
                        }
                    }
                }
                // the outer rse's own clauses follow the window list -
                // FIRST / SKIP, the statement's sort, a DISTINCT project -
                // and its END closes it (dsql: measured on 2196)
                Stream::Window { source, windows }
            }
            blr::RECURSE => {
                let context = self.u8()?;
                let _secondary = self.u8()?;
                let branches = self.u8()?;
                if branches != 2 {
                    return Err("recursion with other than two branches unconverted".into());
                }
                if self.u8()? != blr::RSE {
                    return Err("recursion anchor is not an rse".into());
                }
                let anchor = Box::new(self.rse_body()?);
                if self.u8()? != blr::MAP {
                    return Err("recursion anchor without a map".into());
                }
                let anchor_map = self.map_pairs()?;
                if self.u8()? != blr::RSE {
                    return Err("recursive branch is not an rse".into());
                }
                let streams = self.u8()?;
                if streams != 0 {
                    return Err("recursive branch with streams unconverted".into());
                }
                let mut rec_boolean = None;
                let mut rec_first = None;
                let mut rec_skip = None;
                loop {
                    match self.u8()? {
                        blr::BOOLEAN => rec_boolean = Some(self.boolean()?),
                        blr::FIRST => rec_first = Some(self.expr()?),
                        blr::SKIP => rec_skip = Some(self.expr()?),
                        blr::END => break,
                        other => {
                            return Err(format!(
                                "recursive-branch clause {} unconverted",
                                other
                            ))
                        }
                    }
                }
                if self.u8()? != blr::MAP {
                    return Err("recursive branch without a map".into());
                }
                let rec_map = self.map_pairs()?;
                // the WRAPPER rse's end closes the recursion (the
                // outer rse's own end follows, for its caller) - the
                // recursion tower is TWO rses deep, unlike the union
                if self.u8()? != blr::END {
                    return Err("recursion does not close with blr_end".into());
                }
                return Ok(Rse {
                    stream: Stream::Recurse {
                        context,
                        anchor,
                        anchor_map,
                        rec_boolean,
                        rec_map,
                        rec_first,
                        rec_skip,
                    },
                    boolean: None,
                    sort: Vec::new(),
                    first: None,
                    skip: None,
                    project: Vec::new(),
                    plan_indices: Vec::new(),
                    singular: false,
                    lock: false,
                });
            }
            blr::UNION => {
                let context = self.u8()?;
                let n = self.u8()? as usize;
                let mut branches = Vec::new();
                for _ in 0..n {
                    if self.u8()? != blr::RSE {
                        return Err("union branch is not an rse".into());
                    }
                    let rse = self.rse_body()?;
                    if self.u8()? != blr::MAP {
                        return Err("union branch without blr_map".into());
                    }
                    let cnt = self.u16()? as usize;
                    let mut map = Vec::new();
                    for _ in 0..cnt {
                        let slot = self.u16()?;
                        map.push((slot, self.expr()?));
                    }
                    branches.push((rse, map));
                }
                // no terminator of its own - the branch count bounds
                // the union; the next end belongs to the OUTER rse
                Stream::Union { context, branches }
            }
            blr::AGGREGATE => {
                let context = self.u8()?;
                if self.u8()? != blr::RSE {
                    return Err("aggregate source is not an rse".into());
                }
                let source = Box::new(self.rse_body()?);
                if self.u8()? != blr::GROUP_BY {
                    return Err("aggregate without blr_group_by".into());
                }
                let n = self.u8()? as usize;
                let mut group_by = Vec::new();
                for _ in 0..n {
                    group_by.push(self.expr()?);
                }
                if self.u8()? != blr::MAP {
                    return Err("aggregate without blr_map".into());
                }
                let n = self.u16()? as usize;
                let mut map = Vec::new();
                for _ in 0..n {
                    let slot = self.u16()?;
                    let item = match self.b.get(self.i) {
                        Some(&blr::AGG_COUNT) => {
                            self.i += 1;
                            MapItem::Agg(blr::AGG_COUNT, None)
                        }
                        Some(&v @ (blr::AGG_MAX | blr::AGG_MIN | blr::AGG_TOTAL
                            | blr::AGG_AVERAGE | blr::AGG_COUNT2 | blr::AGG_COUNT_DISTINCT)) => {
                            self.i += 1;
                            MapItem::Agg(v, Some(self.expr()?))
                        }
                        Some(&blr::AGG_FUNCTION) => {
                            self.i += 1;
                            let name = self.counted_name()?;
                            let argc = self.u8()? as usize;
                            // slice 72: the ordered-set percentiles - the
                            // fraction and the key, then the WITHIN GROUP
                            // ordering (EB, as LIST's). Anything else (the
                            // statistical verbs, the hypothetical-set ones)
                            // keeps the old shape check
                            if matches!(name.as_str(), "PERCENTILE_CONT" | "PERCENTILE_DISC") {
                                if argc != 2 {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                let mut args = Vec::with_capacity(2);
                                for _ in 0..2 {
                                    args.push(self.expr()?);
                                }
                                if self.b.get(self.i) != Some(&0xEB) {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                self.i += 1;
                                let order = self.sort_keys_ignoring_nulls()?;
                                if order.len() != 1 {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                MapItem::Hypo { name, args, order }
                            } else if name.strip_suffix("_AGG").is_some_and(is_hypo_verb) {
                                // slice 73: the hypothetical-set verbs
                                // (stored as RANK_AGG .. CUME_DIST_AGG,
                                // kept here under their SQL names) - one
                                // direct argument per WITHIN GROUP key,
                                // the keys with their placement
                                let name = name.trim_end_matches("_AGG").to_string();
                                if argc == 0 {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                let mut args = Vec::with_capacity(argc);
                                for _ in 0..argc {
                                    args.push(self.expr()?);
                                }
                                if self.b.get(self.i) != Some(&0xEB) {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                self.i += 1;
                                let order = self.sort_keys_with_nulls()?;
                                if order.len() != argc {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                MapItem::Hypo { name, args, order }
                            } else {
                                if stat_kind(&name).map(|(_, a)| a) != Some(argc) {
                                    return Err(format!("aggregate function {} unconverted", name));
                                }
                                let mut args = Vec::with_capacity(argc);
                                for _ in 0..argc {
                                    args.push(self.expr()?);
                                }
                                MapItem::Fn(name, args)
                            }
                        }
                        Some(&(v @ (0xAA | 0xAB))) => {
                            self.i += 1;
                            let value = self.expr()?;
                            let delim = self.expr()?;
                            let order = if self.b.get(self.i) == Some(&0xEB) {
                                self.i += 1;
                                self.sort_keys()?
                            } else {
                                Vec::new()
                            };
                            MapItem::List { distinct: v == 0xAB, value, delim, order }
                        }
                        _ => MapItem::Value(self.expr()?),
                    };
                    map.push((slot, item));
                }
                Stream::Aggregate(Aggregate { context, source, group_by, map })
            }
            other => return Err(format!("stream verb {} unconverted", other)),
            }
        };
        let mut boolean = None;
        let mut sort = Vec::new();
        let mut first = None;
        let mut skip = None;
        let mut project = Vec::new();
        let mut plan_indices = Vec::new();
        let mut lock = false;
        loop {
            match self.u8()? {
                blr::BOOLEAN => boolean = Some(self.boolean()?),
                // (a request that may not write may not lock either: the
                // read-only parse refuses, and the writing route takes it)
                blr::WRITELOCK if self.allow_writes => {
                    lock = true;
                    self.writes = true;
                }
                blr::FIRST => first = Some(self.expr()?),
                blr::SKIP => skip = Some(self.expr()?),
                blr::PROJECT => {
                    let n = self.u8()? as usize;
                    for _ in 0..n {
                        project.push(self.expr()?);
                    }
                }
                blr::PLAN => {
                    // blr_retrieve { the stream re-emitted, then
                    // blr_sequential or blr_indices + counted names }
                    if self.u8()? != blr::RETRIEVE {
                        return Err("plan clause without blr_retrieve unconverted".into());
                    }
                    match self.u8()? {
                        blr::RELATION => {
                            let _name = self.counted_name()?;
                            let _ctx = self.u8()?;
                        }
                        blr::RELATION2 => {
                            let _name = self.counted_name()?;
                            let _alias = self.counted_name()?;
                            let _ctx = self.u8()?;
                        }
                        blr::RELATION3 => {
                            let _ = self.relation3()?;
                        }
                        other => {
                            return Err(format!("plan stream verb {} unconverted", other))
                        }
                    }
                    match self.u8()? {
                        blr::SEQUENTIAL => {}
                        blr::INDICES => {
                            let n = self.u8()? as usize;
                            for _ in 0..n {
                                plan_indices.push(self.counted_name()?);
                            }
                        }
                        other => {
                            return Err(format!("plan access {} unconverted", other))
                        }
                    }
                }
                blr::SORT => {
                    let n = self.u8()? as usize;
                    for _ in 0..n {
                        let mut d = self.u8()?;
                        let nulls = match d {
                            0xB2 => Some(true),  // blr_nullsfirst
                            0xB4 => Some(false), // blr_nullslast
                            _ => None,
                        };
                        if nulls.is_some() {
                            d = self.u8()?;
                        }
                        let desc = match d {
                            blr::ASCENDING => false,
                            blr::DESCENDING => true,
                            other => {
                                return Err(format!("sort direction {} unconverted", other))
                            }
                        };
                        sort.push(SortKey { expr: self.expr()?, desc, nulls });
                    }
                }
                blr::END => break,
                other => return Err(format!("rse clause {} unconverted", other)),
            }
        }
        let mut stream = stream;
        if let (true, Stream::Join { on, .. }) = (listed, &mut stream) {
            // (a subquery stays with the filter, over the rows that joined)
            let mut all = Vec::new();
            conjuncts_of(boolean.as_ref(), &mut all);
            let (late, joining): (Vec<&Bool>, Vec<&Bool>) = all.into_iter().partition(|b| format!("{b:?}").contains("Rse {"));
            let and = |bs: Vec<&Bool>| bs.into_iter().cloned().reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
            (*on, boolean) = (and(joining), and(late));
        }
        Ok(Rse {
            stream,
            boolean,
            sort,
            first,
            skip,
            project,
            plan_indices,
            singular: false,
            lock,
        })
    }

    fn stmt(&mut self) -> Result<Stmt, String> {
        // (a stored body may be the engine's, which has no such limit)
        if self.open.len() > 2100 {
            return Err("statements nested this deep - unconverted".into());
        }
        let my = self.order.len();
        self.order.push((self.i as u32, None));
        self.open.push(my);
        let s = self.stmt_inner()?;
        self.open.pop();
        if let Some(entry) = self.order.get_mut(my) {
            entry.1 = Some(std::mem::discriminant(&s));
        }
        Ok(s)
    }

    /// The statements parsed under the one open now and NOT kept as
    /// statements (the assignments of a store or a modify, which become
    /// its `sets`): forgotten, so that `order` stays the tree's.
    fn forget_under(&mut self, entry: usize) {
        self.order.truncate(entry + 1);
    }

    /// What an assignment, or a call's output, is stored into.
    fn target(&mut self) -> Result<Target, String> {
        Ok(match self.u8()? {
            blr::VARIABLE => Target::Variable(self.u16()?),
            blr::PARAMETER => {
                let m = self.u8()?;
                Target::Parameter(m, self.u16()?)
            }
            blr::PARAMETER2 => {
                let m = self.u8()?;
                let v = self.u16()?;
                let f = self.u16()?;
                Target::Parameter2(m, v, f)
            }
            blr::FIELD => {
                let ctx = self.u8()?;
                let name = self.counted_name()?;
                if self.field_target != Some(ctx) && !(self.trigger && ctx == 1) {
                    return Err("assignment to a field outside a blr_modify - unconverted".into());
                }
                Target::Field(ctx, name)
            }
            other => return Err(format!("assign target {} unconverted", other)),
        })
    }

    /// `blr_invoke_function_id` / `blr_invsel_procedure_id` (both 1) of a
    /// nested routine: blr_..._id_sub, its name. A call of anything else
    /// through these verbs is not read.
    fn sub_routine_id(&mut self) -> Result<String, String> {
        if self.u8()? != 1 || self.u8()? != 4 || self.u8()? != 3 {
            return Err("a call that names no nested routine - unconverted".into());
        }
        let name = self.counted_name()?;
        if self.u8()? != blr::END {
            return Err("a call that names more than a nested routine - unconverted".into());
        }
        Ok(name)
    }

    /// blr_subproc_decl / blr_subfunc_decl (DeclareSubFuncNode::parse):
    /// the name, the kind, flags, the parameters' names, then the body's
    /// own BLR, counted.
    fn sub_routine(&mut self, function: bool) -> Result<SubRoutine, String> {
        let name = self.counted_name()?;
        if self.u8()? != 0 {
            return Err("a nested routine that is not PSQL".into());
        }
        if self.u8()? > 1 {
            return Err("a nested aggregate function - unconverted".into());
        }
        let mut defaults = Vec::new();
        for inputs in [true, false] {
            for _ in 0..self.u16()? {
                self.counted_name()?;
                let default = if self.u8()? != 0 { Some(self.expr()?) } else { None };
                if inputs {
                    defaults.push(default);
                }
            }
        }
        let len = self.u16()? as usize | (self.u16()? as usize) << 16;
        let body = self.b.get(self.i..self.i + len).ok_or("a nested routine ends early")?;
        self.i += len;
        let request = parse_as(body, self.allow_writes)?;
        if !request.subs.is_empty() {
            return Err("a routine nested in a nested one".into());
        }
        self.uses_generators |= request.uses_generators;
        self.writes |= request.writes;
        self.calls.extend(request.calls.iter().cloned());
        self.streamed |= request.streamed;
        Ok(SubRoutine { name, function, request, defaults })
    }

    /// The statements that hold others are read by functions of their own:
    /// each level of a body costs the frame of one, not of the reader of
    /// every other verb ([Exec]'s server ended on a stack overflow at 511
    /// BEGIN .. END, which the engine takes).
    fn stmt_inner(&mut self) -> Result<Stmt, String> {
        match self.u8()? {
            blr::BEGIN => self.block(),
            blr::LABEL => self.labelled(),
            blr::BLOCK => self.handled(),
            blr::IF_STMT => self.conditional(),
            verb => self.other_stmt(verb),
        }
    }

    #[inline(never)]
    fn block(&mut self) -> Result<Stmt, String> {
            let mut list = Vec::new();
            loop {
                if self.b.get(self.i) == Some(&blr::END) {
                    self.i += 1;
                    break;
                }
                list.push(self.stmt()?);
            }
            Ok(Stmt::Begin(list))
    }

    #[inline(never)]
    fn labelled(&mut self) -> Result<Stmt, String> {
            let n = self.u8()?;
            // a label immediately wrapping a blr_loop names the loop -
            // fold them so leave/continue for this label resolve here
            if self.b.get(self.i) == Some(&blr::LOOP) {
                self.i += 1;
                Ok(Stmt::Loop(n, Box::new(self.stmt()?)))
            } else if self.b.get(self.i) == Some(&blr::FOR) {
                self.i += 1;
                let rse = self.rse_entry()?;
                self.loop_over(Some(n), rse)
            } else if self.b.get(self.i) == Some(&blr::FOR_RANGE) {
                // (the debug blob places the loop at this verb, not
                // at its label - ForRangeNode::genBlr)
                let at = self.i as u32;
                if let Some(entry) = self.open.last().copied().and_then(|my| self.order.get_mut(my)) {
                    entry.0 = at;
                }
                self.i += 1;
                self.for_range(Some(n))
            } else {
                Ok(Stmt::Label(n, Box::new(self.stmt()?)))
            }
    }

    #[inline(never)]
    fn handled(&mut self) -> Result<Stmt, String> {
            // BlockNode::parse: the action, then handlers to blr_end
            let action = Box::new(self.stmt()?);
            let mut handlers = Vec::new();
            loop {
                if self.b.get(self.i) == Some(&blr::END) {
                    self.i += 1;
                    break;
                }
                if self.u8()? != blr::ERROR_HANDLER {
                    return Err("a blr_block handler that is not blr_error_handler - unconverted".into());
                }
                // ErrorHandlerNode::parse: a count of conditions, then
                // the handler's statement
                let n = self.u16()?;
                let mut conditions = Vec::new();
                for _ in 0..n {
                    match self.u8()? {
                        blr::DEFAULT_CODE => conditions.push(Condition::Any),
                        blr::EXCEPTION2 => {
                            if !self.counted_name()?.is_empty() {
                                return Err("a handler of another schema's exception unconverted".into());
                            }
                            conditions.push(Condition::Exception(self.counted_name()?));
                        }
                        blr::GDS_CODE => conditions.push(Condition::Gds(self.counted_name()?)),
                        1 => conditions.push(Condition::Sql(self.u16()? as i16)),
                        8 => conditions.push(Condition::State(self.counted_name()?)),
                        other => return Err(format!("error handler condition {} unconverted", other)),
                    }
                }
                handlers.push((conditions, self.stmt()?));
            }
            Ok(Stmt::Block(action, handlers))
    }

    #[inline(never)]
    fn conditional(&mut self) -> Result<Stmt, String> {
            let cond = self.boolean()?;
            self.upsert = matches!(&cond, Bool::Cmp(blr::EQL, Expr::RowCount, Expr::Literal(Value::Int(0))));
            let then = self.stmt();
            self.upsert = false;
            let then = Box::new(then?);
            // a missing ELSE is a bare blr_end byte in the else slot
            let els = if self.b.get(self.i) == Some(&blr::END) {
                self.i += 1;
                None
            } else {
                Some(Box::new(self.stmt()?))
            };
            Ok(Stmt::If(cond, then, els))
    }

    #[inline(never)]
    fn other_stmt(&mut self, verb: u8) -> Result<Stmt, String> {
        match verb {
            blr::CONTINUE_LOOP => Ok(Stmt::Continue(self.u8()?)),
            blr::FOR_RANGE => self.for_range(None),
            // `.. WHERE CURRENT OF`: the record a loop around it stands on
            verb @ (blr::MODIFY | blr::MODIFY2 | blr::ERASE) if self.allow_writes && self.field_target.is_none() => {
                let context = self.b.get(self.i).copied().ok_or("BLR ended")?;
                let relation = self
                    .loops
                    .iter()
                    .rfind(|l| l.0 == context)
                    .map(|l| l.1.clone())
                    // (or a declared cursor's)
                    .or_else(|| {
                        self.cursors.iter().find_map(|(_, _, rse, _)| match &rse.stream {
                            Stream::Relation { name, context: c } if *c == context && rse.project.is_empty() => Some(name.clone()),
                            _ => None,
                        })
                    })
                    .ok_or("a positioned write outside a loop over its relation unconverted")?;
                let under = *self.open.last().ok_or("no open statement")?;
                let s = self.write_statement(verb, relation, context, under)?;
                self.writes = true;
                Ok(if self.merging { s } else { Stmt::Positioned(Box::new(s)) })
            }
            // blr_dcl_cursor: kept for the OPENs, no statement itself
            166 if !self.trigger => {
                let number = self.u16()?;
                // blr_scrollable
                let scrolls = self.b.get(self.i) == Some(&109);
                self.i += scrolls as usize;
                let rse = self.rse_entry()?;
                if rse.lock && (scrolls || !matches!(rse.stream, Stream::Relation { .. })) {
                    return Err("such a cursor WITH LOCK unconverted".into());
                }
                let mut columns = Vec::new();
                for _ in 0..self.u16()? {
                    columns.push(Stmt::Assign(self.expr()?, Target::Variable(0)));
                }
                self.cursors.push((number, scrolls, rse, columns));
                Ok(Stmt::Begin(Vec::new()))
            }
            // blr_cursor_stmt
            167 if !self.trigger => {
                let (op, number) = (self.u8()?, self.u16()?);
                match op {
                    0 => {
                        let (_, scrolls, rse, columns) = self.cursors.iter().find(|c| c.0 == number).cloned().ok_or("OPEN of a cursor not declared")?;
                        Ok(Stmt::Open(number, scrolls, Box::new(rse), Box::new(Stmt::Begin(columns))))
                    }
                    1 => Ok(Stmt::Close(number)),
                    // (3, blr_cursor_fetch_scroll: which way, and how far)
                    2 | 3 => {
                        let way = if op == 3 { {
                            let way = self.u8()?;
                            let scrolls = self.cursors.iter().any(|c| c.0 == number && c.1);
                            Some((way, scrolls, Box::new(self.expr()?)))
                        } } else { None };
                        let into = self.stmt()?;
                        if let Some(&me) = self.open.last() {
                            self.forget_under(me);
                        }
                        let Stmt::Begin(list) = into else { return Err("a FETCH without its assignments unconverted".into()) };
                        if !list.iter().all(|s| matches!(s, Stmt::Assign(..))) {
                            return Err("a FETCH with more than assignments unconverted".into());
                        }
                        Ok(Stmt::Fetch(number, way, list))
                    }
                    _ => Err("a cursor statement of this kind unconverted".into()),
                }
            }
            blr::FOR if self.b.get(self.i) == Some(&blr::MARKS) => self.writing_for(),
            blr::FOR => {
                let rse = self.rse_entry()?;
                // a foreign key's action: the loop the system wrote, which
                // carries no blr_marks
                if self.trigger && self.allow_writes && matches!(self.b.get(self.i), Some(&blr::MODIFY) | Some(&blr::ERASE)) {
                    return self.writing_body(rse);
                }
                self.loop_over(None, rse)
            }
            blr::SEND => {
                let msg = self.u8()?;
                Ok(Stmt::Send(msg, Box::new(self.stmt()?)))
            }
            // blr_exec_proc, blr_exec_proc2: a stored procedure, by name (a
            // trigger's: the source path's)
            verb @ (120 | 193) if !self.trigger => {
                let package = if verb == 193 { self.counted_name()? + "." } else { String::new() };
                let name = package + &self.counted_name()?;
                let (mut args, mut outs) = (Vec::new(), Vec::new());
                for _ in 0..self.u16()? {
                    args.push(self.expr()?);
                }
                for _ in 0..self.u16()? {
                    outs.push(self.target()?);
                }
                let call = Call { name, given: args.len(), taken: outs.len() };
                let name = format!("{IN_STORED}{}", call.name);
                if !self.calls.contains(&call) {
                    self.calls.push(call);
                }
                Ok(Stmt::CallSub(name, args, outs))
            }
            // blr_exec_subproc: the same from inside a nested routine
            204 => {
                let name = self.counted_name()?;
                let (mut args, mut outs) = (Vec::new(), Vec::new());
                for _ in 0..self.u16()? {
                    args.push(self.expr()?);
                }
                for _ in 0..self.u16()? {
                    outs.push(self.target()?);
                }
                Ok(Stmt::CallSub(name, args, outs))
            }
            225 => {
                let name = self.sub_routine_id()?;
                let (mut args, mut outs) = (Vec::new(), Vec::new());
                loop {
                    match self.u8()? {
                        blr::END => break,
                        // blr_invsel_procedure_in_args / _out_args
                        3 => {
                            for _ in 0..self.u16()? {
                                args.push(self.expr()?);
                            }
                        }
                        5 => {
                            for _ in 0..self.u16()? {
                                outs.push(self.target()?);
                            }
                        }
                        other => return Err(format!("blr_invoke_procedure clause {} unconverted", other)),
                    }
                }
                Ok(Stmt::CallSub(name, args, outs))
            }
            blr::ASSIGNMENT => {
                let from = self.expr()?;
                let to = self.target()?;
                Ok(Stmt::Assign(from, to))
            }
            blr::STALL => Ok(Stmt::Stall),
            // StoreNode::parse: the target relation, then the statement
            // that fills the new record - `INSERT .. VALUES`
            verb @ (blr::STORE | blr::STORE2) if self.allow_writes => {
                let upsert = std::mem::take(&mut self.upsert);
                let (relation, context) = match self.u8()? {
                    blr::RELATION => {
                        let name = self.counted_name()?;
                        (name, self.u8()?)
                    }
                    blr::RELATION2 => {
                        let name = self.counted_name()?;
                        let _alias = self.counted_name()?;
                        (name, self.u8()?)
                    }
                    blr::RELATION3 => self.relation3()?,
                    other => return Err(format!("blr_store target {} unconverted", other)),
                };
                let before = self.rses;
                let prev = self.field_target.replace(context);
                let inner = self.stmt();
                self.field_target = prev;
                if let Some(&me) = self.open.last() {
                    self.forget_under(me);
                }
                let Stmt::Begin(list) = inner? else {
                    return Err("blr_store without a blr_begin of assignments unconverted".into());
                };
                let mut sets = Vec::with_capacity(list.len());
                for st in list {
                    match st {
                        Stmt::Assign(e, Target::Field(c, f)) if c == context => sets.push((e, f)),
                        _ => return Err("a statement under blr_store that is not an assignment to its record unconverted".into()),
                    }
                }
                let subquery = self.rses != before;
                // (one is worked out before the store, and for a loop's every row
                // before its first - [Exec::ready]; a MERGE's reads the tables as
                // it began with them - [Exec::begun])
                let ret = if verb == blr::STORE2 { self.returning(context)? } else { Vec::new() };
                if let Some(&me) = self.open.last() {
                    self.forget_under(me);
                }
                // (an UPDATE OR INSERT the interpreter has no text form of)
                self.ahead |= upsert && (subquery || !ret.is_empty());
                self.writes = true;
                Ok(Stmt::Store { relation, context, sets, ret })
            }
            // SavepointEncloseNode::parse: a statement, then blr_end_savepoint.
            // DSQL wraps each writing statement of a block that has error
            // handlers in one (SavepointEncloseNode::make)
            blr::START_SAVEPOINT if self.allow_writes => {
                let inner = self.stmt()?;
                if self.u8()? != blr::END_SAVEPOINT {
                    return Err("blr_start_savepoint without its blr_end_savepoint".into());
                }
                Ok(Stmt::Savepoint(Box::new(inner)))
            }
            blr::LEAVE => Ok(Stmt::Leave(self.u8()?)),
            blr::INIT_VARIABLE if self.trigger => Ok(Stmt::InitVariable(self.u16()?)),
            // blr_abort blr_gds_code "check_constraint": what a CHECK's
            // trigger does when its condition does not hold
            blr::ABORT if self.trigger => {
                if self.u8()? != blr::GDS_CODE {
                    return Err("blr_abort of an exception or an SQL code - unconverted".into());
                }
                let code = self.counted_name()?;
                if code != "check_constraint" {
                    return Err(format!("blr_abort of {} - unconverted", code));
                }
                Ok(Stmt::CheckViolated)
            }
            // ExceptionNode::parse (a trigger's error names the trigger: the
            // source path's)
            blr::ABORT if !self.trigger => {
                let kind = self.u8()?;
                if kind == blr::RAISE {
                    return Ok(Stmt::Raise(None));
                }
                if !matches!(kind, blr::EXCEPTION | blr::EXCEPTION_MSG | blr::EXCEPTION_PARAMS) {
                    return Err(format!("blr_abort of kind {} unconverted", kind));
                }
                let name = self.counted_name()?;
                let raised = match kind {
                    blr::EXCEPTION_MSG => Raised::Message(self.expr()?),
                    blr::EXCEPTION_PARAMS => {
                        let n = self.u16()?;
                        Raised::Values((0..n).map(|_| self.expr()).collect::<Result<_, _>>()?)
                    }
                    _ => Raised::Plain,
                };
                Ok(Stmt::Raise(Some((name, raised))))
            }
            other => Err(format!("statement verb {} unconverted", other)),
        }
    }

    /// A loop's statement, parsed with its record known ([P::loops]).
    fn loop_over(&mut self, label: Option<u8>, rse: Rse) -> Result<Stmt, String> {
        let depth = self.loops.len();
        if let (Stream::Relation { name, context }, false) = (&rse.stream, rse.singular || !rse.project.is_empty()) {
            self.loops.push((*context, name.clone()));
        }
        let body = self.stmt();
        self.loops.truncate(depth);
        Ok(Stmt::For(label, rse, Box::new(body?)))
    }

    /// `blr_marks <n> <mask>`, when one stands here: StmtNode's
    /// MARK_POSITIONED (1) says the statement is `WHERE CURRENT OF`.
    fn positioned_marks(&mut self) -> Result<(), String> {
        if self.b.get(self.i) == Some(&blr::MARKS) {
            self.i += 1;
            let (len, marks) = (self.u8()?, self.u8()?);
            // (2, MARK_MERGE, under a MERGE's loop)
            if len != 1 || marks != if self.merging { 2 } else { 1 } {
                return Err(format!("blr_marks {}/{} unconverted", len, marks));
            }
        }
        Ok(())
    }

    /// blr_modify or blr_erase (the verb consumed) of the record of
    /// `context`; `under` is the statement's entry in `order`.
    fn write_statement(&mut self, verb: u8, relation: String, context: u8, under: usize) -> Result<Stmt, String> {
        if verb == blr::ERASE {
            if self.u8()? != context {
                return Err("blr_erase of another stream than its loop's unconverted".into());
            }
            self.positioned_marks()?;
            return Ok(Stmt::Erase { relation, context, ret: Vec::new() });
        }
        let (org, new) = (self.u8()?, self.u8()?);
        if org != context {
            return Err("blr_modify of another stream than its loop's unconverted".into());
        }
        self.positioned_marks()?;
        let before = self.rses;
        let prev = self.field_target.replace(new);
        let inner = self.stmt();
        self.field_target = prev;
        self.forget_under(under);
        let Stmt::Begin(list) = inner? else {
            return Err("blr_modify without a blr_begin of assignments unconverted".into());
        };
        let mut sets = Vec::with_capacity(list.len());
        for st in list {
            match st {
                Stmt::Assign(e, Target::Field(c, f)) if c == new => sets.push((e, f)),
                _ => return Err("a statement under blr_modify that is not an assignment to its record unconverted".into()),
            }
        }
        let ahead = self.rses != before;
        self.ahead |= ahead;
        let ret = if verb == blr::MODIFY2 { self.returning(new)? } else { Vec::new() };
        self.forget_under(under);
        Ok(Stmt::Modify { relation, org, new, sets, ahead, ret })
    }

    /// The second statement of a blr_store2 or a blr_modify2: values over the
    /// record written, each into a variable.
    fn returning(&mut self, context: u8) -> Result<Vec<(Expr, Target)>, String> {
        let before = self.rses;
        let Stmt::Begin(list) = self.stmt()? else {
            return Err("RETURNING without a blr_begin of assignments unconverted".into());
        };
        if self.rses != before {
            return Err("a subquery in RETURNING unconverted".into());
        }
        list.into_iter()
            .map(|s| match s {
                Stmt::Assign(e, to @ Target::Variable(_)) => {
                    // (the source interpreter gives back columns alone)
                    self.ahead |= !matches!(&e, Expr::Field(c, _) if *c == context);
                    Ok((e, to))
                }
                _ => Err("RETURNING into anything but a variable unconverted".into()),
            })
            .collect()
    }

    /// ForRangeNode::parse, the verb already consumed: clauses by tag, to
    /// blr_end.
    fn for_range(&mut self, label: Option<u8>) -> Result<Stmt, String> {
        let (mut var, mut from, mut to, mut by, mut down, mut body) = (None, None, None, None, false, None);
        loop {
            match self.u8()? {
                1 => match self.expr()? {
                    Expr::Variable(n) => var = Some(n),
                    _ => return Err("a blr_for_range over no variable".into()),
                },
                2 => from = Some(self.expr()?),
                3 => to = Some(self.expr()?),
                4 => by = Some(self.expr()?),
                5 => body = Some(Box::new(self.stmt()?)),
                6 => {
                    down = match self.u8()? {
                        1 => false,
                        2 => true,
                        other => return Err(format!("blr_for_range direction {} unconverted", other)),
                    }
                }
                blr::END => break,
                other => return Err(format!("blr_for_range clause {} unconverted", other)),
            }
        }
        match (var, from, to, body) {
            (Some(var), Some(from), Some(to), Some(body)) => Ok(Stmt::ForRange { label, var, from, to, by, down, body }),
            _ => Err("blr_for_range incomplete".into()),
        }
    }

    /// `blr_for blr_marks 1 <m> <rse> (blr_modify | blr_erase)` - what
    /// DSQL makes of a searched UPDATE or DELETE (the blr_for already
    /// consumed). Admitted in its plainest shape only:
    ///   - marks = MARK_FOR_UPDATE alone (Nodes.h: 0x04; a MERGE's and a
    ///     positioned statement's carry other bits);
    ///   - the source is ONE relation with at most a boolean - no sort,
    ///     FIRST/SKIP, plan. A subquery, in the source or in an assignment,
    ///     reads what stood before the statement - neither the rows it has
    ///     changed nor what their triggers did (measured on 2182) - so the
    ///     source is opened whole and the assignments' values are worked
    ///     out before the first write;
    ///   - the statement under the loop is the modify or the erase of
    ///     that very stream.
    fn writing_for(&mut self) -> Result<Stmt, String> {
        if !self.allow_writes {
            return Err("a writing loop (blr_marks) unconverted".into());
        }
        self.i += 1; // blr_marks
        let (len, marks) = (self.u8()?, self.u8()?);
        if len != 1 || !matches!(marks, 4 | 6) {
            return Err(format!("blr_marks {}/{} unconverted", len, marks));
        }
        let rse = self.rse_entry()?;
        if marks == 6 {
            return self.merge_loop(rse);
        }
        // INSERT .. SELECT: the cursor is any rse, its statement a store
        // into another stream
        if matches!(self.b.get(self.i), Some(&(blr::STORE | blr::STORE2))) {
            return Ok(Stmt::For(None, rse, Box::new(self.stmt()?)));
        }
        self.writing_body(rse)
    }

    /// A MERGE: the source joined with the target, the target last, and the
    /// branches under IFs.
    fn merge_loop(&mut self, rse: Rse) -> Result<Stmt, String> {
        let Stream::Join { streams, .. } = &rse.stream else {
            return Err("a MERGE over no join unconverted".into());
        };
        let Some(JoinSource::Rel(target)) = streams.last() else {
            return Err("a MERGE into no relation unconverted".into());
        };
        // (the source interpreter runs no MERGE)
        self.ahead = true;
        let depth = self.loops.len();
        self.loops.push((target.context, target.name.clone()));
        let (around, before) = (std::mem::replace(&mut self.merging, true), self.rses);
        let body = self.stmt();
        self.merging = around;
        self.loops.truncate(depth);
        let body = body?;
        let reads = self.rses != before;
        if reads && returns_subquery(&body) {
            return Err("a subquery in a MERGE's RETURNING unconverted".into());
        }
        self.writes = true;
        Ok(Stmt::For(None, rse, Box::new(Stmt::Merge(Box::new(body), reads))))
    }

    /// What a writing loop does to each record of `rse`: blr_modify or
    /// blr_erase of the loop's own stream.
    fn writing_body(&mut self, rse: Rse) -> Result<Stmt, String> {
        let Stream::Relation { name, context } = &rse.stream else {
            return Err("a writing loop over more than one relation unconverted".into());
        };
        let (relation, context) = (name.clone(), *context);
        // (singular: RETURNING .. INTO, one record or an error)
        let erase2 = rse.singular && self.b.get(self.i) == Some(&blr::BEGIN);
        // (the source interpreter has no ORDER BY .. ROWS on a write)
        self.ahead |= !rse.sort.is_empty() || rse.first.is_some() || rse.skip.is_some();
        if (rse.singular && self.b.get(self.i) != Some(&blr::MODIFY2) && !erase2)
            || !rse.project.is_empty()
            || !rse.plan_indices.is_empty()
        {
            return Err("a writing loop with a projection or a plan unconverted".into());
        }
        // (the statement under the loop is made here, not by [P::stmt]:
        // its entry in `order` is too)
        let under = self.order.len();
        self.order.push((self.i as u32, None));
        let body = match self.u8()? {
            verb @ (blr::MODIFY | blr::MODIFY2 | blr::ERASE) => self.write_statement(verb, relation, context, under)?,
            // a DELETE's RETURNING: the assignments, then the erase
            blr::BEGIN if erase2 => {
                let given = self.returning(context)?;
                if self.u8()? != blr::ERASE {
                    return Err("a singular writing loop of another shape unconverted".into());
                }
                let mut body = self.write_statement(blr::ERASE, relation, context, under)?;
                if self.u8()? != blr::END {
                    return Err("a statement after a DELETE's erase unconverted".into());
                }
                if let Stmt::Erase { ret, .. } = &mut body {
                    *ret = given;
                }
                self.forget_under(under);
                body
            }
            other => return Err(format!("statement verb {} under a writing loop unconverted", other)),
        };
        if let Some(entry) = self.order.get_mut(under) {
            entry.1 = Some(std::mem::discriminant(&body));
        }
        self.writes = true;
        Ok(Stmt::For(None, rse, Box::new(body)))
    }
}

fn scaled(raw: i64, scale: i8) -> Value {
    if scale == 0 {
        Value::Int(raw)
    } else {
        Value::Scaled(raw, scale)
    }
}

/// An exact-numeric value as (raw, scale) in i128 - Int/Scaled/Int128.
// ---------------------------------------------------------------- sys functions
//
// The engine's built-in scalar functions, each with the result type and
// the edge laws measured on 2196 (2026-10-07, scratchpad sysfnprobe):
//   ROUND / TRUNC over an exact: with a scale the STORAGE scale is kept and
//     the value rounded (half away from zero) / truncated at that many
//     decimals - a scale beyond the stored decimals leaves it unchanged, a
//     negative one rounds the integer part; without a scale the result has
//     scale 0 (ROUND(2.675) = 3, TRUNC(2.675) = 2, ROUND(7, -1) = 10). Over a
//     double: UNCONVERTED - the engine goes through an integer path (2.675
//     at scale 2 gave 2.68, not the naive multiply; ROUND(-0.125) is +0 where
//     C's round gives -0; 1e300 raises 22003).
//   FLOOR / CEILING over an exact -> scale 0 (BIGINT on the engine); over a
//     double or FLOAT -> DOUBLE.
//   SIGN -> SMALLINT -1 / 0 / 1.  ABS keeps the kind (the engine widens exacts
//     to BIGINT; a value is a value).
//   MOD ROUNDS BOTH OPERANDS TO INTEGERS first (MOD(2.675, 2) = 1, MOD(1.235,
//     7) = 1, MOD(-7, 3) = -1 - C's %); a zero divisor is the engine's 22012.
//   POWER / SQRT / EXP / LN / LOG / LOG10 / trigonometry -> DOUBLE through the
//     C library; a domain error or a non-finite result is the engine's
//     raise, so the run fails.
//   LEFT / RIGHT / LPAD / RPAD / REVERSE / REPLACE / POSITION / OVERLAY work in
//     CHARACTERS; a negative count is the engine's 22011; POSITION('', s) = 1;
//     RPAD / LPAD TRUNCATE to the length; OVERLAY's default FOR is the
//     placing string's length.
//   ASCII_VAL -> SMALLINT of the first character (ASCII only here);
//     ASCII_CHAR(0..127) -> CHAR(1) (a high byte is NONE bytes this model
//     cannot hold); UNICODE_VAL / UNICODE_CHAR by code point.
//   HEX_ENCODE / BASE64_ENCODE over the BYTES (ASCII text only here, whose
//     bytes are its characters).  BIN_AND / OR / XOR / NOT / SHL / SHR over
//     integers (SHR arithmetic: BIN_SHR(-7, 1) = -4).
//   MAXVALUE / MINVALUE: the largest / smallest under the comparison; NULL if
//     any is NULL; incomparable kinds are the engine's HY004.
//   DATEADD: YEAR / MONTH by calendar with the day clamped (2024-01-31 + 1
//     MONTH = 2024-02-29), the others by elapsed ticks; a fractional count is
//     ROUNDED (1.5 DAY = 2 days); a DATE takes YEAR / MONTH / DAY / WEEK, a
//     TIME the sub-day units (a result past midnight: unconverted).
//   DATEDIFF: YEAR = y2 - y1, MONTH = 12 * years + months, DAY = days (a
//     TIMESTAMP's time ignored), HOUR / MINUTE / SECOND on the truncated
//     values, MILLISECOND as NUMERIC(18,1) (the engine's INT64 scale -1).
//   FIRST_DAY / LAST_DAY OF YEAR / MONTH keep a TIMESTAMP's time.
// Unconverted (the run fails, the route declines): HASH / CRYPT_HASH, the
// UUID and GEN_UUID / RAND functions, RDB$GET_CONTEXT / RDB$SET_CONTEXT, the
// DECFLOAT functions, HEX_DECODE / BASE64_DECODE (binary results), BLOB_APPEND,
// MAKE_DBKEY, WEEK in DATEDIFF / FIRST_DAY.

/// days from 1970-01-01 of a proleptic Gregorian date (Howard Hinnant)
fn sf_days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = (m as u64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

/// (year, month, day) of a day count from 1970-01-01
fn sf_civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// the ODS date (days from 1858-11-17) <-> civil
const SF_MJD_UNIX: i64 = 40587;
fn sf_ods_to_ymd(d: i32) -> (i64, u32, u32) {
    sf_civil_from_days(d as i64 - SF_MJD_UNIX)
}
fn sf_ymd_to_ods(y: i64, m: u32, d: u32) -> Result<i32, String> {
    i32::try_from(sf_days_from_civil(y, m, d) + SF_MJD_UNIX).map_err(|_| "date out of range".to_string())
}
fn sf_days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => {
            if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 {
                29
            } else {
                28
            }
        }
    }
}
const SF_TICKS_PER_DAY: i64 = 86_400 * 10_000;

/// an exact or approximate value as f64 (an integer exact under 2^53)
fn sf_f64(v: &Value) -> Result<f64, String> {
    match v {
        Value::Double(d) => Ok(*d),
        Value::Float(f) => Ok(*f as f64),
        Value::Int(n) if n.unsigned_abs() < 1u64 << 53 => Ok(*n as f64),
        Value::Scaled(raw, s) if raw.unsigned_abs() < 1u64 << 53 => Ok(*raw as f64 / 10f64.powi(-(*s as i32))),
        _ => Err("a double function over this operand unconverted".into()),
    }
}

/// a numeric value ROUNDED to an integer (half away from zero)
fn sf_int_rounded(v: &Value) -> Result<i128, String> {
    match v {
        Value::Int(n) => Ok(*n as i128),
        Value::Scaled(raw, s) => exe_rescale(*raw as i128, *s, 0).ok_or_else(|| "integer overflow".to_string()),
        Value::Int128(raw, s) => exe_rescale(*raw, *s, 0).ok_or_else(|| "integer overflow".to_string()),
        // an approximate operand converts through INT64 on the engine
        // (MOV_get_int64): past its range that is 22003, so the run fails and
        // the interpreter raises it - `MOD(1e19, 7)` answered 3 here once
        // DOUBLE literals reached the executor (cmpparam X4)
        // (-2^63 itself is past it too: the engine takes a half off first and
        // asks for more than its QUAD_MIN_real - MOD(-9223372036854775807e0, 2)
        // raises)
        Value::Double(d) if d.is_finite() && d.round() > -9.223372036854775808e18 && d.round() < 9.223372036854775808e18 => Ok(d.round() as i128),
        Value::Float(f) if f.is_finite() && (*f as f64).round() > -9.223372036854775808e18 && ((*f as f64).round()) < 9.223372036854775808e18 => Ok((*f as f64).round() as i128),
        Value::Double(_) | Value::Float(_) => Err("numeric value is out of range".into()),
        _ => Err("an integer operand of another kind unconverted".into()),
    }
}

/// an exact numeric as the engine renders it to text: the sign, the
/// integer digits, a point and the stored decimals (0.05 at scale -2 is
/// "0.05")
fn sf_exact_text(raw: i128, scale: i8) -> String {
    if scale >= 0 {
        return raw.to_string();
    }
    let d = (-(scale as i32)) as usize;
    let digits = raw.unsigned_abs().to_string();
    let digits = if digits.len() <= d { format!("{}{}", "0".repeat(d + 1 - digits.len()), digits) } else { digits };
    let (int_part, frac) = digits.split_at(digits.len() - d);
    format!("{}{}.{}", if raw < 0 { "-" } else { "" }, int_part, frac)
}

fn sf_text(v: &Value) -> Result<&str, String> {
    match v {
        Value::Text(t) => Ok(t.as_str()),
        _ => Err("a text function over a non-text value unconverted".into()),
    }
}

fn sf_count(v: &Value) -> Result<i64, String> {
    match v {
        Value::Int(n) if i32::try_from(*n).is_ok() => Ok(*n),
        Value::Int(_) => Err("a count past INTEGER: the engine's 22003".into()),
        _ => Err("a count of another kind unconverted".into()),
    }
}

/// ROUND / TRUNC of an exact at `decimals` (None: to an integer, scale 0)
fn sf_round_exact(raw: i128, scale: i8, decimals: Option<i64>, truncate: bool) -> Result<Value, String> {
    let stored = -(scale as i64); // decimals held
    let (unit_pow, out_scale) = match decimals {
        None => (stored, 0i8),
        Some(n) if n >= stored => return Ok(mk_num(raw, scale)),
        Some(n) => (stored - n, scale),
    };
    let unit = 10i128.checked_pow(u32::try_from(unit_pow).map_err(|_| "scale out of range")?).ok_or("integer overflow")?;
    let q = raw / unit;
    let r = raw % unit;
    let q = if !truncate && 2 * r.unsigned_abs() >= unit as u128 { q + raw.signum() } else { q };
    if decimals.is_none() {
        return Ok(mk_num(q, out_scale));
    }
    Ok(mk_num(q.checked_mul(unit).ok_or("integer overflow")?, out_scale))
}

fn sf_base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

/// DATEADD's / DATEDIFF's part literal (blr_extract's codes)
fn sf_part(v: &Value) -> Result<u8, String> {
    match v {
        Value::Int(n) if (0..=9).contains(n) => Ok(*n as u8),
        _ => Err("a date part of another kind unconverted".into()),
    }
}

/// DATEADD MONTH / YEAR exactly as SysFunction.cpp's evlDateAdd computes it
/// (read from the engine's source, 2026-10-07; fnargs measured 2024-02-29 +
/// 13 MONTH = 2025-03-31 and + 1 MONTH = 2024-03-29): the quantity splits
/// into years and months by C division; the source day's distance to its
/// month's end is taken from the NON-leap table; after the move the table
/// is leap-adjusted for the TARGET year, and when the quantity is
/// non-negative and the source day no longer fits its own month there, the
/// day becomes the target month's length minus that distance; then a clamp
/// into 1..=length.
fn sf_add_months(days: i32, months: i64) -> Result<i32, String> {
    if months.abs() > 9999 * 12 {
        return Err("DATEADD month count out of range: the engine's 22003".into());
    }
    let (y0, m0, d0) = sf_ods_to_ymd(days);
    let mut md = [31i64, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let yq = months / 12; // C division: toward zero
    let mq = months % 12;
    let lm = (m0 - 1) as usize;
    let ld = md[lm] - d0 as i64;
    let mut year = y0 + yq;
    let mut mon = lm as i64 + mq;
    if mon > 11 {
        year += 1;
        mon -= 12;
    } else if mon < 0 {
        year -= 1;
        mon += 12;
    }
    if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
        md[1] += 1;
    }
    let mut day = d0 as i64;
    if yq >= 0 && mq >= 0 && day > md[lm] {
        day = md[mon as usize] - ld;
    }
    if day > md[mon as usize] {
        day = md[mon as usize];
    } else if day < 1 {
        day = 1;
    }
    sf_ymd_to_ods(year, mon as u32 + 1, day as u32)
}

/// the engine's valid date range in ODS days: 0001-01-01 .. 9999-12-31
const SF_DATE_MIN: i64 = -678_575;
const SF_DATE_MAX: i64 = 2_973_483;
fn sf_date_in_range(d: i64) -> Result<i32, String> {
    if !(SF_DATE_MIN..=SF_DATE_MAX).contains(&d) {
        return Err("DATEADD past the valid dates: the engine's 22008".into());
    }
    Ok(d as i32)
}

/// a DATEADD count scaled to a unit's ticks and ROUNDED there (half away
/// from zero): 0.5 MILLISECOND is 5 ticks, 1.26 is 13 (measured, fnargs)
fn sf_ticks_of(v: &Value, per: i64) -> Result<i128, String> {
    // the engine converts the count to INT64 at scale 0 - a WHOLE number of
    // the unit, rounded (0.5 SECOND is one second) - except MILLISECOND,
    // which it takes at scale -1: tenths of a millisecond, the time tick
    if per == 10 {
        let tenths = match v {
            Value::Int(n) => (*n as i128).checked_mul(10).ok_or_else(|| "DATEADD overflow".to_string())?,
            Value::Scaled(raw, s) => exe_rescale(*raw as i128, *s, -1).ok_or_else(|| "DATEADD overflow".to_string())?,
            Value::Double(d) if d.is_finite() && d.abs() < 1e17 => (d * 10.0).round() as i128,
            _ => return Err("a DATEADD count of this kind unconverted".into()),
        };
        return Ok(tenths);
    }
    sf_int_rounded(v)?.checked_mul(per as i128).ok_or_else(|| "DATEADD overflow".to_string())
}

fn sf_dateadd(count: i128, part: u8, target: &Value, raw_count: &Value) -> Result<Value, String> {
    let count_i64 = i64::try_from(count).map_err(|_| "DATEADD count out of range")?;
    let ticks_per = |part: u8| -> Option<i64> {
        Some(match part {
            2 => SF_TICKS_PER_DAY,
            9 => 7 * SF_TICKS_PER_DAY,
            3 => 3_600 * 10_000,
            4 => 60 * 10_000,
            5 => 10_000,
            8 => 10,
            _ => return None,
        })
    };
    match target {
        Value::Date(d) => match part {
            0 => sf_add_months(*d, count_i64.checked_mul(12).ok_or("DATEADD overflow")?).and_then(|nd| sf_date_in_range(nd as i64)).map(Value::Date),
            1 => sf_add_months(*d, count_i64).and_then(|nd| sf_date_in_range(nd as i64)).map(Value::Date),
            2 | 9 => {
                let days = if part == 9 { count_i64.checked_mul(7).ok_or("DATEADD overflow")? } else { count_i64 };
                sf_date_in_range(*d as i64 + days).map(Value::Date)
            }
            _ => Err("DATEADD of a sub-day unit to a DATE unconverted".into()),
        },
        Value::Time(t) => {
            let per = ticks_per(part).filter(|_| part >= 3).ok_or("DATEADD of a day unit to a TIME unconverted")?;
            let ticks = *t as i128 + sf_ticks_of(raw_count, per)?;
            if !(0..SF_TICKS_PER_DAY as i128).contains(&ticks) {
                return Err("DATEADD past midnight on a TIME unconverted".into());
            }
            Ok(Value::Time(ticks as u32))
        }
        Value::Timestamp(d, t) => match part {
            0 => sf_add_months(*d, count_i64.checked_mul(12).ok_or("DATEADD overflow")?).and_then(|nd| sf_date_in_range(nd as i64)).map(|nd| Value::Timestamp(nd, *t)),
            1 => sf_add_months(*d, count_i64).and_then(|nd| sf_date_in_range(nd as i64)).map(|nd| Value::Timestamp(nd, *t)),
            _ => {
                let per = ticks_per(part).ok_or("DATEADD part unconverted")?;
                let total = (*d as i128) * SF_TICKS_PER_DAY as i128 + *t as i128 + sf_ticks_of(raw_count, per)?;
                let days = total.div_euclid(SF_TICKS_PER_DAY as i128);
                let ticks = total.rem_euclid(SF_TICKS_PER_DAY as i128);
                Ok(Value::Timestamp(sf_date_in_range(i64::try_from(days).map_err(|_| "date out of range")?)?, ticks as u32))
            }
        },
        _ => Err("DATEADD over a non-temporal value unconverted".into()),
    }
}

/// a temporal as (days, ticks, is-a-TIME) - a DATE at midnight, a TIME on day 0
fn sf_stamp(v: &Value) -> Result<(i64, i64, bool), String> {
    match v {
        Value::Date(d) => Ok((*d as i64, 0, false)),
        Value::Timestamp(d, t) => Ok((*d as i64, *t as i64, false)),
        Value::Time(t) => Ok((0, *t as i64, true)),
        _ => Err("DATEDIFF over a non-temporal value unconverted".into()),
    }
}

fn sf_datediff(part: u8, a: &Value, b: &Value) -> Result<Value, String> {
    let (d1, t1, time1) = sf_stamp(a)?;
    let (d2, t2, time2) = sf_stamp(b)?;
    if time1 != time2 {
        return Err("DATEDIFF between a TIME and a date unconverted".into());
    }
    Ok(match part {
        0 | 1 if !time1 => {
            let (y1, m1, _) = sf_ods_to_ymd(d1 as i32);
            let (y2, m2, _) = sf_ods_to_ymd(d2 as i32);
            Value::Int(if part == 0 { y2 - y1 } else { (y2 - y1) * 12 + (m2 as i64 - m1 as i64) })
        }
        2 if !time1 => Value::Int(d2 - d1),
        3 | 4 | 5 => {
            let per = match part {
                3 => 3_600 * 10_000,
                4 => 60 * 10_000,
                _ => 10_000,
            };
            let a = d1 * SF_TICKS_PER_DAY + t1;
            let b = d2 * SF_TICKS_PER_DAY + t2;
            Value::Int(b.div_euclid(per) - a.div_euclid(per))
        }
        8 => {
            let a = d1 * SF_TICKS_PER_DAY + t1;
            let b = d2 * SF_TICKS_PER_DAY + t2;
            Value::Scaled(b - a, -1)
        }
        _ => return Err("DATEDIFF part unconverted".into()),
    })
}

/// EXTRACT (`ExtractNode::execute`): a SMALLINT, but SECOND - an INTEGER
/// scaled by four, the seconds with their fraction - and MILLISECOND -
/// the fraction alone, scaled by one. WEEKDAY counts from Sunday = 0,
/// YEARDAY from 0, WEEK is ISO 8601's (the week of the date's
/// Thursday). The time zone parts, and a value with a time zone, are
/// not converted.
fn sf_extract(part: &Value, v: &Value) -> Result<Value, String> {
    let Value::Int(part) = part else {
        return Err("an EXTRACT part of another kind unconverted".into());
    };
    if !matches!(part, 0..=9 | 13) {
        // (before the NULL: the time zone's name is no SMALLINT)
        return Err("EXTRACT of a time zone part unconverted".into());
    }
    let (date, time) = match v {
        Value::Null => return Ok(Value::Null),
        Value::Date(d) => (Some(*d), None),
        Value::Time(t) => (None, Some(*t)),
        Value::Timestamp(d, t) => (Some(*d), Some(*t)),
        _ => return Err("EXTRACT from a value that is no DATE, TIME or TIMESTAMP unconverted".into()),
    };
    let of_date = || date.ok_or_else(|| String::from("EXTRACT of a date part from a TIME unconverted"));
    let of_time = || time.ok_or_else(|| String::from("EXTRACT of a time part from a DATE unconverted"));
    Ok(match part {
        0 => Value::Int(sf_ods_to_ymd(of_date()?).0),
        1 => Value::Int(sf_ods_to_ymd(of_date()?).1 as i64),
        2 => Value::Int(sf_ods_to_ymd(of_date()?).2 as i64),
        13 => Value::Int((sf_ods_to_ymd(of_date()?).1 as i64 - 1) / 3 + 1),
        3 => Value::Int(of_time()? as i64 / 36_000_000),
        4 => Value::Int(of_time()? as i64 / 600_000 % 60),
        5 => Value::Scaled(of_time()? as i64 % 600_000, -4),
        8 => Value::Scaled(of_time()? as i64 % 10_000, -1),
        // day 0 of the count (1858-11-17) was a Wednesday
        6 => Value::Int((of_date()? as i64 + 3).rem_euclid(7)),
        7 => {
            let d = of_date()?;
            Value::Int((d - sf_ymd_to_ods(sf_ods_to_ymd(d).0, 1, 1)?) as i64)
        }
        9 => {
            let d = of_date()? as i64;
            // this week's Thursday, and the weeks of ITS year before it
            let thursday = d + 3 - (d + 2).rem_euclid(7);
            let jan1 = sf_ymd_to_ods(sf_ods_to_ymd(thursday as i32).0, 1, 1)? as i64;
            Value::Int((thursday - jan1) / 7 + 1)
        }
        _ => return Err("EXTRACT of a time zone part unconverted".into()),
    })
}

fn sf_first_last_day(part: u8, v: &Value, last: bool) -> Result<Value, String> {
    let (d, t) = match v {
        Value::Date(d) => (*d, None),
        Value::Timestamp(d, t) => (*d, Some(*t)),
        _ => return Err("FIRST_DAY / LAST_DAY over a non-date unconverted".into()),
    };
    let (y, m, _) = sf_ods_to_ymd(d);
    let nd = match (part, last) {
        (0, false) => sf_ymd_to_ods(y, 1, 1)?,
        (0, true) => sf_ymd_to_ods(y, 12, 31)?,
        (1, false) => sf_ymd_to_ods(y, m, 1)?,
        (1, true) => sf_ymd_to_ods(y, m, sf_days_in_month(y, m))?,
        _ => return Err("FIRST_DAY / LAST_DAY OF WEEK unconverted".into()),
    };
    Ok(match t {
        None => Value::Date(nd),
        Some(t) => Value::Timestamp(nd, t),
    })
}

/// Whether a DblDec operand counts toward the DECIMAL128 path (slices
/// 68-69): a DECFLOAT or an INT128-backed value (the engine's
/// isDecOrInt128 inside areParamsDouble - P69A/H/K/S/T). The CALL takes
/// the decimal path when some operand counts and none is approximate
/// (an approximate operand wins outright - P69B/C/J/P)
fn dbldec_decimal(v: &Value) -> bool {
    matches!(
        v,
        Value::DecFloat16(_) | Value::DecFloat34(_) | Value::Int128(..)
    )
}

/// A one-argument DblDec call (slices 68-69: SQRT, EXP, LN, LOG10):
/// DECFLOAT(34) via [decmath] for a DECFLOAT or INT128-backed operand,
/// DOUBLE otherwise. Domain violations refuse (SQRT of a negative, LN/LOG10
/// of a non-positive - the engine raises 42000; the interpreter
/// answers), as does a NaN operand to SQRT/LN/LOG10 (the engine's
/// compare raises 22000 BEFORE the math - only EXP lets a quiet NaN
/// through, sNaN raising inside dm), and any [decmath] error
/// (overflow, invalid) refuses for the interpreter's engine error
fn dbldec1(
    name: &str,
    v: &Value,
    dbl_f: &dyn Fn(f64) -> Result<f64, String>,
    dec_f: fn(&fire_crab_ods::decfloat::Dec) -> Result<fire_crab_ods::decfloat::Dec, fire_crab_ods::decmath::MathErr>,
) -> Result<Value, String> {
    use fire_crab_ods::decfloat as dfl;
    if !dbldec_decimal(v) {
        let r = dbl_f(sf_f64(v)?)?;
        if !r.is_finite() {
            return Err(format!("{}: a non-finite result", name));
        }
        return Ok(Value::Double(r));
    }
    let d = match v {
        Value::DecFloat16(b) => dfl::decode_dec64(*b),
        Value::DecFloat34(b) => dfl::decode_dec128(*b),
        // an INT128 past 34 digits refuses (round_to_dec34's None)
        Value::Int128(..) => dec_promote_exact(v)
            .ok_or_else(|| format!("{} over this INT128 unconverted", name))?,
        _ => unreachable!(),
    };
    if d.is_nan() && name != "EXP" {
        return Err(format!("{} of NaN: the engine raises", name));
    }
    // the domain pre-check (the interpreter's dcmp/le0): dm::ln(0) would
    // answer -Infinity, but the engine raises 42000 BEFORE the math
    if matches!(name, "SQRT" | "LN" | "LOG10") {
        let zero = dfl::Dec::Finite { neg: false, coeff: 0, exp: 0 };
        let ord = dfl::cmp(&d, &zero);
        let bad = if name == "SQRT" {
            ord == std::cmp::Ordering::Less
        } else {
            ord != std::cmp::Ordering::Greater
        };
        if bad {
            return Err(format!("{} domain: the engine raises", name));
        }
    }
    match dec_f(&d) {
        Ok(r) => Ok(Value::DecFloat34(dfl::dec_to_bits(&r))),
        Err(_) => Err(format!("{}: the engine raises", name)),
    }
}

/// A system function over its evaluated arguments; NULL in, NULL out.
fn sys_fn(name: &str, args: &[Value]) -> Result<Value, String> {
    if args.iter().any(|a| matches!(a, Value::Null)) {
        return Ok(Value::Null);
    }
    let arg = |i: usize| -> Result<&Value, String> { args.get(i).ok_or_else(|| format!("{} needs argument {}", name, i + 1)) };
    let dbl = |f: &dyn Fn(f64) -> Result<f64, String>| -> Result<Value, String> {
        let r = f(sf_f64(arg(0)?)?)?;
        if !r.is_finite() {
            return Err(format!("{}: a non-finite result", name));
        }
        Ok(Value::Double(r))
    };
    Ok(match name {
        "COMPARE_DECFLOAT" => {
            use fire_crab_ods::decfloat as dfl;
            let cvt = |v: &Value| -> Result<dfl::Dec, String> {
                match v {
                    Value::Text(t) => dfl::parse(t)
                        .ok_or_else(|| "COMPARE_DECFLOAT over this text unconverted".to_string()),
                    other => dec_of(other)
                        .or_else(|| dec_promote_exact(other))
                        .or_else(|| dec_from_double(other))
                        .ok_or_else(|| {
                            "COMPARE_DECFLOAT over this operand unconverted".to_string()
                        }),
                }
            };
            let x = cvt(arg(0)?)?;
            let y = cvt(arg(1)?)?;
            Value::Int(if x.is_nan() || y.is_nan() {
                3
            } else {
                match dfl::totalorder_cmp(&x, &y) {
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Less => 1,
                    std::cmp::Ordering::Greater => 2,
                }
            })
        }
        "ABS" => match arg(0)? {
            Value::Int(n) => Value::Int(n.checked_abs().ok_or("integer overflow")?),
            Value::Scaled(r, s) => Value::Scaled(r.checked_abs().ok_or("integer overflow")?, *s),
            Value::Int128(r, s) => Value::Int128(r.checked_abs().ok_or("integer overflow")?, *s),
            Value::Double(d) => Value::Double(d.abs()),
            // a DECFLOAT keeps its width and cohort: the sign flips,
            // nothing else (decQuadAbs) - even an sNaN passes, never
            // a trap (the interpreter's arm, measured)
            Value::DecFloat16(b) => {
                use fire_crab_ods::decfloat as dfl;
                let d = dfl::decode_dec64(*b);
                let p = if matches!(
                    d,
                    dfl::Dec::Finite { neg: true, .. }
                        | dfl::Dec::Infinity { neg: true }
                        | dfl::Dec::Nan { neg: true, .. }
                ) {
                    dfl::negate(&d)
                } else {
                    d
                };
                Value::DecFloat16(dfl::dec_to_dec64_bits(&p))
            }
            Value::DecFloat34(b) => {
                use fire_crab_ods::decfloat as dfl;
                let d = dfl::decode_dec128(*b);
                let p = if matches!(
                    d,
                    dfl::Dec::Finite { neg: true, .. }
                        | dfl::Dec::Infinity { neg: true }
                        | dfl::Dec::Nan { neg: true, .. }
                ) {
                    dfl::negate(&d)
                } else {
                    d
                };
                Value::DecFloat34(dfl::dec_to_bits(&p))
            }
            _ => return Err("ABS over this kind unconverted".into()),
        },
        "SIGN" => Value::Int(match arg(0)? {
            Value::Int(n) => n.signum(),
            Value::Scaled(r, _) => r.signum(),
            Value::Int128(r, _) => r.signum() as i64,
            Value::Double(d) if d.is_nan() => return Err("SIGN of NaN unconverted".into()),
            Value::Double(d) => (*d > 0.0) as i64 - (*d < 0.0) as i64,
            Value::Float(f) => (*f > 0.0) as i64 - (*f < 0.0) as i64,
            _ => return Err("SIGN over this kind unconverted".into()),
        }),
        "FLOOR" | "CEIL" | "CEILING" => {
            let ceil = name != "FLOOR";
            match arg(0)? {
                Value::Double(_) | Value::Float(_) => {
                    let d = sf_f64(arg(0)?)?;
                    Value::Double(if ceil { d.ceil() } else { d.floor() })
                }
                // a DECFLOAT answers DECFLOAT(34) whatever the width
                // (Decimal128::floor/ceil, measured): an sNaN declines
                // for the interpreter's 22000, a quiet NaN or Infinity
                // passes, a finite rounds to integral
                Value::DecFloat16(x) => {
                    use fire_crab_ods::decfloat as dfl;
                    let d = dfl::decode_dec64(*x);
                    if d.is_signaling_nan() {
                        return Err(format!("{} of an sNaN unconverted", name));
                    }
                    let m = if ceil { dfl::IntegralMode::Ceil } else { dfl::IntegralMode::Floor };
                    Value::DecFloat34(dfl::dec_to_bits(&dfl::to_integral(&d, m)))
                }
                Value::DecFloat34(x) => {
                    use fire_crab_ods::decfloat as dfl;
                    let d = dfl::decode_dec128(*x);
                    if d.is_signaling_nan() {
                        return Err(format!("{} of an sNaN unconverted", name));
                    }
                    let m = if ceil { dfl::IntegralMode::Ceil } else { dfl::IntegralMode::Floor };
                    Value::DecFloat34(dfl::dec_to_bits(&dfl::to_integral(&d, m)))
                }
                v => {
                    let (raw, s) = num_parts(v).ok_or("FLOOR over this kind unconverted")?;
                    let unit = 10i128.checked_pow(u32::try_from(-(s as i64)).map_err(|_| "scale out of range")?).ok_or("integer overflow")?;
                    let q = if ceil { -((-raw).div_euclid(unit)) } else { raw.div_euclid(unit) };
                    mk_num(q, 0)
                }
            }
        }
        "ROUND" | "TRUNC" => {
            let truncate = name == "TRUNC";
            let decimals = match args.get(1) {
                None => None,
                // the engine's scale argument is a SCHAR: outside -128..127 it
                // raises (fnargs: "The numeric scale must be between -128 and 127")
                Some(v) => match sf_count(v)? {
                    n if (-128..=127).contains(&n) => Some(n),
                    _ => return Err(format!("{} scale outside -128..127: the engine raises", name)),
                },
            };
            match arg(0)? {
                // the engine rounds a double through an INTEGER path:
                // ROUND(-0.125) is +0 where C's round gives -0, and 1e300
                // raises 22003 - unconverted (measured, exeselect 16)
                Value::Double(_) | Value::Float(_) => {
                    return Err(format!("{} of a double unconverted", name));
                }
                v => {
                    let (raw, s) = num_parts(v).ok_or("ROUND over this kind unconverted")?;
                    sf_round_exact(raw, s, decimals, truncate)?
                }
            }
        }
        "MOD" => {
            let a = sf_int_rounded(arg(0)?)?;
            let b = sf_int_rounded(arg(1)?)?;
            if b == 0 {
                return Err("MOD by zero: the engine's 22012".into());
            }
            // (the least value by -1)
            mk_num(a.checked_rem(b).unwrap_or(0), 0)
        }
        "SQRT" => dbldec1(name, arg(0)?, &|x| if x < 0.0 { Err("SQRT of a negative".into()) } else { Ok(x.sqrt()) }, fire_crab_ods::decmath::sqrt)?,
        "EXP" => dbldec1(name, arg(0)?, &|x| Ok(x.exp()), fire_crab_ods::decmath::exp)?,
        "LN" => dbldec1(name, arg(0)?, &|x| if x <= 0.0 { Err("LN of a non-positive".into()) } else { Ok(x.ln()) }, fire_crab_ods::decmath::ln)?,
        "LOG10" => dbldec1(name, arg(0)?, &|x| if x <= 0.0 { Err("LOG10 of a non-positive".into()) } else { Ok(x.log10()) }, fire_crab_ods::decmath::log10)?,
        "LOG" => {
            let bv = arg(0)?;
            let ev = arg(1)?;
            let approx = matches!(bv, Value::Double(_) | Value::Float(_))
                || matches!(ev, Value::Double(_) | Value::Float(_));
            // a DECFLOAT or INT128 beside no approximate arg takes the
            // DECIMAL128 path (slice 69 - the engine's areParamsDouble):
            // ln(value)/ln(base) at 34 digits (evlLog). Domain
            // violations refuse (the engine raises 42000), a NaN
            // operand refuses (its compare raises 22000), and a zero
            // ln(base) refuses (22012, P69G/R - 22000 for 0/0, P69W,
            // the same bucket here) - the executor has no trap to
            // stand down
            if (dbldec_decimal(bv) || dbldec_decimal(ev)) && !approx {
                use fire_crab_ods::decfloat as dfl;
                use fire_crab_ods::decmath as dm;
                let dec_arg = |v: &Value| -> Result<dfl::Dec, String> {
                    match v {
                        Value::DecFloat16(b) => Ok(dfl::decode_dec64(*b)),
                        Value::DecFloat34(b) => Ok(dfl::decode_dec128(*b)),
                        Value::Int(_) | Value::Scaled(..) | Value::Int128(..) => {
                            dec_promote_exact(v)
                                .ok_or_else(|| "LOG over this exact unconverted".to_string())
                        }
                        _ => Err("LOG over this operand unconverted".into()),
                    }
                };
                let bd = dec_arg(bv)?;
                let ed = dec_arg(ev)?;
                if bd.is_nan() || ed.is_nan() {
                    return Err("LOG of NaN: the engine raises".into());
                }
                let zero = dfl::Dec::Finite { neg: false, coeff: 0, exp: 0 };
                if dfl::cmp(&bd, &zero) != std::cmp::Ordering::Greater
                    || dfl::cmp(&ed, &zero) != std::cmp::Ordering::Greater
                {
                    return Err("LOG domain: the engine raises".into());
                }
                match (dm::ln(&ed), dm::ln(&bd)) {
                    (Ok(a), Ok(b)) => {
                        if dfl::is_zero(&b) {
                            return Err("LOG: the engine raises".into());
                        }
                        // an infinite operand's special (the engine
                        // answers, the interpreter answers) is
                        // unconverted here
                        if !matches!(a, dfl::Dec::Finite { .. })
                            || !matches!(b, dfl::Dec::Finite { .. })
                        {
                            return Err("LOG over an infinite operand unconverted".into());
                        }
                        match dfl::div(&a, &b) {
                            q @ dfl::Dec::Finite { .. } => {
                                Value::DecFloat34(dfl::dec_to_bits(&q))
                            }
                            _ => return Err("LOG: the engine raises".into()),
                        }
                    }
                    _ => return Err("LOG: the engine raises".into()),
                }
            } else {
                let base = dbldec_f64(bv)?;
                let x = dbldec_f64(ev)?;
                // base 1 refuses: the engine answers Infinity (P69F)
                // or NaN (P69X), the interpreter answers, the executor
                // refuses non-finite
                if base <= 0.0 || x <= 0.0 || base == 1.0 {
                    return Err("LOG domain".into());
                }
                let r = x.ln() / base.ln();
                if !r.is_finite() {
                    return Err("LOG: a non-finite result".into());
                }
                Value::Double(r)
            }
        }
        "POWER" => {
            let bv = arg(0)?;
            let ev = arg(1)?;
            let approx = matches!(bv, Value::Double(_) | Value::Float(_))
                || matches!(ev, Value::Double(_) | Value::Float(_));
            // a DECFLOAT or INT128 beside no approximate arg takes the
            // DECIMAL128 path (slices 68-69 - the engine's
            // makeDblDecResult); an approximate beside a decfloat or
            // INT128 computes in DOUBLE below (P69B/C/P)
            if (dbldec_decimal(bv) || dbldec_decimal(ev)) && !approx {
                use fire_crab_ods::decfloat as dfl;
                use fire_crab_ods::decmath as dm;
                let dec_arg = |v: &Value| -> Result<dfl::Dec, String> {
                    match v {
                        Value::DecFloat16(b) => Ok(dfl::decode_dec64(*b)),
                        Value::DecFloat34(b) => Ok(dfl::decode_dec128(*b)),
                        Value::Int(_) | Value::Scaled(..) | Value::Int128(..) => {
                            dec_promote_exact(v)
                                .ok_or_else(|| "POWER over this exact unconverted".to_string())
                        }
                        _ => Err("POWER over this operand unconverted".into()),
                    }
                };
                let bd = dec_arg(bv)?;
                let ed = dec_arg(ev)?;
                match dm::pow(&bd, &ed) {
                    Ok(r) => Value::DecFloat34(dfl::dec_to_bits(&r)),
                    Err(_) => return Err("POWER: the engine raises".into()),
                }
            } else {
                let b = dbldec_f64(bv)?;
                let e = dbldec_f64(ev)?;
                // an approximate or decfloat exponent counts as
                // non-integral even when whole (the engine's !isExact
                // - P69M/U; the interpreter's exp_exact)
                let exp_exact =
                    matches!(ev, Value::Int(_) | Value::Scaled(..) | Value::Int128(..));
                if b < 0.0 && (!exp_exact || e.fract() != 0.0) {
                    return Err("POWER of a negative base to a fraction".into());
                }
                if b == 0.0 && e < 0.0 {
                    return Err("POWER of zero to a negative".into());
                }
                let r = b.powf(e);
                if !r.is_finite() {
                    return Err("POWER: a non-finite result".into());
                }
                Value::Double(r)
            }
        }
        "PI" => Value::Double(std::f64::consts::PI),
        "SIN" => dbl(&|x| Ok(x.sin()))?,
        "COS" => dbl(&|x| Ok(x.cos()))?,
        "TAN" => dbl(&|x| Ok(x.tan()))?,
        "COT" => dbl(&|x| {
            let t = x.tan();
            if t == 0.0 { Err("COT of a zero tangent".into()) } else { Ok(1.0 / t) }
        })?,
        "ASIN" => dbl(&|x| if !(-1.0..=1.0).contains(&x) { Err("ASIN domain".into()) } else { Ok(x.asin()) })?,
        "ACOS" => dbl(&|x| if !(-1.0..=1.0).contains(&x) { Err("ACOS domain".into()) } else { Ok(x.acos()) })?,
        "ATAN" => dbl(&|x| Ok(x.atan()))?,
        "ATAN2" => {
            let y = sf_f64(arg(0)?)?;
            let x = sf_f64(arg(1)?)?;
            if y == 0.0 && x == 0.0 {
                return Err("ATAN2(0, 0): the engine raises".into());
            }
            Value::Double(y.atan2(x))
        }
        "SINH" => dbl(&|x| Ok(x.sinh()))?,
        "COSH" => dbl(&|x| Ok(x.cosh()))?,
        "TANH" => dbl(&|x| Ok(x.tanh()))?,
        // the inverse hyperbolics by the engine's LOG FORMULAS (SysFunction.cpp),
        // which differ from libm's in the last digit (builtins: ASINH(1) is
        // ...429 there, ...430 from asinh())
        "ASINH" => dbl(&|x| Ok((x + (x * x + 1.0).sqrt()).ln()))?,
        "ACOSH" => dbl(&|x| if x < 1.0 { Err("ACOSH domain".into()) } else { Ok((x + (x * x - 1.0).sqrt()).ln()) })?,
        "ATANH" => dbl(&|x| if x <= -1.0 || x >= 1.0 { Err("ATANH domain".into()) } else { Ok(0.5 * ((1.0 + x) / (1.0 - x)).ln()) })?,
        "ASCII_VAL" => {
            let t = sf_text(arg(0)?)?;
            let c = t.chars().next().ok_or("ASCII_VAL of an empty string unconverted")?;
            if !c.is_ascii() {
                return Err("ASCII_VAL of a non-ASCII character unconverted".into());
            }
            Value::Int(c as i64)
        }
        "ASCII_CHAR" => {
            let n = sf_count(arg(0)?)?;
            if !(0..=127).contains(&n) {
                return Err("ASCII_CHAR outside ASCII unconverted".into());
            }
            Value::Text((n as u8 as char).to_string())
        }
        "UNICODE_VAL" => {
            let t = sf_text(arg(0)?)?;
            let c = t.chars().next().ok_or("UNICODE_VAL of an empty string unconverted")?;
            Value::Int(c as i64)
        }
        "UNICODE_CHAR" => {
            let n = sf_count(arg(0)?)?;
            let c = u32::try_from(n).ok().and_then(char::from_u32).ok_or("UNICODE_CHAR: not a code point")?;
            Value::Text(c.to_string())
        }
        "LEFT" | "RIGHT" => {
            let t: Vec<char> = sf_text(arg(0)?)?.chars().collect();
            let n = sf_count(arg(1)?)?;
            if n < 0 {
                return Err("a negative LEFT / RIGHT count: the engine's 22011".into());
            }
            let n = (n as usize).min(t.len());
            Value::Text(if name == "LEFT" { t[..n].iter().collect() } else { t[t.len() - n..].iter().collect() })
        }
        "LPAD" | "RPAD" => {
            let t: Vec<char> = sf_text(arg(0)?)?.chars().collect();
            let n = sf_count(arg(1)?)?;
            if n < 0 {
                return Err("a negative pad length: the engine's 22011".into());
            }
            let pad: Vec<char> = match args.get(2) {
                None => vec![' '],
                Some(p) => sf_text(p)?.chars().collect(),
            };
            if n > 16383 {
                return Err("a pad past 16383 characters: the engine raises under UTF8, unconverted".into());
            }
            let n = n as usize;
            if n <= t.len() {
                Value::Text(t[..n].iter().collect())
            } else if pad.is_empty() {
                Value::Text(t.iter().collect())
            } else {
                let fill: String = pad.iter().cycle().take(n - t.len()).collect();
                let body: String = t.iter().collect();
                Value::Text(if name == "LPAD" { fill + &body } else { body + &fill })
            }
        }
        "REVERSE" => Value::Text(sf_text(arg(0)?)?.chars().rev().collect()),
        "REPLACE" => {
            let t = sf_text(arg(0)?)?;
            let from = sf_text(arg(1)?)?;
            let to = sf_text(arg(2)?)?;
            Value::Text(if from.is_empty() { t.to_string() } else { t.replace(from, to) })
        }
        "POSITION" => {
            let sub: Vec<char> = sf_text(arg(0)?)?.chars().collect();
            let t: Vec<char> = sf_text(arg(1)?)?.chars().collect();
            let start = match args.get(2) {
                None => 1,
                Some(v) => sf_count(v)?,
            };
            if start < 1 {
                return Err("POSITION start below 1 unconverted".into());
            }
            if sub.is_empty() {
                if args.len() > 2 {
                    return Err("POSITION of an empty string from a start unconverted".into());
                }
                Value::Int(1)
            } else {
                let from = (start - 1) as usize;
                let mut hit = 0i64;
                if from < t.len() {
                    for i in from..t.len() {
                        if t[i..].starts_with(&sub) {
                            hit = i as i64 + 1;
                            break;
                        }
                    }
                }
                Value::Int(hit)
            }
        }
        "OVERLAY" => {
            let t: Vec<char> = sf_text(arg(0)?)?.chars().collect();
            let r: Vec<char> = sf_text(arg(1)?)?.chars().collect();
            let from = sf_count(arg(2)?)?;
            let len = match args.get(3) {
                None => r.len() as i64,
                Some(v) => sf_count(v)?,
            };
            if from < 1 || len < 0 {
                return Err("OVERLAY bounds unconverted".into());
            }
            let from = ((from - 1) as usize).min(t.len());
            let end = (from + len as usize).min(t.len());
            let mut out: Vec<char> = t[..from].to_vec();
            out.extend_from_slice(&r);
            out.extend_from_slice(&t[end..]);
            Value::Text(out.into_iter().collect())
        }
        "HEX_ENCODE" | "BASE64_ENCODE" => {
            let t = sf_text(arg(0)?)?;
            if !t.is_ascii() {
                return Err(format!("{} of non-ASCII text unconverted", name));
            }
            Value::Text(if name == "HEX_ENCODE" {
                t.bytes().map(|b| format!("{:02X}", b)).collect()
            } else {
                sf_base64(t.as_bytes())
            })
        }
        "BIN_AND" | "BIN_OR" | "BIN_XOR" => {
            let mut acc = sf_count(arg(0)?)?;
            for v in &args[1..] {
                let n = sf_count(v)?;
                acc = match name {
                    "BIN_AND" => acc & n,
                    "BIN_OR" => acc | n,
                    _ => acc ^ n,
                };
            }
            Value::Int(acc)
        }
        "BIN_NOT" => Value::Int(!sf_count(arg(0)?)?),
        "BIN_SHL" | "BIN_SHR" => {
            let a = sf_count(arg(0)?)?;
            let n = sf_count(arg(1)?)?;
            if !(0..63).contains(&n) {
                return Err("a shift count outside 0..62 unconverted".into());
            }
            Value::Int(if name == "BIN_SHL" {
                a.checked_mul(1i64 << n).ok_or("BIN_SHL overflow unconverted")?
            } else {
                a >> n
            })
        }
        "MAXVALUE" | "MINVALUE" => {
            let mut best = arg(0)?;
            for v in &args[1..] {
                let o = value_cmp(v, best).ok_or("MAXVALUE / MINVALUE over incomparable kinds")?;
                if (name == "MAXVALUE" && o == std::cmp::Ordering::Greater)
                    || (name == "MINVALUE" && o == std::cmp::Ordering::Less)
                {
                    best = v;
                }
            }
            best.clone()
        }
        // HASH without an algorithm: the engine's WeakHashContext (Hash.cpp) -
        // a 64-bit ELF hash over the value's TEXT bytes (a number rendered as
        // text first: HASH(-7) hashes "-7" = 775; HASH('hello') = 7258927,
        // measured). Text here must be ASCII (its bytes are its characters in
        // every set); a two-argument HASH .. USING is unconverted.
        "HASH" => {
            if args.len() != 1 {
                return Err("HASH USING an algorithm unconverted".into());
            }
            let text: String = match arg(0)? {
                Value::Text(t) if t.is_ascii() => t.clone(),
                Value::Text(_) => return Err("HASH of non-ASCII text unconverted".into()),
                Value::Int(n) => n.to_string(),
                Value::Scaled(raw, sc) => sf_exact_text(*raw as i128, *sc),
                Value::Int128(raw, sc) => sf_exact_text(*raw, *sc),
                _ => return Err("HASH over this kind unconverted".into()),
            };
            let mut h: i64 = 0;
            for b in text.bytes() {
                h = (h << 4).wrapping_add(b as i64);
                let n = h & (0xF000_0000_0000_0000u64 as i64);
                if n != 0 {
                    h ^= n >> 56;
                }
                h &= !n;
            }
            Value::Int(h)
        }
        "DATEADD" => {
            let part = sf_part(arg(1)?)?;
            // a DATE's units are whole (1.5 DAY rounds to 2); a sub-day unit on
            // a TIMESTAMP / TIME scales the count to ticks first
            let count = if part <= 2 || part == 9 { sf_int_rounded(arg(0)?)? } else { 0 };
            sf_dateadd(count, part, arg(2)?, arg(0)?)?
        }
        "EXTRACT" => sf_extract(arg(0)?, arg(1)?)?,
        "DATEDIFF" => sf_datediff(sf_part(arg(0)?)?, arg(1)?, arg(2)?)?,
        "FIRST_DAY" => sf_first_last_day(sf_part(arg(0)?)?, arg(1)?, false)?,
        "LAST_DAY" => sf_first_last_day(sf_part(arg(0)?)?, arg(1)?, true)?,
        _ => return Err(format!("system function {} unconverted", name)),
    })
}

// ------------------------------------------------- statistical aggregates
//
// Ported from the interpreter (crates/wire: the variance fold and
// stat2_result), whose laws were measured digit for digit on 2196: the
// naive sum of squares (Sxx - Sx*Sx/n over n or n-1); an exact operand
// converts by DIVIDING by the power of ten (CVT_get_double, one rounding);
// VAR_SAMP / STDDEV_SAMP / COVAR_SAMP over fewer than two rows and every
// other function over none are NULL; a NaN variance's STDDEV stays NaN;
// CORR / REGR_* over a zero variance are NULL, REGR_R2 1 when only Y's
// variance is zero; REGR_INTERCEPT is ONE fused multiply-add (re-measured).
// An INT128 / DECFLOAT / text operand folds in the
// engine's DECIMAL128 path, unconverted here: the run fails.

/// LIST's result over its collected (WITHIN GROUP keys, text) items, as
/// measured on 2196: NULL over no value; scan order without an ordering;
/// DISTINCT sorted ascending and unique (b, a, c, a -> a,b,c); WITHIN GROUP
/// by its keys. Every order the engine's sort could decide - a tie between
/// two different values in the keys, DISTINCT over trailing blanks (PAD
/// SPACE) or non-ASCII text (a collation), DISTINCT beside an ordering -
/// fails the run instead of guessing.
fn list_result(mut items: Vec<(Vec<Value>, String)>, delim: Option<String>, distinct: bool, order: &[SortKey]) -> Result<Value, String> {
    if items.is_empty() {
        return Ok(Value::Null);
    }
    if distinct {
        if !order.is_empty() {
            return Err("LIST DISTINCT with an ordering unconverted".into());
        }
        if items.iter().any(|(_, t)| !t.is_ascii() || t.ends_with(' ')) {
            return Err("LIST DISTINCT over padded or non-ASCII text unconverted".into());
        }
        items.sort_by(|a, b| a.1.cmp(&b.1));
        items.dedup_by(|a, b| a.1 == b.1);
    } else if !order.is_empty() {
        if order.iter().any(|k| k.nulls.is_some()) {
            return Err("LIST WITHIN GROUP with a NULLS placement unconverted".into());
        }
        items.sort_by(|a, b| {
            for (i, k) in order.iter().enumerate() {
                let o = null_aware_cmp(&a.0[i], &b.0[i], k.desc);
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            std::cmp::Ordering::Equal
        });
        for w in items.windows(2) {
            let tie = w[0].0.iter().zip(&w[1].0).all(|(x, y)| value_cmp(x, y) == Some(std::cmp::Ordering::Equal)
                || (matches!(x, Value::Null) && matches!(y, Value::Null)));
            if tie && w[0].1 != w[1].1 {
                return Err("LIST WITHIN GROUP ties (the sort's order) unconverted".into());
            }
        }
    }
    let d = delim.unwrap_or_else(|| ",".to_string());
    Ok(Value::Text(items.into_iter().map(|(_, t)| t).collect::<Vec<_>>().join(&d)))
}

/// One ordered-set comparison (slice 72): the engine's WITHIN GROUP
/// sort - the collation's key where the order is collated, the
/// trimmed value otherwise, and ties by the raw bytes ASCENDING in
/// BOTH directions (P72: 'a' before 'a ' under DESC too - this is a
/// directed sort, not a sorted-then-reversed one). A collated order
/// never reaches here (the route declines collated relations), so
/// the primary is the trimmed bytes; an unorderable pair (a NaN)
/// trips INCOMPARABLE for the run to refuse.
fn pct_cmp(a: &Value, b: &Value, desc: bool) -> std::cmp::Ordering {
    match (a, b) {
        (Value::Text(x), Value::Text(y)) => {
            let p = x.trim_end_matches(' ').cmp(y.trim_end_matches(' '));
            (if desc { p.reverse() } else { p })
                .then_with(|| x.as_bytes().cmp(y.as_bytes()))
        }
        _ => {
            let o = value_cmp(a, b).unwrap_or(std::cmp::Ordering::Equal);
            if desc { o.reverse() } else { o }
        }
    }
}

/// The ordered-set percentile over the group's sort-key values
/// (slice 72): NULLs drop out, an empty set is NULL - before any
/// fraction check (the engine validates once a row is folded, so an
/// out-of-range fraction over an empty set is NULL, not a raise -
/// P72D), a NULL fraction is NULL, and an out-of-range or
/// non-numeric fraction refuses for the interpreter's raise. CONT
/// interpolates the fused rank 1 + frac*(n-1) in DOUBLE (the
/// interpreter's mul_add law); DISC picks ceil(frac*n), keeping its
/// type. CONT over a non-numeric order refuses (the engine's
/// must-be-numeric raise - the interpreter's prepare answers it),
/// as do INT128 / DECFLOAT orders (its decimal128 arm) and, for
/// DISC, any order that is neither scalar nor temporal.
fn percentile_result(
    name: &str,
    frac: Option<Value>,
    vals: Vec<Value>,
    desc: bool,
) -> Result<Value, String> {
    let Some(frac) = frac else { return Ok(Value::Null) }; // no rows
    if matches!(frac, Value::Null) {
        return Ok(Value::Null); // a NULL fraction
    }
    let mut vals: Vec<Value> = vals.into_iter().filter(|v| !matches!(v, Value::Null)).collect();
    if vals.is_empty() {
        return Ok(Value::Null); // an empty set - unvalidated
    }
    let f = stat_f64(&frac).map_err(|_| "a PERCENTILE fraction of this type unconverted".to_string())?;
    if !(0.0..=1.0).contains(&f) {
        return Err("a PERCENTILE fraction outside [0, 1] unconverted".into());
    }
    let cont = name == "PERCENTILE_CONT";
    if cont {
        for v in &vals {
            stat_f64(v).map_err(|_| "PERCENTILE_CONT over this ordered type unconverted".to_string())?;
        }
    } else {
        for v in &vals {
            match v {
                Value::Int(_)
                | Value::Scaled(..)
                | Value::Double(_)
                | Value::Float(_)
                | Value::Text(_)
                | Value::Date(_)
                | Value::Time(_)
                | Value::Timestamp(..)
                | Value::Bool(_) => {}
                _ => return Err("PERCENTILE_DISC over this ordered type unconverted".into()),
            }
        }
    }
    vals.sort_by(|a, b| pct_cmp(a, b, desc));
    let n = vals.len() as i64;
    if !cont {
        let crn = ((f * n as f64).ceil() as i64).max(1);
        let idx = (crn - 1).clamp(0, n - 1) as usize;
        return Ok(vals[idx].clone());
    }
    let fs: Vec<f64> = vals
        .iter()
        .map(stat_f64)
        .collect::<Result<_, _>>()
        .map_err(|_| "PERCENTILE_CONT over this ordered type unconverted".to_string())?;
    let rn = f.mul_add((n - 1) as f64, 1.0);
    let frn = rn.floor() as i64;
    let crn = rn.ceil() as i64;
    let at = |pos: i64| -> f64 { fs[(pos - 1).clamp(0, n - 1) as usize] };
    Ok(Value::Double(if frn == crn {
        at(frn)
    } else {
        // acc = v[frn]*(crn-rn); acc = fma(v[crn], rn-frn, acc)
        let acc = at(frn) * (crn as f64 - rn);
        at(crn).mul_add(rn - frn as f64, acc)
    }))
}

/// The four hypothetical-set aggregate verbs (slice 73).
fn is_hypo_verb(name: &str) -> bool {
    matches!(name, "RANK" | "DENSE_RANK" | "PERCENT_RANK" | "CUME_DIST")
}

/// Is this the value a NULL key's zeroed data reads as - 0 of a
/// numeric type, an empty or all-blank text, FALSE, the zero DATE,
/// midnight, the zero TIMESTAMP? See [hypo_cmp].
fn hypo_zero(v: &Value) -> bool {
    match v {
        Value::Int(i) | Value::Scaled(i, _) => *i == 0,
        Value::Double(d) => *d == 0.0,
        Value::Float(f) => *f == 0.0,
        Value::Text(t) => t.trim_end_matches(' ').is_empty(),
        Value::Bool(b) => !*b,
        Value::Date(d) => *d == 0,
        Value::Time(t) => *t == 0,
        Value::Timestamp(d, t) => *d == 0 && *t == 0,
        _ => false,
    }
}

/// The family a hypothetical-set value sorts in: a direct argument
/// must be of its key's own family (or NULL) for this executor to
/// place it - the engine CONVERTS across families (`'2'` for an
/// INTEGER key), which is the interpreter's to refuse or serve.
/// None is a kind this fold does not order (INT128, DECFLOAT, the
/// zoned temporals, a blob).
fn hypo_family(v: &Value) -> Option<u8> {
    Some(match v {
        Value::Int(_) | Value::Scaled(..) | Value::Double(_) | Value::Float(_) => 0,
        Value::Text(_) => 1,
        Value::Bool(_) => 2,
        Value::Date(_) => 3,
        Value::Time(_) => 4,
        Value::Timestamp(..) => 5,
        _ => return None,
    })
}

/// Where a key tuple `a` sorts relative to `b` under a
/// hypothetical-set aggregate's WITHIN GROUP keys - Less when `a`
/// comes first (slice 73; the interpreter's law, measured on the
/// engine over NUMERIC, VARCHAR, DATE, TIMESTAMP and BOOLEAN keys).
/// Values compare by value, DESC reversing. Under the direction's
/// DEFAULT placement (ASC NULLS FIRST, DESC NULLS LAST, written or
/// not) a NULL is a PEER of the zero value ([hypo_zero]) and
/// otherwise sorts at its default end; under the other placement a
/// NULL sits at that end and is the peer of nothing but a NULL. An
/// unorderable pair is an Err for the run to refuse.
fn hypo_cmp(a: &[Value], b: &[Value], order: &[SortKey]) -> Result<std::cmp::Ordering, String> {
    use std::cmp::Ordering;
    for ((x, y), k) in a.iter().zip(b).zip(order) {
        let nulls_first = k.nulls.unwrap_or(!k.desc);
        let default = nulls_first != k.desc;
        let null_side = if nulls_first { Ordering::Less } else { Ordering::Greater };
        let o = match (matches!(x, Value::Null), matches!(y, Value::Null)) {
            (true, true) => Ordering::Equal,
            (true, false) if default && hypo_zero(y) => Ordering::Equal,
            (false, true) if default && hypo_zero(x) => Ordering::Equal,
            (true, false) => null_side,
            (false, true) => null_side.reverse(),
            (false, false) => {
                let o = value_cmp(x, y)
                    .ok_or_else(|| "a hypothetical-set comparison of these values unconverted".to_string())?;
                if k.desc { o.reverse() } else { o }
            }
        };
        if o != Ordering::Equal {
            return Ok(o);
        }
    }
    Ok(Ordering::Equal)
}

/// The hypothetical-set finish (slice 73): where the constant row
/// `hyp` would place among the group's key tuples - RANK counts the
/// rows BEFORE it (+1), DENSE_RANK the distinct tuples before it
/// (+1), PERCENT_RANK the rows before it over the row count,
/// CUME_DIST the rows before or tied with it, plus itself, over the
/// count plus one. No rows (`hyp` None - the arguments never
/// evaluated) is 1 / 1 / 0 / 1. Refused for the interpreter: a value
/// of a kind this fold does not order, a NaN, and every argument the
/// engine's cast to the key's type could change or refuse (see the
/// loop below) - another family, a finer scale, a wide value, a text
/// longer than the key's stored values, an all-NULL key column.
fn hypo_result(
    name: &str,
    hyp: Option<Vec<Value>>,
    keyed: Vec<Vec<Value>>,
    order: &[SortKey],
) -> Result<Value, String> {
    use std::cmp::Ordering;
    let n = keyed.len();
    let Some(hyp) = hyp else {
        return Ok(match name {
            "RANK" | "DENSE_RANK" => Value::Int(1),
            "PERCENT_RANK" => Value::Double(0.0),
            _ => Value::Double(1.0),
        });
    };
    let nan = |v: &Value| match v {
        Value::Double(d) => d.is_nan(),
        Value::Float(f) => f.is_nan(),
        _ => false,
    };
    // THE ENGINE CASTS each argument to its key's declared type before
    // it compares (measured: CUME_DIST(19.6) over a BIGINT key places
    // 20, RANK(100000) over a SMALLINT is 22003, a text longer than its
    // key 22001, RANK('20') over a BIGINT converts). This fold has the
    // key's VALUES, not its declaration, so it serves only where that
    // cast provably changes nothing and refuses the rest for the
    // interpreter, which holds the descriptor and casts.
    for (i, h) in hyp.iter().enumerate() {
        if matches!(h, Value::Null) {
            for k in &keyed {
                if !matches!(k[i], Value::Null) && (hypo_family(&k[i]).is_none() || nan(&k[i])) {
                    return Err("a hypothetical-set key of this type unconverted".into());
                }
            }
            continue;
        }
        let hf = hypo_family(h)
            .filter(|_| !nan(h))
            .ok_or_else(|| "a hypothetical-set argument of this type unconverted".to_string())?;
        let mut witness = false;
        let mut text_room = 0usize;
        for k in &keyed {
            let v = &k[i];
            if matches!(v, Value::Null) {
                continue;
            }
            let kf = hypo_family(v)
                .filter(|_| !nan(v))
                .ok_or_else(|| "a hypothetical-set key of this type unconverted".to_string())?;
            if hf != kf {
                return Err("a hypothetical-set argument outside its key's family unconverted".into());
            }
            witness = true;
            match (v, h) {
                // an exact key: the argument must already sit at the
                // key's scale and inside the narrowest exact type's
                // range, so neither a rounding nor an overflow is owed
                (Value::Int(_) | Value::Scaled(..), _) => {
                    let ks = match v {
                        Value::Scaled(_, s) => *s,
                        _ => 0,
                    };
                    let (raw, hs) = match h {
                        Value::Int(n) => (*n as i128, 0i8),
                        Value::Scaled(r, s) => (*r as i128, *s),
                        _ => return Err("an approximate hypothetical-set argument beside an exact key unconverted".into()),
                    };
                    if hs < ks {
                        return Err("a hypothetical-set argument finer than its key's scale unconverted".into());
                    }
                    let at_key = 10i128
                        .checked_pow((hs - ks) as u32)
                        .and_then(|m| raw.checked_mul(m))
                        .ok_or_else(|| "a hypothetical-set argument past its key's range unconverted".to_string())?;
                    if at_key.abs() > i16::MAX as i128 {
                        return Err("a hypothetical-set argument past its key's range unconverted".into());
                    }
                }
                // a FLOAT key: only an integer a single holds exactly
                (Value::Float(_), Value::Int(n)) if n.abs() < (1 << 24) => {}
                (Value::Float(_), _) => {
                    return Err("a hypothetical-set argument beside a FLOAT key unconverted".into())
                }
                (Value::Text(t), _) => {
                    text_room = text_room.max(t.trim_end_matches(' ').chars().count());
                }
                _ => {}
            }
        }
        if !witness {
            return Err("a hypothetical-set argument beside an all-NULL key unconverted".into());
        }
        // a text argument fits its key for sure only when a stored
        // value is at least as long
        if let Value::Text(t) = h {
            if t.trim_end_matches(' ').chars().count() > text_room {
                return Err("a hypothetical-set text argument longer than its key's values unconverted".into());
            }
        }
    }
    let mut before: Vec<&Vec<Value>> = Vec::new();
    let mut upto = 0usize;
    for k in &keyed {
        match hypo_cmp(k, &hyp, order)? {
            Ordering::Less => {
                before.push(k);
                upto += 1;
            }
            Ordering::Equal => upto += 1,
            Ordering::Greater => {}
        }
    }
    Ok(match name {
        "RANK" => Value::Int(before.len() as i64 + 1),
        "DENSE_RANK" => {
            let mut distinct: Vec<&Vec<Value>> = Vec::new();
            for k in before {
                let mut seen = false;
                for d in &distinct {
                    if hypo_cmp(d, k, order)? == Ordering::Equal {
                        seen = true;
                        break;
                    }
                }
                if !seen {
                    distinct.push(k);
                }
            }
            Value::Int(distinct.len() as i64 + 1)
        }
        "PERCENT_RANK" => Value::Double(if n == 0 { 0.0 } else { before.len() as f64 / n as f64 }),
        _ => Value::Double((upto + 1) as f64 / (n + 1) as f64),
    })
}

/// (is it two-argument, argument count) of a statistical aggregate name
fn stat_kind(name: &str) -> Option<(bool, usize)> {
    Some(match name {
        "VAR_POP" | "VAR_SAMP" | "STDDEV_POP" | "STDDEV_SAMP" => (false, 1),
        "COVAR_POP" | "COVAR_SAMP" | "CORR" | "REGR_AVGX" | "REGR_AVGY" | "REGR_COUNT"
        | "REGR_INTERCEPT" | "REGR_R2" | "REGR_SLOPE" | "REGR_SXX" | "REGR_SXY" | "REGR_SYY" => (true, 2),
        _ => return None,
    })
}

fn stat_f64(v: &Value) -> Result<f64, String> {
    match v {
        Value::Int(n) => Ok(*n as f64),
        Value::Scaled(raw, s) => Ok(if *s >= 0 {
            *raw as f64 * 10f64.powi(*s as i32)
        } else {
            *raw as f64 / 10f64.powi(-(*s as i32))
        }),
        Value::Double(d) => Ok(*d),
        Value::Float(f) => Ok(*f as f64),
        _ => Err("a statistical aggregate over this operand (the DECIMAL128 path) unconverted".into()),
    }
}

fn stat_result(name: &str, n: i64, sx: f64, sxx: f64, sy: f64, syy: f64, sxy: f64) -> Value {
    let nf = n as f64;
    match name {
        "VAR_POP" | "VAR_SAMP" | "STDDEV_POP" | "STDDEV_SAMP" => {
            let sample = matches!(name, "VAR_SAMP" | "STDDEV_SAMP");
            if n == 0 || (sample && n < 2) {
                return Value::Null;
            }
            let ssd = sxx - sx * sx / nf;
            let var = if sample { ssd / (n - 1) as f64 } else { ssd / nf };
            return Value::Double(match name {
                "VAR_POP" | "VAR_SAMP" => var,
                _ if var.is_nan() => var,
                _ => var.max(0.0).sqrt(),
            });
        }
        "REGR_COUNT" => return Value::Int(n),
        "COVAR_SAMP" => {
            return if n < 2 { Value::Null } else { Value::Double((sxy - sy * sx / nf) / (n - 1) as f64) };
        }
        _ => {}
    }
    if n == 0 {
        return Value::Null;
    }
    let var_pop_x = (sxx - sx * sx / nf) / nf;
    let var_pop_y = (syy - sy * sy / nf) / nf;
    let covar_pop = (sxy - sy * sx / nf) / nf;
    let avg_x = sx / nf;
    let avg_y = sy / nf;
    let slope = covar_pop / var_pop_x;
    let sq = var_pop_x.sqrt() * var_pop_y.sqrt();
    let corr = covar_pop / sq;
    match name {
        "COVAR_POP" => Value::Double(covar_pop),
        "CORR" => if sq == 0.0 { Value::Null } else { Value::Double(corr) },
        "REGR_AVGX" => Value::Double(avg_x),
        "REGR_AVGY" => Value::Double(avg_y),
        // FUSED: the engine's build computes `avgY - slope * avgX` as one
        // multiply-add (re-measured on 2196, 2026-10-10: X {1,2,4} / Y {1,2,3}
        // answers 0.5000000000000003, the fused bits; an earlier build answered
        // ...02, the two-rounding form)
        "REGR_INTERCEPT" => if var_pop_x == 0.0 { Value::Null } else { Value::Double((-slope).mul_add(avg_x, avg_y)) },
        "REGR_R2" => {
            if var_pop_x == 0.0 {
                Value::Null
            } else if var_pop_y == 0.0 {
                Value::Double(1.0)
            } else if sq == 0.0 {
                Value::Null
            } else {
                Value::Double(corr * corr)
            }
        }
        "REGR_SLOPE" => if var_pop_x == 0.0 { Value::Null } else { Value::Double(covar_pop / var_pop_x) },
        "REGR_SXX" => Value::Double(nf * var_pop_x),
        "REGR_SXY" => Value::Double(nf * covar_pop),
        "REGR_SYY" => Value::Double(nf * var_pop_y),
        _ => Value::Null,
    }
}

fn num_parts(v: &Value) -> Option<(i128, i8)> {
    match v {
        Value::Int(n) => Some((*n as i128, 0)),
        Value::Scaled(raw, s) => Some((*raw as i128, *s)),
        Value::Int128(raw, s) => Some((*raw, *s)),
        _ => None,
    }
}

/// Build an exact-numeric Value from (raw, scale): INT64-backed
/// (Int/Scaled) while it fits i64, INT128 past it.
fn mk_num(raw: i128, scale: i8) -> Value {
    match i64::try_from(raw) {
        Ok(r) => scaled(r, scale),
        Err(_) => Value::Int128(raw, scale),
    }
}

/// Move an exact `(raw, scale)` value to `to`, rounding HALF AWAY FROM
/// ZERO where digits are lost - the engine's implicit-conversion rule
/// (the mirror of the wire server's `rescale`).
fn exe_rescale(raw: i128, from: i8, to: i8) -> Option<i128> {
    if from == to {
        return Some(raw);
    }
    let shift = (from - to) as i32; // scales are NEGATIVE for decimals
    if shift > 0 {
        raw.checked_mul(10i128.checked_pow(shift as u32)?)
    } else {
        let pow = 10i128.checked_pow((-shift) as u32)?;
        let q = raw / pow;
        let r = raw % pow;
        Some(if 2 * r.unsigned_abs() >= pow as u128 {
            q + raw.signum()
        } else {
            q
        })
    }
}

/// Sums and differences of dates, times and timestamps (ArithmeticNode's
/// addDateTime family, measured on 2182): a date and a number of days,
/// rounded to whole ones; a time and seconds, within its day; a timestamp
/// and days to nine decimals; a date and a time; and the difference of two
/// of a kind - days, days to nine decimals, seconds to four.
fn temporal_arith(verb: u8, l: &Value, r: &Value) -> Result<Value, String> {
    const DAY: i128 = 864_000_000;
    let declined = || "arithmetic of these temporal values - unconverted".to_string();
    let plus = verb == blr::ADD;
    if !plus && verb != blr::SUBTRACT {
        return Err(declined());
    }
    // a number at a scale, as MOV_get_int64 rounds it: half away from nought
    let number = |v: &Value, scale: i8| -> Option<i128> {
        if let Value::Double(d) = v {
            let x = d * 10f64.powi(-(scale as i32));
            return (x.abs() < 1e15).then(|| x.round() as i128);
        }
        let (raw, from) = num_parts(v)?;
        if raw.unsigned_abs() >= 1 << 62 {
            return None;
        }
        if from >= scale {
            return raw.checked_mul(10i128.checked_pow((from - scale) as u32)?);
        }
        let by = 10i128.checked_pow((scale - from) as u32)?;
        Some((raw.abs() * 2 + by) / (2 * by) * raw.signum())
    };
    // 0001-01-01 .. 9999-12-31
    let day = |d: i128| -> Result<i32, String> {
        i32::try_from(d).ok().filter(|d| (-678_575..=2_973_483).contains(d)).ok_or_else(|| "a date out of range - unconverted".to_string())
    };
    let ticks = |d: &i32, t: &u32| *d as i128 * DAY + *t as i128;
    Ok(match (l, r) {
        (Value::Date(d), Value::Time(t)) | (Value::Time(t), Value::Date(d)) if plus => Value::Timestamp(*d, *t),
        (Value::Date(a), Value::Date(b)) if !plus => Value::Int(*a as i64 - *b as i64),
        (Value::Time(a), Value::Time(b)) if !plus => Value::Scaled(*a as i64 - *b as i64, -4),
        (Value::Timestamp(ad, at), Value::Timestamp(bd, bt)) if !plus => {
            let n = (ticks(ad, at) - ticks(bd, bt)) * 1_000_000_000;
            Value::Scaled(((n.abs() * 2 + DAY) / (2 * DAY) * n.signum()) as i64, -9)
        }
        _ => {
            let first = !matches!(l, Value::Int(_) | Value::Scaled(..) | Value::Int128(..) | Value::Double(_));
            if !first && !plus {
                return Err(declined());
            }
            let (v, n) = if first { (l, r) } else { (r, l) };
            let sign = if plus { 1 } else { -1 };
            match v {
                Value::Date(d) => Value::Date(day(*d as i128 + sign * number(n, 0).ok_or_else(declined)?)?),
                Value::Time(t) => {
                    let at = *t as i128 + sign * number(n, -4).ok_or_else(declined)?;
                    Value::Time(at.rem_euclid(DAY) as u32)
                }
                Value::Timestamp(d, t) => {
                    let days = number(n, -9).ok_or_else(declined)?;
                    let part = days * DAY;
                    let part = (part.abs() * 2 + 1_000_000_000) / 2_000_000_000 * part.signum();
                    let at = ticks(d, t) + sign * part;
                    Value::Timestamp(day(at.div_euclid(DAY))?, at.rem_euclid(DAY) as u32)
                }
                _ => return Err(declined()),
            }
        }
    })
}

/// Dialect-3 exact-numeric arithmetic, byte-identical to the wire
/// server's `numeric_bin`: `+`/`-` align to the finer (more negative)
/// scale, `*` adds scales, `/` scales the dividend up by `2*|s2|` and
/// the result scale is `s1 + s2`. Every step is checked (a past-i128
/// intermediate is the engine's integer overflow).
fn exe_numeric_bin(r1: i128, s1: i8, verb: u8, r2: i128, s2: i8) -> Result<(i128, i8), String> {
    let pow = |k: u32| 10i128.checked_pow(k).ok_or_else(|| "integer overflow".to_string());
    let align = |r: i128, k: u32| -> Result<i128, String> {
        r.checked_mul(pow(k)?).ok_or_else(|| "integer overflow".to_string())
    };
    Ok(match verb {
        blr::ADD | blr::SUBTRACT => {
            let sr = s1.min(s2);
            let a = align(r1, (s1 - sr) as u32)?;
            let b = align(r2, (s2 - sr) as u32)?;
            let r = if verb == blr::ADD { a.checked_add(b) } else { a.checked_sub(b) };
            // (past INT128 itself: Int128::overflow - under
            // isc_arith_except, the narrowing's vector)
            (r.ok_or(INT128_NARROWED)?, sr)
        }
        blr::MULTIPLY => (r1.checked_mul(r2).ok_or(INT128_NARROWED)?, s1 + s2),
        blr::DIVIDE => {
            if r2 == 0 {
                return Err("integer divide by zero".into());
            }
            let scaled = align(r1, (-2 * s2 as i32) as u32)?;
            (scaled.checked_div(r2).ok_or(INT128_NARROWED)?, s1 + s2)
        }
        _ => return Err("unexpected arithmetic verb".into()),
    })
}

/// Coerce an exact-numeric value to a target message/variable slot's
/// scale - the engine's implicit conversion on assignment. A non-numeric
/// value or a non-numeric (or unknown) target slot passes through.
/// Coerce a call ARGUMENT to a callee parameter slot - the numeric
/// rescale/width of [coerce_num], then CHAR padding / VARCHAR width for a
/// text parameter (the engine's implicit conversion at the call boundary;
/// a single-byte width - multibyte CHAR padding in a nested call is a
/// recorded boundary).
/// A value into a nested routine's parameter: [coerce_arg], the width
/// counted in characters of the slot's set and an overflow raised with
/// both lengths, as the engine names them.
fn coerce_parameter(v: Value, slot: &MsgSlot) -> Result<Value, String> {
    let v = coerce_bool(v, Some(slot))?;
    let v = coerce_approx(v, Some(slot))?;
    let v = coerce_num(v, Some(slot))?;
    if let (Value::Text(t), blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2) = (&v, slot.dtype) {
        let bpc = fire_crab_ods::intl::bytes_per_char(fire_crab_ods::intl::charset_id(slot.ttype as i16)).max(1) as usize;
        let width = slot.length as usize / bpc;
        if t.trim_end_matches(text_fill(slot)).chars().count() > width {
            return Err(format!("{}{}, actual {}", TRUNCATED, width, t.chars().count()));
        }
    }
    coerce_text(v, Some(slot))
}

fn coerce_arg(v: Value, slot: &MsgSlot) -> Result<Value, String> {
    let v = coerce_bool(v, Some(slot))?;
    let v = coerce_approx(v, Some(slot))?;
    let v = coerce_num(v, Some(slot))?;
    if let Value::Text(t) = &v {
        let declared = slot.length as usize;
        match slot.dtype {
            blr::DT_TEXT | blr::DT_TEXT2 => {
                if t.chars().count() > declared {
                    return Err("string right truncation".into());
                }
                let mut s = t.clone();
                while s.chars().count() < declared {
                    s.push(' ');
                }
                return Ok(Value::Text(s));
            }
            blr::DT_VARYING | blr::DT_VARYING2 => {
                if t.chars().count() > declared {
                    return Err("string right truncation".into());
                }
                return Ok(v);
            }
            _ => {}
        }
    }
    Ok(v)
}

/// An assignment into a TEXT variable or output: the engine's MOV_move
/// into the slot's descriptor. A text value that fits is kept - blanks
/// past the width dropped, a CHAR padded to it (measured: `X = 'ab'`
/// into a CHAR(5) local makes `X || '|'` 'ab   |', where this answered
/// 'ab|'). Everything else - a non-blank overflow (the engine's 22001,
/// whose vector names both lengths), a non-text value (a number
/// rendered into text is the 22018 conversion error when it does not
/// fit) - is NOT this executor's to convert: it refuses, and the source
/// interpreter, which casts into the declared type and knows the
/// statement's position, answers it.
/// The text of a scaled integer (cvt.cpp's `integer_to_text`): the point
/// where the scale puts it, `0.0050`, `-0.5`; zeros appended for a scale
/// above nought.
fn scaled_text(raw: i64, sc: i8) -> String {
    if sc >= 0 {
        return format!("{}{}", raw, "0".repeat(sc as usize));
    }
    let digits = (-(sc as i32)) as usize;
    let (abs, pow) = (raw.unsigned_abs() as u128, 10u128.pow(digits as u32));
    format!("{}{}.{:0width$}", if raw < 0 { "-" } else { "" }, abs / pow, abs % pow, width = digits)
}

/// Whether `v` is already what the conversions of an assignment
/// ([coerce_bool] .. [coerce_temporal]) would leave in `slot`: a loop
/// assigns millions of values that need none of them.
fn fits_as_it_is(v: &Value, slot: &MsgSlot) -> bool {
    let holds = |raw: i64| match slot.dtype {
        blr::DT_SHORT => i16::try_from(raw).is_ok(),
        blr::DT_LONG => i32::try_from(raw).is_ok(),
        dt => dt == blr::DT_INT64,
    };
    match v {
        Value::Null => true,
        Value::Int(n) => slot.scale == 0 && holds(*n),
        Value::Scaled(raw, scale) => *scale != 0 && *scale == slot.scale && holds(*raw),
        Value::Text(t) => {
            matches!(slot.dtype, blr::DT_VARYING | blr::DT_VARYING2) && {
                let bpc = fire_crab_ods::intl::bytes_per_char(fire_crab_ods::intl::charset_id(slot.ttype as i16)).max(1) as usize;
                // (no more bytes than characters allowed: no need to count)
                t.len() <= slot.length as usize / bpc
            }
        }
        Value::Double(_) => slot.dtype == blr::DT_DOUBLE,
        Value::Bool(_) => slot.dtype == blr::DT_BOOL,
        Value::Date(_) => slot.dtype == blr::DT_SQL_DATE,
        Value::Time(_) => slot.dtype == blr::DT_SQL_TIME,
        Value::Timestamp(..) => slot.dtype == blr::DT_TIMESTAMP,
        _ => false,
    }
}

/// What a fixed text is padded with, and what may be cut off one: the zero
/// octet for OCTETS, a blank in every other set (CVT_move's fill_char).
fn text_fill(slot: &MsgSlot) -> char {
    if slot.ttype & 0xFF == 1 { '\0' } else { ' ' }
}

fn coerce_text(v: Value, slot: Option<&MsgSlot>) -> Result<Value, String> {
    let Some(slot) = slot else { return Ok(v) };
    let (pad, bytes) = match slot.dtype {
        blr::DT_TEXT | blr::DT_TEXT2 => (true, slot.length as usize),
        blr::DT_VARYING | blr::DT_VARYING2 => (false, slot.length as usize),
        _ => return Ok(v),
    };
    let temporal = matches!(v, Value::Date(_) | Value::Time(_) | Value::Timestamp(..));
    let (t, number) = match v {
        Value::Null => return Ok(v),
        Value::Text(t) => (t, false),
        // an exact number is its text (cvt.cpp's integer_to_text)
        Value::Int(n) => (n.to_string(), true),
        Value::Scaled(raw, sc) => (scaled_text(raw, sc), true),
        // as the CAST of one is
        Value::Date(_) | Value::Time(_) | Value::Timestamp(..) => {
            let t = v.render();
            let width = bytes / fire_crab_ods::intl::bytes_per_char(fire_crab_ods::intl::charset_id(slot.ttype as i16)).max(1) as usize;
            if t.len() > width {
                return Err(format!("{}{}, actual {}", TRUNCATED, width, t.len()));
            }
            (t, true)
        }
        _ => return Err("an assignment to text of a value that is no text and no exact number - unconverted".into()),
    };
    let bpc = fire_crab_ods::intl::bytes_per_char(fire_crab_ods::intl::charset_id(slot.ttype as i16))
        .max(1) as usize;
    let width = bytes / bpc;
    // (a number longer than the target's BYTES is a conversion error, one
    // that has the bytes and not the characters a truncation: measured)
    if number && !temporal && t.len() > bytes {
        return Err(format!("conversion error from string \"{}\"", t));
    }
    let chars: Vec<char> = t.chars().collect();
    let mut out: String = if chars.len() > width {
        if number || chars[width..].iter().any(|&c| c != text_fill(slot)) {
            // (counted in characters, whatever was cut off)
            return Err(format!("{}{}, actual {}", TRUNCATED, width, chars.len()));
        }
        chars[..width].iter().collect()
    } else {
        t
    };
    if pad {
        let n = out.chars().count();
        out.extend(std::iter::repeat_n(text_fill(slot), width.saturating_sub(n)));
    }
    Ok(Value::Text(out))
}

/// An assignment into a DATE / TIME / TIMESTAMP / WITH TIME ZONE slot:
/// a value of that very kind (or NULL) moves as it is; any other - a text
/// to parse, a timestamp to narrow, a zoned value across the zone boundary -
/// is a conversion this executor does not make, and it refuses so the
/// source interpreter answers it.
fn coerce_temporal(v: Value, slot: Option<&MsgSlot>) -> Result<Value, String> {
    // a string into a DATE, a TIME or a TIMESTAMP: CVT_string_to_datetime
    if let (Some(dt @ (blr::DT_SQL_DATE | blr::DT_SQL_TIME | blr::DT_TIMESTAMP)), Value::Text(t)) = (slot.map(|s| s.dtype), &v) {
        use cvt_datetime::{string_to_datetime_why, CvtFail, ExpectTemporal};
        let expect = match dt {
            blr::DT_SQL_DATE => ExpectTemporal::Date,
            blr::DT_SQL_TIME => ExpectTemporal::Time,
            _ => ExpectTemporal::Timestamp,
        };
        // 'NOW', 'TODAY', a date without its year: what the string says
        // depends on the clock, which this conversion is not given - read
        // under two clocks, a string that answers differently refuses
        let under = |now: (i32, u32)| string_to_datetime_why(t, expect, now, true);
        let (one, other) = (under((51544, 0)), under((59215, 432_100_000)));
        if one != other {
            return Err("a string that names the current date or time, assigned to a temporal - unconverted".into());
        }
        return match one {
            Ok((d, tm)) => Ok(match dt {
                blr::DT_SQL_DATE => Value::Date(d),
                blr::DT_SQL_TIME => Value::Time(tm),
                _ => Value::Timestamp(d, tm),
            }),
            Err(CvtFail::Conv) => Err(format!("conversion error from string \"{}\"", t)),
            Err(CvtFail::Range) => Err("a date out of range assigned from a string - unconverted".into()),
        };
    }
    // a date is midnight, a timestamp loses its other half (CVT_move); a TIME
    // into a TIMESTAMP takes the current date: the source path's
    let v = match (slot.map(|s| s.dtype), v) {
        (Some(blr::DT_TIMESTAMP), Value::Date(d)) => Value::Timestamp(d, 0),
        (Some(blr::DT_SQL_DATE), Value::Timestamp(d, _)) => Value::Date(d),
        (Some(blr::DT_SQL_TIME), Value::Timestamp(_, t)) => Value::Time(t),
        (_, v) => v,
    };
    let ok = match (slot.map(|s| s.dtype), &v) {
        (_, Value::Null) => true,
        (Some(blr::DT_SQL_DATE), Value::Date(_)) => true,
        (Some(blr::DT_SQL_TIME), Value::Time(_)) => true,
        (Some(blr::DT_TIMESTAMP), Value::Timestamp(..)) => true,
        (Some(blr::DT_TIME_TZ), Value::TimeTz(..)) => true,
        (Some(blr::DT_TIMESTAMP_TZ), Value::TimestampTz(..)) => true,
        (Some(blr::DT_SQL_DATE | blr::DT_SQL_TIME | blr::DT_TIMESTAMP), _) => false,
        // a zoned value into any other slot, or any other value into a
        // zoned slot, is the session-zone conversion this executor does
        // not make (a missing arm passed the wrong-kind value through,
        // which the send then carried under the slot's dtype)
        (Some(blr::DT_TIME_TZ | blr::DT_TIMESTAMP_TZ), _)
        | (Some(_), Value::TimeTz(..) | Value::TimestampTz(..)) => false,
        _ => true,
    };
    if ok {
        Ok(v)
    } else {
        Err("temporal assignment outside this executor".into())
    }
}

/// An assignment touching a BOOLEAN: one into a BOOLEAN slot must be a
/// BOOLEAN (the engine's text / number conversions into it are not made
/// here), and a BOOLEAN into another kind of slot (rendered 'TRUE' into a
/// text) is unconverted too - both fail the run.
fn coerce_bool(v: Value, slot: Option<&MsgSlot>) -> Result<Value, String> {
    let Some(dt) = slot.map(|s| s.dtype) else { return Ok(v) };
    // ...and a DECFLOAT by conversion: into a DECFLOAT slot anything the
    // CAST takes; out of one, the slot kind's own value (the chain below
    // still range- and width-checks it). Whatever does not convert fails
    // the run for the interpreter, which raises the engine's error.
    //
    // EXCEPT an approximate value into a DECFLOAT slot: a producer that
    // yields a DOUBLE where the slot is DECFLOAT took the wrong type
    // path - the statistical folds over INT128-backed inputs, which the
    // engine folds in decimal128 (aggplan 16: VAR_POP over a derived
    // SUM answers 0.87500000000000000 in double where the engine
    // answers 0.8750). Converting it here would serve the mistyped
    // value; refuse to the interpreter, which folds it in decimal.
    // (An explicit CAST of a runtime double still converts - that arm
    // is the user's conversion, not a producer's type.)
    match (dt, &v) {
        (_, Value::Null) => {}
        (blr::DT_DEC64, Value::DecFloat16(_)) | (blr::DT_DEC128, Value::DecFloat34(_)) => return Ok(v),
        (blr::DT_DEC64 | blr::DT_DEC128, Value::Double(_) | Value::Float(_)) => {
            return Err("an approximate value into a DECFLOAT slot unconverted".into())
        }
        (blr::DT_DEC64 | blr::DT_DEC128, _) => {
            return dec_cast_target(&v, dt == blr::DT_DEC128)
        }
        (_, Value::DecFloat16(x)) => {
            let d = fire_crab_ods::decfloat::decode_dec64(*x);
            return dec_to_slot_value(&d, slot);
        }
        (_, Value::DecFloat34(x)) => {
            let d = fire_crab_ods::decfloat::decode_dec128(*x);
            return dec_to_slot_value(&d, slot);
        }
        _ => {}
    }
    match (dt == blr::DT_BOOL, &v) {
        (_, Value::Null) => Ok(v),
        (true, Value::Bool(_)) => Ok(v),
        // CVT_get_boolean: the two words, blanks around them or not
        (true, Value::Text(t)) => match t.trim_matches(' ').to_ascii_uppercase().as_str() {
            "TRUE" => Ok(Value::Bool(true)),
            "FALSE" => Ok(Value::Bool(false)),
            _ => Err(format!("conversion error from string \"{}\"", t)),
        },
        (false, Value::Bool(b)) if matches!(dt, blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2) => {
            Ok(Value::Text(if *b { "TRUE" } else { "FALSE" }.into()))
        }
        (false, Value::Bool(_)) | (true, _) => Err("a BOOLEAN assignment unconverted".into()),
        _ => Ok(v),
    }
}

/// A number as the engine's double (CVT_get_double): the whole value as the
/// nearest one, then a single division by its power of ten.
fn as_double(v: &Value) -> Option<f64> {
    match v {
        Value::Double(d) => Some(*d),
        Value::Float(x) => Some(f64::from(*x)),
        Value::Int(n) => Some(*n as f64),
        Value::Scaled(raw, s) if (-22..=0).contains(s) => Some(*raw as f64 / 10f64.powi(-i32::from(*s))),
        // an INT128 is `Int128::toDouble`: its four 32-bit words summed in
        // doubles from the top one (signed) down, each step rounding - not
        // always the nearest double of the whole
        Value::Int128(raw, s) if (-22..=0).contains(s) => {
            let u = *raw as u128;
            let mut rc = f64::from((u >> 96) as u32 as i32);
            for shift in [64u32, 32, 0] {
                rc = rc * 4294967296.0 + f64::from((u >> shift) as u32);
            }
            Some(if *s == 0 { rc } else { rc / 10f64.powi(-i32::from(*s)) })
        }
        _ => None,
    }
}

/// An assignment touching the APPROXIMATE kinds: into a DOUBLE / FLOAT
/// slot an exact value moves as its double ([as_double]) and a FLOAT / DOUBLE widens or narrows; an approximate
/// value into an EXACT slot of up to eight bytes is scaled, moved by a half
/// and a little away from zero and cut (CVT_get_long, CVT_get_int64). A NaN,
/// an INT128 slot and text fail the run so the source interpreter answers.
fn coerce_approx(v: Value, slot: Option<&MsgSlot>) -> Result<Value, String> {
    let Some(dt) = slot.map(|s| s.dtype) else { return Ok(v) };
    let to_f64 = as_double;
    match (dt, &v) {
        (_, Value::Null) => Ok(v),
        (blr::DT_DOUBLE, _) => to_f64(&v).map(Value::Double).ok_or_else(|| "assignment into a DOUBLE unconverted".into()),
        (blr::DT_FLOAT, _) => to_f64(&v).map(|x| Value::Float(x as f32)).ok_or_else(|| "assignment into a FLOAT unconverted".into()),
        (blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64, Value::Double(_) | Value::Float(_))
            if to_f64(&v).is_some_and(|d| !d.is_nan()) && slot.is_some_and(|s| (-18..=0).contains(&s.scale)) =>
        {
            let (scale, away) = (slot.map_or(0, |s| s.scale), if matches!(v, Value::Float(_)) { 0.5 + 1e-5 } else { 0.5 + 1e-14 });
            let d = to_f64(&v).unwrap_or(0.0) * 10f64.powi(-i32::from(scale));
            let cut = if d > 0.0 { d + away } else { d - away }.trunc();
            let (low, high) = match dt {
                blr::DT_SHORT => (-32768.0, 32767.0),
                blr::DT_LONG => (-2147483648.0, 2147483647.0),
                _ => (-9223372036854775808.0, 9223372036854774784.0),
            };
            if !(low..=high).contains(&cut) {
                return Err("numeric value is out of range".into());
            }
            Ok(scaled(cut as i64, scale))
        }
        (blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 | blr::DT_INT128, Value::Double(_) | Value::Float(_)) => {
            Err("an approximate value into an exact slot unconverted".into())
        }
        _ => Ok(v),
    }
}

/// [coerce_num]'s refusal of an INT128-backed value that does not fit:
/// which error it is depends on the TYPE of what was narrowed, which an
/// assignment looks up ([Exec::narrowing_error]) and no other caller.
const NARROWED_UNKNOWN: &str = "a value past BIGINT narrowed into an integer - unconverted";

/// The number a text spells, where it is plain digits with a point or
/// without; one that begins with a letter spells none (CVT_decompose's
/// 22018). Any other spelling is the interpreter's.
fn text_exact(t: &str) -> Result<Value, String> {
    let s = t.trim_matches(' ');
    let (minus, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
    let plain = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
    if plain(whole) && plain(part) && whole.len() + part.len() <= 18 {
        let part = if digits.contains('.') { part } else { "" };
        let raw: i64 = format!("{whole}{part}").parse().map_err(|_| "a text that is no number unconverted")?;
        return Ok(scaled(if minus { -raw } else { raw }, -(part.len() as i8)));
    }
    // (INF and NAN are words some numbers know)
    if s.bytes().next().is_some_and(|b| b.is_ascii_alphabetic() && !b"iInN".contains(&b)) {
        return Err(format!("conversion error from string \"{}\"", t));
    }
    Err("a text of this spelling assigned to a number - unconverted".into())
}

fn coerce_num(v: Value, slot: Option<&MsgSlot>) -> Result<Value, String> {
    let (raw, from) = match num_parts(&v) {
        Some(p) => p,
        None => {
            // (it was let through: an INTEGER variable then held 'x1')
            return match (&v, slot.map(|s| s.dtype)) {
                (Value::Null, _) => Ok(v),
                (Value::Text(t), Some(blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 | blr::DT_INT128)) => coerce_num(text_exact(t)?, slot),
                (_, Some(blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 | blr::DT_INT128)) => {
                    Err("a value of this kind assigned to a number - unconverted".into())
                }
                _ => Ok(v),
            };
        }
    };
    let slot = match slot {
        Some(s) => s,
        None => return Ok(v),
    };
    match slot.dtype {
        blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 => {
            let r = exe_rescale(raw, from, slot.scale).ok_or("integer overflow")?;
            // the (rescaled) value must fit the target's storage width, or
            // the engine's "numeric value is out of range" (22003) - a
            // NUMERIC(9,2) is a LONG, so its raw must fit i32; INTEGER too
            let fits = match slot.dtype {
                blr::DT_SHORT => i16::try_from(r).is_ok(),
                blr::DT_LONG => i32::try_from(r).is_ok(),
                _ => i64::try_from(r).is_ok(),
            };
            if !fits {
                // An INT128 value narrowed is ANOTHER error in the engine
                // (Int128::toInt64 / toInteger: isc_arith_except with the
                // integer overflow) - and not always (a BIGINT * INTEGER
                // product answered *numeric value is out of range*,
                // P_MUL_WIDE). Which, this executor cannot tell: declined
                if matches!(v, Value::Int128(..)) {
                    return Err(NARROWED_UNKNOWN.into());
                }
                return Err("numeric value is out of range".into());
            }
            Ok(mk_num(r, slot.scale))
        }
        blr::DT_INT128 => {
            let r = exe_rescale(raw, from, slot.scale).ok_or("integer overflow")?;
            Ok(Value::Int128(r, slot.scale))
        }
        // a text or other target: no exact-numeric coercion here
        _ => Ok(v),
    }
}

/// Parse a stored procedure-BLR blob into a runnable [Request] -
/// the CMP pass of `cmp.cpp`, reduced to the slice-1 wrapper: version,
/// begin, messages, an inner begin holding declares + NULL-inits +
/// stall + the labeled body, the trailing EOF send.
thread_local! {
    /// THE READER'S VIEW the executor scans with: the attachment's own
    /// transaction ids (its uncommitted rows are visible to it) and, for a
    /// concurrency transaction, its isolation snapshot. None (a tool, a
    /// caller that sets nothing) is the committed-only reader.
    static READ_AS: std::cell::RefCell<Option<(fire_crab_ods::tra::OwnTx, Option<fire_crab_ods::tra::Snapshot>)>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `f` with the executor's scans reading as `own` / `snap` (see
/// [READ_AS]); the previous view is restored after.
pub fn with_read_view<T>(
    own: fire_crab_ods::tra::OwnTx,
    snap: Option<fire_crab_ods::tra::Snapshot>,
    f: impl FnOnce() -> T,
) -> T {
    let prev = READ_AS.with(|r| r.replace(Some((own, snap))));
    let out = f();
    READ_AS.with(|r| *r.borrow_mut() = prev);
    out
}

/// [visible_rows] under the current [READ_AS] view.
// (The executor passes NO descriptors: it presents each row through the
// format that row was written under, from the image, so the scan's own
// decode through the newest format was a second decode of every row that
// nothing read - a third of a full scan.)
fn visible_rows_now(
    file: &fire_crab_ods::Image,
    page_size: usize,
    rel: u16,
    descs: &[fire_crab_ods::Descriptor],
    tips: &TipChain,
) -> Vec<fire_crab_ods::tra::VisibleRow> {
    READ_AS.with(|r| match &*r.borrow() {
        None => visible_rows(file, page_size, rel, descs, tips),
        Some((own, snap)) => fire_crab_ods::tra::visible_rows_as(file, page_size, rel, descs, tips, own, snap.as_ref(), false)
            .unwrap_or_default(),
    })
}

/// [visible_rows_now] one row at a time
/// ([fire_crab_ods::tra::visible_rows_each]): the row's image is the
/// closure's to drop, so a scan holds what it keeps and nothing else.
fn visible_rows_now_each(
    file: &fire_crab_ods::Image,
    page_size: usize,
    rel: u16,
    pages: std::ops::Range<usize>,
    tips: &TipChain,
    each: &mut dyn FnMut(fire_crab_ods::tra::VisibleRow),
) -> bool {
    READ_AS.with(|r| {
        let none = fire_crab_ods::tra::OwnTx::none();
        let b = r.borrow();
        let (own, snap) = match &*b {
            None => (&none, None),
            Some((own, snap)) => (own, snap.as_ref()),
        };
        fire_crab_ods::tra::visible_rows_each(file, page_size, rel, pages, &[], tips, own, snap, false, each).unwrap_or(false)
    })
}

thread_local! {
    /// nested blr_function2 call depth, to bound recursion (each nested
    /// call builds a FRESH Exec, so the guard cannot live on the struct)
    static FN_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// A value expression stored on its own - `RDB$COMPUTED_BLR`: the
/// version byte, one expression, blr_eoc. A verb outside this
/// executor's surface is an Err, which the caller turns into "outside"
/// so the source interpreter runs the body instead.
pub fn parse_value_blr(blr_bytes: &[u8]) -> Result<Expr, String> {
    let mut p = P { cursors: Vec::new(), calls: Vec::new(), b: blr_bytes, i: 0, uses_generators: false, allow_writes: false, writes: false, rses: 0, field_target: None, trigger: false, order: Vec::new(), open: Vec::new(), loops: Vec::new(), series: Vec::new(), streamed: false, ahead: false, upsert: false, merging: false };
    if !p.version5()? {
        return Err("computed blr is not blr_version5 - unconverted".into());
    }
    p.expr()
}

pub fn parse(blr_bytes: &[u8]) -> Result<Request, String> {
    parse_as(blr_bytes, false)
}

/// [parse], with the WRITING statements admitted: `blr_for` under
/// `blr_marks` over `blr_modify` / `blr_erase` (a searched UPDATE or
/// DELETE) and `blr_internal_info` 5 (ROW_COUNT). Such a request runs
/// through [execute_writing] only, and what it writes lands in an
/// in-memory overlay and in the list of changes that call returns -
/// never in the file. [parse] keeps refusing them, so no caller that
/// serves answers from this executor meets a request whose writes it
/// would have to make durable.
pub fn parse_writing(blr_bytes: &[u8]) -> Result<Request, String> {
    parse_as(blr_bytes, true)
}

fn parse_as(blr_bytes: &[u8], allow_writes: bool) -> Result<Request, String> {
    let mut p = P { cursors: Vec::new(), calls: Vec::new(), b: blr_bytes, i: 0, uses_generators: false, allow_writes, writes: false, rses: 0, field_target: None, trigger: false, order: Vec::new(), open: Vec::new(), loops: Vec::new(), series: Vec::new(), streamed: false, ahead: false, upsert: false, merging: false };
    if !p.version5()? {
        return Err("not blr_version5 - unconverted".into());
    }
    if p.u8()? != blr::BEGIN {
        return Err("wrapper does not open with blr_begin".into());
    }
    let mut messages = Vec::new();
    while p.b.get(p.i) == Some(&blr::MESSAGE) {
        p.i += 1;
        let num = p.u8()?;
        let count = p.u16()?;
        let mut slots = Vec::new();
        for _ in 0..count {
            slots.push(p.msg_slot()?);
        }
        messages.push((num, slots));
    }
    // with input parameters the wrapper waits under blr_receive 0
    // before the inner begin - the EXE_start/EXE_receive handshake;
    // this synchronous executor binds message 0 up front, so the
    // receive is transparent
    if p.b.get(p.i) == Some(&blr::RECEIVE) {
        p.i += 1;
        let _msg = p.u8()?;
    }
    // the inner begin: declares + their NULL-inits (procedures
    // INTERLEAVE the two - declare, init, declare, init - the law the
    // dsql crate probed), stall, the labeled body
    if p.u8()? != blr::BEGIN {
        return Err("no inner blr_begin".into());
    }
    let mut subs = Vec::new();
    let mut declares = 0usize;
    let mut var_slots: Vec<Option<MsgSlot>> = Vec::new();
    let mut body = Vec::new();
    loop {
        match p.b.get(p.i) {
            Some(&blr::END) => {
                p.i += 1;
                break;
            }
            Some(&blr::DECLARE) => {
                p.i += 1;
                let var = p.u16()?;
                let slot = p.msg_slot()?;
                declares = declares.max(var as usize + 1);
                if var as usize >= var_slots.len() {
                    var_slots.resize(var as usize + 1, None);
                }
                var_slots[var as usize] = Some(slot);
            }
            Some(verb @ (205 | 207)) => {
                p.i += 1;
                subs.push(std::sync::Arc::new(p.sub_routine(*verb == 207)?));
            }
            None => return Err("BLR ends inside the body".into()),
            _ => body.push(p.stmt()?),
        }
    }
    // the trailing EOF send, the outer begin's close, blr_eoc
    let mut tail = Vec::new();
    loop {
        match p.b.get(p.i) {
            Some(&blr::END) => {
                p.i += 1;
                break;
            }
            None => return Err("BLR ends without the wrapper's end".into()),
            _ => tail.push(p.stmt()?),
        }
    }
    if p.u8()? != blr::EOC {
        return Err("wrapper does not close with blr_eoc".into());
    }
    if p.i != p.b.len() {
        return Err("bytes after blr_eoc".into());
    }
    let mut all = vec![Stmt::Begin(body)];
    all.extend(tail);
    // (the two begins made here are statements of the tree too, ahead of
    // every one parsed)
    let begin = std::mem::discriminant(&all[0]);
    let mut order = vec![(0, begin), (0, begin)];
    order.extend(p.order.iter().filter_map(|(at, kind)| kind.map(|k| (*at, k))));
    if order.len() != p.order.len() + 2 {
        order.clear(); // a statement that never finished: no order to trust
    }
    Ok(Request {
        messages,
        declares,
        var_slots,
        body: Stmt::Begin(all),
        uses_generators: p.uses_generators,
        writes: p.writes,
        order,
        subs,
        only_here: !p.series.is_empty() || p.ahead,
        calls: p.calls,
        streamed: p.streamed,
        may_write: allow_writes,
        kept: Default::default(),
    })
}

/// A relation's trigger, parsed: `RDB$TRIGGER_BLR` is `blr_begin`,
/// the declares, the body under label 0, `blr_end`. Context 0 is the
/// OLD record and context 1 the NEW one.
pub struct Trigger {
    pub name: String,
    pub sequence: i64,
    /// RDB$TRIGGER_TYPE: odd fires before; (type + 1) >> 1 holds up to
    /// three actions, two bits each (1 INSERT, 2 UPDATE, 3 DELETE)
    pub kind: i64,
    /// the CHECK constraint this trigger is of (RDB$CHECK_CONSTRAINTS),
    /// for a system trigger of that kind
    pub constraint: Option<String>,
    /// a trigger of the system's (a CHECK, a foreign key's action): fired
    /// after the user's
    pub system: bool,
    /// the variables declared as a column in full (variable, relation,
    /// field), and the defaults of those columns that have one - what
    /// blr_init_variable gives the variable
    column_vars: Vec<(u16, String, String)>,
    defaults: std::rc::Rc<Vec<(u16, Expr)>>,
    declares: usize,
    var_slots: Vec<Option<MsgSlot>>,
    body: Stmt,
    /// [Request::order], of this body
    order: Vec<(u32, std::mem::Discriminant<Stmt>)>,
    /// it draws a generator
    pub uses_generators: bool,
}

impl Trigger {
    fn fires(&self, before: bool, action: i64) -> bool {
        let t = self.kind + 1;
        (t & 1 == 0) == before && (0..3).any(|i| (t >> (1 + 2 * i)) & 3 == action)
    }
}

/// Parse a trigger's BLR ([Trigger]); the writing statements are
/// admitted as in [parse_writing].
pub fn parse_trigger(blr_bytes: &[u8]) -> Result<Trigger, String> {
    let mut p = P { cursors: Vec::new(), calls: Vec::new(), b: blr_bytes, i: 0, uses_generators: false, allow_writes: true, writes: false, rses: 0, field_target: None, trigger: true, order: Vec::new(), open: Vec::new(), loops: Vec::new(), series: Vec::new(), streamed: false, ahead: false, upsert: false, merging: false };
    if !p.version5()? {
        return Err("not blr_version5 - unconverted".into());
    }
    let mut declares = 0usize;
    let mut var_slots: Vec<Option<MsgSlot>> = Vec::new();
    let mut body = Vec::new();
    let mut column_vars: Vec<(u16, String, String)> = Vec::new();
    // a foreign key's action is one statement, no blr_begin around it
    let block = p.b.get(p.i) == Some(&blr::BEGIN);
    if block {
        p.i += 1;
    } else {
        body.push(p.stmt()?);
    }
    while block {
        match p.b.get(p.i) {
            Some(&blr::END) => {
                p.i += 1;
                break;
            }
            Some(&blr::DECLARE) => {
                p.i += 1;
                let var = p.u16()?;
                declares = declares.max(var as usize + 1);
                if var as usize >= var_slots.len() {
                    var_slots.resize(var as usize + 1, None);
                }
                // blr_column_name: a variable of a column's type (a foreign
                // key that sets a DEFAULT declares two) - blr_domain_type_of
                // or blr_domain_full, the relation, the field. It takes what
                // it is given as it is given: the field it is assigned to
                // converts. Only the FULL one has the column's default.
                if p.b.get(p.i) == Some(&blr::COLUMN_NAME) {
                    p.i += 1;
                    let full = p.u8()? == 1;
                    let (relation, field) = (p.counted_name()?, p.counted_name()?);
                    if full {
                        column_vars.push((var, relation, field));
                    }
                    continue;
                }
                var_slots[var as usize] = Some(p.msg_slot()?);
            }
            None => return Err("BLR ends inside the trigger".into()),
            _ => body.push(p.stmt()?),
        }
    }
    if p.u8()? != blr::EOC || p.i != p.b.len() {
        return Err("a trigger that does not close with blr_eoc - unconverted".into());
    }
    if p.uses_generators {
        return Err("a trigger that advances a generator - unconverted".into());
    }
    let body = Stmt::Begin(body);
    // (the begin made here is a statement of the tree too)
    let mut order = vec![(0, std::mem::discriminant(&body))];
    order.extend(p.order.iter().filter_map(|(at, kind)| kind.map(|k| (*at, k))));
    if order.len() != p.order.len() + 1 {
        order.clear();
    }
    Ok(Trigger { order, uses_generators: p.uses_generators, name: String::new(), sequence: 0, kind: 0, constraint: None, system: false, column_vars, defaults: std::rc::Rc::new(Vec::new()), declares, var_slots, body })
}

// -------------------------------------------------------------- execute

/// [Stream::Series] with a step of zero.
pub const SERIES_STEP_ZERO: &str = "GENERATE_SERIES with a step of zero";

/// An argument of a series as a count of 10^scale; None is NULL.
fn series_number(v: &Value, scale: i8) -> Result<Option<i128>, String> {
    let (raw, sc) = match v {
        Value::Null => return Ok(None),
        Value::Int(n) => (*n as i128, 0),
        Value::Scaled(n, sc) => (*n as i128, *sc),
        Value::Int128(n, sc) => (*n, *sc),
        _ => return Err("an argument of GENERATE_SERIES unconverted".into()),
    };
    let up = u32::try_from(sc as i32 - scale as i32).map_err(|_| "an argument of GENERATE_SERIES unconverted")?;
    10i128.checked_pow(up).and_then(|p| raw.checked_mul(p)).map(Some).ok_or_else(|| "integer overflow".into())
}

/// The numbers of a series: none over a NULL or with a step that points away
/// from the limit, the start alone when it is the limit.
fn series_numbers([start, limit, step]: [Option<i128>; 3]) -> Result<Vec<i128>, String> {
    let (Some(start), Some(limit), Some(step)) = (start, limit, step) else {
        return Ok(Vec::new());
    };
    if step == 0 {
        return Err(SERIES_STEP_ZERO.into());
    }
    if start != limit && (step > 0) != (limit > start) {
        return Ok(Vec::new());
    }
    let last = limit.checked_sub(start).ok_or("integer overflow")? / step;
    // (the rows are built whole)
    if last >= 10_000_000 {
        return Err("a series of more than ten million rows unconverted".into());
    }
    Ok((0..=last).map(|n| start + n * step).collect())
}

/// `RDB$DB_KEY` and `RDB$RECORD_VERSION`, read as fields of the record.
const DB_KEY: &str = "RDB$DB_KEY";
const RECORD_VERSION: &str = "RDB$RECORD_VERSION";
/// ...and the field ids they stand under, past any table's: the record's
/// version, its key, and the relation's id in the key's low bits.
const VERSION_FID: usize = 0xFFFE_0000;
const KEY_FID: usize = 0xFFFF_0000;

/// A stream binding: the rows of the opened record source and the
/// current position's decoded record, addressed by context number.
#[derive(Clone)]
struct StreamFrame {
    context: u8,
    /// the bound relation's name - blr_field resolves through it;
    /// None for an aggregate frame, whose row is SLOT-indexed and
    /// read by blr_fid
    ///
    /// SHARED, like the row and the descriptors below: a frame is cloned
    /// onto the evaluation stack for every row it is judged for
    /// ([Exec::with_binding]) and into every pair a join builds, and a
    /// deep copy there - the name, every value, every text - was most of
    /// what a full scan cost (13 of 28 samples in malloc).
    relation: Option<std::sync::Arc<str>>,
    /// field-id (or map-slot) -> values of the CURRENT row
    row: std::sync::Arc<Vec<Value>>,
    /// the row's record number and version transaction - the sort
    /// record's dbkey/trans pair; None for a frame with no row
    /// (aggregate output, an outer join's padding, a union row).
    recno: Option<u64>,
    txn: Option<u64>,
    /// a slot-indexed (relation-less) frame's per-slot sort
    /// descriptors, stamped by its producer (union, aggregate,
    /// recursion): the sort map's data fields. None when the
    /// producer could not derive them (a sort over ties then
    /// declines); Some(empty) for window-extra frames, whose
    /// computed columns the tiebreak omits (roadmap boundary).
    slot_descs: Option<std::sync::Arc<Vec<SlotDesc>>>,
}

/// The streams of an inner join in the order they are joined: as listed, but
/// that a stream no equality joins to those before it waits for one that is
/// - `FROM A, B, C WHERE C.X = A.X AND C.Y = B.Y` would pair every A with
/// every B.
fn connected<'j>(streams: &'j [JoinSource], on: Option<&Bool>) -> Vec<&'j JoinSource> {
    let mut left: Vec<&JoinSource> = streams.iter().collect();
    let Some(on) = on.filter(|_| left.len() > 2) else { return left };
    let mut out = vec![left.remove(0)];
    let mut before = stream_contexts(out[0]);
    while !left.is_empty() {
        let next = left.iter().position(|s| equi_key(on, &before, &stream_contexts(s)).is_some()).unwrap_or(0);
        let s = left.remove(next);
        before.extend(stream_contexts(s));
        out.push(s);
    }
    out
}

/// Do the arguments of a procedure among a join's streams read one of the
/// others?
fn lateral(s: &JoinSource, streams: &[JoinSource]) -> bool {
    streams.iter().any(|o| !std::ptr::eq(o, s) && asks_for(s, o))
}

fn asks_for(s: &JoinSource, of: &JoinSource) -> bool {
    let JoinSource::Nested(n) = s else { return false };
    let Stream::Procedure { args, .. } = &**n else { return false };
    if args.iter().all(|a| matches!(a, Expr::Literal(_) | Expr::Null | Expr::Variable(_) | Expr::Parameter(..))) {
        return false;
    }
    let text = format!("{:?}", args);
    stream_contexts(of).iter().any(|c| text.contains(&format!("Field({c}, ")) || text.contains(&format!("Fid({c}, ")))
}

/// The contexts whose rows a join source binds.
fn stream_contexts(s: &JoinSource) -> Vec<u8> {
    fn of(s: &Stream) -> Vec<u8> {
        match s {
            Stream::Relation { context, .. } | Stream::Union { context, .. } | Stream::Series { context, .. } | Stream::Procedure { context, .. } | Stream::Recurse { context, .. } => vec![*context],
            Stream::Aggregate(a) => vec![a.context],
            Stream::Join { streams, .. } => streams.iter().flat_map(stream_contexts).collect(),
            Stream::Derived(r) => of(&r.stream),
            Stream::Window { source, .. } => of(&source.stream),
        }
    }
    match s {
        JoinSource::Rel(js) => vec![js.context],
        JoinSource::Nested(n) => of(n),
    }
}

/// The relations a stream reads whole: none under a FIRST, which stops.
fn relations_of(s: &Stream, out: &mut Vec<String>) {
    match s {
        Stream::Relation { name, .. } => out.push(name.clone()),
        Stream::Join { streams, .. } => streams.iter().for_each(|side| match side {
            JoinSource::Rel(js) => out.push(js.name.clone()),
            JoinSource::Nested(n) => relations_of(n, out),
        }),
        Stream::Derived(r) if r.first.is_none() => relations_of(&r.stream, out),
        Stream::Aggregate(a) => relations_of(&a.source.stream, out),
        Stream::Window { source, .. } => relations_of(&source.stream, out),
        Stream::Union { branches, .. } => branches.iter().for_each(|(r, _)| relations_of(&r.stream, out)),
        _ => {}
    }
}

/// The conditions a filter ANDs together.
fn conjuncts_of<'b>(b: Option<&'b Bool>, out: &mut Vec<&'b Bool>) {
    match b {
        Some(Bool::And(x, y)) => {
            conjuncts_of(Some(x), out);
            conjuncts_of(Some(y), out);
        }
        Some(other) => out.push(other),
        None => {}
    }
}

/// THE CONDITIONS A JOIN'S RELATIONS ANSWER ALONE, each with the context of
/// its relation: those of the filter above (`over`), and of an ON, that read
/// one relation - beside values, and the streams of the requests around it
/// (`outer`). Only where a row that fails cannot show: of the filter above,
/// the sides an outer join preserves; of an ON, the sides it does not.
fn push_down(stream: &Stream, over: &[&Bool], outer: &[u8], out: &mut Vec<(u8, Bool)>) {
    let to = |context: u8, conds: &[&Bool], out: &mut Vec<(u8, Bool)>| {
        for c in conds {
            if reads_only(c, context, outer) == Some(true) {
                out.push((context, (*c).clone()));
            }
        }
    };
    match stream {
        Stream::Relation { context, .. } | Stream::Union { context, .. } => to(*context, over, out),
        Stream::Derived(inner) if inner.first.is_none() && inner.skip.is_none() && inner.project.is_empty() => {
            // (its own filter goes with its own opening)
            push_down(&inner.stream, over, outer, out)
        }
        Stream::Join { streams, kind, on } => {
            let mut ons = Vec::new();
            conjuncts_of(on.as_ref(), &mut ons);
            let both: Vec<&Bool> = over.iter().chain(&ons).copied().collect();
            for (i, src) in streams.iter().enumerate() {
                let conds: &[&Bool] = match (kind, i) {
                    (JoinKind::Inner, _) => &both,
                    (JoinKind::Left, 0) | (JoinKind::Right, 1) => over,
                    (JoinKind::Left, 1) | (JoinKind::Right, 0) => &ons,
                    _ => continue,
                };
                match src {
                    JoinSource::Rel(js) => to(js.context, conds, out),
                    JoinSource::Nested(inner) => push_down(inner, conds, outer, out),
                }
            }
        }
        _ => {}
    }
}

/// The slots of a UNION's output that a condition reads, when it is one that
/// a branch can be asked ([on_branch]).
fn over_slots(b: &Bool, context: u8, out: &mut Vec<u16>) -> Option<()> {
    let mut value = |e: &Expr| -> Option<()> {
        match e {
            Expr::Fid(c, slot) if *c == context => out.push(*slot),
            Expr::Fid(..) | Expr::Field(..) | Expr::Literal(_) | Expr::Parameter(..) | Expr::Variable(_) => {}
            _ => return None,
        }
        Some(())
    };
    match b {
        Bool::Cmp(_, x, y) | Bool::Like(x, y) | Bool::Starting(x, y) => {
            value(x)?;
            value(y)
        }
        Bool::Between(v, lo, hi) => {
            value(v)?;
            value(lo)?;
            value(hi)
        }
        Bool::InList(v, list) => std::iter::once(v).chain(list).try_for_each(value),
        Bool::Missing(v) => value(v),
        Bool::Not(a) => over_slots(a, context, out),
        Bool::And(a, b) | Bool::Or(a, b) => {
            over_slots(a, context, out)?;
            over_slots(b, context, out)
        }
        _ => None,
    }
}

/// A condition over a UNION's output as one over a branch's own columns.
fn on_branch(b: &Bool, context: u8, map: &[(u16, Expr)]) -> Option<Bool> {
    let value = |e: &Expr| -> Option<Expr> {
        match e {
            Expr::Fid(c, slot) if *c == context => map.iter().find(|(s, _)| s == slot).map(|(_, e)| e.clone()),
            other => Some(other.clone()),
        }
    };
    let both = |a: &Bool, b: &Bool| Some((Box::new(on_branch(a, context, map)?), Box::new(on_branch(b, context, map)?)));
    Some(match b {
        Bool::Cmp(op, x, y) => Bool::Cmp(*op, value(x)?, value(y)?),
        Bool::Like(x, y) => Bool::Like(value(x)?, value(y)?),
        Bool::Starting(x, y) => Bool::Starting(value(x)?, value(y)?),
        Bool::Between(v, lo, hi) => Bool::Between(value(v)?, value(lo)?, value(hi)?),
        Bool::InList(v, list) => Bool::InList(value(v)?, list.iter().map(value).collect::<Option<_>>()?),
        Bool::Missing(v) => Bool::Missing(value(v)?),
        Bool::Not(a) => Bool::Not(Box::new(on_branch(a, context, map)?)),
        Bool::And(a, b) => both(a, b).map(|(a, b)| Bool::And(a, b))?,
        Bool::Or(a, b) => both(a, b).map(|(a, b)| Bool::Or(a, b))?,
        _ => return None,
    })
}

/// A row of NULLs of a stream of stored relations, for the types of its
/// columns.
fn null_frames(stream: &Stream) -> Option<Vec<StreamFrame>> {
    let one = |name: &str, context: u8| {
        vec![StreamFrame {
            context,
            relation: Some(std::sync::Arc::from(name)),
            row: std::sync::Arc::new(Vec::new()),
            recno: None,
            txn: None,
            slot_descs: None,
        }]
    };
    match stream {
        Stream::Relation { name, context } => Some(one(name, *context)),
        Stream::Derived(inner) => null_frames(&inner.stream),
        Stream::Join { streams, .. } => {
            let mut all = Vec::new();
            for src in streams {
                all.extend(match src {
                    JoinSource::Rel(js) => one(&js.name, js.context),
                    JoinSource::Nested(inner) => null_frames(inner)?,
                });
            }
            Some(all)
        }
        _ => None,
    }
}

/// Is a condition one that `context` decides, with the contexts `outer` that
/// are already placed? None where it holds what this does not read: a
/// subquery, a function, a value that may differ from one reading to the
/// next.
fn reads_only(b: &Bool, context: u8, outer: &[u8]) -> Option<bool> {
    let value = |e: &Expr| -> Option<bool> {
        let mut cs = Vec::new();
        plain_contexts(e, &mut cs)?;
        cs.iter().all(|c| *c == context || outer.contains(c)).then(|| cs.contains(&context))
    };
    let some = |es: &[&Expr]| -> Option<bool> {
        es.iter().try_fold(false, |any, e| Some(value(e)? || any))
    };
    match b {
        Bool::Cmp(_, x, y) | Bool::Like(x, y) | Bool::Starting(x, y) => some(&[x, y]),
        Bool::Between(v, lo, hi) => some(&[v, lo, hi]),
        Bool::InList(v, list) => some(&std::iter::once(v).chain(list).collect::<Vec<_>>()),
        Bool::Missing(v) => value(v),
        Bool::Not(a) => reads_only(a, context, outer),
        Bool::And(a, b) | Bool::Or(a, b) => Some(reads_only(a, context, outer)? | reads_only(b, context, outer)?),
        _ => None,
    }
}

/// Does a condition read nothing but values, and the contexts `outer` that
/// are already placed?
fn reads_only_placed(b: &Bool, outer: &[u8]) -> bool {
    match outer.split_first() {
        Some((one, rest)) => reads_only(b, *one, rest).is_some(),
        // (no stream has a context placed: any that is read fails)
        None => (0..=1).all(|c| reads_only(b, c, &[]) == Some(false)),
    }
}

/// [expr_contexts] without the functions of the engine, some of which answer
/// anew each time.
fn plain_contexts(e: &Expr, out: &mut Vec<u8>) -> Option<()> {
    match e {
        Expr::SysFn(..) => None,
        Expr::Derived(streams, value) => {
            out.extend(streams);
            plain_contexts(value, out)
        }
        Expr::Arith(_, a, b) => {
            plain_contexts(a, out)?;
            plain_contexts(b, out)
        }
        Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) => plain_contexts(a, out),
        Expr::Variable(_) => Some(()),
        _ => expr_contexts(e, out),
    }
}

/// The part of a join's driving relation that is read at a time
/// ([Exec::open_first]).
struct DrivenPart {
    context: u8,
    /// of its list of data pages
    pages: std::ops::Range<usize>,
    /// the list goes on past them
    more: bool,
    /// another side of the join was read whole
    scanned: bool,
}

/// The relation whose rows a stream's rows follow, in its order: itself, or
/// the first of an INNER or a LEFT join.
fn driving_relation(stream: &Stream) -> Option<(&String, &u8)> {
    match stream {
        Stream::Relation { name, context } => Some((name, context)),
        Stream::Join { streams, kind: JoinKind::Inner | JoinKind::Left, .. } => match streams.first()? {
            JoinSource::Rel(js) => Some((&js.name, &js.context)),
            JoinSource::Nested(inner) => match &**inner {
                Stream::Join { .. } => driving_relation(inner),
                _ => None,
            },
        },
        _ => None,
    }
}

/// A row of a joined relation, as the binding the join pairs.
fn relation_frame(js: &JoinStream) -> impl Fn(RowHit) -> Vec<StreamFrame> {
    relation_frame_of(&js.name, js.context)
}

fn relation_frame_of(name: &str, context: u8) -> impl Fn(RowHit) -> Vec<StreamFrame> {
    let relation: std::sync::Arc<str> = std::sync::Arc::from(name);
    move |hit| {
        // (room for the row of the next side: [joined] in place)
        let mut binding = Vec::with_capacity(2);
        binding.push(StreamFrame {
            context,
            relation: Some(relation.clone()),
            row: std::sync::Arc::new(hit.row),
            recno: Some(hit.recno),
            txn: Some(hit.txn),
            slot_descs: None,
        });
        binding
    }
}

/// `a` and `b` as one binding.
fn joined(a: &[StreamFrame], b: &[StreamFrame]) -> Vec<StreamFrame> {
    let mut both = Vec::with_capacity(a.len() + b.len());
    both.extend_from_slice(a);
    both.extend_from_slice(b);
    both
}

/// One scanned row with its record identity - what the sort record's
/// dbkey/trans pair is built from.
struct RowHit {
    row: Vec<Value>,
    recno: u64,
    txn: u64,
}

/// Fields referenced anywhere in a request scope, per context: the
/// executor's csb_fields (Optimizer::generateSort reads the bitmap the
/// optimizer collected globally). Collected once per Stmt::For by
/// [collect_sort_fields]; each sort filters it to its frames'
/// contexts for the sort map's data fields.
#[derive(Clone, Debug, Default)]
struct SortFields {
    /// context -> field NAMES (uppercased, BLR form)
    names: std::collections::HashMap<u8, std::collections::HashSet<String>>,
    /// context -> fid slots (aggregate/union/recursion output)
    slots: std::collections::HashMap<u8, std::collections::HashSet<u16>>,
}

/// Collect every field a request scope references: the rse AND the
/// body (the send list's output columns ride the sort map too - a
/// `SELECT V ... ORDER BY G` breaks G-ties by V). Subquery rse's are
/// descended into (a correlated EXISTS references the outer streams);
/// each sort site keeps only its own frames' contexts.
fn collect_sort_fields(rse: &Rse, body: &Stmt) -> SortFields {
    let mut w = FieldWalker::default();
    w.rse(rse);
    w.stmt(body);
    w.out
}

/// The walk behind [collect_sort_fields] and [RequestNeeds]: every field
/// a tree references, per context, and the contexts a MODIFY or ERASE
/// writes through (whose whole record is the before image).
#[derive(Default)]
struct FieldWalker {
    /// the scalar subqueries that are worked out once ([fixed_via]), as text
    fixed: Vec<String>,
    out: SortFields,
    whole: std::collections::HashSet<u8>,
    /// the names as the BLR spells them - `out` folds them for the sort
    /// map, and a quoted `"a"` beside A is another field
    exact: std::collections::HashMap<u8, std::collections::HashSet<String>>,
    /// the loops met, where they are asked for ([TreeFacts])
    loops: Option<LoopsKept>,
    /// the outermost subqueries met, and what the calls read, where asked for
    nodes: Option<Vec<Node>>,
    calls: Vec<std::collections::HashSet<u8>>,
}

/// WHAT ONE REQUEST TREE READS OF EACH STREAM: the fields its
/// expressions name, per context - the engine's csb_fields - and the
/// contexts read whole (a MODIFY's or ERASE's, whose record is the
/// before image the triggers, the constraints and the write itself
/// take). A scan decodes only these ([Exec::wanted]). Contexts are
/// numbered per request, so a trigger's tree, run inside the same
/// [Exec], brings its own ([Exec::fire]).
#[derive(Default)]
struct RequestNeeds {
    /// `names` exact, as [FieldWalker::exact]
    fields: std::sync::Arc<SortFields>,
    whole: std::sync::Arc<std::collections::HashSet<u8>>,
    /// (context, relation) -> the field ids a scan decodes; None: all
    #[allow(clippy::type_complexity)]
    masks: std::cell::RefCell<std::collections::HashMap<(u8, String), Option<std::rc::Rc<Vec<bool>>>>>,
}

fn request_needs(body: &Stmt) -> std::rc::Rc<RequestNeeds> {
    let mut w = FieldWalker::default();
    w.stmt(body);
    let fields = SortFields { names: w.exact, slots: w.out.slots };
    std::rc::Rc::new(RequestNeeds { fields: fields.into(), whole: w.whole.into(), masks: Default::default() })
}

/// `FC_EXE_DECODE_ALL=1` decodes every field of every scanned row, as
/// before [RequestNeeds] - to tell a wrong NULL from its cause.
fn decode_all() -> bool {
    static ALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALL.get_or_init(|| std::env::var_os("FC_EXE_DECODE_ALL").is_some())
}

/// What an expression reads, the calls in it told.
fn of_expr(e: &Expr) -> FieldWalker {
    let mut w = FieldWalker { nodes: Some(Vec::new()), ..Default::default() };
    w.expr(e);
    w
}

impl FieldWalker {
    fn field(&mut self, c: u8, name: &str) {
        self.exact.entry(c).or_default().insert(name.to_string());
        self.out.names.entry(c).or_default().insert(name.to_ascii_uppercase());
    }
    fn fid(&mut self, c: u8, slot: u16) {
        self.out.slots.entry(c).or_default().insert(slot);
    }
    fn contexts(&self) -> std::collections::HashSet<u8> {
        self.exact.keys().chain(self.out.slots.keys()).copied().collect()
    }
    fn call(&mut self, args: &[Expr]) {
        if self.nodes.is_some() {
            let mut w = FieldWalker::default();
            args.iter().for_each(|x| w.expr(x));
            self.calls.push(w.contexts());
        }
    }
    fn subquery(&mut self, r: &Rse, scalar: bool, walk: impl Fn(&mut FieldWalker)) {
        let Some(nodes) = &mut self.nodes else { return };
        let mut w = FieldWalker { nodes: Some(Vec::new()), ..Default::default() };
        walk(&mut w);
        let mut equal = FieldWalker::default();
        let mut cs = Vec::new();
        conjuncts_of(r.boolean.as_ref(), &mut cs);
        cs.iter().filter(|c| matches!(c, Bool::Cmp(blr::EQL, ..))).for_each(|c| equal.boolean(c));
        nodes.push(Node {
            at: r as *const Rse as usize,
            scalar,
            reads: w.contexts(),
            deeper: w.nodes.iter().flatten().any(|n| !n.calls.is_empty() || n.deeper),
            calls: w.calls,
            equal: equal.contexts(),
            row: None,
        });
    }
    fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Field(c, n) => self.field(*c, n),
            Expr::Fid(c, s) => self.fid(*c, *s),
            Expr::Arith(_, a, b) => {
                self.expr(a);
                self.expr(b);
            }
            Expr::Negate(a)
            | Expr::CaseMap(_, a)
            | Expr::StrLen(_, a)
            | Expr::Trim(_, a)
            | Expr::Cast(_, a)
            | Expr::Derived(_, a) => self.expr(a),
            Expr::AtTz(a, z) => {
                self.expr(a);
                if let Some(zz) = z {
                    self.expr(zz);
                }
            }
            Expr::GenId(_, a) => {
                if let Some(x) = a {
                    self.expr(x);
                }
            }
            Expr::Substr(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            Expr::Coalesce(v) | Expr::Function(_, _, v) | Expr::SubFunction(_, v) | Expr::SysFn(_, v) => {
                if matches!(e, Expr::Function(..) | Expr::SubFunction(..)) {
                    self.call(v);
                }
                v.iter().for_each(|x| self.expr(x));
            }
            Expr::Decode(a, c, r) => {
                self.expr(a);
                c.iter().for_each(|x| self.expr(x));
                r.iter().for_each(|x| self.expr(x));
            }
            Expr::ValueIf(c, a, b) => {
                self.boolean(c);
                self.expr(a);
                self.expr(b);
            }
            Expr::Via(r, a, b) => {
                if fixed_via(r, a, b).is_some() && !reads_union(r) {
                    self.fixed.push(format!("{:?}", e));
                }
                self.subquery(r, true, |w| {
                    w.rse(r);
                    w.expr(a);
                    w.expr(b);
                });
                self.rse(r);
                self.expr(a);
                self.expr(b);
            }
            Expr::BoolAsValue(b) => self.boolean(b),
            Expr::Variable(_) | Expr::Parameter(..) | Expr::Literal(_) | Expr::Null | Expr::RowCount | Expr::Connection | Expr::ErrInfo(_) | Expr::Clock(..) | Expr::TriggerAction | Expr::ColumnDefault(..) => {}
        }
    }
    fn boolean(&mut self, b: &Bool) {
        match b {
            Bool::Cmp(_, x, y) | Bool::Like(x, y) | Bool::Starting(x, y) => {
                self.expr(x);
                self.expr(y);
            }
            Bool::And(x, y) | Bool::Or(x, y) => {
                self.boolean(x);
                self.boolean(y);
            }
            Bool::Not(x) => self.boolean(x),
            Bool::Missing(x) => self.expr(x),
            Bool::NoRecord(_) => {}
            Bool::InList(x, v) => {
                self.expr(x);
                v.iter().for_each(|y| self.expr(y));
            }
            Bool::Between(x, lo, hi) => {
                self.expr(x);
                self.expr(lo);
                self.expr(hi);
            }
            Bool::Any(r) | Bool::UniqueRse(r) => {
                self.subquery(r, false, |w| w.rse(r));
                self.rse(r);
            }
            Bool::Quantified { all, rse: r } => {
                // (`<of the row> IN (<a value no index holds>)` is hashed: one asked once)
                let hashed = match r.boolean.as_ref() {
                    Some(Bool::Cmp(blr::EQL, x, y)) if !*all => [(x, y), (y, x)].into_iter().find_map(|(own, other)| {
                        let (own, other) = (of_expr(own), of_expr(other));
                        let mut inner = FieldWalker { nodes: Some(Vec::new()), ..Default::default() };
                        inner.stream(&r.stream);
                        let (row, set) = (own.contexts(), inner.contexts());
                        let bare = matches!((x, y), (Expr::Field(c, _), _) | (_, Expr::Field(c, _)) if !row.contains(c));
                        let held = own.calls.is_empty()
                            && !row.is_empty()
                            && row.is_disjoint(&other.contexts())
                            && row.is_disjoint(&set)
                            && inner.nodes.as_ref().is_some_and(|n| n.is_empty())
                            && (other.calls.is_empty() || other.contexts().is_empty())
                            && (inner.calls.is_empty() || other.calls.is_empty() && other.nodes.as_ref().is_some_and(|n| n.is_empty()))
                            && (!bare || matches!(r.stream, Stream::Procedure { .. } | Stream::Aggregate(_)));
                        held.then_some((row, inner.calls.is_empty()))
                    }),
                    _ => None,
                };
                self.subquery(r, false, |w| w.rse(r));
                if let Some(n) = self.nodes.iter_mut().flatten().last() {
                    n.row = Some(hashed.unwrap_or_default());
                }
                self.rse(r);
            }
        }
    }
    fn rse(&mut self, r: &Rse) {
        self.stream(&r.stream);
        // a locked row is written back whole ([Exec::writelock]): every
        // field of it is read, not only those the query names
        if let (true, Stream::Relation { context, .. }) = (r.lock, &r.stream) {
            self.whole.insert(*context);
        }
        if let Some(b) = &r.boolean {
            self.boolean(b);
        }
        r.sort.iter().for_each(|k| self.expr(&k.expr));
        r.project.iter().for_each(|x| self.expr(x));
        for x in r.first.iter().chain(r.skip.iter()) {
            self.expr(x);
        }
    }
    fn stream(&mut self, s: &Stream) {
        match s {
            Stream::Relation { .. } => {}
            Stream::Series { args, .. } => args.iter().for_each(|x| self.expr(x)),
            Stream::Procedure { args, .. } => {
                self.call(args);
                args.iter().for_each(|x| self.expr(x));
            }
            Stream::Aggregate(a) => {
                self.rse(&a.source);
                a.group_by.iter().for_each(|x| self.expr(x));
                for (_, m) in &a.map {
                    match m {
                        MapItem::Agg(_, Some(x)) | MapItem::Value(x) => self.expr(x),
                        MapItem::Fn(_, v) => v.iter().for_each(|x| self.expr(x)),
                        MapItem::List { value, delim, order, .. } => {
                            self.expr(value);
                            self.expr(delim);
                            order.iter().for_each(|k| self.expr(&k.expr));
                        }
                        MapItem::Hypo { args, order, .. } => {
                            args.iter().for_each(|x| self.expr(x));
                            order.iter().for_each(|k| self.expr(&k.expr));
                        }
                        MapItem::Agg(_, None) => {}
                    }
                }
            }
            Stream::Join { streams, on, .. } => {
                for j in streams {
                    match j {
                        JoinSource::Rel(_) => {}
                        JoinSource::Nested(n) => self.stream(n),
                    }
                }
                if let Some(b) = on {
                    self.boolean(b);
                }
            }
            Stream::Derived(r) => self.rse(r),
            Stream::Union { branches, .. } => {
                for (r, m) in branches {
                    self.rse(r);
                    m.iter().for_each(|(_, x)| self.expr(x));
                }
            }
            Stream::Recurse { anchor, anchor_map, rec_boolean, rec_map, .. } => {
                self.rse(anchor);
                anchor_map.iter().chain(rec_map.iter()).for_each(|(_, x)| self.expr(x));
                if let Some(b) = rec_boolean {
                    self.boolean(b);
                }
            }
            Stream::Window { source, windows } => {
                self.rse(source);
                for w in windows {
                    w.partition.iter().for_each(|x| self.expr(x));
                    w.order.iter().for_each(|k| self.expr(&k.expr));
                    for (_, it) in &w.map {
                        match it {
                            WinItem::Agg(_, Some(x)) | WinItem::Value(x) => self.expr(x),
                            WinItem::Fn(_, v) => v.iter().for_each(|x| self.expr(x)),
                            WinItem::Agg(_, None) => {}
                        }
                    }
                    if let Some(f) = &w.frame {
                        for b in [&f.start, &f.end] {
                            if let Some(v) = &b.value {
                                self.expr(v);
                            }
                        }
                    }
                }
            }
        }
    }
    fn stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Begin(v) => v.iter().for_each(|x| self.stmt(x)),
            Stmt::Label(_, x) | Stmt::Send(_, x) | Stmt::Loop(_, x) | Stmt::Savepoint(x) | Stmt::Positioned(x) | Stmt::Merge(x, _) => self.stmt(x),
            Stmt::For(_, r, b) => {
                if let Some(loops) = &mut self.loops {
                    loops.insert(r as *const Rse as usize, (loop_facts(r, b).into(), reads_of(r)));
                }
                self.rse(r);
                self.stmt(b);
            }
            Stmt::Block(a, hs) => {
                self.stmt(a);
                hs.iter().for_each(|(_, h)| self.stmt(h));
            }
            Stmt::Assign(x, _) => self.expr(x),
            Stmt::CallSub(_, args, _) => args.iter().for_each(|x| self.expr(x)),
            Stmt::Open(_, _, r, columns) => {
                self.rse(r);
                self.stmt(columns);
            }
            Stmt::Fetch(_, way, sets) => {
                way.iter().for_each(|w| self.expr(&w.2));
                sets.iter().for_each(|x| self.stmt(x));
            }
            Stmt::Close(_) => {}
            Stmt::ForRange { from, to, by, body, .. } => {
                self.expr(from);
                self.expr(to);
                by.iter().for_each(|x| self.expr(x));
                self.stmt(body);
            }
            Stmt::If(c, a, b) => {
                self.boolean(c);
                self.stmt(a);
                if let Some(x) = b {
                    self.stmt(x);
                }
            }
            Stmt::Modify { sets, org, ret, .. } => {
                self.whole.insert(*org);
                sets.iter().for_each(|(x, _)| self.expr(x));
                ret.iter().for_each(|(x, _)| self.expr(x))
            }
            Stmt::Store { sets, ret, .. } => {
                sets.iter().for_each(|(x, _)| self.expr(x));
                ret.iter().for_each(|(x, _)| self.expr(x))
            }
            Stmt::Erase { context, ret, .. } => {
                self.whole.insert(*context);
                ret.iter().for_each(|(x, _)| self.expr(x))
            }
            Stmt::Raise(Some((_, Raised::Message(x)))) => self.expr(x),
            Stmt::Raise(Some((_, Raised::Values(values)))) => values.iter().for_each(|x| self.expr(x)),
            Stmt::Stall | Stmt::Leave(_) | Stmt::Continue(_) | Stmt::CheckViolated | Stmt::Raise(_) | Stmt::InitVariable(_) => {}
        }
    }
}

/// Derive an expression's sort descriptor (dtype, dsc_length, ttype):
/// DSQL's `getDesc` rules, needed for the sort key region's length
/// (which aligns everything past it) and for slot-stamping union and
/// aggregate output. `frames` resolves fields and fids (a producer
/// passes its input bindings' first row). None = underivable (a sort
/// that needs it over ties declines).
fn expr_desc(
    file: &fire_crab_ods::Image,
    page_size: usize,
    msg_slots: &[Vec<MsgSlot>],
    var_slots: &[Option<MsgSlot>],
    frames: &[StreamFrame],
    e: &Expr,
) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    match e {
        Expr::Field(c, name) => {
            let f = frames.iter().find(|f| f.context == *c)?;
            let rel = f.relation.as_ref()?;
            let rel_id = resolve_relation(file, page_size, rel)?;
            if name == DB_KEY {
                return Some(SlotDesc { dtype: dtype::TEXT, len: 8, charset: 1, coll: 0 });
            }
            if name == RECORD_VERSION {
                return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 });
            }
            let formats = relation_or_system_formats(file, page_size, rel_id, rel);
            let (_, descs) = formats.iter().max_by_key(|(n, _)| *n)?;
            let cols = relation_columns(file, page_size, rel);
            let want = name.trim_end().to_ascii_uppercase();
            let fid = cols.iter().find(|col| col.name.trim_end().to_ascii_uppercase() == want)?;
            let d = descs.get(fid.field_id as usize)?;
            Some(SlotDesc {
                dtype: d.dtype,
                len: d.length as usize,
                charset: fire_crab_ods::intl::charset_id(d.sub_type),
                coll: fire_crab_ods::intl::collation_id(d.sub_type),
            })
        }
        Expr::Fid(c, slot) => {
            let f = frames.iter().find(|f| f.context == *c)?;
            let stamped = f.slot_descs.as_ref()?;
            stamped.get(*slot as usize).copied()
        }
        Expr::Literal(v) => literal_desc(v),
        Expr::Parameter(m, s) => {
            msg_slots.get(*m as usize)?.get(*s as usize).map(msgslot_desc)
        }
        Expr::Variable(n) => var_slots.get(*n as usize)?.as_ref().map(msgslot_desc),
        Expr::Cast(slot, _) => Some(msgslot_desc(slot)),
        Expr::Negate(a) | Expr::Derived(_, a) => expr_desc(file, page_size, msg_slots, var_slots, frames, a),
        // AT TIME ZONE / AT LOCAL: TIME-ish in, TIME TZ - TIMESTAMP-ish
        // in, TIMESTAMP TZ (AtNode::getDesc; anything else untypes)
        Expr::AtTz(a, _) => {
            let da = expr_desc(file, page_size, msg_slots, var_slots, frames, a)?;
            if da.dtype == dtype::SQL_TIME || da.dtype == dtype::SQL_TIME_TZ {
                Some(SlotDesc { dtype: dtype::SQL_TIME_TZ, len: 8, charset: 0, coll: 0 })
            } else if da.dtype == dtype::TIMESTAMP || da.dtype == dtype::TIMESTAMP_TZ {
                Some(SlotDesc { dtype: dtype::TIMESTAMP_TZ, len: 12, charset: 0, coll: 0 })
            } else {
                None
            }
        }
        Expr::Arith(v, a, b) => {
            let da = expr_desc(file, page_size, msg_slots, var_slots, frames, a)?;
            let db = expr_desc(file, page_size, msg_slots, var_slots, frames, b)?;
            arith_desc(*v, &da, &db)
        }
        // CHAR_LENGTH / OCTET_LENGTH: LONG, INT64 over a blob
        // (StrLenNode::getDesc).
        Expr::StrLen(_, a) => {
            let da = expr_desc(file, page_size, msg_slots, var_slots, frames, a)?;
            if da.dtype == dtype::BLOB {
                Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
            } else {
                Some(SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 })
            }
        }
        Expr::CaseMap(_, a) => expr_desc(file, page_size, msg_slots, var_slots, frames, a),
        // TRIM is VARYING over the operand's bytes (TrimNode::getDesc;
        // a non-text operand is ASCII).
        Expr::Trim(_, a) => {
            let mut da = expr_desc(file, page_size, msg_slots, var_slots, frames, a)?;
            if da.dtype == dtype::BLOB {
                return Some(da);
            }
            if !matches!(da.dtype, dtype::TEXT | dtype::VARYING | sortrec::CSTRING) {
                da.charset = fire_crab_ods::intl::CS_ASCII;
                da.coll = 0;
                da.len = 30;
                da.dtype = dtype::TEXT;
            }
            let payload = if da.dtype == dtype::VARYING { da.len.saturating_sub(2) } else { da.len };
            da.dtype = dtype::VARYING;
            da.len = payload + 2;
            Some(da)
        }
        // SUBSTRING is VARYING over min(operand, constant length)
        // (makeSubstr); a blob stays a blob.
        Expr::Substr(a, _start, len) => {
            let da = expr_desc(file, page_size, msg_slots, var_slots, frames, a)?;
            if da.dtype == dtype::BLOB {
                return Some(da);
            }
            let mut payload: usize = if da.dtype == dtype::VARYING {
                da.len.saturating_sub(2)
            } else if matches!(da.dtype, dtype::TEXT | sortrec::CSTRING) {
                da.len
            } else {
                return None;
            };
            if let Expr::Literal(Value::Int(n)) = &**len {
                if *n >= 0 {
                    let bpc = fire_crab_ods::intl::bytes_per_char(da.charset).max(1) as usize;
                    payload = payload.min((*n as usize).saturating_mul(bpc)).min(32765);
                }
            }
            Some(SlotDesc { dtype: dtype::VARYING, len: payload + 2, charset: da.charset, coll: da.coll })
        }
        Expr::Coalesce(v) => {
            let mut acc: Option<SlotDesc> = None;
            for x in v {
                // a NULL branch contributes no type
                if matches!(x, Expr::Null) {
                    continue;
                }
                let d = expr_desc(file, page_size, msg_slots, var_slots, frames, x)?;
                acc = Some(match acc {
                    None => d,
                    Some(a) => unify_descs(&a, &d)?,
                });
            }
            acc
        }
        // the simple CASE returns one of its results
        Expr::Decode(_, _, r) => {
            let mut acc: Option<SlotDesc> = None;
            for x in r {
                if matches!(x, Expr::Null) {
                    continue;
                }
                let d = expr_desc(file, page_size, msg_slots, var_slots, frames, x)?;
                acc = Some(match acc {
                    None => d,
                    Some(a) => unify_descs(&a, &d)?,
                });
            }
            acc
        }
        Expr::ValueIf(_, a, b) => {
            let da = expr_desc(file, page_size, msg_slots, var_slots, frames, a)?;
            let db = expr_desc(file, page_size, msg_slots, var_slots, frames, b)?;
            unify_descs(&da, &db)
        }
        Expr::Via(_, value, _) => expr_desc(file, page_size, msg_slots, var_slots, frames, value),
        Expr::GenId(_, _) => {
            Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
        }
        Expr::SysFn(name, args) => sysfn_desc(file, page_size, msg_slots, var_slots, frames, name, args),
        // a UDF's return type lives in the catalog; the engine reads
        // it at compile time and this port declines instead
        Expr::Function(..) | Expr::SubFunction(..) => None,
        // a boolean as a value is BOOLEAN, one byte
        Expr::BoolAsValue(_) => {
            Some(SlotDesc { dtype: dtype::BOOLEAN, len: 1, charset: 0, coll: 0 })
        }
        // `ORDER BY NULL` is a constant sort: unreachable past the
        // keys-tie prescan unless a row exists, and then declined
        Expr::Null => None,
        // InternalInfoNode::getDesc: makeInt64 for the row count
        Expr::ColumnDefault(..) => None,
        Expr::Clock(verb, _) => {
            let (dtype, len) = match *verb {
                blr::CURRENT_DATE => (dtype::SQL_DATE, 4),
                blr::CURRENT_TIME | blr::CURRENT_TIME2 => (dtype::SQL_TIME_TZ, 8),
                blr::LOCAL_TIME => (dtype::SQL_TIME, 4),
                blr::LOCAL_TIMESTAMP => (dtype::TIMESTAMP, 8),
                _ => (dtype::TIMESTAMP_TZ, 12),
            };
            Some(SlotDesc { dtype, len, charset: 0, coll: 0 })
        }
        Expr::ErrInfo(7) => None,
        Expr::ErrInfo(_) => Some(SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 }),
        Expr::RowCount | Expr::Connection | Expr::TriggerAction => Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 }),
    }
}

/// A BLR literal's descriptor, from its decoded value. Integer
/// literals ride blr_long (this compiler) or wider; the provisional
/// rule below (by range) is confirmed by the PSQL-BLR probe for the
/// engine's own literals.
fn literal_desc(v: &Value) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    let num = |n: i64| {
        if n >= i16::MIN as i64 && n <= i16::MAX as i64 {
            // provisional SHORT: the engine's literal typing probe
            // decides SHORT-vs-LONG for small engine literals
            SlotDesc { dtype: dtype::SHORT, len: 2, charset: 0, coll: 0 }
        } else if n >= i32::MIN as i64 && n <= i32::MAX as i64 {
            SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 }
        } else {
            SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 }
        }
    };
    Some(match v {
        Value::Int(n) => num(*n),
        Value::Scaled(raw, _s) | Value::Rounded(raw, _s) => {
            // a decimal literal's NUMERIC precision is its written
            // digits; the width follows the p<=4/9/18/38 ladder
            let digits = raw.unsigned_abs().to_string().len();
            let (dtype, len) = if digits <= 4 {
                (dtype::SHORT, 2)
            } else if digits <= 9 {
                (dtype::LONG, 4)
            } else if digits <= 18 {
                (dtype::INT64, 8)
            } else {
                (dtype::INT128, 16)
            };
            SlotDesc { dtype, len, charset: 0, coll: 0 }
        }
        Value::Int128(_, _) => SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 },
        Value::Float(_) => SlotDesc { dtype: dtype::REAL, len: 4, charset: 0, coll: 0 },
        Value::Double(_) => SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 },
        Value::Bool(_) => SlotDesc { dtype: dtype::BOOLEAN, len: 1, charset: 0, coll: 0 },
        Value::Date(_) => SlotDesc { dtype: dtype::SQL_DATE, len: 4, charset: 0, coll: 0 },
        Value::Time(_) => SlotDesc { dtype: dtype::SQL_TIME, len: 4, charset: 0, coll: 0 },
        Value::Timestamp(_, _) => SlotDesc { dtype: dtype::TIMESTAMP, len: 8, charset: 0, coll: 0 },
        Value::TimeTz(_, _) => SlotDesc { dtype: dtype::SQL_TIME_TZ, len: 8, charset: 0, coll: 0 },
        Value::TimestampTz(_, _, _) => {
            SlotDesc { dtype: dtype::TIMESTAMP_TZ, len: 12, charset: 0, coll: 0 }
        }
        Value::DecFloat16(_) => SlotDesc { dtype: dtype::DEC64, len: 8, charset: 0, coll: 0 },
        Value::DecFloat34(_) => SlotDesc { dtype: dtype::DEC128, len: 16, charset: 0, coll: 0 },
        // a string literal is CHAR in the connection charset (NONE
        // here: one byte per char); the PSQL-BLR probe confirms the
        // CHAR-vs-VARCHAR shape for engine literals
        Value::Text(s) => SlotDesc {
            dtype: dtype::TEXT,
            len: s.len(),
            charset: fire_crab_ods::intl::CS_NONE,
            coll: 0,
        },
        _ => return None,
    })
}

/// A message slot's descriptor (CAST targets, parameters, variables).
fn msgslot_desc(s: &MsgSlot) -> SlotDesc {
    use fire_crab_ods::format::dtype;
    let (dt, len) = match s.dtype {
        blr::DT_SHORT => (dtype::SHORT, 2),
        blr::DT_LONG => (dtype::LONG, 4),
        blr::DT_INT64 => (dtype::INT64, 8),
        blr::DT_INT128 => (dtype::INT128, 16),
        blr::DT_TEXT | blr::DT_TEXT2 => (dtype::TEXT, s.length as usize),
        blr::DT_VARYING | blr::DT_VARYING2 => {
            // the slot length counts CHARACTERS: dsc_length is bytes + 2
            let bpc = fire_crab_ods::intl::bytes_per_char((s.ttype & 0xFF) as u8).max(1) as usize;
            (dtype::VARYING, s.length as usize * bpc + 2)
        }
        blr::DT_SQL_DATE => (dtype::SQL_DATE, 4),
        blr::DT_SQL_TIME => (dtype::SQL_TIME, 4),
        blr::DT_TIMESTAMP => (dtype::TIMESTAMP, 8),
        blr::DT_DOUBLE => (dtype::DOUBLE, 8),
        blr::DT_FLOAT => (dtype::REAL, 4),
        blr::DT_BOOL => (dtype::BOOLEAN, 1),
        blr::DT_DEC64 => (dtype::DEC64, 8),
        blr::DT_DEC128 => (dtype::DEC128, 16),
        blr::DT_BLOB2 => (dtype::BLOB, 8),
        blr::DT_TIME_TZ => (dtype::SQL_TIME_TZ, 8),
        blr::DT_TIMESTAMP_TZ => (dtype::TIMESTAMP_TZ, 12),
        _ => (dtype::LONG, 4),
    };
    SlotDesc {
        dtype: dt,
        len,
        charset: (s.ttype & 0xFF) as u8,
        coll: ((s.ttype >> 8) & 0xFF) as u8,
    }
}

/// Dialect-3 arithmetic result descriptors (ExprNodes.cpp addDialect3
/// and the DSC_multiply_result table): ADD/SUB widens small ints to
/// INT64, MUL/DIV follows the table, CONCATENATE makes VARYING.
fn arith_desc(verb: u8, a: &SlotDesc, b: &SlotDesc) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    if verb == blr::CONCATENATE {
        if a.dtype == dtype::BLOB || b.dtype == dtype::BLOB {
            return Some(SlotDesc { dtype: dtype::BLOB, len: 8, charset: a.charset, coll: 0 });
        }
        let pay = |d: &SlotDesc| -> Option<usize> {
            if d.dtype == dtype::VARYING {
                Some(d.len.saturating_sub(2))
            } else if matches!(d.dtype, dtype::TEXT | sortrec::CSTRING) {
                Some(d.len)
            } else {
                None
            }
        };
        let total = pay(a)?.saturating_add(pay(b)?).min(32765);
        let (charset, coll) = unify_ttype(a, b)?;
        return Some(SlotDesc { dtype: dtype::VARYING, len: total + 2, charset, coll });
    }
    let num = |d: &SlotDesc| {
        matches!(
            d.dtype,
            dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::INT128 | dtype::REAL | dtype::DOUBLE
        )
    };
    let approx = |d: &SlotDesc| matches!(d.dtype, dtype::REAL | dtype::DOUBLE);
    let texty = |d: &SlotDesc| matches!(d.dtype, dtype::TEXT | dtype::VARYING | sortrec::CSTRING);
    let decf = |d: &SlotDesc| matches!(d.dtype, dtype::DEC64 | dtype::DEC128);
    // datetime arithmetic: date-time minus date-time is a number,
    // date-time plus a number is the date-time (addDialect3)
    let temporal = |d: &SlotDesc| {
        matches!(
            d.dtype,
            dtype::SQL_DATE | dtype::SQL_TIME | dtype::TIMESTAMP | dtype::SQL_TIME_TZ | dtype::TIMESTAMP_TZ
        )
    };
    if verb == blr::SUBTRACT && temporal(a) && temporal(b) {
        if a.dtype == dtype::SQL_DATE && b.dtype == dtype::SQL_DATE {
            return Some(SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 });
        }
        if matches!(a.dtype, dtype::SQL_TIME | dtype::SQL_TIME_TZ)
            && matches!(b.dtype, dtype::SQL_TIME | dtype::SQL_TIME_TZ)
        {
            return Some(SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 });
        }
        return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 });
    }
    if (verb == blr::ADD || verb == blr::SUBTRACT) && temporal(a) && num(b) {
        return Some(*a);
    }
    if verb == blr::ADD && num(a) && temporal(b) {
        return Some(*b);
    }
    if temporal(a) || temporal(b) {
        return None;
    }
    if verb == blr::ADD || verb == blr::SUBTRACT {
        if decf(a) || decf(b) {
            return Some(SlotDesc { dtype: dtype::DEC128, len: 16, charset: 0, coll: 0 });
        }
        if a.dtype == dtype::INT128 || b.dtype == dtype::INT128 {
            return Some(SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 });
        }
        if approx(a) || approx(b) || texty(a) || texty(b) {
            return Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 });
        }
        if num(a) && num(b) {
            return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 });
        }
        return None;
    }
    if verb == blr::MULTIPLY || verb == blr::DIVIDE {
        if decf(a) || decf(b) {
            return Some(SlotDesc { dtype: dtype::DEC128, len: 16, charset: 0, coll: 0 });
        }
        if approx(a) || approx(b) || texty(a) || texty(b) {
            return Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 });
        }
        let small = |d: &SlotDesc| matches!(d.dtype, dtype::SHORT | dtype::LONG);
        if small(a) && small(b) {
            return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 });
        }
        if num(a) && num(b) {
            return Some(SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 });
        }
        return None;
    }
    None
}

/// Unify two text types: same wins, NONE absorbs, anything else
/// declines (a cross-charset union the engine transliterates or
/// rejects per case - unconverted here).
fn unify_ttype(a: &SlotDesc, b: &SlotDesc) -> Option<(u8, u8)> {
    use fire_crab_ods::intl;
    if a.charset == b.charset && a.coll == b.coll {
        return Some((a.charset, a.coll));
    }
    if a.charset == intl::CS_NONE && b.coll == 0 {
        return Some((b.charset, b.coll));
    }
    if b.charset == intl::CS_NONE && a.coll == 0 {
        return Some((a.charset, a.coll));
    }
    None
}

/// Unify two descriptors (COALESCE / CASE / UNION): numerics widen,
/// text takes the varying shape and the longer side, everything else
/// must match. None = incompatible (the engine errors there too).
fn unify_descs(a: &SlotDesc, b: &SlotDesc) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    let text = |d: &SlotDesc| matches!(d.dtype, dtype::TEXT | dtype::VARYING | sortrec::CSTRING);
    if a.dtype == b.dtype || text(a) && text(b) {
        if text(a) {
            let (charset, coll) = unify_ttype(a, b)?;
            let pay = |d: &SlotDesc| {
                if d.dtype == dtype::VARYING {
                    d.len.saturating_sub(2)
                } else {
                    d.len
                }
            };
            if a.dtype == dtype::VARYING || b.dtype == dtype::VARYING {
                return Some(SlotDesc {
                    dtype: dtype::VARYING,
                    len: pay(a).max(pay(b)) + 2,
                    charset,
                    coll,
                });
            }
            return Some(SlotDesc { dtype: a.dtype, len: a.len.max(b.len), charset, coll });
        }
        return Some(SlotDesc {
            dtype: a.dtype,
            len: a.len.max(b.len),
            charset: a.charset,
            coll: a.coll,
        });
    }
    let width = |d: &SlotDesc| match d.dtype {
        dtype::SHORT => Some(2),
        dtype::LONG => Some(4),
        dtype::INT64 => Some(8),
        dtype::INT128 => Some(16),
        _ => None,
    };
    if let (Some(wa), Some(wb)) = (width(a), width(b)) {
        let (dtype, len) = if wa >= wb { (a.dtype, a.len) } else { (b.dtype, b.len) };
        return Some(SlotDesc { dtype, len, charset: 0, coll: 0 });
    }
    let approx = |d: &SlotDesc| matches!(d.dtype, dtype::REAL | dtype::DOUBLE);
    if approx(a) || approx(b) {
        let other = if approx(a) { b } else { a };
        if width(other).is_some() || approx(other) {
            return Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 });
        }
        return None;
    }
    None
}

/// An aggregate map item's output descriptor (AggNodes.cpp getDesc):
/// COUNT is INT64, SUM/AVG widen per the operand, MIN/MAX pass the
/// operand through, LIST is a blob, the statistical functions are
/// DOUBLE (REGR_COUNT is INT64).
fn mapitem_desc(
    file: &fire_crab_ods::Image,
    page_size: usize,
    msg_slots: &[Vec<MsgSlot>],
    var_slots: &[Option<MsgSlot>],
    frames: &[StreamFrame],
    item: &MapItem,
) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    match item {
        MapItem::Agg(v, op) => {
            if *v == blr::AGG_COUNT || *v == blr::AGG_COUNT2 || *v == blr::AGG_COUNT_DISTINCT {
                return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 });
            }
            let e = op.as_ref()?;
            let d = expr_desc(file, page_size, msg_slots, var_slots, frames, e)?;
            if *v == blr::AGG_MIN || *v == blr::AGG_MAX {
                return Some(d);
            }
            if *v == blr::AGG_TOTAL {
                match d.dtype {
                    dtype::SHORT | dtype::LONG => {
                        return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
                    }
                    dtype::INT64 | dtype::INT128 => {
                        return Some(SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 })
                    }
                    dtype::REAL | dtype::DOUBLE | dtype::TEXT | dtype::VARYING | sortrec::CSTRING => {
                        return Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 })
                    }
                    dtype::DEC64 | dtype::DEC128 => {
                        return Some(SlotDesc { dtype: dtype::DEC128, len: 16, charset: 0, coll: 0 })
                    }
                    _ => return None,
                }
            }
            if *v == blr::AGG_AVERAGE {
                match d.dtype {
                    dtype::SHORT | dtype::LONG | dtype::INT64 => {
                        return Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
                    }
                    dtype::INT128 => {
                        return Some(SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 })
                    }
                    dtype::DEC64 | dtype::DEC128 => return Some(d),
                    dtype::REAL | dtype::DOUBLE => {
                        return Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 })
                    }
                    _ => return None,
                }
            }
            None
        }
        MapItem::Fn(name, _) => {
            if name == "REGR_COUNT" {
                Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
            } else if stat_kind(name).is_some() {
                Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 })
            } else {
                None
            }
        }
        MapItem::List { .. } => Some(SlotDesc { dtype: dtype::BLOB, len: 8, charset: 0, coll: 0 }),
        // slice 72: CONT answers DOUBLE, DISC keeps the sort key's type
        // slice 73: the hypothetical ranks are BIGINT, the two
        // distributions DOUBLE
        MapItem::Hypo { name, order, .. } => {
            if matches!(name.as_str(), "RANK" | "DENSE_RANK") {
                Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
            } else if matches!(name.as_str(), "PERCENTILE_CONT" | "PERCENT_RANK" | "CUME_DIST") {
                Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 })
            } else {
                order
                    .first()
                    .and_then(|k| expr_desc(file, page_size, msg_slots, var_slots, frames, &k.expr))
            }
        }
        MapItem::Value(e) => expr_desc(file, page_size, msg_slots, var_slots, frames, e),
    }
}

/// A WINDOW map item's descriptor, for a sort above the window (a
/// derived table's ORDER BY over a window column). The aggregates and
/// passthroughs are the plain map's; the ranking functions are BIGINT
/// (RankWinNode / RowNumberWinNode / NTileWinNode::getDesc make int64),
/// the two distributions DOUBLE, and the navigation functions carry
/// their first argument's descriptor (LagLeadWinNode, FirstValueWinNode,
/// LastValueWinNode, NthValueWinNode::getDesc: `arg->getDesc`).
fn winitem_desc(
    file: &fire_crab_ods::Image,
    page_size: usize,
    msg_slots: &[Vec<MsgSlot>],
    var_slots: &[Option<MsgSlot>],
    frames: &[StreamFrame],
    item: &WinItem,
) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    match item {
        WinItem::Agg(v, op) => {
            mapitem_desc(file, page_size, msg_slots, var_slots, frames, &MapItem::Agg(*v, op.clone()))
        }
        WinItem::Value(e) => expr_desc(file, page_size, msg_slots, var_slots, frames, e),
        WinItem::Fn(name, args) => match name.as_str() {
            "ROW_NUMBER" | "RANK" | "DENSE_RANK" | "NTILE" => {
                Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
            }
            "PERCENT_RANK" | "CUME_DIST" => {
                Some(SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 })
            }
            "LAG" | "LEAD" | "FIRST_VALUE" | "LAST_VALUE" | "NTH_VALUE" => {
                expr_desc(file, page_size, msg_slots, var_slots, frames, args.first()?)
            }
            n if n == "REGR_COUNT" || stat_kind(n).is_some() => mapitem_desc(
                file,
                page_size,
                msg_slots,
                var_slots,
                frames,
                &MapItem::Fn(name.clone(), Vec::new()),
            ),
            _ => None,
        },
    }
}

/// A scalar SysFunction call's descriptor (SysFunction.cpp make*):
/// each arm is one maker below.
fn sysfn_desc(
    file: &fire_crab_ods::Image,
    page_size: usize,
    msg_slots: &[Vec<MsgSlot>],
    var_slots: &[Option<MsgSlot>],
    frames: &[StreamFrame],
    name: &str,
    args: &[Expr],
) -> Option<SlotDesc> {
    use fire_crab_ods::format::dtype;
    use fire_crab_ods::intl;
    let arg = |i: usize| -> Option<SlotDesc> {
        expr_desc(file, page_size, msg_slots, var_slots, frames, args.get(i)?)
    };
    let dbl = || SlotDesc { dtype: dtype::DOUBLE, len: 8, charset: 0, coll: 0 };
    // the transcendental family and friends: DOUBLE (DEC128 over a
    // decimal argument - makeDblDecResult)
    if matches!(
        name,
        "ACOS" | "ACOSH" | "ASIN" | "ASINH" | "ATAN" | "ATAN2" | "ATANH" | "COS" | "COSH" | "COT"
            | "SIN" | "SINH" | "TAN" | "TANH" | "EXP" | "LN" | "LOG" | "LOG10" | "POWER" | "SQRT"
            | "PI"
    ) {
        if name != "PI" {
            let d = arg(0)?;
            if matches!(d.dtype, dtype::DEC64 | dtype::DEC128) {
                return Some(SlotDesc { dtype: dtype::DEC128, len: 16, charset: 0, coll: 0 });
            }
        }
        return Some(dbl());
    }
    match name {
        // ABS: SHORT->LONG, LONG->INT64, the rest through (makeAbs)
        "ABS" => {
            let d = arg(0)?;
            Some(match d.dtype {
                dtype::SHORT => SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 },
                dtype::LONG => SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 },
                dtype::REAL | dtype::DOUBLE | dtype::INT64 | dtype::INT128 | dtype::DEC64
                | dtype::DEC128 => d,
                _ => return Some(dbl()),
            })
        }
        "SIGN" | "ASCII_VAL" => Some(SlotDesc { dtype: dtype::SHORT, len: 2, charset: 0, coll: 0 }),
        "COMPARE_DECFLOAT" => Some(SlotDesc { dtype: dtype::SHORT, len: 2, charset: 0, coll: 0 }),
        "POSITION" | "UNICODE_VAL" => {
            Some(SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 })
        }
        // CEIL/FLOOR widen small ints (makeCeilFloor)
        "CEIL" | "CEILING" | "FLOOR" => {
            let d = arg(0)?;
            Some(match d.dtype {
                dtype::SHORT => SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 },
                dtype::LONG | dtype::INT64 => {
                    SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 }
                }
                dtype::INT128 => SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 },
                dtype::DEC64 | dtype::DEC128 => {
                    SlotDesc { dtype: dtype::DEC128, len: 16, charset: 0, coll: 0 }
                }
                _ => return Some(dbl()),
            })
        }
        // ROUND/TRUNC pass the operand through (scale 0 over one
        // argument - the width is what matters here)
        "ROUND" => {
            let d = arg(0)?;
            if matches!(
                d.dtype,
                dtype::SHORT
                    | dtype::LONG
                    | dtype::INT64
                    | dtype::INT128
                    | dtype::REAL
                    | dtype::DOUBLE
                    | dtype::DEC64
                    | dtype::DEC128
            ) {
                Some(d)
            } else {
                None
            }
        }
        "TRUNC" => {
            let d = arg(0)?;
            if matches!(
                d.dtype,
                dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::INT128 | dtype::DEC64 | dtype::DEC128
            ) {
                Some(d)
            } else {
                Some(dbl())
            }
        }
        // MOD keeps the first operand's width (makeMod)
        "MOD" => {
            let d = arg(0)?;
            if matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64 | dtype::INT128) {
                Some(d)
            } else {
                Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
            }
        }
        // bitwise: the widest exact operand, at least LONG (makeBin);
        // shifts are INT64 (INT128 over one - makeBinShift)
        "BIN_AND" | "BIN_OR" | "BIN_XOR" | "BIN_NOT" => {
            let width = |d: &SlotDesc| -> Option<usize> {
                Some(match d.dtype {
                    dtype::SHORT | dtype::LONG => 4,
                    dtype::INT64 => 8,
                    dtype::INT128 => 16,
                    _ => return None,
                })
            };
            let mut w = 4;
            for x in args {
                let d = expr_desc(file, page_size, msg_slots, var_slots, frames, x)?;
                w = w.max(width(&d)?);
            }
            let (dtype, len) =
                if w <= 4 { (dtype::LONG, 4) } else if w <= 8 { (dtype::INT64, 8) } else { (dtype::INT128, 16) };
            Some(SlotDesc { dtype, len, charset: 0, coll: 0 })
        }
        "BIN_SHL" | "BIN_SHR" => {
            let d = arg(0)?;
            if d.dtype == dtype::INT128 {
                Some(SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 })
            } else {
                Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 })
            }
        }
        // ExtractNode::getDesc: SECOND and MILLISECOND are INTEGERs (scaled),
        // the others SMALLINT (the time zone's name is not converted)
        "EXTRACT" => match args.first() {
            Some(Expr::Literal(Value::Int(5 | 8))) => Some(SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 }),
            Some(Expr::Literal(Value::Int(12))) => None,
            _ => Some(SlotDesc { dtype: dtype::SHORT, len: 2, charset: 0, coll: 0 }),
        },
        // DATEADD is its temporal; DATEDIFF is INT64 (makeDateAdd/Diff)
        "DATEADD" => arg(2),
        "DATEDIFF" => Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 }),
        "FIRST_DAY" | "LAST_DAY" => {
            let d = arg(1)?;
            if d.dtype == dtype::TIMESTAMP {
                Some(SlotDesc { dtype: dtype::TIMESTAMP, len: 8, charset: 0, coll: 0 })
            } else if d.dtype == dtype::TIMESTAMP_TZ {
                Some(SlotDesc { dtype: dtype::TIMESTAMP_TZ, len: 12, charset: 0, coll: 0 })
            } else {
                Some(SlotDesc { dtype: dtype::SQL_DATE, len: 4, charset: 0, coll: 0 })
            }
        }
        "MAXVALUE" | "MINVALUE" => {
            let mut acc: Option<SlotDesc> = None;
            for x in args {
                let d = expr_desc(file, page_size, msg_slots, var_slots, frames, x)?;
                acc = Some(match acc {
                    None => d,
                    Some(a) => unify_descs(&a, &d)?,
                });
            }
            acc
        }
        "ASCII_CHAR" => {
            Some(SlotDesc { dtype: dtype::TEXT, len: 1, charset: intl::CS_NONE, coll: 0 })
        }
        "UNICODE_CHAR" => {
            Some(SlotDesc { dtype: dtype::TEXT, len: 4, charset: intl::CS_UTF8, coll: 0 })
        }
        // HASH is INT64; CRYPT_HASH is VARYING BINARY (makeHash)
        "HASH" => Some(SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 }),
        // CRYPT_HASH digests to VARYING BINARY sized by the named
        // algorithm (makeHash) - underived, declines over ties
        "CRYPT_HASH" => None,
        // LEFT/RIGHT/REVERSE keep the operand's bytes as VARYING
        "LEFT" | "RIGHT" | "REVERSE" => {
            let d = arg(0)?;
            if d.dtype == dtype::BLOB {
                return Some(d);
            }
            let payload = if d.dtype == dtype::VARYING {
                d.len.saturating_sub(2)
            } else if matches!(d.dtype, dtype::TEXT | sortrec::CSTRING) {
                d.len
            } else {
                return None;
            };
            Some(SlotDesc {
                dtype: dtype::VARYING,
                len: payload + 2,
                charset: d.charset,
                coll: d.coll,
            })
        }
        // LPAD/RPAD size by the constant length, else MAX_STR_SIZE
        "LPAD" | "RPAD" => {
            let d = arg(0)?;
            if d.dtype == dtype::BLOB {
                return Some(d);
            }
            if !matches!(d.dtype, dtype::TEXT | dtype::VARYING | sortrec::CSTRING) {
                return None;
            }
            let payload = match args.get(1) {
                Some(Expr::Literal(Value::Int(n))) if *n >= 0 => {
                    let bpc = intl::bytes_per_char(d.charset).max(1) as usize;
                    (*n as usize).saturating_mul(bpc).min(32765)
                }
                _ => 32765,
            };
            Some(SlotDesc {
                dtype: dtype::VARYING,
                len: payload + 2,
                charset: d.charset,
                coll: d.coll,
            })
        }
        // OVERLAY concatenates the two sides' bytes (makeOverlay)
        "OVERLAY" => {
            let a = arg(0)?;
            let b = arg(1)?;
            if a.dtype == dtype::BLOB {
                return Some(a);
            }
            if b.dtype == dtype::BLOB {
                return Some(b);
            }
            let pay = |d: &SlotDesc| {
                if d.dtype == dtype::VARYING {
                    Some(d.len.saturating_sub(2))
                } else if matches!(d.dtype, dtype::TEXT | sortrec::CSTRING) {
                    Some(d.len)
                } else {
                    None
                }
            };
            let (charset, coll) = unify_ttype(&a, &b)?;
            Some(SlotDesc {
                dtype: dtype::VARYING,
                len: pay(&a)?.saturating_add(pay(&b)?).min(32765) + 2,
                charset,
                coll,
            })
        }
        // REPLACE sizes by the substitution math (makeReplace)
        "REPLACE" => {
            let s = arg(0)?;
            let f = arg(1)?;
            let r = arg(2)?;
            for d in [&s, &f, &r] {
                if d.dtype == dtype::BLOB {
                    return Some(*d);
                }
                if !matches!(d.dtype, dtype::TEXT | dtype::VARYING | sortrec::CSTRING) {
                    return None;
                }
            }
            let pay = |d: &SlotDesc| {
                if d.dtype == dtype::VARYING {
                    d.len.saturating_sub(2)
                } else {
                    d.len
                }
            };
            let (sl, fl, rl) = (pay(&s), pay(&f), pay(&r));
            let total = if fl == 0 {
                sl
            } else {
                sl.max(sl + (sl / fl) * rl.saturating_sub(fl)).min(32765)
            };
            let ab = unify_ttype(&s, &f)?;
            let tmp = SlotDesc { dtype: dtype::VARYING, len: 0, charset: ab.0, coll: ab.1 };
            let (charset, coll) = unify_ttype(&tmp, &r)?;
            Some(SlotDesc { dtype: dtype::VARYING, len: total + 2, charset, coll })
        }
        // BASE64/HEX encodings: ASCII VARYING over the expanded bytes
        "BASE64_ENCODE" => {
            let d = arg(0)?;
            if d.dtype == dtype::BLOB {
                return Some(SlotDesc { dtype: dtype::BLOB, len: 8, charset: 2, coll: 0 });
            }
            let payload = if d.dtype == dtype::VARYING {
                d.len.saturating_sub(2)
            } else if matches!(d.dtype, dtype::TEXT | sortrec::CSTRING) {
                d.len
            } else {
                return None;
            };
            let total = (payload + 2) / 3 * 4;
            if total > 32765 {
                return Some(SlotDesc { dtype: dtype::BLOB, len: 8, charset: 2, coll: 0 });
            }
            Some(SlotDesc { dtype: dtype::VARYING, len: total + 2, charset: 2, coll: 0 })
        }
        "HEX_ENCODE" => {
            let d = arg(0)?;
            if d.dtype == dtype::BLOB {
                return Some(SlotDesc { dtype: dtype::BLOB, len: 8, charset: 2, coll: 0 });
            }
            let payload = if d.dtype == dtype::VARYING {
                d.len.saturating_sub(2)
            } else if matches!(d.dtype, dtype::TEXT | sortrec::CSTRING) {
                d.len
            } else {
                return None;
            };
            let total = payload.saturating_mul(2);
            if total > 32765 {
                return Some(SlotDesc { dtype: dtype::BLOB, len: 8, charset: 2, coll: 0 });
            }
            Some(SlotDesc { dtype: dtype::VARYING, len: total + 2, charset: 2, coll: 0 })
        }
        _ => None,
    }
}

/// One sort-map data field: which frame and field id (or slot) to
/// read, and its record shape.
struct MapField {
    frame: usize,
    id: usize,
    field: TieField,
}

/// A sort's tiebreak: every row's filled record bytes, in row
/// order. The comparator refines key ties by them.
struct Tiebreak {
    bytes: Vec<Vec<u8>>,
}

impl<'a> Exec<'a> {
    /// Build every row's sort-record tiebreak bytes: the data fields
    /// the request references (filtered to these frames' contexts),
    /// the per-stream dbkeys, and the varying-key stashes. `key_exprs`
    /// are the sort key expressions (for the key region's length),
    /// `keyvals` the evaluated keys per row (for stash lengths).
    /// Err = the port cannot render this sort (declined, never wrong).
    fn build_tiebreak(
        &self,
        key_exprs: &[Expr],
        keyvals: &[Vec<Value>],
        bindings: &[Vec<StreamFrame>],
        fields_of: &SortFields,
    ) -> Result<Tiebreak, String> {
        use fire_crab_ods::format::dtype;
        let frames = bindings.first().ok_or("sort over no rows unconverted")?;
        // key descriptors and the key region's length
        let mut key_descs = Vec::with_capacity(key_exprs.len());
        for e in key_exprs {
            // (or of a frame around the sort: a trigger's OLD.ID)
            let d = expr_desc(self.file, self.page_size, &self.msg_slots, &self.var_slots, frames, e)
                .or_else(|| expr_desc(self.file, self.page_size, &self.msg_slots, &self.var_slots, &self.frames, e))
                .ok_or_else(|| "a sort key outside the converted descriptors unconverted")?;
            key_descs.push(d);
        }
        let mut key_lens = Vec::with_capacity(key_descs.len());
        let mut stashes: Vec<Option<u8>> = Vec::with_capacity(key_descs.len());
        for d in &key_descs {
            let texty = matches!(d.dtype, dtype::TEXT | dtype::VARYING | sortrec::CSTRING);
            let is_intl = texty && d.ttype() > 4;
            if texty && d.coll != 0 {
                // a collated key's length is the ICU collation's
                // version-dependent keyLength - unconvertible here
                return Err("a sort over a collated key with ties unconverted".into());
            }
            if is_intl {
                let payload =
                    if d.dtype == dtype::VARYING { d.len.saturating_sub(2) } else { d.len };
                let bpc = fire_crab_ods::intl::bytes_per_char(d.charset).max(1) as usize;
                let kl = if bpc > 1 { payload / 2 * 4 } else { payload };
                key_lens.push((d.dtype, kl, 1));
                stashes.push(None);
            } else {
                key_lens.push((d.dtype, sortrec::key_len(d.dtype, d.len), 0));
                stashes.push(if sortrec::varying_key(d.dtype, false) {
                    Some(d.charset)
                } else {
                    None
                });
            }
        }
        let key_len = sortrec::key_region_len(&key_lens);
        // data fields: per frame, field-id order, key-deduped
        let volatile = |dt: u8, ttype: u16| {
            let intl = matches!(dt, dtype::TEXT | dtype::VARYING | sortrec::CSTRING) && ttype > 4;
            intl || matches!(dt, dtype::DEC64 | dtype::DEC128 | dtype::SQL_TIME_TZ | dtype::TIMESTAMP_TZ)
        };
        let mut fields: Vec<MapField> = Vec::new();
        let mut persistent: Vec<bool> = Vec::new();
        for (fi, f) in frames.iter().enumerate() {
            if let Some(rel) = f.relation.as_ref() {
                let rel_id =
                    resolve_relation(self.file, self.page_size, rel).ok_or("sort over a missing relation unconverted")?;
                let formats = relation_or_system_formats(self.file, self.page_size, rel_id, rel);
                let (_, descs) =
                    formats.iter().max_by_key(|(n, _)| *n).ok_or("sort over a relation without format unconverted")?;
                let cols = relation_columns(self.file, self.page_size, rel);
                // field-id (bitmap) order, not reference order
                let mut got: Vec<(usize, MapField)> = Vec::new();
                if let Some(names) = fields_of.names.get(&f.context) {
                    for want in names {
                        let want = want.trim_end();
                        let Some(col) = cols.iter().find(|c| {
                            c.name.trim_end().eq_ignore_ascii_case(want)
                        }) else {
                            continue;
                        };
                        let fid = col.field_id as usize;
                        let Some(d) = descs.get(fid) else { continue };
                        // a plain-column key carries no second copy
                        // (unless volatile: INTL/decfloat/tz keys do)
                        let ttype = d.sub_type as u16;
                        let is_key = key_exprs.iter().any(|e| match e {
                            Expr::Field(c, n) => {
                                *c == f.context && n.trim_end().eq_ignore_ascii_case(want)
                            }
                            _ => false,
                        });
                        if is_key && !volatile(d.dtype, ttype) {
                            continue;
                        }
                        got.push((fid, MapField {
                            frame: fi,
                            id: fid,
                            field: TieField {
                                dtype: d.dtype,
                                len: d.length as usize,
                                charset: fire_crab_ods::intl::charset_id(d.sub_type) as u32,
                                binary: fire_crab_ods::intl::charset_id(d.sub_type)
                                    == fire_crab_ods::intl::CS_OCTETS,
                            },
                        }));
                    }
                }
                got.sort_by_key(|g| g.0);
                for (_, mf) in got {
                    fields.push(mf);
                    persistent.push(true);
                }
            } else {
                // a slot frame: stamped descriptors or nothing
                let stamped = f.slot_descs.as_ref().ok_or(
                    "a sort over an underived union branch with ties unconverted",
                )?;
                if stamped.is_empty() {
                    // window-extra frames: computed columns omitted
                    // (roadmap boundary)
                    continue;
                }
                if let Some(slots) = fields_of.slots.get(&f.context) {
                    let mut got: Vec<u16> = slots.iter().copied().collect();
                    got.sort_unstable();
                    for slot in got {
                        let Some(d) = stamped.get(slot as usize) else {
                            return Err(
                                "a sort over a short union stamp with ties unconverted".into()
                            );
                        };
                        let is_key = key_exprs.iter().any(|e| match e {
                            Expr::Fid(c, s) => *c == f.context && *s == slot,
                            _ => false,
                        });
                        if is_key && !volatile(d.dtype, d.ttype()) {
                            continue;
                        }
                        fields.push(MapField {
                            frame: fi,
                            id: slot as usize,
                            field: d.tie_field(),
                        });
                        persistent.push(false);
                    }
                }
            }
        }
        // refetch: past the threshold the persistent fields leave the
        // record and rows refetch by dbkey (this executor serves no
        // views, so every relation frame is persistent)
        let total: usize = fields.iter().map(|f| f.field.len).sum();
        let mut kept: Vec<MapField> = Vec::new();
        if sortrec::refetch(total) {
            for (f, p) in fields.into_iter().zip(persistent.iter()) {
                if !p {
                    kept.push(f);
                }
            }
        } else {
            kept = fields;
        }
        let tie_fields: Vec<TieField> = kept.iter().map(|f| f.field).collect();
        let layout = sortrec::TieLayout::build(key_len, &tie_fields, frames.len(), stashes.iter().filter(|s| s.is_some()).count(), true);
        // fill every row
        let mut bytes = Vec::with_capacity(bindings.len());
        for (bi, binding) in bindings.iter().enumerate() {
            let mut rec = layout.zero();
            let mut row_vals = Vec::with_capacity(kept.len());
            for mf in &kept {
                let fr = binding.get(mf.frame);
                let mut v =
                    fr.and_then(|fr| fr.row.get(mf.id)).cloned().unwrap_or(Value::Null);
                // a slot-indexed frame stamps its unified descs (a union's
                // output desc): the sort record holds the UNION output's
                // bytes, so an exact value under a decfloat slot renders
                // as the WIDENED decfloat's bytes (a value-tied int and
                // decfloat would otherwise break by heterogeneous bytes),
                // and a dec16 value under a dec34 slot widens (re-encoded,
                // bias and all). An approximate or text value under a
                // decfloat slot declines (its widening is the
                // interpreter's shape); a decfloat past dec16's range
                // likewise.
                if let Some(sd) =
                    fr.and_then(|fr| fr.slot_descs.as_ref()).and_then(|s| s.get(mf.id))
                {
                    use fire_crab_ods::decfloat as dfl;
                    if matches!(sd.dtype, dtype::DEC64 | dtype::DEC128)
                        && !matches!(v, Value::DecFloat16(_) | Value::DecFloat34(_) | Value::Null)
                    {
                        match dec_promote_exact(&v) {
                            Some(d) if sd.dtype == dtype::DEC128 => {
                                v = Value::DecFloat34(dfl::dec_to_bits(&d));
                            }
                            Some(dfl::Dec::Finite { neg, coeff, exp }) => {
                                match dfl::fit_dec64(neg, coeff, exp) {
                                    Some(b) => v = Value::DecFloat16(b),
                                    None => return Err("a sort over a decfloat past dec16's range unconverted".into()),
                                }
                            }
                            _ => return Err("a sort over an approximate value in a decfloat union slot unconverted".into()),
                        }
                    }
                    if sd.dtype == dtype::DEC128 {
                        if let Value::DecFloat16(x) = v {
                            v = Value::DecFloat34(dfl::dec_to_bits(&dfl::decode_dec64(x)));
                        }
                    }
                }
                row_vals.push(v);
            }
            let mut ids = Vec::with_capacity(frames.len());
            for (fi, _) in frames.iter().enumerate() {
                // the sort record carries the record's transaction: this one,
                // for a row the request wrote - if the record has its place
                // (a transaction with no number yet gets one above any it reads)
                let own = Some(WRITE_AS.with(|w| w.get()).unwrap_or(i64::MAX as u64))
                    .filter(|_| binding.get(fi).is_some_and(|fr| fr.recno.is_some_and(|n| n < NEW_RECORD)));
                let mine = binding.get(fi).is_some_and(|fr| fr.txn == Some(WRITTEN_TXN));
                if mine && own.is_none() {
                    return Err("a sort tie over a row this request wrote unconverted".into());
                }
                let (db, tr, valid) = match binding.get(fi) {
                    Some(fr) => match (fr.recno, fr.txn) {
                        (Some(r), Some(t)) => (r, own.filter(|_| mine).unwrap_or(t) as i64, true),
                        _ => (0, 0, false),
                    },
                    None => (0, 0, false),
                };
                ids.push((db, tr, valid));
            }
            let kv = keyvals.get(bi).cloned().unwrap_or_default();
            let mut stash_vals = Vec::new();
            for (ki, sc) in stashes.iter().enumerate() {
                let Some(cs) = sc else { continue };
                let kvv = kv.get(ki).unwrap_or(&Value::Null);
                let len = match kvv {
                    Value::Null => 0,
                    Value::Text(s) => {
                        match sortrec::encode_text_value(s, *cs) {
                            Some(b) => b.len().min(65535) as u16,
                            None => {
                                return Err(
                                    "a sort key untransliterable to its charset unconverted".into()
                                )
                            }
                        }
                    }
                    _ => return Err("a varying sort key with a non-text value unconverted".into()),
                };
                stash_vals.push(len);
            }
            let encode = |s: &str, cs: u32| sortrec::encode_text_value(s, cs as u8);
            if !sortrec::fill_row(&layout, &mut rec, &tie_fields, &row_vals, &ids, &stash_vals, &encode) {
                return Err("a sort value outside the converted record bytes unconverted".into());
            }
            bytes.push(rec);
        }
        Ok(Tiebreak { bytes })
    }
}

/// `AffectedRows` (req.h, exe.cpp): what ROW_COUNT answers. A cursor
/// opening clears it (ForNode::execute) and each row it fetches bumps
/// `fetched` (Cursor::fetchNext); a modify or erase raises the write flag
/// when it starts and bumps `modified` for each record; the count is
/// `modified` once the flag is up, `fetched` otherwise.
#[derive(Clone, Copy, Default)]
struct Affected {
    write: bool,
    fetched: i64,
    modified: i64,
}

impl Affected {
    fn count(&self) -> i64 {
        if self.write { self.modified } else { self.fetched }
    }
}

/// One change a writing request made, in the order it made them: the
/// relation, the record number (None for a NEW record - where it goes
/// is the storing of it), and the record's values by field id (None for
/// an erase). A new record the request went on to change is listed once,
/// as it ended; one it went on to erase stays in the list with neither a
/// number nor values.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub relation: String,
    pub recno: Option<u64>,
    /// (shared with what the request's later reads find)
    pub row: Option<std::sync::Arc<Vec<Value>>>,
    /// for a NEW record, the record number the request took it to have
    /// when it read the relation afterwards - where `DPM_store` puts it
    /// (`fire_crab_ods::dpm`). [apply_changes] stores it there or fails.
    pub placed: Option<u64>,
}

/// A record's data as a request's page work keeps it until the request ends:
/// long data packed, as on its page. (200,000 rows of a VARCHAR(32000) hold
/// 6.4 GB unpacked, and a few MB packed.)
#[derive(Clone, Debug, PartialEq)]
pub enum Kept {
    Plain(Vec<u8>),
    Packed(Vec<u8>),
}

impl Kept {
    fn bytes(&self) -> std::borrow::Cow<'_, [u8]> {
        match self {
            Kept::Plain(b) => std::borrow::Cow::Borrowed(b),
            // (packed by [Kept::pack]: it unpacks)
            Kept::Packed(b) => std::borrow::Cow::Owned(fire_crab_ods::sqz::unpack(b).unwrap_or_default()),
        }
    }

    fn pack(&mut self) {
        let Kept::Plain(b) = self else { return };
        if b.len() < 256 || b.len() > fire_crab_ods::sqz::MAX_UNPACKED {
            return;
        }
        let mut packed = fire_crab_ods::sqz::pack(b);
        if packed.len() < b.len() / 2 {
            packed.shrink_to_fit();
            *self = Kept::Packed(packed);
        }
    }
}

impl From<Vec<u8>> for Kept {
    fn from(b: Vec<u8>) -> Self {
        Kept::Plain(b)
    }
}

/// One thing a request did to a relation's pages, as the engine's data
/// page manager would have done it: the page work of a request in the
/// order it was done - INCLUDING what was later undone and the undoing
/// of it, which leave their marks on where later records go.
#[derive(Clone, Debug, PartialEq)]
pub enum PageOp {
    /// `DPM_store`; `recno` is the number the record was given, and must
    /// be given again
    Store { rel: u16, recno: u64, format_no: u8, image: Kept },
    /// `VIO_modify`: a new version, the old one behind it
    Modify { rel: u16, recno: u64, format_no: u8, image: Kept },
    /// `VIO_erase`: a deleted stub, the old version behind it
    Erase { rel: u16, recno: u64 },
    /// `VIO_update_in_place`: the transaction's own version written again
    /// (`None`: as a deleted stub)
    Rewrite { rel: u16, recno: u64, format_no: u8, image: Option<Kept> },
    /// an undone store: `VIO_backout` of a record with nothing behind it
    Delete { rel: u16, recno: u64 },
    /// an undone change or erase: `VIO_backout` to the version behind,
    /// whose data is `image`
    Backout { rel: u16, recno: u64, image: Kept },
    /// BEFORE A WRITE, the version of a DEAD transaction at the record's
    /// head backed out (`VIO_chase_record_version` meeting `tra_dead`:
    /// `VIO_backout`) to the version behind it - the one the request
    /// read - whose data is `image`
    Clear { rel: u16, recno: u64, image: Kept },
    /// an undone change of a record the request had written before: the
    /// savepoint's undo data written back (`VIO_update_in_place`)
    Restore { rel: u16, recno: u64, format_no: u8, image: Option<Kept> },
    /// not page work: one of the engine's savepoints opened, released
    /// into the one under it, or - the `n` on top, merged into one -
    /// rolled back. The undoing that follows a rollback is in the list;
    /// the savepoints say what the INDEXES are left with ([IndexRefs]).
    Save(SaveOp),
}

/// What became of a savepoint ([PageOp::Save]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SaveOp {
    Start,
    Release,
    Rollback(usize),
}

/// What a write replaced in the executor's own state.
enum Journal {
    /// a record of the overlay: what it held (`None`: it was not there)
    Overlay(u16, u64, Option<Option<std::sync::Arc<Vec<Value>>>>),
    /// the values of a change in the list, rewritten where it stands (a
    /// record stored without a place, then changed or erased)
    Row(usize, Option<std::sync::Arc<Vec<Value>>>),
}

/// Where the engine opens a savepoint in a request.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SaveKind {
    /// `BlockNode::execute`: every `blr_block`, on its way in
    Block,
    /// `SavepointEncloseNode`: `blr_start_savepoint`, which DSQL puts
    /// around each writing statement of a block that has handlers
    Statement,
    /// `ForNode::execute`: a cursor's loop - ONLY WHEN the savepoint it
    /// opens under already has changes (`Savepoint::hasChanges`)
    For,
    /// `EXE_start`: a trigger's request
    Call,
}

/// One of the engine's savepoints, as the request holds it. An error is
/// undone by the block that handles it, which rolls back the savepoints
/// ABOVE its own (`BlockNode::execute`) - a failing statement's, an inner
/// block's whose handler failed, a loop's with all its rows - and a
/// trigger's request by `EXE_start` itself. A savepoint that ends well is
/// released into the one under it, which then has its changes.
struct Save {
    /// a loop over a savepoint with no changes opens none
    started: bool,
    /// something was written under it (`hasChanges`)
    changed: bool,
    /// where the change list and the journal stood when it opened
    mark: (usize, usize),
    kind: SaveKind,
}

impl PageOp {
    /// ...done, and kept to be done again when the request is written.
    fn kept(mut self) -> Self {
        match &mut self {
            PageOp::Store { image, .. } | PageOp::Modify { image, .. } | PageOp::Backout { image, .. } | PageOp::Clear { image, .. } => image.pack(),
            PageOp::Rewrite { image: Some(image), .. } | PageOp::Restore { image: Some(image), .. } => image.pack(),
            _ => {}
        }
        self
    }

    /// Do it, under transaction `tx`. A store answers the record number
    /// the record was given.
    fn run(
        &self,
        file: &mut fire_crab_ods::Image,
        page_size: usize,
        tx: u32,
        hints: &mut std::collections::HashMap<u16, fire_crab_ods::dpm::Hints>,
    ) -> Result<Option<u64>, String> {
        use fire_crab_ods::dpm;
        let at = |file: &fire_crab_ods::Image, rel: u16, recno: u64| {
            dpm::page_of(file, page_size, rel, recno).ok_or_else(|| format!("record {} of relation {} has no data page", recno, rel))
        };
        match self {
            PageOp::Store { rel, format_no, image, .. } => {
                let at = dpm::store(file, page_size, *rel, *format_no, &image.bytes(), tx, hints.entry(*rel).or_default())?;
                return Ok(dpm::record_number(file, page_size, at.page_no, at.slot));
            }
            PageOp::Save(_) => {}
            PageOp::Modify { rel, recno, format_no, image } => {
                let (page, line) = at(file, *rel, *recno)?;
                dpm::modify(file, page_size, *rel, tx, page, line, &image.bytes(), *format_no, hints.entry(*rel).or_default())?;
            }
            PageOp::Erase { rel, recno } => {
                let (page, line) = at(file, *rel, *recno)?;
                dpm::erase(file, page_size, *rel, tx, page, line, hints.entry(*rel).or_default())?;
            }
            PageOp::Rewrite { rel, recno, format_no, image } | PageOp::Restore { rel, recno, format_no, image } => {
                let (page, line) = at(file, *rel, *recno)?;
                dpm::rewrite(file, page_size, *rel, page, line, image.as_ref().map(Kept::bytes).as_deref(), *format_no, hints.entry(*rel).or_default())?;
            }
            PageOp::Delete { rel, recno } => {
                let (page, line) = at(file, *rel, *recno)?;
                dpm::delete_version(file, page_size, *rel, page, line, hints.entry(*rel).or_default())?;
            }
            PageOp::Backout { rel, recno, image } | PageOp::Clear { rel, recno, image } => {
                let (page, line) = at(file, *rel, *recno)?;
                dpm::backout(file, page_size, *rel, page, line, &image.bytes(), hints.entry(*rel).or_default())?;
            }
        }
        Ok(None)
    }
}

/// What a writing request did ([execute_writing_whole]).
pub struct Writing {
    pub sends: Vec<(u8, Vec<Value>)>,
    /// the records as the request left them
    pub changes: Vec<Change>,
    /// the generators it advanced, and where each stands
    pub generators: Vec<(i64, i64)>,
    /// its page work in order, when all of it was followed (`None`: a
    /// record was stored whose place the executor did not know)
    pub pages: Option<Vec<PageOp>>,
}

/// WRITE what a request did into the image it ran against
/// ([execute_writing_whole]): its page work replayed as it was done -
/// the undone part with it, so that every record lies where the engine
/// leaves it - under one new committed transaction, the index entries of
/// the records as they ended, and the generators. Without the page work
/// (`pages` is `None`) it is [apply_changes]. The transaction's number
/// is returned (0: nothing was written).
pub fn apply_writing(file: &mut fire_crab_ods::Image, page_size: usize, w: &Writing) -> Result<u32, String> {
    use fire_crab_ods::dml;
    let Some(pages) = &w.pages else {
        let tx = apply_changes(file, page_size, &w.changes)?;
        apply_generators(file, page_size, &w.generators)?;
        return Ok(tx);
    };
    if pages.is_empty() {
        apply_generators(file, page_size, &w.generators)?;
        return Ok(0);
    }
    let tx = dml::begin_committed_tx(file, page_size)?;
    apply_writing_under(file, page_size, w, tx)?;
    Ok(tx)
}

/// [apply_writing] under a transaction of the CALLER's - one it began
/// and will end: left active or made dead, the records written are
/// versions no other reader takes and the engine backs out; committed,
/// they are the request's work. The generators are written either way
/// (a generator is outside transactions - the engine's too). It needs
/// the request's page work (`pages`): a request whose work was not
/// followed is refused.
pub fn apply_writing_under(file: &mut fire_crab_ods::Image, page_size: usize, w: &Writing, tx: u32) -> Result<(), String> {
    let Some(pages) = &w.pages else {
        return Err("a request whose page work was not followed, under a transaction of the caller's - unconverted".into());
    };
    apply_generators(file, page_size, &w.generators)?;
    if pages.is_empty() {
        return Ok(());
    }
    // the index entries, decided on the image as it is before the pages
    // are written
    let mut refs = IndexRefs::new(file, page_size);
    for op in pages {
        refs.see(op)?;
    }
    let entries = refs.entries()?;
    let mut hints: std::collections::HashMap<u16, fire_crab_ods::dpm::Hints> = Default::default();
    for op in pages {
        let got = op.run(file, page_size, tx, &mut hints)?;
        if let PageOp::Store { rel, recno, .. } = op {
            if got != Some(*recno) {
                return Err(format!("a new record of relation {} read as record {} was stored as {:?}", rel, recno, got));
            }
        }
    }
    for (rel, ix, key, recno) in entries {
        ix.insert_reference(file, page_size, rel, &key, recno)?;
    }
    Ok(())
}

/// THE INDEX ENTRIES A REQUEST LEAVES. The engine's index holds an entry
/// for every key a version of a record has, and holds one TWICE when it
/// was written twice: "btr.cpp:insert_node() allows duplicate nodes which
/// work as an index entry reference counter" (Savepoint.cpp). So what is
/// left is not the keys of the records as they ended, but what was put in
/// and what was taken out on the way:
///
/// - a store puts in the record's keys, a change the new key where it is
///   not the key of the version it replaces (`IDX_store`, `IDX_modify`);
/// - a version the transaction wrote and then wrote over is KEPT AS UNDO
///   DATA by the savepoint that first sees it so (`verb_post`), and its
///   key is taken out when that savepoint is released into one that had
///   the record already - or at once, when the savepoint itself had -
///   unless the version now current, or the one the record goes back to
///   under the next savepoint, has that key
///   (`VerbAction::garbageCollectIdxLite`); released into a savepoint
///   that had not seen the record, the undo data is handed down
///   (`VerbAction::mergeTo`), and a whole savepoint is where the one
///   under it has nothing of the relation (`Savepoint::rollforward`);
/// - a savepoint rolled back takes out the key of each version it
///   discards that no version staying has (`VerbAction::undo`:
///   `VIO_backout`, or the undo data written back and
///   `VIO_garbage_collect_idx`).
///
/// This follows a request's page work and savepoints ([PageOp]) and
/// answers the entries to write.
struct IndexRefs<'a> {
    file: &'a fire_crab_ods::Image,
    page_size: usize,
    /// a relation's newest format and its indexes (none: not followed)
    shapes: std::collections::HashMap<u16, (Vec<fire_crab_ods::format::Descriptor>, Vec<PlainIndex>)>,
    /// the records the request has written, as they are (`None`: erased)
    current: std::collections::HashMap<(u16, u64), Option<Vec<Value>>>,
    /// ...and the version behind each (`None`: stored by the request)
    behind: std::collections::HashMap<(u16, u64), Option<Vec<Value>>>,
    /// the savepoints, the request's own first: per relation the records
    /// seen and the undo data kept
    levels: Vec<std::collections::BTreeMap<u16, VerbAction>>,
    /// (relation, index, key, record) -> entries put in less taken out
    count: std::collections::BTreeMap<(u16, usize, Vec<u8>, u64), i64>,
    /// the records whose dead head was backed out first ([PageOp::Clear]):
    /// the version behind the record's first write is THIS one, not the
    /// one at its line in the file. (The dead version's own entries are
    /// left in the index, as a rollback leaves them: an entry more than
    /// the versions account for is what the index allows.)
    cleared: std::collections::HashMap<(u16, u64), Vec<Value>>,
}

/// `VerbAction`: what one savepoint knows of one relation.
#[derive(Default)]
struct VerbAction {
    records: std::collections::BTreeSet<u64>,
    undo: std::collections::BTreeMap<u64, Vec<Value>>,
}

impl<'a> IndexRefs<'a> {
    fn new(file: &'a fire_crab_ods::Image, page_size: usize) -> Self {
        IndexRefs {
            file,
            page_size,
            shapes: Default::default(),
            current: Default::default(),
            behind: Default::default(),
            levels: vec![Default::default()],
            count: Default::default(),
            cleared: Default::default(),
        }
    }

    /// Whether the relation has indexes to follow.
    fn indexed(&mut self, rel: u16) -> Result<bool, String> {
        if !self.shapes.contains_key(&rel) {
            let (_, descs) = fire_crab_ods::format::relation_formats(self.file, self.page_size, rel)
                .into_iter()
                .max_by_key(|(n, _)| *n)
                .ok_or("relation has no format")?;
            let indexes = plain_indexes(self.file, self.page_size, rel, &descs).map_err(|e| format!("relation {}: {}", rel, e))?;
            self.shapes.insert(rel, (descs, indexes));
        }
        Ok(!self.shapes[&rel].1.is_empty())
    }

    fn keys(&self, rel: u16, row: &[Value]) -> Result<Vec<Vec<u8>>, String> {
        self.shapes[&rel].1.iter().map(|ix| ix.key(row)).collect()
    }

    fn put(&mut self, rel: u16, recno: u64, keys: Vec<Vec<u8>>, mine: &[Option<&Vec<Vec<u8>>>], by: i64) {
        for (i, key) in keys.into_iter().enumerate() {
            if mine.iter().flatten().any(|other| other[i] == key) {
                continue;
            }
            *self.count.entry((rel, i, key, recno)).or_default() += by;
        }
    }

    /// `verb_post`: the savepoint on top sees a record written; `old` is
    /// the version written over, when that was the transaction's own.
    fn post(&mut self, rel: u16, recno: u64, old: Option<Vec<Value>>) -> Result<(), String> {
        let action = self.levels.last_mut().expect("a savepoint").entry(rel).or_default();
        if action.records.insert(recno) {
            if let Some(old) = old {
                action.undo.insert(recno, old);
            }
            return Ok(());
        }
        let Some(old) = old else { return Ok(()) };
        // "Double update us posting. The old_data will not be used, so
        // make sure we garbage collect"
        let before = action.undo.get(&recno).cloned();
        self.collect_lite(rel, recno, &old, before)
    }

    /// `garbageCollectIdxLite`: the key of `going` is taken out unless
    /// the current version has it, or the one before - the undo data
    /// `before` if there is any, the version behind the record if not.
    fn collect_lite(&mut self, rel: u16, recno: u64, going: &[Value], before: Option<Vec<Value>>) -> Result<(), String> {
        let next = match self.current.get(&(rel, recno)) {
            Some(Some(row)) => Some(self.keys(rel, row)?),
            _ => None,
        };
        let prev = match (&before, self.behind.get(&(rel, recno))) {
            (Some(row), _) => Some(self.keys(rel, row)?),
            (None, Some(Some(row))) => Some(self.keys(rel, row)?),
            _ => None,
        };
        let keys = self.keys(rel, going)?;
        self.put(rel, recno, keys, &[next.as_ref(), prev.as_ref()], -1);
        Ok(())
    }

    /// `Savepoint::rollforward`: the one on top into the one under it.
    fn release(&mut self) -> Result<(), String> {
        if self.levels.len() < 2 {
            return Err("a savepoint released that was not opened".into());
        }
        let top = self.levels.pop().expect("a savepoint");
        for (rel, action) in top {
            let under = self.levels.last_mut().expect("a savepoint");
            let Some(next) = under.get_mut(&rel) else {
                // "next savepoint didn't touch this table yet - send whole action"
                under.insert(rel, action);
                continue;
            };
            let mut going = Vec::new();
            for (recno, old) in action.undo {
                if next.records.contains(&recno) {
                    going.push((recno, old, next.undo.get(&recno).cloned()));
                } else {
                    next.undo.insert(recno, old);
                }
            }
            next.records.extend(action.records);
            for (recno, old, before) in going {
                self.collect_lite(rel, recno, &old, before)?;
            }
        }
        Ok(())
    }

    /// `VerbAction::undo`, for the savepoint on top.
    fn rollback(&mut self) -> Result<(), String> {
        if self.levels.len() < 2 {
            return Err("a savepoint rolled back that was not opened".into());
        }
        let top = self.levels.pop().expect("a savepoint");
        for (rel, action) in top {
            for recno in action.records {
                let at = (rel, recno);
                let dead = self.current.get(&at).cloned().flatten();
                let behind = match self.behind.get(&at) {
                    Some(Some(row)) => Some(self.keys(rel, row)?),
                    _ => None,
                };
                match action.undo.get(&recno) {
                    None => {
                        // VIO_backout: the transaction's version goes
                        self.current.remove(&at);
                        self.behind.remove(&at);
                        if let Some(dead) = dead {
                            let keys = self.keys(rel, &dead)?;
                            self.put(rel, recno, keys, &[behind.as_ref()], -1);
                        }
                    }
                    Some(old) => {
                        // the undo data written back; what it replaces
                        // is collected against every version staying -
                        // on the pages, and in the savepoints' undo data
                        let mut staying = vec![self.keys(rel, old)?];
                        for level in &self.levels {
                            if let Some(row) = level.get(&rel).and_then(|a| a.undo.get(&recno)) {
                                staying.push(self.keys(rel, row)?);
                            }
                        }
                        self.current.insert(at, Some(old.clone()));
                        if let Some(dead) = dead {
                            let keys = self.keys(rel, &dead)?;
                            let mut mine: Vec<Option<&Vec<Vec<u8>>>> = staying.iter().map(Some).collect();
                            mine.push(behind.as_ref());
                            self.put(rel, recno, keys, &mine, -1);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// One thing the request did.
    fn see(&mut self, op: &PageOp) -> Result<(), String> {
        use fire_crab_ods::format;
        match op {
            PageOp::Save(SaveOp::Start) => self.levels.push(Default::default()),
            PageOp::Save(SaveOp::Release) => self.release()?,
            PageOp::Save(SaveOp::Rollback(n)) => {
                // "Merge all savepoints (except the given one) into a single one"
                for _ in 1..*n {
                    self.release()?;
                }
                self.rollback()?;
            }
            // the undoing is the rollback's, and followed there
            PageOp::Delete { .. } | PageOp::Backout { .. } | PageOp::Restore { .. } => {}
            PageOp::Clear { rel, recno, image } => {
                if self.indexed(*rel)? {
                    let row = format::decode_record(&image.bytes(), &self.shapes[rel].0);
                    self.cleared.insert((*rel, *recno), row);
                }
            }
            PageOp::Store { rel, recno, image, .. } => {
                if !self.indexed(*rel)? {
                    return Ok(());
                }
                let row = format::decode_record(&image.bytes(), &self.shapes[rel].0);
                let keys = self.keys(*rel, &row)?;
                self.put(*rel, *recno, keys, &[], 1);
                self.current.insert((*rel, *recno), Some(row));
                self.behind.insert((*rel, *recno), None);
                self.post(*rel, *recno, None)?;
            }
            PageOp::Modify { rel, recno, image, .. } | PageOp::Rewrite { rel, recno, image: Some(image), .. } => {
                if !self.indexed(*rel)? {
                    return Ok(());
                }
                let at = (*rel, *recno);
                let row = format::decode_record(&image.bytes(), &self.shapes[rel].0);
                let old = self.replaced(*rel, *recno)?;
                let mine = match &old.1 {
                    Some(row) => Some(self.keys(*rel, row)?),
                    None => None,
                };
                let keys = self.keys(*rel, &row)?;
                self.put(*rel, *recno, keys, &[mine.as_ref()], 1);
                self.current.insert(at, Some(row));
                self.post(*rel, *recno, if old.0 { old.1 } else { None })?;
            }
            PageOp::Erase { rel, recno } | PageOp::Rewrite { rel, recno, image: None, .. } => {
                if !self.indexed(*rel)? {
                    return Ok(());
                }
                let old = self.replaced(*rel, *recno)?;
                self.current.insert((*rel, *recno), None);
                self.post(*rel, *recno, if old.0 { old.1 } else { None })?;
            }
        }
        Ok(())
    }

    /// The version a write replaces: whether it is the transaction's own,
    /// and its values (none: an erased one). A record's first write has
    /// the version on the pages behind it from then on.
    fn replaced(&mut self, rel: u16, recno: u64) -> Result<(bool, Option<Vec<Value>>), String> {
        use fire_crab_ods::{dpm, format};
        if let Some(row) = self.current.get(&(rel, recno)) {
            return Ok((true, row.clone()));
        }
        if let Some(row) = self.cleared.get(&(rel, recno)) {
            self.behind.insert((rel, recno), Some(row.clone()));
            return Ok((false, Some(row.clone())));
        }
        let old = dpm::page_of(self.file, self.page_size, rel, recno)
            .and_then(|(page, line)| dpm::whole_image(self.file, self.page_size, rel, page, line))
            .map(|image| format::decode_record(&image, &self.shapes[&rel].0))
            .ok_or_else(|| format!("record {} of relation {} is not read - its index entries are not written", recno, rel))?;
        self.behind.insert((rel, recno), Some(old.clone()));
        Ok((false, Some(old)))
    }

    /// The entries to write: every one put in and not taken out again.
    fn entries(self) -> Result<Vec<(u16, PlainIndex, Vec<u8>, u64)>, String> {
        let mut out = Vec::new();
        for ((rel, i, key, recno), n) in self.count {
            if n < 0 {
                return Err(format!("an index entry of record {} of relation {} taken out that was not put in", recno, rel));
            }
            for _ in 0..n {
                out.push((rel, self.shapes[&rel].1[i].clone(), key.clone(), recno));
            }
        }
        Ok(out)
    }
}

/// WRITE a request's changes into a database image, under one new
/// committed transaction (its number is returned; 0 when there was
/// nothing to write): a changed record's new version in its place with
/// the old one behind it, an erased record's stub (`fire_crab_ods::dml`,
/// the writer the wire server's own statements go through), a new record
/// where the engine's `DPM_store` would put it (`fire_crab_ods::dpm`).
///
/// The image is the one the request ran against (its record numbers are
/// the changes' own). The relation's indexes get their entries as the
/// engine's `IDX_store` / `IDX_modify` make them; a relation with a
/// computed or a partial index refuses. A unique index and a foreign
/// key are NOT checked here: the list is a request's that ran through
/// [execute_writing], which raises a duplicate key, a key without its
/// target and a key still referred to as each record is written. On an error the image is left part-written -
/// work on a copy.
pub fn apply_changes(
    file: &mut fire_crab_ods::Image,
    page_size: usize,
    changes: &[Change],
) -> Result<u32, String> {
    use fire_crab_ods::{dml, format};
    if changes.is_empty() {
        return Ok(0);
    }
    let per_dp = format::max_recs_per_dp(page_size);
    let mut shapes: std::collections::HashMap<String, (u16, u8, Vec<format::Descriptor>)> = Default::default();
    let mut indexes: std::collections::HashMap<u16, Vec<PlainIndex>> = Default::default();
    for c in changes {
        if shapes.contains_key(&c.relation) {
            continue;
        }
        let rel = resolve_relation(file, page_size, &c.relation)
            .ok_or_else(|| format!("relation {} not found", c.relation))?;
        let (no, descs) = format::relation_formats(file, page_size, rel)
            .into_iter()
            .max_by_key(|(n, _)| *n)
            .ok_or("relation has no format")?;
        indexes.insert(rel, plain_indexes(file, page_size, rel, &descs).map_err(|e| format!("relation {}: {}", c.relation, e))?);
        shapes.insert(c.relation.clone(), (rel, no, descs));
    }
    // ONE VERSION A RECORD, as the engine keeps one per transaction: the
    // first change of a record makes its new version (the old one goes
    // behind), every later one REWRITES that version where it lies
    // (VIO_update_in_place - `dpm::rewrite`), and so does a change to a
    // record the list itself stored. The page work is done change by
    // change, in order; the INDEX entries are those of the state the
    // record ENDS in (the ones of the states between are taken away as
    // the statements' savepoints merge - `garbageCollectIdxLite`).
    let mut last: std::collections::HashMap<(&str, u64), usize> = Default::default();
    for (i, c) in changes.iter().enumerate() {
        if let Some(r) = c.recno {
            last.insert((c.relation.as_str(), r), i);
        }
    }
    let stored_at: std::collections::HashMap<(&str, u64), usize> = changes
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.placed.map(|r| ((c.relation.as_str(), r), i)))
        .collect();
    let mut seen: std::collections::HashSet<(&str, u64)> = Default::default();
    let tx = dml::begin_committed_tx(file, page_size)?;
    // what the engine's attachment remembers from one store to the next
    let mut hints: std::collections::HashMap<u16, fire_crab_ods::dpm::Hints> = Default::default();
    for c in changes.iter() {
        let (rel, format_no, descs) = &shapes[&c.relation];
        // the state the record ends in, for its index entries
        let key_of = c.recno.or(c.placed).map(|r| (c.relation.as_str(), r));
        let ended = match key_of.and_then(|k| last.get(&k)) {
            Some(&j) => &changes[j].row,
            None => &c.row,
        };
        // a change to a record already written by this list
        let again = c.recno.is_some_and(|r| {
            let key = (c.relation.as_str(), r);
            stored_at.contains_key(&key) || !seen.insert(key)
        });
        let image = match &c.row {
            Some(row) => Some(
                format::encode_record(descs, row)
                    .ok_or_else(|| format!("a record of {} that does not encode", c.relation))?,
            ),
            None => None,
        };
        // record number -> (data page of that sequence, line)
        let place = |file: &fire_crab_ods::Image, recno: u64| -> Result<(u32, u16), String> {
            let seq = (recno / per_dp) as u32;
            relation_data_pages(file, page_size, *rel)
                .into_iter()
                .find(|no| {
                    fire_crab_ods::page_at(file, page_size, *no)
                        .and_then(DataPage::decode)
                        .is_some_and(|dp| dp.sequence == seq)
                })
                .map(|no| (no, (recno % per_dp) as u16))
                .ok_or_else(|| format!("record {} of {} has no data page", recno, c.relation))
        };
        match (c.recno, image) {
            (None, Some(image)) => {
                // where DPM_store would put it (ods::dpm)
                let at = fire_crab_ods::dpm::store(file, page_size, *rel, *format_no, &image, tx, hints.entry(*rel).or_default())?;
                // IDX_store: an entry in every index. A record the request
                // went on to change has the entry of the key it ENDED
                // with alone, and one it went on to erase has none: the
                // engine made an entry for every key on the way, and took
                // away the ones no staying version holds when the later
                // statement's savepoint was merged into the one before
                // (`VerbAction::mergeTo`, `garbageCollectIdxLite` -
                // Savepoint.cpp)
                if let (false, Some(ended)) = (indexes[rel].is_empty(), ended.as_ref()) {
                    let recno = fire_crab_ods::dpm::record_number(file, page_size, at.page_no, at.slot).ok_or("a stored record with no number")?;
                    for ix in &indexes[rel] {
                        ix.insert(file, page_size, *rel, &ix.key(ended)?, recno)?;
                    }
                }
                if let Some(claimed) = c.placed {
                    let got = fire_crab_ods::dpm::record_number(file, page_size, at.page_no, at.slot);
                    if got != Some(claimed) {
                        return Err(format!(
                            "a new record of {} read as record {} was stored as {:?}",
                            c.relation, claimed, got
                        ));
                    }
                }
            }
            (Some(recno), image) if again => {
                let (page_no, slot) = place(file, recno)?;
                fire_crab_ods::dpm::rewrite(file, page_size, *rel, page_no, slot, image.as_deref(), *format_no, hints.entry(*rel).or_default())?;
            }
            (Some(recno), Some(image)) => {
                let (page_no, slot) = place(file, recno)?;
                // IDX_modify: a new entry where the key changed; the old
                // one stays for the old version, until that is collected
                let mut entries: Vec<(&PlainIndex, Vec<u8>)> = Vec::new();
                if !indexes[rel].is_empty() {
                    let old = fire_crab_ods::page_at(file, page_size, page_no)
                        .and_then(DataPage::decode)
                        .and_then(|dp| dp.record(slot).filter(|r| r.format == *format_no as u16 as _).and_then(|r| fire_crab_ods::data::assembled_image(file, page_size, &r)))
                        .map(|image| format::decode_record(&image, descs))
                        .ok_or_else(|| format!("record {} of {} is not read in the newest format - its index entries are not written", recno, c.relation))?;
                    // (a record the list goes on to erase ends with no key)
                    if let Some(new) = ended.as_ref() {
                        for ix in &indexes[rel] {
                            let key = ix.key(new)?;
                            if ix.key(&old)? != key {
                                entries.push((ix, key));
                            }
                        }
                    }
                }
                fire_crab_ods::dpm::modify(file, page_size, *rel, tx, page_no, slot, &image, *format_no, hints.entry(*rel).or_default())?;
                for (ix, key) in entries {
                    ix.insert(file, page_size, *rel, &key, recno)?;
                }
            }
            (Some(recno), None) => {
                let (page_no, slot) = place(file, recno)?;
                fire_crab_ods::dpm::erase(file, page_size, *rel, tx, page_no, slot, hints.entry(*rel).or_default())?;
            }
            // a record stored and then erased by the same request
            (None, None) => {}
        }
    }
    Ok(tx)
}

/// An index [apply_changes] keeps: plain segments over stored fields.
#[derive(Clone)]
struct PlainIndex {
    id: u8,
    segs: Vec<(usize, u16, i8, u8)>,
    descending: bool,
    /// a unique index or a primary key's: the writer of the change list
    /// ([Exec::unique_check]) has seen to it that no key is there twice
    unique: bool,
    /// a foreign key's: the writer has seen to it that its key is in the
    /// index it refers to
    foreign: bool,
}

/// A foreign key of a relation being written: its key must be in the
/// index of the relation it refers to.
struct ForeignKey {
    ix: PlainIndex,
    constraint: String,
    parent: String,
    parent_rel: u16,
    parent_ix: PlainIndex,
}

/// A foreign key of ANOTHER relation that refers to a key of the one
/// being written: a key it holds is not erased or changed.
struct Referred {
    /// the unique index of this relation it refers to
    ix: u8,
    constraint: String,
    child: String,
    child_rel: u16,
    child_quoted: String,
    child_ix: PlainIndex,
}

impl PlainIndex {
    fn key(&self, row: &[Value]) -> Result<Vec<u8>, String> {
        self.key_nulls(row).map(|(k, _)| k)
    }

    /// Whether a segment of the row's key is NULL: such a foreign key
    /// refers to nothing and is not verified (idx.cpp, `key_nulls == 0`).
    fn any_null(&self, row: &[Value]) -> bool {
        self.segs.iter().any(|s| matches!(row.get(s.0), None | Some(Value::Null)))
    }

    /// The key, and whether every segment of it is NULL (such a key is
    /// never a duplicate).
    fn key_nulls(&self, row: &[Value]) -> Result<(Vec<u8>, bool), String> {
        use fire_crab_ods::btw;
        let null = Value::Null;
        let segs: Vec<btw::KeySeg<'_>> = self
            .segs
            .iter()
            .map(|&(fid, itype, scale, charset)| btw::KeySeg { itype, value: row.get(fid).unwrap_or(&null), scale, charset })
            .collect();
        btw::build_index_key(&segs, self.descending, self.unique).ok_or_else(|| format!("index {}: a value that does not key", self.id))
    }

    fn insert(&self, file: &mut fire_crab_ods::Image, page_size: usize, rel: u16, key: &[u8], recno: u64) -> Result<(), String> {
        fire_crab_ods::btw::insert_index_entry(file, page_size, rel, self.id, key, recno, false, self.descending)
    }

    /// ...a second time if it is there (`btw::insert_index_reference`).
    fn insert_reference(&self, file: &mut fire_crab_ods::Image, page_size: usize, rel: u16, key: &[u8], recno: u64) -> Result<(), String> {
        fire_crab_ods::btw::insert_index_reference(file, page_size, rel, self.id, key, recno, self.descending)
    }
}

/// The indexes of a relation, if [apply_changes] can keep every one.
fn plain_indexes(file: &fire_crab_ods::Image, page_size: usize, rel: u16, descs: &[fire_crab_ods::format::Descriptor]) -> Result<Vec<PlainIndex>, String> {
    use fire_crab_ods::btw;
    let Some(irt) = fire_crab_ods::btr::find_index_root(file, page_size, rel) else {
        return Ok(Vec::new());
    };
    let tips = TipChain::read(file, page_size);
    let mut out = Vec::new();
    for e in irt.entries().filter(|e| e.state != fire_crab_ods::btr::IRT_UNUSED) {
        // (one dropped is keyed as long as its tree stands, and enforces
        // nothing)
        let dropped = e.is_dropping(tips.as_ref());
        // irt_rollback (2) is an index whose CREATE has committed and
        // whose slot nobody has moved on to irt_normal yet
        let made = e.state == fire_crab_ods::btr::IRT_NORMAL
            || (e.state == 2
                && tips.as_ref().and_then(|t| t.state(e.transaction)) == Some(fire_crab_ods::tip::TxState::Committed));
        if e.root_page == 0 || !(made || dropped) {
            return Err(format!("index {} is being made or dropped (root {}, state {}) - its changes are not applied", e.id, e.root_page, e.state));
        }
        let (segs, flags) = btw::index_segments(file, page_size, rel, e.id, e.key_count as usize).ok_or("an index without segments")?;
        if flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) != 0 {
            return Err(format!("index {} is computed or partial - its changes are not applied", e.id));
        }
        let mut s = Vec::new();
        for (field, itype) in segs {
            if !matches!(
                itype,
                btw::IDX_STRING | btw::IDX_METADATA | btw::IDX_NUMERIC | btw::IDX_NUMERIC2 | btw::IDX_SQL_DATE | btw::IDX_SQL_TIME | btw::IDX_TIMESTAMP | btw::IDX_BOOLEAN
            ) {
                return Err(format!("index {} keys a type not written here", e.id));
            }
            let d = descs.get(field as usize).ok_or("an index over a field the format does not hold")?;
            s.push((field as usize, itype, d.scale, fire_crab_ods::intl::charset_id(d.sub_type)));
        }
        if s.is_empty() {
            return Err(format!("index {} has no segments", e.id));
        }
        out.push(PlainIndex {
            id: e.id,
            segs: s,
            descending: flags & btw::IRT_DESCENDING != 0,
            unique: !dropped && flags & (btw::IRT_UNIQUE | btw::IRT_PRIMARY) != 0,
            foreign: !dropped && flags & btw::IRT_FOREIGN != 0,
        });
    }
    Ok(out)
}

/// The transaction number a row carries once this request has written
/// it: the request's own, which no reader of the file can name.
const WRITTEN_TXN: u64 = u64::MAX;

/// The record number a record this request STORED goes by inside it:
/// this base plus its index in the change list (no relation holds 2^62
/// records).
const NEW_RECORD: u64 = 1 << 62;

/// What makes a relation one this executor writes: nothing the engine
/// would run or check beside the write itself.
struct Writable {
    /// per field id: the field's descriptor as an assignment target
    slots: Vec<Option<MsgSlot>>,
    /// no column has a DEFAULT or is an identity: a record stored
    /// without naming a column holds NULL there and nothing else
    plain_store: bool,
    /// the columns with a default (the column's own, else its domain's),
    /// by field id: what a store that does not assign them gives them
    defaults: Vec<(usize, Expr)>,
    /// the identity columns (field id, generator)
    identity: Vec<(usize, String)>,
    /// the field ids that take no NULL
    not_null: Vec<usize>,
    unique: Vec<PlainIndex>,
    foreign: Vec<ForeignKey>,
    referred: Vec<Referred>,
    triggers: Vec<std::rc::Rc<Trigger>>,
    /// the relation as an error names it: `"SCHEMA"."NAME"`
    quoted: String,
    /// field id -> (column name, a CHAR - its pad is not part of a key's text)
    columns: Vec<(usize, String, bool)>,
    /// index id -> (the index as an error names it, its constraint's name)
    index_names: Vec<(u8, String, Option<String>)>,
}

/// A record's key in the count of the keys in use: `old` gone, `new` there.
fn recount(set: &mut std::collections::HashMap<Vec<u8>, u32>, old: Option<Vec<u8>>, new: Option<Vec<u8>>) {
    if let Some(k) = old {
        match set.get_mut(&k) {
            Some(n) if *n > 1 => *n -= 1,
            _ => {
                set.remove(&k);
            }
        }
    }
    if let Some(k) = new {
        *set.entry(k).or_default() += 1;
    }
}

impl Writable {
    /// `print_key` (btr.cpp): `("COL" = value, ...)` - `DescPrinter`'s
    /// text of each segment. A number and a string are printed; another
    /// type's text is not converted (None).
    fn print_key(&self, ix: &PlainIndex, row: &[Value]) -> Option<String> {
        let mut parts = Vec::new();
        for (fid, ..) in &ix.segs {
            let (_, name, fixed) = self.columns.iter().find(|c| c.0 == *fid)?;
            let value = match row.get(*fid) {
                None | Some(Value::Null) => "NULL".to_string(),
                Some(Value::Int(i)) => i.to_string(),
                Some(Value::Text(t)) if t.len() <= 200 => {
                    format!("'{}'", if *fixed { t.trim_end_matches(' ') } else { t.as_str() })
                }
                _ => return None,
            };
            parts.push(format!("\"{}\" = {}", name, value));
        }
        Some(format!("({})", parts.join(", ")))
    }
}

/// What an index retrieval asks of a relation's catalog, kept for the
/// request ([Exec::table]).
struct Table {
    rel: u16,
    formats: Vec<(u8, Vec<fire_crab_ods::Descriptor>)>,
    descs: Vec<fire_crab_ods::Descriptor>,
    /// column name -> field id
    fids: std::collections::HashMap<String, usize>,
}

/// What a statement reads the tables by: the request's writes, and what is
/// kept of what was read ([Exec::begun]).
#[derive(Default)]
struct Seen {
    overlay: Overlay,
    stored: std::collections::BTreeSet<u16>,
    written_keys: std::collections::HashMap<(u16, usize), Option<WrittenKeys>>,
    kept: KeptReads,
}

/// The rows and values of subqueries kept for the rows to come.
#[derive(Default)]
struct KeptReads {
    #[allow(clippy::type_complexity)]
    invariant_rows: std::collections::HashMap<usize, Option<std::rc::Rc<Vec<Vec<StreamFrame>>>>>,
    any_probes: std::collections::HashMap<usize, Option<std::rc::Rc<AnyProbe>>>,
    any_seen: std::collections::HashMap<usize, u32>,
    fixed_values: std::collections::HashMap<usize, (Vec<Value>, Value)>,
}

/// A stored function, or a procedure whose rows are read, as a request calls
/// it, read once ([memo]).
struct Called {
    routine: SubRoutine,
    deterministic: bool,
    /// its body as a debug text, and the relations it reads
    text: String,
    reads: Vec<String>,
    /// a procedure's outputs
    columns: Vec<String>,
    descs: std::sync::Arc<Vec<SlotDesc>>,
}

/// See [Exec::written_keys]: the column's scale, and the records by value.
struct WrittenKeys {
    scale: i8,
    at: std::collections::HashMap<i64, Vec<u64>>,
}

impl WrittenKeys {
    /// Is the value of `row` in the column one that can be looked up (a NULL
    /// equals none)?
    fn put(&mut self, fid: usize, recno: u64, row: &[Value]) -> bool {
        let v = match row.get(fid) {
            None | Some(Value::Null) => return true,
            Some(v) => v,
        };
        let raw = num_parts(v).and_then(|(raw, sc)| exe_rescale(raw, sc, self.scale));
        let Some(raw) = raw.and_then(|r| i64::try_from(r).ok()) else { return false };
        let held = self.at.entry(raw).or_default();
        if held.last() != Some(&recno) {
            held.push(recno);
        }
        true
    }
}

/// The rows a procedure gave.
type ProcRows = std::rc::Rc<[std::sync::Arc<Vec<Value>>]>;

/// The values of message 1, without their null flags.
fn sent_values(buf: &[Value]) -> Vec<Value> {
    buf.chunks_exact(2).map(|pair| if matches!(pair[1], Value::Int(f) if f != 0) { Value::Null } else { pair[0].clone() }).collect()
}

/// How many rows a procedure may give at once: one that never ends is stopped
/// by who reads it.
const PROCEDURE_ROWS: usize = 2_000_000;

struct Exec<'a> {
    file: &'a fire_crab_ods::Image,
    tables: std::collections::HashMap<String, Option<std::rc::Rc<Table>>>,
    tips: Option<std::rc::Rc<TipChain<'a>>>,
    page_size: usize,
    /// the relations found to have pages ([Exec::has_pages])
    paged: std::collections::BTreeSet<u16>,
    /// what this request has written, by relation id and record number
    /// (None = erased) - every scan of the relation reads through it
    overlay: Overlay,
    /// the long text among the rows kept ([Exec::keep]), in bytes
    long_kept: usize,
    /// the records of [Exec::overlay] by the value of a column a key looked
    /// them up by: (relation, field) -> value at the column's scale ->
    /// records. Never too few - one written again keeps its earlier entry -
    /// so who asks looks at the record; `None`: a value that is no number
    written_keys: std::collections::HashMap<(u16, usize), Option<WrittenKeys>>,
    /// the error the handler running now was given
    /// (with the places it was raised at before)
    caught: Option<(String, SubTrail)>,
    /// the explicit cursors that are open, by number
    cursors: QuickMap<u16, OpenCursor>,
    /// a join whose driving relation is being read a part at a time
    part: Option<DrivenPart>,
    /// what the filters above the open joins ask of one relation alone, by
    /// its context ([push_down])
    pushed: Vec<(u8, Bool)>,
    /// a relation of a join below, by its context, already read by the keys
    /// of the side that join is joined to ([Exec::open_within_by_keys])
    opened: Vec<(u8, Vec<Vec<StreamFrame>>)>,
    /// what the next scan of a join source is to keep
    keep: Option<Keep>,
    /// an index range is asked for by its record numbers alone, and those
    /// found ([Exec::plain_totals])
    hits: Option<Option<Vec<u64>>>,
    changes: Vec<Change>,
    affected: Affected,
    /// blr_for loops open around the statement running now
    for_depth: usize,
    writable: std::collections::HashMap<String, std::rc::Rc<Writable>>,
    /// the relations this request stored a record into. WHERE a new
    /// record lands among the others is the data page manager's choice
    /// (the first page with room), so a scan of one of these would have
    /// to guess its place in the order - it refuses
    stored: std::collections::BTreeSet<u16>,
    /// the keys in use in each unique index a request has written to
    /// ([Exec::constraints]): (relation, index) -> key -> records
    keys: std::collections::HashMap<(u16, u8), std::collections::HashMap<Vec<u8>, u32>>,
    /// how often each was asked for a key while not held ([Exec::key_uses])
    keys_asked: std::collections::HashMap<(u16, u8), u32>,
    /// what fired the trigger running now (0 outside one)
    trigger_action: i64,
    /// the running trigger's [Trigger::defaults]
    var_defaults: std::rc::Rc<Vec<(u16, Expr)>>,
    /// the relations the loops around a running trigger are reading: a
    /// trigger's store into one of them is a write under an open cursor
    cursor_relations: Vec<String>,
    /// the cursors open around the statement running now, each as the
    /// text of its rse (every relation it reads is named in it), and
    /// that text kept per rse
    open_rses: Vec<std::sync::Arc<str>>,
    /// ...and how each is read, where that is known ([Reading])
    readings: Vec<Option<Reading>>,
    loop_facts: std::collections::HashMap<usize, std::sync::Arc<LoopFacts>>,
    rse_texts: std::collections::HashMap<usize, std::sync::Arc<str>>,
    /// the two above, of the request's own loops
    kept: std::sync::Arc<LoopsKept>,
    /// relation -> column -> is it text of OCTETS ([Exec::is_octets])
    octet_fields: std::collections::HashMap<String, std::collections::HashMap<String, bool>>,
    /// the statement about to run is a blr_for's own blr_store
    store_of_for: bool,
    /// the write about to run is a MERGE's, under its own loop
    merge_write: bool,
    /// per MERGE running, the target records it has written
    merged: Vec<std::collections::HashSet<u64>>,
    /// ...and, where its branches hold subqueries, what those see: the
    /// tables as the request had them when the MERGE began, whatever it and
    /// its triggers have written since (measured). The one in use changes
    /// places with the request's own ([Exec::as_begun])
    begun: Vec<Option<Box<Seen>>>,
    as_begun: bool,
    /// the values of the calls the engine makes once in a request
    /// ([Exec::call_stored]), by the address of the call's name
    called_once: std::collections::HashMap<usize, (u64, Value)>,
    /// the values of functions that only read ([steady_function]), by the
    /// function and its arguments
    steady_values: std::collections::HashMap<(usize, String), Value>,
    /// ...and of procedures' rows, with how many they are
    steady_rows: std::collections::HashMap<(usize, String), ProcRows>,
    steady_kept: usize,
    /// (its address names it as long as it is held)
    steady_held: Vec<std::rc::Rc<Called>>,
    /// the values of the [Stmt::Modify] about to run, worked out ahead
    ready: Option<Vec<Value>>,
    /// [values_read_before] of each loop's body
    own_values: std::collections::HashMap<usize, usize>,
    /// triggers running now, one inside another
    trigger_depth: usize,
    /// the one trigger the next [Exec::fire] is for ([Exec::fire_alone])
    fired_alone: Option<String>,
    /// the image with this request's stores done in it, for [Exec::place]
    scratch: Option<fire_crab_ods::Image>,
    place_hints: std::collections::HashMap<u16, fire_crab_ods::dpm::Hints>,
    placeable: std::collections::HashMap<u16, bool>,
    /// the records whose dead head the request backed out before writing
    /// ([PageOp::Clear]), and the data of the version they went back to
    cleared: std::collections::HashMap<(u16, u64), Vec<u8>>,
    /// the records a WITH LOCK cursor took ([Exec::writelock]): written
    /// unchanged, so a positioned write over one is still the loop's row
    locked: std::collections::HashSet<(u16, u64)>,
    /// the records whose head was THE TRANSACTION'S OWN when the request
    /// first wrote them (an earlier statement's version), as they were:
    /// written again in place, and what an undo writes back
    owned: std::collections::HashMap<(u16, u64), std::sync::Arc<Vec<Value>>>,
    /// the statements a server's request keeps its place by, and the BLR
    /// offset of each ([statement_offsets]); the last one begun
    marked: std::rc::Rc<StmtPlaces>,
    /// the routines the request declares, and what each reads
    subs: Vec<std::sync::Arc<SubRoutine>>,
    sub_needs: std::collections::HashMap<usize, (std::rc::Rc<RequestNeeds>, std::rc::Rc<StmtPlaces>)>,
    at: Option<u32>,
    placement_lost: bool,
    /// everything done to that copy, in order ([PageOp])
    page_ops: Vec<PageOp>,
    /// what the overlay and the change list held before each write, for a
    /// savepoint to go back to ([Exec::undo_to])
    journal: Vec<Journal>,
    /// THE ENGINE'S SAVEPOINTS, as the request has them open ([Save])
    saves: Vec<Save>,
    /// whether anything was written under no savepoint of the request's
    /// own - into the one the request runs in
    base_changed: bool,
    /// the change list and the page work as the last row went out
    stood: (usize, usize),
    /// counts every write and every undo: "did anything change since"
    write_seq: u64,
    /// the scan being opened is a writing loop's own source: the ORDER
    /// its rows come in decides nothing (each is changed from its own
    /// values), so it may hold the records this request stored
    write_scan: bool,
    /// generator advances live HERE, never in the file - reads in
    /// one execution see each other's steps
    gen_overlay: std::collections::BTreeMap<i64, i64>,
    variables: Vec<Value>,
    /// per message number: the slot buffer
    msg_bufs: Vec<Vec<Value>>,
    msg_slots: Vec<Vec<MsgSlot>>,
    var_slots: Vec<Option<MsgSlot>>,
    frames: Vec<StreamFrame>,
    /// every executed blr_send: (message number, buffer snapshot)
    sends: Vec<(u8, Vec<Value>)>,
    /// set by blr_leave to the target label; unwinds block/loop execution
    /// until the matching blr_label clears it
    leaving: Option<u8>,
    /// set by blr_continue_loop to the target label; unwinds to that loop,
    /// which clears it and starts the next iteration
    continuing: Option<u8>,
    /// (relation, field) -> the parsed RDB$COMPUTED_BLR of a COMPUTED BY
    /// column, None for a stored column; Err when the stored expression
    /// is outside this executor's surface
    computed: std::collections::HashMap<(String, String), Option<Result<std::rc::Rc<Expr>, String>>>,
    /// (relation, field name) -> field id: a blr_field resolves through
    /// RDB$RELATION_FIELDS, which was walked on EVERY evaluation (a 20,000
    /// row scan with one comparison took 6 s on the route)
    #[allow(clippy::type_complexity)]
    field_ids: FieldIds,
    /// EXECUTE PROCEDURE mode: the first blr_stall ends the request
    halt_at_stall: bool,
    /// fields referenced anywhere in the current request scope, per
    /// context: the executor's csb_fields, collected once per
    /// Stmt::For. Sorts filter it to their frames' contexts for the
    /// sort map's data fields.
    sort_fields: SortFields,
    /// what the running tree reads of each stream ([RequestNeeds])
    needs: std::rc::Rc<RequestNeeds>,
    /// A quantified subquery's rows, by the address of its node in the
    /// request tree, when its stream is invariant (`None`: it is not) -
    /// see [Bool::Quantified]'s evaluation. The tree is borrowed for the
    /// whole execution, so an address is a node - and what is kept by the
    /// address in a tree built at run time goes with it ([Exec::copied]).
    #[allow(clippy::type_complexity)]
    invariant_rows: std::collections::HashMap<usize, Option<std::rc::Rc<Vec<Vec<StreamFrame>>>>>,
    /// ...and their hash for an equality ANY, by the same address
    any_probes: std::collections::HashMap<usize, Option<std::rc::Rc<AnyProbe>>>,
    /// how often an EXISTS node has been evaluated ([Exec::any_by_probe])
    any_seen: std::collections::HashMap<usize, u32>,
    /// the variables a scalar subquery's value hangs on ([fixed_via]), by the
    /// address of its rse
    fixed: std::collections::HashMap<usize, Option<std::rc::Rc<Vec<u16>>>>,
    /// ...and its value, with those variables' then
    fixed_values: std::collections::HashMap<usize, (Vec<Value>, Value)>,
    /// how many trees built at run time are being read, and the addresses
    /// things were kept by since ([Exec::copied])
    copies: usize,
    /// a loop's condition is judged: [Exec::fixed_values] are the loop's
    of_loop: bool,
    /// the one of the loop judged ([Reading::once])
    once: Option<Box<Once>>,
    kept_since: Vec<usize>,
    /// each relation's newest format defaults ([Exec::newest_defaults]),
    /// read once per run rather than once per fetched record - forgotten
    /// with the other reads at a write
    defaults: std::cell::RefCell<std::collections::HashMap<u16, std::rc::Rc<Vec<(usize, Value)>>>>,
    /// the stream contexts an index EQUALITY has served ([Exec::keyed_scan]):
    /// an EXISTS over one of them stays per-row ([Exec::any_by_probe])
    keyed_contexts: std::collections::HashSet<u8>,
}

/// An invariant subquery's rows hashed for `outer = ANY (rows)` - see
/// [Exec::build_any_probe].
struct AnyProbe {
    outer_key: Expr,
    table: KeyRows,
    /// the one kind ([hash_key]'s first character) every key is of
    kind: char,
    /// a row whose key is NULL was seen (it is in no bucket)
    nulls: bool,
}

/// Two texts under a collation this build keys; None for any other (the
/// set's own order, UCS_BASIC's code points).
fn collated_cmp(a: &str, b: &str, ttype: u16) -> Option<std::cmp::Ordering> {
    use fire_crab_ods::{coll, intl};
    if ttype == coll::TTYPE_PXW_INTL {
        let bytes = |t: &str| intl::encode_text(intl::CS_WIN1252, t).ok().flatten();
        return Some(coll::pxw_intl_compare(&bytes(a)?, &bytes(b)?));
    }
    let strength = coll::icu_strength_of_ttype(ttype)?;
    Some(coll::icu_cmp(a, b, strength))
}

/// Does a scalar subquery read nothing but its own tables, constants and
/// variables, so that its value is one while they stay as they are? The
/// variables it reads; None where anything else is in it.
fn fixed_via(rse: &Rse, value: &Expr, els: &Expr) -> Option<Vec<u16>> {
    #[derive(Default)]
    struct Walk {
        own: Vec<u8>,
        vars: Vec<u16>,
    }
    impl Walk {
        fn stream(&mut self, s: &Stream) -> bool {
            match s {
                Stream::Relation { context, .. } => self.own.push(*context),
                Stream::Derived(r) => return self.rse(r),
                Stream::Aggregate(a) => {
                    let inner = self.rse(&a.source)
                        && a.group_by.iter().all(|e| self.expr(e))
                        && a.map.iter().all(|(_, m)| match m {
                            MapItem::Agg(_, e) => e.as_ref().is_none_or(|e| self.expr(e)),
                            MapItem::Value(e) => self.expr(e),
                            _ => false,
                        });
                    self.own.push(a.context);
                    return inner;
                }
                Stream::Join { streams, on, .. } => {
                    return streams.iter().all(|s| match s {
                        JoinSource::Rel(r) => {
                            self.own.push(r.context);
                            true
                        }
                        JoinSource::Nested(s) => self.stream(s),
                    }) && on.as_ref().is_none_or(|b| self.boolean(b))
                }
                Stream::Union { context, branches } => {
                    let inner = branches.iter().all(|(r, map)| self.rse(r) && map.iter().all(|(_, e)| self.expr(e)));
                    self.own.push(*context);
                    return inner;
                }
                _ => return false,
            }
            true
        }
        fn rse(&mut self, r: &Rse) -> bool {
            !r.lock
                && self.stream(&r.stream)
                && r.boolean.as_ref().is_none_or(|b| self.boolean(b))
                && r.sort.iter().all(|k| self.expr(&k.expr))
                && r.first.iter().chain(&r.skip).chain(&r.project).all(|e| self.expr(e))
        }
        fn expr(&mut self, e: &Expr) -> bool {
            match e {
                Expr::Field(c, _) | Expr::Fid(c, _) => self.own.contains(c),
                Expr::Derived(cs, e) => cs.iter().all(|c| self.own.contains(c)) && self.expr(e),
                Expr::Variable(v) => {
                    self.vars.push(*v);
                    true
                }
                Expr::Parameter(..) | Expr::Literal(_) | Expr::Null => true,
                Expr::Arith(_, a, b) => self.expr(a) && self.expr(b),
                Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) => self.expr(a),
                Expr::Substr(a, b, c) => self.expr(a) && self.expr(b) && self.expr(c),
                Expr::Coalesce(l) => l.iter().all(|e| self.expr(e)),
                Expr::Decode(v, a, b) => self.expr(v) && a.iter().chain(b).all(|e| self.expr(e)),
                Expr::ValueIf(c, a, b) => self.boolean(c) && self.expr(a) && self.expr(b),
                Expr::Via(r, a, b) => self.rse(r) && self.expr(a) && self.expr(b),
                Expr::BoolAsValue(b) => self.boolean(b),
                _ => false,
            }
        }
        fn boolean(&mut self, b: &Bool) -> bool {
            match b {
                Bool::NoRecord(c) => self.own.contains(c),
                Bool::Cmp(_, a, b) | Bool::Like(a, b) | Bool::Starting(a, b) => self.expr(a) && self.expr(b),
                Bool::And(a, b) | Bool::Or(a, b) => self.boolean(a) && self.boolean(b),
                Bool::Not(a) => self.boolean(a),
                Bool::Missing(a) => self.expr(a),
                Bool::InList(v, l) => self.expr(v) && l.iter().all(|e| self.expr(e)),
                Bool::Between(a, b, c) => self.expr(a) && self.expr(b) && self.expr(c),
                Bool::Any(r) | Bool::UniqueRse(r) | Bool::Quantified { rse: r, .. } => self.rse(r),
            }
        }
    }
    let mut w = Walk::default();
    (w.rse(rse) && w.expr(value) && w.expr(els)).then(|| {
        w.vars.sort_unstable();
        w.vars.dedup();
        w.vars
    })
}

/// ...and is a UNION read in it? The engine works such a one out for each row
/// of a loop, and any other once for the loop ([Reading::values]).
fn reads_union(rse: &Rse) -> bool {
    format!("{:?}", rse).contains("Union {")
}

/// Can this stream's rows differ between two openings in one execution?
/// Deliberately narrow: a relation, or a derived table over one whose
/// filter compares ITS OWN fields with literals and parameters. Anything
/// that could read an outer row, a variable, a generator or another
/// subquery answers false and is re-opened as before.
fn stream_is_invariant(stream: &Stream) -> bool {
    fn own_expr(e: &Expr, ctx: u8) -> bool {
        match e {
            Expr::Field(c, _) | Expr::Fid(c, _) => *c == ctx,
            Expr::Literal(_) | Expr::Parameter(..) => true,
            Expr::Arith(_, a, b) => own_expr(a, ctx) && own_expr(b, ctx),
            Expr::Negate(a) => own_expr(a, ctx),
            _ => false,
        }
    }
    fn own_bool(b: &Bool, ctx: u8) -> bool {
        match b {
            Bool::Cmp(_, a, c) => own_expr(a, ctx) && own_expr(c, ctx),
            Bool::And(a, c) | Bool::Or(a, c) => own_bool(a, ctx) && own_bool(c, ctx),
            Bool::Not(a) => own_bool(a, ctx),
            Bool::Missing(a) => own_expr(a, ctx),
            Bool::NoRecord(_) => false,
            Bool::Between(a, lo, hi) => own_expr(a, ctx) && own_expr(lo, ctx) && own_expr(hi, ctx),
            Bool::InList(a, list) => own_expr(a, ctx) && list.iter().all(|e| own_expr(e, ctx)),
            _ => false,
        }
    }
    match stream {
        Stream::Relation { .. } => true,
        Stream::Derived(r) => match &r.stream {
            Stream::Relation { context, .. } => {
                r.boolean.as_ref().is_none_or(|b| own_bool(b, *context))
                    && r.sort.is_empty()
                    && r.first.is_none()
                    && r.skip.is_none()
                    && r.project.is_empty()
                    && r.plan_indices.is_empty()
                    && !r.singular
            }
            _ => false,
        },
        _ => false,
    }
}

/// The looper (`EXE_looper`): execute the statement tree synchronously,
/// collecting every send's message image. The EXE_start / EXE_receive
/// staging collapses - blr_stall is a no-op because nothing here yields
/// to a scheduler; the sends carry the same images they would carry
/// across the API boundary.
pub fn execute(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[String],
) -> Result<Vec<(u8, Vec<Value>)>, String> {
    let vals = text_args(request, args)?;
    bind_and_execute(file, page_size, request, &vals)
}

/// Each CLI argument parsed by its message slot's dtype (the wire server
/// binds Values directly).
fn text_args(request: &Request, args: &[String]) -> Result<Vec<Value>, String> {
    let mut vals = Vec::with_capacity(args.len());
    if let Some((_, slots)) = request.messages.iter().find(|(n, _)| *n == 0) {
        let inputs = slots.len() / 2;
        if args.len() != inputs {
            return Err(format!(
                "procedure takes {} argument(s), got {}",
                inputs,
                args.len()
            ));
        }
        for (i, a) in args.iter().enumerate() {
            let slot = &slots[2 * i];
            vals.push(match slot.dtype {
                blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 => Value::Int(
                    a.parse::<i64>()
                        .map_err(|_| format!("argument {} is not an integer", i + 1))?,
                ),
                // a DATE, a TIME or a TIMESTAMP the string names is bound as
                // one - what the engine's message holds, and what a function
                // that looks at the value's kind (EXTRACT) must be given. A
                // string that names none stays text: the body's own use of it
                // answers, as before
                blr::DT_SQL_DATE | blr::DT_SQL_TIME | blr::DT_TIMESTAMP => {
                    coerce_temporal(Value::Text(a.clone()), Some(slot)).unwrap_or_else(|_| Value::Text(a.clone()))
                }
                _ => Value::Text(a.clone()),
            });
        }
    } else if !args.is_empty() {
        return Err(format!("procedure takes no arguments, got {}", args.len()));
    }
    Ok(vals)
}

/// [execute] with the arguments already typed - what the wire server
/// binds (its parameters arrive as [Value]s, not text).
pub fn bind_and_execute(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[Value],
) -> Result<Vec<(u8, Vec<Value>)>, String> {
    bind_and_execute_mode(file, page_size, request, args, false)
}

/// The label a halt unwinds to: one no blr_label carries, so the
/// unwinding runs to the top of the request the way a RETURN does.
const HALT_LABEL: u8 = u8::MAX;

/// [bind_and_execute] with the EXECUTE PROCEDURE semantics available:
/// with `halt_at_stall` the request stops at its first output send (or a
/// blr_stall after one) - the
/// engine's `EXECUTE PROCEDURE` sends the inputs, receives ONE output
/// message and unwinds the request, so a body's statements after its
/// first SUSPEND never run (probed: an UPDATE after the first SUSPEND
/// is visible after `SELECT * FROM p` and NOT after `EXECUTE PROCEDURE
/// p`, on the engine).
pub fn bind_and_execute_mode(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[Value],
    halt_at_stall: bool,
) -> Result<Vec<(u8, Vec<Value>)>, String> {
    // A COMPARISON THIS EXECUTOR CANNOT ORDER FAILS THE RUN ([value_cmp]):
    // the flag is saved and restored around it, so a nested call (a user
    // function run inside the request) neither clears an outer hit nor
    // leaks its own
    if request.writes {
        // its writes would be dropped on the floor
        return Err("a writing request through the read-only entry - unconverted".into());
    }
    let prev = INCOMPARABLE.with(|f| f.replace(false));
    let out = bind_and_execute_mode_inner(file, page_size, request, args, halt_at_stall, None);
    let hit = INCOMPARABLE.with(|f| f.replace(prev));
    if hit {
        return Err("a comparison outside this executor".into());
    }
    out.map(|(sends, _)| sends)
}

/// [bind_and_execute_mode] for a caller that wants an error's PLACE: the
/// request keeps its place by the BLR offsets in `marks` (the debug
/// blob's), and an error comes back with the offset of the last such
/// statement it began - see [Failed::at].
pub fn bind_and_execute_marked(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[Value],
    halt_at_stall: bool,
    marks: &[u32],
) -> Result<Vec<(u8, Vec<Value>)>, (String, Option<u32>)> {
    MARKS.with(|m| *m.borrow_mut() = marks.to_vec());
    LAST_AT.with(|a| a.set(None));
    let out = bind_and_execute_mode(file, page_size, request, args, halt_at_stall);
    MARKS.with(|m| m.borrow_mut().clear());
    let at = LAST_AT.with(|a| a.take());
    out.map_err(|e| (e, at))
}

/// Run a request [parse_writing] admitted: the messages it sends, and
/// the changes it made, in order. THE FILE IS NOT WRITTEN - the changes
/// live in an overlay the request's own later statements read through
/// (as a transaction reads its own changes), and come back to the caller
/// as the list. Arguments are text, as [execute] takes them.
pub fn execute_writing(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[String],
) -> Result<(Vec<(u8, Vec<Value>)>, Vec<Change>), String> {
    let (sends, changes, generators) = execute_writing_generators(file, page_size, request, args)?;
    // (a request that names a generator says so - [Request::uses_generators];
    // an identity column is found only as its relation is written)
    if !generators.is_empty() && !request.uses_generators {
        return Err("a store that advances an identity column's generator, through a caller that keeps no generators - unconverted".into());
    }
    Ok((sends, changes))
}

fn bind_and_execute_mode_inner(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[Value],
    halt_at_stall: bool,
    fired: Option<Fired>,
) -> Result<(Vec<(u8, Vec<Value>)>, Vec<Change>), String> {
    let mut max_msg = 0u8;
    for (n, _) in &request.messages {
        max_msg = max_msg.max(*n);
    }
    let mut msg_bufs = vec![Vec::new(); max_msg as usize + 1];
    let mut msg_slots = vec![Vec::new(); max_msg as usize + 1];
    for (n, slots) in &request.messages {
        msg_bufs[*n as usize] = vec![Value::Null; slots.len()];
        msg_slots[*n as usize] = slots.clone();
    }
    // bind message 0 - the input parameters, (value, null) pairs
    // with no EOF slot
    if let Some((_, slots)) = request.messages.iter().find(|(n, _)| *n == 0) {
        let inputs = slots.len() / 2;
        if args.len() != inputs {
            return Err(format!(
                "procedure takes {} argument(s), got {}",
                inputs,
                args.len()
            ));
        }
        for (i, v) in args.iter().enumerate() {
            let is_null = matches!(v, Value::Null);
            msg_bufs[0][2 * i] = v.clone();
            msg_bufs[0][2 * i + 1] = Value::Int(if is_null { -1 } else { 0 });
        }
    } else if !args.is_empty() {
        return Err(format!("procedure takes no arguments, got {}", args.len()));
    }
    let wanted = MARKS.with(|m| m.take());
    let mut ex = Exec {
        file,
        page_size,
        paged: std::collections::BTreeSet::new(),
        overlay: Default::default(),
        long_kept: 0,
        written_keys: Default::default(),
        caught: None,
        cursors: Default::default(),
        part: None,
        pushed: Vec::new(),
        opened: Vec::new(),
        keep: None,
        hits: None,
        changes: Vec::new(),
        affected: Affected::default(),
        for_depth: 0,
        writable: Default::default(),
        stored: Default::default(),
        keys: Default::default(),
        keys_asked: Default::default(),
        trigger_action: 0,
        var_defaults: Default::default(),
        cursor_relations: Vec::new(),
        open_rses: Vec::new(),
        readings: Vec::new(),
        loop_facts: Default::default(),
        rse_texts: Default::default(),
        octet_fields: Default::default(),
        tables: Default::default(),
        tips: None,
        store_of_for: false,
        merge_write: false,
        merged: Vec::new(),
        begun: Vec::new(),
        as_begun: false,
        called_once: Default::default(),
        steady_values: Default::default(),
        steady_rows: Default::default(),
        steady_kept: 0,
        steady_held: Vec::new(),
        ready: None,
        own_values: std::collections::HashMap::new(),
        trigger_depth: 0,
        scratch: None,
        place_hints: Default::default(),
        placeable: Default::default(),
        cleared: Default::default(),
        locked: Default::default(),
        owned: Default::default(),
        marked: statement_offsets(&request.body, &request.order, &wanted).unwrap_or_default().into(),
        fired_alone: None,
        subs: request.subs.clone(),
        sub_needs: Default::default(),
        at: None,
        placement_lost: false,
        page_ops: Vec::new(),
        journal: Vec::new(),
        saves: Vec::new(),
        base_changed: false,
        stood: (0, 0),
        write_seq: 0,
        write_scan: false,
        gen_overlay: std::collections::BTreeMap::new(),
        variables: vec![Value::Null; request.declares],
        msg_bufs,
        msg_slots,
        var_slots: request.var_slots.clone(),
        frames: Vec::new(),
        sends: Vec::new(),
        leaving: None,
        continuing: None,
        computed: std::collections::HashMap::new(),
        field_ids: Default::default(),
        invariant_rows: std::collections::HashMap::new(),
        any_probes: std::collections::HashMap::new(),
        any_seen: std::collections::HashMap::new(),
        fixed: std::collections::HashMap::new(),
        fixed_values: std::collections::HashMap::new(),
        copies: 0,
        of_loop: false,
        once: None,
        kept_since: Vec::new(),
        defaults: std::cell::RefCell::new(std::collections::HashMap::new()),
        keyed_contexts: std::collections::HashSet::new(),
        halt_at_stall,
        sort_fields: SortFields::default(),
        needs: request.needs(),
        kept: request.kept().loops.clone(),
    };
    // (the generators first: a request that RAISES has advanced them
    // all the same - they are no part of what an error undoes)
    let ran = match fired {
        Some(f) => ex.fire_alone(f, &wanted),
        None => ex.stmt(&request.body),
    };
    if !ex.marked.is_empty() {
        LAST_AT.with(|a| a.set(ex.at));
    }
    GENERATORS.with(|g| *g.borrow_mut() = ex.gen_overlay.iter().map(|(k, v)| (*k, *v)).collect());
    if ran.is_err() {
        INTERRUPTED.with(|i| *i.borrow_mut() = std::mem::take(&mut ex.sends));
        let (changes, pages) = ex.stood;
        if pages > 0 && !ex.placement_lost {
            ex.changes.truncate(changes);
            ex.page_ops.truncate(pages);
            let stood = (std::mem::take(&mut ex.changes), std::mem::take(&mut ex.page_ops));
            STOOD.with(|s| *s.borrow_mut() = Some(stood));
        }
    }
    ran?;
    ex.save_leave(0);
    PAGE_OPS.with(|g| *g.borrow_mut() = (!ex.placement_lost).then(|| std::mem::take(&mut ex.page_ops)));
    Ok((ex.sends, ex.changes))
}

/// WHERE EACH STATEMENT OF A REQUEST BEGAN IN ITS BLR, by the address
/// of the statement in the tree: the parser's order ([Request::order])
/// laid over a walk of the body, which meets the statements in the same
/// order - and is CHECKED to (the same number of them, each of the kind
/// the parser made there). `None` where it does not hold: no position
/// is better than a wrong one. Only the offsets in `wanted` are kept.
fn statement_offsets(body: &Stmt, order: &[(u32, std::mem::Discriminant<Stmt>)], wanted: &[u32]) -> Option<StmtPlaces> {
    fn walk(s: &Stmt, order: &[(u32, std::mem::Discriminant<Stmt>)], next: &mut usize, wanted: &[u32], out: &mut StmtPlaces) -> Option<()> {
        // (the parser's wrapper has no entry of its own)
        if let Stmt::Merge(x, _) = s {
            return walk(x, order, next, wanted, out);
        }
        let (at, kind) = *order.get(*next)?;
        if kind != std::mem::discriminant(s) {
            return None;
        }
        *next += 1;
        if wanted.contains(&at) {
            out.insert(s as *const Stmt, at);
        }
        match s {
            Stmt::Begin(list) => {
                for x in list {
                    walk(x, order, next, wanted, out)?;
                }
            }
            Stmt::Label(_, x) | Stmt::Send(_, x) | Stmt::Loop(_, x) | Stmt::Savepoint(x) | Stmt::For(_, _, x) | Stmt::ForRange { body: x, .. } => walk(x, order, next, wanted, out)?,
            Stmt::Block(action, handlers) => {
                walk(action, order, next, wanted, out)?;
                for (_, h) in handlers {
                    walk(h, order, next, wanted, out)?;
                }
            }
            Stmt::If(_, then, els) => {
                walk(then, order, next, wanted, out)?;
                if let Some(e) = els {
                    walk(e, order, next, wanted, out)?;
                }
            }
            Stmt::Assign(..)
            | Stmt::Positioned(_)
            | Stmt::Merge(..)
            | Stmt::Modify { .. }
            | Stmt::Store { .. }
            | Stmt::Erase { .. }
            | Stmt::Stall
            | Stmt::Leave(_)
            | Stmt::Continue(_)
            | Stmt::CheckViolated
            | Stmt::Raise(_)
            | Stmt::CallSub(..)
            | Stmt::Open(..)
            | Stmt::Close(_)
            | Stmt::Fetch(..)
            | Stmt::InitVariable(_) => {}
        }
        Some(())
    }
    if wanted.is_empty() || order.is_empty() {
        return None;
    }
    let (mut next, mut out) = (0, Default::default());
    walk(body, order, &mut next, wanted, &mut out)?;
    (next == order.len()).then_some(out)
}

/// A nested routine an error left ([take_sub_trail]): whether it is a
/// function, its name, and the BLR offset - in its own body - of the last
/// statement it began among its marks.
pub type SubTrail = Vec<(bool, String, Option<u32>)>;

thread_local! {
    static SUB_MARKS: std::cell::RefCell<Vec<(bool, String, Vec<u32>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static SUB_TRAIL: std::cell::RefCell<SubTrail> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Before the name of a STORED function in the trail of an error.
pub const IN_STORED: char = '\u{1}';

/// The offsets the nested routines of the next request keep their place
/// by, each by kind and name - what `marks` is to the request itself.
pub fn set_sub_marks(marks: Vec<(bool, String, Vec<u32>)>) {
    SUB_MARKS.with(|m| *m.borrow_mut() = marks);
    SUB_TRAIL.with(|t| t.borrow_mut().clear());
}

/// The nested routines the last error went through, innermost first.
pub fn take_sub_trail() -> SubTrail {
    SUB_MARKS.with(|m| m.borrow_mut().clear());
    SUB_TRAIL.with(|t| t.take())
}

thread_local! {
    /// the BLR offsets a server's request is to keep its place by (the
    /// debug blob's - `marks` of [execute_writing_values]); taken by the
    /// request they are for, so a request run inside it has none
    static MARKS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
    /// ...and the offset of the last such statement it began - the
    /// engine's `req_src_line` / `req_src_column`, which an error's
    /// `At procedure ... line, col` names
    static LAST_AT: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// the generators the last request advanced, and what to
    static GENERATORS: std::cell::RefCell<Vec<(i64, i64)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// the page work of the last request, if all of it was followed
    /// what stood of a request that raised ([Failed::stood])
    static STOOD: std::cell::RefCell<Option<(Vec<Change>, Vec<PageOp>)>> = const { std::cell::RefCell::new(None) };
    static PAGE_OPS: std::cell::RefCell<Option<Vec<PageOp>>> = const { std::cell::RefCell::new(None) };
}

/// [execute_writing], and the generators the request advanced with the
/// value each is left at - a `GEN_ID` of the request's, an identity
/// column a store filled. They are not part of the transaction: a caller
/// that keeps the changes writes them whatever becomes of it
/// ([apply_generators]), and one that drops the changes too.
#[allow(clippy::type_complexity)]
pub fn execute_writing_generators(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[String],
) -> Result<(Vec<(u8, Vec<Value>)>, Vec<Change>, Vec<(i64, i64)>), String> {
    let vals = text_args(request, args)?;
    let prev = INCOMPARABLE.with(|f| f.replace(false));
    let out = bind_and_execute_mode_inner(file, page_size, request, &vals, false, None);
    let hit = INCOMPARABLE.with(|f| f.replace(prev));
    if hit {
        return Err("a comparison outside this executor".into());
    }
    let (sends, changes) = out?;
    Ok((sends, changes, GENERATORS.with(|g| g.take())))
}

/// [execute_writing_generators], and the request's page work
/// ([Writing]) - what [apply_writing] writes.
pub fn execute_writing_whole(file: &fire_crab_ods::Image, page_size: usize, request: &Request, args: &[String]) -> Result<Writing, String> {
    let (sends, changes, generators) = execute_writing_generators(file, page_size, request, args)?;
    Ok(Writing { sends, changes, generators, pages: PAGE_OPS.with(|g| g.take()) })
}

thread_local! {
    /// set while a server's request runs: see [execute_writing_values]
    static ANY_LAYOUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// ...and the id its records will be written under, where one is
    /// reserved already (`write_tx` of [execute_writing_values]): the
    /// transaction's, or that of the savepoint open around the call. A
    /// head of THAT id is rewritten in place; one of another id of the
    /// transaction's (written outside the savepoint) gets a new version
    /// over it, which undoing the savepoint takes away again.
    static WRITE_AS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// [execute_writing_whole] with the arguments already typed - what the
/// wire server binds.
///
/// Its page work is followed over a relation as it LIES - old versions
/// behind its records, the stubs of deletes - where every head is a
/// committed version ([ANY_LAYOUT]); the tools' entries follow only a
/// relation with nothing to collect, where the file can be compared
/// with the engine's page for page.
///
/// `halt_at_stall` is `EXECUTE PROCEDURE`'s way with a body that
/// suspends ([bind_and_execute_mode]): the request stops at its first
/// output, and what it wrote up to there is what it wrote.
pub fn execute_writing_values(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[Value],
    halt_at_stall: bool,
    write_tx: Option<u64>,
    marks: &[u32],
) -> Result<Writing, Failed> {
    MERGED.with(|m| m.set((0, 0, 0)));
    execute_guarded(file, page_size, request, args, halt_at_stall, write_tx, marks, None)
}

/// One trigger fired by a statement that is not this executor's.
struct Fired<'r> {
    relation: &'r str,
    trigger: &'r str,
    before: bool,
    action: i64,
    old: Option<&'r [Value]>,
    new: Option<&'r mut Vec<Value>>,
}

/// A TRIGGER AS THE WHOLE OF A RUN: what a server's own INSERT, UPDATE or
/// DELETE fires where the trigger's body is one its source interpreter does
/// not read. `new` is changed as the body changes it; what the body writes is
/// in the answer, to be applied as a procedure's is.
#[allow(clippy::too_many_arguments)]
pub fn execute_trigger_values(
    file: &fire_crab_ods::Image,
    page_size: usize,
    relation: &str,
    trigger: &str,
    before: bool,
    action: i64,
    old: Option<&[Value]>,
    new: Option<&mut Vec<Value>>,
    write_tx: Option<u64>,
    marks: &[u32],
) -> Result<Writing, Failed> {
    let nothing = Request {
        messages: Vec::new(),
        declares: 0,
        var_slots: Vec::new(),
        body: Stmt::Begin(Vec::new()),
        uses_generators: false,
        writes: true,
        order: Vec::new(),
        subs: Default::default(),
        only_here: true,
        calls: Vec::new(),
        streamed: false,
        may_write: true,
        kept: Default::default(),
    };
    let fired = Fired { relation, trigger, before, action, old, new };
    execute_guarded(file, page_size, &nothing, &[], false, write_tx, marks, Some(fired))
}

#[allow(clippy::too_many_arguments)]
fn execute_guarded(
    file: &fire_crab_ods::Image,
    page_size: usize,
    request: &Request,
    args: &[Value],
    halt_at_stall: bool,
    write_tx: Option<u64>,
    marks: &[u32],
    fired: Option<Fired>,
) -> Result<Writing, Failed> {
    let prev = INCOMPARABLE.with(|f| f.replace(false));
    let layout = ANY_LAYOUT.with(|a| a.replace(true));
    let writer = WRITE_AS.with(|w| w.replace(write_tx));
    MARKS.with(|m| *m.borrow_mut() = marks.to_vec());
    LAST_AT.with(|a| a.set(None));
    let out = bind_and_execute_mode_inner(file, page_size, request, args, halt_at_stall, fired);
    MARKS.with(|m| m.borrow_mut().clear());
    let at = LAST_AT.with(|a| a.take());
    WRITE_AS.with(|w| w.set(writer));
    ANY_LAYOUT.with(|a| a.set(layout));
    let hit = INCOMPARABLE.with(|f| f.replace(prev));
    let generators = GENERATORS.with(|g| g.take());
    let pages = PAGE_OPS.with(|g| g.take());
    let stood = STOOD.with(|s| s.take()).map(|(changes, pages)| Writing { sends: Vec::new(), changes, generators: Vec::new(), pages: Some(pages) });
    if hit {
        // (not an error of the request's: its caller runs it elsewhere,
        // and nothing of this run counts)
        return Err(Failed { error: "a comparison outside this executor".into(), generators: Vec::new(), at: None, stood: None });
    }
    match out {
        Ok((sends, changes)) => Ok(Writing { sends, changes, generators, pages }),
        Err(error) => Err(Failed { error, generators, at, stood }),
    }
}

/// A server's request that raised ([execute_writing_values]): the error,
/// and the generators it had advanced by then - which stand, as the
/// engine's do (a generator is no part of what an error undoes).
pub struct Failed {
    pub error: String,
    pub generators: Vec<(i64, i64)>,
    /// the BLR offset of the last statement it began among those it was
    /// given to keep its place by (`marks`) - where the engine says the
    /// error was raised
    pub at: Option<u32>,
    /// what it had written when the last row went to the client: an error
    /// undoes no more than came after, where the client fetches its rows
    pub stood: Option<Writing>,
}

/// The generators a request advanced ([execute_writing_generators]),
/// written to their pages.
pub fn apply_generators(file: &mut fire_crab_ods::Image, page_size: usize, generators: &[(i64, i64)]) -> Result<(), String> {
    for (id, value) in generators {
        fire_crab_ods::gen::write(file, page_size, *id, *value)?;
    }
    Ok(())
}

impl<'a> Exec<'a> {
    /// A NESTED ROUTINE CALLED: its own request, run inside this one as a
    /// trigger's is ([Exec::fire]) - its variables, messages, contexts and
    /// ROW_COUNT are its own; what it writes, the generators it draws and
    /// its savepoint are the request's. A procedure stops at its first
    /// SUSPEND, as `EXECUTE PROCEDURE` does. The values of message 1 come
    /// back, without their null flags.
    fn call_sub(&mut self, function: bool, name: &str, args: &[Expr]) -> Result<Vec<Value>, String> {
        let sub = self
            .subs
            .iter()
            .find(|s| s.function == function && s.name == name)
            .cloned()
            .ok_or_else(|| format!("nested routine {} is not declared", name))?;
        if function && sub.request.writes && !self.frames.is_empty() {
            return Err("a nested function that writes, called from a row - unconverted".into());
        }
        let stored = name.starts_with(IN_STORED);
        let depth = FN_DEPTH.with(|c| c.get());
        if depth >= 48 {
            return Err("too many levels of function recursion".into());
        }
        let request = &sub.request;
        let slots = request.messages.iter().find(|(n, _)| *n == 0).map(|(_, s)| &s[..]).unwrap_or(&[]);
        // (an argument left out is its parameter's default)
        let rest = sub.defaults.get(args.len()..).unwrap_or(&[]);
        let args: Vec<&Expr> = args.iter().chain(rest.iter().flatten()).collect();
        if slots.len() / 2 != args.len() {
            return Err("a nested routine called with another number of arguments".into());
        }
        let mut input = Vec::with_capacity(slots.len());
        for (arg, slot) in args.iter().zip(slots.iter().step_by(2)) {
            let v = self.eval(arg)?;
            // (the server binds such a text to a stored one's parameter)
            if stored && matches!(&v, Value::Text(t) if !t.is_ascii()) {
                return Err("text that is not ASCII for a stored procedure - unconverted".into());
            }
            let v = coerce_temporal(coerce_parameter(v, slot)?, Some(slot))?;
            let null = matches!(v, Value::Null);
            input.push(v);
            input.push(Value::Int(if null { -1 } else { 0 }));
        }
        self.run_routine(std::sync::Arc::as_ptr(&sub) as usize, &sub, input)
    }

    /// ...with the values of its message 0. `key` tells the routine from the
    /// others the request runs.
    fn run_routine(&mut self, key: usize, sub: &SubRoutine, input: Vec<Value>) -> Result<Vec<Value>, String> {
        let sends = self.run_sends(key, sub, input, false)?;
        Ok(sends.iter().rev().find(|(n, _)| *n == 1).map_or_else(Vec::new, |(_, buf)| sent_values(buf)))
    }

    /// ...and all it sends; `rows`: past a SUSPEND, too.
    fn run_sends(&mut self, key: usize, sub: &SubRoutine, input: Vec<Value>, rows: bool) -> Result<Vec<(u8, Vec<Value>)>, String> {
        let (request, function, name) = (&sub.request, sub.function, &sub.name[..]);
        // (what a routine that writes nothing leaves of the caller's is as it was)
        let pure = (function || rows) && !request.writes;
        let depth = FN_DEPTH.with(|c| c.get());
        let last = request.messages.iter().map(|(n, _)| *n as usize + 1).max().unwrap_or(0);
        let mut msg_bufs = vec![Vec::new(); last];
        let mut msg_slots = vec![Vec::new(); last];
        for (n, s) in &request.messages {
            msg_bufs[*n as usize] = vec![Value::Null; s.len()];
            msg_slots[*n as usize] = s.clone();
        }
        if let Some(buf) = msg_bufs.first_mut().filter(|_| !input.is_empty()) {
            *buf = input;
        }
        // (the marks are set once for the whole request)
        let (needs, marked) = self
            .sub_needs
            .entry(key)
            .or_insert_with(|| {
                let wanted = SUB_MARKS.with(|m| {
                    m.borrow().iter().find(|(f, n, _)| *f == function && n == name).map(|m| m.2.clone()).unwrap_or_default()
                });
                (request.needs(), statement_offsets(&request.body, &request.order, &wanted).unwrap_or_default().into())
            })
            .clone();
        let cursors = self.cursor_relations.len();
        // (a record a cursor stands on: a trigger's OLD and NEW are none)
        let around: Vec<String> =
            self.frames.iter().filter(|f| f.recno.is_some()).filter_map(|f| f.relation.as_ref().map(|r| r.to_string())).collect();
        self.cursor_relations.extend(around);
        // (what was kept of a stream's rows may hang on the arguments)
        let mut kept = KeptReads::default();
        match pure {
            true => self.change_kept(&mut kept),
            false => self.forget_reads(),
        }
        let around = (
            std::mem::replace(&mut self.of_loop, false),
            std::mem::replace(&mut self.store_of_for, false),
            std::mem::replace(&mut self.merge_write, false),
            self.ready.take(),
            std::mem::take(&mut self.var_defaults),
            std::mem::replace(&mut self.trigger_action, 0),
            std::mem::replace(&mut self.write_scan, false),
        );
        let saved = (
            std::mem::take(&mut self.frames),
            std::mem::replace(&mut self.variables, vec![Value::Null; request.declares]),
            std::mem::replace(&mut self.var_slots, request.var_slots.clone()),
            std::mem::replace(&mut self.msg_bufs, msg_bufs),
            std::mem::replace(&mut self.msg_slots, msg_slots),
            std::mem::take(&mut self.sends),
            std::mem::take(&mut self.affected),
            std::mem::replace(&mut self.for_depth, 0),
            (self.leaving.take(), self.continuing.take()),
            std::mem::replace(&mut self.halt_at_stall, !function && !rows),
            self.caught.take(),
            std::mem::take(&mut self.cursors),
        );
        let reads = (
            std::mem::replace(&mut self.needs, needs),
            std::mem::take(&mut self.sort_fields),
            std::mem::take(&mut self.keyed_contexts),
        );
        let place = (std::mem::replace(&mut self.marked, marked), self.at.take());
        FN_DEPTH.with(|c| c.set(depth + 1));
        let call = self.save_enter(SaveKind::Call);
        let ran = self.stmt(&request.body);
        match &ran {
            Ok(()) => self.save_leave(call),
            Err(_) => self.save_rollback(call),
        }
        FN_DEPTH.with(|c| c.set(depth));
        let stopped_at = self.at;
        (self.marked, self.at) = place;
        (self.needs, self.sort_fields, self.keyed_contexts) = reads;
        self.frames = saved.0;
        self.variables = saved.1;
        self.var_slots = saved.2;
        self.msg_bufs = saved.3;
        self.msg_slots = saved.4;
        let sends = std::mem::replace(&mut self.sends, saved.5);
        self.affected = saved.6;
        self.for_depth = saved.7;
        (self.leaving, self.continuing) = saved.8;
        self.halt_at_stall = saved.9;
        self.caught = saved.10;
        self.cursors = saved.11;
        self.cursor_relations.truncate(cursors);
        (self.of_loop, self.store_of_for, self.merge_write, self.ready, self.var_defaults, self.trigger_action, self.write_scan) = around;
        match pure {
            true => self.change_kept(&mut kept),
            false => self.forget_reads(),
        }
        if let Err(e) = ran {
            if rows && sends.iter().any(|(n, _)| *n == 1) {
                return Err("an error of a procedure past its first row - unconverted".into());
            }
            SUB_TRAIL.with(|t| t.borrow_mut().push((function, name.to_string(), stopped_at)));
            return Err(e);
        }
        Ok(sends)
    }

    /// A stored function's value: its request run inside this one, over the
    /// tables AS THEY ARE - what the statement calling it has written so far
    /// among them, though a subquery beside the call does not see that
    /// (measured, a call inside a MERGE's subquery too).
    fn call_stored(&mut self, pkg: &str, name: &str, args: &[Expr]) -> Result<Value, String> {
        // bound recursion the way the source interpreter's psql_depth_guard
        // (server.rs, LIMIT 48) does: fc REFUSES a body that recurses too deep
        // rather than match the engine's ~1000-deep "Too many concurrent
        // executions" (a recorded stand-in)
        if FN_DEPTH.with(|c| c.get()) >= 48 {
            return Err("too many levels of function recursion".into());
        }
        let qname = if pkg.is_empty() { name.to_string() } else { format!("{}.{}", pkg, name) };
        let (file, ps) = (self.file, self.page_size);
        let called = called_routine(file, ps, false, &qname)?;
        // UdfCallNode::pass2: a DETERMINISTIC one whose arguments read
        // nothing is called once
        let once = (called.deterministic && self.copies == 0 && args.iter().all(is_constant)).then_some(name.as_ptr() as usize);
        let kept = once.and_then(|at| self.called_once.get(&at)).cloned();
        if let Some((_, v)) = kept.as_ref().filter(|(when, _)| *when == self.write_seq || self.frames.is_empty()) {
            return Ok(v.clone());
        }
        let input = self.input_of(&called.routine, &qname, args)?;
        // (one that only reads what the request has not written to answers the
        // same to the same arguments; what reads nothing is as soon run)
        let steady = (!called.deterministic && !self.as_begun)
            .then(|| steady_function(file, ps, &qname))
            .flatten()
            .filter(|reads| !reads.is_empty() && !reads.iter().any(|r| self.overlay.contains_key(r) || self.stored.contains(r)));
        let key = steady.map(|_| (std::rc::Rc::as_ptr(&called) as usize, format!("{:?}", input)));
        if let Some(v) = key.as_ref().and_then(|k| self.steady_values.get(k)) {
            return Ok(v.clone());
        }
        let begun = self.as_begun;
        if begun {
            self.change_seen();
        }
        let out = self.run_routine(std::rc::Rc::as_ptr(&called) as usize, &called.routine, input);
        if begun {
            self.change_seen();
        }
        let v = out?.into_iter().next().unwrap_or(Value::Null);
        // (how long the engine keeps the value hangs on where the call stands:
        // in a query's condition, or under an operator of a SET, it is worked
        // out anew; bare there, and outside any row, it is not - measured. It matters to a function that is not what it says it is)
        if kept.is_some_and(|(_, was)| was != v) {
            return Err("a DETERMINISTIC function whose value changed - unconverted".into());
        }
        if let Some(at) = once {
            self.called_once.insert(at, (self.write_seq, v.clone()));
        }
        if let Some(k) = key.filter(|_| self.steady_values.len() < KEPT_VALUES) {
            self.steady_values.insert(k, v.clone());
            if !self.steady_held.iter().any(|h| std::rc::Rc::ptr_eq(h, &called)) {
                self.steady_held.push(called);
            }
        }
        Ok(v)
    }

    /// Message 0 of a stored routine: an argument left out is its parameter's
    /// default, and each is converted to the parameter's type (a value past it
    /// raises).
    fn input_of(&mut self, routine: &SubRoutine, qname: &str, args: &[Expr]) -> Result<Vec<Value>, String> {
        let slots = routine.request.messages.iter().find(|(n, _)| *n == 0).map(|(_, s)| &s[..]).unwrap_or(&[]);
        let rest = routine.defaults.get(args.len()..).unwrap_or(&[]);
        let mut input = Vec::with_capacity(slots.len());
        for (i, slot) in slots.iter().step_by(2).enumerate() {
            let arg = args.get(i).or_else(|| rest.get(i - args.len()).and_then(|d| d.as_ref()));
            let arg = arg.ok_or_else(|| format!("{} called with too few arguments", qname))?;
            let v = coerce_arg(self.eval(arg)?, slot)?;
            let null = matches!(v, Value::Null);
            input.push(v);
            input.push(Value::Int(if null { -1 } else { 0 }));
        }
        if args.len() * 2 > slots.len() {
            return Err(format!("{} called with too many arguments", qname));
        }
        Ok(input)
    }

    /// THE ROWS OF A STORED PROCEDURE (`ProcedureScan`), all of them at once:
    /// one that only reads is taken, so it does not matter that the engine has
    /// it run on between the rows - but for an error past the first, which the
    /// rows before it reach there.
    fn rows_of_procedure(&mut self, name: &str, args: &[Expr]) -> Result<ProcRows, String> {
        if FN_DEPTH.with(|c| c.get()) >= 48 {
            return Err("too many levels of function recursion".into());
        }
        let (file, ps) = (self.file, self.page_size);
        let called = called_routine(file, ps, true, name)?;
        let input = self.input_of(&called.routine, name, args)?;
        let steady = (!self.as_begun)
            .then(|| steady_routine(file, ps, &Callee::Procedure(name.to_string())))
            .flatten()
            .filter(|reads| !reads.iter().any(|r| self.overlay.contains_key(r) || self.stored.contains(r)));
        let key = steady.map(|_| (std::rc::Rc::as_ptr(&called) as usize, format!("{:?}", input)));
        if let Some(rows) = key.as_ref().and_then(|k| self.steady_rows.get(k)) {
            return Ok(rows.clone());
        }
        let begun = self.as_begun;
        if begun {
            self.change_seen();
        }
        let out = self.run_sends(std::rc::Rc::as_ptr(&called) as usize, &called.routine, input, true);
        if begun {
            self.change_seen();
        }
        // (the last send is the end of the rows)
        let rows: ProcRows = out?
            .into_iter()
            .filter(|(n, buf)| *n == 1 && matches!(buf.last(), Some(Value::Int(1))))
            .map(|(_, buf)| std::sync::Arc::new(sent_values(&buf)))
            .collect::<Vec<_>>()
            .into();
        if let Some(k) = key.filter(|_| self.steady_rows.len() + self.steady_kept + rows.len() < KEPT_VALUES) {
            self.steady_kept += rows.len();
            self.steady_rows.insert(k, rows.clone());
            if !self.steady_held.iter().any(|h| std::rc::Rc::ptr_eq(h, &called)) {
                self.steady_held.push(called);
            }
        }
        Ok(rows)
    }

    /// A column of the row an explicit cursor stands on, read outside its
    /// FETCH (`C.ID`).
    fn eval_of_cursor(&mut self, context: u8, e: &Expr) -> Result<Value, String> {
        let row = self.cursors.values().filter_map(|c| c.at.as_ref()).find(|r| r.iter().any(|f| f.context == context));
        let row = row.cloned().ok_or_else(|| format!("context {} not bound", context))?;
        let depth = self.frames.len();
        self.frames.extend(row);
        let v = self.eval(e);
        self.frames.truncate(depth);
        v
    }

    /// An error from here on is this statement's.
    fn stands_at(&mut self, s: &Stmt) {
        if !self.marked.is_empty() {
            if let Some(at) = self.marked.get(&(s as *const Stmt)) {
                self.at = Some(*at);
            }
        }
    }

    fn stmt(&mut self, s: &Stmt) -> Result<(), String> {
        self.stands_at(s);
        match s {
            Stmt::Begin(list) => {
                // `DELETE .. WHERE CURRENT OF .. RETURNING` reads the record
                // before it erases it, and one already erased is still there
                // to read on the engine: here it is NULLs
                if let [Stmt::Begin(_), Stmt::Positioned(write)] = &list[..] {
                    if let Stmt::Erase { context, .. } = &**write {
                        let gone = |f: &StreamFrame| f.context == *context && !f.row.is_empty() && f.row.iter().all(|v| matches!(v, Value::Null));
                        if self.frames.iter().any(gone) || self.cursors.values().filter_map(|c| c.at.as_ref()).flatten().any(gone) {
                            return Err("RETURNING of a record already erased unconverted".into());
                        }
                    }
                }
                for s in list {
                    self.stmt(s)?;
                    if self.leaving.is_some() || self.continuing.is_some() {
                        break; // unwinding to a leave/continue's target
                    }
                }
            }
            Stmt::Label(n, inner) => {
                self.stmt(inner)?;
                // a leave targeting THIS label stops here; a higher one
                // keeps unwinding
                if self.leaving == Some(*n) {
                    self.leaving = None;
                }
            }
            Stmt::Leave(n) => self.leaving = Some(*n),
            // ([Exec::fire] names the constraint)
            Stmt::CheckViolated => return Err(CHECK_VIOLATED.into()),
            Stmt::Raise(Some((name, raised))) => {
                let message = match raised {
                    Raised::Plain => None,
                    Raised::Message(e) => match self.eval(e)? {
                        Value::Null => None,
                        Value::Text(m) if m.is_ascii() && m.len() < 1000 => Some(m).filter(|m| !m.is_empty()),
                        _ => Some(MESSAGE_NOT_FORMED.to_string()),
                    },
                    Raised::Values(values) => {
                        for v in values {
                            self.eval(v)?;
                        }
                        Some(MESSAGE_NOT_FORMED.to_string())
                    }
                };
                return Err(match message {
                    Some(m) => format!("{USER_EXCEPTION}{name}{NAMED}{m}"),
                    None => format!("{USER_EXCEPTION}{name}"),
                });
            }
            // (with none to raise again it does nothing)
            Stmt::Raise(None) => {
                if let Some((e, trail)) = self.caught.take() {
                    SUB_TRAIL.with(|t| *t.borrow_mut() = trail);
                    return Err(e);
                }
            }
            // InitVariableNode::execute
            Stmt::InitVariable(var) => {
                let defaults = self.var_defaults.clone();
                let v = match defaults.iter().find(|d| d.0 == *var) {
                    Some((_, e)) => self.eval(e)?,
                    None => Value::Null,
                };
                *self.variables.get_mut(*var as usize).ok_or("a variable initialized that was not declared")? = v;
            }
            // a SUSPEND is a send followed by a stall; under EXECUTE
            // PROCEDURE the stall is where the engine unwinds the
            // request. The procedure PROLOGUE stalls too, before the
            // body, waiting for the first receive - only a stall after
            // an output send is a SUSPEND's.
            Stmt::Stall => {
                if self.halt_at_stall && !self.sends.is_empty() {
                    self.leaving = Some(HALT_LABEL);
                }
            }
            Stmt::Send(msg, filler) => {
                self.stmt(filler)?;
                let buf = self
                    .msg_bufs
                    .get(*msg as usize)
                    .ok_or("send names an undeclared message")?
                    .clone();
                self.sends.push((*msg, buf));
                if self.sends.len() > PROCEDURE_ROWS && self.saves.iter().any(|s| matches!(s.kind, SaveKind::Call)) {
                    return Err("a procedure read that gives this many rows - unconverted".into());
                }
                for r in self.readings.iter_mut().flatten().filter(|r| !r.pending.is_empty()) {
                    let written = self.overlay.get(&r.rel);
                    for recno in std::mem::take(&mut r.pending).into_iter().filter(|n| r.at < Some(*n)) {
                        r.shown.insert(recno, written.and_then(|w| w.get(&recno)).cloned());
                    }
                }
                if self.readings.iter().flatten().any(|r| r.image.is_some()) {
                    if self.overlay.values().map(|w| w.len()).sum::<usize>() > 20_000 {
                        return Err("a UNION worked out for each row of a loop that writes much, unconverted".into());
                    }
                    for r in self.readings.iter_mut().flatten().filter(|r| r.image.is_some()) {
                        r.image = Some(self.overlay.clone());
                    }
                }
                // (a loop sees more of its table now, and so may a subquery
                // of its condition)
                if self.readings.iter().any(|r| r.is_some()) {
                    self.fixed_values.clear();
                    self.invariant_rows.clear();
                    self.any_probes.clear();
                }
                // A SUSPEND IS THE SEND ITSELF on the 2182 engine: the
                // compiler emits `blr_send 1` with no stall after it (the
                // only stall is the prologue's, before any send), so under
                // EXECUTE PROCEDURE the request ends at the first output
                // send - measured: a body that SUSPENDs 1 and then divides
                // by zero answers X = 1, where running on raised 22012
                if self.halt_at_stall && *msg == 1 {
                    self.leaving = Some(HALT_LABEL);
                } else if *msg == 1 && !self.saves.iter().any(|s| matches!(s.kind, SaveKind::Call)) {
                    self.sent();
                }
            }
            Stmt::Open(number, scrolls, rse, columns) => {
                self.sort_fields = collect_sort_fields(rse, columns);
                let (vars, parameters) = read_by(rse);
                let mut cursor = OpenCursor { rows: Vec::new().into_iter(), at: None, ended: false, given: Vec::new(), input: None, judged: None, passed: 0, scroll: scrolls.then(|| Scroll { rows: None, at: -1 }), lock: None, rse: None, settled: false, looked: self.changes.len(), seen: Vec::new(), stood: None, stored: false };
                if matches!(rse.stream, Stream::Relation { .. }) {
                    cursor.rse = Some(rse.clone());
                }
                if let (true, Stream::Relation { name, context }) = (rse.lock, &rse.stream) {
                    cursor.lock = Some((name.clone(), *context));
                }
                // (an error of a row is the engine's at the FETCH that meets
                // it: not told here)
                let aside = |e: String| format!("a cursor's query - unconverted: {}", e);
                let how = if vars.is_empty() && !parameters { Some(Fetched::AtOnce) } else { self.as_fetched(rse).map_err(aside)? };
                if let Some(Fetched::OneByOne(rows, asked, passed)) = how {
                    cursor.passed = passed;
                    cursor.rows = rows.into_iter();
                    cursor.judged = Some((rse.clone(), asked));
                } else {
                    cursor.rows = self.open_rse(rse).map_err(aside)?.into_iter();
                    if how.is_none() {
                        cursor.given = vars.into_iter().map(|n| (n, self.variables.get(n as usize).cloned().unwrap_or(Value::Null))).collect();
                        cursor.input = parameters.then(|| self.msg_bufs.first().cloned().unwrap_or_default());
                    }
                }
                self.cursors.insert(*number, cursor);
            }
            Stmt::Close(number) => {
                self.cursors.remove(number);
            }
            Stmt::Fetch(number, way, sets) => {
                let far = match way {
                    Some((_, _, far)) => self.eval(far)?,
                    None => Value::Null,
                };
                let (way, scrolls) = way.as_ref().map_or((0, true), |w| (w.0, w.1));
                // (NULL finds no row, whatever the cursor, and leaves it
                // where it is - measured)
                if way > 3 && matches!(far, Value::Null) {
                    self.affected = Affected::default();
                    return Ok(());
                }
                if way != 0 && !scrolls {
                    let word = ["NEXT", "PRIOR", "FIRST", "LAST", "ABSOLUTE", "RELATIVE"].get(way as usize).ok_or("a FETCH of this direction unconverted")?;
                    return Err(format!("{INVALID_FETCH}{word}"));
                }
                let mut cursor = self.cursors.remove(number).ok_or(CURSOR_NOT_OPEN)?;
                let same = |a: &Value, b: Option<&Value>| b.is_some_and(|b| match (a, b) {
                    (Value::Int(a), Value::Int(b)) => a == b,
                    (Value::Text(a), Value::Text(b)) => a == b,
                    _ => format!("{:?}", a) == format!("{:?}", b),
                });
                if cursor.given.iter().any(|(n, v)| !same(v, self.variables.get(*n as usize)))
                    || cursor.input.as_ref().is_some_and(|i| format!("{:?}", Some(i)) != format!("{:?}", self.msg_bufs.first()))
                {
                    return Err("a cursor whose query reads what has changed since it was opened - unconverted".into());
                }
                self.affected = Affected::default();
                let read = cursor.scroll.as_ref().is_some_and(|s| s.rows.is_some());
                if cursor.looked != self.changes.len() && cursor.rse.is_some() && !cursor.settled && !read {
                    self.catch_up(&mut cursor)?;
                }
                let next = |me: &mut Self, cursor: &mut OpenCursor| -> Result<Option<Vec<StreamFrame>>, String> { loop {
                    let row = match cursor.rows.next() {
                        // (what was stored since, and is not met yet)
                        None if std::mem::take(&mut cursor.stored) => {
                            let mut all = cursor.rse.clone().ok_or("a cursor without its query")?;
                            (all.first, all.skip) = (None, None);
                            let last = cursor.seen.last().copied();
                            let mut rows = me.copied(&all, |ex, r| ex.open_rse(r))?;
                            rows.retain(|b| b.iter().all(|f| f.recno.is_some_and(|r| !cursor.seen.contains(&r) && last.is_none_or(|l| r > l))));
                            cursor.rows = rows.into_iter();
                            continue;
                        }
                        row => row,
                    };
                    let kept = match (row, &mut cursor.judged) {
                        (Some(row), Some((rse, asked))) => {
                            if *asked == 0 {
                                return Ok(None);
                            }
                            // (as for the opening)
                            if !me.passes(rse, &row).map_err(|e| format!("a cursor's query - unconverted: {}", e))? {
                                continue;
                            }
                            if cursor.passed > 0 {
                                cursor.passed -= 1;
                                continue;
                            }
                            *asked -= 1;
                            Some(row)
                        }
                        (row, _) => row,
                    };
                    if let (Some([f]), true) = (kept.as_deref(), cursor.rse.is_some()) {
                        cursor.seen.extend(f.recno);
                    }
                    return Ok(kept);
                } };
                // (a row that is not new is not counted)
                let mut counts = true;
                match cursor.scroll.take() {
                    None => {
                        cursor.at = loop {
                            let row = next(self, &mut cursor)?;
                            // WITH LOCK passes over a record erased since
                            // (measured)
                            let (Some(held), Some((name, context))) = (&row, &cursor.lock) else { break row };
                            let rel = resolve_relation(self.file, self.page_size, name).ok_or_else(|| format!("relation {} not found", name))?;
                            let Some(f) = held.iter().find(|f| f.context == *context) else { break row };
                            match f.recno.and_then(|r| self.overlay.get(&rel)?.get(&r)) {
                                None => break row,
                                Some(None) => {}
                                Some(Some(now)) if *now == f.row => break row,
                                // ...and takes one written as it is by now
                                Some(Some(now)) => {
                                    let now = now.clone();
                                    let mut held = held.clone();
                                    held.iter_mut().filter(|f| f.context == *context).for_each(|f| f.row = now.clone());
                                    let passes = match &cursor.rse {
                                        Some(rse) => self.passes(rse, &held)?,
                                        None => return Err("a record written since its cursor WITH LOCK was opened unconverted".into()),
                                    };
                                    if passes {
                                        break Some(held);
                                    }
                                }
                            }
                        };
                    }
                    Some(mut scroll) => {
                        let rows = match scroll.rows.take() {
                            Some(rows) => rows,
                            None => {
                                let mut all = Vec::new();
                                while let Some(row) = next(self, &mut cursor)? {
                                    all.push(row);
                                }
                                // (what its query read may change now)
                                (cursor.given, cursor.input) = (Vec::new(), None);
                                all
                            }
                        };
                        let count = rows.len() as i64;
                        let far = match (way, far) {
                            (0 | 2, _) => 1,
                            (1 | 3, _) => -1,
                            (_, Value::Int(n)) => n,
                            _ => return Err("a FETCH by an offset of this type unconverted".into()),
                        };
                        // Cursor::fetchAbsolute, fetchRelative
                        let to = match (way, far) {
                            (2..=4, 0) => -1,
                            (2..=4, n) if n > 0 => n - 1,
                            (2..=4, n) => count.saturating_add(n),
                            (_, n) => {
                                counts = n != 0;
                                scroll.at.saturating_add(n)
                            }
                        };
                        scroll.at = to.clamp(-1, count);
                        // (staying, it holds the row as written since)
                        if !counts && cursor.at.iter().flatten().any(|f| !f.row.is_empty() && f.row.iter().all(|v| matches!(v, Value::Null))) {
                            return Err("a FETCH that stays on an erased record unconverted".into());
                        }
                        if counts {
                            cursor.at = usize::try_from(to).ok().and_then(|to| rows.get(to).cloned());
                        }
                        scroll.rows = Some(rows);
                        cursor.scroll = Some(scroll);
                    }
                }
                let row = cursor.at.clone();
                cursor.ended = row.is_none();
                if cursor.rse.as_ref().is_some_and(|r| !r.sort.is_empty()) {
                    cursor.stood = row.clone();
                }
                if let (Some(row), Some((name, context))) = (&row, cursor.lock.clone()) {
                    let depth = self.frames.len();
                    self.frames.extend(row.iter().cloned());
                    let done = self.writelock(&name, context);
                    self.frames.truncate(depth);
                    done?;
                }
                self.cursors.insert(*number, cursor);
                if let Some(row) = row {
                    self.affected.fetched = counts as _;
                    let depth = self.frames.len();
                    self.frames.extend(row);
                    let done = sets.iter().try_for_each(|x| self.stmt(x));
                    self.frames.truncate(depth);
                    done?;
                }
            }
            Stmt::CallSub(name, args, outs) => {
                let values = self.call_sub(false, name, args)?;
                if values.len() != outs.len() {
                    return Err("a nested procedure called for another number of outputs".into());
                }
                for (v, to) in values.into_iter().zip(outs) {
                    self.stmt(&Stmt::Assign(Expr::Literal(v), to.clone()))?;
                }
            }
            Stmt::Assign(from, to) => {
                let v = self.eval(from)?;
                if let Target::Variable(n) = to {
                    let n = *n as usize;
                    if self.var_slots.get(n).and_then(|s| s.as_ref()).is_some_and(|slot| fits_as_it_is(&v, slot)) {
                        *self.variables.get_mut(n).ok_or("assignment to an undeclared variable")? = v;
                        return Ok(());
                    }
                }
                // coerce an exact-numeric source to the TARGET's declared
                // scale (the engine's implicit conversion: into an INTEGER
                // slot it rounds half-away-from-zero, into a finer NUMERIC
                // it rescales exactly). A non-numeric value, or a target
                // whose descriptor is unknown/non-numeric, passes through.
                let tslot = match to {
                    Target::Variable(n) => {
                        self.var_slots.get(*n as usize).and_then(|o| o.clone())
                    }
                    Target::Parameter(m, i) | Target::Parameter2(m, i, _) => self
                        .msg_slots
                        .get(*m as usize)
                        .and_then(|slots| slots.get(*i as usize))
                        .cloned(),
                    // a trigger's NEW.field
                    Target::Field(ctx, name) => {
                        let relation = self
                            .frames
                            .iter()
                            .find(|f| f.context == *ctx)
                            .and_then(|f| f.relation.clone())
                            .ok_or("an assignment to a field outside a blr_modify - unconverted")?;
                        let fid = relation_columns(self.file, self.page_size, &relation)
                            .iter()
                            .find(|c| c.name == *name)
                            .map(|c| c.field_id as usize)
                            .ok_or_else(|| format!("field {} unknown", name))?;
                        let w = self.writable(&relation)?;
                        Some(w.slots.get(fid).and_then(|s| s.clone()).ok_or("an assignment to a field of this type unconverted")?)
                    }
                };
                let v = coerce_bool(v, tslot.as_ref())?;
                let v = coerce_approx(v, tslot.as_ref())?;
                let given = v.clone();
                let v = match (coerce_num(v, tslot.as_ref()), tslot.as_ref()) {
                    (Ok(v), _) => v,
                    (Err(e), Some(slot)) if e == "numeric value is out of range" || e == NARROWED_UNKNOWN => {
                        return Err(self.narrowing_error(from, slot, &given));
                    }
                    (Err(e), _) => return Err(e),
                };
                let v = coerce_text(v, tslot.as_ref())?;
                let v = coerce_temporal(v, tslot.as_ref())?;
                // an input parameter is no longer what reads kept for later
                // rows took it for ([stream_is_invariant])
                if matches!(to, Target::Parameter(0, _) | Target::Parameter2(0, ..)) {
                    self.forget_reads();
                }
                match to {
                    Target::Variable(n) => {
                        let slot = self
                            .variables
                            .get_mut(*n as usize)
                            .ok_or("assignment to an undeclared variable")?;
                        *slot = v;
                    }
                    Target::Parameter(m, i) => {
                        let buf = self
                            .msg_bufs
                            .get_mut(*m as usize)
                            .ok_or("parameter names an undeclared message")?;
                        let slot = buf
                            .get_mut(*i as usize)
                            .ok_or("parameter slot out of range")?;
                        *slot = v;
                    }
                    Target::Parameter2(m, i, flag) => {
                        let is_null = matches!(v, Value::Null);
                        let buf = self
                            .msg_bufs
                            .get_mut(*m as usize)
                            .ok_or("parameter names an undeclared message")?;
                        *buf
                            .get_mut(*i as usize)
                            .ok_or("parameter slot out of range")? = v;
                        // the null companion: 0 = present, -1 = null
                        // (the SQLDA convention the wire carries)
                        *buf
                            .get_mut(*flag as usize)
                            .ok_or("null slot out of range")? =
                            Value::Int(if is_null { -1 } else { 0 });
                    }
                    Target::Field(ctx, name) => {
                        let frame = self.frames.iter_mut().find(|f| f.context == *ctx).ok_or("no NEW record")?;
                        let relation = frame.relation.clone().ok_or("no NEW record")?;
                        let fid = relation_columns(self.file, self.page_size, &relation)
                            .iter()
                            .find(|c| c.name == *name)
                            .map(|c| c.field_id as usize)
                            .ok_or_else(|| format!("field {} unknown", name))?;
                        let row = std::sync::Arc::make_mut(&mut frame.row);
                        if row.len() <= fid {
                            row.resize(fid + 1, Value::Null);
                        }
                        row[fid] = v;
                    }
                }
            }
            Stmt::For(label, rse, body) => {
                self.sort_fields = collect_sort_fields(rse, body);
                // (a function in a MERGE's conditions sees what the pairs before
                // have written: they are asked at each)
                let judged = match (&**body, &rse.boolean) {
                    (Stmt::Merge(..), Some(b)) => {
                        let facts = self.facts_of(rse, body);
                        self.calls_a_reader(&facts, body)?.then_some(b)
                    }
                    _ => None,
                };
                // (a join's rows are placed one by one, where nothing the
                // body does can change which they are)
                let mut walk = if self.walks(rse, body) { self.join_walk(rse)? } else { None };
                let bindings = if walk.is_some() {
                    Vec::new()
                } else {
                    self.write_scan = matches!(**body, Stmt::Modify { .. } | Stmt::Erase { .. } | Stmt::Merge(..));
                    let bindings = match judged {
                        Some(_) => self.open_unjudged(rse, body),
                        None => self.open_rse(rse),
                    };
                    self.write_scan = false;
                    bindings?
                };
                // ForNode::execute: the cursor opens, the counters clear
                self.affected = Affected::default();
                if rse.singular && bindings.len() > 1 {
                    // the engine's sing_err: a singleton select with
                    // a second row is a runtime ERROR, not a truncation
                    return Err("multiple rows in singleton select".into());
                }
                // what this cursor reads, for a store under it to be judged by
                let at = rse as *const Rse as usize;
                let reads = match self.kept.get(&at) {
                    Some((_, reads)) => reads.clone(),
                    None => self.rse_texts.entry(at).or_insert_with(|| reads_of(rse)).clone(),
                };
                let reading = self.reading_of(rse, body, &bindings)?;
                let open = self.open_rses.len();
                self.open_rses.push(reads);
                self.readings.push(reading);
                let merges = self.merged.len();
                if let Stmt::Merge(_, reads) = **body {
                    self.merged.push(Default::default());
                    // (its first row's branch reads before anything is written)
                    let begun = (reads && bindings.len() > 1).then(|| {
                        Box::new(Seen { overlay: self.overlay.clone(), stored: self.stored.clone(), ..Default::default() })
                    });
                    self.begun.push(begun);
                }
                let direct = matches!(**body, Stmt::Store { .. });
                let mut ahead = Vec::new();
                let wanted = match &**body {
                    Stmt::Modify { sets, ahead: true, .. } => Some(sets),
                    // (a subquery reads by the undo log too: not what the loop stored)
                    Stmt::Store { sets, .. } if sets.iter().any(|(e, _)| holds_subquery(e)) => Some(sets),
                    _ => None,
                };
                // (a routine sees the rows written so far, though the subquery
                // it stands in does not: each row's turn, then)
                let mut each = match wanted {
                    Some(sets) if self.sets_call_a_reader(sets, body)? => {
                        Some((sets, Box::new(Seen { overlay: self.overlay.clone(), stored: self.stored.clone(), ..Default::default() })))
                    }
                    _ => None,
                };
                if let Some(sets) = wanted.filter(|_| each.is_none()) {
                    for binding in &bindings {
                        let depth = self.frames.len();
                        self.frames.extend(binding.iter().cloned());
                        let values = sets.iter().map(|(e, _)| self.eval(e)).collect::<Result<Vec<_>, _>>();
                        self.frames.truncate(depth);
                        if values.is_err() {
                            self.cursors_closed(open);
                        }
                        ahead.push(values?);
                    }
                }
                let mut ahead = ahead.into_iter();
                // WITH LOCK over one relation: each row is taken as it is
                // fetched, before the body sees it
                let lock_rel = match &rse.stream {
                    Stream::Relation { name, context } if rse.lock => Some((name.clone(), *context)),
                    _ if rse.lock => {
                        self.cursors_closed(open);
                        self.merge_over(merges);
                        return Err("WITH LOCK over a stream that is no relation unconverted".into());
                    }
                    _ => None,
                };
                // (an error leaves the loop's savepoint to the block that handles it)
                let save = self.save_enter(SaveKind::For);
                // (the row's own values read the tables as they were when the loop
                // began, the statement it runs as they are: measured)
                let own = *self.own_values.entry(&**body as *const Stmt as usize).or_insert_with(|| values_read_before(body));
                let mut before = (own > 0).then(|| {
                    let kept = KeptReads::default();
                    Box::new(Seen { overlay: self.overlay.clone(), stored: self.stored.clone(), kept, ..Default::default() })
                });
                let mut bindings = bindings.into_iter().peekable();
                loop {
                    self.stands_at(s);
                    let mut depth = self.frames.len();
                    let found = match &mut walk {
                        Some(w) => w.next(self),
                        None => self.next_row(open, rse, &mut bindings).map(|b| b.map(|b| self.frames.extend(b)).is_some()),
                    };
                    match found {
                        Ok(true) => {}
                        Ok(false) => break,
                        Err(e) => {
                            self.cursors_closed(open);
                            self.merge_over(merges);
                            return Err(e);
                        }
                    }
                    if let Some(b) = judged {
                        let holds = self.as_begun(true, |ex| ex.bool_eval(b));
                        if !matches!(holds, Ok(Some(true))) {
                            self.frames.truncate(depth);
                            if let Err(e) = holds {
                                self.cursors_closed(open);
                                self.merge_over(merges);
                                return Err(e);
                            }
                            continue;
                        }
                    }
                    if self.trigger_depth == 0 && FN_DEPTH.with(|c| c.get()) == 0 {
                        LOOP_ROWS.with(|c| c.set(c.get() + 1));
                    }
                    // (the walk takes its row off itself, as far as it must)
                    if walk.is_some() {
                        depth = self.frames.len();
                    }
                    self.affected.fetched += 1;
                    self.for_depth += 1;
                    self.store_of_for = direct;
                    self.ready = ahead.next();
                    let r = match &lock_rel {
                        Some((name, ctx)) => self.writelock(name, *ctx),
                        None => Ok(()),
                    };
                    let r = r.and_then(|_| {
                        if let Some((sets, seen)) = &mut each {
                            self.begun.push(Some(std::mem::take(seen)));
                            let values = self.as_begun(true, |ex| sets.iter().map(|(e, _)| ex.eval(e)).collect::<Result<Vec<_>, _>>());
                            *seen = self.begun.pop().flatten().unwrap_or_default();
                            self.ready = Some(values?);
                        }
                        Ok(())
                    });
                    let r = r.and_then(|_| match (&mut before, &**body) {
                        (Some(before), Stmt::Begin(list)) => {
                            self.begun.push(Some(std::mem::take(before)));
                            let r = self.as_begun(true, |ex| list[..own].iter().try_for_each(|s| ex.stmt(s)));
                            *before = self.begun.pop().flatten().unwrap_or_default();
                            r?;
                            for s in &list[own..] {
                                self.stmt(s)?;
                                if self.leaving.is_some() || self.continuing.is_some() {
                                    break;
                                }
                            }
                            Ok(())
                        }
                        _ => self.stmt(body),
                    });
                    self.store_of_for = false;
                    self.for_depth -= 1;
                    self.frames.truncate(depth);
                    if r.is_err() {
                        if let Some(w) = &walk {
                            w.leave(self);
                        }
                        self.cursors_closed(open);
                        self.merge_over(merges);
                    }
                    r?;
                    if let Some(t) = self.leaving {
                        if *label == Some(t) {
                            self.leaving = None; // leave THIS loop: consume
                        }
                        break; // leave (this or outer) ends the FOR
                    }
                    if let Some(t) = self.continuing {
                        if *label == Some(t) {
                            self.continuing = None;
                            continue; // continue THIS loop: next row
                        }
                        break; // continue targets an outer loop: propagate
                    }
                }
                if let Some(w) = &walk {
                    w.leave(self);
                }
                self.save_leave(save);
                self.cursors_closed(open);
                self.merge_over(merges);
            }
            Stmt::Loop(label, body) => {
                // blr_loop repeats until interrupted; WHILE's inner
                // if(cond, body, leave) exits it when the condition is false
                loop {
                    if timed_out() {
                        return Err(TIMED_OUT.into());
                    }
                    self.stmt(body)?;
                    if let Some(t) = self.leaving {
                        if t == *label {
                            self.leaving = None; // leave THIS loop: consume
                        }
                        break; // leave (this or an outer loop) exits here
                    }
                    if let Some(t) = self.continuing {
                        if t == *label {
                            self.continuing = None;
                            continue; // continue THIS loop: next iteration
                        }
                        break; // continue targets an outer loop: propagate
                    }
                    // no interrupt: the loop body ran, repeat it
                }
            }
            // ForRangeNode::execute. The final value and the step are read
            // ONCE, when the loop starts; the variable is read again after
            // every pass, so a body that moves it moves the loop, and one
            // that sets it to NULL ends it (both measured). It is stepped
            // BEFORE the test: past the last pass it stands beyond the
            // final value, and a step its type cannot hold raises.
            Stmt::ForRange { label, var, from, to, by, down, body } => 'range: {
                self.stmt(&Stmt::Assign(from.clone(), Target::Variable(*var)))?;
                let now = |s: &Self| s.variables.get(*var as usize).cloned().ok_or("a blr_for_range over an undeclared variable");
                if matches!(now(self)?, Value::Null) {
                    break 'range;
                }
                let last = self.eval(to)?;
                if matches!(last, Value::Null) {
                    break 'range;
                }
                num_parts(&last).ok_or(RANGE_NOT_EXACT)?;
                let step = match by {
                    Some(e) => self.eval(e)?,
                    None => Value::Int(1),
                };
                if matches!(step, Value::Null) {
                    break 'range;
                }
                if num_parts(&step).ok_or(RANGE_NOT_EXACT)?.0 <= 0 {
                    return Err(RANGE_BY_NOT_POSITIVE.into());
                }
                let verb = if *down { blr::SUBTRACT } else { blr::ADD };
                let next = Stmt::Assign(
                    Expr::Arith(verb, Box::new(Expr::Variable(*var)), Box::new(Expr::Literal(step))),
                    Target::Variable(*var),
                );
                loop {
                    if timed_out() {
                        return Err(TIMED_OUT.into());
                    }
                    let order = value_cmp(&now(self)?, &last).ok_or(RANGE_NOT_EXACT)?;
                    if order == if *down { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater } {
                        break;
                    }
                    self.stmt(body)?;
                    if let Some(t) = self.leaving {
                        if Some(t) == *label {
                            self.leaving = None;
                        }
                        break;
                    }
                    if let Some(t) = self.continuing {
                        if Some(t) != *label {
                            break;
                        }
                        self.continuing = None;
                    }
                    if matches!(now(self)?, Value::Null) {
                        break;
                    }
                    self.stmt(&next)?;
                }
            }
            Stmt::Continue(n) => self.continuing = Some(*n),
            Stmt::Block(action, handlers) => {
                // BlockNode::execute / testAndFixupError: an error the
                // action raises goes to the first handler whose
                // conditions match; the handler runs and the block is
                // done. What the action sent before the error stays sent
                // (measured through live.request: rows SUSPENDed before a
                // division by zero arrive, then the handler's). An error
                // no handler matches, and every refusal, goes on up.
                //
                // WHAT THE BLOCK WROTE: the block opens a savepoint, and on
                // an error it rolls back the savepoints ABOVE its own -
                // the failing statement's (a [Stmt::Savepoint], undone
                // there) - while the statements that finished before it
                // had released theirs into the block's, and stay. Its own
                // savepoint goes only if the error leaves the block (no
                // handler, or the handler failed), where the next block out
                // rolls it back with the rest ([Save]).
                let depth_before = self.for_depth;
                let block = self.save_enter(SaveKind::Block);
                let mut result = self.stmt(action);
                if let Err(e) = result {
                    self.for_depth = depth_before;
                    let mut caught = None;
                    if is_runtime_error(&e) {
                        'found: for (at, (conditions, _)) in handlers.iter().enumerate() {
                            for c in conditions {
                                if c.holds(&e)? {
                                    caught = Some(at);
                                    break 'found;
                                }
                            }
                        }
                    }
                    result = match caught {
                        Some(first) => {
                            // "undo all savepoints up to, but not
                            // including, the savepoint of this block"
                            self.save_rollback(block + 1);
                            let mut trail = SUB_TRAIL.with(|t| t.take());
                            // (the body's own place: under no name)
                            trail.push((false, String::new(), self.at));
                            self.leaving = None;
                            self.continuing = None;
                            // (req_last_xcp: until the handler is done)
                            self.caught = Some((e, trail));
                            let mut done = self.stmt(&handlers[first].1);
                            // the engine's walk goes on past a handler that
                            // ran, the error cleared: every WHEN ANY after it
                            // runs too, a LEAVE of the first forgotten
                            for (_, h) in handlers[first + 1..].iter().filter(|(c, _)| c.contains(&Condition::Any)) {
                                if done.is_err() {
                                    break;
                                }
                                self.caught = None;
                                self.leaving = None;
                                self.continuing = None;
                                done = self.stmt(h);
                            }
                            if done.is_ok() && self.leaving.is_none() && self.continuing.is_none() {
                                self.caught = None;
                            }
                            done
                        }
                        None => Err(e),
                    };
                }
                // an error that leaves the block leaves its savepoint open,
                // for the block that handles it to roll back with the rest
                result?;
                self.save_leave(block);
            }
            Stmt::Merge(inner, _) => {
                self.merge_write = true;
                let r = self.stmt(inner);
                self.merge_write = false;
                r?;
            }
            Stmt::Savepoint(inner) => {
                let save = self.save_enter(SaveKind::Statement);
                self.stmt(inner)?;
                self.save_leave(save);
            }
            Stmt::Positioned(write) => {
                let (relation, context) = match &**write {
                    Stmt::Modify { relation, org, .. } => (relation, *org),
                    Stmt::Erase { relation, context, .. } => (relation, *context),
                    _ => return Err("a positioned statement that writes nothing".into()),
                };
                if !self.frames.iter().any(|f| f.context == context) {
                    // the row a declared cursor stands on, as if a loop did
                    let on = self.cursors.iter().find(|(_, c)| c.at.as_ref().is_some_and(|a| a.iter().any(|f| f.context == context)));
                    let Some((number, mut row)) = on.and_then(|(n, c)| Some((*n, c.at.clone()?))) else {
                        return Err(if self.cursors.values().any(|c| c.ended) {
                            "a positioned write past a cursor's last row unconverted".into()
                        } else {
                            NO_CURRENT_RECORD.into()
                        });
                    };
                    // the write begins from the record as it is by now
                    // (measured, however the cursor reads its table)
                    let rel = resolve_relation(self.file, self.page_size, relation).ok_or_else(|| format!("relation {} not found", relation))?;
                    if let Some(f) = row.iter_mut().find(|f| f.context == context) {
                        match f.recno.and_then(|r| self.overlay.get(&rel)?.get(&r)) {
                            Some(Some(now)) => f.row = now.clone(),
                            Some(None) if !f.row.iter().all(|v| matches!(v, Value::Null)) => return Err(NO_CURRENT_RECORD.into()),
                            _ => {}
                        }
                    }
                    let (depth, open) = (self.frames.len(), self.open_rses.len());
                    self.frames.extend(row);
                    self.open_rses.push("".into());
                    self.readings.push(Some(Reading { fixed: true, ..Default::default() }));
                    self.for_depth += 1;
                    let done = self.stmt(s);
                    self.for_depth -= 1;
                    self.cursors_closed(open);
                    let row = self.frames.split_off(depth);
                    done?;
                    if let Some(c) = self.cursors.get_mut(&number) {
                        c.at = Some(row);
                    }
                    return Ok(());
                }
                let cursor = self.frames.last().filter(|f| f.context == context);
                let recno = cursor
                    .and_then(|f| f.recno)
                    .ok_or("a positioned write under another cursor than the innermost unconverted")?;
                // the record is the one the loop FETCHED: written again
                // since, it is not what the loop holds
                let rel = resolve_relation(self.file, self.page_size, relation)
                    .ok_or_else(|| format!("relation {} not found", relation))?;
                let held = cursor.map(|f| f.row.clone()).unwrap_or_default();
                match self.overlay.get(&rel).and_then(|o| o.get(&recno)) {
                    // ...unless the cursor is what wrote it: the loop holds
                    // that row, and on one it erased nothing is written
                    // (nor counted - measured)
                    Some(None) if held.iter().all(|v| matches!(v, Value::Null)) => return Ok(()),
                    Some(Some(now)) if std::sync::Arc::ptr_eq(now, &held) || *now == held => {}
                    None => {}
                    _ if self.locked.contains(&(rel, recno)) => {}
                    _ => return Err("a positioned write of a record already written unconverted".into()),
                }
                self.stmt(write)?;
                // the cursor stands on the record as written, what a BEFORE
                // trigger changed in it included - and, erased, on none:
                // its columns are NULL (measured)
                let written = self
                    .overlay
                    .get(&rel)
                    .and_then(|o| o.get(&recno))
                    .cloned()
                    .ok_or("a positioned write of a record this request stored unconverted")?;
                if let Some(f) = self.frames.last_mut() {
                    f.row = written.unwrap_or_else(|| std::sync::Arc::new(vec![Value::Null; f.row.len()]));
                }
            }
            Stmt::Modify { relation, org, new, sets, ret, .. } => {
                let mut ready = self.ready.take().map(Vec::into_iter);
                let own = self.merge_write;
                let (rel, recno, mut row) = self.row_to_write(relation, *org)?;
                let before = row.clone();
                // ModifyNode::modify, req_evaluate: the write flag
                self.affected.write = true;
                let w = self.writable(relation)?;
                let cols = relation_columns(self.file, self.page_size, relation);
                for (e, field) in sets {
                    // every source reads the row as the loop fetched it
                    let v = match ready.as_mut().and_then(|r| r.next()) {
                        Some(v) => v,
                        None => self.as_begun(own, |ex| ex.eval(e))?,
                    };
                    let fid = cols
                        .iter()
                        .find(|c| c.name == *field)
                        .map(|c| c.field_id as usize)
                        .ok_or_else(|| format!("field {} unknown", field))?;
                    let slot = w
                        .slots
                        .get(fid)
                        .and_then(|s| s.as_ref())
                        .ok_or("an assignment to a field of this type unconverted")?;
                    let v = coerce_bool(v, Some(slot))?;
                    let v = coerce_approx(v, Some(slot))?;
                    let v = coerce_num(v, Some(slot))?;
                    let v = coerce_text(v, Some(slot))?;
                    let v = coerce_temporal(v, Some(slot))?;
                    if row.len() <= fid {
                        row.resize(fid + 1, Value::Null);
                    }
                    row[fid] = v;
                }
                self.fire(&w, relation, true, 2, Some(&before), Some(&mut row))?;
                self.constraints(rel, relation, &w, Some(&before), Some(&row))?;
                if recno >= NEW_RECORD {
                    // a record this request stored: it is stored as changed
                    self.change_row((recno - NEW_RECORD) as usize, Some(std::sync::Arc::new(row.clone())));
                } else {
                    self.conflict(rel, recno)?;
                    self.follow(rel, recno, Some(&row));
                    let kept = self.keep(&row)?;
                    self.changes.push(Change { relation: relation.clone(), recno: Some(recno), row: Some(kept.clone()), placed: None });
                    self.overlay_put(rel, recno, Some(kept));
                }
                self.forget_reads();
                self.fire(&w, relation, false, 2, Some(&before), Some(&mut row))?;
                self.referred_check(&w, &before, Some(&row))?;
                self.affected.modified += 1;
                self.merge_did(own, (0, 1, 0));
                self.give_back(relation, *new, &row, ret)?;
            }
            Stmt::Store { relation, context, sets, ret } => {
                // A store under an open cursor. The engine fetches a row at a
                // time, this executor has them all before the first: the
                // same unless a cursor around the store READS what it writes
                // (the relation named anywhere in its rse - or a function
                // called there, which may read anything).
                let direct = std::mem::take(&mut self.store_of_for);
                let named = format!("{:?}", relation);
                // (a MERGE's own loop has all its pairs: it never meets what
                // it stored - the engine's cursor is stable too, measured)
                let own = std::mem::take(&mut self.merge_write) as usize;
                let around = self.open_rses.len() - own;
                if self.cursor_relations.iter().any(|r| r == relation)
                    || self.open_rses[..around]
                        .iter()
                        .enumerate()
                        // (INSERT .. SELECT's own cursor does not meet what its
                        // store wrote: the engine reads it by the undo log)
                        .any(|(i, t)| {
                            self.readings[i].as_ref().is_some_and(|r| r.meets(&named))
                                || self.readings[i].is_none() && ((t.contains(named.as_str()) && !(direct && i + 1 == around)) || t.contains("Function("))
                        })
                {
                    return Err("a store under a cursor that reads the relation stored into - unconverted".into());
                }
                let w = self.writable(relation)?;
                if !w.plain_store {
                    return Err("a store into a relation with a DEFAULT that is not read - unconverted".into());
                }
                let rel = resolve_relation(self.file, self.page_size, relation)
                    .ok_or_else(|| format!("relation {} not found", relation))?;
                // StoreNode::store, req_evaluate: unless the store IS a
                // cursor's statement (INSERT .. SELECT) the counters clear,
                // then the write flag
                if direct {
                    self.affected.write = true;
                } else {
                    self.affected = Affected { write: true, ..Affected::default() };
                }
                let cols = relation_columns(self.file, self.page_size, relation);
                let mut row = vec![Value::Null; w.slots.len()];
                let mut assigned: Vec<usize> = Vec::new();
                let mut ready = self.ready.take().map(Vec::into_iter);
                for (e, field) in sets {
                    let v = match ready.as_mut().and_then(|r| r.next()) {
                        Some(v) => v,
                        None => self.as_begun(own != 0, |ex| ex.eval(e))?,
                    };
                    let fid = cols
                        .iter()
                        .find(|c| c.name == *field)
                        .map(|c| c.field_id as usize)
                        .ok_or_else(|| format!("field {} unknown", field))?;
                    let slot = w
                        .slots
                        .get(fid)
                        .and_then(|s| s.as_ref())
                        .ok_or("an assignment to a field of this type unconverted")?;
                    let v = coerce_bool(v, Some(slot))?;
                    let v = coerce_approx(v, Some(slot))?;
                    let v = coerce_num(v, Some(slot))?;
                    let v = coerce_text(v, Some(slot))?;
                    let v = coerce_temporal(v, Some(slot))?;
                    row[fid] = v;
                    assigned.push(fid);
                }
                // StoreNode::makeDefaults: a column the statement does not
                // assign takes its default (one it assigns NULL keeps NULL)
                // ...and an identity column the next value of its generator
                for (fid, generator) in w.identity.iter().filter(|d| !assigned.contains(&d.0)) {
                    let v = self.eval(&Expr::GenId(generator.clone(), None))?;
                    let slot = w.slots.get(*fid).and_then(|s| s.as_ref()).ok_or("an identity column of this type unconverted")?;
                    row[*fid] = coerce_num(v, Some(slot))?;
                }
                for (fid, e) in w.defaults.iter().filter(|d| !assigned.contains(&d.0)) {
                    let v = self.eval(e)?;
                    let slot = w
                        .slots
                        .get(*fid)
                        .and_then(|s| s.as_ref())
                        .ok_or("a default for a field of this type unconverted")?;
                    let v = coerce_bool(v, Some(slot))?;
                    let v = coerce_approx(v, Some(slot))?;
                    let v = coerce_num(v, Some(slot))?;
                    let v = coerce_text(v, Some(slot))?;
                    let v = coerce_temporal(v, Some(slot))?;
                    row[*fid] = v;
                }
                self.fire(&w, relation, true, 1, None, Some(&mut row))?;
                self.constraints(rel, relation, &w, None, Some(&row))?;
                let placed = self.place(rel, &row);
                let kept = self.keep(&row)?;
                match placed {
                    // it has a record number like any other: later reads find it there
                    Some(recno) => {
                        self.overlay_put(rel, recno, Some(kept.clone()));
                    }
                    None => {
                        if self.readings.iter().flatten().any(|r| r.rel == rel && !r.fixed) {
                            return Err("a store of no known place under a cursor over its relation unconverted".into());
                        }
                        self.stored.insert(rel);
                    }
                }
                self.changes.push(Change { relation: relation.clone(), recno: None, row: Some(kept), placed });
                self.wrote();
                self.forget_reads();
                self.fire(&w, relation, false, 1, None, Some(&mut row))?;
                self.affected.modified += 1;
                self.merge_did(own != 0, (1, 0, 0));
                self.give_back(relation, *context, &row, ret)?;
            }
            Stmt::Erase { relation, context, ret } => {
                let own = self.merge_write;
                let (rel, recno, before) = self.row_to_write(relation, *context)?;
                // (its blr has the assignments before the erase)
                self.give_back(relation, *context, &before, ret)?;
                self.affected.write = true;
                let w = self.writable(relation)?;
                self.fire(&w, relation, true, 3, Some(&before), None)?;
                self.constraints(rel, relation, &w, Some(&before), None)?;
                if recno >= NEW_RECORD {
                    // a record this request stored: it is not stored at all
                    self.change_row((recno - NEW_RECORD) as usize, None);
                } else {
                    self.conflict(rel, recno)?;
                    self.follow(rel, recno, None);
                    self.changes.push(Change { relation: relation.clone(), recno: Some(recno), row: None, placed: None });
                    self.overlay_put(rel, recno, None);
                }
                self.forget_reads();
                self.fire(&w, relation, false, 3, Some(&before), None)?;
                self.referred_check(&w, &before, None)?;
                self.affected.modified += 1;
                self.merge_did(own, (0, 0, 1));
            }
            Stmt::If(cond, then, els) => {
                let branch = self.merge_write;
                // a TRUE condition runs the then; FALSE or UNKNOWN (a NULL
                // condition) runs the else, as the engine does. A leave/
                // RETURN inside a branch sets self.leaving, which the
                // enclosing block/loop then observes.
                if self.as_begun(branch, |ex| ex.bool_eval(cond))? == Some(true) {
                    self.stmt(then)?;
                } else if let Some(e) = els {
                    self.stmt(e)?;
                }
            }
        }
        Ok(())
    }

    /// RETURNING: values over the record just written, as its triggers left it.
    fn give_back(&mut self, relation: &str, context: u8, row: &[Value], ret: &[(Expr, Target)]) -> Result<(), String> {
        if ret.is_empty() {
            return Ok(());
        }
        let depth = self.frames.len();
        self.frames.push(StreamFrame {
            context,
            relation: Some(std::sync::Arc::from(relation)),
            row: std::sync::Arc::new(row.to_vec()),
            recno: None,
            txn: None,
            slot_descs: None,
        });
        let mut done = Ok(());
        for (e, to) in ret {
            done = self.stmt(&Stmt::Assign(e.clone(), to.clone()));
            if done.is_err() {
                break;
            }
        }
        self.frames.truncate(depth);
        done
    }

    /// Fields referenced anywhere in a request scope, per context:
    /// the executor's csb_fields. The engine's optimizer collects the
    /// same map globally and each sort filters it to its own streams;
    /// this one is collected once per Stmt::For (a request scope) and
    /// each sort site filters it to its frames' contexts.
    /// Open the record source tower for an rse - the engine's own
    /// stacking: FullTableScan / NestedLoopJoin / AggregatedStream at
    /// the bottom, FilteredStream (the boolean), the DISTINCT project
    /// (sort-based unique, NULL equal to NULL), SortedStream,
    /// SkipRowsStream, FirstRowsStream. A BINDING is the set of
    /// stream frames one "row" of the source stands for - one frame
    /// for a scan, one per joined stream for a join.
    fn open_rse(&mut self, rse: &Rse) -> Result<Vec<Vec<StreamFrame>>, String> {
        if self.passes_nothing(rse)? {
            return self.finish_rse(rse, Vec::new());
        }
        if let Some(bindings) = self.open_first(rse)? {
            return self.finish_rows(rse, bindings);
        }
        let bindings = self.open_filtered(rse, rse.boolean.as_ref())?;
        self.finish_rse(rse, bindings)
    }

    /// Is the filter false before a row is read? The engine asks the
    /// conditions that read none of the rse's own streams once, ahead of the
    /// retrieval (PreFilteredStream), in their order: `WHERE 1 = 0` opens no
    /// table, `WHERE 1/0 = 1` raises over an empty one.
    fn passes_nothing(&mut self, rse: &Rse) -> Result<bool, String> {
        let mut over = Vec::new();
        conjuncts_of(rse.boolean.as_ref(), &mut over);
        if over.is_empty() {
            return Ok(false);
        }
        let outer: Vec<u8> = self.frames.iter().map(|f| f.context).collect();
        let mut fails = false;
        for c in over {
            if reads_only_placed(c, &outer) {
                let v = self.bool_eval(c)?;
                fails |= v != Some(true);
                // (an AND goes on after UNKNOWN, not after FALSE)
                if v == Some(false) {
                    break;
                }
            }
        }
        if let (true, Some(b)) = (fails, &rse.boolean) {
            // (not evaluated in the engine either)
            or_in_passed_by(b);
        }
        Ok(fails)
    }

    /// The rows of an rse's stream: all that can pass its filter, and of the
    /// others those no single relation tells - a join reads each of its
    /// relations under the conditions on it alone.
    fn open_filtered(&mut self, rse: &Rse, boolean: Option<&Bool>) -> Result<Vec<Vec<StreamFrame>>, String> {
        let mark = self.pushed.len();
        if !matches!(rse.stream, Stream::Relation { .. }) {
            let mut over = Vec::new();
            conjuncts_of(rse.boolean.as_ref(), &mut over);
            let outer: Vec<u8> = self.frames.iter().map(|f| f.context).collect();
            push_down(&rse.stream, &over, &outer, &mut self.pushed);
        }
        let bindings = self.open_stream(&rse.stream, boolean, &rse.plan_indices);
        self.pushed.truncate(mark);
        bindings
    }

    /// The ON over a row of an outer join that found no partner, the other
    /// side NULL: what stands beside the key raises there, as in the engine
    /// (`ON B.ID = A.K AND A.S > 0`, S not a number: measured).
    fn partnerless(&mut self, on: Option<&Bool>, binding: &[StreamFrame]) -> Result<(), String> {
        if let Some(cond @ Bool::And(..)) = on {
            self.with_binding(binding, |ex| ex.bool_eval(cond))?;
        }
        Ok(())
    }

    /// The condition pushed down to a relation, all of it as one.
    fn pushed_to(&self, context: u8) -> Option<Bool> {
        let mine = self.pushed.iter().filter(|(c, _)| *c == context).map(|(_, b)| b.clone());
        mine.reduce(|a, b| Bool::And(Box::new(a), Box::new(b)))
    }

    /// A relation's rows without those that fail what was pushed down to it.
    /// A row whose condition does not evaluate stays: the filter it came from
    /// decides, if the row gets that far.
    fn narrowed(&mut self, context: u8, mut rows: Vec<Vec<StreamFrame>>) -> Vec<Vec<StreamFrame>> {
        let Some(b) = self.pushed_to(context) else { return rows };
        rows.retain(|r| self.with_binding(r, |ex| ex.bool_eval(&b)).map_or(true, |v| v == Some(true)));
        rows
    }

    /// A join source that an index gives by what was pushed down to it.
    fn open_keyed(&mut self, src: &JoinSource, ranges: bool) -> Result<Option<Vec<Vec<StreamFrame>>>, String> {
        let JoinSource::Rel(js) = src else { return Ok(None) };
        if let Some(i) = self.opened.iter().position(|(c, _)| *c == js.context) {
            let (_, rows) = self.opened.swap_remove(i);
            return Ok(Some(self.narrowed(js.context, rows)));
        }
        let Some(b) = self.pushed_to(js.context) else { return Ok(None) };
        let Ok(Some(rows)) = self.keyed_scan_of(&js.name, js.context, Some(&b), ranges) else { return Ok(None) };
        let rows = rows.into_iter().map(relation_frame(js)).collect();
        Ok(Some(self.narrowed(js.context, rows)))
    }

    /// FIRST over the scan of one relation, with no sort or DISTINCT
    /// between: the relation is read until enough of its rows pass the
    /// filter, a few pages at a time and each time twice as many. The rows,
    /// filtered; None for any other rse.
    /// ...and over a join, the relation that drives it read so.
    fn open_first(&mut self, rse: &Rse) -> Result<Option<Vec<Vec<StreamFrame>>>, String> {
        if !(rse.project.is_empty() && rse.plan_indices.is_empty()) || rse.lock || rse.singular {
            return Ok(None);
        }
        // a derived table or a view that only filters: its filter first
        if let Stream::Derived(inner) = &rse.stream {
            let plain = inner.sort.is_empty() && inner.project.is_empty() && inner.plan_indices.is_empty();
            if !plain || inner.first.is_some() || inner.skip.is_some() || inner.lock || inner.singular || rse.first.is_none() {
                return Ok(None);
            }
            let boolean = match (inner.boolean.clone(), rse.boolean.clone()) {
                (Some(a), Some(b)) => Some(Bool::And(Box::new(a), Box::new(b))),
                (a, b) => a.or(b),
            };
            return self.copied(&Rse { stream: inner.stream.clone(), boolean, ..rse.clone() }, |ex, r| ex.open_first(r));
        }
        if !rse.sort.is_empty() {
            return self.open_in_order(rse, false);
        }
        if let Stream::Union { context, branches } = &rse.stream {
            let Some(asked) = self.rows_asked(rse) else { return Ok(None) };
            let mark = self.pushed.len();
            let mut over = Vec::new();
            conjuncts_of(rse.boolean.as_ref(), &mut over);
            let outer: Vec<u8> = self.frames.iter().map(|f| f.context).collect();
            push_down(&rse.stream, &over, &outer, &mut self.pushed);
            // (a condition that stays here says nothing of how many to ask for)
            let all = self.pushed.len() - mark == over.len();
            let rows = if all { self.open_union(*context, branches, Some(asked)).map(Some) } else { Ok(None) };
            self.pushed.truncate(mark);
            let Some((rows, whole)) = rows? else { return Ok(None) };
            let kept = self.filter_rows(rse, rows, asked)?;
            return Ok((whole || kept.len() >= asked).then_some(kept));
        }
        let Some((name, context)) = driving_relation(&rse.stream) else { return Ok(None) };
        let Some(asked) = self.rows_asked(rse) else { return Ok(None) };
        match resolve_relation(self.file, self.page_size, name) {
            Some(rel) if !self.overlay.contains_key(&rel) && !self.stored.contains(&rel) => {}
            _ => return Ok(None),
        }
        if !matches!(rse.stream, Stream::Relation { .. }) {
            if self.part.is_some() {
                return Ok(None);
            }
            let mut kept = Vec::new();
            let mut pages = 0..4usize;
            while kept.len() < asked {
                self.part = Some(DrivenPart { context: *context, pages: pages.clone(), more: false, scanned: false });
                let mut part = None;
                let walk = self.join_walk(rse);
                if !matches!(walk, Ok(None)) {
                    part = self.part.take();
                }
                match walk? {
                    Some(mut w) => {
                        while kept.len() < asked && w.next(self)? {
                            kept.push(w.placed(self));
                        }
                        w.leave(self);
                    }
                    None => {
                        let bindings = self.open_filtered(rse, None);
                        part = self.part.take();
                        kept.extend(self.filter_rows(rse, bindings?, asked - kept.len())?);
                    }
                }
                match part {
                    Some(p) if p.more && kept.len() < asked => {
                        // (another side has no index to be read by: each
                        // part would scan it again)
                        if p.scanned {
                            return Ok(None);
                        }
                    }
                    _ => break,
                }
                pages = pages.end..pages.end * 5;
            }
            return Ok(Some(kept));
        }
        let frame = relation_frame_of(name, *context);
        if let Some(rows) = self.keyed_scan(name, *context, rse.boolean.as_ref())? {
            let bindings = rows.into_iter().map(frame).collect();
            return self.filter_rows(rse, bindings, asked).map(Some);
        }
        let wanted = self.wanted(*context, name);
        let mut kept = Vec::new();
        let (mut from, mut pages) = (0usize, 4usize);
        let mut more = true;
        while more && kept.len() < asked {
            let part = self.scan_relation_pages(name, wanted.as_deref().map(|v| v.as_slice()), from..from + pages, None)?;
            more = part.1;
            let bindings = part.0.into_iter().map(&frame).collect();
            kept.extend(self.filter_rows(rse, bindings, asked - kept.len())?);
            from += pages;
            pages *= 2;
        }
        Ok(Some(kept))
    }

    /// FIRST n .. ORDER BY a column with an index in that order: the index is
    /// walked from its first entry until n rows have passed (the engine's
    /// navigation). Only where the order leaves no doubt: rows of equal keys
    /// among them, or too many read for the few that pass, and the sort
    /// decides as before.
    /// `any`: the rows of a value are asked for, and which of those of equal
    /// keys does not matter (a MIN's, a MAX's).
    fn open_in_order(&mut self, rse: &Rse, any: bool) -> Result<Option<Vec<Vec<StreamFrame>>>, String> {
        use fire_crab_ods::btw;
        use fire_crab_ods::format::dtype;
        const MOST: usize = 5000;
        let (Stream::Relation { name, context }, [key]) = (&rse.stream, &rse.sort[..]) else { return Ok(None) };
        let Expr::Field(c, field) = &key.expr else { return Ok(None) };
        if c != context || key.nulls.is_some() || self.pushed_to(*context).is_some() || self.opened.iter().any(|(c, _)| c == context) {
            return Ok(None);
        }
        let Some(asked) = self.rows_asked(rse).filter(|n| *n < MOST) else { return Ok(None) };
        let Some(table) = self.table(name) else { return Ok(None) };
        let rel = table.rel;
        if self.overlay.contains_key(&rel) || self.stored.contains(&rel) {
            return Ok(None);
        }
        let Some(fid) = table.fids.get(field.trim_end()).copied() else { return Ok(None) };
        let Some(scale) = table.descs.get(fid).filter(|d| matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64)).map(|d| d.scale) else {
            return Ok(None);
        };
        // (a condition another index serves finds its rows faster)
        match self.served(&table, *context, rse.boolean.as_ref()) {
            Served::No => {}
            Served::By(by) => {
                let mut w = FieldWalker::default();
                by.iter().for_each(|b| w.boolean(b));
                if w.exact.values().flatten().any(|f| f.trim_end() != field.trim_end()) {
                    return Ok(None);
                }
            }
            Served::Unknown => return Ok(None),
        }
        let Some(irt) = fire_crab_ods::btr::find_index_root(self.file, self.page_size, rel) else { return Ok(None) };
        let tips = self.tip_chain()?;
        // an index of the other direction is read from its end - with no
        // condition, whose error over a row the engine's sort would read
        // first, and no record in limbo, where that would stop
        let turn = rse.boolean.is_none() && !tips.any_limbo();
        let mut found = Vec::new();
        for e in irt.live_entries().filter(|e| e.key_count == 1 && !e.is_dropping(Some(&tips))) {
            let Some((segs, flags)) = btw::index_segments(self.file, self.page_size, rel, e.id, 1) else { continue };
            let plain = flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) == 0;
            let desc = flags & btw::IRT_DESCENDING != 0;
            if plain && segs.first().is_some_and(|s| s.0 as usize == fid) && (desc == key.desc || turn) {
                found.push((desc != key.desc, e.id, segs[0].1, flags & btw::IRT_UNIQUE != 0));
            }
        }
        let Some((back, id, itype, unique)) = found.into_iter().min_by_key(|f| f.0) else { return Ok(None) };
        let desc = key.desc != back;
        let key_of = |v: &Value| btw::build_index_key(&[btw::KeySeg { itype, value: v, scale, charset: 0 }], desc, unique).map(|k| k.0);
        // where the walk may begin: at the condition's own bound, if it has
        // one on this side (`ID > :LAST ORDER BY ID`)
        let mut lo: Option<Vec<u8>> = None;
        let mut over = Vec::new();
        conjuncts_of(rse.boolean.as_ref(), &mut over);
        for b in over {
            let Bool::Cmp(op, x, y) = b else { continue };
            let is_key = |e: &Expr| matches!(e, Expr::Field(c, f) if c == context && f.trim_end() == field.trim_end());
            let plain = |e: &Expr| matches!(e, Expr::Literal(_) | Expr::Parameter(..) | Expr::Variable(_));
            let above = matches!(*op, blr::GTR | blr::GEQ);
            let below = matches!(*op, blr::LSS | blr::LEQ);
            let value = if is_key(x) && plain(y) && if key.desc { below } else { above } {
                y
            } else if is_key(y) && plain(x) && if key.desc { above } else { below } {
                x
            } else {
                continue;
            };
            let v = self.eval(value)?;
            let Some((raw, sc)) = num_parts(&v) else { continue };
            let Some(at) = exe_rescale(raw, sc, scale).filter(|r| exe_rescale(*r, scale, sc) == Some(raw)) else { continue };
            lo = key_of(&mk_num(at, scale)).or(lo);
        }
        let wanted = self.wanted(*context, name);
        let frame = relation_frame_of(name, *context);
        let mut kept: Vec<Vec<StreamFrame>> = Vec::new();
        let mut last: Option<(Vec<u8>, u64)> = None;
        let (mut read, mut batch) = (0usize, asked + 16);
        // (one more than asked for: is it of the last one's key?)
        while kept.len() < asked + usize::from(!any) {
            let mut entries: Vec<(Vec<u8>, u64)> = Vec::new();
            let from = last.as_ref().map(|l| &l.0[..]).or(lo.as_deref()).map(|k| (k, true));
            let mut waiting = last.is_some();
            let mut passed = 0;
            let entry = |k: &[u8], n: u64| {
                if back {
                    // (from the end again, past those read)
                    passed += 1;
                    if passed <= read {
                        return true;
                    }
                } else if waiting {
                    // (of the last batch's last key: those behind it)
                    let l = last.as_ref().expect("the last entry");
                    if k == &l.0[..] && n <= l.1 {
                        return true;
                    }
                    waiting = false;
                }
                // (a key changed and changed back is there twice)
                if back || entries.last().is_none_or(|e| e.1 != n || e.0 != k) {
                    entries.push((k.to_vec(), n));
                }
                entries.len() < batch
            };
            let walked = match back {
                false => fire_crab_ods::btr::for_each_in_range(self.file, self.page_size, rel, id, from, None, desc, entry),
                true => fire_crab_ods::btr::for_each_from_end(self.file, self.page_size, rel, id, entry),
            };
            if walked.is_none() {
                return Ok(None);
            }
            let Some(end) = entries.last().cloned() else { break };
            read += entries.len();
            if read > MOST * 2 {
                return Ok(None);
            }
            let found = self.fetch_by_recno(rel, &table.formats, entries.iter().map(|e| e.1).collect(), wanted.as_deref().map(|v| v.as_slice()))?;
            let mut rows = Vec::new();
            for (k, n) in &entries {
                let Ok(i) = found.binary_search_by_key(n, |h| h.recno) else { continue };
                let v = found[i].row.get(fid).unwrap_or(&Value::Null);
                if any && matches!(v, Value::Null) {
                    continue;
                }
                match key_of(v) {
                    // an entry of an older version is not the row's place
                    Some(now) if now != *k => {}
                    Some(_) => rows.push(frame(RowHit { row: found[i].row.clone(), recno: *n, txn: found[i].txn })),
                    None => return Ok(None),
                }
            }
            kept.extend(self.filter_rows(rse, rows, asked + 1 - kept.len())?);
            last = Some(end);
            batch *= 4;
        }
        let of = |b: &Vec<StreamFrame>| b[0].row.get(fid).cloned();
        if !any && kept.windows(2).any(|w| of(&w[0]) == of(&w[1])) {
            return Ok(None);
        }
        kept.truncate(asked);
        Ok(Some(kept))
    }

    /// FilteredStream - over an aggregate this is HAVING - until `asked`
    /// rows have passed.
    fn filter_rows(&mut self, rse: &Rse, mut bindings: Vec<Vec<StreamFrame>>, asked: usize) -> Result<Vec<Vec<StreamFrame>>, String> {
        let Some(b) = &rse.boolean else {
            bindings.truncate(asked);
            return Ok(bindings);
        };
        let mut kept = Vec::new();
        for binding in bindings {
            if kept.len() == asked {
                break;
            }
            if self.with_binding(&binding, |ex| ex.bool_eval(b))? == Some(true) {
                kept.push(binding);
            }
        }
        Ok(kept)
    }

    /// The rows of a STREAM alone - no filter, sort, limit or projection.
    /// `boolean` is only what an index retrieval may read its key from
    /// (the filter itself is [Exec::finish_rse]'s). Taking the stream by
    /// reference is what lets a caller open one WITHOUT building a
    /// temporary [Rse] around a clone of it - a deep copy of the tree for
    /// every outer row, and nodes whose addresses mean nothing.
    fn open_stream(
        &mut self,
        stream: &Stream,
        boolean: Option<&Bool>,
        plan_indices: &[String],
    ) -> Result<Vec<Vec<StreamFrame>>, String> {
        let bindings: Vec<Vec<StreamFrame>> = match stream {
            Stream::Relation { context, .. } if self.opened.iter().any(|(c, _)| c == context) => {
                let i = self.opened.iter().position(|(c, _)| c == context).unwrap_or(0);
                self.opened.swap_remove(i).1
            }
            Stream::Relation { name, context } => {
                let pushed = self.pushed_to(*context);
                let both = match (boolean, &pushed) {
                    (Some(a), Some(b)) => Some(Bool::And(Box::new(a.clone()), Box::new(b.clone()))),
                    _ => None,
                };
                let rows = if plan_indices.is_empty() {
                    match self.keyed_scan(name, *context, both.as_ref().or(boolean).or(pushed.as_ref()))? {
                        Some(rows) => rows,
                        None => {
                            let w = self.wanted(*context, name);
                            self.scan_relation_wanted(name, w.as_deref().map(|v| v.as_slice()))?
                        }
                    }
                } else {
                    // PLAN (T INDEX (...)): the BitmapTableScan -
                    // the B-tree walk yields record numbers, the
                    // records fetch by number, visibility decided on
                    // the record itself (the index only says where
                    // records MIGHT be)
                    self.scan_relation_bitmap(name, plan_indices)?
                };
                let rows = rows.into_iter().map(relation_frame_of(name, *context)).collect();
                self.narrowed(*context, rows)
            }
            Stream::Aggregate(agg) => {
                let (rows, descs) = self.open_aggregate(agg)?;
                let descs = descs.map(std::sync::Arc::new);
                rows.into_iter()
                    .map(|row| {
                        vec![StreamFrame {
                            context: agg.context,
                            relation: None,
                            row: std::sync::Arc::new(row),
                            recno: None,
                            txn: None,
                            slot_descs: descs.clone(),
                        }]
                    })
                    .collect()
            }
            Stream::Join { streams, kind, on } if streams.iter().any(|s| lateral(s, streams)) => {
                self.open_lateral(streams, *kind, on.as_ref())?
            }
            Stream::Join { streams, kind, on } => {
                match kind {
                    JoinKind::Inner => {
                        // NestedLoopJoin over SOURCES - each a
                        // relation or a nested join whose bindings
                        // splice in whole (chains left-nest)
                        let mut acc: Vec<Vec<StreamFrame>> = vec![Vec::new()];
                        let mut ready = Vec::new();
                        if let [a, b, ..] = connected(streams, on.as_ref())[..] {
                            let (a, b) = self.open_sides(a, b, on.as_ref(), (true, true))?;
                            ready = vec![b, a];
                        }
                        // the ON is one equality of numbers, which the hash
                        // has decided for every pair it gives
                        let mut decided = false;
                        for src in connected(streams, on.as_ref()) {
                            let side = match ready.pop() {
                                Some(side) => side,
                                None if acc.is_empty() => Vec::new(),
                                None => match self.open_by_keys(src, on.as_ref(), &acc)? {
                                    Some(side) => side,
                                    None => self.open_within_by_keys(src, on.as_ref(), &acc)?,
                                },
                            };
                            // AN EQUALITY CONJUNCT ACROSS THE STEP hashes the
                            // new side by its key and probes it per
                            // accumulated binding - only CANDIDATE pairs are
                            // built, and the full ON still decides each one
                            // below (the cross product of two 600-row sides
                            // took over a minute: fetchdup under the switch)
                            let acc_ctx: Vec<u8> = acc.first().map(|b| b.iter().map(|f| f.context).collect()).unwrap_or_default();
                            let side_ctx: Vec<u8> = side.first().map(|b| b.iter().map(|f| f.context).collect()).unwrap_or_default();
                            let probe = on.as_ref().and_then(|b| equi_key(b, &acc_ctx, &side_ctx));
                            let mut next = Vec::new();
                            match probe {
                                Some((left_key, right_key)) if !acc_ctx.is_empty() => {
                                    let mut table = KeyRows::default();
                                    let mut hashable = true;
                                    for (i, sb) in side.iter().enumerate() {
                                        match self.key_in(sb, &right_key)? {
                                            Some(Some(k)) => table.push(k, i),
                                            Some(None) => {} // NULL: never equal
                                            None => { hashable = false; break }
                                        }
                                    }
                                    // the KINDS the new side's keys hold: a key of
                                    // another kind is no equality but an
                                    // unorderable pair, which the nested loop
                                    // turns into a failed run - so it falls back
                                    let kinds: std::collections::HashSet<char> =
                                        table.keys().map(|k| k.kind()).collect();
                                    // every key first: past this no pair falls back
                                    let mut keys = Vec::with_capacity(if hashable { acc.len() } else { 0 });
                                    if hashable {
                                        for b in &acc {
                                            match self.key_in(b, &left_key)? {
                                                Some(Some(k)) if !kinds.is_empty() && !kinds.contains(&k.kind()) => {
                                                    hashable = false;
                                                    break;
                                                }
                                                Some(k) => keys.push(k),
                                                None => {
                                                    hashable = false;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                    if hashable {
                                        for (mut b, k) in std::mem::take(&mut acc).into_iter().zip(keys) {
                                            let Some(k) = k else { continue };
                                            let mut rows = table.rows(&k);
                                            let Some(mut i) = rows.next() else { continue };
                                            // (the last pair takes the binding itself)
                                            for j in rows {
                                                next.push(joined(&b, &side[i]));
                                                join_budget(next.len())?;
                                                i = j;
                                            }
                                            b.extend_from_slice(&side[i]);
                                            next.push(b);
                                            join_budget(next.len())?;
                                        }
                                    }
                                    decided = hashable
                                        && streams.len() == 2
                                        && matches!(on, Some(Bool::Cmp(..)))
                                        && kinds.iter().all(|k| *k == 'n');
                                    if !hashable {
                                        next.clear();
                                        for b in &acc {
                                            for sb in &side {
                                                next.push(joined(b, sb));
                                                join_budget(next.len())?;
                                            }
                                        }
                                    }
                                }
                                // (the first side: its rows are the bindings)
                                _ if acc.len() == 1 && acc[0].is_empty() => {
                                    join_budget(side.len())?;
                                    next = side;
                                }
                                _ => {
                                    for b in &acc {
                                        for sb in &side {
                                            next.push(joined(b, sb));
                                            join_budget(next.len())?;
                                        }
                                    }
                                }
                            }
                            acc = next;
                        }
                        match on {
                            None => acc,
                            Some(_) if decided => acc,
                            Some(b) => {
                                let mut kept = Vec::new();
                                for binding in acc {
                                    if self
                                        .with_binding(&binding, |ex| ex.bool_eval(b))?
                                        == Some(true)
                                    {
                                        kept.push(binding);
                                    }
                                }
                                kept
                            }
                        }
                    }
                    // outer joins: preserved-side bindings with no ON
                    // match emit once, the other side's frames EMPTY
                    // rows - every field of them reads NULL
                    // A RIGHT join is driven by its PRESERVED side: right rows
                    // in their storage order, each one's matches in the left
                    // side's order, an unmatched one padded IN ITS POSITION
                    // (jointypes: the left-driven emission put RID 10 first)
                    JoinKind::Right => {
                        let (side_a, side_b) = self.open_sides(&streams[0], &streams[1], on.as_ref(), (true, false))?;
                        let pad_a = padding_frames(&streams[0]);
                        let mut out = Vec::new();
                        // the preserved side drives, the left side is hashed
                        let probe = self.outer_probe(on.as_ref(), &side_a, &side_b, true)?;
                        let all = side_a.len();
                        for bb in &side_b {
                            let mut hit = false;
                            let cand = match &probe {
                                Some(p) => self.probe_candidates(p, bb, all)?,
                                None => Candidates::All(0..all),
                            };
                            for ai in cand {
                                let ba = &side_a[ai];
                                let binding = joined(ba, bb);
                                let keep = match on {
                                    None => Some(true),
                                    Some(cond) => self.with_binding(&binding, |ex| ex.bool_eval(cond))?,
                                };
                                if keep == Some(true) {
                                    hit = true;
                                    out.push(binding);
                                }
                            }
                            if !hit {
                                let mut binding = pad_a.clone();
                                binding.extend(bb.iter().cloned());
                                self.partnerless(on.as_ref(), &binding)?;
                                out.push(binding);
                            }
                        }
                        out
                    }
                    JoinKind::Left | JoinKind::Full => {
                        let left = matches!(kind, JoinKind::Left);
                        let (side_a, side_b) = self.open_sides(&streams[0], &streams[1], on.as_ref(), (false, left))?;
                        let pad_a = padding_frames(&streams[0]);
                        let pad_b = padding_frames(&streams[1]);
                        let mut out = Vec::new();
                        let mut b_matched = vec![false; side_b.len()];
                        // AN EQUALITY CONJUNCT ACROSS THE STEP hashes the
                        // right side, as the inner arm above does: each
                        // left binding then meets its bucket, not the side
                        // (`T A LEFT JOIN U B ON A.K = B.ID AND B.ID < 50`,
                        // 20000 x 2000 rows: 15 s, the engine's 6 ms -
                        // measured 2026-12-13). The whole ON still decides
                        // every candidate pair.
                        let probe = self.outer_probe(on.as_ref(), &side_a, &side_b, false)?;
                        let all = side_b.len();
                        for ba in &side_a {
                            let mut hit = false;
                            let cand = match &probe {
                                Some(p) => self.probe_candidates(p, ba, all)?,
                                None => Candidates::All(0..all),
                            };
                            for bi in cand {
                                let bb = &side_b[bi];
                                let binding = joined(ba, bb);
                                let keep = match on {
                                    None => Some(true),
                                    Some(cond) => self
                                        .with_binding(&binding, |ex| ex.bool_eval(cond))?,
                                };
                                if keep == Some(true) {
                                    hit = true;
                                    b_matched[bi] = true;
                                    out.push(binding);
                                }
                            }
                            if !hit && matches!(kind, JoinKind::Left | JoinKind::Full) {
                                let mut binding = ba.clone();
                                binding.extend(pad_b.iter().cloned());
                                self.partnerless(on.as_ref(), &binding)?;
                                out.push(binding);
                            }
                        }
                        if matches!(kind, JoinKind::Right | JoinKind::Full) {
                            for (bi, bb) in side_b.iter().enumerate() {
                                if !b_matched[bi] {
                                    let mut binding = pad_a.clone();
                                    binding.extend(bb.iter().cloned());
                                    out.push(binding);
                                }
                            }
                        }
                        out
                    }
                }
            }
            Stream::Derived(inner) => self.open_rse(inner)?,
            Stream::Window { source, windows } => self.open_window(source, windows)?,
            Stream::Recurse {
                context,
                anchor,
                anchor_map,
                rec_boolean,
                rec_map,
                rec_first,
                rec_skip,
            } => {
                // the recursion's fixpoint: the anchor branch seeds
                // the output, then the recursive branch runs over
                // EACH produced row (bound at the recursion's own
                // context - the branch has no stream of its own) and
                // its results feed the next wave, breadth-first,
                // until a wave yields nothing
                let width = anchor_map
                    .iter()
                    .chain(rec_map.iter())
                    .map(|(sl, _)| *sl as usize + 1)
                    .max()
                    .unwrap_or(0);
                let mut out: Vec<Vec<StreamFrame>> = Vec::new();
                let mut wave: Vec<Vec<Value>> = Vec::new();
                let anchor_bindings = self.open_rse(anchor)?;
                // the recursion's output descriptors come from the
                // anchor map (the recursive map agrees by construction)
                let rec_descs: Option<Vec<SlotDesc>> = (|| {
                    let frames = anchor_bindings.first()?;
                    let mut stamped = vec![
                        SlotDesc {
                            dtype: fire_crab_ods::format::dtype::LONG,
                            len: 4,
                            charset: 0,
                            coll: 0
                        };
                        width
                    ];
                    for (slot, e) in anchor_map {
                        stamped[*slot as usize] = expr_desc(
                            self.file,
                            self.page_size,
                            &self.msg_slots,
                            &self.var_slots,
                            frames,
                            e,
                        )?;
                    }
                    Some(stamped)
                })();
                for binding in anchor_bindings {
                    let row = self.with_binding(&binding, |ex| {
                        let mut row = vec![Value::Null; width];
                        for (slot, e) in anchor_map {
                            row[*slot as usize] = ex.eval(e)?;
                        }
                        Ok(row)
                    })?;
                    wave.push(row);
                }
                // the engine caps recursion depth (1024 - RecursiveStream
                // in recsrc/); a runaway is an ERROR, never a hang
                let mut depth = 0usize;
                while !wave.is_empty() {
                    for row in &wave {
                        out.push(vec![StreamFrame {
                            context: *context,
                            relation: None,
                            row: std::sync::Arc::new(row.clone()),
                            recno: None,
                            txn: None,
                            slot_descs: rec_descs.clone().map(std::sync::Arc::new),
                        }]);
                    }
                    depth += 1;
                    if depth > 1024 {
                        return Err("too many recursion levels".into());
                    }
                    let mut next = Vec::new();
                    for row in wave {
                        let frame = vec![StreamFrame {
                            context: *context,
                            relation: None,
                            row: std::sync::Arc::new(row),
                            recno: None,
                            txn: None,
                            slot_descs: rec_descs.clone().map(std::sync::Arc::new),
                        }];
                        let keep = match rec_boolean {
                            None => Some(true),
                            Some(b) => self.with_binding(&frame, |ex| ex.bool_eval(b))?,
                        };
                        if keep != Some(true) {
                            continue;
                        }
                        let produced = self.with_binding(&frame, |ex| {
                            let mut r = vec![Value::Null; width];
                            for (slot, e) in rec_map {
                                r[*slot as usize] = ex.eval(e)?;
                            }
                            Ok(r)
                        })?;
                        next.push(produced);
                    }
                    // the member's own SkipRowsStream, then
                    // FirstRowsStream - per wave, like the engine's
                    // per-iteration member rse (slice 47)
                    if let Some(e) = rec_skip {
                        let n = self.eval_count(e)?;
                        next = next.into_iter().skip(n).collect();
                    }
                    if let Some(e) = rec_first {
                        let n = self.eval_count(e)?;
                        next.truncate(n);
                    }
                    wave = next;
                }
                out
            }
            Stream::Procedure { name, context, args } => {
                let rows = self.rows_of_procedure(name, args)?;
                let (file, ps) = (self.file, self.page_size);
                let called = called_routine(file, ps, true, name)?;
                rows.iter()
                    .map(|row| {
                        vec![StreamFrame {
                            context: *context,
                            relation: None,
                            row: row.clone(),
                            recno: None,
                            txn: None,
                            slot_descs: Some(called.descs.clone()),
                        }]
                    })
                    .collect()
            }
            Stream::Series { context, args, wide, scale } => {
                let mut at = [None; 3];
                for (n, a) in at.iter_mut().zip(args.iter()) {
                    *n = series_number(&self.eval(a)?, *scale)?;
                }
                let dtype = if *wide { fire_crab_ods::format::dtype::INT128 } else { fire_crab_ods::format::dtype::INT64 };
                let descs = std::sync::Arc::new(vec![SlotDesc { dtype, len: if *wide { 16 } else { 8 }, charset: 0, coll: 0 }]);
                series_numbers(at)?
                    .into_iter()
                    .map(|n| {
                        let v = match (*wide, *scale) {
                            (true, sc) => Value::Int128(n, sc),
                            (false, 0) => Value::Int(i64::try_from(n).map_err(|_| "integer overflow")?),
                            (false, sc) => Value::Scaled(i64::try_from(n).map_err(|_| "integer overflow")?, sc),
                        };
                        Ok(vec![StreamFrame {
                            context: *context,
                            relation: None,
                            row: std::sync::Arc::new(vec![v]),
                            recno: None,
                            txn: None,
                            slot_descs: Some(descs.clone()),
                        }])
                    })
                    .collect::<Result<_, String>>()?
            }
            Stream::Union { context, branches } => {
                self.open_union(*context, branches, None)?.0
            }
        };
        Ok(bindings)
    }

    /// The rows of a UNION's branches, one after another, under what was
    /// pushed down to it; with `asked`, no more branches - and of a branch no
    /// more rows - than give so many. And whether those are all there are.
    fn open_union(
        &mut self,
        context: u8,
        branches: &[(Rse, Vec<(u16, Expr)>)],
        asked: Option<usize>,
    ) -> Result<(Vec<Vec<StreamFrame>>, bool), String> {
        // branches concatenate in order; each row is the
        // branch map's slot values on the union's context.
        // The per-slot descriptors unify across branches
        // (the engine's union output desc); an underivable
        // slot stamps None and a sort over ties declines.
        let mut opened: Vec<(Vec<Vec<StreamFrame>>, Vec<(u16, Expr)>)> = Vec::new();
        // (a branch no row comes of has its say in the types: NULLs
        // stand for its rows)
        let blank: Vec<Option<Vec<StreamFrame>>> = branches.iter().map(|(r, _)| null_frames(&r.stream)).collect();
        let conds: Vec<Bool> = self.pushed.iter().filter(|(c, _)| *c == context).map(|(_, b)| b.clone()).collect();
        let same = |ex: &Self, slot: u16| -> bool {
            let mut one: Option<SlotDesc> = None;
            branches.iter().zip(&blank).all(|((_, map), frames)| {
                let (Some(frames), Some((_, e @ (Expr::Field(..) | Expr::Literal(Value::Int(_)))))) = (frames, map.iter().find(|(s, _)| *s == slot)) else { return false };
                let Some(d) = expr_desc(ex.file, ex.page_size, &ex.msg_slots, &ex.var_slots, frames, e) else { return false };
                let first = one.get_or_insert(d);
                (first.dtype, first.charset, first.coll) == (d.dtype, d.charset, d.coll)
            })
        };
        let conds: Vec<&Bool> = conds.iter().filter(|b| {
            let mut slots = Vec::new();
            over_slots(b, context, &mut slots).is_some() && slots.iter().all(|s| same(self, *s))
        }).collect();
        let mut found = 0;
        let mut whole = true;
        for (rse, map) in branches {
            if asked.is_some_and(|n| found >= n) {
                whole = false;
                opened.push((Vec::new(), map.clone()));
                continue;
            }
            let plain = rse.first.is_none() && rse.skip.is_none();
            let limit = asked.filter(|_| plain && rse.project.is_empty() && rse.sort.is_empty()).map(|n| n - found);
            let rows = if limit.is_none() && (conds.is_empty() || !plain) {
                self.open_rse(rse)?
            } else {
                let mine = conds.iter().filter_map(|b| on_branch(b, context, map));
                let boolean = rse.boolean.clone().into_iter().chain(mine).reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
                let first = match limit {
                    Some(n) => Some(Expr::Literal(Value::Int(n as i64))),
                    None => rse.first.clone(),
                };
                self.copied(&Rse { boolean, first, ..rse.clone() }, |ex, r| ex.open_rse(r))?
            };
            found += rows.len();
            whole &= limit.is_none_or(|n| rows.len() < n);
            opened.push((rows, map.clone()));
        }
        let width = opened
            .iter()
            .flat_map(|(_, m)| m.iter().map(|(sl, _)| *sl as usize + 1))
            .max()
            .unwrap_or(0);
        let union_descs: Option<Vec<SlotDesc>> = (|| {
            let mut acc: Vec<Option<SlotDesc>> = vec![None; width];
            for ((bindings, map), blank) in opened.iter().zip(&blank) {
                let Some(frames) = bindings.first().or(blank.as_ref()) else { continue };
                for (slot, e) in map {
                    let d = expr_desc(
                        self.file,
                        self.page_size,
                        &self.msg_slots,
                        &self.var_slots,
                        frames,
                        e,
                    )?;
                    let entry = &mut acc[*slot as usize];
                    *entry = match entry.take() {
                        Some(a) => Some(unify_descs(&a, &d)?),
                        None => Some(d),
                    };
                }
            }
            let mut stamped = Vec::with_capacity(width);
            for e in acc {
                // a slot no branch maps: the engine's union
                // output still types it - LONG here
                stamped.push(e.unwrap_or(SlotDesc {
                    dtype: fire_crab_ods::format::dtype::LONG,
                    len: 4,
                    charset: 0,
                    coll: 0,
                }));
            }
            Some(stamped)
        })();
        let mut out = Vec::new();
        for (bindings, map) in &opened {
            for binding in bindings {
                let row = self.with_binding(binding, |ex| {
                    let mut row = vec![Value::Null; width];
                    for (slot, e) in map {
                        row[*slot as usize] = ex.eval(e)?;
                    }
                    Ok(row)
                })?;
                out.push(vec![StreamFrame {
                    context,
                    relation: None,
                    row: std::sync::Arc::new(row),
                    recno: None,
                    txn: None,
                    slot_descs: union_descs.clone().map(std::sync::Arc::new),
                }]);
            }
        }
        Ok((out, whole))
    }

    /// What an [Rse] does to its stream's rows: filter, DISTINCT, sort,
    /// FIRST/SKIP.
    fn finish_rse(&mut self, rse: &Rse, bindings: Vec<Vec<StreamFrame>>) -> Result<Vec<Vec<StreamFrame>>, String> {
        let bindings = self.filter_rows(rse, bindings, usize::MAX)?;
        self.finish_rows(rse, bindings)
    }

    /// ...what an rse does with the rows that passed its filter.
    fn finish_rows(&mut self, rse: &Rse, mut bindings: Vec<Vec<StreamFrame>>) -> Result<Vec<Vec<StreamFrame>>, String> {
        // the DISTINCT project: sort-based unique on the projected
        // values, NULL grouping with NULL (set semantics). Of equal keys
        // the engine keeps the LAST row in record order (collkey: PAD
        // SPACE-equal 'abc' and 'abc ' survive as the one fed last) - the
        // rows go in reversed so the stable sort puts the last first and
        // the dedup, which keeps the first of a run, keeps it
        if !rse.project.is_empty() {
            let mut keyed: Vec<(Vec<Value>, Vec<StreamFrame>)> = Vec::new();
            for binding in bindings.into_iter().rev() {
                let keys = self.with_binding(&binding, |ex| {
                    rse.project.iter().map(|e| ex.eval_key(e)).collect::<Result<Vec<_>, _>>()
                })?;
                // DISTINCT over a WITH TIME ZONE key: which of equal instants
                // survives is the engine's unstable artifact, as for GROUP BY
                if keys.iter().any(|k| matches!(k, Value::TimeTz(..) | Value::TimestampTz(..))) {
                    return Err("DISTINCT over a WITH TIME ZONE key unconverted".into());
                }
                keyed.push((keys, binding));
            }
            keyed.sort_by(|(a, _), (b, _)| {
                for (x, y) in a.iter().zip(b) {
                    let o = null_aware_cmp(x, y, false);
                    if o != std::cmp::Ordering::Equal {
                        return o;
                    }
                }
                std::cmp::Ordering::Equal
            });
            // a DECFLOAT anywhere in the keys dedups by the dedup law
            // (cohorts and quiet-NaN payloads merge) and keeps the
            // TOTAL-GREATEST row of each run - the engine's
            // representative (1.500 over 1.5, NaN456 over NaN123),
            // decided by the first DECFLOAT column that distinguishes
            // the rows. A double in the same column as one refuses
            // (the coercion renders - the interpreter's shape).
            let width = keyed.first().map(|(k, _)| k.len()).unwrap_or(0);
            for i in 0..width {
                let has_dec = keyed.iter().any(|(k, _)| dec_of(&k[i]).is_some());
                let has_approx = keyed.iter().any(|(k, _)| {
                    matches!(k[i], Value::Double(_) | Value::Float(_))
                });
                if has_dec && has_approx {
                    return Err("DISTINCT over mixed decimal operands unconverted".into());
                }
            }
            let has_decfloat =
                keyed.iter().any(|(k, _)| k.iter().any(|v| dec_of(v).is_some()));
            if has_decfloat {
                let mut kept: Vec<(Vec<Value>, Vec<StreamFrame>)> = Vec::new();
                for (keys, binding) in keyed {
                    if let Some((lk, _)) = kept.last() {
                        if distinct_keys_eq(lk, &keys) {
                            if distinct_row_greater(&keys, lk) {
                                *kept.last_mut().unwrap() = (keys, binding);
                            }
                            continue;
                        }
                    }
                    kept.push((keys, binding));
                }
                bindings = kept.into_iter().map(|(_, b)| b).collect();
            } else {
                keyed.dedup_by(|(a, _), (b, _)| {
                    a.iter().zip(b.iter()).all(|(x, y)| group_eq(x, y))
                });
                bindings = keyed.into_iter().map(|(_, b)| b).collect();
            }
        }
        // SortedStream
        if !rse.sort.is_empty() {
            let dirs: Vec<(bool, Option<bool>)> = rse.sort.iter().map(|k| (k.desc, k.nulls)).collect();
            let keys_cmp = |a: &[Value], b: &[Value]| {
                for (i, (desc, nulls)) in dirs.iter().enumerate() {
                    let o = placed_cmp(&a[i], &b[i], *desc, *nulls);
                    if o != std::cmp::Ordering::Equal {
                        return o;
                    }
                }
                std::cmp::Ordering::Equal
            };
            // FIRST n: what sorts behind the n-th row is let go as it comes.
            // Every row whose keys EQUAL the n-th's stays, for the record
            // past the keys to choose among, as over the whole set
            let need = self.rows_asked(rse);
            let mut cut_at = need.map_or(usize::MAX, |n| n.saturating_mul(2).max(64));
            let mut bar: Option<Vec<Value>> = None;
            let mut octets: Vec<Option<bool>> = vec![None; rse.sort.len()];
            let mut keyed: Vec<(Vec<Value>, Vec<StreamFrame>)> = Vec::new();
            for binding in bindings {
                let keys = self.with_binding(&binding, |ex| {
                    let mut keys = Vec::with_capacity(rse.sort.len());
                    for (k, octets) in rse.sort.iter().zip(octets.iter_mut()) {
                        keys.push(ex.eval_key_known(&k.expr, octets)?);
                    }
                    Ok(keys)
                })?;
                if bar.as_ref().is_some_and(|b| keys_cmp(&keys, b).is_gt()) {
                    continue;
                }
                keyed.push((keys, binding));
                if let Some(n) = need.filter(|_| keyed.len() >= cut_at) {
                    if n == 0 {
                        keyed.clear();
                        continue;
                    }
                    keyed.sort_by(|(a, _), (b, _)| keys_cmp(a, b));
                    let last = keyed[n - 1].0.clone();
                    let end = keyed.partition_point(|(k, _)| !keys_cmp(k, &last).is_gt());
                    keyed.truncate(end);
                    cut_at = end.saturating_mul(2).max(64);
                    bar = Some(last);
                }
            }
            keyed.sort_by(|(a, _), (b, _)| keys_cmp(a, b));
            // key ties break by the sort record past the keys (data,
            // dbkeys, stashes - [sortrec]); without ties the keys
            // alone decide and no descriptor is derived
            let tied = keyed.windows(2).any(|w| keys_cmp(&w[0].0, &w[1].0) == std::cmp::Ordering::Equal);
            if tied {
                let rows: Vec<Vec<StreamFrame>> = keyed.iter().map(|(_, b)| b.clone()).collect();
                let keyvals: Vec<Vec<Value>> = keyed.iter().map(|(k, _)| k.clone()).collect();
                let key_exprs: Vec<Expr> = rse.sort.iter().map(|k| k.expr.clone()).collect();
                // (the record holds the keys themselves, not [Exec::eval_key]'s)
                let octets = match rows.first() {
                    Some(b) => self.with_binding(b, |ex| Ok(key_exprs.iter().any(|e| ex.is_octets(e))))?,
                    None => false,
                };
                let keyvals = if octets {
                    rows.iter()
                        .map(|b| self.with_binding(b, |ex| key_exprs.iter().map(|e| ex.eval(e)).collect::<Result<Vec<_>, _>>()))
                        .collect::<Result<Vec<_>, _>>()?
                } else {
                    keyvals
                };
                let fields_of = self.sort_fields.clone();
                let tie = self.build_tiebreak(&key_exprs, &keyvals, &rows, &fields_of)?;
                let mut keyed2: Vec<(Vec<Value>, Vec<StreamFrame>, Vec<u8>)> = keyed
                    .into_iter()
                    .zip(tie.bytes.into_iter())
                    .map(|((k, b), t)| (k, b, t))
                    .collect();
                keyed2.sort_by(|(a, _, ta), (b, _, tb)| {
                    let o = keys_cmp(a, b);
                    if o != std::cmp::Ordering::Equal {
                        return o;
                    }
                    sortrec::cmp_tie(ta, tb)
                });
                bindings = keyed2.into_iter().map(|(_, b, _)| b).collect();
            } else {
                bindings = keyed.into_iter().map(|(_, b)| b).collect();
            }
        }
        // SkipRowsStream, then FirstRowsStream
        if let Some(e) = &rse.skip {
            let n = self.eval_count(e)?;
            bindings = bindings.into_iter().skip(n).collect();
        }
        if let Some(e) = &rse.first {
            let n = self.eval_count(e)?;
            bindings.truncate(n);
        }
        Ok(bindings)
    }

    /// How many of its sorted rows an rse is asked for, FIRST and SKIP
    /// together - where both are plain values, which read alike before the
    /// rows and after them.
    fn rows_asked(&mut self, rse: &Rse) -> Option<usize> {
        let plain = |e: &Expr| matches!(e, Expr::Literal(_) | Expr::Parameter(..) | Expr::Variable(_));
        let first = rse.first.as_ref().filter(|e| plain(e))?;
        let skip = match &rse.skip {
            Some(e) if plain(e) => self.eval_count(e).ok()?,
            Some(_) => return None,
            None => 0,
        };
        self.eval_count(first).ok()?.checked_add(skip)
    }

    /// The WindowedStream: every source row survives; each window
    /// computes its map per row - whole-partition aggregates when the
    /// window has no ORDER, running aggregates over the RANGE frame
    /// (peers included - rows with equal sort keys share the value)
    /// when it does, and ROW_NUMBER / RANK / DENSE_RANK by position.
    /// Windows process in declaration order, each sorting the row set
    /// by (partition, order) keys - the LAST window's order is the
    /// order the rows emerge in, matching the engine's
    /// sort-per-window pipeline.
    fn open_window(
        &mut self,
        source: &Rse,
        windows: &[Win],
    ) -> Result<Vec<Vec<StreamFrame>>, String> {
        struct WRow {
            binding: Vec<StreamFrame>,
            extra: Vec<StreamFrame>,
        }
        // A CONSTANT frame offset is checked when the window OPENS: a
        // negative (or non-integer) one raises on the engine over an EMPTY
        // source too, where the per-row bound below never runs (aggplan
        // under the switch) - unconverted here, so the run fails
        for w in windows {
            let Some(f) = &w.frame else { continue };
            for b in [&f.start, &f.end] {
                let ok = match &b.value {
                    None => true,
                    Some(Expr::Literal(Value::Int(n))) => *n >= 0 && *n <= i32::MAX as i64,
                    Some(Expr::Literal(_)) | Some(Expr::Negate(_)) => false,
                    Some(_) => true,
                };
                if !ok {
                    return Err("a constant window frame offset unconverted".into());
                }
            }
        }
        let mut rows: Vec<WRow> = self
            .open_rse(source)?
            .into_iter()
            .map(|binding| WRow { binding, extra: Vec::new() })
            .collect();
        for w in windows {
            let width = w.map.iter().map(|(sl, _)| *sl as usize + 1).max().unwrap_or(0);
            // keys per row
            let mut keyed: Vec<(Vec<Value>, Vec<Value>, usize)> = Vec::new();
            for (i, r) in rows.iter().enumerate() {
                let (pk, sk) = self.with_binding(&r.binding, |ex| {
                    let pk = w
                        .partition
                        .iter()
                        .map(|e| ex.eval_key(e))
                        .collect::<Result<Vec<_>, _>>()?;
                    let sk = w
                        .order
                        .iter()
                        .map(|k| ex.eval_key(&k.expr))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok((pk, sk))
                })?;
                keyed.push((pk, sk, i));
            }
            let dirs: Vec<bool> = w.order.iter().map(|k| k.desc).collect();
            let wkeys_cmp = |pa: &[Value], sa: &[Value], pb: &[Value], sb: &[Value]| {
                for (x, y) in pa.iter().zip(pb) {
                    let o = null_aware_cmp(x, y, false);
                    if o != std::cmp::Ordering::Equal {
                        return o;
                    }
                }
                for (i, desc) in dirs.iter().enumerate() {
                    let o = null_aware_cmp(&sa[i], &sb[i], *desc);
                    if o != std::cmp::Ordering::Equal {
                        return o;
                    }
                }
                std::cmp::Ordering::Equal
            };
            keyed.sort_by(|(pa, sa, _), (pb, sb, _)| wkeys_cmp(pa, sa, pb, sb));
            // window key ties break by the input record, exactly like
            // an ORDER BY's (probed: ROW_NUMBER over tied keys
            // numbers in data order, not arrival order)
            //
            // A window with NO partition and NO order is not sorted at
            // all: WindowedStream gives it a WindowStream straight over
            // the buffered source ("the unpartioned and unordered map"),
            // so its rows keep arrival order. Breaking that "tie" by the
            // record moved a row with a NULL field to the end.
            let unsorted = w.partition.is_empty() && w.order.is_empty();
            let wtied = !unsorted
                && keyed.windows(2).any(|w2| {
                    wkeys_cmp(&w2[0].0, &w2[0].1, &w2[1].0, &w2[1].1) == std::cmp::Ordering::Equal
                });
            if wtied {
                let wkey_exprs: Vec<Expr> = w
                    .partition
                    .iter()
                    .cloned()
                    .chain(w.order.iter().map(|k| k.expr.clone()))
                    .collect();
                let wrows: Vec<Vec<StreamFrame>> =
                    keyed.iter().map(|(_, _, i)| rows[*i].binding.clone()).collect();
                if let Some(b) = wrows.first() {
                    if self.with_binding(b, |ex| Ok(wkey_exprs.iter().any(|e| ex.is_octets(e))))? {
                        return Err("window key ties over text of OCTETS unconverted".into());
                    }
                }
                let wkeyvals: Vec<Vec<Value>> = keyed
                    .iter()
                    .map(|(pa, sa, _)| pa.iter().cloned().chain(sa.iter().cloned()).collect())
                    .collect();
                let fields_of = self.sort_fields.clone();
                let tie = self.build_tiebreak(&wkey_exprs, &wkeyvals, &wrows, &fields_of)?;
                let mut keyed2: Vec<(Vec<Value>, Vec<Value>, usize, Vec<u8>)> = keyed
                    .into_iter()
                    .zip(tie.bytes.into_iter())
                    .map(|((p, s, i), t)| (p, s, i, t))
                    .collect();
                keyed2.sort_by(|(pa, sa, _, ta), (pb, sb, _, tb)| {
                    let o = wkeys_cmp(pa, sa, pb, sb);
                    if o != std::cmp::Ordering::Equal {
                        return o;
                    }
                    sortrec::cmp_tie(ta, tb)
                });
                keyed = keyed2.into_iter().map(|(p, s, i, _)| (p, s, i)).collect();
            }
            // per-row slot values, indexed by ORIGINAL row position
            let mut slot_rows: Vec<Vec<Value>> = vec![vec![Value::Null; width]; rows.len()];
            let mut p_start = 0usize;
            while p_start < keyed.len() {
                let p_end = (p_start..keyed.len())
                    .take_while(|&j| {
                        keyed[j].0.iter().zip(&keyed[p_start].0).all(|(a, b)| group_eq(a, b))
                    })
                    .last()
                    .unwrap()
                    + 1;
                let part = &keyed[p_start..p_end];
                // the first sort key per row and its direction - what
                // RANGE value bounds do arithmetic over
                let key0: Vec<Value> = part
                    .iter()
                    .map(|(_, sk, _)| sk.first().cloned().unwrap_or(Value::Null))
                    .collect();
                let dir0_desc = w.order.first().map(|k| k.desc).unwrap_or(false);
                // peer-group bounds per row (whole partition when the
                // window has no ORDER)
                let mut peer_start = vec![0usize; part.len()];
                let mut peer_end_arr = vec![part.len(); part.len()];
                if !w.order.is_empty() {
                    let mut j = 0usize;
                    while j < part.len() {
                        let pe = (j..part.len())
                            .take_while(|&k| {
                                part[k].1.iter().zip(&part[j].1).all(|(a, b)| group_eq(a, b))
                            })
                            .last()
                            .unwrap()
                            + 1;
                        for k in j..pe {
                            peer_start[k] = j;
                            peer_end_arr[k] = pe;
                        }
                        j = pe;
                    }
                }
                for (slot, item) in &w.map {
                    match item {
                        WinItem::Value(e) => {
                            for (_, _, ri) in part {
                                let v = self
                                    .with_binding(&rows[*ri].binding.clone(), |ex| ex.eval(e))?;
                                slot_rows[*ri][*slot as usize] = v;
                            }
                        }
                        WinItem::Fn(name, args) => {
                            // arg 0 per row (the valued functions)
                            let mut vals: Vec<Value> = Vec::new();
                            if !args.is_empty() {
                                for (_, _, ri) in part {
                                    vals.push(self.with_binding(
                                        &rows[*ri].binding.clone(),
                                        |ex| ex.eval(&args[0]),
                                    )?);
                                }
                            }
                            match name.as_str() {
                                "ROW_NUMBER" | "RANK" | "DENSE_RANK" => {
                                    let mut rank = 0usize;
                                    let mut dense = 0usize;
                                    let mut j = 0usize;
                                    while j < part.len() {
                                        let peer_end = peer_end_arr[j].max(j + 1);
                                        dense += 1;
                                        for (pos, (_, _, ri)) in
                                            part[j..peer_end].iter().enumerate()
                                        {
                                            let v = match name.as_str() {
                                                "ROW_NUMBER" => (j + pos + 1) as i64,
                                                "RANK" => (rank + 1) as i64,
                                                _ => dense as i64,
                                            };
                                            slot_rows[*ri][*slot as usize] =
                                                Value::Int(v);
                                        }
                                        rank += peer_end - j;
                                        j = peer_end;
                                    }
                                }
                                // LAG/LEAD: the row offset positions
                                // ago/ahead in partition order, the
                                // third argument when it runs out
                                "LAG" | "LEAD" => {
                                    for (j, (_, _, ri)) in part.iter().enumerate() {
                                        let off = match self.with_binding(
                                            &rows[*ri].binding.clone(),
                                            |ex| ex.eval(&args[1]),
                                        )? {
                                            Value::Int(n) if n >= 0 => n as usize,
                                            _ => return Err("bad LAG/LEAD offset".into()),
                                        };
                                        let src = if name == "LAG" {
                                            j.checked_sub(off)
                                        } else {
                                            let k = j + off;
                                            (k < part.len()).then_some(k)
                                        };
                                        slot_rows[*ri][*slot as usize] = match src {
                                            Some(k) => vals[k].clone(),
                                            None => self.with_binding(
                                                &rows[*ri].binding.clone(),
                                                |ex| ex.eval(&args[2]),
                                            )?,
                                        };
                                    }
                                }
                                // FIRST/LAST/NTH_VALUE read the frame:
                                // first row, LAST OF THE CURRENT PEER
                                // GROUP (the default frame's famous
                                // trap), or the nth if the frame
                                // reaches it
                                "FIRST_VALUE" | "LAST_VALUE" | "NTH_VALUE" => {
                                    for (j, (_, _, ri)) in part.iter().enumerate() {
                                        let (fs, fe) = self.frame_span(
                                            &w.frame,
                                            !w.order.is_empty(),
                                            j,
                                            part.len(),
                                            &peer_start,
                                            &peer_end_arr,
                                            &key0,
                                            dir0_desc,
                                            &rows[*ri].binding.clone(),
                                        )?;
                                        let v = if fs >= fe {
                                            Value::Null
                                        } else {
                                            match name.as_str() {
                                                "FIRST_VALUE" => vals[fs].clone(),
                                                "LAST_VALUE" => vals[fe - 1].clone(),
                                                _ => {
                                                    let n = match self.with_binding(
                                                        &rows[*ri].binding.clone(),
                                                        |ex| ex.eval(&args[1]),
                                                    )? {
                                                        Value::Int(n) if n >= 1 => n as usize,
                                                        _ => {
                                                            return Err(
                                                                "bad NTH_VALUE index".into()
                                                            )
                                                        }
                                                    };
                                                    if fs + n <= fe {
                                                        vals[fs + n - 1].clone()
                                                    } else {
                                                        Value::Null
                                                    }
                                                }
                                            }
                                        };
                                        slot_rows[*ri][*slot as usize] = v;
                                    }
                                }
                                n if stat_kind(n).is_some() => {
                                    // a statistical aggregate over each row's FRAME,
                                    // folded in partition order - the engine's fold
                                    // (measured digit for digit over running,
                                    // partitioned and sliding frames). Partition
                                    // order inside a TIE is the sort's (the rest of
                                    // the record), so a tie is served only when the
                                    // sums are EXACT ([stat_exact]) and any order
                                    // gives the same bits
                                    let ties = if w.order.is_empty() {
                                        !w.partition.is_empty() && part.len() > 1
                                    } else {
                                        (0..part.len()).any(|k| peer_end_arr[k] - peer_start[k] > 1)
                                    };
                                    let mut tuples: Vec<Option<Vec<f64>>> = Vec::with_capacity(part.len());
                                    let mut exact = true;
                                    for (_, _, ri) in part {
                                        let vals = self.with_binding(&rows[*ri].binding.clone(), |ex| {
                                            args.iter().map(|a| ex.eval(a)).collect::<Result<Vec<_>, _>>()
                                        })?;
                                        if vals.iter().any(|v| matches!(v, Value::Null)) {
                                            tuples.push(None);
                                            continue;
                                        }
                                        exact &= vals.iter().all(|v| matches!(v, Value::Int(n) if n.unsigned_abs() < 1 << 20));
                                        tuples.push(Some(vals.iter().map(stat_f64).collect::<Result<Vec<_>, _>>()?));
                                    }
                                    // |x| < 2^20 over at most 2^12 rows keeps every
                                    // square and every sum under 2^53: exact
                                    exact &= part.len() <= 1 << 12;
                                    if ties && !exact {
                                        return Err(format!("{} over tied rows (the sort's fold order) unconverted", n));
                                    }
                                    for (j, (_, _, ri)) in part.iter().enumerate() {
                                        let (fs, fe) = self.frame_span(
                                            &w.frame,
                                            !w.order.is_empty(),
                                            j,
                                            part.len(),
                                            &peer_start,
                                            &peer_end_arr,
                                            &key0,
                                            dir0_desc,
                                            &rows[*ri].binding.clone(),
                                        )?;
                                        let (mut cnt, mut sx, mut sxx, mut sy, mut syy, mut sxy) = (0i64, 0f64, 0f64, 0f64, 0f64, 0f64);
                                        for t in tuples[fs..fe].iter().flatten() {
                                            let (y, x) = if t.len() == 2 { (t[0], t[1]) } else { (0.0, t[0]) };
                                            cnt += 1;
                                            sx += x;
                                            sxx += x * x;
                                            sy += y;
                                            syy += y * y;
                                            sxy += x * y;
                                        }
                                        slot_rows[*ri][*slot as usize] = stat_result(n, cnt, sx, sxx, sy, syy, sxy);
                                    }
                                }
                                other => {
                                    return Err(format!(
                                        "window function {} unconverted",
                                        other
                                    ))
                                }
                            }
                        }
                        WinItem::Agg(verb, operand) => {
                            // operand values in partition order
                            let mut ops: Vec<Option<Value>> = Vec::new();
                            for (_, _, ri) in part {
                                ops.push(match operand {
                                    None => None,
                                    Some(e) => Some(self.with_binding(
                                        &rows[*ri].binding.clone(),
                                        |ex| ex.eval(e),
                                    )?),
                                });
                            }
                            for (j, (_, _, ri)) in part.iter().enumerate() {
                                let (fs, fe) = self.frame_span(
                                    &w.frame,
                                    !w.order.is_empty(),
                                    j,
                                    part.len(),
                                    &peer_start,
                                    &peer_end_arr,
                                    &key0,
                                    dir0_desc,
                                    &rows[*ri].binding.clone(),
                                )?;
                                let v = window_fold(*verb, &ops[fs..fe])?;
                                slot_rows[*ri][*slot as usize] = v;
                            }
                        }
                    }
                }
                p_start = p_end;
            }
            // attach this window's frame per row, and REORDER the row
            // set to this window's sort - the engine's pipeline order
            let order: Vec<usize> = keyed.iter().map(|(_, _, ri)| *ri).collect();
            // the map's descriptors stamp the window's frames for a sort
            // above (a derived table ordered by a window column); when one
            // item is outside the converted descriptors none is stamped,
            // and such a sort declines as it did
            let wdescs: Vec<SlotDesc> = rows
                .first()
                .and_then(|r0| {
                    let mut frames0 = r0.binding.clone();
                    frames0.extend(r0.extra.iter().cloned());
                    let mut stamped = vec![
                        SlotDesc {
                            dtype: fire_crab_ods::format::dtype::LONG,
                            len: 4,
                            charset: 0,
                            coll: 0
                        };
                        width
                    ];
                    for (slot, item) in &w.map {
                        stamped[*slot as usize] = winitem_desc(
                            self.file,
                            self.page_size,
                            &self.msg_slots,
                            &self.var_slots,
                            &frames0,
                            item,
                        )?;
                    }
                    Some(stamped)
                })
                .unwrap_or_default();
            let wdescs = std::sync::Arc::new(wdescs);
            for (ri, slots) in slot_rows.into_iter().enumerate() {
                rows[ri].extra.push(StreamFrame {
                    context: w.context,
                    relation: None,
                    row: std::sync::Arc::new(slots),
                    recno: None,
                    txn: None,
                    slot_descs: Some(wdescs.clone()),
                });
            }
            let mut reordered = Vec::with_capacity(rows.len());
            let mut taken: Vec<Option<WRow>> = rows.into_iter().map(Some).collect();
            for ri in order {
                reordered.push(taken[ri].take().expect("each row once"));
            }
            rows = reordered;
        }
        Ok(rows
            .into_iter()
            .map(|r| {
                let mut b = r.binding;
                b.extend(r.extra);
                b
            })
            .collect())
    }

    /// One row's frame as a half-open span over its partition. The
    /// default (no frame) is the whole partition without ORDER and
    /// RANGE UNBOUNDED PRECEDING..CURRENT ROW (through the peers)
    /// with it. ROWS frames offset by row position; RANGE bounds
    /// with VALUES are unconverted (the key-arithmetic form).
    #[allow(clippy::too_many_arguments)]
    fn frame_span(
        &mut self,
        frame: &Option<Frame>,
        has_order: bool,
        j: usize,
        len: usize,
        peer_start: &[usize],
        peer_end: &[usize],
        key0: &[Value],
        dir0_desc: bool,
        binding: &[StreamFrame],
    ) -> Result<(usize, usize), String> {
        let Some(f) = frame else {
            return Ok(if has_order { (0, peer_end[j]) } else { (0, len) });
        };
        let bound_value = |ex: &mut Self, b: &FrameBound| -> Result<Option<usize>, String> {
            match &b.value {
                None => Ok(None),
                Some(e) => match ex.with_binding(binding, |ex| ex.eval(e))? {
                    Value::Int(n) if n >= 0 => Ok(Some(n as usize)),
                    _ => Err("bad frame bound value".into()),
                },
            }
        };
        if f.unit == 1 {
            // ROWS: position arithmetic
            let sv = bound_value(self, &f.start)?;
            let fs = match (f.start.kind, sv) {
                (0, Some(v)) => j.saturating_sub(v),
                (0, None) => 0,
                (2, _) => j,
                (1, Some(v)) => (j + v).min(len),
                _ => return Err("frame start bound unconverted".into()),
            };
            let ev = bound_value(self, &f.end)?;
            let fe = match (f.end.kind, ev) {
                (0, Some(v)) => (j + 1).saturating_sub(v),
                (2, _) => j + 1,
                (1, Some(v)) => (j + 1 + v).min(len),
                (1, None) => len,
                _ => return Err("frame end bound unconverted".into()),
            };
            Ok((fs.min(fe), fe))
        } else {
            // RANGE: value bounds are KEY arithmetic over the single
            // sort key - the frame is the contiguous run of rows
            // whose key lies within [cur - v, cur + v] on the
            // traversal's own axis (PRECEDING subtracts along it,
            // FOLLOWING adds; DESC flips the sign). A NULL current
            // key frames its peer group alone.
            let sv = bound_value(self, &f.start)?;
            let ev = bound_value(self, &f.end)?;
            if sv.is_some() || ev.is_some() {
                let cur = &key0[j];
                if matches!(cur, Value::Null) {
                    return Ok((peer_start[j], peer_end[j]));
                }
                let cur_n =
                    int_of(cur).ok_or("RANGE value bound over a non-integer key unconverted")?;
                let sign = if dir0_desc { -1i64 } else { 1i64 };
                // key-space edge for a bound: how far along the axis
                let edge = |kind: u8, v: Option<usize>| -> Result<Option<i64>, String> {
                    Ok(match (kind, v) {
                        (0, Some(n)) => Some(cur_n - sign * n as i64),
                        (1, Some(n)) => Some(cur_n + sign * n as i64),
                        (2, _) => None, // peers
                        (0, None) => None, // unbounded start
                        (1, None) => None, // unbounded end
                        _ => return Err("frame bound unconverted".into()),
                    })
                };
                let lo = edge(f.start.kind, sv)?;
                let hi = edge(f.end.kind, ev)?;
                // frame edges on the traversal axis - NULL keys
                // never qualify (their comparisons are UNKNOWN)
                let ok_low = |k: &Value, e: i64| match int_of(k) {
                    None => false,
                    Some(n) => {
                        if dir0_desc {
                            n <= e
                        } else {
                            n >= e
                        }
                    }
                };
                let ok_high = |k: &Value, e: i64| match int_of(k) {
                    None => false,
                    Some(n) => {
                        if dir0_desc {
                            n >= e
                        } else {
                            n <= e
                        }
                    }
                };
                let fs = match (f.start.kind, lo) {
                    (2, _) => peer_start[j],
                    (0, None) => 0,
                    (_, Some(e)) => {
                        (0..len).find(|&k| ok_low(&key0[k], e)).unwrap_or(len)
                    }
                    _ => return Err("frame start bound unconverted".into()),
                };
                let fe = match (f.end.kind, hi) {
                    (2, _) => peer_end[j],
                    (1, None) => len,
                    (_, Some(e)) => (0..len)
                        .rev()
                        .find(|&k| ok_high(&key0[k], e))
                        .map(|k| k + 1)
                        .unwrap_or(0),
                    _ => return Err("frame end bound unconverted".into()),
                };
                return Ok((fs.min(fe), fe));
            }
            // value-less bounds: peer semantics
            let fs = match f.start.kind {
                0 => 0,
                2 => peer_start[j],
                _ => return Err("frame start bound unconverted".into()),
            };
            let fe = match f.end.kind {
                2 => peer_end[j],
                1 => len,
                _ => return Err("frame end bound unconverted".into()),
            };
            Ok((fs.min(fe), fe))
        }
    }

    /// A join with a procedure whose arguments are of the streams beside it:
    /// its rows for each row of theirs.
    fn open_lateral(&mut self, streams: &[JoinSource], kind: JoinKind, on: Option<&Bool>) -> Result<Vec<Vec<StreamFrame>>, String> {
        let holds = |ex: &mut Self, row: &[StreamFrame]| match on {
            None => Ok(true),
            Some(b) => ex.with_binding(row, |ex| ex.bool_eval(b)).map(|v| v == Some(true)),
        };
        if kind == JoinKind::Left && !lateral(&streams[0], streams) {
            let pad = padding_frames(&streams[1]);
            let mut out = Vec::new();
            for a in self.open_source(&streams[0])? {
                let before = out.len();
                for b in self.with_binding(&a, |ex| ex.open_source(&streams[1]))? {
                    let row = joined(&a, &b);
                    if holds(self, &row)? {
                        out.push(row);
                    }
                }
                if out.len() == before {
                    let row = joined(&a, &pad);
                    self.partnerless(on, &row)?;
                    out.push(row);
                }
                join_budget(out.len())?;
            }
            return Ok(out);
        }
        if kind != JoinKind::Inner {
            return Err("an outer join that its procedure's arguments cross - unconverted".into());
        }
        let mut rows: Vec<Vec<StreamFrame>> = vec![Vec::new()];
        let mut left: Vec<&JoinSource> = streams.iter().collect();
        while !left.is_empty() {
            // (the first that asks for none of those still to come)
            let next = left
                .iter()
                .position(|s| !left.iter().any(|o| !std::ptr::eq(*o, *s) && asks_for(s, o)))
                .ok_or("procedures whose arguments are of each other - unconverted")?;
            let src = left.remove(next);
            let mut out = Vec::new();
            if lateral(src, streams) {
                for a in &rows {
                    for b in self.with_binding(a, |ex| ex.open_source(src))? {
                        out.push(joined(a, &b));
                    }
                    join_budget(out.len())?;
                }
            } else {
                let side = self.open_source(src)?;
                for a in &rows {
                    out.extend(side.iter().map(|b| joined(a, b)));
                    join_budget(out.len())?;
                }
            }
            rows = out;
        }
        let mut kept = Vec::with_capacity(rows.len());
        for row in rows {
            if holds(self, &row)? {
                kept.push(row);
            }
        }
        Ok(kept)
    }

    /// A join source opened whole - but where the ON joins `driver` to a
    /// column of a relation inside it, that relation by the driver's keys.
    fn open_within_by_keys(
        &mut self,
        src: &JoinSource,
        on: Option<&Bool>,
        driver: &[Vec<StreamFrame>],
    ) -> Result<Vec<Vec<StreamFrame>>, String> {
        let mark = self.opened.len();
        if let (JoinSource::Nested(inner), Some(on)) = (src, on) {
            self.place_by_keys(inner, on, driver)?;
        }
        self.keep = self.keys_to_keep(src, on, driver)?;
        let rows = self.open_source(src);
        self.keep = None;
        self.opened.truncate(mark);
        rows
    }

    /// The keys of `driver`, already open, that a scan of `src` is to keep the
    /// rows of: where an equality of the ON joins them to an exact-numeric
    /// column of it. The rows left out match nothing, as those
    /// [Exec::open_by_keys] does not fetch. None where they are too many to
    /// be worth asking.
    fn keys_to_keep(&mut self, src: &JoinSource, on: Option<&Bool>, driver: &[Vec<StreamFrame>]) -> Result<Option<Keep>, String> {
        use fire_crab_ods::format::dtype;
        let (JoinSource::Rel(js), Some(on), Some(first)) = (src, on, driver.first()) else { return Ok(None) };
        let ctx: Vec<u8> = first.iter().map(|f| f.context).collect();
        if ctx.is_empty() || ctx.contains(&js.context) {
            return Ok(None);
        }
        let Some((drive_key, Expr::Field(_, field))) = equi_key(on, &ctx, &[js.context]) else { return Ok(None) };
        let Some(table) = self.table(&js.name) else { return Ok(None) };
        // (a row this request wrote is not the file's)
        if self.overlay.contains_key(&table.rel) || self.stored.contains(&table.rel) {
            return Ok(None);
        }
        if self.rows_about(table.rel) <= driver.len() as u64 * 4 {
            return Ok(None);
        }
        let Some(fid) = table.fids.get(field.trim_end()).copied() else { return Ok(None) };
        let exact = |d: &fire_crab_ods::format::Descriptor| matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64);
        // (under any format: a column that was a text is not compared as it is stored)
        if !table.formats.iter().all(|(_, descs)| descs.get(fid).is_none_or(exact)) {
            return Ok(None);
        }
        if self.wanted(js.context, &js.name).is_some_and(|w| !w.get(fid).copied().unwrap_or(false)) {
            return Ok(None);
        }
        let mut keys = std::collections::HashSet::default();
        for binding in driver {
            let v = self.with_binding(binding, |ex| ex.eval(&drive_key))?;
            if matches!(v, Value::Null) {
                continue;
            }
            match num_parts(&v).and_then(|_| probe_key(&v)).flatten() {
                Some(k) => keys.insert(k),
                None => return Ok(None),
            };
        }
        Ok(Some(Keep { fid, keys }))
    }

    /// The relation under `s` that `on` joins to `driver`, read by the
    /// driver's keys and kept for when `s` is opened. A row of it that matches
    /// no key gives no row of `s` that does: so it is in an inner join, on the
    /// side an outer join keeps, under a derived table's or a view's own
    /// WHERE (FIRST and SKIP count the rows), in a branch of a UNION, and in a
    /// GROUP BY of the key.
    fn place_by_keys(&mut self, s: &Stream, on: &Bool, driver: &[Vec<StreamFrame>]) -> Result<bool, String> {
        use fire_crab_ods::format::dtype;
        let plain = |r: &Rse| r.first.is_none() && r.skip.is_none() && r.plan_indices.is_empty() && !r.lock;
        // the key, where it is an output slot of a union or an aggregate
        let slot_key = |context: u8| {
            let of: Vec<u8> = driver.first()?.iter().map(|f| f.context).collect();
            match equi_key(on, &of, &[context])? {
                (key, Expr::Fid(_, slot)) => Some((key, slot)),
                _ => None,
            }
        };
        let equal = |key: &Expr, field: &Expr| Bool::Cmp(blr::EQL, key.clone(), field.clone());
        match s {
            Stream::Relation { name, context } => {
                let src = JoinSource::Rel(JoinStream { name: name.clone(), context: *context });
                let Some(rows) = self.open_by_keys(&src, Some(on), driver)? else { return Ok(false) };
                self.opened.push((*context, rows));
                Ok(true)
            }
            Stream::Join { streams, kind, .. } => {
                let kept = match kind {
                    JoinKind::Inner => &streams[..],
                    JoinKind::Left => &streams[..1],
                    JoinKind::Right => &streams[1..],
                    JoinKind::Full => &[],
                };
                for side in kept {
                    let placed = match side {
                        JoinSource::Rel(js) => {
                            let rows = self.open_by_keys(side, Some(on), driver)?;
                            rows.map(|rows| self.opened.push((js.context, rows))).is_some()
                        }
                        JoinSource::Nested(inner) => self.place_by_keys(inner, on, driver)?,
                    };
                    if placed {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Stream::Derived(r) if plain(r) => self.place_by_keys(&r.stream, on, driver),
            Stream::Union { context, branches } => {
                let Some((key, slot)) = slot_key(*context) else { return Ok(false) };
                // (whole numbers in every branch: compared as they are stored)
                let mut fields = Vec::new();
                for (r, map) in branches {
                    let field = map.iter().find(|(s, _)| *s == slot).map(|(_, e)| e);
                    let desc = match (field, null_frames(&r.stream)) {
                        (Some(e @ Expr::Field(..)), Some(frames)) => {
                            expr_desc(self.file, self.page_size, &self.msg_slots, &self.var_slots, &frames, e)
                        }
                        _ => None,
                    };
                    match (field, desc) {
                        (Some(e), Some(d)) if matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64) => fields.push(e),
                        _ => return Ok(false),
                    }
                }
                let mut any = false;
                for ((r, _), field) in branches.iter().zip(fields) {
                    any |= plain(r) && self.place_by_keys(&r.stream, &equal(&key, field), driver)?;
                }
                Ok(any)
            }
            Stream::Aggregate(a) if !a.group_by.is_empty() && plain(&a.source) => {
                let Some((key, slot)) = slot_key(a.context) else { return Ok(false) };
                let item = a.map.iter().find(|(s, _)| *s == slot).map(|(_, m)| m);
                match item {
                    Some(MapItem::Value(field @ Expr::Field(c, name)))
                        if a.group_by.iter().any(|g| matches!(g, Expr::Field(d, n) if d == c && n == name)) =>
                    {
                        self.place_by_keys(&a.source.stream, &equal(&key, field), driver)
                    }
                    _ => Ok(false),
                }
            }
            _ => Ok(false),
        }
    }

    /// A JOIN SOURCE READ BY THE OTHER SIDE'S KEYS: where an equality of the
    /// ON joins `driver`, already open, to an exact-numeric column of this
    /// relation that has an index, only the rows the driver's values name
    /// are fetched - in record order, so they are what the scan gives with
    /// the rows that match nothing left out, and the ON decides as before.
    /// None (the caller scans) where the lookups would cost more than that.
    fn open_by_keys(
        &mut self,
        src: &JoinSource,
        on: Option<&Bool>,
        driver: &[Vec<StreamFrame>],
    ) -> Result<Option<Vec<Vec<StreamFrame>>>, String> {
        use fire_crab_ods::{btw, format::dtype};
        /// what a lookup and its fetch cost, in rows scanned
        const LOOKUP: u64 = 4;
        let (JoinSource::Rel(js), Some(on), Some(first)) = (src, on, driver.first()) else { return Ok(None) };
        let ctx: Vec<u8> = first.iter().map(|f| f.context).collect();
        if ctx.is_empty() || ctx.contains(&js.context) {
            return Ok(None);
        }
        let Some((drive_key, Expr::Field(_, field))) = equi_key(on, &ctx, &[js.context]) else { return Ok(None) };
        let Some(table) = self.table(&js.name) else { return Ok(None) };
        let rel = table.rel;
        if self.overlay.contains_key(&rel) || self.stored.contains(&rel) {
            return Ok(None); // (the index is the file's, not this request's)
        }
        if self.rows_about(rel) <= driver.len() as u64 * LOOKUP {
            return Ok(None);
        }
        let Some(fid) = table.fids.get(field.trim_end()).copied() else { return Ok(None) };
        let Some(d) = table.descs.get(fid) else { return Ok(None) };
        if !matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64) {
            return Ok(None);
        }
        let Some(irt) = fire_crab_ods::btr::find_index_root(self.file, self.page_size, rel) else { return Ok(None) };
        let tips = self.tip_chain()?;
        let index = irt.live_entries().filter(|e| e.key_count == 1 && !e.is_dropping(Some(&tips))).find_map(|e| {
            let (segs, flags) = btw::index_segments(self.file, self.page_size, rel, e.id, 1)?;
            let plain = flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) == 0;
            (plain && segs[0].0 as usize == fid).then_some((e.id, segs[0].1, flags))
        });
        let Some((id, itype, flags)) = index else { return Ok(None) };
        let mut keys = Vec::with_capacity(driver.len());
        for binding in driver {
            let v = self.with_binding(binding, |ex| ex.eval(&drive_key))?;
            if matches!(v, Value::Null) {
                continue;
            }
            let Some((raw, sc)) = num_parts(&v) else { return Ok(None) };
            // (a value the column cannot hold equals none of its rows)
            if let Some(r) = exe_rescale(raw, sc, d.scale).filter(|r| exe_rescale(*r, d.scale, sc) == Some(raw)) {
                keys.push(r);
            }
        }
        keys.sort_unstable();
        keys.dedup();
        let desc = flags & btw::IRT_DESCENDING != 0;
        let mut recnos = Vec::with_capacity(keys.len());
        for k in keys {
            let value = mk_num(k, d.scale);
            let seg = btw::KeySeg { itype, value: &value, scale: d.scale, charset: 0 };
            let Some((key, _)) = btw::build_index_key(&[seg], desc, flags & btw::IRT_UNIQUE != 0) else { return Ok(None) };
            let Some(hits) = fire_crab_ods::btr::lookup_key(self.file, self.page_size, rel, id, &key, desc) else {
                return Ok(None);
            };
            recnos.extend(hits.into_iter().map(|(_, n)| n));
        }
        let w = self.wanted(js.context, &js.name);
        let rows = self.fetch_by_recno(rel, &table.formats, recnos, w.as_deref().map(|v| v.as_slice()))?;
        Ok(Some(rows.into_iter().map(relation_frame(js)).collect()))
    }

    /// About how many records a relation holds: its data pages, each as full
    /// as the first.
    fn rows_about(&self, rel: u16) -> u64 {
        let first = fire_crab_ods::dpm::page_of(self.file, self.page_size, rel, 0)
            .and_then(|(no, _)| fire_crab_ods::page_at(self.file, self.page_size, no))
            .and_then(DataPage::decode)
            .map_or(1, |dp| dp.records().count() as u64);
        first.max(1) * fire_crab_ods::pointer::relation_primary_data_pages(self.file, self.page_size, rel)
    }

    /// The two sides of a join step, the smaller read first and the larger
    /// by its keys where it can be ([Exec::open_by_keys]). `by_keys` says
    /// which side may lose the rows that match nothing.
    #[allow(clippy::type_complexity)]
    fn open_sides(
        &mut self,
        a: &JoinSource,
        b: &JoinSource,
        on: Option<&Bool>,
        by_keys: (bool, bool),
    ) -> Result<(Vec<Vec<StreamFrame>>, Vec<Vec<StreamFrame>>), String> {
        // (a join read a part at a time is driven by its first side)
        let parted = self.part.as_ref().map(|p| p.context);
        let drives = |s: &JoinSource| match s {
            JoinSource::Rel(js) => Some(js.context) == parted,
            JoinSource::Nested(n) => parted.is_some() && driving_relation(n).map(|(_, c)| *c) == parted,
        };
        let by_a = drives(a);
        let by_b = self.open_keyed(b, false)?;
        let keyed_a = self.open_keyed(a, false)?;
        let (keyed_a, by_b) = match (keyed_a, by_b) {
            (Some(a), Some(b)) => return Ok((a, b)),
            one => one,
        };
        let mut size = |s: &JoinSource, keyed: &Option<Vec<Vec<StreamFrame>>>| match (keyed, s) {
            (Some(rows), _) => rows.len() as u64,
            // (what a condition on it leaves is not known: say a quarter)
            (None, JoinSource::Rel(js)) => {
                let all = self.table(&js.name).map_or(0, |t| self.rows_about(t.rel));
                if self.pushed.iter().any(|(c, _)| *c == js.context) { all / 4 } else { all }
            }
            (None, JoinSource::Nested(n)) => match driving_relation(n) {
                Some((name, _)) => self.table(name).map_or(0, |t| self.rows_about(t.rel)),
                // (a derived table, a view: what they read)
                None => {
                    let mut read = Vec::new();
                    relations_of(n, &mut read);
                    let sizes = read.iter().filter_map(|name| self.table(name).map(|t| t.rel)).collect::<Vec<_>>();
                    sizes.into_iter().map(|rel| self.rows_about(rel)).max().unwrap_or(0)
                }
            },
        };
        let b_first = by_keys.0 && !by_a && (!by_keys.1 || size(b, &by_b) < size(a, &keyed_a));
        if b_first && keyed_a.is_none() {
            let side_b = match by_b {
                Some(rows) => rows,
                None => self.open_source(b)?,
            };
            // (no row to match: the other side is not read)
            if side_b.is_empty() {
                return Ok((Vec::new(), side_b));
            }
            let side_a = match self.open_by_keys(a, on, &side_b)? {
                Some(rows) => rows,
                None => self.open_within_by_keys(a, on, &side_b)?,
            };
            return Ok((side_a, side_b));
        }
        let side_a = match keyed_a {
            Some(rows) => rows,
            None => self.open_source(a)?,
        };
        if let Some(side_b) = by_b {
            return Ok((side_a, side_b));
        }
        if side_a.is_empty() && by_keys.1 {
            return Ok((side_a, Vec::new()));
        }
        let side_b = match by_keys.1 {
            true => self.open_by_keys(b, on, &side_a)?,
            false => None,
        };
        let side_b = match side_b {
            Some(rows) => rows,
            None if by_keys.1 => self.open_within_by_keys(b, on, &side_a)?,
            None => self.open_source(b)?,
        };
        Ok((side_a, side_b))
    }

    /// One join source's bindings: a relation scans, a nested join
    /// recurses (the chain's left-nested inner node).
    fn open_source(&mut self, src: &JoinSource) -> Result<Vec<Vec<StreamFrame>>, String> {
        match src {
            JoinSource::Rel(js) => Ok({
                if let Some(rows) = self.open_keyed(src, true)? {
                    return Ok(rows);
                }
                let keep = self.keep.take();
                let w = self.wanted(js.context, &js.name);
                let w = w.as_deref().map(|v| v.as_slice());
                // (a small one costs little to scan again)
                let big = self.part.is_some() && self.table(&js.name).is_none_or(|t| self.rows_about(t.rel) > 1000);
                let part = self.part.as_mut().and_then(|p| {
                    p.scanned |= big && p.context != js.context;
                    (p.context == js.context).then(|| p.pages.clone())
                });
                match part {
                    Some(pages) => {
                        let (rows, more) = self.scan_relation_pages(&js.name, w, pages, keep.as_ref())?;
                        self.part.iter_mut().for_each(|p| p.more = more);
                        rows
                    }
                    None => self.scan_relation_pages(&js.name, w, 0..usize::MAX, keep.as_ref())?.0,
                }
            }
                .into_iter()
                .map(relation_frame(js))
                .collect()).map(|rows| self.narrowed(js.context, rows)),
            JoinSource::Nested(inner) => {
                if !matches!(**inner, Stream::Join { .. }) {
                    self.part.iter_mut().for_each(|p| p.scanned = true);
                }
                self.open_stream(inner, None, &[])
            }
        }
    }

    /// The BitmapTableScan: walk the named indexes' leaves for record
    /// numbers, then fetch the visible rows those numbers name -
    /// index pages say where records MIGHT be; visibility is decided
    /// on the record itself (VIO_get through visible_rows).
    fn scan_relation_bitmap(
        &mut self,
        name: &str,
        indices: &[String],
    ) -> Result<Vec<RowHit>, String> {
        let rel = resolve_relation(self.file, self.page_size, name)
            .ok_or_else(|| format!("relation {} not found", name))?;
        if self.overlay.contains_key(&rel) || self.stored.contains(&rel) {
            // the index is the file's, not this request's
            return Err("an index plan over a relation this request wrote unconverted".into());
        }
        let mut bitmap = std::collections::BTreeSet::new();
        for iname in indices {
            let id = self.index_id_by_name(name, iname)?;
            let leaves =
                fire_crab_ods::walk_index_leaves(self.file, self.page_size, rel, id)
                    .ok_or_else(|| format!("index {} has no tree", iname))?;
            for (_, recno) in leaves {
                bitmap.insert(recno);
            }
        }
        let formats = relation_or_system_formats(self.file, self.page_size, rel, name);
        let (_, descs) = formats
            .iter()
            .max_by_key(|(n, _)| *n)
            .ok_or("relation has no format")?;
        let descs = descs.clone();
        let tips = TipChain::read(self.file, self.page_size)
            .ok_or("cannot read transaction inventory")?;
        // the same per-format presentation as scan_relation (F1) - an
        // index-driven read of an old row must re-scale and default-fill
        // it too
        let newest_defaults = self.newest_defaults(rel);
        let mut rows: Vec<RowHit> = Vec::new();
        visible_rows_now_each(self.file, self.page_size, rel, 0..usize::MAX, &tips, &mut |vr| {
            if bitmap.contains(&vr.recno) {
                rows.push(RowHit {
                    row: fire_crab_ods::format::present_record(
                        &vr.image,
                        vr.format,
                        &formats,
                        &newest_defaults,
                    ),
                    recno: vr.recno,
                    txn: vr.txn,
                })
            }
        });
        // the lazy 22003 the scan above explains
        if rows.iter().any(|h| h.row.iter().any(|v| matches!(v, Value::OutOfRange))) {
            return Err("an out-of-range presentation unconverted".into());
        }
        Ok(rows)
    }

    /// RDB$INDICES: the named index's 0-based slot in the relation's
    /// index root (RDB$INDEX_ID is 1-based in the catalog).
    fn index_id_by_name(&self, table: &str, index: &str) -> Result<u8, String> {
        let rel = resolve_relation(self.file, self.page_size, "RDB$INDICES")
            .ok_or("no RDB$INDICES")?;
        let formats =
            fire_crab_ods::system_relation_formats(self.file, self.page_size, "RDB$INDICES")
                .ok_or("no RDB$INDICES format")?;
        let (_, descs) = formats
            .iter()
            .max_by_key(|(n, _)| *n)
            .ok_or("empty format")?;
        let cols = relation_columns(self.file, self.page_size, "RDB$INDICES");
        let fid = |n: &str| {
            cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize)
        };
        let name_f = fid("RDB$INDEX_NAME").ok_or("no RDB$INDEX_NAME")?;
        let relname_f = fid("RDB$RELATION_NAME").ok_or("no RDB$RELATION_NAME")?;
        let id_f = fid("RDB$INDEX_ID").ok_or("no RDB$INDEX_ID")?;
        let tips = fire_crab_ods::tra::TipChain::read(self.file, self.page_size);
        for dp_no in
            fire_crab_ods::relation_data_pages(self.file, self.page_size, rel)
        {
            let Some(dp) = fire_crab_ods::page_at(self.file, self.page_size, dp_no)
                .and_then(fire_crab_ods::DataPage::decode)
            else {
                continue;
            };
            for r in dp.records() {
                let Some(image) = fire_crab_ods::data::catalog_image(self.file, self.page_size, &r, tips.as_ref()) else { continue };
                let values = fire_crab_ods::decode_record(&image, descs);
                let (Some(Value::Text(iname)), Some(Value::Text(rname))) =
                    (values.get(name_f), values.get(relname_f))
                else {
                    continue;
                };
                if iname.trim_end() == index && rname.trim_end() == table {
                    if let Some(Value::Int(id)) = values.get(id_f) {
                        return Ok((*id - 1) as u8);
                    }
                }
            }
        }
        Err(format!("index {} not found on {}", index, table))
    }

    /// RDB$GENERATORS: the named generator's id and increment.
    fn generator_by_name(&self, name: &str) -> Result<(i64, i64), String> {
        let rel = resolve_relation(self.file, self.page_size, "RDB$GENERATORS")
            .ok_or("no RDB$GENERATORS")?;
        let formats = system_relation_formats(
            self.file,
            self.page_size,
            "RDB$GENERATORS",
        )
        .ok_or("no RDB$GENERATORS format")?;
        let (_, descs) = formats
            .iter()
            .max_by_key(|(n, _)| *n)
            .ok_or("empty format")?;
        let cols = relation_columns(self.file, self.page_size, "RDB$GENERATORS");
        let fid = |n: &str| {
            cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize)
        };
        let name_f = fid("RDB$GENERATOR_NAME").ok_or("no name column")?;
        let id_f = fid("RDB$GENERATOR_ID").ok_or("no id column")?;
        let inc_f = fid("RDB$GENERATOR_INCREMENT");
        let tips = fire_crab_ods::tra::TipChain::read(self.file, self.page_size);
        for dp_no in
            fire_crab_ods::relation_data_pages(self.file, self.page_size, rel)
        {
            let Some(dp) = fire_crab_ods::page_at(self.file, self.page_size, dp_no)
                .and_then(DataPage::decode)
            else {
                continue;
            };
            for r in dp.records() {
                let Some(image) = fire_crab_ods::data::catalog_image(self.file, self.page_size, &r, tips.as_ref()) else { continue };
                let values = decode_record(&image, descs);
                let Some(Value::Text(t)) = values.get(name_f) else {
                    continue;
                };
                if t.trim_end() != name {
                    continue;
                }
                let Some(Value::Int(id)) = values.get(id_f) else {
                    continue;
                };
                let inc = match inc_f.and_then(|f| values.get(f)) {
                    Some(Value::Int(n)) => *n,
                    _ => 1,
                };
                return Ok((*id, inc));
            }
        }
        Err(format!("generator {} not found", name))
    }

    /// What [Table] says of `name`, read once: a correlated subquery opens
    /// the same relation for every outer row, and each opening copied its
    /// columns and formats out of the catalog's memo.
    fn table(&mut self, name: &str) -> Option<std::rc::Rc<Table>> {
        if let Some(known) = self.tables.get(name) {
            return known.clone();
        }
        let (file, ps) = (self.file, self.page_size);
        // (kept from request to request: a function called at each row is one)
        let table = fire_crab_ods::memo::memo(file, "exe::table", name, || {
            let rel = resolve_relation(file, ps, name)?;
            let formats = relation_or_system_formats(file, ps, rel, name);
            let descs = formats.iter().max_by_key(|(n, _)| *n)?.1.clone();
            let mut fids = std::collections::HashMap::new();
            for c in relation_columns(file, ps, name) {
                fids.entry(c.name.trim_end().to_string()).or_insert(c.field_id as usize);
            }
            Some(std::rc::Rc::new(Table { rel, formats, descs, fids }))
        });
        self.tables.insert(name.to_string(), table.clone());
        table
    }

    /// The transaction inventory of the image the request runs over.
    fn tip_chain(&mut self) -> Result<std::rc::Rc<TipChain<'a>>, String> {
        if self.tips.is_none() {
            let read = TipChain::read(self.file, self.page_size).ok_or("cannot read transaction inventory")?;
            self.tips = Some(std::rc::Rc::new(read));
        }
        Ok(self.tips.clone().expect("read above"))
    }

    /// AN INDEXED EQUALITY: a conjunct `<column> = <literal or ?>` of the
    /// stream's own WHERE, over an exact-numeric column with a live,
    /// plain, single-segment index, retrieves through that index - the
    /// key is built as the engine's (btw::build_index_key), the B-tree
    /// yields record numbers, each record is fetched by number and judged
    /// visible on itself. The full WHERE still decides every candidate
    /// (an index entry outlives the row version it described), so the
    /// candidates only have to be a SUPERSET. None when no conjunct
    /// qualifies - the caller scans.
    fn keyed_scan(
        &mut self,
        name: &str,
        context: u8,
        boolean: Option<&Bool>,
    ) -> Result<Option<Vec<RowHit>>, String> {
        self.keyed_scan_of(name, context, boolean, true)
    }

    /// The records this request wrote that have (or had) `value` in a column
    /// ([Exec::written_keys]); None where a value there is no number.
    fn written_with(&mut self, rel: u16, fid: usize, scale: i8, value: i128) -> Option<Vec<u64>> {
        let overlay = &self.overlay;
        let keys = self.written_keys.entry((rel, fid)).or_insert_with(|| {
            let mut keys = WrittenKeys { scale, at: Default::default() };
            let mut rows = overlay.get(&rel).into_iter().flatten().filter_map(|(n, row)| Some((*n, row.as_ref()?)));
            let all = rows.all(|(n, row)| keys.put(fid, n, row));
            all.then_some(keys)
        });
        let at = &keys.as_ref()?.at;
        Some(i64::try_from(value).ok().and_then(|v| at.get(&v)).cloned().unwrap_or_default())
    }

    /// The records an index of the file found, as this request has them now
    /// - changed, or gone - and with them `mine`, those it wrote: in the
    /// order of their numbers, as a scan gives them.
    fn through_written(&self, rel: u16, found: Vec<RowHit>, mine: Vec<u64>) -> Vec<RowHit> {
        let Some(written) = self.overlay.get(&rel) else { return found };
        let mut rows: Vec<RowHit> = found.into_iter().filter(|h| !written.contains_key(&h.recno)).collect();
        let hits: std::collections::BTreeSet<u64> = mine.into_iter().collect();
        rows.extend(hits.into_iter().filter_map(|recno| {
            let row = written.get(&recno)?.as_ref()?;
            Some(RowHit { row: (**row).clone(), recno, txn: WRITTEN_TXN })
        }));
        rows.sort_by_key(|h| h.recno);
        rows
    }

    /// ...or, without `ranges`, by an equality only.
    fn keyed_scan_of(
        &mut self,
        name: &str,
        context: u8,
        boolean: Option<&Bool>,
        ranges: bool,
    ) -> Result<Option<Vec<RowHit>>, String> {
        use fire_crab_ods::btw;
        // the index is the file's, not this request's: what the request wrote
        // is laid over what the index finds ([Exec::through_written])
        let mut written = false;
        if !self.overlay.is_empty() || !self.stored.is_empty() {
            if let Some(r) = resolve_relation(self.file, self.page_size, name) {
                if self.stored.contains(&r) {
                    return Ok(None);
                }
                written = self.overlay.contains_key(&r);
            }
        }
        fn conjuncts<'b>(b: &'b Bool, out: &mut Vec<&'b Bool>) {
            match b {
                Bool::And(x, y) => {
                    conjuncts(x, out);
                    conjuncts(y, out);
                }
                other => out.push(other),
            }
        }
        let Some(b) = boolean else { return Ok(None) };
        let mut cs = Vec::new();
        conjuncts(b, &mut cs);
        // WHAT A KEY MAY BE READ FROM: a literal, a parameter - or a field
        // of ANOTHER stream that is already positioned, which is what a
        // correlated subquery compares with (`EXISTS (SELECT 1 FROM T WHERE
        // T.K = U.ID)`). Without the last, the inner relation was scanned
        // whole for every outer row: 2000 outer rows over 20000 took most
        // of a minute where the engine takes 4 ms.
        let bound: Vec<u8> = self.frames.iter().map(|f| f.context).collect();
        fn key_value(e: &Expr, context: u8, bound: &[u8]) -> bool {
            match e {
                Expr::Literal(_) | Expr::Parameter(..) | Expr::Variable(_) => true,
                // ...or an aggregate that reads no outer row: one value, and
                // always one row (`ID = (SELECT MAX(ID) FROM T)`)
                Expr::Via(r, value, els) if matches!(&r.stream, Stream::Aggregate(a) if a.group_by.is_empty()) => fixed_via(r, value, els).is_some(),
                // ...or a CAST of one - a PSQL body's variable bound as
                // `CAST(? AS INTEGER)` (the wire's bound SELECT INTO): the
                // engine's optimizer takes any invariant as the key
                Expr::Cast(_, inner) => key_value(inner, context, bound),
                // ...or any expression over such streams, and over variables
                // (`U.ID + 1`, `:I + 1`)
                _ => {
                    let mut cs = Vec::new();
                    let plain = plain_contexts(e, &mut cs).is_some();
                    if !plain {
                        cs.clear();
                    }
                    (plain || expr_contexts(e, &mut cs).is_some() && !cs.is_empty())
                        && cs.iter().all(|c| *c != context && bound.contains(c))
                }
            }
        }
        let key_value = |e: &Expr| key_value(e, context, &bound);
        let Some(table) = self.table(name) else { return Ok(None) };
        let Table { rel, formats, descs, fids } = &*table;
        let rel = *rel;
        let Some(irt) = fire_crab_ods::btr::find_index_root(self.file, self.page_size, rel) else { return Ok(None) };
        let tips = self.tip_chain()?;
        for c in &cs {
            let Bool::Cmp(op, x, y) = c else { continue };
            if *op != blr::EQL {
                continue;
            }
            let (field, val) = match (x, y) {
                (Expr::Field(cx, f), v) if *cx == context && key_value(v) => (f, v),
                (v, Expr::Field(cx, f)) if *cx == context && key_value(v) => (f, v),
                _ => continue,
            };
            let Some(fid) = fids.get(field.trim_end()).copied() else { continue };
            let Some(d) = descs.get(fid) else { continue };
            if !matches!(d.dtype, fire_crab_ods::format::dtype::SHORT | fire_crab_ods::format::dtype::LONG | fire_crab_ods::format::dtype::INT64) {
                continue;
            }
            // the value AT THE COLUMN'S SCALE, exactly - one the column
            // cannot hold matches no row, and the scan answers that
            let v = self.eval(val)?;
            let null = matches!(v, Value::Null);
            let (raw, sc) = match num_parts(&v) {
                Some(p) => p,
                None if null => (0, 0),
                None => continue,
            };
            let Some(r) = exe_rescale(raw, sc, d.scale) else { continue };
            if null || exe_rescale(r, d.scale, sc) != Some(raw) {
                // a value the column cannot hold, or NULL, equals no row: with an
                // index on the column the engine's retrieval finds nothing
                // and no other conjunct is evaluated - answer that, rather
                // than scan the whole relation to learn it
                let indexed = irt.live_entries().any(|e| {
                    e.key_count == 1
                        && !e.is_dropping(Some(&tips))
                        && btw::index_segments(self.file, self.page_size, rel, e.id, 1).is_some_and(|(segs, flags)| {
                            flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) == 0
                                && segs.first().map(|s| s.0 as usize) == Some(fid)
                        })
                });
                if indexed {
                    return Ok(Some(Vec::new()));
                }
                continue;
            }
            let key_value = mk_num(r, d.scale);
            for e in irt.live_entries() {
                if e.key_count != 1 || e.is_dropping(Some(&tips)) {
                    continue;
                }
                let Some((segs, flags)) = btw::index_segments(self.file, self.page_size, rel, e.id, 1) else { continue };
                if flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) != 0 || segs.first().map(|s| s.0 as usize) != Some(fid) {
                    continue;
                }
                let desc = flags & btw::IRT_DESCENDING != 0;
                let seg = btw::KeySeg { itype: segs[0].1, value: &key_value, scale: d.scale, charset: 0 };
                let Some((key, _)) = btw::build_index_key(&[seg], desc, flags & btw::IRT_UNIQUE != 0) else { continue };
                let Some(hits) = fire_crab_ods::btr::lookup_key(self.file, self.page_size, rel, e.id, &key, desc) else { continue };
                self.keyed_contexts.insert(context);
                let w = self.wanted(context, name);
                let mine = if written {
                    match self.written_with(rel, fid, d.scale, r) {
                        Some(mine) => mine,
                        None => return Ok(None),
                    }
                } else {
                    Vec::new()
                };
                let found = self.fetch_by_recno(rel, formats, hits.into_iter().map(|(_, n)| n).collect(), w.as_deref().map(|v| v.as_slice()))?;
                return Ok(Some(if written { self.through_written(rel, found, mine) } else { found }));
            }
        }
        // A LIST OF VALUES: the rows of each, in the order they are stored
        for c in &cs {
            let Bool::InList(Expr::Field(cx, field), list) = c else { continue };
            if *cx != context || !list.iter().all(&key_value) {
                continue;
            }
            let Some(fid) = fids.get(field.trim_end()).copied() else { continue };
            let Some(d) = descs.get(fid) else { continue };
            if !matches!(d.dtype, fire_crab_ods::format::dtype::SHORT | fire_crab_ods::format::dtype::LONG | fire_crab_ods::format::dtype::INT64) {
                continue;
            }
            let index = irt.live_entries().filter(|e| e.key_count == 1 && !e.is_dropping(Some(&tips))).find_map(|e| {
                let (segs, flags) = btw::index_segments(self.file, self.page_size, rel, e.id, 1)?;
                let plain = flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) == 0;
                (plain && segs.first()?.0 as usize == fid).then(|| (e.id, segs[0].1, flags))
            });
            let Some((id, itype, flags)) = index else { continue };
            let desc = flags & btw::IRT_DESCENDING != 0;
            let mut keys = Vec::new();
            for e in list {
                let v = self.eval(e)?;
                match num_parts(&v) {
                    // (one the column cannot hold equals no row, nor does NULL)
                    Some((raw, sc)) => keys.extend(exe_rescale(raw, sc, d.scale).filter(|r| exe_rescale(*r, d.scale, sc) == Some(raw))),
                    None if matches!(v, Value::Null) => {}
                    None => return Ok(None),
                }
            }
            keys.sort_unstable();
            keys.dedup();
            let (mut hits, mut mine) = (Vec::new(), Vec::new());
            for r in keys {
                let value = mk_num(r, d.scale);
                let seg = btw::KeySeg { itype, value: &value, scale: d.scale, charset: 0 };
                let Some((key, _)) = btw::build_index_key(&[seg], desc, flags & btw::IRT_UNIQUE != 0) else { return Ok(None) };
                let Some(found) = fire_crab_ods::btr::lookup_key(self.file, self.page_size, rel, id, &key, desc) else { return Ok(None) };
                hits.extend(found.into_iter().map(|(_, n)| n));
                if written {
                    let Some(own) = self.written_with(rel, fid, d.scale, r) else { return Ok(None) };
                    mine.extend(own);
                }
            }
            hits.sort_unstable();
            hits.dedup();
            self.keyed_contexts.insert(context);
            let w = self.wanted(context, name);
            let found = self.fetch_by_recno(rel, formats, hits, w.as_deref().map(|v| v.as_slice()))?;
            return Ok(Some(if written { self.through_written(rel, found, mine) } else { found }));
        }
        if !ranges || written {
            return Ok(None);
        }
        // NO EQUALITY: a RANGE over one column - `<`, `<=`, `>`, `>=` (BETWEEN
        // compiles to two of them) - through an ASCENDING plain index, whose
        // keys are order-preserving: one band [lo, hi]. A bound the column
        // cannot hold exactly, a descending index (its complemented keys
        // swap the band) and a mix of columns keep the scan.
        let mut bounds: std::collections::HashMap<usize, (Option<(Value, bool)>, Option<(Value, bool)>)> =
            std::collections::HashMap::new();
        // (a BETWEEN that reaches here as its own node - `K BETWEEN ? AND ?`
        // straight from DSQL - is the same two bounds: it used to keep the
        // scan, 19 ms where its `>= AND <=` spelling took 2)
        let mut tests: Vec<(&String, &Expr, u8)> = Vec::new();
        for c in &cs {
            match c {
                Bool::Cmp(op, x, y) => match (x, y) {
                    (Expr::Field(cx, f), v) if *cx == context && key_value(v) => tests.push((f, v, *op)),
                    (v, Expr::Field(cx, f)) if *cx == context && key_value(v) => {
                        // mirrored: `5 < K` is `K > 5`
                        let m = match *op {
                            blr::LSS => blr::GTR,
                            blr::LEQ => blr::GEQ,
                            blr::GTR => blr::LSS,
                            blr::GEQ => blr::LEQ,
                            o => o,
                        };
                        tests.push((f, v, m));
                    }
                    _ => {}
                },
                Bool::Between(Expr::Field(cx, f), lo, hi) if *cx == context && key_value(lo) && key_value(hi) => {
                    tests.push((f, lo, blr::GEQ));
                    tests.push((f, hi, blr::LEQ));
                }
                _ => {}
            }
        }
        for (field, val, op) in tests {
            if !matches!(op, blr::LSS | blr::LEQ | blr::GTR | blr::GEQ) {
                continue;
            }
            let Some(fid) = fids.get(field.trim_end()).copied() else { continue };
            let Some(d) = descs.get(fid) else { continue };
            // a TEXT bound: the engine's own band, both ends the literal's
            // key and inclusive (the filter decides the equal keys). The
            // comparison pads with blanks and the key strips them, so
            // the band is part of the answer - measured on 2182, the
            // indexed `V < 'AAAB'` leaves out a stored `'AAAB' ||
            // ASCII_CHAR(1)` that is less than 'AAAB' and that its
            // NATURAL scan returns. ASCII only (a charset decides other
            // bytes), and no byte below the blank (the lower bound would
            // then lose rows the engine's does not).
            if matches!(d.dtype, fire_crab_ods::format::dtype::TEXT | fire_crab_ods::format::dtype::VARYING) {
                let v = self.eval(val)?;
                let Value::Text(s) = &v else { continue };
                if !s.is_ascii() || s.bytes().any(|b| b < b' ') {
                    continue;
                }
                let e = bounds.entry(fid).or_insert((None, None));
                let slot = if matches!(op, blr::GTR | blr::GEQ) { &mut e.0 } else { &mut e.1 };
                let lower = matches!(op, blr::GTR | blr::GEQ);
                let take = match slot.as_ref() {
                    None => true,
                    Some((cv, _)) => match value_cmp(&v, cv) {
                        Some(std::cmp::Ordering::Greater) => lower,
                        Some(std::cmp::Ordering::Less) => !lower,
                        _ => false,
                    },
                };
                if take {
                    *slot = Some((v, true));
                }
                continue;
            }
            if !matches!(d.dtype, fire_crab_ods::format::dtype::SHORT | fire_crab_ods::format::dtype::LONG | fire_crab_ods::format::dtype::INT64) {
                continue;
            }
            let v = self.eval(val)?;
            let Some((raw, sc)) = num_parts(&v) else { continue };
            let Some(r) = exe_rescale(raw, sc, d.scale) else { continue };
            if exe_rescale(r, d.scale, sc) != Some(raw) {
                continue;
            }
            let kv = mk_num(r, d.scale);
            let e = bounds.entry(fid).or_insert((None, None));
            // the TIGHTER bound wins; a tie keeps the exclusive one
            let tighter = |cur: &Option<(Value, bool)>, new: &Value, incl: bool, lower: bool| -> bool {
                match cur {
                    None => true,
                    Some((cv, ci)) => match value_cmp(new, cv) {
                        Some(std::cmp::Ordering::Greater) => lower,
                        Some(std::cmp::Ordering::Less) => !lower,
                        Some(std::cmp::Ordering::Equal) => *ci && !incl,
                        None => false,
                    },
                }
            };
            match op {
                blr::GTR | blr::GEQ => {
                    let incl = op == blr::GEQ;
                    if tighter(&e.0, &kv, incl, true) {
                        e.0 = Some((kv, incl));
                    }
                }
                _ => {
                    let incl = op == blr::LEQ;
                    if tighter(&e.1, &kv, incl, false) {
                        e.1 = Some((kv, incl));
                    }
                }
            }
        }
        for (fid, (lo, hi)) in bounds {
            let Some(d) = descs.get(fid) else { continue };
            for e in irt.live_entries() {
                if e.key_count != 1 || e.is_dropping(Some(&tips)) {
                    continue;
                }
                let Some((segs, flags)) = btw::index_segments(self.file, self.page_size, rel, e.id, 1) else { continue };
                if flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION | btw::IRT_DESCENDING) != 0
                    || segs.first().map(|s| s.0 as usize) != Some(fid)
                {
                    continue;
                }
                let text_col = matches!(d.dtype, fire_crab_ods::format::dtype::TEXT | fire_crab_ods::format::dtype::VARYING);
                if text_col && !matches!(segs[0].1, btw::IDX_STRING | btw::IDX_METADATA) {
                    continue; // a collated key is not the literal's bytes
                }
                let key = |v: &Value| -> Option<Vec<u8>> {
                    let seg = btw::KeySeg { itype: segs[0].1, value: v, scale: d.scale, charset: 0 };
                    btw::build_index_key(&[seg], false, flags & btw::IRT_UNIQUE != 0).map(|(k, _)| k)
                };
                let lo_k = match &lo {
                    Some((v, i)) => match key(v) { Some(k) => Some((k, *i)), None => continue },
                    None => None,
                };
                let hi_k = match &hi {
                    Some((v, i)) => match key(v) { Some(k) => Some((k, *i)), None => continue },
                    None => None,
                };
                let Some(hits) = fire_crab_ods::btr::lookup_range(
                    self.file,
                    self.page_size,
                    rel,
                    e.id,
                    lo_k.as_ref().map(|(k, i)| (k.as_slice(), *i)),
                    hi_k.as_ref().map(|(k, i)| (k.as_slice(), *i)),
                    false,
                ) else {
                    continue;
                };
                // (what reads them itself takes their numbers: [Exec::plain_totals])
                if let Some(numbers @ None) = &mut self.hits {
                    *numbers = Some(hits.into_iter().map(|(_, n)| n).collect());
                    return Ok(Some(Vec::new()));
                }
                let w = self.wanted(context, name);
                return Ok(Some(self.fetch_by_recno(rel, formats, hits.into_iter().map(|(_, n)| n).collect(), w.as_deref().map(|v| v.as_slice()))?));
            }
        }
        Ok(None)
    }

    /// The records at `recnos` (ascending, deduplicated) that the current
    /// read view sees, presented through the newest format - the per-record
    /// fetch an index retrieval needs, in record-number order.
    fn fetch_by_recno(
        &mut self,
        rel: u16,
        formats: &[(u8, Vec<fire_crab_ods::Descriptor>)],
        recnos: Vec<u64>,
        wanted: Option<&[bool]>,
    ) -> Result<Vec<RowHit>, String> {
        let newest_defaults = self.newest_defaults(rel);
        let mut out = Vec::new();
        self.each_by_recno(rel, recnos, &mut |v, recno| {
            // only the fields the request reads, as a scan presents them
            // ([Exec::wanted]): the others ride as NULL, never looked at
            let row = match wanted {
                Some(w) => fire_crab_ods::format::present_record_wanted(&v.image, v.format, formats, &newest_defaults, w),
                None => fire_crab_ods::format::present_record(&v.image, v.format, formats, &newest_defaults),
            };
            out.push(RowHit { row, recno, txn: v.txn });
        })?;
        if out.iter().any(|h| h.row.iter().any(|x| matches!(x, Value::OutOfRange))) {
            return Err("an out-of-range presentation unconverted".into());
        }
        Ok(out)
    }

    /// ...each handed on as it is read.
    fn each_by_recno(&mut self, rel: u16, mut recnos: Vec<u64>, each: &mut dyn FnMut(fire_crab_ods::tra::VisibleVersion, u64)) -> Result<(), String> {
        recnos.sort_unstable();
        recnos.dedup();
        let tips = self.tip_chain()?;
        let file = self.file;
        let page_size = self.page_size;
        let (own, snap) = READ_AS.with(|r| match &*r.borrow() {
            Some((o, s)) => (o.clone(), s.clone()),
            None => (fire_crab_ods::tra::OwnTx::none(), None),
        });
        // a record's page is its pointer page's slot (`dpm::page_of`) - not
        // a map of every data page of the relation, each decoded, built to
        // fetch the one row a key lookup found (two fifths of a body's
        // 20000-lookup loop). The numbers come SORTED, so a range's hits
        // run page by page: the page is found and decoded once per run,
        // not once per hit (a quarter of an index range was finding and
        // decoding the same page again - perf, 2026-12-26).
        let per_dp = fire_crab_ods::format::max_recs_per_dp(page_size);
        let mut cur: Option<(u64, Option<DataPage<'_>>)> = None;
        for recno in recnos {
            let seq = recno / per_dp;
            if cur.as_ref().map(|(s, _)| *s) != Some(seq) {
                let dp = fire_crab_ods::dpm::page_of(file, page_size, rel, recno)
                    .and_then(|(page_no, _)| fire_crab_ods::page_at(file, page_size, page_no))
                    .and_then(DataPage::decode);
                cur = Some((seq, dp));
            }
            let Some((_, Some(dp))) = cur.as_ref() else { continue };
            let Some(r) = dp.record((recno % per_dp) as u16) else { continue };
            // the SCAN's filter exactly (ods::tra::visible_rows_as): a chain
            // head only - NOT `is_primary_record`, which also turns away a
            // DELETE STUB whose back version is the row a savepoint undo
            // restored (savepointtx: the indexed count answered 0 for it)
            {
                use fire_crab_ods::data::flags;
                if r.flags & (flags::CHAIN | flags::BLOB | flags::FRAGMENT) != 0 {
                    continue;
                }
            }
            let v = match fire_crab_ods::tra::visible_version_2pc(file, page_size, &r, &tips, &own, false, snap.as_ref()) {
                Ok(Some(v)) => v,
                Ok(None) => continue,
                Err(_) => return Err("a limbo record unconverted".into()),
            };
            fire_crab_ods::relstats::idx(rel, 1);
            each(v, recno);
        }
        Ok(())
    }

    /// The committed-visibility scan of one relation.
    /// The row a modify or an erase is about to write: the frame its
    /// loop is on. A write under ANOTHER open loop - `FOR SELECT .. DO
    /// UPDATE ..` - is the same here as in the engine unless that cursor
    /// READS what is written: the engine fetches its rows one at a time,
    /// after this write, and this executor has them all before the
    /// first. So it refuses where a cursor around the writing loop names
    /// the relation anywhere in its rse, or calls a function (which may
    /// read anything) - the rule a store under a cursor goes by.
    /// VIO_writelock: the record the cursor stands on gets a new version,
    /// its data unchanged, owned by this transaction - through the update
    /// conflict check a write takes (`prepare_update`), with no trigger,
    /// no constraint and no count. A record already this request's needs
    /// nothing more.
    fn writelock(&mut self, relation: &str, context: u8) -> Result<(), String> {
        let f = self
            .frames
            .iter()
            .rfind(|f| f.context == context)
            .ok_or_else(|| format!("context {} not bound", context))?;
        let Some(recno) = f.recno else {
            return Err("a locked row that is no record".into());
        };
        if recno >= NEW_RECORD {
            return Ok(());
        }
        let row = (*f.row).clone();
        let rel = resolve_relation(self.file, self.page_size, relation)
            .ok_or_else(|| format!("relation {} not found", relation))?;
        if self.overlay.get(&rel).is_some_and(|o| o.contains_key(&recno)) {
            return Ok(());
        }
        self.writable(relation)?;
        self.conflict(rel, recno)?;
        self.follow(rel, recno, Some(&row));
        let row = std::sync::Arc::new(row);
        self.changes.push(Change { relation: relation.to_string(), recno: Some(recno), row: Some(row.clone()), placed: None });
        self.overlay_put(rel, recno, Some(row));
        self.locked.insert((rel, recno));
        self.forget_reads();
        Ok(())
    }

    /// The MERGEs under `merges` are the ones still running.
    fn merge_over(&mut self, merges: usize) {
        self.merged.truncate(merges);
        self.begun.truncate(merges);
    }

    /// `f` over the tables as the MERGE running saw them when it began, where
    /// what is evaluated is its branch's (`of_branch`) and reads any.
    fn as_begun<T>(&mut self, of_branch: bool, f: impl FnOnce(&mut Self) -> Result<T, String>) -> Result<T, String> {
        if !of_branch || self.as_begun || !matches!(self.begun.last(), Some(Some(_))) {
            return f(self);
        }
        self.change_seen();
        let r = f(self);
        self.change_seen();
        r
    }

    /// The tables as they are, and as the MERGE began with them, change places.
    fn change_seen(&mut self) {
        let Some(mut seen) = self.begun.last_mut().and_then(|b| b.take()) else { return };
        self.change_with(&mut seen);
        if let Some(b) = self.begun.last_mut() {
            *b = Some(seen);
        }
        self.as_begun = !self.as_begun;
    }

    fn change_with(&mut self, seen: &mut Seen) {
        std::mem::swap(&mut self.overlay, &mut seen.overlay);
        std::mem::swap(&mut self.stored, &mut seen.stored);
        std::mem::swap(&mut self.written_keys, &mut seen.written_keys);
        self.change_kept(&mut seen.kept);
    }

    fn change_kept(&mut self, kept: &mut KeptReads) {
        std::mem::swap(&mut self.invariant_rows, &mut kept.invariant_rows);
        std::mem::swap(&mut self.any_probes, &mut kept.any_probes);
        std::mem::swap(&mut self.any_seen, &mut kept.any_seen);
        std::mem::swap(&mut self.fixed_values, &mut kept.fixed_values);
    }

    /// A write of a MERGE (`own`) or of another statement is done ([merge_counts]).
    fn merge_did(&self, own: bool, (ins, upd, del): (i32, i32, i32)) {
        let counted = match own {
            true => self.merged.len() == 1,
            false => self.merged.is_empty() && self.trigger_depth == 0 && FN_DEPTH.with(|c| c.get()) == 0,
        };
        if counted {
            MERGED.with(|m| {
                let (i, u, d) = m.get();
                m.set((i + ins, u + upd, d + del));
            });
        }
    }

    fn row_to_write(&mut self, relation: &str, context: u8) -> Result<(u16, u64, Vec<Value>), String> {
        if self.for_depth != 1 {
            let named = format!("{:?}", relation);
            // (the last one open is the writing loop's own)
            let around = &self.open_rses[..self.open_rses.len().saturating_sub(1)];
            if around.iter().zip(&self.readings).any(|(t, r)| match r {
                Some(r) => r.meets(&named),
                None => t.contains(named.as_str()) || t.contains("Function("),
            }) {
                return Err("a write under a cursor that reads the relation written - unconverted".into());
            }
        }
        let f = self
            .frames
            .iter()
            .rfind(|f| f.context == context)
            .ok_or_else(|| format!("context {} not bound", context))?;
        let recno = f.recno.ok_or("a write to a row that is no record")?;
        // ForNode::checkRecordUpdated
        if std::mem::take(&mut self.merge_write) && self.merged.last_mut().is_some_and(|m| !m.insert(recno)) {
            return Err(MERGE_DUP.into());
        }
        let row = (*f.row).clone();
        let rel = resolve_relation(self.file, self.page_size, relation)
            .ok_or_else(|| format!("relation {} not found", relation))?;
        Ok((rel, recno, row))
    }

    /// The type of an expression where its VALUE does not say it - an
    /// integer here carries no width. INT128 where a factor is a BIGINT
    /// (DSC_multiply_result) or a term an INT128.
    fn int128_typed(&self, e: &Expr) -> Option<bool> {
        let d = expr_desc(self.file, self.page_size, &self.msg_slots, &self.var_slots, &self.frames, e)?;
        Some(d.dtype == fire_crab_ods::format::dtype::INT128)
    }

    /// The error of a value its integer target cannot hold: the
    /// conversion's *numeric value is out of range* - or, of an
    /// INT128-typed one, the integer overflow under isc_arith_except
    /// (`Int128::toInt64`). A type this executor cannot derive declines.
    /// (Into a SMALLINT the INT128 goes by `toInteger` first: one that
    /// fits an INTEGER and not the SMALLINT is the conversion's error
    /// again - cvt.cpp's CVT_get_short over CVT_get_long.)
    fn narrowing_error(&self, from: &Expr, slot: &MsgSlot, v: &Value) -> String {
        let in_i32 = num_parts(v)
            .and_then(|(raw, sc)| exe_rescale(raw, sc, slot.scale))
            .is_some_and(|r| i32::try_from(r).is_ok());
        match self.int128_typed(from) {
            Some(true) if slot.dtype == blr::DT_SHORT && in_i32 => "numeric value is out of range".into(),
            Some(true) => INT128_NARROWED.into(),
            Some(false) => "numeric value is out of range".into(),
            None => NARROWED_UNKNOWN.into(),
        }
    }

    /// The cursors from `open` on are closed.
    fn cursors_closed(&mut self, open: usize) {
        self.open_rses.truncate(open);
        self.readings.truncate(open);
    }

    /// Does an index serve the condition? The retrieval takes a comparison of
    /// an index's first column with a value; the engine's choice among the
    /// forms beyond the plain ones is not worked out here.
    fn served(&self, table: &Table, context: u8, b: Option<&Bool>) -> Served {
        use fire_crab_ods::btw;
        let mut cs = Vec::new();
        conjuncts_of(b, &mut cs);
        let mut first = std::collections::HashSet::new();
        let mut any = std::collections::HashSet::new();
        if let Some(irt) = fire_crab_ods::btr::find_index_root(self.file, self.page_size, table.rel) {
            for e in irt.live_entries() {
                match btw::index_segments(self.file, self.page_size, table.rel, e.id, e.key_count as usize) {
                    Some((segs, flags)) if flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) == 0 => {
                        first.extend(segs.first().map(|s| s.0 as usize));
                        any.extend(segs.iter().map(|s| s.0 as usize));
                    }
                    _ => return if cs.is_empty() { Served::No } else { Served::Unknown },
                }
            }
        }
        let fid = |f: &str| table.fids.get(f.trim_end()).copied();
        let keyed = |e: &Expr| matches!(e, Expr::Field(c, f) if *c == context && fid(f).is_some_and(|f| first.contains(&f)));
        // (a subquery that reads no outer row is a value: the index is read by
        // what it comes to when the loop begins)
        let value = |e: &Expr| match e {
            Expr::Via(r, a, b) => fixed_via(r, a, b).is_some(),
            e => !format!("{:?}", e).contains("Field("),
        };
        fn leaf(b: &Bool, keyed: &dyn Fn(&Expr) -> bool, value: &dyn Fn(&Expr) -> bool) -> Option<bool> {
            Some(match b {
                Bool::Cmp(op, x, y) if matches!(*op, blr::EQL | blr::GTR | blr::GEQ | blr::LSS | blr::LEQ) => {
                    if keyed(x) && value(y) || keyed(y) && value(x) {
                        true
                    } else if matches!((x, y), (Expr::Field(..), v) | (v, Expr::Field(..)) if value(v)) || !matches!(x, Expr::Field(..)) && !matches!(y, Expr::Field(..)) {
                        false
                    } else {
                        return None;
                    }
                }
                Bool::Cmp(op, ..) if *op == blr::NEQ => false,
                Bool::Between(x, lo, hi) if keyed(x) && value(lo) && value(hi) => true,
                Bool::Missing(x) if keyed(x) => true,
                Bool::Starting(x, v) if keyed(x) && value(v) => true,
                Bool::InList(x, l) if keyed(x) && l.iter().all(value) => true,
                Bool::Or(x, y) => match (leaf(x, keyed, value), leaf(y, keyed, value)) {
                    (Some(true), Some(true)) => true,
                    (Some(false), _) | (_, Some(false)) => false,
                    _ => return None,
                },
                _ => return None,
            })
        }
        let mut by = Vec::new();
        for c in cs {
            let mut w = FieldWalker::default();
            w.boolean(c);
            if !w.exact.values().flatten().any(|f| fid(f).is_none_or(|f| any.contains(&f))) {
                continue;
            }
            match leaf(c, &keyed, &value) {
                Some(true) => by.push(c.clone()),
                Some(false) => {}
                None => return Served::Unknown,
            }
        }
        if by.is_empty() {
            Served::No
        } else {
            Served::By(by)
        }
    }

    fn facts_of(&mut self, rse: &Rse, body: &Stmt) -> std::sync::Arc<LoopFacts> {
        let at = rse as *const Rse as usize;
        match self.kept.get(&at) {
            Some((facts, _)) => facts.clone(),
            None => self.loop_facts.entry(at).or_insert_with(|| loop_facts(rse, body).into()).clone(),
        }
    }

    /// May a loop over a join go through its rows as they are found? The
    /// join's sides are read when it begins either way; the conditions are
    /// then asked between the turns of the body, which may not move them.
    fn walks(&mut self, rse: &Rse, body: &Stmt) -> bool {
        if !matches!(rse.stream, Stream::Join { .. } | Stream::Derived(_)) || rse.first.is_some() || rse.skip.is_some() || self.part.is_some() {
            return false;
        }
        let facts = self.facts_of(rse, body);
        let stores = match body {
            Stmt::Store { sets, .. } => !sets.iter().any(|(e, _)| holds_subquery(e)),
            _ => !facts.outside,
        };
        stores && !facts.moving && facts.walks
    }

    /// The pairs of a MERGE, before its conditions.
    fn open_unjudged(&mut self, rse: &Rse, body: &Stmt) -> Result<Vec<Vec<StreamFrame>>, String> {
        let pairs = Rse { boolean: None, ..rse.clone() };
        if self.calls_a_reader(&loop_facts(&pairs, body), body)? {
            return Err("a MERGE whose source or ON calls a function that reads tables - unconverted".into());
        }
        self.copied(&pairs, |ex, r| ex.open_rse(r))
    }

    /// Does the loop's query call a function whose value the body may move:
    /// one that reads a table the body writes? Where it is not known what the
    /// body writes, or the function reads, it does.
    fn calls_a_reader(&mut self, facts: &LoopFacts, body: &Stmt) -> Result<bool, String> {
        if facts.calls.is_empty() {
            return Ok(false);
        }
        let written = self.written_by(body);
        let mut seen = Vec::new();
        for call in &facts.calls {
            if self.function_reads(call, written.as_deref(), &mut seen)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The tables a loop's body writes, where that is all it does to any: no
    /// routine called, no trigger fired.
    fn written_by(&mut self, body: &Stmt) -> Option<Vec<String>> {
        let text = format!("{:?}", body);
        if ["CallSub(", "Function(", "Procedure {"].iter().any(|w| text.contains(w)) && !self.calls_only_readers(&text) {
            return None;
        }
        let mut out: Vec<String> = Vec::new();
        for verb in ["Modify { relation: ", "Erase { relation: ", "Store { relation: "] {
            for (i, _) in text.match_indices(verb) {
                let name = quoted_debug(&text[i + verb.len()..])?;
                if !out.contains(&name) {
                    out.push(name);
                }
            }
        }
        if out.is_empty() || out.iter().any(|n| self.names_view(n) || self.table(n).is_none()) {
            return None;
        }
        out.iter().all(|n| self.writable(n).is_ok_and(|w| w.triggers.is_empty() && w.referred.is_empty())).then_some(out)
    }

    fn names_view(&self, name: &str) -> bool {
        let (file, ps) = (self.file, self.page_size);
        fire_crab_ods::memo::memo(file, "exe::view_names", "", || std::rc::Rc::new(views::view_names(file, ps))).contains(name)
    }

    /// Are the calls in this text all of stored functions that write nothing?
    fn calls_only_readers(&self, text: &str) -> bool {
        // ([called_function] takes no other)
        let (file, ps) = (self.file, self.page_size);
        !text.contains("CallSub(")
            && !text.contains("SubFunction(")
            && calls_in(text).iter().all(|c| match c {
                Callee::Nested(_) => false,
                Callee::Function(n) => called_routine(file, ps, false, n).is_ok(),
                Callee::Procedure(n) => called_routine(file, ps, true, n).is_ok(),
            })
    }

    fn function_reads(&mut self, call: &Callee, written: Option<&[String]>, seen: &mut Vec<Callee>) -> Result<bool, String> {
        let (text, reads) = match call {
            Callee::Nested(name) => match self.subs.iter().find(|s| s.function && s.name == *name) {
                Some(s) => (format!("{:?}", s.request.body), views::relations_read(&s.request.body)),
                None => return Ok(true),
            },
            Callee::Function(name) | Callee::Procedure(name) => {
                if seen.contains(call) {
                    return Ok(false);
                }
                let called = called_routine(self.file, self.page_size, matches!(call, Callee::Procedure(_)), name)?;
                seen.push(call.clone());
                (called.text.clone(), called.reads.clone())
            }
        };
        let calls = calls_in(&text);
        let Some(written) = written else { return Ok(text.contains("Rse {") || !calls.is_empty()) };
        if text.contains("CallSub(") {
            return Ok(true);
        }
        for n in reads {
            if self.names_view(&n) || self.table(&n).is_none() || written.contains(&n) {
                return Ok(true);
            }
        }
        for c in &calls {
            if self.function_reads(c, Some(written), seen)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Are a loop's rows sorted, and so all read and judged before the first
    /// of them is there? In the order of an index they are not.
    fn sorted_before(&mut self, rse: &Rse) -> bool {
        // (a DISTINCT over a function's value is a sort of its own)
        if rse.project.iter().any(|e| !matches!(e, Expr::Field(..))) {
            return true;
        }
        let Some(first) = rse.sort.first() else { return false };
        if !matches!(first.expr, Expr::Field(..)) {
            // (an index may hold an expression, too)
            let tables = views::relations_of_query(rse);
            return tables.iter().all(|t| {
                self.table(t).is_some_and(|t| !fire_crab_ods::btr::find_index_root(self.file, self.page_size, t.rel).is_some_and(|irt| {
                    irt.live_entries().any(|e| {
                        fire_crab_ods::btw::index_segments(self.file, self.page_size, t.rel, e.id, e.key_count as usize)
                            .is_none_or(|(_, flags)| flags & fire_crab_ods::btw::IRT_EXPRESSION != 0)
                    })
                }))
            });
        }
        let bare = Rse { boolean: None, first: None, skip: None, ..rse.clone() };
        matches!(self.how_fetched(&bare), Ok(Some(Walk { along: None, sorted: true, .. })))
    }

    /// How a loop over these rows is read, where this executor knows it.
    fn reading_of(&mut self, rse: &Rse, body: &Stmt, bindings: &[Vec<StreamFrame>]) -> Result<Option<Reading>, String> {
        // (a MERGE has all its pairs before the first of them is written, and
        // its own conditions do not see what it writes)
        if matches!(body, Stmt::Merge(..)) {
            return Ok(Some(Reading { fixed: true, ..Default::default() }));
        }
        let facts = self.facts_of(rse, body);
        // (a function's value moves with what the body writes)
        let moving = facts.moving || facts.writes && !bindings.is_empty() && self.calls_a_reader(&facts, body)?;
        let called = moving && !facts.moving;
        if called && !rse.lock && self.sorted_before(rse) {
            return Ok(Some(Reading { fixed: true, ..Default::default() }));
        }
        if called && (!facts.one || rse.lock || !rse.sort.is_empty()) {
            return Err("a loop that writes, its query calling a function that reads tables - unconverted".into());
        }
        if facts.outside && !called {
            return Ok(None);
        }
        if !moving && !facts.suspends {
            return Ok(Some(Reading { fixed: true, ..Default::default() }));
        }
        if facts.moving && !facts.writes && !rse.sort.is_empty() {
            if let (false, Some(Fetched::OneByOne(rows, asked, 0))) = (rse.lock, self.as_fetched(rse)?) {
                return Ok(Some(Reading { ahead: Some((rows.into_iter(), asked)), ..Default::default() }));
            }
        }
        let (true, Stream::Relation { name, context }) = (facts.simple || called, &rse.stream) else { return Ok(None) };
        let unknown = || match called {
            true => Err("a loop that writes, by a function that reads tables, in an order that is not known - unconverted".into()),
            false => Ok(None),
        };
        let Some(table) = self.table(name) else { return unknown() };
        let mut reading = Reading { rel: table.rel, moving, again: Some(facts.again.clone()), ..Default::default() };
        if facts.again.contains("Union {") {
            reading.image = Some(self.overlay.clone());
        }
        if !rse.sort.is_empty() {
            // (in the order of an index the records are fetched one by one;
            // so are the long ones after a sort, by their keys)
            let by = Bool::Missing(rse.sort[0].expr.clone());
            let long = table.descs.iter().map(|d| d.length as usize).sum::<usize>() > 1000;
            reading.fixed = !long && matches!(rse.sort[0].expr, Expr::Field(..)) && !matches!(self.served(&table, *context, Some(&by)), Served::By(_));
            return Ok(reading.fixed.then_some(reading));
        }
        let place = |b: &Vec<StreamFrame>| match b.as_slice() {
            [f] => f.recno.filter(|n| *n < NEW_RECORD),
            _ => None,
        };
        if !bindings.iter().all(|b| place(b).is_some()) || !bindings.windows(2).all(|w| place(&w[0]) < place(&w[1])) {
            return unknown();
        }
        if moving {
            // (an index has given its records when the loop begins)
            let by = match self.served(&table, *context, rse.boolean.as_ref()) {
                Served::No => Vec::new(),
                Served::By(by) => by,
                Served::Unknown => return unknown(),
            };
            let all = by.into_iter().reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
            let listed: std::collections::HashSet<u64> = bindings.iter().filter_map(place).collect();
            for b in self.open_stream(&rse.stream, all.as_ref(), &[])? {
                let Some(n) = place(&b) else { return unknown() };
                if listed.contains(&n) {
                    continue;
                }
                if let Some(c) = &all {
                    if self.with_binding(&b, |ex| ex.bool_eval(c))? != Some(true) {
                        continue;
                    }
                }
                reading.others.extend(b.into_iter().map(|f| (n, f)));
            }
        }
        if called {
            reading.once = self.asked_once(rse, *context)?;
        }
        for (key, (then, v)) in &self.fixed_values {
            let vars = self.fixed.get(key).cloned().flatten();
            if vars.is_some_and(|vars| vars.iter().zip(then).all(|(n, v)| self.variables.get(*n as usize) == Some(v))) {
                reading.values.insert(*key, (then.clone(), v.clone()));
            }
        }
        Ok(Some(reading))
    }

    /// The subqueries of a loop's condition that call: one that reads nothing
    /// of the row is asked once, a scalar one that does at each row (measured).
    /// An EXISTS or an IN tied to the row by an equality may be hashed - asked
    /// once - or not: that is not worked out here.
    fn asked_once(&mut self, rse: &Rse, context: u8) -> Result<Option<Box<Once>>, String> {
        let mut w = FieldWalker { nodes: Some(Vec::new()), ..Default::default() };
        rse.boolean.iter().for_each(|b| w.boolean(b));
        let mut cs = Vec::new();
        conjuncts_of(rse.boolean.as_ref(), &mut cs);
        let joined = |at: usize| cs.iter().any(|c| matches!(c, Bool::Quantified { rse, .. } if &**rse as *const Rse as usize == at));
        let (mut nodes, mut again) = (std::collections::HashMap::new(), Vec::new());
        for n in w.nodes.into_iter().flatten().filter(|n| !n.calls.is_empty() || n.deeper) {
            let once = match &n.row {
                Some((row, compared)) => {
                    if *compared {
                        again.push(n.at);
                    }
                    row.len() == 1 && row.contains(&context) && joined(n.at)
                }
                None => !n.reads.contains(&context),
            };
            if once {
                nodes.insert(n.at, None);
            } else if n.row.is_some() || n.deeper || !n.scalar && (n.equal.contains(&context) || !n.calls.iter().all(|c| c.contains(&context))) {
                return Err("a loop that writes, a subquery of its condition calling a routine that reads tables - unconverted".into());
            }
        }
        Ok((!nodes.is_empty()).then(|| {
            Box::new(Once { nodes, again, start: Box::new(Seen { overlay: self.overlay.clone(), stored: self.stored.clone(), ..Default::default() }) })
        }))
    }

    /// What `f` answers where the subquery `key` is one of [Once]; `kept`:
    /// that is the same for every row.
    fn once_for_loop(&mut self, key: usize, kept: bool, f: impl FnOnce(&mut Self) -> Result<Value, String>) -> Result<Option<Value>, String> {
        let Some(mut once) = self.once.take_if(|o| o.nodes.contains_key(&key)) else { return Ok(None) };
        if let Some(Some(v)) = once.nodes.get(&key).cloned() {
            self.once = Some(once);
            return Ok(Some(v));
        }
        self.change_with(&mut once.start);
        let was = std::mem::replace(&mut self.as_begun, false);
        let v = f(self);
        self.as_begun = was;
        self.change_with(&mut once.start);
        if let (Ok(v), true) = (&v, kept) {
            once.nodes.insert(key, Some(v.clone()));
        }
        self.once = Some(once);
        v.map(Some)
    }

    /// Do these assignments call a routine that reads what the body writes?
    fn sets_call_a_reader(&mut self, sets: &[(Expr, String)], body: &Stmt) -> Result<bool, String> {
        let text = format!("{:?}", sets);
        let calls = calls_in(&text);
        if calls.is_empty() {
            return Ok(false);
        }
        let written = self.written_by(body);
        let mut seen = Vec::new();
        for call in &calls {
            if self.function_reads(call, written.as_deref(), &mut seen)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// How the engine comes by the rows of a query whose variables change
    /// while it is read, where that is known: a query over one relation.
    fn as_fetched(&mut self, rse: &Rse) -> Result<Option<Fetched>, String> {
        Ok(match self.how_fetched(rse)? {
            None => None,
            Some(Walk { sorted: true, .. }) => Some(Fetched::AtOnce),
            Some(w) => Some(Fetched::OneByOne(self.copied(&w.all, |ex, r| ex.open_rse(r))?, w.asked, w.passed)),
        })
    }

    fn how_fetched(&mut self, rse: &Rse) -> Result<Option<Walk>, String> {
        use fire_crab_ods::btw;
        let Stream::Relation { name, context } = &rse.stream else { return Ok(None) };
        let plain = rse.project.is_empty() && rse.plan_indices.is_empty() && !rse.singular;
        let text = format!("{:?}", rse.boolean);
        if !plain || text.contains("Rse {") || text.contains("Function(") {
            return Ok(None);
        }
        // (`ROWS 2 TO 5` is arithmetic over literals)
        fn number(e: &Expr) -> Option<i64> {
            match e {
                Expr::Literal(Value::Int(n)) => Some(*n),
                Expr::Arith(blr::ADD, a, b) => number(a)?.checked_add(number(b)?),
                Expr::Arith(blr::SUBTRACT, a, b) => number(a)?.checked_sub(number(b)?),
                _ => None,
            }
        }
        let limit = |e: &Option<Expr>, none: usize| match e {
            None => Some(none),
            Some(e) => usize::try_from(number(e)?).ok(),
        };
        let (Some(asked), Some(passed)) = (limit(&rse.first, usize::MAX), limit(&rse.skip, 0)) else { return Ok(None) };
        let Some(table) = self.table(name) else { return Ok(None) };
        let mut along = None;
        if let Some(key) = rse.sort.first() {
            let Expr::Field(_, field) = &key.expr else { return Ok(None) };
            let Some(fid) = table.fids.get(field.trim_end()).copied() else { return Ok(None) };
            let mut walked = false;
            if let Some(irt) = fire_crab_ods::btr::find_index_root(self.file, self.page_size, table.rel) {
                for e in irt.live_entries() {
                    let Some((segs, flags)) = btw::index_segments(self.file, self.page_size, table.rel, e.id, e.key_count as usize) else { return Ok(None) };
                    if flags & (btw::IRT_EXPRESSION | btw::IRT_CONDITION) != 0 {
                        return Ok(None);
                    }
                    walked |= segs.first().is_some_and(|s| s.0 as usize == fid) && (flags & btw::IRT_DESCENDING != 0) == key.desc;
                }
            }
            if !walked {
                // (a sort has read all of them when the first one comes)
                return Ok(Some(Walk { sorted: true, along: None, by_index: false, asked, passed, all: rse.clone() }));
            }
            if rse.sort.len() > 1 || key.nulls.is_some() {
                return Ok(None);
            }
            along = Some(field.trim_end().to_string());
        }
        let by = match self.served(&table, *context, rse.boolean.as_ref()) {
            Served::No => Vec::new(),
            Served::By(by) => by,
            Served::Unknown => return Ok(None),
        };
        if let Some(along) = &along {
            let mut w = FieldWalker::default();
            by.iter().for_each(|b| w.boolean(b));
            if w.exact.values().flatten().any(|f| f.trim_end() != along) {
                return Ok(None);
            }
        }
        // (nothing asks for the index but the order: a sort is cheaper -
        // measured, and FIRST turns it)
        let sorted = along.is_some() && by.is_empty() && rse.first.is_none();
        let by_index = !by.is_empty();
        // (an index is given its bounds when the reading begins)
        let boolean = by.into_iter().reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
        let all = Rse { boolean, first: None, skip: None, ..rse.clone() };
        Ok(Some(Walk { sorted, along, by_index, asked, passed, all }))
    }

    /// The rows a declared cursor has still to fetch, after a write to the
    /// table it reads: the engine reads them as they are fetched, unlike a
    /// FOR SELECT's (measured: a record changed ahead of the cursor is
    /// fetched as changed, an erased one is not, a stored one is) - but what
    /// a sort has read is kept as it was.
    fn catch_up(&mut self, cursor: &mut OpenCursor) -> Result<(), String> {
        let from = std::mem::replace(&mut cursor.looked, self.changes.len());
        let Some(rse) = cursor.rse.clone() else { return Ok(()) };
        let Stream::Relation { name, context } = &rse.stream else { return Ok(()) };
        // (fewer: some were undone)
        let undone = from > self.changes.len();
        let last = cursor.seen.last().copied();
        let (mut ahead, mut stored) = (undone, undone);
        let end = |b: &Vec<StreamFrame>| b.iter().find(|f| f.context == *context).and_then(|f| f.recno);
        let until = match cursor.rows.as_slice().last() {
            Some(b) => end(b),
            None => Some(last.unwrap_or(0)),
        };
        for c in &self.changes[from.min(self.changes.len())..] {
            if c.relation == *name {
                match c.recno.or(c.placed) {
                    None => stored = true,
                    // (past all the others: it can wait until they are
                    // through)
                    Some(r) if c.recno.is_none() && until.is_some_and(|u| r > u) => stored = true,
                    Some(r) => ahead |= !cursor.seen.contains(&r),
                }
            }
        }
        if !(ahead || stored) {
            return Ok(());
        }
        let walk = match self.how_fetched(&rse)? {
            Some(w) if !w.sorted => w,
            _ => {
                cursor.settled = true;
                return Ok(());
            }
        };
        let left = walk.asked.saturating_sub(cursor.seen.len());
        if cursor.judged.is_none() && cursor.seen.is_empty() && !walk.by_index && (ahead || walk.along.is_some()) {
            cursor.passed = walk.passed;
        }
        let at = |b: &Vec<StreamFrame>| b.iter().find(|f| f.context == *context).and_then(|f| f.recno);
        if walk.by_index && walk.along.is_none() {
            // the records are those the index gave when it began
            if ahead {
                let mut rows: Vec<_> = std::mem::take(&mut cursor.rows).collect();
                let rel = resolve_relation(self.file, self.page_size, name).ok_or_else(|| format!("relation {} not found", name))?;
                rows.retain_mut(|b| {
                    let Some(f) = b.iter_mut().find(|f| f.context == *context) else { return true };
                    match f.recno.and_then(|r| self.overlay.get(&rel)?.get(&r)) {
                        None => true,
                        Some(None) => false,
                        Some(Some(now)) => {
                            f.row = now.clone();
                            true
                        }
                    }
                });
                cursor.rows = rows.into_iter();
                cursor.judged = Some((rse.clone(), left));
            }
            return Ok(());
        }
        // (stored ones come last, when the table is read as it lies)
        if !ahead && walk.along.is_none() {
            cursor.stored = true;
            if cursor.judged.is_none() {
                cursor.judged = Some((rse.clone(), left));
            }
            return Ok(());
        }
        cursor.stored = false;
        let mut rows = self.copied(&walk.all, |ex, r| ex.open_rse(r))?;
        rows.retain(|b| at(b).is_some_and(|r| !cursor.seen.contains(&r) && (walk.along.is_some() || last.is_none_or(|l| r > l))));
        if let (Some(field), Some(was)) = (&walk.along, &cursor.at) {
            // (the index walked on from the key the cursor stands on)
            let key = Expr::Field(*context, field.clone());
            let Value::Int(from) = self.with_binding(&cursor.stood.clone().unwrap_or_else(|| was.clone()), |ex| ex.eval(&key))? else {
                return Err("a table written under a cursor that walks its index by this key unconverted".into());
            };
            let desc = rse.sort[0].desc;
            let mut kept = Vec::new();
            for b in rows {
                match self.with_binding(&b, |ex| ex.eval(&key))? {
                    Value::Int(k) if (k >= from) != desc || k == from => kept.push(b),
                    Value::Int(_) => {}
                    _ => return Err("a table written under a cursor that walks its index by this key unconverted".into()),
                }
            }
            rows = kept;
        }
        cursor.rows = rows.into_iter();
        cursor.judged = Some((rse.clone(), left));
        Ok(())
    }

    /// Does a row pass the query's condition, by the variables of now?
    fn passes(&mut self, rse: &Rse, binding: &[StreamFrame]) -> Result<bool, String> {
        match &rse.boolean {
            Some(b) => Ok(self.with_binding(binding, |ex| ex.bool_eval(b))? == Some(true)),
            None => Ok(true),
        }
    }

    /// A loop's condition over a row it comes to, its subqueries' values the
    /// loop's own ([Reading::values]).
    fn judge(&mut self, open: usize, binding: &[StreamFrame], b: &Bool) -> Result<bool, String> {
        let Some(own) = self.readings.get_mut(open).and_then(|r| r.as_mut()).map(|r| std::mem::take(&mut r.values)) else {
            return Err("a loop that is not open".into());
        };
        let image = self.readings.get_mut(open).and_then(|r| r.as_mut()).and_then(|r| r.image.take());
        let now = image.map(|image| (std::mem::replace(&mut self.overlay, image), std::mem::take(&mut self.written_keys)));
        if now.is_some() {
            self.forget_reads();
        }
        let once = self.readings.get_mut(open).and_then(|r| r.as_mut()).and_then(|r| r.once.take());
        let around = std::mem::replace(&mut self.once, once);
        let kept = std::mem::replace(&mut self.fixed_values, own);
        let was = std::mem::replace(&mut self.of_loop, true);
        let held = self.with_binding(binding, |ex| ex.bool_eval(b));
        self.of_loop = was;
        let own = std::mem::replace(&mut self.fixed_values, kept);
        let once = std::mem::replace(&mut self.once, around);
        let image = now.map(|(overlay, keys)| {
            self.forget_reads();
            self.written_keys = keys;
            std::mem::replace(&mut self.overlay, overlay)
        });
        if let Some(Some(r)) = self.readings.get_mut(open) {
            r.values = own;
            r.once = once;
            r.image = image;
        }
        Ok(held? == Some(true))
    }

    /// The next row of the loop opened at `open` ([Reading]).
    fn next_row(
        &mut self,
        open: usize,
        rse: &Rse,
        rows: &mut std::iter::Peekable<std::vec::IntoIter<Vec<StreamFrame>>>,
    ) -> Result<Option<Vec<StreamFrame>>, String> {
        loop {
            let (Some(Some(reading)), Stream::Relation { name, context }) = (self.readings.get_mut(open), &rse.stream) else {
                return Ok(rows.next());
            };
            if reading.fixed {
                return Ok(rows.next());
            }
            if let Some((ahead, asked)) = &mut reading.ahead {
                if *asked == 0 {
                    return Ok(None);
                }
                let Some(binding) = ahead.next() else { return Ok(None) };
                if self.passes(rse, &binding)? {
                    if let Some(Some(Reading { ahead: Some((_, asked)), .. })) = self.readings.get_mut(open) {
                        *asked -= 1;
                    }
                    return Ok(Some(binding));
                }
                continue;
            }
            let listed = rows.peek().and_then(|b| b[0].recno);
            let next = [listed, reading.shown.keys().next().copied(), reading.others.keys().next().copied()].into_iter().flatten().min();
            let Some(recno) = next else { return Ok(None) };
            reading.at = Some(recno);
            let (rel, moving) = (reading.rel, reading.moving);
            let shown = reading.shown.remove(&recno);
            let passed_over = reading.others.remove(&recno);
            let was = if listed == Some(recno) { rows.next().and_then(|mut b| b.pop()) } else { None };
            let known = was.is_some() || passed_over.is_some();
            let frame_of = |row: std::sync::Arc<Vec<Value>>| StreamFrame {
                context: *context,
                relation: Some(std::sync::Arc::from(name.as_str())),
                row,
                recno: Some(recno),
                txn: Some(WRITTEN_TXN),
                slot_descs: None,
            };
            let judged = moving || shown.is_some();
            let frame = match shown {
                Some(Some(None)) => continue,
                Some(Some(Some(row))) => frame_of(row),
                _ => match was.or(passed_over) {
                    Some(f) => f,
                    None => continue,
                },
            };
            let binding = vec![frame];
            let Some(b) = rse.boolean.as_ref().filter(|_| judged) else { return Ok(Some(binding)) };
            if !self.judge(open, &binding, b)? {
                continue;
            }
            if known {
                return Ok(Some(binding));
            }
            // it came under the condition since the loop began: an index
            // would have it if what it has served held then
            let Some(table) = self.table(name) else { return Err("a loop's table is gone".into()) };
            let by = match self.served(&table, *context, Some(b)) {
                Served::No => return Ok(Some(binding)),
                Served::By(_) if moving => continue,
                Served::By(by) => by,
                Served::Unknown => return Err("a record that came under a loop's condition, which an index may serve, unconverted".into()),
            };
            let first = self.readings.get(open).and_then(|r| r.as_ref()).and_then(|r| r.before.get(&recno)).cloned().flatten();
            let before = match first {
                Some(None) => continue,
                Some(Some(row)) => row,
                None => match self.fetch_by_recno(rel, &table.formats, vec![recno], None)?.pop() {
                    Some(hit) => std::sync::Arc::new(hit.row),
                    None => continue,
                },
            };
            let before = vec![frame_of(before)];
            // (the conditions on one column are one range of its index)
            let mut held: std::collections::HashMap<Vec<String>, bool> = Default::default();
            for c in &by {
                let mut w = FieldWalker::default();
                w.boolean(c);
                let on = w.exact.into_values().flatten().collect();
                let holds = self.with_binding(&before, |ex| ex.bool_eval(c))? == Some(true);
                *held.entry(on).or_insert(true) &= holds;
            }
            if held.values().all(|h| *h) {
                return Ok(Some(binding));
            }
            if held.values().any(|h| *h) {
                return Err("a record that came under a loop's condition, served by one of two indexes, unconverted".into());
            }
        }
    }

    /// A written row, to be kept until the request ends. One that writes
    /// more long text than memory should hold is not this executor's: the
    /// source interpreter writes each row as it goes.
    fn keep(&mut self, row: &[Value]) -> Result<std::sync::Arc<Vec<Value>>, String> {
        const MOST: usize = 512 << 20;
        self.long_kept += row
            .iter()
            .map(|v| match v {
                Value::Text(t) => t.len(),
                _ => 0,
            })
            .filter(|n| *n > 64)
            .sum::<usize>();
        if self.long_kept > MOST {
            return Err("a request that writes over 512 MB of text unconverted".into());
        }
        Ok(std::sync::Arc::new(row.to_vec()))
    }

    /// A record of the overlay written, what it replaced kept.
    fn overlay_put(&mut self, rel: u16, recno: u64, row: Option<std::sync::Arc<Vec<Value>>>) {
        if let Some(row) = &row {
            for ((_, fid), keys) in self.written_keys.iter_mut().filter(|((r, _), _)| *r == rel) {
                if keys.as_mut().is_some_and(|k| !k.put(*fid, recno, row)) {
                    *keys = None;
                }
            }
        }
        let before = self.overlay.entry(rel).or_default().insert(recno, row);
        for r in self.readings.iter_mut().flatten().filter(|r| r.rel == rel) {
            r.changed(recno, &before);
        }
        self.journal.push(Journal::Overlay(rel, recno, before));
        self.wrote();
    }

    /// A change of the list given other values, the ones it had kept.
    fn change_row(&mut self, at: usize, row: Option<std::sync::Arc<Vec<Value>>>) {
        let before = std::mem::replace(&mut self.changes[at].row, row);
        self.journal.push(Journal::Row(at, before));
        self.wrote();
    }

    /// The savepoint a write goes under has changes now.
    fn wrote(&mut self) {
        match self.saves.iter_mut().rev().find(|s| s.started) {
            Some(save) => save.changed = true,
            None => self.base_changed = true,
        }
    }

    /// The engine opens a savepoint here ([SaveKind]); its place in
    /// `saves` is returned, to leave it by or to roll back to.
    fn save_enter(&mut self, kind: SaveKind) -> usize {
        let started = match kind {
            SaveKind::For => self.saves.iter().rev().find(|s| s.started).map_or(self.base_changed, |s| s.changed),
            _ => true,
        };
        self.saves.push(Save { started, changed: false, mark: (self.changes.len(), self.journal.len()), kind });
        if started {
            self.page_ops.push(PageOp::Save(SaveOp::Start));
        }
        self.saves.len() - 1
    }

    /// A row went to the client ([Failed::stood]). The savepoints open then
    /// are released into the caller's (`forgetSavepoint`), and what runs next
    /// has a fresh one - with the number of the innermost of them, so it is
    /// that one's from here on: a block that handles an error undoes nothing
    /// that a SUSPEND of its own stood between, and a loop or an inner
    /// statement what came after it (measured, `suspendkeep`).
    fn sent(&mut self) {
        let top = self.saves.iter().rposition(|s| s.started);
        let opened = top.is_some() as usize;
        let fresh = top.is_none_or(|n| !self.saves[n].changed);
        if fresh && self.stood.1 > 0 && self.stood == (self.changes.len(), self.page_ops.len() - opened) {
            return; // nothing was written since the last row
        }
        let mut changed = false;
        for save in self.saves.iter_mut().rev().filter(|s| s.started) {
            save.started = false;
            changed |= save.changed;
            self.page_ops.push(PageOp::Save(SaveOp::Release));
        }
        self.base_changed = top.is_some() && (self.base_changed || changed);
        self.stood = (self.changes.len(), self.page_ops.len());
        if let Some(n) = top {
            let mark = (self.changes.len(), self.journal.len());
            let save = &mut self.saves[n];
            (save.started, save.changed, save.mark) = (true, false, mark);
            self.page_ops.push(PageOp::Save(SaveOp::Start));
        }
    }

    /// What was opened at `at` ended well: it, and any left open above
    /// it, are released - their changes are the next one's down.
    fn save_leave(&mut self, at: usize) {
        while self.saves.len() > at {
            let save = self.saves.pop().expect("a savepoint");
            if save.started {
                self.page_ops.push(PageOp::Save(SaveOp::Release));
            }
            if save.started && save.changed {
                self.wrote();
            }
        }
    }

    /// The savepoints from `from` up are rolled back: what was written
    /// under them is undone.
    fn save_rollback(&mut self, from: usize) {
        let mark = self.saves.iter().skip(from).find(|s| s.started).map(|s| s.mark);
        let started = self.saves.iter().skip(from).filter(|s| s.started).count();
        if started > 0 {
            self.page_ops.push(PageOp::Save(SaveOp::Rollback(started)));
        }
        self.saves.truncate(from);
        if let Some(mark) = mark {
            if self.changes.len() > mark.0 || self.journal.len() > mark.1 {
                self.undo_to(mark);
            }
        }
    }

    /// Back to a savepoint: the overlay and the change list as they were
    /// when the change list and the journal stood at `mark`.
    fn undo_to(&mut self, mark: (usize, usize)) {
        // The engine undoes a savepoint record by record, in record-number
        // order (VerbAction::undo over its bitmap), and where the next
        // record goes depends on what that leaves of the pages. Followed
        // in the private copy:
        //  - a record STORED since the mark is taken off its page
        //    (VIO_backout -> delete_record), whatever was done to it after;
        //  - one the request had written BEFORE the mark is rewritten as it
        //    was then (the savepoint's undo data, VIO_update_in_place);
        //  - one first changed or erased since the mark goes back to the
        //    version behind it (VIO_backout).
        enum Undo {
            Delete,
            Rewrite(Option<std::sync::Arc<Vec<Value>>>),
            Backout,
        }
        let kept = mark.0;
        // what the overlay held at the mark of a record written since
        let mut held: std::collections::HashMap<(u16, u64), &Option<Option<std::sync::Arc<Vec<Value>>>>> = Default::default();
        for j in &self.journal[mark.1.min(self.journal.len())..] {
            if let Journal::Overlay(rel, recno, before) = j {
                held.entry((*rel, *recno)).or_insert(before);
            }
        }
        let followed = !self.placement_lost && {
            let undone = &self.changes[kept.min(self.changes.len())..];
            let mut todo: std::collections::BTreeMap<(u16, u64), Undo> = Default::default();
            let mut ok = true;
            for c in undone {
                let rel = resolve_relation(self.file, self.page_size, &c.relation);
                match (rel, c.recno, c.placed) {
                    (Some(rel), None, Some(at)) => {
                        todo.insert((rel, at), Undo::Delete);
                    }
                    (Some(rel), Some(r), _) => {
                        todo.entry((rel, r)).or_insert(match held.get(&(rel, r)) {
                            Some(Some(row)) => Undo::Rewrite(row.clone()),
                            // (the transaction's own version of an earlier
                            // statement: written back, not backed out)
                            _ => match self.owned.get(&(rel, r)) {
                                Some(row) => Undo::Rewrite(Some(row.clone())),
                                None => Undo::Backout,
                            },
                        });
                    }
                    _ => ok = false,
                }
            }
            let page_size = self.page_size;
            let file = self.file;
            ok && match self.scratch.as_mut() {
                Some(scratch) => todo.iter().all(|(&(rel, recno), what)| {
                    use fire_crab_ods::{dpm, format};
                    let op = match what {
                        Undo::Delete => Some(PageOp::Delete { rel, recno }),
                        Undo::Backout => match self.cleared.get(&(rel, recno)) {
                            // (a dead head was backed out first: THAT
                            // version is behind, not the file's line)
                            Some(image) => Some(image.clone()),
                            None => dpm::page_of(file, page_size, rel, recno).and_then(|(p, l)| dpm::whole_image(file, page_size, rel, p, l)),
                        }
                        .map(|image| PageOp::Backout { rel, recno, image: image.into() }),
                        Undo::Rewrite(row) => format::relation_formats(file, page_size, rel).into_iter().max_by_key(|(n, _)| *n).and_then(|(format_no, descs)| {
                            let image = match row {
                                Some(row) => Some(Kept::from(format::encode_record(&descs, row)?)),
                                None => None,
                            };
                            Some(PageOp::Restore { rel, recno, format_no, image })
                        }),
                    };
                    match op {
                        Some(op) if op.run(scratch, page_size, 0, &mut self.place_hints).is_ok() => {
                            self.page_ops.push(op.kept());
                            true
                        }
                        _ => false,
                    }
                }),
                None => todo.is_empty(),
            }
        };
        let mut undone: std::collections::HashMap<u16, (String, std::collections::HashMap<u64, _>)> = Default::default();
        for c in &self.changes[kept.min(self.changes.len())..] {
            let Some(rel) = resolve_relation(self.file, self.page_size, &c.relation) else { continue };
            let (_, records) = undone.entry(rel).or_insert_with(|| (c.relation.clone(), Default::default()));
            // (without a number: nothing tells its row, the index is read again)
            let recno = c.recno.or(c.placed).unwrap_or(u64::MAX);
            records.entry(recno).or_insert_with(|| match held.get(&(rel, recno)) {
                Some(Some(row)) => Some(row.clone()),
                _ if c.recno.is_none() => Some(None),
                _ => None,
            });
        }
        // (a record written before the mark, and again since)
        for (&(rel, recno), before) in &held {
            match undone.get_mut(&rel) {
                Some((_, records)) => {
                    records.entry(recno).or_insert_with(|| (*before).clone());
                }
                None => self.keys.retain(|k, _| k.0 != rel),
            }
        }
        drop(held);
        self.keys_undone(undone);
        for j in self.journal.drain(mark.1.min(self.journal.len())..).rev() {
            match j {
                Journal::Overlay(rel, recno, before) => {
                    if !self.readings.is_empty() {
                        let now = self.overlay.get(&rel).and_then(|o| o.get(&recno)).cloned();
                        self.readings.iter_mut().flatten().filter(|r| r.rel == rel).for_each(|r| r.changed(recno, &now));
                    }
                    let Some(records) = self.overlay.get_mut(&rel) else { continue };
                    match before {
                        Some(row) => {
                            records.insert(recno, row);
                        }
                        None => {
                            records.remove(&recno);
                            if records.is_empty() {
                                self.overlay.remove(&rel);
                            }
                        }
                    }
                }
                Journal::Row(at, row) => {
                    if let Some(change) = self.changes.get_mut(at) {
                        change.row = row;
                    }
                }
            }
        }
        self.changes.truncate(kept);
        self.stored = self
            .changes
            .iter()
            // (a record that was placed has its number, and is read where it lies)
            .filter(|c| c.recno.is_none() && c.placed.is_none())
            .filter_map(|c| resolve_relation(self.file, self.page_size, &c.relation))
            .collect();
        self.write_seq += 1;
        self.written_keys.clear();
        if !followed {
            self.placement_lost = true;
        }
        self.forget_reads();
    }

    /// What a relation asks of a record written to it: no NULL in a NOT
    /// NULL column, no key of a unique index there twice. `before` is the
    /// record as it was (none for a store), `after` as it will be (none
    /// for an erase). The keys in use are those of the records the request
    /// sees - the file's, through its own changes; an all-NULL key is
    /// never a duplicate (btr.cpp, `key_all_nulls`). The engine checks
    /// record by record as it writes, and so does this: an UPDATE that
    /// would be unique once it is DONE still fails on the row that
    /// collides on the way.
    ///
    /// A violation is the engine's error, in the engine's words (the
    /// constraint or the index named, the key printed): a runtime error
    /// ([is_runtime_error]) a WHEN ANY handler answers.
    fn constraints(
        &mut self,
        rel: u16,
        relation: &str,
        w: &Writable,
        before: Option<&[Value]>,
        after: Option<&[Value]>,
    ) -> Result<(), String> {
        let mut counted = Vec::new();
        let done = self.constraints_of(rel, relation, w, before, after, &mut counted);
        if done.is_err() {
            // the record is not written: what was counted for it on the
            // way is taken back
            for (ix, old, new) in counted.into_iter().rev() {
                if let Some(set) = self.keys.get_mut(&(rel, ix)) {
                    recount(set, new, old);
                }
            }
        }
        done
    }

    fn constraints_of(
        &mut self,
        rel: u16,
        relation: &str,
        w: &Writable,
        before: Option<&[Value]>,
        after: Option<&[Value]>,
        counted: &mut Vec<(u8, Option<Vec<u8>>, Option<Vec<u8>>)>,
    ) -> Result<(), String> {
        if let Some(row) = after {
            // (the first such column, as the engine's validation walks them)
            let mut nulls: Vec<usize> =
                w.not_null.iter().copied().filter(|&f| matches!(row.get(f), None | Some(Value::Null))).collect();
            nulls.sort_unstable();
            if let Some(f) = nulls.first() {
                let name = w.columns.iter().find(|c| c.0 == *f).map(|c| c.1.as_str()).ok_or("a column of no name unconverted")?;
                return Err(format!("validation error for column {}.\"{}\", value \"*** null ***\"", w.quoted, name));
            }
        }
        // IDX_store / IDX_modify: the indexes in their order
        let mut tracked: Vec<(&PlainIndex, Option<&ForeignKey>)> =
            w.unique.iter().map(|ix| (ix, None)).chain(w.foreign.iter().map(|f| (&f.ix, Some(f)))).collect();
        tracked.sort_by_key(|t| t.0.id);
        // a row may refer to itself, by a key counted a moment before
        let itself = w.foreign.iter().any(|f| f.parent_rel == rel);
        for (ix, fk) in tracked {
            let key_of = |row: Option<&[Value]>| -> Result<Option<Vec<u8>>, String> {
                match row {
                    None => Ok(None),
                    Some(r) => ix.key_nulls(r).map(|(k, nulls)| (!nulls).then_some(k)).map_err(|e| format!("{} unconverted", e)),
                }
            };
            let (old, new) = (key_of(before)?, key_of(after)?);
            if old == new {
                continue;
            }
            if itself {
                self.key_map(rel, relation, ix)?;
            }
            if let (Some(f), Some(k)) = (fk, new.as_ref().filter(|_| after.is_some_and(|r| !ix.any_null(r)))) {
                // check_partner_index: the key is in the index referred to
                if itself && f.parent_rel == rel {
                    self.key_map(f.parent_rel, &f.parent, &f.parent_ix)?;
                }
                if self.key_uses(f.parent_rel, &f.parent, &f.parent_ix, k)? == 0 {
                    let key = w
                        .print_key(ix, after.expect("a new key has a record"))
                        .ok_or("a foreign key whose value is not printed as the engine prints it - unconverted")?;
                    return Err(format!(
                        "violation of FOREIGN KEY constraint \"{}\" on table {} -Foreign key reference target does not exist -Problematic key value is {}",
                        f.constraint, w.quoted, key
                    ));
                }
            }
            if let (true, Some(k)) = (ix.unique, &new) {
                if self.key_uses(rel, relation, ix, k)? > 0 {
                    // ERR_duplicate_error (btr.cpp)
                    let key = w
                        .print_key(ix, after.expect("a new key has a record"))
                        .ok_or("a duplicate key whose value is not printed as the engine prints it - unconverted")?;
                    let (_, index, constraint) =
                        w.index_names.iter().find(|n| n.0 == ix.id).ok_or("a unique index of no name unconverted")?;
                    return Err(match constraint {
                        Some(c) => format!(
                            "violation of PRIMARY or UNIQUE KEY constraint \"{}\" on table {} -Problematic key value is {}",
                            c, w.quoted, key
                        ),
                        None => format!(
                            "attempt to store duplicate value (visible to active transactions) in unique index {} -Problematic key value is {}",
                            index, key
                        ),
                    });
                }
            }
            // (keys that are not held are read as they are when next asked for)
            let Some(set) = self.keys.get_mut(&(rel, ix.id)) else { continue };
            recount(set, old.clone(), new.clone());
            counted.push((ix.id, old, new));
        }
        Ok(())
    }

    /// The keys in use as an undo leaves them. `undone`: the relations and
    /// their records it takes back, each as it was before - `None` where that
    /// is the file's own, `Some(None)` for one that was not there. An index
    /// whose keys cannot be told that way is read again when next asked for.
    #[allow(clippy::type_complexity)]
    fn keys_undone(&mut self, undone: std::collections::HashMap<u16, (String, std::collections::HashMap<u64, Option<Option<std::sync::Arc<Vec<Value>>>>>)>) {
        if self.keys.is_empty() {
            return;
        }
        for (rel, (relation, records)) in undone {
            let w = self.writable.get(&relation).cloned();
            let held: Vec<u8> = self.keys.keys().filter(|k| k.0 == rel).map(|k| k.1).collect();
            for id in held {
                let ix = w.as_ref().and_then(|w| w.unique.iter().chain(w.foreign.iter().map(|f| &f.ix)).find(|ix| ix.id == id));
                let key = |row: &[Value]| ix.and_then(|ix| ix.key_nulls(row).ok()).map(|(k, nulls)| (!nulls).then_some(k));
                let moves: Option<Vec<_>> = records
                    .iter()
                    .map(|(recno, before)| {
                        let now = self.overlay.get(&rel)?.get(recno)?;
                        let of = |row: &Option<std::sync::Arc<Vec<Value>>>| row.as_ref().map_or(Some(None), |r| key(r));
                        Some((of(now)?, of(before.as_ref()?)?))
                    })
                    .collect();
                match (moves, self.keys.get_mut(&(rel, id))) {
                    (Some(moves), Some(set)) => moves.into_iter().for_each(|(now, before)| recount(set, now, before)),
                    _ => {
                        self.keys.remove(&(rel, id));
                        self.keys_asked.remove(&(rel, id));
                    }
                }
            }
        }
    }

    /// `IDX_erase` / `IDX_modify_check_constraints`: a key that goes -
    /// erased, or changed - is one no foreign key holds. AFTER the post
    /// triggers (EraseNode::erase, ModifyNode::modify), which is what
    /// lets a foreign key's action - a post trigger of the system's - take
    /// the children away or along first.
    fn referred_check(&mut self, w: &Writable, before: &[Value], after: Option<&[Value]>) -> Result<(), String> {
        let done = self.referred_check_of(w, before, after);
        if done.is_err() {
            self.keys.clear();
        }
        done
    }

    fn referred_check_of(&mut self, w: &Writable, org: &[Value], after: Option<&[Value]>) -> Result<(), String> {
        {
            for r in &w.referred {
                let ix = w.unique.iter().find(|ix| ix.id == r.ix).ok_or("a referred key without its index unconverted")?;
                let key_of = |row: &[Value]| ix.key_nulls(row).map(|(k, nulls)| (!nulls).then_some(k)).map_err(|e| format!("{} unconverted", e));
                let old = key_of(org)?;
                let new = match after {
                    Some(row) => key_of(row)?,
                    None => None,
                };
                let Some(k) = old.filter(|k| after.is_none() || Some(k) != new.as_ref()) else { continue };
                // (a unique key with a NULL in ONE segment is held by a child
                // with the same NULL - measured - though that child was never
                // verified against it)
                if self.key_uses(r.child_rel, &r.child, &r.child_ix, &k)? > 0 {
                    let key = w
                        .print_key(ix, org)
                        .ok_or("a referred key whose value is not printed as the engine prints it - unconverted")?;
                    return Err(format!(
                        "violation of FOREIGN KEY constraint \"{}\" on table {} -Foreign key references are present for the record -Problematic key value is {}",
                        r.constraint, r.child_quoted, key
                    ));
                }
            }
        }
        Ok(())
    }

    /// Whether a relation holds nothing a garbage collector could clear
    /// away under the request: every record on its pages a plain primary
    /// version, and every one of them a record a reader sees.
    fn settled(&mut self, rel: u16) -> bool {
        if let Some(&s) = self.placeable.get(&rel) {
            return s;
        }
        let s = TipChain::read(self.file, self.page_size).is_some_and(|tips| {
            // A SERVER'S request ([execute_writing_values]) is not asked
            // to lay the file as the engine would after collecting
            // garbage - only to change the records it read, and each of
            // those is looked at as it is written ([Exec::head_for_write])
            if ANY_LAYOUT.with(|a| a.get()) {
                return true;
            }
            let mut seen = 0usize;
            visible_rows_now_each(self.file, self.page_size, rel, 0..usize::MAX, &tips, &mut |_| seen += 1);
            fire_crab_ods::dpm::plain_records(self.file, self.page_size, rel) == Some(seen)
        });
        self.placeable.insert(rel, s);
        s
    }

    /// WHAT IS AT A RECORD'S HEAD when a server's request first writes it.
    /// Nothing to do: the committed version the request read - written
    /// over as it is. Or the versions of DEAD transactions over it (a
    /// rollback's, a failed statement's - and one over another, where a
    /// writer wrote over a dead version without backing it out): the
    /// engine backs a dead version out before it writes, and what is
    /// answered is the data of each version the record goes back to in
    /// turn, the last of them the one the request read ([PageOp::Clear]).
    /// Anything else is not this route's: an ACTIVE or limbo head
    /// (another writer - a wait, or a conflict), a committed head the
    /// reader's SNAPSHOT does not see (the engine's update conflict).
    fn head_for_write(&self, rel: u16, recno: u64) -> Result<Head, String> {
        use fire_crab_ods::{dpm, tip::TxState, tra};
        let record = |page: u32, line: u16| {
            fire_crab_ods::page_at(self.file, self.page_size, page)
                .and_then(fire_crab_ods::data::DataPage::decode)
                .and_then(|dp| dp.record(line))
        };
        let (page, line) = dpm::page_of(self.file, self.page_size, rel, recno).ok_or("its line is not found")?;
        let head = record(page, line).ok_or("its line is empty")?;
        let tips = TipChain::read(self.file, self.page_size).ok_or("no transaction inventory")?;
        let (own, snap) = READ_AS.with(|r| r.borrow().clone()).unwrap_or((tra::OwnTx::none(), None));
        let seen = tra::visible_version_2pc(self.file, self.page_size, &head, &tips, &own, false, snap.as_ref())
            .ok()
            .flatten()
            .ok_or("no version of it is the reader's")?;
        if seen.walked == 0 {
            return match tips.state(head.transaction) {
                // THE TRANSACTION'S OWN, of an earlier statement: the
                // engine writes such a version again in place
                // (`VIO_update_in_place`), and an undo writes it back
                _ if own.contains(head.transaction) && WRITE_AS.with(|w| w.get()) != Some(head.transaction) => Ok(Head::Read(Vec::new())),
                _ if own.contains(head.transaction) => {
                    let formats = fire_crab_ods::format::relation_formats(self.file, self.page_size, rel);
                    let (newest, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("relation has no format")?;
                    if *newest != seen.format {
                        return Err("the transaction's own version, of an older format".into());
                    }
                    let mut image = seen.image;
                    dpm::trim_to_format(self.file, self.page_size, rel, seen.format, &mut image);
                    Ok(Head::Own(fire_crab_ods::format::decode_record(&image, descs)))
                }
                Some(TxState::Committed) => Ok(Head::Read(Vec::new())),
                _ if head.transaction == 0 => Ok(Head::Read(Vec::new())),
                _ => Err("its head is another transaction's, not ended".into()),
            };
        }
        if seen.walked > 8 {
            return Err("more versions over the one read than are followed".into());
        }
        // every version over the one read: a dead transaction's
        let mut over = vec![head.transaction];
        let mut at = (head.back_page, head.back_line);
        for _ in 1..seen.walked {
            let r = record(at.0, at.1).ok_or("a version behind its head is not read")?;
            over.push(r.transaction);
            at = (r.back_page, r.back_line);
        }
        for tx in &over {
            match tips.state(*tx) {
                Some(TxState::Dead) => {}
                // the engine's update conflict ([Exec::conflict] raises it)
                Some(TxState::Committed) => return Err(format!("{}{}", UPDATE_CONFLICT, tx)),
                _ => return Err("a version over the one read is another transaction's, not ended".into()),
            }
        }
        // the data of each version the record goes back to: the dead ones
        // under the head ([tra::version_behind]), then the
        // one the request read
        let mut images = Vec::new();
        for (i, tx) in over.iter().enumerate().skip(1) {
            let v = tra::version_behind(self.file, self.page_size, &head, &tips, i as u32)
                .filter(|v| v.txn == *tx)
                .ok_or("a dead version behind its head is not read whole")?;
            let mut image = v.image;
            dpm::trim_to_format(self.file, self.page_size, rel, v.format, &mut image);
            images.push(image);
        }
        let mut image = seen.image;
        dpm::trim_to_format(self.file, self.page_size, rel, seen.format, &mut image);
        images.push(image);
        Ok(Head::Read(images))
    }

    /// THE UPDATE CONFLICT of a server's request, raised where the engine
    /// raises it - at the write, where a handler of the body can catch
    /// it: over the version the request read lies one COMMITTED after
    /// the reader's snapshot began (`prepare_update`: `isc_deadlock`,
    /// `isc_update_conflict`). Everything else [Exec::head_for_write]
    /// finds is [Exec::follow]'s to act on.
    fn conflict(&mut self, rel: u16, recno: u64) -> Result<(), String> {
        if !ANY_LAYOUT.with(|a| a.get())
            || self.placement_lost
            || self.cleared.contains_key(&(rel, recno))
            || self.overlay.get(&rel).is_some_and(|w| w.contains_key(&recno))
        {
            return Ok(());
        }
        match self.head_for_write(rel, recno) {
            Err(e) if e.starts_with(UPDATE_CONFLICT) => Err(e),
            _ => Ok(()),
        }
    }

    /// A changed or an erased record, done in the private copy too
    /// (`dpm::modify` / `dpm::erase` - the old version goes behind it and
    /// takes room), so that a record stored AFTER it still goes where the
    /// engine puts it. A record the request changes a second time - or one
    /// it stored - is rewritten in place (`dpm::rewrite`), as the engine
    /// rewrites a version that is the transaction's own.
    fn follow(&mut self, rel: u16, recno: u64, row: Option<&[Value]>) {
        use fire_crab_ods::{dpm, format};
        if self.placement_lost {
            return;
        }
        // a record the request already wrote - stored, or changed before:
        // the engine rewrites its own version in place
        let mut again = self.overlay.get(&rel).is_some_and(|w| w.contains_key(&recno));
        if !self.settled(rel) {
            if std::env::var("FC_EXE_TRACE").is_ok() {
                eprintln!("[exe] page work lost: relation {} is not settled", rel);
            }
            self.placement_lost = true;
            return;
        }
        // a server's request, at a record's first write: the head must be
        // the version the request read - or a dead one over it, backed
        // out first
        if !again && ANY_LAYOUT.with(|a| a.get()) && !self.cleared.contains_key(&(rel, recno)) {
            match self.head_for_write(rel, recno) {
                // the transaction's own version: rewritten in place, as
                // one the request wrote before is
                Ok(Head::Own(row)) => {
                    self.owned.insert((rel, recno), std::sync::Arc::new(row));
                    again = true;
                }
                Ok(Head::Read(images)) => {
                    for image in images {
                        let op = PageOp::Clear { rel, recno, image: image.clone().into() };
                        let page_size = self.page_size;
                        let scratch = self.scratch.get_or_insert_with(|| self.file.clone());
                        if let Err(e) = op.run(scratch, page_size, 0, &mut self.place_hints) {
                            if std::env::var("FC_EXE_TRACE").is_ok() {
                                eprintln!("[exe] page work lost backing record {} of relation {} out: {}", recno, rel, e);
                            }
                            self.placement_lost = true;
                            return;
                        }
                        self.page_ops.push(op.kept());
                        self.cleared.insert((rel, recno), image);
                    }
                }
                Err(why) => {
                    if std::env::var("FC_EXE_TRACE").is_ok() {
                        eprintln!("[exe] page work lost at record {} of relation {}: {}", recno, rel, why);
                    }
                    self.placement_lost = true;
                    return;
                }
            }
        }
        let page_size = self.page_size;
        let op = (|| {
            let (format_no, descs) = format::relation_formats(self.file, page_size, rel).into_iter().max_by_key(|(n, _)| *n)?;
            let image = match row {
                Some(row) => Some(Kept::from(format::encode_record(&descs, row)?)),
                None => None,
            };
            Some(match image {
                _ if again => PageOp::Rewrite { rel, recno, format_no, image },
                Some(image) => PageOp::Modify { rel, recno, format_no, image },
                None => PageOp::Erase { rel, recno },
            })
        })();
        let scratch = self.scratch.get_or_insert_with(|| self.file.clone());
        let ran = op.as_ref().map(|op| op.run(scratch, page_size, 0, &mut self.place_hints));
        match (op, ran) {
            (Some(op), Some(Ok(_))) => self.page_ops.push(op.kept()),
            (_, ran) => {
                if std::env::var("FC_EXE_TRACE").is_ok() {
                    eprintln!("[exe] page work lost at record {} of relation {}: {:?}", recno, rel, ran.map(|r| r.err()));
                }
                self.placement_lost = true
            }
        }
    }

    /// WHERE A NEW RECORD GOES, when that can be known: the record is
    /// stored - by `fire_crab_ods::dpm`, the engine's `DPM_store`
    /// converted - into a private copy of the image, and its record number
    /// there is its record number in the engine. Known while every write
    /// of the request so far was followed there ([Exec::follow], and
    /// [Exec::undo_to] for what was undone) and the relation holds
    /// nothing a garbage collector could clear away under the request.
    fn place(&mut self, rel: u16, row: &[Value]) -> Option<u64> {
        use fire_crab_ods::{dpm, format};
        if self.placement_lost || !self.settled(rel) {
            return None;
        }
        let (format_no, descs) = format::relation_formats(self.file, self.page_size, rel).into_iter().max_by_key(|(n, _)| *n)?;
        let image = format::encode_record(&descs, row)?;
        let page_size = self.page_size;
        let scratch = self.scratch.get_or_insert_with(|| self.file.clone());
        let mut op = PageOp::Store { rel, recno: 0, format_no, image: image.into() };
        match op.run(scratch, page_size, 0, &mut self.place_hints) {
            Ok(Some(at)) => {
                if let PageOp::Store { recno, .. } = &mut op {
                    *recno = at;
                }
                self.page_ops.push(op.kept());
                Some(at)
            }
            _ => {
                self.placement_lost = true;
                None
            }
        }
    }

    /// Read a tree built at run time. What is kept by the addresses of its
    /// nodes goes when it does: another may be built where it was.
    fn copied<T>(&mut self, rse: &Rse, read: impl FnOnce(&mut Self, &Rse) -> T) -> T {
        let mark = self.kept_since.len();
        self.copies += 1;
        let out = read(self, rse);
        self.copies -= 1;
        for key in self.kept_since.drain(mark..) {
            self.invariant_rows.remove(&key);
            self.any_probes.remove(&key);
            self.any_seen.remove(&key);
            self.fixed.remove(&key);
            self.fixed_values.remove(&key);
        }
        out
    }

    /// Something is to be kept by this address.
    fn keeping(&mut self, key: usize) {
        if self.copies > 0 {
            self.kept_since.push(key);
        }
    }

    /// A scalar subquery's value. One that reads no outer row is worked out
    /// once, and again where a variable of it has changed or the request has
    /// written: `WHERE ID = (SELECT MAX(ID) FROM T)` was a scan of T for each
    /// row of T.
    fn via(&mut self, rse: &Rse, value: &Expr, els: &Expr) -> Result<Value, String> {
        let key = rse as *const Rse as usize;
        if let Some(v) = self.once_for_loop(key, true, |ex| ex.via(rse, value, els))? {
            return Ok(v);
        }
        let vars = match self.fixed.get(&key) {
            Some(v) => v.clone(),
            None => {
                self.keeping(key);
                let v = fixed_via(rse, value, els).map(std::rc::Rc::new);
                self.fixed.insert(key, v.clone());
                v
            }
        };
        let now: Option<Vec<Value>> = vars.and_then(|v| v.iter().map(|n| self.variables.get(*n as usize).cloned()).collect());
        if let (Some(now), Some((then, v))) = (&now, self.fixed_values.get(&key)) {
            if if self.of_loop { !reads_union(rse) } else { now == then } {
                return Ok(v.clone());
            }
        }
        let bindings = self.open_rse(rse)?;
        let v = match bindings.len() {
            0 => self.eval(els)?,
            1 => {
                let b = bindings.into_iter().next().expect("len checked");
                self.with_binding(&b, |ex| ex.eval(value))?
            }
            // the engine's sing_err, as everywhere singular
            _ => return Err("multiple rows in singleton select".into()),
        };
        if let Some(now) = now {
            self.fixed_values.insert(key, (now, v.clone()));
        }
        Ok(v)
    }

    /// Everything read and kept for later rows is read again after a
    /// write: an invariant subquery, an EXISTS probe table.
    fn forget_reads(&mut self) {
        self.write_seq += 1;
        self.computed.clear();
        self.invariant_rows.clear();
        self.any_probes.clear();
        self.any_seen.clear();
        self.fixed_values.clear();
        self.defaults.borrow_mut().clear();
    }

    /// Whether this executor writes `relation`, decided from the catalog
    /// and kept. A write to a table is more than the record: its triggers
    /// run ([Exec::fire]), its unique and foreign keys are verified and
    /// NOT NULL is tested ([Exec::constraints]), a column a store leaves
    /// out takes its default; a CHECK is a trigger of
    /// the system's, fired after the user's, and so is what a foreign key
    /// does when its target goes or is re-keyed (CASCADE, SET NULL, SET
    /// DEFAULT), after which the keys referred to are verified
    /// ([Exec::referred_check]). What is not converted refuses: a
    /// domain's validation, a computed column, a view, a temporary or
    /// external table and a system one.
    fn writable(&mut self, relation: &str) -> Result<std::rc::Rc<Writable>, String> {
        if let Some(w) = self.writable.get(relation) {
            return Ok(w.clone());
        }
        let file = self.file;
        let w = fire_crab_ods::memo::memo(file, "exe::writable", relation, || self.writable_read(relation))?;
        self.writable.insert(relation.to_string(), w.clone());
        Ok(w)
    }

    /// ...read from the catalog alone, nothing of the request's: what it says
    /// is held as long as the pages it is read from ([fire_crab_ods::memo]).
    fn writable_read(&mut self, relation: &str) -> Result<std::rc::Rc<Writable>, String> {
        let no = |what: &str| Err(format!("a write to a relation with {} unconverted", what));
        let rel = resolve_relation(self.file, self.page_size, relation)
            .ok_or_else(|| format!("relation {} not found", relation))?;
        let null = |v: Option<&Value>| matches!(v, None | Some(Value::Null));
        let zero = |v: Option<&Value>| matches!(v, None | Some(Value::Null) | Some(Value::Int(0)));
        let named = |v: Option<&Value>, n: &str| matches!(v, Some(Value::Text(t)) if t.trim_end() == n);
        let of_it = |t: &str| t == relation;
        let (rc, rows) = self.catalog_of("RDB$RELATIONS", "RDB$RELATION_NAME", &of_it, &["RDB$SCHEMA_NAME", "RDB$VIEW_BLR", "RDB$EXTERNAL_FILE", "RDB$RELATION_TYPE", "RDB$SYSTEM_FLAG"])?;
        let mine: Vec<&Vec<Value>> =
            rows.iter().filter(|r| named(r.get(rc("RDB$RELATION_NAME")), relation)).collect();
        if mine.len() != 1 {
            return no("another of its name, or no catalog row,");
        }
        let r = mine[0];
        let Some(Value::Text(schema)) = r.get(rc("RDB$SCHEMA_NAME")) else {
            return no("no schema");
        };
        let schema = schema.trim_end().to_string();
        let quoted = format!("\"{}\".\"{}\"", schema, relation);
        if !null(r.get(rc("RDB$VIEW_BLR")))
            || !null(r.get(rc("RDB$EXTERNAL_FILE")))
            || !zero(r.get(rc("RDB$RELATION_TYPE")))
            || !zero(r.get(rc("RDB$SYSTEM_FLAG")))
        {
            return no("a view's, a temporary, an external or a system table's nature");
        }
        // its triggers, in the order they fire (EXE_execute_triggers runs
        // the vector MET_load_trigger filled by RDB$TRIGGER_SEQUENCE)
        let (tc, rows) = self.catalog_of(
            "RDB$TRIGGERS",
            "RDB$RELATION_NAME",
            &of_it,
            &["RDB$SYSTEM_FLAG", "RDB$TRIGGER_INACTIVE", "RDB$TRIGGER_NAME", "RDB$TRIGGER_TYPE", "RDB$TRIGGER_BLR", "RDB$ENGINE_NAME", "RDB$TRIGGER_SEQUENCE"],
        )?;
        let mut triggers: Vec<Trigger> = Vec::new();
        let mut checks: Vec<usize> = Vec::new();
        let mut pending_defaults = false;

        for r in rows.iter().filter(|r| named(r.get(tc("RDB$RELATION_NAME")), relation)) {
            // fb_sysflag_check_constraint, fb_sysflag_referential_constraint:
            // a CHECK's trigger and a foreign key's action (ON UPDATE /
            // ON DELETE, on the table referred to) run as any other
            let check = matches!(r.get(tc("RDB$SYSTEM_FLAG")), Some(Value::Int(3)));
            let action = matches!(r.get(tc("RDB$SYSTEM_FLAG")), Some(Value::Int(4)));
            if !zero(r.get(tc("RDB$SYSTEM_FLAG"))) && !check && !action {
                return no("a trigger of the system's that is no CHECK and no foreign key's action");
            }
            if !zero(r.get(tc("RDB$TRIGGER_INACTIVE"))) {
                continue;
            }
            let (Some(Value::Text(name)), Some(Value::Int(kind)), Some(Value::Blob(brel, brec))) =
                (r.get(tc("RDB$TRIGGER_NAME")), r.get(tc("RDB$TRIGGER_TYPE")), r.get(tc("RDB$TRIGGER_BLR")))
            else {
                return no("a trigger without a name, a type or BLR");
            };
            if !null(r.get(tc("RDB$ENGINE_NAME"))) || *kind > 127 {
                return no("an external trigger");
            }
            let sequence = match r.get(tc("RDB$TRIGGER_SEQUENCE")) {
                Some(Value::Int(n)) => *n,
                _ => 0,
            };
            let bytes = fire_crab_ods::format::read_blob_content(self.file, self.page_size, *brel, *brec).ok_or("a trigger's BLR is not read - unconverted")?;
            let mut t = parse_trigger(&bytes).map_err(|e| format!("trigger {}: {}{}", name.trim_end(), e, if e.ends_with("unconverted") { "" } else { " - unconverted" }))?;
            (t.name, t.sequence, t.kind) = (name.trim_end().to_string(), sequence, *kind);
            t.system = check || action;
            pending_defaults |= !t.column_vars.is_empty();
            if check {
                checks.push(triggers.len());
            }

            triggers.push(t);
        }
        if !checks.is_empty() {
            let (cc, rows) = self.catalog_of("RDB$CHECK_CONSTRAINTS", "RDB$TRIGGER_NAME", &|_| true, &["RDB$SCHEMA_NAME", "RDB$CONSTRAINT_NAME"])?;
            for i in checks {
                let of = rows.iter().find(|r| named(r.get(cc("RDB$TRIGGER_NAME")), &triggers[i].name) && named(r.get(cc("RDB$SCHEMA_NAME")), &schema));
                match of.and_then(|r| r.get(cc("RDB$CONSTRAINT_NAME"))) {
                    Some(Value::Text(c)) => triggers[i].constraint = Some(c.trim_end().to_string()),
                    _ => return no("a CHECK's trigger of no constraint"),
                }
            }
        }
        if pending_defaults {
            // a column's default: its own (RDB$RELATION_FIELDS), else its
            // domain's (MET_get_relation_field)
            let (fc, fields) = self.catalog_of("RDB$RELATION_FIELDS", "RDB$RELATION_NAME", &|_| true, &["RDB$FIELD_NAME", "RDB$FIELD_SOURCE", "RDB$DEFAULT_VALUE"])?;
            let (dc, domains) = self.catalog_of("RDB$FIELDS", "RDB$FIELD_NAME", &|_| true, &["RDB$DEFAULT_VALUE"])?;
            for t in triggers.iter_mut() {
                let mut found = Vec::new();
                for (var, rel_name, field) in &t.column_vars {
                    let Some(rf) = fields.iter().find(|r| named(r.get(fc("RDB$RELATION_NAME")), rel_name) && named(r.get(fc("RDB$FIELD_NAME")), field)) else {
                        return no("a trigger variable of a column that is not found");
                    };
                    let of_domain = || match rf.get(fc("RDB$FIELD_SOURCE")) {
                        Some(Value::Text(src)) => domains.iter().find(|d| named(d.get(dc("RDB$FIELD_NAME")), src.trim_end())).and_then(|d| d.get(dc("RDB$DEFAULT_VALUE"))),
                        _ => None,
                    };
                    let blob = match rf.get(fc("RDB$DEFAULT_VALUE")) {
                        Some(Value::Blob(a, b)) => Some((*a, *b)),
                        _ => match of_domain() {
                            Some(Value::Blob(a, b)) => Some((*a, *b)),
                            _ => None,
                        },
                    };
                    if let Some((a, b)) = blob {
                        let bytes = fire_crab_ods::format::read_blob_content(self.file, self.page_size, a, b).ok_or("a column's default is not read - unconverted")?;
                        found.push((*var, parse_default_expr(&bytes).map_err(|e| format!("a column's default: {} - unconverted", e))?));
                    }
                }
                t.defaults = std::rc::Rc::new(found);
            }
        }
        // RelationNode::makeVersion... the runtime list (DdlNodes.epp): the
        // user's triggers by sequence, then the system's by sequence - a
        // CHECK judges what the user's BEFORE triggers have made of the record
        triggers.sort_by(|a, b| {
            (a.system, a.sequence)
                .cmp(&(b.system, b.sequence))
                .then_with(|| fire_crab_ods::sortrec::cmp_trigger_names(&a.name, &b.name))
        });
        let (fc, rows) = self.catalog_of(
            "RDB$RELATION_FIELDS",
            "RDB$RELATION_NAME",
            &of_it,
            &["RDB$FIELD_ID", "RDB$NULL_FLAG", "RDB$FIELD_SOURCE", "RDB$GENERATOR_NAME", "RDB$DEFAULT_VALUE"],
        )?;
        let mut sources = Vec::new();
        let mut plain_store = true;
        // (field id, domain) of every column that takes no NULL, by its own
        // flag - a domain's is added below
        let mut not_null: Vec<usize> = Vec::new();
        let mut of_domain: Vec<(String, usize)> = Vec::new();
        let mut default_blobs = Vec::new();
        let mut computed: Vec<usize> = Vec::new();
        let mut identity = Vec::new();
        for r in rows.iter().filter(|r| named(r.get(fc("RDB$RELATION_NAME")), relation)) {
            let Some(Value::Int(fid)) = r.get(fc("RDB$FIELD_ID")) else {
                return no("a column without a field id");
            };
            if !zero(r.get(fc("RDB$NULL_FLAG"))) {
                not_null.push(*fid as usize);
            }
            if let Some(Value::Text(t)) = r.get(fc("RDB$FIELD_SOURCE")) {
                of_domain.push((t.trim_end().to_string(), *fid as usize));
            }
            if let Some(Value::Text(g)) = r.get(fc("RDB$GENERATOR_NAME")) {
                identity.push((*fid as usize, g.trim_end().to_string()));
            }
            if let Some(Value::Blob(a, b)) = r.get(fc("RDB$DEFAULT_VALUE")) {
                default_blobs.push((*fid as usize, *a, *b));
            }
            match r.get(fc("RDB$FIELD_SOURCE")) {
                Some(Value::Text(t)) => sources.push(t.trim_end().to_string()),
                _ => return no("a column of no domain"),
            }
        }
        let (dc, rows) = self.catalog_of(
            "RDB$FIELDS",
            "RDB$FIELD_NAME",
            &|t| sources.iter().any(|s| s == t),
            &["RDB$VALIDATION_BLR", "RDB$COMPUTED_BLR", "RDB$NULL_FLAG", "RDB$DEFAULT_VALUE"],
        )?;
        for r in &rows {
            let Some(Value::Text(t)) = r.get(dc("RDB$FIELD_NAME")) else { continue };
            if !sources.iter().any(|s| s == t.trim_end()) {
                continue;
            }
            if !null(r.get(dc("RDB$VALIDATION_BLR"))) {
                return no("a validated column");
            }
            // (a computed column is no part of a record: nothing is written
            // for it, and nothing may be assigned to it - it has no slot)
            if !null(r.get(dc("RDB$COMPUTED_BLR"))) {
                computed.extend(of_domain.iter().filter(|(d, _)| d == t.trim_end()).map(|(_, f)| *f));
                continue;
            }
            if !zero(r.get(dc("RDB$NULL_FLAG"))) {
                not_null.extend(of_domain.iter().filter(|(d, _)| d == t.trim_end()).map(|(_, f)| *f));
            }
            if let Some(Value::Blob(a, b)) = r.get(dc("RDB$DEFAULT_VALUE")) {
                // (a column's own default comes before its domain's)
                for (_, f) in of_domain.iter().filter(|(d, _)| d == t.trim_end()) {
                    if !default_blobs.iter().any(|x: &(usize, _, _)| x.0 == *f) {
                        default_blobs.push((*f, *a, *b));
                    }
                }
            }
        }
        default_blobs.sort_by_key(|d| d.0);
        default_blobs.retain(|d| !computed.contains(&d.0));
        let mut defaults = Vec::new();
        for (f, a, b) in default_blobs {
            match fire_crab_ods::format::read_blob_content(self.file, self.page_size, a, b).and_then(|bytes| parse_default_expr(&bytes).ok()) {
                Some(e) => defaults.push((f, e)),
                // a default this executor does not evaluate: no store
                None => plain_store = false,
            }
        }
        let formats = relation_or_system_formats(self.file, self.page_size, rel, relation);
        let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("relation has no format")?;
        let slots = descs
            .iter()
            .enumerate()
            .map(|(f, d)| {
                use fire_crab_ods::format::dtype;
                if computed.contains(&f) {
                    return None;
                }
                let (dt, length) = match d.dtype {
                    dtype::SHORT => (blr::DT_SHORT, 2),
                    dtype::LONG => (blr::DT_LONG, 4),
                    dtype::INT64 => (blr::DT_INT64, 8),
                    dtype::DOUBLE if d.scale == 0 => (blr::DT_DOUBLE, 8),
                    dtype::TEXT => (blr::DT_TEXT2, d.length),
                    dtype::VARYING => (blr::DT_VARYING2, d.length.saturating_sub(2)),
                    dtype::SQL_DATE => (blr::DT_SQL_DATE, 4),
                    dtype::SQL_TIME => (blr::DT_SQL_TIME, 4),
                    dtype::TIMESTAMP => (blr::DT_TIMESTAMP, 8),
                    dtype::BOOLEAN => (blr::DT_BOOL, 1),
                    _ => return None,
                };
                let text = matches!(d.dtype, dtype::TEXT | dtype::VARYING);
                Some(MsgSlot {
                    dtype: dt,
                    length,
                    scale: if text { 0 } else { d.scale },
                    ttype: if text { d.sub_type as u16 } else { 0 },
                    blob_sub: 0,
                })
            })
            .collect();
        // the unique indexes, whose keys every write is checked against
        let all: Vec<PlainIndex> = match plain_indexes(self.file, self.page_size, rel, descs) {
            Ok(v) => v,
            Err(e) => return Err(format!("a write to a relation whose {} unconverted", e)),
        };
        let unique: Vec<PlainIndex> = all.iter().filter(|ix| ix.unique).cloned().collect();
        let (ic, indices) = self.catalog_of("RDB$INDICES", "RDB$INDEX_NAME", &|_| true, &["RDB$RELATION_NAME", "RDB$INDEX_ID", "RDB$FOREIGN_KEY"])?;
        let (foreign, referred) = self.foreign_keys(relation, rel, &all, &ic, &indices)?;
        // what an error names
        let columns = relation_columns(self.file, self.page_size, relation)
            .iter()
            .map(|c| {
                let fixed = descs.get(c.field_id as usize).is_some_and(|d| d.dtype == fire_crab_ods::format::dtype::TEXT);
                (c.field_id as usize, c.name.clone(), fixed)
            })
            .collect();
        let text = |v: Option<&Value>| match v {
            Some(Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        let (cc, constraints) = self.catalog_of("RDB$RELATION_CONSTRAINTS", "RDB$INDEX_NAME", &|_| true, &["RDB$CONSTRAINT_NAME"])?;
        let mut index_names = Vec::new();
        for ix in &unique {
            let Some(name) = indices
                .iter()
                .filter(|r| named(r.get(ic("RDB$RELATION_NAME")), relation))
                .find(|r| matches!(r.get(ic("RDB$INDEX_ID")), Some(Value::Int(i)) if *i == ix.id as i64 + 1))
                .and_then(|r| text(r.get(ic("RDB$INDEX_NAME"))))
            else {
                return no("a unique index of no name");
            };
            let constraint = constraints
                .iter()
                .find(|r| named(r.get(cc("RDB$INDEX_NAME")), &name))
                .and_then(|r| text(r.get(cc("RDB$CONSTRAINT_NAME"))));
            index_names.push((ix.id, format!("\"{}\".\"{}\"", schema, name), constraint));
        }
        let triggers = triggers.into_iter().map(std::rc::Rc::new).collect();
        let w = std::rc::Rc::new(Writable { slots, plain_store, defaults, identity, not_null, unique, foreign, referred, triggers, quoted, columns, index_names });
        Ok(w)
    }

    /// The foreign keys a write to `relation` has to keep: its own
    /// ([ForeignKey]) and the ones that refer to its keys ([Referred]).
    /// What `check_foreign_key` / `check_partner_index` (idx.cpp) do for
    /// plain segments (a rule that acts - CASCADE, SET NULL, SET DEFAULT - is its
    /// system trigger's work, [Exec::fire]). A foreign key with a NULL in
    /// a segment is not verified; a unique key with a NULL in one, though,
    /// IS held by a child's key with the same NULL (measured), and one
    /// that is all NULL by none. A relation may refer to itself: its key
    /// is then on both lists. The rest refuses: a key more than one foreign key refers to (the engine asks
    /// ONE of them - `idx_foreign_dep` - and which is its catalog's
    /// business).
    fn foreign_keys(&mut self, relation: &str, rel: u16, all: &[PlainIndex], ic: &impl Fn(&str) -> usize, indices: &[Vec<Value>]) -> Result<(Vec<ForeignKey>, Vec<Referred>), String> {
        let no = |what: &str| Err(format!("a write to a relation with {} unconverted", what));
        let text = |v: Option<&Value>| match v {
            Some(Value::Text(t)) => Some(t.trim_end().to_string()),
            _ => None,
        };
        // (index name, relation name, index id, the key it refers to)
        let rows: Vec<(String, String, u8, Option<String>)> = indices
            .iter()
            .filter_map(|r| {
                let id = match r.get(ic("RDB$INDEX_ID")) {
                    Some(Value::Int(i)) if *i >= 1 => (*i - 1) as u8,
                    _ => return None,
                };
                Some((text(r.get(ic("RDB$INDEX_NAME")))?, text(r.get(ic("RDB$RELATION_NAME")))?, id, text(r.get(ic("RDB$FOREIGN_KEY")))))
            })
            .collect();
        let touches = |r: &(String, String, u8, Option<String>)| {
            r.3.as_ref().is_some_and(|target| r.1 == relation || rows.iter().any(|t| t.0 == *target && t.1 == relation))
        };
        if !rows.iter().any(touches) {
            return Ok((Vec::new(), Vec::new()));
        }
        let (cc, constraints) = self.catalog_of("RDB$RELATION_CONSTRAINTS", "RDB$INDEX_NAME", &|_| true, &["RDB$CONSTRAINT_NAME"])?;
        let (lc, relations) = self.catalog_of("RDB$RELATIONS", "RDB$RELATION_NAME", &|_| true, &["RDB$SCHEMA_NAME"])?;
        let mut other = |me: &mut Self, name: &str, id: u8| -> Result<(u16, PlainIndex, String), String> {
            let other_rel = resolve_relation(me.file, me.page_size, name).ok_or_else(|| format!("relation {} not found", name))?;
            let formats = relation_or_system_formats(me.file, me.page_size, other_rel, name);
            let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("relation has no format")?;
            let ix = plain_indexes(me.file, me.page_size, other_rel, descs)
                .map_err(|e| format!("a foreign key over a relation whose {} unconverted", e))?
                .into_iter()
                .find(|ix| ix.id == id)
                .ok_or("a foreign key's other index is not there - unconverted")?;
            let schema = relations
                .iter()
                .find(|r| matches!(r.get(lc("RDB$RELATION_NAME")), Some(Value::Text(t)) if t.trim_end() == name))
                .and_then(|r| text(r.get(lc("RDB$SCHEMA_NAME"))))
                .ok_or("a relation of no schema unconverted")?;
            Ok((other_rel, ix, format!("\"{}\".\"{}\"", schema, name)))
        };
        let (mut foreign, mut referred) = (Vec::new(), Vec::new());
        for r in rows.iter().filter(|r| touches(r)) {
            let target = rows.iter().find(|t| Some(&t.0) == r.3.as_ref()).ok_or("a foreign key to no index unconverted")?;
            let Some(constraint) = constraints
                .iter()
                .find(|c| matches!(c.get(cc("RDB$INDEX_NAME")), Some(Value::Text(t)) if t.trim_end() == r.0))
                .and_then(|c| text(c.get(cc("RDB$CONSTRAINT_NAME"))))
            else {
                return no("a foreign key of no constraint");
            };
            // (what the key does when its target goes or changes - RDB$REF_CONSTRAINTS -
            // is the business of its system triggers, loaded with the relation's)
            let alike = |a: &PlainIndex, b: &PlainIndex| {
                a.segs.len() == b.segs.len() && a.descending == b.descending && a.segs.iter().zip(&b.segs).all(|(x, y)| x.1 == y.1 && x.2 == y.2)
            };
            if r.1 == relation {
                // mine, to another relation's key
                let ix = all.iter().find(|ix| ix.id == r.2).ok_or("a foreign key without its index unconverted")?.clone();
                let (parent_rel, parent_ix, _) = other(self, &target.1, target.2)?;
                if !alike(&ix, &parent_ix) {
                    return no("a foreign key keyed unlike its target");
                }
                foreign.push(ForeignKey { ix, constraint: constraint.clone(), parent: target.1.clone(), parent_rel, parent_ix });
            }
            if target.1 == relation {
                // a relation's (another's, or this one's own), to a key of mine
                if referred.iter().any(|x: &Referred| x.ix == target.2) {
                    return no("a key more than one foreign key refers to");
                }
                let mine = all.iter().find(|ix| ix.id == target.2).ok_or("a referred key without its index unconverted")?;
                let (child_rel, child_ix, child_quoted) = other(self, &r.1, r.2)?;
                if !alike(mine, &child_ix) {
                    return no("a key referred to that is keyed unlike the foreign key");
                }
                referred.push(Referred { ix: target.2, constraint, child: r.1.clone(), child_rel, child_quoted, child_ix });
            }
        }
        let _ = rel;
        Ok((foreign, referred))
    }

    /// `EXE_execute_triggers`: the relation's triggers for one event, in
    /// their order, each a request of its own - its variables, its
    /// contexts (0 the OLD record, 1 the NEW), its ROW_COUNT. What a
    /// BEFORE trigger assigned to NEW comes back in `new`. An error a
    /// trigger raises is the statement's.
    fn fire_alone(&mut self, f: Fired, wanted: &[u32]) -> Result<(), String> {
        let w = self.writable(f.relation)?;
        let t = w.triggers.iter().find(|t| t.name == f.trigger).ok_or("a trigger that is not found")?;
        if t.uses_generators {
            return Err("a trigger that draws a generator, fired alone - unconverted".into());
        }
        self.marked = statement_offsets(&t.body, &t.order, wanted).unwrap_or_default().into();
        self.fired_alone = Some(t.name.clone());
        self.fire(&w, f.relation, f.before, f.action, f.old, f.new)
    }

    fn fire(
        &mut self,
        w: &Writable,
        relation: &str,
        before: bool,
        action: i64,
        old: Option<&[Value]>,
        new: Option<&mut Vec<Value>>,
    ) -> Result<(), String> {
        if !w.triggers.iter().any(|t| t.fires(before, action)) {
            return Ok(());
        }
        if self.trigger_depth >= 8 {
            return Err("triggers nested this deep unconverted".into());
        }
        let name: std::sync::Arc<str> = relation.into();
        let blank = vec![Value::Null; w.slots.len()];
        let frame = |context: u8, row: Option<&[Value]>| StreamFrame {
            context,
            relation: Some(name.clone()),
            row: std::sync::Arc::new(row.map(|r| r.to_vec()).unwrap_or_else(|| blank.clone())),
            recno: None,
            txn: None,
            slot_descs: None,
        };
        let mut new_row = new.as_ref().map(|r| r.to_vec());
        let cursors = self.cursor_relations.len();
        // (a record a cursor stands on: a trigger's OLD and NEW are none)
        let around: Vec<String> =
            self.frames.iter().filter(|f| f.recno.is_some()).filter_map(|f| f.relation.as_ref().map(|r| r.to_string())).collect();
        self.cursor_relations.extend(around);
        let mut result = Ok(());
        // (one named: the server has the others, and their order)
        let alone = self.fired_alone.take();
        for t in w.triggers.iter().filter(|t| t.fires(before, action) && alone.as_ref().is_none_or(|n| *n == t.name)) {
            let frames = vec![frame(0, old), frame(1, new_row.as_deref())];
            let saved = (
                std::mem::replace(&mut self.frames, frames),
                std::mem::replace(&mut self.variables, vec![Value::Null; t.declares]),
                std::mem::replace(&mut self.var_slots, t.var_slots.clone()),
                std::mem::replace(&mut self.affected, Affected::default()),
                std::mem::replace(&mut self.trigger_action, action),
                std::mem::replace(&mut self.var_defaults, t.defaults.clone()),
                std::mem::replace(&mut self.for_depth, 0),
                (self.leaving.take(), self.continuing.take()),
            );
            let outer_needs = std::mem::replace(&mut self.needs, request_needs(&t.body));
            self.trigger_depth += 1;
            // the trigger's request runs under a savepoint of its own, and
            // an error it ends in undoes that before it goes on up (EXE_start)
            let call = self.save_enter(SaveKind::Call);
            result = self.stmt(&t.body);
            match result {
                Ok(()) => self.save_leave(call),
                Err(_) => self.save_rollback(call),
            }
            self.trigger_depth -= 1;
            self.needs = outer_needs;
            let frames = std::mem::replace(&mut self.frames, saved.0);
            self.variables = saved.1;
            self.var_slots = saved.2;
            self.affected = saved.3;
            self.trigger_action = saved.4;
            self.var_defaults = saved.5;
            self.for_depth = saved.6;
            (self.leaving, self.continuing) = saved.7;
            if let Err(e) = &result {
                let mut e = e.clone();
                if let (true, Some(c)) = (e == CHECK_VIOLATED, &t.constraint) {
                    e = format!("Operation violates CHECK constraint \"{}\" on view or table {}", c, w.quoted);
                }
                // the engine's stack trace, one status string: the trigger
                // the error left, then each one around it on a line of its
                // own. A trigger of the system's has no line and column to
                // name; a user's has, and is not named here.
                if !t.system && e != CHECK_VIOLATED && !e.ends_with(IN_TRIGGER) && names_a_record(&e) {
                    e += IN_TRIGGER;
                }
                if t.system && is_runtime_error(&e) {
                    let schema = w.quoted.split('.').next().unwrap_or("");
                    e += if e.contains("At trigger ") { "\nAt trigger " } else { " -At trigger " };
                    e += &format!("{}.\"{}\"", schema, t.name);
                }
                result = Err(e);
            }
            if result.is_err() {
                break;
            }
            if before && new_row.is_some() {
                new_row = frames.into_iter().find(|f| f.context == 1).map(|f| (*f.row).clone());
            }
        }
        self.cursor_relations.truncate(cursors);
        if let (Ok(()), Some(target), Some(row)) = (&result, new, new_row) {
            *target = row;
        }
        result
    }

    /// How many records have `key` in an index, as the request sees the
    /// relation now. The first times by the index itself, with what the
    /// request wrote beside it: a block that stores one row read every key
    /// of the table for it. Then from the keys held ([Exec::key_map]).
    fn key_uses(&mut self, rel: u16, relation: &str, ix: &PlainIndex, key: &[u8]) -> Result<u32, String> {
        const BY_INDEX_FIRST: u32 = 200;
        if !self.keys.contains_key(&(rel, ix.id)) {
            let asked = self.keys_asked.entry((rel, ix.id)).or_default();
            *asked += 1;
            if *asked <= BY_INDEX_FIRST {
                if let Some(n) = self.key_uses_by_index(rel, relation, ix, key)? {
                    return Ok(n);
                }
            }
            self.key_map(rel, relation, ix)?;
        }
        Ok(self.keys[&(rel, ix.id)].get(key).copied().unwrap_or(0))
    }

    fn key_uses_by_index(&mut self, rel: u16, relation: &str, ix: &PlainIndex, key: &[u8]) -> Result<Option<u32>, String> {
        let Some(table) = self.table(relation).filter(|t| t.rel == rel) else { return Ok(None) };
        let Some(hits) = fire_crab_ods::btr::lookup_key(self.file, self.page_size, rel, ix.id, key, ix.descending) else { return Ok(None) };
        // (what a check reads is no read of the statement's)
        let _uncounted = fire_crab_ods::relstats::freeze();
        let found = self.fetch_by_recno(rel, &table.formats, hits.into_iter().map(|(_, n)| n).collect(), None)?;
        let has = |row: &[Value]| -> Result<u32, String> {
            let (k, nulls) = ix.key_nulls(row).map_err(|e| format!("{} unconverted", e))?;
            Ok(u32::from(!nulls && k == key))
        };
        let written = self.overlay.get(&rel);
        let mut n = 0;
        for h in found.iter().filter(|h| written.is_none_or(|w| !w.contains_key(&h.recno))) {
            n += has(&h.row)?;
        }
        for row in written.into_iter().flat_map(|w| w.values()).flatten() {
            n += has(row)?;
        }
        // ...and the records stored without a known place
        if self.stored.contains(&rel) {
            for c in self.changes.iter().filter(|c| c.recno.is_none() && c.placed.is_none()) {
                if let Some(row) = &c.row {
                    if resolve_relation(self.file, self.page_size, &c.relation) == Some(rel) {
                        n += has(row)?;
                    }
                }
            }
        }
        Ok(Some(n))
    }

    /// The keys in use in an index, counted, as the request sees the
    /// relation now - made once and kept current by [Exec::constraints].
    fn key_map(&mut self, rel: u16, relation: &str, ix: &PlainIndex) -> Result<(), String> {
        if self.keys.contains_key(&(rel, ix.id)) {
            return Ok(());
        }
        let was = std::mem::replace(&mut self.write_scan, true);
        let rows = self.scan_relation(relation);
        self.write_scan = was;
        let mut set: std::collections::HashMap<Vec<u8>, u32> = Default::default();
        for h in rows? {
            let (key, nulls) = ix.key_nulls(&h.row).map_err(|e| format!("{} unconverted", e))?;
            if !nulls {
                *set.entry(key).or_default() += 1;
            }
        }
        self.keys.insert((rel, ix.id), set);
        Ok(())
    }

    /// The rows of a system relation, with a name -> field id lookup (a name it
    /// does not have answers an id no row reaches): only those whose `key` - a name, without its pad -
    /// `keep` takes, and of them `key` and the columns in `want` (the others
    /// are NULL), as the readers of the catalog see them and not the request's
    /// snapshot. A write read every column of every row of six system
    /// relations to know one table (5 ms before each block's first store).
    fn catalog_of(&mut self, name: &str, key: &str, keep: &dyn Fn(&str) -> bool, want: &[&str]) -> Result<(impl Fn(&str) -> usize, Vec<Vec<Value>>), String> {
        let cols = relation_columns(self.file, self.page_size, name);
        let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize).ok_or_else(|| format!("{}.{} not found", name, n));
        let at = fid(key)?;
        let mut width = vec![at];
        for w in want {
            width.push(fid(w)?);
        }
        let last = width.iter().max().map_or(0, |m| m + 1);
        let (mut first, mut all) = (vec![false; last], vec![false; last]);
        first[at] = true;
        width.iter().for_each(|f| all[*f] = true);
        let rel = resolve_relation(self.file, self.page_size, name).ok_or_else(|| format!("relation {} not found", name))?;
        let taken = |row: &[Value]| matches!(row.get(at), Some(Value::Text(t)) if keep(t.trim_end()));
        let formats = relation_or_system_formats(self.file, self.page_size, rel, name);
        let tips = TipChain::read(self.file, self.page_size).ok_or("cannot read transaction inventory")?;
        let defaults = self.newest_defaults(rel);
        let mut rows = Vec::new();
        for no in relation_data_pages(self.file, self.page_size, rel) {
            let Some(dp) = fire_crab_ods::page_at(self.file, self.page_size, no).and_then(DataPage::decode) else { continue };
            for r in dp.records() {
                let Some((image, format)) = fire_crab_ods::data::catalog_version(self.file, self.page_size, &r, Some(&tips)) else { continue };
                let descs = formats.iter().find(|(n, _)| *n == format).map_or(&[][..], |(_, d)| d);
                let of = |mask: &[bool]| {
                    let row = fire_crab_ods::format::present_record_wanted(&image, format, &formats, &defaults, mask);
                    fire_crab_ods::names::guard_row(row, descs)
                };
                if taken(&of(&first)) {
                    rows.push(of(&all));
                }
            }
        }
        Ok((move |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize).unwrap_or(usize::MAX), rows))
    }

    /// The fields of `name` the running tree reads through `context`, as
    /// a decode mask by field id - None where the whole record is read:
    /// a MODIFY's or ERASE's context, a COMPUTED BY column among those
    /// named (its expression reads other fields of the row), a name the
    /// catalog does not know.
    fn wanted(&mut self, context: u8, name: &str) -> Option<std::rc::Rc<Vec<bool>>> {
        if decode_all() || self.needs.whole.contains(&context) {
            return None;
        }
        let key = (context, name.to_string());
        if let Some(m) = self.needs.masks.borrow().get(&key) {
            return m.clone();
        }
        let needs = self.needs.clone();
        let mut mask: Option<Vec<bool>> = Some(Vec::new());
        let mut set = |mask: &mut Option<Vec<bool>>, fid: usize| {
            if let Some(m) = mask.as_mut() {
                if m.len() <= fid {
                    m.resize(fid + 1, false);
                }
                m[fid] = true;
            }
        };
        if let Some(names) = needs.fields.names.get(&context) {
            for n in names {
                match self.field_entry(name, n) {
                    // (the record's key and version are no fields of it)
                    Ok((fid, None)) if fid >= KEY_FID.min(VERSION_FID) => {}
                    Ok((fid, None)) => set(&mut mask, fid),
                    _ => mask = None,
                }
            }
        }
        if let Some(slots) = needs.fields.slots.get(&context) {
            for s in slots {
                set(&mut mask, *s as usize);
            }
        }
        let mask = mask.map(std::rc::Rc::new);
        needs.masks.borrow_mut().insert(key, mask.clone());
        mask
    }

    fn scan_relation(&mut self, name: &str) -> Result<Vec<RowHit>, String> {
        self.scan_relation_wanted(name, None)
    }

    /// A relation whose rows are in no page of its own - a view, a virtual
    /// relation (`MON$..`, `RDB$CONFIG`), an external file - has no pointer
    /// page, and a scan of it found nothing: the body answered as over an
    /// empty table. The interpreter, which computes such rows, runs it.
    fn has_pages(&mut self, rel: u16, name: &str) -> Result<(), String> {
        if !self.paged.contains(&rel) {
            if !fire_crab_ods::pointer::relation_has_pointer_page(self.file, rel) {
                return Err(format!("relation {} has no pages of its own - unconverted", name));
            }
            self.paged.insert(rel);
        }
        Ok(())
    }

    fn scan_relation_wanted(&mut self, name: &str, wanted: Option<&[bool]>) -> Result<Vec<RowHit>, String> {
        Ok(self.scan_relation_pages(name, wanted, 0..usize::MAX, None)?.0)
    }

    /// ...a part of its data pages, and whether there are more
    /// ([fire_crab_ods::tra::visible_rows_each]) - a part only of a relation
    /// this request has not written.
    fn scan_relation_pages(&mut self, name: &str, wanted: Option<&[bool]>, pages: std::ops::Range<usize>, keep: Option<&Keep>) -> Result<(Vec<RowHit>, bool), String> {
        let rel = resolve_relation(self.file, self.page_size, name)
            .ok_or_else(|| format!("relation {} not found", name))?;
        self.has_pages(rel, name)?;
        if self.stored.contains(&rel) && !self.write_scan {
            return Err("a scan of a relation this request stored into unconverted".into());
        }
        let formats = relation_or_system_formats(self.file, self.page_size, rel, name);
        let (_, descs) = formats
            .iter()
            .max_by_key(|(n, _)| *n)
            .ok_or("relation has no format")?;
        let descs = descs.clone();
        let tips = TipChain::read(self.file, self.page_size)
            .ok_or("cannot read transaction inventory")?;
        // present EACH record through the format that describes IT, not
        // through the newest one alone: an older row's exact-numeric
        // columns re-scale, its short image extends with the newest
        // format's defaults, and its fields sit at their own offsets.
        // visible_rows decoded every row at `descs` (the newest) and so
        // lost scale, offsets and the default section for an old row -
        // the F1 defect, a selectable procedure or function reading
        // wrong numbers where a client SELECT over the same file read
        // right ones.
        let newest_defaults = self.newest_defaults(rel);
        // (each row PRESENTED as it is read and its image dropped: the
        // image is the record's full declared length, the values are not)
        let mut rows: Vec<RowHit> = Vec::new();
        let more = visible_rows_now_each(self.file, self.page_size, rel, pages, &tips, &mut |vr| {
            let row = match wanted {
                Some(w) => fire_crab_ods::format::present_record_wanted(&vr.image, vr.format, &formats, &newest_defaults, w),
                None => fire_crab_ods::format::present_record(&vr.image, vr.format, &formats, &newest_defaults),
            };
            if keep.is_none_or(|k| k.keeps(&row)) {
                rows.push(RowHit { row, recno: vr.recno, txn: vr.txn })
            }
        });
        // an old row whose value the newest format cannot PRESENT rides as
        // OutOfRange; the engine raises 22003 LAZILY, only where that value
        // is used - which this executor does not track (`COUNT(N)` counted
        // it, ovlazy under the switch) - so it fails the run
        if rows.iter().any(|h| h.row.iter().any(|v| matches!(v, Value::OutOfRange))) {
            return Err("an out-of-range presentation unconverted".into());
        }
        // ...read through what this request wrote: a changed row in its
        // place with its new values, an erased one gone
        let rows = match self.overlay.get(&rel) {
            None => rows,
            Some(written) => rows
                .into_iter()
                .filter_map(|mut h| match written.get(&h.recno) {
                    None => Some(h),
                    Some(None) => None,
                    Some(Some(row)) => {
                        h.row = (**row).clone();
                        h.txn = WRITTEN_TXN;
                        Some(h)
                    }
                })
                .collect(),
        };
        // ...with the records it stored where the engine would have put
        // them, each at its record number among the others
        let mut rows = rows;
        if let Some(written) = self.overlay.get(&rel) {
            let placed: Vec<u64> = self
                .changes
                .iter()
                .filter(|c| resolve_relation(self.file, self.page_size, &c.relation) == Some(rel))
                .filter_map(|c| c.placed)
                .collect();
            if !placed.is_empty() {
                for recno in placed {
                    if let Some(Some(row)) = written.get(&recno) {
                        rows.push(RowHit { row: (**row).clone(), recno, txn: WRITTEN_TXN });
                    }
                }
                rows.sort_by_key(|h| h.recno);
            }
        }
        // ...and, for a writing loop, the records it stored without a
        // known place (addressed by their index in the change list)
        if self.stored.contains(&rel) {
            for (i, c) in self.changes.iter().enumerate() {
                if let (None, Some(row)) = (c.recno, &c.row) {
                    if resolve_relation(self.file, self.page_size, &c.relation) == Some(rel) {
                        rows.push(RowHit { row: (**row).clone(), recno: NEW_RECORD + i as u64, txn: WRITTEN_TXN });
                    }
                }
            }
        }
        Ok((rows, more))
    }

    /// The newest RDB$FORMATS default section of a relation - the values
    /// a record shorter than the newest format shows for the fields it
    /// does not carry (an `ALTER TABLE ... ADD ... DEFAULT` after rows).
    fn newest_defaults(&self, rel: u16) -> std::rc::Rc<Vec<(usize, Value)>> {
        if let Some(d) = self.defaults.borrow().get(&rel) {
            return d.clone();
        }
        let (file, ps) = (self.file, self.page_size);
        let d = fire_crab_ods::memo::memo(file, "exe::newest_defaults", &rel.to_string(), || {
            let all = fire_crab_ods::relation_format_defaults(file, ps, rel);
            std::rc::Rc::new(all.into_iter().max_by_key(|(n, _)| *n).map(|(_, d)| d).unwrap_or_default())
        });
        self.defaults.borrow_mut().insert(rel, d.clone());
        d
    }

    /// `EXISTS (SELECT .. FROM R WHERE R.k = <outer> [AND ..])` AS A PROBE:
    /// R is read once and hashed by its side of the equality, and each
    /// outer row looks its key up; the WHOLE filter still decides every
    /// candidate. None keeps the per-row opening - for the first few
    /// evaluations always (one outer row over a large R is better served
    /// by R's index than by reading all of R), and whenever the subquery
    /// is more than a filtered relation or its keys do not hash.
    /// 2000 outer rows over an unindexed 20000-row R: 29 s per-row.
    fn any_by_probe(&mut self, rse: &Rse) -> Result<Option<bool>, String> {
        const PER_ROW_FIRST: u32 = 8;
        let Some(filter) = rse.boolean.as_ref() else { return Ok(None) };
        if !matches!(rse.stream, Stream::Relation { .. })
            || !rse.sort.is_empty()
            || rse.first.is_some()
            || rse.skip.is_some()
            || !rse.project.is_empty()
            || !rse.plan_indices.is_empty()
            || rse.singular
        {
            return Ok(None);
        }
        // AN INDEXED EQUALITY STAYS PER ROW: the first openings went
        // through [Exec::keyed_scan], one index lookup each, which beats
        // reading and hashing the whole relation once (1000 outer rows over
        // a 10000-row R with an index on the key: 12.5 ms per row, 17.5 by
        // the hash, the engine 4)
        if let Stream::Relation { context, .. } = &rse.stream {
            if self.keyed_contexts.contains(context) {
                return Ok(None);
            }
        }
        let key = rse as *const Rse as usize;
        if !self.any_seen.contains_key(&key) {
            self.keeping(key);
        }
        let seen = self.any_seen.entry(key).or_insert(0);
        *seen += 1;
        if *seen <= PER_ROW_FIRST {
            return Ok(None);
        }
        if !self.any_probes.contains_key(&key) {
            let rows = std::rc::Rc::new(self.open_stream(&rse.stream, None, &[])?);
            let built = self.build_any_probe(Some(filter), &rows)?;
            self.invariant_rows.insert(key, Some(rows));
            self.any_probes.insert(key, built.map(std::rc::Rc::new));
        }
        let Some(Some(probe)) = self.any_probes.get(&key).cloned() else { return Ok(None) };
        let Some(Some(rows)) = self.invariant_rows.get(&key).cloned() else { return Ok(None) };
        let v = self.eval(&probe.outer_key)?;
        match probe_key(&v) {
            Some(None) => Ok(Some(false)), // NULL equals nothing
            Some(Some(k)) if k.kind() == probe.kind => {
                {
                    for i in probe.table.rows(&k) {
                        if self.with_binding(&rows[i], |ex| ex.bool_eval(filter))? == Some(true) {
                            return Ok(Some(true));
                        }
                    }
                }
                Ok(Some(false))
            }
            _ => Ok(None),
        }
    }

    /// An outer join step's hash: the side that is NOT driving, keyed by
    /// its operand of an equality conjunct of the ON that crosses the
    /// step. `drive_right` says the right (second) side drives - a RIGHT
    /// join - and the left one is hashed. None when the ON has no such
    /// conjunct, a side is empty, or a key of the hashed side does not
    /// hash or the keys are not all of one kind (the nested loop then
    /// decides every pair, as before).
    fn outer_probe(
        &mut self,
        on: Option<&Bool>,
        side_a: &[Vec<StreamFrame>],
        side_b: &[Vec<StreamFrame>],
        drive_right: bool,
    ) -> Result<Option<OuterProbe>, String> {
        let (Some(on), Some(fa), Some(fb)) = (on, side_a.first(), side_b.first()) else { return Ok(None) };
        let a_ctx: Vec<u8> = fa.iter().map(|f| f.context).collect();
        let b_ctx: Vec<u8> = fb.iter().map(|f| f.context).collect();
        let Some((a_key, b_key)) = equi_key(on, &a_ctx, &b_ctx) else { return Ok(None) };
        let (drive_key, hash_key_expr, hashed) =
            if drive_right { (b_key, a_key, side_a) } else { (a_key, b_key, side_b) };
        let mut table = KeyRows::default();
        for (i, sb) in hashed.iter().enumerate() {
            match self.key_in(sb, &hash_key_expr)? {
                Some(Some(k)) => table.push(k, i),
                Some(None) => {} // NULL: never equal
                None => return Ok(None),
            }
        }
        let kinds: std::collections::HashSet<char> = table.keys().map(|k| k.kind()).collect();
        if kinds.len() > 1 {
            return Ok(None);
        }
        Ok(Some(OuterProbe { drive_key, table, kind: kinds.into_iter().next() }))
    }

    /// The hashed side's rows one driving binding can match: its bucket,
    /// nothing for a NULL key, and the WHOLE side (`all`) for a key that
    /// does not hash or is of another kind than the bucket keys - the pair
    /// walk then meets what it met before the hash existed.
    fn probe_candidates<'p>(
        &mut self,
        p: &'p OuterProbe,
        driver: &[StreamFrame],
        all: usize,
    ) -> Result<Candidates<'p>, String> {
        Ok(match self.key_in(driver, &p.drive_key)? {
            Some(None) => Candidates::All(0..0),
            Some(Some(k)) => match p.kind {
                Some(c) if k.kind() != c => Candidates::All(0..all),
                _ => Candidates::Bucket(p.table.rows(&k)),
            },
            None => Candidates::All(0..all),
        })
    }

    /// The hash of an invariant subquery's rows by its side of a bare
    /// `outer = inner` comparison - None when the comparison is not that,
    /// a key does not hash, or the keys are not all of one kind.
    fn build_any_probe(
        &mut self,
        comparison: Option<&Bool>,
        rows: &[Vec<StreamFrame>],
    ) -> Result<Option<AnyProbe>, String> {
        let Some(c) = comparison else { return Ok(None) };
        let Some(first) = rows.first() else { return Ok(None) };
        let inner: Vec<u8> = first.iter().map(|f| f.context).collect();
        let outer: Vec<u8> = self.frames.iter().map(|f| f.context).filter(|c| !inner.contains(c)).collect();
        if self.frames.iter().any(|f| inner.contains(&f.context)) {
            return Ok(None); // a context number bound on both sides
        }
        let Some((outer_key, inner_key)) = equi_key(c, &outer, &inner) else { return Ok(None) };
        let mut table = KeyRows::default();
        let mut kind: Option<char> = None;
        let mut nulls = false;
        for (i, row) in rows.iter().enumerate() {
            match self.key_in(row, &inner_key)? {
                Some(Some(k)) => {
                    let ch = k.kind();
                    if *kind.get_or_insert(ch) != ch {
                        return Ok(None);
                    }
                    table.push(k, i);
                }
                Some(None) => nulls = true, // NULL: equal to nothing
                None => return Ok(None),
            }
        }
        let Some(kind) = kind else { return Ok(None) };
        Ok(Some(AnyProbe { outer_key, table, kind, nulls }))
    }

    /// [probe_key] of an expression over one binding. A plain column is
    /// read where it is: no frame pushed, no value copied.
    fn key_in(&mut self, binding: &[StreamFrame], key: &Expr) -> Result<Option<Option<HKey>>, String> {
        if let Expr::Field(ctx, name) = key {
            if let Some(StreamFrame { relation: Some(rel), row, .. }) = binding.iter().rev().find(|f| f.context == *ctx) {
                if let (fid @ 0..VERSION_FID, None) = self.field_entry(rel, name)? {
                    return Ok(probe_key(row.get(fid).unwrap_or(&Value::Null)));
                }
            }
        }
        let v = self.with_binding(binding, |ex| ex.eval(key))?;
        Ok(probe_key(&v))
    }

    /// Run an evaluation with a binding's frames pushed.
    fn with_binding<T>(
        &mut self,
        binding: &[StreamFrame],
        f: impl FnOnce(&mut Self) -> Result<T, String>,
    ) -> Result<T, String> {
        let depth = self.frames.len();
        self.frames.extend(binding.iter().cloned());
        let r = f(self);
        self.frames.truncate(depth);
        r
    }

    /// A FIRST/SKIP operand: a non-negative count.
    fn eval_count(&mut self, e: &Expr) -> Result<usize, String> {
        match self.eval(e)? {
            Value::Int(n) if n >= 0 => Ok(n as usize),
            Value::Int(_) => Err("negative row limit".into()),
            _ => Err("row limit is not an integer".into()),
        }
    }

    /// The AggregatedStream: fold the inner rse's rows into groups by
    /// the group-by keys, one output row per group, slot-indexed by
    /// the map. Aggregate semantics are the engine's: COUNT of no
    /// rows is 0 but SUM/AVG/MIN/MAX of no rows are NULL; NULL
    /// operands do not contribute; integer AVG truncates (sum/count
    /// in integer division). A zero-row source with NO group keys
    /// still yields ONE row - the aggregate of the empty set.
    /// `SELECT COUNT(*) FROM T` - no group, no filter, every item a bare
    /// COUNT(*), over one relation this request has not written: the
    /// visible records COUNTED, none of them presented. The general path
    /// presented every row into values, framed it, and dropped it all
    /// again for a number no column feeds - 40% of a full-scan COUNT(*)
    /// was malloc and free (perf, 2026-12-26). None takes that path.
    #[allow(clippy::type_complexity)]
    fn count_star_only(&mut self, agg: &Aggregate) -> Result<Option<(Vec<Vec<Value>>, Option<Vec<SlotDesc>>)>, String> {
        let src = &agg.source;
        let Stream::Relation { name, .. } = &src.stream else { return Ok(None) };
        if !agg.group_by.is_empty()
            || agg.map.is_empty()
            || !agg.map.iter().all(|(_, m)| matches!(m, MapItem::Agg(v, None) if *v == blr::AGG_COUNT))
            || src.boolean.is_some()
            || !src.sort.is_empty()
            || src.first.is_some()
            || src.skip.is_some()
            || !src.project.is_empty()
            || !src.plan_indices.is_empty()
            || src.singular
            || src.lock
        {
            return Ok(None);
        }
        let Some(rel) = resolve_relation(self.file, self.page_size, name) else { return Ok(None) };
        if self.overlay.contains_key(&rel) || self.stored.contains(&rel) {
            return Ok(None);
        }
        self.has_pages(rel, name)?;
        let tips = TipChain::read(self.file, self.page_size).ok_or("cannot read transaction inventory")?;
        let mut n: i64 = 0;
        visible_rows_now_each(self.file, self.page_size, rel, 0..usize::MAX, &tips, &mut |_| n += 1);
        Ok(Some(Self::counted(agg, n)))
    }

    /// The one row of an aggregate that only counts rows.
    #[allow(clippy::type_complexity)]
    fn counted(agg: &Aggregate, n: i64) -> (Vec<Vec<Value>>, Option<Vec<SlotDesc>>) {
        let width = agg.map.iter().map(|(s, _)| *s as usize + 1).max().unwrap_or(0);
        let mut row = vec![Value::Null; width];
        let mut descs = vec![SlotDesc { dtype: fire_crab_ods::format::dtype::LONG, len: 4, charset: 0, coll: 0 }; width];
        for (slot, _) in &agg.map {
            row[*slot as usize] = Value::Int(n);
            descs[*slot as usize] = SlotDesc { dtype: fire_crab_ods::format::dtype::INT64, len: 8, charset: 0, coll: 0 };
        }
        // (the general path stamps no descriptors when the source had no
        // row - the same here)
        (vec![row], if n == 0 { None } else { Some(descs) })
    }

    /// COUNT, SUM, AVG, MIN and MAX of whole-number columns over one
    /// relation, each record folded as it is read: the general path made a
    /// row of values and a frame of every record, and held them all, before
    /// it added up the first (`SUM(A)` over 200000 rows: a third of the time
    /// was in taking them down again - perf, 2026-12-29). What the condition
    /// may be: comparisons of such columns with values, IS [NOT] NULL, all
    /// of them ANDed. None takes the general path.
    #[allow(clippy::type_complexity)]
    fn plain_totals(&mut self, agg: &Aggregate) -> Result<Option<(Vec<Vec<Value>>, Option<Vec<SlotDesc>>)>, String> {
        use fire_crab_ods::format::dtype;
        enum Test {
            Null(bool),
            Is(u8, i128),
        }
        #[derive(Default, Clone)]
        struct Total {
            n: i64,
            sum: i128,
            least: Option<i128>,
            most: Option<i128>,
        }
        if !agg.group_by.is_empty() || agg.map.is_empty() || decode_all() {
            return Ok(None);
        }
        let mut src = &*agg.source;
        let mut over = Vec::new();
        let (name, context) = loop {
            if !src.sort.is_empty() || src.first.is_some() || src.skip.is_some() || !src.project.is_empty() || !src.plan_indices.is_empty() || src.singular || src.lock {
                return Ok(None);
            }
            over.extend(src.boolean.as_ref());
            match &src.stream {
                Stream::Derived(inner) => src = inner,
                Stream::Relation { name, context } => break (name.clone(), *context),
                _ => return Ok(None),
            }
        };
        let Some(rel) = resolve_relation(self.file, self.page_size, &name) else { return Ok(None) };
        if self.overlay.contains_key(&rel) || self.stored.contains(&rel) {
            return Ok(None);
        }
        let formats = relation_or_system_formats(self.file, self.page_size, rel, &name);
        let Some((newest, descs)) = formats.iter().max_by_key(|(n, _)| *n) else { return Ok(None) };
        // the columns, each read once
        let mut fids: Vec<usize> = Vec::new();
        let mut column = |ex: &mut Self, e: &Expr, whole: bool| -> Option<(usize, i8)> {
            let Expr::Field(c, field) = e else { return None };
            if *c != context {
                return None;
            }
            let (fid, None) = ex.field_entry(&name, field).ok()? else { return None };
            let d = descs.get(fid)?;
            if whole && !matches!(d.dtype, dtype::SHORT | dtype::LONG | dtype::INT64) {
                return None;
            }
            let at = fids.iter().position(|f| *f == fid).unwrap_or_else(|| {
                fids.push(fid);
                fids.len() - 1
            });
            Some((at, d.scale))
        };
        let mut items: Vec<Option<usize>> = Vec::new();
        for (_, item) in &agg.map {
            items.push(match item {
                MapItem::Agg(blr::AGG_COUNT, None) => None,
                MapItem::Agg(v @ (blr::AGG_COUNT2 | blr::AGG_TOTAL | blr::AGG_AVERAGE | blr::AGG_MIN | blr::AGG_MAX), Some(e)) => {
                    let Some((at, _)) = column(self, e, *v != blr::AGG_COUNT2) else { return Ok(None) };
                    Some(at)
                }
                _ => return Ok(None),
            });
        }
        let whole = over.iter().rev().map(|b| (*b).clone()).reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
        let mut tests: Vec<(usize, Test)> = Vec::new();
        while let Some(b) = over.pop() {
            let mut compare = |ex: &mut Self, op: u8, e: &Expr, value: &Expr| -> Option<()> {
                let (at, scale) = column(ex, e, true)?;
                if !matches!(value, Expr::Literal(_) | Expr::Parameter(..) | Expr::Variable(_)) {
                    return None;
                }
                let (raw, sc) = num_parts(&ex.eval(value).ok()?)?;
                let same = exe_rescale(raw, sc, scale).filter(|r| exe_rescale(*r, scale, sc) == Some(raw))?;
                tests.push((at, Test::Is(op, same)));
                Some(())
            };
            let known = match b {
                Bool::And(x, y) => {
                    over.extend([&**x, &**y]);
                    Some(())
                }
                Bool::Cmp(op @ (blr::EQL | blr::NEQ | blr::GTR | blr::GEQ | blr::LSS | blr::LEQ), x, y) => match (x, y) {
                    (Expr::Field(..), v) => compare(self, *op, x, v),
                    (v, Expr::Field(..)) => {
                        let turned = match *op {
                            blr::GTR => blr::LSS,
                            blr::GEQ => blr::LEQ,
                            blr::LSS => blr::GTR,
                            blr::LEQ => blr::GEQ,
                            same => same,
                        };
                        compare(self, turned, y, v)
                    }
                    _ => None,
                },
                Bool::Between(e, lo, hi) => compare(self, blr::GEQ, e, lo).and_then(|_| compare(self, blr::LEQ, e, hi)),
                Bool::Missing(e) => column(self, e, false).map(|(at, _)| tests.push((at, Test::Null(true)))),
                Bool::Not(e) => match &**e {
                    Bool::Missing(e) => column(self, e, false).map(|(at, _)| tests.push((at, Test::Null(false)))),
                    _ => None,
                },
                _ => None,
            };
            if known.is_none() {
                return Ok(None);
            }
        }
        let (mut rows, mut totals) = (0i64, vec![Total::default(); fids.len()]);
        let mut fold = |row: &[Value]| {
            let raw = |v: &Value| match v {
                Value::Int(n) | Value::Scaled(n, _) => Some(*n as i128),
                Value::Int128(n, _) => Some(*n),
                _ => None,
            };
            let kept = tests.iter().all(|(at, t)| match t {
                Test::Null(is) => matches!(row[*at], Value::Null) == *is,
                Test::Is(op, value) => raw(&row[*at]).is_some_and(|n| match *op {
                    blr::EQL => n == *value,
                    blr::NEQ => n != *value,
                    blr::GTR => n > *value,
                    blr::GEQ => n >= *value,
                    blr::LSS => n < *value,
                    _ => n <= *value,
                }),
            });
            if !kept {
                return;
            }
            rows += 1;
            for (v, t) in row.iter().zip(&mut totals) {
                if matches!(v, Value::Null) {
                    continue;
                }
                t.n += 1;
                if let Some(n) = raw(v) {
                    t.sum += n;
                    t.least = Some(t.least.map_or(n, |m| m.min(n)));
                    t.most = Some(t.most.map_or(n, |m| m.max(n)));
                }
            }
        };
        self.has_pages(rel, &name)?;
        self.hits = whole.is_some().then(|| None);
        let found = self.keyed_scan(&name, context, whole.as_ref());
        let hits = self.hits.take().flatten();
        let found = found?;
        if let (Some(found), None) = (&found, &hits) {
            for h in found {
                let row: Vec<Value> = fids.iter().map(|f| h.row.get(*f).cloned().unwrap_or(Value::Null)).collect();
                fold(&row);
            }
        } else {
            let defaults = self.newest_defaults(rel);
            let mut wanted = vec![false; descs.len()];
            fids.iter().for_each(|f| wanted[*f] = true);
            let mut row: Vec<Value> = Vec::with_capacity(fids.len());
            let mut outside = false;
            let mut each = |image: &[u8], format: u8| {
                row.clear();
                if format == *newest {
                    row.extend(fids.iter().map(|f| fire_crab_ods::format::decode_field(image, &descs[*f], *f)));
                } else {
                    let all = fire_crab_ods::format::present_record_wanted(image, format, &formats, &defaults, &wanted);
                    row.extend(fids.iter().map(|f| all.get(*f).cloned().unwrap_or(Value::Null)));
                }
                outside |= row.iter().any(|v| matches!(v, Value::OutOfRange));
                fold(&row);
            };
            match hits {
                Some(hits) => self.each_by_recno(rel, hits, &mut |v, _| each(&v.image, v.format))?,
                None => {
                    let tips = TipChain::read(self.file, self.page_size).ok_or("cannot read transaction inventory")?;
                    visible_rows_now_each(self.file, self.page_size, rel, 0..usize::MAX, &tips, &mut |v| each(&v.image, v.format));
                }
            }
            if outside {
                return Err("an out-of-range presentation unconverted".into());
            }
        }
        let width = agg.map.iter().map(|(s, _)| *s as usize + 1).max().unwrap_or(0);
        let mut out = vec![Value::Null; width];
        let mut stamped = vec![SlotDesc { dtype: dtype::LONG, len: 4, charset: 0, coll: 0 }; width];
        for ((slot, item), at) in agg.map.iter().zip(items) {
            let MapItem::Agg(verb, _) = item else { continue };
            let big = SlotDesc { dtype: dtype::INT64, len: 8, charset: 0, coll: 0 };
            let (value, desc) = match at {
                None => (Value::Int(rows), big),
                Some(at) => {
                    let (t, d) = (&totals[at], &descs[fids[at]]);
                    let number = |n: Option<i128>| n.map_or(Value::Null, |n| mk_num(n, d.scale));
                    let own = SlotDesc { dtype: d.dtype, len: d.length as _, charset: 0, coll: 0 };
                    match *verb {
                        blr::AGG_COUNT2 => (Value::Int(t.n), big),
                        blr::AGG_TOTAL => match d.dtype {
                            dtype::INT64 => (number((t.n > 0).then_some(t.sum)), SlotDesc { dtype: dtype::INT128, len: 16, charset: 0, coll: 0 }),
                            _ => (number((t.n > 0).then_some(t.sum)), big),
                        },
                        blr::AGG_AVERAGE => (number((t.n > 0).then(|| t.sum / t.n as i128)), big),
                        blr::AGG_MIN => (number(t.least), own),
                        _ => (number(t.most), own),
                    }
                }
            };
            out[*slot as usize] = value;
            stamped[*slot as usize] = desc;
        }
        Ok(Some((vec![out], (rows > 0).then_some(stamped))))
    }

    /// The rows that MIN and MAX of indexed columns need, where nothing else is
    /// asked: for each the first that has a value, in the index's order.
    fn open_extreme(&mut self, agg: &Aggregate) -> Result<Option<Vec<Vec<StreamFrame>>>, String> {
        let mut ends: Vec<(&Expr, bool)> = Vec::new();
        for (_, item) in &agg.map {
            let end = match item {
                MapItem::Agg(blr::AGG_MIN, Some(column @ Expr::Field(..))) => (column, false),
                MapItem::Agg(blr::AGG_MAX, Some(column @ Expr::Field(..))) => (column, true),
                _ => return Ok(None),
            };
            if !ends.iter().any(|(c, d)| *d == end.1 && format!("{c:?}") == format!("{:?}", end.0)) {
                ends.push(end);
            }
        }
        if ends.is_empty() || ends.len() > 8 {
            return Ok(None);
        }
        // (derived tables and views that only filter: their conditions together)
        let (mut src, mut over) = (&*agg.source, Vec::new());
        loop {
            let plain = src.sort.is_empty() && src.project.is_empty() && src.plan_indices.is_empty();
            if !plain || !agg.group_by.is_empty() || src.first.is_some() || src.skip.is_some() || src.singular || src.lock {
                return Ok(None);
            }
            over.extend(src.boolean.clone());
            match &src.stream {
                Stream::Derived(inner) => src = inner,
                Stream::Relation { .. } => break,
                _ => return Ok(None),
            }
        }
        let mut one = src.clone();
        one.boolean = over.into_iter().rev().reduce(|a, b| Bool::And(Box::new(a), Box::new(b)));
        one.first = Some(Expr::Literal(Value::Int(1)));
        // (the row of each: the least of them all is the least of the table's)
        let mut rows = Vec::new();
        for (column, desc) in ends {
            one.sort = vec![SortKey { expr: column.clone(), desc, nulls: None }];
            match self.copied(&one, |ex, r| ex.open_in_order(r, true))? {
                Some(found) => rows.extend(found),
                None => return Ok(None),
            }
        }
        Ok(Some(rows))
    }

    fn open_aggregate(
        &mut self,
        agg: &Aggregate,
    ) -> Result<(Vec<Vec<Value>>, Option<Vec<SlotDesc>>), String> {
        if matches!(agg.source.stream, Stream::Aggregate(_)) {
            return Err("aggregate over an aggregate unconverted".into());
        }
        if let Some(out) = self.count_star_only(agg)? {
            return Ok(out);
        }
        let mut walk = None;
        let source_bindings = match self.open_extreme(agg)? {
            Some(rows) => rows,
            None => {
                if let Some(out) = self.plain_totals(agg)? {
                    return Ok(out);
                }
                walk = self.join_walk(&agg.source)?;
                match &mut walk {
                    Some(w) if agg.group_by.is_empty() && agg.map.iter().all(|(_, m)| matches!(m, MapItem::Agg(blr::AGG_COUNT, None))) => {
                        let n = w.count(self)?;
                        return Ok(Self::counted(agg, n));
                    }
                    // (the first row, for the types; it stays placed)
                    Some(w) => match w.next(self)? {
                        true => vec![w.placed(self)],
                        false => Vec::new(),
                    },
                    None => self.open_rse(&agg.source)?,
                }
            }
        };
        // the output descriptors stamp the aggregate's frames for
        // sorts above (a group key's desc is its expression's, a
        // map slot's its item's)
        let width = agg
            .map
            .iter()
            .map(|(sl, _)| *sl as usize + 1)
            .max()
            .unwrap_or(0)
            .max(agg.group_by.len());
        let agg_descs: Option<Vec<SlotDesc>> = (|| {
            let frames = source_bindings.first()?;
            let mut stamped = vec![
                SlotDesc {
                    dtype: fire_crab_ods::format::dtype::LONG,
                    len: 4,
                    charset: 0,
                    coll: 0
                };
                width
            ];
            for (slot, item) in &agg.map {
                stamped[*slot as usize] = mapitem_desc(
                    self.file,
                    self.page_size,
                    &self.msg_slots,
                    &self.var_slots,
                    frames,
                    item,
                )?;
            }
            for (i, e) in agg.group_by.iter().enumerate() {
                if i < stamped.len() {
                    // group keys occupy the leading slots when the
                    // map passes them through - unify, never narrow
                    if let Some(d) =
                        expr_desc(self.file, self.page_size, &self.msg_slots, &self.var_slots, frames, e)
                    {
                        stamped[i] = unify_descs(&stamped[i], &d).unwrap_or(d);
                    }
                }
            }
            Some(stamped)
        })();
        // fold state per group, keyed by the group-by values; groups
        // keep FIRST-ENCOUNTER order and sort by key below
        struct Acc {
            keys: Vec<Value>,
            slots: Vec<(u16, Fold)>,
        }
        enum Fold {
            Count(i64),
            // COUNT(DISTINCT x): the distinct non-NULL values seen, and
            // their hash texts while every one is of ONE kind ([hash_key];
            // None once a value is not, and the walk over `seen` decides)
            #[allow(clippy::type_complexity)]
            CountDistinct(Vec<Value>, Option<(std::collections::HashSet<HKey>, Option<char>)>),
            // exact folds carry (raw, scale) at the SOURCE's scale, so a
            // SUM over DECIMAL(12,2) stays a scale-2 number (probed on
            // the employee sample: SUB_TOT_BUDGET's SUM(budget) is
            // 2350000.00, and a fold that only took integers gave NULL)
            Sum(Option<(i128, i8)>),
            Avg(Option<(i128, i8, i64)>),
            // a DECFLOAT operand switches the fold to decimal: the
            // running sum, whether a DECFLOAT(34) was seen (the AVG
            // result width - SUM is always 34), and the non-NULL
            // count for AVG's division
            SumDec(Option<fire_crab_ods::decfloat::Dec>, bool),
            AvgDec(Option<fire_crab_ods::decfloat::Dec>, bool, i64),
            // an APPROXIMATE operand folds as a double: SUM and AVG of a
            // FLOAT or DOUBLE are DOUBLE PRECISION, summed in scan order
            SumD(f64),
            AvgD(f64, i64),
            Min(Option<Value>),
            Max(Option<Value>),
            Pass(Value),
            // a statistical aggregate: n and the five sums over the rows
            // whose operands are all non-NULL, accumulated in the engine's
            // order (CorrAggNode::aggPass) so the DOUBLE bits match
            Stat { name: String, n: i64, sx: f64, sxx: f64, sy: f64, syy: f64, sxy: f64, exact: bool },
            // LIST: (WITHIN GROUP keys, rendered text) per non-NULL value,
            // and the separator
            List { items: Vec<(Vec<Value>, String)>, delim: Option<String> },
            // the ordered-set percentiles: the first row's fraction
            // (group-constant - a varying one refuses) and the
            // sort-key values, NULLs dropped at the finish
            Pct { frac: Option<Value>, vals: Vec<Value> },
            // the hypothetical-set verbs: the first row's direct
            // arguments (group-constant - varying ones refuse) and
            // every row's key tuple
            HypoSet { hyp: Option<Vec<Value>>, keyed: Vec<Vec<Value>> },
        }
        let new_acc = |keys: Vec<Value>, map: &[(u16, MapItem)]| Acc {
            keys,
            slots: map
                .iter()
                .map(|(slot, item)| {
                    let f = match item {
                        MapItem::Agg(v, _) => match *v {
                            blr::AGG_COUNT | blr::AGG_COUNT2 => Fold::Count(0),
                            blr::AGG_COUNT_DISTINCT => Fold::CountDistinct(Vec::new(), Some(Default::default())),
                            blr::AGG_TOTAL => Fold::Sum(None),
                            blr::AGG_AVERAGE => Fold::Avg(None),
                            blr::AGG_MIN => Fold::Min(None),
                            blr::AGG_MAX => Fold::Max(None),
                            _ => unreachable!("parse admitted the verb"),
                        },
                        MapItem::Fn(name, _) => Fold::Stat {
                            name: name.clone(),
                            n: 0,
                            sx: 0.0,
                            sxx: 0.0,
                            sy: 0.0,
                            syy: 0.0,
                            sxy: 0.0,
                            exact: true,
                        },
                        MapItem::List { .. } => Fold::List { items: Vec::new(), delim: None },
                        MapItem::Hypo { name, .. } if is_hypo_verb(name) => {
                            Fold::HypoSet { hyp: None, keyed: Vec::new() }
                        }
                        MapItem::Hypo { .. } => Fold::Pct { frac: None, vals: Vec::new() },
                        MapItem::Value(_) => Fold::Pass(Value::Null),
                    };
                    (*slot, f)
                })
                .collect(),
        };
        let mut groups: Vec<Acc> = Vec::new();
        // THE GROUPS BY THEIR KEYS' HASH ([hash_key], [value_cmp]'s
        // equality), while every key position holds ONE kind of value -
        // two kinds may still compare equal (an integer and its text),
        // which no hash text says, so the first mixed position, or a key
        // the hash does not canonicalise, falls back to comparing with
        // every group in turn. That walk was most of a 100-group GROUP BY.
        #[allow(clippy::type_complexity)]
        let mut by_hash: Option<std::collections::HashMap<Vec<Option<HKey>>, usize>> = Some(Default::default());
        let mut kinds: Vec<Option<char>> = vec![None; agg.group_by.len()];
        // COUNT(DISTINCT x)'s KEY over a text operand: the engine's
        // aggregate-distinct sort keys a UTF8 text under the set's own
        // collation by its EXACT bytes, every other one by the collation
        // (trailing blanks merged). Measured on 2182 over 'a', 'a ', 'a  ',
        // 'ab': 4 for a VARCHAR UTF8, 2 for NONE, WIN1252 and UTF8 COLLATE
        // UNICODE. Some(true) = exact; None = the descriptor did not derive
        // (a text with trailing blanks then fails the run)
        let distinct_exact: Vec<Option<bool>> = agg
            .map
            .iter()
            .map(|(_, item)| match item {
                MapItem::Agg(v, Some(e)) if *v == blr::AGG_COUNT_DISTINCT => source_bindings
                    .first()
                    .and_then(|frames| {
                        expr_desc(self.file, self.page_size, &self.msg_slots, &self.var_slots, frames, e)
                    })
                    .map(|d| d.charset == fire_crab_ods::intl::CS_UTF8 && d.coll == 0),
                _ => Some(false),
            })
            .collect();
        let octet_folds: Vec<bool> = match source_bindings.first().cloned() {
            Some(first) => self.with_binding(&first, |ex| {
                Ok(agg
                    .map
                    .iter()
                    .map(|(_, item)| matches!(item, MapItem::Agg(_, Some(e)) if ex.is_octets(e)))
                    .collect())
            })?,
            None => Vec::new(),
        };
        let octet_keys: Vec<bool> = match source_bindings.first().cloned() {
            Some(first) => self.with_binding(&first, |ex| Ok(agg.group_by.iter().map(|k| ex.is_octets(k)).collect()))?,
            None => Vec::new(),
        };
        let mut rows = source_bindings.into_iter();
        let mut first = true;
        loop {
            let depth = match &mut walk {
                Some(w) => {
                    let placed = if first { rows.next().is_some() } else { w.next(self)? };
                    if !placed {
                        break;
                    }
                    self.frames.len()
                }
                None => {
                    let Some(binding) = rows.next() else { break };
                    let depth = self.frames.len();
                    self.frames.extend(binding);
                    depth
                }
            };
            first = false;
            let mut keys = Vec::new();
            for k in &agg.group_by {
                keys.push(self.eval(k)?);
            }
            // GROUP BY a DECFLOAT (slice 67): cohorts merge by value
            // ([value_cmp]'s decfloat arm - the dedup law for
            // everything non-NaN), a NaN on either side of a boundary
            // comparison trips INCOMPARABLE and the run refuses (the
            // engine's MOV_compare traps 22000 there instead - the
            // interpreter answers it), while a lone NaN row groups
            // with no boundary to trip on. Multi-key groups with a
            // decfloat stay unconverted: the representative below is
            // only sound for one key (a per-position greatest would
            // stitch positions from different rows)
            let dec_key = keys.iter().any(|k| matches!(k, Value::DecFloat16(_) | Value::DecFloat34(_)));
            if dec_key && keys.len() != 1 {
                return Err("GROUP BY a DECFLOAT unconverted".into());
            }
            // GROUP BY a WITH TIME ZONE key: the group's representative is
            // the engine's unstable sort artifact (it flips with plan shape;
            // the interpreter refuses in plan_tz_dedup) - unconverted here
            if keys.iter().any(|k| matches!(k, Value::TimeTz(..) | Value::TimestampTz(..))) {
                return Err("GROUP BY a WITH TIME ZONE key unconverted".into());
            }
            let hashed: Option<Vec<Option<HKey>>> = by_hash.as_ref().and_then(|_| {
                keys.iter()
                    .zip(kinds.iter_mut())
                    .zip(&octet_keys)
                    .map(|((k, kind), octets)| {
                        let h = match k {
                            Value::Text(t) if *octets => Some(HKey::Text(t.trim_end_matches('\0').to_string())),
                            _ => hash_key(k)?,
                        };
                        if let Some(c) = h.as_ref().map(|t| t.kind()) {
                            match kind {
                                None => *kind = Some(c),
                                Some(p) if *p == c => {}
                                Some(_) => return None,
                            }
                        }
                        Some(h)
                    })
                    .collect()
            });
            if hashed.is_none() {
                by_hash = None;
                if octet_keys.contains(&true) {
                    return Err("GROUP BY text of OCTETS beside a key that does not hash unconverted".into());
                }
            }
            let found = match (&by_hash, &hashed) {
                _ if agg.group_by.is_empty() => (!groups.is_empty()).then_some(0),
                (Some(ix), Some(h)) => ix.get(h).copied(),
                _ => groups.iter().position(|g| {
                    g.keys.len() == keys.len()
                        && g.keys.iter().zip(&keys).all(|(a, b)| group_eq(a, b))
                }),
            };
            let gi = match found {
                Some(i) => {
                    // (slice 67) the single decfloat key's representative
                    // is the record-greatest cohort member (the grouping
                    // sort's LAST row, [cmp_total_64]/[cmp_total_128] over
                    // the native record bytes); mixed widths refuse (the
                    // engine widens before its sort - unprobed here)
                    if dec_key && keys.len() == 1 {
                        use fire_crab_ods::decfloat as dfl;
                        use std::cmp::Ordering::Less;
                        let take = match (&groups[i].keys[0], &keys[0]) {
                            (Value::DecFloat16(a), Value::DecFloat16(b)) => {
                                dfl::cmp_total_64(
                                    &dfl::decode_dec64(*a),
                                    *a,
                                    &dfl::decode_dec64(*b),
                                    *b,
                                    false,
                                ) == Less
                            }
                            (Value::DecFloat34(a), Value::DecFloat34(b)) => {
                                dfl::cmp_total_128(
                                    &dfl::decode_dec128(*a),
                                    *a,
                                    &dfl::decode_dec128(*b),
                                    *b,
                                    false,
                                ) == Less
                            }
                            (Value::DecFloat16(_), Value::DecFloat34(_))
                            | (Value::DecFloat34(_), Value::DecFloat16(_)) => {
                                return Err("GROUP BY a DECFLOAT unconverted".into());
                            }
                            _ => false,
                        };
                        if take {
                            groups[i].keys[0] = keys[0].clone();
                        }
                    }
                    i
                }
                None => {
                    groups.push(new_acc(keys.clone(), &agg.map));
                    if let (Some(ix), Some(h)) = (by_hash.as_mut(), hashed) {
                        ix.insert(h, groups.len() - 1);
                    }
                    groups.len() - 1
                }
            };
            for (slot_i, (_, item)) in agg.map.iter().enumerate() {
                if let MapItem::List { value, delim, order, .. } = item {
                    // grouped, the engine folds in its SORT's order, ties
                    // broken by the rest of the record (measured: G = 1 rows
                    // scanned b, a, a list as a,a,b) - unconverted
                    if !agg.group_by.is_empty() {
                        return Err("a grouped LIST (the sort's fold order) unconverted".into());
                    }
                    let v = self.eval(value)?;
                    let d = self.eval(delim)?;
                    let text = match &v {
                        Value::Null => continue,
                        Value::Text(t) => t.clone(),
                        Value::Int(n) => n.to_string(),
                        _ => return Err("LIST over this operand's rendering unconverted".into()),
                    };
                    let d = match d {
                        Value::Text(t) => t,
                        _ => return Err("a LIST separator that is not text unconverted".into()),
                    };
                    let keys = order.iter().map(|k| self.eval(&k.expr)).collect::<Result<Vec<_>, _>>()?;
                    if let Fold::List { items, delim } = &mut groups[gi].slots[slot_i].1 {
                        if delim.as_ref().is_some_and(|x| *x != d) {
                            return Err("a LIST separator that varies by row unconverted".into());
                        }
                        *delim = Some(d);
                        items.push((keys, text));
                    }
                    continue;
                }
                if let MapItem::Fn(_, args) = item {
                    // UNDER A GROUP BY the engine folds each group in its
                    // SORT's order, not the scan's, and a double sum depends
                    // on that order (aggfold: {-1e308, 1e308, -1e308, 1e308}
                    // reaches -Inf first and STDDEV_POP is NaN there, Inf in
                    // scan order) - unconverted, as a double SUM is
                    // ...served anyway when every operand is a small integer:
                    // the sums are then exact and any order gives the same
                    // bits (checked at the finish, [Fold::Stat]'s `exact`)
                    let vals = args.iter().map(|e| self.eval(e)).collect::<Result<Vec<_>, _>>()?;
                    if vals.iter().any(|v| matches!(v, Value::Null)) {
                        continue;
                    }
                    let small = vals.iter().all(|v| matches!(v, Value::Int(n) if n.unsigned_abs() < 1 << 20));
                    let xs = vals.iter().map(stat_f64).collect::<Result<Vec<_>, _>>()?;
                    if let Fold::Stat { n, sx, sxx, sy, syy, sxy, exact, .. } = &mut groups[gi].slots[slot_i].1 {
                        *exact &= small && *n < 1 << 12;
                        // one argument is X; two are (Y, X), SQL order
                        let (y, x) = if xs.len() == 2 { (xs[0], xs[1]) } else { (0.0, xs[0]) };
                        *n += 1;
                        *sx += x;
                        *sxx += x * x;
                        *sy += y;
                        *syy += y * y;
                        *sxy += x * y;
                    }
                    continue;
                }
                if let MapItem::Hypo { name, args, order } = item {
                    if is_hypo_verb(name) {
                        // the hypothetical row is group-constant (the
                        // compiler gates the direct arguments): the
                        // first row's stands, a varying one refuses
                        let mut h = Vec::with_capacity(args.len());
                        for a in args {
                            h.push(self.eval(a)?);
                        }
                        let mut k = Vec::with_capacity(order.len());
                        for key in order {
                            k.push(self.eval(&key.expr)?);
                        }
                        if let Fold::HypoSet { hyp, keyed } = &mut groups[gi].slots[slot_i].1 {
                            match hyp {
                                None => *hyp = Some(h),
                                Some(prev) if *prev == h => {}
                                _ => {
                                    return Err(
                                        "a hypothetical-set argument that varies by row unconverted".into()
                                    )
                                }
                            }
                            keyed.push(k);
                        }
                        continue;
                    }
                    // the fraction is group-constant (the compiler
                    // gates the direct arguments) - the first row's
                    // stands, a varying one refuses. A NULL fraction
                    // skips the set, as the interpreter does, and
                    // validation waits for the finish, where an empty
                    // set answers NULL unvalidated (the engine's law)
                    let Some(frac) = args.first() else {
                        return Err("a PERCENTILE without its fraction unconverted".into());
                    };
                    let Some(key) = order.first() else {
                        return Err("a PERCENTILE without its sort key unconverted".into());
                    };
                    let f = self.eval(frac)?;
                    if let Fold::Pct { frac, vals } = &mut groups[gi].slots[slot_i].1 {
                        match frac {
                            None => *frac = Some(f.clone()),
                            Some(prev) if *prev == f => {}
                            _ => {
                                return Err(
                                    "a PERCENTILE fraction that varies by row unconverted".into()
                                )
                            }
                        }
                        if !matches!(f, Value::Null) {
                            vals.push(self.eval(&key.expr)?);
                        }
                    }
                    continue;
                }
                let operand = match item {
                    MapItem::Agg(_, Some(e)) | MapItem::Value(e) => Some(self.eval(e)?),
                    MapItem::Agg(_, None) => None,
                    MapItem::Fn(..) | MapItem::List { .. } | MapItem::Hypo { .. } => {
                        unreachable!("folded above")
                    }
                };
                let fold = &mut groups[gi].slots[slot_i].1;
                match (fold, item, operand) {
                    (Fold::Count(n), MapItem::Agg(v, _), op) => {
                        // COUNT(*) counts rows; COUNT(x) counts
                        // non-NULL operands
                        if *v == blr::AGG_COUNT || !matches!(op, Some(Value::Null)) {
                            *n += 1;
                        }
                    }
                    (Fold::CountDistinct(seen, ix), _, op) => {
                        // a DECFLOAT dedups by the dedup law, anything
                        // else the way DISTINCT's rows do; a double
                        // beside one refuses (the coercion renders)
                        let exact = distinct_exact[slot_i];
                        if let (None, Some(Value::Text(t))) = (exact, op.as_ref()) {
                            if t.ends_with(' ') {
                                return Err("COUNT DISTINCT over a text of underived collation unconverted".into());
                            }
                        }
                        let exact = exact == Some(true);
                        let mut known: Option<bool> = None;
                        if let (Some(v), Some((set, kind))) = (op.as_ref(), ix.as_mut()) {
                            let key = match v {
                                Value::Text(t) if exact => Some(Some(HKey::Text(t.clone()))),
                                Value::Text(t) if octet_folds[slot_i] => {
                                    Some(Some(HKey::Text(t.trim_end_matches('\0').to_string())))
                                }
                                _ => hash_key(v),
                            };
                            match key {
                                Some(None) => known = Some(true), // NULL: not counted
                                Some(Some(t)) if kind.is_none_or(|k| t.kind() == k) => {
                                    *kind = Some(t.kind());
                                    if set.insert(t) {
                                        seen.push(v.clone());
                                    }
                                    known = Some(true);
                                }
                                _ => *ix = None,
                            }
                        }
                        if let (None, Some(v)) = (known, op) {
                            if !matches!(v, Value::Null)
                                && seen.iter().any(|s| dec_mixed_approx(s, &v))
                            {
                                return Err(
                                    "COUNT DISTINCT over mixed decimal operands unconverted".into(),
                                );
                            }
                            if !matches!(v, Value::Null)
                                && !seen.iter().any(|s| match (dec_of(s), dec_of(&v)) {
                                    (Some(x), Some(y)) => {
                                        fire_crab_ods::decfloat::dedup_eq(&x, &y)
                                    }
                                    // an exact-keyed text by its bytes
                                    _ if exact && matches!((s, &v), (Value::Text(_), Value::Text(_))) => *s == v,
                                    // mixed or plain pairs compare the
                                    // grouping way (which declines NaN
                                    // to unequal, never equal)
                                    _ => group_eq(s, &v),
                                })
                            {
                                seen.push(v.clone());
                            }
                        }
                    }
                    // SUM / AVG take an exact operand at its scale and an
                    // approximate one as a double; any OTHER non-NULL
                    // operand fails the run - skipping it answered a NULL
                    // SUM (`HAVING SUM(D) > 1` lost every group)
                    // ...but NOT summed here: a double sum depends on its
                    // ORDER (1, 1E155, -1E155 is 0 in the engine's order and
                    // 1 in another) and overflows to a raise, neither of
                    // which this fold reproduces (aggfold under the switch) -
                    // an approximate operand fails the run
                    (Fold::Sum(None) | Fold::Avg(None), _, Some(Value::Double(_) | Value::Float(_))) => {
                        return Err("SUM / AVG over an approximate operand unconverted".into());
                    }
                    // ...nor an INT128 one: its sum can pass the INT128 range,
                    // and WHERE it raises depends on the engine's summation
                    // order over the sorted input (aggfold: -max, max, ..
                    // raises on the engine, folds to 0 here)
                    (Fold::Sum(_) | Fold::Avg(_), _, Some(Value::Int128(..))) => {
                        return Err("SUM / AVG over an INT128 operand unconverted".into());
                    }
                    // a DECFLOAT operand switches an exact SUM / AVG fold
                    // to the decimal one (the engine promotes the whole
                    // aggregate): the exact sum so far converts exactly,
                    // then this value folds in as decimal
                    (fold @ (Fold::Sum(_) | Fold::Avg(_)), _, Some(v))
                        if dec_of(&v).is_some() =>
                    {
                        use fire_crab_ods::decfloat as dfl;
                        let is_sum = matches!(fold, Fold::Sum(_));
                        let (exact, count) = match fold {
                            Fold::Sum(a) => (*a, 0),
                            Fold::Avg(a) => match a {
                                Some((r, s, c)) => (Some((*r, *s)), *c),
                                None => (None, 0),
                            },
                            _ => unreachable!("guard matched"),
                        };
                        let mut acc: Option<dfl::Dec> = match exact {
                            Some((r, s)) => {
                                match dfl::round_to_dec34(r < 0, r.unsigned_abs() as u128, s as i32)
                                {
                                    f @ dfl::Dec::Finite { .. } => Some(f),
                                    _ => {
                                        return Err(
                                            "SUM / AVG over an undecimal operand unconverted".into(),
                                        )
                                    }
                                }
                            }
                            None => None,
                        };
                        let mut wide = false;
                        sumdec_step(&mut acc, &mut wide, &v)?;
                        if is_sum {
                            *fold = Fold::SumDec(acc, wide);
                        } else {
                            *fold = Fold::AvgDec(acc, wide, count + 1);
                        }
                    }
                    (Fold::SumDec(acc, wide), _, Some(v)) => {
                        if !matches!(v, Value::Null) {
                            sumdec_step(acc, wide, &v)?;
                        }
                    }
                    (Fold::AvgDec(acc, wide, count), _, Some(v)) => {
                        if !matches!(v, Value::Null) {
                            sumdec_step(acc, wide, &v)?;
                            *count += 1;
                        }
                    }
                    (Fold::SumD(acc), _, Some(v)) => match v {
                        Value::Null => {}
                        Value::Double(d) => *acc += d,
                        Value::Float(x) => *acc += x as f64,
                        _ => return Err("SUM over mixed operands unconverted".into()),
                    },
                    (Fold::AvgD(acc, c), _, Some(v)) => match v {
                        Value::Null => {}
                        Value::Double(d) => { *acc += d; *c += 1 }
                        Value::Float(x) => { *acc += x as f64; *c += 1 }
                        _ => return Err("AVG over mixed operands unconverted".into()),
                    },
                    (Fold::Sum(acc), _, Some(v)) => {
                        if let Some((raw, sc)) = num_parts(&v) {
                            let (a, s) = acc.unwrap_or((0, sc));
                            *acc = Some(exe_numeric_bin(a, s, blr::ADD, raw, sc)?);
                        } else if !matches!(v, Value::Null) {
                            return Err("SUM over a non-exact operand unconverted".into());
                        }
                    }
                    (Fold::Avg(acc), _, Some(v)) => {
                        if let Some((raw, sc)) = num_parts(&v) {
                            let (a, s, c) = acc.unwrap_or((0, sc, 0));
                            let (r, s2) = exe_numeric_bin(a, s, blr::ADD, raw, sc)?;
                            *acc = Some((r, s2, c + 1));
                        } else if !matches!(v, Value::Null) {
                            return Err("AVG over a non-exact operand unconverted".into());
                        }
                    }
                    // MIN / MAX over a DECFLOAT NaN: the engine's
                    // compare signals (22000) - this run refuses to the
                    // interpreter, which raises it. Equal cohorts keep
                    // the first arrival (the keep-unless-strictly rule
                    // below does that with no special case).
                    (Fold::Min(_) | Fold::Max(_), _, Some(v))
                        if dec_of(&v).is_some_and(|d| d.is_nan()) =>
                    {
                        return Err("MIN / MAX over a DECFLOAT NaN unconverted".into());
                    }
                    // MIN / MAX over a DECFLOAT beside a double: the
                    // engine moves the double into decimal first (the
                    // value compare cannot order them) - refused
                    (Fold::Min(acc) | Fold::Max(acc), _, Some(v))
                        if acc.as_ref().is_some_and(|cur| dec_mixed_approx(&v, cur)) =>
                    {
                        return Err("MIN / MAX over mixed decimal operands unconverted".into());
                    }
                    (Fold::Min(acc), _, Some(v)) => {
                        if !matches!(v, Value::Null) {
                            let take = match acc {
                                None => true,
                                Some(cur) => {
                                    filled_cmp(&v, cur, octet_folds[slot_i]) == Some(std::cmp::Ordering::Less)
                                }
                            };
                            if take {
                                *acc = Some(v);
                            }
                        }
                    }
                    (Fold::Max(acc), _, Some(v)) => {
                        if !matches!(v, Value::Null) {
                            let take = match acc {
                                None => true,
                                Some(cur) => {
                                    filled_cmp(&v, cur, octet_folds[slot_i])
                                        == Some(std::cmp::Ordering::Greater)
                                }
                            };
                            if take {
                                *acc = Some(v);
                            }
                        }
                    }
                    (Fold::Pass(p), _, Some(v)) => {
                        // (slice 67) a GROUPED decfloat key item outputs
                        // the group's representative - the record-greatest
                        // spelling, like g.keys above - never the last
                        // scan row; ungrouped and other kinds keep the
                        // last row (unchanged), mixed widths refuse
                        if !agg.group_by.is_empty() {
                            use fire_crab_ods::decfloat as dfl;
                            use std::cmp::Ordering::Less;
                            let take = match (&*p, &v) {
                                (Value::DecFloat16(a), Value::DecFloat16(b)) => {
                                    dfl::cmp_total_64(
                                        &dfl::decode_dec64(*a),
                                        *a,
                                        &dfl::decode_dec64(*b),
                                        *b,
                                        false,
                                    ) == Less
                                }
                                (Value::DecFloat34(a), Value::DecFloat34(b)) => {
                                    dfl::cmp_total_128(
                                        &dfl::decode_dec128(*a),
                                        *a,
                                        &dfl::decode_dec128(*b),
                                        *b,
                                        false,
                                    ) == Less
                                }
                                (Value::DecFloat16(_), Value::DecFloat34(_))
                                | (Value::DecFloat34(_), Value::DecFloat16(_)) => {
                                    return Err("GROUP BY a DECFLOAT unconverted".into());
                                }
                                _ => true,
                            };
                            if take {
                                *p = v;
                            }
                        } else {
                            *p = v;
                        }
                    }
                    _ => {}
                }
            }
            self.frames.truncate(depth);
        }
        // the aggregate of the EMPTY set: no group keys -> one row
        if groups.is_empty() && agg.group_by.is_empty() {
            groups.push(new_acc(Vec::new(), &agg.map));
        }
        // groups emerge in key order (the engine aggregates over
        // key-sorted input)
        groups.sort_by(|a, b| {
            for (i, (x, y)) in a.keys.iter().zip(&b.keys).enumerate() {
                let octets = octet_keys.get(i) == Some(&true);
                let o = match filled_cmp(x, y, octets) {
                    Some(o) if octets => o,
                    _ => null_aware_cmp(x, y, false),
                };
                if o != std::cmp::Ordering::Equal {
                    return o;
                }
            }
            std::cmp::Ordering::Equal
        });
        let width = agg.map.iter().map(|(s, _)| *s as usize + 1).max().unwrap_or(0);
        let mut out = Vec::with_capacity(groups.len());
        for g in groups {
            let mut row = vec![Value::Null; width];
            for (slot, fold) in g.slots {
                row[slot as usize] = match fold {
                    Fold::Count(n) => Value::Int(n),
                    Fold::CountDistinct(seen, _) => Value::Int(seen.len() as i64),
                    Fold::Sum(v) => v.map(|(r, s)| mk_num(r, s)).unwrap_or(Value::Null),
                    // the average is taken AT THE SOURCE'S SCALE by an
                    // integer division truncating toward zero, like the
                    // engine's (probed: AVG of 1.01, 1.02, 1.02 is 1.01,
                    // of their negatives -1.01; AVG(budget) under head
                    // department 000 is 1166666.66)
                    Fold::Avg(v) => v.map(|(r, s, c)| mk_num(r / c as i128, s)).unwrap_or(Value::Null),
                    Fold::SumD(x) => Value::Double(x),
                    Fold::AvgD(x, c) => Value::Double(x / c as f64),
                    // SUM answers DECFLOAT(34); AVG divides by the non-NULL
                    // count and presents at the source width (a 34 seen
                    // anywhere widens)
                    Fold::SumDec(acc, _) => match acc {
                        Some(d) => Value::DecFloat34(fire_crab_ods::decfloat::dec_to_bits(&d)),
                        None => Value::Null,
                    },
                    Fold::AvgDec(acc, wide, count) => match acc {
                        None => Value::Null,
                        Some(sum) => {
                            use fire_crab_ods::decfloat as dfl;
                            let q = dfl::div(
                                &sum,
                                &dfl::Dec::Finite { neg: false, coeff: count as u128, exp: 0 },
                            );
                            if wide {
                                Value::DecFloat34(dfl::dec_to_bits(&q))
                            } else {
                                match &q {
                                    dfl::Dec::Finite { neg, coeff, exp } => {
                                        match dfl::fit_dec64(*neg, *coeff, *exp) {
                                            Some(b) => Value::DecFloat16(b),
                                            None => {
                                                return Err(
                                                    "a DECFLOAT(16) average unconverted".into(),
                                                )
                                            }
                                        }
                                    }
                                    dfl::Dec::Infinity { neg } => Value::DecFloat16(
                                        dfl::encode_dec64_special(*neg, false),
                                    ),
                                    dfl::Dec::Nan { neg, signaling, payload } => {
                                        Value::DecFloat16(dfl::encode_dec64_nan(
                                            *neg, *signaling, *payload,
                                        ))
                                    }
                                }
                            }
                        }
                    },
                    Fold::Min(v) | Fold::Max(v) => v.unwrap_or(Value::Null),
                    Fold::Pass(v) => v,
                    Fold::Stat { name, n, sx, sxx, sy, syy, sxy, exact } => {
                        // UNDER A GROUP BY the engine folds each group in its
                        // SORT's order (ties broken by the rest of the record),
                        // and an inexact double sum depends on it (aggfold:
                        // {-1e308, 1e308, ..} is NaN sorted, Inf scanned)
                        if !agg.group_by.is_empty() && !exact {
                            return Err("a grouped statistical aggregate over inexact sums (the sort's fold order) unconverted".into());
                        }
                        stat_result(&name, n, sx, sxx, sy, syy, sxy)
                    }
                    Fold::List { items, delim } => {
                        let spec = agg.map.iter().find(|(s, _)| *s == slot).map(|(_, m)| m);
                        let Some(MapItem::List { distinct, order, .. }) = spec else { unreachable!("a List fold has its item") };
                        list_result(items, delim, *distinct, order)?
                    }
                    Fold::HypoSet { hyp, keyed } => {
                        let spec = agg.map.iter().find(|(s, _)| *s == slot).map(|(_, m)| m);
                        let Some(MapItem::Hypo { name, order, .. }) = spec else { unreachable!("a HypoSet fold has its item") };
                        hypo_result(name, hyp, keyed, order)?
                    }
                    Fold::Pct { frac, vals } => {
                        let spec = agg.map.iter().find(|(s, _)| *s == slot).map(|(_, m)| m);
                        let Some(MapItem::Hypo { name, order, .. }) = spec else { unreachable!("a Pct fold has its item") };
                        let desc = order.first().map(|k| k.desc).unwrap_or(false);
                        percentile_result(name, frac, vals, desc)?
                    }
                };
            }
            out.push(row);
        }
        Ok((out, agg_descs))
    }

    fn eval(&mut self, e: &Expr) -> Result<Value, String> {
        Ok(match e {
            Expr::Null => Value::Null,
            Expr::Derived(streams, value) => {
                // (a stream that is not here - under a union, an aggregate -
                // is not one a join left without a row)
                let missing = |c: &u8| {
                    self.frames.iter().rfind(|f| f.context == *c).is_some_and(|f| f.recno.is_none() && f.row.is_empty())
                };
                if !streams.is_empty() && streams.iter().all(missing) {
                    return Ok(Value::Null);
                }
                self.eval(value)?
            }
            Expr::RowCount => Value::Int(self.affected.count()),
            Expr::Connection => CONNECTION.with(|c| c.get()).map_or(Value::Null, Value::Int),
            Expr::ErrInfo(kind) => {
                let (_, gds, sql, state) = match &self.caught {
                    Some((e, _)) => identity_of(e)?,
                    None => ("", 0, 0, "00000"),
                };
                match kind {
                    3 => Value::Int(gds.into()),
                    4 => Value::Int(sql.into()),
                    _ => Value::Text(state.into()),
                }
            }
            Expr::Clock(verb, prec) => clock_value(*verb, *prec)?,
            Expr::TriggerAction => Value::Int(self.trigger_action),
            Expr::ColumnDefault(relation, field) => {
                let w = self.writable(relation)?;
                if !w.plain_store && w.defaults.is_empty() {
                    return Err("a column's default unconverted".into());
                }
                let fid = relation_columns(self.file, self.page_size, relation)
                    .iter()
                    .find(|c| c.name == *field)
                    .map(|c| c.field_id as usize)
                    .ok_or_else(|| format!("field {} unknown", field))?;
                match w.defaults.iter().find(|d| d.0 == fid) {
                    Some((_, e)) => self.eval(e)?,
                    None => Value::Null,
                }
            }
            Expr::Literal(v) => v.clone(),
            // blr_bool_as_value: the engine's three-valued boolean as
            // a value - UNKNOWN evaluates to NULL (measured)
            Expr::BoolAsValue(b) => match self.bool_eval(b)? {
                Some(v) => Value::Bool(v),
                None => Value::Null,
            },
            Expr::Coalesce(ops) => {
                let mut out = Value::Null;
                for e in ops {
                    let v = self.eval(e)?;
                    if !matches!(v, Value::Null) {
                        out = v;
                        break;
                    }
                }
                out
            }
            Expr::GenId(name, step) => {
                let (id, increment) = self.generator_by_name(name)?;
                let step = match step {
                    Some(e) => match self.eval(e)? {
                        Value::Int(n) => n,
                        _ => return Err("GEN_ID step is not an integer".into()),
                    },
                    None => increment,
                };
                let cur = *self
                    .gen_overlay
                    .get(&id)
                    .unwrap_or(&fire_crab_ods::gen::read(self.file, self.page_size, id));
                let new = cur + step;
                self.gen_overlay.insert(id, new);
                Value::Int(new)
            }
            // a NON-ASCII text maps by the charset's own case tables (the
            // Turkish dotted İ is not 'i' + U+0307 under the engine's
            // LOWER - utf8case) - unconverted here, the ASCII map only
            // (the operand is evaluated ONCE: a guard arm that evaluated it
            // and fell through to this one doubled the work per level - 390
            // nested UPPERs never finished: deepexpr)
            Expr::CaseMap(up, inner) => match self.eval(inner)? {
                Value::Null => Value::Null,
                Value::Text(t) if !t.is_ascii() => {
                    return Err("case mapping over non-ASCII text unconverted".into());
                }
                Value::Text(t) => Value::Text(if *up {
                    t.to_uppercase()
                } else {
                    t.to_lowercase()
                }),
                _ => return Err("case mapping over a non-text value".into()),
            },
            Expr::StrLen(kind, inner) => match self.eval(inner)? {
                Value::Null => Value::Null,
                // (text of OCTETS is decoded a character an octet)
                Value::Text(t) if matches!(kind, 0 | 2) && !t.is_ascii() && self.is_octets(inner) => {
                    Value::Int(t.chars().count() as i64 * if *kind == 0 { 8 } else { 1 })
                }
                Value::Text(t) => Value::Int(match kind {
                    // BIT_LENGTH (slice 71): eight times the octet count.
                    // The engine counts STORED bytes - CHAR padding counts,
                    // UTF8 multibyte counts bytes not chars, NULL is NULL
                    // (all probed) - and this executor's text is decoded,
                    // so beside NONE / OCTETS bytes the route declines (the
                    // octets shape flag, shared with kind 2). The multiply
                    // cannot overflow: a non-blob value is record-bounded.
                    0 => (t.len() as i64) * 8,
                    1 => t.chars().count() as i64,
                    2 => t.len() as i64,
                    other => {
                        return Err(format!("strlen type {} unconverted", other))
                    }
                }),
                _ => return Err("length of a non-text value".into()),
            },
            Expr::Substr(v, start, len) => {
                let (vv, sv, lv) = (self.eval(v)?, self.eval(start)?, self.eval(len)?);
                match (vv, sv, lv) {
                    (Value::Null, _, _) | (_, Value::Null, _) | (_, _, Value::Null) => {
                        Value::Null
                    }
                    (Value::Text(t), Value::Int(st), Value::Int(ln)) => {
                        // the engine's runtime rules: a negative
                        // length errors, a start past the end is empty
                        if ln < 0 {
                            return Err("negative substring length".into());
                        }
                        if st < 0 {
                            return Err("negative substring start".into());
                        }
                        // the engine moves both into an INTEGER: past its
                        // range is 22003, not an empty answer (fnargs under
                        // the switch) - unconverted here
                        if st > i32::MAX as i64 || ln > i32::MAX as i64 {
                            return Err("substring bounds past INTEGER unconverted".into());
                        }
                        let chars: Vec<char> = t.chars().collect();
                        let st = (st as usize).min(chars.len());
                        let end = (st + ln as usize).min(chars.len());
                        Value::Text(chars[st..end].iter().collect())
                    }
                    _ => return Err("substring over non-text operands".into()),
                }
            }
            Expr::Trim(wher, inner) => match self.eval(inner)? {
                Value::Null => Value::Null,
                Value::Text(t) => Value::Text(match wher {
                    1 => t.trim_start_matches(' ').to_string(),
                    2 => t.trim_end_matches(' ').to_string(),
                    _ => t.trim_matches(' ').to_string(),
                }),
                _ => return Err("trim over a non-text value".into()),
            },
            Expr::Decode(operand, conds, results) => {
                let ov = self.eval(operand)?;
                let mut hit = None;
                if !matches!(ov, Value::Null) {
                    for (i, c) in conds.iter().enumerate() {
                        let cv = self.eval(c)?;
                        if self.cmp_of(operand, &ov, c, &cv)
                            == Some(std::cmp::Ordering::Equal)
                        {
                            hit = Some(i);
                            break;
                        }
                    }
                }
                match hit {
                    Some(i) => self.eval(&results[i])?,
                    None if results.len() > conds.len() => {
                        self.eval(&results[conds.len()])?
                    }
                    None => Value::Null,
                }
            }
            Expr::ValueIf(cond, then, els) => {
                // UNKNOWN takes the else branch, like the engine
                if self.bool_eval(cond)? == Some(true) {
                    self.eval(then)?
                } else {
                    self.eval(els)?
                }
            }
            Expr::AtTz(operand, zone) => {
                // `<value> AT TIME ZONE <zone>` / `<value> AT LOCAL`
                // (slice 70): the interpreter's fold, arm for arm. NULL
                // in or out is NULL; the zone renders to text and
                // resolves by the offset grammar then the region table
                // (whatever the engine raises for - 224133202 /
                // 336723988 at EXECUTE - refuse for); a value sits in
                // the zone only when its offset is known (a fixed
                // displacement, or one host-rules lookup at the
                // instant - a zoneless TIMESTAMP counts once placed, a
                // TIME on the engine's base date); a ZONED operand then
                // re-labels (its instant stands), a zoneless one reads
                // its wall clock by the SESSION ZONE (AT LOCAL answers
                // in it). A DATE or a non-temporal never types
                let v = self.eval(operand)?;
                if matches!(v, Value::Null) {
                    return Ok(Value::Null);
                }
                let zone_id = match zone {
                    None => SESSION_ZONE.with(|s| s.get()),
                    Some(z) => {
                        let zv = self.eval(z)?;
                        if matches!(zv, Value::Null) {
                            return Ok(Value::Null);
                        }
                        at_zone_id(&zv.render())?
                    }
                };
                let instant_in_rules = match v {
                    Value::TimestampTz(d, t, _) | Value::Timestamp(d, t) => {
                        fire_crab_ods::tz::displacement_at(zone_id, d, t).is_some()
                    }
                    Value::TimeTz(t, _) | Value::Time(t) => {
                        fire_crab_ods::tz::time_displacement(zone_id, t).is_some()
                    }
                    _ => false,
                };
                if !instant_in_rules && fire_crab_ods::tz::displacement(zone_id).is_none() {
                    return Err("AT TIME ZONE over this zone unconverted".into());
                }
                let out = match v {
                    Value::TimestampTz(d, t, _) => Value::TimestampTz(d, t, zone_id),
                    Value::TimeTz(t, _) => Value::TimeTz(t, zone_id),
                    Value::Timestamp(d, t) => {
                        match at_wall_to_utc_timestamp(d, t, SESSION_ZONE.with(|s| s.get())) {
                            Some((ud, ut)) => Value::TimestampTz(ud, ut, zone_id),
                            None => return Err("AT TIME ZONE over this zone unconverted".into()),
                        }
                    }
                    Value::Time(t) => match at_wall_to_utc_time(t, SESSION_ZONE.with(|s| s.get())) {
                        Some(ut) => Value::TimeTz(ut, zone_id),
                        None => return Err("AT TIME ZONE over this zone unconverted".into()),
                    },
                    _ => return Err("AT TIME ZONE over this value unconverted".into()),
                };
                out
            }
            Expr::Cast(slot, inner) => {
                let v = self.eval(inner)?;
                if matches!(v, Value::Null) {
                    return Ok(Value::Null);
                }
                match slot.dtype {
                    blr::DT_BOOL => coerce_bool(v, Some(slot))?,
                    blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 => {
                        // a DECFLOAT rounds to the SLOT's scale (half-up
                        // on the magnitude - the dec_to_slot_value law,
                        // widenum 1: truncating to an integer first
                        // answered 2.000000 for CAST(SQRT(5) AS
                        // NUMERIC(18,6)) where the engine answers
                        // 2.236068); a NaN, an Infinity, or a value past
                        // range refuses for the interpreter's error
                        if matches!(v, Value::DecFloat16(_) | Value::DecFloat34(_)) {
                            let d = match &v {
                                Value::DecFloat16(x) => {
                                    fire_crab_ods::decfloat::decode_dec64(*x)
                                }
                                Value::DecFloat34(x) => {
                                    fire_crab_ods::decfloat::decode_dec128(*x)
                                }
                                _ => unreachable!(),
                            };
                            let r = dec_to_scaled(&d, slot.scale)
                                .ok_or("cast of a DECFLOAT to integer unconverted")?;
                            let fits = match slot.dtype {
                                blr::DT_SHORT => i16::try_from(r).is_ok(),
                                blr::DT_LONG => i32::try_from(r).is_ok(),
                                _ => i64::try_from(r).is_ok(),
                            };
                            if !fits {
                                return Err("integer overflow".into());
                            }
                            return Ok(mk_num(r, slot.scale));
                        }
                        // A SCALED value rounds to the slot's scale, half
                        // away from nought (cvt.cpp's CVT_get_long /
                        // CVT_get_int64), and one the target cannot hold
                        // is the conversion's error - *numeric value is
                        // out of range*, not arithmetic's integer overflow
                        // (an INT128-backed one the same; and which error
                        // a value that does not fit is, the TYPE of what is
                        // cast says - [Exec::narrowing_error])
                        if let Value::Scaled(..) | Value::Int128(..) = &v {
                            let (raw, from) = num_parts(&v).ok_or("cast to integer unconverted for this value")?;
                            let fits = exe_rescale(raw, from, slot.scale).filter(|r| match slot.dtype {
                                blr::DT_SHORT => i16::try_from(*r).is_ok(),
                                blr::DT_LONG => i32::try_from(*r).is_ok(),
                                _ => i64::try_from(*r).is_ok(),
                            });
                            return match fits {
                                Some(r) => Ok(mk_num(r, slot.scale)),
                                None => Err(self.narrowing_error(inner, slot, &v)),
                            };
                        }
                        // text parses (the engine's string-to-number
                        // conversion; a bad string is its 22018)
                        let n = match &v {
                            // the engine converts through a BUFFER sized by the
                            // target (22 bytes for SMALLINT, 52 for INTEGER /
                            // BIGINT - a longer padded string raises "string
                            // right truncation"): past the smallest, unconverted
                            Value::Text(t) if t.len() > 22 => {
                                return Err("a long text to integer conversion unconverted".into())
                            }
                            // only BLANKS are trimmed: a tab or a newline is
                            // part of the string and fails the conversion
                            // (textcolcmp: '\t2' raises on the engine)
                            Value::Text(t) => t
                                .trim_matches(' ')
                                .parse::<i64>()
                                // the PARSE trims leading/trailing spaces, but
                                // the 22018 message carries the RAW value -
                                // CHAR padding included (the engine's, and
                                // fc's own main-path, convention)
                                .map_err(|_| format!("conversion error from string \"{}\"", t))?,
                            // (a DECFLOAT returns above, rounded to the
                            // slot's scale)
                            other => int_of(other)
                                .ok_or("cast to integer unconverted for this value")?,
                        };
                        // EAGER scale: the value carries its scale (like a
                        // decoded table row), so an expression aboard sees
                        // 225.00, not 225 (a lazy Int here answered 226.5
                        // for `decfloat + CAST(225 AS NUMERIC(10,2))`);
                        // scale 0 still answers Int, as before
                        let fits = exe_rescale(n as i128, 0, slot.scale).filter(|r| match slot.dtype {
                            blr::DT_SHORT => i16::try_from(*r).is_ok(),
                            blr::DT_LONG => i32::try_from(*r).is_ok(),
                            _ => i64::try_from(*r).is_ok(),
                        });
                        let Some(r) = fits else {
                            // the conversion's error (the engine's live
                            // answer, P_CAST_OVF 2026-12-15) - of a TEXT
                            // too; of an INT128-typed value the other one
                            return Err(match &v {
                                Value::Text(_) => "numeric value is out of range".into(),
                                _ => self.narrowing_error(inner, slot, &v),
                            });
                        };
                        mk_num(r, slot.scale)
                    }
                    blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING
                    | blr::DT_VARYING2 => {
                        // integers render in plain decimal, a DECFLOAT
                        // its cohort (`1.50` stays `1.50`)
                        let t = match v {
                            Value::Text(t) => t,
                            Value::Int(n) => n.to_string(),
                            Value::DecFloat16(x) => {
                                fire_crab_ods::decfloat::to_string(
                                    &fire_crab_ods::decfloat::decode_dec64(x),
                                )
                            }
                            Value::DecFloat34(x) => {
                                fire_crab_ods::decfloat::to_string(
                                    &fire_crab_ods::decfloat::decode_dec128(x),
                                )
                            }
                            // (a double is SHORTENED to fit a narrower text, by a
                            // rule not measured: only where the whole width fits)
                            Value::Double(_) if slot.length >= 24 => v.render(),
                            Value::Float(_) if slot.length >= 15 => v.render(),
                            Value::Date(_) | Value::Time(_) | Value::Timestamp(..) | Value::Bool(_) | Value::Scaled(..) | Value::Int128(..) => v.render(),
                            _ => {
                                return Err(
                                    "cast to text unconverted for this value".into()
                                )
                            }
                        };
                        if t.trim_end_matches(' ').len() > slot.length as usize {
                            // the engine's 22001, never a silent cut
                            return Err("string right truncation".into());
                        }
                        // ...and a CHAR target PADS: the unifying cast of
                        // `IIF(.., 'big', 's')` is CHAR(3), so its 's' is
                        // 's  ' - CHAR_LENGTH 3, `|| '|'` is 's  |'
                        // (inselcond / condpattern under the switch)
                        coerce_text(Value::Text(t), Some(slot))?
                    }
                    blr::DT_DOUBLE => {
                        // a DECFLOAT converts decimal -> binary through its
                        // canonical string (correctly rounded); a NaN is
                        // 22000, an Infinity or a finite past range 22003 -
                        // all the interpreter's errors. Text parses (blanks
                        // trimmed, the engine's conversion); an exact
                        // numeric rides its own decimal spelling.
                        match &v {
                            Value::Double(d) => Value::Double(*d),
                            Value::Float(x) => Value::Double(*x as f64),
                            Value::DecFloat16(x) => {
                                dec_to_double(&fire_crab_ods::decfloat::decode_dec64(*x))?
                            }
                            Value::DecFloat34(x) => {
                                dec_to_double(&fire_crab_ods::decfloat::decode_dec128(*x))?
                            }
                            // CVT_get_double converts through a 130-byte
                            // BUFFER: a longer text, padding included, is
                            // "string right truncation ... expected length
                            // 130" on the engine (textcolcmp: 130 blanks and
                            // a digit) - refused here for the server's own
                            // cast, which raises it, as the integer arm's
                            // 22 bytes are
                            Value::Text(t) if t.len() > 130 => {
                                return Err("a long text to double conversion unconverted".into())
                            }
                            Value::Text(t) => {
                                // CVT_get_double's range test FIRST: a text
                                // whose decimal scale is past the double's
                                // is the engine's 22003 BEFORE any value is
                                // computed - even '2.3e-308', which a double
                                // could hold (builtins 14, measured). Refuse
                                // to the interpreter, which raises it.
                                if fire_crab_ods::decfloat::cvt_double_scale_out_of_range(t) {
                                    return Err("a text past the double's decimal scale unconverted".into());
                                }
                                fire_crab_ods::decfloat::cvt_text_to_double(t)
                                    .flatten()
                                    .map(Value::Double)
                                    .ok_or("cast of text to double unconverted")?
                            }
                            Value::Int(n) => Value::Double(*n as f64),
                            Value::Scaled(r, s) => format!("{r}e{s}")
                                .parse::<f64>()
                                .ok()
                                .filter(|f| f.is_finite())
                                .map(Value::Double)
                                .ok_or("cast of a numeric to double unconverted")?,
                            Value::Int128(r, s) => format!("{r}e{s}")
                                .parse::<f64>()
                                .ok()
                                .filter(|f| f.is_finite())
                                .map(Value::Double)
                                .ok_or("cast of a numeric to double unconverted")?,
                            _ => {
                                return Err(
                                    "cast to double unconverted for this value".into()
                                )
                            }
                        }
                    }
                    blr::DT_DEC64 | blr::DT_DEC128 => {
                        // everything a CAST to DECFLOAT takes: a DECFLOAT
                        // (widened, or narrowed HALF-UP), an exact numeric
                        // at its cohort, a double by the 17-digit
                        // conversion, text by the strict grammar. Whatever
                        // does not convert refuses to the interpreter.
                        //
                        // EXCEPT a double LITERAL anywhere under the cast:
                        // that is the engine's assignment fold
                        // (LiteralNode::pass2 re-reads the literal's TEXT
                        // as a decimal before the operators run), which
                        // this executor cannot do - blr_double's spelling
                        // was parsed to f64 at read, so the 17-digit
                        // conversion of the runtime value answers
                        // 3.0000000000000000 for CAST(1.5e0 * 2 AS
                        // DECFLOAT(34)) where the engine answers 3.0
                        // (widenum 11, measured). Refuse to the
                        // interpreter, which owns the fold; a runtime
                        // double (column, parameter, arithmetic result)
                        // still converts below.
                        if expr_has_double_literal(inner) {
                            return Err("a double literal under a CAST to DECFLOAT unconverted".into());
                        }
                        let wide = slot.dtype == blr::DT_DEC128;
                        dec_cast_target(&v, wide)?
                    }
                    blr::DT_TIMESTAMP | blr::DT_SQL_DATE | blr::DT_SQL_TIME => match (slot.dtype, &v) {
                        (blr::DT_TIMESTAMP, Value::Date(d)) => Value::Timestamp(*d, 0),
                        (blr::DT_TIMESTAMP, Value::Timestamp(..)) | (blr::DT_SQL_DATE, Value::Date(_)) | (blr::DT_SQL_TIME, Value::Time(_)) => v,
                        (blr::DT_SQL_DATE, Value::Timestamp(d, _)) => Value::Date(*d),
                        (blr::DT_SQL_TIME, Value::Timestamp(_, t)) => Value::Time(*t),
                        _ => return Err("cast to a date or a time unconverted for this value".into()),
                    },
                    blr::DT_INT128 => {
                        // CAST to INT128 over integers (slice 69): the
                        // value rescales to the slot's scale and stays
                        // INT128-backed whatever its size (the engine's
                        // dtype); a fractional source, and every other
                        // kind, refuse (the rounding unprobed)
                        let (raw, from) = num_parts(&v)
                            .ok_or("cast to INT128 unconverted for this value")?;
                        if from != 0 {
                            return Err("cast of a fractional value to INT128 unconverted".into());
                        }
                        let r = exe_rescale(raw, from, slot.scale).ok_or("integer overflow")?;
                        Value::Int128(r, slot.scale)
                    }
                    other => {
                        return Err(format!("cast target dtype {} unconverted", other))
                    }
                }
            }
            Expr::Via(rse, value, els) => self.via(rse, value, els)?,
            Expr::SubFunction(name, args) => self.call_sub(true, name, args)?.into_iter().next().unwrap_or(Value::Null),
            Expr::Function(pkg, name, args) => self.call_stored(pkg, name, args)?,
            Expr::Negate(inner) => match self.eval(inner)? {
                Value::Null => Value::Null,
                // THE LEAST VALUE OF ITS TYPE has no negative: an integer
                // overflow (NegateNode::execute). Which type it is of is not
                // known here - -2147483648 of a BIGINT negates - so the least
                // SMALLINT and INTEGER are another route's
                Value::Int(i64::MIN) | Value::Scaled(i64::MIN, _) => return Err("integer overflow".into()),
                Value::Int(n) | Value::Scaled(n, _) if n == i32::MIN as i64 || n == i16::MIN as i64 => {
                    return Err("the negative of a type's least value unconverted".into())
                }
                Value::Int(n) => Value::Int(-n),
                Value::Scaled(raw, sc) => Value::Scaled(-raw, sc),
                Value::Int128(raw, sc) => Value::Int128(raw.checked_neg().ok_or("integer overflow")?, sc),
                // (a DECFLOAT: unconverted)
                Value::Double(d) => Value::Double(-d),
                Value::Float(f) => Value::Float(-f),
                _ => return Err("negate over a non-numeric value".into()),
            },
            Expr::Arith(verb, l, r) => {
                let lv = self.eval(l)?;
                let rv = self.eval(r)?;
                // (two integers whose result is one: most of them)
                if let (Value::Int(a), Value::Int(b)) = (&lv, &rv) {
                    let plain = match *verb {
                        blr::ADD => a.checked_add(*b),
                        blr::SUBTRACT => a.checked_sub(*b),
                        blr::MULTIPLY => a.checked_mul(*b),
                        _ => None,
                    };
                    if let Some(n) = plain {
                        return Ok(Value::Int(n));
                    }
                }
                if matches!(lv, Value::Null) || matches!(rv, Value::Null) {
                    return Ok(Value::Null);
                }
                if *verb == blr::CONCATENATE {
                    // the engine coerces at EVAL time (EVL_concatenate
                    // converts each side): an integer renders in plain
                    // decimal beside text - the CAST arm's law, not a
                    // refusal - and a scaled one with its point where
                    // the scale puts it, a date as a CAST gives it (cvt.cpp's integer_to_text:
                    // `0.0050`, `-0.5`, zeros appended for a scale above
                    // nought). A double beside text stays
                    // declined, as a CAST of one is - and declined is
                    // what it says, not an error of the request's
                    let text = |v: &Value| match v {
                        Value::Text(t) => Ok(t.clone()),
                        Value::Int(n) => Ok(n.to_string()),
                        Value::Scaled(raw, sc) => Ok(scaled_text(*raw, *sc)),
                        Value::Date(_) | Value::Time(_) | Value::Timestamp(..) | Value::Bool(_) => Ok(v.render()),
                        _ => Err("concatenation over a value that is no text and no exact number - unconverted".to_string()),
                    };
                    return Ok(Value::Text(format!("{}{}", text(&lv)?, text(&rv)?)));
                }
                let temporal = |v: &Value| matches!(v, Value::Date(_) | Value::Time(_) | Value::Timestamp(..));
                if temporal(&lv) || temporal(&rv) {
                    return temporal_arith(*verb, &lv, &rv);
                }
                // A DECFLOAT OPERAND makes it decimal arithmetic (even
                // beside a double, which converts - [dec_arith]) -
                // EXCEPT beside a double LITERAL, whose TEXT the engine
                // folds (the assignment fold) and whose spelling is gone
                // by eval: the 17-digit conversion of the runtime value
                // answered 2.10000000000000001 for D34 + 0.1e0 where the
                // engine answers 2.1 (widenum 10). Refuse to the
                // interpreter, which owns the fold (the CAST arm's
                // guard, same rationale); a runtime double still
                // converts inside dec_arith
                if dec_of(&lv).is_some() || dec_of(&rv).is_some() {
                    if (matches!(lv, Value::Double(_) | Value::Float(_))
                        || matches!(rv, Value::Double(_) | Value::Float(_)))
                        && (expr_has_double_literal(l) || expr_has_double_literal(r))
                    {
                        return Err(
                            "a double literal beside a DECFLOAT in arithmetic unconverted".into(),
                        );
                    }
                    return dec_arith(*verb, &lv, &rv);
                }
                // AN APPROXIMATE OPERAND makes it double arithmetic: IEEE,
                // as the engine's C++ doubles are, an exact operand joining as
                // its own double ([as_double]). A result that is not finite
                // fails the run
                if matches!(lv, Value::Double(_) | Value::Float(_)) || matches!(rv, Value::Double(_) | Value::Float(_)) {
                    let (Some(a), Some(b)) = (as_double(&lv), as_double(&rv)) else {
                        return Err("double arithmetic over this operand unconverted".into());
                    };
                    let r = match *verb {
                        blr::ADD => a + b,
                        blr::SUBTRACT => a - b,
                        blr::MULTIPLY => a * b,
                        // isc_arith_except, isc_exception_float_divide_by_zero
                        blr::DIVIDE if b == 0.0 => return Err(FLOAT_DIVIDE_BY_ZERO.into()),
                        blr::DIVIDE => a / b,
                        _ => unreachable!("parse admitted the verb"),
                    };
                    if !r.is_finite() {
                        return Err("a non-finite double result unconverted".into());
                    }
                    return Ok(Value::Double(r));
                }
                // PURE INTEGER stays on the i64 path (byte-identical to
                // before): INTEGER arithmetic is INTEGER, and an i64
                // overflow is the engine's error, not a silent widen.
                if let (Value::Int(a), Value::Int(b)) = (&lv, &rv) {
                    let (a, b) = (*a, *b);
                    // PAST BIGINT the node's TYPE decides: an INT128 node
                    // (a BIGINT factor - DSC_multiply_result; an INT128
                    // term) holds the value, an INT64 one is the engine's
                    // integer overflow (a product of two INTEGERs cannot
                    // get here). The type is looked up only then
                    let wide = match *verb {
                        blr::ADD => a.checked_add(b).is_none().then(|| a as i128 + b as i128),
                        blr::SUBTRACT => a.checked_sub(b).is_none().then(|| a as i128 - b as i128),
                        blr::MULTIPLY => a.checked_mul(b).is_none().then(|| a as i128 * b as i128),
                        _ => None,
                    };
                    if let Some(wide) = wide {
                        return match self.int128_typed(e) {
                            Some(true) => Ok(Value::Int128(wide, 0)),
                            Some(false) => Err("integer overflow".into()),
                            None => Err("arithmetic past BIGINT of a type not derived - unconverted".into()),
                        };
                    }
                    Value::Int(match *verb {
                        blr::ADD => a.checked_add(b).ok_or("integer overflow")?,
                        blr::SUBTRACT => a.checked_sub(b).ok_or("integer overflow")?,
                        blr::MULTIPLY => a.checked_mul(b).ok_or("integer overflow")?,
                        // integer division truncates toward zero; zero
                        // divisor is the engine's runtime error
                        blr::DIVIDE => {
                            if b == 0 {
                                return Err("integer divide by zero".into());
                            }
                            // (the BIGINT minimum by -1 is past BIGINT)
                            let Some(q) = a.checked_div(b) else { return Ok(Value::Int128(a as i128 / b as i128, 0)) };
                            q
                        }
                        _ => unreachable!("parse admitted the verb"),
                    })
                } else {
                    // an exact-numeric operand: fold with the dialect-3
                    // scale rules (the wire server's numeric_bin)
                    let (r1, s1) = num_parts(&lv)
                        .ok_or("arithmetic over a non-numeric value")?;
                    let (r2, s2) = num_parts(&rv)
                        .ok_or("arithmetic over a non-numeric value")?;
                    let (raw, sc) = exe_numeric_bin(r1, s1, *verb, r2, s2)?;
                    mk_num(raw, sc)
                }
            }
            Expr::SysFn(name, args) => {
                let vals = args.iter().map(|a| self.eval(a)).collect::<Result<Vec<_>, _>>()?;
                sys_fn(name, &vals)?
            }
            Expr::Variable(n) => self
                .variables
                .get(*n as usize)
                .ok_or("read of an undeclared variable")?
                .clone(),
            Expr::Parameter(msg, slot) => self
                .msg_bufs
                .get(*msg as usize)
                .and_then(|b| b.get(*slot as usize))
                .cloned()
                .ok_or("parameter slot out of range")?,
            Expr::Fid(ctx, slot) => {
                let Some(frame) = self.frames.iter().rev().find(|f| f.context == *ctx) else {
                    return self.eval_of_cursor(*ctx, e);
                };
                frame.row.get(*slot as usize).cloned().unwrap_or(Value::Null)
            }
            Expr::Field(ctx, name) => {
                let Some(fi) = self.frames.iter().rposition(|f| f.context == *ctx) else {
                    return self.eval_of_cursor(*ctx, e);
                };
                // (a stored column met before: nothing to copy but its value)
                let known = self.frames[fi].relation.as_deref().and_then(|r| self.field_ids.get(r)).and_then(|m| m.get(name));
                if let Some((fid, None)) = known {
                    if *fid < VERSION_FID {
                        return Ok(self.frames[fi].row.get(*fid).cloned().unwrap_or(Value::Null));
                    }
                }
                // resolve the NAME through the catalog to the field id -
                // decoded rows index by field id; cached per (relation, name)
                let rel_name = self.frames[fi]
                    .relation
                    .clone()
                    .ok_or("bare field over an aggregate frame")?;
                // ONE lookup by borrowed names: this is asked for every
                // field of every row, and building an owned (relation,
                // name) key each time was three allocations a field
                let (fid, stored) = self.field_entry(&rel_name, name)?;
                match stored {
                    None if fid >= VERSION_FID => {
                        let f = &self.frames[fi];
                        match (f.recno, f.txn) {
                            (Some(n), _) if fid >= KEY_FID => fire_crab_ods::format::record_key(fid as u16, n),
                            (_, Some(t)) if fid == VERSION_FID => Value::Int(t as i64),
                            // an outer join's missing side
                            _ if f.recno.is_none() && f.row.iter().all(|v| matches!(v, Value::Null)) => Value::Null,
                            _ => return Err(format!("{} of a record without a number unconverted", name)),
                        }
                    }
                    None => self.frames[fi].row.get(fid).cloned().unwrap_or(Value::Null),
                    Some(Err(e)) => return Err(format!("computed field {}: {}", name, e)),
                    // the engine wraps a computed source in a DerivedExprNode
                    // over the field's OWN stream (FieldNode::pass1): a join
                    // that left that stream without a row reads it NULL, even
                    // a `COMPUTED BY (1)` - the rule `Expr::Derived` applies
                    Some(Ok(_)) if self.frames[fi].recno.is_none() && self.frames[fi].row.is_empty() => Value::Null,
                    Some(Ok(expr)) => {
                        let row = self.frames[fi].row.clone();
                        self.frames.push(StreamFrame { context: 0, relation: Some(rel_name), row, recno: None, txn: None, slot_descs: None });
                        let v = self.eval(&expr);
                        self.frames.pop();
                        v?
                    }
                }
            }
        })
    }

    /// A field of a relation by its BLR name: its field id, and - for a
    /// COMPUTED BY column - its stored expression. Cached per (relation,
    /// name): asked for every field of every row.
    #[allow(clippy::type_complexity)]
    fn field_entry(&mut self, rel_name: &str, name: &str) -> Result<(usize, Option<Result<std::rc::Rc<Expr>, String>>), String> {
        let known = self.field_ids.get(rel_name).and_then(|m| m.get(name)).cloned();
        Ok(match known {
            Some(k) => k,
            None if name == DB_KEY || name == RECORD_VERSION => {
                let rel = resolve_relation(self.file, self.page_size, rel_name).ok_or("relation unknown")?;
                if fire_crab_ods::ddl::is_view(self.file, self.page_size, rel_name) {
                    return Err(format!("{} of a view unconverted", name));
                }
                let f = if name == DB_KEY { KEY_FID | rel as usize } else { VERSION_FID };
                self.field_ids.entry(rel_name.to_string()).or_default().insert(name.to_string(), (f, None));
                (f, None)
            }
            None => {
                let (file, ps) = (self.file, self.page_size);
                let (f, c) = fire_crab_ods::memo::memo(file, "exe::field", &format!("{rel_name}\u{0}{name}"), || {
                    let cols = relation_columns(file, ps, rel_name);
                    // EXACT: a BLR field name is the catalog's own spelling
                    // (`"a"` beside A are two fields - a case-blind first
                    // match read A for "a", review-caught)
                    let col = cols
                        .iter()
                        .find(|c| c.name == *name)
                        .ok_or_else(|| format!("field {} unknown", name))?;
                    let f = col.field_id as usize;
                    // A COMPUTED BY column has NO record bytes: its stored
                    // expression is evaluated over THIS row, with context 0
                    // bound to the relation - the engine's own numbering in
                    // RDB$COMPUTED_BLR (probed on the employee sample:
                    // EMPLOYEE.FULL_NAME is `last_name || ', ' || first_name`
                    // as `blr_field 0`, and a slot read answered NULL for
                    // every manager in ORG_CHART)
                    let c = computed_field_blr(file, ps, rel_name, name)
                        .map(|b| parse_value_blr(&b).map(std::rc::Rc::new));
                    Ok::<_, String>((f, c))
                })?;
                self.field_ids.entry(rel_name.to_string()).or_default().insert(name.to_string(), (f, c.clone()));
                (f, c)
            }
        })
    }

    /// The text type of a slot - a variable, a parameter, a cast: the set,
    /// and the collation in the high byte. 0 for anything else.
    fn slot_ttype(&self, e: &Expr) -> u16 {
        let slot = match e {
            Expr::Derived(_, value) => return self.slot_ttype(value),
            Expr::Cast(slot, _) => Some(slot),
            Expr::Variable(n) => self.var_slots.get(*n as usize).and_then(|s| s.as_ref()),
            Expr::Parameter(m, s) => self.msg_slots.get(*m as usize).and_then(|m| m.get(*s as usize)),
            _ => None,
        };
        slot.filter(|s| matches!(s.dtype, blr::DT_TEXT2 | blr::DT_VARYING2)).map_or(0, |s| s.ttype)
    }

    /// Whether an expression is text of OCTETS.
    fn is_octets(&mut self, e: &Expr) -> bool {
        let texty = |s: &MsgSlot| {
            matches!(s.dtype, blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2) && s.ttype & 0xFF == 1
        };
        let derive = |ex: &Self| {
            expr_desc(ex.file, ex.page_size, &ex.msg_slots, &ex.var_slots, &ex.frames, e).is_some_and(|d| {
                use fire_crab_ods::format::dtype;
                matches!(d.dtype, dtype::TEXT | dtype::VARYING) && d.charset == 1
            })
        };
        match e {
            Expr::Derived(_, value) => self.is_octets(value),
            Expr::Cast(slot, _) => texty(slot),
            Expr::Variable(n) => self.var_slots.get(*n as usize).and_then(|s| s.as_ref()).is_some_and(texty),
            Expr::Parameter(m, s) => self.msg_slots.get(*m as usize).and_then(|m| m.get(*s as usize)).is_some_and(texty),
            Expr::Literal(_) | Expr::Null => false,
            Expr::Field(c, name) => {
                let relation = self.frames.iter().find(|f| f.context == *c).and_then(|f| f.relation.as_ref());
                let Some(relation) = relation.map(|r| r.to_string()) else { return false };
                if let Some(known) = self.octet_fields.get(&relation).and_then(|f| f.get(name)) {
                    return *known;
                }
                let octets = derive(self);
                self.octet_fields.entry(relation).or_default().insert(name.clone(), octets);
                octets
            }
            _ => derive(self),
        }
    }

    /// An expression's value as a sort or DISTINCT key. Text of OCTETS is
    /// ordered as if filled with zero octets: cut of those and closed by
    /// one, it orders so under [value_cmp], which cuts blanks.
    fn eval_key(&mut self, e: &Expr) -> Result<Value, String> {
        let v = self.eval(e)?;
        Ok(match v {
            Value::Text(t) if self.is_octets(e) => Value::Text(format!("{}\0", t.trim_end_matches('\0'))),
            v => v,
        })
    }

    /// [Exec::eval_key] of an expression evaluated over many rows: whether it
    /// is OCTETS is asked once, at its first text.
    fn eval_key_known(&mut self, e: &Expr, octets: &mut Option<bool>) -> Result<Value, String> {
        let v = self.eval(e)?;
        Ok(match v {
            Value::Text(t) if *octets.get_or_insert_with(|| self.is_octets(e)) => {
                Value::Text(format!("{}\0", t.trim_end_matches('\0')))
            }
            v => v,
        })
    }

    /// [value_cmp] of two expressions' values. Text beside text of OCTETS
    /// is compared filled with zero octets, any other filled with blanks
    /// (CVT2_compare's `pad`) - asked of the expressions only where the
    /// two answers differ.
    fn cmp_of(&mut self, l: &Expr, lv: &Value, r: &Expr, rv: &Value) -> Option<std::cmp::Ordering> {
        if let (Value::Int(a), Value::Int(b)) = (lv, rv) {
            return Some(a.cmp(b));
        }
        let blanks = value_cmp(lv, rv);
        if let (Value::Text(x), Value::Text(y)) = (lv, rv) {
            // the higher text type decides (INTL_compare's MAX of the two)
            let ttype = self.slot_ttype(l).max(self.slot_ttype(r));
            if ttype >> 8 != 0 {
                return collated_cmp(x, y, ttype).or(blanks);
            }
            let zeros = Some(x.trim_end_matches('\0').cmp(y.trim_end_matches('\0')));
            if zeros != blanks && (self.is_octets(l) || self.is_octets(r)) {
                return zeros;
            }
        }
        blanks
    }

    fn bool_eval(&mut self, b: &Bool) -> Result<Option<bool>, String> {
        // (every row a retrieval filters or a join pairs comes by here)
        if timed_out() {
            return Err(TIMED_OUT.into());
        }
        Ok(match b {
            Bool::Cmp(verb, l, r) => {
                let lv = self.eval(l)?;
                let rv = self.eval(r)?;
                // blr_equiv is null-SAFE (measured: NULL IS TRUE is
                // FALSE, NULL IS UNKNOWN TRUE): NULL operands compare
                // instead of spreading UNKNOWN
                if *verb == blr::EQUIV {
                    let ln = matches!(lv, Value::Null);
                    let rn = matches!(rv, Value::Null);
                    if ln || rn {
                        return Ok(Some(ln && rn));
                    }
                }
                match self.cmp_of(l, &lv, r, &rv) {
                    None => None,
                    Some(o) => Some(match *verb {
                        blr::EQL => o == std::cmp::Ordering::Equal,
                        blr::NEQ => o != std::cmp::Ordering::Equal,
                        blr::GTR => o == std::cmp::Ordering::Greater,
                        blr::GEQ => o != std::cmp::Ordering::Less,
                        blr::LSS => o == std::cmp::Ordering::Less,
                        blr::LEQ => o != std::cmp::Ordering::Greater,
                        blr::EQUIV => o == std::cmp::Ordering::Equal,
                        _ => unreachable!(),
                    }),
                }
            }
            Bool::And(l, r) => {
                // Kleene AND: false dominates, unknown otherwise
                match (self.bool_eval(l)?, self.bool_eval(r)?) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(true), Some(true)) => Some(true),
                    _ => None,
                }
            }
            Bool::Or(l, r) => {
                or_in_reached(b);
                match (self.bool_eval(l)?, self.bool_eval(r)?) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
                }
            }
            Bool::Not(inner) => self.bool_eval(inner)?.map(|v| !v),
            Bool::NoRecord(ctx) => {
                let f = self.frames.iter().rfind(|f| f.context == *ctx).ok_or_else(|| format!("context {} not bound", ctx))?;
                Some(f.recno.is_none())
            }
            Bool::Missing(e) => {
                Some(matches!(self.eval(e)?, Value::Null))
            }
            Bool::InList(v, list) => {
                let lv = self.eval(v)?;
                if matches!(lv, Value::Null) {
                    return Ok(None);
                }
                // EVERY ITEM IS EVALUATED before the list answers
                // (InListBoolNode::execute builds its lookup from the
                // whole list): `1 IN (1, 1/0)` raises, it does not stop
                // at the first match. A NULL operand skips the list.
                or_in_reached(b);
                let mut unknown = false;
                let mut found = false;
                for item in list {
                    let iv = self.eval(item)?;
                    match self.cmp_of(v, &lv, item, &iv) {
                        Some(std::cmp::Ordering::Equal) => found = true,
                        None => unknown = true,
                        _ => {}
                    }
                }
                if found { Some(true) } else if unknown { None } else { Some(false) }
            }
            Bool::Between(v, lo, hi) => {
                let vv = self.eval(v)?;
                let lov = self.eval(lo)?;
                let hiv = self.eval(hi)?;
                let ge = self.cmp_of(v, &vv, lo, &lov).map(|o| o != std::cmp::Ordering::Less);
                let le = self.cmp_of(v, &vv, hi, &hiv).map(|o| o != std::cmp::Ordering::Greater);
                match (ge, le) {
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    (Some(true), Some(true)) => Some(true),
                    _ => None,
                }
            }
            Bool::Like(v, p) => {
                let (vv, pv) = (self.eval(v)?, self.eval(p)?);
                match (vv, pv) {
                    (Value::Null, _) | (_, Value::Null) => None,
                    (Value::Text(t), Value::Text(pat)) => {
                        Some(like_match(&t.chars().collect::<Vec<_>>(),
                                        &pat.chars().collect::<Vec<_>>()))
                    }
                    _ => return Err("LIKE over non-text values".into()),
                }
            }
            Bool::Starting(v, p) => {
                let (vv, pv) = (self.eval(v)?, self.eval(p)?);
                match (vv, pv) {
                    (Value::Null, _) | (_, Value::Null) => None,
                    (Value::Text(t), Value::Text(pre)) => Some(t.starts_with(&pre)),
                    _ => return Err("STARTING over non-text values".into()),
                }
            }
            Bool::Any(r) | Bool::UniqueRse(r) | Bool::Quantified { rse: r, .. }
                if self.once.as_ref().is_some_and(|o| o.nodes.contains_key(&(&**r as *const Rse as usize))) =>
            {
                let held = self.once_for_loop(&**r as *const Rse as usize, !matches!(b, Bool::Quantified { .. }), |ex| {
                    Ok(ex.bool_eval(b)?.map_or(Value::Null, Value::Bool))
                })?;
                match held {
                    Some(Value::Bool(true)) if self.once.as_ref().is_some_and(|o| o.again.contains(&(&**r as *const Rse as usize))) => {
                        let once = self.once.take();
                        let now = self.bool_eval(b);
                        self.once = once;
                        now?
                    }
                    Some(Value::Bool(v)) => Some(v),
                    _ => None,
                }
            }
            Bool::Any(rse) => match self.any_by_probe(rse)? {
                Some(found) => Some(found),
                None => Some(!self.open_rse(rse)?.is_empty()),
            },
            Bool::UniqueRse(rse) => Some(self.open_rse(rse)?.len() == 1),
            Bool::Quantified { all, rse } => {
                // the wrapper's stream is the subquery; its boolean
                // is the comparison, evaluated per subquery row -
                // ANY: true beats unknown beats false; ALL: false
                // beats unknown beats true; the empty set answers
                // false for ANY and true for ALL. the fold itself is
                // TWO-VALUED: the engine's RseBoolNode::execute answers
                // a bare bool (BoolNodes.cpp returns TriState(value),
                // never Unknown - the VLU_null escape is dead code), so
                // an UNKNOWN comparison never surfaces: no match over a
                // NULL-holding or NULL-compared set is FALSE, in a WHERE
                // and under blr_bool_as_value alike (measured:
                // qshape section 6 - `a in (select x from t2)` is FALSE
                // for the NULL row and every no-match row, `a > all`
                // over a NULL-holding set FALSE, while the literal-list
                // twin `a in (10, null)` stays three-valued NULL)
                //
                // THE SUBQUERY IS OPENED ONCE when nothing in it can differ
                // from one outer row to the next ([stream_is_invariant]):
                // this executor reads one immutable image, so such a
                // stream's rows are the same rows every time. It used to
                // be re-opened - after a deep copy of its tree - for every
                // outer row: `G IN (SELECT ID FROM U WHERE ID < 20)` over
                // 20000 rows took 9 s, then 0.55 s once the catalog reads
                // under it were memoised, where the engine takes 6 ms.
                let comparison = rse.boolean.as_ref();
                let key = &**rse as *const Rse as usize;
                let held = match self.invariant_rows.get(&key) {
                    Some(h) => h.clone(),
                    None => {
                        let h = if stream_is_invariant(&rse.stream) {
                            Some(std::rc::Rc::new(self.open_stream(&rse.stream, None, &[])?))
                        } else {
                            None
                        };
                        self.keeping(key);
                        self.invariant_rows.insert(key, h.clone());
                        h
                    }
                };
                let rows = match held {
                    Some(r) => r,
                    None => std::rc::Rc::new(self.open_stream(&rse.stream, None, &[])?),
                };
                // `x IN (SELECT ...)` / `x = ANY (...)` OVER SUCH A SET IS A
                // PROBE, not a walk: the set is hashed once by the
                // subquery's side of the equality (the join step's own
                // key, [hash_key]) and each outer row looks its value up.
                // The comparison still decides every candidate; a key of
                // a kind the hash does not hold, or of another kind than
                // the set's, keeps the walk - which is where an
                // unorderable pair must still fail the run. 20000 outer
                // rows over a 2000-row set: 346 ms walked, the engine 10.
                if !*all && self.invariant_rows.get(&key).is_some_and(|h| h.is_some()) {
                    if !self.any_probes.contains_key(&key) {
                        let built = self.build_any_probe(comparison, &rows)?;
                        self.any_probes.insert(key, built.map(std::rc::Rc::new));
                    }
                    if let Some(Some(probe)) = self.any_probes.get(&key).cloned() {
                        let v = self.eval(&probe.outer_key)?;
                        match probe_key(&v) {
                            // NULL equals nothing: every comparison is
                            // unknown, and the fold answers false
                            Some(None) => return Ok(Some(false)),
                            Some(Some(k)) if Some(k.kind()) == Some(probe.kind) => {
                                if let Some(c) = comparison {
                                    for i in probe.table.rows(&k) {
                                        if self.with_binding(&rows[i], |ex| ex.bool_eval(c))? == Some(true) {
                                            return Ok(Some(true));
                                        }
                                    }
                                }
                                return Ok(Some(false));
                            }
                            _ => {}
                        }
                    }
                }
                // `x NOT IN (SELECT ...)` IS `x <> ALL (...)`, and over such
                // a set the same probe answers it: FALSE when the value is
                // one of the keys - and, this fold being two-valued, FALSE
                // too for a NULL value or a set holding a NULL, where every
                // or some comparison is unknown. Only a bare `<>` between
                // the two sides qualifies; the probe is built from its
                // equality twin. 20000 outer rows over 10000 keys: 28 s
                // walked, the engine 0.2.
                if *all && !rows.is_empty() && self.invariant_rows.get(&key).is_some_and(|h| h.is_some()) {
                    if let Some(Bool::Cmp(op, a, b)) = comparison {
                        if *op == blr::NEQ {
                            if !self.any_probes.contains_key(&key) {
                                let twin = Bool::Cmp(blr::EQL, a.clone(), b.clone());
                                let built = self.build_any_probe(Some(&twin), &rows)?;
                                self.any_probes.insert(key, built.map(std::rc::Rc::new));
                            }
                            if let Some(Some(probe)) = self.any_probes.get(&key).cloned() {
                                let v = self.eval(&probe.outer_key)?;
                                match probe_key(&v) {
                                    Some(None) => return Ok(Some(false)),
                                    Some(Some(k)) if Some(k.kind()) == Some(probe.kind) => {
                                        if probe.nulls {
                                            return Ok(Some(false));
                                        }
                                        let twin = Bool::Cmp(blr::EQL, a.clone(), b.clone());
                                        for i in probe.table.rows(&k) {
                                            if self.with_binding(&rows[i], |ex| ex.bool_eval(&twin))? == Some(true) {
                                                return Ok(Some(false));
                                            }
                                        }
                                        return Ok(Some(true));
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                let mut unknown = false;
                for binding in rows.iter() {
                    let v = match comparison {
                        None => Some(true),
                        Some(c) => self.with_binding(binding, |ex| ex.bool_eval(c))?,
                    };
                    match (all, v) {
                        (false, Some(true)) => return Ok(Some(true)),
                        (true, Some(false)) => return Ok(Some(false)),
                        (_, None) => unknown = true,
                        _ => {}
                    }
                }
                if unknown {
                    Some(false)
                } else {
                    Some(*all)
                }
            }
        })
    }
}

/// Fold a window aggregate over operand values (None = COUNT(*)'s
/// rowcount) - the same empty-set and NULL rules the grouped
/// aggregate uses.
fn window_fold(verb: u8, ops: &[Option<Value>]) -> Result<Value, String> {
    match verb {
        blr::AGG_COUNT => Ok(Value::Int(ops.len() as i64)),
        blr::AGG_COUNT2 => Ok(Value::Int(
            ops.iter()
                .filter(|o| !matches!(o, Some(Value::Null) | None))
                .count() as i64,
        )),
        blr::AGG_TOTAL | blr::AGG_AVERAGE => {
            let mut sum = 0i64;
            let mut n = 0i64;
            for o in ops {
                if let Some(v) = o {
                    if let Some(x) = int_of(v) {
                        sum += x;
                        n += 1;
                    } else if !matches!(v, Value::Null) {
                        // a scaled or approximate operand: unconverted here,
                        // never skipped (that answered a wrong total)
                        return Err("window SUM / AVG over a non-integer unconverted".into());
                    }
                }
            }
            if n == 0 {
                Ok(Value::Null)
            } else if verb == blr::AGG_TOTAL {
                Ok(Value::Int(sum))
            } else {
                Ok(Value::Int(sum / n))
            }
        }
        blr::AGG_MIN | blr::AGG_MAX => {
            let mut acc: Option<Value> = None;
            for o in ops.iter().flatten() {
                if matches!(o, Value::Null) {
                    continue;
                }
                let take = match &acc {
                    None => true,
                    Some(cur) => {
                        let want = if verb == blr::AGG_MIN {
                            std::cmp::Ordering::Less
                        } else {
                            std::cmp::Ordering::Greater
                        };
                        value_cmp(o, cur) == Some(want)
                    }
                };
                if take {
                    acc = Some(o.clone());
                }
            }
            Ok(acc.unwrap_or(Value::Null))
        }
        other => Err(format!("window aggregate verb {} unconverted", other)),
    }
}

/// SQL LIKE, character-based with backtracking (the porting
/// playbook's own pseudocode): `%` matches any run including empty -
/// try every split point - and `_` exactly one character.
fn like_match(v: &[char], p: &[char]) -> bool {
    match p.split_first() {
        None => v.is_empty(),
        Some(('%', rest)) => {
            (0..=v.len()).any(|i| like_match(&v[i..], rest))
        }
        Some(('_', rest)) => match v.split_first() {
            Some((_, vr)) => like_match(vr, rest),
            None => false,
        },
        Some((c, rest)) => match v.split_first() {
            Some((vc, vr)) => vc == c && like_match(vr, rest),
            None => false,
        },
    }
}

/// The empty frames an outer join's unmatched side stands on - one
/// per context the side binds; every field read off them is NULL.
fn padding_frames(src: &JoinSource) -> Vec<StreamFrame> {
    match src {
        JoinSource::Rel(js) => vec![empty_frame(js.context, Some(&js.name))],
        JoinSource::Nested(inner) => padding_of(inner),
    }
}

fn empty_frame(context: u8, relation: Option<&str>) -> StreamFrame {
    StreamFrame {
        context,
        relation: relation.map(std::sync::Arc::from),
        row: std::sync::Arc::new(Vec::new()),
        recno: None,
        txn: None,
        slot_descs: None,
    }
}

fn padding_of(stream: &Stream) -> Vec<StreamFrame> {
    match stream {
        Stream::Join { streams, .. } => streams.iter().flat_map(padding_frames).collect(),
        Stream::Relation { name, context } => vec![empty_frame(*context, Some(name))],
        Stream::Derived(rse) => padding_of(&rse.stream),
        Stream::Aggregate(a) => vec![empty_frame(a.context, None)],
        Stream::Union { context, .. } | Stream::Series { context, .. } | Stream::Procedure { context, .. } | Stream::Recurse { context, .. } => {
            vec![empty_frame(*context, None)]
        }
        Stream::Window { source, windows } => {
            let mut out = padding_of(&source.stream);
            out.extend(windows.iter().map(|w| empty_frame(w.context, None)));
            out
        }
    }
}

/// Group-key equality: NULL groups WITH NULL (set semantics, the
/// same rule DISTINCT and UNION use - the opposite of `= NULL`).
fn group_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        _ => value_cmp(a, b) == Some(std::cmp::Ordering::Equal),
    }
}

/// An exact-integer view of a value for SUM/AVG folding.
fn int_of(v: &Value) -> Option<i64> {
    match v {
        Value::Int(n) => Some(*n),
        _ => None,
    }
}

/// Compare two values the engine's way: exact numerics align in a wide
/// integer (never text-compare mixed shapes), text compares with
/// trailing spaces insignificant (PAD SPACE). NULL beside anything is
/// UNKNOWN (`None`).
thread_local! {
    /// set by [value_cmp] when two NON-NULL values meet that it has no
    /// order for - a sort would call them equal, MIN / MAX keep the first,
    /// a WHERE the unknown: a silently wrong answer each time. The run
    /// reads it and refuses instead ([bind_and_execute_mode])
    static INCOMPARABLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// the SESSION ZONE id for AT TIME ZONE / AT LOCAL (slice 70): the
    /// zone a zoneless operand's wall clock reads by, and the zone AT
    /// LOCAL answers in. The route sets it from the session before
    /// every run ([set_session_zone]); the default is GMT (65535),
    /// the engine's own fallback (TimeZoneUtil::GMT_ZONE)
    static SESSION_ZONE: std::cell::Cell<u16> = const { std::cell::Cell::new(65535) };
}

/// Set the session zone id for AT TIME ZONE / AT LOCAL (slice 70).
/// The route calls this with the session's zone before every run -
/// unconditionally, since pooled threads would otherwise leak a
/// previous session's zone into the next run
pub fn set_session_zone(zone: u16) {
    SESSION_ZONE.set(zone);
}

/// The instant of the running request, as the server keeps it: the UTC day
/// (MJD) and the time in 1/10000 s. Without one, the system's clock.
static REQUEST_INSTANT: std::sync::OnceLock<fn() -> (i32, u32)> = std::sync::OnceLock::new();

/// Set where the clock keywords read their instant from ([clock_value]).
pub fn set_request_instant(f: fn() -> (i32, u32)) {
    REQUEST_INSTANT.get_or_init(|| f);
}

/// A clock keyword by its name ([clock_value]); None for any other word.
pub fn clock_keyword(word: &str, prec: Option<u8>) -> Option<Value> {
    let (verb, default) = match word {
        "CURRENT_DATE" => (blr::CURRENT_DATE, 0),
        "CURRENT_TIME" => (blr::CURRENT_TIME, 0),
        "CURRENT_TIMESTAMP" => (blr::CURRENT_TIMESTAMP, 3),
        "LOCALTIME" => (blr::LOCAL_TIME, 0),
        "LOCALTIMESTAMP" => (blr::LOCAL_TIMESTAMP, 3),
        _ => return None,
    };
    clock_value(verb, prec.unwrap_or(default)).ok()
}

/// CURRENT_DATE / _TIME / _TIMESTAMP, LOCALTIME, LOCALTIMESTAMP: the
/// request's instant in the session zone (ExprNodes.cpp, the execute of each
/// node), cut to the precision.
fn clock_value(verb: u8, prec: u8) -> Result<Value, String> {
    let zone = SESSION_ZONE.with(|s| s.get());
    let (day, utc) = REQUEST_INSTANT.get().map_or_else(
        || {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
            ((now.as_secs() / 86_400) as i32 + 40_587, (now.as_secs() % 86_400) as u32 * 10_000 + now.subsec_millis() * 10)
        },
        |f| f(),
    );
    let unit = 10u32.pow(4 - u32::from(prec.min(3)));
    let cut = |t: u32| t - t % unit;
    if matches!(verb, blr::CURRENT_TIMESTAMP | blr::CURRENT_TIMESTAMP2) {
        return Ok(Value::TimestampTz(day, cut(utc), zone));
    }
    const DAY: i64 = 24 * 60 * 60 * 10_000;
    let disp = fire_crab_ods::tz::displacement_at(zone, day, utc).ok_or("a clock in this zone unconverted")?;
    let wall = i64::from(utc) + i64::from(disp) * 600_000;
    let (day, wall) = ((i64::from(day) + wall.div_euclid(DAY)) as i32, wall.rem_euclid(DAY) as u32);
    Ok(match verb {
        blr::CURRENT_DATE => Value::Date(day),
        blr::LOCAL_TIME => Value::Time(cut(wall)),
        blr::LOCAL_TIMESTAMP => Value::Timestamp(day, cut(wall)),
        // the wall clock placed through the TIME base date, not the
        // instant's own UTC time (they differ where the offset does)
        _ => Value::TimeTz(at_wall_to_utc_time(cut(wall), zone).ok_or("a clock in this zone unconverted")?, zone),
    })
}

/// A zone tail to its id (slice 70): the engine's
/// TimeZoneUtil::parse, strict - the AT TIME ZONE form. A leading
/// sign is an offset `±h+:mm` (inner spaces ride, the `:mm` is
/// required, no seconds, past ±14:00 or a bad shape the engine
/// raises 224133202); everything else is a region-table name
/// (case-insensitive, canonical render; unknown raises 336723988).
/// There is NO UTC/GMT/UT/Z prefix reading: bare `UTC` keeps its
/// NAMED id (it renders `UTC`, not `GMT`), bare `GMT` is 65535,
/// `UT`, `Z`, `UTC+05:00`, `GMT+5` and `AES` all raise in the
/// engine (each probed), and `MST` is a named region, not an alias
/// (probed: renders `MST`, UTC-7). Whatever the engine raises for,
/// the executor refuses for
fn at_zone_id(tail: &str) -> Result<u16, String> {
    // the engine skips spaces and tabs only (skipSpaces) - a tab or
    // newline anywhere else is part of the token and fails the parse
    let t = tail.trim_matches([' ', '\t']);
    let err = || "an AT TIME ZONE offset unconverted".to_string();
    if let Some(rest) = t.strip_prefix('+').or_else(|| t.strip_prefix('-')) {
        let neg = t.starts_with('-');
        // the engine's parseNumber: ASCII digits, None when empty
        fn digits(s: &str) -> Option<(&str, &str)> {
            let n = s.bytes().take_while(u8::is_ascii_digit).count();
            if n > 0 { Some((&s[..n], &s[n..])) } else { None }
        }
        let (h, s) = digits(rest.trim_start_matches([' ', '\t'])).ok_or_else(err)?;
        let s = s.trim_start_matches([' ', '\t']).strip_prefix(':').ok_or_else(err)?;
        let (m, s) = digits(s.trim_start_matches([' ', '\t'])).ok_or_else(err)?;
        if !s.trim_start_matches([' ', '\t']).is_empty() {
            return Err(err());
        }
        // saturating: a digit run past i64 still fails the range
        // check below, as the engine's wrapped int fails
        // isValidOffset (tzm <= 59, tzh < 14 or == 14 with mm == 0)
        let (h, m): (i64, i64) = (
            h.bytes().fold(0i64, |a, b| a.saturating_mul(10).saturating_add((b - b'0') as i64)),
            m.bytes().fold(0i64, |a, b| a.saturating_mul(10).saturating_add((b - b'0') as i64)),
        );
        if m > 59 || h > 14 || (h == 14 && m > 0) {
            return Err(err());
        }
        let minutes = (h * 60 + m) as i32;
        return Ok((1439 + if neg { -minutes } else { minutes }) as u16);
    }
    fire_crab_ods::tz::zone_id(t).ok_or_else(|| "an AT TIME ZONE region unconverted".to_string())
}

/// A zoneless wall clock read by a zone, as the UTC instant (slice 70):
/// the interpreter's wall_to_utc_timestamp - the zone's displacement
/// at the LOCAL time (a ruled region's DST reads the wall, not the
/// answer), days carried past midnight
fn at_wall_to_utc_timestamp(d: i32, t: u32, zone: u16) -> Option<(i32, u32)> {
    const DAY_UNITS: i64 = 24 * 60 * 60 * 10_000;
    let disp = fire_crab_ods::tz::wall_displacement(zone, d, t)?;
    let ut = t as i64 - disp as i64 * 600_000;
    Some(((d as i64 + ut.div_euclid(DAY_UNITS)) as i32, ut.rem_euclid(DAY_UNITS) as u32))
}

/// A zoneless wall TIME read by a zone, as the UTC time-of-day (slice
/// 70): the interpreter's wall_to_utc_time - the displacement at the
/// local time on the engine's base date, wrapped into the day
fn at_wall_to_utc_time(t: u32, zone: u16) -> Option<u32> {
    const DAY_UNITS: i64 = 24 * 60 * 60 * 10_000;
    let disp = fire_crab_ods::tz::time_wall_displacement(zone, t)?;
    Some((t as i64 - disp as i64 * 600_000).rem_euclid(DAY_UNITS) as u32)
}

/// Does it hold a subquery? (By its text: every kind of node that reads
/// rows prints its [Rse].)
/// Whether a write of a MERGE's branches gives back a subquery's value.
fn returns_subquery(s: &Stmt) -> bool {
    match s {
        Stmt::Modify { ret, .. } | Stmt::Store { ret, .. } | Stmt::Erase { ret, .. } => ret.iter().any(|(e, _)| holds_subquery(e)),
        Stmt::If(_, then, els) => returns_subquery(then) || els.as_ref().is_some_and(|e| returns_subquery(e)),
        Stmt::Begin(list) => list.iter().any(returns_subquery),
        _ => false,
    }
}

/// Of a loop's body, how many of the assignments it begins with - the values
/// of the row - are to read the tables as the loop found them: none where no
/// subquery is among them, or the body writes nothing.
fn values_read_before(body: &Stmt) -> usize {
    let Stmt::Begin(list) = body else { return 0 };
    let own = list.iter().take_while(|s| matches!(s, Stmt::Assign(..))).count();
    let writes = |s: &Stmt| {
        let text = format!("{:?}", s);
        ["Store {", "Modify {", "Erase {"].iter().any(|w| text.contains(w))
    };
    let asks = list[..own].iter().any(|s| matches!(s, Stmt::Assign(e, _) if holds_subquery(e)));
    if asks && list[own..].iter().any(writes) { own } else { 0 }
}

fn holds_subquery(e: &Expr) -> bool {
    !matches!(e, Expr::Field(..) | Expr::Fid(..) | Expr::Literal(_) | Expr::Null | Expr::Variable(_)) && format!("{:?}", e).contains("Rse {")
}

/// The contexts an expression reads (blr_field / blr_fid), or None when
/// it reads something a join step cannot place (a variable, a subquery).
fn expr_contexts(e: &Expr, out: &mut Vec<u8>) -> Option<()> {
    match e {
        Expr::Field(c, _) | Expr::Fid(c, _) => out.push(*c),
        Expr::Derived(streams, value) => {
            out.extend(streams);
            expr_contexts(value, out)?
        }
        Expr::Literal(_) | Expr::Null | Expr::Parameter(..) => {}
        Expr::Arith(_, a, b) => { expr_contexts(a, out)?; expr_contexts(b, out)? }
        Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) => expr_contexts(a, out)?,
        Expr::SysFn(_, v) => {
            for a in v {
                expr_contexts(a, out)?;
            }
        }
        _ => return None,
    }
    Some(())
}

/// An outer join step's probe: see [Exec::outer_probe].
struct OuterProbe {
    drive_key: Expr,
    table: KeyRows,
    kind: Option<char>,
}

/// An equality conjunct of `on` whose one operand reads only `left`
/// contexts and the other only `right` ones: (left key, right key).
fn equi_key(on: &Bool, left: &[u8], right: &[u8]) -> Option<(Expr, Expr)> {
    match on {
        Bool::And(a, b) => equi_key(a, left, right).or_else(|| equi_key(b, left, right)),
        Bool::Cmp(op, x, y) if *op == blr::EQL => {
            let side = |e: &Expr| -> Option<u8> {
                let mut cs = Vec::new();
                expr_contexts(e, &mut cs)?;
                if cs.is_empty() {
                    None
                } else if cs.iter().all(|c| left.contains(c)) {
                    Some(0)
                } else if cs.iter().all(|c| right.contains(c)) {
                    Some(1)
                } else {
                    None
                }
            };
            match (side(x)?, side(y)?) {
                (0, 1) => Some((x.clone(), y.clone())),
                (1, 0) => Some((y.clone(), x.clone())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// [hash_key] for a probe whose candidates the comparison still decides:
/// equal under either fill ([Exec::cmp_of]) is the same key.
fn probe_key(v: &Value) -> Option<Option<HKey>> {
    match v {
        Value::Text(t) => Some(Some(HKey::Text(t.trim_end_matches([' ', '\0']).to_string()))),
        _ => hash_key(v),
    }
}

/// A join key's hash text under [value_cmp]'s equality: Some(None) for
/// NULL (equal to nothing), None for a kind this hash does not canonicalise
/// (the step then falls back to the nested loop). Exact numerics reduce to
/// their shortest (raw, scale) so 2 and 2.00 meet; text drops its trailing
/// blanks, as the comparison does.
fn hash_key(v: &Value) -> Option<Option<HKey>> {
    Some(Some(match v {
        Value::Null => return Some(None),
        Value::Int(_) | Value::Scaled(..) | Value::Int128(..) => {
            let (mut r, mut s) = num_parts(v)?;
            while s < 0 && r % 10 == 0 {
                r /= 10;
                s += 1;
            }
            if r == 0 {
                s = 0;
            }
            HKey::Num(r, s)
        }
        Value::Text(t) => HKey::Text(t.trim_end_matches(' ').to_string()),
        // (equal to the timestamp of its midnight, as [value_cmp] has it)
        Value::Date(d) => HKey::Stamp(*d, 0),
        Value::Time(t) => HKey::Time(*t),
        Value::Timestamp(d, t) => HKey::Stamp(*d, *t),
        // zoned keys hash by UTC instant, the equality value_cmp uses - the
        // zone spelling is not part of the key, so +02:00 meets UTC
        Value::TimeTz(t, _) => HKey::TimeTz(*t),
        Value::TimestampTz(d, t, _) => HKey::StampTz(*d, *t),
        _ => return None,
    }))
}

/// [hash_key]'s key: the canonical value itself, where it was a
/// formatted string - one allocation and a format per probe, which was a
/// third of a correlated EXISTS's time. Each kind keeps its own variant,
/// so no two kinds meet (the string's prefix letter did the same).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum HKey {
    Num(i128, i8),
    Text(String),
    Time(u32),
    Stamp(i32, u32),
    TimeTz(u32),
    StampTz(i32, u32),
}

/// relation -> field name -> its id and, of a computed one, its expression
/// ([Exec::field_entry]).
type FieldIds = QuickMap<String, QuickMap<String, (usize, Option<Result<std::rc::Rc<Expr>, String>>)>>;
/// Where statements of a request begin in its BLR ([statement_offsets]).
type StmtPlaces = QuickMap<*const Stmt, u32>;
type QuickMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<KeyHasher>>;

/// The rows of a scan worth keeping: those whose column is one of the keys.
struct Keep {
    fid: usize,
    keys: std::collections::HashSet<HKey, std::hash::BuildHasherDefault<KeyHasher>>,
}

impl Keep {
    fn keeps(&self, row: &[Value]) -> bool {
        match row.get(self.fid) {
            // (a value out of the range of the newest format fails the scan)
            _ if row.iter().any(|v| matches!(v, Value::OutOfRange)) => true,
            Some(v @ (Value::Int(_) | Value::Scaled(..) | Value::Int128(..))) => hash_key(v).flatten().is_none_or(|k| self.keys.contains(&k)),
            Some(Value::Null) => false,
            _ => true,
        }
    }
}

/// A side's rows by their join key, in row order under each: one map entry
/// and one link per row, where a list per key was an allocation per row.
#[derive(Default)]
struct KeyRows {
    /// key -> its first and last row
    ends: std::collections::HashMap<HKey, (u32, u32), std::hash::BuildHasherDefault<KeyHasher>>,
    /// row -> the next one of the same key ([KeyRows::END]: none)
    next: Vec<u32>,
}

impl KeyRows {
    const END: u32 = u32::MAX;

    /// `row`s come in ascending order.
    fn push(&mut self, key: HKey, row: usize) {
        let row = row as u32;
        self.next.resize(row as usize + 1, Self::END);
        match self.ends.entry(key) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert((row, row));
            }
            std::collections::hash_map::Entry::Occupied(mut e) => {
                let last = std::mem::replace(&mut e.get_mut().1, row);
                self.next[last as usize] = row;
            }
        }
    }

    fn keys(&self) -> impl Iterator<Item = &HKey> {
        self.ends.keys()
    }

    /// the first row of a key
    fn first(&self, key: &HKey) -> u32 {
        self.ends.get(key).map_or(Self::END, |e| e.0)
    }

    fn rows(&self, key: &HKey) -> KeyRowsOf<'_> {
        KeyRowsOf { next: &self.next, at: self.first(key) }
    }
}

/// The rows of one key, in row order.
struct KeyRowsOf<'a> {
    next: &'a [u32],
    at: u32,
}

impl Iterator for KeyRowsOf<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        if self.at == KeyRows::END {
            return None;
        }
        let row = self.at as usize;
        self.at = self.next[row];
        Some(row)
    }
}

/// The hashed side's rows one driving binding is judged against.
enum Candidates<'a> {
    Bucket(KeyRowsOf<'a>),
    All(std::ops::Range<usize>),
}

impl Iterator for Candidates<'_> {
    type Item = usize;
    fn next(&mut self) -> Option<usize> {
        match self {
            Candidates::Bucket(b) => b.next(),
            Candidates::All(r) => r.next(),
        }
    }
}

/// A multiply-and-rotate hash for the keys of one query's own rows: they
/// are nearly always numbers, and SipHash cost more than the probe.
#[derive(Default)]
struct KeyHasher(u64);

impl KeyHasher {
    fn mix(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

impl std::hash::Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        // (the map takes its bucket from the low bits)
        self.0 ^ (self.0 >> 32)
    }
    fn write(&mut self, bytes: &[u8]) {
        for c in bytes.chunks(8) {
            let mut w = [0; 8];
            w[..c.len()].copy_from_slice(c);
            self.mix(u64::from_le_bytes(w));
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.mix(v as u64);
    }
    fn write_u32(&mut self, v: u32) {
        self.mix(v as u64);
    }
    fn write_i32(&mut self, v: i32) {
        self.mix(v as u32 as u64);
    }
    fn write_i8(&mut self, v: i8) {
        self.mix(v as u8 as u64);
    }
    fn write_isize(&mut self, v: isize) {
        self.mix(v as u64);
    }
    fn write_i128(&mut self, v: i128) {
        self.mix(v as u64);
        self.mix((v >> 64) as u64);
    }
}

impl HKey {
    /// the kind letter the string key began with
    fn kind(&self) -> char {
        match self {
            HKey::Num(..) => 'n',
            HKey::Text(_) => 't',
            HKey::Time(_) => 'm',
            HKey::Stamp(..) => 's',
            HKey::TimeTz(_) => 'z',
            HKey::StampTz(..) => 'Z',
        }
    }
}

/// A relation's formats: RDB$FORMATS' for a user relation, the built-in
/// table for a SYSTEM one, whose formats are never stored (`SELECT .. FROM
/// RDB$RELATIONS` answered "relation has no format" here).
fn relation_or_system_formats(
    file: &fire_crab_ods::Image,
    page_size: usize,
    rel: u16,
    name: &str,
) -> Vec<(u8, Vec<fire_crab_ods::Descriptor>)> {
    let formats = fire_crab_ods::relation_formats(file, page_size, rel);
    if !formats.is_empty() {
        return formats;
    }
    fire_crab_ods::system_relation_formats(file, page_size, name.trim_end()).unwrap_or_default()
}

/// Every comparison of a FIELD with a TEXT LITERAL in the request, as
/// (relation, field, literal) - the operands the engine CONVERTS when it
/// compiles the request, before any row is read: `N = 'x'` against an
/// INTEGER raises 22018 on the engine even over an EMPTY indexed table
/// (an index key is built from it) and beside an empty join inner, where
/// this executor compares nothing and answers no rows. A caller that
/// cannot prove every such literal converts declines the request.
pub struct Shape {
    pub text_cmps: Vec<(String, String, String)>,
    /// every comparison of a FIELD with a FIELD, as ((relation, field),
    /// (relation, field)): a text column against a numeric one converts the
    /// text side when the engine BUILDS a semi-join's hash - over a NULL
    /// outer value too, where this executor compares nothing
    pub field_cmps: Vec<((String, String), (String, String))>,
    /// a WINDOW stream anywhere: its rows come out in the window's sort and
    /// its ties - ROW_NUMBER's numbering, FIRST_VALUE's pick - follow the
    /// record fields the engine's sort carries, not modelled here (collkey
    /// under the switch)
    pub row_reading_window: bool,
    /// a LIKE / STARTING WITH whose pattern is not a literal: a column (or
    /// expression) pattern meets the operand across CHARACTER SETS, where
    /// the engine converts one side's bytes (carriermix: a NONE operand
    /// against a UTF8 pattern) - not modelled here
    pub non_literal_pattern: bool,
    /// a COALESCE over TEXT (a text literal or a cast to text among its
    /// operands): the engine types it as the WIDEST CHAR of its operands
    /// and pads every value to it - `COALESCE(IIF(.., NULL, 'ab'), 'zzzz')`
    /// is 'ab  ' - where this executor passes the operand through
    /// (inselcond under the switch). NOT one with a VARCHAR operand: its type
    /// is VARCHAR and nothing is padded
    pub text_coalesce: bool,
    /// ...and those whose operands do not say it themselves, by the fields
    /// among them: to be asked of their types
    pub coalesce_fields: Vec<Vec<(String, String)>>,
    /// an OCTET_LENGTH - or a BIT_LENGTH, eight times the same count
    /// (slice 71) - anywhere: over a NONE / OCTETS column the engine
    /// counts the stored BYTES, where this executor's text is decoded
    /// (merge under the switch: 8 for 4)
    pub octet_length: bool,
    /// a CAST to a text type in a CODEPAGE set (not NONE / ASCII /
    /// UNICODE_FSS / UTF8): this executor concatenates and measures decoded
    /// characters, where the engine transliterates into the set's BYTES
    /// (`'ab' || _win1252 'é'` is 6 octets under UTF8 and 4 under NONE -
    /// concatcs; the server rewrites an introducer into such a CAST)
    pub codepage_cast: bool,
    /// a CAST to a text type carrying a COLLATION (the ttype's high byte):
    /// `U COLLATE UNICODE_CI` compiles to one, and this executor compares
    /// and sorts text by its bytes - measured on 2196, an engine-created
    /// procedure counting `U COLLATE UNICODE_CI = 'a'` over 'a', 'A' answers
    /// 2 there and answered 1 here; its ORDER BY answered 3 1 2 for 3 2 1
    pub collated_cast: bool,
    /// somewhere text meets text other than as two slots, casts or literals
    /// compared by a relational operator, IN, BETWEEN or a simple CASE: in a
    /// stream, a pattern, a built-in function. Where a slot is of a collation
    /// only the plain meeting is compared by it ([Exec::cmp_of])
    pub meets_unslotted: bool,
    /// every OR and IN-list node of the request, by address
    /// ([run_tracking_or_in] compares them with the ones a run reached)
    pub or_in_nodes: Vec<usize>,
}

thread_local! {
    /// The OR / IN-list nodes the current run evaluated, while a caller
    /// tracks them ([run_tracking_or_in]); `None` otherwise.
    static OR_IN_SEEN: std::cell::RefCell<Option<std::collections::HashSet<usize>>> =
        const { std::cell::RefCell::new(None) };
}

/// Run `f` and say whether EVERY OR and IN-list node of `req` was
/// evaluated at least once.
///
/// The engine does not always wait for a row: an OR with an invariant
/// branch beside an indexed one is a ConditionalStream whose condition
/// is evaluated AT OPEN, and an IN list builds its lookup from every
/// item - so `WHERE ID = 1 OR 1/0 > 0` and `WHERE 1 IN (1, 1/0)` raise
/// over an EMPTY table. This executor evaluates both operands of every
/// OR and every item of every list per row (so any row that reaches the
/// node raises what the engine raises), but a node NO ROW REACHED was
/// never evaluated at all. The caller that must answer as the engine
/// does - the SELECT route - declines such a run to the interpreter,
/// which has the open-time laws. A stored procedure's run is not
/// tracked: a branch not taken is not a predicate not opened.
pub fn run_tracking_or_in<T>(req: &Request, f: impl FnOnce() -> T) -> (T, bool) {
    let prev = OR_IN_SEEN.with(|s| s.replace(Some(Default::default())));
    let out = f();
    let seen = OR_IN_SEEN.with(|s| s.replace(prev)).unwrap_or_default();
    let all = req.kept().or_in.iter().all(|n| seen.contains(n));
    (out, all)
}

/// The OR and IN-list nodes of a filter that is known to be false ahead of
/// its rows: the engine does not come to them.
fn or_in_passed_by(b: &Bool) {
    match b {
        Bool::And(x, y) => {
            or_in_passed_by(x);
            or_in_passed_by(y);
        }
        Bool::Or(x, y) => {
            or_in_reached(b);
            or_in_passed_by(x);
            or_in_passed_by(y);
        }
        Bool::InList(..) => or_in_reached(b),
        Bool::Not(x) => or_in_passed_by(x),
        _ => {}
    }
}

fn or_in_reached(b: &Bool) {
    OR_IN_SEEN.with(|s| {
        if let Some(set) = s.borrow_mut().as_mut() {
            set.insert(b as *const Bool as usize);
        }
    });
}

pub fn shape(req: &Request) -> Shape {
    #[derive(Default)]
    struct W {
        ctx: std::collections::HashMap<u8, String>,
        cmps: Vec<(u8, String, String)>,
        fields: Vec<((u8, String), (u8, String))>,
        row_window: bool,
        pattern: bool,
        text_coalesce: bool,
        coalesces: Vec<Vec<(u8, String)>>,
        octets: bool,
        codepage_cast: bool,
        collated_cast: bool,
        unslotted: bool,
        or_in: Vec<usize>,
    }
    impl W {
        fn slotted(e: &Expr) -> bool {
            match e {
                Expr::Variable(_) | Expr::Parameter(..) | Expr::Literal(_) | Expr::Cast(..) | Expr::Null => true,
                Expr::Negate(_) | Expr::StrLen(..) | Expr::BoolAsValue(_) => true,
                Expr::Arith(verb, ..) => *verb != blr::CONCATENATE,
                Expr::Derived(_, value) => Self::slotted(value),
                _ => false,
            }
        }
        fn pair(&mut self, a: &Expr, b: &Expr) {
            self.unslotted |= !(Self::slotted(a) && Self::slotted(b));
            // a binary literal is one still ([blr::LITERAL]'s reading)
            fn bare(e: &Expr) -> &Expr {
                match e {
                    Expr::Derived(_, value) => bare(value),
                    Expr::Cast(slot, l) if slot.ttype == 1 && matches!(**l, Expr::Literal(_)) => l,
                    e => e,
                }
            }
            let (a, b) = (bare(a), bare(b));
            match (a, b) {
                (Expr::Field(c, f), Expr::Literal(Value::Text(t)))
                | (Expr::Literal(Value::Text(t)), Expr::Field(c, f)) => {
                    self.cmps.push((*c, f.clone(), t.clone()))
                }
                (Expr::Field(c1, f1), Expr::Field(c2, f2)) => {
                    self.fields.push(((*c1, f1.clone()), (*c2, f2.clone())))
                }
                _ => {}
            }
            self.expr(a);
            self.expr(b);
        }
        fn expr(&mut self, e: &Expr) {
            match e {
                Expr::Arith(_, a, b) => { self.expr(a); self.expr(b) }
                Expr::StrLen(0 | 2, a) => { self.octets = true; self.expr(a) }
                Expr::Cast(slot, a)
                    if matches!(slot.dtype, blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2)
                        && slot.ttype >> 8 != 0 =>
                {
                    self.collated_cast = true;
                    self.expr(a)
                }
                Expr::Cast(slot, a)
                    if matches!(slot.dtype, blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2)
                        && !matches!(slot.ttype & 0xFF, 0 | 2 | 3 | 4) =>
                {
                    self.codepage_cast = true;
                    self.expr(a)
                }
                Expr::Negate(a) | Expr::CaseMap(_, a) | Expr::StrLen(_, a) | Expr::Trim(_, a) | Expr::Cast(_, a) | Expr::Derived(_, a) => self.expr(a),
                Expr::GenId(_, Some(a)) => self.expr(a),
                Expr::Substr(a, b, c) => { self.expr(a); self.expr(b); self.expr(c) }
                Expr::Coalesce(v) => {
                    if v.iter().any(|x| match x {
                        Expr::Literal(Value::Text(_)) => true,
                        Expr::Cast(slot, _) => matches!(
                            slot.dtype,
                            blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2
                        ),
                        _ => false,
                    }) && !v.iter().any(|x| matches!(x, Expr::Cast(slot, _) if matches!(slot.dtype, blr::DT_VARYING | blr::DT_VARYING2))) {
                        let fields: Vec<_> = v
                            .iter()
                            .filter_map(|x| match x {
                                Expr::Field(c, f) => Some((*c, f.clone())),
                                _ => None,
                            })
                            .collect();
                        if fields.is_empty() {
                            self.text_coalesce = true;
                        } else {
                            self.coalesces.push(fields);
                        }
                    }
                    v.iter().for_each(|x| self.expr(x))
                }
                Expr::Function(_, _, v) | Expr::SubFunction(_, v) | Expr::SysFn(_, v) => {
                    self.unslotted |= matches!(e, Expr::SysFn(..));
                    v.iter().for_each(|x| self.expr(x))
                }
                Expr::Decode(a, c, r) => {
                    self.expr(a);
                    for x in c { self.pair(a, x) }
                    r.iter().for_each(|x| self.expr(x))
                }
                Expr::ValueIf(c, a, b) => { self.boolean(c); self.expr(a); self.expr(b) }
                Expr::Via(r, a, b) => { self.rse(r); self.expr(a); self.expr(b) }
                // a boolean in value position takes the SAME guards as a
                // WHERE boolean: a LIKE / STARTING with a column pattern
                // meets the operand across character sets (carriermix),
                // a text comparison converts (textnumwhere) - without
                // this arm the item world was invisible to every guard
                // below and served what the predicate world declined
                Expr::BoolAsValue(b) => self.boolean(b),
                _ => {}
            }
        }
        fn boolean(&mut self, b: &Bool) {
            match b {
                Bool::Like(x, y) | Bool::Starting(x, y) => {
                    self.unslotted = true;
                    // (a bound `?` is the attachment's text, as a literal is)
                    if !matches!(y, Expr::Literal(_) | Expr::Parameter(..)) {
                        self.pattern = true;
                    }
                    self.pair(x, y)
                }
                Bool::Cmp(_, x, y) => self.pair(x, y),
                Bool::And(x, y) => { self.boolean(x); self.boolean(y) }
                Bool::Or(x, y) => {
                    self.or_in.push(b as *const Bool as usize);
                    self.boolean(x);
                    self.boolean(y)
                }
                Bool::Not(x) => self.boolean(x),
                Bool::Missing(x) => self.expr(x),
                Bool::NoRecord(_) => {}
                Bool::InList(x, v) => {
                    self.or_in.push(b as *const Bool as usize);
                    v.iter().for_each(|y| self.pair(x, y))
                }
                Bool::Between(x, lo, hi) => { self.pair(x, lo); self.pair(x, hi) }
                Bool::Any(r) | Bool::UniqueRse(r) => self.rse(r),
                Bool::Quantified { rse, .. } => self.rse(rse),
            }
        }
        fn rse(&mut self, r: &Rse) {
            self.unslotted = true;
            self.stream(&r.stream);
            if let Some(b) = &r.boolean { self.boolean(b) }
            r.sort.iter().for_each(|k| self.expr(&k.expr));
            r.project.iter().for_each(|x| self.expr(x));
            for x in r.first.iter().chain(r.skip.iter()) { self.expr(x) }
        }
        fn stream(&mut self, s: &Stream) {
            match s {
                Stream::Relation { name, context } => { self.ctx.insert(*context, name.clone()); }
                Stream::Aggregate(a) => {
                    self.rse(&a.source);
                    a.group_by.iter().for_each(|x| self.expr(x));
                    for (_, m) in &a.map {
                        match m { MapItem::Agg(_, Some(x)) | MapItem::Value(x) => self.expr(x), MapItem::Fn(_, v) => v.iter().for_each(|x| self.expr(x)), MapItem::List { value, delim, order, .. } => { self.expr(value); self.expr(delim); order.iter().for_each(|k| self.expr(&k.expr)) } _ => {} }
                    }
                }
                Stream::Join { streams, on, .. } => {
                    for j in streams {
                        match j {
                            JoinSource::Rel(js) => { self.ctx.insert(js.context, js.name.clone()); }
                            JoinSource::Nested(n) => self.stream(n),
                        }
                    }
                    if let Some(b) = on { self.boolean(b) }
                }
                Stream::Derived(r) => self.rse(r),
                Stream::Series { args, .. } => args.iter().for_each(|x| self.expr(x)),
                Stream::Procedure { args, .. } => args.iter().for_each(|x| self.expr(x)),
                Stream::Union { branches, .. } => for (r, m) in branches {
                    self.rse(r);
                    m.iter().for_each(|(_, x)| self.expr(x))
                },
                Stream::Recurse { anchor, anchor_map, rec_boolean, rec_map, .. } => {
                    self.rse(anchor);
                    anchor_map.iter().chain(rec_map.iter()).for_each(|(_, x)| self.expr(x));
                    if let Some(b) = rec_boolean { self.boolean(b) }
                }
                Stream::Window { source, windows } => {
                    self.rse(source);
                    // ANY window: its rows come out in the window's sort, and
                    // ties there follow the record fields the engine's sort
                    // carries (collkey: ROW_NUMBER with no outer ORDER BY,
                    // FIRST_VALUE over tied keys) - not modelled here
                    self.row_window = true;
                    for w in windows {
                        w.partition.iter().for_each(|x| self.expr(x));
                        w.order.iter().for_each(|k| self.expr(&k.expr));
                    }
                }
            }
        }
        fn stmt(&mut self, s: &Stmt) {
            match s {
                Stmt::Begin(v) => v.iter().for_each(|x| self.stmt(x)),
                Stmt::Label(_, x) | Stmt::Send(_, x) | Stmt::Loop(_, x) => self.stmt(x),
                Stmt::For(_, r, x) => { self.rse(r); self.stmt(x) }
                Stmt::Block(a, hs) => {
                    self.stmt(a);
                    hs.iter().for_each(|(_, h)| self.stmt(h));
                }
                Stmt::Assign(e, _) => self.expr(e),
                Stmt::CallSub(_, args, _) => args.iter().for_each(|x| self.expr(x)),
                Stmt::Open(_, _, r, x) => { self.rse(r); self.stmt(x) }
                Stmt::Fetch(_, way, sets) => {
                way.iter().for_each(|w| self.expr(&w.2));
                sets.iter().for_each(|x| self.stmt(x));
            }
                Stmt::ForRange { from, to, by, body, .. } => {
                    self.expr(from);
                    self.expr(to);
                    by.iter().for_each(|x| self.expr(x));
                    self.stmt(body);
                }
                Stmt::If(b, t, e) => {
                    self.boolean(b);
                    self.stmt(t);
                    if let Some(e) = e { self.stmt(e) }
                }
                _ => {}
            }
        }
    }
    let mut w = W::default();
    w.stmt(&req.body);
    for sub in &req.subs {
        w.stmt(&sub.request.body);
    }
    let W { ctx, cmps, fields, row_window, pattern, text_coalesce, coalesces, octets, codepage_cast, collated_cast, unslotted, or_in } = w;
    let rel = |c: u8| ctx.get(&c).cloned().unwrap_or_default();
    Shape {
        text_cmps: cmps.into_iter().map(|(c, f, t)| (rel(c), f, t)).collect(),
        field_cmps: fields.into_iter().map(|((c1, f1), (c2, f2))| ((rel(c1), f1), (rel(c2), f2))).collect(),
        row_reading_window: row_window,
        non_literal_pattern: pattern,
        text_coalesce,
        coalesce_fields: coalesces.into_iter().map(|fs| fs.into_iter().map(|(c, f)| (rel(c), f)).collect()).collect(),
        octet_length: octets,
        codepage_cast,
        collated_cast,
        meets_unslotted: unslotted,
        or_in_nodes: or_in,
    }
}

/// [value_cmp], of text of OCTETS when `octets`.
fn filled_cmp(a: &Value, b: &Value, octets: bool) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (Value::Text(x), Value::Text(y)) if octets => Some(x.trim_end_matches('\0').cmp(y.trim_end_matches('\0'))),
        _ => value_cmp(a, b),
    }
}

pub fn value_cmp(a: &Value, b: &Value) -> Option<std::cmp::Ordering> {
    use Value::*;
    let num = |v: &Value| -> Option<(i128, i8)> {
        match v {
            Int(n) => Some((*n as i128, 0)),
            Scaled(raw, s) => Some((*raw as i128, *s)),
            Int128(raw, s) => Some((*raw, *s)),
            Bool(b) => Some((*b as i128, 0)),
            _ => None,
        }
    };
    match (a, b) {
        (Null, _) | (_, Null) => None,
        (Text(x), Text(y)) => {
            Some(x.trim_end_matches(' ').cmp(y.trim_end_matches(' ')))
        }
        // a temporal value against one of its own kind: days, then the
        // 1/10000 s ticks
        (Date(x), Date(y)) => Some(x.cmp(y)),
        (Time(x), Time(y)) => Some(x.cmp(y)),
        (Timestamp(xd, xt), Timestamp(yd, yt)) => Some((xd, xt).cmp(&(yd, yt))),
        // a date beside a timestamp is the midnight it begins with
        (Date(x), Timestamp(yd, yt)) => Some((x, &0).cmp(&(yd, yt))),
        (Timestamp(xd, xt), Date(y)) => Some((xd, xt).cmp(&(y, &0))),
        // WITH TIME ZONE values compare by UTC INSTANT across spellings -
        // the stored halves already are UTC, the zone riding along - while
        // a zoned value beside anything not zoned (a zoneless temporal, a
        // text, a blob beside anything at all) has no order here: it falls
        // through to INCOMPARABLE and fails the run, as a NaN does
        (TimeTz(x, _), TimeTz(y, _)) => Some(x.cmp(y)),
        (TimestampTz(xd, xt, _), TimestampTz(yd, yt, _)) => Some((xd, xt).cmp(&(yd, yt))),
        // AN APPROXIMATE OPERAND compares as a DOUBLE, an exact one
        // converted to it (the engine's rule for a mixed comparison); a NaN
        // has orders of its own (the primary-operand law, totalOrder in a
        // sort) that this executor does not model - it fails the run
        // A DECFLOAT beside a DECFLOAT or an exact value compares by VALUE
        // (ods::decfloat::cmp - 1.0 equals 1.00); a NaN is unorderable here
        // (its laws are the engine's own) and a double beside it is
        // unconverted - both fail the run
        (DecFloat16(_) | DecFloat34(_), _) | (_, DecFloat16(_) | DecFloat34(_))
            if !matches!(a, Double(_) | Float(_)) && !matches!(b, Double(_) | Float(_)) =>
        {
            use fire_crab_ods::decfloat as dfl;
            let d = |v: &Value| -> Option<dfl::Dec> {
                match v {
                    DecFloat16(x) => Some(dfl::decode_dec64(*x)),
                    DecFloat34(x) => Some(dfl::decode_dec128(*x)),
                    _ => {
                        let (r, s) = num(v)?;
                        Some(dfl::Dec::Finite { neg: r < 0, coeff: r.unsigned_abs(), exp: s as i32 })
                    }
                }
            };
            match (d(a), d(b)) {
                // a VALUE comparison for predicates, MIN/MAX and
                // grouping: cohorts equal, a NaN unorderable (the
                // engine traps - the run refuses instead). ORDER BY
                // never comes here ([null_aware_cmp] orders DECFLOAT
                // by the total law, [dfl::cmp_total]).
                (Some(x), Some(y)) if !x.is_nan() && !y.is_nan() => {
                    Some(dfl::cmp(&x, &y))
                }
                _ => {
                    INCOMPARABLE.with(|f| f.set(true));
                    None
                }
            }
        }
        (Double(_) | Float(_), _) | (_, Double(_) | Float(_)) => {
            // an exact value as its CORRECTLY ROUNDED double: one IEEE
            // division of two exactly-held operands is, while the raw fits
            // 53 bits and the scale 22 digits - outside that, unconverted
            let f = |v: &Value| -> Option<f64> {
                match v {
                    Double(d) => Some(*d),
                    Float(x) => Some(*x as f64),
                    _ => {
                        let (r, s) = num(v)?;
                        if r.unsigned_abs() >= 1u128 << 53 || s > 0 || s < -22 {
                            return None;
                        }
                        Some(r as f64 / 10f64.powi(-(s as i32)))
                    }
                }
            };
            // A FLOAT BESIDE A FLOAT OR AN EXACT VALUE compares in SINGLE
            // precision, the exact side rounded through its double (the
            // engine's, and the interpreter's single_cmp_f32: a FLOAT 0.1
            // is NOT > 0.1); a DOUBLE on either side makes it double
            let single = !matches!(a, Double(_)) && !matches!(b, Double(_));
            let (fa, fb) = match (f(a), f(b)) {
                (Some(x), Some(y)) if single => (Some(x as f32 as f64), Some(y as f32 as f64)),
                other => other,
            };
            match (fa, fb) {
                (Some(x), Some(y)) if !x.is_nan() && !y.is_nan() => x.partial_cmp(&y),
                _ => {
                    INCOMPARABLE.with(|f| f.set(true));
                    None
                }
            }
        }
        _ => {
            let (Some((ar, asc)), Some((br, bsc))) = (num(a), num(b)) else {
                INCOMPARABLE.with(|f| f.set(true));
                return None;
            };
            // align to the smaller (more negative) scale
            let scale = asc.min(bsc);
            let lift = |raw: i128, s: i8| -> i128 {
                let mut v = raw;
                for _ in 0..(s - scale) {
                    v *= 10;
                }
                v
            };
            Some(lift(ar, asc).cmp(&lift(br, bsc)))
        }
    }
}

/// Sort comparison: like [value_cmp] but total - NULLs collate FIRST
/// on an ascending key and LAST on a descending one (the engine's
/// default: NULLs sort LOW), and the direction flips the order.
/// [null_aware_cmp] under an explicit NULLS placement: the NULLs go first
/// or last whatever the direction, the values between them ordered by it.
fn placed_cmp(a: &Value, b: &Value, desc: bool, nulls: Option<bool>) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let Some(first) = nulls else {
        return null_aware_cmp(a, b, desc);
    };
    match (matches!(a, Value::Null), matches!(b, Value::Null)) {
        (true, true) => Ordering::Equal,
        (true, false) => if first { Ordering::Less } else { Ordering::Greater },
        (false, true) => if first { Ordering::Greater } else { Ordering::Less },
        (false, false) => null_aware_cmp(a, b, desc),
    }
}

fn null_aware_cmp(a: &Value, b: &Value, desc: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    // two DECFLOATs of ONE width order by the engine's SORT KEY alone
    // (class ranks and value, `decfloat::cmp_key` - descending reverses
    // those); cohorts, zeros and payloads tie here and the sort record
    // past the keys decides them (`build_tiebreak`, the engine's own
    // mechanism - an expression key's ties break by the SOURCE row's
    // bytes, which a value-folded total law would split too finely).
    // A promoted exact, or a MIXED-width pair, folds the widened
    // record in instead (it has no union bytes of its own -
    // `dec_total_cmp`). NaN is orderable here, never INCOMPARABLE; a
    // double beside one fails the run instead (the 17-digit cohort
    // renders - the interpreter's shape).
    if dec_mixed_approx(a, b) {
        INCOMPARABLE.with(|f| f.set(true));
        return Ordering::Equal;
    }
    let dec_pair = |v: &Value| dec_of(v).or_else(|| dec_promote_exact(v));
    if let (Some(x), Some(y)) = (dec_pair(a), dec_pair(b)) {
        if dec_of(a).is_some() || dec_of(b).is_some() {
            let native = matches!(
                (a, b),
                (Value::DecFloat16(_), Value::DecFloat16(_))
                    | (Value::DecFloat34(_), Value::DecFloat34(_))
            );
            if native {
                return fire_crab_ods::decfloat::cmp_key(&x, &y, desc);
            }
            return dec_total_cmp(a, &x, b, &y, desc);
        }
    }
    let o = match (matches!(a, Value::Null), matches!(b, Value::Null)) {
        (true, true) => Ordering::Equal,
        // NULLs sort LOW: first ascending, and the flip below puts
        // them last descending (probed - the engine's default)
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => value_cmp(a, b).unwrap_or(Ordering::Equal),
    };
    if desc {
        o.reverse()
    } else {
        o
    }
}

/// A decfloat Value decoded, either width; None for anything else.
fn dec_of(v: &Value) -> Option<fire_crab_ods::decfloat::Dec> {
    use fire_crab_ods::decfloat as dfl;
    match v {
        Value::DecFloat16(x) => Some(dfl::decode_dec64(*x)),
        Value::DecFloat34(x) => Some(dfl::decode_dec128(*x)),
        _ => None,
    }
}

/// Two decfloat Values by the engine's total law at NATIVE width: two
/// dec16 records compare as 8-byte records, two dec34 as 16-byte ones
/// (the sort compared those exact bytes); a mixed or promoted pair
/// widens to dec128 (the union's widening). `x`/`y` decode `xv`/`yv`.
fn dec_total_cmp(
    xv: &Value,
    x: &fire_crab_ods::decfloat::Dec,
    yv: &Value,
    y: &fire_crab_ods::decfloat::Dec,
    desc: bool,
) -> std::cmp::Ordering {
    use fire_crab_ods::decfloat as dfl;
    match (xv, yv) {
        (Value::DecFloat16(a), Value::DecFloat16(b)) => dfl::cmp_total_64(x, *a, y, *b, desc),
        (Value::DecFloat34(a), Value::DecFloat34(b)) => dfl::cmp_total_128(x, *a, y, *b, desc),
        _ => dfl::cmp_total(x, y, desc),
    }
}

/// An exact-numeric Value promoted to decimal at its own cohort (an
/// INT128 past 34 digits rounds the way the engine's conversion does);
/// None for anything else. The engine unifies exact values beside a
/// DECFLOAT this way before it compares, dedups, or computes.
fn dec_promote_exact(v: &Value) -> Option<fire_crab_ods::decfloat::Dec> {
    use fire_crab_ods::decfloat as dfl;
    use fire_crab_ods::decfloat::Dec;
    match v {
        Value::Int(n) => Some(Dec::Finite { neg: *n < 0, coeff: n.unsigned_abs() as u128, exp: 0 }),
        Value::Scaled(r, s) => {
            Some(Dec::Finite { neg: *r < 0, coeff: r.unsigned_abs() as u128, exp: *s as i32 })
        }
        Value::Int128(r, s) => match dfl::round_to_dec34(*r < 0, r.unsigned_abs(), *s as i32) {
            f @ Dec::Finite { .. } => Some(f),
            _ => None,
        },
        _ => None,
    }
}

/// Whether a double literal spells anywhere in `e`: a `blr_double`
/// literal node (an `Expr::Literal` double - a field, parameter or
/// computed value is a runtime double, not this). The CAST-to-DECFLOAT
/// arm refuses on it (the assignment fold it cannot do); every other
/// shape - including a literal under a nested CAST, a function call,
/// or a conditional's condition (all part of the assignment's source
/// on the engine) - counts. A scalar subquery's rows are another
/// assignment's scope, so the walk stops at the `Via` stream and its
/// value (an inner CAST there declines on its own when evaluated);
/// only the else - the no-row default, evaluated out here - is walked.
fn expr_has_double_literal(e: &Expr) -> bool {
    match e {
        Expr::Literal(Value::Double(_) | Value::Float(_)) => true,
        Expr::Literal(_) => false,
        Expr::Arith(_, a, b) => expr_has_double_literal(a) || expr_has_double_literal(b),
        Expr::Negate(a)
        | Expr::CaseMap(_, a)
        | Expr::StrLen(_, a)
        | Expr::Trim(_, a)
        | Expr::Cast(_, a)
        | Expr::Derived(_, a) => expr_has_double_literal(a),
        Expr::AtTz(a, z) => {
            expr_has_double_literal(a) || z.as_ref().is_some_and(|x| expr_has_double_literal(x))
        }
        Expr::GenId(_, s) => s.as_ref().is_some_and(|x| expr_has_double_literal(x)),
        Expr::Substr(a, b, c) => {
            expr_has_double_literal(a) || expr_has_double_literal(b) || expr_has_double_literal(c)
        }
        Expr::Coalesce(v) => v.iter().any(expr_has_double_literal),
        Expr::Decode(x, cs, rs) => {
            expr_has_double_literal(x) || cs.iter().any(expr_has_double_literal) || rs.iter().any(expr_has_double_literal)
        }
        Expr::ValueIf(c, a, b) => {
            bool_has_double_literal(c) || expr_has_double_literal(a) || expr_has_double_literal(b)
        }
        Expr::Via(_, _, els) => expr_has_double_literal(els),
        Expr::BoolAsValue(b) => bool_has_double_literal(b),
        Expr::Function(_, _, args) | Expr::SubFunction(_, args) | Expr::SysFn(_, args) => args.iter().any(expr_has_double_literal),
        Expr::Field(..) | Expr::Variable(_) | Expr::Parameter(..) | Expr::Fid(..) | Expr::Null | Expr::RowCount | Expr::Connection | Expr::ErrInfo(_) | Expr::Clock(..) | Expr::TriggerAction | Expr::ColumnDefault(..) => false,
    }
}

/// Whether a double literal spells anywhere in the boolean `c` (a
/// conditional's condition is part of the assignment's source too).
fn bool_has_double_literal(c: &Bool) -> bool {
    match c {
        Bool::Cmp(_, a, b) | Bool::Like(a, b) | Bool::Starting(a, b) => {
            expr_has_double_literal(a) || expr_has_double_literal(b)
        }
        Bool::And(a, b) | Bool::Or(a, b) => bool_has_double_literal(a) || bool_has_double_literal(b),
        Bool::Not(a) => bool_has_double_literal(a),
        Bool::Missing(x) => expr_has_double_literal(x),
        Bool::NoRecord(_) => false,
        Bool::InList(x, v) => expr_has_double_literal(x) || v.iter().any(expr_has_double_literal),
        Bool::Between(x, lo, hi) => {
            expr_has_double_literal(x) || expr_has_double_literal(lo) || expr_has_double_literal(hi)
        }
        // a subquery's rows are another assignment's scope
        Bool::Any(_) | Bool::UniqueRse(_) | Bool::Quantified { .. } => false,
    }
}

/// A double beside a DECFLOAT: the engine converts by the 17-digit
/// rendering (`Decimal128::set(double)`), which this parses back -
/// the only shapes the renderer emits. None when it cannot be one.
fn dec_from_double(v: &Value) -> Option<fire_crab_ods::decfloat::Dec> {
    use fire_crab_ods::decfloat::Dec;
    let x = match v {
        Value::Double(d) => *d,
        Value::Float(f) => *f as f64,
        _ => return None,
    };
    if x.is_nan() {
        return Some(Dec::quiet_nan());
    }
    if x.is_infinite() {
        return Some(Dec::Infinity { neg: x < 0.0 });
    }
    if x == 0.0 {
        // 0E-16, signed - the engine's decimal128 zero exponent
        return Some(Dec::Finite { neg: x.is_sign_negative(), coeff: 0, exp: -16 });
    }
    let t = format!("{x:.16e}");
    let (mant, ex) = t.split_once('e')?;
    let exp: i32 = ex.parse().ok()?;
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    let coeff: u128 = digits.parse().ok()?;
    // one digit before the point, sixteen after
    Some(Dec::Finite { neg, coeff, exp: exp - 16 })
}

/// A DblDec operand as an f64 (slice 69): [sf_f64] first, then the two
/// shapes the engine's MOV_get_double takes past it - a DECFLOAT by
/// its decimal value (a mixed approximate+decfloat call computes in
/// DOUBLE, P69B/C/J), an INT128-backed value gated like the other
/// exacts (P69P). NaN/Infinity pass through as f64 and die in the
/// arm's non-finite-result refuse
fn dbldec_f64(v: &Value) -> Result<f64, String> {
    if let Ok(x) = sf_f64(v) {
        return Ok(x);
    }
    match v {
        Value::DecFloat16(b) => Ok(dec_to_f64(&fire_crab_ods::decfloat::decode_dec64(*b))),
        Value::DecFloat34(b) => Ok(dec_to_f64(&fire_crab_ods::decfloat::decode_dec128(*b))),
        Value::Int128(raw, s) if raw.unsigned_abs() < 1u128 << 53 => {
            Ok(*raw as f64 / 10f64.powi(-(*s as i32)))
        }
        _ => Err("a double function over this operand unconverted".into()),
    }
}

/// A decimal as the f64 nearest its value (slice 69): the coefficient
/// scaled by the exponent, specials straight across
fn dec_to_f64(d: &fire_crab_ods::decfloat::Dec) -> f64 {
    use fire_crab_ods::decfloat::Dec;
    match *d {
        Dec::Finite { neg, coeff, exp } => {
            let m = coeff as f64 * 10f64.powi(exp);
            if neg { -m } else { m }
        }
        Dec::Infinity { neg } => {
            if neg { f64::NEG_INFINITY } else { f64::INFINITY }
        }
        Dec::Nan { .. } => f64::NAN,
    }
}

/// A DECFLOAT as the raw a scaled-exact slot answers: HALF-UP to the
/// slot's scale on the magnitude. None past i128 (the chain's own range
/// check still applies after - this is only the decimal rounding).
fn dec_to_scaled(d: &fire_crab_ods::decfloat::Dec, scale: i8) -> Option<i128> {
    use fire_crab_ods::decfloat::Dec;
    let Dec::Finite { neg, coeff, exp } = d else { return None };
    let shift = *exp as i64 - scale as i64;
    let mag: u128 = if shift >= 0 {
        coeff.checked_mul(10u128.checked_pow(shift as u32)?)?
    } else {
        let div = 10u128.checked_pow((-shift) as u32)?;
        let (q, r) = (coeff / div, coeff % div);
        if r.checked_mul(2)? >= div {
            q.checked_add(1)?
        } else {
            q
        }
    };
    if *neg {
        if mag == i128::MAX as u128 + 1 {
            Some(i128::MIN)
        } else {
            i128::try_from(mag).ok().and_then(|m| m.checked_neg())
        }
    } else {
        i128::try_from(mag).ok()
    }
}

/// A DECFLOAT moved into a non-DECFLOAT slot: the slot kind's own
/// value (an integer at the slot's scale, a double, the rendered text).
/// Whatever has no form there refuses (boolean, temporal, blob - and a
/// NaN, an Infinity, or a value past the kind).
fn dec_to_slot_value(
    d: &fire_crab_ods::decfloat::Dec,
    slot: Option<&MsgSlot>,
) -> Result<Value, String> {
    let Some(slot) = slot else {
        return Err("a DECFLOAT assignment unconverted".into());
    };
    match slot.dtype {
        // exact slots take the raw at their own scale (the chain
        // rescales - a no-op - and range-checks it past this)
        blr::DT_SHORT | blr::DT_LONG | blr::DT_INT64 | blr::DT_INT128 => dec_to_scaled(d, slot.scale)
            .map(|r| Value::Int128(r, slot.scale))
            .ok_or("a DECFLOAT assignment unconverted".into()),
        blr::DT_DOUBLE => dec_to_double(d),
        blr::DT_FLOAT => match dec_to_double(d)? {
            Value::Double(f) => Ok(Value::Float(f as f32)),
            v => Ok(v),
        },
        blr::DT_TEXT | blr::DT_TEXT2 | blr::DT_VARYING | blr::DT_VARYING2 => {
            Ok(Value::Text(fire_crab_ods::decfloat::to_string(d)))
        }
        _ => Err("a DECFLOAT assignment unconverted".into()),
    }
}

/// A DECFLOAT as the double a CAST answers: through the canonical
/// string (correctly rounded). A NaN, an Infinity, or a finite past
/// range refuses (the interpreter raises 22000 / 22003).
fn dec_to_double(d: &fire_crab_ods::decfloat::Dec) -> Result<Value, String> {
    use fire_crab_ods::decfloat as dfl;
    if d.is_nan() {
        return Err("cast of NaN to double unconverted".into());
    }
    if matches!(d, dfl::Dec::Infinity { .. }) {
        return Err("cast of Infinity to double unconverted".into());
    }
    let f: f64 = dfl::to_string(d)
        .parse()
        .map_err(|_| "cast of a DECFLOAT to double unconverted".to_string())?;
    if !f.is_finite() {
        return Err("cast of a DECFLOAT to double unconverted".into());
    }
    Ok(Value::Double(f))
}

/// A CAST to DECFLOAT (wide = 34, else 16) from anything the engine
/// takes: a DECFLOAT, an exact numeric, a double, text. Whatever does
/// not convert refuses to the interpreter (22018, 22003, the clamped
/// underflow - all its shapes).
fn dec_cast_target(v: &Value, wide: bool) -> Result<Value, String> {
    use fire_crab_ods::decfloat as dfl;
    use fire_crab_ods::decfloat::Dec;
    let d = match v {
        Value::DecFloat16(x) => dfl::decode_dec64(*x),
        Value::DecFloat34(x) => dfl::decode_dec128(*x),
        Value::Text(t) => {
            dfl::parse(t).ok_or("cast of text to DECFLOAT unconverted".to_string())?
        }
        other => dec_promote_exact(other)
            .or_else(|| dec_from_double(other))
            .ok_or("cast to DECFLOAT unconverted for this value".to_string())?,
    };
    if wide {
        Ok(Value::DecFloat34(dfl::dec_to_bits(&d)))
    } else {
        match &d {
            Dec::Finite { neg, coeff, exp } => match dfl::fit_dec64(*neg, *coeff, *exp) {
                Some(bits) => Ok(Value::DecFloat16(bits)),
                None => Err("cast to DECFLOAT(16) unconverted".into()),
            },
            // specials narrow by the form (a payload keeps its low 15)
            _ => Ok(Value::DecFloat16(dfl::dec_to_dec64_bits(&d))),
        }
    }
}

/// TRUE for a DECFLOAT beside a DOUBLE/FLOAT: the engine moves the
/// double into decimal (whose 17-digit cohort renders), which this
/// executor declines - the interpreter coerces the union branch.
fn dec_mixed_approx(a: &Value, b: &Value) -> bool {
    let approx = |v: &Value| matches!(v, Value::Double(_) | Value::Float(_));
    (dec_of(a).is_some() && approx(b)) || (approx(a) && dec_of(b).is_some())
}

/// Decimal arithmetic for [Expr::Arith] with a DECFLOAT aboard: the
/// other side promotes (an exact one at its cohort, a double by the
/// 17-digit conversion); the result is DECFLOAT(34) unless both sides
/// are DECFLOAT(16) (a double widens - probed). An error situation -
/// a zero divisor, an overflow, a fresh or signaling NaN - refuses to
/// the interpreter, which raises the engine's error; a quiet NaN
/// propagates as the answer.
fn dec_arith(verb: u8, lv: &Value, rv: &Value) -> Result<Value, String> {
    use fire_crab_ods::decfloat as dfl;
    use fire_crab_ods::decfloat::Dec;
    // AN EXACT SIDE WIDENS TOO (`DECFLOAT(16) / 3` is 34 digits, measured):
    // counted as narrow, it had every such result rounded to 16
    let wide = !matches!((lv, rv), (Value::DecFloat16(_), Value::DecFloat16(_)));
    let cvt = |v: &Value| -> Result<Dec, String> {
        dec_of(v)
            .or_else(|| dec_promote_exact(v))
            .or_else(|| dec_from_double(v))
            .ok_or_else(|| "decimal arithmetic over this operand unconverted".to_string())
    };
    let a = cvt(lv)?;
    let b = cvt(rv)?;
    if a.is_signaling_nan() || b.is_signaling_nan() {
        return Err("decimal arithmetic over a signaling NaN unconverted".into());
    }
    let fin = |x: &Dec| matches!(x, Dec::Finite { .. });
    if verb == blr::DIVIDE && matches!(b, Dec::Finite { coeff: 0, .. }) {
        // the interpreter raises 22012 (or 22000 for 0/0)
        return Err("a decimal division by zero unconverted".into());
    }
    let r = match verb {
        blr::ADD => dfl::add(&a, &b),
        blr::SUBTRACT => dfl::sub(&a, &b),
        blr::MULTIPLY => dfl::mul(&a, &b),
        blr::DIVIDE => dfl::div(&a, &b),
        _ => return Err("a decimal verb unconverted".into()),
    };
    if r.is_nan() && !a.is_nan() && !b.is_nan() {
        return Err("a decimal invalid operation unconverted".into());
    }
    if matches!(r, Dec::Infinity { .. }) && fin(&a) && fin(&b) {
        return Err("a decimal overflow unconverted".into());
    }
    if wide {
        Ok(Value::DecFloat34(dfl::dec_to_bits(&r)))
    } else {
        // both sides DECFLOAT(16): fit to 16 (an unrepresentable
        // quotient refuses - the interpreter raises 22003)
        match &r {
            // the engine keeps 34 digits until the value is STORED or sent,
            // and what reads this one next is not known here: a result that
            // would lose digits is the interpreter's
            Dec::Finite { coeff, .. } if *coeff >= 10u128.pow(16) => {
                Err("a DECFLOAT(16) result past its digits unconverted".into())
            }
            Dec::Finite { neg, coeff, exp } => match dfl::fit_dec64(*neg, *coeff, *exp) {
                Some(bits) => Ok(Value::DecFloat16(bits)),
                None => Err("a DECFLOAT(16) result unconverted".into()),
            },
            Dec::Infinity { .. } => Err("a DECFLOAT(16) overflow unconverted".into()),
            Dec::Nan { .. } => Ok(Value::DecFloat16(dfl::dec_to_dec64_bits(&r))),
        }
    }
}

/// DISTINCT's row equality with a DECFLOAT in the keys: every column
/// equal, a DECFLOAT pair by the dedup law ([dfl::dedup_eq]), the rest
/// by [group_eq].
fn distinct_keys_eq(a: &[Value], b: &[Value]) -> bool {
    use fire_crab_ods::decfloat as dfl;
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(x, y)| match (dec_of(x), dec_of(y)) {
            (Some(dx), Some(dy)) => dfl::dedup_eq(&dx, &dy),
            _ => group_eq(x, y),
        })
}

/// Fold one value into a decimal SUM / AVG accumulator: a DECFLOAT
/// as is, an exact numeric at its own cohort (a double beside either
/// refuses - the engine's mixed promotion is unconverted here). The
/// first value folds as `0 + d`, exactly as the interpreter does. A
/// signaling NaN, a fresh NaN (+Inf meeting -Inf), or an overflow to
/// Infinity refuses to the interpreter, which raises the engine's
/// error; a quiet NaN propagates as the answer.
fn sumdec_step(
    acc: &mut Option<fire_crab_ods::decfloat::Dec>,
    wide: &mut bool,
    v: &Value,
) -> Result<(), String> {
    use fire_crab_ods::decfloat as dfl;
    use fire_crab_ods::decfloat::Dec;
    if matches!(v, Value::DecFloat34(_)) {
        *wide = true;
    }
    // an exact row promotes as the engine's conversion does: rounded
    // to 34 digits where it does not fit (an INT128 past them)
    let d = match v {
        Value::DecFloat16(x) => dfl::decode_dec64(*x),
        Value::DecFloat34(x) => dfl::decode_dec128(*x),
        Value::Int(n) => Dec::Finite { neg: *n < 0, coeff: n.unsigned_abs() as u128, exp: 0 },
        Value::Scaled(r, s) => Dec::Finite {
            neg: *r < 0,
            coeff: r.unsigned_abs() as u128,
            exp: *s as i32,
        },
        Value::Int128(r, s) => {
            let (neg, coeff) = (*r < 0, r.unsigned_abs());
            match dfl::round_to_dec34(neg, coeff, *s as i32) {
                f @ Dec::Finite { .. } => f,
                _ => return Err("SUM / AVG over an undecimal operand unconverted".into()),
            }
        }
        _ => return Err("SUM / AVG over a mixed decimal operand unconverted".into()),
    };
    if d.is_signaling_nan() {
        return Err("SUM / AVG over a signaling NaN unconverted".into());
    }
    let acc0 = acc.clone();
    let next = match acc0 {
        None => dfl::add(&Dec::Finite { neg: false, coeff: 0, exp: 0 }, &d),
        Some(ref a) => dfl::add(a, &d),
    };
    let fin = |x: &Dec| matches!(x, Dec::Finite { .. });
    if matches!(next, Dec::Infinity { .. })
        && fin(&d)
        && acc0.as_ref().map_or(true, fin)
    {
        return Err("a decimal SUM overflow unconverted".into());
    }
    if next.is_nan() && !d.is_nan() && !acc0.as_ref().is_some_and(|a| a.is_nan()) {
        return Err("a decimal SUM invalid operation unconverted".into());
    }
    *acc = Some(next);
    Ok(())
}

/// TRUE when the candidate DISTINCT row's representative beats the
/// kept one: the first DECFLOAT column that distinguishes them,
/// total-greatest wins ([dfl::cmp_total] ascending) - an exact value
/// beside one promotes to its cohort first, the engine's unification.
fn distinct_row_greater(cand: &[Value], kept: &[Value]) -> bool {
    let dec_pair = |v: &Value| dec_of(v).or_else(|| dec_promote_exact(v));
    for (x, y) in cand.iter().zip(kept.iter()) {
        if let (Some(dx), Some(dy)) = (dec_pair(x), dec_pair(y)) {
            if dec_of(x).is_some() || dec_of(y).is_some() {
                match dec_total_cmp(x, &dx, y, &dy, false) {
                    std::cmp::Ordering::Greater => return true,
                    std::cmp::Ordering::Less => return false,
                    std::cmp::Ordering::Equal => {}
                }
            }
        }
    }
    false
}

/// One column of the first committed primary row of a system relation
/// whose `keys` columns all equal the given (blank-trimmed) texts.
fn catalog_lookup(
    file: &fire_crab_ods::Image,
    page_size: usize,
    relation: &str,
    keys: &[(&str, &str)],
    want: &str,
) -> Option<Value> {
    // asked once per ROW by a keyed scan (a computed column's source):
    // the memo answers until a page the walk read is rewritten
    let mut arg = format!("{relation}\u{1f}{want}");
    for (c, v) in keys {
        arg.push('\u{1f}');
        arg.push_str(c);
        arg.push('\u{1e}');
        arg.push_str(v);
    }
    fire_crab_ods::memo::memo(file, "exe::catalog_lookup", &arg, || {
        catalog_lookup_read(file, page_size, relation, keys, want)
    })
}

fn catalog_lookup_read(
    file: &fire_crab_ods::Image,
    page_size: usize,
    relation: &str,
    keys: &[(&str, &str)],
    want: &str,
) -> Option<Value> {
    catalog_read(file, page_size, relation, keys, &[want], true)?.pop()?.pop()
}

/// [catalog_lookup] of every such row, several columns of each.
fn catalog_rows(file: &fire_crab_ods::Image, page_size: usize, relation: &str, keys: &[(&str, &str)], want: &[&str]) -> Vec<Vec<Value>> {
    catalog_read(file, page_size, relation, keys, want, false).unwrap_or_default()
}

fn catalog_read(
    file: &fire_crab_ods::Image,
    page_size: usize,
    relation: &str,
    keys: &[(&str, &str)],
    want: &[&str],
    one: bool,
) -> Option<Vec<Vec<Value>>> {
    let rel = resolve_relation(file, page_size, relation)?;
    let formats = system_relation_formats(file, page_size, relation)?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n)?;
    let cols = relation_columns(file, page_size, relation);
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let key_f: Vec<(usize, &str)> =
        keys.iter().map(|(c, v)| fid(c).map(|f| (f, *v))).collect::<Option<_>>()?;
    let want_f: Vec<usize> = want.iter().map(|w| fid(w)).collect::<Option<_>>()?;
    let mut out = Vec::new();
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let hit = key_f.iter().all(|(f, v)| {
                matches!(values.get(*f), Some(Value::Text(t)) if t.trim_end() == *v)
            });
            if hit {
                out.push(want_f.iter().map(|f| values.get(*f).cloned().unwrap_or(Value::Null)).collect());
                if one {
                    return Some(out);
                }
            }
        }
    }
    Some(out)
}

/// The stored `RDB$COMPUTED_BLR` of a COMPUTED BY column: the column's
/// RDB$RELATION_FIELDS row names its RDB$FIELD_SOURCE domain, whose
/// RDB$FIELDS row holds the expression. None for a stored column.
pub fn computed_field_blr(
    file: &fire_crab_ods::Image,
    page_size: usize,
    relation: &str,
    field: &str,
) -> Option<Vec<u8>> {
    fire_crab_ods::memo::memo(file, "exe::computed_field_blr", &format!("{relation}\u{1f}{field}"), || {
        computed_field_blr_read(file, page_size, relation, field)
    })
}

fn computed_field_blr_read(file: &fire_crab_ods::Image, page_size: usize, relation: &str, field: &str) -> Option<Vec<u8>> {
    let source = match catalog_lookup(
        file,
        page_size,
        "RDB$RELATION_FIELDS",
        &[("RDB$RELATION_NAME", relation), ("RDB$FIELD_NAME", field)],
        "RDB$FIELD_SOURCE",
    )? {
        Value::Text(t) => t.trim_end().to_string(),
        _ => return None,
    };
    match catalog_lookup(
        file,
        page_size,
        "RDB$FIELDS",
        &[("RDB$FIELD_NAME", &source)],
        "RDB$COMPUTED_BLR",
    )? {
        Value::Blob(brel, brec) => read_blob_content(file, page_size, brel, brec),
        _ => None,
    }
}

/// The catalog read: RDB$PROCEDURES' committed primary row named
/// `name`, its RDB$PROCEDURE_BLR blob. A DOTTED name is a packaged
/// procedure (PKG.P, or SCHEMA.PKG.P); a bare one matches only a row of
/// no package, so neither takes the other's body.
pub fn procedure_blr(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<Vec<u8>, String> {
    let parts: Vec<&str> = name.split('.').collect();
    let (want_schema, want_pkg, member) = match parts.as_slice() {
        [n] => (None, None, *n),
        [p, n] => (None, Some(*p), *n),
        [sc, p, n] => (Some(*sc), Some(*p), *n),
        _ => return Err(format!("procedure {} not found", name)),
    };
    let rel = resolve_relation(file, page_size, "RDB$PROCEDURES")
        .ok_or("no RDB$PROCEDURES relation")?;
    let formats = system_relation_formats(file, page_size, "RDB$PROCEDURES")
        .ok_or("no RDB$PROCEDURES format")?;
    let (_, descs) = formats
        .iter()
        .max_by_key(|(n, _)| *n)
        .ok_or("empty format list")?;
    let cols = relation_columns(file, page_size, "RDB$PROCEDURES");
    let fid = |n: &str| {
        cols.iter()
            .find(|c| c.name == n)
            .map(|c| c.field_id as usize)
    };
    let name_f = fid("RDB$PROCEDURE_NAME").ok_or("no RDB$PROCEDURE_NAME column")?;
    let blr_f = fid("RDB$PROCEDURE_BLR").ok_or("no RDB$PROCEDURE_BLR column")?;
    let pkg_f = fid("RDB$PACKAGE_NAME");
    let schema_f = fid("RDB$SCHEMA_NAME");
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let Some(Value::Text(t)) = values.get(name_f) else {
                continue;
            };
            if t.trim_end() != member {
                continue;
            }
            let text = |f: Option<usize>| match f.and_then(|i| values.get(i)) {
                Some(Value::Text(t)) => Some(t.trim_end()),
                _ => None,
            };
            if text(pkg_f) != want_pkg {
                continue;
            }
            // (a package is looked for along the search path)
            if want_pkg.is_some()
                && !text(schema_f).is_some_and(|s| want_schema.map_or(s == "PUBLIC" || s == "SYSTEM", |w| s.eq_ignore_ascii_case(w)))
            {
                continue;
            }
            return match values.get(blr_f) {
                Some(Value::Blob(brel, brec)) => {
                    read_blob_content(file, page_size, *brel, *brec)
                        .ok_or_else(|| "cannot read the BLR blob".into())
                }
                _ => Err(format!("procedure {} has no BLR", name)),
            };
        }
    }
    Err(format!("procedure {} not found", name))
}

/// The stored `RDB$FUNCTION_BLR` of a PLAIN function - the mirror of
/// [procedure_blr]. A packaged member's dotted name never matches the
/// bare stored name, and a package-tagged row is skipped, so packaged
/// functions fall to the source interpreter (their bodies may call
/// siblings via blr_function2, which this executor does not run).
pub fn function_blr(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<Vec<u8>, String> {
    function_row(file, page_size, name).map(|r| r.0)
}

/// ...and whether it is DETERMINISTIC.
fn function_row(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<(Vec<u8>, bool), String> {
    // A DOTTED name is a PACKAGED member (PKG.F, or SCHEMA.PKG.F); a bare
    // name (or PUBLIC.F) is a plain function. A bare name matches only a
    // row with NO package (so a plain call never grabs a packaged member's
    // BLR); a dotted name matches the row with that package.
    let parts: Vec<&str> = name.split('.').collect();
    let (want_pkg, mname): (Option<&str>, &str) = match parts.as_slice() {
        [n] => (None, *n),
        [p, n] if p.eq_ignore_ascii_case("PUBLIC") => (None, *n),
        [p, n] => (Some(*p), *n),
        [_sc, p, n] => (Some(*p), *n),
        _ => return Err(format!("function {} not found", name)),
    };
    let rel = resolve_relation(file, page_size, "RDB$FUNCTIONS")
        .ok_or("no RDB$FUNCTIONS relation")?;
    let formats = system_relation_formats(file, page_size, "RDB$FUNCTIONS")
        .ok_or("no RDB$FUNCTIONS format")?;
    let (_, descs) = formats
        .iter()
        .max_by_key(|(n, _)| *n)
        .ok_or("empty format list")?;
    let cols = relation_columns(file, page_size, "RDB$FUNCTIONS");
    let fid = |n: &str| {
        cols.iter()
            .find(|c| c.name == n)
            .map(|c| c.field_id as usize)
    };
    let name_f = fid("RDB$FUNCTION_NAME").ok_or("no RDB$FUNCTION_NAME column")?;
    let blr_f = fid("RDB$FUNCTION_BLR").ok_or("no RDB$FUNCTION_BLR column")?;
    let pkg_f = fid("RDB$PACKAGE_NAME");
    let once_f = fid("RDB$DETERMINISTIC_FLAG");
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let Some(Value::Text(t)) = values.get(name_f) else {
                continue;
            };
            if t.trim_end() != mname {
                continue;
            }
            let row_pkg = pkg_f.and_then(|i| values.get(i));
            let pkg_ok = match want_pkg {
                None => !matches!(row_pkg, Some(Value::Text(_))),
                Some(p) => {
                    matches!(row_pkg, Some(Value::Text(rp)) if rp.trim_end() == p)
                }
            };
            if !pkg_ok {
                continue;
            }
            let once = matches!(once_f.and_then(|i| values.get(i)), Some(Value::Int(n)) if *n != 0);
            return match values.get(blr_f) {
                Some(Value::Blob(brel, brec)) => {
                    read_blob_content(file, page_size, *brel, *brec)
                        .map(|blr| (blr, once))
                        .ok_or_else(|| "cannot read the BLR blob".into())
                }
                _ => Err(format!("function {} has no BLR", name)),
            };
        }
    }
    Err(format!("function {} not found", name))
}

/// The relations a stored function reads, with all it calls, where its value
/// hangs on them and its arguments alone: it writes nothing, draws from no
/// generator, and asks for nothing that answers anew (RAND, a context
/// variable). Called again with the same arguments, while they stay as they
/// are, it answers the same.
pub fn steady_function(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Option<std::rc::Rc<Vec<u16>>> {
    steady_routine(file, page_size, &Callee::Function(name.to_string()))
}

fn steady_routine(file: &fire_crab_ods::Image, page_size: usize, callee: &Callee) -> Option<std::rc::Rc<Vec<u16>>> {
    fn walk(file: &fire_crab_ods::Image, ps: usize, callee: &Callee, seen: &mut Vec<Callee>, reads: &mut Vec<u16>) -> Option<()> {
        if seen.contains(callee) {
            return Some(());
        }
        seen.push(callee.clone());
        let (procedure, name) = match callee {
            Callee::Nested(_) => return None,
            Callee::Function(n) => (false, n),
            Callee::Procedure(n) => (true, n),
        };
        let called = called_routine(file, ps, procedure, name).ok()?;
        let up = called.text.to_ascii_uppercase();
        const ANEW: [&str; 10] = ["CALLSUB(", "SUBFUNCTION(", "SYSFN(\"RAND", "UUID", "CONTEXT\"", "\"NOW", "GENID", "RDB$", "MON$", "SEC$"];
        if called.routine.request.writes || !called.routine.request.subs.is_empty() || ANEW.iter().any(|w| up.contains(w)) {
            return None;
        }
        for t in &called.reads {
            let rel = resolve_relation(file, ps, t)?;
            if !reads.contains(&rel) {
                reads.push(rel);
            }
        }
        calls_in(&called.text).iter().try_for_each(|c| walk(file, ps, c, seen, reads))
    }
    let (kind, name) = match callee {
        Callee::Procedure(n) => ("exe::steady_rows", n),
        Callee::Function(n) | Callee::Nested(n) => ("exe::steady", n),
    };
    fire_crab_ods::memo::memo(file, kind, name, || {
        let mut reads = Vec::new();
        walk(file, page_size, callee, &mut Vec::new(), &mut reads).map(|_| std::rc::Rc::new(reads))
    })
}

/// How many values of functions are kept at a time.
pub const KEPT_VALUES: usize = 20_000;

thread_local! {
    /// the procedures being read by [called_routine]
    static MET: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The outputs of a procedure whose rows a request reads - one this executor
/// can run, or one that reads its own.
fn procedure_outputs(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<Vec<String>, String> {
    if MET.with(|m| m.borrow().iter().any(|n| n == name)) {
        let params = procedure_params(file, page_size, name)?;
        return Ok(params.into_iter().filter(|p| p.output).map(|p| p.name).collect());
    }
    called_routine(file, page_size, true, name).map(|c| c.columns.clone())
}

/// A stored function as [Exec::call_stored] runs it, or a procedure as
/// [Exec::rows_of_procedure] does; read once.
fn called_routine(file: &fire_crab_ods::Image, page_size: usize, procedure: bool, name: &str) -> Result<std::rc::Rc<Called>, String> {
    match procedure {
        true => fire_crab_ods::memo::memo(file, "exe::rows_called", name, || {
            MET.with(|m| m.borrow_mut().push(name.to_string()));
            let called = called_procedure(file, page_size, name);
            MET.with(|m| m.borrow_mut().pop());
            called
        }),
        false => fire_crab_ods::memo::memo(file, "exe::called", name, || called_function(file, page_size, name)),
    }
}

/// See [Called]. An error: one this executor leaves to the source interpreter.
fn called_procedure(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<std::rc::Rc<Called>, String> {
    let request = parse(&procedure_blr(file, page_size, name)?)?;
    let params = procedure_params(file, page_size, name)?;
    if request.writes || !request.calls.is_empty() || !request.subs.is_empty() || params.iter().any(|p| p.held) {
        return Err(format!("{name}: a procedure read that is the source interpreter's - unconverted"));
    }
    let (package, member) = name.rsplit_once('.').map_or((None, name), |(p, m)| (Some(p), m));
    let of_name = catalog_rows(file, page_size, "RDB$PROCEDURES", &[("RDB$PROCEDURE_NAME", member)], &["RDB$PACKAGE_NAME", "RDB$PROCEDURE_TYPE"]);
    let same = |v: &Value| match v {
        Value::Text(t) => Some(t.trim_end()) == package,
        _ => package.is_none(),
    };
    // (prc_executable: it holds no SUSPEND, and the engine says so)
    if of_name.iter().any(|r| same(&r[0]) && matches!(r[1], Value::Int(2))) {
        return Err(format!("{name}: a procedure that is not selectable - unconverted"));
    }
    let request = settled(file, page_size, request)?;
    let texts = views::relations_read(&request.body);
    // (rows of an attachment's own, or worked out by the server)
    let kind = |t: &String| catalog_rows(file, page_size, "RDB$RELATIONS", &[("RDB$RELATION_NAME", t)], &["RDB$RELATION_TYPE"]);
    if texts.iter().any(|t| kind(t).iter().any(|r| matches!(r[0], Value::Int(k) if k > 1))) {
        return Err("a procedure read over a temporary or a virtual table - unconverted".into());
    }
    if texts.iter().any(|t| odd_text(file, page_size, t)) {
        return Err("a procedure read over text of another set or collation - unconverted".into());
    }
    let out = request.messages.iter().find(|(n, _)| *n == 1).map(|(_, s)| &s[..]).unwrap_or(&[]);
    let columns: Vec<String> = params.iter().filter(|p| p.output).map(|p| p.name.clone()).collect();
    if columns.is_empty() || out.len() != columns.len() * 2 + 1 {
        return Err(format!("{name}: a procedure read without outputs - unconverted"));
    }
    let of_blob = |s: &MsgSlot| msgslot_desc(s).dtype == fire_crab_ods::format::dtype::BLOB;
    if request.messages.iter().any(|(_, s)| s.iter().any(of_blob)) {
        return Err(format!("{name}: a procedure read with a BLOB - unconverted"));
    }
    let descs = std::sync::Arc::new(out.chunks_exact(2).map(|s| msgslot_desc(&s[0])).collect());
    let mut defaults = Vec::new();
    for p in params.iter().filter(|p| !p.output) {
        defaults.push(p.default.as_ref().map(|blr| parse_default_expr(blr)).transpose()?);
    }
    let routine = SubRoutine { name: format!("{IN_STORED}{name}"), function: false, request, defaults };
    let text = format!("{:?}", routine.request.body);
    Ok(std::rc::Rc::new(Called { routine, deterministic: false, text, reads: texts, columns, descs }))
}

/// A parameter of a stored procedure, in the order of its declaration, the
/// inputs first.
struct ProcParameter {
    name: String,
    output: bool,
    default: Option<Vec<u8>>,
    /// NOT NULL, of a domain with a CHECK, or of a collation of its own
    held: bool,
}

fn procedure_params(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<Vec<ProcParameter>, String> {
    let (package, member) = match name.rsplit_once('.') {
        Some((p, n)) => (p.rsplit('.').next().filter(|p| *p != "PUBLIC"), n),
        None => (None, name),
    };
    let text = |v: &Value| match v {
        Value::Text(t) => t.trim_end().to_string(),
        _ => String::new(),
    };
    let set = |v: &Value| !matches!(v, Value::Null | Value::Int(0));
    let asked = ["RDB$PACKAGE_NAME", "RDB$PARAMETER_NAME", "RDB$PARAMETER_TYPE", "RDB$PARAMETER_NUMBER", "RDB$DEFAULT_VALUE", "RDB$NULL_FLAG", "RDB$COLLATION_ID", "RDB$FIELD_SOURCE"];
    let mut out: Vec<(bool, i64, ProcParameter)> = Vec::new();
    for v in catalog_rows(file, page_size, "RDB$PROCEDURE_PARAMETERS", &[("RDB$PROCEDURE_NAME", member)], &asked) {
        if text(&v[0]) != package.unwrap_or_default() {
            continue;
        }
        let at = if let Value::Int(n) = v[3] { n } else { 0 };
        let default = match &v[4] {
            Value::Blob(rel, rec) => read_blob_content(file, page_size, *rel, *rec),
            _ => None,
        };
        let mut held = set(&v[5]) || set(&v[6]);
        let domain = text(&v[7]);
        if !domain.starts_with("RDB$") {
            let rules = ["RDB$NULL_FLAG", "RDB$VALIDATION_BLR", "RDB$DEFAULT_VALUE", "RDB$COLLATION_ID"];
            held |= catalog_rows(file, page_size, "RDB$FIELDS", &[("RDB$FIELD_NAME", &domain)], &rules).iter().flatten().any(set);
        }
        let output = matches!(v[2], Value::Int(1));
        out.push((output, at, ProcParameter { name: text(&v[1]), output, default, held }));
    }
    out.sort_by_key(|p| (p.0, p.1));
    Ok(out.into_iter().map(|p| p.2).collect())
}

/// Has the relation a text column of another set, or a collation compared by
/// more than its bytes?
fn odd_text(file: &fire_crab_ods::Image, page_size: usize, table: &str) -> bool {
    use fire_crab_ods::format::dtype::{TEXT, VARYING};
    resolve_relation(file, page_size, table).is_none_or(|rel| {
        relation_or_system_formats(file, page_size, rel, table)
            .iter()
            .any(|(_, descs)| descs.iter().any(|d| matches!(d.dtype, TEXT | VARYING) && !matches!(d.sub_type, 0 | 2..=4)))
    })
}

/// A stored body's request with its views replaced by what they are, and the
/// columns of the procedures it reads found.
fn settled(file: &fire_crab_ods::Image, page_size: usize, mut request: Request) -> Result<Request, String> {
    let views = views::view_names(file, page_size);
    if !views.is_empty() && views::reads_one_of(&mut request, &views) {
        let behind = views::expand_views(file, page_size, &mut request)?;
        if behind.foreign_text || behind.tables.iter().any(|t| odd_text(file, page_size, t)) {
            return Err("a function over a view with text of another set or collation - unconverted".into());
        }
    }
    views::place_procedures(file, page_size, &mut request)?;
    if request.uses_generators {
        // (the caller may keep no generators)
        return Err("nested function uses a generator".into());
    }
    Ok(request)
}

fn called_function(file: &fire_crab_ods::Image, page_size: usize, name: &str) -> Result<std::rc::Rc<Called>, String> {
    let (blr, deterministic) = function_row(file, page_size, name)?;
    let request = settled(file, page_size, parse(&blr)?)?;
    let mut defaults = Vec::new();
    for d in function_arg_defaults(file, page_size, name)? {
        defaults.push(d.map(|blr| parse_default_expr(&blr)).transpose()?);
    }
    let routine = SubRoutine { name: format!("{IN_STORED}{name}"), function: true, request, defaults };
    let (text, reads) = (format!("{:?}", routine.request.body), views::relations_read(&routine.request.body));
    Ok(std::rc::Rc::new(Called { routine, deterministic, text, reads, columns: Vec::new(), descs: Default::default() }))
}

/// Whether an argument's value is the same throughout a request.
fn is_constant(e: &Expr) -> bool {
    match e {
        Expr::Literal(_) | Expr::Null | Expr::Parameter(..) => true,
        Expr::Cast(_, a) | Expr::Negate(a) => is_constant(a),
        Expr::Arith(_, a, b) => is_constant(a) && is_constant(b),
        _ => false,
    }
}

/// The stored parameter DEFAULTs of a FUNCTION, one entry per INPUT
/// argument in position order (the RETURN, position 0, is skipped): the
/// raw `RDB$DEFAULT_VALUE` BLR when the argument has a default, `None`
/// when it does not. A body call that omits a defaulted trailing argument
/// stores only the arguments it passed (the engine emits `blr_function`
/// with that count and resolves the rest from here at run time), so the
/// executor fills the tail from this list. Name resolution mirrors
/// `function_blr` (a bare / PUBLIC name is the plain function; a dotted
/// name is the packaged member).
pub fn function_arg_defaults(
    file: &fire_crab_ods::Image,
    page_size: usize,
    name: &str,
) -> Result<Vec<Option<Vec<u8>>>, String> {
    let parts: Vec<&str> = name.split('.').collect();
    let (want_pkg, mname): (Option<&str>, &str) = match parts.as_slice() {
        [n] => (None, *n),
        [p, n] if p.eq_ignore_ascii_case("PUBLIC") => (None, *n),
        [p, n] => (Some(*p), *n),
        [_sc, p, n] => (Some(*p), *n),
        _ => return Err(format!("function {} not found", name)),
    };
    let rel = resolve_relation(file, page_size, "RDB$FUNCTION_ARGUMENTS")
        .ok_or("no RDB$FUNCTION_ARGUMENTS relation")?;
    let formats = system_relation_formats(file, page_size, "RDB$FUNCTION_ARGUMENTS")
        .ok_or("no RDB$FUNCTION_ARGUMENTS format")?;
    let (_, descs) = formats.iter().max_by_key(|(n, _)| *n).ok_or("empty format list")?;
    let cols = relation_columns(file, page_size, "RDB$FUNCTION_ARGUMENTS");
    let fid = |n: &str| cols.iter().find(|c| c.name == n).map(|c| c.field_id as usize);
    let name_f = fid("RDB$FUNCTION_NAME").ok_or("no RDB$FUNCTION_NAME column")?;
    let pos_f = fid("RDB$ARGUMENT_POSITION").ok_or("no RDB$ARGUMENT_POSITION column")?;
    let dv_f = fid("RDB$DEFAULT_VALUE").ok_or("no RDB$DEFAULT_VALUE column")?;
    let pkg_f = fid("RDB$PACKAGE_NAME");
    // collect (position, default-blr) for every INPUT row of this function
    let mut rows: Vec<(i64, Option<Vec<u8>>)> = Vec::new();
    let tips = fire_crab_ods::tra::TipChain::read(file, page_size);
    for dp_no in relation_data_pages(file, page_size, rel) {
        let Some(dp) = fire_crab_ods::page_at(file, page_size, dp_no).and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            let Some(image) = fire_crab_ods::data::catalog_image(file, page_size, &r, tips.as_ref()) else { continue };
            let values = fire_crab_ods::names::guard_row(decode_record(&image, descs), descs);
            let Some(Value::Text(t)) = values.get(name_f) else { continue };
            if t.trim_end() != mname {
                continue;
            }
            let row_pkg = pkg_f.and_then(|i| values.get(i));
            let pkg_ok = match want_pkg {
                None => !matches!(row_pkg, Some(Value::Text(_))),
                Some(p) => matches!(row_pkg, Some(Value::Text(rp)) if rp.trim_end() == p),
            };
            if !pkg_ok {
                continue;
            }
            let pos = match values.get(pos_f) {
                Some(Value::Int(p)) => *p,
                _ => continue,
            };
            if pos < 1 {
                continue; // position 0 is the RETURN value, not an input
            }
            let dflt = match values.get(dv_f) {
                Some(Value::Blob(brel, brec)) => read_blob_content(file, page_size, *brel, *brec),
                _ => None,
            };
            rows.push((pos, dflt));
        }
    }
    rows.sort_by_key(|(p, _)| *p);
    Ok(rows.into_iter().map(|(_, d)| d).collect())
}

/// Decode a stored `RDB$DEFAULT_VALUE` BLR (`blr_version5 <value> blr_eoc`)
/// into an expression - a literal or `blr_null`, the forms fc stores. The
/// caller evaluates it in the current context (so a keyword default such as
/// CURRENT_DATE would resolve too, though only literals are stored today).
fn parse_default_expr(blr: &[u8]) -> Result<Expr, String> {
    let mut p = P { cursors: Vec::new(), calls: Vec::new(), b: blr, i: 0, uses_generators: false, allow_writes: false, writes: false, rses: 0, field_target: None, trigger: false, order: Vec::new(), open: Vec::new(), loops: Vec::new(), series: Vec::new(), streamed: false, ahead: false, upsert: false, merging: false };
    if !p.version5()? {
        return Err("default value not blr_version5".into());
    }
    let e = p.expr()?;
    if p.u8()? != blr::EOC || p.i != p.b.len() {
        return Err("default value does not close with blr_eoc".into());
    }
    if p.uses_generators || p.rses != 0 {
        return Err("default value with a generator or a subquery".into());
    }
    Ok(e)
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A string into a temporal slot: converted as the engine's CVT
    /// does - and refused where what it says depends on the clock.
    #[test]
    fn a_string_is_assigned_to_a_temporal() {
        let slot = |dtype| MsgSlot { dtype, length: 0, scale: 0, ttype: 0, blob_sub: 0 };
        let to = |s: &str, dtype| coerce_temporal(Value::Text(s.into()), Some(&slot(dtype)));
        // 2020-01-02 is MJD 58850
        assert!(matches!(to("2020-01-02", blr::DT_SQL_DATE), Ok(Value::Date(58850))));
        assert!(matches!(to("2.1.2020", blr::DT_SQL_DATE), Ok(Value::Date(58850))));
        assert!(matches!(to("12:34:56.7", blr::DT_SQL_TIME), Ok(Value::Time(452_967_000))));
        assert!(matches!(to("2020-01-02 00:00:01", blr::DT_TIMESTAMP), Ok(Value::Timestamp(58850, 10_000))));
        assert_eq!(to("2023-02-29", blr::DT_SQL_DATE).unwrap_err(), "conversion error from string \"2023-02-29\"");
        assert!(is_runtime_error(&to("x", blr::DT_SQL_TIME).unwrap_err()));
        for clocked in ["TODAY", "now", "tomorrow", "7-8"] {
            let e = to(clocked, blr::DT_SQL_DATE).unwrap_err();
            assert!(e.ends_with("unconverted") && !is_runtime_error(&e), "{}: {}", clocked, e);
        }
        assert!(to("0000-01-01", blr::DT_SQL_DATE).unwrap_err().ends_with("unconverted"));
    }

    /// The P1 wrapper - the exact bytes fire-crab-dsql emits (and the
    /// engine stores) for:
    ///   CREATE PROCEDURE P1 RETURNS (R1 INTEGER) AS
    ///   BEGIN FOR SELECT ID FROM T WHERE AMT > 5 INTO :R1 DO SUSPEND; END
    const P1: &str = "050204010300080007000700020300000800012D1A00009B1100020211010743014A0154004731170003414D5415080005000000FF020117000249441A00000E0102011A000029010000010001150700010019010200FFFFFFFFFF0E0102011A000029010000010001150700000019010200FFFF4C";

    fn unhex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn a_series_counts_as_the_engine_does() {
        let of = |a: i128, b: i128, c: i128| series_numbers([Some(a), Some(b), Some(c)]);
        assert_eq!(of(1, 10, 3).unwrap(), [1, 4, 7, 10]);
        assert_eq!(of(3, 1, -1).unwrap(), [3, 2, 1]);
        assert_eq!(of(5, 5, -2).unwrap(), [5]);
        assert!(of(3, 1, 1).unwrap().is_empty() && of(1, 3, -1).unwrap().is_empty());
        assert_eq!(of(1, 3, 0).unwrap_err(), SERIES_STEP_ZERO);
        assert!(of(i128::MIN, i128::MAX, 1).is_err() && of(0, i64::MAX as i128, 1).is_err());
        assert!(series_numbers([Some(1), None, Some(1)]).unwrap().is_empty());
        assert_eq!(series_number(&Value::Scaled(15, -1), -2).unwrap(), Some(150));
        assert!(series_number(&Value::Double(1.0), 0).is_err());
    }

    #[test]
    fn parses_the_dsql_wrapper() {
        let req = parse(&unhex(P1)).expect("P1 parses");
        assert_eq!(req.declares, 1);
        // message 1: R1 long + null short + EOF short
        let (num, slots) = &req.messages[0];
        assert_eq!(*num, 1);
        assert_eq!(slots.len(), 3);
        assert_eq!(slots[0].dtype, blr::DT_LONG);
        assert_eq!(slots[1].dtype, blr::DT_SHORT);
        assert_eq!(slots[2].dtype, blr::DT_SHORT);
    }

    #[test]
    fn refuses_unknown_verbs() {
        // a version byte this executor does not speak
        assert!(parse(&[4]).is_err());
        // truncated stream
        assert!(parse(&unhex(&P1[..P1.len() - 8])).is_err());
    }

    /// The aggregate wrapper - fcdsql's bytes for:
    ///   CREATE PROCEDURE Q2 RETURNS (R1 INTEGER) AS
    ///   BEGIN FOR SELECT COUNT(*) FROM T INTO :R1 DO SUSPEND; END
    const Q2: &str = "050204010300080007000700020300000800012D1A00009B1100020211010743014F0143014A015400FF4E004D0100000053FF0201180100001A00000E0102011A000029010000010001150700010019010200FFFFFFFFFF0E0102011A000029010000010001150700000019010200FFFF4C";

    #[test]
    fn parses_the_aggregate_stream() {
        let req = parse(&unhex(Q2)).expect("Q2 parses");
        fn find_agg(s: &Stmt) -> Option<&Aggregate> {
            match s {
                Stmt::Begin(list) => list.iter().find_map(find_agg),
                Stmt::Label(_, i) | Stmt::Send(_, i) => find_agg(i),
                Stmt::Leave(_) => None,
                Stmt::For(_, rse, body) => match &rse.stream {
                    Stream::Aggregate(a) => Some(a),
                    _ => find_agg(body),
                },
                _ => None,
            }
        }
        let agg = find_agg(&req.body).expect("an aggregate stream");
        assert_eq!(agg.context, 1);
        assert!(agg.group_by.is_empty());
        assert_eq!(agg.map.len(), 1);
        assert!(matches!(agg.map[0], (0, MapItem::Agg(v, None)) if v == blr::AGG_COUNT));
    }

    #[test]
    fn three_valued_comparison() {
        use std::cmp::Ordering::*;
        assert_eq!(value_cmp(&Value::Int(2), &Value::Int(3)), Some(Less));
        // exact numerics align in a wide integer, never as text
        assert_eq!(
            value_cmp(&Value::Scaled(250, -2), &Value::Int(3)),
            Some(Less)
        );
        assert_eq!(
            value_cmp(&Value::Scaled(300, -2), &Value::Int(3)),
            Some(Equal)
        );
        // NULL beside anything is UNKNOWN
        assert_eq!(value_cmp(&Value::Null, &Value::Int(1)), None);
        // PAD SPACE: trailing spaces are insignificant
        assert_eq!(
            value_cmp(
                &Value::Text("aa ".into()),
                &Value::Text("aa".into())
            ),
            Some(Equal)
        );
    }

    #[test]
    fn double_literal_walk() {
        let lit = |d: f64| Expr::Literal(Value::Double(d));
        let int = Expr::Literal(Value::Int(2));
        // a bare literal, and under the operators a CAST operand wears
        assert!(expr_has_double_literal(&lit(1.5)));
        assert!(expr_has_double_literal(&Expr::Negate(Box::new(lit(0.5)))));
        assert!(expr_has_double_literal(&Expr::Arith(
            blr::MULTIPLY,
            Box::new(lit(1.5)),
            Box::new(int.clone())
        )));
        // under a nested CAST, a function call, a conditional's condition
        let slot = MsgSlot { dtype: blr::DT_DOUBLE, length: 8, scale: 0, ttype: 0, blob_sub: 0 };
        assert!(expr_has_double_literal(&Expr::Cast(slot.clone(), Box::new(lit(1e37)))));
        assert!(expr_has_double_literal(&Expr::SysFn(
            "ABS".into(),
            vec![lit(-2.5)]
        )));
        assert!(expr_has_double_literal(&Expr::ValueIf(
            Box::new(Bool::Cmp(blr::GTR, lit(0.1), int.clone())),
            Box::new(int.clone()),
            Box::new(int.clone()),
        )));
        // a runtime double is not a literal: a field, a parameter, a
        // computed value, an exact literal
        assert!(!expr_has_double_literal(&Expr::Field(0, "DBL".into())));
        assert!(!expr_has_double_literal(&Expr::Parameter(0, 0)));
        assert!(!expr_has_double_literal(&Expr::Arith(
            blr::ADD,
            Box::new(Expr::Field(0, "DBL".into())),
            Box::new(int.clone())
        )));
        assert!(!expr_has_double_literal(&int));
        assert!(!expr_has_double_literal(&Expr::Null));
    }

    /// The hypothetical-set finish (slice 73): the rank counts, the
    /// NULL-is-zero's-peer law under the default placement, the
    /// empty group's constants and the refusals
    #[test]
    fn hypothetical_finish_laws() {
        use Value::*;
        let key = |desc: bool, nulls: Option<bool>| SortKey { expr: Expr::Null, desc, nulls };
        let rows = |xs: &[Option<i64>]| {
            xs.iter().map(|x| vec![x.map(Int).unwrap_or(Null)]).collect::<Vec<_>>()
        };
        let asc = [key(false, None)];
        let set = || rows(&[Some(10), Some(20), Some(20), Some(40)]);
        let run = |name: &str, h: Value, k: Vec<Vec<Value>>, o: &[SortKey]| hypo_result(name, Some(vec![h]), k, o);
        assert_eq!(run("RANK", Int(25), set(), &asc), Ok(Int(4)));
        assert_eq!(run("DENSE_RANK", Int(25), set(), &asc), Ok(Int(3)));
        assert_eq!(run("PERCENT_RANK", Int(25), set(), &asc), Ok(Double(0.75)));
        assert_eq!(run("CUME_DIST", Int(20), set(), &asc), Ok(Double(0.8)));
        // DESC reverses
        assert_eq!(run("RANK", Int(25), set(), &[key(true, None)]), Ok(Int(2)));
        // no rows: the arguments never evaluated
        assert_eq!(hypo_result("RANK", None, vec![], &asc), Ok(Int(1)));
        assert_eq!(hypo_result("PERCENT_RANK", None, vec![], &asc), Ok(Double(0.0)));
        assert_eq!(hypo_result("CUME_DIST", None, vec![], &asc), Ok(Double(1.0)));
        // a NULL key is the zero's peer under the default placement:
        // RANK(0) over {300, NULL, 400} is 1, while RANK(-5) is 2 (the
        // NULL sorts first, the peer of nothing but zero) and so is
        // RANK(5)
        let nl = || rows(&[Some(300), None, Some(400)]);
        assert_eq!(run("RANK", Int(0), nl(), &asc), Ok(Int(1)));
        assert_eq!(run("RANK", Int(-5), nl(), &asc), Ok(Int(2)));
        assert_eq!(run("RANK", Int(5), nl(), &asc), Ok(Int(2)));
        // ...and under NULLS LAST ascending it sits at the far end
        assert_eq!(run("RANK", Int(0), nl(), &[key(false, Some(false))]), Ok(Int(1)));
        assert_eq!(run("RANK", Int(500), nl(), &[key(false, Some(false))]), Ok(Int(3)));
        assert_eq!(run("RANK", Null, nl(), &[key(false, Some(false))]), Ok(Int(3)));
        // refusals: another family, an all-NULL key beside a value, a
        // kind this fold does not order
        assert!(run("RANK", Text("2".into()), set(), &asc).is_err());
        assert!(run("RANK", Int(1), rows(&[None]), &asc).is_err());
        assert_eq!(run("RANK", Null, rows(&[None]), &asc), Ok(Int(1)));
        assert!(run("RANK", Int128(1, 0), set(), &asc).is_err());
        // the engine casts the argument to the key's type: only an
        // argument the cast cannot change is placed here
        assert!(run("CUME_DIST", Scaled(196, -1), set(), &asc).is_err());
        assert!(run("RANK", Int(100000), set(), &asc).is_err());
        assert!(run("RANK", Double(19.5), set(), &asc).is_err());
        assert!(run("RANK", Scaled(250, -1), set(), &asc).is_err());
        let txt = |xs: &[&str]| xs.iter().map(|x| vec![Text((*x).into())]).collect::<Vec<_>>();
        assert_eq!(run("RANK", Text("b".into()), txt(&["abc", "b ", "c"]), &asc), Ok(Int(2)));
        assert!(run("RANK", Text("abcdefgh".into()), txt(&["abc", "b"]), &asc).is_err());
    }

    /// The ordered-set finish (slice 72, laws probed P72A-P72N): NULLs
    /// drop out, an empty set is NULL before any fraction check, CONT
    /// interpolates the fused rank bit-exactly, DISC picks ceil(frac*n)
    /// keeping its type, and text ties go by bytes ascending in both
    /// directions
    #[test]
    fn percentile_finish_laws() {
        use std::cmp::Ordering::*;
        use Value::*;
        let ints = |xs: &[i64]| xs.iter().map(|n| Int(*n)).collect::<Vec<_>>();
        // text ties: trimmed compare, then raw bytes ascending - under
        // DESC too (P72F2)
        assert_eq!(
            pct_cmp(&Text("a".into()), &Text("a ".into()), false),
            Less
        );
        assert_eq!(
            pct_cmp(&Text("a ".into()), &Text("a".into()), true),
            Greater
        );
        assert_eq!(
            pct_cmp(&Text("b".into()), &Text("a ".into()), true),
            Less
        );
        // no rows, a NULL fraction, an empty set: NULL, the last two
        // without validating the fraction (P72D)
        let f05 = || Some(Scaled(5, -1));
        assert_eq!(
            percentile_result("PERCENTILE_CONT", None, vec![], false),
            Ok(Null)
        );
        assert_eq!(
            percentile_result("PERCENTILE_CONT", Some(Null), ints(&[1]), false),
            Ok(Null)
        );
        assert_eq!(
            percentile_result("PERCENTILE_CONT", Some(Int(2)), vec![Null], false),
            Ok(Null)
        );
        // CONT interpolates the fused rank (P72A: 0.9 over
        // {10,20,30,40,100} is 75.99999999999997, not 76)
        assert_eq!(
            percentile_result("PERCENTILE_CONT", f05(), ints(&[10, 20, 30, 40, 100]), false),
            Ok(Double(30.0))
        );
        assert_eq!(
            percentile_result(
                "PERCENTILE_CONT",
                Some(Scaled(9, -1)),
                ints(&[10, 20, 30, 40, 100]),
                false
            ),
            Ok(Double(75.99999999999997))
        );
        // DISC picks ceil(frac*n), keeping its type (P72G)
        assert_eq!(
            percentile_result("PERCENTILE_DISC", f05(), ints(&[10, 20, 30, 40, 100]), false),
            Ok(Int(30))
        );
        assert_eq!(
            percentile_result(
                "PERCENTILE_DISC",
                f05(),
                vec![Scaled(150, -2), Scaled(275, -2), Scaled(300, -2)],
                false
            ),
            Ok(Scaled(275, -2))
        );
        // an out-of-range fraction over a non-empty set refuses, as do
        // a non-numeric fraction and CONT over text (P72E/J)
        assert!(percentile_result("PERCENTILE_CONT", Some(Int(2)), ints(&[1]), false).is_err());
        assert!(percentile_result(
            "PERCENTILE_CONT",
            Some(Text("0.5".into())),
            ints(&[1]),
            false
        )
        .is_err());
        assert!(percentile_result(
            "PERCENTILE_CONT",
            f05(),
            vec![Text("a".into())],
            false
        )
        .is_err());
    }
}
