//! WHERE A NEW RECORD GOES: dpm.epp's store path, converted function for
//! function - `DPM_store`, `locate_space`, `find_space`, `compress`,
//! `mark_full`, `extend_relation` - over pag.cpp's `PAG_allocate_pages`
//! (one page or an aligned extent of eight) and `ensureDiskSpace`.
//!
//! [crate::dml]'s insert puts a record on the first page with a gap. The
//! engine does not: it tries the page its last store succeeded on, then
//! walks the pointer pages from `ppg_min_space` past every slot marked
//! full, counts on each candidate the space it RESERVES for a back
//! version of every primary record there (`SPACE_FUDGE`), reuses the
//! first empty line that is not line 0, squeezes the page when the room
//! is there but scattered, and grows the relation by an extent once it
//! holds eight pages. A record number is `dpg_sequence * max_records +
//! line`, so every one of those rules decides the order a natural scan
//! returns the rows in - which is what this module exists to get right.
//!
//! The state the engine keeps beside the pages, per attachment
//! (`RelationPages::rel_last_free_pri_dp`, `rel_pri_data_space`,
//! `rel_slot_space`, `PageSpace::pipHighWater`, `pipWithExtent`), is
//! [Hints]: `Default` is a fresh attachment's.
//!
//! The same for a record CHANGED or ERASED ([modify], [erase]): the old
//! version goes behind it (`prepare_update`'s `DPM_store` of a
//! `DPM_secondary` record - beside its record if the page has room, the
//! room `SPACE_FUDGE` kept for it), the new one takes the record's line
//! (`DPM_update`, and `fragment` when the page cannot take it whole: the
//! head keeps the line, the tail goes to a later page), and an erase
//! that fits copies nothing at all (`DPM_chain`).
//!
//! `rewrite` is `VIO_update_in_place`'s page work - a transaction writing
//! again a record whose newest version is its own - with `DPM_delete`
//! (a line given up; an empty page leaving the relation, alone or as the
//! last of its extent) and `PAG_release_pages` under it.
//!
//! The garbage collector's page work is here too: `delete_version`
//! (`delete_record`), `backout` (`VIO_backout`, `DPM_backout`) and
//! `check_swept`; `ods::gc::sweep` decides what goes and these take it.
//!
//! A record longer than a page is `store_big_record`'s: its end goes,
//! a page's worth at a time, onto pages of its own, and the head that is
//! left is stored like any record. Not here: a blob's page.

use crate::data::DPG_RPT_OFFSET;
use crate::dml::{pages_per_scn, pip_page_no, InsertOutcome};
use crate::format::data_pages_per_pp;
use crate::pages::PageType;
use crate::pip::PIP_BITS_OFFSET;
use crate::{u16_at, u32_at, Image};

const PAGES_IN_EXTENT: u32 = 8;
/// `ROUNDUP(RHDF_SIZE, ODS_ALIGNMENT) + sizeof(data_page::dpg_repeat)`
const SPACE_FUDGE: usize = 28;
/// pag.cpp: `MIN_EXTEND_BYTES`
const MIN_EXTEND_BYTES: usize = 128 * 1024;

const DPG_ORPHAN: u8 = 0x01;
const DPG_FULL: u8 = 0x02;
const DPG_LARGE: u8 = 0x04;
const DPG_SWEPT: u8 = 0x08;
pub const DPG_SECONDARY: u8 = 0x10;

const PPG_EOF: u8 = 1;
const PPG_DP_FULL: u8 = 0x01;
const PPG_DP_LARGE: u8 = 0x02;
const PPG_DP_SWEPT: u8 = 0x04;
const PPG_DP_SECONDARY: u8 = 0x08;
const PPG_DP_EMPTY: u8 = 0x10;
const PPG_DP_RESERVED: u8 = 0x20;

// rhd_flags the reservation looks at: deleted, chain, fragment, blob
const RHD_NO_RESERVE: u16 = 1 | 2 | 4 | 16;
/// ods.h: `hdr_no_reserve`
const HDR_NO_RESERVE: u16 = 0x8;

// pointer_page: ppg_sequence @16, ppg_next @20, ppg_count @24,
// ppg_relation @26, ppg_min_space @28, ppg_page @32, the bits after the
// slot vector's whole capacity
const PPG_PAGE: usize = 32;

/// What an attachment remembers between two stores.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Hints {
    /// `rel_last_free_pri_dp`: the data page the last store found room on
    pub last_free_pri_dp: u32,
    /// `rel_pri_data_space`: the pointer page the search for room starts at
    pub pri_data_space: u32,
    /// `rel_sec_data_space`: the same for a back version
    pub sec_data_space: u32,
    /// `rel_slot_space`: the pointer page the search for a free slot starts at
    pub slot_space: u32,
    /// `PageSpace::pipHighWater`: the first PIP with a free page
    pub pip_high_water: u32,
    /// `PageSpace::pipWithExtent`: the first PIP with a free extent
    pub pip_with_extent: u32,
}

fn roundup(n: usize) -> usize {
    (n + 3) & !3
}

fn put16(page: &mut [u8], at: usize, v: u16) {
    page[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put32(page: &mut [u8], at: usize, v: u32) {
    page[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// `get_pointer_page`: the relation's pointer page of one sequence.
fn pointer_page_no(file: &Image, rel: u16, sequence: u32) -> Option<u32> {
    // (read here as well, so that what is computed from it depends on it)
    crate::memo::pointer_of(file, rel, sequence).filter(|&n| file.page(n).is_some())
}

fn page<'a>(file: &'a Image, page_size: usize, n: u32) -> Result<&'a [u8], String> {
    crate::page_at(file, page_size, n).ok_or_else(|| format!("page {} outside the file", n))
}

fn page_mut<'a>(file: &'a mut Image, page_size: usize, n: u32) -> Result<&'a mut [u8], String> {
    crate::page_mut(file, page_size, n).ok_or_else(|| format!("page {} outside the file", n))
}

/// `DPM_store` for a primary record: `image` is the record as its format
/// lays it out; it is compressed, padded to a fragment header's length
/// and put where the engine would put it.
pub fn store(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    format_no: u8,
    image: &[u8],
    tx: u32,
    hints: &mut Hints,
) -> Result<InsertOutcome, String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    let (page_no, slot) = store_as(file, page_size, rel, true, 0, (tx, 0, format_no), image, hints)?;
    Ok(InsertOutcome { tx_id: tx as u64, page_no, slot })
}

/// `DPM_store` whole: a primary record (`DPM_primary`) or a piece of one
/// (`DPM_other`, on a page not before `floor`), and `store_big_record`
/// when it is longer than a page - the END of the record is cut off, a
/// page's worth at a time, onto pages of its own (orphans: no pointer
/// page names them, the record's chain does), until what is left fits a
/// page beside other records; that head is stored last.
#[allow(clippy::too_many_arguments)]
fn store_as(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    primary: bool,
    floor: u32,
    (tx, rflags, format_no): (u32, u16, u8),
    image: &[u8],
    hints: &mut Hints,
) -> Result<(u32, u16), String> {
    use crate::data::{flags, RHDF_DATA_OFFSET, RHD_DATA_OFFSET};
    let kind = if primary { None } else { Some(0) };
    let (mut size, mut runs) = crate::sqz::store_runs(image);
    let page_room = page_size - (DPG_RPT_OFFSET + 4);
    if size <= page_room - RHD_DATA_OFFSET {
        let (pf, pdata) = crate::dml::packed_piece(image);
        let rec = crate::dml::fill_to_rhdf(crate::dml::rhd_bytes(tx, 0, 0, rflags | pf, format_no, &pdata));
        let (page_no, slot, offset) = locate_space(file, page_size, rel, rec.len(), kind, floor, hints)?;
        let p = page_mut(file, page_size, page_no)?;
        p[offset..offset + rec.len()].copy_from_slice(&rec);
        if p[1] & DPG_SWEPT != 0 {
            p[1] &= !DPG_SWEPT;
            mark_full(file, page_size, rel, page_no, hints)?;
        }
        return Ok((page_no, slot));
    }
    // store_big_record: tail pages first, from the end
    let mut end = image.len();
    let mut prior = 0u32;
    let mut header_size = RHD_DATA_OFFSET; // the LAST piece has no pointer on
    loop {
        let max_data = page_room - header_size;
        let dp = allocate_pages(file, page_size, 1, false, hints)?;
        let taken = crate::sqz::truncate_tail(&mut runs, &mut size, max_data);
        let start = end - taken;
        let (tf, tdata) = crate::dml::packed_piece(&image[start..end]);
        let p = page_mut(file, page_size, dp)?;
        p.fill(0);
        p[0] = PageType::Data as u8;
        p[1] = DPG_ORPHAN | DPG_FULL;
        put32(p, 12, dp);
        put16(p, 20, rel);
        put16(p, 22, 1);
        let at = DPG_RPT_OFFSET + 4;
        put16(p, DPG_RPT_OFFSET, at as u16);
        put16(p, DPG_RPT_OFFSET + 2, (tdata.len() + header_size) as u16);
        put16(p, at + 10, flags::FRAGMENT | tf | if prior != 0 { flags::INCOMPLETE } else { 0 });
        if prior != 0 {
            put32(p, at + 16, prior);
        }
        p[at + header_size..at + header_size + tdata.len()].copy_from_slice(&tdata);
        end = start;
        prior = dp;
        header_size = RHDF_DATA_OFFSET;
        if size <= page_room - header_size {
            break;
        }
    }
    // what is left fits a page: the head, somewhere
    let (page_no, slot, offset) = locate_space(file, page_size, rel, RHDF_DATA_OFFSET + size, kind, floor, hints)?;
    let mut data = vec![0u8; size];
    let hf = if runs.is_empty() {
        data.copy_from_slice(&image[..end]);
        flags::NOT_PACKED
    } else {
        crate::sqz::encode_runs(&runs, image, &mut data).ok_or("record length inconsistent (178)")?;
        0
    };
    let head = crate::dml::rhdf_bytes(tx, 0, 0, flags::INCOMPLETE | flags::LARGE | rflags | hf, format_no, prior, 0, &data);
    let p = page_mut(file, page_size, page_no)?;
    // (the three bytes before rhdf_f_page are not the engine's to write)
    p[offset..offset + 13].copy_from_slice(&head[..13]);
    p[offset + 16..offset + head.len()].copy_from_slice(&head[16..]);
    let mut mark = false;
    if p[1] & DPG_SWEPT != 0 {
        p[1] &= !DPG_SWEPT;
        mark = true;
    }
    if p[1] & DPG_LARGE == 0 {
        p[1] |= DPG_LARGE;
        mark = true;
    }
    if mark {
        mark_full(file, page_size, rel, page_no, hints)?;
    }
    Ok((page_no, slot))
}

/// [store] as an attachment's FIRST store into the relation (nothing
/// remembered from an earlier one), for a writer that keeps no state
/// between statements.
pub fn store_first(file: &mut Image, page_size: usize, rel: u16, format_no: u8, image: &[u8], tx: u32) -> Result<InsertOutcome, String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    store(file, page_size, rel, format_no, image, tx, &mut Hints::default())
}

/// [modify] for a writer that keeps no state between statements.
#[allow(clippy::too_many_arguments)]
///
/// A record whose newest version is this transaction's own, in the same
/// format, gets no further version: it is written again where it lies
/// (`VIO_modify`: `rpb_transaction_nr == tra_number` and the format
/// unchanged -> `VIO_update_in_place`).
pub fn modify_first(file: &mut Image, page_size: usize, rel: u16, tx: u32, page_no: u32, slot: u16, image: &[u8], format_no: u8) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, page_no);
    let file: &mut crate::Image = &mut own;
    if own_version(file, page_size, page_no, slot, tx) == Some(format_no) {
        return rewrite(file, page_size, rel, page_no, slot, Some(image), format_no, &mut Hints::default());
    }
    modify(file, page_size, rel, tx, page_no, slot, image, format_no, &mut Hints::default())
}

/// The format of the version on a line if `tx` wrote it and it is a
/// record there to be written again - not a deleted stub, not under a
/// long transaction number.
fn own_version(file: &Image, page_size: usize, page_no: u32, slot: u16, tx: u32) -> Option<u8> {
    use crate::data::flags as f;
    let p = page(file, page_size, page_no).ok()?;
    let at = u16_at(p, DPG_RPT_OFFSET + slot as usize * 4) as usize;
    if slot >= u16_at(p, 22) || at == 0 || u32_at(p, at) != tx || tx == 0 {
        return None;
    }
    (u16_at(p, at + 10) & (f::DELETED | f::LONG_TRANUM | f::CHAIN | f::FRAGMENT | f::BLOB) == 0).then(|| p[at + 12])
}

/// [erase] of several records, for a writer that keeps no state between
/// statements.
pub fn erase_first(file: &mut Image, page_size: usize, rel: u16, targets: &[(u32, u16)], tx: u32) -> Result<crate::dml::DmlOutcome, String> {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    if targets.is_empty() {
        return Ok(crate::dml::DmlOutcome { tx_id: 0, affected: 0 });
    }
    let mut hints = Hints::default();
    for &(page_no, slot) in targets {
        // (`VIO_erase`: its own version is rewritten as a deleted one)
        match own_version(file, page_size, page_no, slot, tx) {
            Some(format) => rewrite(file, page_size, rel, page_no, slot, None, format, &mut hints)?,
            None => erase(file, page_size, rel, tx, page_no, slot, &mut hints)?,
        }
    }
    Ok(crate::dml::DmlOutcome { tx_id: tx as u64, affected: targets.len() })
}

/// `locate_space`: for a primary record (`DPM_primary`) the page of the
/// last store, for a back version (`DPM_secondary`, `secondary` = its
/// record's page) that page; then every page of the right kind the
/// pointer pages do not call full, then a new one.
fn locate_space(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    size: usize,
    secondary: Option<u32>,
    floor: u32,
    hints: &mut Hints,
) -> Result<(u32, u16, usize), String> {
    let capacity = data_pages_per_pp(page_size) as usize;
    let primary = secondary.is_none();
    // a back version goes beside its record if it can
    if let Some(dp) = secondary.filter(|&dp| dp != 0) {
        if let Some((slot, offset)) = find_space(file, page_size, rel, dp, size, false, hints)? {
            return Ok((dp, slot, offset));
        }
    }
    if primary && hints.last_free_pri_dp != 0 {
        let dp = hints.last_free_pri_dp;
        let ok = crate::page_at(file, page_size, dp).is_some_and(|p| {
            p[0] == PageType::Data as u8
                && p[1] & (DPG_ORPHAN | DPG_SECONDARY) == 0
                && u16_at(p, 20) == rel
                && u16_at(p, 22) > 0
        });
        if ok {
            if let Some((slot, offset)) = find_space(file, page_size, rel, dp, size, true, hints)? {
                return Ok((dp, slot, offset));
            }
        }
        hints.last_free_pri_dp = 0;
    }

    let mut pp_sequence = if primary { hints.pri_data_space } else { hints.sec_data_space };
    loop {
        if primary {
            hints.pri_data_space = pp_sequence;
        } else {
            hints.sec_data_space = pp_sequence;
        }
        let pp = pointer_page_no(file, rel, pp_sequence)
            .ok_or("pointer page vanished from relation list in locate_space (254)")?;
        let mut slot = u16_at(page(file, page_size, pp)?, 28) as usize;
        loop {
            let (dp, bits) = {
                let p = page(file, page_size, pp)?;
                if slot >= u16_at(p, 24) as usize {
                    break;
                }
                (u32_at(p, PPG_PAGE + slot * 4), p[PPG_PAGE + capacity * 4 + slot])
            };
            // a record's pieces go to ascending pages
            if dp == 0 || bits & (PPG_DP_FULL | PPG_DP_RESERVED) != 0 || floor > dp {
                slot += 1;
                continue;
            }
            let mut secondary = bits & PPG_DP_SECONDARY != 0; // the PAGE's kind
            if bits & PPG_DP_EMPTY != 0 {
                // an empty page is whatever kind its first record makes it
                let b = &mut page_mut(file, page_size, pp)?[PPG_PAGE + capacity * 4 + slot];
                *b &= !(PPG_DP_EMPTY | PPG_DP_SECONDARY);
                if !primary {
                    *b |= PPG_DP_SECONDARY;
                }
                secondary = !primary;
            }
            if primary != secondary {
                if let Some((line, offset)) = find_space(file, page_size, rel, dp, size, primary, hints)? {
                    if primary {
                        hints.last_free_pri_dp = dp;
                    }
                    return Ok((dp, line, offset));
                }
            }
            slot += 1;
        }
        if page(file, page_size, pp)?[1] & PPG_EOF != 0 {
            break;
        }
        pp_sequence += 1;
    }

    // "Sigh. No space. Extend relation."
    for _ in 0..20 {
        let dp = extend_relation(file, page_size, rel, primary, hints)?;
        if let Some((line, offset)) = find_space(file, page_size, rel, dp, size, primary, hints)? {
            if primary {
                hints.last_free_pri_dp = dp;
            }
            return Ok((dp, line, offset));
        }
    }
    Err("cannot find free space (255)".into())
}

/// `find_space`: room for `size` bytes on one data page, or None - and
/// then the page is marked full, here and on its pointer page. Returns
/// the line and the offset the record goes to.
fn find_space(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    dp: u32,
    size: usize,
    primary: bool,
    hints: &mut Hints,
) -> Result<Option<(u16, usize)>, String> {
    let aligned = roundup(size);
    // hdr_flags @22
    let reserving = crate::page_at(file, page_size, 0).is_some_and(|h| u16_at(h, 22) & HDR_NO_RESERVE == 0);
    let (count, flags, mut space, mut slot, mut used) = {
        let p = page(file, page_size, dp)?;
        let count = u16_at(p, 22) as usize;
        if count > 0 && primary && p[1] & DPG_SECONDARY != 0 {
            // a primary record offered a secondary page: the pointer
            // page's flags are wrong - fix them, look elsewhere
            mark_full(file, page_size, rel, dp, hints)?;
            return Ok(None);
        }
        // the empty line to reuse, the high water mark, the space in use
        let (mut space, mut slot, mut used) = (page_size, 0usize, DPG_RPT_OFFSET + 4 * count);
        for i in 0..count {
            let at = DPG_RPT_OFFSET + i * 4;
            let (off, len) = (u16_at(p, at) as usize, u16_at(p, at + 2) as usize);
            if off != 0 {
                space = space.min(off);
                used += roundup(len);
                if primary && reserving && u32_at(p, off + 4) == 0 && u16_at(p, off + 10) & RHD_NO_RESERVE == 0 {
                    used += SPACE_FUDGE;
                }
            } else if slot == 0 {
                // `else if (!slot) slot = i`: line 0 is never the one reused
                slot = i;
            }
        }
        (count, p[1], space, slot, used)
    };
    if slot == 0 {
        used += 4;
    }
    if aligned as isize > page_size as isize - used as isize {
        if flags & DPG_FULL == 0 {
            page_mut(file, page_size, dp)?[1] |= DPG_FULL;
            mark_full(file, page_size, rel, dp, hints)?;
        }
        return Ok(None);
    }
    // there is space: squeeze the page if it is not in one piece
    let rec_segments = count + usize::from(slot == 0);
    let p = page_mut(file, page_size, dp)?;
    if aligned as isize > space as isize - (DPG_RPT_OFFSET + 4 * rec_segments) as isize {
        space = compress(p, page_size);
    }
    let mut count = count;
    if slot == 0 {
        slot = count;
        count += 1;
        put16(p, 22, count as u16);
    }
    space -= aligned;
    put16(p, DPG_RPT_OFFSET + slot * 4, space as u16);
    put16(p, DPG_RPT_OFFSET + slot * 4 + 2, size as u16);
    if count == 1 {
        if primary {
            p[1] &= !DPG_SECONDARY;
        } else {
            p[1] |= DPG_SECONDARY;
        }
    }
    Ok(Some((slot as u16, space)))
}

/// `compress`: every record moved up against the page's end, in line
/// order. Returns the new high water mark.
fn compress(p: &mut [u8], page_size: usize) -> usize {
    let mut temp = vec![0u8; page_size];
    let mut space = page_size;
    for i in 0..u16_at(p, 22) as usize {
        let at = DPG_RPT_OFFSET + i * 4;
        let (off, len) = (u16_at(p, at) as usize, roundup(u16_at(p, at + 2) as usize));
        if off != 0 {
            space -= len;
            temp[space..space + len].copy_from_slice(&p[off..off + len]);
            put16(p, at, space as u16);
        }
    }
    p[space..].copy_from_slice(&temp[space..]);
    space
}

/// `mark_full`: the pointer page's bits for a data page made to say what
/// the data page's own flags say.
fn mark_full(file: &mut Image, page_size: usize, rel: u16, dp: u32, hints: &mut Hints) -> Result<(), String> {
    let capacity = data_pages_per_pp(page_size) as usize;
    let (sequence, flags, empty) = {
        let p = page(file, page_size, dp)?;
        (u32_at(p, 16) as usize, p[1], u16_at(p, 22) == 0)
    };
    let (pp_sequence, slot) = ((sequence / capacity) as u32, sequence % capacity);
    let pp = pointer_page_no(file, rel, pp_sequence).ok_or("pointer page vanished from mark_full (256)")?;
    let p = page_mut(file, page_size, pp)?;
    let count = u16_at(p, 24) as usize;
    if slot >= count || u32_at(p, PPG_PAGE + slot * 4) != dp {
        return Ok(());
    }
    let bits = PPG_PAGE + capacity * 4;
    let byte = p[bits + slot];
    let as_dp = |b: u8| {
        (if b & PPG_DP_FULL != 0 { DPG_FULL } else { 0 })
            | (if b & PPG_DP_LARGE != 0 { DPG_LARGE } else { 0 })
            | (if b & PPG_DP_SWEPT != 0 { DPG_SWEPT } else { 0 })
            | (if b & PPG_DP_SECONDARY != 0 { DPG_SECONDARY } else { 0 })
    };
    if flags & (DPG_FULL | DPG_LARGE | DPG_SWEPT | DPG_SECONDARY) == as_dp(byte) && empty == (byte & PPG_DP_EMPTY != 0) {
        return Ok(());
    }
    let mut min_space = u16_at(p, 28) as usize;
    let mut new = byte;
    if flags & DPG_FULL != 0 {
        new |= PPG_DP_FULL;
        p[bits + slot] = new;
        if slot == min_space {
            while min_space < count {
                min_space += 1;
                // (on a pointer page with every slot in use the engine
                // reads one byte past the page here; taken as not full)
                if p.get(bits + min_space).is_none_or(|b| b & PPG_DP_FULL == 0) {
                    break;
                }
            }
        }
    } else {
        new &= !PPG_DP_FULL;
        min_space = min_space.min(slot);
        if flags & DPG_SECONDARY == 0 {
            hints.pri_data_space = hints.pri_data_space.min(pp_sequence);
        } else {
            hints.sec_data_space = hints.sec_data_space.min(pp_sequence);
        }
    }
    for (dpg, ppg) in [(DPG_LARGE, PPG_DP_LARGE), (DPG_SWEPT, PPG_DP_SWEPT), (DPG_SECONDARY, PPG_DP_SECONDARY)] {
        if flags & dpg != 0 {
            new |= ppg;
        } else {
            new &= !ppg;
        }
    }
    if empty {
        new |= PPG_DP_EMPTY;
        min_space = min_space.min(slot);
        hints.pri_data_space = hints.pri_data_space.min(pp_sequence);
        hints.sec_data_space = hints.sec_data_space.min(pp_sequence);
    } else {
        new &= !PPG_DP_EMPTY;
    }
    p[bits + slot] = new;
    put16(p, 28, min_space as u16);
    Ok(())
}

/// `extend_relation`, `type == DPM_primary`, no reserve: the first free
/// slot of the pointer pages gets a new data page - or, at an extent's
/// boundary of a relation that already holds eight pages, eight of them,
/// the seven behind the first marked empty. Returns the first.
fn extend_relation(file: &mut Image, page_size: usize, rel: u16, primary: bool, hints: &mut Hints) -> Result<u32, String> {
    let capacity = data_pages_per_pp(page_size) as usize;
    let mut pp_sequence = hints.slot_space;
    let (pp, slot) = loop {
        let pp = pointer_page_no(file, rel, pp_sequence).ok_or("pointer page vanished from extend_relation (253)")?;
        hints.slot_space = pp_sequence;
        let (count, hole, eof) = {
            let p = page(file, page_size, pp)?;
            let count = u16_at(p, 24) as usize;
            (count, (0..count).find(|&s| u32_at(p, PPG_PAGE + s * 4) == 0), p[1] & PPG_EOF != 0)
        };
        if let Some(s) = hole {
            break (pp, s);
        }
        if (pp_sequence > 0 && count < capacity) || count < capacity - 1 {
            break (pp, count);
        }
        if eof {
            let new_pp = allocate_pages(file, page_size, 1, false, hints)?;
            {
                let p = page_mut(file, page_size, new_pp)?;
                p.fill(0);
                p[0] = PageType::Pointer as u8;
                p[1] = PPG_EOF;
                put32(p, 12, new_pp);
                put32(p, 16, pp_sequence + 1);
                put16(p, 26, rel);
            }
            if rel != 0 {
                crate::ddl::sys_insert(
                    file,
                    page_size,
                    "RDB$PAGES",
                    0,
                    &[
                        ("RDB$RELATION_ID", crate::ddl::SysVal::I(rel as i64)),
                        ("RDB$PAGE_NUMBER", crate::ddl::SysVal::I(new_pp as i64)),
                        ("RDB$PAGE_SEQUENCE", crate::ddl::SysVal::I((pp_sequence + 1) as i64)),
                        ("RDB$PAGE_TYPE", crate::ddl::SysVal::I(PageType::Pointer as i64)),
                    ],
                )?;
            }
            let p = page_mut(file, page_size, pp)?;
            p[1] &= !PPG_EOF;
            put32(p, 20, new_pp);
        }
        pp_sequence += 1;
    };

    let mut cnt = 1u32;
    {
        let p = page(file, page_size, pp)?;
        if slot % PAGES_IN_EXTENT as usize == 0 && (u16_at(p, 24) as u32 >= PAGES_IN_EXTENT || pp_sequence > 0) {
            cnt = PAGES_IN_EXTENT;
            if (0..PAGES_IN_EXTENT as usize).any(|i| u32_at(p, PPG_PAGE + (slot + i) * 4) != 0) {
                cnt = 1;
            }
        }
    }
    let first = allocate_pages(file, page_size, cnt, cnt != 1, hints)?;
    for i in 0..cnt {
        let p = page_mut(file, page_size, first + i)?;
        p.fill(0);
        p[0] = PageType::Data as u8;
        if i == 0 && !primary {
            p[1] = DPG_SECONDARY;
        }
        put32(p, 12, first + i);
        put32(p, 16, pp_sequence * capacity as u32 + slot as u32 + i);
        put16(p, 20, rel);
    }
    let p = page_mut(file, page_size, pp)?;
    let bits = PPG_PAGE + capacity * 4;
    put32(p, PPG_PAGE + slot * 4, first);
    let min_space = (u16_at(p, 28) as usize).min(slot);
    put16(p, 28, min_space as u16);
    let count = (u16_at(p, 24) as usize).max(slot + cnt as usize);
    put16(p, 24, count as u16);
    p[bits + slot] = if primary { 0 } else { PPG_DP_SECONDARY };
    for i in 1..cnt as usize {
        put32(p, PPG_PAGE + (slot + i) * 4, first + i as u32);
        p[bits + slot + i] = PPG_DP_EMPTY;
    }
    if primary {
        hints.pri_data_space = pp_sequence;
        hints.sec_data_space = hints.sec_data_space.min(pp_sequence);
    } else {
        hints.sec_data_space = pp_sequence;
        hints.pri_data_space = hints.pri_data_space.min(pp_sequence);
    }
    Ok(first)
}

/// `ensureDiskSpace`: the file grown to hold a page past `pip_used`, by
/// more than the one page when the database reserves space. Returns the
/// new `pip_used`.
fn ensure_disk_space(file: &mut Image, page_size: usize, sequence: usize, relative_bit: usize, pip_used: usize) -> usize {
    if relative_bit < pip_used {
        return pip_used;
    }
    let per_pip = (page_size - PIP_BITS_OFFSET) * 8;
    let no_reserve = crate::page_at(file, page_size, 0).is_some_and(|h| u16_at(h, 22) & HDR_NO_RESERVE != 0);
    let mut init = 1usize;
    if !no_reserve {
        init = if sequence > 0 { 64 } else { (pip_used / 16).min(64) };
        init = init.min(per_pip - pip_used);
        if init < MIN_EXTEND_BYTES / page_size {
            init = 1;
        }
    }
    init = init.max(relative_bit + 1 - pip_used);
    // PageSpace::extend(usedPages + initPages): what it RETURNS becomes
    // initPages - the room already there past the page asked for when the
    // file is longer than that, else the pages the file grew by (at least
    // MIN_EXTEND_BYTES, a sixteenth of the file, at most
    // DatabaseGrowthIncrement - 128 MB by default)
    let page_num = sequence * per_pip + pip_used + init;
    let max_page_number = file.byte_len() / page_size;
    init = if page_num < max_page_number {
        max_page_number - page_num
    } else {
        let req = page_num - max_page_number + 1;
        let ext = if no_reserve {
            req
        } else {
            req.max((max_page_number / 16).max(MIN_EXTEND_BYTES / page_size).min((128 << 20) / page_size))
        };
        file.grow((max_page_number + ext) * page_size);
        ext
    };
    (pip_used + init).min(per_pip)
}

/// `PAG_allocate_pages`: `cnt` consecutive free pages - at an extent's
/// boundary when `aligned` - taken from the first PIP that has them.
/// The page numbers an SCN page and the next PIP own are stepped over,
/// and those pages made, on the way. Returns the first page.
pub fn allocate_pages(file: &mut Image, page_size: usize, cnt: u32, aligned: bool, hints: &mut Hints) -> Result<u32, String> {
    if file.private_writes && cnt > 0 {
        let first = file.push_private();
        (1..cnt).for_each(|_| { file.push_private(); });
        return Ok(first);
    }
    let bytes_bit_pip = page_size - PIP_BITS_OFFSET;
    let per_pip = bytes_bit_pip * 8;
    let per_scn = pages_per_scn(page_size);
    let extent = cnt >= PAGES_IN_EXTENT;
    let cnt = cnt as usize;
    let mut sequence = (if extent { hints.pip_with_extent } else { hints.pip_high_water }) as usize;
    let mut to_alloc = cnt;
    let mut first_page = 0u32;
    while to_alloc > 0 {
        if sequence > 1 << 20 {
            return Err("PIP chain has no free page".into());
        }
        let pip_no = pip_page_no(page_size, sequence);
        let mut pip = page(file, page_size, pip_no)
            .map_err(|_| format!("PIP {} (page {}) outside the file", sequence, pip_no))?
            .to_vec();
        if pip[0] != PageType::PageInventory as u8 {
            return Err(format!("page {} is not a PIP", pip_no));
        }
        let (old_min, old_extent, old_used) = (u32_at(&pip, 16) as usize, u32_at(&pip, 20) as usize, u32_at(&pip, 24) as usize);
        const NONE: usize = usize::MAX;
        let (mut first_bit, mut last_bit) = (NONE, NONE);
        let mut pip_used = old_used;
        let mut pip_min = if extent { old_min } else { per_pip };
        let mut pip_extent = NONE;
        let mut extra: Vec<usize> = Vec::new();
        let free_bit = if extent { old_extent } else { old_min };
        'bytes: for byte in free_bit >> 3..bytes_bit_pip {
            let b = pip[PIP_BITS_OFFSET + byte];
            if b == 0 {
                to_alloc = cnt;
                continue;
            }
            for i in 0..8 {
                if b & (1 << i) == 0 {
                    to_alloc = cnt;
                    continue;
                }
                last_bit = byte * 8 + i;
                let page_num = last_bit + sequence * per_pip;
                let new_scn = page_num % per_scn == 0;
                let new_pip = last_bit == per_pip - 1;
                if new_scn || new_pip {
                    if last_bit + 1 > pip_used {
                        pip_used = ensure_disk_space(file, page_size, sequence, last_bit, pip_used);
                    }
                    let p = page_mut(file, page_size, page_num as u32)?;
                    p.fill(0);
                    put32(p, 12, page_num as u32);
                    if new_scn {
                        p[0] = PageType::ScnInventory as u8;
                        put32(p, 16, (page_num / per_scn) as u32);
                    } else {
                        p[0] = PageType::PageInventory as u8;
                        p[PIP_BITS_OFFSET..].fill(0xff);
                    }
                    extra.push(last_bit);
                    if pip_min == last_bit {
                        pip_min += 1;
                    }
                    to_alloc = cnt;
                    if new_scn {
                        continue;
                    }
                    break; // the last bit of this PIP: on to the new one
                }
                if pip_min > last_bit {
                    pip_min = last_bit;
                }
                if i == 7 && b == 0xff && pip_extent > last_bit - 7 {
                    pip_extent = last_bit - 7;
                }
                if to_alloc == cnt {
                    if aligned && page_num % PAGES_IN_EXTENT as usize != 0 {
                        continue;
                    }
                    first_bit = last_bit;
                }
                to_alloc -= 1;
                if to_alloc == 0 {
                    break 'bytes;
                }
            }
        }
        if to_alloc == 0 {
            if last_bit + 1 > pip_used {
                pip_used = ensure_disk_space(file, page_size, sequence, last_bit, pip_used);
            }
            for i in first_bit..=last_bit {
                pip[PIP_BITS_OFFSET + i / 8] &= !(1 << (i % 8));
            }
            pip_min = pip_min.min(first_bit);
            if pip_min == first_bit {
                pip_min = last_bit + 1;
            }
            if pip_extent == NONE {
                pip_extent = old_extent;
            }
            // pages of the free extent were taken: the mark moves past them
            let extent_byte = pip_extent / 8;
            if extent_byte >= first_bit / 8 && extent_byte <= last_bit / 8 {
                pip_extent = (last_bit + 1 + 7) & !7;
                let first = last_bit + sequence * per_pip;
                let last = pip_extent + sequence * per_pip;
                if first / per_scn != last / per_scn {
                    let scn_bit = pip_extent - last % per_scn;
                    if pip[PIP_BITS_OFFSET + scn_bit / 8] & (1 << (scn_bit % 8)) != 0 {
                        pip_extent -= 8;
                    }
                }
                if pip_extent == per_pip && pip[PIP_BITS_OFFSET + bytes_bit_pip - 1] & 0x80 != 0 {
                    pip_extent -= 1;
                }
            }
        } else {
            if pip_extent == NONE {
                pip_extent = per_pip;
            }
            if cnt == 1 {
                pip_min = per_pip;
            }
        }
        if pip_min >= per_pip && hints.pip_high_water as usize == sequence {
            hints.pip_high_water = sequence as u32 + 1;
        }
        if pip_extent >= per_pip && hints.pip_with_extent as usize == sequence {
            hints.pip_with_extent = sequence as u32 + 1;
        }
        for bit in extra {
            pip[PIP_BITS_OFFSET + bit / 8] &= !(1 << (bit % 8));
        }
        put32(&mut pip, 16, pip_min as u32);
        put32(&mut pip, 20, pip_extent as u32);
        put32(&mut pip, 24, pip_used as u32);
        if page(file, page_size, pip_no)? != &pip[..] {
            page_mut(file, page_size, pip_no)?.copy_from_slice(&pip);
        }
        if to_alloc == 0 {
            first_page = (first_bit + sequence * per_pip) as u32;
        }
        sequence += 1;
    }
    Ok(first_page)
}

/// `DPM_update`: a record's line given a new version, on its page -
/// squeezed first if the room is there but scattered - and `fragment`
/// when the page cannot take it whole: the head keeps the line with all
/// the room the page has, the rest goes to a page for such pieces.
#[allow(clippy::too_many_arguments)]
fn update(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    page_no: u32,
    slot: u16,
    (tx, b_page, b_line, rflags, format_no): (u32, u32, u16, u16, u8),
    image: &[u8],
    hints: &mut Hints,
) -> Result<(), String> {
    use crate::data::flags;
    let (pf, pdata) = crate::dml::packed_piece(image);
    let rec = crate::dml::fill_to_rhdf(crate::dml::rhd_bytes(tx, b_page, b_line, rflags | pf, format_no, &pdata));
    let length = roundup(rec.len());
    let p = page_mut(file, page_size, page_no)?;
    let count = u16_at(p, 22) as usize;
    let dir = DPG_RPT_OFFSET + slot as usize * 4;
    if slot as usize >= count || u16_at(p, dir) == 0 {
        return Err("no record on that line".into());
    }
    let top = DPG_RPT_OFFSET + 4 * count;
    let mut space = page_size;
    let mut available = page_size as isize - top as isize;
    let old_length = u16_at(p, dir + 2) as usize;
    put16(p, dir + 2, 0);
    for i in 0..count {
        let at = DPG_RPT_OFFSET + i * 4;
        let off = u16_at(p, at) as usize;
        if off != 0 {
            available -= roundup(u16_at(p, at + 2) as usize) as isize;
            space = space.min(off);
        }
    }
    if length as isize <= available {
        if length > space - top {
            space = compress(p, page_size);
        }
        space -= length;
        put16(p, dir, space as u16);
        put16(p, dir + 2, rec.len() as u16);
        p[space..space + rec.len()].copy_from_slice(&rec);
    } else {
        // fragment(): the new version is this transaction's own
        let available = if rflags & flags::DELTA != 0 {
            // the old version went behind as differences FROM what lies
            // here: the line stays where it is, as long as it was
            put16(p, dir + 2, old_length as u16);
            old_length
        } else {
            let at = compress(p, page_size) - available as usize;
            put16(p, dir, at as u16);
            put16(p, dir + 2, available as u16);
            available as usize
        };
        let head_at = u16_at(p, dir) as usize;
        let room = available
            .checked_sub(crate::data::RHDF_DATA_OFFSET)
            .ok_or("a line too short for a fragment's head")?;
        let (_, mut runs) = crate::sqz::store_runs(image);
        let (partial, size) = crate::sqz::truncate(&mut runs, room);
        let partial = partial.min(image.len());
        let tail = &image[partial..];
        // DPM_store(tail, DPM_other): a piece, on a page not before the head's
        let (f_page, f_line) = store_as(file, page_size, rel, false, page_no, (tx, flags::FRAGMENT, format_no), tail, hints)?;
        // the head: what fits, and where the rest is
        let mut data = vec![0u8; room];
        let hf = if runs.is_empty() {
            data[..partial].copy_from_slice(&image[..partial]);
            flags::NOT_PACKED
        } else {
            crate::sqz::encode_runs(&runs, image, &mut data[..size]).ok_or("record length inconsistent (178)")?;
            0
        };
        let head = crate::dml::rhdf_bytes(tx, b_page, b_line, flags::INCOMPLETE | rflags | hf, format_no, f_page, f_line, &data);
        let p = page_mut(file, page_size, page_no)?;
        // the three bytes between rhdf_format and rhdf_f_page are not
        // written by the engine: what lay there stays
        p[head_at..head_at + 13].copy_from_slice(&head[..13]);
        p[head_at + 16..head_at + head.len()].copy_from_slice(&head[16..]);
    }
    let p = page_mut(file, page_size, page_no)?;
    if p[1] & DPG_SWEPT != 0 {
        p[1] &= !DPG_SWEPT;
        mark_full(file, page_size, rel, page_no, hints)?;
    }
    Ok(())
}

/// The old version put behind (`prepare_update`: `DPM_store`,
/// `DPM_secondary`) - as differences from the new one where that is
/// shorter. Returns the back pointer and whether it is differences.
fn chain(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    page_no: u32,
    slot: u16,
    replacing: Option<(&[u8], u8)>,
    hints: &mut Hints,
) -> Result<(u32, u16, u8, bool), String> {
    use crate::dml::Back;
    match crate::dml::back_version_bytes(file, page_size, page_no, slot, replacing)? {
        Back::Linked(p, l, f) => Ok((p, l, f, false)),
        Back::Record(rec, format, delta) => {
            let (dp, line, offset) = locate_space(file, page_size, rel, rec.len(), Some(page_no), 0, hints)?;
            let p = page_mut(file, page_size, dp)?;
            p[offset..offset + rec.len()].copy_from_slice(&rec);
            if p[1] & DPG_SWEPT != 0 {
                p[1] &= !DPG_SWEPT;
                mark_full(file, page_size, rel, dp, hints)?;
            }
            Ok((dp, line, format, delta))
        }
    }
}

/// `VIO_modify`'s page work: the old version behind, the new one on the
/// record's line.
#[allow(clippy::too_many_arguments)]
pub fn modify(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    tx: u32,
    page_no: u32,
    slot: u16,
    image: &[u8],
    format_no: u8,
    hints: &mut Hints,
) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, page_no);
    let file: &mut crate::Image = &mut own;
    let (b_page, b_line, _, delta) = chain(file, page_size, rel, page_no, slot, Some((image, format_no)), hints)?;
    let flags = if delta { crate::data::flags::DELTA } else { 0 };
    update(file, page_size, rel, page_no, slot, (tx, b_page, b_line, flags, format_no), image, hints)
}

/// `DPM_chain`, what `VIO_erase` tries first: when the stub fits the
/// record's own page nothing is copied - the old version's bytes stay
/// where they are under a NEW line (the first empty one, line 0 too) and
/// the record's line gets the stub. False when the page has no room.
fn chain_stub(file: &mut Image, page_size: usize, rel: u16, tx: u32, page_no: u32, slot: u16, hints: &mut Hints) -> Result<bool, String> {
    use crate::data::flags;
    let p = page_mut(file, page_size, page_no)?;
    let count = u16_at(p, 22) as usize;
    let dir = DPG_RPT_OFFSET + slot as usize * 4;
    if slot as usize >= count || u16_at(p, dir) == 0 {
        return Err("no record on that line".into());
    }
    let old_at = u16_at(p, dir) as usize;
    let old_flags = u16_at(p, old_at + 10);
    if old_flags & (flags::CHAIN | flags::BLOB | flags::FRAGMENT | flags::DELETED | flags::INCOMPLETE | flags::LONG_TRANUM) != 0 {
        return Ok(false); // the general way decides
    }
    let format = p[old_at + 12];
    // a stub is a header and its fill: RHDF_SIZE, raw
    let length = roundup(crate::data::RHDF_DATA_OFFSET);
    let (mut line, mut space, mut top) = (count, page_size, DPG_RPT_OFFSET + 4 * count);
    let mut available = page_size as isize - top as isize;
    for i in 0..count {
        let at = DPG_RPT_OFFSET + i * 4;
        let (off, len) = (u16_at(p, at) as usize, u16_at(p, at + 2) as usize);
        if len == 0 && line == count {
            line = i;
        }
        if len != 0 && off != 0 {
            available -= roundup(len) as isize;
            space = space.min(off);
        }
    }
    if line == count {
        top += 4;
        available -= 4;
    }
    if length as isize > available {
        return Ok(false);
    }
    if length as isize > space as isize - top as isize {
        space = compress(p, page_size);
    }
    if line == count {
        put16(p, 22, count as u16 + 1);
    }
    space -= length;
    // the old record under the new line, the stub under the record's
    let (old_at, old_len) = (u16_at(p, dir), u16_at(p, dir + 2));
    let h = old_at as usize;
    put16(p, h + 10, u16_at(p, h + 10) | flags::CHAIN);
    put16(p, DPG_RPT_OFFSET + line * 4, old_at);
    put16(p, DPG_RPT_OFFSET + line * 4 + 2, old_len);
    let stub = crate::dml::fill_to_rhdf(crate::dml::rhd_bytes(tx, page_no, line as u16, flags::DELETED | flags::NOT_PACKED, format, &[]));
    put16(p, dir, space as u16);
    put16(p, dir + 2, stub.len() as u16);
    p[space..space + stub.len()].copy_from_slice(&stub);
    if p[1] & DPG_SWEPT != 0 {
        p[1] &= !DPG_SWEPT;
        mark_full(file, page_size, rel, page_no, hints)?;
    }
    Ok(true)
}

/// `VIO_erase`'s page work: the old version behind, a deleted stub on
/// the record's line.
pub fn erase(file: &mut Image, page_size: usize, rel: u16, tx: u32, page_no: u32, slot: u16, hints: &mut Hints) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, page_no);
    let file: &mut crate::Image = &mut own;
    if chain_stub(file, page_size, rel, tx, page_no, slot, hints)? {
        return Ok(());
    }
    let (b_page, b_line, format, _) = chain(file, page_size, rel, page_no, slot, None, hints)?;
    update(file, page_size, rel, page_no, slot, (tx, b_page, b_line, crate::data::flags::DELETED, format), &[], hints)
}

/// `PAG_release_pages`: pages given back to the inventory - their bits
/// set, `pip_min` and `pip_extent` brought down to them.
fn release_pages(file: &mut Image, page_size: usize, pages: &[u32], hints: &mut Hints) -> Result<(), String> {
    let per_pip = (page_size - PIP_BITS_OFFSET) * 8;
    for &n in pages {
        if n >= crate::PRIVATE_PAGE {
            page_mut(file, page_size, n)?.fill(0);
            continue;
        }
        let (sequence, bit) = (n as usize / per_pip, n as usize % per_pip);
        let pip_no = pip_page_no(page_size, sequence);
        let p = page_mut(file, page_size, pip_no)?;
        if p[0] != PageType::PageInventory as u8 {
            return Err(format!("page {} is not a PIP", pip_no));
        }
        let at = PIP_BITS_OFFSET + (bit >> 3);
        p[at] |= 1 << (bit & 7);
        if p[at] == 0xFF {
            let extent = u32_at(p, 20).min((bit & !7) as u32);
            put32(p, 20, extent);
        }
        let min = u32_at(p, 16).min(bit as u32);
        put32(p, 16, min);
        hints.pip_high_water = hints.pip_high_water.min(sequence as u32);
        if (u32_at(p, 20) as usize) < per_pip {
            hints.pip_with_extent = hints.pip_with_extent.min(sequence as u32);
        }
    }
    Ok(())
}

/// `PAG_release_page` for a page that is not a relation's data page (an
/// index page taken out of its tree).
pub(crate) fn release_page(file: &mut Image, page_size: usize, page_no: u32) -> Result<(), String> {
    release_pages(file, page_size, &[page_no], &mut Hints::default())
}

/// `DPM_delete`: a line of a data page given up. The page's count comes
/// down to its last line in use; a page that was full and is now a
/// quarter free says so; a page gone empty leaves the relation - an
/// orphan (a long record's tail page) straight back to the inventory,
/// one a pointer page names by its slot there: alone, or - one of an
/// extent of eight - marked empty until the other seven are empty too
/// and all eight go.
fn delete_line(file: &mut Image, page_size: usize, rel: u16, page_no: u32, line: u16, hints: &mut Hints) -> Result<(), String> {
    let p = page_mut(file, page_size, page_no)?;
    let dir = DPG_RPT_OFFSET + line as usize * 4;
    if line >= u16_at(p, 22) || u16_at(p, dir) == 0 {
        return Err("Fragment does not exist (244)".into());
    }
    put16(p, dir, 0);
    put16(p, dir + 2, 0);
    let mut count = u16_at(p, 22) as usize;
    while count > 0 && u16_at(p, DPG_RPT_OFFSET + (count - 1) * 4) == 0 {
        count -= 1;
    }
    put16(p, 22, count as u16);
    if count != 0 && p[1] & DPG_FULL != 0 {
        let mut used = DPG_RPT_OFFSET + 4 * count;
        for i in 0..count {
            let at = DPG_RPT_OFFSET + i * 4;
            if u16_at(p, at) != 0 {
                used += roundup(u16_at(p, at + 2) as usize);
            }
        }
        if used >= page_size * 3 / 4 {
            return Ok(());
        }
        p[1] &= !DPG_FULL;
        return mark_full(file, page_size, rel, page_no, hints);
    }
    if count != 0 {
        return Ok(());
    }
    p[1] &= !DPG_FULL;
    if p[1] & DPG_ORPHAN != 0 {
        return release_pages(file, page_size, &[page_no], hints);
    }
    let sequence = u32_at(p, 16) as usize;
    let capacity = data_pages_per_pp(page_size) as usize;
    let (pp_sequence, slot) = ((sequence / capacity) as u32, sequence % capacity);
    let pp = pointer_page_no(file, rel, pp_sequence).ok_or("pointer page disappeared in DPM_delete (245)")?;
    let (ppg_count, named) = {
        let q = page(file, page_size, pp)?;
        (u16_at(q, 24) as usize, |q: &[u8], s: usize| u32_at(q, PPG_PAGE + s * 4))
    };
    if slot >= ppg_count || named(page(file, page_size, pp)?, slot) != page_no {
        return Ok(());
    }
    let bits = PPG_PAGE + capacity * 4;
    // an extent: eight slots from a multiple of eight, their pages in a row
    let first_slot = slot - slot % PAGES_IN_EXTENT as usize;
    let (mut extent, mut empty) = (true, true);
    let mut pages: Vec<u32> = Vec::new();
    {
        let q = page(file, page_size, pp)?;
        let mut s = first_slot;
        while pages.len() < PAGES_IN_EXTENT as usize && s < ppg_count {
            if s != slot {
                empty &= q[bits + s] & PPG_DP_EMPTY != 0;
                if named(q, s) == 0 {
                    extent = false;
                    break;
                }
            }
            if !pages.is_empty() && named(q, s) != named(q, s - 1) + 1 {
                extent = false;
                break;
            }
            pages.push(named(q, s));
            s += 1;
        }
    }
    if pages.len() < PAGES_IN_EXTENT as usize {
        extent = false;
        pages = vec![page_no];
    }
    if extent && empty {
        // the ones marked empty are still empty
        for (i, &dp) in pages.iter().enumerate() {
            if first_slot + i != slot && u16_at(page(file, page_size, dp)?, 22) != 0 {
                empty = false;
                break;
            }
        }
    }
    let q = page_mut(file, page_size, pp)?;
    if extent && !empty {
        q[bits + slot] |= PPG_DP_EMPTY;
        q[bits + slot] &= !PPG_DP_FULL;
        return Ok(());
    }
    let start = if extent { first_slot } else { slot };
    for (i, &dp) in pages.iter().enumerate() {
        put32(q, PPG_PAGE + (start + i) * 4, 0);
        if hints.last_free_pri_dp == dp {
            hints.last_free_pri_dp = 0;
        }
    }
    let mut count = ppg_count;
    while count > 0 && u32_at(q, PPG_PAGE + (count - 1) * 4) == 0 {
        count -= 1;
    }
    put16(q, 24, count as u16);
    let min_space = u32_at(q, 28).min(count.saturating_sub(1) as u32);
    put32(q, 28, min_space);
    hints.slot_space = hints.slot_space.min(pp_sequence);
    release_pages(file, page_size, &pages, hints)
}

/// `delete_tail` (vio.cpp): the pieces a record continues in, each line
/// given up in turn.
fn delete_tail(file: &mut Image, page_size: usize, rel: u16, mut flags: u16, mut next: (u32, u16), hints: &mut Hints) -> Result<(), String> {
    use crate::data::flags as f;
    while flags & f::INCOMPLETE != 0 {
        let (fp, fl) = next;
        let q = page(file, page_size, fp)?;
        let at = u16_at(q, DPG_RPT_OFFSET + fl as usize * 4) as usize;
        if fl >= u16_at(q, 22) || at == 0 {
            return Err("cannot find record fragment (248)".into());
        }
        flags = u16_at(q, at + 10);
        next = (u32_at(q, at + 16), u16_at(q, at + 20));
        delete_line(file, page_size, rel, fp, fl, hints)?;
    }
    Ok(())
}

/// `delete_record` (vio.cpp), the garbage collector's unit: one version's
/// line given up (`DPM_delete`), then the pieces it continued in
/// (`delete_tail`).
pub fn delete_version(file: &mut Image, page_size: usize, rel: u16, page_no: u32, line: u16, hints: &mut Hints) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, page_no);
    let file: &mut crate::Image = &mut own;
    let (flags, next) = {
        let p = page(file, page_size, page_no)?;
        let at = u16_at(p, DPG_RPT_OFFSET + line as usize * 4) as usize;
        if line >= u16_at(p, 22) || at == 0 {
            return Err("cannot find record back version (291)".into());
        }
        (u16_at(p, at + 10), if u16_at(p, at + 10) & crate::data::flags::INCOMPLETE != 0 { (u32_at(p, at + 16), u16_at(p, at + 20)) } else { (0, 0) })
    };
    delete_line(file, page_size, rel, page_no, line, hints)?;
    delete_tail(file, page_size, rel, flags, next, hints)
}

/// The data of the record on a line, whole (its pieces gathered, the
/// compression undone, a tail past its format's length that is only fill
/// dropped): what [backout] is given of the version a record goes back to.
pub fn whole_image(file: &Image, page_size: usize, rel: u16, page_no: u32, line: u16) -> Option<Vec<u8>> {
    let dp = crate::page_at(file, page_size, page_no).and_then(crate::data::DataPage::decode)?;
    let head = dp.record(line)?;
    let mut image = crate::data::assembled_image(file, page_size, &head)?;
    let length = crate::relation_formats(file, page_size, rel)
        .iter()
        .find(|(n, _)| *n == head.format)
        .and_then(|(_, descs)| descs.iter().filter(|d| d.offset != 0).last())
        .map_or(0, |d| d.offset as usize + d.length as usize);
    crate::dml::trim_fill_tail(&mut image, length);
    Some(image)
}

/// `VIO_backout`'s page work for a version with one behind it: the
/// version of a transaction that never committed goes, and the one
/// behind is the record again. `image` is that version's data, whole.
///
/// Both on one page, and the old one kept whole (`DPM_backout`): the
/// record's line simply takes over the old version's bytes and the old
/// version's line is given up - nothing moves, and the page's full mark
/// is not looked at. Otherwise the old version is brought forward
/// (`DPM_update` on the record's line, under its own transaction and
/// with what is behind IT), and its old copy deleted (`delete_record`).
/// Either way the pieces the outgoing version continued in go
/// (`delete_tail`).
pub fn backout(file: &mut Image, page_size: usize, rel: u16, page_no: u32, slot: u16, image: &[u8], hints: &mut Hints) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, page_no);
    let file: &mut crate::Image = &mut own;
    use crate::data::flags as f;
    let header = |p: &[u8], line: u16| -> Result<(usize, u16, (u32, u16), (u32, u16)), String> {
        let at = u16_at(p, DPG_RPT_OFFSET + line as usize * 4) as usize;
        if line >= u16_at(p, 22) || at == 0 {
            return Err("cannot find record back version (291)".into());
        }
        let flags = u16_at(p, at + 10);
        Ok((at, flags, (u32_at(p, at + 4), u16_at(p, at + 8)), if flags & f::INCOMPLETE != 0 { (u32_at(p, at + 16), u16_at(p, at + 20)) } else { (0, 0) }))
    };
    let (_, flags, (b_page, b_line), tail) = header(page(file, page_size, page_no)?, slot)?;
    let deleted = flags & f::DELETED != 0;
    if b_page == page_no && flags & f::DELTA == 0 {
        let p = page_mut(file, page_size, page_no)?;
        let (from, to) = (DPG_RPT_OFFSET + b_line as usize * 4, DPG_RPT_OFFSET + slot as usize * 4);
        if b_line >= u16_at(p, 22) || u16_at(p, from) == 0 {
            return Err("cannot find record back version (291)".into());
        }
        p.copy_within(from..from + 4, to);
        p[from..from + 4].fill(0);
        let at = u16_at(p, to) as usize;
        let fl = u16_at(p, at + 10) & !(f::CHAIN | f::GC_ACTIVE);
        put16(p, at + 10, fl);
        let mut n = u16_at(p, 22) as usize;
        loop {
            n -= 1;
            if n == 0 || u16_at(p, DPG_RPT_OFFSET + n * 4 + 2) != 0 {
                break;
            }
        }
        put16(p, 22, n as u16 + 1);
        return if deleted { Ok(()) } else { delete_tail(file, page_size, rel, flags, tail, hints) };
    }
    let (b_tx, b_flags, behind, b_format) = {
        let q = page(file, page_size, b_page)?;
        let (at, b_flags, behind, _) = header(q, b_line)?;
        (u32_at(q, at), b_flags, behind, q[at + 12])
    };
    update(file, page_size, rel, page_no, slot, (b_tx, behind.0, behind.1, b_flags & (f::DELETED | f::DELTA), b_format), image, hints)?;
    if !deleted {
        delete_tail(file, page_size, rel, flags, tail, hints)?;
    }
    delete_version(file, page_size, rel, b_page, b_line, hints)
}

/// `check_swept`: a sweeper leaving a data page asks whether a later
/// sweep has anything to do there. Not if it holds primary versions
/// only - no old version, no piece, no blob, no deleted stub, nothing
/// behind any of them - each written by a transaction no younger than
/// `oldest` (the sweeper's `tra_oldest`: the oldest interesting
/// transaction as the header had it when the sweep began). Such a page
/// is marked swept, on itself and on its pointer page, and a sweeper
/// passes it by until something is written there again.
pub fn check_swept(file: &mut Image, page_size: usize, rel: u16, dp: u32, oldest: u64, hints: &mut Hints) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, dp);
    let file: &mut crate::Image = &mut own;
    use crate::data::flags as f;
    let capacity = data_pages_per_pp(page_size) as usize;
    let sequence = {
        let p = page(file, page_size, dp)?;
        if p[0] != PageType::Data as u8 || u16_at(p, 20) != rel {
            return Ok(());
        }
        u32_at(p, 16) as usize
    };
    let (pp_sequence, slot) = ((sequence / capacity) as u32, sequence % capacity);
    let Some(pp) = pointer_page_no(file, rel, pp_sequence) else { return Ok(()) };
    {
        let q = page(file, page_size, pp)?;
        if slot >= u16_at(q, 24) as usize || u32_at(q, PPG_PAGE + slot * 4) != dp || q[PPG_PAGE + capacity * 4 + slot] & (PPG_DP_SECONDARY | PPG_DP_SWEPT) != 0 {
            return Ok(());
        }
    }
    let p = page(file, page_size, dp)?;
    for line in 0..u16_at(p, 22) as usize {
        let at = u16_at(p, DPG_RPT_OFFSET + line * 4) as usize;
        if at == 0 {
            continue;
        }
        let flags = u16_at(p, at + 10);
        // (`Ods::getTraNum`: a long transaction number keeps its high
        // half behind the header)
        let tx = u32_at(p, at) as u64 | if flags & f::LONG_TRANUM != 0 { (u16_at(p, at + 14) as u64) << 32 } else { 0 };
        if tx > oldest || flags & (f::BLOB | f::CHAIN | f::FRAGMENT | f::DELETED) != 0 || u32_at(p, at + 4) != 0 {
            return Ok(());
        }
    }
    page_mut(file, page_size, dp)?[1] |= DPG_SWEPT;
    mark_full(file, page_size, rel, dp, hints)
}

/// A data page written to is no longer swept. `DPM_store`, `DPM_update`
/// and the rest say so as they write (and so does everything in this
/// module); this is the same said AFTERWARDS for the writers that do not
/// - `ods::dml`, the catalog's patches - over the pages an image was
/// changed in. Left marked, the engine's sweep would pass the page by:
/// old versions never collected there, and a dead transaction's
/// versions still on it when the oldest interesting transaction moves
/// past them.
pub fn unsweep(file: &mut Image, page_size: usize, pages: &[u32]) {
    for &n in pages {
        let Some(p) = file.page(n) else { continue };
        if p[0] != PageType::Data as u8 || p[1] & DPG_SWEPT == 0 {
            continue;
        }
        let rel = u16_at(p, 20);
        if let Some(p) = file.page_mut(n) {
            p[1] &= !DPG_SWEPT;
        }
        let _ = mark_full(file, page_size, rel, n, &mut Hints::default());
    }
}

/// `VIO_update_in_place`'s page work: a transaction writing AGAIN a
/// record whose newest version is already its own - a second UPDATE, an
/// UPDATE or a DELETE of what it stored, a DELETE of what it changed.
/// No new version: the new data (or, erasing, a deleted stub) replaces
/// the old on the record's line (`replace_record`: `DPM_update`, then
/// the old pieces the record continued in go). Where the version behind
/// was kept as differences FROM the data now going, it is first stored
/// again whole (`DPM_store`, `DPM_secondary`) and the differences
/// deleted afterwards.
#[allow(clippy::too_many_arguments)]
pub fn rewrite(
    file: &mut Image,
    page_size: usize,
    rel: u16,
    page_no: u32,
    slot: u16,
    image: Option<&[u8]>,
    format_no: u8,
    hints: &mut Hints,
) -> Result<(), String> {
    let mut own = crate::PagesOf::record(file, page_no);
    let file: &mut crate::Image = &mut own;
    use crate::data::flags as f;
    // the version on the line
    let (tx, mut b_page, mut b_line, old_flags, old_format, old_frag, current) = {
        let p = page(file, page_size, page_no)?;
        let dp = crate::data::DataPage::decode(p).ok_or("not a data page")?;
        let r = dp.record(slot).ok_or("no record on that line")?;
        if r.flags & (f::CHAIN | f::FRAGMENT | f::BLOB | f::LONG_TRANUM) != 0 {
            return Err("not a record's newest version".into());
        }
        let current = if r.flags & f::DELTA != 0 {
            Some(crate::data::assembled_image(file, page_size, &r).ok_or("the record is not read")?)
        } else {
            None
        };
        (r.transaction as u32, r.back_page, r.back_line, r.flags, r.format, r.frag_ptr, current)
    };
    let delta = (old_flags & f::DELTA != 0).then_some((b_page, b_line));
    if let (Some((dp_no, dl)), Some(current)) = (delta, current) {
        // the version behind, whole: its differences applied to what lies here
        let (btx, bb_page, bb_line, bflags, bformat, diff) = {
            let p = page(file, page_size, dp_no)?;
            let dp = crate::data::DataPage::decode(p).ok_or("not a data page")?;
            let r = dp.record(dl).ok_or("cannot find record back version (291)")?;
            let diff = crate::data::assembled_image(file, page_size, &r).ok_or("the back version is not read")?;
            (r.transaction as u32, r.back_page, r.back_line, r.flags, r.format, diff)
        };
        let whole = crate::tra::apply_differences(&diff, &current).ok_or("bad difference record (176)")?;
        let (pf, pdata) = crate::dml::packed_piece(&whole);
        let rec = crate::dml::fill_to_rhdf(crate::dml::rhd_bytes(btx, bb_page, bb_line, f::CHAIN | (bflags & f::DELTA) | pf, bformat, &pdata));
        if rec.len() > page_size - (DPG_RPT_OFFSET + 4) {
            return Err("a back version longer than a page is not stored again here".into());
        }
        // (beside the RECORD if it can: locate_space goes by the record's number)
        let (np, nl, offset) = locate_space(file, page_size, rel, rec.len(), Some(page_no), 0, hints)?;
        let p = page_mut(file, page_size, np)?;
        p[offset..offset + rec.len()].copy_from_slice(&rec);
        if p[1] & DPG_SWEPT != 0 {
            p[1] &= !DPG_SWEPT;
            mark_full(file, page_size, rel, np, hints)?;
        }
        (b_page, b_line) = (np, nl);
    }
    // replace_record
    let (rflags, format, data): (u16, u8, &[u8]) = match image {
        Some(image) => (0, format_no, image),
        None => (f::DELETED, old_format, &[]),
    };
    update(file, page_size, rel, page_no, slot, (tx, b_page, b_line, rflags, format), data, hints)?;
    if let Some(next) = old_frag {
        delete_tail(file, page_size, rel, old_flags, next, hints)?;
    }
    if let Some((dp_no, dl)) = delta {
        // delete_record: the differences, and whatever they continued in
        let (dflags, dnext) = {
            let p = page(file, page_size, dp_no)?;
            let at = u16_at(p, DPG_RPT_OFFSET + dl as usize * 4) as usize;
            (u16_at(p, at + 10), (u32_at(p, at + 16), u16_at(p, at + 20)))
        };
        delete_line(file, page_size, rel, dp_no, dl, hints)?;
        delete_tail(file, page_size, rel, dflags, dnext, hints)?;
    }
    Ok(())
}

/// How many records a relation's data pages hold - if every one is a
/// plain primary version with nothing behind it (no back version, not a
/// deleted stub, a fragment, a blob); None if any is not. Where that
/// count is also the number of records a reader sees, the relation holds
/// nothing a garbage collector could take away, and where its next
/// record goes depends on its pages alone.
pub fn plain_records(file: &Image, page_size: usize, rel: u16) -> Option<usize> {
    let mut n = 0;
    for dp in crate::pointer::relation_data_pages(file, page_size, rel) {
        let p = crate::page_at(file, page_size, dp)?;
        if p[0] != PageType::Data as u8 {
            return None;
        }
        for i in 0..u16_at(p, 22) as usize {
            let off = u16_at(p, DPG_RPT_OFFSET + i * 4) as usize;
            if off == 0 {
                continue;
            }
            // deleted, chain, fragment, incomplete, blob, and a back pointer
            if u32_at(p, off + 4) != 0 || u16_at(p, off + 10) & (1 | 2 | 4 | 8 | 16) != 0 {
                return None;
            }
            n += 1;
        }
    }
    Some(n)
}

/// A version's data as [backout] is given it: a tail past its format's
/// length that is only fill dropped (what [whole_image] does to the
/// record on a line, for a version read some other way - behind a head).
pub fn trim_to_format(file: &Image, page_size: usize, rel: u16, format: u8, image: &mut Vec<u8>) {
    let length = crate::relation_formats(file, page_size, rel)
        .iter()
        .find(|(n, _)| *n == format)
        .and_then(|(_, descs)| descs.iter().filter(|d| d.offset != 0).last())
        .map_or(0, |d| d.offset as usize + d.length as usize);
    crate::dml::trim_fill_tail(image, length);
}

/// Where a record number lies: the data page of its sequence, and the line.
pub fn page_of(file: &Image, page_size: usize, rel: u16, recno: u64) -> Option<(u32, u16)> {
    let per_dp = crate::format::max_recs_per_dp(page_size);
    let capacity = data_pages_per_pp(page_size);
    let sequence = recno / per_dp;
    let pp = pointer_page_no(file, rel, (sequence / capacity) as u32)?;
    let p = crate::page_at(file, page_size, pp)?;
    let slot = (sequence % capacity) as usize;
    if slot >= u16_at(p, 24) as usize {
        return None;
    }
    let dp = u32_at(p, PPG_PAGE + slot * 4);
    (dp != 0).then_some((dp, (recno % per_dp) as u16))
}

/// Where one relation's data pages lie, asked by SEQUENCE (a record number's
/// high part): the pointer page's slot, as [page_of], with the pointer page
/// last used kept - so a walk over an image frozen earlier does not ask the
/// page index again for each record.
pub struct DataPages {
    rel: u16,
    last: std::cell::Cell<Option<(u32, u32)>>,
}

impl DataPages {
    pub fn of(rel: u16) -> Self {
        DataPages { rel, last: Default::default() }
    }

    pub fn page(&self, file: &Image, page_size: usize, sequence: u32) -> Option<u32> {
        let capacity = data_pages_per_pp(page_size) as u32;
        let (nth, slot) = (sequence / capacity, (sequence % capacity) as usize);
        let pp = match self.last.get() {
            Some((n, pp)) if n == nth => pp,
            _ => {
                let pp = pointer_page_no(file, self.rel, nth)?;
                self.last.set(Some((nth, pp)));
                pp
            }
        };
        let p = crate::page_at(file, page_size, pp)?;
        if slot >= u16_at(p, 24) as usize {
            return None;
        }
        Some(u32_at(p, PPG_PAGE + slot * 4)).filter(|&dp| dp != 0)
    }
}

/// The record number of a line of a data page: `dpg_sequence *
/// max_records + line`.
pub fn record_number(file: &Image, page_size: usize, page_no: u32, line: u16) -> Option<u64> {
    let p = crate::page_at(file, page_size, page_no)?;
    Some(u32_at(p, 16) as u64 * crate::format::max_recs_per_dp(page_size) + line as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PS: usize = 8192;

    /// header, PIP (pages 0-3 taken), a pointer page of relation 42 with
    /// one empty data page
    fn file() -> Image {
        let mut f = vec![0u8; PS * 4];
        f[0] = PageType::Header as u8;
        f[16..18].copy_from_slice(&(PS as u16).to_le_bytes());
        let pip = PS;
        f[pip] = PageType::PageInventory as u8;
        put32(&mut f[pip..], 12, 1);
        f[pip + PIP_BITS_OFFSET..pip + PS].fill(0xff);
        f[pip + PIP_BITS_OFFSET] = 0xf0;
        put32(&mut f[pip..], 16, 4); // pip_min
        put32(&mut f[pip..], 20, 8); // pip_extent
        put32(&mut f[pip..], 24, 4); // pip_used
        let pp = PS * 2;
        f[pp] = PageType::Pointer as u8;
        f[pp + 1] = PPG_EOF;
        put32(&mut f[pp..], 12, 2);
        put16(&mut f[pp..], 24, 1);
        put16(&mut f[pp..], 26, 42);
        put32(&mut f[pp..], PPG_PAGE, 3);
        let dp = PS * 3;
        f[dp] = PageType::Data as u8;
        put32(&mut f[dp..], 12, 3);
        put16(&mut f[dp..], 20, 42);
        Image::from_bytes(&f, PS)
    }

    fn slots(f: &Image) -> Vec<(u32, u8, usize)> {
        let cap = data_pages_per_pp(PS) as usize;
        let p = f.page(2).unwrap();
        (0..u16_at(p, 24) as usize)
            .map(|s| {
                let dp = u32_at(p, PPG_PAGE + s * 4);
                (dp, p[PPG_PAGE + cap * 4 + s], u16_at(f.page(dp).unwrap(), 22) as usize)
            })
            .collect()
    }

    #[test]
    fn pages_fill_with_room_kept_and_the_relation_grows_by_extents() {
        let mut f = file();
        let mut hints = Hints::default();
        let image = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        let mut at = Vec::new();
        for _ in 0..3000 {
            let o = store(&mut f, PS, 42, 1, &image, 7, &mut hints).unwrap();
            at.push(record_number(&f, PS, o.page_no, o.slot).unwrap());
        }
        // each record after the one before it: the natural order is the
        // order of the stores
        assert!(at.windows(2).all(|w| w[0] < w[1]));
        let s = slots(&f);
        let full: Vec<&(u32, u8, usize)> = s.iter().filter(|x| x.1 & PPG_DP_FULL != 0).collect();
        // every full page holds the same number of records: a 25-byte
        // record takes 28 and its line 4, and SPACE_FUDGE keeps 28 more
        // for the back version each may get
        let per = full[0].2;
        assert_eq!(per, (PS - 24) / (28 + 4 + SPACE_FUDGE));
        assert!(full.iter().all(|x| x.2 == per));
        assert_eq!(full.len(), 3000 / per);
        // the first eight pages come one at a time, the rest in extents:
        // eight consecutive pages from a boundary, the unused ones empty
        let pages: Vec<u32> = s.iter().map(|x| x.0).collect();
        assert_eq!(&pages[..8], &[3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(s.len() % 8, 0);
        for e in pages[8..].chunks(8) {
            assert_eq!(e[0] % 8, 0);
            assert!(e.windows(2).all(|w| w[1] == w[0] + 1));
        }
        assert!(s.iter().all(|x| (x.2 == 0) == (x.1 & PPG_DP_EMPTY != 0)));
        assert_eq!(plain_records(&f, PS, 42), Some(3000));
        // ppg_min_space stands at the first page that is not full
        assert_eq!(u16_at(f.page(2).unwrap(), 28) as usize, full.len());
        assert_eq!(hints.last_free_pri_dp, s[full.len()].0);
    }

    #[test]
    fn an_empty_line_is_reused_but_never_line_zero_and_a_scattered_page_is_squeezed() {
        let mut f = file();
        let mut hints = Hints::default();
        let wide = vec![0x5au8; 900];
        let wide: Vec<u8> = wide.iter().enumerate().map(|(i, b)| b ^ (i as u8)).collect();
        let mut lines = Vec::new();
        for _ in 0..6 {
            lines.push(store(&mut f, PS, 42, 1, &wide, 7, &mut hints).unwrap().slot);
        }
        assert_eq!(lines, [0, 1, 2, 3, 4, 5]);
        // lines 0, 2 and 4 go: three holes, none against the free space
        let rec_at = |f: &Image, l: usize| {
            let p = f.page(3).unwrap();
            let (o, n) = (u16_at(p, 24 + l * 4) as usize, u16_at(p, 26 + l * 4) as usize);
            p[o..o + n].to_vec()
        };
        let kept: Vec<Vec<u8>> = [1, 3, 5].iter().map(|&l| rec_at(&f, l)).collect();
        for l in [0usize, 2, 4] {
            let p = crate::page_mut(&mut f, PS, 3).unwrap();
            put16(p, 24 + l * 4, 0);
            put16(p, 26 + l * 4, 0);
        }
        // the first empty line that is not line 0
        let a = store(&mut f, PS, 42, 1, &wide, 7, &mut hints).unwrap();
        assert_eq!((a.page_no, a.slot), (3, 2));
        let b = store(&mut f, PS, 42, 1, &wide, 7, &mut hints).unwrap();
        assert_eq!((b.page_no, b.slot), (3, 4));
        // with line 0 alone empty a new line is added - and by now the
        // room is only there once the page is squeezed
        let big = vec![0x11u8; 0]
            .into_iter()
            .chain((0..2600).map(|i| (i * 7 % 251) as u8))
            .collect::<Vec<u8>>();
        let c = store(&mut f, PS, 42, 1, &big, 7, &mut hints).unwrap();
        assert_eq!((c.page_no, c.slot), (3, 6));
        for (k, &l) in [1usize, 3, 5].iter().enumerate() {
            assert_eq!(rec_at(&f, l), kept[k], "line {} after the squeeze", l);
        }
        // records lie in line order from the page's end, nothing between
        let p = f.page(3).unwrap();
        let mut top = PS;
        for l in 1..7 {
            let (o, n) = (u16_at(p, 24 + l * 4) as usize, u16_at(p, 26 + l * 4) as usize);
            if l == 6 {
                assert!(o + roundup(n) <= top);
            } else {
                assert_eq!(o + roundup(n), top, "line {}", l);
            }
            top = o;
        }
    }

    fn primary(f: &Image, l: usize) -> (usize, usize, u16, u32, u16) {
        let p = f.page(3).unwrap();
        let (o, n) = (u16_at(p, 24 + l * 4) as usize, u16_at(p, 26 + l * 4) as usize);
        (o, n, u16_at(p, o + 10), u32_at(p, o + 4), u16_at(p, o + 8))
    }

    #[test]
    fn an_old_version_goes_behind_its_record_and_an_erase_copies_nothing() {
        use crate::data::flags;
        let mut f = file();
        let mut hints = Hints::default();
        let image: Vec<u8> = (0..300).map(|i| (i * 13 % 251) as u8).collect();
        for _ in 0..4 {
            store(&mut f, PS, 42, 1, &image, 7, &mut hints).unwrap();
        }
        // a change of a few bytes: the old version is stored as differences
        let mut changed = image.clone();
        changed[100] ^= 0xff;
        modify(&mut f, PS, 42, 9, 3, 1, &changed, 1, &mut hints).unwrap();
        let (_, _, fl, b_page, b_line) = primary(&f, 1);
        assert_eq!((fl & flags::DELTA, b_page, b_line), (flags::DELTA, 3, 4));
        let (_, n, bfl, _, _) = primary(&f, 4);
        assert!(bfl & flags::CHAIN != 0 && n < 60, "a back version of {} bytes", n);
        assert_eq!(u32_at(f.page(3).unwrap(), primary(&f, 4).0), 7, "the old version keeps its transaction");
        // an erase: the old record's bytes stay where they are under a new
        // line, the record's line gets a 22-byte stub
        let was = primary(&f, 2).0;
        erase(&mut f, PS, 42, 9, 3, 2, &mut hints).unwrap();
        let (o, n, fl, b_page, b_line) = primary(&f, 2);
        assert_eq!((n, fl & flags::DELETED, b_page, b_line), (22, flags::DELETED, 3, 5));
        assert_ne!(o, was);
        let (bo, _, bfl, _, _) = primary(&f, 5);
        assert_eq!((bo, bfl & flags::CHAIN), (was, flags::CHAIN));
        assert_eq!(plain_records(&f, PS, 42), None);
    }

    #[test]
    fn a_version_of_ones_own_is_rewritten_where_it_lies() {
        use crate::data::flags;
        let free = |f: &Image, n: usize| f.page(1).unwrap()[PIP_BITS_OFFSET + n / 8] & (1 << (n % 8)) != 0;
        let mut f = file();
        let mut hints = Hints::default();
        let image: Vec<u8> = (0..300).map(|i| (i * 13 % 251) as u8).collect();
        for _ in 0..4 {
            store(&mut f, PS, 42, 1, &image, 7, &mut hints).unwrap();
        }
        // changed once: the old version behind, as differences (line 4)
        let mut changed = image.clone();
        changed[100] ^= 0xff;
        modify(&mut f, PS, 42, 9, 3, 1, &changed, 1, &mut hints).unwrap();
        assert_eq!(primary(&f, 1).2 & flags::DELTA, flags::DELTA);
        // changed again by the same transaction: no third version. The
        // differences were FROM the data now going, so the old version is
        // stored again whole (the next line, 5) and the differences go
        let mut again = changed.clone();
        again[200] ^= 0xff;
        rewrite(&mut f, PS, 42, 3, 1, Some(&again), 1, &mut hints).unwrap();
        let (_, _, fl, b_page, b_line) = primary(&f, 1);
        assert_eq!((fl & flags::DELTA, b_page, b_line), (0, 3, 5));
        assert_eq!(u32_at(f.page(3).unwrap(), primary(&f, 1).0), 9, "the version keeps its transaction");
        assert_eq!(u16_at(f.page(3).unwrap(), DPG_RPT_OFFSET + 4 * 4), 0, "the differences' line is given up");
        let (bo, n, bfl, _, _) = primary(&f, 5);
        assert!(bfl & flags::CHAIN != 0 && bfl & flags::DELTA == 0 && n > 300, "a whole back version of {} bytes", n);
        assert_eq!(u32_at(f.page(3).unwrap(), bo), 7);
        let r = crate::data::DataPage::decode(f.page(3).unwrap()).unwrap().record(5).unwrap();
        assert_eq!(crate::data::assembled_image(&f, PS, &r).unwrap(), image);
        // erased by the same transaction: a stub on the line, the old version still behind it
        rewrite(&mut f, PS, 42, 3, 1, None, 1, &mut hints).unwrap();
        let (_, n, fl, b_page, b_line) = primary(&f, 1);
        assert_eq!((n, fl & flags::DELETED, b_page, b_line), (22, flags::DELETED, 3, 5));

        // a record longer than a page, then rewritten short: its tail
        // pages go back to the inventory, and the last line of the page
        // given up brings the count down
        let long: Vec<u8> = (0..20000u32).map(|i| (i * 7919 % 251) as u8).collect();
        let at = store(&mut f, PS, 42, 1, &long, 9, &mut hints).unwrap();
        let tails: Vec<usize> = (4..f.to_bytes().len() / PS).filter(|&n| f.page(n as u32).is_some_and(|p| p[0] == PageType::Data as u8 && p[1] & DPG_ORPHAN != 0)).collect();
        assert_eq!(tails.len(), 2, "{:?}", tails);
        assert!(tails.iter().all(|&n| !free(&f, n)));
        rewrite(&mut f, PS, 42, at.page_no, at.slot, Some(&image), 1, &mut hints).unwrap();
        assert!(tails.iter().all(|&n| free(&f, n)), "the tail pages are free again");
        assert!(tails.iter().all(|&n| u16_at(f.page(n as u32).unwrap(), 22) == 0));
        let r = crate::data::DataPage::decode(f.page(at.page_no).unwrap()).unwrap().record(at.slot).unwrap();
        assert_eq!((r.flags & (flags::INCOMPLETE | flags::LARGE), crate::data::assembled_image(&f, PS, &r).unwrap()), (0, image.clone()));
        assert_eq!(u32_at(f.page(1).unwrap(), 16) as usize, *tails.iter().min().unwrap(), "pip_min comes down to the lowest page freed");
    }

    #[test]
    fn a_writer_without_memory_rewrites_its_own_version_too() {
        use crate::data::flags;
        let mut f = file();
        let image: Vec<u8> = (0..300).map(|i| (i * 13 % 251) as u8).collect();
        for _ in 0..3 {
            store_first(&mut f, PS, 42, 1, &image, 7).unwrap();
        }
        let lines = |f: &Image| (0..u16_at(f.page(3).unwrap(), 22) as usize).filter(|l| u16_at(f.page(3).unwrap(), DPG_RPT_OFFSET + l * 4) != 0).count();
        let mut changed = image.clone();
        changed[100] ^= 0xff;
        // transaction 9, twice: one old version behind, not two
        modify_first(&mut f, PS, 42, 9, 3, 1, &changed, 1).unwrap();
        assert_eq!(lines(&f), 4);
        changed[200] ^= 0xff;
        modify_first(&mut f, PS, 42, 9, 3, 1, &changed, 1).unwrap();
        assert_eq!(lines(&f), 4);
        let r = crate::data::DataPage::decode(f.page(3).unwrap()).unwrap().record(1).unwrap();
        assert_eq!((r.transaction, crate::data::assembled_image(&f, PS, &r).unwrap()), (9, changed.clone()));
        // ...and its delete of it: a stub on the line, the same one behind
        erase_first(&mut f, PS, 42, &[(3, 1)], 9).unwrap();
        assert_eq!(lines(&f), 4);
        let (_, n, fl, b_page, _) = primary(&f, 1);
        assert_eq!((n, fl & flags::DELETED, b_page), (22, flags::DELETED, 3));
        // another transaction's version is not its to rewrite
        modify_first(&mut f, PS, 42, 10, 3, 0, &changed, 1).unwrap();
        assert_eq!(lines(&f), 5);
        // a record it stored and then deletes leaves a stub with nothing behind
        let at = store_first(&mut f, PS, 42, 1, &image, 11).unwrap();
        erase_first(&mut f, PS, 42, &[(at.page_no, at.slot)], 11).unwrap();
        let (_, _, fl, b_page, _) = primary(&f, at.slot as usize);
        assert_eq!((fl & flags::DELETED, b_page), (flags::DELETED, 0));
    }

    #[test]
    fn a_sweep_takes_versions_as_the_engine_takes_them() {
        use crate::data::flags;
        let swept = |f: &Image| (f.page(3).unwrap()[1] & DPG_SWEPT != 0, f.page(2).unwrap()[PPG_PAGE + data_pages_per_pp(PS) as usize * 4] & PPG_DP_SWEPT != 0);
        let mut f = file();
        let mut hints = Hints::default();
        let image: Vec<u8> = (0..300).map(|i| (i * 13 % 251) as u8).collect();
        for _ in 0..4 {
            store(&mut f, PS, 42, 1, &image, 7, &mut hints).unwrap();
        }
        let mut changed = image.clone();
        changed[100] ^= 0xff;
        modify(&mut f, PS, 42, 9, 3, 1, &changed, 1, &mut hints).unwrap(); // differences on line 4
        erase(&mut f, PS, 42, 9, 3, 2, &mut hints).unwrap(); // the old record under line 5
        // versions behind, a stub: a sweeper has work here
        check_swept(&mut f, PS, 42, 3, 9, &mut hints).unwrap();
        assert_eq!(swept(&f), (false, false));

        // transaction 9 never committed. Its update: the version behind
        // is differences, so it is brought forward onto the record's
        // line - under its own transaction - and its old line given up
        backout(&mut f, PS, 42, 3, 1, &image, &mut hints).unwrap();
        let (o, _, fl, b_page, b_line) = primary(&f, 1);
        assert_eq!((fl & (flags::DELTA | flags::CHAIN | flags::DELETED), b_page, b_line), (0, 0, 0));
        assert_eq!(u32_at(f.page(3).unwrap(), o), 7);
        let r = crate::data::DataPage::decode(f.page(3).unwrap()).unwrap().record(1).unwrap();
        assert_eq!(crate::data::assembled_image(&f, PS, &r).unwrap(), image);
        assert_eq!(u16_at(f.page(3).unwrap(), DPG_RPT_OFFSET + 4 * 4), 0);
        // its delete: the old record lies whole on the same page, and
        // the record's line just takes its bytes back
        let was = primary(&f, 5).0;
        backout(&mut f, PS, 42, 3, 2, &[], &mut hints).unwrap();
        let (o, _, fl, b_page, _) = primary(&f, 2);
        assert_eq!((o, fl & (flags::CHAIN | flags::DELETED), b_page), (was, 0, 0));
        assert_eq!(u16_at(f.page(3).unwrap(), 22), 4, "the page's count comes down to its last line in use");

        // nothing but primary versions now: swept, once the oldest
        // interesting transaction has reached theirs
        check_swept(&mut f, PS, 42, 3, 6, &mut hints).unwrap();
        assert_eq!(swept(&f), (false, false));
        check_swept(&mut f, PS, 42, 3, 7, &mut hints).unwrap();
        assert_eq!(swept(&f), (true, true));
        // ...until something is written there
        unsweep(&mut f, PS, &[3]);
        assert_eq!(swept(&f), (false, false));

        // every record gone: the page leaves the relation and is free again
        for line in 0..4 {
            delete_version(&mut f, PS, 42, 3, line, &mut hints).unwrap();
        }
        assert_eq!(u16_at(f.page(2).unwrap(), 24), 0, "the pointer page names no page");
        assert!(f.page(1).unwrap()[PIP_BITS_OFFSET] & (1 << 3) != 0, "page 3 is free in the inventory");
        assert!(delete_version(&mut f, PS, 42, 3, 0, &mut hints).is_err());
    }

    #[test]
    fn a_new_version_the_page_cannot_take_keeps_its_line_and_sends_its_tail_on() {
        use crate::data::flags;
        let mut f = file();
        let mut hints = Hints::default();
        let noise = |n: usize, k: usize| -> Vec<u8> { (0..n).map(|i| ((i * 31 + k * 7) % 253) as u8).collect() };
        // five records of 1500 bytes fill the page past any room for a sixth
        for k in 0..5 {
            store(&mut f, PS, 42, 1, &noise(1500, k), 7, &mut hints).unwrap();
        }
        let grown = noise(3000, 99);
        modify(&mut f, PS, 42, 9, 3, 2, &grown, 1, &mut hints).unwrap();
        let (o, n, fl, _, _) = primary(&f, 2);
        assert!(fl & flags::INCOMPLETE != 0);
        let p = f.page(3).unwrap();
        let (f_page, f_line) = (u32_at(p, o + 16), u16_at(p, o + 20) as usize);
        assert!(f_page > 3, "the tail on a later page, not {}", f_page);
        let t = f.page(f_page).unwrap();
        assert_eq!(t[1] & DPG_SECONDARY, DPG_SECONDARY);
        let (to, tn) = (u16_at(t, 24 + f_line * 4) as usize, u16_at(t, 26 + f_line * 4) as usize);
        assert!(u16_at(t, to + 10) & flags::FRAGMENT != 0);
        // head and tail together are the record
        let piece = |raw: bool, d: &[u8]| if raw { d.to_vec() } else { crate::sqz::unpack(d).unwrap() };
        let mut whole = piece(fl & flags::NOT_PACKED != 0, &p[o + 22..o + n]);
        whole.truncate(3000 - piece(u16_at(t, to + 10) & flags::NOT_PACKED != 0, &t[to + 13..to + tn]).len());
        whole.extend(piece(u16_at(t, to + 10) & flags::NOT_PACKED != 0, &t[to + 13..to + tn]));
        assert_eq!(whole, grown);
    }
}
