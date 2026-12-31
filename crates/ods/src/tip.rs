//! Transaction inventory pages (`struct tx_inv_page`, ods.h:862): two
//! bits per transaction, the durable heart of Firebird's MVCC. The
//! states are tra.h:487-490.

use crate::pages::{PageHeader, PageType};
use crate::u32_at;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum TxState {
    /// `tra_active` - or simply never started yet
    Active = 0,
    /// `tra_limbo` - prepared, two-phase-commit undecided
    Limbo = 1,
    /// `tra_dead` - rolled back
    Dead = 2,
    /// `tra_committed`
    Committed = 3,
}

impl TxState {
    pub fn name(self) -> &'static str {
        match self {
            TxState::Active => "active",
            TxState::Limbo => "limbo",
            TxState::Dead => "dead",
            TxState::Committed => "committed",
        }
    }
}

pub struct TipPage<'a> {
    pub pag: PageHeader,
    /// `tip_next` - next TIP in the chain (offset 16)
    pub next: u32,
    /// The 2-bits-per-transaction state array (offset 20)
    bits: &'a [u8],
}

pub const TIP_TRANSACTIONS_OFFSET: usize = 20;

impl<'a> TipPage<'a> {
    pub fn decode(page: &'a [u8]) -> Option<TipPage<'a>> {
        let pag = PageHeader::decode(page)?;
        if pag.page_type != PageType::TransactionInventory as u8 {
            return None;
        }
        Some(TipPage {
            pag,
            bits: page.get(TIP_TRANSACTIONS_OFFSET..)?,
            next: u32_at(page, 16),
        })
    }

    /// Transactions described per TIP page for a given page size -
    /// the engine's `transactions per tip` (4 per byte).
    pub fn transactions_per_page(page_size: usize) -> usize {
        (page_size - TIP_TRANSACTIONS_OFFSET) * 4
    }

    /// Is any transaction of this page in limbo?
    pub fn any_limbo(&self) -> bool {
        // (01 in one of a byte's four pairs)
        self.bits.iter().any(|b| b & 0x55 & !(b >> 1) != 0)
    }

    /// The first transaction at `from` or later, before `to`, that is
    /// active or in limbo. A file's transactions have nearly all ended:
    /// they are passed 32 at a time.
    pub fn next_undecided(&self, from: usize, to: usize) -> Option<usize> {
        let mut at = from;
        while at < to {
            let word = at / 32;
            let bytes = self.bits.get(word * 8..).filter(|b| !b.is_empty())?;
            // (past the array's end there is nothing undecided)
            let mut eight = [0xFFu8; 8];
            let n = bytes.len().min(8);
            eight[..n].copy_from_slice(&bytes[..n]);
            let left = undecided_in(u64::from_le_bytes(eight)) >> ((at % 32) * 2);
            if left != 0 {
                let found = at + left.trailing_zeros() as usize / 2;
                return (found < to).then_some(found);
            }
            at = (word + 1) * 32;
        }
        None
    }

    /// The state of the transaction at `index` WITHIN this page
    /// (i.e. transaction id modulo transactions_per_page).
    pub fn state(&self, index: usize) -> Option<TxState> {
        self.bits.get(index / 4).map(|b| state_in(*b, (index % 4) * 2))
    }
}

/// Of eight bytes of the array, a bit (the low one of its pair) for each
/// transaction that has not ended: 00 active, 01 limbo.
fn undecided_in(word: u64) -> u64 {
    !(word >> 1) & 0x5555_5555_5555_5555
}

/// The state at `shift` (0, 2, 4 or 6) of one byte of the array.
fn state_in(byte: u8, shift: usize) -> TxState {
    match (byte >> shift) & 0b11 {
        0 => TxState::Active,
        1 => TxState::Limbo,
        2 => TxState::Dead,
        _ => TxState::Committed,
    }
}

/// That byte with the state at `shift` replaced. The bits are CLEARED
/// first: OR-ing onto what was there is only right over a zero.
pub(crate) fn with_state(byte: u8, shift: usize, state: TxState) -> u8 {
    (byte & !(0b11 << shift)) | ((state as u8) << shift)
}

/// Proofs over every byte, slot and state (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;

    fn shift() -> usize {
        let slot: usize = kani::any();
        kani::assume(slot < 4);
        slot * 2
    }

    /// Ending one transaction sets its state and NOBODY ELSE'S: the three
    /// that share its byte read as before.
    #[kani::proof]
    fn a_state_is_stored_and_its_neighbours_kept() {
        let byte: u8 = kani::any();
        let (mine, other) = (shift(), shift());
        let state = state_in(kani::any(), 0); // any of the four
        let after = with_state(byte, mine, state);
        assert_eq!(state_in(after, mine), state);
        if other != mine {
            assert_eq!(state_in(after, other), state_in(byte, other));
        }
    }

    /// The page holds a state for exactly the transactions
    /// [TipPage::transactions_per_page] says it does.
    #[kani::proof]
    fn every_transaction_of_a_page_has_a_state() {
        const PAGE: usize = 32;
        let mut page: [u8; PAGE] = kani::any();
        page[0] = PageType::TransactionInventory as u8;
        let tip = TipPage::decode(&page).unwrap();
        let index: usize = kani::any();
        assert_eq!(tip.state(index).is_some(), index < TipPage::transactions_per_page(PAGE));
    }

    /// Every length, every index.
    #[kani::proof]
    fn a_short_transaction_page_is_read_safely() {
        let mut bytes: [u8; 32] = kani::any();
        bytes[0] = PageType::TransactionInventory as u8;
        let len: usize = kani::any();
        kani::assume(len <= bytes.len());
        if let Some(p) = TipPage::decode(&bytes[..len]) {
            let i: usize = kani::any();
            assert_eq!(p.state(i).is_some(), i < TipPage::transactions_per_page(len));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tip_layout_and_two_bit_states() {
        let mut page = vec![0u8; 4096];
        page[0] = 3; // pag_transactions
        page[16..20].copy_from_slice(&99u32.to_le_bytes()); // tip_next @16

        // transactions 0..4 in the first bits byte (offset 20):
        // 0 committed (11), 1 dead (10), 2 limbo (01), 3 active (00)
        page[20] = 0b00_01_10_11;
        // transaction 4 committed - second byte, low bits
        page[21] = 0b00000011;

        let tip = TipPage::decode(&page).unwrap();
        assert_eq!(tip.next, 99);
        assert_eq!(tip.state(0), Some(TxState::Committed));
        assert_eq!(tip.state(1), Some(TxState::Dead));
        assert_eq!(tip.state(2), Some(TxState::Limbo));
        assert_eq!(tip.state(3), Some(TxState::Active));
        assert_eq!(tip.state(4), Some(TxState::Committed));
    }

    /// The scan by words finds what a look at every transaction finds,
    /// from and up to any place, a short last word included.
    #[test]
    fn the_undecided_are_found_by_words() {
        let mut seed = 7u32;
        for sparse in [false, true] {
            let mut page = vec![0u8; TIP_TRANSACTIONS_OFFSET + 45];
            page[0] = 3;
            for b in &mut page[TIP_TRANSACTIONS_OFFSET..] {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                *b = if sparse && seed >> 16 & 15 != 0 { 0xFF } else { (seed >> 16) as u8 };
            }
            let tip = TipPage::decode(&page).unwrap();
            let n = 45 * 4;
            for from in 0..=n {
                for to in from..=n + 40 {
                    let slow = (from..to).find(|&i| matches!(tip.state(i), Some(TxState::Active | TxState::Limbo)));
                    assert_eq!(tip.next_undecided(from, to), slow, "{from}..{to}");
                }
            }
        }
    }

    #[test]
    fn capacity_matches_engine_formula() {
        // 8K pages: (8192-20)*4 = 32688 transactions per TIP
        assert_eq!(TipPage::transactions_per_page(8192), 32688);
    }
}
