use crate::error::InstalledSurfaceError;
use db_core::{
    HeaderPosition, LayoutType, ObjectDoc, ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig,
    PropertiesViewMode, PropertyFormat, PropertyValue, QueryCapability, RegisteredProperty,
    SelectOptionPill, SpaceConfig, VaultError, VaultManager,
};
use std::collections::BTreeMap;

pub const PERSONAL_SPACE: &str = "space-personal-vault";

pub fn record_installed_pack(
    vault: &VaultManager,
    space_id: &str,
    pack_id: &str,
) -> Result<(), InstalledSurfaceError> {
    let mut spaces = vault.list_spaces()?;
    let space = spaces
        .iter_mut()
        .find(|space| space.space_id == space_id)
        .ok_or_else(|| InstalledSurfaceError::SpaceNotFound(space_id.to_string()))?;
    if !space.installed_packs.iter().any(|id| id == pack_id) {
        space.installed_packs.push(pack_id.to_string());
    }
    vault
        .indexer()
        .upsert_space(space)
        .map_err(VaultError::from)?;
    Ok(())
}

pub fn set_space_relay(
    vault: &VaultManager,
    space_id: &str,
    relay: &str,
) -> Result<SpaceConfig, InstalledSurfaceError> {
    let mut spaces = vault.list_spaces()?;
    let space = spaces
        .iter_mut()
        .find(|space| space.space_id == space_id)
        .ok_or_else(|| InstalledSurfaceError::SpaceNotFound(space_id.to_string()))?;
    space.relay_url = Some(relay.to_string());
    let saved = space.clone();
    vault
        .indexer()
        .upsert_space(&saved)
        .map_err(VaultError::from)?;
    Ok(saved)
}

pub fn write_type_layout(
    vault: &VaultManager,
    space_id: &str,
    layout: &ObjectTypeLayoutConfig,
    properties: &[RegisteredProperty],
) -> Result<(), InstalledSurfaceError> {
    for property in properties {
        let prop_doc = if let Some(existing) = vault
            .property_object_by_key(space_id, &property.key)
            .map_err(VaultError::from)?
        {
            existing
        } else {
            vault
                .create_property_object(
                    space_id,
                    &property.key,
                    &property.name,
                    property.format.clone(),
                )
                .map_err(VaultError::from)?
        };
        for (index, option) in property.options.iter().enumerate() {
            let option_id = if option.option_id.is_empty() {
                format!("{}-opt-{}", prop_doc.id, option.name)
            } else if option.option_id.starts_with(&prop_doc.id) {
                option.option_id.clone()
            } else {
                format!("{}-{}", prop_doc.id, option.option_id)
            };
            let order = format!(
                "{}0",
                char::from_u32(u32::from('a').saturating_add(index as u32)).unwrap_or('z')
            );
            let exists = vault
                .option_objects(&prop_doc.id)
                .map_err(VaultError::from)?
                .iter()
                .any(|doc| doc.id == option_id || doc.id.ends_with(&option.option_id));
            if !exists {
                let _ = vault
                    .create_option_object_with_id(
                        &option_id,
                        &prop_doc.id,
                        &option.name,
                        &option.color_token,
                        &order,
                    )
                    .map_err(VaultError::from)?;
            }
        }
        if vault
            .indexer()
            .schema_table_exists("space_properties")
            .map_err(VaultError::from)?
        {
            vault
                .indexer()
                .upsert_registered_property(property)
                .map_err(VaultError::from)?;
        }
    }
    vault
        .seed_type_object_for_layout(space_id, layout)
        .map_err(VaultError::from)?;
    if vault
        .indexer()
        .schema_table_exists("type_layouts")
        .map_err(VaultError::from)?
    {
        vault
            .indexer()
            .upsert_type_layout(space_id, layout)
            .map_err(VaultError::from)?;
    }
    Ok(())
}

pub fn text_property(space_id: &str, key: &str, name: &str) -> RegisteredProperty {
    property(space_id, key, name, PropertyFormat::Text, Vec::new())
}

pub fn number_property(space_id: &str, key: &str, name: &str) -> RegisteredProperty {
    property(space_id, key, name, PropertyFormat::Number, Vec::new())
}

pub fn select_property(
    space_id: &str,
    key: &str,
    name: &str,
    options: &[(&str, &str)],
) -> RegisteredProperty {
    let pills = options
        .iter()
        .map(|(option_name, color)| SelectOptionPill {
            option_id: format!("{key}-{option_name}"),
            name: (*option_name).to_string(),
            color_token: (*color).to_string(),
        })
        .collect();
    property(space_id, key, name, PropertyFormat::Select, pills)
}

fn property(
    space_id: &str,
    key: &str,
    name: &str,
    format: PropertyFormat,
    options: Vec<SelectOptionPill>,
) -> RegisteredProperty {
    RegisteredProperty {
        property_id: format!("{space_id}-prop-{key}"),
        space_id: space_id.to_string(),
        key: key.to_string(),
        name: name.to_string(),
        format,
        icon_token: "extension".to_string(),
        options,
        is_system: false,
    }
}

pub fn basic_layout(
    key: &str,
    singular: &str,
    plural: &str,
    layout_type: LayoutType,
    header: &[&str],
    panel: &[&str],
) -> ObjectTypeLayoutConfig {
    ObjectTypeLayoutConfig {
        object_type: ObjectType::Custom(key.to_string()),
        singular_name: singular.to_string(),
        plural_name: plural.to_string(),
        icon_token: "extension".to_string(),
        category: ObjectTypeCategory::MyType,
        layout_type,
        header_position: HeaderPosition::Left,
        properties_view: PropertiesViewMode::Line,
        full_width: false,
        template_ids: Vec::new(),
        header_properties: header.iter().map(|item| (*item).to_string()).collect(),
        panel_properties: panel.iter().map(|item| (*item).to_string()).collect(),
        hidden_properties: Vec::new(),
    }
}

pub fn ensure_labeled_object(
    vault: &VaultManager,
    space_id: &str,
    object_type: ObjectType,
    title: &str,
    surface_key: &str,
) -> Result<String, InstalledSurfaceError> {
    let existing = vault.query_objects(
        space_id,
        Some(&object_type),
        &[],
        Some(&QueryCapability::owner()),
    )?;
    if let Some(doc) = existing
        .into_iter()
        .find(|doc| public_text(doc, "surface_key") == Some(surface_key))
    {
        return Ok(doc.id);
    }
    let created = vault.create_object(space_id, object_type, title, Some("Active"))?;
    vault.set_object_property(&created.id, "surface_key", "text", surface_key, true)?;
    Ok(created.id)
}

pub fn set_public_text(
    vault: &VaultManager,
    object_id: &str,
    key: &str,
    value: &str,
) -> Result<(), InstalledSurfaceError> {
    vault.set_object_property(object_id, key, "text", value, true)?;
    Ok(())
}

pub fn set_private_text(
    vault: &VaultManager,
    object_id: &str,
    key: &str,
    value: &str,
) -> Result<(), InstalledSurfaceError> {
    vault.set_object_property(object_id, key, "text", value, false)?;
    Ok(())
}

pub fn copy_public_properties(
    vault: &VaultManager,
    object_id: &str,
    props: &BTreeMap<String, PropertyValue>,
) -> Result<(), InstalledSurfaceError> {
    for (key, value) in props {
        let (kind, raw) = property_binding(value);
        vault.set_object_property(object_id, key, kind, &raw, true)?;
    }
    Ok(())
}

pub fn public_text<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a str> {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
}

pub fn private_text<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a str> {
    doc.private_properties
        .get(key)
        .and_then(PropertyValue::as_text)
}

pub fn load_object(
    vault: &VaultManager,
    object_id: &str,
) -> Result<ObjectDoc, InstalledSurfaceError> {
    vault
        .get_object(object_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()).into())
}

fn property_binding(value: &PropertyValue) -> (&'static str, String) {
    match value {
        PropertyValue::Text(text) => ("text", text.clone()),
        PropertyValue::Number(number) => ("number", number.to_string()),
        PropertyValue::Boolean(flag) => (
            "checkbox",
            if *flag {
                "true".to_string()
            } else {
                "false".to_string()
            },
        ),
        PropertyValue::DateTime(timestamp) => ("date", timestamp.to_string()),
        PropertyValue::Select(selected) => ("select", selected.clone()),
        PropertyValue::MultiSelect(items) => ("text", items.join(",")),
        PropertyValue::Relation(object_id) => ("relation", object_id.clone()),
        PropertyValue::CidAttachment(cid) => ("text", cid.as_str().to_string()),
        PropertyValue::Objects(ids) => ("relation", ids.join(",")),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => {
            ("text", s.clone())
        }
        PropertyValue::Files(ids) => ("text", ids.join(",")),
        PropertyValue::MultiValueConflict(_) => ("text", String::new()),
    }
}

pub fn pack_cid(parts: &[&str]) -> db_core::Blake3Hash {
    db_core::Blake3Hash::from_bytes(parts.join("\n").as_bytes())
}

pub fn pack_signature(pack_id: &str) -> String {
    format!(
        "central:{}",
        db_core::Blake3Hash::from_bytes(pack_id.as_bytes()).as_str()
    )
}
