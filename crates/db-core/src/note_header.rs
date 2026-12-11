//! Note header (`CNTRL-F-035`, #198): a per-type Description switch and the
//! Zettelkasten properties Up (stored as `parent`), Across and Library, featured
//! on Note's header.
//!
//! Dewey: `ENG.VLT.320.220.COR` (Description), `ENG.VLT.320.226.COR` (Featured
//! properties), `ENG.VLT.320.280.COR` (Type properties), and `ENG.VLT.320.284`–
//! `286.COR` Up, Across and Library (see `docs/taxonomy/dewey-proposed.md`).

use crate::model::property_object::{property_key_of, property_name_of};
use crate::model::type_object::{type_featured_properties, type_panel_properties};
use crate::model::values::{read_bool_prop, read_id_list_prop};
use crate::schema_tier::DEFAULT_FLAG;
use crate::sprint32::PARENT_KEY;
use crate::types::{ObjectType, PropertyFormat, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};

/// Cross-link property key; shown in the UI as "Across".
pub const ACROSS_KEY: &str = "across";

/// Up in the note header uses the shared dependent key from #196.
pub use crate::sprint32::PARENT_KEY as ZETTELKASTEN_UP_KEY;

/// Storage key for Across (alias for docs and tests).
pub const ZETTELKASTEN_ACROSS_KEY: &str = ACROSS_KEY;

const LEGACY_X_KEY: &str = "x";

/// Type-object field that says whether objects of the type show Description
/// under the title. Unset reads as shown. Hiding it keeps the stored value.
pub const DESCRIPTION_VISIBLE_KEY: &str = "description_visible";

/// One-time migration that adds Zettelkasten properties under the early `up` /
/// `x` keys (PR #244).
pub const ZETTELKASTEN_MIGRATION: &str = "cntrl-f-035.zettelkasten-properties";

/// One-time migration for vaults that still store cross-links under `x`.
pub const ZETTELKASTEN_KEYS_MIGRATION: &str = "cntrl-f-035.zettelkasten-parent-across";

/// The type whose header gets Up, Across and Library by default.
pub const ZETTELKASTEN_TYPE_KEY: &str = "note";

/// One Zettelkasten property: key, name, format and the most values it holds.
pub struct ZettelkastenProperty {
    pub key: &'static str,
    pub name: &'static str,
    pub format: PropertyFormat,
    pub max_values: Option<u32>,
}

/// Up (`parent`), Across and Library (a select code), in header order.
pub fn zettelkasten_properties() -> [ZettelkastenProperty; 3] {
    [
        ZettelkastenProperty {
            key: PARENT_KEY,
            name: "Up",
            format: PropertyFormat::Objects,
            max_values: Some(1),
        },
        ZettelkastenProperty {
            key: ACROSS_KEY,
            name: "Across",
            format: PropertyFormat::Objects,
            max_values: None,
        },
        ZettelkastenProperty {
            key: "library",
            name: "Library",
            format: PropertyFormat::Select,
            max_values: None,
        },
    ]
}

impl VaultManager {
    /// Whether objects of this type show Description under the title.
    /// Dewey: `ENG.VLT.320.220.COR`.
    pub fn type_description_visible(&self, type_id: &str) -> Result<bool, VaultError> {
        let doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        Ok(description_visible(&doc))
    }

    /// Same as [`Self::type_description_visible`], by type key. A type with no
    /// type object shows Description.
    pub fn type_description_visible_for_key(&self, space_id: &str, type_key: &str) -> bool {
        self.type_object_by_key(space_id, type_key)
            .ok()
            .flatten()
            .map(|doc| description_visible(&doc))
            .unwrap_or(true)
    }

    /// Show or hide Description for every object of a type. Like the header
    /// properties, this is a display choice, so it works on System types too;
    /// each object's stored description is left as it is.
    pub fn set_type_description_visible(
        &self,
        type_id: &str,
        visible: bool,
    ) -> Result<(), VaultError> {
        if self.type_description_visible(type_id)? == visible {
            return Ok(());
        }
        self.apply_local(type_id, |managed| {
            managed.set_property(
                false,
                DESCRIPTION_VISIBLE_KEY,
                PropertyValue::Boolean(visible),
            )?;
            Ok(())
        })?;
        Ok(())
    }

    /// Make Up, Across and Library in a space as User properties that ship with
    /// the app (`user (default)` in `docs/content-model/properties.md`), and
    /// put any that Note doesn't list yet at the end of Note's header.
    /// Safe to run again: existing properties and placements are kept.
    pub fn ensure_zettelkasten_properties(&self, space_id: &str) -> Result<(), VaultError> {
        self.migrate_legacy_up_property(space_id)?;
        self.migrate_legacy_x_property(space_id)?;
        let mut ids = Vec::new();
        for spec in zettelkasten_properties() {
            let doc = match self.property_object_by_key(space_id, spec.key)? {
                Some(doc) => {
                    if spec.key == ACROSS_KEY && property_name_of(&doc) == "X" {
                        self.rename_property_object(&doc.id, "Across")?;
                        self.get_object(&doc.id)?
                            .ok_or_else(|| VaultError::ObjectNotFound(doc.id.clone()))?
                    } else {
                        doc
                    }
                }
                None => {
                    let doc = self.create_property_object(
                        space_id,
                        spec.key,
                        spec.name,
                        spec.format.clone(),
                    )?;
                    self.apply_local(&doc.id, |managed| {
                        managed.set_property(false, DEFAULT_FLAG, PropertyValue::Boolean(true))?;
                        Ok(())
                    })?;
                    if spec.max_values.is_some() {
                        self.set_property_object_defaults(&doc.id, None, spec.max_values)?;
                    }
                    doc
                }
            };
            ids.push((doc.id.clone(), property_key_of(&doc).unwrap_or_default()));
        }

        let Some(note) = self.type_object_by_key(space_id, ZETTELKASTEN_TYPE_KEY)? else {
            return Ok(());
        };
        let placed: Vec<String> = type_featured_properties(&note)
            .into_iter()
            .chain(type_panel_properties(&note))
            .chain(read_id_list_prop(&note, "hidden_properties"))
            .collect();
        let mut featured = type_featured_properties(&note);
        let before = featured.len();
        for (id, key) in ids {
            if !placed
                .iter()
                .any(|p| *p == id || (!key.is_empty() && *p == key))
            {
                featured.push(id);
            }
        }
        if featured.len() != before {
            self.apply_local(&note.id, |managed| {
                managed.set_property(
                    false,
                    "featured_properties",
                    PropertyValue::Objects(featured.clone()),
                )?;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Ensure Zettelkasten properties exist and migrate vaults from interim keys.
    pub(crate) fn ensure_zettelkasten_migrated(&self) -> Result<(), VaultError> {
        let spaces = self.indexer.list_spaces()?;
        if !self.indexer.has_schema_migration(ZETTELKASTEN_MIGRATION)? {
            for space in &spaces {
                self.ensure_zettelkasten_properties(&space.space_id)?;
            }
            let applied_at = chrono::Utc::now().timestamp_millis();
            self.indexer
                .connection()
                .execute(
                    "INSERT OR IGNORE INTO schema_migrations (id, applied_at) VALUES (?1, ?2)",
                    rusqlite::params![ZETTELKASTEN_MIGRATION, applied_at],
                )
                .map_err(|e| VaultError::Indexer(e.into()))?;
        }
        if !self
            .indexer
            .has_schema_migration(ZETTELKASTEN_KEYS_MIGRATION)?
        {
            for space in &spaces {
                self.migrate_legacy_x_property(&space.space_id)?;
            }
            let applied_at = chrono::Utc::now().timestamp_millis();
            self.indexer
                .connection()
                .execute(
                    "INSERT OR IGNORE INTO schema_migrations (id, applied_at) VALUES (?1, ?2)",
                    rusqlite::params![ZETTELKASTEN_KEYS_MIGRATION, applied_at],
                )
                .map_err(|e| VaultError::Indexer(e.into()))?;
        }
        Ok(())
    }

    /// #244 seeded `up`; owner handoff (#198) uses the shared `parent` key (#196).
    fn migrate_legacy_up_property(&self, space_id: &str) -> Result<(), VaultError> {
        let Some(up_doc) = self.property_object_by_key(space_id, "up")? else {
            return Ok(());
        };
        if self.property_object_by_key(space_id, PARENT_KEY)?.is_some() {
            return Ok(());
        }
        let up_id = up_doc.id.clone();
        let parent =
            self.create_property_object(space_id, PARENT_KEY, "Up", PropertyFormat::Objects)?;
        self.apply_local(&parent.id, |managed| {
            managed.set_property(false, DEFAULT_FLAG, PropertyValue::Boolean(true))?;
            Ok(())
        })?;
        self.set_property_object_defaults(&parent.id, None, Some(1))?;
        for doc in self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))? {
            let Some(value) = doc
                .public_properties
                .get("up")
                .or_else(|| doc.private_properties.get("up"))
            else {
                continue;
            };
            let is_public = doc.public_properties.contains_key("up");
            self.set_property_value(&doc.id, PARENT_KEY, value.clone(), is_public)?;
        }
        if let Some(note) = self.type_object_by_key(space_id, ZETTELKASTEN_TYPE_KEY)? {
            let parent_id = parent.id.clone();
            self.apply_local(&note.id, |managed| {
                for key in [
                    "featured_properties",
                    "panel_properties",
                    "hidden_properties",
                ] {
                    let mut ids = read_id_list_prop(&managed.doc, key);
                    if ids.contains(&up_id) {
                        ids = ids
                            .into_iter()
                            .map(|id| if id == up_id { parent_id.clone() } else { id })
                            .collect();
                        managed.set_property(false, key, PropertyValue::Objects(ids))?;
                    }
                }
                Ok(())
            })?;
        }
        if up_doc.object_type == ObjectType::PropertyObject {
            let _ = self.apply_local(&up_id, |managed| {
                managed.set_property(false, "hidden", PropertyValue::Boolean(true))?;
                Ok(())
            });
        }
        Ok(())
    }

    /// #244 seeded cross-links as `x`; owner handoff (#198) stores them as `across`.
    fn migrate_legacy_x_property(&self, space_id: &str) -> Result<(), VaultError> {
        let Some(x_doc) = self.property_object_by_key(space_id, LEGACY_X_KEY)? else {
            return Ok(());
        };
        let across = match self.property_object_by_key(space_id, ACROSS_KEY)? {
            Some(doc) => doc,
            None => {
                let created = self.create_property_object(
                    space_id,
                    ACROSS_KEY,
                    "Across",
                    PropertyFormat::Objects,
                )?;
                self.apply_local(&created.id, |managed| {
                    managed.set_property(false, DEFAULT_FLAG, PropertyValue::Boolean(true))?;
                    Ok(())
                })?;
                created
            }
        };
        let x_id = x_doc.id.clone();
        let across_id = across.id.clone();
        if x_id != across_id {
            if let Some(note) = self.type_object_by_key(space_id, ZETTELKASTEN_TYPE_KEY)? {
                self.rewrite_type_property_id(&note.id, &x_id, &across_id)?;
            }
        }
        for doc in self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))? {
            let Some(value) = doc
                .public_properties
                .get(LEGACY_X_KEY)
                .or_else(|| doc.private_properties.get(LEGACY_X_KEY))
            else {
                continue;
            };
            if doc.public_properties.contains_key(ACROSS_KEY)
                || doc.private_properties.contains_key(ACROSS_KEY)
            {
                continue;
            }
            let normalized = normalize_object_property_value(value.clone());
            let is_public = doc.public_properties.contains_key(LEGACY_X_KEY);
            self.set_property_value(&doc.id, ACROSS_KEY, normalized, is_public)?;
        }
        if x_doc.object_type == ObjectType::PropertyObject && x_id != across_id {
            let _ = self.apply_local(&x_id, |managed| {
                managed.set_property(false, "hidden", PropertyValue::Boolean(true))?;
                Ok(())
            });
        }
        Ok(())
    }

    fn rewrite_type_property_id(
        &self,
        type_id: &str,
        from_id: &str,
        to_id: &str,
    ) -> Result<(), VaultError> {
        if from_id == to_id {
            return Ok(());
        }
        let doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        for field in [
            "featured_properties",
            "panel_properties",
            "hidden_properties",
        ] {
            let original = read_id_list_prop(&doc, field);
            if !original.iter().any(|id| id == from_id) {
                continue;
            }
            let mut ids: Vec<String> = original.into_iter().filter(|id| id != from_id).collect();
            if !ids.iter().any(|id| id == to_id) {
                ids.push(to_id.to_string());
            }
            self.apply_local(type_id, |managed| {
                managed.set_property(false, field, PropertyValue::Objects(ids.clone()))?;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Runs [`Self::migrate_legacy_x_property`] for integration tests.
    #[doc(hidden)]
    pub fn test_migrate_legacy_zettelkasten_keys(&self, space_id: &str) -> Result<(), VaultError> {
        self.migrate_legacy_x_property(space_id)
    }
}

fn normalize_object_property_value(value: PropertyValue) -> PropertyValue {
    match value {
        PropertyValue::Object(id) => PropertyValue::Objects(vec![id]),
        other => other,
    }
}

fn description_visible(doc: &crate::types::ObjectDoc) -> bool {
    if doc.public_properties.contains_key(DESCRIPTION_VISIBLE_KEY)
        || doc.private_properties.contains_key(DESCRIPTION_VISIBLE_KEY)
    {
        read_bool_prop(doc, DESCRIPTION_VISIBLE_KEY)
    } else {
        true
    }
}