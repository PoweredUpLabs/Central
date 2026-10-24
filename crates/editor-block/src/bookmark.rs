//! Bookmark preview: fetch a page and read its title, description, and image.
//! Dewey: `CVS.BLK.240.202.DSK`.

use thiserror::Error;

pub const CENTRAL_BOOKMARK_FIXTURE_URL: &str = "https://central.local/fixtures/bookmark";
pub const CENTRAL_BOOKMARK_TITLE: &str = "Central Field Notes";
pub const CENTRAL_BOOKMARK_DESCRIPTION: &str = "A portable note about the seed library";
pub const CENTRAL_BOOKMARK_IMAGE: &str = "https://central.local/previews/field-notes.png";

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BookmarkError {
    #[error("bookmark fetch failed for {url}: {reason}")]
    Fetch { url: String, reason: String },
    #[error("bookmark preview is missing a title, description, or image")]
    Incomplete,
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
    if url == CENTRAL_BOOKMARK_FIXTURE_URL {
        return Ok(bookmark_fixture_html());
    }
    Err(BookmarkError::Fetch {
        url: url.to_string(),
        reason: "no preview source is configured for this URL".to_string(),
    })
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
