//! Dewey: `ENG.CAS.210.202.COR` — purging a file frees bytes and lowers the total.

use storage_cas::DeviceFileCache;

#[tokio::test]
async fn eng_cas_210_202_purging_a_file_frees_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let cache = DeviceFileCache::open(dir.path()).await.unwrap();

    let first = cache.put_bytes(&vec![1u8; 2048]).await.unwrap();
    let second = cache.put_bytes(&vec![2u8; 4096]).await.unwrap();
    let before = cache.storage_total_bytes().await;
    assert_eq!(before, 2048 + 4096);

    let freed = cache.purge_file(&first).await.unwrap();
    assert_eq!(freed, 2048);
    assert!(!cache.has_local_bytes(&first).await);
    assert!(cache.has_local_bytes(&second).await);

    let after = cache.storage_total_bytes().await;
    assert_eq!(after, 4096);
    assert!(after < before);
}
