//! The page table of an [Image](crate::Image): its pages by number, in
//! shared blocks of [BLOCK], and those in shared groups of [BLOCK].
//!
//! Every write statement works on a copy of the image, the published one is
//! compared with it afterwards, and the memo compares both again. With one
//! `Arc` per page in one vector each of the three walks the whole file, once
//! per statement: 23% of a 1.9 GB restore. A block nobody wrote into is one
//! `Arc` to copy and one to compare.
//!
//! A page written to copies its block, one count up and one down for each
//! page of it. One level of blocks of 512 spent 39% of a load of small blobs
//! there; with small blocks the list of them is long again, so it is shared
//! in the same way: a page costs two copies of 64, and 2 GB are 64 groups.

use std::sync::Arc;

pub(crate) type Page = Arc<[u8]>;

const BITS: usize = 6;
/// pages per block, and blocks per group
const BLOCK: usize = 1 << BITS;
/// pages per group
const GROUP: usize = BLOCK * BLOCK;

type Block = Vec<Page>;
type Group = Vec<Arc<Block>>;

#[derive(Clone, Default)]
pub(crate) struct PageTable {
    /// every block but the last holds [BLOCK] pages, every group but the
    /// last [BLOCK] blocks
    groups: Vec<Arc<Group>>,
    len: usize,
    bytes: usize,
}

impl PageTable {
    /// Number of pages.
    #[inline]
    pub(crate) fn len(&self) -> usize {
        self.len
    }

    /// The lengths of all pages together.
    #[inline]
    pub(crate) fn byte_len(&self) -> usize {
        self.bytes
    }

    #[inline]
    pub(crate) fn get(&self, n: usize) -> Option<&Page> {
        self.groups.get(n >> (2 * BITS))?.get((n >> BITS) & (BLOCK - 1))?.get(n & (BLOCK - 1))
    }

    /// Page `n`, to be replaced or written: its block is this table's own
    /// from here on. A page of a block that was shared is shared itself, so
    /// whoever writes into it sees that it must copy it.
    #[inline]
    pub(crate) fn get_mut(&mut self, n: usize) -> Option<&mut Page> {
        if n >= self.len {
            return None;
        }
        let group = Arc::make_mut(self.groups.get_mut(n >> (2 * BITS))?);
        Arc::make_mut(group.get_mut((n >> BITS) & (BLOCK - 1))?).get_mut(n & (BLOCK - 1))
    }

    pub(crate) fn push(&mut self, page: Page) {
        self.bytes += page.len();
        if self.len % GROUP == 0 {
            self.groups.push(Arc::new(Vec::with_capacity(BLOCK)));
        }
        if let Some(group) = self.groups.last_mut().map(Arc::make_mut) {
            if self.len % BLOCK == 0 {
                group.push(Arc::new(Vec::with_capacity(BLOCK)));
            }
            if let Some(block) = group.last_mut() {
                Arc::make_mut(block).push(page);
            }
        }
        self.len += 1;
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Page> {
        self.groups.iter().flat_map(|g| g.iter()).flat_map(|b| b.iter())
    }

    /// The numbers of the pages that are not the same `Arc` in `other`, or
    /// that only one of the two has; ascending.
    pub(crate) fn differing(&self, other: &PageTable) -> Vec<u32> {
        let mut out = Vec::new();
        parts(&self.groups, &other.groups, |g, x, y| {
            parts(x, y, |b, x, y| {
                for i in 0..x.len().max(y.len()) {
                    let same = matches!((x.get(i), y.get(i)), (Some(p), Some(q)) if Arc::ptr_eq(p, q));
                    if !same {
                        out.push((g * GROUP + b * BLOCK + i) as u32);
                    }
                }
            });
        });
        out
    }
}

/// The places where two lists do not share the same part, with both parts;
/// one that a list does not have is empty.
fn parts<T>(x: &[Arc<Vec<T>>], y: &[Arc<Vec<T>>], mut each: impl FnMut(usize, &[T], &[T])) {
    for i in 0..x.len().max(y.len()) {
        let (a, b) = (x.get(i), y.get(i));
        if matches!((a, b), (Some(a), Some(b)) if Arc::ptr_eq(a, b)) {
            continue;
        }
        each(i, a.map_or(&[][..], |v| v), b.map_or(&[][..], |v| v));
    }
}

impl FromIterator<Page> for PageTable {
    fn from_iter<I: IntoIterator<Item = Page>>(pages: I) -> Self {
        let mut t = PageTable::default();
        pages.into_iter().for_each(|p| t.push(p));
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(b: u8, len: usize) -> Page {
        Arc::from(vec![b; len])
    }

    #[test]
    fn a_table_is_its_pages_in_order() {
        for n in [0usize, 1, BLOCK - 1, BLOCK, BLOCK + 1, 3 * BLOCK + 7, GROUP - 1, GROUP, 2 * GROUP + BLOCK + 3] {
            let t: PageTable = (0..n).map(|i| page(i as u8, 4)).collect();
            assert_eq!((t.len(), t.byte_len(), t.iter().count()), (n, n * 4, n));
            assert!(t.iter().enumerate().all(|(i, p)| p[0] == i as u8));
            assert!((0..n).all(|i| t.get(i).unwrap()[0] == i as u8));
            assert!(t.get(n).is_none() && t.get(n + BLOCK).is_none() && t.get(n + GROUP).is_none());
        }
        // a short page counts with its own length, wherever it is
        let mut t: PageTable = [page(1, 4), page(2, 3)].into_iter().collect();
        t.push(page(3, 4));
        assert_eq!(t.byte_len(), 11);
    }

    #[test]
    fn a_copy_shares_what_nobody_wrote() {
        let base: PageTable = (0..2 * BLOCK + 3).map(|i| page(i as u8, 4)).collect();
        let mut copy = base.clone();
        assert!(copy.differing(&base).is_empty());
        // the page itself is still shared after its block was copied
        let p = copy.get_mut(BLOCK + 5).unwrap();
        assert!(Arc::get_mut(p).is_none());
        *p = page(99, 4);
        assert_eq!(copy.differing(&base), vec![BLOCK as u32 + 5]);
        assert_eq!(base.differing(&copy), vec![BLOCK as u32 + 5]);
        assert_eq!(base.get(BLOCK + 5).unwrap()[0], (BLOCK + 5) as u8);
        // pages only one has differ, both ways round, across a block's end
        while copy.len() < 3 * BLOCK + 1 {
            copy.push(page(0, 4));
        }
        let want: Vec<u32> = [BLOCK + 5].into_iter().chain(2 * BLOCK + 3..3 * BLOCK + 1).map(|n| n as u32).collect();
        assert_eq!(copy.differing(&base), want);
        assert_eq!(base.differing(&copy), want);
        assert!(copy.get_mut(3 * BLOCK + 1).is_none());
    }

    #[test]
    fn a_copy_of_several_groups_differs_where_it_was_written() {
        let base: PageTable = (0..2 * GROUP + 5).map(|i| page(i as u8, 2)).collect();
        let mut copy = base.clone();
        let at = [0, BLOCK * 3 + 1, GROUP - 1, GROUP, 2 * GROUP + 4];
        for n in at {
            *copy.get_mut(n).unwrap() = page(7, 2);
        }
        copy.push(page(1, 2));
        let want: Vec<u32> = at.into_iter().chain([2 * GROUP + 5]).map(|n| n as u32).collect();
        assert_eq!(copy.differing(&base), want);
        assert_eq!(base.differing(&copy), want);
        assert_eq!((base.len(), copy.len()), (2 * GROUP + 5, 2 * GROUP + 6));
    }
}
