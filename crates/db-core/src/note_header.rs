//! Note header (`CNTRL-F-035`, #198): a per-type Description switch and the
//! Zettelkasten properties Up, X and Library, featured on Note's header.
//!
//! Dewey: `ENG.VLT.320.220.COR` (Description), `ENG.VLT.320.226.COR` (Featured
//! properties), `ENG.VLT.320.280.COR` (Type properties), and the proposed
//! `ENG.VLT.320.284.COR` Up, `ENG.VLT.320.285.COR` X and `ENG.VLT.320.286.COR`
//! Library (see `docs/taxonomy/dewey-proposed.md`).

use crate::model::property_object::{property_key_of, property_name_of};
use crate::model::type_object::{type_featured_properties, type_panel_properties};
use crate::model::values::{read_bool_prop, read_id_list_prop};
use crate::schema_tier::DEFAULT_FLAG;
use crate::sprint32::PARENT_KEY;
use crate::types::{ObjectType, PropertyFormat, PropertyValue, QueryCapability};
use crate::vault::{VaultError, VaultManager};

/// Cross-link property key; shown in the UI as "Across".
pub const ACROSS_KEY: &str = "x";

/// Type-object field that says whether objects of the type show Description
/// under the title. Unset reads as shown. Hiding it keeps the stored value.
pub const DESCRIPTION_VISIBLE_KEY: &str = "description_visible";

/// One-time migration that adds Up, X and Library to spaces made before #198.
pub const ZETTELKASTEN_MIGRATION: &str = "cntrl-f-035.zettelkasten-properties";

/// The type whose header gets Up, X and Library by default.
pub const ZETTELKASTEN_TYPE_KEY: &str = "note";

/// One Zettelkasten property: key, name, format and the most values it holds.
pub struct ZettelkastenProperty {
    pub key: &'static str,
    pub name: &'static str,
    pub format: PropertyFormat,
    pub max_values: Option<u32>,
}

/// Up (one object), X (many objects) and Library (a select code), in header order.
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

    /// Make Up, X and Library in a space as User properties that ship with
    /// the app (`user (default)` in `docs/content-model/properties.md`), and
    /// put any that Note doesn't list yet at the end of Note's header.
    /// Safe to run again: existing properties and placements are kept.
    pub fn ensure_zettelkasten_properties(&self, space_id: &str) -> Result<(), VaultError> {
        self.migrate_legacy_up_property(space_id)?;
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

    /// Run [`Self::ensure_zettelkasten_properties`] once for every space of a
    /// vault made before #198.
    pub(crate) fn ensure_zettelkasten_migrated(&self) -> Result<(), VaultError> {
        if self.indexer.has_schema_migration(ZETTELKASTEN_MIGRATION)? {
            return Ok(());
        }
        for space in self.indexer.list_spaces()? {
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
