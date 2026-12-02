//! Dewey: `ENG.CAS.220.201.COR` — pin a file so its bytes stay, or drop local
//! bytes once a backup exists, and reclaim cache that is safe to drop.
//! Sprint 49 rebind: on-disk bytes are sealed chunks.

use storage_cas::{Blake3Hash, DeviceFileCache, LARGE_FILE_MIN_BYTES};
use vault_keys::{derive_account, derive_space_keys, Phrase};

#[tokio::test]
async fn eng_cas_220_201_pin_drop_and_reclaim_safe_cache() {
    let dir = tempfile::tempdir().expect("cache");
    let phrase = Phrase::generate();
    let keys = derive_space_keys(&derive_account(&phrase), "space-personal-vault");
    let cache = DeviceFileCache::open_sealed(dir.path(), keys, "space-personal-vault")
        .await
        .expect("open");

    let pinned_bytes = vec![7u8; LARGE_FILE_MIN_BYTES as usize];
    let droppable = vec![8u8; LARGE_FILE_MIN_BYTES as usize];
    let unsafe_bytes = b"small-local-only".to_vec();

    let pinned = cache.put_bytes(&pinned_bytes).await.expect("pin put");
    let loose = cache.put_bytes(&droppable).await.expect("loose put");
    let kept = cache.put_bytes(&unsafe_bytes).await.expect("kept put");

    cache.pin(&pinned).await.expect("pin");
    cache
        .record_backup_receipt(&pinned, "receipt-pinned")
        .await
        .expect("pinned receipt");
    cache
        .record_backup_receipt(&loose, "receipt-loose")
        .await
        .expect("loose receipt");

    let refused = cache.drop_local_bytes(&pinned).await;
    assert!(refused.is_err(), "a pin keeps the bytes on the device");
    assert!(cache.has_local_bytes(&pinned).await);

    cache.drop_local_bytes(&loose).await.expect("drop loose");
    assert!(!cache.has_local_bytes(&loose).await);

    cache.put_bytes(&droppable).await.expect("restore loose");
    let again = Blake3Hash::from_bytes(&droppable);
    assert_eq!(again, loose);

    let blocked = cache.drop_local_bytes(&kept).await;
    assert!(blocked.is_err(), "bytes without a receipt stay");
    assert!(cache.has_local_bytes(&kept).await);

    let reclaimed = cache.reclaim_cache().await.expect("reclaim");
    assert!(reclaimed.contains(&loose));
    assert!(!reclaimed.contains(&pinned));
    assert!(!reclaimed.contains(&kept));
    assert!(cache.has_local_bytes(&pinned).await);
    assert!(cache.has_local_bytes(&kept).await);
    assert!(!cache.has_local_bytes(&loose).await);

    cache.unpin(&pinned).await.expect("unpin");
    let after = cache.reclaim_cache().await.expect("reclaim unpinned");
    assert!(after.contains(&pinned));
    assert!(!cache.has_local_bytes(&pinned).await);
    assert!(cache.has_local_bytes(&kept).await);
}
