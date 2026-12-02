//! HTML and plain-text import with a small HTML-to-blocks pass.

use crate::io::markdown::create_note;
use crate::io::{resolve_conflict_title, ConflictResolution, ImportOpts};
use crate::sprint24::ImportFailure;
use crate::types::PropertyValue;
use crate::vault::{VaultError, VaultManager};

/// Import HTML: convert to block-ish Markdown then create a note.
#[allow(clippy::too_many_arguments)]
pub fn import_html_text(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    let title = html_title(text).unwrap_or_else(|| file_stem(filename));
    let body = html_to_blocks_markdown(text);
    if body.trim().is_empty() {
        failures.push(ImportFailure {
            source: filename.to_string(),
            row: None,
            reason: "empty note".to_string(),
        });
        return Ok(());
    }
    match resolve_conflict_title(vault, space_id, &title, opts, filename, skipped)? {
        None => Ok(()),
        Some(ConflictResolution::Create(title)) => {
            create_note(vault, space_id, &title, body.trim(), &[], created_ids)
        }
        Some(ConflictResolution::Replace(id)) => {
            vault.set_property_value(
                &id,
                "body",
                PropertyValue::Text(body.trim().to_string()),
                true,
            )?;
            vault.set_property_value(&id, "title", PropertyValue::Text(title), true)?;
            created_ids.push(id);
            Ok(())
        }
    }
}

/// Import plain TXT.
#[allow(clippy::too_many_arguments)]
pub fn import_plain_text(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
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
    let body = text.trim();
    match resolve_conflict_title(vault, space_id, &title, opts, filename, skipped)? {
        None => Ok(()),
        Some(ConflictResolution::Create(title)) => {
            create_note(vault, space_id, &title, body, &[], created_ids)
        }
        Some(ConflictResolution::Replace(id)) => {
            vault.set_property_value(&id, "body", PropertyValue::Text(body.to_string()), true)?;
            vault.set_property_value(&id, "title", PropertyValue::Text(title), true)?;
            created_ids.push(id);
            Ok(())
        }
    }
}

/// Convert a small HTML document into Markdown-ish blocks (headings, paragraphs, lists).
pub fn html_to_blocks_markdown(text: &str) -> String {
    let without_blocks = strip_block(text, "script");
    let without_blocks = strip_block(&without_blocks, "style");
    let mut out = String::new();
    let lower = without_blocks.to_ascii_lowercase();
    let mut cursor = 0usize;
    while cursor < without_blocks.len() {
        if let Some(rel) = find_open_tag(&lower[cursor..], "h1") {
            let start = cursor + rel;
            out.push_str(&plain_chunk(&without_blocks[cursor..start]));
            if let Some((inner, end)) = extract_tag(&without_blocks, &lower, start, "h1") {
                out.push_str("# ");
                out.push_str(&decode_entities(&strip_tags(&inner)).trim());
                out.push_str("\n\n");
                cursor = end;
                continue;
            }
        }
        if let Some(rel) = find_open_tag(&lower[cursor..], "h2") {
            let start = cursor + rel;
            out.push_str(&plain_chunk(&without_blocks[cursor..start]));
            if let Some((inner, end)) = extract_tag(&without_blocks, &lower, start, "h2") {
                out.push_str("## ");
                out.push_str(&decode_entities(&strip_tags(&inner)).trim());
                out.push_str("\n\n");
                cursor = end;
                continue;
            }
        }
        if let Some(rel) = find_open_tag(&lower[cursor..], "p") {
            let start = cursor + rel;
            out.push_str(&plain_chunk(&without_blocks[cursor..start]));
            if let Some((inner, end)) = extract_tag(&without_blocks, &lower, start, "p") {
                let para = decode_entities(&strip_tags(&inner));
                let para = para.split_whitespace().collect::<Vec<_>>().join(" ");
                if !para.is_empty() {
                    out.push_str(&para);
                    out.push_str("\n\n");
                }
                cursor = end;
                continue;
            }
        }
        if let Some(rel) = find_open_tag(&lower[cursor..], "li") {
            let start = cursor + rel;
            out.push_str(&plain_chunk(&without_blocks[cursor..start]));
            if let Some((inner, end)) = extract_tag(&without_blocks, &lower, start, "li") {
                let item = decode_entities(&strip_tags(&inner));
                let item = item.split_whitespace().collect::<Vec<_>>().join(" ");
                if !item.is_empty() {
                    out.push_str("- ");
                    out.push_str(&item);
                    out.push('\n');
                }
                cursor = end;
                continue;
            }
        }
        // No more known tags: dump remaining as plain text once.
        out.push_str(&plain_chunk(&without_blocks[cursor..]));
        break;
    }
    let trimmed = out.trim().to_string();
    if trimmed.is_empty() {
        // Fallback: strip all tags to text.
        decode_entities(&strip_tags(&without_blocks))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        trimmed
    }
}

fn plain_chunk(chunk: &str) -> String {
    let text = decode_entities(&strip_tags(chunk));
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        String::new()
    } else {
        format!("{text}\n\n")
    }
}

fn find_open_tag(haystack: &str, tag: &str) -> Option<usize> {
    let patterns = [format!("<{tag}>"), format!("<{tag} ")];
    patterns.iter().filter_map(|p| haystack.find(p)).min()
}

fn extract_tag(raw: &str, lower: &str, start: usize, tag: &str) -> Option<(String, usize)> {
    let close = format!("</{tag}>");
    let open_end = lower[start..].find('>')? + start + 1;
    let close_rel = lower[open_end..].find(&close)?;
    let inner_end = open_end + close_rel;
    let end = inner_end + close.len();
    Some((raw[open_end..inner_end].to_string(), end))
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
    std::path::Path::new(filename)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "Untitled".to_string())
}
