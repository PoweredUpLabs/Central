//! File, image, audio, video, and PDF blocks backed by sealed CAS file objects.
//! Dewey: `CVS.BLK.240.201.DSK`, `CVS.BLK.240.301.DSK`, `CVS.BLK.240.302.DSK`.

use std::path::Path;

use db_core::{FileObjectMeta, ObjectDoc, ObjectType, QueryCapability, VaultError, VaultManager};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaObjectKind {
    File,
    Image,
    Audio,
    Video,
    Pdf,
}

impl MediaObjectKind {
    pub fn token(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Pdf => "pdf",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Image => "Image",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Pdf => "PDF",
        }
    }

    pub fn from_mime(mime: &str) -> Self {
        let mime = mime.to_ascii_lowercase();
        if mime == "application/pdf" || mime.ends_with("/pdf") {
            Self::Pdf
        } else if mime.starts_with("image/") {
            Self::Image
        } else if mime.starts_with("audio/") {
            Self::Audio
        } else if mime.starts_with("video/") {
            Self::Video
        } else {
            Self::File
        }
    }

    pub fn from_object_type(object_type: &ObjectType) -> Self {
        match object_type {
            ObjectType::Image => Self::Image,
            ObjectType::Audio => Self::Audio,
            ObjectType::Video => Self::Video,
            ObjectType::File => Self::File,
            _ => Self::File,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaPresentation {
    Link,
    Embed,
}

impl MediaPresentation {
    pub fn token(self) -> &'static str {
        match self {
            Self::Link => "link",
            Self::Embed => "embed",
        }
    }

    pub fn label(self) -> &'static str {
        self.token()
    }

    pub fn from_as_link(as_link: bool) -> Self {
        if as_link {
            Self::Link
        } else {
            Self::Embed
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewState {
    Empty,
    Working,
    Ready,
    Failed,
}

impl PreviewState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Working => "working",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "empty" => Some(Self::Empty),
            "working" => Some(Self::Working),
            "ready" => Some(Self::Ready),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// Crop rectangle stored on image media block props (normalized 0.0–1.0).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MediaCropRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Default for MediaCropRect {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        }
    }
}

/// Props written onto a `BlockKindV2::Media` block after insert.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaBlockProps {
    pub file_object_id: String,
    pub cid: String,
    pub mime: String,
    pub name: String,
    pub kind: MediaObjectKind,
    pub presentation: MediaPresentation,
    pub caption: String,
    pub crop: MediaCropRect,
    pub preview_state: PreviewState,
    pub size: u64,
}

impl MediaBlockProps {
    pub fn to_prop_pairs(&self) -> Vec<(String, serde_json::Value)> {
        vec![
            (
                "file_object_id".into(),
                serde_json::json!(self.file_object_id),
            ),
            ("cid".into(), serde_json::json!(self.cid)),
            ("mime".into(), serde_json::json!(self.mime)),
            ("name".into(), serde_json::json!(self.name)),
            ("media_kind".into(), serde_json::json!(self.kind.token())),
            (
                "presentation".into(),
                serde_json::json!(self.presentation.token()),
            ),
            (
                "as_link".into(),
                serde_json::json!(self.presentation == MediaPresentation::Link),
            ),
            ("caption".into(), serde_json::json!(self.caption)),
            (
                "crop".into(),
                serde_json::to_value(self.crop).unwrap_or_default(),
            ),
            (
                "preview_state".into(),
                serde_json::json!(self.preview_state.as_str()),
            ),
            ("size".into(), serde_json::json!(self.size)),
        ]
    }

    pub fn summary(&self) -> String {
        format!(
            "{}:{}|cid:{}|file:{}|preview:{}",
            self.kind.token(),
            self.presentation.token(),
            self.cid,
            self.file_object_id,
            self.preview_state.as_str()
        )
    }
}

#[derive(Debug, Error)]
pub enum MediaObjectError {
    #[error("media path is not a file: {0}")]
    NotAFile(String),
    #[error("failed to read media bytes: {0}")]
    Io(String),
    #[error("vault error: {0}")]
    Vault(#[from] VaultError),
    #[error("object {0} is not a file object")]
    NotFileObject(String),
    #[error("file object {0} is missing a CID")]
    MissingCid(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaObjectView {
    pub kind: MediaObjectKind,
    pub title: String,
    pub presentation: MediaPresentation,
    pub file_object_id: String,
    pub cid: String,
}

pub fn mime_from_path(path: &Path) -> String {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png".into(),
        "jpg" | "jpeg" => "image/jpeg".into(),
        "gif" => "image/gif".into(),
        "webp" => "image/webp".into(),
        "svg" => "image/svg+xml".into(),
        "mp3" => "audio/mpeg".into(),
        "wav" => "audio/wav".into(),
        "ogg" => "audio/ogg".into(),
        "mp4" => "video/mp4".into(),
        "webm" => "video/webm".into(),
        "pdf" => "application/pdf".into(),
        "txt" => "text/plain".into(),
        "md" => "text/markdown".into(),
        _ => "application/octet-stream".into(),
    }
}

/// Create a sealed file object from a local path and return media block props.
pub fn insert_media_from_path(
    vault: &VaultManager,
    space_id: &str,
    path: &Path,
    as_link: bool,
) -> Result<(ObjectDoc, MediaBlockProps), MediaObjectError> {
    if !path.is_file() {
        return Err(MediaObjectError::NotAFile(path.display().to_string()));
    }
    let bytes = std::fs::read(path).map_err(|err| MediaObjectError::Io(err.to_string()))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    let mime = mime_from_path(path);
    let doc = vault.create_file_object_from_bytes(space_id, &name, &mime, &bytes)?;
    Ok((doc.clone(), props_from_file_doc(&doc, as_link)?))
}

/// Reuse an existing file object without duplicating CAS bytes.
pub fn insert_existing_file(
    vault: &VaultManager,
    file_object_id: &str,
    as_link: bool,
) -> Result<(ObjectDoc, MediaBlockProps), MediaObjectError> {
    let doc = vault
        .get_object(file_object_id)?
        .ok_or_else(|| MediaObjectError::NotFileObject(file_object_id.to_string()))?;
    match doc.object_type {
        ObjectType::File | ObjectType::Image | ObjectType::Audio | ObjectType::Video => {}
        _ => return Err(MediaObjectError::NotFileObject(file_object_id.to_string())),
    }
    Ok((doc.clone(), props_from_file_doc(&doc, as_link)?))
}

pub fn props_from_file_doc(
    doc: &ObjectDoc,
    as_link: bool,
) -> Result<MediaBlockProps, MediaObjectError> {
    let meta = FileObjectMeta::from_doc(doc)
        .ok_or_else(|| MediaObjectError::MissingCid(doc.id.clone()))?;
    let kind = if meta.mime.to_ascii_lowercase().contains("pdf") {
        MediaObjectKind::Pdf
    } else {
        let mut kind = MediaObjectKind::from_object_type(&doc.object_type);
        if matches!(kind, MediaObjectKind::File) {
            kind = MediaObjectKind::from_mime(&meta.mime);
        }
        kind
    };
    Ok(MediaBlockProps {
        file_object_id: doc.id.clone(),
        cid: meta.cid,
        mime: meta.mime,
        name: meta.name,
        kind,
        presentation: MediaPresentation::from_as_link(as_link),
        caption: String::new(),
        crop: MediaCropRect::default(),
        preview_state: PreviewState::Ready,
        size: meta.size,
    })
}

/// List file-like objects in a space for the insert-existing picker.
pub fn list_space_file_objects(
    vault: &VaultManager,
    space_id: &str,
) -> Result<Vec<MediaObjectView>, MediaObjectError> {
    let docs = vault.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;
    let mut out = Vec::new();
    for doc in docs {
        match doc.object_type {
            ObjectType::File | ObjectType::Image | ObjectType::Audio | ObjectType::Video => {}
            _ => continue,
        }
        let Some(meta) = FileObjectMeta::from_doc(&doc) else {
            continue;
        };
        let kind = if meta.mime.to_ascii_lowercase().contains("pdf") {
            MediaObjectKind::Pdf
        } else {
            MediaObjectKind::from_object_type(&doc.object_type)
        };
        out.push(MediaObjectView {
            kind,
            title: meta.name,
            presentation: MediaPresentation::Embed,
            file_object_id: doc.id,
            cid: meta.cid,
        });
    }
    out.sort_by(|a, b| a.title.cmp(&b.title));
    Ok(out)
}

pub fn presentation_summary(items: &[MediaObjectView]) -> String {
    items
        .iter()
        .map(|item| format!("{}:{}", item.kind.token(), item.presentation.token()))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn toggle_media_presentation(items: &mut [MediaObjectView]) {
    for item in items.iter_mut() {
        item.presentation = match item.presentation {
            MediaPresentation::Link => MediaPresentation::Embed,
            MediaPresentation::Embed => MediaPresentation::Link,
        };
    }
}

pub fn media_body(items: &[MediaObjectView]) -> String {
    let mode = items
        .first()
        .map(|item| item.presentation.label())
        .unwrap_or("link");
    format!("File, Image, Audio, Video, and PDF are shown as a {mode}.")
}

pub fn media_action_label(items: &[MediaObjectView]) -> &'static str {
    match items.first().map(|item| item.presentation) {
        Some(MediaPresentation::Embed) => "Show as link",
        Some(MediaPresentation::Link) | None => "Show as embed",
    }
}

/// Session-panel fixtures. Real page inserts go through sealed CAS helpers above.
pub fn central_media_objects() -> Vec<MediaObjectView> {
    vec![
        MediaObjectView {
            kind: MediaObjectKind::File,
            title: "Field notes.txt".to_string(),
            presentation: MediaPresentation::Link,
            file_object_id: String::new(),
            cid: String::new(),
        },
        MediaObjectView {
            kind: MediaObjectKind::Image,
            title: "Cover.png".to_string(),
            presentation: MediaPresentation::Link,
            file_object_id: String::new(),
            cid: String::new(),
        },
        MediaObjectView {
            kind: MediaObjectKind::Audio,
            title: "Voice memo.wav".to_string(),
            presentation: MediaPresentation::Link,
            file_object_id: String::new(),
            cid: String::new(),
        },
        MediaObjectView {
            kind: MediaObjectKind::Video,
            title: "Walkthrough.mp4".to_string(),
            presentation: MediaPresentation::Link,
            file_object_id: String::new(),
            cid: String::new(),
        },
        MediaObjectView {
            kind: MediaObjectKind::Pdf,
            title: "Spec.pdf".to_string(),
            presentation: MediaPresentation::Link,
            file_object_id: String::new(),
            cid: String::new(),
        },
    ]
}
