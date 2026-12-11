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
//! third tier in the UI. Source of truth: `docs/content-model/types.md` and
//! `properties.md` (class `system`).

use crate::model::values::read_bool_prop;
use crate::model::{property_is_system, property_key_of, type_is_system, type_key_of};
use crate::types::{ObjectDoc, ObjectType, PropertyValue};
use crate::vault::{VaultError, VaultManager};

/// Stored flag: a User type or property that ships pre-installed.
pub const DEFAULT_FLAG: &str = "is_default";

/// Keys of System types that exist in code today (class `system` in `types.md`).
///
/// `note` is the seeded "Page / Note" fallback type; it carries Page's lock until
/// the Note/Page split (CNTRL-F-034) lands.
pub const SYSTEM_TYPE_KEYS: &[&str] = &[
    "page",
    "note",
    "collection",
    "file",
    "image",
    "query",
    "system/agent",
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

/// Keys of System properties seeded today (class `system` in `properties.md`),
/// including the older seed aliases (`created`, `modified`, …).
pub const SYSTEM_PROPERTY_KEYS_LOCKED: &[&str] = &[
    "name",
    "description",
    "type",
    "created_date",
    "created",
    "created_by",
    "last_modified_date",
    "modified",
    "last_modified_by",
    "modified_by",
    "last_opened_date",
    "last_opened",
    "links",
    "backlinks",
    "done",
];

pub fn is_system_type_key(key: &str) -> bool {
    SYSTEM_TYPE_KEYS.contains(&key)
}

pub fn is_system_property_key(key: &str) -> bool {
    SYSTEM_PROPERTY_KEYS_LOCKED.contains(&key)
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
    TierChange,
}

impl SchemaChange {
    fn verb(self) -> &'static str {
        match self {
            Self::Delete => "deleted",
            Self::Rename => "renamed",
            Self::FormatChange => "given a new format",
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
        self.reject_locked_schema_doc(&doc, change)
    }

    /// Bring a Space's type and property objects in line with the two tiers:
    /// known System keys are locked; anything else still flagged System was
    /// shipped by an older seed, so it becomes a User item with the default flag.
    /// Items people made (never flagged System) are left alone.
    pub fn reconcile_schema_tiers(&self, space_id: &str) -> Result<(), VaultError> {
        for doc in self.type_objects(space_id)? {
            let key = type_key_of(&doc).unwrap_or_default();
            self.reconcile_one(&doc, is_system_type_key(&key), type_is_system(&doc))?;
        }
        for doc in self.property_objects(space_id)? {
            let key = property_key_of(&doc).unwrap_or_default();
            self.reconcile_one(&doc, is_system_property_key(&key), property_is_system(&doc))?;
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
