use db_core::types::{ExtensionCapabilityManifest, SpaceConfig, SpaceId};

/// Ledger-Finance manifest recorded as active for one Space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerSpaceActivation {
    pub space_id: SpaceId,
    pub space_name: String,
    pub manifest: ExtensionCapabilityManifest,
    pub active: bool,
}

impl LedgerSpaceActivation {
    pub fn accessible_value(&self) -> String {
        let state = if self.active { "active" } else { "inactive" };
        format!("{}|{}|{state}", self.manifest.extension_id, self.space_name)
    }
}

/// Installs the Ledger-Finance manifest into a Space. A second call does not duplicate the pack id.
pub fn activate_ledger_in_space(space: &mut SpaceConfig) -> LedgerSpaceActivation {
    let manifest = crate::capability_manifest();
    let extension_id = manifest.extension_id.clone();
    if !space
        .installed_packs
        .iter()
        .any(|pack| pack == &extension_id)
    {
        space.installed_packs.push(extension_id);
    }
    LedgerSpaceActivation {
        space_id: space.space_id.clone(),
        space_name: space.name.clone(),
        manifest,
        active: true,
    }
}
