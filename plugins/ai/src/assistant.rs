//! Plugin-side assistant prefs and invited-space writes (`PLG.AIX.010.201`, `AGT.OBJ.210.503.DSK`).
//!
//! AI on/off lives in plugin settings (`ai_enabled`), not in the vault. On first activate,
//! `sprint33_ai.json` in the vault data dir is read once and seeds that setting.

use std::fs;
use std::path::Path;

use db_core::{ObjectDoc, ObjectType, PropertyValue, QueryCapability, VaultError, VaultManager};
use serde::{Deserialize, Serialize};

const LEGACY_AI_PREF_FILE: &str = "sprint33_ai.json";
const EFFECT_REPORT_ID: &str = "sprint33-effect-report";
const INVITE_KEY: &str = "assistant_invited";

/// Setting keys on the AI plugin settings page.
pub const AI_ENABLED: &str = "ai_enabled";
pub const MODEL_CHOICE_KEY: &str = "model_choice";

/// Local GGUF vs remote/cloud model choice for assistant writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssistantModelChoice {
    Local,
    Remote,
}

impl AssistantModelChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Remote => "remote",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "remote" | "cloud" | "cloud_only" => Self::Remote,
            _ => Self::Local,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacyAiPreference {
    pub enabled: bool,
    pub model: AssistantModelChoice,
}

impl Default for LegacyAiPreference {
    fn default() -> Self {
        Self {
            enabled: false,
            model: AssistantModelChoice::Local,
        }
    }
}

/// Result of an invited-space create + bulk edit run (`AGT.OBJ.210.503.DSK`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistantWriteResult {
    pub created_id: String,
    pub created_title: String,
    pub bulk_count: usize,
    pub model: AssistantModelChoice,
    pub effect_kinds: Vec<String>,
    pub space_id: String,
}

/// `PLG.AIX.010.201` — read legacy `sprint33_ai.json` once when plugin settings have no AI flag.
pub fn legacy_pref(vault: &VaultManager) -> Result<LegacyAiPreference, VaultError> {
    let path = vault.data_dir().join(LEGACY_AI_PREF_FILE);
    if !path.exists() {
        return Ok(LegacyAiPreference::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

/// Marks a Space as one the owner invited the assistant into.
pub fn invite_assistant_to_space(vault: &VaultManager, space_id: &str) -> Result<(), VaultError> {
    let spaces = vault.list_spaces()?;
    if !spaces.iter().any(|space| space.space_id == space_id) {
        return Err(VaultError::InvalidInput(format!(
            "unknown space {space_id}"
        )));
    }
    let marker_id = invite_marker_id(space_id);
    if vault.get_object(&marker_id)?.is_some() {
        vault.set_property_value(
            &marker_id,
            INVITE_KEY,
            PropertyValue::Text("1".into()),
            true,
        )?;
        return Ok(());
    }
    vault.create_object_with_id(
        &marker_id,
        space_id,
        ObjectType::Custom("assistant_invite".into()),
        "Assistant invite",
        Some("Active"),
    )?;
    vault.set_property_value(
        &marker_id,
        INVITE_KEY,
        PropertyValue::Text("1".into()),
        true,
    )?;
    Ok(())
}

pub fn assistant_invited_to_space(
    vault: &VaultManager,
    space_id: &str,
) -> Result<bool, VaultError> {
    let marker_id = invite_marker_id(space_id);
    let Some(doc) = vault.get_object(&marker_id)? else {
        return Ok(false);
    };
    Ok(matches!(
        doc.public_properties.get(INVITE_KEY),
        Some(PropertyValue::Text(value)) if value == "1"
    ))
}

/// Create one object and apply the same property edit to every listed id,
/// recording each vault write in the agent effect trace.
pub fn assistant_create_and_bulk_edit(
    vault: &VaultManager,
    ai_enabled: bool,
    space_id: &str,
    title: &str,
    bulk_object_ids: &[String],
    property_key: &str,
    property_value: PropertyValue,
    model: AssistantModelChoice,
) -> Result<AssistantWriteResult, VaultError> {
    if !ai_enabled {
        return Err(VaultError::InvalidInput(
            "AI is off — turn AI on before assistant writes".into(),
        ));
    }
    if !assistant_invited_to_space(vault, space_id)? {
        return Err(VaultError::InvalidInput(format!(
            "assistant is not invited to space {space_id}"
        )));
    }

    let created = vault.create_object(space_id, ObjectType::Note, title, Some("Active"))?;
    append_agent_effect(vault, space_id, "create", &created.id)?;

    let mut bulk_count = 0usize;
    for object_id in bulk_object_ids {
        let doc = vault
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.clone()))?;
        if doc.space_id != space_id {
            return Err(VaultError::InvalidInput(format!(
                "object {object_id} is not in invited space {space_id}"
            )));
        }
        vault.set_property_value(object_id, property_key, property_value.clone(), true)?;
        bulk_count += 1;
    }
    if bulk_count > 0 {
        append_agent_effect(
            vault,
            space_id,
            "bulk_edit",
            &format!("{property_key}x{bulk_count}"),
        )?;
    }
    append_agent_effect(vault, space_id, &format!("model:{}", model.as_str()), "")?;

    let effect_kinds = assistant_effect_kinds(vault, space_id)?;
    Ok(AssistantWriteResult {
        created_id: created.id.clone(),
        created_title: created.title().to_string(),
        bulk_count,
        model,
        effect_kinds,
        space_id: space_id.to_string(),
    })
}

/// Effect kinds recorded for the invited Space, oldest first.
pub fn assistant_effect_kinds(
    vault: &VaultManager,
    space_id: &str,
) -> Result<Vec<String>, VaultError> {
    let docs = vault.query_objects(
        space_id,
        Some(&ObjectType::Custom("agent_effect".into())),
        &[],
        Some(&QueryCapability::owner()),
    )?;
    let mut rows: Vec<(i64, String)> = docs
        .into_iter()
        .filter_map(|doc| {
            let seq = match doc.public_properties.get("seq") {
                Some(PropertyValue::Number(n)) => *n as i64,
                _ => return None,
            };
            let kind = match doc.public_properties.get("kind") {
                Some(PropertyValue::Text(text)) => text.clone(),
                _ => return None,
            };
            Some((seq, kind))
        })
        .collect();
    rows.sort_by_key(|(seq, _)| *seq);
    Ok(rows.into_iter().map(|(_, kind)| kind).collect())
}

fn append_agent_effect(
    vault: &VaultManager,
    space_id: &str,
    kind: &str,
    detail: &str,
) -> Result<ObjectDoc, VaultError> {
    let seq = next_effect_seq(vault, space_id)?;
    let id = format!("sprint33-effect-{space_id}-{seq}");
    vault.create_object_with_id(
        &id,
        space_id,
        ObjectType::Custom("agent_effect".into()),
        kind,
        Some("Active"),
    )?;
    vault.set_property_value(&id, "seq", PropertyValue::Number(seq as f64), true)?;
    vault.set_property_value(&id, "kind", PropertyValue::Text(kind.into()), true)?;
    if !detail.is_empty() {
        vault.set_property_value(&id, "detail", PropertyValue::Text(detail.into()), true)?;
    }
    publish_effect_report(vault, space_id)?;
    vault
        .get_object(&id)?
        .ok_or_else(|| VaultError::ObjectNotFound(id))
}

fn next_effect_seq(vault: &VaultManager, space_id: &str) -> Result<i64, VaultError> {
    let kinds = assistant_effect_kinds(vault, space_id)?;
    Ok((kinds.len() as i64) + 1)
}

fn publish_effect_report(vault: &VaultManager, space_id: &str) -> Result<(), VaultError> {
    let kinds = assistant_effect_kinds(vault, space_id)?;
    let replay = kinds.join(",");
    let report_id = format!("{EFFECT_REPORT_ID}-{space_id}");
    if vault.get_object(&report_id)?.is_none() {
        vault.create_object_with_id(
            &report_id,
            space_id,
            ObjectType::Custom("agent_effect_report".into()),
            "Effect trace",
            Some("Active"),
        )?;
    }
    vault.set_property_value(&report_id, "replay", PropertyValue::Text(replay), true)?;
    Ok(())
}

fn invite_marker_id(space_id: &str) -> String {
    format!("sprint33-invite-{space_id}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn assistant_writes_require_ai_and_invite_and_hit_effect_trace() {
        let dir = tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = vault.create_space("Assistant Lab", true).unwrap();

        let denied = assistant_create_and_bulk_edit(
            &vault,
            false,
            &space.space_id,
            "Draft",
            &[],
            "status",
            PropertyValue::Text("Done".into()),
            AssistantModelChoice::Local,
        );
        assert!(denied.is_err());

        let no_invite = assistant_create_and_bulk_edit(
            &vault,
            true,
            &space.space_id,
            "Draft",
            &[],
            "status",
            PropertyValue::Text("Done".into()),
            AssistantModelChoice::Local,
        );
        assert!(no_invite.is_err());

        invite_assistant_to_space(&vault, &space.space_id).unwrap();
        let a = vault
            .create_object(&space.space_id, ObjectType::Note, "Alpha", None)
            .unwrap();
        let b = vault
            .create_object(&space.space_id, ObjectType::Note, "Beta", None)
            .unwrap();

        let result = assistant_create_and_bulk_edit(
            &vault,
            true,
            &space.space_id,
            "Gamma",
            &[a.id.clone(), b.id.clone()],
            "status",
            PropertyValue::Text("Done".into()),
            AssistantModelChoice::Remote,
        )
        .unwrap();
        assert_eq!(result.bulk_count, 2);
        assert_eq!(result.model, AssistantModelChoice::Remote);
        assert!(result.effect_kinds.iter().any(|k| k == "create"));
        assert!(result.effect_kinds.iter().any(|k| k == "bulk_edit"));
    }
}
