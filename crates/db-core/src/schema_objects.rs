//! Types, properties, options, and members as objects in the change store.
//! Dewey: `ENG.VLT.330.*.COR` (sprint 38).

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::OptionalExtension;
use uuid::Uuid;

use crate::crdt::ManagedDoc;
use crate::model::member_object::MEMBER_KIND;
use crate::model::option_object::{option_color, option_name, option_order, OPTION_KIND};
use crate::model::property_object::{
    format_value, property_format_of, property_is_system, property_key_of, property_name_of,
    PROPERTY_KIND,
};
use crate::model::type_object::{
    layout_value, type_featured_properties, type_full_width, type_icon, type_is_system,
    type_key_of, type_layout_of, type_name, type_panel_properties, type_plural_name, TYPE_KIND,
};
use crate::model::values::{
    object_layout_slug, property_format_slug, read_bool_prop, read_id_list_prop, read_string_prop,
};
use crate::types::{
    ChannelPreferences, HeaderPosition, ObjectDoc, ObjectId, ObjectLayout, ObjectType,
    ObjectTypeCategory, ObjectTypeLayoutConfig, PropertiesViewMode, PropertyFormat,
    PropertyLibraryRecord, PropertyScope, PropertySection, PropertyUsage, PropertyValue,
    QueryCapability, RegisteredProperty, SelectOptionPill, SidebarViewMode, SpaceMember,
    TypeLibraryRecord, Visibility,
};
use crate::vault::{slug_property_key, VaultError, VaultManager};

pub const SCHEMA_OBJECTS_MIGRATION: &str = "eng.vlt.330.schema-objects";
pub const LAST_OPENED_TABLE: &str = "last_opened_dates";

fn visibility_for(space_id: &str) -> Visibility {
    if space_id == "space-personal-vault" || space_id.starts_with("space-owner-") {
        Visibility::Private
    } else {
        Visibility::SharedSpace
    }
}

fn type_object_id(space_id: &str, key: &str) -> String {
    format!("{space_id}-type-{key}")
}

fn property_object_id(space_id: &str, key: &str) -> String {
    format!("{space_id}-prop-{key}")
}

fn option_object_id(property_id: &str, option_key: &str) -> String {
    format!("{property_id}-opt-{option_key}")
}

pub(crate) fn member_object_id(space_id: &str, member_id: &str) -> String {
    format!("{space_id}-member-{member_id}")
}

fn next_fractional_order(existing: &[ObjectDoc]) -> String {
    let max = existing
        .iter()
        .filter_map(|doc| option_order(doc).chars().next())
        .max()
        .unwrap_or('a');
    format!(
        "{}0",
        char::from_u32(u32::from(max).saturating_add(1)).unwrap_or('z')
    )
}

fn prop_text(key: &str, value: impl Into<String>) -> (String, PropertyValue) {
    (key.to_string(), PropertyValue::Text(value.into()))
}

fn prop_bool(key: &str, value: bool) -> (String, PropertyValue) {
    (key.to_string(), PropertyValue::Boolean(value))
}

/// Whether a type lists a property, by id or by key.
pub(crate) fn type_uses_property(type_doc: &ObjectDoc, property_id: &str, key: &str) -> bool {
    type_panel_properties(type_doc)
        .into_iter()
        .chain(type_featured_properties(type_doc))
        .any(|id| id == property_id || id == key)
}

impl VaultManager {
    /// Run after SQL migration 3801: copy side tables into objects, then drop them (3802).
    pub(crate) fn ensure_schema_objects_migrated(&self) -> Result<(), VaultError> {
        if self
            .indexer
            .has_schema_migration(SCHEMA_OBJECTS_MIGRATION)?
        {
            return Ok(());
        }
        self.migrate_schema_objects_3801()?;
        self.drop_schema_side_tables_3802()?;
        let applied_at = chrono::Utc::now().timestamp_millis();
        self.indexer
            .connection()
            .execute(
                "INSERT OR IGNORE INTO schema_migrations (id, applied_at) VALUES (?1, ?2)",
                rusqlite::params![SCHEMA_OBJECTS_MIGRATION, applied_at],
            )
            .map_err(|e| VaultError::Indexer(e.into()))?;
        // Do not downgrade past sprint 39 SQL migrations (3901..=3903).
        let current = crate::store::migrate::user_version(self.indexer.connection())?;
        if current < crate::store::migrate::SCHEMA_OBJECTS_USER_VERSION {
            crate::store::migrate::set_user_version_public(
                self.indexer.connection(),
                crate::store::migrate::SCHEMA_OBJECTS_USER_VERSION,
            )?;
        }
        Ok(())
    }

    fn migrate_schema_objects_3801(&self) -> Result<(), VaultError> {
        let spaces = self.list_spaces()?;
        let has_layouts = self.indexer.schema_table_exists("type_layouts")?;
        let has_props = self.indexer.schema_table_exists("space_properties")?;
        let has_library = self.indexer.schema_table_exists("property_library")?;
        let has_members = self.indexer.schema_table_exists("space_members")?;
        for space in spaces {
            let space_id = space.space_id.as_str();
            // Types from layouts.
            let layouts = if has_layouts {
                self.indexer.list_type_layouts(space_id)?
            } else {
                Vec::new()
            };
            for layout in layouts {
                let key = layout.object_type.canonical_name().to_string();
                if self.type_object_by_key(space_id, &key)?.is_some() {
                    continue;
                }
                let mut created = self.create_type_object(
                    space_id,
                    &key,
                    &layout.singular_name,
                    &layout.plural_name,
                    layout.layout.clone(),
                )?;
                let featured: Vec<String> = layout
                    .header_properties
                    .iter()
                    .map(|k| property_object_id(space_id, k))
                    .collect();
                let panel: Vec<String> = layout
                    .panel_properties
                    .iter()
                    .map(|k| property_object_id(space_id, k))
                    .collect();
                let hidden: Vec<String> = layout
                    .hidden_properties
                    .iter()
                    .map(|k| property_object_id(space_id, k))
                    .collect();
                let install = self.indexer.get_type_install(space_id, &key)?;
                let template_id = install
                    .as_ref()
                    .and_then(|(_, template_id)| template_id.clone());
                let hidden_install = install.map(|(hidden, _)| hidden).unwrap_or(false);
                created = self.apply_local(&created.id, |managed| {
                    managed.set_property(
                        false,
                        "icon",
                        PropertyValue::Text(layout.icon_token.clone()),
                    )?;
                    managed.set_property(
                        false,
                        "featured_properties",
                        PropertyValue::Objects(featured.clone()),
                    )?;
                    managed.set_property(
                        false,
                        "panel_properties",
                        PropertyValue::Objects(panel.clone()),
                    )?;
                    managed.set_property(
                        false,
                        "hidden_properties",
                        PropertyValue::Objects(hidden.clone()),
                    )?;
                    managed.set_property(
                        false,
                        "full_width",
                        PropertyValue::Boolean(layout.full_width),
                    )?;
                    managed.set_property(
                        false,
                        "is_system",
                        PropertyValue::Boolean(layout.category == ObjectTypeCategory::SystemType),
                    )?;
                    if let Some(template_id) = template_id.clone() {
                        managed.set_property(
                            false,
                            "default_template_id",
                            PropertyValue::Text(template_id),
                        )?;
                    }
                    Ok(())
                })?;
                let _ = created;
                // Hidden install → bin flag on type object.
                if hidden_install {
                    let id = type_object_id(space_id, &key);
                    let _ = self.indexer.move_to_bin(&id, "migration-3801");
                }
            }

            // Merge space_properties + property_library (library wins).
            let mut by_key: BTreeMap<String, (RegisteredProperty, Option<PropertyLibraryRecord>)> =
                BTreeMap::new();
            if has_props {
                for reg in self.indexer.list_registered_properties(space_id)? {
                    by_key.insert(reg.key.clone(), (reg, None));
                }
            }
            if has_library {
                for lib in self.indexer.list_property_library(space_id)? {
                    by_key
                        .entry(lib.key.clone())
                        .and_modify(|entry| entry.1 = Some(lib.clone()))
                        .or_insert_with(|| {
                            (
                                RegisteredProperty {
                                    property_id: lib.property_id.clone(),
                                    space_id: lib.space_id.clone(),
                                    key: lib.key.clone(),
                                    name: lib.name.clone(),
                                    format: lib.format.clone(),
                                    icon_token: lib.icon_token.clone(),
                                    options: lib.options.clone(),
                                    is_system: false,
                                },
                                Some(lib),
                            )
                        });
                }
            }
            for (key, (reg, lib)) in by_key {
                if self.property_object_by_key(space_id, &key)?.is_some() {
                    // Still migrate options if property exists.
                } else {
                    let format = lib
                        .as_ref()
                        .map(|row| row.format.clone())
                        .unwrap_or_else(|| reg.format.clone());
                    let name = lib
                        .as_ref()
                        .map(|row| row.name.as_str())
                        .unwrap_or(reg.name.as_str());
                    let created = self.create_property_object(space_id, &key, name, format)?;
                    let scope = lib
                        .as_ref()
                        .map(|row| row.scope)
                        .unwrap_or(PropertyScope::Space);
                    let is_system =
                        reg.is_system || crate::catalog::is_catalog_system_property_key(&key);
                    let allowed_keys = lib
                        .as_ref()
                        .map(|row| row.allowed_type_keys.clone())
                        .unwrap_or_default();
                    let allowed: Vec<String> = allowed_keys
                        .iter()
                        .map(|k| type_object_id(space_id, k))
                        .collect();
                    self.apply_local(&created.id, |managed| {
                        managed.set_property(
                            false,
                            "is_system",
                            PropertyValue::Boolean(is_system),
                        )?;
                        managed.set_property(
                            false,
                            "scope",
                            PropertyValue::Text(scope.as_str().to_string()),
                        )?;
                        if !allowed.is_empty() {
                            managed.set_property(
                                false,
                                "allowed_type_ids",
                                PropertyValue::Objects(allowed.clone()),
                            )?;
                        }
                        Ok(())
                    })?;
                    if lib.as_ref().map(|row| row.hidden).unwrap_or(false) {
                        let _ = self.indexer.move_to_bin(&created.id, "migration-3801");
                    }
                }
                let property_id = property_object_id(space_id, &key);
                let options = lib
                    .as_ref()
                    .map(|row| row.options.clone())
                    .unwrap_or_else(|| reg.options.clone());
                for (index, opt) in options.into_iter().enumerate() {
                    if self
                        .option_objects(&property_id)?
                        .iter()
                        .any(|doc| doc.id == opt.option_id || option_name(doc) == opt.name)
                    {
                        continue;
                    }
                    let order = format!("a{index}");
                    let id = if opt.option_id.is_empty() {
                        option_object_id(&property_id, &slug_property_key(&opt.name))
                    } else {
                        opt.option_id.clone()
                    };
                    self.create_option_object_with_id(
                        &id,
                        &property_id,
                        &opt.name,
                        &opt.color_token,
                        &order,
                    )?;
                }
            }

            self.ensure_system_property_objects(space_id)?;

            if has_members {
                for member in self.indexer.list_space_members(space_id)? {
                    let id = member_object_id(space_id, &member.member_id);
                    if self.get_object(&id)?.is_some() {
                        continue;
                    }
                    self.create_member_object_from_row(&member)?;
                }
            }
        }
        Ok(())
    }

    fn drop_schema_side_tables_3802(&self) -> Result<(), VaultError> {
        self.indexer
            .connection()
            .execute_batch(
                "
            DROP TABLE IF EXISTS space_properties;
            DROP TABLE IF EXISTS property_library;
            DROP TABLE IF EXISTS type_layouts;
            DROP TABLE IF EXISTS type_installs;
            DROP TABLE IF EXISTS space_members;
            ",
            )
            .map_err(|e| VaultError::Indexer(e.into()))?;
        Ok(())
    }

    pub fn ensure_system_property_objects(&self, space_id: &str) -> Result<(), VaultError> {
        for seed in crate::catalog::property_seeds() {
            if !matches!(seed.class, crate::catalog::SeedClass::System) {
                continue;
            }
            if self.property_object_by_key(space_id, seed.key)?.is_none() {
                let _ = self.seed_property_from_catalog(space_id, &seed)?;
            }
        }
        Ok(())
    }

    /// Returns true if the property object for `key` exists and has `hidden = true`.
    pub fn property_is_hidden_key(&self, space_id: &str, key: &str) -> bool {
        self.property_object_by_key(space_id, key)
            .ok()
            .flatten()
            .is_some_and(|doc| crate::model::property_is_hidden(&doc))
    }

    /// Internal-only purge used by `reconcile_schema_tiers` to remove merged legacy alias
    /// property objects without weakening the public System lock.
    pub(crate) fn purge_property_object_internal(
        &self,
        property_id: &str,
    ) -> Result<(), VaultError> {
        let conn = self.indexer.connection();
        for (table, col) in [
            ("bin_entries", "object_id"),
            ("objects", "id"),
            ("changes", "object_id"),
            ("snapshots", "object_id"),
            ("object_heads", "object_id"),
            ("space_properties", "property_id"),
        ] {
            if self.indexer.schema_table_exists(table)? {
                let sql = format!("DELETE FROM {table} WHERE {col} = ?1");
                conn.execute(&sql, [property_id])
                    .map_err(|e| VaultError::Indexer(e.into()))?;
            }
        }
        Ok(())
    }

    /// Seed one property from `catalog::property_seeds()`.
    pub(crate) fn seed_property_from_catalog(
        &self,
        space_id: &str,
        seed: &crate::catalog::PropertySeed,
    ) -> Result<ObjectDoc, VaultError> {
        let is_system = matches!(seed.class, crate::catalog::SeedClass::System);
        let is_default = !is_system && matches!(seed.class, crate::catalog::SeedClass::UserDefault);
        let allowed_ids: Vec<String> = seed
            .allowed_types
            .iter()
            .map(|k| type_object_id(space_id, k))
            .collect();

        let prop = if let Some(existing) = self.property_object_by_key(space_id, seed.key)? {
            self.apply_local(&existing.id, |managed| {
                if is_system {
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
                    managed.set_property(false, "format", format_value(&seed.format))?;
                }
                managed.set_property(false, "is_system", PropertyValue::Boolean(is_system))?;
                managed.set_property(
                    false,
                    crate::schema_tier::DEFAULT_FLAG,
                    PropertyValue::Boolean(is_default),
                )?;
                managed.set_property(false, "hidden", PropertyValue::Boolean(seed.hidden))?;
                if !allowed_ids.is_empty()
                    && crate::model::read_id_list_prop(&existing, "allowed_type_ids").is_empty()
                {
                    managed.set_property(
                        false,
                        "allowed_type_ids",
                        PropertyValue::Objects(allowed_ids.clone()),
                    )?;
                }
                Ok(())
            })?
        } else {
            let created =
                self.create_property_object(space_id, seed.key, seed.name, seed.format.clone())?;
            let updated = self.apply_local(&created.id, |managed| {
                managed.set_property(false, "is_system", PropertyValue::Boolean(is_system))?;
                managed.set_property(
                    false,
                    crate::schema_tier::DEFAULT_FLAG,
                    PropertyValue::Boolean(is_default),
                )?;
                managed.set_property(false, "hidden", PropertyValue::Boolean(seed.hidden))?;
                if !allowed_ids.is_empty() {
                    managed.set_property(
                        false,
                        "allowed_type_ids",
                        PropertyValue::Objects(allowed_ids.clone()),
                    )?;
                }
                Ok(())
            })?;
            if let Some(max_val) = seed.max_values {
                let _ = self.set_property_object_defaults(&updated.id, None, Some(max_val));
            }
            updated
        };

        if !seed.options.is_empty() {
            let mut seeded_ids = Vec::new();
            for (index, (option_key, option_label, color)) in seed.options.iter().enumerate() {
                let option_id = format!("{}-{}", prop.id, option_key);
                let exists = self.option_objects(&prop.id)?.iter().any(|doc| {
                    doc.id == option_id || crate::model::option_name(doc) == *option_label
                });
                if !exists {
                    let _ = self.create_option_object_with_id(
                        &option_id,
                        &prop.id,
                        option_label,
                        color,
                        &format!("{index:04}"),
                    )?;
                } else if let Some(existing) = self.get_object(&option_id)? {
                    if crate::model::option_name(&existing) != *option_label {
                        let _ = self.apply_local(&option_id, |managed| {
                            managed.set_property(
                                false,
                                "name",
                                PropertyValue::Text((*option_label).to_string()),
                            )?;
                            managed.set_property(
                                false,
                                "title",
                                PropertyValue::Text((*option_label).to_string()),
                            )?;
                            Ok(())
                        });
                    }
                }
                seeded_ids.push(option_id);
            }
            if seed.key == "status" && !seeded_ids.is_empty() {
                let _ = self.reorder_option_objects(&prop.id, &seeded_ids);
            }
        }

        Ok(prop)
    }

    pub fn type_objects(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        // Use the indexer directly — do not call query_objects (avoids scoped-property recursion).
        let mut docs = self
            .indexer
            .list_objects_in_space(space_id, Some(&TYPE_KIND))?;
        docs.retain(|doc| self.indexer.get_bin_entry(&doc.id).ok().flatten().is_none());
        docs.sort_by(|a, b| type_name(a).cmp(&type_name(b)).then(a.id.cmp(&b.id)));
        Ok(docs)
    }

    pub fn type_object_by_key(
        &self,
        space_id: &str,
        key: &str,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        let key = ObjectType::current_key(key.trim());
        if key.is_empty() {
            return Ok(None);
        }
        let id = type_object_id(space_id, key);
        if let Some(doc) = self.get_object(&id)? {
            if doc.object_type == TYPE_KIND {
                return Ok(Some(doc));
            }
        }
        Ok(self
            .type_objects(space_id)?
            .into_iter()
            .find(|doc| type_key_of(doc).is_some_and(|k| ObjectType::current_key(&k) == key)))
    }

    /// Change a User type's icon token. System types refuse icon changes.
    pub fn set_type_icon(&self, type_id: &str, icon: &str) -> Result<ObjectDoc, VaultError> {
        let icon = icon.trim();
        if icon.is_empty() {
            return Err(VaultError::InvalidInput("type icon cannot be empty".into()));
        }
        self.reject_locked_schema_change(type_id, crate::schema_tier::SchemaChange::LayoutChange)?;
        self.apply_local(type_id, |managed| {
            managed.set_property(false, "icon", PropertyValue::Text(icon.to_string()))?;
            Ok(())
        })
    }

    pub fn create_type_object(
        &self,
        space_id: &str,
        key: &str,
        name: &str,
        plural: &str,
        layout: ObjectLayout,
    ) -> Result<ObjectDoc, VaultError> {
        let base_key = key.trim();
        let name = name.trim();
        if base_key.is_empty() || name.is_empty() {
            return Err(VaultError::InvalidInput(
                "type key and name are required".into(),
            ));
        }
        let mut key = base_key.to_string();
        let mut suffix = 2u32;
        while self.type_object_by_key(space_id, &key)?.is_some() {
            key = format!("{base_key}_{suffix}");
            suffix += 1;
        }
        let id = type_object_id(space_id, &key);
        let plural = {
            let trimmed = plural.trim();
            if trimmed.is_empty() {
                format!("{name}s")
            } else {
                trimmed.to_string()
            }
        };
        let mut managed = ManagedDoc::new(&id, space_id, TYPE_KIND, visibility_for(space_id))?;
        for (k, v) in [
            prop_text("key", key),
            prop_text("name", name),
            prop_text("title", name),
            prop_text("plural_name", plural),
            prop_text("icon", "extension"),
            ("layout".to_string(), layout_value(&layout)),
            prop_bool("full_width", false),
            prop_bool("is_system", false),
            prop_bool("hidden", false),
        ] {
            managed.set_property(false, k, v)?;
        }
        managed.set_property(
            false,
            "featured_properties",
            PropertyValue::Objects(Vec::new()),
        )?;
        managed.set_property(
            false,
            "panel_properties",
            PropertyValue::Objects(Vec::new()),
        )?;
        managed.set_property(
            false,
            "hidden_properties",
            PropertyValue::Objects(Vec::new()),
        )?;
        self.commit_new_managed(managed)
    }

    pub fn property_objects(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut docs = self
            .indexer
            .list_objects_in_space(space_id, Some(&PROPERTY_KIND))?;
        docs.retain(|doc| self.indexer.get_bin_entry(&doc.id).ok().flatten().is_none());
        docs.sort_by(|a, b| {
            property_name_of(a)
                .cmp(&property_name_of(b))
                .then(a.id.cmp(&b.id))
        });
        Ok(docs)
    }

    pub fn property_object_by_key(
        &self,
        space_id: &str,
        key: &str,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        let key = key.trim();
        if key.is_empty() {
            return Ok(None);
        }
        let id = property_object_id(space_id, key);
        if let Some(doc) = self.get_object(&id)? {
            if doc.object_type == PROPERTY_KIND {
                return Ok(Some(doc));
            }
        }
        Ok(self
            .property_objects(space_id)?
            .into_iter()
            .find(|doc| property_key_of(doc).as_deref() == Some(key)))
    }

    pub fn create_property_object(
        &self,
        space_id: &str,
        key: &str,
        name: &str,
        format: PropertyFormat,
    ) -> Result<ObjectDoc, VaultError> {
        let key = key.trim();
        let name = name.trim();
        if key.is_empty() || name.is_empty() {
            return Err(VaultError::InvalidInput(
                "property key and name are required".into(),
            ));
        }
        if self.property_object_by_key(space_id, key)?.is_some() {
            return Err(VaultError::InvalidInput(format!(
                "property key already exists: {key}"
            )));
        }
        let id = property_object_id(space_id, key);
        let mut managed = ManagedDoc::new(&id, space_id, PROPERTY_KIND, visibility_for(space_id))?;
        for (k, v) in [
            prop_text("key", key),
            prop_text("name", name),
            prop_text("title", name),
            ("format".to_string(), format_value(&format)),
            prop_text("scope", PropertyScope::Space.as_str()),
            prop_bool("is_system", false),
            prop_bool("hidden", false),
        ] {
            managed.set_property(false, k, v)?;
        }
        managed.set_property(
            false,
            "allowed_type_ids",
            PropertyValue::Objects(Vec::new()),
        )?;
        self.commit_new_managed(managed)
    }

    pub fn option_objects(&self, property_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let property = self
            .get_object(property_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_id.to_string()))?;
        let mut docs = self
            .indexer
            .list_objects_in_space(&property.space_id, Some(&OPTION_KIND))?;
        docs.retain(|doc| {
            read_string_prop(doc, "property_id").as_deref() == Some(property_id)
                && !crate::model::query::is_archived(doc)
        });
        docs.sort_by(|a, b| {
            option_order(a)
                .cmp(&option_order(b))
                .then(option_name(a).cmp(&option_name(b)))
        });
        Ok(docs)
    }

    pub fn create_option_object(
        &self,
        property_id: &str,
        name: &str,
        color: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let existing = self.option_objects(property_id)?;
        let order = next_fractional_order(&existing);
        let id = option_object_id(property_id, &slug_property_key(name));
        self.create_option_object_with_id(&id, property_id, name, color, &order)
    }

    pub fn create_option_object_with_id(
        &self,
        id: &str,
        property_id: &str,
        name: &str,
        color: &str,
        order: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(VaultError::InvalidInput("option name is empty".into()));
        }
        let property = self
            .get_object(property_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_id.to_string()))?;
        let mut id = id.to_string();
        if let Some(existing) = self.get_object(&id)? {
            if read_string_prop(&existing, "property_id").as_deref() == Some(property_id) {
                return Ok(existing);
            }
            // Option id already belongs to another property (e.g. library reuse).
            id = format!(
                "{}-opt-{}",
                property_id,
                slug_property_key(if name.is_empty() { &id } else { name })
            );
            if let Some(again) = self.get_object(&id)? {
                if read_string_prop(&again, "property_id").as_deref() == Some(property_id) {
                    return Ok(again);
                }
            }
        }
        let color = {
            let trimmed = color.trim();
            if trimmed.is_empty() {
                "gray"
            } else {
                trimmed
            }
        };
        let mut managed = ManagedDoc::new(
            &id,
            &property.space_id,
            OPTION_KIND,
            visibility_for(&property.space_id),
        )?;
        for (k, v) in [
            prop_text("property_id", property_id),
            prop_text("name", name),
            prop_text("title", name),
            prop_text("color", color),
            prop_text("order", order),
        ] {
            managed.set_property(false, k, v)?;
        }
        self.commit_new_managed(managed)
    }

    pub fn create_member_object(
        &self,
        space_id: &str,
        public_key: &str,
        name: &str,
        role: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let public_key = public_key.trim();
        let name = name.trim();
        if public_key.is_empty() || name.is_empty() {
            return Err(VaultError::InvalidMember);
        }
        let member_id = format!("mem-{}", Uuid::new_v4());
        let id = member_object_id(space_id, &member_id);
        let role = {
            let trimmed = role.trim();
            if trimmed.is_empty() {
                "member"
            } else {
                trimmed
            }
        };
        let mut managed = ManagedDoc::new(&id, space_id, MEMBER_KIND, visibility_for(space_id))?;
        for (k, v) in [
            prop_text("public_key", public_key),
            prop_text("name", name),
            prop_text("title", name),
            prop_text("role", role),
            prop_text("member_id", &member_id),
        ] {
            managed.set_property(false, k, v)?;
        }
        self.commit_new_managed(managed)
    }

    fn create_member_object_from_row(&self, member: &SpaceMember) -> Result<ObjectDoc, VaultError> {
        let id = member_object_id(&member.space_id, &member.member_id);
        let mut managed = ManagedDoc::new(
            &id,
            &member.space_id,
            MEMBER_KIND,
            visibility_for(&member.space_id),
        )?;
        for (k, v) in [
            prop_text("public_key", &member.audience_pubkey),
            prop_text("name", &member.display_name),
            prop_text("title", &member.display_name),
            prop_text("role", member.capability.as_str()),
            prop_text("member_id", &member.member_id),
            prop_text("ucan_cid", &member.ucan_cid),
            prop_text("ucan_token_json", &member.ucan_token_json),
        ] {
            managed.set_property(false, k, v)?;
        }
        if let Some(left_at) = member.left_at {
            managed.set_property(false, "left_at", PropertyValue::DateTime(left_at))?;
        }
        self.commit_new_managed(managed)
    }

    pub fn persist_space_member(&self, member: &SpaceMember) -> Result<ObjectDoc, VaultError> {
        let id = member_object_id(&member.space_id, &member.member_id);
        if self.get_object(&id)?.is_some() {
            return self.apply_local(&id, |managed| {
                managed.set_property(
                    false,
                    "public_key",
                    PropertyValue::Text(member.audience_pubkey.clone()),
                )?;
                managed.set_property(
                    false,
                    "name",
                    PropertyValue::Text(member.display_name.clone()),
                )?;
                managed.set_property(
                    false,
                    "title",
                    PropertyValue::Text(member.display_name.clone()),
                )?;
                managed.set_property(
                    false,
                    "role",
                    PropertyValue::Text(member.capability.as_str().to_string()),
                )?;
                managed.set_property(
                    false,
                    "member_id",
                    PropertyValue::Text(member.member_id.clone()),
                )?;
                managed.set_property(
                    false,
                    "ucan_cid",
                    PropertyValue::Text(member.ucan_cid.clone()),
                )?;
                managed.set_property(
                    false,
                    "ucan_token_json",
                    PropertyValue::Text(member.ucan_token_json.clone()),
                )?;
                if let Some(left_at) = member.left_at {
                    managed.set_property(false, "left_at", PropertyValue::DateTime(left_at))?;
                }
                Ok(())
            });
        }
        self.create_member_object_from_row(member)
    }

    pub fn space_member_from_object(&self, doc: &ObjectDoc) -> SpaceMember {
        let member_id = read_string_prop(doc, "member_id").unwrap_or_else(|| doc.id.clone());
        let role = read_string_prop(doc, "role").unwrap_or_else(|| "read".to_string());
        let left_at = doc
            .public_properties
            .get("left_at")
            .and_then(PropertyValue::as_datetime);
        SpaceMember {
            member_id,
            space_id: doc.space_id.clone(),
            display_name: read_string_prop(doc, "name").unwrap_or_default(),
            audience_pubkey: read_string_prop(doc, "public_key").unwrap_or_default(),
            capability: crate::types::UcanMemberCapability::parse(&role)
                .unwrap_or(crate::types::UcanMemberCapability::Read),
            ucan_cid: read_string_prop(doc, "ucan_cid").unwrap_or_default(),
            ucan_token_json: read_string_prop(doc, "ucan_token_json")
                .unwrap_or_else(|| "{}".to_string()),
            left_at,
        }
    }

    pub fn get_space_member_record(
        &self,
        member_id: &str,
    ) -> Result<Option<SpaceMember>, VaultError> {
        if let Some(member) = self.indexer.get_space_member(member_id)? {
            return Ok(Some(member));
        }
        let kind_json =
            serde_json::to_string(&MEMBER_KIND).map_err(|e| VaultError::Indexer(e.into()))?;
        let mut stmt = self
            .indexer
            .connection()
            .prepare(
                "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                        o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
                 FROM objects o
                 WHERE o.object_type = ?1",
            )
            .map_err(|e| VaultError::Indexer(e.into()))?;
        let docs = stmt
            .query_map(rusqlite::params![kind_json], |row| {
                crate::indexer::SqliteIndexer::row_to_object_doc(row)
            })
            .map_err(|e| VaultError::Indexer(e.into()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::Indexer(e.into()))?;
        Ok(docs
            .into_iter()
            .map(|doc| self.space_member_from_object(&doc))
            .find(|member| member.member_id == member_id))
    }

    pub fn member_objects(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut docs = self
            .indexer
            .list_objects_in_space(space_id, Some(&MEMBER_KIND))?;
        docs.sort_by(|a, b| {
            read_string_prop(a, "name")
                .cmp(&read_string_prop(b, "name"))
                .then(a.id.cmp(&b.id))
        });
        Ok(docs)
    }

    pub fn validate_value(
        &self,
        property_id: &str,
        value: &PropertyValue,
    ) -> Result<(), VaultError> {
        let property = self
            .get_object(property_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_id.to_string()))?;
        let format = property_format_of(&property);
        let max_values =
            read_string_prop(&property, "max_values").and_then(|raw| raw.parse::<usize>().ok());
        let allowed = read_id_list_prop(&property, "allowed_type_ids");

        match (&format, value) {
            (
                PropertyFormat::Text
                | PropertyFormat::ShortText
                | PropertyFormat::LongText
                | PropertyFormat::Markdown,
                PropertyValue::Text(_),
            ) => Ok(()),
            (PropertyFormat::Number, PropertyValue::Number(_)) => Ok(()),
            (PropertyFormat::Checkbox, PropertyValue::Boolean(_)) => Ok(()),
            (PropertyFormat::Date, PropertyValue::DateTime(_)) => Ok(()),
            (PropertyFormat::Url, PropertyValue::Url(url)) => {
                if !url.contains("://") {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "url".into(),
                    });
                }
                Ok(())
            }
            (PropertyFormat::Url, PropertyValue::Text(url)) => {
                if !url.contains("://") {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "url".into(),
                    });
                }
                Ok(())
            }
            (PropertyFormat::Email, PropertyValue::Email(email) | PropertyValue::Text(email)) => {
                if !email.contains('@') {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "email".into(),
                    });
                }
                Ok(())
            }
            (PropertyFormat::Phone, PropertyValue::Phone(_) | PropertyValue::Text(_)) => Ok(()),
            (PropertyFormat::Select, PropertyValue::Select(option_id)) => {
                self.ensure_option_belongs(property_id, option_id)
            }
            (PropertyFormat::MultiSelect, PropertyValue::MultiSelect(ids)) => {
                if let Some(max) = max_values {
                    if ids.len() > max {
                        return Err(VaultError::InvalidPropertyValue {
                            format: "multi_select".into(),
                        });
                    }
                }
                for id in ids {
                    self.ensure_option_belongs(property_id, id)?;
                }
                Ok(())
            }
            (PropertyFormat::Objects, PropertyValue::Objects(_))
            | (PropertyFormat::Objects, PropertyValue::Object(_)) => {
                let ids = value.as_objects_list();
                if let Some(max) = max_values {
                    if ids.len() > max {
                        return Err(VaultError::InvalidPropertyValue {
                            format: "objects".into(),
                        });
                    }
                }
                for id in &ids {
                    let target = self
                        .get_object(id)?
                        .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                    if !allowed.is_empty() {
                        let type_doc_id =
                            type_object_id(&target.space_id, target.object_type.canonical_name());
                        if !allowed.iter().any(|allowed_id| {
                            allowed_id == &type_doc_id
                                || allowed_id == target.object_type.canonical_name()
                        }) {
                            return Err(VaultError::ObjectLinkTypeRejected {
                                target_id: id.clone(),
                            });
                        }
                    }
                }
                Ok(())
            }
            (PropertyFormat::FilesMedia, PropertyValue::Files(ids))
            | (PropertyFormat::FilesMedia, PropertyValue::Objects(ids)) => {
                if let Some(max) = max_values {
                    if ids.len() > max {
                        return Err(VaultError::InvalidPropertyValue {
                            format: "files".into(),
                        });
                    }
                }
                for id in ids {
                    let _ = self
                        .get_object(id)?
                        .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                }
                Ok(())
            }
            (PropertyFormat::Select, PropertyValue::Text(name)) => {
                // Legacy name → accept if an option with that name exists.
                let options = self.option_objects(property_id)?;
                if options.iter().any(|doc| option_name(doc) == *name) {
                    Ok(())
                } else {
                    Err(VaultError::InvalidPropertyValue {
                        format: "select".into(),
                    })
                }
            }
            _ => Err(VaultError::InvalidPropertyValue {
                format: property_format_slug(&format).into(),
            }),
        }
    }

    fn ensure_option_belongs(&self, property_id: &str, option_id: &str) -> Result<(), VaultError> {
        let options = self.option_objects(property_id)?;
        if options
            .iter()
            .any(|doc| doc.id == option_id || option_name(doc) == option_id)
        {
            Ok(())
        } else {
            Err(VaultError::InvalidPropertyValue {
                format: "select".into(),
            })
        }
    }

    pub fn property_usage(&self, property_id: &str) -> Result<PropertyUsage, VaultError> {
        let property = self
            .get_object(property_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_id.to_string()))?;
        let key = property_key_of(&property).unwrap_or_default();
        let types = self.type_objects(&property.space_id)?;
        let objects = self.query_objects(
            &property.space_id,
            None,
            &[],
            Some(&QueryCapability::owner()),
        )?;
        Ok(Self::property_usage_among(
            property_id,
            &key,
            &types,
            &objects,
        ))
    }

    /// [`Self::property_usage`] over types and objects already read, so a list of every
    /// property reads the space once instead of once per row.
    pub fn property_usage_among(
        property_id: &str,
        key: &str,
        types: &[ObjectDoc],
        objects: &[ObjectDoc],
    ) -> PropertyUsage {
        let type_ids: BTreeSet<ObjectId> = types
            .iter()
            .filter(|doc| type_uses_property(doc, property_id, key))
            .map(|doc| doc.id.clone())
            .collect();
        PropertyUsage {
            type_ids: type_ids.into_iter().collect(),
            object_count: objects
                .iter()
                .filter(|doc| crate::library::object_uses_property(doc, key))
                .count(),
        }
    }

    /// Resolve a type object's display name for an object of that type key.
    pub fn resolved_type_name(&self, space_id: &str, type_key: &str) -> Result<String, VaultError> {
        if let Some(doc) = self.type_object_by_key(space_id, type_key)? {
            return Ok(type_name(&doc));
        }
        let resolved = self.resolve_type_from_key(space_id, type_key);
        Ok(resolved.display_name().to_string())
    }

    pub fn layout_config_from_type_object(
        &self,
        doc: &ObjectDoc,
    ) -> Result<ObjectTypeLayoutConfig, VaultError> {
        let key = type_key_of(doc).unwrap_or_else(|| doc.id.clone());
        let object_type = self.resolve_type_from_key(&doc.space_id, &key);
        let panel_keys = self.property_keys_from_ids(&doc.space_id, &type_panel_properties(doc))?;
        let featured_keys =
            self.property_keys_from_ids(&doc.space_id, &type_featured_properties(doc))?;
        let hidden_keys = self
            .property_keys_from_ids(&doc.space_id, &read_id_list_prop(doc, "hidden_properties"))?;
        Ok(ObjectTypeLayoutConfig {
            object_type,
            singular_name: type_name(doc),
            plural_name: type_plural_name(doc),
            icon_token: type_icon(doc),
            category: if type_is_system(doc) {
                ObjectTypeCategory::SystemType
            } else {
                ObjectTypeCategory::MyType
            },
            layout: type_layout_of(doc),
            header_position: crate::model::type_object::type_header_position(doc),
            properties_view: crate::model::type_object::type_properties_view(doc),
            full_width: type_full_width(doc),
            template_ids: read_string_prop(doc, "default_template_id")
                .into_iter()
                .collect(),
            header_properties: featured_keys,
            panel_properties: panel_keys,
            hidden_properties: hidden_keys,
        })
    }

    fn property_keys_from_ids(
        &self,
        space_id: &str,
        ids: &[ObjectId],
    ) -> Result<Vec<String>, VaultError> {
        let mut keys = Vec::new();
        for id in ids {
            if let Some(doc) = self.get_object(id)? {
                if let Some(key) = property_key_of(&doc) {
                    keys.push(key);
                    continue;
                }
            }
            // Already a key, or missing object — keep the token.
            let stripped = id.strip_prefix(&format!("{space_id}-prop-")).unwrap_or(id);
            keys.push(stripped.to_string());
        }
        Ok(keys)
    }

    pub fn library_record_from_property_object(
        &self,
        doc: &ObjectDoc,
    ) -> Result<PropertyLibraryRecord, VaultError> {
        self.library_record_among_types(doc, &self.type_objects(&doc.space_id)?)
    }

    /// The same record, with the space's types already read.
    pub(crate) fn library_record_among_types(
        &self,
        doc: &ObjectDoc,
        types: &[ObjectDoc],
    ) -> Result<PropertyLibraryRecord, VaultError> {
        let key = property_key_of(doc).unwrap_or_default();
        let options = self
            .option_objects(&doc.id)?
            .into_iter()
            .map(|opt| SelectOptionPill {
                option_id: opt.id.clone(),
                name: option_name(&opt),
                color_token: option_color(&opt),
            })
            .collect();
        let allowed = read_id_list_prop(doc, "allowed_type_ids");
        let allowed_type_keys = self.property_keys_from_ids(&doc.space_id, &allowed)?;
        // used_by_types from type objects that list this property
        let mut used_by_types = Vec::new();
        for type_doc in types {
            if type_uses_property(type_doc, &doc.id, &key) {
                if let Some(type_key) = type_key_of(type_doc) {
                    used_by_types.push(type_key);
                }
            }
        }
        used_by_types.sort();
        let scope = match read_string_prop(doc, "scope").as_deref() {
            Some("owner_devices") => PropertyScope::OwnerDevices,
            Some("this_device") => PropertyScope::ThisDevice,
            _ => PropertyScope::Space,
        };
        let hidden = self.indexer.get_bin_entry(&doc.id).ok().flatten().is_some();
        let display_format = read_string_prop(doc, "display_format").and_then(|token| {
            Some(match token.as_str() {
                "currency" => crate::types::DisplayFormat::Currency,
                "percent" => crate::types::DisplayFormat::Percent,
                "rating" => crate::types::DisplayFormat::Rating,
                "duration" => crate::types::DisplayFormat::Duration,
                "date_range" => crate::types::DisplayFormat::DateRange,
                "map_point" => crate::types::DisplayFormat::MapPoint,
                _ => return None,
            })
        });
        Ok(PropertyLibraryRecord {
            property_id: doc.id.clone(),
            space_id: doc.space_id.clone(),
            key,
            name: property_name_of(doc),
            format: property_format_of(doc),
            icon_token: "settings".to_string(),
            options,
            date_includes_time: read_string_prop(doc, "date_includes_time")
                .map(|v| v == "true")
                .unwrap_or(false),
            allowed_type_keys,
            display_format,
            used_by_types,
            hidden,
            scope,
            search_excluded: read_bool_prop(doc, "search_excluded"),
        })
    }

    pub fn registered_from_property_object(
        &self,
        doc: &ObjectDoc,
    ) -> Result<RegisteredProperty, VaultError> {
        let record = self.library_record_from_property_object(doc)?;
        Ok(RegisteredProperty {
            property_id: record.property_id,
            space_id: record.space_id,
            key: record.key,
            name: record.name,
            format: record.format,
            icon_token: record.icon_token,
            options: record.options,
            is_system: property_is_system(doc),
        })
    }

    pub fn set_last_opened_date(
        &self,
        object_id: &str,
        opened_at_ms: i64,
    ) -> Result<(), VaultError> {
        self.indexer
            .connection()
            .execute(
                "INSERT INTO last_opened_dates (object_id, opened_at_ms) VALUES (?1, ?2)
             ON CONFLICT(object_id) DO UPDATE SET opened_at_ms = excluded.opened_at_ms",
                rusqlite::params![object_id, opened_at_ms],
            )
            .map_err(|e| VaultError::Indexer(e.into()))?;
        Ok(())
    }

    pub fn last_opened_date(&self, object_id: &str) -> Result<Option<i64>, VaultError> {
        let value: Option<i64> = self
            .indexer
            .connection()
            .query_row(
                "SELECT opened_at_ms FROM last_opened_dates WHERE object_id = ?1",
                [object_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| VaultError::Indexer(e.into()))?;
        Ok(value)
    }

    /// Attach a property object id onto a type object's panel list.
    pub fn attach_property_to_type_object(
        &self,
        space_id: &str,
        type_key: &str,
        property_id: &str,
    ) -> Result<(), VaultError> {
        let Some(type_doc) = self.type_object_by_key(space_id, type_key)? else {
            return Ok(());
        };
        let mut panel = type_panel_properties(&type_doc);
        if !panel.iter().any(|id| id == property_id) {
            panel.push(property_id.to_string());
            self.apply_local(&type_doc.id, |managed| {
                managed.set_property(
                    false,
                    "panel_properties",
                    PropertyValue::Objects(panel.clone()),
                )?;
                Ok(())
            })?;
        }
        Ok(())
    }

    /// Attach a property to a type in Header, Panel, or Hidden. When `index` is
    /// `None`, the property is appended; otherwise it is inserted at that position.
    pub fn attach_property_to_type_section(
        &self,
        type_id: &str,
        property_id: &str,
        section: PropertySection,
        index: Option<u32>,
    ) -> Result<(), VaultError> {
        let type_doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        let key = type_key_of(&type_doc).unwrap_or_else(|| type_doc.id.clone());
        // Drop from every section first so a move is a single place.
        self.remove_property_from_type_object(&type_doc.id, property_id)?;
        let field = match section {
            PropertySection::Header => "featured_properties",
            PropertySection::Panel => "panel_properties",
            PropertySection::Hidden => "hidden_properties",
        };
        let mut list = read_id_list_prop(
            &self
                .get_object(&type_doc.id)?
                .ok_or_else(|| VaultError::ObjectNotFound(type_doc.id.clone()))?,
            field,
        );
        let insert_at = index
            .map(|i| i as usize)
            .unwrap_or(list.len())
            .min(list.len());
        list.insert(insert_at, property_id.to_string());
        self.apply_local(&type_doc.id, |managed| {
            managed.set_property(false, field, PropertyValue::Objects(list.clone()))?;
            Ok(())
        })?;
        let _ = key;
        Ok(())
    }

    /// Property keys that appear on some objects of this type but are not listed
    /// on the type — the Properties panel's Found in objects section (#206).
    pub fn found_property_keys_for_type(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<Vec<String>, VaultError> {
        use std::collections::BTreeSet;
        let mut keys = BTreeSet::new();
        for doc in self.indexer.list_objects_in_space(space_id, None)? {
            if doc.object_type.canonical_name() != type_key {
                continue;
            }
            for key in self.local_property_keys(&doc)? {
                keys.insert(key);
            }
        }
        Ok(keys.into_iter().collect())
    }

    /// Keys of an object's properties that its type doesn't list in Header,
    /// Properties panel or Hidden: the sidebar's Local section (#202). Editor
    /// fields, app-set dates and values `create_object` seeds while they still
    /// hold their seed are left out.
    pub fn local_property_keys(&self, doc: &ObjectDoc) -> Result<Vec<String>, VaultError> {
        let Some(layout) = self.get_type_layout_config(&doc.space_id, &doc.object_type)? else {
            return Ok(Vec::new());
        };
        let listed: BTreeSet<&str> = layout
            .header_properties
            .iter()
            .chain(&layout.panel_properties)
            .chain(&layout.hidden_properties)
            .map(String::as_str)
            .collect();
        let mut out = Vec::new();
        for (stored, value) in doc
            .public_properties
            .iter()
            .chain(doc.private_properties.iter())
        {
            let Some(key) = crate::model::display_property_key(doc, stored) else {
                continue;
            };
            if listed.contains(key)
                || is_local_excluded_key(key)
                || is_seed_value(key, value)
                || out.iter().any(|k: &String| k == key)
            {
                continue;
            }
            out.push(key.to_string());
        }
        Ok(out)
    }

    /// Remove a property from a type's Header/Panel/Hidden lists without binning it.
    pub fn remove_property_from_type_object(
        &self,
        type_id: &str,
        property_id: &str,
    ) -> Result<(), VaultError> {
        let type_doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        let property_key = self
            .get_object(property_id)?
            .and_then(|doc| property_key_of(&doc))
            .unwrap_or_default();
        let strip = |ids: Vec<String>| -> Vec<String> {
            ids.into_iter()
                .filter(|id| id != property_id && (property_key.is_empty() || id != &property_key))
                .collect()
        };
        let panel = strip(type_panel_properties(&type_doc));
        let featured = strip(type_featured_properties(&type_doc));
        let hidden = strip(read_id_list_prop(&type_doc, "hidden_properties"));
        self.apply_local(type_id, |managed| {
            managed.set_property(false, "panel_properties", PropertyValue::Objects(panel))?;
            managed.set_property(
                false,
                "featured_properties",
                PropertyValue::Objects(featured),
            )?;
            managed.set_property(false, "hidden_properties", PropertyValue::Objects(hidden))?;
            Ok(())
        })?;
        Ok(())
    }

    pub fn rename_property_object(
        &self,
        property_id: &str,
        name: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(VaultError::InvalidInput("property name is empty".into()));
        }
        self.reject_locked_schema_write(
            property_id,
            "name",
            Some(&PropertyValue::Text(name.to_string())),
        )?;
        self.apply_local(property_id, |managed| {
            managed.set_property(false, "name", PropertyValue::Text(name.to_string()))?;
            managed.set_property(false, "title", PropertyValue::Text(name.to_string()))?;
            Ok(())
        })
    }

    /// Say whether a date property's values carry a time of day. Stored values are not changed.
    pub fn set_property_date_includes_time(
        &self,
        property_id: &str,
        includes_time: bool,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(property_id, |managed| {
            managed.set_property(
                false,
                "date_includes_time",
                PropertyValue::Text(includes_time.to_string()),
            )?;
            Ok(())
        })
    }

    pub fn set_property_object_defaults(
        &self,
        property_id: &str,
        value: Option<PropertyValue>,
        max_values: Option<u32>,
    ) -> Result<ObjectDoc, VaultError> {
        let property = self
            .get_object(property_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_id.to_string()))?;
        let key = property_key_of(&property).unwrap_or_default();
        if !key.is_empty() {
            let constraint = crate::sprint22::PropertyConstraint {
                key: key.clone(),
                default_value: value.clone(),
                max_values: max_values.map(|n| n as usize),
            };
            self.set_property_constraint(&property.space_id, &constraint)?;
        }
        self.apply_local(property_id, |managed| {
            if let Some(max) = max_values {
                managed.set_property(false, "max_values", PropertyValue::Text(max.to_string()))?;
            }
            if let Some(default) = value {
                managed.set_property(false, "default_value", default)?;
            }
            Ok(())
        })
    }

    pub fn set_property_allowed_types(
        &self,
        property_id: &str,
        allowed_type_ids: &[String],
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(property_id, |managed| {
            managed.set_property(
                false,
                "allowed_type_ids",
                PropertyValue::Objects(allowed_type_ids.to_vec()),
            )?;
            Ok(())
        })
    }

    pub fn rename_option_object(
        &self,
        option_id: &str,
        name: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(VaultError::InvalidInput("option name is empty".into()));
        }
        self.apply_local(option_id, |managed| {
            managed.set_property(false, "name", PropertyValue::Text(name.to_string()))?;
            managed.set_property(false, "title", PropertyValue::Text(name.to_string()))?;
            Ok(())
        })
    }

    pub fn recolor_option_object(
        &self,
        option_id: &str,
        color: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let color = {
            let trimmed = color.trim();
            if trimmed.is_empty() {
                "gray"
            } else {
                trimmed
            }
        };
        self.apply_local(option_id, |managed| {
            managed.set_property(false, "color", PropertyValue::Text(color.to_string()))?;
            Ok(())
        })
    }

    pub fn reorder_option_objects(
        &self,
        property_id: &str,
        ordered: &[String],
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let existing = self.option_objects(property_id)?;
        let mut seen = BTreeSet::new();
        let mut final_order = Vec::new();
        for id in ordered {
            if existing.iter().any(|doc| &doc.id == id) && seen.insert(id.clone()) {
                final_order.push(id.clone());
            }
        }
        for doc in &existing {
            if seen.insert(doc.id.clone()) {
                final_order.push(doc.id.clone());
            }
        }
        for (index, id) in final_order.iter().enumerate() {
            let order = format!("{:04}", index);
            self.apply_local(id, |managed| {
                managed.set_property(false, "order", PropertyValue::Text(order))?;
                Ok(())
            })?;
        }
        self.option_objects(property_id)
    }

    pub fn delete_option_object(&self, option_id: &str) -> Result<(), VaultError> {
        let _ = self.move_object_to_bin(option_id)?;
        Ok(())
    }

    /// Bin a type. When `also_bin_objects`, archive every object of that type too.
    /// Refuses the Space's current default type (`VaultError::DefaultTypeInUse`).
    pub fn bin_type_object(&self, type_id: &str, also_bin_objects: bool) -> Result<(), VaultError> {
        let type_doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        self.reject_locked_schema_doc(&type_doc, crate::schema_tier::SchemaChange::Delete)?;
        let type_key = type_key_of(&type_doc).unwrap_or_else(|| type_doc.id.clone());
        let default_type = self.space_default_type(&type_doc.space_id)?;
        if type_key == default_type.canonical_name() {
            return Err(VaultError::DefaultTypeInUse { key: type_key });
        }
        if also_bin_objects {
            let object_type = self.resolve_type_from_key(&type_doc.space_id, &type_key);
            let owner = QueryCapability::owner();
            let docs =
                self.query_objects(&type_doc.space_id, Some(&object_type), &[], Some(&owner))?;
            for doc in docs {
                if doc.id == type_doc.id {
                    continue;
                }
                let _ = self.move_object_to_bin(&doc.id);
            }
        }
        self.uninstall_type(&type_doc.space_id, &type_key)
    }

    pub fn restore_schema_item(&self, id: &str) -> Result<(), VaultError> {
        let _ = self.restore_object_from_bin(id)?;
        Ok(())
    }

    pub fn set_space_default_type(&self, space_id: &str, type_id: &str) -> Result<(), VaultError> {
        let type_doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        let type_key = type_key_of(&type_doc).unwrap_or_else(|| type_doc.id.clone());
        let object_type = self.resolve_type_from_key(space_id, &type_key);
        let mut prefs = self
            .indexer
            .get_channel_preferences(space_id)?
            .unwrap_or_else(|| ChannelPreferences {
                space_id: space_id.to_string(),
                space_name: String::new(),
                space_subtitle: String::new(),
                icon_token: "space".to_string(),
                banner_cid: None,
                homepage_object_id: String::new(),
                homepage_object_title: String::new(),
                sidebar_view_mode: SidebarViewMode::Bentos,
                sidebar_section_order: Vec::new(),
                sidebar_section_hidden: Vec::new(),
                default_object_type: ObjectType::Note,
                notifications_enabled: true,
                remote_storage_relay: None,
            });
        prefs.default_object_type = object_type;
        self.indexer.upsert_channel_preferences(&prefs)?;
        Ok(())
    }

    pub fn space_default_type(&self, space_id: &str) -> Result<ObjectType, VaultError> {
        let resolved = self
            .indexer
            .get_channel_preferences(space_id)?
            .map(|prefs| prefs.default_object_type)
            .unwrap_or(ObjectType::Note);
        Ok(match resolved {
            ObjectType::Page => ObjectType::Note,
            other => other,
        })
    }

    /// Create an object using the space's default type (content model picker).
    pub fn create_object_with_space_default(
        &self,
        space_id: &str,
        title: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let object_type = self.space_default_type(space_id)?;
        self.create_object(space_id, object_type, title, None)
    }

    pub fn set_type_default_template_id(
        &self,
        type_id: &str,
        template_id: Option<String>,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(type_id, |managed| {
            match template_id {
                Some(id) if !id.is_empty() => {
                    managed.set_property(false, "default_template_id", PropertyValue::Text(id))?;
                }
                _ => {
                    managed.set_property(
                        false,
                        "default_template_id",
                        PropertyValue::Text(String::new()),
                    )?;
                }
            }
            Ok(())
        })
    }

    /// Object count for a type key in a space (non-archived).
    pub fn type_object_count(&self, space_id: &str, type_key: &str) -> Result<usize, VaultError> {
        let object_type = self.resolve_type_from_key(space_id, type_key);
        let owner = QueryCapability::owner();
        Ok(self
            .query_objects(space_id, Some(&object_type), &[], Some(&owner))?
            .len())
    }

    pub fn type_library_from_objects(
        &self,
        space_id: &str,
        include_hidden: bool,
    ) -> Result<Vec<TypeLibraryRecord>, VaultError> {
        let mut rows = Vec::new();
        // Include binned type objects so uninstall/restore stays visible.
        let type_json = serde_json::to_string(&TYPE_KIND)?;
        let mut stmt = self
            .indexer
            .connection()
            .prepare(
                "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                        o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
                 FROM objects o
                 WHERE o.space_id = ?1 AND o.object_type = ?2
                 ORDER BY o.updated_at DESC",
            )
            .map_err(|e| VaultError::Indexer(e.into()))?;
        let all = stmt
            .query_map(rusqlite::params![space_id, type_json], |row| {
                crate::indexer::SqliteIndexer::row_to_object_doc(row)
            })
            .map_err(|e| VaultError::Indexer(e.into()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::Indexer(e.into()))?;
        for doc in all {
            let hidden = self.indexer.get_bin_entry(&doc.id).ok().flatten().is_some();
            if hidden && !include_hidden {
                continue;
            }
            let type_key = type_key_of(&doc).unwrap_or_else(|| doc.id.clone());
            rows.push(TypeLibraryRecord {
                space_id: space_id.to_string(),
                type_key,
                singular_name: type_name(&doc),
                hidden,
                default_template_id: read_string_prop(&doc, "default_template_id"),
            });
        }
        rows.sort_by(|left, right| left.singular_name.cmp(&right.singular_name));
        Ok(rows)
    }
}

impl VaultManager {
    /// Returns true if the type object for `key` exists and has `hidden = true`.
    pub fn type_is_hidden_key(&self, space_id: &str, key: &str) -> bool {
        self.type_object_by_key(space_id, key)
            .ok()
            .flatten()
            .is_some_and(|doc| crate::model::type_is_hidden(&doc))
    }

    /// Set the stored `hidden` flag on a type object.
    pub fn set_type_object_hidden(
        &self,
        type_id: &str,
        hidden: bool,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(type_id, |managed| {
            managed.set_property(false, "hidden", PropertyValue::Boolean(hidden))?;
            Ok(())
        })
    }

    /// Ensure a type object exists for `object_type` in `space_id` (idempotent).
    /// Used on first creation of pack/later types such as Agent, Invoice, or Transaction.
    pub fn ensure_type_object(
        &self,
        space_id: &str,
        object_type: &ObjectType,
    ) -> Result<ObjectDoc, VaultError> {
        let key = object_type.canonical_name();
        if let Some(existing) = self.type_object_by_key(space_id, key)? {
            return Ok(existing);
        }
        if let Some(seed) = crate::catalog::type_seed_by_key(key) {
            return self.seed_type_from_catalog(space_id, &seed);
        }
        let (singular, plural, icon, layout) = match object_type {
            ObjectType::Invoice => ("Invoice", "Invoices", "star", ObjectLayout::Basic),
            ObjectType::Transaction => (
                "Transaction",
                "Transactions",
                "settings",
                ObjectLayout::Basic,
            ),
            ObjectType::Profile => ("Profile", "Profiles", "person", ObjectLayout::Profile),
            other => {
                let name = other.display_name();
                let created = self.create_type_object(
                    space_id,
                    key,
                    name,
                    &format!("{name}s"),
                    ObjectLayout::Basic,
                )?;
                let is_sys = crate::schema_tier::is_system_type_key(key);
                return self.apply_local(&created.id, |managed| {
                    managed.set_property(false, "is_system", PropertyValue::Boolean(is_sys))?;
                    Ok(())
                });
            }
        };
        let created = self.create_type_object(space_id, key, singular, plural, layout)?;
        let is_sys = crate::schema_tier::is_system_type_key(key);
        let mut panel = Vec::new();
        if *object_type == ObjectType::Profile {
            for prop_key in ["kind", crate::profile::ACCOUNT_KEY] {
                if let Some(prop) = self.property_object_by_key(space_id, prop_key)? {
                    panel.push(prop.id);
                }
            }
        }
        self.apply_local(&created.id, |managed| {
            if !panel.is_empty() {
                managed.set_property(
                    false,
                    "panel_properties",
                    PropertyValue::Objects(panel.clone()),
                )?;
            }
            managed.set_property(false, "icon", PropertyValue::Text(icon.to_string()))?;
            managed.set_property(false, "is_system", PropertyValue::Boolean(is_sys))?;
            Ok(())
        })
    }

    /// Seed one type from `catalog::type_seeds()`.
    /// Property lists (`panel_properties`, `featured_properties`, `hidden_properties`)
    /// are written only when creating the type so later user edits survive re-seeding.
    /// Panel keys without an existing property object are skipped (no Text stubs).
    pub(crate) fn seed_type_from_catalog(
        &self,
        space_id: &str,
        seed: &crate::catalog::TypeSeed,
    ) -> Result<ObjectDoc, VaultError> {
        let is_system = matches!(seed.class, crate::catalog::SeedClass::System)
            || crate::schema_tier::is_system_type_key(seed.key);
        let is_default = !is_system && matches!(seed.class, crate::catalog::SeedClass::UserDefault);

        if let Some(existing) = self.type_object_by_key(space_id, seed.key)? {
            return self.apply_local(&existing.id, |managed| {
                if is_system {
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
                        "plural_name",
                        PropertyValue::Text(seed.plural.to_string()),
                    )?;
                }
                managed.set_property(false, "is_system", PropertyValue::Boolean(is_system))?;
                managed.set_property(
                    false,
                    crate::schema_tier::DEFAULT_FLAG,
                    PropertyValue::Boolean(is_default),
                )?;
                managed.set_property(false, "hidden", PropertyValue::Boolean(seed.hidden))?;
                Ok(())
            });
        }

        let mut panel = Vec::new();
        for prop_key in seed.panel_properties {
            if let Some(prop_doc) = self.property_object_by_key(space_id, prop_key)? {
                panel.push(prop_doc.id);
            }
        }
        let mut featured = Vec::new();
        for prop_key in seed.header_properties {
            if let Some(prop_doc) = self.property_object_by_key(space_id, prop_key)? {
                featured.push(prop_doc.id);
            }
        }

        let created = self.create_type_object(
            space_id,
            seed.key,
            seed.name,
            seed.plural,
            seed.layout.clone(),
        )?;
        self.apply_local(&created.id, |managed| {
            managed.set_property(false, "icon", PropertyValue::Text(seed.icon.to_string()))?;
            managed.set_property(false, "is_system", PropertyValue::Boolean(is_system))?;
            managed.set_property(
                false,
                crate::schema_tier::DEFAULT_FLAG,
                PropertyValue::Boolean(is_default),
            )?;
            managed.set_property(false, "hidden", PropertyValue::Boolean(seed.hidden))?;
            managed.set_property(
                false,
                "panel_properties",
                PropertyValue::Objects(panel.clone()),
            )?;
            managed.set_property(
                false,
                "featured_properties",
                PropertyValue::Objects(featured.clone()),
            )?;
            managed.set_property(
                false,
                "hidden_properties",
                PropertyValue::Objects(Vec::new()),
            )?;
            Ok(())
        })
    }

    /// Seed type/property objects for a space (replaces type_layouts writes).
    pub fn seed_type_object_for_layout(
        &self,
        space_id: &str,
        layout: &ObjectTypeLayoutConfig,
    ) -> Result<ObjectDoc, VaultError> {
        let key = layout.object_type.canonical_name().to_string();
        let panel: Vec<String> = layout
            .panel_properties
            .iter()
            .filter_map(|k| {
                self.property_object_by_key(space_id, k)
                    .ok()
                    .flatten()
                    .map(|doc| doc.id)
            })
            .collect();
        let featured: Vec<String> = layout
            .header_properties
            .iter()
            .filter_map(|k| {
                self.property_object_by_key(space_id, k)
                    .ok()
                    .flatten()
                    .map(|doc| doc.id)
            })
            .collect();
        let hidden: Vec<String> = layout
            .hidden_properties
            .iter()
            .filter_map(|k| {
                self.property_object_by_key(space_id, k)
                    .ok()
                    .flatten()
                    .map(|doc| doc.id)
            })
            .collect();
        if let Some(existing) = self.type_object_by_key(space_id, &key)? {
            // Central seed / re-seed refreshes display names on existing type objects
            // without clobbering user-edited property lists.
            return self.apply_local(&existing.id, |managed| {
                managed.set_property(
                    false,
                    "name",
                    PropertyValue::Text(layout.singular_name.clone()),
                )?;
                managed.set_property(
                    false,
                    "title",
                    PropertyValue::Text(layout.singular_name.clone()),
                )?;
                managed.set_property(
                    false,
                    "plural_name",
                    PropertyValue::Text(layout.plural_name.clone()),
                )?;
                managed.set_property(
                    false,
                    "icon",
                    PropertyValue::Text(layout.icon_token.clone()),
                )?;
                managed.set_property(
                    false,
                    "is_system",
                    PropertyValue::Boolean(layout.category == ObjectTypeCategory::SystemType),
                )?;
                managed.set_property(
                    false,
                    "full_width",
                    PropertyValue::Boolean(layout.full_width),
                )?;
                let _ = object_layout_slug(&layout.layout);
                Ok(())
            });
        }
        let created = self.create_type_object(
            space_id,
            &key,
            &layout.singular_name,
            &layout.plural_name,
            layout.layout.clone(),
        )?;
        self.apply_local(&created.id, |managed| {
            managed.set_property(
                false,
                "icon",
                PropertyValue::Text(layout.icon_token.clone()),
            )?;
            managed.set_property(
                false,
                "is_system",
                PropertyValue::Boolean(layout.category == ObjectTypeCategory::SystemType),
            )?;
            managed.set_property(
                false,
                "full_width",
                PropertyValue::Boolean(layout.full_width),
            )?;
            managed.set_property(
                false,
                "panel_properties",
                PropertyValue::Objects(panel.clone()),
            )?;
            managed.set_property(
                false,
                "featured_properties",
                PropertyValue::Objects(featured.clone()),
            )?;
            managed.set_property(
                false,
                "hidden_properties",
                PropertyValue::Objects(hidden.clone()),
            )?;
            let _ = object_layout_slug(&layout.layout);
            Ok(())
        })
    }
}

/// Editor fields and app-set properties: never a Local row.
fn is_local_excluded_key(key: &str) -> bool {
    matches!(
        key,
        "name"
            | "title"
            | "type"
            | "description"
            | "icon"
            | "icon_color"
            | "cover"
            | "cover_color"
            | "cover_image"
            | "created_by"
            | "created_date"
            | "creation_date"
            | "last_modified_by"
            | "last_modified_date"
            | "last_opened_date"
    )
}

/// A value `create_object` seeds that still holds its seed.
fn is_seed_value(key: &str, value: &PropertyValue) -> bool {
    match (key, value) {
        ("status", _) => true,
        ("priority", PropertyValue::Select(v)) => v == "Medium",
        ("done", PropertyValue::Boolean(b)) => !*b,
        ("start_minute_24h", PropertyValue::Number(n)) => *n == 540.0,
        ("duration_minutes", PropertyValue::Number(n)) => *n == 60.0,
        ("amount", PropertyValue::Number(n)) => *n == 0.0,
        ("email" | "phone", PropertyValue::Text(t)) => t.is_empty(),
        _ => false,
    }
}

#[cfg(test)]
mod local_keys_tests {
    use crate::{ObjectType, PropertyValue, VaultManager};

    #[test]
    fn local_property_keys_are_values_the_type_does_not_list() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = "space-personal-vault";
        let a = vault
            .create_object(space, ObjectType::Note, "A", None)
            .unwrap();
        assert_eq!(vault.local_property_keys(&a).unwrap(), Vec::<String>::new());
        let a = vault
            .add_property_to_object(&a.id, "Mood", "text", "", true, false)
            .unwrap();
        assert_eq!(
            vault.local_property_keys(&a).unwrap(),
            vec!["mood".to_string()]
        );
        let a = vault
            .set_property_value(
                &a.id,
                "priority",
                PropertyValue::Select("High".into()),
                false,
            )
            .unwrap();
        assert_eq!(
            vault.local_property_keys(&a).unwrap(),
            vec!["mood".to_string(), "priority".to_string()],
            "a changed seeded value the type doesn't list is Local"
        );
    }
}

#[cfg(test)]
mod add_existing_property_tests {
    use crate::{ObjectType, PropertyValue, VaultManager};

    #[test]
    fn adding_a_property_the_object_already_has_keeps_its_value() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = "space-personal-vault";
        let a = vault
            .create_object(space, ObjectType::Note, "A", None)
            .unwrap();
        let first = vault
            .add_property_to_object(&a.id, "Mood", "text", "bright", true, false)
            .unwrap();
        // Same name, other casing, other format and other visibility.
        for (name, format, public) in [
            ("Mood", "text", true),
            (" mood ", "number", false),
            ("Title", "text", true),
        ] {
            let again = vault
                .add_property_to_object(&a.id, name, format, "", public, false)
                .unwrap();
            assert_eq!(again.public_properties, first.public_properties, "{name}");
            assert_eq!(again.private_properties, first.private_properties, "{name}");
        }
        let stored = vault.get_object(&a.id).unwrap().unwrap();
        assert_eq!(
            stored.public_properties.get("mood"),
            Some(&PropertyValue::Text("bright".into()))
        );
    }
}

#[cfg(test)]
mod type_property_section_tests {
    use super::*;
    use crate::{ObjectLayout, ObjectType, PropertyFormat, PropertySection, VaultManager};

    const SPACE: &str = "space-personal-vault";

    /// Dewey: `ENG.VLT.320.280.COR` — indexed attach keeps section order and moves.
    #[test]
    fn eng_vlt_320_280_type_properties_sections_keep_order() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let ty = vault
            .create_type_object(SPACE, "recipe", "Recipe", "Recipes", ObjectLayout::Basic)
            .unwrap();
        let a = vault
            .create_property_object(SPACE, "alpha", "Alpha", PropertyFormat::Text)
            .unwrap();
        let b = vault
            .create_property_object(SPACE, "beta", "Beta", PropertyFormat::Text)
            .unwrap();
        let c = vault
            .create_property_object(SPACE, "gamma", "Gamma", PropertyFormat::Text)
            .unwrap();
        vault
            .attach_property_to_type_section(&ty.id, &a.id, PropertySection::Panel, None)
            .unwrap();
        vault
            .attach_property_to_type_section(&ty.id, &b.id, PropertySection::Panel, None)
            .unwrap();
        vault
            .attach_property_to_type_section(&ty.id, &c.id, PropertySection::Header, None)
            .unwrap();
        vault
            .attach_property_to_type_section(&ty.id, &b.id, PropertySection::Panel, Some(0))
            .unwrap();
        let doc = vault.get_object(&ty.id).unwrap().unwrap();
        let a_id = a.id.clone();
        let b_id = b.id.clone();
        let c_id = c.id.clone();
        assert_eq!(
            type_panel_properties(&doc),
            vec![b_id.clone(), a_id.clone()]
        );
        vault
            .attach_property_to_type_section(&ty.id, &a_id, PropertySection::Hidden, Some(0))
            .unwrap();
        let doc = vault.get_object(&ty.id).unwrap().unwrap();
        assert!(read_id_list_prop(&doc, "hidden_properties").contains(&a_id));
        vault
            .remove_property_from_type_object(&ty.id, &c_id)
            .unwrap();
        let doc = vault.get_object(&ty.id).unwrap().unwrap();
        assert!(!type_featured_properties(&doc).contains(&c_id));
    }

    #[test]
    fn found_property_keys_lists_locals_on_any_object_of_type() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let space = "space-personal-vault";
        let note = vault
            .create_object(space, ObjectType::Note, "A", None)
            .unwrap();
        vault
            .add_property_to_object(&note.id, "Mood", "text", "ok", true, false)
            .unwrap();
        let keys = vault.found_property_keys_for_type(space, "note").unwrap();
        assert!(keys.contains(&"mood".to_string()));
    }
}
