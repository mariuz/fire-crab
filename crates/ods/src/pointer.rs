//! Pointer pages (`struct pointer_page`, ods.h:814): each relation's
//! ordered vector of data-page numbers. RDB$PAGES maps a relation to
//! its pointer pages; the pages themselves chain through `ppg_next`.
//! A data page slot of 0 means "no page here (yet)".

use crate::pages::{PageHeader, PageType};
use crate::{u16_at, u32_at};

pub struct PointerPage<'a> {
    pub pag: PageHeader,
    /// `ppg_sequence` - which pointer page of the relation this is
    pub sequence: u32,
    /// `ppg_next` - next pointer page, 0 at the end of the chain
    pub next: u32,
    /// `ppg_count` - active slots on this page
    pub count: u16,
    /// `ppg_relation` - owning relation id
    pub relation: u16,
    /// `ppg_min_space` - lowest slot with space available
    pub min_space: u16,
    slots: &'a [u8],
}

pub const PPG_PAGE_OFFSET: usize = 32;

impl<'a> PointerPage<'a> {
    pub fn decode(page: &'a [u8]) -> Option<PointerPage<'a>> {
        let pag = PageHeader::decode(page)?;
        if pag.page_type != PageType::Pointer as u8 {
            return None;
        }
        let slots = page.get(PPG_PAGE_OFFSET..)?;
        Some(PointerPage {
            pag,
            sequence: u32_at(page, 16),  // ppg_sequence @16
            next: u32_at(page, 20),      // ppg_next @20
            count: u16_at(page, 24),     // ppg_count @24
            relation: u16_at(page, 26),  // ppg_relation @26
            min_space: u16_at(page, 28), // ppg_min_space @28
            slots,
        })
    }

    /// The data-page number in slot `i` (0 = empty slot). None past the
    /// count, and past the page where a damaged count goes further.
    pub fn data_page(&self, i: usize) -> Option<u32> {
        if i >= self.count as usize {
            return None;
        }
        let at = i * 4;
        self.slots.get(at..at + 4).map(|s| u32_at(s, 0))
    }

    /// Iterate the non-empty data-page numbers on this pointer page.
    pub fn data_pages(&self) -> impl Iterator<Item = u32> + '_ {
        (0..self.count as usize).filter_map(|i| {
            let p = self.data_page(i)?;
            (p != 0).then_some(p)
        })
    }
}

/// Has `relation` a pointer page at all? A stored table has one from its
/// creation on; a view, a virtual relation and an external file have none.
pub fn relation_has_pointer_page(file: &crate::Image, relation: u16) -> bool {
    crate::memo::pages_of_kind(file, crate::memo::KIND_POINTER)
        .into_iter()
        .filter_map(|n| file.page(n))
        .filter_map(PointerPage::decode)
        .any(|p| p.relation == relation)
}

/// The relation's pointer pages, in sequence.
pub(crate) fn relation_pointer_pages(file: &crate::Image, relation: u16) -> Vec<u32> {
    let mut pps: Vec<(u32, u32)> = crate::memo::pages_of_kind(file, crate::memo::KIND_POINTER)
        .into_iter()
        .filter_map(|n| Some((n, PointerPage::decode(file.page(n)?)?)))
        .filter(|(_, pp)| pp.relation == relation)
        .map(|(n, pp)| (pp.sequence, n))
        .collect();
    if pps.is_empty() {
        // its pointer page may be what the file lost
        crate::note_past_end();
    }
    pps.sort_unstable();
    pps.into_iter().map(|(_, n)| n).collect()
}

/// Walk every pointer page of `relation` in a whole-file image
/// (scanning for owners rather than reading RDB$PAGES - catalog-free,
/// which is what a low-level tool wants), yielding data page numbers
/// in (sequence, slot) order.
pub fn relation_data_pages(file: &crate::Image, page_size: usize, relation: u16) -> Vec<u32> {
    let _ = page_size;
    let mut pps: Vec<PointerPage> = crate::memo::pages_of_kind(file, crate::memo::KIND_POINTER)
        .into_iter()
        .filter_map(|n| file.page(n))
        .filter_map(PointerPage::decode)
        .filter(|pp| pp.relation == relation)
        .collect();
    if pps.is_empty() {
        // its pointer page may be what the file lost
        crate::note_past_end();
    }
    pps.sort_by_key(|pp| pp.sequence);
    pps.iter()
        .flat_map(|pp| pp.data_pages().collect::<Vec<_>>())
        .collect()
}

/// `DPM_data_pages` (dpm.epp): the relation's data pages AS THE ENGINE
/// COUNTS THEM for its cardinality estimate - a slot that holds a page
/// whose flag byte says neither `ppg_dp_secondary` (no primary record
/// versions on it: back versions, fragments, blobs) nor `ppg_dp_empty`.
/// The flag bytes follow the `dbb_dp_per_pp` slots of the pointer page.
///
/// [relation_data_pages] lists EVERY page a slot holds, and is larger by
/// exactly those: over 3000 rows and three indexes the engine counted 30
/// and that listed 32 (measured 2026-12-13 against the engine's own
/// `DPM_data_pages`, run under a live context by fire-crab-cxx).
pub fn relation_primary_data_pages(file: &crate::Image, page_size: usize, relation: u16) -> u64 {
    const PPG_DP_SECONDARY: u8 = 0x08;
    const PPG_DP_EMPTY: u8 = 0x10;
    let per_pp = crate::format::data_pages_per_pp(page_size) as usize;
    crate::memo::pages_of_kind(file, crate::memo::KIND_POINTER)
        .into_iter()
        .filter_map(|n| file.page(n))
        .filter_map(PointerPage::decode)
        .filter(|pp| pp.relation == relation)
        .map(|pp| {
            (0..pp.count as usize)
                .filter(|&i| {
                    let flags = pp.slots.get(per_pp * 4 + i).copied().unwrap_or(0);
                    pp.data_page(i).is_some_and(|p| p != 0) && flags & (PPG_DP_SECONDARY | PPG_DP_EMPTY) == 0
                })
                .count() as u64
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_layout_and_slots() {
        let mut page = vec![0u8; 4096];
        page[0] = 4; // pag_pointer
        page[16..20].copy_from_slice(&1u32.to_le_bytes()); // ppg_sequence @16
        page[20..24].copy_from_slice(&77u32.to_le_bytes()); // ppg_next @20
        page[24..26].copy_from_slice(&3u16.to_le_bytes()); // ppg_count @24
        page[26..28].copy_from_slice(&128u16.to_le_bytes()); // ppg_relation @26
        page[28..30].copy_from_slice(&2u16.to_le_bytes()); // ppg_min_space @28
        page[32..36].copy_from_slice(&200u32.to_le_bytes()); // slot 0 @32
        page[36..40].copy_from_slice(&0u32.to_le_bytes()); // slot 1 empty
        page[40..44].copy_from_slice(&201u32.to_le_bytes()); // slot 2

        let pp = PointerPage::decode(&page).unwrap();
        assert_eq!(pp.sequence, 1);
        assert_eq!(pp.next, 77);
        assert_eq!(pp.count, 3);
        assert_eq!(pp.relation, 128);
        assert_eq!(pp.min_space, 2);
        assert_eq!(pp.data_pages().collect::<Vec<_>>(), vec![200, 201]);
        assert_eq!(pp.data_page(3), None); // beyond ppg_count
    }
}

/// Proofs, for every page within the stated bound (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;

    /// Whatever count the page claims, a slot is on the page or is not
    /// answered. 48 bytes hold four slots.
    #[kani::proof]
    fn a_damaged_pointer_page_is_read_safely() {
        let mut bytes: [u8; 48] = kani::any();
        bytes[0] = PageType::Pointer as u8;
        let len: usize = kani::any();
        kani::assume(len <= bytes.len());
        if let Some(p) = PointerPage::decode(&bytes[..len]) {
            let i: usize = kani::any();
            assert!(p.data_page(i).is_none() || PPG_PAGE_OFFSET + i * 4 + 4 <= len);
        }
    }
}
