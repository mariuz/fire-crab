//! Page inventory pages (`struct page_inv_page`, ods.h:751): one bit
//! per page, SET meaning FREE. The Nth PIP lives at page number
//! `pages_per_pip * N - 1` (ods.h:786), except PIP 0 which is always
//! page 1.

use crate::pages::{PageHeader, PageType};
use crate::u32_at;

pub struct PipPage<'a> {
    pub pag: PageHeader,
    /// `pip_min` - lowest possibly-free page managed by this PIP
    pub min: u32,
    /// `pip_extent` - lowest free 8-page extent
    pub extent: u32,
    /// `pip_used` - pages allocated from this PIP
    pub used: u32,
    bits: &'a [u8],
}

pub const PIP_BITS_OFFSET: usize = 28;

impl<'a> PipPage<'a> {
    pub fn decode(page: &'a [u8]) -> Option<PipPage<'a>> {
        let pag = PageHeader::decode(page)?;
        if pag.page_type != PageType::PageInventory as u8 {
            return None;
        }
        let bits = page.get(PIP_BITS_OFFSET..)?;
        Some(PipPage {
            pag,
            min: u32_at(page, 16),    // pip_min @16
            extent: u32_at(page, 20), // pip_extent @20
            used: u32_at(page, 24),   // pip_used @24
            bits,
        })
    }

    /// Pages described per PIP for a page size (8 per bitmap byte).
    pub fn pages_per_pip(page_size: usize) -> usize {
        (page_size - PIP_BITS_OFFSET) * 8
    }

    /// Is the page at `index` WITHIN this PIP free? (bit set = free)
    pub fn is_free(&self, index: usize) -> Option<bool> {
        let byte = self.bits.get(index / 8)?;
        Some(byte & (1 << (index % 8)) != 0)
    }

    /// Count free pages among the first `n` managed by this PIP.
    pub fn free_count(&self, n: usize) -> usize {
        (0..n).filter(|&i| self.is_free(i) == Some(true)).count()
    }
}

/// Does the page inventory hold an ALLOCATED page numbered `have` or more -
/// has a file of `have` pages lost its end? A page inventory page that is
/// itself missing counts as one.
pub fn allocated_past(file: &crate::Image, page_size: usize, have: usize) -> bool {
    let per = PipPage::pages_per_pip(page_size);
    let seq = have / per;
    let no = if seq == 0 { 1 } else { per * seq - 1 };
    // the last page this file could hold before its next inventory page is
    // due: that page is allocated with the first page it describes
    if no >= have {
        return seq == 0;
    }
    let Some(pip) = file.page(no as u32).filter(|p| p.len() == page_size).and_then(PipPage::decode) else {
        return true;
    };
    let at = have % per;
    let first = pip.bits.get(at / 8).copied().unwrap_or(0xff);
    // SET is free: any clear bit from `at` on is an allocated page
    first >> (at % 8) != 0xff >> (at % 8) || pip.bits.iter().skip(at / 8 + 1).any(|b| *b != 0xff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pip_layout_and_bitmap() {
        let mut page = vec![0u8; 4096];
        page[0] = 2; // pag_pages
        page[16..20].copy_from_slice(&100u32.to_le_bytes()); // pip_min @16
        page[20..24].copy_from_slice(&96u32.to_le_bytes()); // pip_extent @20
        page[24..28].copy_from_slice(&97u32.to_le_bytes()); // pip_used @24
        page[28] = 0b0000_0101; // pages 0 and 2 free

        let pip = PipPage::decode(&page).unwrap();
        assert_eq!(pip.min, 100);
        assert_eq!(pip.extent, 96);
        assert_eq!(pip.used, 97);
        assert_eq!(pip.is_free(0), Some(true));
        assert_eq!(pip.is_free(1), Some(false));
        assert_eq!(pip.is_free(2), Some(true));
        assert_eq!(pip.free_count(8), 2);
    }

    #[test]
    fn a_file_cut_before_an_allocated_page_is_told() {
        let ps = 4096;
        let mut bytes = vec![0u8; ps * 10];
        bytes[ps] = 2; // page 1: the page inventory
        bytes[ps + 28..2 * ps].fill(0xff);
        bytes[ps + 28] = 0; // pages 0 to 7 allocated
        let cut = |n: usize| {
            let img = crate::Image::from_bytes(&bytes[..n * ps], ps);
            allocated_past(&img, ps, n)
        };
        assert!(!cut(10) && !cut(8));
        assert!(cut(7) && cut(2) && cut(1), "page 7 is allocated");
    }

    #[test]
    fn capacity_matches_engine_formula() {
        // 8K pages: (8192-28)*8 = 65312 pages per PIP
        assert_eq!(PipPage::pages_per_pip(8192), 65312);
    }
}

/// Proofs, for every page within the stated bound (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;

    /// Every length, every index.
    #[kani::proof]
    fn a_short_inventory_page_is_read_safely() {
        let mut bytes: [u8; 40] = kani::any();
        bytes[0] = PageType::PageInventory as u8;
        let len: usize = kani::any();
        kani::assume(len <= bytes.len());
        if let Some(p) = PipPage::decode(&bytes[..len]) {
            let i: usize = kani::any();
            assert_eq!(p.is_free(i).is_some(), i < PipPage::pages_per_pip(len));
        }
    }
}
