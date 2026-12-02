//! Sprint 27 — media tools, canvas, and ink.
//!
//! Extends Sprint 20 file and bookmark objects with caption, crop, annotate,
//! in-place links, freeform canvas, and handwriting. No remote gallery.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::bookmark::{
    fetch_bookmark_preview, BookmarkError, BookmarkPreview, CENTRAL_BOOKMARK_FIXTURE_URL,
};

/// Dewey: `CVS.BLK.240.205.DSK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CropRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl CropRect {
    pub fn label(self) -> String {
        format!("{}x{}@{},{}", self.width, self.height, self.x, self.y)
    }
}

/// Image object tools: caption, crop, clipboard copy, and original download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageTools {
    pub object_id: String,
    pub title: String,
    pub caption: String,
    pub crop: Option<CropRect>,
    pub original: Vec<u8>,
    pub clipboard: Option<Vec<u8>>,
    pub downloaded: Option<Vec<u8>>,
}

impl ImageTools {
    pub fn new(object_id: impl Into<String>, title: impl Into<String>, original: Vec<u8>) -> Self {
        Self {
            object_id: object_id.into(),
            title: title.into(),
            caption: String::new(),
            crop: None,
            original,
            clipboard: None,
            downloaded: None,
        }
    }

    pub fn set_caption(&mut self, caption: impl Into<String>) {
        self.caption = caption.into().trim().to_string();
    }

    pub fn set_crop(&mut self, crop: CropRect) -> Result<(), MediaToolError> {
        if crop.width == 0 || crop.height == 0 {
            return Err(MediaToolError::InvalidCrop);
        }
        self.crop = Some(crop);
        Ok(())
    }

    pub fn copy_to_clipboard(&mut self) {
        self.clipboard = Some(self.original.clone());
    }

    pub fn download_original(&mut self) -> Vec<u8> {
        let bytes = self.original.clone();
        self.downloaded = Some(bytes.clone());
        bytes
    }

    pub fn summary(&self) -> String {
        let crop = self
            .crop
            .map(|rect| rect.label())
            .unwrap_or_else(|| "none".to_string());
        let clip = if self.clipboard.as_ref().is_some_and(|b| b == &self.original) {
            "yes"
        } else {
            "no"
        };
        let download = if self
            .downloaded
            .as_ref()
            .is_some_and(|b| b == &self.original)
        {
            "yes"
        } else {
            "no"
        };
        format!(
            "caption:{}|crop:{}|clipboard:{}|download:{}|bytes:{}",
            self.caption,
            crop,
            clip,
            download,
            self.original.len()
        )
    }
}

/// Dewey: `CVS.BLK.240.206.DSK`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PdfAnnotation {
    pub page: u32,
    pub note: String,
    pub x: f32,
    pub y: f32,
}

/// Open a PDF in the app and annotate it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PdfDocument {
    pub object_id: String,
    pub title: String,
    pub page_count: u32,
    pub open: bool,
    pub annotations: Vec<PdfAnnotation>,
}

impl PdfDocument {
    pub fn open(object_id: impl Into<String>, title: impl Into<String>, page_count: u32) -> Self {
        Self {
            object_id: object_id.into(),
            title: title.into(),
            page_count: page_count.max(1),
            open: true,
            annotations: Vec::new(),
        }
    }

    pub fn annotate(
        &mut self,
        page: u32,
        note: impl Into<String>,
        x: f32,
        y: f32,
    ) -> Result<(), MediaToolError> {
        if !self.open {
            return Err(MediaToolError::PdfClosed);
        }
        if page == 0 || page > self.page_count {
            return Err(MediaToolError::BadPage {
                page,
                pages: self.page_count,
            });
        }
        let note = note.into().trim().to_string();
        if note.is_empty() {
            return Err(MediaToolError::EmptyAnnotation);
        }
        self.annotations.push(PdfAnnotation { page, note, x, y });
        Ok(())
    }

    pub fn summary(&self) -> String {
        let notes: Vec<String> = self
            .annotations
            .iter()
            .map(|item| format!("p{}:{}", item.page, item.note))
            .collect();
        format!(
            "open:{}|pages:{}|notes:{}|{}",
            if self.open { "yes" } else { "no" },
            self.page_count,
            self.annotations.len(),
            if notes.is_empty() {
                "none".to_string()
            } else {
                notes.join(",")
            }
        )
    }
}

/// Dewey: `CVS.BLK.240.207.DSK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkedFileMode {
    InPlace,
    ExternalEdit,
}

impl LinkedFileMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InPlace => "in-place",
            Self::ExternalEdit => "external",
        }
    }
}

/// Link a file in place without copying, or open externally and write bytes back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkedFile {
    pub object_id: String,
    pub path: PathBuf,
    pub mode: LinkedFileMode,
    pub bytes: Vec<u8>,
    pub copied: bool,
}

impl LinkedFile {
    pub fn link_in_place(
        object_id: impl Into<String>,
        path: impl Into<PathBuf>,
        bytes: Vec<u8>,
    ) -> Self {
        Self {
            object_id: object_id.into(),
            path: path.into(),
            mode: LinkedFileMode::InPlace,
            bytes,
            copied: false,
        }
    }

    /// Opens in another app conceptually and writes the saved bytes back.
    pub fn open_external_and_write_back(&mut self, edited: Vec<u8>) -> Result<(), MediaToolError> {
        if edited.is_empty() {
            return Err(MediaToolError::EmptyBytes);
        }
        self.mode = LinkedFileMode::ExternalEdit;
        self.bytes = edited;
        self.copied = false;
        Ok(())
    }

    pub fn summary(&self) -> String {
        let name = self
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("file");
        format!(
            "mode:{}|path:{}|copied:{}|bytes:{}",
            self.mode.as_str(),
            name,
            if self.copied { "yes" } else { "no" },
            self.bytes.len()
        )
    }
}

/// Dewey: `CVS.BLK.240.210.DSK`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkDraft {
    pub preview: BookmarkPreview,
    pub article_text: String,
    pub keep_article: bool,
    pub clip_image: bool,
    pub image_file_id: Option<String>,
    pub saved: bool,
}

impl BookmarkDraft {
    pub fn fetch_preview(
        url: &str,
        article_text: impl Into<String>,
    ) -> Result<Self, BookmarkError> {
        let preview = fetch_bookmark_preview(url)?;
        Ok(Self {
            preview,
            article_text: article_text.into(),
            keep_article: true,
            clip_image: false,
            image_file_id: None,
            saved: false,
        })
    }

    pub fn fixture_draft() -> Result<Self, BookmarkError> {
        Self::fetch_preview(
            CENTRAL_BOOKMARK_FIXTURE_URL,
            "Full article body about the Central seed library.",
        )
    }

    pub fn skip_article_text(&mut self) {
        self.keep_article = false;
    }

    pub fn keep_article_text(&mut self) {
        self.keep_article = true;
    }

    /// A clipped page creates a file object for an image only when asked.
    pub fn ask_clip_image(&mut self, file_id: impl Into<String>) {
        self.clip_image = true;
        self.image_file_id = Some(file_id.into());
    }

    pub fn save(&mut self) -> BookmarkSave {
        self.saved = true;
        BookmarkSave {
            title: self.preview.title.clone(),
            description: self.preview.description.clone(),
            preview_image: self.preview.preview_image.clone(),
            article_text: if self.keep_article {
                Some(self.article_text.clone())
            } else {
                None
            },
            image_file_id: if self.clip_image {
                self.image_file_id.clone()
            } else {
                None
            },
        }
    }

    pub fn summary(&self) -> String {
        let article = if self.keep_article { "keep" } else { "skip" };
        let image = if self.clip_image {
            self.image_file_id.as_deref().unwrap_or("asked").to_string()
        } else {
            "none".to_string()
        };
        format!(
            "preview:{}|article:{}|image:{}|saved:{}",
            self.preview.title,
            article,
            image,
            if self.saved { "yes" } else { "no" }
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkSave {
    pub title: String,
    pub description: String,
    pub preview_image: String,
    pub article_text: Option<String>,
    pub image_file_id: Option<String>,
}

/// Dewey: `CVS.BLK.280.201.DSK`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasNode {
    pub id: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanvasEdge {
    pub from: String,
    pub to: String,
}

/// Freeform canvas object for boards and diagrams.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FreeformCanvas {
    pub object_id: String,
    pub title: String,
    pub nodes: Vec<CanvasNode>,
    pub edges: Vec<CanvasEdge>,
}

impl FreeformCanvas {
    pub fn new(object_id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            object_id: object_id.into(),
            title: title.into(),
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn place_node(&mut self, id: impl Into<String>, label: impl Into<String>, x: f32, y: f32) {
        let id = id.into();
        if let Some(existing) = self.nodes.iter_mut().find(|node| node.id == id) {
            existing.label = label.into();
            existing.x = x;
            existing.y = y;
            return;
        }
        self.nodes.push(CanvasNode {
            id,
            label: label.into(),
            x,
            y,
        });
    }

    pub fn link(
        &mut self,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Result<(), MediaToolError> {
        let from = from.into();
        let to = to.into();
        if !self.nodes.iter().any(|node| node.id == from)
            || !self.nodes.iter().any(|node| node.id == to)
        {
            return Err(MediaToolError::MissingCanvasNode);
        }
        if !self
            .edges
            .iter()
            .any(|edge| edge.from == from && edge.to == to)
        {
            self.edges.push(CanvasEdge { from, to });
        }
        Ok(())
    }

    pub fn summary(&self) -> String {
        let nodes: Vec<String> = self
            .nodes
            .iter()
            .map(|node| format!("{}@{:.0},{:.0}", node.label, node.x, node.y))
            .collect();
        let edges: Vec<String> = self
            .edges
            .iter()
            .map(|edge| format!("{}->{}", edge.from, edge.to))
            .collect();
        format!(
            "nodes:{}|edges:{}|{}|{}",
            self.nodes.len(),
            self.edges.len(),
            if nodes.is_empty() {
                "none".to_string()
            } else {
                nodes.join(",")
            },
            if edges.is_empty() {
                "none".to_string()
            } else {
                edges.join(",")
            }
        )
    }
}

/// Dewey: `CVS.BLK.280.202.DSK`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InkPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InkStroke {
    pub id: String,
    pub points: Vec<InkPoint>,
}

/// Ink and handwriting on a page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageInk {
    pub page_id: String,
    pub strokes: Vec<InkStroke>,
}

impl PageInk {
    pub fn new(page_id: impl Into<String>) -> Self {
        Self {
            page_id: page_id.into(),
            strokes: Vec::new(),
        }
    }

    pub fn add_stroke(
        &mut self,
        id: impl Into<String>,
        points: Vec<InkPoint>,
    ) -> Result<(), MediaToolError> {
        if points.len() < 2 {
            return Err(MediaToolError::ShortStroke);
        }
        self.strokes.push(InkStroke {
            id: id.into(),
            points,
        });
        Ok(())
    }

    pub fn summary(&self) -> String {
        let total_points: usize = self.strokes.iter().map(|stroke| stroke.points.len()).sum();
        let ids: Vec<&str> = self
            .strokes
            .iter()
            .map(|stroke| stroke.id.as_str())
            .collect();
        format!(
            "strokes:{}|points:{}|{}",
            self.strokes.len(),
            total_points,
            if ids.is_empty() {
                "none".to_string()
            } else {
                ids.join(",")
            }
        )
    }
}

#[derive(Debug, Error, PartialEq)]
pub enum MediaToolError {
    #[error("crop width and height must be greater than zero")]
    InvalidCrop,
    #[error("pdf is closed")]
    PdfClosed,
    #[error("pdf page {page} is outside 1..={pages}")]
    BadPage { page: u32, pages: u32 },
    #[error("annotation note is empty")]
    EmptyAnnotation,
    #[error("linked file bytes are empty")]
    EmptyBytes,
    #[error("canvas node is missing")]
    MissingCanvasNode,
    #[error("ink stroke needs at least two points")]
    ShortStroke,
    #[error("path is not a file: {0}")]
    NotAFile(String),
}

/// Read bytes for an in-place link without copying into a new blob store entry.
pub fn read_linked_path(path: &Path) -> Result<Vec<u8>, MediaToolError> {
    if !path.is_file() {
        return Err(MediaToolError::NotAFile(path.display().to_string()));
    }
    std::fs::read(path).map_err(|err| MediaToolError::NotAFile(err.to_string()))
}

/// Helper used by tests and the shell bridge.
pub fn image_tools_demo() -> ImageTools {
    ImageTools::new("img-cover", "Cover.png", b"PNG-BYTES-COVER".to_vec())
}

/// Summary map for bridge wiring.
pub fn media_summaries(
    image: &ImageTools,
    pdf: &PdfDocument,
    linked: &LinkedFile,
    bookmark: &BookmarkDraft,
    canvas: &FreeformCanvas,
    ink: &PageInk,
) -> BTreeMap<&'static str, String> {
    let mut map = BTreeMap::new();
    map.insert("CVS.BLK.240.205.DSK", image.summary());
    map.insert("CVS.BLK.240.206.DSK", pdf.summary());
    map.insert("CVS.BLK.240.207.DSK", linked.summary());
    map.insert("CVS.BLK.240.210.DSK", bookmark.summary());
    map.insert("CVS.BLK.280.201.DSK", canvas.summary());
    map.insert("CVS.BLK.280.202.DSK", ink.summary());
    map
}
