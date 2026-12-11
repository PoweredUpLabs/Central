//! Dewey: `MKT.TPK.210.203.DSK` — packs as tool dependencies.
//!
//! A tool lists the type packs it needs in its manifest (`required_packs`). Installing
//! the tool installs any pack the Space does not have yet, through the same
//! `install_type_pack` path the Packs tab uses, so nothing is duplicated. Uninstalling
//! a tool leaves its packs (and their objects) in place.

use crate::error::InstalledSurfaceError;
use crate::type_pack::{first_party_type_packs, install_type_pack, installed_type_packs};
use crate::{TypePack, TypePackInstall};
use db_core::{ExtensionCapabilityManifest, VaultManager};

/// What installing one tool did to its packs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToolInstall {
    pub tool_id: String,
    /// Packs this install added to the Space.
    pub installed_packs: Vec<TypePackInstall>,
    /// Required packs the Space already had.
    pub packs_already_present: Vec<String>,
}

impl ToolInstall {
    /// Short text for the Marketplace status line.
    pub fn summary(&self) -> String {
        let mut out = format!("{}: installed", self.tool_id);
        if !self.installed_packs.is_empty() {
            let ids: Vec<&str> = self
                .installed_packs
                .iter()
                .map(|pack| pack.pack_id.as_str())
                .collect();
            out.push_str(&format!("; added packs {}", ids.join(", ")));
        }
        if !self.packs_already_present.is_empty() {
            out.push_str(&format!(
                "; packs already present {}",
                self.packs_already_present.join(", ")
            ));
        }
        out
    }
}

/// Resolves every required pack id to its pack, or names the first unknown one.
fn resolve_packs(
    tool_id: &str,
    pack_ids: &[String],
) -> Result<Vec<TypePack>, InstalledSurfaceError> {
    let catalog = first_party_type_packs();
    pack_ids
        .iter()
        .map(|id| {
            catalog
                .iter()
                .find(|pack| pack.pack_id == *id)
                .cloned()
                .ok_or_else(|| {
                    InstalledSurfaceError::Invalid(format!("{tool_id}: unknown pack {id}"))
                })
        })
        .collect()
}

/// Packs in `pack_ids` that the Space does not have installed yet. Works for any tool or
/// plugin that names its packs (an extension manifest's `required_packs`, a plugin's
/// `[requires] packs`).
pub fn missing_packs(
    vault: &VaultManager,
    space_id: &str,
    tool_id: &str,
    pack_ids: &[String],
) -> Result<Vec<TypePack>, InstalledSurfaceError> {
    let needed = resolve_packs(tool_id, pack_ids)?;
    let installed = installed_type_packs(vault, space_id)?;
    Ok(needed
        .into_iter()
        .filter(|pack| !installed.iter().any(|id| *id == pack.pack_id))
        .collect())
}

/// Installs any of `pack_ids` the Space lacks and reports what it did. An unknown pack id
/// stops before anything is written.
pub fn install_required_packs(
    vault: &VaultManager,
    space_id: &str,
    tool_id: &str,
    pack_ids: &[String],
) -> Result<ToolInstall, InstalledSurfaceError> {
    let missing = missing_packs(vault, space_id, tool_id, pack_ids)?;
    let mut report = ToolInstall {
        tool_id: tool_id.to_string(),
        ..Default::default()
    };
    for id in pack_ids {
        if !missing.iter().any(|pack| pack.pack_id == *id)
            && !report.packs_already_present.contains(id)
        {
            report.packs_already_present.push(id.clone());
        }
    }
    for pack in &missing {
        report
            .installed_packs
            .push(install_type_pack(vault, space_id, pack)?);
    }
    Ok(report)
}

/// Packs the extension needs that the Space does not have installed yet.
pub fn missing_tool_packs(
    vault: &VaultManager,
    space_id: &str,
    manifest: &ExtensionCapabilityManifest,
) -> Result<Vec<TypePack>, InstalledSurfaceError> {
    missing_packs(
        vault,
        space_id,
        &manifest.extension_id,
        &manifest.required_packs,
    )
}

/// Installs any missing packs for the extension, then reports it as installed.
pub fn install_tool_with_packs(
    vault: &VaultManager,
    space_id: &str,
    manifest: &ExtensionCapabilityManifest,
) -> Result<ToolInstall, InstalledSurfaceError> {
    install_required_packs(
        vault,
        space_id,
        &manifest.extension_id,
        &manifest.required_packs,
    )
}
