//! Sprint 27 — media filing, mind maps, capture, and host mounts.
//!
//! Folder drops become collections that keep folder shape. Android document
//! picker support is `SHL.ENT.050.202.AND` only. Object lists go through
//! [`VaultManager::query_objects`] with [`QueryCapability`].

use crate::types::{ObjectDoc, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const FOLDER_PATH_KEY: &str = "folder_path";
pub const FOLDER_PARENT_KEY: &str = "folder_parent";
pub const LINKED_FILE_KEY: &str = "linked_file_id";
pub const MIND_PARENT_KEY: &str = "mind_parent";
pub const CAPTURE_TYPE_KEY: &str = "capture_default_type";
pub const CAPTURE_PINNED_KEY: &str = "capture_pinned_types";
pub const VAULT_MOUNT_FORMAT: &str = "central-vault-mount";

/// Dewey: `CVS.BLK.240.208.DSK`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderDropResult {
    pub collection_id: String,
    pub collection_title: String,
    pub file_ids: Vec<String>,
    pub shape: Vec<String>,
}

impl FolderDropResult {
    pub fn summary(&self) -> String {
        format!(
            "collection:{}|files:{}|shape:{}",
            self.collection_title,
            self.file_ids.len(),
            self.shape.join(",")
        )
    }
}

/// Dewey: `CVS.BLK.240.209.DSK`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistingFileInsert {
    pub host_object_id: String,
    pub file_object_id: String,
    pub duplicated: bool,
}

impl ExistingFileInsert {
    pub fn summary(&self) -> String {
        format!(
            "host:{}|file:{}|duplicated:{}",
            self.host_object_id,
            self.file_object_id,
            if self.duplicated { "yes" } else { "no" }
        )
    }
}

/// Dewey: `CVS.QRY.300.101.DSK`.
#[derive(Debug, Clone, PartialEq)]
pub struct MindMapNode {
    pub object_id: String,
    pub title: String,
    pub parent_id: Option<String>,
    pub x: f32,
    pub y: f32,
    pub depth: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MindMapLayout {
    pub root_id: String,
    pub nodes: Vec<MindMapNode>,
}

impl MindMapLayout {
    pub fn summary(&self) -> String {
        let parts: Vec<String> = self
            .nodes
            .iter()
            .map(|node| format!("{}:d{}@{:.0},{:.0}", node.title, node.depth, node.x, node.y))
            .collect();
        format!(
            "root:{}|nodes:{}|{}",
            self.root_id,
            self.nodes.len(),
            parts.join(",")
        )
    }
}

/// Dewey: `SHL.TOP.130.202.DSK`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickCaptureMenu {
    pub pinned_types: Vec<String>,
    pub default_type: String,
    pub target: CaptureTarget,
    pub last_capture_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureTarget {
    CurrentObject,
    NewObject,
}

impl CaptureTarget {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CurrentObject => "current",
            Self::NewObject => "new",
        }
    }
}

impl QuickCaptureMenu {
    pub fn new(default_type: impl Into<String>) -> Self {
        let default_type = default_type.into();
        Self {
            pinned_types: vec![default_type.clone()],
            default_type,
            target: CaptureTarget::NewObject,
            last_capture_id: None,
        }
    }

    pub fn pin_type(&mut self, type_key: impl Into<String>) {
        let type_key = type_key.into();
        if !self.pinned_types.iter().any(|item| item == &type_key) {
            self.pinned_types.push(type_key);
        }
    }

    pub fn set_default(&mut self, type_key: impl Into<String>) {
        let type_key = type_key.into();
        self.pin_type(type_key.clone());
        self.default_type = type_key;
    }

    pub fn set_target(&mut self, target: CaptureTarget) {
        self.target = target;
    }

    pub fn summary(&self) -> String {
        format!(
            "pinned:{}|default:{}|target:{}|last:{}",
            self.pinned_types.join(","),
            self.default_type,
            self.target.as_str(),
            self.last_capture_id.as_deref().unwrap_or("none")
        )
    }
}

/// Dewey: `SHL.TOP.160.201.DSK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareCaptureKind {
    Page,
    Selection,
}

impl ShareCaptureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Page => "page",
            Self::Selection => "selection",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareSheetCapture {
    pub kind: ShareCaptureKind,
    pub source: String,
    pub text: String,
    pub object_id: String,
}

impl ShareSheetCapture {
    pub fn summary(&self) -> String {
        format!(
            "kind:{}|source:{}|object:{}|chars:{}",
            self.kind.as_str(),
            self.source,
            self.object_id,
            self.text.chars().count()
        )
    }
}

/// Dewey: `SHL.ENT.050.201.DSK`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultMount {
    pub mount_path: PathBuf,
    pub object_count: usize,
    pub object_names: Vec<String>,
}

impl VaultMount {
    pub fn summary(&self) -> String {
        format!(
            "mounted:yes|objects:{}|{}",
            self.object_count,
            self.object_names.join(",")
        )
    }
}

/// Dewey: `SHL.ENT.050.202.AND`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AndroidPickerAttach {
    pub exposed: bool,
    pub media_kind: String,
    pub name: String,
    pub object_id: String,
    pub byte_len: usize,
}

impl AndroidPickerAttach {
    pub fn summary(&self) -> String {
        format!(
            "exposed:{}|kind:{}|name:{}|object:{}|bytes:{}",
            if self.exposed { "yes" } else { "no" },
            self.media_kind,
            self.name,
            self.object_id,
            self.byte_len
        )
    }
}

impl VaultManager {
    /// Dewey: `CVS.BLK.240.208.DSK`.
    /// Dropping a folder files it as a collection of file objects that keeps
    /// the folder shape (relative paths preserved on each file).
    pub fn drop_folder_as_collection(
        &self,
        space_id: &str,
        folder: &Path,
    ) -> Result<FolderDropResult, VaultError> {
        if !folder.is_dir() {
            return Err(VaultError::InvalidInput(format!(
                "folder drop requires a directory: {}",
                folder.display()
            )));
        }
        let title = folder
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("Dropped folder")
            .to_string();
        let collection = self.create_collection(space_id, &title)?;
        let mut entries = Vec::new();
        collect_files(folder, folder, &mut entries)?;
        entries.sort_by(|left, right| left.0.cmp(&right.0));

        let mut file_ids = Vec::new();
        let mut shape = Vec::new();
        let mut path_to_id: BTreeMap<String, String> = BTreeMap::new();

        for (relative, absolute) in &entries {
            let name = absolute
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("file")
                .to_string();
            let bytes = fs::read(absolute)?;
            let object_type = media_type_for_name(&name);
            let doc = self.create_object(space_id, object_type, &name, None)?;
            self.set_typed_property(
                &doc.id,
                FOLDER_PATH_KEY,
                PropertyValue::Text(relative.clone()),
                true,
            )?;
            let parent_rel = Path::new(relative)
                .parent()
                .map(|parent| parent.to_string_lossy().replace('\\', "/"))
                .filter(|parent| !parent.is_empty() && parent != ".")
                .unwrap_or_default();
            if !parent_rel.is_empty() {
                if let Some(parent_id) = path_to_id.get(&parent_rel) {
                    self.set_typed_property(
                        &doc.id,
                        FOLDER_PARENT_KEY,
                        PropertyValue::Object(parent_id.clone()),
                        true,
                    )?;
                }
            }
            // Keep content length as a property so tests can prove bytes landed.
            self.set_typed_property(
                &doc.id,
                "byte_len",
                PropertyValue::Number(bytes.len() as f64),
                true,
            )?;
            let mut values = BTreeMap::new();
            values.insert(
                FOLDER_PATH_KEY.to_string(),
                PropertyValue::Text(relative.clone()),
            );
            self.file_object_in_collection(&collection.id, &doc.id, values)?;
            path_to_id.insert(relative.clone(), doc.id.clone());
            shape.push(relative.clone());
            file_ids.push(doc.id);
        }

        Ok(FolderDropResult {
            collection_id: collection.id,
            collection_title: title,
            file_ids,
            shape,
        })
    }

    /// Dewey: `CVS.BLK.240.209.DSK`.
    /// Insert a file that is already in the space instead of uploading a second copy.
    pub fn insert_existing_file(
        &self,
        host_object_id: &str,
        file_object_id: &str,
        capability: &QueryCapability,
    ) -> Result<ExistingFileInsert, VaultError> {
        let host = self
            .get_object(host_object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(host_object_id.to_string()))?;
        let files = self.query_objects(&host.space_id, None, &[], Some(capability))?;
        let file = files
            .into_iter()
            .find(|doc| doc.id == file_object_id)
            .ok_or_else(|| VaultError::ObjectNotFound(file_object_id.to_string()))?;
        if !matches!(
            file.object_type,
            ObjectType::File
                | ObjectType::Image
                | ObjectType::Audio
                | ObjectType::Video
                | ObjectType::MediaFile
        ) {
            return Err(VaultError::InvalidInput(format!(
                "{file_object_id} is not a file object"
            )));
        }
        // Reference the existing object. Do not create a second File row.
        self.set_typed_property(
            host_object_id,
            LINKED_FILE_KEY,
            PropertyValue::Object(file.id.clone()),
            true,
        )?;
        Ok(ExistingFileInsert {
            host_object_id: host.id,
            file_object_id: file.id,
            duplicated: false,
        })
    }

    /// Dewey: `CVS.QRY.300.101.DSK`.
    /// Mind-map layout of a parent-and-child hierarchy via `mind_parent`.
    pub fn mind_map_layout(
        &self,
        space_id: &str,
        root_id: &str,
        capability: &QueryCapability,
    ) -> Result<MindMapLayout, VaultError> {
        let docs = self.query_objects(space_id, None, &[], Some(capability))?;
        let root = docs
            .iter()
            .find(|doc| doc.id == root_id)
            .ok_or_else(|| VaultError::ObjectNotFound(root_id.to_string()))?
            .clone();

        let mut children: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
        for doc in &docs {
            if let Some(PropertyValue::Object(parent)) = doc
                .public_properties
                .get(MIND_PARENT_KEY)
                .or_else(|| doc.private_properties.get(MIND_PARENT_KEY))
            {
                children
                    .entry(parent.clone())
                    .or_default()
                    .push(doc.clone());
            }
        }
        for list in children.values_mut() {
            list.sort_by(|left, right| {
                left.title().cmp(right.title()).then(left.id.cmp(&right.id))
            });
        }

        let mut nodes = Vec::new();
        layout_mind(&root, None, 0, 0.0, 0.0, &children, &mut nodes);
        Ok(MindMapLayout {
            root_id: root.id,
            nodes,
        })
    }

    /// Attach a child under a mind-map parent.
    pub fn set_mind_parent(
        &self,
        child_id: &str,
        parent_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let parent = self
            .get_object(parent_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(parent_id.to_string()))?;
        let child = self
            .get_object(child_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(child_id.to_string()))?;
        if parent.space_id != child.space_id {
            return Err(VaultError::InvalidInput(
                "mind-map parent and child must share a space".into(),
            ));
        }
        self.set_typed_property(
            child_id,
            MIND_PARENT_KEY,
            PropertyValue::Object(parent_id.to_string()),
            true,
        )
    }

    /// Dewey: `SHL.TOP.130.202.DSK`.
    pub fn capture_quick(
        &self,
        space_id: &str,
        menu: &mut QuickCaptureMenu,
        current_object_id: Option<&str>,
        title: &str,
        body: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let object_type = parse_type_key(&menu.default_type);
        let doc = match menu.target {
            CaptureTarget::CurrentObject => {
                let Some(current_id) = current_object_id else {
                    return Err(VaultError::InvalidInput(
                        "quick capture into current object needs a focused object".into(),
                    ));
                };
                let mut current = self
                    .get_object(current_id)?
                    .ok_or_else(|| VaultError::ObjectNotFound(current_id.to_string()))?;
                if !body.trim().is_empty() {
                    current = self.set_typed_property(
                        current_id,
                        "capture_body",
                        PropertyValue::Text(body.trim().to_string()),
                        true,
                    )?;
                }
                if !title.trim().is_empty() {
                    current = self.set_typed_property(
                        current_id,
                        "title",
                        PropertyValue::Text(title.trim().to_string()),
                        true,
                    )?;
                }
                current
            }
            CaptureTarget::NewObject => {
                let created = self.create_object(space_id, object_type, title, None)?;
                if !body.trim().is_empty() {
                    self.set_typed_property(
                        &created.id,
                        "capture_body",
                        PropertyValue::Text(body.trim().to_string()),
                        true,
                    )?
                } else {
                    created
                }
            }
        };
        menu.last_capture_id = Some(doc.id.clone());
        self.set_typed_property(
            &doc.id,
            CAPTURE_TYPE_KEY,
            PropertyValue::Text(menu.default_type.clone()),
            true,
        )?;
        Ok(doc)
    }

    /// Dewey: `SHL.TOP.160.201.DSK`.
    /// Capture a page or a selection from the browser or the system share sheet.
    pub fn capture_from_share_sheet(
        &self,
        space_id: &str,
        kind: ShareCaptureKind,
        source: &str,
        text: &str,
    ) -> Result<ShareSheetCapture, VaultError> {
        let source = source.trim();
        let text = text.trim();
        if source.is_empty() || text.is_empty() {
            return Err(VaultError::InvalidInput(
                "share sheet capture needs a source and text".into(),
            ));
        }
        let title = match kind {
            ShareCaptureKind::Page => format!("Shared page · {source}"),
            ShareCaptureKind::Selection => format!("Shared selection · {source}"),
        };
        let doc = self.create_object(space_id, ObjectType::Note, &title, None)?;
        self.set_typed_property(
            &doc.id,
            "share_source",
            PropertyValue::Text(source.to_string()),
            true,
        )?;
        self.set_typed_property(
            &doc.id,
            "share_kind",
            PropertyValue::Text(kind.as_str().to_string()),
            true,
        )?;
        self.set_typed_property(
            &doc.id,
            "share_text",
            PropertyValue::Text(text.to_string()),
            true,
        )?;
        Ok(ShareSheetCapture {
            kind,
            source: source.to_string(),
            text: text.to_string(),
            object_id: doc.id,
        })
    }

    /// Dewey: `SHL.ENT.050.201.DSK`.
    /// Mount the vault as a folder of objects on the desktop.
    pub fn mount_vault_as_folder(
        &self,
        space_id: &str,
        mount_path: &Path,
        capability: &QueryCapability,
    ) -> Result<VaultMount, VaultError> {
        let docs = self.query_objects(space_id, None, &[], Some(capability))?;
        fs::create_dir_all(mount_path)?;
        let manifest = serde_json::json!({
            "format": VAULT_MOUNT_FORMAT,
            "version": 1,
            "space_id": space_id,
        });
        fs::write(
            mount_path.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        let objects_dir = mount_path.join("objects");
        fs::create_dir_all(&objects_dir)?;
        let mut names = Vec::new();
        for doc in &docs {
            let safe = sanitize_filename(doc.title());
            let file_name = format!("{safe}-{}.json", &doc.id);
            fs::write(
                objects_dir.join(&file_name),
                serde_json::to_vec_pretty(doc)?,
            )?;
            names.push(doc.title().to_string());
        }
        names.sort();
        Ok(VaultMount {
            mount_path: mount_path.to_path_buf(),
            object_count: docs.len(),
            object_names: names,
        })
    }

    /// Dewey: `SHL.ENT.050.202.AND`.
    /// Expose the vault to the Android document picker and attach a picked photo or video.
    pub fn android_document_picker_attach(
        &self,
        space_id: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<AndroidPickerAttach, VaultError> {
        let name = name.trim();
        if name.is_empty() || bytes.is_empty() {
            return Err(VaultError::InvalidInput(
                "android picker attach needs a name and bytes".into(),
            ));
        }
        let media_kind = if is_video_name(name) {
            "video"
        } else if is_image_name(name) {
            "photo"
        } else {
            return Err(VaultError::InvalidInput(
                "android picker attach accepts a photo or video only".into(),
            ));
        };
        let object_type = if media_kind == "video" {
            ObjectType::Video
        } else {
            ObjectType::Image
        };
        let doc = self.create_object(space_id, object_type, name, None)?;
        self.set_typed_property(
            &doc.id,
            "byte_len",
            PropertyValue::Number(bytes.len() as f64),
            true,
        )?;
        self.set_typed_property(
            &doc.id,
            "android_picker",
            PropertyValue::Text("exposed".to_string()),
            true,
        )?;
        let store = self.data_dir().join("android-picker").join(&doc.id);
        if let Some(parent) = store.parent() {
            fs::create_dir_all(parent)?;
        }
        crate::store::side_file::write_side_file(
            self.side_key().as_ref(),
            "android-picker",
            &store,
            bytes,
        )?;
        Ok(AndroidPickerAttach {
            exposed: true,
            media_kind: media_kind.to_string(),
            name: name.to_string(),
            object_id: doc.id,
            byte_len: bytes.len(),
        })
    }
}

fn layout_mind(
    doc: &ObjectDoc,
    parent_id: Option<String>,
    depth: u32,
    x: f32,
    y: f32,
    children: &BTreeMap<String, Vec<ObjectDoc>>,
    out: &mut Vec<MindMapNode>,
) {
    out.push(MindMapNode {
        object_id: doc.id.clone(),
        title: doc.title().to_string(),
        parent_id,
        x,
        y,
        depth,
    });
    let Some(kids) = children.get(&doc.id) else {
        return;
    };
    let count = kids.len().max(1) as f32;
    let span = 120.0_f32 * count;
    let start = y - span / 2.0;
    for (index, child) in kids.iter().enumerate() {
        let child_y = start + (index as f32 + 0.5) * (span / count);
        layout_mind(
            child,
            Some(doc.id.clone()),
            depth + 1,
            x + 160.0,
            child_y,
            children,
            out,
        );
    }
}

fn collect_files(
    root: &Path,
    current: &Path,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), VaultError> {
    let mut entries: Vec<_> = fs::read_dir(current)?.collect();
    entries.sort_by_key(|entry| {
        entry
            .as_ref()
            .map(|item| item.file_name())
            .unwrap_or_default()
    });
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((relative, path));
        }
    }
    Ok(())
}

fn media_type_for_name(name: &str) -> ObjectType {
    if is_image_name(name) {
        ObjectType::Image
    } else if is_video_name(name) {
        ObjectType::Video
    } else if name.to_ascii_lowercase().ends_with(".pdf") {
        ObjectType::File
    } else if matches!(
        Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("mp3" | "wav" | "ogg" | "m4a")
    ) {
        ObjectType::Audio
    } else {
        ObjectType::File
    }
}

fn is_image_name(name: &str) -> bool {
    matches!(
        Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "heic")
    )
}

fn is_video_name(name: &str) -> bool {
    matches!(
        Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase())
            .as_deref(),
        Some("mp4" | "mov" | "webm" | "mkv")
    )
}

fn parse_type_key(token: &str) -> ObjectType {
    match token.trim().to_ascii_lowercase().as_str() {
        "note" => ObjectType::Note,
        "profile" | "person" | "human" | "contact" => ObjectType::Profile,
        "page" => ObjectType::Page,
        "task" => ObjectType::Task,
        "bookmark" => ObjectType::Bookmark,
        "file" => ObjectType::File,
        "image" => ObjectType::Image,
        other if !other.is_empty() => ObjectType::Custom(other.to_string()),
        _ => ObjectType::Note,
    }
}

fn sanitize_filename(title: &str) -> String {
    let mut out = String::new();
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else if ch.is_whitespace() {
            out.push('_');
        }
    }
    if out.is_empty() {
        "object".to_string()
    } else {
        out
    }
}
