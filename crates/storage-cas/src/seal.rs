//! Sealed content-addressed blobs (sprint 49).
//!
//! File bytes live as ≤1 MiB chunks sealed with the space read key.
//! CID is always the BLAKE3 of the plaintext; sealing does not change addressing.

use crate::{CasError, Cid};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use vault_keys::{open, seal, SpaceKeys};

/// Maximum plaintext bytes per sealed chunk.
pub const CHUNK_PLAINTEXT_MAX: usize = 1024 * 1024;

/// Migration number recorded when plaintext CAS objects are sealed on open.
pub const SEAL_MIGRATION: u32 = 4901;

const BLOBS_DIR: &str = "blobs";
const META_FILE: &str = "meta.json";
const SEALED_FLAG: &str = "sealed.flag";
const SIDECAR_DB: &str = "cas-sidecar.sqlite";

/// Content-addressed sealed blob store rooted at a vault `cas/` directory.
#[derive(Debug, Clone)]
pub struct Cas {
    root_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BlobMeta {
    /// Plaintext length in bytes.
    len: u64,
    /// Number of sealed chunks on disk.
    chunks: u32,
}

impl Cas {
    /// Open (or create) a CAS rooted at `root_dir` (typically `<vault>/cas`).
    pub fn open(root_dir: impl Into<PathBuf>) -> Result<Self, CasError> {
        let root_dir = root_dir.into();
        fs::create_dir_all(root_dir.join(BLOBS_DIR))?;
        let cas = Self { root_dir };
        cas.ensure_sidecar()?;
        Ok(cas)
    }

    pub fn root_dir(&self) -> &Path {
        &self.root_dir
    }

    /// Seal any legacy plaintext objects under the sharded layout on first open.
    ///
    /// Records migration `4901` in the CAS sidecar. Requires `space_keys` for the
    /// space that owns legacy objects; when keys are absent, plaintext is left alone.
    pub fn migrate_plaintext_on_open(
        &self,
        space_id: &str,
        space_keys: &SpaceKeys,
    ) -> Result<usize, CasError> {
        if self.migration_applied(SEAL_MIGRATION)? {
            return Ok(0);
        }
        let mut sealed = 0usize;
        let root = self.root_dir.clone();
        if root.is_dir() {
            for shard in fs::read_dir(&root)? {
                let shard = shard?;
                if !shard.file_type()?.is_dir() {
                    continue;
                }
                let name = shard.file_name();
                let name = name.to_string_lossy();
                if name == BLOBS_DIR || name.starts_with('.') {
                    continue;
                }
                if name.len() != 2 {
                    continue;
                }
                for entry in fs::read_dir(shard.path())? {
                    let entry = entry?;
                    if !entry.file_type()?.is_file() {
                        continue;
                    }
                    let cid_hex = entry.file_name().to_string_lossy().to_string();
                    if cid_hex.len() != 64 {
                        continue;
                    }
                    let cid = Cid::from_hex(&cid_hex);
                    if self.is_sealed(&cid) {
                        continue;
                    }
                    let bytes = fs::read(entry.path())?;
                    self.put_sealed(space_keys, space_id, &bytes)?;
                    // Remove legacy plaintext after a successful seal.
                    let _ = fs::remove_file(entry.path());
                    sealed += 1;
                }
            }
        }
        self.record_migration(SEAL_MIGRATION)?;
        Ok(sealed)
    }

    /// Put plaintext bytes: hash first (cid), then seal ≤1 MiB chunks.
    ///
    /// Identical plaintext yields the same cid; a second put does not duplicate chunks.
    pub fn put_sealed(
        &self,
        space_keys: &SpaceKeys,
        space_id: &str,
        bytes: &[u8],
    ) -> Result<Cid, CasError> {
        let cid = Cid::from_bytes(bytes);
        let dir = self.blob_dir(&cid);
        if self.is_sealed(&cid) {
            return Ok(cid);
        }
        fs::create_dir_all(&dir)?;
        let chunks = chunk_count(bytes.len() as u64);
        for index in 0..chunks {
            let start = (index as usize) * CHUNK_PLAINTEXT_MAX;
            let end = ((index as usize + 1) * CHUNK_PLAINTEXT_MAX).min(bytes.len());
            let plain = &bytes[start..end];
            let aad = chunk_aad(space_id, &cid, index)?;
            let sealed = seal(&space_keys.read_key, &aad, plain);
            let path = dir.join(index.to_string());
            atomic_write(&path, &sealed)?;
        }
        let meta = BlobMeta {
            len: bytes.len() as u64,
            chunks,
        };
        let meta_bytes = serde_json::to_vec_pretty(&meta).map_err(|err| {
            CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
        })?;
        atomic_write(&dir.join(META_FILE), &meta_bytes)?;
        atomic_write(&dir.join(SEALED_FLAG), b"4901\n")?;
        Ok(cid)
    }

    /// Test-only plaintext put into the legacy sharded layout.
    #[cfg(test)]
    pub fn put_plaintext(&self, bytes: &[u8]) -> Result<Cid, CasError> {
        let cid = Cid::from_bytes(bytes);
        let path = self.root_dir.join(cid.shard_prefix()).join(cid.as_str());
        if path.exists() {
            return Ok(cid);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        atomic_write(&path, bytes)?;
        Ok(cid)
    }

    /// Open a byte range of a sealed object without loading the whole plaintext.
    pub fn get_range_open(
        &self,
        space_keys: &SpaceKeys,
        space_id: &str,
        cid: &Cid,
        range: Range<u64>,
    ) -> Result<Vec<u8>, CasError> {
        if range.end < range.start {
            return Err(CasError::InvalidRange {
                start: range.start,
                end: range.end,
            });
        }
        let meta = self
            .read_meta(cid)?
            .ok_or_else(|| CasError::PeerFetchFailed(cid.clone(), "sealed blob missing".into()))?;
        if range.end > meta.len {
            return Err(CasError::InvalidRange {
                start: range.start,
                end: range.end,
            });
        }
        if range.start == range.end {
            return Ok(Vec::new());
        }
        let first_chunk = (range.start / CHUNK_PLAINTEXT_MAX as u64) as u32;
        let last_chunk = ((range.end - 1) / CHUNK_PLAINTEXT_MAX as u64) as u32;
        let mut out = Vec::with_capacity((range.end - range.start) as usize);
        for index in first_chunk..=last_chunk {
            let plain = self.open_chunk(space_keys, space_id, cid, index)?;
            let chunk_start = index as u64 * CHUNK_PLAINTEXT_MAX as u64;
            let chunk_end = chunk_start + plain.len() as u64;
            let from = range.start.max(chunk_start) - chunk_start;
            let to = range.end.min(chunk_end) - chunk_start;
            out.extend_from_slice(&plain[from as usize..to as usize]);
        }
        Ok(out)
    }

    /// Open the full plaintext and verify BLAKE3 equals `cid`.
    pub fn get_open(
        &self,
        space_keys: &SpaceKeys,
        space_id: &str,
        cid: &Cid,
    ) -> Result<Vec<u8>, CasError> {
        let meta = self
            .read_meta(cid)?
            .ok_or_else(|| CasError::PeerFetchFailed(cid.clone(), "sealed blob missing".into()))?;
        let bytes = self.get_range_open(space_keys, space_id, cid, 0..meta.len)?;
        let actual = Cid::from_bytes(&bytes);
        if &actual != cid {
            return Err(CasError::IntegrityMismatch {
                expected: cid.clone(),
                actual,
            });
        }
        Ok(bytes)
    }

    /// True when sealed chunks for `cid` exist locally.
    pub fn has_sealed(&self, cid: &Cid) -> bool {
        self.is_sealed(cid)
    }

    /// Plaintext length when meta is present.
    pub fn plaintext_len(&self, cid: &Cid) -> Result<Option<u64>, CasError> {
        Ok(self.read_meta(cid)?.map(|m| m.len))
    }

    /// Number of sealed chunks on disk.
    pub fn chunk_count_for(&self, cid: &Cid) -> Result<Option<u32>, CasError> {
        Ok(self.read_meta(cid)?.map(|m| m.chunks))
    }

    /// Read one sealed chunk's ciphertext (opaque; no read key required).
    pub fn read_sealed_chunk(&self, cid: &Cid, index: u32) -> Result<Option<Vec<u8>>, CasError> {
        let path = self.blob_dir(cid).join(index.to_string());
        match fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(CasError::Io(err)),
        }
    }

    /// Store one opaque sealed chunk (peer / node path; no read key).
    pub fn put_sealed_chunk(
        &self,
        cid: &Cid,
        index: u32,
        sealed: &[u8],
        total_len: Option<u64>,
        total_chunks: Option<u32>,
    ) -> Result<(), CasError> {
        let dir = self.blob_dir(cid);
        fs::create_dir_all(&dir)?;
        atomic_write(&dir.join(index.to_string()), sealed)?;
        if let (Some(len), Some(chunks)) = (total_len, total_chunks) {
            let meta = BlobMeta { len, chunks };
            let meta_bytes = serde_json::to_vec_pretty(&meta).map_err(|err| {
                CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
            })?;
            atomic_write(&dir.join(META_FILE), &meta_bytes)?;
            atomic_write(&dir.join(SEALED_FLAG), b"4901\n")?;
        }
        Ok(())
    }

    /// Sum of sealed ciphertext bytes under this CAS (all spaces share one store).
    pub fn sealed_storage_bytes(&self) -> Result<u64, CasError> {
        let blobs = self.root_dir.join(BLOBS_DIR);
        if !blobs.is_dir() {
            return Ok(0);
        }
        let mut total = 0u64;
        for cid_dir in fs::read_dir(blobs)? {
            let cid_dir = cid_dir?;
            if !cid_dir.file_type()?.is_dir() {
                continue;
            }
            for entry in fs::read_dir(cid_dir.path())? {
                let entry = entry?;
                if !entry.file_type()?.is_file() {
                    continue;
                }
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name == META_FILE || name == SEALED_FLAG {
                    continue;
                }
                total += entry.metadata()?.len();
            }
        }
        Ok(total)
    }

    /// Delete sealed chunks for `cid`. Returns sealed bytes removed.
    pub fn purge_cid(&self, cid: &Cid) -> Result<u64, CasError> {
        let dir = self.blob_dir(cid);
        if !dir.exists() {
            return Ok(0);
        }
        let mut freed = 0u64;
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                freed += entry.metadata()?.len();
            }
            let _ = fs::remove_file(entry.path());
        }
        let _ = fs::remove_dir(&dir);
        Ok(freed)
    }

    /// Scan every sealed chunk file for a UTF-8 marker (tests).
    pub fn sealed_bytes_contain_marker(&self, cid: &Cid, marker: &[u8]) -> Result<bool, CasError> {
        let dir = self.blob_dir(cid);
        if !dir.is_dir() {
            return Ok(false);
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == META_FILE || name == SEALED_FLAG {
                continue;
            }
            let mut file = fs::File::open(entry.path())?;
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)?;
            if buf.windows(marker.len()).any(|w| w == marker) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn open_chunk(
        &self,
        space_keys: &SpaceKeys,
        space_id: &str,
        cid: &Cid,
        index: u32,
    ) -> Result<Vec<u8>, CasError> {
        let sealed = self.read_sealed_chunk(cid, index)?.ok_or_else(|| {
            CasError::PeerFetchFailed(cid.clone(), format!("chunk {index} missing"))
        })?;
        let aad = chunk_aad(space_id, cid, index)?;
        open(&space_keys.read_key, &aad, &sealed).map_err(|err| {
            CasError::PeerFetchFailed(cid.clone(), format!("open chunk {index}: {err}"))
        })
    }

    fn blob_dir(&self, cid: &Cid) -> PathBuf {
        self.root_dir.join(BLOBS_DIR).join(cid.as_str())
    }

    fn is_sealed(&self, cid: &Cid) -> bool {
        self.blob_dir(cid).join(SEALED_FLAG).exists()
    }

    fn read_meta(&self, cid: &Cid) -> Result<Option<BlobMeta>, CasError> {
        let path = self.blob_dir(cid).join(META_FILE);
        match fs::read(&path) {
            Ok(raw) => {
                let meta: BlobMeta = serde_json::from_slice(&raw).map_err(|err| {
                    CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err))
                })?;
                Ok(Some(meta))
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(CasError::Io(err)),
        }
    }

    fn ensure_sidecar(&self) -> Result<(), CasError> {
        let path = self.root_dir.join(SIDECAR_DB);
        let conn = rusqlite::Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS migrations (
                number INTEGER PRIMARY KEY,
                applied_at_ms INTEGER NOT NULL
            );",
        )?;
        Ok(())
    }

    fn migration_applied(&self, number: u32) -> Result<bool, CasError> {
        let path = self.root_dir.join(SIDECAR_DB);
        let conn = rusqlite::Connection::open(path)?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM migrations WHERE number = ?1",
            [number],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    fn record_migration(&self, number: u32) -> Result<(), CasError> {
        let path = self.root_dir.join(SIDECAR_DB);
        let conn = rusqlite::Connection::open(path)?;
        let now = chrono_now_ms();
        conn.execute(
            "INSERT OR IGNORE INTO migrations(number, applied_at_ms) VALUES (?1, ?2)",
            rusqlite::params![number, now],
        )?;
        Ok(())
    }
}

/// Free-function form used by the sprint API sketch.
pub fn put_sealed(
    cas: &Cas,
    space_keys: &SpaceKeys,
    space_id: &str,
    bytes: &[u8],
) -> Result<Cid, CasError> {
    cas.put_sealed(space_keys, space_id, bytes)
}

/// Free-function form used by the sprint API sketch.
pub fn get_range_open(
    cas: &Cas,
    space_keys: &SpaceKeys,
    space_id: &str,
    cid: &Cid,
    range: Range<u64>,
) -> Result<Vec<u8>, CasError> {
    cas.get_range_open(space_keys, space_id, cid, range)
}

pub fn chunk_count(len: u64) -> u32 {
    if len == 0 {
        return 1;
    }
    len.div_ceil(CHUNK_PLAINTEXT_MAX as u64) as u32
}

pub fn chunk_aad(space_id: &str, cid: &Cid, chunk_index: u32) -> Result<Vec<u8>, CasError> {
    let raw = cid_raw_bytes(cid)?;
    let mut aad = Vec::with_capacity(space_id.len() + 32 + 4);
    aad.extend_from_slice(space_id.as_bytes());
    aad.extend_from_slice(&raw);
    aad.extend_from_slice(&chunk_index.to_be_bytes());
    Ok(aad)
}

pub fn cid_raw_bytes(cid: &Cid) -> Result<[u8; 32], CasError> {
    let bytes = hex::decode(cid.as_str())
        .map_err(|err| CasError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, err)))?;
    bytes.try_into().map_err(|_| {
        CasError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "cid must be 32 bytes",
        ))
    })
}

pub fn cid_from_raw(raw: &[u8; 32]) -> Cid {
    Cid::from_hex(hex::encode(raw))
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), CasError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(tmp, path)?;
    Ok(())
}

fn chrono_now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

impl From<rusqlite::Error> for CasError {
    fn from(err: rusqlite::Error) -> Self {
        CasError::Io(std::io::Error::other(err))
    }
}
