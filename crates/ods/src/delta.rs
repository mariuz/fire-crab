//! The nbackup DIFFERENCE FILE (`<db>.delta`) - where the engine
//! diverts page writes while a database is in backup mode (BEGIN
//! BACKUP), so the main file stays frozen for a physical copy.
//!
//! The format, from nbak.cpp: ALLOCATION pages sit at delta positions
//! that are multiples of `pages_per_alloc + 1` (0, 2048, ... for 8K
//! pages, `pages_per_alloc = page_size/4 - 1`). An allocation page is
//! an array of little-endian u32: `[0]` = how many entries this page
//! holds, `[1 + i]` = the DATABASE page number stored at delta
//! position `alloc_pos + 1 + i`. BEGIN BACKUP writes one ZEROED page
//! (an empty table).

use crate::pip::PipPage;

/// The database page numbers a delta holds, in allocation order:
/// `(db_page, delta_position)`.
pub fn delta_entries(delta: &[u8], page_size: usize) -> Result<Vec<(u32, usize)>, String> {
    let mut out = Vec::new();
    walk_entries(delta, page_size, |db_page, at| out.push((db_page, at)))?;
    Ok(out)
}

/// [delta_entries], an entry at a time.
fn walk_entries(delta: &[u8], page_size: usize, mut entry: impl FnMut(u32, usize)) -> Result<(), &'static str> {
    if page_size < 8 || delta.len() < page_size {
        return Err("not a difference file");
    }
    let per_alloc = page_size / 4 - 1;
    let mut alloc_pos = 0usize;
    loop {
        let base = alloc_pos * page_size;
        let Some(ap) = delta.get(base..base + page_size) else {
            return Err("a difference allocation page runs past the file");
        };
        let count = u32::from_le_bytes([ap[0], ap[1], ap[2], ap[3]]) as usize;
        if count > per_alloc {
            return Err("a difference allocation count is impossible");
        }
        for i in 0..count {
            let at = 4 + i * 4;
            let db_page = u32::from_le_bytes([ap[at], ap[at + 1], ap[at + 2], ap[at + 3]]);
            entry(db_page, alloc_pos + 1 + i);
        }
        if count == per_alloc {
            alloc_pos += per_alloc + 1;
        } else {
            break;
        }
    }
    Ok(())
}

/// Overlay a delta's pages onto a database image (raw bytes), the way
/// the engine reads a database that is in backup mode. On an error the
/// image is as it was.
///
/// A page past the end of the image is added where its inventory page (in
/// the delta, or the image) has it allocated. One that is free holds
/// nothing anybody reads, and is left out: so the image grows to the size
/// the database has, and not to whatever a damaged entry names.
pub fn apply_delta(image: &mut Vec<u8>, delta: &[u8], page_size: usize) -> Result<(), String> {
    if page_size < 1024 {
        return Err("not a page size".into());
    }
    let mut pages: std::collections::BTreeMap<usize, &[u8]> = Default::default();
    for (db_page, pos) in delta_entries(delta, page_size)? {
        let src = pos * page_size;
        let page = delta.get(src..src + page_size).ok_or("a difference page runs past the file")?;
        pages.insert(db_page as usize, page);
    }
    let per_pip = PipPage::pages_per_pip(page_size);
    let mut end = image.len();
    let mut free = Vec::new();
    for no in pages.keys().copied().filter(|no| (no + 1) * page_size > image.len()) {
        let pip = if no < per_pip { 1 } else { no / per_pip * per_pip - 1 };
        let inventory = match pages.get(&pip) {
            Some(p) => Some(*p),
            None => image.get(pip * page_size..(pip + 1) * page_size),
        };
        match inventory.and_then(PipPage::decode).and_then(|p| p.is_free(no % per_pip)) {
            Some(true) => free.push(no),
            Some(false) => end = end.max((no + 1) * page_size),
            None => return Err(format!("the difference file holds page {no}, which no inventory page describes")),
        }
    }
    image.resize(end, 0);
    for (no, page) in pages {
        if !free.contains(&no) {
            image[no * page_size..(no + 1) * page_size].copy_from_slice(page);
        }
    }
    Ok(())
}

/// Write changed pages INTO a delta file: pages already in the table
/// are overwritten in place, new ones appended. One allocation page
/// only - a backup-mode write set past `page_size/4 - 1` pages refuses
/// rather than guessing at the chained-table append order.
pub fn upsert_delta_pages(
    path: &str,
    page_size: usize,
    changed: &[(u32, &[u8])],
) -> Result<(), String> {
    let mut delta = std::fs::read(path).map_err(|e| format!("difference file: {}", e))?;
    let entries = delta_entries(&delta, page_size)?;
    let per_alloc = page_size / 4 - 1;
    let mut count = entries.len();
    if count == per_alloc && !changed.is_empty() {
        return Err("the difference file's first allocation page is full".into());
    }
    for (db_page, page) in changed {
        if page.len() != page_size {
            return Err("a page of the wrong size".into());
        }
        let pos = match entries.iter().find(|(p, _)| p == db_page) {
            Some((_, pos)) => *pos,
            None => {
                if count == per_alloc {
                    return Err("the difference file's first allocation page is full".into());
                }
                let pos = 1 + count;
                let at = 4 + count * 4;
                delta[at..at + 4].copy_from_slice(&db_page.to_le_bytes());
                count += 1;
                delta[0..4].copy_from_slice(&(count as u32).to_le_bytes());
                pos
            }
        };
        let dst = pos * page_size;
        if delta.len() < dst + page_size {
            delta.resize(dst + page_size, 0);
        }
        delta[dst..dst + page_size].copy_from_slice(page);
    }
    std::fs::write(path, &delta).map_err(|e| format!("difference file: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    const PS: usize = 1024;

    /// An image of four pages whose inventory page has `used` allocated.
    fn image(used: &[usize]) -> Vec<u8> {
        let mut f = vec![0u8; 4 * PS];
        f[PS] = crate::pages::PageType::PageInventory as u8;
        f[PS + 28..2 * PS].fill(0xFF);
        for p in used {
            f[PS + 28 + p / 8] &= !(1 << (p % 8));
        }
        f
    }

    fn delta(pages: &[u32]) -> Vec<u8> {
        let mut d = vec![0u8; (1 + pages.len()) * PS];
        d[..4].copy_from_slice(&(pages.len() as u32).to_le_bytes());
        for (i, p) in pages.iter().enumerate() {
            d[4 + i * 4..8 + i * 4].copy_from_slice(&p.to_le_bytes());
            d[(1 + i) * PS..(2 + i) * PS].fill(0xA0 + i as u8);
        }
        d
    }

    #[test]
    fn the_image_grows_to_its_allocated_pages_only() {
        let mut f = image(&[0, 1, 2, 3, 6]);
        apply_delta(&mut f, &delta(&[2, 6, 900]), PS).unwrap(); // 900 is free
        assert_eq!(f.len(), 7 * PS);
        assert!(f[2 * PS..3 * PS].iter().all(|b| *b == 0xA0));
        assert!(f[5 * PS..6 * PS].iter().all(|b| *b == 0));
        assert!(f[6 * PS..].iter().all(|b| *b == 0xA1));
    }

    #[test]
    fn a_damaged_difference_file_leaves_the_image_alone() {
        let before = image(&[0, 1, 2, 3]);
        let mut f = before.clone();
        assert!(apply_delta(&mut f, &delta(&[2, u32::MAX]), PS).is_err());
        let cut = delta(&[2, 3]);
        assert!(apply_delta(&mut f, &cut[..cut.len() - 1], PS).is_err());
        assert!(f == before);
    }
}

/// Proofs, for every input within the stated bound (`qa/verify.sh`).
#[cfg(kani)]
mod proofs {
    use super::*;

    /// No difference file makes the reader panic or loop for ever, and
    /// no entry names an allocation page as its data. One entry to a page
    /// makes every other page an allocation page: the chain is the hard
    /// part.
    #[kani::proof]
    #[kani::unwind(6)]
    fn the_entry_walk_is_total() {
        const PAGE: usize = 8;
        let file: [u8; 6 * PAGE] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= file.len());
        let _ = walk_entries(&file[..len], PAGE, |_, at| assert!(at % 2 == 1));
    }

    /// The same where a page holds several: three entries to each.
    #[kani::proof]
    #[kani::unwind(6)]
    fn the_entry_walk_is_total_on_wider_pages() {
        const PAGE: usize = 16;
        let file: [u8; 5 * PAGE] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= file.len());
        let _ = walk_entries(&file[..len], PAGE, |_, at| assert!(at % 4 != 0));
    }
}
