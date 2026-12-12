//! Plugin-contributed type library entries (`PLG.AIX.110.201.COR`, `ENG.VLT.230.204.COR`).

use std::collections::BTreeSet;

use crate::model::type_is_hidden;
use crate::model::type_object::layout_value;
use crate::types::{
    LibraryPropertyDraft, ObjectLayout, ObjectType, PropertyFormat, PropertyValue, QueryCapability,
    SelectOptionPill,
};
use crate::vault::{VaultError, VaultManager};

const REGISTRY_PREFIX: &str = "plugin.types.";
const ADDED_TYPES: &str = "added_types";
const ADDED_PROPERTIES: &str = "added_properties";
const REGISTRY_STATE: &str = "registry_state";

#[derive(Debug, Clone)]
pub struct ContributedTypeSpec {
    pub key: String,
    pub name: String,
    pub plural: String,
    pub icon: String,
    pub layout: ObjectLayout,
    pub property_keys: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ContributedPropertySpec {
    pub key: String,
    pub name: String,
    pub format: PropertyFormat,
    pub options: Vec<String>,
    pub type_keys: Vec<String>,
}

/// Registers contributed types and properties in every Space (idempotent).
pub fn register_plugin_types(
    vault: &VaultManager,
    plugin_id: &str,
    types: &[ContributedTypeSpec],
    properties: &[ContributedPropertySpec],
) -> Result<(), VaultError> {
    for space in vault.list_spaces()? {
        register_plugin_types_in_space(vault, &space.space_id, plugin_id, types, properties)?;
    }
    Ok(())
}

/// Hides types and properties this plugin added; objects and stored values stay.
pub fn unregister_plugin_types(
    vault: &VaultManager,
    plugin_id: &str,
    type_keys: &[String],
) -> Result<(), VaultError> {
    for space in vault.list_spaces()? {
        unregister_plugin_types_in_space(vault, &space.space_id, plugin_id, type_keys)?;
    }
    Ok(())
}

fn register_plugin_types_in_space(
    vault: &VaultManager,
    space_id: &str,
    plugin_id: &str,
    types: &[ContributedTypeSpec],
    properties: &[ContributedPropertySpec],
) -> Result<(), VaultError> {
    let mut report_types = Vec::new();
    let mut report_props = Vec::new();

    for prop in properties {
        let key = prop.key.trim();
        if key.is_empty() {
            continue;
        }
        let existing = vault.library_property(space_id, key)?;
        match existing {
            Some(record) if record.hidden => {
                vault.restore_property(space_id, key)?;
                push_unique(&mut report_props, key);
            }
            Some(_) => {}
            None => push_unique(&mut report_props, key),
        }
        vault.define_library_property(
            space_id,
            LibraryPropertyDraft {
                name: prop.name.clone(),
                format: prop.format.clone(),
                options: prop
                    .options
                    .iter()
                    .map(|name| SelectOptionPill {
                        option_id: String::new(),
                        name: name.clone(),
                        color_token: "color-label-gray".to_string(),
                    })
                    .collect(),
                date_includes_time: false,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: prop.type_keys.clone(),
            },
        )?;
    }

    for ty in types {
        let key = ty.key.trim();
        if key.is_empty() {
            continue;
        }
        let doc = ensure_contributed_type_object(
            vault,
            space_id,
            key,
            &ty.name,
            &ty.plural,
            &ty.icon,
            ty.layout,
            &ty.property_keys,
            false,
        )?;
        if type_is_hidden(&doc) {
            vault.set_type_object_hidden(&doc.id, false)?;
        }
        push_unique(&mut report_types, key);
    }

    write_registry_record(vault, space_id, plugin_id, &report_types, &report_props)?;
    Ok(())
}

fn unregister_plugin_types_in_space(
    vault: &VaultManager,
    space_id: &str,
    plugin_id: &str,
    _type_keys: &[String],
) -> Result<(), VaultError> {
    let Some(record) = registry_record(vault, space_id, plugin_id)? else {
        return Ok(());
    };
    let list = |field: &str| -> Vec<String> {
        read_text(&record, field)
            .unwrap_or_default()
            .split(',')
            .filter(|k| !k.is_empty())
            .map(str::to_string)
            .collect()
    };
    for key in list(ADDED_TYPES) {
        match vault.uninstall_type(space_id, &key) {
            Ok(()) => {}
            Err(VaultError::TypeNotFound { .. }) => {}
            Err(err) => return Err(err),
        }
    }
    for key in list(ADDED_PROPERTIES) {
        vault.uninstall_property(space_id, &key)?;
    }
    if let Ok(Some(doc)) = registry_record(vault, space_id, plugin_id) {
        vault.set_object_property(&doc.id, REGISTRY_STATE, "text", "hidden", false)?;
    }
    Ok(())
}

pub(crate) fn ensure_contributed_type_object(
    vault: &VaultManager,
    space_id: &str,
    key: &str,
    name: &str,
    plural: &str,
    icon: &str,
    layout: ObjectLayout,
    property_keys: &[String],
    is_system: bool,
) -> Result<crate::types::ObjectDoc, VaultError> {
    if let Some(existing) = vault.type_object_by_key(space_id, key)? {
        return vault.apply_local(&existing.id, |managed| {
            managed.set_property(false, "name", PropertyValue::Text(name.to_string()))?;
            managed.set_property(false, "title", PropertyValue::Text(name.to_string()))?;
            managed.set_property(
                false,
                "plural_name",
                PropertyValue::Text(plural.to_string()),
            )?;
            managed.set_property(false, "icon", PropertyValue::Text(icon.to_string()))?;
            managed.set_property(false, "layout", layout_value(&layout))?;
            managed.set_property(false, "is_system", PropertyValue::Boolean(is_system))?;
            managed.set_property(false, "hidden", PropertyValue::Boolean(false))?;
            let panel: Vec<String> = property_keys.to_vec();
            managed.set_property(false, "panel_properties", PropertyValue::Objects(panel))?;
            Ok(())
        });
    }
    let created = vault.create_type_object(space_id, key, name, plural, layout)?;
    vault.apply_local(&created.id, |managed| {
        managed.set_property(false, "icon", PropertyValue::Text(icon.to_string()))?;
        managed.set_property(false, "is_system", PropertyValue::Boolean(is_system))?;
        managed.set_property(false, "hidden", PropertyValue::Boolean(false))?;
        let panel: Vec<String> = property_keys.to_vec();
        managed.set_property(false, "panel_properties", PropertyValue::Objects(panel))?;
        Ok(())
    })
}

fn registry_record(
    vault: &VaultManager,
    space_id: &str,
    plugin_id: &str,
) -> Result<Option<crate::types::ObjectDoc>, VaultError> {
    let surface = format!("{REGISTRY_PREFIX}{plugin_id}");
    let docs = vault.query_objects(
        space_id,
        Some(&ObjectType::Connector),
        &[],
        Some(&QueryCapability::owner()),
    )?;
    Ok(docs.into_iter().find(|d| {
        d.public_properties
            .get("surface_key")
            .and_then(PropertyValue::as_text)
            == Some(surface.as_str())
    }))
}

fn write_registry_record(
    vault: &VaultManager,
    space_id: &str,
    plugin_id: &str,
    types: &[String],
    properties: &[String],
) -> Result<(), VaultError> {
    let id = match registry_record(vault, space_id, plugin_id)? {
        Some(doc) => doc.id,
        None => {
            let doc = vault.create_object(space_id, ObjectType::Connector, plugin_id, None)?;
            vault.set_object_property(
                &doc.id,
                "surface_key",
                "text",
                &format!("{REGISTRY_PREFIX}{plugin_id}"),
                true,
            )?;
            doc.id
        }
    };
    vault.set_object_property(&id, REGISTRY_STATE, "text", "registered", false)?;
    vault.set_object_property(&id, ADDED_TYPES, "text", &types.join(","), false)?;
    vault.set_object_property(&id, ADDED_PROPERTIES, "text", &properties.join(","), false)?;
    Ok(())
}

fn read_text(doc: &crate::types::ObjectDoc, key: &str) -> Option<String> {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
        .map(str::to_string)
}

fn push_unique(list: &mut Vec<String>, key: &str) {
    if !list.iter().any(|k| k == key) {
        list.push(key.to_string());
    }
}

pub fn parse_property_format(raw: &str) -> PropertyFormat {
    match raw.trim().to_ascii_lowercase().as_str() {
        "number" => PropertyFormat::Number,
        "long_text" | "long-text" => PropertyFormat::LongText,
        "select" => PropertyFormat::Select,
        "checkbox" => PropertyFormat::Checkbox,
        "objects" | "object" => PropertyFormat::Objects,
        _ => PropertyFormat::Text,
    }
}

pub fn parse_layout(raw: &str) -> ObjectLayout {
    ObjectLayout::parse(raw).unwrap_or(ObjectLayout::Basic)
}
