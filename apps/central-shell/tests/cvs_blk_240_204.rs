//! Dewey: `CVS.BLK.240.204.DSK` — attach a file by drag or paste while offline.
//!
//! Shell attach panel UI is deferred (plugin toolbar). Vault attach/retry stays covered.

use db_core::{ObjectFileSource, ObjectType, VaultManager};

const SPACE: &str = "space-personal-vault";

#[test]
fn cvs_blk_240_204_offline_drag_paste_and_retry() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let open = vault
        .create_object(SPACE, ObjectType::Note, "Packet", None)
        .expect("open object");
    vault.focus_open_object(&open.id).expect("focus");
    vault.set_file_storage_budget(30).expect("budget");
    vault
        .stage_offline_attach(ObjectFileSource::Paste, "readme.txt", b"hello")
        .expect("stage paste");
    vault
        .stage_offline_attach(ObjectFileSource::Drag, "clip.bin", &vec![2u8; 20])
        .expect("stage drag");
    vault
        .stage_offline_attach(ObjectFileSource::Paste, "huge.bin", &vec![3u8; 100])
        .expect("stage limited");
    vault.stage_storage_budget(10_000).expect("stage budget");

    vault
        .take_staged_attach(ObjectFileSource::Paste)
        .expect("paste");
    let after_paste = vault.focused_attach_label().expect("attach");
    assert!(
        after_paste.contains("readme.txt:stored:paste"),
        "paste did not store: {after_paste}"
    );

    vault
        .take_staged_attach(ObjectFileSource::Drag)
        .expect("drop");
    let after_drop = vault.focused_attach_label().expect("attach");
    assert!(
        after_drop.contains("clip.bin:sending:drag"),
        "drop did not queue: {after_drop}"
    );

    vault
        .take_staged_attach(ObjectFileSource::Paste)
        .expect("limited");
    let limited = vault.focused_attach_label().expect("attach");
    assert!(
        limited.contains("stored:1|sending:1|limited:1")
            && limited.contains("huge.bin:storage-limited:paste"),
        "limited file missing: {limited}"
    );
    assert!(
        limited.starts_with("offline|stored:1|sending:1|limited:1"),
        "attach status was {limited}"
    );

    vault.apply_staged_storage_budget().expect("raise budget");
    vault.retry_focused_limited().expect("retry");
    let after = vault.focused_attach_label().expect("attach");
    assert!(
        after.contains("stored:1|sending:2|limited:0|retry:sending")
            && after.contains("huge.bin:sending:paste"),
        "retry did not clear the limit: {after}"
    );
    assert!(
        after.contains("limited:0") && after.starts_with("offline|"),
        "retried status was {after}"
    );
}
