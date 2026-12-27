//! Where records and pages go when the last search is remembered: the same
//! places a search of the whole file finds.

use fire_crab_ods::catalog_format::{create_system_storage, format_skeleton};
use fire_crab_ods::dml::insert_blob_slot;
use fire_crab_ods::pointer::relation_data_pages;
use fire_crab_ods::Image;

const PS: usize = 8192;

fn fresh() -> Image {
    let bytes = format_skeleton(PS, &[7u8; 16], (61318, 450070090));
    let mut file = Image::from_bytes(&bytes, PS);
    create_system_storage(&mut file, PS).unwrap();
    file
}

/// Many blobs of two sizes: small ones fill the room large ones leave.
#[test]
fn small_pieces_fill_what_large_ones_leave() {
    let mut file = fresh();
    for _ in 0..60 {
        insert_blob_slot(&mut file, PS, 6, &[1u8; 5000]).unwrap();
    }
    let large = relation_data_pages(&file, PS, 6).len();
    assert_eq!(large, 60);
    for _ in 0..60 {
        insert_blob_slot(&mut file, PS, 6, &[2u8; 2500]).unwrap();
    }
    assert_eq!(relation_data_pages(&file, PS, 6).len(), large);
    insert_blob_slot(&mut file, PS, 6, &[3u8; 2500]).unwrap();
    assert_eq!(relation_data_pages(&file, PS, 6).len(), large + 1);
}

/// A copy given up (a rollback) and another file on the same thread: what
/// was remembered of either names pages this one does not have.
#[test]
fn a_position_in_another_image_is_not_used() {
    let base = fresh();
    let mut gone = base.clone();
    for _ in 0..40 {
        insert_blob_slot(&mut gone, PS, 6, &[1u8; 5000]).unwrap();
    }
    for mut file in [base, fresh()] {
        for n in 1..=5 {
            insert_blob_slot(&mut file, PS, 6, &[1u8; 5000]).unwrap();
            assert_eq!(relation_data_pages(&file, PS, 6).len(), n);
        }
    }
}
