//! Sprint 44 — type and property UI intents (`CVS.SCM.110` / `CVS.SCM.240`).

use db_core::{
    model::{property_format_slug, type_name},
    PropertyFormat, PropertySection, PropertyValue, QueryCapability, VaultError, VaultManager,
};
use serde::{Deserialize, Serialize};

/// Schema mutations driven from `cvs-scm.slint` / `ui/schema/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "schema_intent", rename_all = "snake_case")]
pub enum SchemaIntent {
    CreateProperty {
        space_id: String,
        name: String,
        format: PropertyFormat,
        allowed_type_ids: Vec<String>,
    },
    RenameProperty {
        property_id: String,
        name: String,
    },
    SetPropertyDefault {
        property_id: String,
        value: Option<PropertyValue>,
        max_values: Option<u32>,
    },
    AddOption {
        property_id: String,
        name: String,
        color: String,
    },
    RenameOption {
        option_id: String,
        name: String,
    },
    RecolorOption {
        option_id: String,
        color: String,
    },
    ReorderOptions {
        property_id: String,
        ordered: Vec<String>,
    },
    DeleteOption {
        option_id: String,
    },
    AttachPropertyToType {
        type_id: String,
        property_id: String,
        section: PropertySection,
        /// Insert position; `None` appends (legacy attach behaviour).
        #[serde(default)]
        index: Option<u32>,
    },
    RemovePropertyFromType {
        type_id: String,
        property_id: String,
    },
    BinProperty {
        property_id: String,
    },
    BinType {
        type_id: String,
        also_bin_objects: bool,
    },
    RestoreSchemaItem {
        id: String,
    },
    SetDefaultType {
        space_id: String,
        type_id: String,
    },
    SetTypeDefaultTemplate {
        type_id: String,
        template_id: Option<String>,
    },
    /// The Layout panel's four settings for a type (`SHL.RAL.320.206`-`204`). Applies
    /// to every object of the type; an object with its own layout keeps it. The
    /// Description switch (`SHL.RAL.320.205`) saves on its own.
    SetTypeLayout {
        type_id: String,
        layout: db_core::ObjectLayout,
        header_position: db_core::HeaderPosition,
        properties_view: db_core::PropertiesViewMode,
        full_width: bool,
    },
    /// Type name and plural (`SHL.RAL.310.201`). `None` leaves that one alone. Renaming
    /// changes the name, never the key; a System type refuses a new name. The plural
    /// is written after the name, since a rename resets it to the name plus "s".
    UpdateTypeNames {
        type_id: String,
        name: Option<String>,
        plural: Option<String>,
    },
    /// The Description switch (`SHL.RAL.320.205`) as an intent, so Cancel can undo it.
    SetTypeDescriptionVisible {
        type_id: String,
        visible: bool,
    },
}

/// Eleven Anytype property formats offered in the create dialog.
pub const ELEVEN_FORMATS: &[PropertyFormat] = &[
    PropertyFormat::Text,
    PropertyFormat::Number,
    PropertyFormat::Select,
    PropertyFormat::MultiSelect,
    PropertyFormat::Date,
    PropertyFormat::FilesMedia,
    PropertyFormat::Checkbox,
    PropertyFormat::Url,
    PropertyFormat::Email,
    PropertyFormat::Phone,
    PropertyFormat::Objects,
];

pub fn format_token(format: &PropertyFormat) -> &'static str {
    property_format_slug(format)
}

pub fn parse_format_token(token: &str) -> PropertyFormat {
    db_core::model::property_format_token(token)
}

pub fn apply_schema_intent(vault: &VaultManager, intent: &SchemaIntent) -> Result<(), VaultError> {
    match intent {
        SchemaIntent::CreateProperty {
            space_id,
            name,
            format,
            allowed_type_ids,
        } => {
            let key = slug_key(name);
            let created = vault.create_property_object(space_id, &key, name, format.clone())?;
            if !allowed_type_ids.is_empty() {
                vault.set_property_allowed_types(&created.id, allowed_type_ids)?;
            }
            Ok(())
        }
        SchemaIntent::RenameProperty { property_id, name } => {
            let _ = vault.rename_property_object(property_id, name)?;
            Ok(())
        }
        SchemaIntent::SetPropertyDefault {
            property_id,
            value,
            max_values,
        } => {
            let _ = vault.set_property_object_defaults(property_id, value.clone(), *max_values)?;
            Ok(())
        }
        SchemaIntent::AddOption {
            property_id,
            name,
            color,
        } => {
            let _ = vault.create_option_object(property_id, name, color)?;
            Ok(())
        }
        SchemaIntent::RenameOption { option_id, name } => {
            let _ = vault.rename_option_object(option_id, name)?;
            Ok(())
        }
        SchemaIntent::RecolorOption { option_id, color } => {
            let _ = vault.recolor_option_object(option_id, color)?;
            Ok(())
        }
        SchemaIntent::ReorderOptions {
            property_id,
            ordered,
        } => {
            let _ = vault.reorder_option_objects(property_id, ordered)?;
            Ok(())
        }
        SchemaIntent::DeleteOption { option_id } => vault.delete_option_object(option_id),
        SchemaIntent::AttachPropertyToType {
            type_id,
            property_id,
            section,
            index,
        } => vault.attach_property_to_type_section(type_id, property_id, *section, *index),
        SchemaIntent::RemovePropertyFromType {
            type_id,
            property_id,
        } => vault.remove_property_from_type_object(type_id, property_id),
        SchemaIntent::BinProperty { property_id } => {
            let _ = vault.move_object_to_bin(property_id)?;
            Ok(())
        }
        SchemaIntent::BinType {
            type_id,
            also_bin_objects,
        } => vault.bin_type_object(type_id, *also_bin_objects),
        SchemaIntent::RestoreSchemaItem { id } => vault.restore_schema_item(id),
        SchemaIntent::SetDefaultType { space_id, type_id } => {
            vault.set_space_default_type(space_id, type_id)
        }
        SchemaIntent::SetTypeDefaultTemplate {
            type_id,
            template_id,
        } => {
            let _ = vault.set_type_default_template_id(type_id, template_id.clone())?;
            Ok(())
        }
        SchemaIntent::SetTypeLayout {
            type_id,
            layout,
            header_position,
            properties_view,
            full_width,
        } => vault.set_type_layout_settings(
            type_id,
            &db_core::schema_tier::TypeLayoutSettings {
                layout: layout.clone(),
                header_position: header_position.clone(),
                properties_view: properties_view.clone(),
                full_width: *full_width,
            },
        ),
        SchemaIntent::UpdateTypeNames {
            type_id,
            name,
            plural,
        } => {
            let doc = vault
                .get_object(type_id)?
                .ok_or_else(|| VaultError::ObjectNotFound(type_id.clone()))?;
            if let Some(name) = name {
                let key = db_core::model::type_key_of(&doc).unwrap_or_else(|| doc.id.clone());
                vault.update_object_type(doc.space_id.as_str(), &key, Some(name), None)?;
            }
            if let Some(plural) = plural {
                vault.set_type_plural_name(type_id, plural)?;
            }
            Ok(())
        }
        SchemaIntent::SetTypeDescriptionVisible { type_id, visible } => {
            vault.set_type_description_visible(type_id, *visible)
        }
    }
}

/// `SHL.RAL.260.204` (Duplicate): the same format, options and allowed types under a new
/// name. The copy is on no type yet. Returns its id.
pub fn duplicate_property(vault: &VaultManager, property_id: &str) -> Result<String, VaultError> {
    let doc = vault
        .get_object(property_id)?
        .ok_or_else(|| VaultError::ObjectNotFound(property_id.to_string()))?;
    let record = vault.library_record_from_property_object(&doc)?;
    let taken: Vec<String> = vault
        .list_library_properties(&doc.space_id, true)?
        .into_iter()
        .map(|p| p.key)
        .collect();
    let base = format!("{} copy", record.name);
    let name = (1..)
        .map(|n| {
            if n == 1 {
                base.clone()
            } else {
                format!("{base} {n}")
            }
        })
        .find(|name| !taken.contains(&slug_key(name)))
        .unwrap_or(base);
    let copy =
        vault.create_property_object(&doc.space_id, &slug_key(&name), &name, record.format)?;
    if record.date_includes_time {
        vault.set_property_date_includes_time(&copy.id, true)?;
    }
    let allowed = db_core::model::read_id_list_prop(&doc, "allowed_type_ids");
    if !allowed.is_empty() {
        vault.set_property_allowed_types(&copy.id, &allowed)?;
    }
    for option in record.options {
        vault.create_option_object(&copy.id, &option.name, &option.color_token)?;
    }
    Ok(copy.id)
}

fn slug_key(name: &str) -> String {
    let key: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if key.is_empty() {
        "property".to_string()
    } else {
        key
    }
}

/// One Types & Properties catalog row for types or properties.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaListRow {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub object_count: i32,
    pub usage: String,
    pub binned: bool,
    pub format: String,
    /// `"system"` (locked) or `"user"`. The hidden default flag is never shown.
    pub tier: String,
}

fn tier_slug(vault: &VaultManager, object_id: &str, system_by_key: bool) -> String {
    let tier = vault
        .get_object(object_id)
        .ok()
        .flatten()
        .and_then(|doc| db_core::schema_tier::schema_tier(&doc));
    match tier {
        Some(db_core::schema_tier::SchemaTier::System) => "system".into(),
        Some(db_core::schema_tier::SchemaTier::User) => "user".into(),
        None if system_by_key => "system".into(),
        None => "user".into(),
    }
}

/// Content model pages list User items first, then System (CVS.SCM.210.110 / 230.110).
fn user_first(rows: &mut [SchemaListRow]) {
    rows.sort_by_key(|row| row.tier == "system");
}

pub fn content_model_type_rows(
    vault: &VaultManager,
    space_id: &str,
) -> Result<Vec<SchemaListRow>, VaultError> {
    let mut rows = Vec::new();
    for record in vault.list_type_library(space_id, true)? {
        if vault.type_is_hidden_key(space_id, &record.type_key) {
            continue;
        }
        let type_id = format!("{space_id}-type-{}", record.type_key);
        let count = vault.type_object_count(space_id, &record.type_key)? as i32;
        let tier = tier_slug(
            vault,
            &type_id,
            db_core::schema_tier::is_system_type_key(&record.type_key),
        );
        rows.push(SchemaListRow {
            tier,
            id: type_id,
            name: record.singular_name,
            detail: record.type_key,
            object_count: count,
            usage: format!("objects:{count}"),
            binned: record.hidden,
            format: String::new(),
        });
    }
    user_first(&mut rows);
    Ok(rows)
}

pub fn content_model_property_rows(
    vault: &VaultManager,
    space_id: &str,
) -> Result<Vec<SchemaListRow>, VaultError> {
    let mut rows = Vec::new();
    let types = vault.type_objects(space_id)?;
    let objects = vault.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;
    for record in vault.list_library_properties(space_id, true)? {
        if vault.property_is_hidden_key(space_id, &record.key) {
            continue;
        }
        let usage =
            VaultManager::property_usage_among(&record.property_id, &record.key, &types, &objects);
        let type_names: Vec<String> = usage
            .type_ids
            .iter()
            .filter_map(|id| {
                vault
                    .get_object(id)
                    .ok()
                    .flatten()
                    .map(|type_doc| type_name(&type_doc))
            })
            .collect();
        let used_types = if type_names.is_empty() {
            record.used_by_types.join(",")
        } else {
            type_names.join(",")
        };
        let tier = tier_slug(
            vault,
            &record.property_id,
            db_core::schema_tier::is_system_property_key(&record.key),
        );
        rows.push(SchemaListRow {
            tier,
            id: record.property_id,
            name: record.name,
            detail: record.key,
            object_count: usage.object_count as i32,
            usage: format!("objects:{}|types:{used_types}", usage.object_count),
            binned: record.hidden,
            format: property_format_slug(&record.format).to_string(),
        });
    }
    user_first(&mut rows);
    Ok(rows)
}
