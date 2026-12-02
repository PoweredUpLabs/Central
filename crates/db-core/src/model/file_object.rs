//! File objects pointing at content-addressed bytes (`ENG.VLT.340.204.COR`).

use crate::types::{Blake3Hash, ObjectDoc, ObjectType, PropertyValue};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const FILE_CID_KEY: &str = "cid";
pub const FILE_MIME_KEY: &str = "mime";
pub const FILE_SIZE_KEY: &str = "size";
pub const FILE_NAME_KEY: &str = "name";
pub const FILE_WIDTH_KEY: &str = "width";
pub const FILE_HEIGHT_KEY: &str = "height";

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

/// Synchronously write bytes into the vault CAS directory. Returns the cid.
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

pub fn get_cas_bytes(data_dir: &Path, cid: &Blake3Hash) -> Result<Option<Vec<u8>>, std::io::Error> {
    let path = cas_blob_path(data_dir, cid);
    match fs::read(&path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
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
