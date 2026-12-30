//! The editing-type sidebar's draft (`SHL.RAL.250.001`, Save and Cancel `SHL.RAL.250.207`).
//!
//! Opening the sidebar takes a [`TypeDraft`] snapshot of the type. Names stay in the
//! sidebar's fields until Save. The Layout widget and the Description switch apply at
//! once (so the open object previews them); Cancel turns the snapshot back into intents
//! that undo them. Save applies the names; on the first error it stops and the caller
//! keeps the sidebar open with the message.

use db_core::{
    model::{type_name, type_plural_name},
    schema_tier::TypeLayoutSettings,
    VaultError, VaultManager,
};

use crate::schema::{apply_schema_intent, SchemaIntent};

/// What the type looked like when the sidebar opened.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeDraft {
    pub type_id: String,
    pub name: String,
    pub plural: String,
    pub layout: TypeLayoutSettings,
    pub description_visible: bool,
    /// The type's default template (`ENG.VLT.320.217`) when the sidebar opened.
    pub default_template_id: Option<String>,
}

impl TypeDraft {
    /// Snapshot of the type as stored now.
    pub fn load(vault: &VaultManager, type_id: &str) -> Result<Self, VaultError> {
        let doc = vault
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        Ok(Self {
            type_id: type_id.to_string(),
            name: type_name(&doc),
            plural: type_plural_name(&doc),
            layout: vault.type_layout_settings(type_id)?,
            description_visible: vault.type_description_visible(type_id)?,
            default_template_id: doc
                .public_properties
                .get("default_template_id")
                .and_then(db_core::PropertyValue::as_text)
                .filter(|id| !id.is_empty())
                .map(str::to_string),
        })
    }

    /// Intents that save the names typed in the sidebar. Unchanged fields are left out;
    /// an empty name is refused (Save is disabled for it in the UI too).
    pub fn save_intents(&self, name: &str, plural: &str) -> Result<Vec<SchemaIntent>, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("A type needs a name.".into());
        }
        let name_changed = name != self.name;
        // A rename resets the plural, so the plural goes whenever the name changes. A
        // plural left as it was follows the new name (empty saves as name plus "s").
        let plural = match plural.trim() {
            p if name_changed && p == self.plural => "",
            p => p,
        };
        let plural_changed = name_changed || plural != self.plural;
        if !name_changed && !plural_changed {
            return Ok(Vec::new());
        }
        Ok(vec![SchemaIntent::UpdateTypeNames {
            type_id: self.type_id.clone(),
            name: name_changed.then(|| name.to_string()),
            plural: plural_changed.then(|| plural.to_string()),
        }])
    }

    /// SHL.RAL.330.202 — the default template picked in the Templates widget waits
    /// for Save. An empty pick, or the default as it was, sends nothing: the default
    /// can be changed but not cleared.
    pub fn default_template_intent(&self, chosen: &str) -> Option<SchemaIntent> {
        let chosen = chosen.trim();
        if chosen.is_empty() || self.default_template_id.as_deref() == Some(chosen) {
            return None;
        }
        Some(SchemaIntent::SetTypeDefaultTemplate {
            type_id: self.type_id.clone(),
            template_id: Some(chosen.to_string()),
        })
    }

    /// Whether leaving now would lose something: a typed name or plural, a picked
    /// default template, or a changed layout or Description switch.
    pub fn is_dirty(
        &self,
        vault: &VaultManager,
        name: &str,
        plural: &str,
        default_template: &str,
    ) -> Result<bool, VaultError> {
        Ok(self
            .save_intents(name, plural)
            .map_or(true, |intents| !intents.is_empty())
            || self.default_template_intent(default_template).is_some()
            || vault.type_layout_settings(&self.type_id)? != self.layout
            || vault.type_description_visible(&self.type_id)? != self.description_visible)
    }

    /// Intents that put the type's layout and Description switch back to the snapshot.
    pub fn revert_intents(&self) -> Vec<SchemaIntent> {
        vec![
            SchemaIntent::SetTypeLayout {
                type_id: self.type_id.clone(),
                layout: self.layout.layout.clone(),
                header_position: self.layout.header_position.clone(),
                properties_view: self.layout.properties_view.clone(),
                full_width: self.layout.full_width,
            },
            SchemaIntent::SetTypeDescriptionVisible {
                type_id: self.type_id.clone(),
                visible: self.description_visible,
            },
        ]
    }
}

/// Applies intents in order and stops at the first error.
pub fn apply_in_order(vault: &VaultManager, intents: &[SchemaIntent]) -> Result<(), VaultError> {
    for intent in intents {
        apply_schema_intent(vault, intent)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use db_core::{HeaderPosition, ObjectLayout, PropertiesViewMode};

    const SPACE: &str = "space-personal-vault";

    fn vault() -> (tempfile::TempDir, VaultManager, String) {
        let dir = tempfile::tempdir().expect("dir");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        let id = vault
            .create_type_object(SPACE, "gadget", "Gadget", "Gadgets", ObjectLayout::Basic)
            .expect("type")
            .id;
        (dir, vault, id)
    }

    fn names(vault: &VaultManager, id: &str) -> (String, String) {
        let doc = vault.get_object(id).unwrap().unwrap();
        (type_name(&doc), type_plural_name(&doc))
    }

    #[test]
    fn default_template_waits_for_save() {
        let (_d, vault, id) = vault();
        let none = std::collections::BTreeMap::new();
        let alpha = vault
            .create_type_template(SPACE, "gadget", "Alpha", none.clone(), true)
            .unwrap();
        let beta = vault
            .create_type_template(SPACE, "gadget", "Beta", none, false)
            .unwrap();
        let draft = TypeDraft::load(&vault, &id).unwrap();
        assert_eq!(
            draft.default_template_id.as_deref(),
            Some(alpha.id.as_str())
        );
        assert!(draft.default_template_intent(&alpha.id).is_none());
        assert!(draft.default_template_intent("").is_none());
        let intent = draft.default_template_intent(&beta.id).unwrap();
        apply_in_order(&vault, &[intent]).unwrap();
        assert_eq!(
            vault.default_template_id(SPACE, "gadget").unwrap(),
            Some(beta.id)
        );
    }

    #[test]
    fn unchanged_names_send_nothing() {
        let (_d, vault, id) = vault();
        let draft = TypeDraft::load(&vault, &id).unwrap();
        assert_eq!(draft.name, "Gadget");
        assert_eq!(draft.plural, "Gadgets");
        assert!(draft.save_intents("Gadget", "Gadgets").unwrap().is_empty());
        assert!(draft.save_intents("", "Gadgets").is_err());
    }

    #[test]
    fn rename_keeps_key_and_sets_plural() {
        let (_d, vault, id) = vault();
        let draft = TypeDraft::load(&vault, &id).unwrap();
        let intents = draft.save_intents("Dish", "").unwrap();
        apply_in_order(&vault, &intents).unwrap();
        assert_eq!(names(&vault, &id), ("Dish".into(), "Dishs".into()));
        let doc = vault.get_object(&id).unwrap().unwrap();
        assert_eq!(db_core::model::type_key_of(&doc).as_deref(), Some("gadget"));

        let draft = TypeDraft::load(&vault, &id).unwrap();
        apply_in_order(&vault, &draft.save_intents("Dish", "Dishes").unwrap()).unwrap();
        assert_eq!(names(&vault, &id), ("Dish".into(), "Dishes".into()));

        // Renaming with the old plural still in its field: the plural follows the name.
        let draft = TypeDraft::load(&vault, &id).unwrap();
        apply_in_order(&vault, &draft.save_intents("Meal", "Dishes").unwrap()).unwrap();
        assert_eq!(names(&vault, &id), ("Meal".into(), "Meals".into()));
    }

    #[test]
    fn system_type_refuses_rename_but_takes_plural() {
        let (_d, vault, _) = vault();
        let collection = vault
            .type_object_by_key(SPACE, "collection")
            .unwrap()
            .expect("collection system type");
        assert!(db_core::model::type_is_system(&collection));
        let draft = TypeDraft::load(&vault, &collection.id).unwrap();
        let err = apply_in_order(&vault, &draft.save_intents("Memo", "").unwrap());
        assert!(err.is_err(), "System type renamed");
        assert_eq!(names(&vault, &collection.id).0, draft.name);
        apply_in_order(
            &vault,
            &draft.save_intents(&draft.name, "Many collections").unwrap(),
        )
        .unwrap();
        assert_eq!(names(&vault, &collection.id).1, "Many collections");
    }

    #[test]
    fn dirty_only_when_something_would_be_lost() {
        let (_d, vault, id) = vault();
        let draft = TypeDraft::load(&vault, &id).unwrap();
        assert!(!draft.is_dirty(&vault, "Gadget", "Gadgets", "").unwrap());
        assert!(draft.is_dirty(&vault, "Gizmo", "Gadgets", "").unwrap());
        assert!(draft.is_dirty(&vault, "", "Gadgets", "").unwrap());
        vault.set_type_description_visible(&id, false).unwrap();
        assert!(draft.is_dirty(&vault, "Gadget", "Gadgets", "").unwrap());
    }

    #[test]
    fn revert_restores_layout_and_description() {
        let (_d, vault, id) = vault();
        let draft = TypeDraft::load(&vault, &id).unwrap();
        vault
            .set_type_layout_settings(
                &id,
                &TypeLayoutSettings {
                    layout: ObjectLayout::Profile,
                    header_position: HeaderPosition::Right,
                    properties_view: PropertiesViewMode::List,
                    full_width: true,
                },
            )
            .unwrap();
        vault.set_type_description_visible(&id, false).unwrap();
        apply_in_order(&vault, &draft.revert_intents()).unwrap();
        assert_eq!(vault.type_layout_settings(&id).unwrap(), draft.layout);
        assert!(vault.type_description_visible(&id).unwrap());
    }
}
