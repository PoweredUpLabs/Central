//! Dewey: `MKT.TPK.210.203.DSK` — packs as plugin dependencies.
//!
//! A plugin lists the type packs it needs in `plugin.toml` (`[requires] packs`). The shell
//! reads that list and passes the pack ids in here, so this crate needs no plugin types.
//! Missing packs install through the same `install_type_pack` path the Packs tab uses, so
//! nothing is duplicated. Uninstalling a plugin leaves its packs (and their objects).

use crate::error::InstalledSurfaceError;
use crate::type_pack::{first_party_type_packs, install_type_pack, installed_type_packs};
use crate::{TypePack, TypePackInstall};
use db_core::VaultManager;

/// What installing a list of required packs did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RequiredPacksInstall {
    /// Packs this call added to the Space.
    pub installed: Vec<TypePackInstall>,
    /// Required pack ids the Space already had.
    pub already_present: Vec<String>,
}

impl RequiredPacksInstall {
    /// Short text for the Marketplace status line, empty when nothing was needed.
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if !self.installed.is_empty() {
            let ids: Vec<&str> = self.installed.iter().map(|p| p.pack_id.as_str()).collect();
            parts.push(format!("added packs {}", ids.join(", ")));
        }
        if !self.already_present.is_empty() {
            parts.push(format!(
                "packs already present {}",
                self.already_present.join(", ")
            ));
        }
        parts.join("; ")
    }
}

/// Resolves every pack id to its first-party pack, or names the first unknown one.
fn resolve_packs(pack_ids: &[String]) -> Result<Vec<TypePack>, InstalledSurfaceError> {
    let catalog = first_party_type_packs();
    let mut out: Vec<TypePack> = Vec::new();
    for id in pack_ids {
        let pack = catalog
            .iter()
            .find(|pack| pack.pack_id == *id)
            .ok_or_else(|| InstalledSurfaceError::Invalid(format!("unknown pack {id}")))?;
        if !out.iter().any(|p| p.pack_id == pack.pack_id) {
            out.push(pack.clone());
        }
    }
    Ok(out)
}

/// Packs in `pack_ids` that the Space does not have installed yet, in the order given.
/// An unknown pack id is an error naming it.
pub fn missing_packs(
    vault: &VaultManager,
    space_id: &str,
    pack_ids: &[String],
) -> Result<Vec<TypePack>, InstalledSurfaceError> {
    let needed = resolve_packs(pack_ids)?;
    let installed = installed_type_packs(vault, space_id)?;
    Ok(needed
        .into_iter()
        .filter(|pack| !installed.contains(&pack.pack_id))
        .collect())
}

/// Installs any of `pack_ids` the Space lacks and reports what it did. An unknown pack id
/// stops before anything is written. If one install fails, packs added before it stay.
pub fn install_required_packs(
    vault: &VaultManager,
    space_id: &str,
    pack_ids: &[String],
) -> Result<RequiredPacksInstall, InstalledSurfaceError> {
    let missing = missing_packs(vault, space_id, pack_ids)?;
    let mut report = RequiredPacksInstall::default();
    for id in pack_ids {
        if !missing.iter().any(|pack| pack.pack_id == *id) && !report.already_present.contains(id) {
            report.already_present.push(id.clone());
        }
    }
    for pack in &missing {
        report
            .installed
            .push(install_type_pack(vault, space_id, pack)?);
    }
    Ok(report)
}
