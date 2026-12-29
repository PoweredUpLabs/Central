//! Object-level **Shared with** sidebar and popover (`SHL.RAL.270.401.DSK`,
//! `SHL.RAL.440.401.DSK`), backed by `VaultManager::shared_with`.

use db_core::{AccessDecision, GranteeKind, SharedWithEntry, VaultManager, SHARED_WITH_KEY};
use serde::{Deserialize, Serialize};

use crate::{UiProperty, UiViewportSnapshot};

/// One grantee row in the "Who can see this" popover.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSharedWithPopoverRow {
    pub grant_id: String,
    pub grantee_key: String,
    pub label: String,
    pub kind: String,
    pub via: String,
    pub private: String,
    /// On when the grantee can still read this object.
    pub on: bool,
    /// Person rows offer "Move to a private Space" instead of a switch.
    pub switchable: bool,
}

/// Short chips line for the properties sidebar row.
pub fn shared_with_summary(entries: &[SharedWithEntry]) -> String {
    if entries.is_empty() {
        return "Only you".into();
    }
    let mut parts = Vec::new();
    let n_people = entries
        .iter()
        .filter(|e| e.kind == GranteeKind::Person)
        .count();
    if n_people > 0 {
        parts.push(format!(
            "{} {}",
            n_people,
            if n_people == 1 { "person" } else { "people" }
        ));
    }
    for (kind, label) in [
        (GranteeKind::Ai, "AI"),
        (GranteeKind::Connector, "connector"),
        (GranteeKind::Plugin, "plugin"),
        (GranteeKind::Public, "public"),
        (GranteeKind::Space, "Space"),
    ] {
        let n = entries.iter().filter(|e| e.kind == kind).count();
        if n > 0 {
            let word = if n == 1 {
                label.to_string()
            } else {
                format!("{label}s")
            };
            parts.push(format!("{n} {word}"));
        }
    }
    parts.join(" · ")
}

pub fn project_shared_with_popover(
    vault: &VaultManager,
    object_id: &str,
) -> Result<Vec<UiSharedWithPopoverRow>, db_core::VaultError> {
    Ok(vault
        .shared_with(object_id)?
        .into_iter()
        .map(|e| row_from_entry(vault, object_id, &e))
        .collect())
}

fn row_from_entry(
    vault: &VaultManager,
    object_id: &str,
    e: &SharedWithEntry,
) -> UiSharedWithPopoverRow {
    let switchable = e.kind != GranteeKind::Person;
    let on = switchable
        && matches!(
            vault.check_access(&e.grantee_key, object_id, false),
            Ok(AccessDecision::Allow { .. })
        );
    UiSharedWithPopoverRow {
        grant_id: e.grant_id.clone(),
        grantee_key: e.grantee_key.clone(),
        label: e.grantee_label.clone(),
        kind: e.kind.as_str().to_string(),
        via: e.via.clone(),
        private: e.private.clone(),
        on,
        switchable,
    }
}

/// Appends the computed System property row when the type lists it or always
/// after panel properties (owner-only; the vault never returns it for grantees).
pub fn append_shared_with_sidebar_row(
    vault: &VaultManager,
    object_id: &str,
    out: &mut Vec<UiProperty>,
) {
    let Ok(entries) = vault.shared_with(object_id) else {
        return;
    };
    let summary = shared_with_summary(&entries);
    if let Some(row) = out.iter_mut().find(|p| p.key == SHARED_WITH_KEY) {
        row.prop_type = "shared_with".into();
        row.value = summary;
        row.read_only = true;
        row.name = "Shared with".into();
        return;
    }
    out.push(UiProperty {
        key: SHARED_WITH_KEY.to_string(),
        name: "Shared with".to_string(),
        prop_type: "shared_with".to_string(),
        value: summary,
        is_public: true,
        read_only: true,
        section: "panel".to_string(),
        ..UiProperty::default_empty()
    });
}

impl UiProperty {
    pub fn default_empty() -> Self {
        Self {
            key: String::new(),
            name: String::new(),
            prop_type: "text".to_string(),
            value: String::new(),
            includes_time: false,
            day: String::new(),
            hour: String::new(),
            minute: String::new(),
            is_public: true,
            target_object_id: String::new(),
            target_object_title: String::new(),
            property_id: String::new(),
            value_color: String::new(),
            options: Vec::new(),
            option_names_key: String::new(),
            section: String::new(),
            read_only: false,
            placeholder: String::new(),
            linked_objects: Vec::new(),
            picker_candidates: Vec::new(),
            allowed_types_csv: String::new(),
            hover_tip: String::new(),
        }
    }
}

pub fn refresh_active_shared_with(snapshot: &mut UiViewportSnapshot, vault: &VaultManager) {
    let Some(card) = &snapshot.active_object_card else {
        snapshot.active_shared_with_rows.clear();
        return;
    };
    if let Ok(rows) = project_shared_with_popover(vault, &card.id) {
        snapshot.active_shared_with_rows = rows;
    }
}
