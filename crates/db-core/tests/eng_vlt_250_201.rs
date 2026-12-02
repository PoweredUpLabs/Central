//! Dewey: `ENG.VLT.250.201.COR` — one journal page per calendar day; lowest id is shown.

use db_core::{ObjectType, VaultManager};

#[test]
fn eng_vlt_250_201_journal_lowest_id_page() {
    let day = "2026-10-24";
    let space = "space-personal-vault";
    let dir_a = tempfile::tempdir().expect("device a");
    let dir_b = tempfile::tempdir().expect("device b");
    let device_a = VaultManager::init_or_load(dir_a.path()).expect("vault a");
    let device_b = VaultManager::init_or_load(dir_b.path()).expect("vault b");

    assert!(device_a
        .create_journal_page(space, "2026-13-40", "journal-bad")
        .is_err());

    let high = device_a
        .create_journal_page(space, day, "journal-2026-10-24-m")
        .expect("device a page");
    let low = device_b
        .create_journal_page(space, day, "journal-2026-10-24-a")
        .expect("device b page");
    device_a
        .import_peer_object(&device_b, &low.id)
        .expect("merge day");

    let pages = device_a
        .journal_pages_for_day(space, day)
        .expect("pages for day");
    assert_eq!(pages.len(), 2, "both devices' pages stay in the vault");
    let shown = device_a
        .shown_journal_page(space, day)
        .expect("shown")
        .expect("a page");
    assert_eq!(shown.id, low.id);
    assert!(shown.id < high.id);
    assert_eq!(shown.object_type, ObjectType::Page);

    let membership = device_a.journal_membership(space).expect("membership");
    assert_eq!(
        membership.get(day).map(String::as_str),
        Some(low.id.as_str())
    );

    let other = device_a
        .create_journal_page(space, "2026-10-25", "journal-2026-10-25-a")
        .expect("next day");
    let shown_other = device_a
        .shown_journal_page(space, "2026-10-25")
        .expect("next shown")
        .expect("next page");
    assert_eq!(shown_other.id, other.id);
    assert_ne!(
        device_a
            .shown_journal_page(space, day)
            .expect("day still")
            .expect("day page")
            .id,
        other.id
    );

    let collection = device_a
        .ensure_journal_collection(space)
        .expect("collection");
    assert_eq!(collection.object_type, ObjectType::Collection);
}
