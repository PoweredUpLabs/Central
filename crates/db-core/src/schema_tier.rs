//! System and User tiers for types and properties.
//!
//! Dewey: `ENG.VLT.300.201.COR`.
//!
//! People see two tiers only:
//! - **System**: the app needs it to run. Locked: no delete, rename or format change.
//! - **User**: everything else, deletable and renamable.
//!
//! `is_default` is a hidden backend flag on User types and properties that ship
//! pre-installed in a new Space (Anytype's "pre-installed" model). It is never a
//! third tier in the UI. Source of truth: `docs/types-and-properties/types.md` and
//! `properties.md` (class `system`).

use crate::model::values::read_bool_prop;
use crate::model::{property_is_system, property_key_of, type_is_system, type_key_of};
use crate::types::{ObjectDoc, ObjectType, PropertyValue};
use crate::vault::{VaultError, VaultManager};

/// Stored flag: a User type or property that ships pre-installed.
pub const DEFAULT_FLAG: &str = "is_default";

/// Keys of System types that exist in code today (class `system` in `types.md`).
///
/// Note (`note`) is a User type with the `is_default` flag; there is no Page type
/// (`CNTRL-F-034`).
pub const SYSTEM_TYPE_KEYS: &[&str] = &[
    "collection",
    "file",
    "image",
    "query",
    "system/connector",
    "system/member",
    "system/option",
    "system/pack",
    "system/property",
    "system/share_grant",
    "system/template",
    "system/type",
    "system/view",
];

pub fn is_system_type_key(key: &str) -> bool {
    SYSTEM_TYPE_KEYS.contains(&key)
}

pub fn is_system_property_key(key: &str) -> bool {
    crate::catalog::is_catalog_system_property_key(key)
}

/// The two tiers people see.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaTier {
    System,
    User,
}

/// Tier of a type or property object; `None` for any other object.
pub fn schema_tier(doc: &ObjectDoc) -> Option<SchemaTier> {
    let system = match doc.object_type {
        ObjectType::TypeObject => type_is_system(doc),
        ObjectType::PropertyObject => property_is_system(doc),
        _ => return None,
    };
    Some(if system {
        SchemaTier::System
    } else {
        SchemaTier::User
    })
}

/// Hidden flag: a User type or property that shipped pre-installed.
pub fn is_shipped_default(doc: &ObjectDoc) -> bool {
    read_bool_prop(doc, DEFAULT_FLAG)
}

/// A change that System types and properties refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemaChange {
    Delete,
    Rename,
    FormatChange,
    LayoutChange,
    TierChange,
}

impl SchemaChange {
    fn verb(self) -> &'static str {
        match self {
            Self::Delete => "deleted",
            Self::Rename => "renamed",
            Self::FormatChange => "given a new format",
            Self::LayoutChange => "given a new layout",
            Self::TierChange => "moved out of System",
        }
    }
}

/// Property keys on a type or property object that a generic write would
/// treat as a locked change.
fn locked_change_for_key(key: &str) -> Option<SchemaChange> {
    match key {
        "name" | "title" | "key" => Some(SchemaChange::Rename),
        "format" => Some(SchemaChange::FormatChange),
        "layout" | "header_position" | "properties_view" | "full_width" => {
            Some(SchemaChange::LayoutChange)
        }
        "is_system" | DEFAULT_FLAG => Some(SchemaChange::TierChange),
        _ => None,
    }
}

fn item_label(doc: &ObjectDoc) -> String {
    let kind = if doc.object_type == ObjectType::TypeObject {
        "type"
    } else {
        "property"
    };
    format!("{} {kind}", doc.title())
}

impl VaultManager {
    /// The one lock check. Refuses `change` on a System type or property.
    pub fn reject_locked_schema_change(
        &self,
        object_id: &str,
        change: SchemaChange,
    ) -> Result<(), VaultError> {
        let Some(doc) = self.get_object(object_id)? else {
            return Ok(());
        };
        self.reject_locked_schema_doc(&doc, change)
    }

    pub(crate) fn reject_locked_schema_doc(
        &self,
        doc: &ObjectDoc,
        change: SchemaChange,
    ) -> Result<(), VaultError> {
        if schema_tier(doc) == Some(SchemaTier::System) {
            return Err(VaultError::SchemaLocked {
                item: item_label(doc),
                change: change.verb(),
            });
        }
        Ok(())
    }

    /// Generic property writes on a type or property object: refuse renames,
    /// format changes and tier flips on System items. Tier flags can't be
    /// written through the generic path on any schema item.
    pub(crate) fn reject_locked_schema_write(
        &self,
        object_id: &str,
        prop_key: &str,
        value: Option<&PropertyValue>,
    ) -> Result<(), VaultError> {
        let Some(change) = locked_change_for_key(prop_key) else {
            return Ok(());
        };
        let Some(doc) = self.get_object(object_id)? else {
            return Ok(());
        };
        let Some(tier) = schema_tier(&doc) else {
            return Ok(());
        };
        if change == SchemaChange::TierChange {
            return Err(VaultError::SchemaLocked {
                item: item_label(&doc),
                change: "moved between System and User",
            });
        }
        if tier == SchemaTier::User {
            return Ok(());
        }
        // Writing the same name back is not a rename.
        if change == SchemaChange::Rename {
            if let Some(PropertyValue::Text(next)) = value {
                if next.trim() == doc.title().trim() {
                    return Ok(());
                }
            }
        }
        // Writing the same layout setting back changes nothing.
        if change == SchemaChange::LayoutChange {
            let same = match value {
                Some(PropertyValue::Text(next)) => {
                    crate::model::values::read_string_prop(&doc, prop_key).as_deref()
                        == Some(next.as_str())
                }
                Some(PropertyValue::Boolean(next)) => {
                    crate::model::values::read_bool_prop(&doc, prop_key) == *next
                }
                _ => false,
            };
            if same {
                return Ok(());
            }
        }
        self.reject_locked_schema_doc(&doc, change)
    }

    /// Bring a Space's type and property objects in line with the two tiers:
    /// known System keys are locked; anything else still flagged System was
    /// shipped by an older seed, so it becomes a User item with the default flag.
    /// Items people made (never flagged System) are left alone.
    ///
    /// Also renames System properties to their catalog name and merges the four
    /// older alias keys (`created`, `modified`, `modified_by`, `last_opened`)
    /// into their canonical System properties without losing type references.
    pub fn reconcile_schema_tiers(&self, space_id: &str) -> Result<(), VaultError> {
        if space_id != crate::store::account::ACCOUNT_SPACE_ID {
            self.merge_legacy_property_aliases(space_id)?;
            self.ensure_system_property_objects(space_id)?;
            self.migrate_page_to_note(space_id)?;
            self.fold_profile_types(space_id)?;
        }
        for doc in self.type_objects(space_id)? {
            let key = type_key_of(&doc).unwrap_or_default();
            self.reconcile_one(&doc, is_system_type_key(&key), type_is_system(&doc))?;
        }
        for doc in self.property_objects(space_id)? {
            let key = property_key_of(&doc).unwrap_or_default();
            let should_be_system = is_system_property_key(&key);
            self.reconcile_one(&doc, should_be_system, property_is_system(&doc))?;
            if should_be_system {
                if let Some(seed) = crate::catalog::property_seed_by_key(&key) {
                    let current_name = crate::model::property_name_of(&doc);
                    let current_hidden = crate::model::property_is_hidden(&doc);
                    if current_name != seed.name || current_hidden != seed.hidden {
                        self.apply_local(&doc.id, |managed| {
                            managed.set_property(
                                false,
                                "name",
                                PropertyValue::Text(seed.name.to_string()),
                            )?;
                            managed.set_property(
                                false,
                                "title",
                                PropertyValue::Text(seed.name.to_string()),
                            )?;
                            managed.set_property(
                                false,
                                "hidden",
                                PropertyValue::Boolean(seed.hidden),
                            )?;
                            Ok(())
                        })?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Idempotent migration for `CNTRL-F-034`:
    /// - Rename a legacy "Page / Note" type object to "Note" / "Notes" (User default).
    /// - Rewrite any `ObjectType::Page` objects in the Space to `ObjectType::Note`.
    /// - Bin any separate `"page"` type object so no Page type remains active.
    fn migrate_page_to_note(&self, space_id: &str) -> Result<(), VaultError> {
        let mut has_note = false;
        let mut page_type_id: Option<String> = None;
        for doc in self.type_objects(space_id)? {
            let key = type_key_of(&doc).unwrap_or_default();
            if key == "note" {
                has_note = true;
                let name = crate::model::type_name(&doc);
                if name.eq_ignore_ascii_case("page / note") {
                    self.apply_local(&doc.id, |managed| {
                        managed.set_property(false, "name", PropertyValue::Text("Note".into()))?;
                        managed.set_property(false, "title", PropertyValue::Text("Note".into()))?;
                        managed.set_property(
                            false,
                            "plural_name",
                            PropertyValue::Text("Notes".into()),
                        )?;
                        managed.set_property(false, "is_system", PropertyValue::Boolean(false))?;
                        managed.set_property(false, DEFAULT_FLAG, PropertyValue::Boolean(true))?;
                        Ok(())
                    })?;
                }
            } else if key == "page" {
                page_type_id = Some(doc.id.clone());
            }
        }

        // Move any existing Page objects over to Note without losing data.
        let owner = crate::QueryCapability::owner();
        let page_objects =
            self.query_objects(space_id, Some(&ObjectType::Page), &[], Some(&owner))?;
        if !page_objects.is_empty() && !has_note {
            let _ = self.ensure_type_object(space_id, &ObjectType::Note);
        }
        for obj in page_objects {
            self.change_object_type(&obj.id, ObjectType::Note)?;
        }

        if let Some(page_id) = page_type_id {
            self.apply_local(&page_id, |managed| {
                managed.set_property(false, "is_system", PropertyValue::Boolean(false))?;
                Ok(())
            })?;
            let _ = self.uninstall_type(space_id, "page");
            let _ = self.move_object_to_bin(&page_id);
        }
        Ok(())
    }

    /// Older vaults can hold a "Person" or "Human" type object. One becomes the
    /// Profile type; any other goes to the Bin. Their objects are already Profiles.
    fn fold_profile_types(&self, space_id: &str) -> Result<(), VaultError> {
        let (current, legacy): (Vec<_>, Vec<_>) = self
            .type_objects(space_id)?
            .into_iter()
            .filter(|doc| type_key_of(doc).is_some_and(|key| ObjectType::is_profile_key(&key)))
            .partition(|doc| type_key_of(doc).as_deref() == Some("profile"));
        let mut have_profile = !current.is_empty();
        for doc in legacy {
            if have_profile {
                self.move_object_to_bin(&doc.id)?;
                continue;
            }
            have_profile = true;
            let default_name = matches!(
                crate::model::type_name(&doc).as_str(),
                "Person" | "Human" | "Contact" | "Person / Contact"
            );
            self.apply_local(&doc.id, |managed| {
                managed.set_property(false, "key", PropertyValue::Text("profile".into()))?;
                // A name the user chose is left alone.
                if default_name {
                    for (key, value) in [
                        ("name", "Profile"),
                        ("title", "Profile"),
                        ("plural_name", "Profiles"),
                    ] {
                        managed.set_property(false, key, PropertyValue::Text(value.into()))?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    fn merge_legacy_property_aliases(&self, space_id: &str) -> Result<(), VaultError> {
        for (alias_key, canonical_key) in crate::catalog::LEGACY_PROPERTY_ALIASES {
            let Some(alias_doc) = self.property_object_by_key(space_id, alias_key)? else {
                continue;
            };
            let canonical_doc = match self.property_object_by_key(space_id, canonical_key)? {
                Some(doc) => doc,
                None => {
                    let seed = crate::catalog::property_seed_by_key(canonical_key)
                        .expect("canonical alias target must exist in catalog");
                    self.seed_property_from_catalog(space_id, &seed)?
                }
            };
            let alias_id = alias_doc.id.clone();
            let canonical_id = canonical_doc.id.clone();

            // Re-point every type's panel, featured and hidden lists from alias to canonical.
            for type_doc in self.type_objects(space_id)? {
                let mut changed = false;
                let mut updated: Vec<(&str, Vec<String>)> = Vec::new();
                for list_key in [
                    "panel_properties",
                    "featured_properties",
                    "hidden_properties",
                ] {
                    let ids = crate::model::read_id_list_prop(&type_doc, list_key);
                    let mut next = Vec::with_capacity(ids.len());
                    let mut list_changed = false;
                    for id in ids {
                        let mapped = if id == alias_id || id == *alias_key {
                            list_changed = true;
                            canonical_id.clone()
                        } else {
                            id
                        };
                        if !next.contains(&mapped) {
                            next.push(mapped);
                        } else {
                            list_changed = true;
                        }
                    }
                    if list_changed {
                        changed = true;
                        updated.push((list_key, next));
                    }
                }
                if changed {
                    self.apply_local(&type_doc.id, |managed| {
                        for (list_key, next) in &updated {
                            managed.set_property(
                                false,
                                *list_key,
                                PropertyValue::Objects(next.clone()),
                            )?;
                        }
                        Ok(())
                    })?;
                }
            }

            // Internal purge of the alias property object (skips the System lock).
            self.purge_property_object_internal(&alias_id)?;
        }
        Ok(())
    }

    fn reconcile_one(
        &self,
        doc: &ObjectDoc,
        should_be_system: bool,
        is_system: bool,
    ) -> Result<(), VaultError> {
        let is_default = is_shipped_default(doc);
        let (want_system, want_default) = if should_be_system {
            (true, false)
        } else if is_system || is_default {
            (false, true)
        } else {
            return Ok(());
        };
        if want_system == is_system && want_default == is_default {
            return Ok(());
        }
        self.apply_local(&doc.id, |managed| {
            managed.set_property(false, "is_system", PropertyValue::Boolean(want_system))?;
            managed.set_property(false, DEFAULT_FLAG, PropertyValue::Boolean(want_default))?;
            Ok(())
        })?;
        Ok(())
    }
}

/// Layout settings a person can change from the edit-type sidebar.
/// Dewey: `CVS.SCM.210.204.DSK`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeLayoutSettings {
    pub layout: crate::types::ObjectLayout,
    pub header_position: crate::types::HeaderPosition,
    pub properties_view: crate::types::PropertiesViewMode,
    pub full_width: bool,
}

impl VaultManager {
    /// Layout settings stored on a type object.
    pub fn type_layout_settings(&self, type_id: &str) -> Result<TypeLayoutSettings, VaultError> {
        let doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.into()))?;
        Ok(TypeLayoutSettings {
            layout: crate::model::type_object::type_layout_of(&doc),
            header_position: crate::model::type_object::type_header_position(&doc),
            properties_view: crate::model::type_object::type_properties_view(&doc),
            full_width: crate::model::type_object::type_full_width(&doc),
        })
    }

    /// Save a type's layout settings. A System type is locked: any change is refused.
    pub fn set_type_layout_settings(
        &self,
        type_id: &str,
        next: &TypeLayoutSettings,
    ) -> Result<(), VaultError> {
        let current = self.type_layout_settings(type_id)?;
        if &current == next {
            return Ok(());
        }
        self.reject_locked_schema_change(type_id, SchemaChange::LayoutChange)?;
        let layout = crate::model::values::object_layout_slug(&next.layout).to_string();
        let header = next.header_position.slug().to_string();
        let view = next.properties_view.slug().to_string();
        let full_width = next.full_width;
        self.apply_local(type_id, |managed| {
            managed.set_property(false, "layout", PropertyValue::Text(layout.clone()))?;
            managed.set_property(
                false,
                "header_position",
                PropertyValue::Text(header.clone()),
            )?;
            managed.set_property(false, "properties_view", PropertyValue::Text(view.clone()))?;
            managed.set_property(false, "full_width", PropertyValue::Boolean(full_width))?;
            Ok(())
        })?;
        Ok(())
    }
}

impl VaultManager {
    /// A property's format is fixed once created, for both System and User
    /// properties. Writing the same format back is a no-op; any other format
    /// returns `VaultError::FormatFixed`.
    /// Dewey: `CVS.SCM.230.201.DSK`, `ENG.VLT.230.202.COR`.
    pub fn set_property_object_format(
        &self,
        property_id: &str,
        format: &crate::types::PropertyFormat,
    ) -> Result<(), VaultError> {
        let doc = self
            .get_object(property_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_id.into()))?;
        if &crate::model::property_format_of(&doc) == format {
            return Ok(());
        }
        let key = crate::model::property_key_of(&doc).unwrap_or_else(|| property_id.to_string());
        Err(VaultError::FormatFixed { key })
    }
}
