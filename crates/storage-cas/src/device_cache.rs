//! Device file cache for pin, playback, and backup receipts.
//!
//! Dewey: `ENG.CAS.220.201.COR`, `ENG.CAS.220.101.COR`, `ENG.CAS.220.202.COR`.
//! Sprint 49 rebind: when a [`SealContext`] is set, bytes on disk are sealed chunks.

use crate::seal::Cas;
use crate::{generate_thumbnail, BlobStore, CasError, PeerBlobFetcher};
use async_trait::async_trait;
use db_core::types::Blake3Hash;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use tokio::fs;
use tokio::sync::Mutex;
use vault_keys::SpaceKeys;

/// A backup receipt is for a file at least this large.
pub const LARGE_FILE_MIN_BYTES: u64 = 4096;

/// When present, [`DeviceFileCache`] stores sealed chunks instead of plaintext.
#[derive(Clone)]
pub struct SealContext {
    pub keys: SpaceKeys,
    pub space_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaRequest {
    Thumbnail,
    Full,
    PlaybackRange { start: u64, end: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServedBytes {
    pub bytes: Vec<u8>,
    pub start: u64,
    pub end: u64,
    pub thumbnail: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct CacheIndex {
    pins: BTreeSet<String>,
    receipts: BTreeMap<String, String>,
    thumbnails: BTreeMap<String, String>,
    lengths: BTreeMap<String, u64>,
}

/// Local bytes, pins, and backup receipts for one device.
pub struct DeviceFileCache {
    store: BlobStore,
    cas: Cas,
    seal: Option<SealContext>,
    index_path: PathBuf,
    index: Mutex<CacheIndex>,
}

impl DeviceFileCache {
    pub async fn open(dir: impl Into<PathBuf>) -> Result<Self, CasError> {
        Self::open_with_seal(dir, None).await
    }

    /// Open with sealed-on-disk storage (sprint 49 rebind of plaintext cache tests).
    pub async fn open_sealed(
        dir: impl Into<PathBuf>,
        keys: SpaceKeys,
        space_id: impl Into<String>,
    ) -> Result<Self, CasError> {
        Self::open_with_seal(
            dir,
            Some(SealContext {
                keys,
                space_id: space_id.into(),
            }),
        )
        .await
    }

    async fn open_with_seal(
        dir: impl Into<PathBuf>,
        seal: Option<SealContext>,
    ) -> Result<Self, CasError> {
        let dir = dir.into();
        let store = BlobStore::new(dir.join("blobs")).await?;
        let cas = Cas::open(dir.join("cas"))?;
        let index_path = dir.join("cache-index.json");
        let index = if fs::try_exists(&index_path).await? {
            let raw = fs::read_to_string(&index_path).await?;
            if raw.trim().is_empty() {
                CacheIndex::default()
            } else {
                serde_json::from_str(&raw).map_err(|err| {
                    CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
                })?
            }
        } else {
            CacheIndex::default()
        };
        Ok(Self {
            store,
            cas,
            seal,
            index_path,
            index: Mutex::new(index),
        })
    }

    pub fn cas(&self) -> &Cas {
        &self.cas
    }

    pub async fn put_bytes(&self, bytes: &[u8]) -> Result<Blake3Hash, CasError> {
        let cid = if let Some(seal) = &self.seal {
            self.cas.put_sealed(&seal.keys, &seal.space_id, bytes)?
        } else {
            let (cid, _) = self.store.put_bytes(bytes).await?;
            cid
        };
        let mut index = self.index.lock().await;
        index
            .lengths
            .insert(cid.as_str().to_string(), bytes.len() as u64);
        self.persist(&index).await?;
        Ok(cid)
    }

    /// Stores the full bytes and a thumbnail when the payload is an image.
    pub async fn put_media(&self, bytes: &[u8]) -> Result<Blake3Hash, CasError> {
        let cid = self.put_bytes(bytes).await?;
        if let Ok(thumb) = generate_thumbnail(bytes) {
            let (thumb_cid, _) = self.store.put_bytes(&thumb).await?;
            let mut index = self.index.lock().await;
            index
                .thumbnails
                .insert(cid.as_str().to_string(), thumb_cid.as_str().to_string());
            self.persist(&index).await?;
        }
        Ok(cid)
    }

    /// Remembers a remote file this device does not hold yet.
    pub async fn remember_remote(&self, cid: &Blake3Hash, total_len: u64) -> Result<(), CasError> {
        let mut index = self.index.lock().await;
        index
            .lengths
            .entry(cid.as_str().to_string())
            .or_insert(total_len);
        self.persist(&index).await
    }

    pub async fn pin(&self, cid: &Blake3Hash) -> Result<(), CasError> {
        let mut index = self.index.lock().await;
        index.pins.insert(cid.as_str().to_string());
        self.persist(&index).await
    }

    pub async fn unpin(&self, cid: &Blake3Hash) -> Result<(), CasError> {
        let mut index = self.index.lock().await;
        index.pins.remove(cid.as_str());
        self.persist(&index).await
    }

    pub async fn is_pinned(&self, cid: &Blake3Hash) -> bool {
        self.index.lock().await.pins.contains(cid.as_str())
    }

    pub async fn has_local_bytes(&self, cid: &Blake3Hash) -> bool {
        if self.seal.is_some() {
            self.cas.has_sealed(cid)
        } else {
            self.store.has_blob(cid).await
        }
    }

    pub async fn local_bytes(&self, cid: &Blake3Hash) -> Result<Option<Vec<u8>>, CasError> {
        if let Some(seal) = &self.seal {
            if !self.cas.has_sealed(cid) {
                return Ok(None);
            }
            return Ok(Some(self.cas.get_open(&seal.keys, &seal.space_id, cid)?));
        }
        self.store.get_bytes(cid).await
    }

    /// Drops local bytes once a backup receipt exists and the file is not pinned.
    pub async fn drop_local_bytes(&self, cid: &Blake3Hash) -> Result<(), CasError> {
        let index = self.index.lock().await;
        if index.pins.contains(cid.as_str()) {
            return Err(CasError::Pinned);
        }
        if !index.receipts.contains_key(cid.as_str()) {
            return Err(CasError::BackupRequired);
        }
        drop(index);
        self.remove_local_blob(cid).await
    }

    /// Reclaims cache that is safe to drop: unpinned files that already have a receipt.
    pub async fn reclaim_cache(&self) -> Result<Vec<Blake3Hash>, CasError> {
        let index = self.index.lock().await;
        let keys: Vec<String> = index.lengths.keys().cloned().collect();
        let candidates: Vec<Blake3Hash> = keys
            .into_iter()
            .filter(|cid| index.receipts.contains_key(cid) && !index.pins.contains(cid))
            .map(Blake3Hash::from_hex)
            .collect();
        drop(index);
        let mut dropped = Vec::new();
        for cid in candidates {
            if self.has_local_bytes(&cid).await {
                self.remove_local_blob(&cid).await?;
                dropped.push(cid);
            }
        }
        dropped.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        Ok(dropped)
    }

    /// Marks a large file stored. Smaller files are not receipted.
    pub async fn record_backup_receipt(
        &self,
        cid: &Blake3Hash,
        receipt_id: &str,
    ) -> Result<(), CasError> {
        let mut index = self.index.lock().await;
        let len = index.lengths.get(cid.as_str()).copied().unwrap_or(0);
        if len < LARGE_FILE_MIN_BYTES {
            return Err(CasError::NotLargeEnough {
                len,
                minimum: LARGE_FILE_MIN_BYTES,
            });
        }
        let receipt_id = receipt_id.trim();
        if receipt_id.is_empty() {
            return Err(CasError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "backup receipt is empty",
            )));
        }
        index
            .receipts
            .insert(cid.as_str().to_string(), receipt_id.to_string());
        self.persist(&index).await
    }

    pub async fn has_backup_receipt(&self, cid: &Blake3Hash) -> bool {
        self.index.lock().await.receipts.contains_key(cid.as_str())
    }

    /// Serves a thumbnail, the full bytes, or the playback span a scrub asked for.
    pub async fn serve(
        &self,
        cid: &Blake3Hash,
        request: MediaRequest,
        peers: &dyn MediaPeers,
    ) -> Result<ServedBytes, CasError> {
        match request {
            MediaRequest::Thumbnail => self.serve_thumbnail(cid).await,
            MediaRequest::Full => self.serve_full(cid, peers).await,
            MediaRequest::PlaybackRange { start, end } => {
                self.serve_range(cid, start, end, peers).await
            }
        }
    }

    /// Another device reads bytes from a peer that still holds them.
    pub async fn fetch_from_holder(
        &self,
        cid: &Blake3Hash,
        peer: &dyn PeerBlobFetcher,
    ) -> Result<Vec<u8>, CasError> {
        let _ = self;
        let bytes = peer.fetch_blob(cid).await?;
        let actual = Blake3Hash::from_bytes(&bytes);
        if &actual != cid {
            return Err(CasError::IntegrityMismatch {
                expected: cid.clone(),
                actual,
            });
        }
        Ok(bytes)
    }

    async fn serve_thumbnail(&self, cid: &Blake3Hash) -> Result<ServedBytes, CasError> {
        let thumb_cid = {
            let index = self.index.lock().await;
            index
                .thumbnails
                .get(cid.as_str())
                .cloned()
                .map(Blake3Hash::from_hex)
        };
        let Some(thumb_cid) = thumb_cid else {
            return Err(CasError::ThumbnailUnavailable(cid.clone()));
        };
        let bytes = self
            .store
            .get_bytes(&thumb_cid)
            .await?
            .ok_or_else(|| CasError::ThumbnailUnavailable(cid.clone()))?;
        let end = bytes.len() as u64;
        Ok(ServedBytes {
            bytes,
            start: 0,
            end,
            thumbnail: true,
        })
    }

    async fn serve_full(
        &self,
        cid: &Blake3Hash,
        peers: &dyn MediaPeers,
    ) -> Result<ServedBytes, CasError> {
        let bytes = if let Some(local) = self.local_bytes(cid).await? {
            local
        } else {
            let fetched = peers.fetch_full(cid).await?;
            let actual = Blake3Hash::from_bytes(&fetched);
            if &actual != cid {
                return Err(CasError::IntegrityMismatch {
                    expected: cid.clone(),
                    actual,
                });
            }
            fetched
        };
        let end = bytes.len() as u64;
        Ok(ServedBytes {
            bytes,
            start: 0,
            end,
            thumbnail: false,
        })
    }

    async fn serve_range(
        &self,
        cid: &Blake3Hash,
        start: u64,
        end: u64,
        peers: &dyn MediaPeers,
    ) -> Result<ServedBytes, CasError> {
        if end <= start {
            return Err(CasError::InvalidRange { start, end });
        }
        let span = end - start;
        if let Some(seal) = &self.seal {
            if self.cas.has_sealed(cid) {
                let bytes = self
                    .cas
                    .get_range_open(&seal.keys, &seal.space_id, cid, start..end)?;
                return Ok(ServedBytes {
                    bytes,
                    start,
                    end,
                    thumbnail: false,
                });
            }
        } else if let Some(local) = self.store.get_bytes(cid).await? {
            let len = local.len() as u64;
            if end > len {
                return Err(CasError::InvalidRange { start, end });
            }
            let bytes = local[start as usize..end as usize].to_vec();
            return Ok(ServedBytes {
                bytes,
                start,
                end,
                thumbnail: false,
            });
        }
        let bytes = peers.fetch_range(cid, start, end).await?;
        if bytes.len() as u64 != span {
            return Err(CasError::RangeLength {
                expected: span,
                got: bytes.len() as u64,
            });
        }
        Ok(ServedBytes {
            bytes,
            start,
            end,
            thumbnail: false,
        })
    }

    /// Dewey: `ENG.CAS.210.202.COR` — total bytes currently held in the device cache.
    ///
    /// When sealed, counts sealed ciphertext bytes for indexed cids.
    pub async fn storage_total_bytes(&self) -> u64 {
        if self.seal.is_some() {
            let index = self.index.lock().await;
            let mut total = 0u64;
            for cid_hex in index.lengths.keys() {
                let cid = Blake3Hash::from_hex(cid_hex);
                if let Ok(Some(_)) = self.cas.plaintext_len(&cid) {
                    if let Ok(dir) =
                        std::fs::read_dir(self.cas.root_dir().join("blobs").join(cid_hex))
                    {
                        for entry in dir.flatten() {
                            if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                                continue;
                            }
                            let name = entry.file_name();
                            let name = name.to_string_lossy();
                            if name == "meta.json" || name == "sealed.flag" {
                                continue;
                            }
                            total += entry.metadata().map(|m| m.len()).unwrap_or(0);
                        }
                    }
                }
            }
            return total;
        }
        let index = self.index.lock().await;
        index.lengths.values().copied().sum()
    }

    /// Dewey: `ENG.CAS.210.202.COR` — purge a file, free its bytes, and lower the total.
    pub async fn purge_file(&self, cid: &Blake3Hash) -> Result<u64, CasError> {
        let (freed, thumb_cid) = {
            let index = self.index.lock().await;
            if index.pins.contains(cid.as_str()) {
                return Err(CasError::Pinned);
            }
            let freed = index.lengths.get(cid.as_str()).copied().unwrap_or(0);
            let thumb = index
                .thumbnails
                .get(cid.as_str())
                .cloned()
                .map(Blake3Hash::from_hex);
            (freed, thumb)
        };
        self.remove_local_blob(cid).await?;
        if let Some(thumb_cid) = thumb_cid.as_ref() {
            let thumb_path = self.store.blob_path(thumb_cid);
            match fs::remove_file(&thumb_path).await {
                Ok(()) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => return Err(CasError::Io(err)),
            }
        }
        let mut index = self.index.lock().await;
        index.lengths.remove(cid.as_str());
        index.receipts.remove(cid.as_str());
        if let Some(thumb_cid) = thumb_cid {
            index.thumbnails.remove(cid.as_str());
            index.lengths.remove(thumb_cid.as_str());
        }
        self.persist(&index).await?;
        Ok(freed)
    }

    async fn remove_local_blob(&self, cid: &Blake3Hash) -> Result<(), CasError> {
        if self.seal.is_some() {
            let _ = self.cas.purge_cid(cid)?;
            return Ok(());
        }
        let path = self.store.blob_path(cid);
        match fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(CasError::Io(err)),
        }
    }

    async fn persist(&self, index: &CacheIndex) -> Result<(), CasError> {
        if let Some(parent) = self.index_path.parent() {
            fs::create_dir_all(parent).await?;
        }
        let raw = serde_json::to_string_pretty(index).map_err(|err| {
            CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
        })?;
        fs::write(&self.index_path, raw).await?;
        Ok(())
    }
}

/// Full-file and span fetches used when this device does not hold the bytes.
#[async_trait]
pub trait MediaPeers: Send + Sync {
    async fn fetch_full(&self, cid: &Blake3Hash) -> Result<Vec<u8>, CasError>;
    async fn fetch_range(
        &self,
        cid: &Blake3Hash,
        start: u64,
        end: u64,
    ) -> Result<Vec<u8>, CasError>;
}
