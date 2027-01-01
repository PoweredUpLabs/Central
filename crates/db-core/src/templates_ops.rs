//! Sprint 57 — template lock, switch-until-edit, view defaults, and object chrome fields.
//!
//! All mutations go through [`VaultManager`] property / query APIs (no direct SQLite from UI).

use crate::sprint22::ViewCreateDefaults;
use crate::sprint26::{BLANK_TEMPLATE_START, INHERITED_TITLE_KEY, TEMPLATE_LABEL_KEY};
use crate::types::{
    ObjectDoc, ObjectType, PropertyValue, SOURCE_TEMPLATE_ID_KEY, SOURCE_TEMPLATE_VERSION_KEY,
    TEMPLATE_VERSION_KEY,
};
use crate::vault::{VaultError, VaultManager};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Template lock flag (`CVS.BLK.400.301`).
pub const TEMPLATE_LOCKED_KEY: &str = "template_locked";
/// Object may still switch templates until the first user edit (`CVS.BLK.400.302`).
pub const TEMPLATE_SWITCH_OPEN_KEY: &str = "template_switch_open";
/// Page-width preference on the object (`CVS.BLK.110.302`).
pub const FULL_WIDTH_KEY: &str = "full_width";

/// Whether a new object name is pre-filled from the template or left empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Prefill {
    #[default]
    Prefill,
    Empty,
}

impl Prefill {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prefill => "prefill",
            Self::Empty => "empty",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "empty" | "blank" | "none" => Self::Empty,
            _ => Self::Prefill,
        }
    }
}

/// Cover image source plus focal point (`CVS.BLK.110.302`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cover {
    pub source: String,
    pub focal_x: f64,
    pub focal_y: f64,
}

impl Cover {
    pub fn parse_focal(raw: &str) -> (f64, f64) {
        let mut parts = raw.split(',');
        let x = parts
            .next()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .unwrap_or(0.5)
            .clamp(0.0, 1.0);
        let y = parts
            .next()
            .and_then(|v| v.trim().parse::<f64>().ok())
            .unwrap_or(0.5)
            .clamp(0.0, 1.0);
        (x, y)
    }
}

/// Snapshot of object header chrome on the user vault.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectChromeFields {
    pub object_id: String,
    pub icon: String,
    pub cover_source: String,
    pub focal_x: f64,
    pub focal_y: f64,
    pub description: String,
    pub full_width: bool,
}

impl VaultManager {
    /// Hidden-collection template or legacy `system/template` object.
    fn template_doc(&self, template_id: &str) -> Result<ObjectDoc, VaultError> {
        if let Ok(doc) = self.template_object(template_id) {
            return Ok(doc);
        }
        let doc = self
            .get_object(template_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(template_id.to_string()))?;
        if doc.object_type == ObjectType::Template {
            Ok(doc)
        } else {
            Err(VaultError::ObjectNotFound(template_id.to_string()))
        }
    }

    /// `CVS.BLK.400.301` — lock prevents template body / label edits until unlocked.
    pub fn set_template_locked(
        &self,
        template_id: &str,
        locked: bool,
    ) -> Result<ObjectDoc, VaultError> {
        if template_id == BLANK_TEMPLATE_START {
            return Err(VaultError::InvalidInput(
                "blank start is not an editable template".into(),
            ));
        }
        let _ = self.template_doc(template_id)?;
        self.set_typed_property(
            template_id,
            TEMPLATE_LOCKED_KEY,
            PropertyValue::Boolean(locked),
            true,
        )
    }

    pub fn template_is_locked(&self, template_id: &str) -> Result<bool, VaultError> {
        let doc = self.template_doc(template_id)?;
        Ok(bool_of(&doc, TEMPLATE_LOCKED_KEY))
    }

    /// Refuse template mutations while locked.
    pub fn ensure_template_unlocked(&self, template_id: &str) -> Result<(), VaultError> {
        if self.template_is_locked(template_id)? {
            return Err(VaultError::InvalidInput(
                "locked template cannot be edited until unlocked".into(),
            ));
        }
        Ok(())
    }

    /// Save the open object as a typed template (`CVS.BLK.410.205`).
    pub fn create_template_from_object(
        &self,
        object_id: &str,
        label: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let source = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let type_key = source.object_type.canonical_name().to_string();
        let mut content = BTreeMap::new();
        for (key, value) in &source.public_properties {
            if key == "title" || is_meta_key(key) {
                continue;
            }
            content.insert(key.clone(), value.clone());
        }
        let title = if label.trim().is_empty() {
            format!("Template of {}", source.title())
        } else {
            label.trim().to_string()
        };
        let created =
            self.create_type_template(&source.space_id, &type_key, &title, content, false)?;
        if !label.trim().is_empty() {
            let _ = self.set_template_label(&created.id, label.trim(), source.title())?;
        }
        if !source.automerge_bytes.is_empty() {
            let _ =
                self.save_object_automerge_bytes(&created.id, source.automerge_bytes.clone())?;
        }
        Ok(created)
    }

    pub fn duplicate_type_template(&self, template_id: &str) -> Result<ObjectDoc, VaultError> {
        let source = self.template_object(template_id)?;
        let type_key = source.object_type.canonical_name().to_string();
        let mut content = BTreeMap::new();
        for (key, value) in &source.public_properties {
            if key == "title" || is_meta_key(key) {
                continue;
            }
            content.insert(key.clone(), value.clone());
        }
        let title = format!("{} copy", source.title());
        let created =
            self.create_type_template(&source.space_id, &type_key, &title, content, false)?;
        if let Some(label) = text_of(&source, TEMPLATE_LABEL_KEY) {
            let inherited = text_of(&source, INHERITED_TITLE_KEY).unwrap_or_default();
            let _ = self.set_template_label(&created.id, &label, &inherited)?;
        }
        if !source.automerge_bytes.is_empty() {
            let _ =
                self.save_object_automerge_bytes(&created.id, source.automerge_bytes.clone())?;
        }
        if bool_of(&source, TEMPLATE_LOCKED_KEY) {
            let _ = self.set_template_locked(&created.id, true)?;
        }
        Ok(created)
    }

    /// Stamp rules: switch is allowed only until the first non-template user edit.
    pub fn switch_template_until_edit(
        &self,
        object_id: &str,
        template_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let mut target = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        if !bool_of(&target, TEMPLATE_SWITCH_OPEN_KEY) {
            return Err(VaultError::InvalidInput(
                "switching template is refused after the first user edit".into(),
            ));
        }
        if template_id == BLANK_TEMPLATE_START {
            let keep = [
                "title",
                TEMPLATE_SWITCH_OPEN_KEY,
                "icon",
                "description",
                FULL_WIDTH_KEY,
            ];
            let keys: Vec<String> = target.public_properties.keys().cloned().collect();
            for key in keys {
                if !keep.contains(&key.as_str()) {
                    target.public_properties.remove(&key);
                }
            }
            target.public_properties.insert(
                SOURCE_TEMPLATE_ID_KEY.to_string(),
                PropertyValue::Text(BLANK_TEMPLATE_START.to_string()),
            );
            target.public_properties.insert(
                TEMPLATE_SWITCH_OPEN_KEY.to_string(),
                PropertyValue::Boolean(true),
            );
            self.sign_and_persist_doc(&mut target)?;
            return Ok(target);
        }
        let template = self.template_object(template_id)?;
        if template.space_id != target.space_id {
            return Err(VaultError::ObjectNotFound(template_id.to_string()));
        }
        copy_template_onto(&template, &mut target);
        target.public_properties.insert(
            TEMPLATE_SWITCH_OPEN_KEY.to_string(),
            PropertyValue::Boolean(true),
        );
        self.sign_and_persist_doc(&mut target)?;
        Ok(target)
    }

    pub fn mark_object_user_edited(&self, object_id: &str) -> Result<ObjectDoc, VaultError> {
        self.set_typed_property(
            object_id,
            TEMPLATE_SWITCH_OPEN_KEY,
            PropertyValue::Boolean(false),
            true,
        )
    }

    pub fn template_switch_is_open(&self, object_id: &str) -> Result<bool, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        Ok(bool_of(&doc, TEMPLATE_SWITCH_OPEN_KEY))
    }

    /// Per-view default template and name pre-fill (`CVS.SCM.220.301`).
    pub fn set_view_template_defaults(
        &self,
        _owner_id: &str,
        view_id: &str,
        template_id: Option<String>,
        prefill_name: Prefill,
    ) -> Result<ViewCreateDefaults, VaultError> {
        let view = self
            .get_object(view_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(view_id.to_string()))?;
        if view.object_type != ObjectType::View {
            return Err(VaultError::ObjectNotFound(format!(
                "{view_id} is not a view"
            )));
        }
        let object_type = self
            .view_defaults(view_id)
            .map(|d| d.object_type)
            .unwrap_or(ObjectType::Page);
        let defaults = ViewCreateDefaults {
            object_type,
            template_id: template_id.unwrap_or_default(),
            prefill_name,
        };
        self.save_view_defaults(view_id, &defaults)?;
        Ok(defaults)
    }

    /// Icon, cover focal point, description, and page width on the user vault.
    pub fn apply_chrome_fields(
        &self,
        object_id: &str,
        icon: Option<String>,
        cover: Option<Cover>,
        description: Option<String>,
        full_width: bool,
    ) -> Result<ObjectChromeFields, VaultError> {
        let _ = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        if let Some(icon) = icon {
            self.set_typed_property(object_id, "icon", PropertyValue::Text(icon), true)?;
        }
        if let Some(description) = description {
            self.set_typed_property(
                object_id,
                "description",
                PropertyValue::Text(description),
                true,
            )?;
        }
        self.set_typed_property(
            object_id,
            FULL_WIDTH_KEY,
            PropertyValue::Boolean(full_width),
            true,
        )?;
        if let Some(cover) = cover {
            self.write_object_cover(object_id, &cover.source, cover.focal_x, cover.focal_y)?;
        }
        let _ = self.mark_object_user_edited(object_id);
        self.object_chrome_fields(object_id)
    }

    pub fn object_chrome_fields(&self, object_id: &str) -> Result<ObjectChromeFields, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let (cover_source, focal_x, focal_y) = self.read_object_cover(object_id)?;
        Ok(ObjectChromeFields {
            object_id: object_id.to_string(),
            icon: text_of(&doc, "icon").unwrap_or_default(),
            cover_source,
            focal_x,
            focal_y,
            description: text_of(&doc, "description").unwrap_or_default(),
            full_width: bool_of(&doc, FULL_WIDTH_KEY),
        })
    }

    /// Open the switch window after a successful stamp (creation-time only).
    pub fn open_template_switch(&self, object_id: &str) -> Result<ObjectDoc, VaultError> {
        self.set_typed_property(
            object_id,
            TEMPLATE_SWITCH_OPEN_KEY,
            PropertyValue::Boolean(true),
            true,
        )
    }

    fn write_object_cover(
        &self,
        object_id: &str,
        source: &str,
        focal_x: f64,
        focal_y: f64,
    ) -> Result<(), VaultError> {
        self.indexer()
            .connection()
            .execute(
                "INSERT INTO object_covers (object_id, source, focal_x, focal_y) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(object_id) DO UPDATE SET source = excluded.source, focal_x = excluded.focal_x, focal_y = excluded.focal_y",
                params![object_id, source, focal_x, focal_y],
            )
            .map_err(crate::IndexerError::from)?;
        Ok(())
    }

    fn read_object_cover(&self, object_id: &str) -> Result<(String, f64, f64), VaultError> {
        let row = self
            .indexer()
            .connection()
            .query_row(
                "SELECT source, focal_x, focal_y FROM object_covers WHERE object_id = ?1",
                params![object_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, f64>(1)?,
                        row.get::<_, f64>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(crate::IndexerError::from)?;
        Ok(row.unwrap_or_else(|| (String::new(), 0.5, 0.5)))
    }
}

fn is_meta_key(key: &str) -> bool {
    matches!(
        key,
        TEMPLATE_LABEL_KEY
            | INHERITED_TITLE_KEY
            | TEMPLATE_LOCKED_KEY
            | TEMPLATE_SWITCH_OPEN_KEY
            | TEMPLATE_VERSION_KEY
            | SOURCE_TEMPLATE_ID_KEY
            | SOURCE_TEMPLATE_VERSION_KEY
            | "system_role"
            | crate::profile::ACCOUNT_KEY
    )
}

fn text_of(doc: &ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
        .map(str::to_string)
}

fn bool_of(doc: &ObjectDoc, key: &str) -> bool {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
}

fn copy_template_onto(template: &ObjectDoc, target: &mut ObjectDoc) {
    for (key, value) in &template.public_properties {
        if key == "title" || is_meta_key(key) {
            continue;
        }
        target.public_properties.insert(key.clone(), value.clone());
    }
    target.public_properties.insert(
        SOURCE_TEMPLATE_ID_KEY.to_string(),
        PropertyValue::Text(template.id.clone()),
    );
    if let Some(version) = template
        .public_properties
        .get(TEMPLATE_VERSION_KEY)
        .cloned()
    {
        target
            .public_properties
            .insert(SOURCE_TEMPLATE_VERSION_KEY.to_string(), version);
    }
    if !template.automerge_bytes.is_empty() {
        target.automerge_bytes = template.automerge_bytes.clone();
    }
}
