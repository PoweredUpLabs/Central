//! Sprint 55 — import/export intents for the shell.

use std::path::{Path, PathBuf};

use db_core::{
    ConflictPolicy, ExportScope, ImportOpts, ImportReport, ImportSummary, ObjectType, VaultError,
    VaultManager,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IoBridgeError {
    #[error("{0}")]
    Vault(#[from] VaultError),
    #[error("{0}")]
    Message(String),
}

/// Shell intents for import / export dialogs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "io_intent", rename_all = "snake_case")]
pub enum IoIntent {
    SetSource { path: String },
    SetConflict { policy: String },
    SetCsvType { type_key: String },
    RunImport { space_id: String },
    SetExportScope { scope: String },
    SetExportFormat { format: String },
    SetExportIds { ids: String },
    SetExportView { owner_id: String, view_id: String },
    SetExportSpace { space_id: String },
    SetExportDest { path: String },
    RunExport,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct IoState {
    pub source_path: String,
    pub conflict: ConflictPolicy,
    pub csv_type: Option<ObjectType>,
    pub progress: String,
    pub summary_label: String,
    pub summary: ImportSummary,
    pub export_scope: String,
    pub export_format: String,
    pub export_ids: Vec<String>,
    pub export_owner_id: String,
    pub export_view_id: String,
    pub export_space_id: String,
    pub export_dest: String,
    pub last_error: String,
    pub last_report: Option<ImportReport>,
}

impl IoState {
    pub fn new() -> Self {
        Self {
            conflict: ConflictPolicy::Skip,
            export_scope: "object".into(),
            export_format: "markdown".into(),
            progress: "idle".into(),
            summary_label: "created:0|skipped:0|failed:0".into(),
            ..Self::default()
        }
    }
}

pub fn apply_io_intent(
    vault: &VaultManager,
    state: &mut IoState,
    intent: &IoIntent,
) -> Result<(), IoBridgeError> {
    state.last_error.clear();
    match intent {
        IoIntent::SetSource { path } => {
            state.source_path = path.clone();
        }
        IoIntent::SetConflict { policy } => {
            state.conflict = ConflictPolicy::parse(policy);
        }
        IoIntent::SetCsvType { type_key } => {
            state.csv_type = ObjectType::from_canonical_name(type_key)
                .or_else(|| Some(ObjectType::Custom(type_key.clone())));
        }
        IoIntent::RunImport { space_id } => {
            state.progress = "importing".into();
            let path = PathBuf::from(&state.source_path);
            if state.source_path.trim().is_empty() {
                state.progress = "idle".into();
                state.last_error = "pick a source path".into();
                return Ok(());
            }
            let opts = ImportOpts {
                conflict: state.conflict,
                object_type: state.csv_type.clone(),
            };
            match vault.import_path(space_id, &path, opts) {
                Ok(report) => {
                    state.summary = ImportSummary::from_report(&report);
                    state.summary_label = state.summary.label();
                    state.last_report = Some(report);
                    state.progress = "done".into();
                }
                Err(err) => {
                    state.progress = "error".into();
                    state.last_error = err.to_string();
                    return Err(err.into());
                }
            }
        }
        IoIntent::SetExportScope { scope } => {
            state.export_scope = scope.clone();
        }
        IoIntent::SetExportFormat { format } => {
            state.export_format = format.clone();
        }
        IoIntent::SetExportIds { ids } => {
            state.export_ids = ids
                .split([',', '\n', ' '])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
        }
        IoIntent::SetExportView { owner_id, view_id } => {
            state.export_owner_id = owner_id.clone();
            state.export_view_id = view_id.clone();
        }
        IoIntent::SetExportSpace { space_id } => {
            state.export_space_id = space_id.clone();
        }
        IoIntent::SetExportDest { path } => {
            state.export_dest = path.clone();
        }
        IoIntent::RunExport => {
            state.progress = "exporting".into();
            let dest = Path::new(&state.export_dest);
            if state.export_dest.trim().is_empty() {
                state.progress = "idle".into();
                state.last_error = "pick an export destination".into();
                return Ok(());
            }
            let result = match (state.export_format.as_str(), state.export_scope.as_str()) {
                ("markdown", _) => vault.export_objects_markdown(&state.export_ids, dest),
                ("bundle", "view") => vault.export_bundle(
                    ExportScope::View {
                        owner_id: state.export_owner_id.clone(),
                        view_id: state.export_view_id.clone(),
                    },
                    dest,
                ),
                ("bundle", "space") => vault.export_bundle(
                    ExportScope::Space {
                        space_id: state.export_space_id.clone(),
                    },
                    dest,
                ),
                ("bundle", _) => vault.export_bundle(
                    ExportScope::Object {
                        ids: state.export_ids.clone(),
                    },
                    dest,
                ),
                _ => {
                    state.last_error = format!(
                        "unknown format/scope {}/{}",
                        state.export_format, state.export_scope
                    );
                    state.progress = "error".into();
                    return Ok(());
                }
            };
            match result {
                Ok(()) => {
                    state.progress = "done".into();
                    state.summary_label =
                        format!("exported:{}:{}", state.export_scope, state.export_format);
                }
                Err(err) => {
                    state.progress = "error".into();
                    state.last_error = err.to_string();
                    return Err(err.into());
                }
            }
        }
    }
    Ok(())
}
