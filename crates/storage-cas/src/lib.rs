use async_trait::async_trait;
pub use db_core::types::Blake3Hash;
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage};
use std::collections::{HashSet, VecDeque};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;
use tokio::fs;
use tokio::sync::Mutex;

pub const MAX_THUMBNAIL_BYTES: usize = 20 * 1024;

/// Content id: BLAKE3 of plaintext (hex). Same as [`Blake3Hash`].
pub type Cid = Blake3Hash;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Error)]
pub enum CasError {
    #[error("I/O error in CAS blob store: {0}")]
    Io(#[from] std::io::Error),
    #[error("image decoding/encoding error: {0}")]
    Image(#[from] image::ImageError),
    #[error("thumbnail exceeded 20KB budget ({0} bytes)")]
    ThumbnailBudgetExceeded(usize),
    #[error("BLAKE3 integrity mismatch: expected {expected}, actual {actual}")]
    IntegrityMismatch {
        expected: Blake3Hash,
        actual: Blake3Hash,
    },
    #[error("peer blob fetch failed for CID {0}: {1}")]
    PeerFetchFailed(Blake3Hash, String),
    #[error("file is pinned on this device")]
    Pinned,
    #[error("local bytes stay until a backup receipt exists")]
    BackupRequired,
    #[error("playback range {start}..{end} is invalid")]
    InvalidRange { start: u64, end: u64 },
    #[error("peer returned {got} bytes for a {expected}-byte span")]
    RangeLength { expected: u64, got: u64 },
    #[error("thumbnail is not available for {0}")]
    ThumbnailUnavailable(Blake3Hash),
    #[error("file is {len} bytes; a backup receipt needs at least {minimum}")]
    NotLargeEnough { len: u64, minimum: u64 },
}

pub mod device_cache;
pub mod fetch;
pub mod policy;
pub mod seal;

pub use device_cache::{
    DeviceFileCache, MediaPeers, MediaRequest, SealContext, ServedBytes, LARGE_FILE_MIN_BYTES,
};
pub use fetch::{
    fetch_and_open, fetch_range_into, open_remote_file, serve_one_want, transfer_sealed_between,
    BlobMessage, BlobTransport, PairedBlobEndpoint, BLOB_ALPN,
};
pub use policy::{
    apply_fetch_policy, fetch_policy_from_legacy, space_storage_usage, FetchPolicy, FetchReport,
    Usage, DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES,
};
pub use seal::{
    chunk_aad, chunk_count, cid_from_raw, cid_raw_bytes, get_range_open, put_sealed, Cas,
    CHUNK_PLAINTEXT_MAX, SEAL_MIGRATION,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IngestedAsset {
    pub blob_cid: Blake3Hash,
    pub thumbnail_cid: Option<Blake3Hash>,
    pub thumbnail_bytes: Option<Vec<u8>>,
    pub deduplicated: bool,
    pub byte_len: usize,
}

#[derive(Debug, Clone)]
pub struct BlobStore {
    root_dir: PathBuf,
}

impl BlobStore {
    pub async fn new(root_dir: impl Into<PathBuf>) -> Result<Self, CasError> {
        let root_dir = root_dir.into();
        fs::create_dir_all(&root_dir).await?;
        Ok(Self { root_dir })
    }

    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Shards blobs by the first 2 hex characters of the BLAKE3 hash (`/ab/abcdef...`).
    pub fn blob_path(&self, cid: &Blake3Hash) -> PathBuf {
        self.root_dir.join(cid.shard_prefix()).join(cid.as_str())
    }

    pub async fn has_blob(&self, cid: &Blake3Hash) -> bool {
        let path = self.blob_path(cid);
        fs::metadata(path).await.is_ok()
    }

    /// Atomically writes a blob into the sharded CAS directory.
    /// Returns `(Blake3Hash, deduplicated)` where `deduplicated` is `true` if the blob already existed.
    pub async fn put_bytes(&self, bytes: &[u8]) -> Result<(Blake3Hash, bool), CasError> {
        let cid = Blake3Hash::from_bytes(bytes);
        let final_path = self.blob_path(&cid);

        if fs::metadata(&final_path).await.is_ok() {
            return Ok((cid, true));
        }

        let shard_dir = self.root_dir.join(cid.shard_prefix());
        fs::create_dir_all(&shard_dir).await?;

        let nonce = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp_path = shard_dir.join(format!(".tmp-{}-{nonce}", cid.as_str()));

        fs::write(&temp_path, bytes).await?;
        fs::rename(&temp_path, &final_path).await?;

        Ok((cid, false))
    }

    /// Reads and cryptographically verifies a blob from the sharded CAS directory.
    pub async fn get_bytes(&self, cid: &Blake3Hash) -> Result<Option<Vec<u8>>, CasError> {
        let path = self.blob_path(cid);
        match fs::read(&path).await {
            Ok(bytes) => {
                let actual = Blake3Hash::from_bytes(&bytes);
                if &actual != cid {
                    return Err(CasError::IntegrityMismatch {
                        expected: cid.clone(),
                        actual,
                    });
                }
                Ok(Some(bytes))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(CasError::Io(err)),
        }
    }

    /// Ingests a binary asset into the CAS and optionally generates + stores a `<20KB` thumbnail.
    pub async fn ingest_media(
        &self,
        bytes: &[u8],
        generate_image_preview: bool,
    ) -> Result<IngestedAsset, CasError> {
        let (blob_cid, deduplicated) = self.put_bytes(bytes).await?;

        let (thumbnail_cid, thumbnail_bytes) = if generate_image_preview {
            let thumb_bytes = generate_thumbnail(bytes)?;
            let (thumb_cid, _) = self.put_bytes(&thumb_bytes).await?;
            (Some(thumb_cid), Some(thumb_bytes))
        } else {
            (None, None)
        };

        Ok(IngestedAsset {
            blob_cid,
            thumbnail_cid,
            thumbnail_bytes,
            deduplicated,
            byte_len: bytes.len(),
        })
    }
}

/// Generates a low-resolution JPEG thumbnail guaranteed to be `< 20KB` (`MAX_THUMBNAIL_BYTES`).
pub fn generate_thumbnail(image_bytes: &[u8]) -> Result<Vec<u8>, CasError> {
    let img = image::load_from_memory(image_bytes)?;
    encode_constrained_thumbnail(&img)
}

fn encode_constrained_thumbnail(img: &DynamicImage) -> Result<Vec<u8>, CasError> {
    let candidate_dimensions: &[(u32, u8)] = &[
        (256, 75),
        (220, 65),
        (192, 55),
        (160, 50),
        (128, 42),
        (96, 35),
        (64, 28),
    ];

    let mut last_len = 0;
    for &(max_dim, quality) in candidate_dimensions {
        let resized = img.resize(max_dim, max_dim, FilterType::Triangle);
        let rgb = resized.to_rgb8();
        let mut buf = Vec::with_capacity(8192);
        {
            let mut cursor = Cursor::new(&mut buf);
            let mut encoder = JpegEncoder::new_with_quality(&mut cursor, quality);
            encoder.encode_image(&rgb)?;
        }
        last_len = buf.len();
        if last_len < MAX_THUMBNAIL_BYTES {
            return Ok(buf);
        }
    }

    Err(CasError::ThumbnailBudgetExceeded(last_len))
}

#[async_trait]
pub trait PeerBlobFetcher: Send + Sync {
    async fn fetch_blob(&self, cid: &Blake3Hash) -> Result<Vec<u8>, CasError>;
}

/// Queue that tracks missing full-resolution CIDs and fetches them lazily on-demand over P2P.
pub struct LazyFetchQueue {
    queue: Mutex<VecDeque<Blake3Hash>>,
    queued_set: Mutex<HashSet<Blake3Hash>>,
}

impl Default for LazyFetchQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl LazyFetchQueue {
    pub fn new() -> Self {
        Self {
            queue: Mutex::new(VecDeque::new()),
            queued_set: Mutex::new(HashSet::new()),
        }
    }

    pub async fn pending_count(&self) -> usize {
        self.queue.lock().await.len()
    }

    /// Enqueues a CID for background or on-demand fetching if it is not already stored locally.
    pub async fn enqueue_if_missing(
        &self,
        store: &BlobStore,
        cid: Blake3Hash,
    ) -> Result<bool, CasError> {
        if store.has_blob(&cid).await {
            return Ok(false);
        }
        let mut set = self.queued_set.lock().await;
        if set.contains(&cid) {
            return Ok(false);
        }
        set.insert(cid.clone());
        self.queue.lock().await.push_back(cid);
        Ok(true)
    }

    /// Pops the next queued CID, fetches it from a remote peer, verifies its BLAKE3 hash, and stores it.
    pub async fn resolve_next(
        &self,
        store: &BlobStore,
        fetcher: &dyn PeerBlobFetcher,
    ) -> Result<Option<Blake3Hash>, CasError> {
        let next_cid = {
            let mut q = self.queue.lock().await;
            q.pop_front()
        };

        let Some(cid) = next_cid else {
            return Ok(None);
        };

        self.queued_set.lock().await.remove(&cid);

        if store.has_blob(&cid).await {
            return Ok(Some(cid));
        }

        let bytes = fetcher.fetch_blob(&cid).await?;
        let actual_cid = Blake3Hash::from_bytes(&bytes);
        if actual_cid != cid {
            return Err(CasError::IntegrityMismatch {
                expected: cid,
                actual: actual_cid,
            });
        }
        store.put_bytes(&bytes).await?;
        Ok(Some(cid))
    }

    /// Resolves a full-resolution CID on-demand: returns local bytes if cached,
    /// otherwise fetches over P2P, verifies the BLAKE3 hash, and persists to `BlobStore`.
    pub async fn resolve_on_demand(
        &self,
        store: &BlobStore,
        cid: &Blake3Hash,
        fetcher: &dyn PeerBlobFetcher,
    ) -> Result<Vec<u8>, CasError> {
        if let Some(existing) = store.get_bytes(cid).await? {
            return Ok(existing);
        }
        let bytes = fetcher.fetch_blob(cid).await?;
        let actual_cid = Blake3Hash::from_bytes(&bytes);
        if &actual_cid != cid {
            return Err(CasError::IntegrityMismatch {
                expected: cid.clone(),
                actual: actual_cid,
            });
        }
        store.put_bytes(&bytes).await?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};
    use std::collections::HashMap;
    use tempfile::tempdir;

    struct MockPeerFetcher {
        blobs: HashMap<Blake3Hash, Vec<u8>>,
    }

    #[async_trait]
    impl PeerBlobFetcher for MockPeerFetcher {
        async fn fetch_blob(&self, cid: &Blake3Hash) -> Result<Vec<u8>, CasError> {
            self.blobs
                .get(cid)
                .cloned()
                .ok_or_else(|| CasError::PeerFetchFailed(cid.clone(), "not found on peer".into()))
        }
    }

    /// Dewey: `ENG.CAS.210.201.COR` — BLAKE3 content-addressed put/get + dedup.
    #[tokio::test]
    async fn eng_cas_210_201_blake3_hashing_sharding_and_deduplication() {
        let dir = tempdir().unwrap();
        let store = BlobStore::new(dir.path()).await.unwrap();

        let payload = b"Central sovereign CAS payload for receipt #1099";
        let (cid1, dedup1) = store.put_bytes(payload).await.unwrap();
        assert!(!dedup1);

        let (cid2, dedup2) = store.put_bytes(payload).await.unwrap();
        assert_eq!(cid1, cid2);
        assert!(dedup2);

        let expected_path = dir.path().join(&cid1.as_str()[0..2]).join(cid1.as_str());
        assert!(expected_path.exists());

        let loaded = store.get_bytes(&cid1).await.unwrap().unwrap();
        assert_eq!(loaded, payload);
    }

    /// Dewey: `ENG.CAS.210.201.COR` — constrained thumbnailer.
    #[tokio::test]
    async fn eng_cas_210_201_thumbnail_generation_under_20kb_limit() {
        let dir = tempdir().unwrap();
        let store = BlobStore::new(dir.path()).await.unwrap();

        // Synthesize a high-entropy 800x800 RGB image
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_fn(800, 800, |x, y| {
            let r = ((x * 37 + y * 13) % 256) as u8;
            let g = ((x * 17 + y * 53) % 256) as u8;
            let b = ((x ^ y) % 256) as u8;
            Rgb([r, g, b])
        });
        let dyn_img = DynamicImage::ImageRgb8(img);
        let mut raw_png = Vec::new();
        dyn_img
            .write_to(&mut Cursor::new(&mut raw_png), image::ImageFormat::Png)
            .unwrap();

        assert!(raw_png.len() > MAX_THUMBNAIL_BYTES);

        let ingested = store.ingest_media(&raw_png, true).await.unwrap();
        let thumb_bytes = ingested
            .thumbnail_bytes
            .expect("thumbnail should be generated");
        assert!(
            thumb_bytes.len() < MAX_THUMBNAIL_BYTES,
            "thumbnail was {} bytes, expected < {}",
            thumb_bytes.len(),
            MAX_THUMBNAIL_BYTES
        );
        let thumb_cid = ingested.thumbnail_cid.expect("thumbnail CID should exist");
        assert!(store.has_blob(&thumb_cid).await);
    }

    /// Dewey: `ENG.CAS.210.201.COR` — lazy peer fetch queue.
    #[tokio::test]
    async fn eng_cas_210_201_lazy_fetch_queue_resolves_missing_cids() {
        let dir = tempdir().unwrap();
        let store = BlobStore::new(dir.path()).await.unwrap();

        let remote_payload = b"full-resolution flyer from peer".to_vec();
        let remote_cid = Blake3Hash::from_bytes(&remote_payload);

        let mut peer_map = HashMap::new();
        peer_map.insert(remote_cid.clone(), remote_payload.clone());
        let fetcher = MockPeerFetcher { blobs: peer_map };

        let queue = LazyFetchQueue::new();
        let queued = queue
            .enqueue_if_missing(&store, remote_cid.clone())
            .await
            .unwrap();
        assert!(queued);
        assert_eq!(queue.pending_count().await, 1);

        let resolved = queue.resolve_next(&store, &fetcher).await.unwrap();
        assert_eq!(resolved, Some(remote_cid.clone()));
        assert_eq!(queue.pending_count().await, 0);

        let local_bytes = store.get_bytes(&remote_cid).await.unwrap().unwrap();
        assert_eq!(local_bytes, remote_payload);
    }
}
