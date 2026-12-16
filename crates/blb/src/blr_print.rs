//! The BLR pretty printer - the conversion of `src/yvalve/gds.cpp`'s
//! `fb_print_blr` and its `blr_print_*` family, driven by the verb
//! table of `src/jrd/blp.h` - and the blob filter that serves it,
//! `src/jrd/filters.cpp`'s `filter_blr` (sub_type 2, BLR, to sub_type
//! 1, TEXT).
//!
//! # One table, one interpreter
//!
//! Every BLR verb has a row in [`TABLE`]: its printed name and a
//! FORMAT - a zero-terminated string of `op_*` codes (`gds.cpp`'s
//! `zero[]`, `two[]`, `message[]`, ...) that [`Ctl::verb`] interprets
//! left to right: `op_byte` prints one byte as a number, `op_word` a
//! little-endian word, `op_line` ends the line, `op_verb` recurses
//! one level deeper, `op_dtype` prints a data type and remembers its
//! length, `op_literal` prints that many bytes as characters, and a
//! dozen verbs whose arguments are not a fixed sequence
//! (`exec_stmt`, `window_win`, `invoke_function`, ...) get an op of
//! their own. The count an op leaves in `n` is read by the next one,
//! exactly as the engine's `SSHORT n` is - with the engine's integer
//! widths: a byte read back as `SCHAR`, a word truncated to `SSHORT`.
//!
//! # The text, as the engine lays it down
//!
//! Each verb item ends in `", "` (`blr_%s, `); a level indents three
//! spaces; each `blr_print_line` hands the accumulated text to the
//! callback as ONE line. `filter_blr` makes every line one SEGMENT of
//! the filtered blob (`string_put`), so a client reading the blob
//! reads the lines one by one - isql trims each line's trailing
//! blanks and prints it after `TAB_AS_SPACES` and a tab.
//!
//! # Errors
//!
//! A bad byte (`blr_error`: an undefined verb, an unsupported version,
//! a missing `blr_eoc`) prints its message as a last line and stops;
//! reading PAST the end (`BlrReader::getByte` raising `isc_invalid_blr`)
//! stops without printing what was pending. Either way the lines
//! already printed stand - `fb_print_blr` catches the unwind.

// op codes (gds.cpp:300)
const OP_LINE: u8 = 1;
const OP_VERB: u8 = 2;
const OP_BYTE: u8 = 3;
const OP_WORD: u8 = 4;
const OP_PAD: u8 = 5;
const OP_DTYPE: u8 = 6;
const OP_MESSAGE: u8 = 7;
const OP_LITERAL: u8 = 8;
const OP_BEGIN: u8 = 9;
const OP_MAP: u8 = 10;
const OP_ARGS: u8 = 11;
const OP_UNION: u8 = 12;
const OP_INDENT: u8 = 13;
const OP_JOIN: u8 = 14;
const OP_PARAMETERS: u8 = 15;
const OP_ERROR_HANDLER: u8 = 16;
const OP_SET_ERROR: u8 = 17;
const OP_LITERALS: u8 = 18;
const OP_EXEC_INTO: u8 = 21;
const OP_CURSOR_STMT: u8 = 22;
const OP_BYTE_OPT_VERB: u8 = 23;
const OP_EXEC_STMT: u8 = 24;
const OP_DERIVED_EXPR: u8 = 25;
const OP_PARTITION_ARGS: u8 = 26;
const OP_SUBPROC_DECL: u8 = 27;
const OP_SUBFUNC_DECL: u8 = 28;
const OP_WINDOW_WIN: u8 = 29;
const OP_ERASE: u8 = 30;
const OP_DCL_LOCAL_TABLE: u8 = 31;
const OP_OUTER_MAP: u8 = 32;
const OP_INVOKE_FUNCTION: u8 = 33;
const OP_INVSEL_PROCEDURE: u8 = 34;
const OP_TABLE_VALUE_FUN: u8 = 35;
const OP_FOR_RANGE: u8 = 36;
const OP_WITHIN_GROUP_ORDER: u8 = 37;
const OP_CUSTOM_AGG_FUNCTION: u8 = 38;

// print formats (gds.cpp:337) - generic
const ZERO: &[u8] = &[OP_LINE];
const ONE: &[u8] = &[OP_LINE, OP_VERB];
const TWO: &[u8] = &[OP_LINE, OP_VERB, OP_VERB];
const THREE: &[u8] = &[OP_LINE, OP_VERB, OP_VERB, OP_VERB];
const FIELD: &[u8] = &[OP_BYTE, OP_BYTE, OP_LITERAL, OP_PAD, OP_LINE];
const BYTE_LINE: &[u8] = &[OP_BYTE, OP_LINE];
const BYTE_ARGS: &[u8] = &[OP_BYTE, OP_LINE, OP_ARGS];
const BYTE_VERB: &[u8] = &[OP_BYTE, OP_LINE, OP_VERB];
const BYTE_LITERAL: &[u8] = &[OP_BYTE, OP_LITERAL, OP_LINE];
const BYTE_BYTE_VERB: &[u8] = &[OP_BYTE, OP_BYTE, OP_LINE, OP_VERB];
const VERB_BYTE_VERB: &[u8] = &[OP_VERB, OP_BYTE, OP_LINE, OP_VERB];
const PARM: &[u8] = &[OP_BYTE, OP_WORD, OP_LINE];
const PARM2: &[u8] = &[OP_BYTE, OP_WORD, OP_WORD, OP_LINE];
const PARM3: &[u8] = &[OP_BYTE, OP_WORD, OP_WORD, OP_WORD, OP_LINE];
// formats specific to a verb
const BEGIN: &[u8] = &[OP_LINE, OP_BEGIN, OP_VERB];
const LITERAL: &[u8] = &[OP_DTYPE, OP_LITERAL, OP_LINE];
const MESSAGE: &[u8] = &[OP_BYTE, OP_WORD, OP_LINE, OP_MESSAGE];
const RSE: &[u8] = &[OP_BYTE, OP_LINE, OP_BEGIN, OP_VERB];
const RELATION: &[u8] = &[OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE];
const RELATION2: &[u8] =
    &[OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE];
const RELATION3: &[u8] = &[
    OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE,
    OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT,
    OP_BYTE, OP_LINE,
];
const AGGREGATE: &[u8] = &[OP_BYTE, OP_LINE, OP_VERB, OP_VERB, OP_VERB];
const RID: &[u8] = &[OP_WORD, OP_BYTE, OP_LINE];
const RID2: &[u8] = &[OP_WORD, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE];
const UNION_OPS: &[u8] = &[OP_BYTE, OP_BYTE, OP_LINE, OP_UNION];
const MAP: &[u8] = &[OP_WORD, OP_LINE, OP_MAP];
const FUNCTION: &[u8] = &[OP_BYTE, OP_LITERAL, OP_BYTE, OP_LINE, OP_ARGS];
const FUNCTION2: &[u8] =
    &[OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE, OP_ARGS];
const GEN_ID: &[u8] = &[OP_BYTE, OP_LITERAL, OP_LINE, OP_VERB];
const GEN_ID2: &[u8] = &[OP_BYTE, OP_LITERAL, OP_LINE];
const GEN_ID3: &[u8] = &[
    OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE,
    OP_INDENT, OP_BYTE_OPT_VERB,
];
const DECLARE: &[u8] = &[OP_WORD, OP_DTYPE, OP_LINE];
const ONE_WORD: &[u8] = &[OP_WORD, OP_LINE];
const INDX: &[u8] = &[OP_LINE, OP_VERB, OP_INDENT, OP_BYTE, OP_LINE, OP_ARGS];
const SEEK: &[u8] = &[OP_LINE, OP_VERB, OP_VERB];
const JOIN: &[u8] = &[OP_JOIN, OP_LINE];
const EXEC_PROC: &[u8] = &[
    OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_WORD, OP_LINE, OP_PARAMETERS, OP_INDENT, OP_WORD,
    OP_LINE, OP_PARAMETERS,
];
const EXEC_PROC2: &[u8] = &[
    OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_WORD, OP_LINE,
    OP_PARAMETERS, OP_INDENT, OP_WORD, OP_LINE, OP_PARAMETERS,
];
const PROCEDURE: &[u8] =
    &[OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE, OP_INDENT, OP_WORD, OP_LINE, OP_PARAMETERS];
const PROCEDURE2: &[u8] = &[
    OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE, OP_INDENT, OP_WORD,
    OP_LINE, OP_PARAMETERS,
];
const PROCEDURE3: &[u8] = PROCEDURE2;
const PROCEDURE4: &[u8] = &[
    OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE,
    OP_LINE, OP_INDENT, OP_WORD, OP_LINE, OP_PARAMETERS,
];
const PID: &[u8] =
    &[OP_WORD, OP_PAD, OP_BYTE, OP_LINE, OP_INDENT, OP_WORD, OP_LINE, OP_PARAMETERS];
const PID2: &[u8] = &[
    OP_WORD, OP_BYTE, OP_LITERAL, OP_PAD, OP_BYTE, OP_LINE, OP_INDENT, OP_WORD, OP_LINE,
    OP_PARAMETERS,
];
const ERROR_HANDLER: &[u8] = &[OP_WORD, OP_LINE, OP_ERROR_HANDLER];
const SET_ERROR: &[u8] = &[OP_SET_ERROR, OP_LINE];
const CAST: &[u8] = &[OP_DTYPE, OP_LINE, OP_VERB];
const INDICES: &[u8] = &[OP_BYTE, OP_LINE, OP_LITERALS];
const EXTRACT: &[u8] = &[OP_LINE, OP_BYTE, OP_VERB];
const USER_SAVEPOINT: &[u8] = &[OP_BYTE, OP_BYTE, OP_LITERAL, OP_LINE];
const EXEC_INTO: &[u8] = &[OP_WORD, OP_LINE, OP_INDENT, OP_EXEC_INTO];
const DCL_CURSOR: &[u8] = &[OP_WORD, OP_LINE, OP_VERB, OP_INDENT, OP_WORD, OP_LINE, OP_ARGS];
const DCL_LOCAL_TABLE: &[u8] = &[OP_DCL_LOCAL_TABLE];
const CURSOR_STMT: &[u8] = &[OP_CURSOR_STMT];
const STRLENGTH: &[u8] = &[OP_BYTE, OP_LINE, OP_VERB];
const TRIM: &[u8] = &[OP_BYTE, OP_BYTE_OPT_VERB, OP_VERB];
const MODIFY2: &[u8] = &[OP_BYTE, OP_BYTE, OP_LINE, OP_VERB, OP_VERB];
const SIMILAR: &[u8] = &[OP_LINE, OP_VERB, OP_VERB, OP_INDENT, OP_BYTE_OPT_VERB];
const EXEC_STMT: &[u8] = &[OP_EXEC_STMT];
const DERIVED_EXPR: &[u8] = &[OP_DERIVED_EXPR];
const WINDOW: &[u8] = &[OP_LINE, OP_VERB, OP_INDENT, OP_BYTE, OP_LINE, OP_ARGS];
const PARTITION_BY: &[u8] = &[OP_BYTE, OP_LINE, OP_PARTITION_ARGS, OP_VERB];
const DECODE: &[u8] = &[
    OP_LINE, OP_VERB, OP_INDENT, OP_BYTE, OP_LINE, OP_ARGS, OP_INDENT, OP_BYTE, OP_LINE, OP_ARGS,
];
const SUBPROC_DECL: &[u8] = &[OP_SUBPROC_DECL];
const SUBFUNC_DECL: &[u8] = &[OP_SUBFUNC_DECL];
const WINDOW_WIN: &[u8] = &[OP_BYTE, OP_WINDOW_WIN];
const RELATION_FIELD: &[u8] = &[
    OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_PAD,
    OP_LINE,
];
const STORE3: &[u8] = &[OP_LINE, OP_BYTE, OP_LINE, OP_VERB, OP_VERB, OP_VERB];
const MARKS: &[u8] = &[OP_BYTE, OP_LITERAL, OP_LINE, OP_VERB];
const ERASE: &[u8] = &[OP_ERASE];
const ERASE2: &[u8] = &[OP_ERASE, OP_VERB];
const LOCAL_TABLE: &[u8] = &[OP_WORD, OP_BYTE, OP_LITERAL, OP_BYTE, OP_LINE];
const OUTER_MAP: &[u8] = &[OP_OUTER_MAP];
const IN_LIST: &[u8] = &[OP_LINE, OP_VERB, OP_INDENT, OP_WORD, OP_LINE, OP_ARGS];
const INVOKE_FUNCTION: &[u8] = &[OP_INVOKE_FUNCTION];
const INVSEL_PROCEDURE: &[u8] = &[OP_INVSEL_PROCEDURE];
const CAST_FORMAT: &[u8] =
    &[OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_DTYPE, OP_LINE, OP_VERB];
const TABLE_VALUE_FUN: &[u8] = &[OP_TABLE_VALUE_FUN];
const FOR_RANGE: &[u8] = &[OP_FOR_RANGE];
const DEFAULT2: &[u8] = &[
    OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE, OP_INDENT, OP_BYTE, OP_LITERAL, OP_LINE,
    OP_INDENT, OP_BYTE, OP_LITERAL, OP_PAD, OP_LINE,
];
const LIST_FUNCTION: &[u8] = &[OP_LINE, OP_VERB, OP_VERB, OP_WITHIN_GROUP_ORDER];
const AGG_FUNCTION: &[u8] =
    &[OP_BYTE, OP_LITERAL, OP_BYTE, OP_LINE, OP_ARGS, OP_WITHIN_GROUP_ORDER];
const CUSTOM_AGG_FUNCTION: &[u8] = &[OP_CUSTOM_AGG_FUNCTION];

type Row = (Option<&'static str>, &'static [u8]);
const NONE: Row = (None, &[]);

/// `blp.h`'s `blr_print_table`, indexed by verb code: the verb's
/// printed name (without the `blr_` prefix) and its format. The last
/// row is the table's `{0, 0}` terminator - a verb that lands on it,
/// or beyond, or on a hole, is "undefined".
pub static TABLE: [Row; 238] = [
    NONE,
    (Some("assignment"), TWO),
    (Some("begin"), BEGIN),
    (Some("declare"), DECLARE),
    (Some("message"), MESSAGE),
    (Some("erase"), ERASE),
    (Some("fetch"), TWO),
    (Some("for"), TWO),
    (Some("if"), THREE),
    (Some("loop"), ONE),
    (Some("modify"), BYTE_BYTE_VERB), // 10
    (Some("handler"), ONE),
    (Some("receive"), BYTE_VERB),
    (Some("select"), BEGIN),
    (Some("send"), BYTE_VERB),
    (Some("store"), TWO),
    NONE,
    (Some("label"), BYTE_VERB),
    (Some("leave"), BYTE_LINE),
    (Some("store2"), THREE),
    (Some("post"), ONE), // 20
    (Some("literal"), LITERAL),
    (Some("dbkey"), BYTE_LINE),
    (Some("field"), FIELD),
    (Some("fid"), PARM),
    (Some("parameter"), PARM),
    (Some("variable"), ONE_WORD),
    (Some("average"), TWO),
    (Some("count"), ONE),
    (Some("maximum"), TWO),
    (Some("minimum"), TWO), // 30
    (Some("total"), TWO),
    (Some("receive_batch"), BYTE_VERB),
    (Some("bulk_insert"), THREE),
    (Some("add"), TWO),
    (Some("subtract"), TWO),
    (Some("multiply"), TWO),
    (Some("divide"), TWO),
    (Some("negate"), ONE),
    (Some("concatenate"), TWO),
    (Some("substring"), THREE), // 40
    (Some("parameter2"), PARM2),
    (Some("from"), TWO),
    (Some("via"), THREE),
    (Some("user_name"), ZERO),
    (Some("null"), ZERO),
    (Some("equiv"), TWO),
    (Some("eql"), TWO),
    (Some("neq"), TWO),
    (Some("gtr"), TWO),
    (Some("geq"), TWO), // 50
    (Some("lss"), TWO),
    (Some("leq"), TWO),
    (Some("containing"), TWO),
    (Some("matching"), TWO),
    (Some("starting"), TWO),
    (Some("between"), THREE),
    (Some("or"), TWO),
    (Some("and"), TWO),
    (Some("not"), ONE),
    (Some("any"), ONE), // 60
    (Some("missing"), ONE),
    (Some("unique"), ONE),
    (Some("like"), TWO),
    (Some("in_list"), IN_LIST),
    NONE,
    NONE,
    (Some("rse"), RSE),
    (Some("first"), ONE),
    (Some("project"), BYTE_ARGS),
    (Some("sort"), BYTE_ARGS), // 70
    (Some("boolean"), ONE),
    (Some("ascending"), ONE),
    (Some("descending"), ONE),
    (Some("relation"), RELATION),
    (Some("rid"), RID),
    (Some("union"), UNION_OPS),
    (Some("map"), MAP),
    (Some("group_by"), BYTE_ARGS),
    (Some("aggregate"), AGGREGATE),
    (Some("join_type"), JOIN), // 80
    NONE,
    NONE,
    (Some("agg_count"), ZERO),
    (Some("agg_max"), ONE),
    (Some("agg_min"), ONE),
    (Some("agg_total"), ONE),
    (Some("agg_average"), ONE),
    (Some("parameter3"), PARM3),
    NONE,
    NONE, // 90
    NONE,
    NONE,
    (Some("agg_count2"), ONE),
    (Some("agg_count_distinct"), ONE),
    (Some("agg_total_distinct"), ONE),
    (Some("agg_average_distinct"), ONE),
    NONE,
    NONE,
    NONE,
    (Some("function"), FUNCTION), // 100
    (Some("gen_id"), GEN_ID),
    NONE,
    (Some("upcase"), ONE),
    NONE,
    (Some("value_if"), THREE),
    (Some("matching2"), THREE),
    (Some("index"), INDX),
    (Some("ansi_like"), THREE),
    NONE,
    NONE, // 110
    NONE,
    (Some("seek"), SEEK),
    NONE,
    NONE,
    NONE,
    NONE,
    NONE,
    NONE,
    (Some("rs_stream"), RSE),
    (Some("exec_proc"), EXEC_PROC), // 120
    NONE,
    NONE,
    NONE,
    (Some("procedure"), PROCEDURE),
    (Some("pid"), PID),
    NONE,
    (Some("singular"), ONE),
    (Some("abort"), SET_ERROR),
    (Some("block"), BEGIN),
    (Some("error_handler"), ERROR_HANDLER), // 130
    (Some("cast"), CAST),
    (Some("pid2"), PID2),
    (Some("procedure2"), PROCEDURE2),
    (Some("start_savepoint"), ZERO),
    (Some("end_savepoint"), ZERO),
    NONE,
    NONE,
    NONE,
    (Some("plan"), ONE),
    (Some("merge"), BYTE_ARGS), // 140
    (Some("join"), BYTE_ARGS),
    (Some("sequential"), ZERO),
    (Some("navigational"), BYTE_LITERAL),
    (Some("indices"), INDICES),
    (Some("retrieve"), TWO),
    (Some("relation2"), RELATION2),
    (Some("rid2"), RID2),
    (Some("relation3"), RELATION3),
    NONE,
    (Some("set_generator"), GEN_ID), // 150
    (Some("ansi_any"), ONE),
    (Some("exists"), ONE),
    NONE,
    (Some("record_version"), BYTE_LINE),
    (Some("stall"), ZERO),
    NONE,
    NONE,
    (Some("ansi_all"), ONE),
    (Some("extract"), EXTRACT),
    (Some("current_date"), ZERO), // 160
    (Some("current_timestamp"), ZERO),
    (Some("current_time"), ZERO),
    (Some("post_arg"), TWO),
    (Some("exec_into"), EXEC_INTO),
    (Some("user_savepoint"), USER_SAVEPOINT),
    (Some("dcl_cursor"), DCL_CURSOR),
    (Some("cursor_stmt"), CURSOR_STMT),
    (Some("current_timestamp2"), BYTE_LINE),
    (Some("current_time2"), BYTE_LINE),
    (Some("agg_list"), LIST_FUNCTION), // 170
    (Some("agg_list_distinct"), LIST_FUNCTION),
    (Some("modify2"), MODIFY2),
    (Some("erase2"), ERASE2),
    (Some("current_role"), ZERO),
    (Some("skip"), ONE),
    (Some("exec_sql"), ONE),
    (Some("internal_info"), ONE),
    (Some("nullsfirst"), ONE),
    (Some("writelock"), ZERO),
    (Some("nullslast"), ONE), // 180
    (Some("lowcase"), ONE),
    (Some("strlen"), STRLENGTH),
    (Some("trim"), TRIM),
    (Some("init_variable"), ONE_WORD),
    (Some("recurse"), UNION_OPS),
    (Some("sys_function"), FUNCTION),
    (Some("auto_trans"), BYTE_VERB),
    (Some("similar"), SIMILAR),
    (Some("exec_stmt"), EXEC_STMT),
    (Some("stmt_expr"), TWO), // 190
    (Some("derived_expr"), DERIVED_EXPR),
    (Some("procedure3"), PROCEDURE3),
    (Some("exec_proc2"), EXEC_PROC2),
    (Some("function2"), FUNCTION2),
    (Some("window"), WINDOW),
    (Some("partition_by"), PARTITION_BY),
    (Some("continue_loop"), BYTE_LINE),
    (Some("procedure4"), PROCEDURE4),
    (Some("agg_function"), AGG_FUNCTION),
    (Some("substring_similar"), THREE), // 200
    (Some("bool_as_value"), ONE),
    (Some("coalesce"), BYTE_ARGS),
    (Some("decode"), DECODE),
    (Some("exec_subproc"), EXEC_PROC),
    (Some("subproc_decl"), SUBPROC_DECL),
    (Some("subproc"), PROCEDURE2),
    (Some("subfunc_decl"), SUBFUNC_DECL),
    (Some("subfunc"), FUNCTION),
    (Some("record_version2"), BYTE_LINE),
    (Some("gen_id2"), GEN_ID2), // 210
    (Some("window_win"), WINDOW_WIN),
    (Some("default"), RELATION_FIELD),
    (Some("store3"), STORE3),
    (Some("local_timestamp"), BYTE_LINE),
    (Some("local_time"), BYTE_LINE),
    (Some("at"), VERB_BYTE_VERB),
    (Some("marks"), MARKS),
    (Some("dcl_local_table"), DCL_LOCAL_TABLE),
    (Some("local_table_truncate"), ONE_WORD),
    (Some("local_table_id"), LOCAL_TABLE), // 220
    (Some("outer_map"), OUTER_MAP),
    NONE, // blr_json_function
    (Some("skip_locked"), ZERO),
    (Some("invoke_function"), INVOKE_FUNCTION),
    (Some("invoke_procedure"), INVSEL_PROCEDURE),
    (Some("select_procedure"), INVSEL_PROCEDURE),
    (Some("default_arg"), ZERO),
    (Some("cast_format"), CAST_FORMAT),
    (Some("table_value_fun"), TABLE_VALUE_FUN),
    (Some("for_range"), FOR_RANGE), // 230
    (Some("gen_id3"), GEN_ID3),
    (Some("default2"), DEFAULT2),
    (Some("current_schema"), ZERO),
    NONE, // flags - part of the header
    NONE, // blr_within_group_order - part of agg_list / agg_function
    (Some("invoke_agg_function"), CUSTOM_AGG_FUNCTION),
    NONE, // the {0, 0} terminator
];

// blr.h codes the printer names
const BLR_VERSION4: u8 = 4;
const BLR_VERSION5: u8 = 5;
const BLR_EOC: u8 = 76;
const BLR_END: u8 = 255;
const BLR_FLAGS: u8 = 234;
const BLR_MARKS: u8 = 217;
const BLR_WITHIN_GROUP_ORDER: u8 = 235;
const BLR_CURSOR_FETCH_SCROLL: u8 = 3;

/// The unwind: `blr_error` (after printing its message) or the
/// reader's `isc_invalid_blr` (printing nothing).
struct Unwind;
type R<T> = Result<T, Unwind>;

/// `gds_ctl`: the reader, the line being built, and the lines printed
/// so far (the callback's output - `filter_blr`'s segments).
struct Ctl<'a> {
    blr: &'a [u8],
    pos: usize,
    string: String,
    lines: Vec<String>,
}

impl<'a> Ctl<'a> {
    // BlrReader
    fn peek(&self) -> R<u8> {
        self.blr.get(self.pos).copied().ok_or(Unwind)
    }
    fn get(&mut self) -> R<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Ok(b)
    }
    fn back(&mut self) {
        self.pos -= 1;
    }

    fn format(&mut self, s: &str) {
        self.string.push_str(s);
    }
    /// blr_error: the message as a line of its own, then unwind
    fn error<T>(&mut self, msg: String) -> R<T> {
        self.string.push_str(&msg);
        self.line();
        Err(Unwind)
    }
    fn indent(&mut self, level: i32) {
        for _ in 0..(level * 3).max(0) {
            self.string.push(' ');
        }
    }
    /// blr_print_line: hand the line to the callback, start a new one
    fn line(&mut self) {
        self.lines.push(std::mem::take(&mut self.string));
    }
    /// blr_print_blr
    fn blr(&mut self, op: u8) -> R<()> {
        match TABLE.get(op as usize).and_then(|r| r.0) {
            Some(name) => {
                self.format(&format!("blr_{name}, "));
                Ok(())
            }
            None => self.error(format!("*** blr operator {op} is undefined ***")),
        }
    }
    /// blr_print_byte: the byte as a number; returned as the engine's SCHAR
    fn byte(&mut self) -> R<i8> {
        let v = self.get()?;
        self.format(&format!("{v}, "));
        Ok(v as i8)
    }
    /// blr_print_char: a name character as itself, anything else as a number
    fn chr(&mut self) -> R<()> {
        let v = self.get()?;
        if v.is_ascii_alphanumeric() || v == b'$' || v == b'_' {
            self.format(&format!("'{}',", v as char));
        } else {
            self.format(&format!("{v},"));
        }
        Ok(())
    }
    /// blr_print_word: a little-endian word as its two bytes
    fn word(&mut self) -> R<i32> {
        let v1 = self.get()?;
        let v2 = self.get()?;
        self.format(&format!("{v1},{v2}, "));
        Ok(((v2 as i32) << 8) | v1 as i32)
    }
    /// blr_print_name: a counted name
    fn name(&mut self) -> R<()> {
        let mut len = self.byte()?;
        while len > 0 {
            len -= 1;
            self.chr()?;
        }
        Ok(())
    }
    /// `n = byte; while (--n >= 0) print_char` - the counted string
    /// the engine prints in several places
    fn counted_chars(&mut self) -> R<()> {
        let mut n = self.byte()? as i16;
        while n > 0 {
            n -= 1;
            self.chr()?;
        }
        Ok(())
    }

    /// blr_print_join
    fn join(&mut self) -> R<()> {
        let s = match self.get()? {
            0 => "inner",
            1 => "left",
            2 => "right",
            3 => "full",
            _ => return self.error("*** invalid join type ***".into()),
        };
        self.format(&format!("blr_{s}, "));
        Ok(())
    }

    /// blr_print_dtype: the data type, returning the length of the data
    /// it describes (SSHORT)
    fn dtype(&mut self) -> R<i16> {
        let dtype = self.get()?;
        let (s, mut length): (&str, i16) = match dtype {
            7 => ("short", 2),
            8 => ("long", 4),
            16 => ("int64", 8),
            9 => ("quad", 8),
            35 => ("timestamp", 8),
            29 => ("timestamp_tz", 10),
            13 => ("sql_time", 4),
            28 => ("sql_time_tz", 6),
            12 => ("sql_date", 4),
            10 => ("float", 4),
            27 | 25 => {
                // a double / dec128 literal: the length of its numeric string
                let v1 = *self.blr.get(self.pos).ok_or(Unwind)?;
                let v2 = *self.blr.get(self.pos + 1).ok_or(Unwind)?;
                (if dtype == 27 { "double" } else { "dec128" }, (((v2 as i32) << 8 | v1 as i32) + 2) as i16)
            }
            11 => ("d_float", 8),
            14 => ("text", 0),
            40 => ("cstring", 0),
            37 => ("varying", 0),
            15 => ("text2", 0),
            41 => ("cstring2", 0),
            38 => ("varying2", 0),
            17 => ("blob2", 8),
            23 => ("bool", 1),
            24 => ("dec64", 8),
            26 => ("int128", 16),
            18 => ("domain_name", 0),
            19 => ("domain_name2", 0),
            32 => ("domain_name3", 0),
            21 => ("column_name", 0),
            22 => ("column_name2", 0),
            33 => ("column_name3", 0),
            20 => ("not_nullable", 0),
            _ => return self.error("*** invalid data type ***".into()),
        };
        self.format(&format!("blr_{s}, "));
        match dtype {
            20 => length = self.dtype()?,
            14 | 40 => length = self.word()? as i16,
            37 => length = (self.word()? + 2) as i16,
            7 | 8 | 9 | 16 | 26 => {
                self.byte()?;
            }
            15 | 41 => {
                self.word()?;
                length = self.word()? as i16;
            }
            38 => {
                self.word()?;
                length = (self.word()? + 2) as i16;
            }
            17 => {
                self.word()?;
                self.word()?;
            }
            18 | 19 | 32 | 21 | 22 | 33 => {
                // 0 = blr_domain_type_of; 1 = blr_domain_full
                self.byte()?;
                let three = dtype == 32 || dtype == 33;
                let unsigned_name = |c: &mut Self| -> R<()> {
                    let mut n = c.byte()? as u8;
                    while n > 0 {
                        c.chr()?;
                        n -= 1;
                    }
                    Ok(())
                };
                if three {
                    unsigned_name(self)?;
                    self.format(" ");
                }
                if dtype == 21 || dtype == 22 || dtype == 33 {
                    unsigned_name(self)?;
                    self.format(" ");
                }
                unsigned_name(self)?;
                let mut has_text_type = dtype == 19 || dtype == 22;
                if three {
                    has_text_type = self.byte()? != 0;
                }
                if has_text_type {
                    self.word()?;
                }
            }
            _ => {}
        }
        Ok(length)
    }

    /// blr_print_cond: an error condition
    fn cond(&mut self, level: i32) -> R<()> {
        let ctype = self.get()?;
        match ctype {
            0 => {
                self.format("blr_gds_code, ");
                self.counted_chars()?;
            }
            2 => {
                self.format("blr_exception, ");
                self.counted_chars()?;
            }
            9 => {
                self.format("blr_exception2, ");
                self.line();
                self.indent(level);
                self.counted_chars()?;
                self.line();
                self.indent(level);
                self.counted_chars()?;
            }
            10 => {
                self.format("blr_exception3, ");
                self.line();
                self.indent(level);
                self.counted_chars()?;
                self.line();
                self.indent(level);
                self.counted_chars()?;
                self.line();
                self.indent(level);
                let n = self.byte()?;
                if n == 0 {
                    self.line();
                } else {
                    self.verb(0)?;
                }
                self.indent(level);
                let mut n = self.word()? as i16;
                self.line();
                while n > 0 {
                    n -= 1;
                    self.verb(level)?;
                }
            }
            6 => {
                self.format("blr_exception_msg, ");
                self.counted_chars()?;
                self.verb(0)?;
            }
            7 => {
                self.format("blr_exception_params, ");
                self.counted_chars()?;
                let mut n = self.word()? as i16;
                self.line();
                while n > 0 {
                    n -= 1;
                    self.verb(level)?;
                }
            }
            1 => {
                self.format("blr_sql_code, ");
                self.word()?;
            }
            8 => {
                self.format("blr_sql_state, ");
                self.counted_chars()?;
            }
            4 => self.format("blr_default_code, "),
            5 => self.format("blr_raise, "),
            _ => return self.error("*** invalid condition type ***".into()),
        }
        Ok(())
    }

    /// The `sub code, ... blr_end` loops of the newer verbs share a
    /// head: a code, its `blr_<prefix>_<name>, ` label (or an error
    /// for an unknown code), and the `blr_end` printed at the end.
    fn sub_code(&mut self, level: i32, names: &[&str], prefix: &str, what: &str) -> R<Option<u8>> {
        let op = self.get()?;
        if op == BLR_END {
            return Ok(None);
        }
        self.indent(level);
        if op == 0 || op as usize >= names.len() {
            return self.error(format!("*** invalid {what} sub code ***"));
        }
        self.format(&format!("blr_{prefix}_{}, ", names[op as usize]));
        Ok(Some(op))
    }
    /// `print blr_end`: step back onto it and print it as a verb
    fn end(&mut self, level: i32) -> R<()> {
        self.back();
        self.verb(level)
    }
    /// The `_id` sub-list of invoke_function / invsel_procedure /
    /// invoke_agg_function: `schema`, `package`, `name` carry a name,
    /// `sub` nothing, up to blr_end.
    fn id_list(&mut self, level: i32, prefix: &str, what: &str) -> R<()> {
        const ID: [&str; 5] = ["", "schema", "package", "name", "sub"];
        let level = level + 1;
        loop {
            let n = self.get()?;
            if n == BLR_END {
                break;
            }
            if n == 0 || n as usize >= ID.len() {
                return self.error(format!("*** invalid {what} sub code ***"));
            }
            self.line();
            self.indent(level + 1);
            self.format(&format!("blr_{prefix}_{}, ", ID[n as usize]));
            if (1..=3).contains(&n) {
                self.name()?;
            }
        }
        self.line();
        Ok(())
    }
    /// `n = word; line; level+1: n names, one a line`
    fn name_list(&mut self, level: i32) -> R<()> {
        let mut n = self.word()? as i16;
        self.line();
        while n > 0 {
            n -= 1;
            self.indent(level + 1);
            self.name()?;
            self.line();
        }
        Ok(())
    }
    /// `n = word; line; level+1: n verbs`
    fn verb_list(&mut self, level: i32) -> R<()> {
        let mut n = self.word()? as i16;
        self.line();
        while n > 0 {
            n -= 1;
            self.verb(level + 1)?;
        }
        Ok(())
    }

    /// blr_print_verb: the primary recursive routine
    fn verb(&mut self, level: i32) -> R<()> {
        self.indent(level);
        let op = self.get()?;
        if op == BLR_END {
            self.format("blr_end, ");
            self.line();
            return Ok(());
        }
        self.blr(op)?;
        let mut level = level + 1;
        let ops = TABLE[op as usize].1;
        let mut n: i16 = 0;
        for &o in ops {
            match o {
                OP_VERB => self.verb(level)?,
                OP_LINE => self.line(),
                OP_BYTE => n = self.byte()? as i16,
                OP_BYTE_OPT_VERB => {
                    n = self.byte()? as i16;
                    self.line();
                    if n != 0 {
                        self.verb(level)?;
                    }
                }
                OP_WORD => n = self.word()? as i16,
                OP_PAD => self.string.push(' '),
                OP_DTYPE => n = self.dtype()?,
                OP_LITERAL => {
                    let mut un = n as u16;
                    while un > 0 {
                        un -= 1;
                        self.chr()?;
                    }
                    n = -1; // (SSHORT) un after `un-- > 0` ran out
                }
                OP_JOIN => self.join()?,
                OP_MESSAGE => {
                    while n > 0 {
                        n -= 1;
                        self.indent(level);
                        self.dtype()?;
                        self.line();
                    }
                    n = -1;
                }
                OP_PARAMETERS => {
                    while n > 0 {
                        n -= 1;
                        self.verb(level + 1)?;
                    }
                    n = -1;
                }
                OP_ERROR_HANDLER => {
                    while n > 0 {
                        n -= 1;
                        self.indent(level);
                        self.cond(level)?;
                        self.line();
                    }
                    n = -1;
                }
                OP_SET_ERROR => self.cond(level)?,
                OP_INDENT => self.indent(level),
                OP_BEGIN => {
                    while self.peek()? != BLR_END {
                        self.verb(level)?;
                    }
                }
                OP_MAP => {
                    while n > 0 {
                        n -= 1;
                        self.indent(level);
                        self.word()?;
                        self.line();
                        self.verb(level)?;
                    }
                    n = -1;
                }
                OP_ARGS => {
                    while n > 0 {
                        n -= 1;
                        self.verb(level)?;
                    }
                    n = -1;
                }
                OP_LITERALS => {
                    while n > 0 {
                        n -= 1;
                        self.indent(level);
                        self.counted_chars()?;
                        self.line();
                    }
                    n = -1;
                }
                OP_UNION => {
                    while n > 0 {
                        n -= 1;
                        self.verb(level)?;
                        self.verb(level)?;
                    }
                    n = -1;
                }
                OP_EXEC_INTO => {
                    self.verb(level)?;
                    if self.byte()? == 0 {
                        self.verb(level)?;
                    }
                    while n > 0 {
                        n -= 1;
                        self.verb(level)?;
                    }
                    n = -1;
                }
                OP_EXEC_STMT => self.exec_stmt(level)?,
                OP_DERIVED_EXPR => {
                    n = self.byte()? as i16;
                    for _ in 0..(n as u8) {
                        self.byte()?;
                    }
                    self.line();
                    self.verb(level)?;
                }
                OP_CURSOR_STMT => {
                    let sub = self.byte()? as u8;
                    self.word()?;
                    self.line();
                    if sub == BLR_CURSOR_FETCH_SCROLL {
                        const SCROLL: [&str; 6] =
                            ["forward", "backward", "bof", "eof", "absolute", "relative"];
                        let k = self.get()?;
                        self.indent(level);
                        // scroll_codes[n] past its end is undefined in the engine
                        let Some(s) = SCROLL.get(k as usize) else { return Err(Unwind) };
                        self.format(&format!("blr_scroll_{s},"));
                        self.line();
                        self.verb(level)?;
                    }
                }
                OP_PARTITION_ARGS => {
                    self.indent(level);
                    n = self.byte()? as i16;
                    self.line();
                    for _ in 0..2 {
                        for _ in 0..n.max(0) {
                            self.verb(level)?;
                        }
                    }
                    self.verb(level)?;
                }
                OP_SUBPROC_DECL | OP_SUBFUNC_DECL => self.subroutine_decl(level)?,
                OP_WINDOW_WIN => level = self.window_win(level)?,
                OP_ERASE => {
                    self.byte()?;
                    if self.peek()? == BLR_MARKS {
                        self.line();
                        self.indent(level);
                        let m = self.get()?;
                        self.blr(m)?;
                        let mut k = self.byte()?;
                        while k > 0 {
                            k -= 1;
                            self.chr()?;
                        }
                    }
                    self.line();
                }
                OP_DCL_LOCAL_TABLE => self.dcl_local_table(level)?,
                OP_OUTER_MAP => {
                    self.line();
                    const SUB: [&str; 4] = ["", "message", "variable", "local_table"];
                    while self.sub_code(level, &SUB, "outer_map", "blr_outer_map")?.is_some() {
                        self.word()?;
                        self.word()?;
                        self.line();
                    }
                    self.end(level)?;
                }
                OP_INVOKE_FUNCTION => {
                    self.line();
                    const SUB: [&str; 4] = ["", "type", "arg_names", "args"];
                    while let Some(sub) =
                        self.sub_code(level, &SUB, "invoke_function", "blr_invoke_function")?
                    {
                        match sub {
                            1 => self.id_list(level, "invoke_function_id", "blr_invoke_function_id")?,
                            2 => self.name_list(level)?,
                            _ => self.verb_list(level)?,
                        }
                    }
                    self.end(level)?;
                }
                OP_CUSTOM_AGG_FUNCTION => {
                    self.line();
                    const SUB: [&str; 5] = ["", "id", "arg_names", "args", "filter"];
                    while let Some(sub) = self.sub_code(
                        level,
                        &SUB,
                        "invoke_agg_function",
                        "blr_invoke_agg_function",
                    )? {
                        match sub {
                            1 => self.id_list(
                                level,
                                "invoke_agg_function_id",
                                "blr_invoke_agg_function_id",
                            )?,
                            2 => self.name_list(level)?,
                            3 => self.verb_list(level)?,
                            _ => {
                                self.line();
                                self.verb(level)?;
                            }
                        }
                    }
                    self.end(level)?;
                }
                OP_INVSEL_PROCEDURE => {
                    self.line();
                    const SUB: [&str; 10] = [
                        "",
                        "id",
                        "in_arg_names",
                        "in_args",
                        "out_arg_names",
                        "out_args",
                        "inout_arg_names",
                        "inout_args",
                        "context",
                        "alias",
                    ];
                    while let Some(sub) =
                        self.sub_code(level, &SUB, "invsel_procedure", "blr_invsel_procedure")?
                    {
                        match sub {
                            1 => self.id_list(
                                level,
                                "invsel_procedure_id",
                                "blr_invsel_procedure_id",
                            )?,
                            2 | 4 | 6 => self.name_list(level)?,
                            3 | 5 | 7 => self.verb_list(level)?,
                            8 => {
                                self.word()?;
                                self.line();
                            }
                            _ => {
                                self.name()?;
                                self.line();
                            }
                        }
                    }
                    self.end(level)?;
                }
                OP_TABLE_VALUE_FUN => {
                    self.line();
                    self.indent(level);
                    let sub = self.get()?;
                    if sub != 1 {
                        return self.error("*** invalid blr_table_value_fun sub code ***".into());
                    }
                    self.format("blr_table_value_fun_unlist, ");
                    self.byte()?;
                    self.name()?;
                    let mut k = self.word()? as i16;
                    self.line();
                    level += 1;
                    while k > 0 {
                        k -= 1;
                        self.verb(level)?;
                    }
                    self.indent(level);
                    let mut k = self.word()? as i16;
                    while k > 0 {
                        k -= 1;
                        self.line();
                        self.indent(level);
                        self.dtype()?;
                        self.name()?;
                    }
                    level -= 1;
                    self.line();
                }
                OP_FOR_RANGE => {
                    self.line();
                    const SUB: [&str; 7] = [
                        "",
                        "variable",
                        "initial_value",
                        "final_value",
                        "by_value",
                        "statement",
                        "direction",
                    ];
                    while let Some(sub) = self.sub_code(level, &SUB, "for_range", "blr_for_range")? {
                        if sub == 6 {
                            let d = self.get()?;
                            let s = match d {
                                1 => "to",
                                2 => "downto",
                                _ => {
                                    return self.error(
                                        "*** invalid blr_for_range_direction sub code ***".into(),
                                    )
                                }
                            };
                            self.format(&format!("blr_for_range_direction_{s},"));
                            self.line();
                        } else {
                            self.line();
                            self.verb(level + 1)?;
                        }
                    }
                    self.end(level)?;
                }
                OP_WITHIN_GROUP_ORDER => {
                    if self.peek()? == BLR_WITHIN_GROUP_ORDER {
                        self.indent(level);
                        let w = self.get()?;
                        self.blr(w)?;
                        let mut k = self.byte()? as i16;
                        self.line();
                        while k > 0 {
                            k -= 1;
                            self.verb(level + 1)?;
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// op_exec_stmt (EXECUTE STATEMENT's sub-codes, up to blr_end)
    fn exec_stmt(&mut self, mut level: i32) -> R<()> {
        self.line();
        const SUB: [&str; 14] = [
            "",
            "inputs",
            "outputs",
            "sql",
            "proc_block",
            "data_src",
            "user",
            "pwd",
            "tran",
            "tran_clone",
            "privs",
            "in_params",
            "in_params2",
            "out_params",
        ];
        let (mut inputs, mut outputs) = (0i32, 0i32);
        loop {
            let op = self.get()?;
            if op == BLR_END {
                break;
            }
            self.indent(level);
            if op > 0 && (op as usize) < SUB.len() {
                self.format(&format!("blr_exec_stmt_{}, ", SUB[op as usize]));
            }
            match op {
                1 => {
                    inputs = self.word()?;
                    self.line();
                }
                2 => {
                    outputs = self.word()?;
                    self.line();
                }
                3 | 4 | 5 | 6 | 7 | 14 => {
                    self.line();
                    self.verb(level + 1)?;
                }
                9 => {
                    self.byte()?;
                    self.line();
                }
                10 => self.line(),
                11 | 12 => {
                    self.line();
                    level += 1;
                    while inputs != 0 {
                        if op == 12 {
                            self.indent(level);
                            let mut len = self.byte()? as i32;
                            while len != 0 {
                                len -= 1;
                                self.chr()?;
                            }
                            self.line();
                        }
                        inputs -= 1;
                        self.verb(level)?;
                        self.line();
                    }
                    level -= 1;
                }
                13 => {
                    self.line();
                    level += 1;
                    while outputs != 0 {
                        outputs -= 1;
                        self.verb(level)?;
                        self.line();
                    }
                    level -= 1;
                }
                _ => {} // fb_assert(false): nothing in a release build
            }
        }
        self.end(level)
    }

    /// op_subproc_decl / op_subfunc_decl: a sub-routine's whole header
    /// and its own BLR, version to eoc
    fn subroutine_decl(&mut self, level: i32) -> R<()> {
        self.counted_chars()?;
        self.line();
        self.indent(level);
        let n = self.byte()?;
        if n != 0 {
            return self.error(format!("*** unknown subroutine type {n} ***"));
        }
        // procedure: executable / selectable; function: deterministic / aggregate
        self.line();
        self.indent(level);
        self.byte()?;
        self.line();
        self.indent(level);
        for _ in 0..2 {
            let mut args = self.word()? as u16;
            self.line();
            self.indent(level);
            while args > 0 {
                args -= 1;
                self.counted_chars()?;
                self.line();
                self.indent(level);
                let d = self.byte()?;
                if d == 1 {
                    self.line();
                    self.verb(level)?;
                } else if d != 0 {
                    return self.error("*** unknown parameter default indicator ***".into());
                }
                self.line();
                self.indent(level);
            }
        }
        for _ in 0..4 {
            self.byte()?;
        }
        self.line();
        self.indent(level);
        let v = self.get()?;
        if v != BLR_VERSION4 && v != BLR_VERSION5 {
            return self.error(format!("*** blr version {v} is not supported ***"));
        }
        self.format(if v == BLR_VERSION4 { "blr_version4," } else { "blr_version5," });
        self.line();
        self.verb(level)?;
        self.indent(level);
        let e = self.get()?;
        if e != BLR_EOC {
            return self.error(format!("*** expected end of command, encounted {e} ***"));
        }
        self.format("blr_eoc");
        self.line();
        Ok(())
    }

    /// op_window_win: the window's sub-codes up to blr_end. Returns
    /// the level - the engine's loop leaves it as it found it.
    fn window_win(&mut self, level: i32) -> R<i32> {
        self.line();
        const SUB: [&str; 8] = [
            "",
            "partition",
            "order",
            "map",
            "extent_unit",
            "extent_frame_bound",
            "extent_frame_value",
            "exclusion",
        ];
        loop {
            let op = self.get()?;
            if op == BLR_END {
                break;
            }
            self.indent(level);
            if op > 0 && (op as usize) < SUB.len() {
                self.format(&format!("blr_window_win_{}, ", SUB[op as usize]));
            }
            match op {
                1 | 2 => {
                    let mut n = self.byte()? as i16;
                    self.line();
                    while n > 0 {
                        n -= 1;
                        self.verb(level + 1)?;
                        if op == 1 {
                            self.verb(level + 1)?;
                        }
                    }
                }
                3 => {
                    let mut n = self.word()? as i16;
                    self.line();
                    while n > 0 {
                        n -= 1;
                        self.indent(level + 1);
                        self.word()?;
                        self.line();
                        self.verb(level + 1)?;
                    }
                }
                4 | 7 => {
                    self.byte()?;
                    self.line();
                }
                5 => {
                    self.byte()?;
                    self.byte()?;
                    self.line();
                }
                6 => {
                    self.byte()?;
                    self.line();
                    self.verb(level + 1)?;
                }
                _ => {}
            }
        }
        self.end(level)?;
        Ok(level)
    }

    /// op_dcl_local_table: the declared table's sub-codes up to blr_end
    fn dcl_local_table(&mut self, level: i32) -> R<()> {
        self.line();
        self.indent(level);
        self.word()?;
        self.line();
        const SUB: [&str; 5] = ["", "format", "ltt", "field_names", "index"];
        while let Some(sub) =
            self.sub_code(level, &SUB, "dcl_local_table", "blr_dcl_local_table")?
        {
            match sub {
                2 => self.line(),
                1 => {
                    let mut n = self.word()? as i16;
                    self.line();
                    while n > 0 {
                        n -= 1;
                        self.indent(level + 1);
                        self.dtype()?;
                        self.line();
                    }
                }
                3 => self.name_list(level)?,
                _ => {
                    self.name()?;
                    self.byte()?;
                    let mut n = self.byte()? as i16;
                    self.line();
                    while n > 0 {
                        n -= 1;
                        self.indent(level + 1);
                        self.word()?;
                        self.line();
                    }
                }
            }
        }
        self.end(level)
    }

    /// fb_print_blr's body: version, the optional blr_flags header, the
    /// statement, blr_eoc
    fn print(&mut self) -> R<()> {
        let version = self.get()?;
        if version != BLR_VERSION4 && version != BLR_VERSION5 {
            return self.error(format!("*** blr version {version} is not supported ***"));
        }
        self.format(if version == BLR_VERSION4 { "blr_version4," } else { "blr_version5," });
        self.line();
        let mut level = 0;
        if self.get()? == BLR_FLAGS {
            self.format("blr_flags,");
            level += 1;
            loop {
                let code = self.get()?;
                if code == BLR_END {
                    break;
                }
                self.line();
                self.indent(level);
                if code == 1 {
                    self.format("blr_flags_search_system_schema, ");
                } else {
                    self.back();
                    self.byte()?;
                }
                let mut len = self.word()?;
                if len > 0 {
                    self.line();
                    self.indent(level + 1);
                    while len > 0 {
                        self.byte()?;
                        len -= 1;
                    }
                }
            }
            // print blr_end
            self.line();
            self.end(level)?;
            level -= 1;
        } else {
            self.back();
        }
        self.verb(level)?;
        let eoc = self.get()?;
        if eoc != BLR_EOC {
            // the engine reads it as SCHAR
            return self.error(format!("*** expected end of command, encounted {} ***", eoc as i8));
        }
        self.format("blr_eoc");
        self.line();
        Ok(())
    }
}

/// `fb_print_blr(blr, length, callback, arg, 0)`: the lines the
/// callback receives, in order. A BLR string the printer rejects
/// yields the lines printed before the fault (and, for a `blr_error`,
/// its message as the last line) - the engine's callback has already
/// received them when the unwind happens.
pub fn print_blr(blr: &[u8]) -> Vec<String> {
    let mut ctl = Ctl { blr, pos: 0, string: String::new(), lines: Vec::new() };
    let _ = ctl.print();
    ctl.lines
}

/// `filter_blr`: the segments of the BLR blob read through the sub_type
/// 2 -> 1 filter. The filter reads ONE segment of the source blob, in a
/// buffer one byte longer than the blob's total length (truncated to the
/// engine's USHORT): a segmented blob prints its first segment, a
/// stream blob its bytes. A source the read cannot deliver whole (an
/// empty blob - `isc_segstr_eof`; a segment longer than the buffer -
/// `isc_segment`) prints nothing. Each printed line is one segment.
pub fn filter_blr(source_segments: &[Vec<u8>], stream: bool, total_length: u64) -> Vec<Vec<u8>> {
    let buf = ((1 + total_length) as u16) as usize;
    let first: Vec<u8> = if stream {
        let all: Vec<u8> = source_segments.concat();
        if all.is_empty() {
            return Vec::new();
        }
        all[..all.len().min(buf)].to_vec()
    } else {
        match source_segments.first() {
            Some(s) if s.len() <= buf => s.clone(),
            _ => return Vec::new(),
        }
    };
    print_blr(&first).into_iter().map(String::into_bytes).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(blr: &[u8]) -> String {
        print_blr(blr).join("\n")
    }

    /// `CREATE PROCEDURE PB AS BEGIN END`, its RDB$PROCEDURE_BLR as
    /// LI-T6.0.0.2182 stores and prints it (isql trims each line's
    /// trailing blanks; the printer's own lines keep them)
    #[test]
    fn empty_procedure() {
        let blr = [
            5, 2, 4, 1, 1, 0, 7, 0, 2, 155, 17, 0, 2, 255, 255, 14, 1, 2, 1, 21, 7, 0, 0, 0, 25,
            1, 0, 0, 255, 255, 76,
        ];
        let want = "blr_version5,
blr_begin,
   blr_message, 1, 1,0,
      blr_short, 0,
   blr_begin,
      blr_stall,
      blr_label, 0,
         blr_begin,
            blr_end,
      blr_end,
   blr_send, 1,
      blr_begin,
         blr_assignment,
            blr_literal, blr_short, 0, 0,0,
            blr_parameter, 1, 0,0,
         blr_end,
   blr_end,
blr_eoc";
        assert_eq!(trimmed(&blr), want);
        // the printer's own lines keep the items' trailing blank
        assert_eq!(&print_blr(&blr)[..3], ["blr_version5,", "blr_begin, ", "   blr_message, 1, 1,0, "]);
    }

    fn hex(h: &str) -> Vec<u8> {
        (0..h.len()).step_by(2).map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap()).collect()
    }

    /// isql's view: each line trimmed of its trailing blanks
    fn trimmed(blr: &[u8]) -> String {
        print_blr(blr).iter().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n")
    }

    /// RDB$TRIGGER_BLR of `BEFORE INSERT AS BEGIN IF (NEW.A IS NULL)
    /// THEN NEW.A = 1; END`, bytes and text as 2182 stores and prints
    /// them
    #[test]
    fn trigger_body() {
        let blr = hex("050211000202083D17010141011508000100000017010141FFFFFFFF4C");
        assert_eq!(
            trimmed(&blr),
            "blr_version5,
blr_begin,
   blr_label, 0,
      blr_begin,
         blr_begin,
            blr_if,
               blr_missing,
                  blr_field, 1, 1, 'A',
               blr_assignment,
                  blr_literal, blr_long, 0, 1,0,0,0,
                  blr_field, 1, 1, 'A',
               blr_end,
            blr_end,
         blr_end,
   blr_end,
blr_eoc"
        );
    }

    /// An expression BLR: RDB$COMPUTED_BLR of `COMPUTED BY (A * 2)` and
    /// RDB$DEFAULT_VALUE of `DEFAULT 'hi'` - a bare value, no statement
    #[test]
    fn expression() {
        assert_eq!(
            text(&hex("052417000141150800020000004C")),
            "blr_version5,
blr_multiply, 
   blr_field, 0, 1, 'A', 
   blr_literal, blr_long, 0, 2,0,0,0,
blr_eoc"
        );
        assert_eq!(
            trimmed(&hex("05150F0000020068694C")),
            "blr_version5,\nblr_literal, blr_text2, 0,0, 2,0, 'h','i',\nblr_eoc"
        );
    }

    #[test]
    fn errors_keep_what_was_printed() {
        // an undefined verb: its message is the last line
        assert_eq!(text(&[5, 16, 76]), "blr_version5,\n*** blr operator 16 is undefined ***");
        // a bad version
        assert_eq!(text(&[3, 2]), "*** blr version 3 is not supported ***");
        // a missing eoc: the engine reads the byte as SCHAR
        assert_eq!(
            text(&[5, 45, 255]),
            "blr_version5,\nblr_null, \n*** expected end of command, encounted -1 ***"
        );
        // reading past the end prints nothing more
        assert_eq!(text(&[5, 2, 155]), "blr_version5,\nblr_begin, \n   blr_stall, ");
        assert_eq!(text(&[5, 21, 7]), "blr_version5,");
    }

    #[test]
    fn filter_reads_one_segment() {
        let blr = vec![5, 45, 76];
        let segs = filter_blr(&[blr.clone(), vec![1, 2, 3]], false, 6);
        assert_eq!(segs, vec![b"blr_version5,".to_vec(), b"blr_null, ".to_vec(), b"blr_eoc".to_vec()]);
        assert!(filter_blr(&[], false, 0).is_empty());
        assert_eq!(filter_blr(&[blr], true, 3).len(), 3);
    }
}
