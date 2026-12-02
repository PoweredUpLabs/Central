//! Dewey: `CVS.BLK.240.101.DSK` — a file list for the open object.
//!
//! Shell attach panel UI is deferred (plugin toolbar). Vault labelling stays covered.

use db_core::{ObjectFileSource, ObjectType, VaultManager};

const SPACE: &str = "space-personal-vault";

#[test]
fn cvs_blk_240_101_file_list_for_the_open_object() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let open = vault
        .create_object(SPACE, ObjectType::Note, "Spec", None)
        .expect("open object");
    let other = vault
        .create_object(SPACE, ObjectType::Note, "Other", None)
        .expect("other object");
    vault.focus_open_object(&open.id).expect("focus");
    vault.set_file_storage_budget(1_000).expect("budget");
    vault
        .attach_offline_file(&open.id, "spec.pdf", b"hello", ObjectFileSource::Paste)
        .expect("spec");
    vault
        .attach_offline_file(&open.id, "clip.bin", &vec![1u8; 20], ObjectFileSource::Drag)
        .expect("clip");
    vault
        .attach_offline_file(&other.id, "secret.bin", b"nope", ObjectFileSource::Paste)
        .expect("secret");

    let value = vault.focused_file_list_label().expect("file list");
    assert_eq!(value, "count:2|clip.bin:sending,spec.pdf:stored");
}
