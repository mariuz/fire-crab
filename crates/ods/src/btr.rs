//! B-tree index pages, converted from `struct index_root_page` /
//! `struct btree_page` (ods.h:376/296) and the node encoding in
//! `btn.h` (`IndexNode::readNode`, btn.h:111-262): a three-bit flag
//! field packed with the low bits of a varint record number, optional
//! varint page number (non-leaf), varint prefix and length, then the
//! key's suffix bytes — prefix compression against the previous key.
//!
//! The walk this module offers is the leaf-level scan the engine's
//! index retrievals bottom out in: descend the leftmost spine, then
//! follow `btr_sibling` across the level, reconstructing full keys by
//! prefix decompression and yielding `(key, record number)` in index
//! order.

use crate::pages::{PageHeader, PageType};
use crate::{u16_at, u32_at, u64_at};

/// One index on an index root page (`irt_repeat`, ods.h:383; 24
/// bytes, offsets pinned by the asserts at ods.h:420-427).
#[derive(Clone, Debug)]
pub struct IndexRootEntry {
    /// Index id = slot position (what RDB$INDICES.RDB$INDEX_ID - 1
    /// refers to)
    pub id: u8,
    pub transaction: u64,
    /// Root btree page, 0 if the slot is empty
    pub root_page: u32,
    pub flags: u16,
    pub state: u8,
    pub key_count: u8,
}

pub struct IndexRootPage<'a> {
    pub pag: PageHeader,
    pub relation: u16,
    pub count: u16,
    page: &'a [u8],
}

impl<'a> IndexRootPage<'a> {
    pub fn decode(page: &'a [u8]) -> Option<IndexRootPage<'a>> {
        let pag = PageHeader::decode(page)?;
        if pag.page_type != PageType::IndexRoot as u8 || page.len() < 24 {
            return None;
        }
        Some(IndexRootPage {
            pag,
            relation: u16_at(page, 16), // irt_relation @16
            count: u16_at(page, 18),    // irt_count @18
            page,
        })
    }

    pub fn entry(&self, id: u8) -> Option<IndexRootEntry> {
        if id as u16 >= self.count {
            return None;
        }
        let at = 24 + id as usize * 24; // irt_rpt @24, 24 bytes each
        let e = self.page.get(at..at + 24)?;
        Some(IndexRootEntry {
            id,
            transaction: u64_at(e, 0), // irt_transaction @0
            root_page: u32_at(e, 8),   // irt_page_num @8
            flags: u16_at(e, 18),      // irt_flags @18
            state: e[20],              // irt_state @20
            key_count: e[21],          // irt_keys @21
        })
    }

    /// The relation's indexes that carry entries - every slot with a
    /// root page, whatever its state in ods.h's lifecycle. A DROPPED
    /// index is one of them: its tree lives on until the index is
    /// physically removed (`irt_commit`/`irt_drop` keep `irt_page_num`,
    /// and `getRoot()` only reports 0 for `irt_unused`), and the
    /// engine's own validation walks it - `gfix` reports "Index n is
    /// corrupt {missing entries for record m}" the moment a writer adds
    /// a record without keying it into that tree.
    ///
    /// What a dropped index stops doing is ENFORCING: `setDrop`
    /// (ods.h:613) clears `irt_unique | irt_foreign | irt_primary`, so
    /// the flags this iterator hands back turn uniqueness off by
    /// themselves - the same mechanism the engine relies on.
    pub fn live_entries(&self) -> impl Iterator<Item = IndexRootEntry> + '_ {
        self.entries().filter(|e| e.root_page != 0 && e.state != IRT_UNUSED)
    }

    pub fn entries(&self) -> impl Iterator<Item = IndexRootEntry> + '_ {
        (0..self.count.min(255) as u8).filter_map(|i| self.entry(i))
    }
}

/// `irt_unused` - an empty index-root slot (ods.h:450).
pub const IRT_UNUSED: u8 = 0;
/// `irt_normal` - the settled working state of an index (ods.h:453).
pub const IRT_NORMAL: u8 = 3;
/// `irt_drop` - a dropped index awaiting physical removal (ods.h:456).
pub const IRT_DROP: u8 = 6;
/// `irt_commit` - an index its transaction drops at commit (ods.h:455).
pub const IRT_COMMIT: u8 = 5;

impl IndexRootEntry {
    /// Is this slot an index on its way out - INACTIVE or dropped? It is
    /// `irt_drop`, or `irt_commit` under a transaction that has already
    /// committed: the engine's own `alter index i37 inactive` leaves the
    /// slot in irt_commit with its flags whole (measured on 2182: a
    /// UNIQUE DESC index reads state 5, flags 0x0003, until a later
    /// attachment settles it), and from then on the engine neither
    /// retrieves through it nor enforces it (a duplicate id inserts).
    /// Such a slot is still KEYED by every writer ([IndexRootPage::live_entries]).
    pub fn is_dropping(&self, tips: Option<&crate::tra::TipChain>) -> bool {
        self.state == IRT_DROP
            || (self.state == IRT_COMMIT
                && tips.and_then(|t| t.state(self.transaction)) == Some(crate::tip::TxState::Committed))
    }
}

/// Put the index-root slot at byte `at` into `irt_drop` the way the
/// engine's `setDrop` (ods.h:613) does: it clears `irt_unique |
/// irt_foreign | irt_primary` and KEEPS every other flag. The tree lives
/// on and every writer keeps keying it ([IndexRootPage::live_entries]),
/// so `irt_descending` must survive: measured on 2182, `create desc
/// index i34` then `alter index i34 inactive` leaves the slot's flags at
/// 0x0002. Zeroing them (as both drop sites here did) turned a dropped
/// DESC tree into an ascending one to every writer and reader after it,
/// and fire-crab's retrievals through the column then missed rows.
pub fn set_irt_drop(page: &mut [u8], at: usize) {
    let flags = crate::u16_at(page, at + 18) & !(crate::btw::IRT_UNIQUE | crate::btw::IRT_FOREIGN | crate::btw::IRT_PRIMARY);
    page[at + 18..at + 20].copy_from_slice(&flags.to_le_bytes());
    page[at + 20] = IRT_DROP;
}

/// A b-tree bucket (`btree_page`, ods.h:296; offsets pinned by
/// ods.h:312-324). Nodes begin after the jump table.
pub struct BtreePage<'a> {
    pub pag: PageHeader,
    pub sibling: u32,
    pub left_sibling: u32,
    pub relation: u16,
    pub length: u16,
    pub index_id: u8,
    /// 0 = leaf
    pub level: u8,
    /// btr_jump_interval: the distance between jump nodes
    pub jump_interval: u16,
    pub jump_size: u16,
    /// btr_jump_count: entries in the jump table
    pub jump_count: u8,
    page: &'a [u8],
}

pub const BTR_NODES_OFFSET: usize = 39; // btr_nodes @39 (BTR_SIZE)

impl<'a> BtreePage<'a> {
    pub fn decode(page: &'a [u8]) -> Option<BtreePage<'a>> {
        let pag = PageHeader::decode(page)?;
        if pag.page_type != PageType::Index as u8 || page.len() < BTR_NODES_OFFSET {
            return None;
        }
        Some(BtreePage {
            pag,
            sibling: u32_at(page, 16),      // btr_sibling @16
            left_sibling: u32_at(page, 20), // btr_left_sibling @20
            relation: u16_at(page, 28),     // btr_relation @28
            length: u16_at(page, 30),       // btr_length @30
            index_id: page[32],             // btr_id @32
            level: page[33],                // btr_level @33
            jump_interval: u16_at(page, 34), // btr_jump_interval @34
            jump_size: u16_at(page, 36),    // btr_jump_size @36
            jump_count: page[38],           // btr_jump_count @38
            page,
        })
    }

    /// Offset of the first node: `getPointerFirstNode` = BTR_SIZE +
    /// btr_jump_size (the jump table sits between header and nodes).
    pub fn first_node(&self) -> usize {
        BTR_NODES_OFFSET + self.jump_size as usize
    }

    pub fn bytes(&self) -> &'a [u8] {
        self.page
    }

    /// Where a search for the first key at or past `target` may START on
    /// this page: the jump node's target offset and the key bytes it
    /// carries (the node's prefix), or None for the first node. The
    /// engine's `findNodeInLeaf` / `findPageInDuplicates` read the jump
    /// table the same way (btr.cpp).
    ///
    /// A jump node's key J is the bytes its node N shares with the node
    /// before it - a prefix of both. Only where J is STRICTLY BELOW the
    /// target AT A BYTE THEY DIFFER IN is every key from N back (N's
    /// predecessor included) below the target too, so N may be skipped
    /// to, and N itself is a candidate (a descent's `chosen`). J a prefix
    /// of the target says nothing about N - that entry is passed over,
    /// a later one may still qualify; J past the target ends the walk.
    /// (The byte they differ in decides under `btw::key_cmp_desc` too, so an
    /// insert starts here in either direction; the range walk below keeps
    /// the linear one for a descending index.)
    pub fn jump_start(&self, target: &[u8]) -> Option<(usize, Vec<u8>)> {
        let bytes = self.page;
        let first = self.first_node();
        let mut at = BTR_NODES_OFFSET;
        let mut key: Vec<u8> = Vec::new();
        let mut best: Option<(usize, usize)> = None; // (node offset, key length)
        let mut best_key: Vec<u8> = Vec::new();
        for _ in 0..self.jump_count {
            if at >= first {
                break;
            }
            let j = read_jump_node(bytes, at)?;
            if (j.prefix as usize) > key.len() || (j.offset as usize) < first || (j.offset as usize) >= bytes.len() {
                return None; // not a table this reader understands
            }
            key.truncate(j.prefix as usize);
            key.extend_from_slice(&bytes[j.data_at..j.next_at]);
            match key.iter().zip(target).find(|(a, b)| a != b) {
                Some((a, b)) if a < b => {
                    best = Some((j.offset as usize, key.len()));
                    best_key.clear();
                    best_key.extend_from_slice(&key);
                }
                Some(_) => break, // past the target
                None if key.len() > target.len() => break, // the target is its prefix: past it
                None => {} // a prefix of the target (or equal): no word on N
            }
            at = j.next_at;
        }
        let (off, len) = best?;
        // the node must decompress from exactly these bytes
        let node = read_node(bytes, off, self.level == 0)?;
        (node.prefix as usize == len).then_some((off, best_key))
    }

    /// [BtreePage::jump_start] for [seek]: the node to start at and how many
    /// bytes the node before it shares with the target. The jump keys are
    /// compressed against each other as the nodes' are, so they are compared
    /// without being rebuilt either.
    fn jump_seek(&self, target: &[u8]) -> Option<(usize, usize)> {
        use std::cmp::Ordering::*;
        let bytes = self.page;
        let first = self.first_node();
        let mut at = BTR_NODES_OFFSET;
        // the jump key before: its length, what it shares with the target,
        // and on which side of it that leaves the key (Equal: a prefix of it)
        let (mut len, mut shared, mut side) = (0usize, 0usize, Equal);
        let mut best: Option<(usize, usize, usize)> = None;
        for _ in 0..self.jump_count {
            if at >= first {
                break;
            }
            let j = read_jump_node(bytes, at)?;
            let prefix = j.prefix as usize;
            if prefix > len || (j.offset as usize) < first || (j.offset as usize) >= bytes.len() {
                return None; // not a table this reader understands
            }
            len = prefix + j.length as usize;
            // (one that keeps more than the shared bytes stays on its side)
            if prefix <= shared {
                let (own, want) = (&bytes[j.data_at..j.next_at], &target[prefix..]);
                let same = own.iter().zip(want).take_while(|(a, b)| a == b).count();
                shared = prefix + same;
                side = match (own.get(same), want.get(same)) {
                    (Some(a), Some(b)) => a.cmp(b),
                    (Some(_), None) => Greater,
                    (None, _) => Equal,
                };
            }
            match side {
                Less => best = Some((j.offset as usize, len, shared)),
                Greater => break,
                Equal => {} // a prefix of the target: no word on the node
            }
            at = j.next_at;
        }
        let (off, len, shared) = best?;
        // the node must decompress from exactly these bytes
        let node = read_node(bytes, off, self.level == 0)?;
        (node.prefix as usize == len).then_some((off, shared))
    }
}

/// Where [seek] stopped: the first node that is not below the target, how
/// many of its bytes it shares with the target through its prefix, and - on
/// a page above the leaves - the child of the last node below it.
struct Sought {
    at: usize,
    prefix: usize,
    child: Option<u32>,
}

/// The first node of an ASCENDING page whose key is not below `target`,
/// found the way the engine's `find_node` walks a page: no key is rebuilt.
///
/// `shared` is what the node before had in common with the target, that
/// node being below it. A node that keeps MORE than that of its
/// predecessor's key differs from the target at the same byte in the same
/// direction and is below it too; one that keeps LESS has moved past the
/// target at a byte the two agreed in; only one that keeps exactly that
/// much has bytes to compare.
///
/// Above the leaves the first node is the leftmost child's whatever its key
/// is, so it is never the answer there.
fn seek(page: &BtreePage, target: &[u8]) -> Option<Sought> {
    let bytes = page.bytes();
    let leaf = page.level == 0;
    let (mut at, mut shared) = page.jump_seek(target).unwrap_or((page.first_node(), 0));
    let mut child = None;
    loop {
        let node = read_node(bytes, at, leaf)?;
        let prefix = node.prefix as usize;
        if node.is_end_level || node.is_end_bucket {
            return Some(Sought { at, prefix: 0, child });
        }
        if prefix <= shared {
            let mut below = false;
            if prefix == shared {
                let (own, want) = (&bytes[node.data_at..node.next_at], &target[shared..]);
                let same = own.iter().zip(want).take_while(|(a, b)| a == b).count();
                below = match (own.get(same), want.get(same)) {
                    (Some(a), Some(b)) => a < b,
                    (None, Some(_)) => true,
                    _ => false,
                };
                if below {
                    shared += same;
                }
            }
            if !below {
                if !leaf && child.is_none() {
                    child = Some(node.page_number);
                }
                return Some(Sought { at, prefix, child });
            }
        }
        child = Some(node.page_number);
        at = node.next_at;
    }
}

/// One decoded index node (btn.h readNode).
#[derive(Clone, Debug, Default)]
pub struct IndexNode {
    pub is_end_bucket: bool,
    pub is_end_level: bool,
    pub prefix: u16,
    pub length: u16,
    pub record_number: u64,
    /// Only meaningful on non-leaf pages
    pub page_number: u32,
    /// Offset of the suffix bytes within the page
    pub data_at: usize,
    /// Offset just past this node (the next node)
    pub next_at: usize,
}

const BTN_END_LEVEL: u8 = 1; // btn.h:40
const BTN_END_BUCKET: u8 = 2;
const BTN_ZERO_PREFIX_ZERO_LENGTH: u8 = 3;
const BTN_ZERO_LENGTH: u8 = 4;
const BTN_ONE_LENGTH: u8 = 5;

/// `IndexNode::writeNode` (btn.cpp) up to the key bytes: the HEADER of a
/// node, exactly as the engine lays it down, and its length.
///
/// - byte 0: the internal flag in the top 3 bits (END_LEVEL, END_BUCKET,
///   ZERO_PREFIX_ZERO_LENGTH, ZERO_LENGTH, ONE_LENGTH, or 0) over the low
///   5 bits of the record number. An END_LEVEL node is that byte alone.
/// - the rest of the record number, 7 bits a byte with a continuation
///   bit, EXCEPT a fifth byte, which carries 8 bits and ends it (41 bits);
/// - on a non-leaf page the page number, 7 bits a byte, a fifth byte
///   carrying 4;
/// - the prefix (one or two bytes, 14 bits) unless the flag says both
///   are zero, then the length unless the flag gives it.
///
/// A negative record number is written as 0, as the engine does (its
/// page number is unsigned).
/// `prefix` and `length` must be below 16384 (the engine's own limit).
pub fn node_header(
    leaf: bool,
    end_level: bool,
    end_bucket: bool,
    prefix: u16,
    length: u16,
    recno: i64,
    page: u32,
) -> ([u8; 16], usize) {
    let mut out = [0u8; 16];
    let mut n = 0usize;
    let mut put = |b: u8| {
        out[n] = b;
        n += 1;
    };
    let internal: u8 = if end_level {
        BTN_END_LEVEL
    } else if end_bucket {
        BTN_END_BUCKET
    } else if length == 0 {
        if prefix == 0 { BTN_ZERO_PREFIX_ZERO_LENGTH } else { BTN_ZERO_LENGTH }
    } else if length == 1 {
        BTN_ONE_LENGTH
    } else {
        0
    };
    let mut number = recno.max(0) as u64;
    put((internal << 5) | (number & 0x1F) as u8);
    if end_level {
        return (out, n);
    }
    number >>= 5;
    for i in 0..5 {
        if i == 4 {
            put((number & 0xFF) as u8); // "allow 41 bit": eight bits, no continuation
            break;
        }
        let b = (number & 0x7F) as u8;
        number >>= 7;
        if number == 0 {
            put(b);
            break;
        }
        put(b | 0x80);
    }
    if !leaf {
        let mut number = page as u64;
        for i in 0..5 {
            if i == 4 {
                put((number & 0x0F) as u8);
                break;
            }
            let b = (number & 0x7F) as u8;
            number >>= 7;
            if number == 0 {
                put(b);
                break;
            }
            put(b | 0x80);
        }
    }
    let mut two = |v: u16| {
        if v >> 7 > 0 {
            put((v & 0x7F) as u8 | 0x80);
            put(((v >> 7) & 0x7F) as u8);
        } else {
            put((v & 0x7F) as u8);
        }
    };
    if internal != BTN_ZERO_PREFIX_ZERO_LENGTH {
        two(prefix);
    }
    if internal != BTN_ZERO_PREFIX_ZERO_LENGTH && internal != BTN_ZERO_LENGTH && internal != BTN_ONE_LENGTH {
        two(length);
    }
    (out, n)
}

/// `IndexNode::computePrefix` (btn.cpp): how many leading bytes a key
/// shares with the one before it.
pub fn compute_prefix(prev: &[u8], key: &[u8]) -> usize {
    prev.iter().zip(key.iter()).take_while(|(a, b)| a == b).count()
}

/// `IndexJumpNode::getJumpNodeSize` (btn.cpp:126): prefix and length
/// as 7-bit groups, the offset always two bytes (it is not known when
/// the size is asked for), then the data. The three-byte arm for a
/// value above 14 bits is the engine's, though its writer never emits
/// a third byte.
pub fn jump_node_size(prefix: u16, length: u16) -> usize {
    let var = |n: u16| if n & 0xC000 != 0 { 3 } else if n & 0xFF80 != 0 { 2 } else { 1 };
    var(prefix) + var(length) + 2 + length as usize
}

/// `IndexJumpNode::writeJumpNode` (btn.cpp:345), the header part:
/// prefix and length in at most two bytes each (14 bits), then the
/// offset as a little-endian short. The data follows it on the page.
pub fn jump_node_header(prefix: u16, length: u16, offset: u16) -> ([u8; 6], usize) {
    let mut out = [0u8; 6];
    let mut n = 0;
    for v in [prefix, length] {
        let low = (v & 0x7F) as u8;
        let high = v >> 7;
        if high > 0 {
            out[n] = low | 0x80;
            out[n + 1] = (high & 0x7F) as u8;
            n += 2;
        } else {
            out[n] = low;
            n += 1;
        }
    }
    out[n..n + 2].copy_from_slice(&offset.to_le_bytes());
    (out, n + 2)
}

/// One entry of a page's jump table, as `IndexJumpNode::readJumpNode`
/// (btn.cpp:303) reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JumpNode {
    /// bytes shared with the previous jump node's key
    pub prefix: u16,
    /// bytes of key data stored here
    pub length: u16,
    /// page offset of the node this entry jumps to
    pub offset: u16,
    pub data_at: usize,
    pub next_at: usize,
}

pub fn read_jump_node(page: &[u8], at: usize) -> Option<JumpNode> {
    let (prefix, length, offset, n) = read_jump_header_at(page, at)?;
    let data_at = at + n;
    if data_at + length as usize > page.len() {
        return None;
    }
    Some(JumpNode { prefix, length, offset, data_at, next_at: data_at + length as usize })
}

fn read_jump_header_at(page: &[u8], at: usize) -> Option<(u16, u16, u16, usize)> {
    let mut p = at;
    let var = |p: &mut usize| -> Option<u16> {
        let b = *page.get(*p)?;
        *p += 1;
        let mut v = (b & 0x7F) as u16;
        if b & 0x80 != 0 {
            let b = *page.get(*p)?;
            *p += 1;
            v |= ((b & 0x7F) as u16) << 7;
        }
        Some(v)
    };
    let prefix = var(&mut p)?;
    let length = var(&mut p)?;
    let offset = u16::from_le_bytes([*page.get(p)?, *page.get(p + 1)?]);
    Some((prefix, length, offset, p + 2 - at))
}

/// A jump node's header alone - (prefix, length, offset) from its (at
/// most six) bytes, for a caller that holds the data elsewhere.
pub fn read_jump_header(head: &[u8; 6]) -> (u16, u16, u16) {
    let (prefix, length, offset, _) = read_jump_header_at(head, 0).expect("six bytes hold any jump node header");
    (prefix, length, offset)
}

/// The longest key of any index (`MAX_KEY`, constants.h).
pub(crate) const MAX_KEY: u32 = 8192;

/// The distance between two jump nodes on a page, chosen once when an
/// index is built and stored on every page of it (`format_first_leaf`,
/// btr.cpp:6184): 512 plus sixteen per whole square root of the key
/// length the build was given.
pub fn jump_interval(key_length: u16) -> u16 {
    512 + ((key_length as f32).sqrt() as u16) * 16
}

/// The key length an index build hands to `format_first_leaf`
/// (idx.cpp:1185): `BTR_key_length` (btr.cpp:2320) plus the one-byte
/// NULL indicator of a single-segment ascending index, rounded up to
/// eight. `segs` is (itype, field length in bytes) per segment, the
/// length without a VARCHAR's two count bytes; it only matters for the
/// string types. An ICU collation's keys are longer than the field
/// (`INTL_key_length`).
pub fn build_key_length(segs: &[(u16, u16)], descending: bool) -> u16 {
    let prefix = descending as u32;
    let seg = |itype: u16, field: u16| -> u32 {
        match itype {
            0 => 8,       // idx_numeric: a double
            5 | 6 | 11 => 4, // date, time, time with zone
            7 | 12 => 8,  // timestamp, with zone
            8 => 10,      // idx_numeric2: INT64_KEY_LENGTH
            9 => 1,       // boolean
            10 => 17,     // DECFLOAT
            13 => 19,     // INT128
            it if crate::btw::intl_icu_ttype(it).and_then(crate::coll::icu_strength_of_ttype).is_some_and(|s| s.narrow().is_some()) => {
                let rule = crate::btw::intl_icu_ttype(it).and_then(crate::coll::icu_strength_of_ttype).and_then(|s| s.narrow());
                rule.map_or(field as u32, |n| n.key_length(field as u32)).min(MAX_KEY)
            }
            // an ICU collation's: six bytes a character (`unicodeKeyLength`)
            it if crate::btw::intl_icu_ttype(it).is_some() => (field as u32 / 4 * 6).min(MAX_KEY).max(field as u32),
            _ => field as u32,
        }
    };
    let length = if segs.len() == 1 {
        seg(segs[0].0, segs[0].1) + prefix
    } else {
        // STUFF_COUNT 4: each segment in groups of four with a marker byte
        segs.iter().map(|&(t, f)| (seg(t, f) + prefix).div_ceil(4) * 5).sum()
    };
    let null_ind = (!descending && segs.len() == 1) as u32;
    ((length + null_ind).div_ceil(8) * 8).min(u16::MAX as u32) as u16
}

/// One jump node of a page being written: the node it points at, as an
/// offset from the first node, and the key bytes it stores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JumpEntry {
    pub node: usize,
    pub prefix: u16,
    pub data: Vec<u8>,
}

/// The jump table of a page, built node by node as the engine's
/// `generate_jump_nodes` (btr.cpp:6750) does it without a split in
/// progress: a node that starts beyond the next interval mark gets a
/// jump node holding the part of its key it shares with its
/// predecessor (its own prefix bytes), compressed against the previous
/// jump node's key; the mark then moves on by one interval.
#[derive(Debug, Clone)]
pub struct JumpTable {
    interval: usize,
    mark: usize,
    key: Vec<u8>,
    pub entries: Vec<JumpEntry>,
    /// bytes the table takes on the page
    pub size: usize,
}

impl JumpTable {
    pub fn new(interval: u16) -> JumpTable {
        JumpTable { interval: interval as usize, mark: interval as usize, key: Vec::new(), entries: Vec::new(), size: 0 }
    }

    /// The table as it stood when [JumpTable::node] had been offered every
    /// node of the page before the one at `upto`: the page's own entries
    /// for them.
    pub fn resume(bp: &BtreePage, interval: u16, upto: usize) -> Option<JumpTable> {
        let mut table = JumpTable::new(interval);
        let mut at = BTR_NODES_OFFSET;
        for _ in 0..bp.jump_count {
            let j = read_jump_node(bp.bytes(), at)?;
            if j.offset as usize >= upto {
                break;
            }
            let data = bp.bytes().get(j.data_at..j.next_at)?.to_vec();
            table.key.truncate(j.prefix as usize);
            table.key.extend_from_slice(&data);
            table.size += jump_node_size(j.prefix, j.length);
            table.mark += table.interval;
            table.entries.push(JumpEntry { node: (j.offset as usize).checked_sub(bp.first_node())?, prefix: j.prefix, data });
            at = j.next_at;
        }
        Some(table)
    }

    /// What the node at `node` (offset from the first node), whose key
    /// begins with the `shared` bytes it has in common with the node
    /// before it, would add to the table: (prefix, bytes) or None.
    pub fn would_add(&self, node: usize, shared: &[u8]) -> Option<(u16, usize)> {
        if self.interval == 0 || node <= self.mark {
            return None;
        }
        let p = compute_prefix(&self.key, shared);
        Some((p as u16, jump_node_size(p as u16, (shared.len() - p) as u16)))
    }

    /// Offer a node that is not the page's terminator.
    pub fn node(&mut self, node: usize, shared: &[u8]) {
        let Some((p, bytes)) = self.would_add(node, shared) else {
            return;
        };
        self.entries.push(JumpEntry { node, prefix: p, data: shared[p as usize..].to_vec() });
        self.key.clear();
        self.key.extend_from_slice(shared);
        self.mark += self.interval;
        self.size += bytes;
    }

    /// The table's bytes for a page whose first node will sit at
    /// `first_node` (`BTR_SIZE` plus this table's size).
    pub fn encode(&self, first_node: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.size);
        for e in &self.entries {
            let (head, n) = jump_node_header(e.prefix, e.data.len() as u16, (first_node + e.node) as u16);
            out.extend_from_slice(&head[..n]);
            out.extend_from_slice(&e.data);
        }
        out
    }
}

/// What a page's jump table is and what [JumpTable] makes of the same
/// nodes: (the table's bytes on the page, the bytes regenerated, the
/// number of entries regenerated). Equal for a page whose table the
/// engine generated whole (`generate_jump_nodes`); a test compares
/// them over the engine's own pages.
pub fn regenerate_jump_table(bp: &BtreePage) -> Option<(Vec<u8>, Vec<u8>, usize)> {
    let bytes = bp.bytes();
    let first = bp.first_node();
    let mut table = JumpTable::new(bp.jump_interval);
    let mut key: Vec<u8> = Vec::new();
    let mut at = first;
    loop {
        let n = read_node(bytes, at, bp.level == 0)?;
        if n.is_end_level || n.is_end_bucket {
            break;
        }
        // the bytes shared with the previous node are still in `key`
        table.node(at - first, key.get(..n.prefix as usize)?);
        key.truncate(n.prefix as usize);
        key.extend_from_slice(bytes.get(n.data_at..n.data_at + n.length as usize)?);
        at = n.next_at;
    }
    // laid out where the page's own table is, whatever size that has
    Some((bytes.get(BTR_NODES_OFFSET..first)?.to_vec(), table.encode(first), table.entries.len()))
}

/// Check a page's jump table against its nodes, the way the engine
/// uses it (`find_node`, btr.cpp:5818): every entry points at the start
/// of a node (never the end-of-level marker), the entries are in page order,
/// and an entry's key - its data after the first `prefix` bytes of the
/// previous entry's key - is exactly the bytes its node shares with the
/// node before it. Ok(entries) or what is wrong.
pub fn check_jump_table(bp: &BtreePage) -> Result<usize, String> {
    let bytes = bp.bytes();
    let first = bp.first_node();
    // every node's offset, with the bytes it shares with its predecessor
    let mut shared: std::collections::HashMap<usize, Vec<u8>> = std::collections::HashMap::new();
    let mut key: Vec<u8> = Vec::new();
    let mut at = first;
    loop {
        let n = read_node(bytes, at, bp.level == 0).ok_or("a node does not decode")?;
        if n.is_end_level {
            break;
        }
        if n.is_end_bucket {
            // a split leaves a jump node on the marker it wrote (the node
            // generate_jump_nodes was told to break the page at)
            shared.insert(at, key.get(..n.prefix as usize).ok_or("the end marker's prefix is longer than the key before it")?.to_vec());
            break;
        }
        shared.insert(at, key.get(..n.prefix as usize).ok_or("a node's prefix is longer than the key before it")?.to_vec());
        key.truncate(n.prefix as usize);
        key.extend_from_slice(bytes.get(n.data_at..n.data_at + n.length as usize).ok_or("a node runs off the page")?);
        at = n.next_at;
    }
    let mut jump_key: Vec<u8> = Vec::new();
    let mut p = BTR_NODES_OFFSET;
    let mut last = 0usize;
    for i in 0..bp.jump_count as usize {
        let j = read_jump_node(bytes, p).ok_or(format!("jump node {} does not decode", i))?;
        if j.prefix as usize > jump_key.len() {
            return Err(format!("jump node {}: prefix {} of a {}-byte key", i, j.prefix, jump_key.len()));
        }
        jump_key.truncate(j.prefix as usize);
        jump_key.extend_from_slice(&bytes[j.data_at..j.next_at]);
        let off = j.offset as usize;
        if off <= last {
            return Err(format!("jump node {}: offset {} not after {}", i, off, last));
        }
        last = off;
        match shared.get(&off) {
            None => return Err(format!("jump node {}: offset {} is not the start of a node", i, off)),
            Some(s) if *s != jump_key => {
                return Err(format!("jump node {}: key of {} bytes, its node shares {} with the one before", i, jump_key.len(), s.len()))
            }
            _ => {}
        }
        p = j.next_at;
    }
    if p != first {
        return Err(format!("the jump table ends at {}, the nodes begin at {}", p, first));
    }
    Ok(bp.jump_count as usize)
}

/// Port of `IndexNode::readNode` (btn.h:111): decode the node at
/// `at`, returning None if the page ends mid-node.
#[inline]
pub fn read_node(page: &[u8], at: usize, leaf: bool) -> Option<IndexNode> {
    read_node_header(page, at, leaf).filter(|n| n.next_at <= page.len())
}

/// [read_node] before it asks whether the key bytes are on the page too.
#[inline(always)]
fn read_node_header(page: &[u8], at: usize, leaf: bool) -> Option<IndexNode> {
    let mut p = at;
    let first = *page.get(p)?;
    p += 1;
    let internal_flags = (first & 0xE0) >> 5;
    let mut number: u64 = (first & 0x1F) as u64;

    let mut node = IndexNode {
        is_end_level: internal_flags == BTN_END_LEVEL,
        is_end_bucket: internal_flags == BTN_END_BUCKET,
        ..Default::default()
    };
    if node.is_end_level {
        node.data_at = p;
        node.next_at = p;
        return Some(node);
    }

    // varint record number: 5 bits in the first byte, then 7-bit
    // continuation bytes at shifts 5/12/19/26 - and a FIFTH byte that
    // carries all 8 of its bits at shift 33 and ends the number ("allow
    // 41 bit", btn.h). Masking that byte to 7 bits like the others lost
    // bit 40: a record number of 2^40 read back as 0 (measured against
    // the engine's readNode, 2026-12-13).
    let mut shift = 5;
    loop {
        let b = *page.get(p)? as u64;
        p += 1;
        if shift == 33 {
            number |= (b & 0xFF) << 33;
            break;
        }
        number |= (b & 0x7F) << shift;
        if b < 128 {
            break;
        }
        shift += 7;
    }
    node.record_number = number;

    if !leaf {
        // varint page number, shifts 0/7/14/21/28 (btn.h:190-214)
        let mut pn: u32 = 0;
        let mut shift = 0;
        loop {
            let b = *page.get(p)? as u32;
            p += 1;
            if shift == 28 {
                pn |= (b & 0x0F) << 28;
                break;
            }
            pn |= (b & 0x7F) << shift;
            if b < 128 {
                break;
            }
            shift += 7;
        }
        node.page_number = pn;
    }

    // prefix: up to 14 bits (btn.h:217-231)
    if internal_flags != BTN_ZERO_PREFIX_ZERO_LENGTH {
        let b = *page.get(p)? as u16;
        p += 1;
        node.prefix = b & 0x7F;
        if b & 0x80 != 0 {
            let b2 = *page.get(p)? as u16;
            p += 1;
            node.prefix |= (b2 & 0x7F) << 7;
        }
    }

    // length: flag-encoded 0/1, else up to 14 bits (btn.h:234-255)
    node.length = match internal_flags {
        BTN_ZERO_LENGTH | BTN_ZERO_PREFIX_ZERO_LENGTH => 0,
        BTN_ONE_LENGTH => 1,
        _ => {
            let b = *page.get(p)? as u16;
            p += 1;
            let mut len = b & 0x7F;
            if b & 0x80 != 0 {
                let b2 = *page.get(p)? as u16;
                p += 1;
                len |= (b2 & 0x7F) << 7;
            }
            len
        }
    };

    node.data_at = p;
    node.next_at = p + node.length as usize;
    Some(node)
}

/// Find a relation's index root page by scanning (catalog-free, like
/// the pointer-page scan).
pub fn find_index_root<'a>(
    file: &'a crate::Image,
    page_size: usize,
    relation: u16,
) -> Option<IndexRootPage<'a>> {
    // the index root pages the page-kind index knows ([crate::memo]) -
    // what filtering `file.pages()` on the type byte finds, in the same
    // order, without walking the whole file once per lookup (a fifth of
    // a correlated EXISTS probed through an index)
    let _ = page_size;
    let page = file.page(crate::memo::root_of(file, relation)?)?;
    IndexRootPage::decode(page).filter(|irt| irt.relation == relation)
}

/// Walk one index's leaf level in order, yielding `(key, recno)` with
/// keys reconstructed by prefix decompression. Descends the leftmost
/// spine from the root, then follows `btr_sibling`; a page's walk
/// stops at END_BUCKET (the sibling continues the level) and the
/// level ends at END_LEVEL.
pub fn walk_index_leaves(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    index_id: u8,
) -> Option<Vec<(Vec<u8>, u64)>> {
    let root_no = find_index_root(file, page_size, relation)?
        .entry(index_id)?
        .root_page;
    if root_no == 0 {
        return None;
    }
    let get = |no: u32| crate::page_at(file, page_size, no).and_then(BtreePage::decode);

    // descend to the leftmost leaf
    let mut page = get(root_no)?;
    while page.level > 0 {
        let node = read_node(page.bytes(), page.first_node(), false)?;
        page = get(node.page_number)?;
    }

    let mut out = Vec::new();
    let mut key: Vec<u8> = Vec::new();
    loop {
        let bytes = page.bytes();
        let mut at = page.first_node();
        loop {
            let node = read_node(bytes, at, true)?;
            if node.is_end_level {
                return Some(out);
            }
            if node.is_end_bucket {
                break;
            }
            key.truncate(node.prefix as usize);
            key.extend_from_slice(&bytes[node.data_at..node.data_at + node.length as usize]);
            out.push((key.clone(), node.record_number));
            at = node.next_at;
        }
        if page.sibling == 0 {
            return Some(out);
        }
        page = get(page.sibling)?;
    }
}

/// Descend the tree to `key` and collect the record numbers of every
/// leaf entry whose key EQUALS it - a port of the retrieval half of
/// `BTR_lookup`/`BTR_find_page` (btr.cpp), where `walk_index_leaves`
/// is the whole-level walk.
///
/// This is what makes a retrieval INDEX-DRIVEN rather than a scan: the
/// tree is descended once per level, and only the leaf pages holding
/// the key are read. What it returns is a set of CANDIDATES, never an
/// answer: index entries survive the rows they describe (an UPDATE adds
/// the new key and leaves the old one for garbage collection, a DELETE
/// removes nothing), so the caller must fetch each record and apply the
/// predicate. That is the engine's own arrangement, and it is why a
/// stale entry costs a wasted fetch rather than a wrong row.
///
/// Duplicates may span pages, so the sibling chain is followed while
/// the key still matches.
pub fn lookup_key(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    index_id: u8,
    key: &[u8],
    descending: bool,
) -> Option<Vec<(Vec<u8>, u64)>> {
    lookup_range(
        file,
        page_size,
        relation,
        index_id,
        Some((key, true)),
        Some((key, true)),
        descending,
    )
}

/// Descend to `lo` and walk the leaf level to `hi`, collecting record
/// numbers - the retrieval half of `BTR_lookup`/`BTR_find_page`
/// (btr.cpp), where `walk_index_leaves` is the whole-level walk.
///
/// Each bound is `(key, inclusive)`; `None` means unbounded on that
/// side. An EQUALITY is the degenerate case where both bounds are the
/// same key, inclusive, which is why there is one function here rather
/// than two - the descent and the stop condition are the part that is
/// easy to get subtly wrong.
///
/// This is what makes a retrieval INDEX-DRIVEN rather than a scan: the
/// tree is descended once per level, and only the leaf pages inside the
/// range are read.
///
/// What it returns is a set of CANDIDATES, never an answer - each as
/// `(key, record number)`. Index entries survive the rows they describe:
/// an UPDATE adds the new key and LEAVES THE OLD ONE for garbage
/// collection, and a DELETE removes nothing. So the caller must fetch
/// each record and check TWO things, not one:
///
///   - the predicate, as it would over a full scan; and
///   - that the record STILL CARRIES THIS KEY.
///
/// The second is not optional. A record whose key changed is named by
/// BOTH entries, and if a range covers both it is fetched twice and, in
/// a navigating retrieval, appears at the OLD key's position. The
/// predicate cannot catch either - the row genuinely matches. That is
/// why the key travels back with the record number.
///
/// The key encoding is ORDER-PRESERVING (that is what `compress` is
/// for), so a byte range IS a value range - for an ASCENDING index. A
/// descending one complements its keys, so its caller must hand the
/// bounds over already swapped.
/// The range lookup, DELIVERED one entry at a time to a callback that can
/// END the walk - the callback returns `false` to stop. A navigated
/// `FIRST n` wants the first n entries in key order and nothing more, and
/// building the whole candidate Vec to read ten of them is O(candidates)
/// where the answer is O(n): over a 200,000-row index the eager walk cost
/// 10 ms to answer a `FIRST 10`. [lookup_range] is this, collected.
///
/// `Some(())` when the walk finished or the callback stopped it; `None` on
/// a decode failure or a missing index - the same cases [lookup_range]
/// answers `None` for. The key handed to the callback is BORROWED for the
/// call only (it is rebuilt in place per entry), so a callback that keeps
/// it must copy it.
#[allow(clippy::too_many_arguments)]
pub fn for_each_in_range(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    index_id: u8,
    lo: Option<(&[u8], bool)>,
    hi: Option<(&[u8], bool)>,
    descending: bool,
    mut f: impl FnMut(&[u8], u64) -> bool,
) -> Option<()> {
    // A DESCENDING index stores its keys COMPLEMENTED, so they are laid
    // out in descending VALUE order and plain `memcmp` almost reads
    // them - except where one key is a byte PREFIX of another, which
    // ordinary comparison pads with 0x00 and the engine pads with 0xFF.
    // That is not a text-only corner: an INTEGER key is zero-chopped, so
    // 2's key `c0` IS a prefix of 3's `c008`, and complemented `3f` is a
    // prefix of `3ff7`. Both recorded misses - an equality on a
    // descending text index finding NOTHING, and one on a descending
    // integer index missing rows - are this one comparison.
    //
    // The rule is `btw::key_cmp_desc`, which is the rule the WRITE side
    // orders nodes by; asking for it here rather than restating it is
    // what keeps the two halves from drifting apart.
    let kcmp = |a: &[u8], b: &[u8]| -> std::cmp::Ordering {
        if descending {
            crate::btw::key_cmp_desc(a, b)
        } else {
            a.cmp(b)
        }
    };
    let root_no = find_index_root(file, page_size, relation)?
        .entry(index_id)?
        .root_page;
    if root_no == 0 {
        return None;
    }
    let get = |no: u32| crate::page_at(file, page_size, no).and_then(BtreePage::decode);

    // Descend: on each non-leaf page take the LAST node whose key is
    // <= the lower bound (the leftmost node otherwise), which is the
    // child whose range can hold it. With no lower bound the descent is
    // down the leftmost spine, which is where `walk_index_leaves`
    // starts too.
    // (an ascending index is searched for its lower bound by [seek])
    let sought = |page: &BtreePage| lo.filter(|_| !descending).map(|(lo_key, _)| (seek(page, lo_key), lo_key));
    let mut page = get(root_no)?;
    while page.level > 0 {
        if let Some((found, _)) = sought(&page) {
            match found?.child {
                Some(next) => page = get(next)?,
                None if page.sibling != 0 => page = get(page.sibling)?,
                None => return Some(()),
            }
            continue;
        }
        let bytes = page.bytes();
        let (mut at, mut node_key) = (page.first_node(), Vec::new());
        let mut chosen: Option<u32> = None;
        loop {
            let node = read_node(bytes, at, false)?;
            if node.is_end_level || node.is_end_bucket {
                break;
            }
            node_key.truncate(node.prefix as usize);
            node_key.extend_from_slice(&bytes[node.data_at..node.data_at + node.length as usize]);
            if let Some((lo_key, _)) = lo {
                // STRICTLY LESS, and that word is the whole of it. A
                // non-leaf node's key is the LOWEST key of its child
                // page, so when one value's duplicates span several leaf
                // pages, SEVERAL non-leaf nodes carry that same key.
                // Advancing while `key <= target` lands on the LAST of
                // them and skips every earlier page that also holds it -
                // which loses rows silently, because they never become
                // candidates for the predicate to judge. The child that
                // can contain the FIRST occurrence is the last one whose
                // key is strictly less than the target (or the leftmost,
                // when even that is not less).
                if chosen.is_some()
                    && kcmp(node_key.as_slice(), lo_key) != std::cmp::Ordering::Less
                {
                    break;
                }
            } else if chosen.is_some() {
                break; // unbounded below: the leftmost child
            }
            chosen = Some(node.page_number);
            at = node.next_at;
        }
        match chosen {
            Some(next) => page = get(next)?,
            None if page.sibling != 0 => {
                page = get(page.sibling)?;
                continue;
            }
            None => return Some(()),
        }
    }

    // Walk the leaf level, keeping what the bounds admit and stopping
    // at the first key past the upper one - the first leaf from the lower
    // bound's place in it, its siblings from their first node.
    let mut first_at = usize::MAX;
    let mut leaf_key: Vec<u8> = Vec::new();
    if let Some((found, lo_key)) = sought(&page) {
        let found = found?;
        first_at = found.at;
        leaf_key.extend_from_slice(&lo_key[..found.prefix]);
    }
    loop {
        let bytes = page.bytes();
        let mut at = std::mem::replace(&mut first_at, usize::MAX);
        if at == usize::MAX {
            at = page.first_node();
        }
        loop {
            let node = read_node(bytes, at, true)?;
            if node.is_end_level {
                return Some(());
            }
            if node.is_end_bucket {
                break;
            }
            leaf_key.truncate(node.prefix as usize);
            leaf_key.extend_from_slice(&bytes[node.data_at..node.data_at + node.length as usize]);
            if let Some((hi_key, incl)) = hi {
                let past = match kcmp(leaf_key.as_slice(), hi_key) {
                    std::cmp::Ordering::Greater => true,
                    std::cmp::Ordering::Equal => !incl,
                    std::cmp::Ordering::Less => false,
                };
                if past {
                    return Some(());
                }
            }
            let admitted = match lo {
                None => true,
                Some((lo_key, incl)) => match kcmp(leaf_key.as_slice(), lo_key) {
                    std::cmp::Ordering::Less => false,
                    std::cmp::Ordering::Equal => incl,
                    std::cmp::Ordering::Greater => true,
                },
            };
            if admitted {
                // the KEY travels with the record number: an entry
                // outlives the version that put it there, so the caller
                // has to be able to ask whether the record it names
                // still carries this key. A callback that returns `false`
                // has all it wants - the walk ENDS rather than reading the
                // rest of the level and handing it back.
                if !f(leaf_key.as_slice(), node.record_number) {
                    return Some(());
                }
            }
            at = node.next_at;
        }
        if page.sibling == 0 {
            return Some(());
        }
        page = get(page.sibling)?;
    }
}

/// [for_each_in_range] over the whole index, from its LAST entry to its
/// first: the highest keys of an ascending index. The left siblings are
/// only trusted where their own right sibling is the page come from;
/// `None` there, and on a decode failure.
pub fn for_each_from_end(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    index_id: u8,
    mut f: impl FnMut(&[u8], u64) -> bool,
) -> Option<()> {
    let root_no = find_index_root(file, page_size, relation)?.entry(index_id)?.root_page;
    if root_no == 0 {
        return None;
    }
    // (no more pages than the file has: a damaged chain may go round)
    let left = std::cell::Cell::new(file.num_pages() + 1);
    let get = |no: u32| {
        left.set(left.get().checked_sub(1)?);
        crate::page_at(file, page_size, no).and_then(BtreePage::decode)
    };
    let mut no = root_no;
    let mut page = get(no)?;
    loop {
        // the level's last page
        while page.sibling != 0 {
            no = page.sibling;
            page = get(no)?;
        }
        if page.level == 0 {
            break;
        }
        let mut at = page.first_node();
        let mut last = None;
        loop {
            let node = read_node(page.bytes(), at, false)?;
            if node.is_end_level || node.is_end_bucket {
                break;
            }
            last = Some(node.page_number);
            at = node.next_at;
        }
        no = last?;
        page = get(no)?;
    }
    let mut key: Vec<u8> = Vec::new();
    loop {
        let bytes = page.bytes();
        // (the keys one after another, and where each ends)
        let mut keys: Vec<u8> = Vec::new();
        let mut entries: Vec<(usize, u64)> = Vec::new();
        let mut at = page.first_node();
        key.clear();
        loop {
            let node = read_node(bytes, at, true)?;
            if node.is_end_level || node.is_end_bucket {
                break;
            }
            key.truncate(node.prefix as usize);
            key.extend_from_slice(&bytes[node.data_at..node.data_at + node.length as usize]);
            keys.extend_from_slice(&key);
            entries.push((keys.len(), node.record_number));
            at = node.next_at;
        }
        for i in (0..entries.len()).rev() {
            let from = if i == 0 { 0 } else { entries[i - 1].0 };
            if !f(&keys[from..entries[i].0], entries[i].1) {
                return Some(());
            }
        }
        if page.left_sibling == 0 {
            return Some(());
        }
        let left = get(page.left_sibling)?;
        if left.sibling != no || left.level != 0 {
            return None;
        }
        no = page.left_sibling;
        page = left;
    }
}

/// [for_each_in_range], collected whole - the callers that want the entire
/// candidate list in hand (a bounded band, a non-navigating retrieval that
/// must sort its rows by record number before it fetches them).
#[allow(clippy::too_many_arguments)]
pub fn lookup_range(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    index_id: u8,
    lo: Option<(&[u8], bool)>,
    hi: Option<(&[u8], bool)>,
    descending: bool,
) -> Option<Vec<(Vec<u8>, u64)>> {
    let mut out = Vec::new();
    for_each_in_range(file, page_size, relation, index_id, lo, hi, descending, |key, recno| {
        out.push((key.to_vec(), recno));
        true
    })?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// setDrop clears the enforcing flags and keeps irt_descending (2182:
    /// a UNIQUE DESC index made inactive reads 0x0003, then 0x0002 once
    /// dropped - a writer still keying the tree must key it descending)
    #[test]
    fn a_dropped_slot_keeps_its_descending_flag() {
        let mut page = vec![0u8; 24 + 24];
        let flags = crate::btw::IRT_UNIQUE | crate::btw::IRT_DESCENDING | crate::btw::IRT_PRIMARY;
        page[24 + 18..24 + 20].copy_from_slice(&flags.to_le_bytes());
        page[24 + 20] = IRT_NORMAL;
        set_irt_drop(&mut page, 24);
        assert_eq!(crate::u16_at(&page, 24 + 18), crate::btw::IRT_DESCENDING);
        assert_eq!(page[24 + 20], IRT_DROP);
    }

    fn recnos_of(r: Option<Vec<(Vec<u8>, u64)>>) -> Vec<u64> {
        r.unwrap().into_iter().map(|(_, n)| n).collect()
    }

    /// The walk from the end is the walk from the start reversed, over a
    /// tree of several levels grown by inserts in no order, and stops
    /// where it is told to.
    #[test]
    fn the_walk_from_the_end_is_the_walk_reversed() {
        let page_size = 1024usize;
        let rel = 128u16;
        let mut file = vec![0u8; page_size * 8];
        file[page_size] = PageType::IndexRoot as u8;
        file[page_size + 16..page_size + 18].copy_from_slice(&rel.to_le_bytes());
        file[page_size + 18..page_size + 20].copy_from_slice(&1u16.to_le_bytes());
        let entry_at = page_size + 24;
        file[entry_at + 8..entry_at + 12].copy_from_slice(&2u32.to_le_bytes());
        file[entry_at + 20] = IRT_NORMAL;
        let mut file = crate::Image::from_bytes(&file, page_size);
        crate::btw::write_empty_root(&mut file, page_size, 2, rel, 0, 0).unwrap();
        let mut seen = Vec::new();
        assert!(for_each_from_end(&file, page_size, rel, 0, |_, n| { seen.push(n); true }).is_some() && seen.is_empty());
        for i in 0..60u32 {
            let n = i * 37 % 61;
            let key = [&[0xC0, n as u8][..], &[n as u8; 60][..]].concat();
            if crate::btw::insert_index_entry(&mut file, page_size, rel, 0, &key, n as u64, false, false).is_err() {
                break; // (no page left in this small file)
            }
        }
        let mut ahead = walk_index_leaves(&file, page_size, rel, 0).unwrap();
        assert!(ahead.len() > 12, "{}", ahead.len());
        ahead.reverse();
        let mut back = Vec::new();
        for_each_from_end(&file, page_size, rel, 0, |k, n| { back.push((k.to_vec(), n)); true }).unwrap();
        assert_eq!(ahead, back);
        let mut three = 0;
        for_each_from_end(&file, page_size, rel, 0, |_, _| { three += 1; three < 3 }).unwrap();
        assert_eq!(three, 3);
    }

    /// The retrieval half against the WRITE half: build a real index
    /// with `btw::insert_index_entry`, then ask `lookup_key` for keys
    /// that are there, keys that are not, and a key with duplicates.
    ///
    /// A round trip is the right shape here because the two halves are
    /// the two directions of one format: a descent that agreed with a
    /// hand-built page but not with the writer would be a test of the
    /// test.
    #[test]
    fn lookup_key_finds_what_the_writer_put_there() {
        let page_size = 1024usize;
        let rel = 128u16;
        // page 0 unused, page 1 the index root, page 2 the tree root
        let mut file = vec![0u8; page_size * 8];
        file[page_size] = PageType::IndexRoot as u8;
        file[page_size + 16..page_size + 18].copy_from_slice(&rel.to_le_bytes());
        file[page_size + 18..page_size + 20].copy_from_slice(&1u16.to_le_bytes()); // irt_count
        // one index entry: id 0, root page 2 (irt_page_num @8 of the slot)
        let entry_at = page_size + 24;
        file[entry_at + 8..entry_at + 12].copy_from_slice(&2u32.to_le_bytes());
        file[entry_at + 20] = IRT_NORMAL;
        let mut file = crate::Image::from_bytes(&file, page_size);
        crate::btw::write_empty_root(&mut file, page_size, 2, rel, 0, 0).unwrap();

        let key = |n: u8| vec![0xC0, n];
        for (n, recno) in [(1u8, 10u64), (3, 30), (5, 50), (3, 31), (7, 70)] {
            crate::btw::insert_index_entry(&mut file, page_size, rel, 0, &key(n), recno, false, false)
                .unwrap();
        }

        // a key with one entry
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(5), false)), vec![50]);
        // the first and the last, which are where a descent goes wrong
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(1), false)), vec![10]);
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(7), false)), vec![70]);
        // DUPLICATES come back together, in record-number order
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(3), false)), vec![30, 31]);
        // a key that is not there is an EMPTY answer, not a nearby one -
        // returning the neighbour is how an index lookup invents rows
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(4), false)), Vec::<u64>::new());
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(0), false)), Vec::<u64>::new());
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(9), false)), Vec::<u64>::new());
        // and the whole level still walks, so the two agree
        let all = walk_index_leaves(&file, page_size, rel, 0).unwrap();
        assert_eq!(all.len(), 5);
        assert_eq!(all.first().map(|(_, r)| *r), Some(10));
    }

    /// A page the writer fills carries the JUMP TABLE the engine would
    /// generate over its nodes: an entry for each node that starts past
    /// the next interval mark, holding the bytes that node shares with
    /// its predecessor. The table is checked the way the engine reads
    /// it, the lookups still find every key behind it, and a second
    /// generation over the page's nodes gives the same bytes.
    #[test]
    fn the_writer_lays_a_jump_table_over_its_nodes() {
        let page_size = 8192usize;
        let rel = 128u16;
        let mut file = vec![0u8; page_size * 8];
        file[page_size] = PageType::IndexRoot as u8;
        file[page_size + 16..page_size + 18].copy_from_slice(&rel.to_le_bytes());
        file[page_size + 18..page_size + 20].copy_from_slice(&1u16.to_le_bytes());
        let entry_at = page_size + 24;
        file[entry_at + 8..entry_at + 12].copy_from_slice(&2u32.to_le_bytes());
        file[entry_at + 20] = IRT_NORMAL;
        let mut file = crate::Image::from_bytes(&file, page_size);
        let interval = jump_interval(build_key_length(&[(1, 12)], false));
        assert_eq!(interval, 576); // 12 + the NULL byte, rounded to 16: 512 + 4 * 16
        crate::btw::write_empty_root(&mut file, page_size, 2, rel, 0, interval).unwrap();
        let key = |n: u32| format!("key {:05}", n * 7).into_bytes();
        // out of order, so the table is regenerated over a changing page
        for i in 0..1100u32 {
            let n = (i * 263) % 1100;
            crate::btw::insert_index_entry(&mut file, page_size, rel, 0, &key(n), n as u64, false, false).unwrap();
        }
        let page = crate::page_at(&file, page_size, 2).unwrap();
        let bp = BtreePage::decode(page).unwrap();
        assert_eq!((bp.level, bp.sibling), (0, 0), "still one leaf");
        assert_eq!(bp.jump_interval, 576);
        let count = check_jump_table(&bp).unwrap();
        assert_eq!(count, bp.jump_count as usize);
        // one a full interval of nodes, none for the first
        assert_eq!(count, (bp.length as usize - bp.first_node() - 1) / 576, "{} bytes of nodes", bp.length as usize - bp.first_node());
        assert!(count >= 5);
        let first = read_jump_node(page, BTR_NODES_OFFSET).unwrap();
        assert!(first.offset as usize > bp.first_node() + 576);
        let (on_page, again, n) = regenerate_jump_table(&bp).unwrap();
        assert_eq!((on_page, n), (again, count));
        for n in [0u32, 1, 550, 1099] {
            assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(n), false)), vec![n as u64]);
        }
        assert_eq!(walk_index_leaves(&file, page_size, rel, 0).unwrap().len(), 1100);
        // THE JUMP TABLE AS A START (BtreePage::jump_start): every key the
        // linear walk finds, found through it - each present key, the
        // absent ones between (the keys step by 7), a target a jump key is
        // a PREFIX of and one that is a prefix of a jump key, and ranges
        let all: Vec<(Vec<u8>, u64)> = {
            let mut v = Vec::new();
            for_each_in_range(&file, page_size, rel, 0, None, None, false, |k, r| {
                v.push((k.to_vec(), r));
                true
            })
            .unwrap();
            v
        };
        assert_eq!(all.len(), 1100);
        assert!(bp.jump_start(&key(1099)).is_some(), "a late key starts past the first node");
        let linear = |lo: &[u8], hi: &[u8]| -> Vec<u64> {
            all.iter().filter(|(k, _)| k.as_slice() >= lo && k.as_slice() <= hi).map(|(_, r)| *r).collect()
        };
        for n in 0..1100u32 {
            assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(n), false)), vec![n as u64], "key {}", n);
            let absent = format!("key {:05}", n * 7 + 3).into_bytes();
            assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &absent, false)), Vec::<u64>::new());
        }
        for (lo, hi) in [
            ("key 0", "key 1"),
            ("key 03", "key 04"),
            ("key 0350", "key 0351"),
            ("key 07", "key 07~"),
            ("key 076", "key 0770"),
            ("k", "key 00100"),
            ("key 05", "kez"),
        ] {
            let got = recnos_of(lookup_range(
                &file,
                page_size,
                rel,
                0,
                Some((lo.as_bytes(), true)),
                Some((hi.as_bytes(), true)),
                false,
            ));
            assert_eq!(got, linear(lo.as_bytes(), hi.as_bytes()), "[{}, {}]", lo, hi);
        }

        // the codec itself: sizes, both forms of prefix and length
        assert_eq!(jump_node_size(0, 0), 4);
        assert_eq!(jump_node_size(127, 127), 4 + 127);
        assert_eq!(jump_node_size(128, 128), 6 + 128);
        assert_eq!(jump_node_size(0x4000, 0), 6); // the engine's size counts a byte its writer never emits
        let (head, len) = jump_node_header(300, 5, 0x1234);
        assert_eq!(&head[..len], &[0xAC, 0x02, 0x05, 0x34, 0x12]);
        assert_eq!(read_jump_header(&head), (300, 5, 0x1234));
    }

    /// [seek] against the whole-level walk, over a tree of several levels:
    /// keys of any length (one a prefix of the next, long shared runs, many
    /// duplicates), and bounds that are keys, near keys, empty or absent.
    #[test]
    fn a_search_finds_what_the_whole_walk_does() {
        let page_size = 1024usize;
        let rel = 128u16;
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rnd = |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 20) as usize % n
        };
        for interval in [0u16, 64] {
            let mut file = vec![0u8; page_size * 400];
            // page 1 the page inventory, its first five taken; page 3 the
            // index root, page 4 the tree's
            file[page_size] = PageType::PageInventory as u8;
            file[page_size + 28..2 * page_size].fill(0xff);
            file[page_size + 28] = 0xe0;
            let root_at = 3 * page_size;
            file[root_at] = PageType::IndexRoot as u8;
            file[root_at + 16..root_at + 18].copy_from_slice(&rel.to_le_bytes());
            file[root_at + 18..root_at + 20].copy_from_slice(&1u16.to_le_bytes());
            let entry_at = root_at + 24;
            file[entry_at + 8..entry_at + 12].copy_from_slice(&4u32.to_le_bytes());
            file[entry_at + 20] = IRT_NORMAL;
            let mut file = crate::Image::from_bytes(&file, page_size);
            crate::btw::write_empty_root(&mut file, page_size, 4, rel, 0, interval).unwrap();
            let mut any_key = |rnd: &mut dyn FnMut(usize) -> usize| -> Vec<u8> {
                let mut k = [&b""[..], b"aaaa", b"aaaabbbbcccc", b"b"][rnd(4)].to_vec();
                for _ in 0..rnd(4) {
                    k.push([0u8, 1, b'a', b'b', 255][rnd(5)]);
                }
                k
            };
            let mut stored = 0;
            for recno in 0..20000u64 {
                let k = any_key(&mut rnd);
                crate::btw::insert_index_entry(&mut file, page_size, rel, 0, &k, recno, false, false).unwrap();
                stored += 1;
            }
            let all = walk_index_leaves(&file, page_size, rel, 0).unwrap();
            assert_eq!(all.len(), stored);
            let root = find_index_root(&file, page_size, rel).unwrap().entry(0).unwrap().root_page;
            let level = BtreePage::decode(crate::page_at(&file, page_size, root).unwrap()).unwrap().level;
            assert!(level >= 1, "{} levels over {} entries", level, stored);
            assert!(all.windows(2).all(|w| w[0].0 <= w[1].0));
            for _ in 0..600 {
                let (a, b) = (any_key(&mut rnd), any_key(&mut rnd));
                let (ai, bi) = (rnd(2) == 0, rnd(2) == 0);
                let lo = (rnd(8) != 0).then_some((a.as_slice(), ai));
                let hi = (rnd(8) != 0).then_some((b.as_slice(), bi));
                let want: Vec<(Vec<u8>, u64)> = all
                    .iter()
                    .filter(|(k, _)| lo.is_none_or(|(l, i)| k.as_slice() > l || i && k == l))
                    .filter(|(k, _)| hi.is_none_or(|(h, i)| k.as_slice() < h || i && k == h))
                    .cloned()
                    .collect();
                let got = lookup_range(&file, page_size, rel, 0, lo, hi, false).unwrap();
                assert_eq!(got, want, "{:?} .. {:?} of {} entries", lo, hi, stored);
            }
        }
    }

    /// The RANGE half, on the same writer-built tree: each bound is
    /// optional and each carries its own inclusivity, which is exactly
    /// where an off-by-one row lives.
    #[test]
    fn lookup_range_respects_both_bounds() {
        let page_size = 1024usize;
        let rel = 128u16;
        let mut file = vec![0u8; page_size * 8];
        file[page_size] = PageType::IndexRoot as u8;
        file[page_size + 16..page_size + 18].copy_from_slice(&rel.to_le_bytes());
        file[page_size + 18..page_size + 20].copy_from_slice(&1u16.to_le_bytes());
        let entry_at = page_size + 24;
        file[entry_at + 8..entry_at + 12].copy_from_slice(&2u32.to_le_bytes());
        file[entry_at + 20] = IRT_NORMAL;
        let mut file = crate::Image::from_bytes(&file, page_size);
        crate::btw::write_empty_root(&mut file, page_size, 2, rel, 0, 0).unwrap();

        let key = |n: u8| vec![0xC0, n];
        for n in [1u8, 3, 5, 7, 9] {
            crate::btw::insert_index_entry(
                &mut file, page_size, rel, 0, &key(n), n as u64 * 10, false, false,
            )
            .unwrap();
        }
        let range = |lo: Option<(u8, bool)>, hi: Option<(u8, bool)>| {
            let lk = lo.map(|(n, i)| (key(n), i));
            let hk = hi.map(|(n, i)| (key(n), i));
            lookup_range(
                &file,
                page_size,
                rel,
                0,
                lk.as_ref().map(|(k, i)| (k.as_slice(), *i)),
                hk.as_ref().map(|(k, i)| (k.as_slice(), *i)),
                false,
            )
            .unwrap()
            .into_iter()
            .map(|(_, r)| r)
            .collect::<Vec<u64>>()
        };

        // inclusivity, one bound at a time
        assert_eq!(range(Some((5, true)), None), vec![50, 70, 90]);
        assert_eq!(range(Some((5, false)), None), vec![70, 90]);
        assert_eq!(range(None, Some((5, true))), vec![10, 30, 50]);
        assert_eq!(range(None, Some((5, false))), vec![10, 30]);
        // both bounds, and a bound that falls BETWEEN two keys
        assert_eq!(range(Some((3, true)), Some((7, true))), vec![30, 50, 70]);
        assert_eq!(range(Some((4, true)), Some((6, true))), vec![50]);
        // unbounded both ways is the whole level
        assert_eq!(range(None, None), vec![10, 30, 50, 70, 90]);
        // past the ends, and CROSSED bounds - an empty answer, not a
        // wrapped one
        assert_eq!(range(Some((9, false)), None), Vec::<u64>::new());
        assert_eq!(range(None, Some((1, false))), Vec::<u64>::new());
        assert_eq!(range(Some((7, true)), Some((3, true))), Vec::<u64>::new());
        // and an equality is the degenerate range, which is what
        // `lookup_key` asks for
        assert_eq!(range(Some((5, true)), Some((5, true))), vec![50]);
        assert_eq!(recnos_of(lookup_key(&file, page_size, rel, 0, &key(5), false)), vec![50]);
    }

    // A DUPLICATE RUN THAT SPANS LEAF PAGES - the descent's page
    // boundary - is NOT tested here, and the reason is worth recording.
    // Building such a tree in memory means letting the writer SPLIT,
    // which needs a page-inventory page to allocate from; a hand-built
    // PIP produced a tree the writer then walked forever. The real
    // thing is covered end-to-end instead, by
    // qa/serve-real-index.sh's 6000-identical-key fixture against the
    // live engine - which is where the bug was found in the first
    // place, and where a single-page tree could never have found it.

    /// Every slot with a root page carries entries, whatever its state
    /// - a freshly engine-created index idles in irt_rollback (2) and a
    /// dropped one sits in irt_drop (6) with its tree still validated.
    /// Only an unused slot is skipped; a dropped index's flags come
    /// back cleared, which is what turns its uniqueness off.
    #[test]
    fn every_slot_with_a_root_page_carries_entries() {
        let page_size = 1024usize;
        let mut page = vec![0u8; page_size];
        page[0] = 6; // pag_root
        page[16..18].copy_from_slice(&128u16.to_le_bytes()); // irt_relation
        page[18..20].copy_from_slice(&4u16.to_le_bytes()); // irt_count
        // slot 3 is unused: no root page, state irt_unused
        for (slot, state, root) in [(0u8, 2u8, 100u32), (1, 3, 101), (2, IRT_DROP, 102), (3, 0, 0)] {
            let at = 24 + slot as usize * 24;
            page[at + 8..at + 12].copy_from_slice(&root.to_le_bytes());
            page[at + 20] = state;
            page[at + 21] = 1; // one key
        }
        let irt = IndexRootPage::decode(&page).expect("index root");
        let live: Vec<u8> = irt.live_entries().map(|e| e.id).collect();
        assert_eq!(live, vec![0, 1, 2], "the dropped index's tree is maintained too");
        assert_eq!(irt.entries().count(), 4, "every slot is still visible");
    }

    /// Hand-encode nodes per btn.h and decode them back.
    #[test]
    fn node_decode_matches_btn_h() {
        // leaf node: flags 0 (generic), recno 300 = 0b100101100:
        // low 5 bits = 0b01100 in byte0, continuation (300>>5)=9,
        // prefix 2, length 3, data "abc"
        let page = [
            0b000_01100u8,
            9,
            2,
            3,
            b'a',
            b'b',
            b'c',        // node
            0b001_00000, // END_LEVEL
        ];
        let n = read_node(&page, 0, true).unwrap();
        assert!(!n.is_end_level && !n.is_end_bucket);
        assert_eq!(n.record_number, 300);
        assert_eq!(n.prefix, 2);
        assert_eq!(n.length, 3);
        assert_eq!(&page[n.data_at..n.data_at + 3], b"abc");

        let end = read_node(&page, n.next_at, true).unwrap();
        assert!(end.is_end_level);
    }

    #[test]
    fn node_flag_encodings() {
        // BTN_ZERO_PREFIX_ZERO_LENGTH (3): recno 5, no prefix/length bytes
        let page = [0b011_00101u8, 0];
        let n = read_node(&page, 0, true).unwrap();
        assert_eq!(n.record_number, 5);
        assert_eq!((n.prefix, n.length), (0, 0));

        // BTN_ONE_LENGTH (5): recno 1, prefix 4, length 1, one data byte
        let page = [0b101_00001u8, 0, 4, b'z'];
        let n = read_node(&page, 0, true).unwrap();
        assert_eq!((n.prefix, n.length), (4, 1));
        assert_eq!(page[n.data_at], b'z');
    }

    #[test]
    fn nonleaf_node_reads_page_number() {
        // flags 4 (BTN_ZERO_LENGTH): recno 0, page number 200 (varint
        // 2 bytes: 0x80|72, 1), prefix 0
        let page = [0b100_00000u8, 0, 0xC8, 1, 0];
        let n = read_node(&page, 0, false).unwrap();
        assert_eq!(n.page_number, 200);
        assert_eq!(n.length, 0);
    }

    #[test]
    fn multibyte_recno_varint() {
        // recno = 1_000_000: bits = 0xF4240.
        // low5 = 0b00000; b1 = (1000000>>5)&0x7F | cont; ...
        let recno: u64 = 1_000_000;
        let mut bytes = vec![(recno & 0x1F) as u8];
        let mut rest = recno >> 5;
        loop {
            let mut b = (rest & 0x7F) as u8;
            rest >>= 7;
            if rest != 0 {
                b |= 0x80;
            }
            bytes.push(b);
            if rest == 0 {
                break;
            }
        }
        bytes.extend_from_slice(&[0, 0]); // prefix 0, length 0
        let n = read_node(&bytes, 0, true).unwrap();
        assert_eq!(n.record_number, recno);
    }
}

/// Proofs, for every input within the stated bound (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;

    /// Every node the engine's format can hold is read back as it was
    /// written: all 2^41 record numbers, all page numbers, every prefix
    /// and length below 2^14, leaf or not.
    #[kani::proof]
    #[kani::unwind(7)]
    fn a_node_header_is_read_as_written() {
        let (leaf, end_bucket): (bool, bool) = (kani::any(), kani::any());
        let (prefix, length): (u16, u16) = (kani::any(), kani::any());
        kani::assume(prefix < 1 << 14 && length < 1 << 14);
        let recno: i64 = kani::any();
        kani::assume(recno >= 0 && recno < 1 << 41);
        let page: u32 = kani::any();
        let (head, n) = node_header(leaf, false, end_bucket, prefix, length, recno, page);
        let node = read_node_header(&head[..n], 0, leaf).unwrap();
        assert!(!node.is_end_level);
        assert_eq!(node.is_end_bucket, end_bucket);
        assert_eq!(node.record_number, recno as u64);
        assert_eq!(node.page_number, if leaf { 0 } else { page });
        assert_eq!((node.prefix, node.length), (prefix, length));
        assert_eq!(node.data_at, n);
        assert_eq!(node.next_at, n + length as usize);
    }

    /// The node that ends a level is one byte, whatever else is asked of it.
    #[kani::proof]
    #[kani::unwind(7)]
    fn an_end_level_node_is_one_byte() {
        let (head, n) = node_header(kani::any(), true, kani::any(), kani::any(), kani::any(), kani::any(), kani::any());
        let node = read_node(&head[..n], 0, kani::any()).unwrap();
        assert!(n == 1 && node.is_end_level && !node.is_end_bucket && node.next_at == 1);
    }

    /// No bytes make the reader panic, loop or answer a node that runs
    /// off the page. (A node's header is at most 14 bytes.)
    #[kani::proof]
    #[kani::unwind(7)]
    fn read_node_is_total() {
        let page: [u8; 16] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= page.len());
        let at: usize = kani::any();
        if let Some(n) = read_node(&page[..len], at, kani::any()) {
            assert!(at < n.next_at && n.data_at <= n.next_at && n.next_at <= len);
        }
    }

    /// A jump node: every prefix and length below 2^14, every offset, in
    /// the size that was reserved for it.
    #[kani::proof]
    #[kani::unwind(4)]
    fn a_jump_node_header_is_read_as_written() {
        let (prefix, length, offset): (u16, u16, u16) = (kani::any(), kani::any(), kani::any());
        kani::assume(prefix < 1 << 14 && length < 1 << 14);
        let (head, n) = jump_node_header(prefix, length, offset);
        assert_eq!(read_jump_header(&head), (prefix, length, offset));
        assert_eq!(n + length as usize, jump_node_size(prefix, length));
    }

    #[kani::proof]
    #[kani::unwind(4)]
    fn read_jump_node_is_total() {
        let page: [u8; 8] = kani::any();
        let at: usize = kani::any();
        if let Some(j) = read_jump_node(&page, at) {
            assert!(at < j.data_at && j.data_at <= j.next_at && j.next_at <= page.len());
        }
    }

    /// Whatever count the root page claims. 76 bytes hold two entries.
    #[kani::proof]
    fn a_damaged_index_root_is_read_safely() {
        let mut bytes: [u8; 76] = kani::any();
        bytes[0] = PageType::IndexRoot as u8;
        let len: usize = kani::any();
        kani::assume(len <= bytes.len());
        if let Some(p) = IndexRootPage::decode(&bytes[..len]) {
            let id: u8 = kani::any();
            assert!(p.entry(id).is_none() || 24 + id as usize * 24 + 24 <= len);
        }
    }

    /// The header of an index page, and a read at wherever it says the nodes
    /// begin.
    #[kani::proof]
    #[kani::unwind(7)]
    fn a_short_btree_page_is_read_safely() {
        let mut bytes: [u8; 48] = kani::any();
        bytes[0] = PageType::Index as u8;
        let len: usize = kani::any();
        kani::assume(len <= bytes.len());
        if let Some(p) = BtreePage::decode(&bytes[..len]) {
            let _ = read_node(p.bytes(), p.first_node(), p.level == 0);
        }
    }
}
