//! Dewey: `ENG.CAS.220.202.COR` — a backup receipt marks a large file stored.
//! Until that receipt exists, another device can still fetch the bytes from a
//! peer that holds them.

use async_trait::async_trait;
use std::sync::Mutex;
use storage_cas::{Blake3Hash, CasError, DeviceFileCache, PeerBlobFetcher, LARGE_FILE_MIN_BYTES};

struct HoldingPeer {
    cache: DeviceFileCache,
    fetches: Mutex<u32>,
}

#[async_trait]
impl PeerBlobFetcher for HoldingPeer {
    async fn fetch_blob(&self, cid: &Blake3Hash) -> Result<Vec<u8>, CasError> {
        *self.fetches.lock().expect("fetches") += 1;
        self.cache.local_bytes(cid).await?.ok_or_else(|| {
            CasError::PeerFetchFailed(cid.clone(), "peer does not hold the bytes".into())
        })
    }
}

#[tokio::test]
async fn eng_cas_220_202_backup_receipt_and_peer_fetch() {
    let phrase = vault_keys::Phrase::generate();
    let keys =
        vault_keys::derive_space_keys(&vault_keys::derive_account(&phrase), "space-personal-vault");
    let holder_dir = tempfile::tempdir().expect("holder");
    let holder =
        DeviceFileCache::open_sealed(holder_dir.path(), keys.clone(), "space-personal-vault")
            .await
            .expect("holder");
    let reader_dir = tempfile::tempdir().expect("reader");
    let reader = DeviceFileCache::open_sealed(reader_dir.path(), keys, "space-personal-vault")
        .await
        .expect("reader");

    let payload = vec![9u8; LARGE_FILE_MIN_BYTES as usize + 32];
    let cid = holder.put_bytes(&payload).await.expect("put");
    assert!(!holder.has_backup_receipt(&cid).await);

    let peer = HoldingPeer {
        cache: holder,
        fetches: Mutex::new(0),
    };

    let first = reader
        .fetch_from_holder(&cid, &peer)
        .await
        .expect("fetch before receipt");
    assert_eq!(first, payload);

    let drop_early = peer.cache.drop_local_bytes(&cid).await;
    assert!(drop_early.is_err(), "bytes stay until a receipt exists");
    let second = reader
        .fetch_from_holder(&cid, &peer)
        .await
        .expect("still held");
    assert_eq!(second, payload);

    peer.cache
        .record_backup_receipt(&cid, "receipt-large-1")
        .await
        .expect("receipt");
    assert!(peer.cache.has_backup_receipt(&cid).await);

    let while_held = reader
        .fetch_from_holder(&cid, &peer)
        .await
        .expect("holder still has the bytes");
    assert_eq!(while_held, payload);

    peer.cache
        .drop_local_bytes(&cid)
        .await
        .expect("drop after receipt");
    let missing = reader.fetch_from_holder(&cid, &peer).await;
    assert!(
        missing.is_err(),
        "a peer that dropped the bytes cannot serve them"
    );
    assert!(*peer.fetches.lock().expect("fetches") >= 3);
}
