//! Dewey: `MKT.TPK.210.202.DSK` — quick-add type packs.
//!
//! A type pack is a bundle of types and properties for one use case. Installing it
//! adds them to a Space in one step and reuses any the Space already has, so nothing
//! is duplicated. Removing it hides only what the pack added and keeps every stored
//! value (`ENG.VLT.230.204.COR`). Pack types and properties are User entries, never
//! System ones.

use crate::error::InstalledSurfaceError;
use crate::space::{public_text, record_installed_pack, set_public_text};
use db_core::{
    LibraryPropertyDraft, ObjectType, PropertyFormat, QueryCapability, SelectOptionPill,
    VaultError, VaultManager,
};
use serde::{Deserialize, Serialize};

/// First-party Media library pack (Book, Movie).
pub const MEDIA_LIBRARY_PACK_ID: &str = "pack-media-library";
const MEDIA_LIBRARY_JSON: &str = include_str!("../../../packs/pack-media-library/type-pack.json");
/// First-party Freelance & 1099 Financial Ops pack (Time block, Invoice, Transaction,
/// Receipt). Plugins that need these types name it in `[requires] packs` (`MKT.TPK.210.203.DSK`).
pub const FREELANCE_OPS_PACK_ID: &str = "pack-freelance-ops";
const FREELANCE_OPS_JSON: &str = include_str!("../../../packs/pack-freelance-ops/type-pack.json");
/// First-party Time blocking pack: Start date (`ENG.VLT.320.290.COR`) and End date
/// (`ENG.VLT.320.291.COR`), with time, on Task and Time block. Tempo names it in
/// `[requires] packs` (CNTRL-F-061, #318).
pub const TIME_BLOCKING_PACK_ID: &str = "pack-time-blocking";
const TIME_BLOCKING_JSON: &str = include_str!("../../../packs/pack-time-blocking/type-pack.json");

/// One property a pack brings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypePackProperty {
    pub name: String,
    pub format: PropertyFormat,
    #[serde(default)]
    pub options: Vec<TypePackOption>,
    /// Date properties only: store a time with the date. A property the Space already
    /// has keeps its own setting.
    #[serde(default)]
    pub includes_time: bool,
}

/// One choice in a Select or Multi-select pack property.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypePackOption {
    pub name: String,
    #[serde(default = "default_option_color")]
    pub color: String,
}

fn default_option_color() -> String {
    "color-label-gray".to_string()
}

/// One type a pack brings, with the names of the properties it shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypePackType {
    pub name: String,
    #[serde(default)]
    pub properties: Vec<String>,
}

/// A bundle of types and properties, read from a pack's `type-pack.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypePack {
    pub pack_id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub properties: Vec<TypePackProperty>,
    #[serde(default)]
    pub types: Vec<TypePackType>,
}

impl TypePack {
    pub fn from_json(json: &str) -> Result<Self, InstalledSurfaceError> {
        let pack: TypePack = serde_json::from_str(json)
            .map_err(|err| InstalledSurfaceError::Invalid(format!("type pack: {err}")))?;
        if pack.pack_id.trim().is_empty() {
            return Err(InstalledSurfaceError::Invalid(
                "type pack has no pack_id".to_string(),
            ));
        }
        for ty in &pack.types {
            for prop in &ty.properties {
                if !pack.properties.iter().any(|p| p.name == *prop) {
                    return Err(InstalledSurfaceError::Invalid(format!(
                        "type {} uses property {prop}, which the pack does not define",
                        ty.name
                    )));
                }
            }
        }
        Ok(pack)
    }
}

/// The first-party Media library pack.
pub fn media_library_pack() -> TypePack {
    TypePack::from_json(MEDIA_LIBRARY_JSON).expect("bundled media library pack is valid")
}

/// The first-party Freelance & 1099 Financial Ops pack.
pub fn freelance_ops_pack() -> TypePack {
    TypePack::from_json(FREELANCE_OPS_JSON).expect("bundled freelance ops pack is valid")
}

/// The first-party Time blocking pack.
pub fn time_blocking_pack() -> TypePack {
    TypePack::from_json(TIME_BLOCKING_JSON).expect("bundled time blocking pack is valid")
}

/// First-party type packs offered in the Marketplace Packs tab.
pub fn first_party_type_packs() -> Vec<TypePack> {
    vec![
        media_library_pack(),
        freelance_ops_pack(),
        time_blocking_pack(),
    ]
}

/// What one install did. Keys are type and property keys.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypePackInstall {
    pub pack_id: String,
    pub added_types: Vec<String>,
    pub reused_types: Vec<String>,
    pub added_properties: Vec<String>,
    pub reused_properties: Vec<String>,
    /// Properties the Space already has under the same name with another format.
    /// The Space keeps its own; the pack skips them.
    pub skipped_properties: Vec<String>,
    /// Date properties the pack wants with a time that the Space already has without
    /// one. The Space keeps its own setting; the pack still attaches them.
    pub kept_without_time: Vec<String>,
}

impl TypePackInstall {
    /// Short text for the Marketplace status line.
    pub fn summary(&self) -> String {
        let mut out = format!(
            "{}: added {} types, {} properties",
            self.pack_id,
            self.added_types.len(),
            self.added_properties.len()
        );
        let reused: Vec<&str> = self
            .reused_types
            .iter()
            .chain(self.reused_properties.iter())
            .map(String::as_str)
            .collect();
        if !reused.is_empty() {
            out.push_str(&format!("; reused {}", reused.join(", ")));
        }
        if !self.skipped_properties.is_empty() {
            out.push_str(&format!(
                "; skipped {} (format differs)",
                self.skipped_properties.join(", ")
            ));
        }
        if !self.kept_without_time.is_empty() {
            out.push_str(&format!(
                "; kept {} without time",
                self.kept_without_time.join(", ")
            ));
        }
        out
    }
}

/// What one removal hid.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypePackRemoval {
    pub pack_id: String,
    pub hidden_types: Vec<String>,
    pub hidden_properties: Vec<String>,
}

pub(crate) fn slug(name: &str) -> String {
    let key: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if key.is_empty() {
        "custom_field".to_string()
    } else {
        key
    }
}

const PACK_KEY: &str = "pack_id";
const PACK_VERSION_KEY: &str = "version";
const ADDED_TYPES_KEY: &str = "added_types";
const ADDED_PROPERTIES_KEY: &str = "added_properties";
const PACK_STATE_KEY: &str = "pack_state";

/// Installs a type pack into a Space. Running it twice changes nothing.
pub fn install_type_pack(
    vault: &VaultManager,
    space_id: &str,
    pack: &TypePack,
) -> Result<TypePackInstall, InstalledSurfaceError> {
    let mut report = TypePackInstall {
        pack_id: pack.pack_id.clone(),
        ..Default::default()
    };
    let previous = pack_record(vault, space_id, &pack.pack_id)?;
    let previously_added = |key: &str, field: &str| {
        previous
            .as_ref()
            .and_then(|doc| public_text(doc, field))
            .map(|list| list.split(',').any(|k| k == key))
            .unwrap_or(false)
    };

    // Types first, so properties can attach to them.
    let library = vault.list_type_library(space_id, true)?;
    for ty in &pack.types {
        let key = slug(&ty.name);
        let existing = library.iter().find(|row| {
            row.type_key == key || row.singular_name.eq_ignore_ascii_case(ty.name.trim())
        });
        match existing {
            Some(row) if row.hidden => {
                vault.restore_type(space_id, &row.type_key)?;
                push_unique(&mut report.added_types, &row.type_key);
            }
            Some(row) if previously_added(&row.type_key, ADDED_TYPES_KEY) => {
                push_unique(&mut report.added_types, &row.type_key);
            }
            Some(row) => push_unique(&mut report.reused_types, &row.type_key),
            None => {
                vault.create_custom_type(space_id, ty.name.trim(), Vec::new())?;
                push_unique(&mut report.added_types, &key);
            }
        }
    }
    let type_key_for = |name: &str| -> String {
        let key = slug(name);
        library
            .iter()
            .find(|row| row.type_key == key || row.singular_name.eq_ignore_ascii_case(name.trim()))
            .map(|row| row.type_key.clone())
            .unwrap_or(key)
    };

    for prop in &pack.properties {
        let key = slug(&prop.name);
        let used_by: Vec<String> = pack
            .types
            .iter()
            .filter(|ty| ty.properties.iter().any(|p| p == &prop.name))
            .map(|ty| type_key_for(&ty.name))
            .collect();
        let existing = vault.library_property(space_id, &key)?;
        match existing {
            Some(record) if record.format != prop.format => {
                push_unique(&mut report.skipped_properties, &key);
                continue;
            }
            Some(record) => {
                if prop.includes_time
                    && prop.format == PropertyFormat::Date
                    && !record.date_includes_time
                {
                    push_unique(&mut report.kept_without_time, &key);
                }
                if record.hidden {
                    vault.restore_property(space_id, &key)?;
                    push_unique(&mut report.added_properties, &key);
                } else if previously_added(&key, ADDED_PROPERTIES_KEY) {
                    push_unique(&mut report.added_properties, &key);
                } else {
                    push_unique(&mut report.reused_properties, &key);
                }
            }
            None => push_unique(&mut report.added_properties, &key),
        }
        // Defines a new property, or attaches the existing one and adds any missing options.
        vault.define_library_property(
            space_id,
            LibraryPropertyDraft {
                name: prop.name.trim().to_string(),
                format: prop.format.clone(),
                options: prop
                    .options
                    .iter()
                    .map(|opt| SelectOptionPill {
                        option_id: String::new(),
                        name: opt.name.clone(),
                        color_token: opt.color.clone(),
                    })
                    .collect(),
                date_includes_time: prop.includes_time && prop.format == PropertyFormat::Date,
                allowed_type_keys: Vec::new(),
                display_format: None,
                type_keys: used_by,
            },
        )?;
    }

    write_pack_record(vault, space_id, pack, &report, previous.as_ref())?;
    record_installed_pack(vault, space_id, &pack.pack_id)?;
    Ok(report)
}

/// Removes a type pack: hides the types and properties it added and keeps all objects
/// and stored values. Types and properties the Space already had stay as they are.
pub fn uninstall_type_pack(
    vault: &VaultManager,
    space_id: &str,
    pack_id: &str,
) -> Result<TypePackRemoval, InstalledSurfaceError> {
    let record = pack_record(vault, space_id, pack_id)?
        .filter(|doc| public_text(doc, PACK_STATE_KEY) == Some("installed"))
        .ok_or_else(|| InstalledSurfaceError::Invalid(format!("{pack_id} is not installed")))?;
    let list = |field: &str| -> Vec<String> {
        public_text(&record, field)
            .unwrap_or("")
            .split(',')
            .filter(|k| !k.is_empty())
            .map(str::to_string)
            .collect()
    };
    let mut removal = TypePackRemoval {
        pack_id: pack_id.to_string(),
        ..Default::default()
    };
    for key in list(ADDED_TYPES_KEY) {
        match vault.uninstall_type(space_id, &key) {
            Ok(()) => removal.hidden_types.push(key),
            Err(VaultError::TypeNotFound { .. }) => {}
            Err(err) => return Err(err.into()),
        }
    }
    for key in list(ADDED_PROPERTIES_KEY) {
        vault.uninstall_property(space_id, &key)?;
        removal.hidden_properties.push(key);
    }
    set_public_text(vault, &record.id, PACK_STATE_KEY, "removed")?;
    forget_installed_pack(vault, space_id, pack_id)?;
    Ok(removal)
}

/// Pack ids installed in a Space and not removed.
pub fn installed_type_packs(
    vault: &VaultManager,
    space_id: &str,
) -> Result<Vec<String>, InstalledSurfaceError> {
    Ok(vault
        .list_spaces()?
        .into_iter()
        .find(|space| space.space_id == space_id)
        .map(|space| space.installed_packs)
        .unwrap_or_default())
}

fn push_unique(list: &mut Vec<String>, key: &str) {
    if !list.iter().any(|k| k == key) {
        list.push(key.to_string());
    }
}

fn pack_record(
    vault: &VaultManager,
    space_id: &str,
    pack_id: &str,
) -> Result<Option<db_core::ObjectDoc>, InstalledSurfaceError> {
    let docs = vault.query_objects(
        space_id,
        Some(&ObjectType::Pack),
        &[],
        Some(&QueryCapability::owner()),
    )?;
    Ok(docs
        .into_iter()
        .find(|doc| public_text(doc, PACK_KEY) == Some(pack_id)))
}

fn write_pack_record(
    vault: &VaultManager,
    space_id: &str,
    pack: &TypePack,
    report: &TypePackInstall,
    previous: Option<&db_core::ObjectDoc>,
) -> Result<(), InstalledSurfaceError> {
    let id = match previous {
        Some(doc) => doc.id.clone(),
        None => {
            vault
                .create_object(space_id, ObjectType::Pack, &pack.name, None)?
                .id
        }
    };
    set_public_text(vault, &id, PACK_KEY, &pack.pack_id)?;
    set_public_text(vault, &id, PACK_VERSION_KEY, &pack.version)?;
    set_public_text(vault, &id, ADDED_TYPES_KEY, &report.added_types.join(","))?;
    set_public_text(
        vault,
        &id,
        ADDED_PROPERTIES_KEY,
        &report.added_properties.join(","),
    )?;
    set_public_text(vault, &id, PACK_STATE_KEY, "installed")?;
    Ok(())
}

fn forget_installed_pack(
    vault: &VaultManager,
    space_id: &str,
    pack_id: &str,
) -> Result<(), InstalledSurfaceError> {
    let mut spaces = vault.list_spaces()?;
    if let Some(space) = spaces.iter_mut().find(|space| space.space_id == space_id) {
        space.installed_packs.retain(|id| id != pack_id);
        vault
            .indexer()
            .upsert_space(space)
            .map_err(VaultError::from)?;
    }
    Ok(())
}
