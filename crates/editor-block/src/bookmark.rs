//! Bookmark preview: fetch a page and read its title, description, and image.
//! Dewey: `CVS.BLK.240.202.DSK`, `CVS.BLK.240.203.DSK`, `CVS.BLK.240.303.DSK`, `CVS.BLK.240.304.DSK`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use db_core::{ObjectDoc, VaultError, VaultManager};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::media_object::PreviewState;

pub const CENTRAL_BOOKMARK_FIXTURE_URL: &str = "https://central.local/fixtures/bookmark";
pub const CENTRAL_BOOKMARK_TITLE: &str = "Central Field Notes";
pub const CENTRAL_BOOKMARK_DESCRIPTION: &str = "A portable note about the seed library";
pub const CENTRAL_BOOKMARK_IMAGE: &str = "https://central.local/previews/field-notes.png";
pub const CENTRAL_BOOKMARK_FAIL_URL: &str = "https://central.local/fixtures/bookmark-fail";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkPreview {
    pub source_url: String,
    pub title: String,
    pub description: String,
    pub preview_image: String,
}

impl BookmarkPreview {
    pub fn summary(&self) -> String {
        format!(
            "title:{}|description:{}|image:{}",
            self.title, self.description, self.preview_image
        )
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookmarkBlockProps {
    pub url: String,
    pub title: String,
    pub description: String,
    pub preview_image: String,
    pub preview_state: PreviewState,
    pub image_file_object_id: Option<String>,
    pub image_cid: Option<String>,
    pub kept: bool,
    pub retry_count: u32,
}

impl BookmarkBlockProps {
    pub fn empty(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            title: String::new(),
            description: String::new(),
            preview_image: String::new(),
            preview_state: PreviewState::Empty,
            image_file_object_id: None,
            image_cid: None,
            kept: false,
            retry_count: 0,
        }
    }

    pub fn working(url: impl Into<String>) -> Self {
        let mut props = Self::empty(url);
        props.preview_state = PreviewState::Working;
        props
    }

    pub fn from_preview(preview: &BookmarkPreview) -> Self {
        Self {
            url: preview.source_url.clone(),
            title: preview.title.clone(),
            description: preview.description.clone(),
            preview_image: preview.preview_image.clone(),
            preview_state: PreviewState::Ready,
            image_file_object_id: None,
            image_cid: None,
            kept: false,
            retry_count: 0,
        }
    }

    pub fn failed(url: impl Into<String>, retry_count: u32) -> Self {
        let mut props = Self::empty(url);
        props.preview_state = PreviewState::Failed;
        props.retry_count = retry_count;
        props
    }

    pub fn to_prop_pairs(&self) -> Vec<(String, serde_json::Value)> {
        vec![
            ("url".into(), serde_json::json!(self.url)),
            ("title".into(), serde_json::json!(self.title)),
            ("description".into(), serde_json::json!(self.description)),
            (
                "preview_image".into(),
                serde_json::json!(self.preview_image),
            ),
            (
                "preview_state".into(),
                serde_json::json!(self.preview_state.as_str()),
            ),
            (
                "image_file_object_id".into(),
                serde_json::json!(self.image_file_object_id),
            ),
            ("image_cid".into(), serde_json::json!(self.image_cid)),
            ("kept".into(), serde_json::json!(self.kept)),
            ("retry_count".into(), serde_json::json!(self.retry_count)),
        ]
    }

    pub fn summary(&self) -> String {
        format!(
            "preview:{}|retried:{}|kept:{}|title:{}|description:{}|image:{}",
            self.preview_state.as_str(),
            self.retry_count,
            if self.kept { "yes" } else { "no" },
            self.title,
            self.description,
            self.preview_image
        )
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BookmarkError {
    #[error("bookmark fetch failed for {url}: {reason}")]
    Fetch { url: String, reason: String },
    #[error("bookmark preview is missing a title, description, or image")]
    Incomplete,
    #[error("vault error: {0}")]
    Vault(String),
}

impl From<VaultError> for BookmarkError {
    fn from(value: VaultError) -> Self {
        Self::Vault(value.to_string())
    }
}

thread_local! {
    static MOCK_BODIES: RefCell<HashMap<String, Result<String, String>>> = RefCell::new(HashMap::new());
}

fn fail_once_map() -> &'static Mutex<HashMap<String, u32>> {
    static FAIL_ONCE: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();
    FAIL_ONCE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Install a mock HTTP body for `url` (tests). `Err` reason simulates a failed fetch.
pub fn mock_bookmark_body(url: &str, body: Result<String, String>) {
    MOCK_BODIES.with(|map| {
        map.borrow_mut().insert(url.to_string(), body);
    });
}

pub fn clear_bookmark_mocks() {
    MOCK_BODIES.with(|map| map.borrow_mut().clear());
    if let Ok(mut map) = fail_once_map().lock() {
        map.clear();
    }
}

/// Force the next `count` fetches of `url` to fail (then succeed if a fixture/mock exists).
pub fn mock_bookmark_fail_times(url: &str, count: u32) {
    if let Ok(mut map) = fail_once_map().lock() {
        map.insert(url.to_string(), count);
    }
}

pub fn bookmark_fixture_html() -> String {
    format!(
        r#"<!DOCTYPE html>
<html><head>
<title>Ignored page title</title>
<meta property="og:title" content="{title}">
<meta name="description" content="unused description">
<meta property="og:description" content="{description}">
<meta property="og:image" content="{image}">
</head><body><p>Central</p></body></html>"#,
        title = CENTRAL_BOOKMARK_TITLE,
        description = CENTRAL_BOOKMARK_DESCRIPTION,
        image = CENTRAL_BOOKMARK_IMAGE,
    )
}

/// Fetches `url` and parses Open Graph title, description, and preview image.
pub fn fetch_bookmark_preview(url: &str) -> Result<BookmarkPreview, BookmarkError> {
    let body = fetch_bookmark_body(url)?;
    parse_bookmark_html(url, &body)
}

fn fetch_bookmark_body(url: &str) -> Result<String, BookmarkError> {
    if let Ok(mut map) = fail_once_map().lock() {
        if let Some(remaining) = map.get_mut(url) {
            if *remaining > 0 {
                *remaining -= 1;
                return Err(BookmarkError::Fetch {
                    url: url.to_string(),
                    reason: "mocked fetch failure".to_string(),
                });
            }
        }
    }

    let mocked = MOCK_BODIES.with(|map| map.borrow().get(url).cloned());
    if let Some(result) = mocked {
        return result.map_err(|reason| BookmarkError::Fetch {
            url: url.to_string(),
            reason,
        });
    }

    if url == CENTRAL_BOOKMARK_FIXTURE_URL {
        return Ok(bookmark_fixture_html());
    }
    if url == CENTRAL_BOOKMARK_FAIL_URL {
        return Err(BookmarkError::Fetch {
            url: url.to_string(),
            reason: "fixture failure".to_string(),
        });
    }

    // Real fetch via ureq (rustls). Tests should mock or use fixture URLs.
    match ureq::get(url).call() {
        Ok(response) => response.into_string().map_err(|err| BookmarkError::Fetch {
            url: url.to_string(),
            reason: err.to_string(),
        }),
        Err(err) => Err(BookmarkError::Fetch {
            url: url.to_string(),
            reason: err.to_string(),
        }),
    }
}

pub fn parse_bookmark_html(url: &str, html: &str) -> Result<BookmarkPreview, BookmarkError> {
    let title = meta_content(html, "property", "og:title")
        .or_else(|| html_title(html))
        .ok_or(BookmarkError::Incomplete)?;
    let description = meta_content(html, "property", "og:description")
        .or_else(|| meta_content(html, "name", "description"))
        .ok_or(BookmarkError::Incomplete)?;
    let preview_image =
        meta_content(html, "property", "og:image").ok_or(BookmarkError::Incomplete)?;
    if title.is_empty() || description.is_empty() || preview_image.is_empty() {
        return Err(BookmarkError::Incomplete);
    }
    Ok(BookmarkPreview {
        source_url: url.to_string(),
        title,
        description,
        preview_image,
    })
}

fn html_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + "<title>".len();
    let end = html[start..].find("</title>")? + start;
    let title = html[start..end].trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}

fn meta_content(html: &str, attr: &str, key: &str) -> Option<String> {
    let needle = format!("{attr}=\"{key}\"");
    let idx = html.find(&needle)?;
    let tag_start = html[..idx].rfind('<').unwrap_or(0);
    let tag_end = html[idx..]
        .find('>')
        .map(|offset| idx + offset)
        .unwrap_or(html.len());
    content_attribute(&html[tag_start..tag_end])
}

fn content_attribute(tag: &str) -> Option<String> {
    for marker in ["content=\"", "content='"] {
        if let Some(start) = tag.find(marker) {
            let value_start = start + marker.len();
            let quote = marker.chars().last()?;
            let rest = &tag[value_start..];
            let end = rest.find(quote)?;
            return Some(rest[..end].to_string());
        }
    }
    None
}

/// Run a preview fetch and return block props (ready or failed).
pub fn preview_bookmark(url: &str, prior_retries: u32) -> BookmarkBlockProps {
    match fetch_bookmark_preview(url) {
        Ok(preview) => {
            let mut props = BookmarkBlockProps::from_preview(&preview);
            props.retry_count = prior_retries;
            props
        }
        Err(_) => BookmarkBlockProps::failed(url, prior_retries),
    }
}

/// Keep a ready preview on the block. Optionally store the preview image as a file object.
pub fn keep_bookmark_preview(
    vault: &VaultManager,
    space_id: &str,
    props: &mut BookmarkBlockProps,
    keep_image: bool,
) -> Result<Option<ObjectDoc>, BookmarkError> {
    if props.preview_state != PreviewState::Ready {
        return Err(BookmarkError::Fetch {
            url: props.url.clone(),
            reason: "preview is not ready".into(),
        });
    }
    props.kept = true;
    if !keep_image || props.preview_image.is_empty() {
        return Ok(None);
    }
    // Store a small placeholder for the remote image URL (bytes are the URL UTF-8).
    // Full HTTP image download is out of MVP; CAS still receives sealed bytes.
    let bytes = props.preview_image.as_bytes();
    let name = format!("bookmark-preview-{}.url", props.title.replace(' ', "-"));
    let doc = vault.create_file_object_from_bytes(space_id, &name, "text/uri-list", bytes)?;
    let meta = db_core::FileObjectMeta::from_doc(&doc);
    props.image_file_object_id = Some(doc.id.clone());
    props.image_cid = meta.map(|m| m.cid);
    Ok(Some(doc))
}

/// Skip saving the preview image; keep title/description on the block.
pub fn skip_bookmark_image(props: &mut BookmarkBlockProps) {
    props.kept = true;
    props.image_file_object_id = None;
    props.image_cid = None;
}
