//! Sprint 33 — optional on-device assistant.
//!
//! `AGT.CMD.210.207.DSK` — AI surfaces stay hidden until the owner turns AI on.
//! `AGT.OBJ.210.503.DSK` — in invited Spaces the assistant creates objects and
//! applies bulk property edits through the vault write API; each write lands in
//! the effect trace. The owner picks a local or remote model.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::types::{ObjectDoc, ObjectType, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};

const AI_PREF_FILE: &str = "sprint33_ai.json";
const EFFECT_REPORT_ID: &str = "sprint33-effect-report";
const INVITE_KEY: &str = "assistant_invited";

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
struct AiPreference {
    enabled: bool,
    model: AssistantModelChoice,
}

impl Default for AiPreference {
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

impl AssistantWriteResult {
    /// Compact label for the Slint accessible-value.
    pub fn label(&self) -> String {
        format!(
            "created:1|bulk:{}|model:{}|trace:{}|space:{}",
            self.bulk_count,
            self.model.as_str(),
            self.effect_kinds.join(","),
            self.space_id,
        )
    }
}

impl VaultManager {
    fn ai_pref_path(&self) -> PathBuf {
        self.data_dir.join(AI_PREF_FILE)
    }

    fn load_ai_pref(&self) -> Result<AiPreference, VaultError> {
        let path = self.ai_pref_path();
        if !path.exists() {
            return Ok(AiPreference::default());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw).unwrap_or_default())
    }

    fn store_ai_pref(&self, pref: &AiPreference) -> Result<(), VaultError> {
        fs::write(self.ai_pref_path(), serde_json::to_string_pretty(pref)?)?;
        Ok(())
    }

    /// Whether the owner has turned AI on (`AGT.CMD.210.207.DSK`). Default off.
    pub fn ai_enabled(&self) -> Result<bool, VaultError> {
        Ok(self.load_ai_pref()?.enabled)
    }

    /// Persist the AI opt-in. Turning AI off does not delete invited Spaces.
    pub fn set_ai_enabled(&self, enabled: bool) -> Result<bool, VaultError> {
        let mut pref = self.load_ai_pref()?;
        pref.enabled = enabled;
        self.store_ai_pref(&pref)?;
        Ok(pref.enabled)
    }

    pub fn assistant_model_choice(&self) -> Result<AssistantModelChoice, VaultError> {
        Ok(self.load_ai_pref()?.model)
    }

    pub fn set_assistant_model_choice(
        &self,
        model: AssistantModelChoice,
    ) -> Result<AssistantModelChoice, VaultError> {
        let mut pref = self.load_ai_pref()?;
        pref.model = model;
        self.store_ai_pref(&pref)?;
        Ok(pref.model)
    }

    /// Marks a Space as one the owner invited the assistant into.
    pub fn invite_assistant_to_space(&self, space_id: &str) -> Result<(), VaultError> {
        let spaces = self.list_spaces()?;
        if !spaces.iter().any(|space| space.space_id == space_id) {
            return Err(VaultError::InvalidInput(format!(
                "unknown space {space_id}"
            )));
        }
        let marker_id = invite_marker_id(space_id);
        if self.indexer.get_object(&marker_id)?.is_some() {
            self.set_property_value(
                &marker_id,
                INVITE_KEY,
                PropertyValue::Text("1".into()),
                true,
            )?;
            return Ok(());
        }
        self.create_object_with_id(
            &marker_id,
            space_id,
            ObjectType::Custom("assistant_invite".into()),
            "Assistant invite",
            Some("Active"),
        )?;
        self.set_property_value(
            &marker_id,
            INVITE_KEY,
            PropertyValue::Text("1".into()),
            true,
        )?;
        Ok(())
    }

    pub fn assistant_invited_to_space(&self, space_id: &str) -> Result<bool, VaultError> {
        let marker_id = invite_marker_id(space_id);
        let Some(doc) = self.indexer.get_object(&marker_id)? else {
            return Ok(false);
        };
        Ok(matches!(
            doc.public_properties.get(INVITE_KEY),
            Some(PropertyValue::Text(value)) if value == "1"
        ))
    }

    /// Create one object and apply the same property edit to every listed id,
    /// recording each vault write in the agent effect trace. Requires AI on and
    /// an invite for `space_id`.
    pub fn assistant_create_and_bulk_edit(
        &self,
        space_id: &str,
        title: &str,
        bulk_object_ids: &[String],
        property_key: &str,
        property_value: PropertyValue,
        model: AssistantModelChoice,
    ) -> Result<AssistantWriteResult, VaultError> {
        if !self.ai_enabled()? {
            return Err(VaultError::InvalidInput(
                "AI is off — turn AI on before assistant writes".into(),
            ));
        }
        if !self.assistant_invited_to_space(space_id)? {
            return Err(VaultError::InvalidInput(format!(
                "assistant is not invited to space {space_id}"
            )));
        }
        self.set_assistant_model_choice(model)?;

        let created = self.create_object(space_id, ObjectType::Note, title, Some("Active"))?;
        self.append_agent_effect(space_id, "create", &created.id)?;

        let mut bulk_count = 0usize;
        for object_id in bulk_object_ids {
            let doc = self
                .indexer
                .get_object(object_id)?
                .ok_or_else(|| VaultError::ObjectNotFound(object_id.clone()))?;
            if doc.space_id != space_id {
                return Err(VaultError::InvalidInput(format!(
                    "object {object_id} is not in invited space {space_id}"
                )));
            }
            self.set_property_value(object_id, property_key, property_value.clone(), true)?;
            bulk_count += 1;
        }
        if bulk_count > 0 {
            self.append_agent_effect(
                space_id,
                "bulk_edit",
                &format!("{property_key}x{bulk_count}"),
            )?;
        }
        self.append_agent_effect(space_id, &format!("model:{}", model.as_str()), "")?;

        let effect_kinds = self.assistant_effect_kinds(space_id)?;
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
    pub fn assistant_effect_kinds(&self, space_id: &str) -> Result<Vec<String>, VaultError> {
        let docs = self.query_objects(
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
        &self,
        space_id: &str,
        kind: &str,
        detail: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let seq = self.next_effect_seq(space_id)?;
        let id = format!("sprint33-effect-{space_id}-{seq}");
        self.create_object_with_id(
            &id,
            space_id,
            ObjectType::Custom("agent_effect".into()),
            kind,
            Some("Active"),
        )?;
        self.set_property_value(&id, "seq", PropertyValue::Number(seq as f64), true)?;
        self.set_property_value(&id, "kind", PropertyValue::Text(kind.into()), true)?;
        if !detail.is_empty() {
            self.set_property_value(&id, "detail", PropertyValue::Text(detail.into()), true)?;
        }
        self.publish_effect_report(space_id)?;
        self.indexer
            .get_object(&id)?
            .ok_or_else(|| VaultError::ObjectNotFound(id))
    }

    fn next_effect_seq(&self, space_id: &str) -> Result<i64, VaultError> {
        let kinds = self.assistant_effect_kinds(space_id)?;
        Ok((kinds.len() as i64) + 1)
    }

    fn publish_effect_report(&self, space_id: &str) -> Result<(), VaultError> {
        let kinds = self.assistant_effect_kinds(space_id)?;
        let replay = kinds.join(",");
        let report_id = format!("{EFFECT_REPORT_ID}-{space_id}");
        if self.indexer.get_object(&report_id)?.is_none() {
            self.create_object_with_id(
                &report_id,
                space_id,
                ObjectType::Custom("agent_effect_report".into()),
                "Effect trace",
                Some("Active"),
            )?;
        }
        self.set_property_value(&report_id, "replay", PropertyValue::Text(replay), true)?;
        Ok(())
    }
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

        assert!(!vault.ai_enabled().unwrap());
        let denied = vault.assistant_create_and_bulk_edit(
            &space.space_id,
            "Draft",
            &[],
            "status",
            PropertyValue::Text("Done".into()),
            AssistantModelChoice::Local,
        );
        assert!(denied.is_err());

        vault.set_ai_enabled(true).unwrap();
        let no_invite = vault.assistant_create_and_bulk_edit(
            &space.space_id,
            "Draft",
            &[],
            "status",
            PropertyValue::Text("Done".into()),
            AssistantModelChoice::Local,
        );
        assert!(no_invite.is_err());

        vault.invite_assistant_to_space(&space.space_id).unwrap();
        let a = vault
            .create_object(&space.space_id, ObjectType::Note, "Alpha", None)
            .unwrap();
        let b = vault
            .create_object(&space.space_id, ObjectType::Note, "Beta", None)
            .unwrap();

        let result = vault
            .assistant_create_and_bulk_edit(
                &space.space_id,
                "Gamma",
                &[a.id.clone(), b.id.clone()],
                "status",
                PropertyValue::Select("Done".into()),
                AssistantModelChoice::Remote,
            )
            .unwrap();

        assert_eq!(result.bulk_count, 2);
        assert_eq!(result.model, AssistantModelChoice::Remote);
        assert!(result.effect_kinds.iter().any(|k| k == "create"));
        assert!(result.effect_kinds.iter().any(|k| k == "bulk_edit"));
        assert!(result.effect_kinds.iter().any(|k| k == "model:remote"));
        assert!(result.label().contains("created:1"));
        assert!(result.label().contains("bulk:2"));

        let alpha = vault.indexer.get_object(&a.id).unwrap().unwrap();
        assert_eq!(
            alpha.public_properties.get("status"),
            Some(&PropertyValue::Select("Done".into()))
        );
    }
}
