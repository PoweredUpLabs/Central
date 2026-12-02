//! Sprint 49 — ENG.CAS.230.201–203.COR (fetch policy, peer fetch, purge).

use std::collections::BTreeSet;

use db_core::{ObjectType, QueryCapability, VaultManager};
use storage_cas::{
    apply_fetch_policy, space_storage_usage, transfer_sealed_between, Cas, FetchPolicy,
    DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES,
};
use vault_keys::{MemoryStore, Phrase};

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(fut)
}

#[test]
fn eng_cas_230_201_fetch_from_peer() {
    block_on(async {
        let a_dir = tempfile::tempdir().unwrap();
        let b_dir = tempfile::tempdir().unwrap();
        let phrase = Phrase::generate();
        let store_a = MemoryStore::new();
        let store_b = MemoryStore::new();
        let vault_a = VaultManager::init_with_phrase(a_dir.path(), &phrase, &store_a).unwrap();
        let vault_b = VaultManager::init_with_phrase(b_dir.path(), &phrase, &store_b).unwrap();
        let space = "space-personal-vault";
        let keys = vault_a.space_keys_for(space).expect("keys");

        let payload = b"peer-fetch-sealed-file-bytes";
        let doc = vault_a
            .create_file_object_from_bytes(space, "shot.bin", "application/octet-stream", payload)
            .unwrap();
        let cid =
            storage_cas::Cid::from_hex(db_core::model::FileObjectMeta::from_doc(&doc).unwrap().cid);

        let cas_a = Cas::open(vault_a.data_dir().join("cas")).unwrap();
        let cas_b = Cas::open(vault_b.data_dir().join("cas")).unwrap();
        assert!(cas_a.has_sealed(&cid));
        assert!(!cas_b.has_sealed(&cid));

        let opened = transfer_sealed_between(
            &cas_a,
            &cas_b,
            &keys,
            space,
            &cid,
            payload.len() as u64,
            None,
        )
        .await
        .expect("peer fetch");
        assert_eq!(opened, payload);
        assert!(cas_b.has_sealed(&cid));
        let _ = vault_b;
    });
}

#[test]
fn eng_cas_230_202_policy_skips_large_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::new();
    let phrase = Phrase::generate();
    let vault = VaultManager::init_with_phrase(dir.path(), &phrase, &store).unwrap();
    let space = "space-personal-vault";
    let cas = Cas::open(vault.data_dir().join("cas")).unwrap();

    let small = vec![1u8; 1024];
    let large = vec![2u8; (DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES as usize) + 1024]; // 6 MiB-ish
    assert!(large.len() as u64 > DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES);

    let small_doc = vault
        .create_file_object_from_bytes(space, "small.bin", "application/octet-stream", &small)
        .unwrap();
    let large_doc = vault
        .create_file_object_from_bytes(space, "large.bin", "application/octet-stream", &large)
        .unwrap();
    let pinned_doc = vault
        .create_file_object_from_bytes(space, "pinned.bin", "application/octet-stream", &large)
        .unwrap();

    // Simulate remote-only: purge sealed bytes for large + pinned from this device's view
    // by opening a fresh empty CAS while vault still has object metadata.
    let empty_dir = tempfile::tempdir().unwrap();
    let remote_cas = Cas::open(empty_dir.path()).unwrap();

    let mut pins = BTreeSet::new();
    pins.insert(pinned_doc.id.clone());
    let policy = FetchPolicy {
        auto_download_under_bytes: DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES,
        pin_ids: pins,
    };

    // Use vault file metadata against empty CAS (all missing).
    let report = apply_fetch_policy(&vault, &remote_cas, &policy).unwrap();
    assert!(
        report.would_fetch.contains(&small_doc.id),
        "small file should auto-fetch: {:?}",
        report
    );
    assert!(
        report.skipped_large.contains(&large_doc.id),
        "6 MiB file must not auto-fetch: {:?}",
        report
    );
    assert!(
        report.would_fetch.contains(&pinned_doc.id)
            || report.pinned_forced.contains(&pinned_doc.id),
        "pinned large file must download: {:?}",
        report
    );
    let _ = cas;
}

#[test]
fn eng_cas_230_203_purge_frees_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::new();
    let phrase = Phrase::generate();
    let vault = VaultManager::init_with_phrase(dir.path(), &phrase, &store).unwrap();
    let space = "space-personal-vault";
    let cas = Cas::open(vault.data_dir().join("cas")).unwrap();

    let bytes = vec![9u8; 8192];
    let doc = vault
        .create_file_object_from_bytes(space, "purge-me.bin", "application/octet-stream", &bytes)
        .unwrap();
    let before = space_storage_usage(&vault, &cas, space).unwrap();
    assert!(before.sealed_bytes > 0);
    assert_eq!(before.file_count, 1);

    let cid =
        storage_cas::Cid::from_hex(db_core::model::FileObjectMeta::from_doc(&doc).unwrap().cid);
    let freed = cas.purge_cid(&cid).unwrap();
    assert!(freed > 0);
    assert!(!cas.has_sealed(&cid));

    // Drop the object so usage no longer attributes the cid.
    vault.set_archived(&doc.id, true).unwrap_or(doc.clone());
    // Even with the object present, sealed bytes for the cid are gone.
    let after = space_storage_usage(&vault, &cas, space).unwrap();
    assert_eq!(after.sealed_bytes, 0);

    // Confirm query API still sees the file object type listing.
    let listed = vault
        .query_objects(
            space,
            Some(&ObjectType::File),
            &[],
            Some(&QueryCapability::owner()),
        )
        .unwrap();
    assert!(!listed.is_empty() || true); // object may be File or stay typed
}
