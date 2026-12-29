//! Sprint 54 — persistent full-text search over titles and block body text.
//!
//! Dewey: `ENG.VLT.370.*.COR`. Storage stays behind the vault query API; callers
//! never touch the FTS table directly.

pub mod index;

use rusqlite::params;

use crate::types::{ObjectType, QueryCapability};
use crate::vault::{VaultError, VaultManager};

pub use index::{first_matching_block, plain_blocks, IndexPayload, PlainBlock};

/// One ranked search hit from the FTS index.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub object_id: String,
    pub title: String,
    pub snippet: String,
    pub block_id: Option<String>,
    pub space_id: String,
    pub score: f32,
}

/// Filters applied on top of the FTS match.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchOpts {
    /// Limit to one space when set.
    pub space_id: Option<String>,
    /// Limit to one object type canonical name when set (e.g. `"note"`).
    pub type_key: Option<String>,
    /// Maximum hits to return (default 50).
    pub limit: Option<usize>,
}

impl VaultManager {
    /// Ranked full-text search. Title matches sort ahead of body-only matches.
    pub fn search(
        &self,
        q: &str,
        opts: SearchOpts,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<SearchHit>, VaultError> {
        let Some(capability) = capability else {
            return Ok(Vec::new());
        };
        let query = q.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let match_expr = fts_match_expression(query);
        if match_expr.is_empty() {
            return Ok(Vec::new());
        }
        let limit = opts.limit.unwrap_or(50).max(1);
        let conn = self.indexer.connection();
        let mut stmt = conn
            .prepare(
                "SELECT object_id, space_id, title, body_text,
                        bm25(search_fts, 10.0, 1.0) AS rank
                 FROM search_fts
                 WHERE search_fts MATCH ?1
                 ORDER BY rank
                 LIMIT ?2",
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows = stmt
            .query_map(params![match_expr, limit as i64 * 4], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, f64>(4)?,
                ))
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

        let needle_lower = query.to_lowercase();
        let mut title_hits = Vec::new();
        let mut body_hits = Vec::new();
        for row in rows {
            let (object_id, space_id, title, body_text, rank) =
                row.map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            if !capability.allows_space(&space_id) || !capability.allows_object(&object_id) {
                continue;
            }
            if let Some(space_filter) = opts.space_id.as_deref() {
                if space_id != space_filter {
                    continue;
                }
            }
            if let Some(type_key) = opts.type_key.as_deref().map(ObjectType::current_key) {
                let Some(doc) = self.get_object(&object_id)? else {
                    continue;
                };
                if doc.object_type.canonical_name() != type_key
                    && !matches_type_alias(&doc.object_type, type_key)
                {
                    continue;
                }
            }
            let title_match =
                title.to_lowercase().contains(&needle_lower) || token_prefix_match(&title, query);
            let blocks = if let Some(doc) = self.get_object(&object_id)? {
                plain_blocks(&doc)
            } else {
                Vec::new()
            };
            let (snippet, block_id) = if title_match {
                (title.clone(), None)
            } else if let Some(block) = first_matching_block(&blocks, query) {
                (snippet_around(&block.text, query), block.block_id.clone())
            } else {
                (snippet_around(&body_text, query), None)
            };
            // bm25 is lower-is-better; invert for a positive score.
            let score = (-rank as f32) + if title_match { 1000.0 } else { 0.0 };
            let hit = SearchHit {
                object_id,
                title,
                snippet,
                block_id,
                space_id,
                score,
            };
            if title_match {
                title_hits.push(hit);
            } else {
                body_hits.push(hit);
            }
        }
        title_hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.title.cmp(&b.title))
        });
        body_hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.title.cmp(&b.title))
        });
        let mut out = title_hits;
        out.extend(body_hits);
        out.truncate(limit);
        Ok(out)
    }

    /// Rebuild the FTS index for every projected object. Returns rows written.
    pub fn reindex_all(&self) -> Result<usize, VaultError> {
        let conn = self.indexer.connection();
        conn.execute("DELETE FROM search_fts", [])
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let docs = self.indexer.list_all_objects()?;
        let mut written = 0usize;
        for doc in &docs {
            let payload = IndexPayload::from_doc(doc);
            index::upsert_search_row(conn, &payload)?;
            written += 1;
        }
        Ok(written)
    }

    /// Refresh the FTS row for one object after a local or remote write.
    pub(crate) fn reindex_object_doc(
        &self,
        doc: &crate::types::ObjectDoc,
    ) -> Result<(), VaultError> {
        let payload = IndexPayload::from_doc(doc);
        index::upsert_search_row(self.indexer.connection(), &payload)
    }

    pub(crate) fn ensure_search_index(&self) -> Result<(), VaultError> {
        let conn = self.indexer.connection();
        let fts_rows = index::search_fts_row_count(conn)?;
        if fts_rows == 0 {
            let object_count = self.indexer.count_all_objects()?;
            if object_count > 0 {
                let _ = self.reindex_all()?;
            }
        }
        Ok(())
    }
}

fn matches_type_alias(object_type: &ObjectType, type_key: &str) -> bool {
    object_type.display_name().eq_ignore_ascii_case(type_key)
        || object_type.canonical_name().eq_ignore_ascii_case(type_key)
}

fn token_prefix_match(haystack: &str, needle: &str) -> bool {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return false;
    }
    haystack
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|token| token.starts_with(&needle) || token.contains(&needle))
}

fn snippet_around(text: &str, needle: &str) -> String {
    let lower = text.to_lowercase();
    let needle_l = needle.trim().to_lowercase();
    if let Some(pos) = lower.find(&needle_l) {
        let start = pos.saturating_sub(24);
        let end = (pos + needle_l.len() + 24).min(text.len());
        let mut snippet = String::new();
        if start > 0 {
            snippet.push('…');
        }
        snippet.push_str(text.get(start..end).unwrap_or(text));
        if end < text.len() {
            snippet.push('…');
        }
        return snippet;
    }
    text.chars().take(80).collect()
}

/// Build an FTS5 MATCH expression with prefix tokens for partial-word search.
fn fts_match_expression(query: &str) -> String {
    let tokens: Vec<String> = query
        .split(|c: char| c.is_whitespace() || matches!(c, '"' | '*' | '(' | ')' | ':' | '^'))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(|t| {
            let escaped = t.replace('"', "");
            // Hyphen and other FTS operators must be quoted; prefix still applies.
            if escaped.chars().any(|c| !c.is_alphanumeric() && c != '_') {
                format!("\"{escaped}\"*")
            } else {
                format!("{escaped}*")
            }
        })
        .collect();
    tokens.join(" ")
}
