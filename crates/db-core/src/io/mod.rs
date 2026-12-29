//! Sprint 55 — import and export through the vault query API.
//!
//! Dewey: `ENG.VLT.380.*.COR`. Storage is never queried from the shell; callers
//! use these VaultManager entry points only.

mod bundle;
mod csv;
mod html;
mod markdown;

use crate::sprint24::{ImportFailure, ImportReport, ImportSource};
use crate::types::ObjectType;
use crate::vault::{VaultError, VaultManager};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub use bundle::{BUNDLE_FORMAT, BUNDLE_VERSION};
pub use csv::import_csv_text;
pub use html::{html_to_blocks_markdown, import_html_text, import_plain_text};
pub use markdown::{export_object_markdown, import_markdown_text};

/// Conflict handling when an imported path already maps to an existing title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictPolicy {
    #[default]
    Skip,
    Duplicate,
    Replace,
}

impl ConflictPolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::Duplicate => "duplicate",
            Self::Replace => "replace",
        }
    }

    pub fn parse(token: &str) -> Self {
        match token.trim().to_ascii_lowercase().as_str() {
            "duplicate" => Self::Duplicate,
            "replace" => Self::Replace,
            _ => Self::Skip,
        }
    }
}

/// Options for [`VaultManager::import_path`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOpts {
    pub conflict: ConflictPolicy,
    /// When set, CSV rows create objects of this type (property columns matched by name).
    pub object_type: Option<ObjectType>,
}

impl Default for ImportOpts {
    fn default() -> Self {
        Self {
            conflict: ConflictPolicy::Skip,
            object_type: None,
        }
    }
}

/// Scope for [`VaultManager::export_bundle`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExportScope {
    Object { ids: Vec<String> },
    View { owner_id: String, view_id: String },
    Space { space_id: String },
}

/// Extended import summary used by the shell (created / skipped / failed paths).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportSummary {
    pub created: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<String>,
}

impl ImportSummary {
    pub fn from_report(report: &ImportReport) -> Self {
        Self {
            created: report.created_ids.clone(),
            skipped: report.skipped.clone(),
            failed: report
                .failures
                .iter()
                .map(|f| {
                    if let Some(row) = f.row {
                        format!("{}:{}:{}", f.source, row, f.reason)
                    } else {
                        format!("{}:{}", f.source, f.reason)
                    }
                })
                .collect(),
        }
    }

    pub fn label(&self) -> String {
        format!(
            "created:{}|skipped:{}|failed:{}",
            self.created.len(),
            self.skipped.len(),
            self.failed.len()
        )
    }
}

impl VaultManager {
    /// Dewey: `ENG.VLT.380.201.COR` — import Markdown, HTML, TXT or CSV from a path.
    pub fn import_path(
        &self,
        space_id: &str,
        path: &Path,
        opts: ImportOpts,
    ) -> Result<ImportReport, VaultError> {
        let mut created_ids = Vec::new();
        let mut skipped = Vec::new();
        let mut failures = Vec::new();
        if path.is_dir() {
            import_folder(
                self,
                space_id,
                path,
                &opts,
                &mut created_ids,
                &mut skipped,
                &mut failures,
            )?;
        } else if path.is_file() {
            import_one_file(
                self,
                space_id,
                path,
                &opts,
                &mut created_ids,
                &mut skipped,
                &mut failures,
            )?;
        } else {
            failures.push(ImportFailure {
                source: path.display().to_string(),
                row: None,
                reason: "path is missing".to_string(),
            });
        }
        failures.sort_by(|left, right| {
            left.source
                .cmp(&right.source)
                .then(left.row.cmp(&right.row))
                .then(left.reason.cmp(&right.reason))
        });
        Ok(ImportReport {
            created_ids,
            skipped,
            failures,
        })
    }

    /// Dewey: `ENG.VLT.380.202.COR` — export selected objects as Markdown.
    pub fn export_objects_markdown(&self, ids: &[String], dest: &Path) -> Result<(), VaultError> {
        if let Some(parent) = dest.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        if dest.is_dir() || dest.extension().is_none() {
            std::fs::create_dir_all(dest)?;
            for id in ids {
                let markdown = export_object_markdown(self, id)?;
                let safe = id.replace(['/', '\\'], "_");
                std::fs::write(dest.join(format!("{safe}.md")), markdown)?;
            }
        } else {
            let mut combined = String::new();
            for (index, id) in ids.iter().enumerate() {
                if index > 0 {
                    combined.push_str("\n\n---\n\n");
                }
                combined.push_str(&export_object_markdown(self, id)?);
            }
            std::fs::write(dest, combined)?;
        }
        Ok(())
    }

    /// Dewey: `ENG.VLT.380.203.COR` / `ENG.VLT.380.204.COR` — portable JSON bundle.
    pub fn export_bundle(&self, scope: ExportScope, dest: &Path) -> Result<(), VaultError> {
        bundle::export_bundle(self, scope, dest)
    }

    /// Dewey: `ENG.VLT.380.203.COR` / `ENG.VLT.380.101.COR`.
    pub fn import_bundle(&self, path: &Path) -> Result<ImportReport, VaultError> {
        bundle::import_bundle(self, path)
    }
}

fn import_folder(
    vault: &VaultManager,
    space_id: &str,
    path: &Path,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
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
    let mut entries: Vec<_> = std::fs::read_dir(path)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            import_folder(
                vault,
                space_id,
                &entry.path(),
                opts,
                created_ids,
                skipped,
                failures,
            )?;
            continue;
        }
        import_one_file(
            vault,
            space_id,
            &entry.path(),
            opts,
            created_ids,
            skipped,
            failures,
        )?;
    }
    Ok(())
}

fn import_one_file(
    vault: &VaultManager,
    space_id: &str,
    path: &Path,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            failures.push(ImportFailure {
                source: filename,
                row: None,
                reason: format!("read failed: {err}"),
            });
            return Ok(());
        }
    };
    import_text_file(
        vault,
        space_id,
        &filename,
        &text,
        opts,
        created_ids,
        skipped,
        failures,
    )
}

fn import_text_file(
    vault: &VaultManager,
    space_id: &str,
    filename: &str,
    text: &str,
    opts: &ImportOpts,
    created_ids: &mut Vec<String>,
    skipped: &mut Vec<String>,
    failures: &mut Vec<ImportFailure>,
) -> Result<(), VaultError> {
    let lower = filename.to_ascii_lowercase();
    let (filename, text) = (filename.to_string(), text.to_string());
    if lower.ends_with(".md") || lower.ends_with(".markdown") {
        import_markdown_text(
            vault,
            space_id,
            &filename,
            &text,
            opts,
            created_ids,
            skipped,
            failures,
        )?;
    } else if lower.ends_with(".html") || lower.ends_with(".htm") {
        import_html_text(
            vault,
            space_id,
            &filename,
            &text,
            opts,
            created_ids,
            skipped,
            failures,
        )?;
    } else if lower.ends_with(".txt") {
        import_plain_text(
            vault,
            space_id,
            &filename,
            &text,
            opts,
            created_ids,
            skipped,
            failures,
        )?;
    } else if lower.ends_with(".csv") {
        import_csv_text(
            vault,
            space_id,
            &filename,
            &text,
            opts,
            created_ids,
            skipped,
            failures,
        )?;
    } else {
        failures.push(ImportFailure {
            source: filename,
            row: None,
            reason: "unsupported note file".to_string(),
        });
    }
    Ok(())
}

/// Shared helper used by rebound `import_notes`.
pub(crate) fn import_source_via_path(
    vault: &VaultManager,
    space_id: &str,
    source: &ImportSource,
) -> Result<ImportReport, VaultError> {
    match source {
        ImportSource::Folder(path) => vault.import_path(space_id, path, ImportOpts::default()),
        ImportSource::Markdown { filename, text }
        | ImportSource::Html { filename, text }
        | ImportSource::PlainText { filename, text }
        | ImportSource::Csv { filename, text } => {
            // Runs from memory: the text never touches a temp file.
            let ext = match source {
                ImportSource::Markdown { .. } => "md",
                ImportSource::Html { .. } => "html",
                ImportSource::PlainText { .. } => "txt",
                ImportSource::Csv { .. } => "csv",
                ImportSource::Folder(_) => unreachable!(),
            };
            let stem = Path::new(filename)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "import".into());
            let opts = ImportOpts::default();
            let mut created_ids = Vec::new();
            let mut skipped = Vec::new();
            let mut failures = Vec::new();
            import_text_file(
                vault,
                space_id,
                &format!("{stem}.{ext}"),
                text,
                &opts,
                &mut created_ids,
                &mut skipped,
                &mut failures,
            )?;
            failures.sort_by(|l, r| {
                l.source
                    .cmp(&r.source)
                    .then(l.row.cmp(&r.row))
                    .then(l.reason.cmp(&r.reason))
            });
            let report = ImportReport {
                created_ids,
                skipped,
                failures,
            };
            Ok(report)
        }
    }
}

pub(crate) fn resolve_conflict_title(
    vault: &VaultManager,
    space_id: &str,
    title: &str,
    opts: &ImportOpts,
    source: &str,
    skipped: &mut Vec<String>,
) -> Result<Option<ConflictResolution>, VaultError> {
    let existing = vault
        .query_objects(
            space_id,
            None,
            &[],
            Some(&crate::types::QueryCapability::owner()),
        )?
        .into_iter()
        .find(|doc| doc.title() == title);
    let Some(existing) = existing else {
        return Ok(Some(ConflictResolution::Create(title.to_string())));
    };
    match opts.conflict {
        ConflictPolicy::Skip => {
            skipped.push(source.to_string());
            Ok(None)
        }
        ConflictPolicy::Duplicate => Ok(Some(ConflictResolution::Create(format!(
            "{title} (import)"
        )))),
        ConflictPolicy::Replace => Ok(Some(ConflictResolution::Replace(existing.id))),
    }
}

pub(crate) enum ConflictResolution {
    Create(String),
    Replace(String),
}
