//! Offline-access fetch policy for sealed file objects (sprint 49).

use crate::seal::Cas;
use crate::CasError;
use db_core::model::file_object::{FileObjectMeta, FILE_CID_KEY};
use db_core::types::{Blake3Hash, ObjectType, PropertyValue, QueryCapability};
use db_core::VaultManager;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Default automatic download ceiling (5 MiB).
pub const DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES: u64 = 5 * 1024 * 1024;

/// Offline-access policy for missing file bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchPolicy {
    pub auto_download_under_bytes: u64,
    pub pin_ids: BTreeSet<String>,
}

impl Default for FetchPolicy {
    fn default() -> Self {
        Self {
            auto_download_under_bytes: DEFAULT_AUTO_DOWNLOAD_UNDER_BYTES,
            pin_ids: BTreeSet::new(),
        }
    }
}

impl FetchPolicy {
    pub fn should_auto_fetch(&self, object_id: &str, byte_len: u64) -> bool {
        if self.pin_ids.contains(object_id) {
            return true;
        }
        // Cap of 0 means manual-only (sprint-32 Manual); nothing auto-fetches by size.
        if self.auto_download_under_bytes == 0 {
            return false;
        }
        byte_len <= self.auto_download_under_bytes
    }
}

/// Per-space sealed storage usage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub space_id: String,
    pub sealed_bytes: u64,
    pub file_count: u64,
}

/// Report from applying an offline-access policy.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchReport {
    pub would_fetch: Vec<String>,
    pub skipped_large: Vec<String>,
    pub already_local: Vec<String>,
    pub pinned_forced: Vec<String>,
}

/// Decide which missing file objects should download under `policy`.
///
/// Does not perform network I/O; callers feed `would_fetch` into the blob protocol.
pub fn apply_fetch_policy(
    vault: &VaultManager,
    cas: &Cas,
    policy: &FetchPolicy,
) -> Result<FetchReport, CasError> {
    let mut report = FetchReport::default();
    let spaces = vault
        .list_spaces()
        .map_err(|err| CasError::Io(std::io::Error::other(err.to_string())))?;
    let file_types = [
        ObjectType::File,
        ObjectType::Image,
        ObjectType::Video,
        ObjectType::Audio,
        ObjectType::MediaFile,
    ];
    for space in spaces {
        for ty in &file_types {
            let docs = vault
                .query_objects(
                    &space.space_id,
                    Some(ty),
                    &[],
                    Some(&QueryCapability::owner()),
                )
                .map_err(|err| CasError::Io(std::io::Error::other(err.to_string())))?;
            for doc in docs {
                let meta = match FileObjectMeta::from_doc(&doc) {
                    Some(m) => m,
                    None => continue,
                };
                let cid = Blake3Hash::from_hex(&meta.cid);
                if cas.has_sealed(&cid) {
                    report.already_local.push(doc.id.clone());
                    continue;
                }
                let pinned = policy.pin_ids.contains(&doc.id);
                if policy.should_auto_fetch(&doc.id, meta.size) {
                    if pinned {
                        report.pinned_forced.push(doc.id.clone());
                    }
                    report.would_fetch.push(doc.id);
                } else {
                    report.skipped_large.push(doc.id);
                }
            }
        }
    }
    Ok(report)
}

/// Sum sealed chunk sizes attributed to file objects in `space_id`.
///
/// Chunks are shared by CID; each distinct CID referenced by the space is counted once.
pub fn space_storage_usage(
    vault: &VaultManager,
    cas: &Cas,
    space_id: &str,
) -> Result<Usage, CasError> {
    let file_types = [
        ObjectType::File,
        ObjectType::Image,
        ObjectType::Video,
        ObjectType::Audio,
        ObjectType::MediaFile,
    ];
    let mut cids = BTreeSet::new();
    for ty in &file_types {
        let docs = vault
            .query_objects(space_id, Some(ty), &[], Some(&QueryCapability::owner()))
            .map_err(|err| CasError::Io(std::io::Error::other(err.to_string())))?;
        for doc in docs {
            if let Some(cid) = doc
                .public_properties
                .get(FILE_CID_KEY)
                .and_then(|v| match v {
                    PropertyValue::CidAttachment(h) => Some(h.as_str().to_string()),
                    PropertyValue::Text(s) => Some(s.clone()),
                    _ => None,
                })
            {
                cids.insert(cid);
            }
        }
    }
    let mut sealed_bytes = 0u64;
    for cid_hex in &cids {
        let cid = Blake3Hash::from_hex(cid_hex);
        let dir = cas.root_dir().join("blobs").join(cid.as_str());
        if !dir.is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == "meta.json" || name == "sealed.flag" {
                continue;
            }
            sealed_bytes += entry.metadata()?.len();
        }
    }
    Ok(Usage {
        space_id: space_id.to_string(),
        sealed_bytes,
        file_count: cids.len() as u64,
    })
}

/// Map the sprint-32 [`db_sync::FileFetchPolicy`] shape onto [`FetchPolicy`].
pub fn fetch_policy_from_legacy(
    auto_download_under_bytes: u64,
    pin_ids: BTreeSet<String>,
) -> FetchPolicy {
    FetchPolicy {
        auto_download_under_bytes,
        pin_ids,
    }
}
