//! Sprint 24 — property scope, retained schema values, search exclusion,
//! generic note import, the private read frontier, offline file attach, and
//! link-graph export.
//!
//! Object lists go through [`VaultManager::query_objects`]. Device-only and
//! owner-device values stay out of the replicated object document.

use crate::types::{
    CollectionFiling, ObjectDoc, ObjectType, PropertyScope, PropertyValue, QueryCapability,
};
use crate::vault::{VaultError, VaultManager};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const OWNER_DEVICE_FILE: &str = "owner-device-properties.json";
const THIS_DEVICE_FILE: &str = "this-device-properties.json";
const FRONTIER_FILE: &str = "account-read-frontier.json";
const FILE_INDEX: &str = "object-files.json";
const LOCAL_STORE_MAX: u64 = 8;

/// Dewey: `ENG.VLT.230.206.COR`.
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaValueView {
    pub object_id: String,
    pub type_key: String,
    pub visible: BTreeMap<String, PropertyValue>,
    pub stored: BTreeMap<String, PropertyValue>,
    pub visible_collections: Vec<CollectionFiling>,
    pub stored_collections: Vec<CollectionFiling>,
}

/// Dewey: `ENG.VLT.260.203.COR`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportFailure {
    pub source: String,
    pub row: Option<u32>,
    pub reason: String,
}

/// Dewey: `ENG.VLT.260.203.COR`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportReport {
    pub created_ids: Vec<String>,
    pub failures: Vec<ImportFailure>,
}

/// Markdown, HTML, plain text, CSV, or a folder of those notes.
#[derive(Debug, Clone)]
pub enum ImportSource {
    Markdown { filename: String, text: String },
    Html { filename: String, text: String },
    PlainText { filename: String, text: String },
    Csv { filename: String, text: String },
    Folder(PathBuf),
}

/// Dewey: `ENG.VLT.260.404.COR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrontierAuthor {
    Owner,
    AgentOnBehalf,
}

impl FrontierAuthor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::AgentOnBehalf => "agent_on_behalf",
        }
    }
}

/// One account change on the private read frontier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrontierChange {
    pub seq: u64,
    pub object_id: String,
    pub author: FrontierAuthor,
    pub summary: String,
    pub read: bool,
}

/// Account read frontier. Members receive an empty view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateReadFrontier {
    pub account_id: String,
    pub visible_to_members: bool,
    pub changes: Vec<FrontierChange>,
}

/// How an offline attach arrived. Dewey: `CVS.BLK.240.204.DSK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectFileSource {
    Drag,
    Paste,
}

impl ObjectFileSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Drag => "drag",
            Self::Paste => "paste",
        }
    }
}

/// Backup census for one attached file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectFileStatus {
    Stored,
    Sending,
    StorageLimited,
}

impl ObjectFileStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stored => "stored",
            Self::Sending => "sending",
            Self::StorageLimited => "storage-limited",
        }
    }
}

/// A file on the open object. Dewey: `CVS.BLK.240.101.DSK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectFileEntry {
    pub file_id: String,
    pub object_id: String,
    pub name: String,
    pub status: ObjectFileStatus,
    pub byte_len: u64,
    pub source: ObjectFileSource,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct ScopedValueFile {
    values: BTreeMap<String, BTreeMap<String, PropertyValue>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct FrontierFile {
    account_id: String,
    next_seq: u64,
    changes: Vec<FrontierChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StagedAttach {
    source: ObjectFileSource,
    name: String,
    bytes: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FileIndex {
    budget_bytes: u64,
    focus_object_id: String,
    staged_budget: Option<u64>,
    last_retry: String,
    files: Vec<ObjectFileEntry>,
    staged: Vec<StagedAttach>,
}

impl Default for FileIndex {
    fn default() -> Self {
        Self {
            budget_bytes: 1 << 30,
            focus_object_id: String::new(),
            staged_budget: None,
            last_retry: "waiting".to_string(),
            files: Vec::new(),
            staged: Vec::new(),
        }
    }
}

/// Applies property scope to a query result. Owner reads merge device sidecars.
/// Members never receive owner-device or this-device values.
pub fn project_scoped_properties(
    vault: &VaultManager,
    capability: &QueryCapability,
    docs: &mut [ObjectDoc],
) -> Result<(), VaultError> {
    if docs.is_empty() {
        return Ok(());
    }
    let owner = matches!(capability, QueryCapability::Owner);
    let mut libraries: BTreeMap<String, BTreeMap<String, PropertyScope>> = BTreeMap::new();
    for doc in docs.iter_mut() {
        let scopes = libraries.entry(doc.space_id.clone()).or_insert_with(|| {
            vault
                .list_library_properties(&doc.space_id, true)
                .map(|rows| rows.into_iter().map(|row| (row.key, row.scope)).collect())
                .unwrap_or_default()
        });
        let restricted: Vec<String> = doc
            .public_properties
            .keys()
            .chain(doc.private_properties.keys())
            .filter(|key| {
                matches!(
                    scopes.get(key.as_str()),
                    Some(PropertyScope::OwnerDevices | PropertyScope::ThisDevice)
                )
            })
            .cloned()
            .collect();
        for key in restricted {
            doc.public_properties.remove(&key);
            doc.private_properties.remove(&key);
        }
        if owner {
            merge_sidecar(
                vault,
                &doc.id,
                OWNER_DEVICE_FILE,
                &mut doc.private_properties,
            );
            merge_sidecar(
                vault,
                &doc.id,
                THIS_DEVICE_FILE,
                &mut doc.private_properties,
            );
        }
    }
    Ok(())
}

fn merge_sidecar(
    vault: &VaultManager,
    object_id: &str,
    file_name: &str,
    into: &mut BTreeMap<String, PropertyValue>,
) {
    let file = read_json::<ScopedValueFile>(&vault.data_dir().join(file_name)).unwrap_or_default();
    if let Some(values) = file.values.get(object_id) {
        for (key, value) in values {
            into.insert(key.clone(), value.clone());
        }
    }
}

impl VaultManager {
    /// Dewey: `ENG.VLT.230.205.COR`. Writes a value into the scope chosen at creation.
    pub fn assign_scoped_property_value(
        &self,
        object_id: &str,
        property_key: &str,
        value: PropertyValue,
    ) -> Result<(), VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let record = self
            .library_property(&doc.space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        match record.scope {
            PropertyScope::Space => {
                self.set_property_value(object_id, property_key, value, true)?;
            }
            PropertyScope::OwnerDevices => {
                self.clear_replicated_property(object_id, property_key)?;
                write_scoped_value(self, OWNER_DEVICE_FILE, object_id, property_key, value)?;
            }
            PropertyScope::ThisDevice => {
                self.clear_replicated_property(object_id, property_key)?;
                write_scoped_value(self, THIS_DEVICE_FILE, object_id, property_key, value)?;
            }
        }
        Ok(())
    }

    /// Copies the owner vault for another device of the same account.
    /// This-device property values stay behind.
    pub fn copy_owner_device_vault(&self, dest: &Path) -> Result<(), VaultError> {
        fs::create_dir_all(dest)?;
        let dest_db = dest.join("vault.sqlite");
        if dest_db.exists() {
            fs::remove_file(&dest_db)?;
        }
        let escaped = dest_db.to_string_lossy().replace('\'', "''");
        self.indexer
            .connection()
            .execute_batch(&format!("VACUUM INTO '{escaped}';"))
            .map_err(|err| VaultError::Indexer(crate::indexer::IndexerError::Sqlite(err)))?;
        let identity = self.data_dir().join("master_identity.json");
        if identity.exists() {
            fs::copy(&identity, dest.join("master_identity.json"))?;
        }
        // Sibling sealed secret store holds the phrase / device keys needed to open
        // sealed change payloads on another owner device.
        let src_secrets = crate::store::account::default_secrets_path(self.data_dir());
        let dest_secrets = crate::store::account::default_secrets_path(dest);
        if src_secrets.is_file() {
            fs::copy(&src_secrets, &dest_secrets)?;
        } else if src_secrets.is_dir() {
            copy_dir_files(&src_secrets, &dest_secrets)?;
        }
        copy_if_exists(
            &self.data_dir().join(OWNER_DEVICE_FILE),
            &dest.join(OWNER_DEVICE_FILE),
        )?;
        copy_if_exists(
            &self.data_dir().join(FRONTIER_FILE),
            &dest.join(FRONTIER_FILE),
        )?;
        let automerge = self.data_dir().join("automerge");
        if automerge.is_dir() {
            copy_dir_files(&automerge, &dest.join("automerge"))?;
        }
        Ok(())
    }

    /// Dewey: `ENG.VLT.230.208.COR`.
    pub fn set_property_search_excluded(
        &self,
        space_id: &str,
        property_key: &str,
        excluded: bool,
    ) -> Result<(), VaultError> {
        let doc = self
            .property_object_by_key(space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        self.apply_local(&doc.id, |managed| {
            managed.set_property(false, "search_excluded", PropertyValue::Boolean(excluded))?;
            Ok(())
        })?;
        Ok(())
    }

    /// Search hits come from [`Self::query_objects`]. Omitted properties are not hay.
    pub fn search_objects(
        &self,
        space_id: &str,
        needle: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let needle = needle.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let Some(capability) = capability else {
            return Ok(Vec::new());
        };
        let omitted = self.search_excluded_keys(space_id)?;
        let docs = self.query_objects(space_id, None, &[], Some(capability))?;
        Ok(docs
            .into_iter()
            .filter(|doc| {
                search_haystack(doc, &omitted)
                    .to_lowercase()
                    .contains(&needle)
            })
            .collect())
    }

    fn search_excluded_keys(&self, space_id: &str) -> Result<BTreeSet<String>, VaultError> {
        let rows = self.list_library_properties(space_id, true)?;
        Ok(rows
            .into_iter()
            .filter(|row| row.search_excluded)
            .map(|row| row.key)
            .collect())
    }

    /// Dewey: `ENG.VLT.230.206.COR`.
    pub fn schema_value_view(&self, object_id: &str) -> Result<SchemaValueView, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let layout = self
            .indexer
            .get_type_layout(&doc.space_id, &doc.object_type)?;
        let mut allowed = BTreeSet::new();
        allowed.insert("title".to_string());
        if let Some(layout) = layout {
            allowed.extend(layout.header_properties);
            allowed.extend(layout.panel_properties);
        }
        let mut stored = BTreeMap::new();
        for (key, value) in doc
            .public_properties
            .iter()
            .chain(doc.private_properties.iter())
        {
            stored.insert(key.clone(), value.clone());
        }
        let visible = stored
            .iter()
            .filter(|(key, _)| allowed.contains(key.as_str()))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        let stored_collections = self.filings_for_object(object_id)?;
        let binned = binned_ids(self, &doc.space_id)?;
        let visible_collections = stored_collections
            .iter()
            .filter(|filing| !binned.contains(&filing.collection_id))
            .cloned()
            .collect();
        Ok(SchemaValueView {
            object_id: doc.id,
            type_key: doc.object_type.canonical_name().to_string(),
            visible,
            stored,
            visible_collections,
            stored_collections,
        })
    }

    /// Changes type and keeps every stored value.
    pub fn change_type_retain_values(
        &self,
        object_id: &str,
        new_type: ObjectType,
    ) -> Result<SchemaValueView, VaultError> {
        self.change_object_type(object_id, new_type)?;
        self.schema_value_view(object_id)
    }

    /// Removes a collection from the Space without deleting filed values.
    pub fn remove_collection_retain_values(&self, collection_id: &str) -> Result<(), VaultError> {
        let doc = self
            .get_object(collection_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(collection_id.to_string()))?;
        if doc.object_type != ObjectType::Collection {
            return Err(VaultError::ObjectNotFound(format!(
                "{collection_id} is not a collection"
            )));
        }
        self.move_object_to_bin(collection_id)?;
        Ok(())
    }

    /// Brings a removed collection back so its filed values show again.
    pub fn restore_collection_schema(&self, collection_id: &str) -> Result<(), VaultError> {
        self.restore_object_from_bin(collection_id)?;
        Ok(())
    }

    /// Dewey: `ENG.VLT.260.203.COR`.
    pub fn import_notes(
        &self,
        space_id: &str,
        source: &ImportSource,
    ) -> Result<ImportReport, VaultError> {
        let mut created_ids = Vec::new();
        let mut failures = Vec::new();
        import_source(self, space_id, source, &mut created_ids, &mut failures)?;
        failures.sort_by(|left, right| {
            left.source
                .cmp(&right.source)
                .then(left.row.cmp(&right.row))
                .then(left.reason.cmp(&right.reason))
        });
        Ok(ImportReport {
            created_ids,
            failures,
        })
    }

    /// Dewey: `ENG.VLT.260.404.COR`. The owner's own edit starts read.
    pub fn record_owner_edit(
        &self,
        object_id: &str,
        summary: &str,
    ) -> Result<FrontierChange, VaultError> {
        self.push_frontier_change(object_id, FrontierAuthor::Owner, summary, true)
    }

    /// Work an agent writes on the owner's behalf starts unread.
    pub fn record_agent_write_on_behalf(
        &self,
        object_id: &str,
        summary: &str,
    ) -> Result<FrontierChange, VaultError> {
        self.push_frontier_change(object_id, FrontierAuthor::AgentOnBehalf, summary, false)
    }

    /// Members receive an empty frontier. The owner's devices share the file.
    pub fn private_read_frontier(
        &self,
        capability: &QueryCapability,
    ) -> Result<PrivateReadFrontier, VaultError> {
        if !matches!(capability, QueryCapability::Owner) {
            return Ok(PrivateReadFrontier {
                account_id: String::new(),
                visible_to_members: false,
                changes: Vec::new(),
            });
        }
        let file = self.frontier_file()?;
        Ok(PrivateReadFrontier {
            account_id: file.account_id,
            visible_to_members: false,
            changes: file.changes,
        })
    }

    pub fn unread_frontier(
        &self,
        capability: &QueryCapability,
    ) -> Result<Vec<FrontierChange>, VaultError> {
        let frontier = self.private_read_frontier(capability)?;
        Ok(frontier
            .changes
            .into_iter()
            .filter(|change| !change.read)
            .collect())
    }

    fn push_frontier_change(
        &self,
        object_id: &str,
        author: FrontierAuthor,
        summary: &str,
        read: bool,
    ) -> Result<FrontierChange, VaultError> {
        let _ = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let mut file = self.frontier_file()?;
        if file.account_id.is_empty() {
            file.account_id = self.public_key_hex().to_string();
        }
        file.next_seq = file.next_seq.saturating_add(1);
        let change = FrontierChange {
            seq: file.next_seq,
            object_id: object_id.to_string(),
            author,
            summary: summary.trim().to_string(),
            read,
        };
        file.changes.push(change.clone());
        write_json(&self.data_dir().join(FRONTIER_FILE), &file)?;
        Ok(change)
    }

    fn frontier_file(&self) -> Result<FrontierFile, VaultError> {
        read_json(&self.data_dir().join(FRONTIER_FILE))
    }

    pub fn focus_open_object(&self, object_id: &str) -> Result<(), VaultError> {
        let _ = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let mut index = self.file_index()?;
        index.focus_object_id = object_id.to_string();
        self.write_file_index(&index)
    }

    pub fn focused_object_id(&self) -> Result<String, VaultError> {
        Ok(self.file_index()?.focus_object_id)
    }

    pub fn set_file_storage_budget(&self, limit_bytes: u64) -> Result<(), VaultError> {
        let mut index = self.file_index()?;
        index.budget_bytes = limit_bytes;
        self.write_file_index(&index)
    }

    pub fn stage_storage_budget(&self, limit_bytes: u64) -> Result<(), VaultError> {
        let mut index = self.file_index()?;
        index.staged_budget = Some(limit_bytes);
        self.write_file_index(&index)
    }

    pub fn apply_staged_storage_budget(&self) -> Result<u64, VaultError> {
        let mut index = self.file_index()?;
        let Some(limit) = index.staged_budget.take() else {
            return Ok(index.budget_bytes);
        };
        index.budget_bytes = limit;
        self.write_file_index(&index)?;
        Ok(limit)
    }

    pub fn stage_offline_attach(
        &self,
        source: ObjectFileSource,
        name: &str,
        bytes: &[u8],
    ) -> Result<(), VaultError> {
        let mut index = self.file_index()?;
        index.staged.push(StagedAttach {
            source,
            name: name.to_string(),
            bytes: bytes.to_vec(),
        });
        self.write_file_index(&index)
    }

    /// Pops the next staged drag or paste onto the open object.
    pub fn take_staged_attach(
        &self,
        source: ObjectFileSource,
    ) -> Result<ObjectFileEntry, VaultError> {
        let index = self.file_index()?;
        let object_id = index.focus_object_id.clone();
        if object_id.is_empty() {
            return Err(VaultError::ObjectNotFound("open object".into()));
        }
        let mut index = index;
        let Some(position) = index.staged.iter().position(|item| item.source == source) else {
            return Err(VaultError::InvalidInput("no staged file".into()));
        };
        let staged = index.staged.remove(position);
        self.write_file_index(&index)?;
        self.attach_offline_file(&object_id, &staged.name, &staged.bytes, staged.source)
    }

    /// Dewey: `CVS.BLK.240.204.DSK`. Bytes land on this device with no network.
    pub fn attach_offline_file(
        &self,
        object_id: &str,
        name: &str,
        bytes: &[u8],
        source: ObjectFileSource,
    ) -> Result<ObjectFileEntry, VaultError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(VaultError::InvalidInput("file name is empty".into()));
        }
        let _ = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let mut index = self.file_index()?;
        let used = used_bytes(&index, object_id);
        let remaining = index.budget_bytes.saturating_sub(used);
        let len = bytes.len() as u64;
        let status = classify_file(len, remaining);
        let file_id = format!("file-{}", uuid::Uuid::new_v4());
        match status {
            ObjectFileStatus::StorageLimited => {
                let path = self.data_dir().join("object-file-retry").join(&file_id);
                write_bytes(&path, bytes)?;
            }
            ObjectFileStatus::Stored | ObjectFileStatus::Sending => {
                let path = self.data_dir().join("object-file-bytes").join(&file_id);
                write_bytes(&path, bytes)?;
            }
        }
        let entry = ObjectFileEntry {
            file_id,
            object_id: object_id.to_string(),
            name: name.to_string(),
            status,
            byte_len: len,
            source,
        };
        index.files.push(entry.clone());
        self.write_file_index(&index)?;
        Ok(entry)
    }

    /// Retries storage-limited files on the open object once the budget allows.
    pub fn retry_focused_limited(&self) -> Result<Vec<ObjectFileEntry>, VaultError> {
        let mut index = self.file_index()?;
        let object_id = index.focus_object_id.clone();
        let mut retried = Vec::new();
        let ids: Vec<String> = index
            .files
            .iter()
            .filter(|file| {
                file.object_id == object_id && file.status == ObjectFileStatus::StorageLimited
            })
            .map(|file| file.file_id.clone())
            .collect();
        if ids.is_empty() {
            index.last_retry = "none".to_string();
            self.write_file_index(&index)?;
            return Ok(retried);
        }
        for file_id in ids {
            let used = used_bytes(&index, &object_id);
            let remaining = index.budget_bytes.saturating_sub(used);
            let Some(position) = index.files.iter().position(|file| file.file_id == file_id) else {
                continue;
            };
            let len = index.files[position].byte_len;
            if len > remaining {
                index.last_retry = ObjectFileStatus::StorageLimited.as_str().to_string();
                continue;
            }
            let next = classify_file(len, remaining);
            let stored_id = index.files[position].file_id.clone();
            let from = self.data_dir().join("object-file-retry").join(&stored_id);
            let to = self.data_dir().join("object-file-bytes").join(&stored_id);
            if from.exists() {
                if let Some(parent) = to.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::rename(&from, &to)?;
            }
            index.files[position].status = next;
            index.last_retry = next.as_str().to_string();
            retried.push(index.files[position].clone());
        }
        self.write_file_index(&index)?;
        Ok(retried)
    }

    pub fn list_object_files(&self, object_id: &str) -> Result<Vec<ObjectFileEntry>, VaultError> {
        let mut files: Vec<_> = self
            .file_index()?
            .files
            .into_iter()
            .filter(|file| file.object_id == object_id)
            .collect();
        files.sort_by(|left, right| {
            left.name
                .cmp(&right.name)
                .then(left.file_id.cmp(&right.file_id))
        });
        Ok(files)
    }

    pub fn focused_file_list_label(&self) -> Result<String, VaultError> {
        let index = self.file_index()?;
        let files = self.list_object_files(&index.focus_object_id)?;
        Ok(format_file_list(&files))
    }

    pub fn focused_attach_label(&self) -> Result<String, VaultError> {
        let index = self.file_index()?;
        let files = self.list_object_files(&index.focus_object_id)?;
        Ok(format_attach_label(&files, &index.last_retry))
    }

    /// Dewey: `CVS.QRY.270.201.DSK`. The graph is read through [`Self::link_graph`].
    pub fn export_link_graph_label(
        &self,
        space_id: &str,
        capability: Option<&QueryCapability>,
    ) -> Result<String, VaultError> {
        let graph = self.link_graph(space_id, capability)?;
        let edges: Vec<String> = graph
            .edges
            .iter()
            .map(|edge| format!("{} -> {}", edge.source_title, edge.target_title))
            .collect();
        if edges.is_empty() {
            Ok(format!("nodes:{}|edges:0", graph.nodes.len()))
        } else {
            Ok(format!(
                "nodes:{}|edges:{}|{}",
                graph.nodes.len(),
                edges.len(),
                edges.join(";")
            ))
        }
    }

    fn clear_replicated_property(
        &self,
        object_id: &str,
        property_key: &str,
    ) -> Result<(), VaultError> {
        let mut doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let removed = doc.public_properties.remove(property_key).is_some()
            || doc.private_properties.remove(property_key).is_some();
        if removed {
            self.sign_and_persist_doc(&mut doc)?;
        }
        Ok(())
    }

    fn file_index(&self) -> Result<FileIndex, VaultError> {
        read_json(&self.data_dir().join(FILE_INDEX))
    }

    fn write_file_index(&self, index: &FileIndex) -> Result<(), VaultError> {
        write_json(&self.data_dir().join(FILE_INDEX), index)
    }
}

pub fn format_file_list(files: &[ObjectFileEntry]) -> String {
    let mut rows: Vec<String> = files
        .iter()
        .map(|file| format!("{}:{}", file.name, file.status.as_str()))
        .collect();
    rows.sort();
    if rows.is_empty() {
        "count:0".to_string()
    } else {
        format!("count:{}|{}", files.len(), rows.join(","))
    }
}

pub fn format_attach_label(files: &[ObjectFileEntry], retry: &str) -> String {
    let stored = files
        .iter()
        .filter(|file| file.status == ObjectFileStatus::Stored)
        .count();
    let sending = files
        .iter()
        .filter(|file| file.status == ObjectFileStatus::Sending)
        .count();
    let limited = files
        .iter()
        .filter(|file| file.status == ObjectFileStatus::StorageLimited)
        .count();
    let mut detail: Vec<String> = files
        .iter()
        .map(|file| {
            format!(
                "{}:{}:{}",
                file.name,
                file.status.as_str(),
                file.source.as_str()
            )
        })
        .collect();
    detail.sort();
    let tail = if detail.is_empty() {
        String::new()
    } else {
        format!("|{}", detail.join(","))
    };
    format!("offline|stored:{stored}|sending:{sending}|limited:{limited}|retry:{retry}{tail}")
}

fn classify_file(len: u64, remaining: u64) -> ObjectFileStatus {
    if len > remaining {
        ObjectFileStatus::StorageLimited
    } else if len <= LOCAL_STORE_MAX {
        ObjectFileStatus::Stored
    } else {
        ObjectFileStatus::Sending
    }
}

fn used_bytes(index: &FileIndex, object_id: &str) -> u64 {
    index
        .files
        .iter()
        .filter(|file| {
            file.object_id == object_id
                && matches!(
                    file.status,
                    ObjectFileStatus::Stored | ObjectFileStatus::Sending
                )
        })
        .map(|file| file.byte_len)
        .sum()
}

fn write_scoped_value(
    vault: &VaultManager,
    file_name: &str,
    object_id: &str,
    property_key: &str,
    value: PropertyValue,
) -> Result<(), VaultError> {
    let path = vault.data_dir().join(file_name);
    let mut file = read_json::<ScopedValueFile>(&path)?;
    file.values
        .entry(object_id.to_string())
        .or_default()
        .insert(property_key.to_string(), value);
    write_json(&path, &file)
}

fn binned_ids(vault: &VaultManager, space_id: &str) -> Result<BTreeSet<String>, VaultError> {
    Ok(vault
        .list_bin_items(space_id)?
        .into_iter()
        .map(|entry| entry.object_id)
        .collect())
}

fn import_source(
    vault: &VaultManager,
    space_id: &str,
    source: &ImportSource,
    created_ids: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    match source {
        ImportSource::Markdown { filename, text } => {
            import_markdown(vault, space_id, filename, text, created_ids, failures)?;
        }
        ImportSource::Html { filename, text } => {
            import_html(vault, space_id, filename, text, created_ids, failures)?;
        }
        ImportSource::PlainText { filename, text } => {
            import_plain(vault, space_id, filename, text, created_ids, failures)?;
        }
        ImportSource::Csv { filename, text } => {
            import_csv(vault, space_id, filename, text, created_ids, failures)?;
        }
        ImportSource::Folder(path) => {
            import_folder(vault, space_id, path, created_ids, failures)?;
        }
    }
    Ok(())
}

fn import_folder(
    vault: &VaultManager,
    space_id: &str,
    path: &Path,
    created_ids: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    if !path.is_dir() {
        failures.push(ImportFailure {
            source: path.display().to_string(),
            row: None,
            reason: "folder is missing".to_string(),
        });
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(path)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            import_folder(vault, space_id, &entry.path(), created_ids, failures)?;
            continue;
        }
        let filename = entry.file_name().to_string_lossy().to_string();
        let text = fs::read_to_string(entry.path()).unwrap_or_default();
        let source = match extension_kind(&filename) {
            Some(kind) => kind(filename, text),
            None => {
                failures.push(ImportFailure {
                    source: filename,
                    row: None,
                    reason: "unsupported note file".to_string(),
                });
                continue;
            }
        };
        import_source(vault, space_id, &source, created_ids, failures)?;
    }
    Ok(())
}

fn extension_kind(filename: &str) -> Option<fn(String, String) -> ImportSource> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".md") || lower.ends_with(".markdown") {
        Some(|filename, text| ImportSource::Markdown { filename, text })
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        Some(|filename, text| ImportSource::Html { filename, text })
    } else if lower.ends_with(".txt") {
        Some(|filename, text| ImportSource::PlainText { filename, text })
    } else if lower.ends_with(".csv") {
        Some(|filename, text| ImportSource::Csv { filename, text })
    } else {
        None
    }
}

fn import_markdown(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    created_ids: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    if text.trim().is_empty() {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "empty note".to_string(),
        });
        return Ok(());
    }
    let title = markdown_title(text).unwrap_or_else(|| file_stem(filename));
    create_note(vault, space_id, &title, text.trim(), &[], created_ids)
}

fn import_html(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    created_ids: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    let title = html_title(text).unwrap_or_else(|| file_stem(filename));
    let body = html_to_text(text);
    if body.trim().is_empty() {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "empty note".to_string(),
        });
        return Ok(());
    }
    create_note(vault, space_id, &title, body.trim(), &[], created_ids)
}

fn import_plain(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    created_ids: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    if text.trim().is_empty() {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "empty note".to_string(),
        });
        return Ok(());
    }
    let title = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_string())
        .unwrap_or_else(|| file_stem(filename));
    create_note(vault, space_id, &title, text.trim(), &[], created_ids)
}

fn import_csv(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    created_ids: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    let mut lines = text.lines().enumerate();
    let Some((header_index, header_line)) = lines.next() else {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "missing header".to_string(),
        });
        return Ok(());
    };
    let header = match parse_csv_line(header_line) {
        Ok(columns) => columns,
        Err(()) => {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(header_index as u32 + 1),
                reason: "broken header".to_string(),
            });
            return Ok(());
        }
    };
    let title_at = header.iter().position(|column| {
        let name = column.trim().to_ascii_lowercase();
        name == "title" || name == "name"
    });
    let Some(title_at) = title_at else {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: Some(1),
            reason: "missing title column".to_string(),
        });
        return Ok(());
    };
    let body_at = header
        .iter()
        .position(|column| column.trim().eq_ignore_ascii_case("body"));
    for (index, line) in lines {
        let row_number = index as u32 + 1;
        if line.trim().is_empty() {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(row_number),
                reason: "empty row".to_string(),
            });
            continue;
        }
        let columns = match parse_csv_line(line) {
            Ok(columns) => columns,
            Err(()) => {
                failures.push(ImportFailure {
                    source: filename.to_string(),
                    row: Some(row_number),
                    reason: "broken row".to_string(),
                });
                continue;
            }
        };
        if columns.len() != header.len() {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(row_number),
                reason: "wrong column count".to_string(),
            });
            continue;
        }
        let title = columns[title_at].trim();
        if title.is_empty() {
            failures.push(ImportFailure {
                source: filename.to_string(),
                row: Some(row_number),
                reason: "missing title".to_string(),
            });
            continue;
        }
        let body = body_at
            .and_then(|slot| columns.get(slot))
            .map(|value| value.trim())
            .unwrap_or("");
        let mut extras = Vec::new();
        for (slot, column) in header.iter().enumerate() {
            if slot == title_at || Some(slot) == body_at {
                continue;
            }
            let key = crate::vault::slug_property_key(column);
            if key.is_empty() {
                continue;
            }
            extras.push((key, columns[slot].trim().to_string()));
        }
        create_note(vault, space_id, title, body, &extras, created_ids)?;
    }
    Ok(())
}

fn create_note(
    vault: &VaultManager,
    space_id: &str,
    title: &str,
    body: &str,
    extras: &[(String, String)],
    created_ids: &mut Vec<String>,
) -> Result<(), VaultError> {
    let doc = vault.create_object(space_id, ObjectType::Note, title, None)?;
    vault.set_property_value(&doc.id, "body", PropertyValue::Text(body.to_string()), true)?;
    for (key, value) in extras {
        vault.set_property_value(&doc.id, key, PropertyValue::Text(value.clone()), true)?;
    }
    created_ids.push(doc.id);
    Ok(())
}

fn markdown_title(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let trimmed = line.trim();
        trimmed
            .strip_prefix("# ")
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .map(str::to_string)
    })
}

fn html_title(text: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let start = lower.find("<title>")?;
    let end = lower[start + 7..].find("</title>")? + start + 7;
    let raw = &text[start + 7..end];
    let title = decode_entities(&strip_tags(raw));
    let title = title.trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}

fn html_to_text(text: &str) -> String {
    let without_blocks = strip_block(text, "script");
    let without_blocks = strip_block(&without_blocks, "style");
    let stripped = strip_tags(&without_blocks);
    decode_entities(&stripped)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strip_block(text: &str, tag: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(rel) = lower[cursor..].find(&open) {
        let start = cursor + rel;
        out.push_str(&text[cursor..start]);
        if let Some(end_rel) = lower[start..].find(&close) {
            cursor = start + end_rel + close.len();
        } else {
            cursor = text.len();
        }
    }
    out.push_str(&text[cursor..]);
    out
}

fn strip_tags(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for ch in text.chars() {
        if ch == '<' {
            inside = true;
            out.push(' ');
        } else if ch == '>' {
            inside = false;
        } else if !inside {
            out.push(ch);
        }
    }
    out
}

fn decode_entities(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&nbsp;", " ")
}

fn file_stem(filename: &str) -> String {
    Path::new(filename)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "Untitled".to_string())
}

fn parse_csv_line(line: &str) -> Result<Vec<String>, ()> {
    let mut columns = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    quoted = false;
                }
            } else {
                current.push(ch);
            }
        } else if ch == '"' && current.is_empty() {
            quoted = true;
        } else if ch == ',' {
            columns.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    if quoted {
        return Err(());
    }
    columns.push(current);
    Ok(columns)
}

fn search_haystack(doc: &ObjectDoc, omitted: &BTreeSet<String>) -> String {
    let mut parts = vec![doc.title().to_string()];
    for (key, value) in doc
        .public_properties
        .iter()
        .chain(doc.private_properties.iter())
    {
        if omitted.contains(key) || key == "title" {
            continue;
        }
        parts.push(property_search_text(value));
    }
    parts.join("\n")
}

fn property_search_text(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => number.to_string(),
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(stamp) => stamp.to_string(),
        PropertyValue::MultiSelect(values) => values.join(" "),
        PropertyValue::Relation(object_id) => object_id.clone(),
        PropertyValue::CidAttachment(hash) => hash.as_str().to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(values) => values
            .iter()
            .map(property_search_text)
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn read_json<T>(path: &Path) -> Result<T, VaultError>
where
    T: DeserializeOwned + Default,
{
    if !path.exists() {
        return Ok(T::default());
    }
    let raw = fs::read_to_string(path)?;
    if raw.trim().is_empty() {
        return Ok(T::default());
    }
    Ok(serde_json::from_str(&raw)?)
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(value)?)?;
    Ok(())
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)?;
    Ok(())
}

fn copy_if_exists(from: &Path, to: &Path) -> Result<(), VaultError> {
    if from.exists() {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(from, to)?;
    }
    Ok(())
}

fn copy_dir_files(from: &Path, to: &Path) -> Result<(), VaultError> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}
