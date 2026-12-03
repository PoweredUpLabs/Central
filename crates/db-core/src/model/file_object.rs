//! File objects pointing at content-addressed bytes (`ENG.VLT.340.204.COR`).
//!
//! Sprint 49: new files are stored as sealed ≤1 MiB chunks under `cas/blobs/<cid>/<index>`.
//! Layout and AAD match `storage-cas::seal` (db-core cannot depend on storage-cas).

use crate::types::{Blake3Hash, ObjectDoc, ObjectType, PropertyValue};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use vault_keys::{open, seal, SpaceKeys};

pub const FILE_CID_KEY: &str = "cid";
pub const FILE_MIME_KEY: &str = "mime";
pub const FILE_SIZE_KEY: &str = "size";
pub const FILE_NAME_KEY: &str = "name";
pub const FILE_WIDTH_KEY: &str = "width";
pub const FILE_HEIGHT_KEY: &str = "height";

/// Must match `storage-cas::CHUNK_PLAINTEXT_MAX`.
const CHUNK_PLAINTEXT_MAX: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileObjectMeta {
    pub cid: String,
    pub mime: String,
    pub size: u64,
    pub name: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl FileObjectMeta {
    pub fn from_doc(doc: &ObjectDoc) -> Option<Self> {
        let cid = prop_text(doc, FILE_CID_KEY)?;
        let mime =
            prop_text(doc, FILE_MIME_KEY).unwrap_or_else(|| "application/octet-stream".into());
        let size = prop_number(doc, FILE_SIZE_KEY).unwrap_or(0.0) as u64;
        let name = prop_text(doc, FILE_NAME_KEY).unwrap_or_else(|| doc.title().to_string());
        let width = prop_number(doc, FILE_WIDTH_KEY).map(|n| n as u32);
        let height = prop_number(doc, FILE_HEIGHT_KEY).map(|n| n as u32);
        Some(Self {
            cid,
            mime,
            size,
            name,
            width,
            height,
        })
    }
}

pub fn object_type_for_mime(mime: &str) -> ObjectType {
    let mime = mime.to_ascii_lowercase();
    if mime.starts_with("image/") {
        ObjectType::Image
    } else if mime.starts_with("video/") {
        ObjectType::Video
    } else if mime.starts_with("audio/") {
        ObjectType::Audio
    } else {
        ObjectType::File
    }
}

pub fn cas_blob_path(data_dir: &Path, cid: &Blake3Hash) -> PathBuf {
    data_dir
        .join("cas")
        .join(cid.shard_prefix())
        .join(cid.as_str())
}

fn sealed_blob_dir(data_dir: &Path, cid: &Blake3Hash) -> PathBuf {
    data_dir.join("cas").join("blobs").join(cid.as_str())
}

fn chunk_aad(
    space_id: &str,
    cid: &Blake3Hash,
    chunk_index: u32,
) -> Result<Vec<u8>, std::io::Error> {
    let raw = hex::decode(cid.as_str())
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    if raw.len() != 32 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "cid must be 32 bytes",
        ));
    }
    let mut aad = Vec::with_capacity(space_id.len() + 32 + 4);
    aad.extend_from_slice(space_id.as_bytes());
    aad.extend_from_slice(&raw);
    aad.extend_from_slice(&chunk_index.to_be_bytes());
    Ok(aad)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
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

/// Put sealed file bytes (sprint 49). CID is BLAKE3 of plaintext.
pub fn put_cas_bytes_sealed(
    data_dir: &Path,
    space_id: &str,
    space_keys: &SpaceKeys,
    bytes: &[u8],
) -> Result<Blake3Hash, std::io::Error> {
    let cid = Blake3Hash::from_bytes(bytes);
    let dir = sealed_blob_dir(data_dir, &cid);
    if dir.join("sealed.flag").exists() {
        return Ok(cid);
    }
    fs::create_dir_all(&dir)?;
    let chunks = if bytes.is_empty() {
        1
    } else {
        bytes.len().div_ceil(CHUNK_PLAINTEXT_MAX)
    };
    for index in 0..chunks as u32 {
        let start = (index as usize) * CHUNK_PLAINTEXT_MAX;
        let end = ((index as usize + 1) * CHUNK_PLAINTEXT_MAX).min(bytes.len());
        let plain = &bytes[start..end];
        let aad = chunk_aad(space_id, &cid, index)?;
        let sealed = seal(&space_keys.read_key, &aad, plain);
        atomic_write(&dir.join(index.to_string()), &sealed)?;
    }
    let meta = serde_json::json!({ "len": bytes.len() as u64, "chunks": chunks as u32 });
    atomic_write(
        &dir.join("meta.json"),
        serde_json::to_vec_pretty(&meta)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?
            .as_slice(),
    )?;
    atomic_write(&dir.join("sealed.flag"), b"4901\n")?;
    Ok(cid)
}

/// Synchronously write bytes into the vault CAS directory. Returns the cid.
///
/// Prefer [`put_cas_bytes_sealed`] for production paths. This plaintext helper remains
/// for migration and older tests.
pub fn put_cas_bytes(data_dir: &Path, bytes: &[u8]) -> Result<Blake3Hash, std::io::Error> {
    let cid = Blake3Hash::from_bytes(bytes);
    let path = cas_blob_path(data_dir, &cid);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if !path.exists() {
        fs::write(&path, bytes)?;
    }
    Ok(cid)
}

/// Open sealed CAS bytes with the space read key, falling back to legacy plaintext.
pub fn get_cas_bytes_open(
    data_dir: &Path,
    space_id: &str,
    space_keys: &SpaceKeys,
    cid: &Blake3Hash,
) -> Result<Option<Vec<u8>>, std::io::Error> {
    let dir = sealed_blob_dir(data_dir, cid);
    if dir.join("sealed.flag").exists() {
        let meta_raw = fs::read(dir.join("meta.json"))?;
        let meta: serde_json::Value = serde_json::from_slice(&meta_raw)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        let len = meta
            .get("len")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "missing len"))?;
        let chunks = meta.get("chunks").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
        let mut out = Vec::with_capacity(len as usize);
        for index in 0..chunks {
            let sealed = fs::read(dir.join(index.to_string()))?;
            let aad = chunk_aad(space_id, cid, index)?;
            let plain = open(&space_keys.read_key, &aad, &sealed).map_err(|err| {
                std::io::Error::new(std::io::ErrorKind::InvalidData, err.to_string())
            })?;
            out.extend_from_slice(&plain);
        }
        return Ok(Some(out));
    }
    get_cas_bytes(data_dir, cid)
}

pub fn get_cas_bytes(data_dir: &Path, cid: &Blake3Hash) -> Result<Option<Vec<u8>>, std::io::Error> {
    let sealed_dir = sealed_blob_dir(data_dir, cid);
    if sealed_dir.join("sealed.flag").exists() {
        // Caller must use get_cas_bytes_open with space keys.
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "sealed cas bytes require space keys; use get_cas_bytes_open",
        ));
    }
    let path = cas_blob_path(data_dir, cid);
    match fs::read(&path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Delete sealed (or legacy) chunks for a cid. Returns sealed/legacy bytes removed.
pub fn purge_cas_cid(data_dir: &Path, cid: &Blake3Hash) -> Result<u64, std::io::Error> {
    let mut freed = 0u64;
    let sealed = sealed_blob_dir(data_dir, cid);
    if sealed.is_dir() {
        for entry in fs::read_dir(&sealed)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                freed += entry.metadata()?.len();
            }
            let _ = fs::remove_file(entry.path());
        }
        let _ = fs::remove_dir(&sealed);
    }
    let legacy = cas_blob_path(data_dir, cid);
    if legacy.is_file() {
        freed += legacy.metadata()?.len();
        let _ = fs::remove_file(legacy);
    }
    Ok(freed)
}

fn prop_text(doc: &ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(|v| match v {
            PropertyValue::Text(s) | PropertyValue::Select(s) | PropertyValue::Relation(s) => {
                Some(s.clone())
            }
            PropertyValue::CidAttachment(h) => Some(h.as_str().to_string()),
            _ => None,
        })
}

fn prop_number(doc: &ObjectDoc, key: &str) -> Option<f64> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
        .and_then(PropertyValue::as_number)
}
