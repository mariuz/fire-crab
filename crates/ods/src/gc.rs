//! Garbage-collection and sweep analysis, converted from the version
//! rules in `vio.cpp` (VIO_chase_record_version, the `cannotGC`
//! predicate at vio.cpp:1663). fire-crab is a read-only decoder, so
//! this is the *classification* half of GC: given a database file and
//! its oldest-snapshot threshold, decide which record versions the
//! engine's sweep would remove. `qa/diff-sweep.sh` checks that
//! prediction against what `gfix -sweep` actually removes.
//!
//! The engine's rules, for a version reached as a chain head:
//!
//!   - transaction DEAD (rolled back): the version is backed out. A
//!     rolled-back insert (no back page) removes the whole record; a
//!     rolled-back update reverts to its back version.
//!   - committed DELETED stub with tx < oldest_snapshot: expunged —
//!     the stub and its entire back chain are removed (vio.cpp:1628).
//!   - committed, tx < oldest_snapshot, has a back page, not chained:
//!     the back CHAIN is collectable (the primary stays, every older
//!     version below it goes) — the negation of `cannotGC`
//!     (vio.cpp:1663).
//!   - committed, tx >= oldest_snapshot: kept (a live snapshot may
//!     still need the old versions).

use crate::data::{flags, DataPage, RecordHeader};
use crate::pointer::relation_data_pages;
use crate::tip::TxState;
use crate::tra::TipChain;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GcReport {
    /// Total record-version segments on the relation's data pages
    /// (primaries + back versions + deleted stubs; blobs excluded).
    pub total_versions: u64,
    /// Versions the engine's sweep would remove: back versions below a
    /// collectable primary, expunged deleted stubs (+ their chains),
    /// and backed-out dead versions.
    pub collectable_versions: u64,
    /// Records fully removed (rolled-back inserts, expunged deletes).
    pub records_removed: u64,
    /// Live primaries that remain.
    pub live_records: u64,
}

/// Count the versions in a back-chain starting at (page, line),
/// following `rhd_b_page`/`rhd_b_line` until 0. Bounded by a hop cap
/// to survive malformed chains.
fn chain_len(file: &crate::Image, page_size: usize, mut page: u32, mut line: u16) -> u64 {
    let mut n = 0u64;
    let mut hops = 0;
    while page != 0 && hops < 100_000 {
        let Some(dp) = crate::page_at(file, page_size, page)
            .and_then(DataPage::decode)
        else {
            break;
        };
        let Some(r) = dp.record(line) else { break };
        n += 1;
        page = r.back_page;
        line = r.back_line;
        hops += 1;
    }
    n
}

/// Analyze one relation's collectable garbage against `oldest_snapshot`
/// (the header's OST — the threshold the sweeper uses).
pub fn analyze(
    file: &crate::Image,
    page_size: usize,
    relation: u16,
    oldest_snapshot: u64,
    tips: &TipChain,
) -> GcReport {
    let mut rep = GcReport::default();

    let count_slot = |r: &RecordHeader| -> u64 {
        // a slot's own segment always counts as one version
        let _ = r;
        1
    };

    for dp_no in relation_data_pages(file, page_size, relation) {
        let Some(dp) = crate::page_at(file, page_size, dp_no)
            .and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            if r.flags & flags::BLOB != 0 {
                continue; // blobs are not record versions
            }
            rep.total_versions += count_slot(&r);

            // only classify from chain HEADS (primaries); back versions
            // and fragments are accounted through their heads
            if r.flags & (flags::CHAIN | flags::FRAGMENT) != 0 {
                continue;
            }

            let state = tips.state(r.transaction);
            let back = chain_len(file, page_size, r.back_page, r.back_line);

            match state {
                Some(TxState::Dead) => {
                    // rolled back: whole version backed out; a rolled-
                    // back insert (no back) removes the record
                    rep.collectable_versions += 1;
                    if r.back_page == 0 {
                        rep.records_removed += 1;
                    } else {
                        // reverts to the (committed) back version, which
                        // stays live; deeper back versions below THAT
                        // are handled when sweep re-heads there. Count
                        // only this dead version here.
                        rep.live_records += 1;
                    }
                }
                Some(TxState::Committed) if r.flags & flags::DELETED != 0 => {
                    if r.transaction < oldest_snapshot {
                        // expunge: stub + entire back chain
                        rep.collectable_versions += 1 + back;
                        rep.records_removed += 1;
                    } else {
                        rep.live_records += 1; // deleted but still visible-window
                    }
                }
                Some(TxState::Committed) => {
                    rep.live_records += 1;
                    // cannotGC negated: tx < OST and has a back chain
                    if r.transaction < oldest_snapshot && r.back_page != 0 {
                        rep.collectable_versions += back;
                    }
                }
                _ => {
                    // active / limbo primary: kept, chain kept
                    rep.live_records += 1;
                }
            }
        }
    }
    rep
}

/// Just the raw version count (primaries + back versions + stubs),
/// used to measure a file before and after `gfix -sweep`.
pub fn version_count(file: &crate::Image, page_size: usize, relation: u16) -> u64 {
    let mut n = 0u64;
    for dp_no in relation_data_pages(file, page_size, relation) {
        let Some(dp) = crate::page_at(file, page_size, dp_no)
            .and_then(DataPage::decode)
        else {
            continue;
        };
        for r in dp.records() {
            if r.flags & flags::BLOB == 0 {
                n += 1;
            }
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_arithmetic() {
        // pure unit check of the struct's bookkeeping; the real
        // validation is the differential in qa/diff-sweep.sh
        let r = GcReport {
            total_versions: 600,
            collectable_versions: 500,
            records_removed: 0,
            live_records: 100,
        };
        assert_eq!(r.total_versions - r.collectable_versions, r.live_records);
    }
}

// ===================================================================
// THE WRITE HALF: performing the sweep this module used to predict.
//
// `gfix -sweep` is an ATTACH (isc_dpb_sweep, tag 10) and the work is
// record-level: back out what dead transactions left, expunge deleted
// stubs, and collect the back chains no reader can want. The
// classification above is the specification; what follows makes the
// file match it, with the one liberty fire-crab's isolation model
// grants: THIS server has no snapshots, so no committed back version is
// ever still wanted - the oldest-snapshot threshold that gates the
// engine's collection is always "everything" here.
//
// MEASURED LAWS the shape below comes from (a fire-crab-written file
// with dead transactions, swept by the LIVE ENGINE):
//
//   * versions collapse to the live count, rows unchanged;
//   * the TIP's DEAD ENTRIES STAY DEAD - the sweep does not rewrite
//     history, it advances `hdr_oldest_transaction` PAST it;
//   * oldest-active and oldest-snapshot land at next-transaction.
//
// FAIL-CLOSED, per chain: a chain with a fragmented member, an
// undecodable page, a promotion that does not fit its page, or a LIMBO
// transaction is left whole and counted, never half-freed. A relation
// carrying BLOB records is left whole too - freeing a version without
// freeing its blobs leaks them, and the blob walk is its own slice.

/// What one sweep did, for the trace and the gate's teeth.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SweepOutcome {
    /// index entries of collected versions taken out (`IDX_garbage_collect`)
    pub index_entries_removed: u64,
    pub relations_swept: usize,
    /// always 0 since blob-aware sweeping: kept for the trace's shape
    /// (blob-bearing relations used to be left whole)
    pub relations_skipped_blob: usize,
    /// blob slots freed alongside their collected versions
    pub blobs_removed: u64,
    /// chains left alone: fragmented members, limbo, no room to promote
    pub chains_skipped: u64,
    /// record versions physically freed
    pub versions_removed: u64,
    /// whole records removed (rolled-back inserts, expunged deletes)
    pub records_removed: u64,
    /// ACTIVE transactions with no living owner, marked dead on the way
    pub stale_actives: u64,
}

/// One chain member as the walk sees it.
#[derive(Clone)]
struct Member {
    page: u32,
    slot: u16,
    transaction: u64,
    back_page: u32,
    back_line: u16,
    flags: u16,
}

/// Free a record slot: zero its directory entry. The bytes stay where
/// they are - `find_space` measures free space from the LIVE entries,
/// so a zeroed slot is reusable room, which is also what the engine's
/// own lazily-compacted pages look like.
pub(crate) fn free_slot(file: &mut crate::Image, page_size: usize, page: u32, slot: u16) {
    // a pointer read off a record header can name a page outside the
    // file on a damaged chain: nothing to free, and a panic here would
    // take the server down (review-caught)
    let Some(p) = crate::page_mut(file, page_size, page) else {
        return;
    };
    let dir = crate::data::DPG_RPT_OFFSET + slot as usize * 4;
    if dir + 4 > p.len() {
        return;
    }
    crate::dml::put_u16(p, dir, 0);
    crate::dml::put_u16(p, dir + 2, 0);
}

/// Free ONE version slot and, when the version is fragmented
/// (rhd_incomplete - a catalog patch's cloned head, or an engine
/// fragmented back version), its tail pieces with it. The unit every
/// chain collector frees by.
pub(crate) fn free_version_slot(file: &mut crate::Image, page_size: usize, page: u32, slot: u16) {
    let frag = crate::page_at(file, page_size, page)
        .and_then(DataPage::decode)
        .and_then(|dp| dp.record(slot))
        .and_then(|r| r.frag_ptr);
    if let Some((mut f_page, mut f_line)) = frag {
        let mut fhops = 0usize;
        while f_page != 0 && fhops < 10_000 {
            fhops += 1;
            let next_f = crate::page_at(file, page_size, f_page)
                .and_then(DataPage::decode)
                .and_then(|dp| dp.record(f_line))
                .and_then(|r| r.frag_ptr);
            free_slot(file, page_size, f_page, f_line);
            match next_f {
                Some((np, nl)) => {
                    f_page = np;
                    f_line = nl;
                }
                None => break,
            }
        }
    }
    free_slot(file, page_size, page, slot);
}

/// PURGE one row's back-version chain - the engine's `purge`
/// (vio.cpp:6977) narrowed to a single catalog row at COMMIT: every
/// version behind the head is freed (a fragmented member's tail pieces
/// with it) and the head's back pointer cleared, so no on-disk version
/// still names a blob the same commit is freeing. Without this, the
/// ENGINE's own version GC (a gbak attach's cooperative purge, gfix,
/// sweep) later collects the stale version and frees its blob ids -
/// which by then may be someone else's recycled slots (measured: gbak
/// freed a live RDB$RUNTIME minted into a recycled slot, then died on
/// it with "BLOB not found").
pub(crate) fn purge_row_chain(
    file: &mut crate::Image,
    page_size: usize,
    page: u32,
    slot: u16,
) {
    let head = {
        let Some(dp) = crate::page_at(file, page_size, page).and_then(DataPage::decode) else {
            return;
        };
        let Some(r) = dp.record(slot) else { return };
        (r.back_page, r.back_line)
    };
    let (mut b_page, mut b_line) = head;
    let mut hops = 0usize;
    while b_page != 0 && hops < 10_000 {
        hops += 1;
        let next = {
            let Some(dp) = crate::page_at(file, page_size, b_page).and_then(DataPage::decode)
            else {
                break;
            };
            let Some(r) = dp.record(b_line) else { break };
            (r.back_page, r.back_line)
        };
        free_version_slot(file, page_size, b_page, b_line);
        b_page = next.0;
        b_line = next.1;
    }
    // the head stands alone now
    if head.0 != 0 {
        if let Some(p) = crate::page_mut(file, page_size, page) {
            let dir = crate::data::DPG_RPT_OFFSET + slot as usize * 4;
            let off = crate::u16_at(p, dir) as usize;
            let len = crate::u16_at(p, dir + 2) as usize;
            if len >= 10 && off + len <= p.len() {
                crate::dml::put_u16(p, off + 4, 0); // rhd_b_page low
                crate::dml::put_u16(p, off + 6, 0); // rhd_b_page high
                crate::dml::put_u16(p, off + 8, 0); // rhd_b_line
            }
        }
    }
}

/// [purge_row_chain] for a commit that knows the SNAPSHOTS still live
/// beside it - the engine's intermediate GC (vio.cpp:1655, the active
/// snapshots list) narrowed to one catalog row: a back version a live
/// snapshot still READS (the newest one whose transaction it sees, where
/// it cannot see the head's) stays, relinked behind the head in chain
/// order; every other back version goes, and with it every blob it names
/// that no surviving version (the head or a kept one) names too.
///
/// Measured why: isql runs its DDL in a transaction of its own beside its
/// main SNAPSHOT one, and that snapshot, opened before an ALTER, read NO
/// ROW for the table in RDB$RELATIONS once the old version was purged at
/// the DDL's commit (the engine reads it, at the old format). Holding the
/// whole purge back instead piles the catalog's dead versions up, since
/// isql always has that main transaction - a version made AFTER the
/// snapshot began is one it can never read, and the engine collects it.
///
/// Returns the blob ids the KEPT versions name - the commit's own
/// superseded-blob frees must spare them. `None`: the chain could not be
/// read whole (a delta, a fragment, a format that does not resolve) and
/// NOTHING was touched; the caller then holds every free back.
pub fn purge_row_chain_keeping(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    page: u32,
    slot: u16,
    snaps: &[crate::tra::Snapshot],
) -> Option<Vec<(u16, u64)>> {
    let mut own = crate::PagesOf::record(file, page);
    let file: &mut crate::Image = &mut own;
    let hdr = crate::page_at(file, page_size, page)
        .and_then(DataPage::decode)?
        .record(slot)?
        .clone();
    if hdr.back_page == 0 {
        return Some(Vec::new());
    }
    let chain = chain_members(file, page_size, hdr.back_page, hdr.back_line)?;
    let has_delta = hdr.flags & flags::DELTA != 0 || chain.iter().any(|m| m.flags & flags::DELTA != 0);
    let mut kept: Vec<usize> = Vec::new();
    for s in snaps {
        if s.sees(hdr.transaction) {
            continue;
        }
        if let Some(i) = chain.iter().position(|m| s.sees(m.transaction)) {
            if !kept.contains(&i) {
                kept.push(i);
            }
        }
    }
    if kept.is_empty() {
        // the whole chain goes: nothing is relinked, so how its members
        // are stored - whole or as differences - does not matter
        purge_row_chain(file, page_size, page, slot);
        return Some(Vec::new());
    }
    kept.sort_unstable();
    // every version's blob ids, by its own format, BEFORE anything moves
    let names: std::collections::HashMap<u16, String> =
        crate::list_relations(file, page_size).into_iter().collect();
    let head_img = crate::data::assembled_image(file, page_size, &hdr)?;
    let staying_head = blob_ids_of(file, page_size, rel, &names, &head_img, hdr.format)?;
    let imgs = chain_images(file, page_size, &chain, hdr.flags, head_img)?;
    let mut ids_of: Vec<Vec<(u16, u64)>> = Vec::with_capacity(chain.len());
    for (m, im) in chain.iter().zip(imgs.iter()) {
        if m.flags & flags::DELETED != 0 {
            ids_of.push(Vec::new());
            continue;
        }
        let fmt = crate::page_at(file, page_size, m.page)
            .and_then(DataPage::decode)
            .and_then(|d| d.record(m.slot).map(|r| r.format))?;
        ids_of.push(blob_ids_of(file, page_size, rel, &names, im, fmt)?);
    }
    let kept_ids: Vec<(u16, u64)> = kept.iter().flat_map(|i| ids_of[*i].iter().copied()).collect();
    let mut going: Vec<(u16, u64)> = Vec::new();
    for (i, ids) in ids_of.iter().enumerate() {
        if kept.contains(&i) {
            continue;
        }
        for id in ids {
            if !kept_ids.contains(id) && !staying_head.contains(id) && !going.contains(id) {
                going.push(*id);
            }
        }
    }
    if has_delta {
        // DIFFERENCES ARE ONLY GOOD AGAINST THE VERSION THEY WERE MADE
        // FROM, and relinking puts another one in front of a kept
        // version. So each kept version is stored again as its full image
        // (reconstructed above, through every delta), the head loses
        // `rhd_delta`, and the whole old chain is freed - what the engine
        // does to the versions that stay when it collects around them.
        let mut plan: Vec<(u32, u8, bool, &[u8])> = Vec::with_capacity(kept.len());
        for &i in &kept {
            let m = &chain[i];
            let fmt = crate::page_at(file, page_size, m.page)
                .and_then(DataPage::decode)
                .and_then(|d| d.record(m.slot).map(|r| r.format))?;
            let deleted = m.flags & flags::DELETED != 0;
            if m.flags & flags::LONG_TRANUM != 0
                || m.transaction > u32::MAX as u64
                || !crate::dml::chain_version_fits(page_size, imgs[i].len())
            {
                return None;
            }
            plan.push((m.transaction as u32, fmt, deleted, &imgs[i]));
        }
        // oldest first, so each knows where the one behind it went
        let mut behind = (0u32, 0u16);
        for (tx, fmt, deleted, img) in plan.into_iter().rev() {
            match crate::dml::store_chain_version(file, page_size, rel, tx, behind, fmt, deleted, img) {
                Ok(at) => behind = at,
                // nothing points at what was stored so far: free it, and
                // leave the chain as it was
                Err(_) => {
                    let (mut p, mut l) = behind;
                    while p != 0 {
                        let next = member_at(file, page_size, p, l).map(|m| (m.back_page, m.back_line));
                        free_version_slot(file, page_size, p, l);
                        (p, l) = next.unwrap_or((0, 0));
                    }
                    return None;
                }
            }
        }
        if let Some(p) = crate::page_mut(file, page_size, page) {
            let dir = crate::data::DPG_RPT_OFFSET + slot as usize * 4;
            let off = crate::u16_at(p, dir) as usize;
            let len = crate::u16_at(p, dir + 2) as usize;
            if len >= 12 && off + len <= p.len() {
                crate::dml::put_u16(p, off + 4, (behind.0 & 0xFFFF) as u16);
                crate::dml::put_u16(p, off + 6, (behind.0 >> 16) as u16);
                crate::dml::put_u16(p, off + 8, behind.1);
                let f = crate::u16_at(p, off + 10);
                crate::dml::put_u16(p, off + 10, f & !flags::DELTA);
            }
        }
        for m in chain.iter() {
            free_version_slot(file, page_size, m.page, m.slot);
        }
        for (brel, num) in going {
            free_blob(file, page_size, brel, num);
        }
        return Some(kept_ids);
    }
    // relink: head -> kept[0] -> kept[1] -> ... -> nothing
    let set_back = |file: &mut crate::Image, page: u32, slot: u16, to: Option<(u32, u16)>| {
        if let Some(p) = crate::page_mut(file, page_size, page) {
            let dir = crate::data::DPG_RPT_OFFSET + slot as usize * 4;
            if dir + 4 > p.len() {
                return;
            }
            let off = crate::u16_at(p, dir) as usize;
            let len = crate::u16_at(p, dir + 2) as usize;
            if len >= 10 && off + len <= p.len() {
                let (bp, bl) = to.unwrap_or((0, 0));
                crate::dml::put_u16(p, off + 4, (bp & 0xFFFF) as u16);
                crate::dml::put_u16(p, off + 6, (bp >> 16) as u16);
                crate::dml::put_u16(p, off + 8, bl);
            }
        }
    };
    let at = |i: usize| (chain[i].page, chain[i].slot);
    set_back(file, page, slot, Some(at(kept[0])));
    for w in 0..kept.len() {
        let next = kept.get(w + 1).map(|j| at(*j));
        let (p, l) = at(kept[w]);
        set_back(file, p, l, next);
    }
    for (i, m) in chain.iter().enumerate() {
        if !kept.contains(&i) {
            free_version_slot(file, page_size, m.page, m.slot);
        }
    }
    for (brel, num) in going {
        free_blob(file, page_size, brel, num);
    }
    Some(kept_ids)
}

/// Free ONE blob's storage by id - blb::delete_blob (blb.cpp:2174) +
/// the slot purge DPM_delete does (dpm.epp:822): a level-0 blob is
/// inline in its slot and frees nothing else; a level-1 blob's data
/// pages (the u32 vector after the blh) go back to their PIP first.
/// Level 2 is left alone (three-level blobs never come from the
/// catalog writers - insert_blob_slot refuses anything bigger than a
/// slot - and a partial free is worse than a leak). Returns whether
/// the slot was freed.
pub(crate) fn free_blob(
    file: &mut crate::Image,
    page_size: usize,
    rel: u16,
    recno: u64,
) -> bool {
    let mut own = crate::PagesOf::relation(file, rel);
    let file: &mut crate::Image = &mut own;
    let recs = crate::format::max_recs_per_dp(page_size);
    let dp_index = (recno / recs) as u64;
    let line = (recno % recs) as u16;
    // recnos are DPG_SEQUENCE-positional (insert_blob_slot mints from
    // the page's own dpg_sequence, the engine from ppg_sequence *
    // dp_per_pp) while relation_data_pages COMPACTS zero pointer slots
    // away - after an interior hole (the engine's own GC zeroes a
    // released page's slot and trims ppg_count only from the tail)
    // positional indexing lands on the WRONG page (review-caught: it
    // would free a live blob there). Resolve by the page's OWN sequence.
    let pages = crate::relation_data_pages(file, page_size, rel);
    let by_seq = |p: &u32| {
        crate::page_at(file, page_size, *p)
            .map(|b| crate::u32_at(b, 16) as u64 == dp_index)
            .unwrap_or(false)
    };
    let candidate = pages.get(dp_index as usize).copied().filter(|p| by_seq(p));
    let Some(dp_no) = candidate.or_else(|| pages.iter().find(|p| by_seq(p)).copied()) else {
        return false;
    };
    let pages: Vec<u32> = {
        let Some(dp) = crate::page_at(file, page_size, dp_no).and_then(DataPage::decode) else {
            return false;
        };
        let Some(b) = dp.slot_bytes(line) else {
            return false;
        };
        if b.len() < 28 || crate::u16_at(b, 10) & flags::BLOB == 0 {
            return false; // not a blob (already freed, or reused): leave it
        }
        let numbers = |v: &[u8]| -> Vec<u32> {
            v.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).filter(|p| *p != 0).collect()
        };
        match b[27] {
            0 => Vec::new(),
            1 => numbers(&b[28..]),
            2 => {
                // the pointer pages, and the data pages each one lists
                let mut all = Vec::new();
                for pp in numbers(&b[28..]) {
                    let Some(p) = crate::page_at(file, page_size, pp).filter(|p| p[0] == 8 && p[1] & crate::dml::BLP_POINTERS != 0)
                    else {
                        return false; // not what the header says: leak, not corrupt
                    };
                    let len = usize::from(crate::u16_at(p, 24));
                    let Some(list) = p.get(crate::dml::BLP_DATA_OFFSET..crate::dml::BLP_DATA_OFFSET + len) else {
                        return false;
                    };
                    all.extend(numbers(list));
                    all.push(pp);
                }
                all
            }
            _ => return false,
        }
    };
    for p in pages {
        let _ = crate::dml::release_page(file, page_size, p);
    }
    free_slot(file, page_size, dp_no, line);
    true
}

/// Read one record's header fields straight off the page.
fn member_at(file: &crate::Image, page_size: usize, page: u32, slot: u16) -> Option<Member> {
    let dp = crate::page_at(file, page_size, page).and_then(DataPage::decode)?;
    let r = dp.record(slot)?;
    Some(Member {
        page,
        slot,
        transaction: r.transaction,
        back_page: r.back_page,
        back_line: r.back_line,
        flags: r.flags,
    })
}

/// The whole back chain FROM (page, line), validated: every member
/// present, none a bare tail piece. An INCOMPLETE (fragmented) member
/// is fine - [free_version_slot] takes its pieces with it and
/// `assembled_image` reads it whole. `None` = the chain cannot be
/// swept safely.
fn chain_members(
    file: &crate::Image,
    page_size: usize,
    mut page: u32,
    mut line: u16,
) -> Option<Vec<Member>> {
    let mut out = Vec::new();
    let mut hops = 0;
    while page != 0 {
        if hops >= 100_000 {
            return None;
        }
        hops += 1;
        let m = member_at(file, page_size, page, line)?;
        if m.flags & flags::FRAGMENT != 0 {
            return None;
        }
        page = m.back_page;
        line = m.back_line;
        out.push(m);
    }
    Some(out)
}

/// Each chain member's FULL image, reconstructing deltas as it walks
/// newest-to-oldest.
///
/// `rhd_delta` says "PRIOR version is differences only" (ods.h:1012),
/// so the flag that decides how a member is stored sits on the version
/// IN FRONT of it - the head's for the first member, member i-1's for
/// member i. Reading it off the member ITSELF (which this did at
/// first) hands a raw delta stream to the field decoder on any
/// engine-written chain: the blob ids come out garbage or missing, and
/// a garbage id can name a LIVE blob (review-caught corruption; fc's
/// own writer stores differences too, since dml.rs's prepare_update rule).
/// `front_flags`/`prev` describe that version in front; `None` = some
/// member cannot be read whole and the caller leaves the chain.
fn chain_images(
    file: &crate::Image,
    page_size: usize,
    members: &[Member],
    front_flags: u16,
    mut prev: Vec<u8>,
) -> Option<Vec<Vec<u8>>> {
    let mut out = Vec::with_capacity(members.len());
    let mut front = front_flags;
    for m in members {
        let hdr = crate::page_at(file, page_size, m.page)
            .and_then(DataPage::decode)?
            .record(m.slot)?
            .clone();
        let raw = crate::data::assembled_image(file, page_size, &hdr)?;
        let img = if front & flags::DELTA != 0 {
            // a delta with nothing to apply it against (an empty front
            // image - a data-less stub) cannot be reconstructed
            if prev.is_empty() {
                return None;
            }
            crate::tra::apply_differences(&raw, &prev)?
        } else {
            raw
        };
        out.push(img.clone());
        front = m.flags;
        prev = img;
    }
    Some(out)
}

/// The blob ids a version image names, under the relation's format for
/// that version - the unit of the going-minus-staying diff
/// (blb.cpp:424: identity is the (relation, recno) id). `None` when the
/// format cannot be resolved - the caller must then LEAVE the chain
/// rather than free blind.
fn blob_ids_of(
    file: &crate::Image,
    page_size: usize,
    rel: u16,
    names: &std::collections::HashMap<u16, String>,
    image: &[u8],
    format: u8,
) -> Option<Vec<(u16, u64)>> {
    let descs = {
        let fm = crate::relation_formats(file, page_size, rel);
        match fm.iter().find(|(n, _)| *n == format) {
            Some((_, d)) => Some(d.clone()),
            None => {
                // a system relation's formats are computed, not stored -
                // but only the version's OWN format number will do: a
                // near-enough format lays the blob fields at the wrong
                // offsets, which is freeing blind by another name
                let name = names.get(&rel)?;
                let sf = crate::sysfmt::system_relation_formats(file, page_size, name)?;
                sf.iter().find(|(n, _)| *n == format).map(|(_, d)| d.clone())
            }
        }
    }?;
    let vals = crate::format::decode_record(image, &descs);
    Some(
        vals.iter()
            .filter_map(|v| match v {
                // the empty bid is ALL zero (blb.h isEmpty) - recno 0
                // alone is a legitimate id: slot 0 of sequence 0
                // (review-cycle catch: row 1's original blob lives
                // there and was never freed)
                crate::format::Value::Blob(brel, num) if !(*brel == 0 && *num == 0) => {
                    // AN ID THIS RELATION DOES NOT OWN IS IGNORED, the
                    // engine's own rule (blb.cpp:474/513, hvlad's guard:
                    // "not owned by relation ... ignored" - such ids DO
                    // occur in real user data). Freeing one would free a
                    // live blob of the relation it really names.
                    if *brel != rel {
                        return None;
                    }
                    Some((*brel, *num))
                }
                _ => None,
            })
            .collect(),
    )
}

/// `IDX_garbage_collect` for the sweep: the indexes of one relation whose
/// keys can be built here from a version's image - plain ones (no
/// expression, no condition) in their settled state, of a user relation.
struct IndexGc {
    /// (index id, (field, itype) per segment, descending, unique)
    indexes: Vec<(u8, Vec<(u16, u16)>, bool, bool)>,
    formats: Vec<(u8, Vec<crate::format::Descriptor>)>,
    recs: u64,
    /// an index of the relation is not among them: its entries stay
    partial: bool,
}

/// What is happening to a record's versions, which decides the keys
/// that go and the ones that hold them back.
#[derive(Clone, Copy, PartialEq)]
enum Going {
    /// the record whole - a rolled-back insert, an expunged delete
    Record,
    /// everything behind the newest version (`purge`): that one stays
    Behind,
    /// the newest version (`VIO_backout`): everything behind it stays
    Newest,
}

impl IndexGc {
    fn of(file: &crate::Image, page_size: usize, rel: u16) -> Option<IndexGc> {
        if rel < 128 {
            return None;
        }
        let irt = crate::btr::find_index_root(file, page_size, rel)?;
        let plain = crate::btw::IRT_UNIQUE | crate::btw::IRT_DESCENDING | crate::btw::IRT_FOREIGN | crate::btw::IRT_PRIMARY;
        let mut indexes = Vec::new();
        let mut partial = false;
        for e in irt.entries() {
            partial |= e.root_page != 0;
            if e.root_page == 0 || e.state != crate::btr::IRT_NORMAL || e.flags & !plain != 0 || e.key_count == 0 {
                continue;
            }
            let Some((segs, _)) = crate::btw::index_segments(file, page_size, rel, e.id, e.key_count as usize) else { continue };
            indexes.push((e.id, segs, e.flags & crate::btw::IRT_DESCENDING != 0, e.flags & crate::btw::IRT_UNIQUE != 0));
        }
        partial &= irt.entries().filter(|e| e.root_page != 0).count() != indexes.len();
        if indexes.is_empty() && !partial {
            return None;
        }
        Some(IndexGc { indexes, formats: crate::relation_formats(file, page_size, rel), recs: crate::format::max_recs_per_dp(page_size), partial })
    }

    /// A version's key in one index; `None` when it cannot be built -
    /// an unknown format, a segment the format does not hold, a value
    /// that does not key.
    fn key(&self, index: usize, image: &[u8], format: u8) -> Option<Vec<u8>> {
        let (_, segs, descending, unique) = &self.indexes[index];
        let descs = &self.formats.iter().find(|(n, _)| *n == format)?.1;
        let values = crate::format::decode_record(image, descs);
        let mut key_segs = Vec::with_capacity(segs.len());
        for (field, itype) in segs {
            let d = descs.get(*field as usize)?;
            key_segs.push(crate::btw::KeySeg { itype: *itype, value: values.get(*field as usize)?, scale: d.scale, charset: crate::intl::charset_id(d.sub_type) });
        }
        crate::btw::build_index_key(&key_segs, *descending, *unique).map(|(k, _)| k)
    }

    /// Take out the entries of the keys that go with no version left to
    /// hold them. Read BEFORE the page work, off the chain as it stands.
    /// Whatever cannot be read or keyed leaves its entries where they
    /// are: an entry too many is garbage, one too few is a record an
    /// index no longer finds.
    fn collect(&self, file: &mut crate::Image, page_size: usize, rel: u16, dp_no: u32, slot: u16, what: Going) -> u64 {
        let Some(chain) = chain_members(file, page_size, dp_no, slot) else { return 0 };
        let Some(head) = chain.first() else { return 0 };
        let version = |m: &Member| crate::page_at(file, page_size, m.page).and_then(DataPage::decode).and_then(|d| d.record(m.slot).map(|r| r.clone()));
        let Some(head_hdr) = version(head) else { return 0 };
        let head_image = if head.flags & flags::DELETED != 0 {
            Vec::new()
        } else {
            match crate::data::assembled_image(file, page_size, &head_hdr) {
                Some(i) => i,
                None => return 0,
            }
        };
        let Some(behind) = chain_images(file, page_size, &chain[1..], head.flags, head_image.clone()) else { return 0 };
        // (image, format), a deleted stub holding none
        let mut versions: Vec<(Vec<u8>, u8)> = Vec::new();
        let mut is_head: Vec<bool> = Vec::new();
        if head.flags & flags::DELETED == 0 {
            versions.push((head_image, head_hdr.format));
            is_head.push(true);
        }
        for (m, image) in chain[1..].iter().zip(behind) {
            if m.flags & flags::DELETED != 0 {
                continue;
            }
            let Some(h) = version(m) else { return 0 };
            versions.push((image, h.format));
            is_head.push(false);
        }
        let sequence = match crate::page_at(file, page_size, dp_no) {
            Some(p) => crate::u32_at(p, 16) as u64,
            None => return 0,
        };
        let recno = sequence * self.recs + slot as u64;
        let goes = |head: bool| match what {
            Going::Record => true,
            Going::Behind => !head,
            Going::Newest => head,
        };
        let mut removed = 0;
        for index in 0..self.indexes.len() {
            let (mut going, mut staying): (Vec<Vec<u8>>, Vec<Vec<u8>>) = (Vec::new(), Vec::new());
            let mut blind = false;
            for ((image, format), &head) in versions.iter().zip(&is_head) {
                match (self.key(index, image, *format), goes(head)) {
                    (Some(k), true) => going.push(k),
                    (Some(k), false) => staying.push(k),
                    (None, true) => {}
                    // a version that stays and cannot be keyed: nothing
                    // may be taken from under it
                    (None, false) => blind = true,
                }
            }
            if blind {
                continue;
            }
            going.sort();
            going.dedup();
            going.retain(|k| !staying.contains(k));
            let (id, _, descending, _) = &self.indexes[index];
            for k in going {
                if crate::btw::remove_index_entry(file, page_size, rel, *id, &k, recno, *descending) == Ok(true) {
                    removed += 1;
                }
            }
        }
        removed
    }
}

/// Every relation with a pointer page, straight off the pages - the
/// same catalog-free reading `relation_data_pages` does.
fn relations_of(file: &crate::Image, page_size: usize) -> Vec<u16> {
    let mut rels: Vec<u16> = file
        .pages()
        .filter(|p| p[0] == crate::PageType::Pointer as u8)
        .map(|p| crate::u16_at(p, 26)) // ppg_relation
        .collect();
    rels.sort_unstable();
    rels.dedup();
    rels
}

/// Perform the sweep. What goes is decided here; HOW it goes is the
/// engine's page work in `ods::dpm` - `delete_version` (`purge`,
/// `expunge`: `delete_record`), `backout` (`VIO_backout`), and
/// `check_swept` as each data page is left - so a swept relation lies as
/// `gfix -sweep` leaves it (`tests/live.rs`,
/// `a_sweep_leaves_what_the_engines_sweep_leaves`). The index entries of
/// the versions collected go with them ([IndexGc], `IDX_garbage_collect`)
/// for a user relation's plain indexes, the index pages they thin out
/// merged and given back (`btw::remove_index_entry`); a system relation's, and an
/// expression or partial index's, stay.
///
/// `is_held` answers whether an ACTIVE transaction
/// still belongs to a living attachment (the lock table's question);
/// one that does is skipped, one that does not is garbage - marked DEAD
/// in the TIP and backed out like any other dead transaction.
pub fn sweep(
    file: &mut crate::Image,
    page_size: usize,
    is_held: &dyn Fn(u64) -> bool,
) -> Result<SweepOutcome, String> {
    pass(file, page_size, is_held, &|_| true, None)
}

/// [sweep] beside transactions that still read: `seen` answers whether
/// every living snapshot sees what a transaction committed. Where one does
/// not, the versions behind that transaction's stay for it.
pub fn sweep_beside(
    file: &mut crate::Image,
    page_size: usize,
    is_held: &dyn Fn(u64) -> bool,
    seen: &dyn Fn(u64) -> bool,
) -> Result<SweepOutcome, String> {
    pass(file, page_size, is_held, seen, None)
}

/// Collect on the data pages a transaction has written, once it has ended:
/// what a rollback left (the engine takes it off by its undo log) and what
/// a commit put out of every reader's sight (`seen`, as [sweep_beside]).
/// User relations only, and only those whose every index [IndexGc] keeps -
/// a record number is used again as soon as its line is free, and must not
/// be named by an entry of the record that is gone. A transaction still
/// active is left alone, whoever holds it.
pub fn collect_pages(
    file: &mut crate::Image,
    page_size: usize,
    pages: &[u32],
    seen: &dyn Fn(u64) -> bool,
) -> Result<SweepOutcome, String> {
    let mut of: std::collections::BTreeMap<u16, Vec<u32>> = std::collections::BTreeMap::new();
    for &n in pages {
        let Some(p) = file.page(n).filter(|p| p[0] == crate::PageType::Data as u8) else { continue };
        let rel = crate::u16_at(p, 20);
        // (most pages hold nothing to collect: an INSERT's)
        let garbage = DataPage::decode(p).is_some_and(|dp| {
            dp.records().any(|r| r.flags & (flags::CHAIN | flags::FRAGMENT | flags::BLOB) == 0 && (r.back_page != 0 || r.flags & flags::DELETED != 0))
        });
        if rel >= 128 && (garbage || dead_inserts(file, page_size, n)) {
            of.entry(rel).or_default().push(n);
        }
    }
    if of.is_empty() {
        return Ok(SweepOutcome::default());
    }
    pass(file, page_size, &|_| true, seen, Some(&of))
}

/// Does a data page hold a record of a transaction that is dead?
fn dead_inserts(file: &crate::Image, page_size: usize, page: u32) -> bool {
    let Some(tips) = TipChain::read(file, page_size) else { return false };
    let mut last = 0;
    file.page(page).and_then(DataPage::decode).is_some_and(|dp| {
        dp.records().any(|r| {
            if r.flags & (flags::CHAIN | flags::FRAGMENT | flags::BLOB) != 0 || r.transaction == last {
                return false;
            }
            last = r.transaction;
            last != 0 && tips.state(last) == Some(TxState::Dead)
        })
    })
}

fn pass(
    file: &mut crate::Image,
    page_size: usize,
    is_held: &dyn Fn(u64) -> bool,
    seen: &dyn Fn(u64) -> bool,
    only: Option<&std::collections::BTreeMap<u16, Vec<u32>>>,
) -> Result<SweepOutcome, String> {
    let mut out = SweepOutcome::default();
    // the sweeper's `tra_oldest`: the oldest interesting transaction as
    // the header has it when the sweep begins (`check_swept`)
    let oldest = crate::page_at(file, page_size, 0).map(|h| crate::u64_at(h, 48)).ok_or("no header page")?;
    let mut stale_marked: Vec<u64> = Vec::new();
    // relation names, for resolving SYSTEM relations' computed formats
    // when a version's blob fields need decoding
    let names: std::collections::HashMap<u16, String> = match only {
        None => crate::list_relations(file, page_size).into_iter().collect(),
        Some(_) => Default::default(),
    };
    // (a pass over some pages changes no transaction's state)
    let begun = only.map(|_| file.clone());
    let known = begun.as_ref().and_then(|f| TipChain::read(f, page_size));
    let rels = only.map_or_else(|| relations_of(file, page_size), |o| o.keys().copied().collect());
    for rel in rels {
        let pages = match only {
            None => relation_data_pages(file, page_size, rel),
            Some(o) => o[&rel].clone(),
        };
        // the page work is the engine's: a version goes as `delete_record`
        // takes it (`DPM_delete` - the page's count, its full mark, an
        // emptied page out of the relation and back in the inventory)
        let mut hints = crate::dpm::Hints::default();
        let index_gc = IndexGc::of(file, page_size, rel);
        if only.is_some() && index_gc.as_ref().is_some_and(|g| g.partial) {
            continue;
        }
        let mut unkey = |file: &mut crate::Image, dp_no: u32, slot: u16, what: Going| {
            index_gc.as_ref().map_or(0, |g| g.collect(file, page_size, rel, dp_no, slot, what))
        };
        // a relation with NO blob slots sweeps the fast way - no image
        // decoding, exactly the pre-blob-aware behavior (this is every
        // ordinary table, and the synthetic files unit tests build)
        let rel_has_blobs = pages.iter().any(|dp_no| {
            crate::page_at(file, page_size, *dp_no)
                .and_then(DataPage::decode)
                .map(|dp| dp.records().any(|r| r.flags & flags::BLOB != 0))
                .unwrap_or(false)
        }) || only.is_some()
            && crate::relation_formats(file, page_size, rel)
                .iter()
                .any(|(_, descs)| descs.iter().any(|d| d.dtype == crate::format::dtype::BLOB));
        out.relations_swept += 1;
        for dp_no in pages {
            let Some(dp) = crate::page_at(file, page_size, dp_no).and_then(DataPage::decode) else {
                continue;
            };
            let heads: Vec<u16> = dp
                .records()
                .filter(|r| r.flags & (flags::CHAIN | flags::FRAGMENT | flags::BLOB) == 0)
                .map(|r| r.slot)
                .collect();
            'heads: for slot in heads {
                // the head is re-read each iteration: a promotion
                // REPLACES it, and the new head is judged afresh
                loop {
                    let Some(head) = member_at(file, page_size, dp_no, slot) else {
                        break;
                    };
                    if head.flags & flags::FRAGMENT != 0 {
                        out.chains_skipped += 1;
                        continue 'heads;
                    }
                    let read;
                    let tips = match &known {
                        Some(t) => t,
                        None => {
                            read = TipChain::read(file, page_size).ok_or("no transaction inventory to sweep against")?;
                            &read
                        }
                    };
                    let state = if head.transaction == 0 {
                        Some(TxState::Committed)
                    } else {
                        tips.state(head.transaction)
                    };
                    match state {
                        Some(TxState::Active) => {
                            if is_held(head.transaction) {
                                continue 'heads; // somebody's live work
                            }
                            // an active nobody owns is a rollback that
                            // never landed - the engine's probe on the
                            // transaction lock reaches the same verdict
                            if !stale_marked.contains(&head.transaction) {
                                crate::dml::set_tx_state(
                                    file,
                                    page_size,
                                    head.transaction,
                                    TxState::Dead,
                                )?;
                                stale_marked.push(head.transaction);
                                out.stale_actives += 1;
                            }
                            // ...and the loop re-reads it as dead
                        }
                        Some(TxState::Dead) => {
                            if head.back_page == 0 {
                                // a rolled-back INSERT: the record was
                                // never anything else - its blobs go
                                // with it (VIO_backout's
                                // BLB_garbage_collect: nothing stays)
                                let going = if !rel_has_blobs {
                                    Vec::new()
                                } else {
                                    let hdr = crate::page_at(file, page_size, dp_no)
                                        .and_then(DataPage::decode)
                                        .and_then(|dp| dp.record(slot).map(|r| r.clone()));
                                    let Some(hdr) = hdr else {
                                        out.chains_skipped += 1;
                                        continue 'heads;
                                    };
                                    let img =
                                        crate::data::assembled_image(file, page_size, &hdr);
                                    let Some(img) = img else {
                                        out.chains_skipped += 1;
                                        continue 'heads;
                                    };
                                    let ids = blob_ids_of(
                                        file, page_size, rel, &names, &img, hdr.format,
                                    );
                                    let Some(ids) = ids else {
                                        // no format to decode by: leave
                                        // the record whole, never free
                                        // blind
                                        out.chains_skipped += 1;
                                        continue 'heads;
                                    };
                                    ids
                                };
                                out.index_entries_removed += unkey(file, dp_no, slot, Going::Record);
                                crate::dpm::delete_version(file, page_size, rel, dp_no, slot, &mut hints)?;
                                for (brel, num) in going {
                                    if free_blob(file, page_size, brel, num) {
                                        out.blobs_removed += 1;
                                    }
                                }
                                out.versions_removed += 1;
                                out.records_removed += 1;
                                continue 'heads;
                            }
                            // a rolled-back UPDATE (or DELETE): the back
                            // version is the record. PROMOTE it into the
                            // head slot, then judge the new head again.
                            let Some(back) =
                                member_at(file, page_size, head.back_page, head.back_line)
                            else {
                                out.chains_skipped += 1;
                                continue 'heads;
                            };
                            if back.flags & flags::FRAGMENT != 0 {
                                out.chains_skipped += 1;
                                continue 'heads;
                            }
                            // the stored image of the promoted version:
                            // a DELTA back version reconstructs against
                            // the head it is about to replace
                            let image = {
                                let back_hdr = {
                                    let dp2 = crate::page_at(file, page_size, head.back_page)
                                        .and_then(DataPage::decode)
                                        .ok_or("back page undecodable mid-sweep")?;
                                    dp2.record(head.back_line)
                                        .ok_or("back slot gone mid-sweep")?
                                        .clone()
                                };
                                let back_data =
                                    crate::data::assembled_image(file, page_size, &back_hdr);
                                let Some(back_data) = back_data else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                if head.flags & flags::DELTA != 0 {
                                    let head_hdr = {
                                        let dp2 = crate::page_at(file, page_size, dp_no)
                                            .and_then(DataPage::decode)
                                            .ok_or("head page undecodable mid-sweep")?;
                                        dp2.record(slot)
                                            .ok_or("head slot gone mid-sweep")?
                                            .clone()
                                    };
                                    let Some(head_img) =
                                        crate::data::assembled_image(file, page_size, &head_hdr)
                                    else {
                                        out.chains_skipped += 1;
                                        continue 'heads;
                                    };
                                    match crate::tra::apply_differences(&back_data, &head_img) {
                                        Some(img) => img,
                                        None => {
                                            out.chains_skipped += 1;
                                            continue 'heads;
                                        }
                                    }
                                } else {
                                    back_data
                                }
                            };
                            // a 64-bit id would truncate in the 32-bit
                            // header slot below (LONG_TRANUM is a reader
                            // here, not a writer) - skip, never corrupt
                            if back.transaction > u32::MAX as u64 {
                                out.chains_skipped += 1;
                                continue 'heads;
                            }
                            // the DEAD head's blobs go with it - minus
                            // anything the surviving versions still
                            // name (BLB_garbage_collect's going-minus-
                            // staying; identity is the id)
                            let dead_going = if !rel_has_blobs {
                                Vec::new()
                            } else {
                                let hdr = crate::page_at(file, page_size, dp_no)
                                    .and_then(DataPage::decode)
                                    .and_then(|dp| dp.record(slot).map(|r| r.clone()));
                                let Some(hdr) = hdr else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                let img = crate::data::assembled_image(file, page_size, &hdr);
                                let Some(img) = img else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                let going =
                                    blob_ids_of(file, page_size, rel, &names, &img, hdr.format);
                                let back_fmt2 = {
                                    let dp2 = crate::page_at(file, page_size, head.back_page)
                                        .and_then(DataPage::decode);
                                    match dp2
                                        .and_then(|d| d.record(head.back_line).map(|r| r.format))
                                    {
                                        Some(f) => f,
                                        None => {
                                            out.chains_skipped += 1;
                                            continue 'heads;
                                        }
                                    }
                                };
                                let staying_promoted = blob_ids_of(
                                    file, page_size, rel, &names, &image, back_fmt2,
                                );
                                let deeper: Option<Vec<(u16, u64)>> = (|| {
                                    let members = chain_members(
                                        file, page_size, back.back_page, back.back_line,
                                    )?;
                                    // the versions behind `back`: it
                                    // is the one in front of them
                                    let imgs = chain_images(
                                        file, page_size, &members, back.flags, image.clone(),
                                    )?;
                                    let mut ids = Vec::new();
                                    for (m, im) in members.iter().zip(imgs.iter()) {
                                        if m.flags & flags::DELETED != 0 {
                                            continue;
                                        }
                                        let fmt = crate::page_at(file, page_size, m.page)
                                            .and_then(DataPage::decode)
                                            .and_then(|d| d.record(m.slot).map(|r| r.format))?;
                                        ids.extend(blob_ids_of(
                                            file, page_size, rel, &names, im, fmt,
                                        )?);
                                    }
                                    Some(ids)
                                })();
                                match (going, staying_promoted, deeper) {
                                    (Some(g), Some(mut st), Some(deep)) => {
                                        st.extend(deep);
                                        g.into_iter()
                                            .filter(|id| !st.contains(id))
                                            .collect::<Vec<_>>()
                                    }
                                    _ => {
                                        // formats unreadable: leave the
                                        // chain whole, never free blind
                                        out.chains_skipped += 1;
                                        continue 'heads;
                                    }
                                }
                            };
                            // rebuild the record: the back version's own
                            // identity, CHAIN dropped (it is the head
                            // now), DELTA dropped (the image is stored
                            // whole)
                            // the assembled image can carry the FILL pad
                            // as literal zero data (a raw record shorter
                            // than RHDF_SIZE); re-packing it would make
                            // a record that unpacks past fmt_length -
                            // engine BUGCHECK 179 - so trim to the back
                            // version's own format length first
                            let mut image = image;
                            {
                                let back_fmt = {
                                    let dp2 = crate::page_at(file, page_size, head.back_page)
                                        .and_then(DataPage::decode)
                                        .ok_or("back page undecodable mid-sweep")?;
                                    dp2.record(head.back_line)
                                        .ok_or("back slot gone mid-sweep")?
                                        .format
                                };
                                let fmt_len = crate::relation_formats(file, page_size, rel)
                                    .iter()
                                    .find(|(n, _)| *n == back_fmt)
                                    .and_then(|(_, descs)| {
                                        descs.iter().filter(|d| d.offset != 0).last()
                                    })
                                    .map(|d| d.offset as usize + d.length as usize)
                                    .unwrap_or(0);
                                crate::dml::trim_fill_tail(&mut image, fmt_len);
                            }
                            // the page work is `VIO_backout`'s: the old
                            // version takes the record's line, where it
                            // lies if the two share a page, brought
                            // forward if not
                            out.index_entries_removed += unkey(file, dp_no, slot, Going::Newest);
                            crate::dpm::backout(file, page_size, rel, dp_no, slot, &image, &mut hints)?;
                            for (brel, num) in dead_going {
                                if free_blob(file, page_size, brel, num) {
                                    out.blobs_removed += 1;
                                }
                            }
                            out.versions_removed += 1;
                            // loop: judge the promoted head
                        }
                        // a living snapshot reads what is behind it
                        Some(TxState::Committed) if !seen(head.transaction) => continue 'heads,
                        Some(TxState::Committed) => {
                            if head.flags & flags::DELETED != 0 {
                                // an expunge: the stub, its whole chain,
                                // and every blob any member names (no
                                // snapshot here can want them - the
                                // engine's expunge -> BLB_garbage_collect
                                // with nothing staying)
                                let Some(chain) =
                                    chain_members(file, page_size, dp_no, slot)
                                else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                let going: Option<Vec<(u16, u64)>> = if !rel_has_blobs {
                                    Some(Vec::new())
                                } else { (|| {
                                    // the stub carries no data; images
                                    // start at the first real member
                                    let below = &chain[1..];
                                    // the stub is in front of below[0]
                                    // and carries no image: a delta
                                    // there cannot be reconstructed and
                                    // chain_images declines
                                    let imgs = chain_images(
                                        file, page_size, below, chain[0].flags, Vec::new(),
                                    )?;
                                    let mut ids = Vec::new();
                                    for (m, im) in below.iter().zip(imgs.iter()) {
                                        if m.flags & flags::DELETED != 0 {
                                            continue;
                                        }
                                        let fmt = crate::page_at(file, page_size, m.page)
                                            .and_then(DataPage::decode)
                                            .and_then(|d| d.record(m.slot).map(|r| r.format))?;
                                        ids.extend(blob_ids_of(
                                            file, page_size, rel, &names, im, fmt,
                                        )?);
                                    }
                                    Some(ids)
                                })() };
                                let Some(going) = going else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                out.index_entries_removed += unkey(file, dp_no, slot, Going::Record);
                                for m in &chain {
                                    crate::dpm::delete_version(file, page_size, rel, m.page, m.slot, &mut hints)?;
                                }
                                for (brel, num) in going {
                                    if free_blob(file, page_size, brel, num) {
                                        out.blobs_removed += 1;
                                    }
                                }
                                out.versions_removed += chain.len() as u64;
                                out.records_removed += 1;
                                continue 'heads;
                            }
                            if head.back_page != 0 {
                                // a live record's history: collect the
                                // chain BELOW the head, its blobs going
                                // minus what the head still names, then
                                // cut the head's back pointer
                                let Some(chain) = chain_members(
                                    file,
                                    page_size,
                                    head.back_page,
                                    head.back_line,
                                ) else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                let going: Option<Vec<(u16, u64)>> = if !rel_has_blobs {
                                    Some(Vec::new())
                                } else { (|| {
                                    let hdr = crate::page_at(file, page_size, dp_no)
                                        .and_then(DataPage::decode)?
                                        .record(slot)?
                                        .clone();
                                    let head_img = crate::data::assembled_image(
                                        file, page_size, &hdr,
                                    )?;
                                    let staying = blob_ids_of(
                                        file, page_size, rel, &names, &head_img, hdr.format,
                                    )?;
                                    let imgs = chain_images(
                                        file, page_size, &chain, hdr.flags, head_img,
                                    )?;
                                    let mut ids: Vec<(u16, u64)> = Vec::new();
                                    for (m, im) in chain.iter().zip(imgs.iter()) {
                                        if m.flags & flags::DELETED != 0 {
                                            continue;
                                        }
                                        let fmt = crate::page_at(file, page_size, m.page)
                                            .and_then(DataPage::decode)
                                            .and_then(|d| d.record(m.slot).map(|r| r.format))?;
                                        ids.extend(blob_ids_of(
                                            file, page_size, rel, &names, im, fmt,
                                        )?);
                                    }
                                    ids.retain(|id| !staying.contains(id));
                                    Some(ids)
                                })() };
                                let Some(going) = going else {
                                    out.chains_skipped += 1;
                                    continue 'heads;
                                };
                                out.index_entries_removed += unkey(file, dp_no, slot, Going::Behind);
                                for m in &chain {
                                    crate::dpm::delete_version(file, page_size, rel, m.page, m.slot, &mut hints)?;
                                }
                                for (brel, num) in going {
                                    if free_blob(file, page_size, brel, num) {
                                        out.blobs_removed += 1;
                                    }
                                }
                                out.versions_removed += chain.len() as u64;
                                let page = crate::page_mut(file, page_size, dp_no)
                                    .expect("gc head page out of range");
                                let dir = crate::data::DPG_RPT_OFFSET + slot as usize * 4;
                                let off = crate::u16_at(page, dir) as usize;
                                crate::dml::put_u32(page, off + 4, 0); // rhd_b_page
                                crate::dml::put_u16(page, off + 8, 0); // rhd_b_line
                                // (`purge`: nothing behind it, so nothing it differs FROM)
                                let fl = crate::u16_at(page, off + 10) & !(flags::DELTA | flags::GC_ACTIVE);
                                crate::dml::put_u16(page, off + 10, fl);
                            }
                            continue 'heads;
                        }
                        // limbo, or a state the TIP cannot answer:
                        // two-phase commit's territory, left whole
                        _ => {
                            out.chains_skipped += 1;
                            continue 'heads;
                        }
                    }
                }
            }
            // `DPM_next`, a sweeper leaving the page: is there anything
            // here for the next sweep?
            // (not of a page it has just emptied: the pointer page calls
            // that one empty, and `DPM_next` steps over it)
            if only.is_none() && crate::page_at(file, page_size, dp_no).is_some_and(|p| crate::u16_at(p, 22) != 0) {
                crate::dpm::check_swept(file, page_size, rel, dp_no, oldest, &mut hints)?;
            }
        }
    }
    if only.is_some() {
        return Ok(out);
    }
    // the header: nothing below next is interesting any more - the
    // engine lands oldest-active and oldest-snapshot at next and
    // oldest-transaction just below it (its own sweep transaction);
    // this server burns no id, so all three land at next
    let header = crate::page_mut(file, page_size, 0).ok_or("no header page")?;
    let next = crate::u64_at(header, 40); // hdr_next_transaction @40
    header[48..56].copy_from_slice(&next.to_le_bytes()); // hdr_oldest_transaction
    header[56..64].copy_from_slice(&next.to_le_bytes()); // hdr_oldest_active
    header[64..72].copy_from_slice(&next.to_le_bytes()); // hdr_oldest_snapshot
    Ok(out)
}

#[cfg(test)]
mod sweep_tests {
    use super::*;
    use crate::dml::{
        begin_active_tx, delete_records_under, insert_record, insert_record_under, set_tx_state,
        update_record_under,
    };
    use crate::PageType;

    /// The same four-page scratch dml's own tests use: header, TIP, a
    /// pointer page for relation 42, one data page with a pre-existing
    /// 20-byte record in slot 0.
    fn scratch_file(page_size: usize) -> crate::Image {
        use crate::dml::{put_u16, put_u32};
        fn put_u64(f: &mut [u8], at: usize, v: u64) {
            f[at..at + 8].copy_from_slice(&v.to_le_bytes());
        }
        let mut f = vec![0u8; page_size * 4];
        f[0] = PageType::Header as u8;
        f[16..18].copy_from_slice(&(page_size as u16).to_le_bytes());
        put_u64(&mut f, 40, 10);
        let t = page_size;
        f[t] = PageType::TransactionInventory as u8;
        put_u32(&mut f, t + 12, 1);
        let p = page_size * 2;
        f[p] = PageType::Pointer as u8;
        put_u32(&mut f, p + 12, 2);
        put_u16(&mut f, p + 24, 1);
        put_u16(&mut f, p + 26, 42);
        put_u32(&mut f, p + 32, 3);
        let d = page_size * 3;
        f[d] = PageType::Data as u8;
        put_u32(&mut f, d + 12, 3);
        put_u16(&mut f, d + 20, 42);
        put_u16(&mut f, d + 22, 1);
        let off = page_size - 20;
        put_u16(&mut f, d + 24, off as u16);
        put_u16(&mut f, d + 26, 20);
        crate::Image::from_bytes(&f, page_size)
    }

    const NOBODY: &dyn Fn(u64) -> bool = &|_| false;

    /// The DELTA flag sits on the version IN FRONT (ods.h:1012 "prior
    /// version is differences only"), and a delta with no image in
    /// front of it - a data-less delete stub - cannot be
    /// reconstructed: [chain_images] declines rather than decoding a
    /// raw delta stream as a record.
    #[test]
    fn a_delta_with_no_front_image_declines() {
        let ps = 4096;
        let mut f = scratch_file(ps);
        let ins = insert_record(&mut f, ps, 42, 1, &[0u8, 3, 3, 3, 3, 3, 3, 3]).unwrap();
        let m = member_at(&f, ps, ins.page_no, ins.slot).unwrap();
        // no DELTA in front: the member reads whole
        assert!(chain_images(&f, ps, &[m.clone()], 0, Vec::new()).is_some());
        // DELTA in front, nothing to apply against: declined
        assert!(chain_images(&f, ps, &[m], flags::DELTA, Vec::new()).is_none());
    }

    /// A relation CARRYING BLOBS whose formats cannot be resolved (a
    /// scratch file with no catalog) is left WHOLE: the blob-aware
    /// arms must never free what they cannot diff.
    #[test]
    fn a_blob_relation_without_formats_is_left_whole() {
        let ps = 4096;
        let mut f = scratch_file(ps);
        // a dead insert head that WOULD be collected...
        let tx = begin_active_tx(&mut f, ps).unwrap();
        insert_record_under(&mut f, ps, 42, 1, &[0u8, 9, 9, 9, 9, 9, 9, 9, 9, 9], tx as u32)
            .unwrap();
        set_tx_state(&mut f, ps, tx, TxState::Dead).unwrap();
        let before = version_count(&f, ps, 42);
        // ...but a blob slot on the relation forces the blob-aware path
        crate::dml::insert_blob(&mut f, ps, 42, &[b"seg".to_vec()], 1).unwrap();
        let out = sweep(&mut f, ps, &|_| false).unwrap();
        assert_eq!(out.records_removed, 0, "left whole - no formats to diff by");
        assert!(out.chains_skipped >= 1);
        assert_eq!(out.blobs_removed, 0);
        assert_eq!(version_count(&f, ps, 42), before);
    }

    /// THE FOUR SHAPES A SWEEP MEETS, on one file: a rolled-back insert
    /// vanishes whole; a rolled-back update is PROMOTED back to the
    /// value before it; a committed update's history is collected under
    /// a live head; and a version belonging to a HELD active
    /// transaction is not touched at all.
    #[test]
    fn a_sweep_collects_what_no_reader_can_want() {
        let ps = 4096;
        let mut f = scratch_file(ps);
        let img_a = vec![0u8, 1, 1, 1, 5, 5];
        let img_b = vec![0u8, 2, 2, 2, 6, 6];

        // slot A: committed insert, then a committed update (a back version)
        let a = insert_record(&mut f, ps, 42, 1, &img_a).unwrap();
        let tx1 = begin_active_tx(&mut f, ps).unwrap();
        update_record_under(&mut f, ps, 42, tx1 as u32, a.page_no, a.slot, &img_b, 1).unwrap();
        set_tx_state(&mut f, ps, tx1, TxState::Committed).unwrap();

        // slot B: a rolled-back INSERT
        let tx2 = begin_active_tx(&mut f, ps).unwrap();
        insert_record_under(&mut f, ps, 42, 1, &img_a, tx2 as u32).unwrap();
        set_tx_state(&mut f, ps, tx2, TxState::Dead).unwrap();

        // slot C: committed insert, then a ROLLED-BACK update
        let c = insert_record(&mut f, ps, 42, 1, &img_a).unwrap();
        let tx3 = begin_active_tx(&mut f, ps).unwrap();
        update_record_under(&mut f, ps, 42, tx3 as u32, c.page_no, c.slot, &img_b, 1).unwrap();
        set_tx_state(&mut f, ps, tx3, TxState::Dead).unwrap();

        // slot D: an insert under a HELD active transaction
        let tx4 = begin_active_tx(&mut f, ps).unwrap();
        let d = insert_record_under(&mut f, ps, 42, 1, &img_b, tx4 as u32).unwrap();

        let before = version_count(&f, ps, 42);
        let held = move |tx: u64| tx == tx4;
        let out = sweep(&mut f, ps, &held).unwrap();

        // A: history collected (1 back version); B: gone whole; C: the
        // dead update backed out (1 version); D: untouched
        assert_eq!(out.records_removed, 1, "the rolled-back insert");
        assert_eq!(out.versions_removed, 3);
        assert_eq!(out.stale_actives, 0);
        assert_eq!(version_count(&f, ps, 42), before - 3);

        // C reads its PRE-UPDATE image again - the promotion, verified
        // by bytes and not by counts
        let dp = crate::data::DataPage::decode(f.page(3).unwrap()).unwrap();
        let head_c = dp.record(c.slot).unwrap();
        assert_eq!(head_c.back_page, 0, "no chain left under C");
        // (a stored image may carry alignment padding past the format's
        // fields - the value bytes are what the assertion is about)
        let unpadded = |got: Vec<u8>, want: &[u8]| {
            got.starts_with(want) && got[want.len()..].iter().all(|b| *b == 0)
        };
        assert!(
            unpadded(crate::data::assembled_image(&f, ps, &head_c).unwrap(), &img_a),
            "the rolled-back update was backed out to the prior value"
        );
        // A keeps its POST-update image, history gone
        let head_a = dp.record(a.slot).unwrap();
        assert_eq!(head_a.back_page, 0);
        assert!(unpadded(crate::data::assembled_image(&f, ps, &head_a).unwrap(), &img_b));
        // D still there, still active
        assert!(dp.record(d.slot).is_some());

        // and a SECOND sweep finds nothing - idempotence is the cheap
        // proof nothing half-done was left behind
        let again = sweep(&mut f, ps, &held).unwrap();
        assert_eq!(again.versions_removed, 0);
        assert_eq!(again.records_removed, 0);
    }

    /// A committed DELETE is expunged - the stub and the chain behind
    /// it - and a STALE active (nobody holds its lock) is marked dead
    /// and backed out like the rollback it failed to be.
    #[test]
    fn stubs_are_expunged_and_stale_actives_are_dead() {
        let ps = 4096;
        let mut f = scratch_file(ps);
        let img = vec![0u8, 3, 3, 3, 7, 7];

        // a committed insert then a committed DELETE: stub over a version
        let a = insert_record(&mut f, ps, 42, 1, &img).unwrap();
        let tx1 = begin_active_tx(&mut f, ps).unwrap();
        delete_records_under(&mut f, ps, 42, &[(a.page_no, a.slot)], tx1 as u32).unwrap();
        set_tx_state(&mut f, ps, tx1, TxState::Committed).unwrap();

        // an insert under an active NOBODY holds
        let tx2 = begin_active_tx(&mut f, ps).unwrap();
        let b = insert_record_under(&mut f, ps, 42, 1, &img, tx2 as u32).unwrap();

        let out = sweep(&mut f, ps, NOBODY).unwrap();
        assert_eq!(out.stale_actives, 1, "the orphaned active was named");
        assert_eq!(out.records_removed, 2, "the expunged delete and the orphan");
        let dp = crate::data::DataPage::decode(f.page(3).unwrap()).unwrap();
        assert!(dp.record(a.slot).is_none(), "the stub and its chain are gone");
        assert!(dp.record(b.slot).is_none(), "the orphan's row is gone");
        // ...and the TIP now says DEAD where it said active
        let tips = TipChain::read(&f, ps).unwrap();
        assert_eq!(tips.state(tx2), Some(TxState::Dead));
        // the header moved past all of it
        let next = crate::u64_at(f.page(0).unwrap(), 40);
        assert_eq!(crate::u64_at(f.page(0).unwrap(), 48), next, "oldest transaction");
        assert_eq!(crate::u64_at(f.page(0).unwrap(), 64), next, "oldest snapshot");
    }
}

