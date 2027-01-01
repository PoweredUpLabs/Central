//! Sprint 16 vault surface: type templates, the property library, and collection filings.
//!
//! Ordinary object lists go through [`VaultManager::query_objects`]. Template rows are
//! members of a hidden collection, so that query leaves them out. Call
//! [`VaultManager::list_type_templates`] for the template picker.

use crate::crdt::ManagedDoc;
use crate::types::{
    CollectionFiling, DisplayFormat, LibraryPropertyDraft, ObjectDoc, ObjectType, PropertyFormat,
    PropertyLibraryRecord, PropertyScope, PropertyValue, QueryCapability, RegisteredProperty,
    TemplateStamp, TypeLibraryRecord, Visibility,
};
use crate::vault::{slug_property_key, VaultError, VaultManager};
use std::collections::BTreeMap;

pub use crate::types::{
    SOURCE_TEMPLATE_ID_KEY, SOURCE_TEMPLATE_VERSION_KEY, SYSTEM_ROLE_KEY, TEMPLATE_COLLECTION_ROLE,
    TEMPLATE_VERSION_KEY,
};

const DAY_MS: i64 = 86_400_000;

fn property_value_is_assigned(value: &PropertyValue) -> bool {
    match value {
        PropertyValue::Text(text)
        | PropertyValue::Select(text)
        | PropertyValue::Url(text)
        | PropertyValue::Email(text)
        | PropertyValue::Phone(text) => !text.trim().is_empty(),
        PropertyValue::MultiSelect(values)
        | PropertyValue::Objects(values)
        | PropertyValue::Files(values) => !values.is_empty(),
        PropertyValue::Object(object_id) => !object_id.is_empty(),
        PropertyValue::CidAttachment(hash) => !hash.0.is_empty(),
        PropertyValue::Boolean(_) | PropertyValue::Number(_) | PropertyValue::DateTime(_) => true,
        PropertyValue::MultiValueConflict(values) => values.iter().any(property_value_is_assigned),
    }
}

/// Whether an object has a value for a property.
pub(crate) fn object_uses_property(doc: &ObjectDoc, property_key: &str) -> bool {
    [&doc.public_properties, &doc.private_properties]
        .into_iter()
        .any(|properties| {
            properties
                .get(property_key)
                .is_some_and(property_value_is_assigned)
        })
}

pub fn hidden_template_collection_id(space_id: &str) -> String {
    format!("collection-templates-{space_id}")
}

fn display_format_slug(format: &DisplayFormat) -> &'static str {
    match format {
        DisplayFormat::Currency => "currency",
        DisplayFormat::Percent => "percent",
        DisplayFormat::Rating => "rating",
        DisplayFormat::Duration => "duration",
        DisplayFormat::DateRange => "date_range",
        DisplayFormat::MapPoint => "map_point",
    }
}

pub fn render_display_value(format: DisplayFormat, value: &PropertyValue) -> String {
    match format {
        DisplayFormat::Currency => match value {
            PropertyValue::Number(number) => format!("${number:.2}"),
            _ => String::new(),
        },
        DisplayFormat::Percent => match value {
            PropertyValue::Number(number) => format!("{}%", (number * 100.0).round() as i64),
            _ => String::new(),
        },
        DisplayFormat::Rating => match value {
            PropertyValue::Number(number) => format!("{}/5", number.round() as i64),
            _ => String::new(),
        },
        DisplayFormat::Duration => match value {
            PropertyValue::Number(number) => format_duration(number.round() as i64),
            _ => String::new(),
        },
        DisplayFormat::DateRange => match value {
            PropertyValue::Text(text) => text.replace('/', " - "),
            _ => String::new(),
        },
        DisplayFormat::MapPoint => match value {
            PropertyValue::Text(text) => text.clone(),
            _ => String::new(),
        },
    }
}

fn format_duration(total_minutes: i64) -> String {
    let hours = total_minutes.div_euclid(60);
    let minutes = total_minutes.rem_euclid(60);
    if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

fn floor_utc_day(millis: i64) -> i64 {
    millis - millis.rem_euclid(DAY_MS)
}

fn version_of(doc: &ObjectDoc, key: &str) -> u64 {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_number)
        .filter(|number| number.is_finite() && *number > 0.0)
        .map(|number| number.round() as u64)
        .unwrap_or(0)
}

fn is_template_meta_key(key: &str) -> bool {
    matches!(
        key,
        TEMPLATE_VERSION_KEY
            | SOURCE_TEMPLATE_ID_KEY
            | SOURCE_TEMPLATE_VERSION_KEY
            | SYSTEM_ROLE_KEY
    )
}

fn visibility_for(space_id: &str) -> Visibility {
    if space_id == "space-personal-vault" {
        Visibility::Private
    } else {
        Visibility::SharedSpace
    }
}

fn persist(vault: &VaultManager, doc: &mut ObjectDoc) -> Result<(), VaultError> {
    doc.updated_at = chrono::Utc::now().timestamp_millis();
    vault.sign_and_persist_doc(doc)
}

fn copy_template_body(template: &ObjectDoc, target: &mut ObjectDoc) {
    for (key, value) in &template.public_properties {
        if key == "title" || is_template_meta_key(key) {
            continue;
        }
        target.public_properties.insert(key.clone(), value.clone());
    }
}

fn normalize_type_keys(vault: &VaultManager, space_id: &str, keys: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for key in keys {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            continue;
        }
        let canonical = vault
            .resolve_type_from_key(space_id, trimmed)
            .canonical_name()
            .to_string();
        if !out.contains(&canonical) {
            out.push(canonical);
        }
    }
    out.sort();
    out
}

impl VaultManager {
    /// Dewey: `ENG.VLT.230.201.COR`.
    /// A template is an object of its target type, filed in the hidden template collection.
    pub fn create_type_template(
        &self,
        space_id: &str,
        target_type_key: &str,
        title: &str,
        content: BTreeMap<String, PropertyValue>,
        make_default: bool,
    ) -> Result<ObjectDoc, VaultError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(VaultError::ObjectNotFound("template title is empty".into()));
        }
        let target = self.resolve_type_from_key(space_id, target_type_key);
        let mut doc = self.create_object(space_id, target.clone(), title, None)?;
        for (key, value) in content {
            if key == "title" || is_template_meta_key(&key) {
                continue;
            }
            doc.public_properties.insert(key, value);
        }
        doc.public_properties
            .insert(TEMPLATE_VERSION_KEY.to_string(), PropertyValue::Number(1.0));
        persist(self, &mut doc)?;

        let collection = self.ensure_template_collection(space_id)?;
        let mut filing_values = BTreeMap::new();
        filing_values.insert(
            "role".to_string(),
            PropertyValue::Text("template".to_string()),
        );
        self.file_object_in_collection(&collection.id, &doc.id, filing_values)?;
        if make_default {
            self.set_default_template(space_id, target.canonical_name(), &doc.id)?;
        }
        Ok(doc)
    }

    /// Every type's templates in a space, ordered by title (`CVS.SCM.400.101`).
    pub fn list_space_templates(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let collection_id = hidden_template_collection_id(space_id);
        let mut docs = Vec::new();
        for object_id in self.indexer.list_member_ids(&collection_id)? {
            if let Some(doc) = self.get_object(&object_id)? {
                if doc.space_id == space_id {
                    docs.push(doc);
                }
            }
        }
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(docs)
    }

    /// Templates for one type, ordered by title. Not an ordinary [`Self::query_objects`] result.
    pub fn list_type_templates(
        &self,
        space_id: &str,
        target_type_key: &str,
        capability: &QueryCapability,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        if !capability.allows_space(space_id) {
            return Ok(Vec::new());
        }
        let target = self.resolve_type_from_key(space_id, target_type_key);
        let collection_id = hidden_template_collection_id(space_id);
        let mut docs = Vec::new();
        for object_id in self.indexer.list_member_ids(&collection_id)? {
            if !capability.allows_object(&object_id) {
                continue;
            }
            if let Some(mut doc) = self.get_object(&object_id)? {
                if doc.object_type != target || doc.space_id != space_id {
                    continue;
                }
                if !capability.allow_private_fields() {
                    doc.private_properties.clear();
                }
                docs.push(doc);
            }
        }
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(docs)
    }

    pub fn default_template_id(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<Option<String>, VaultError> {
        // Dewey: `ENG.VLT.320.217.COR` — the type object's Default template property is
        // the one store; the old `type_installs` row is read only when it has none.
        if let Some(type_doc) = self.type_object_by_key(space_id, type_key)? {
            if let Some(id) = type_doc
                .public_properties
                .get("default_template_id")
                .and_then(PropertyValue::as_text)
                .filter(|id| !id.is_empty())
            {
                return Ok(Some(id.to_string()));
            }
        }
        let canonical = self
            .resolve_type_from_key(space_id, type_key)
            .canonical_name()
            .to_string();
        let row = self.indexer.get_type_install(space_id, &canonical)?;
        Ok(row
            .and_then(|(_, template_id)| template_id)
            .filter(|id| !id.is_empty()))
    }

    /// Dewey: `CVS.SCM.220.203.DSK` — stamp the source template id and version on a new object.
    pub fn create_object_from_type_template(
        &self,
        space_id: &str,
        template_id: &str,
        title: Option<&str>,
    ) -> Result<ObjectDoc, VaultError> {
        let template = self.template_object(template_id)?;
        if template.space_id != space_id {
            return Err(VaultError::ObjectNotFound(template_id.to_string()));
        }
        let object_title = title
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| value.to_string())
            .unwrap_or_else(|| {
                if matches!(template.object_type, ObjectType::Note) {
                    String::new()
                } else {
                    template.title().to_string()
                }
            });
        let mut created =
            self.create_object(space_id, template.object_type.clone(), &object_title, None)?;
        copy_template_body(&template, &mut created);
        let stamped = version_of(&template, TEMPLATE_VERSION_KEY).max(1);
        created.public_properties.insert(
            SOURCE_TEMPLATE_ID_KEY.to_string(),
            PropertyValue::Text(template.id.clone()),
        );
        created.public_properties.insert(
            SOURCE_TEMPLATE_VERSION_KEY.to_string(),
            PropertyValue::Number(stamped as f64),
        );
        created.public_properties.insert(
            crate::templates_ops::TEMPLATE_SWITCH_OPEN_KEY.to_string(),
            PropertyValue::Boolean(true),
        );
        persist(self, &mut created)?;
        Ok(created)
    }

    pub fn template_stamp(&self, object_id: &str) -> Result<TemplateStamp, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let template_id = doc
            .public_properties
            .get(SOURCE_TEMPLATE_ID_KEY)
            .and_then(PropertyValue::as_text)
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?
            .to_string();
        let template = self.template_object(&template_id)?;
        Ok(TemplateStamp {
            template_id: template.id.clone(),
            template_title: template.title().to_string(),
            stamped_version: version_of(&doc, SOURCE_TEMPLATE_VERSION_KEY),
            current_version: version_of(&template, TEMPLATE_VERSION_KEY),
        })
    }

    pub fn revise_type_template(
        &self,
        template_id: &str,
        updates: BTreeMap<String, PropertyValue>,
    ) -> Result<ObjectDoc, VaultError> {
        self.ensure_template_unlocked(template_id)?;
        let mut doc = self.template_object(template_id)?;
        for (key, value) in updates {
            if key == "title" || is_template_meta_key(&key) {
                continue;
            }
            doc.public_properties.insert(key, value);
        }
        let next = version_of(&doc, TEMPLATE_VERSION_KEY).max(1) + 1;
        doc.public_properties.insert(
            TEMPLATE_VERSION_KEY.to_string(),
            PropertyValue::Number(next as f64),
        );
        persist(self, &mut doc)?;
        Ok(doc)
    }

    /// Copies current template values onto the object when the template version is newer.
    pub fn copy_template_values_forward(&self, object_id: &str) -> Result<ObjectDoc, VaultError> {
        let stamp = self.template_stamp(object_id)?;
        if !stamp.version_is_newer() {
            return Err(VaultError::TemplateVersionNotNewer);
        }
        let template = self.template_object(&stamp.template_id)?;
        let mut doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        copy_template_body(&template, &mut doc);
        doc.public_properties.insert(
            SOURCE_TEMPLATE_ID_KEY.to_string(),
            PropertyValue::Text(template.id.clone()),
        );
        doc.public_properties.insert(
            SOURCE_TEMPLATE_VERSION_KEY.to_string(),
            PropertyValue::Number(stamp.current_version as f64),
        );
        persist(self, &mut doc)?;
        Ok(doc)
    }

    /// Dewey: `ENG.VLT.230.202.COR`. One definition, shared by many types. Format stays put.
    /// Scope defaults to everyone in the Space.
    pub fn define_library_property(
        &self,
        space_id: &str,
        draft: LibraryPropertyDraft,
    ) -> Result<PropertyLibraryRecord, VaultError> {
        self.define_scoped_library_property(space_id, draft, PropertyScope::Space)
    }

    /// Dewey: `ENG.VLT.230.205.COR`. Scope is fixed on the first save.
    pub fn define_scoped_library_property(
        &self,
        space_id: &str,
        draft: LibraryPropertyDraft,
        scope: PropertyScope,
    ) -> Result<PropertyLibraryRecord, VaultError> {
        let name = draft.name.trim();
        if name.is_empty() {
            return Err(VaultError::ObjectNotFound("property name is empty".into()));
        }
        let key = slug_property_key(name);
        let used_by_types = normalize_type_keys(self, space_id, &draft.type_keys);
        let allowed_type_keys = normalize_type_keys(self, space_id, &draft.allowed_type_keys);

        if let Some(existing_doc) = self.property_object_by_key(space_id, &key)? {
            let existing = self.library_record_from_property_object(&existing_doc)?;
            if existing.scope != scope {
                return Err(VaultError::ScopeFixed { key: existing.key });
            }
            if existing.format != draft.format {
                return Err(VaultError::FormatFixed { key: existing.key });
            }
            for type_key in &used_by_types {
                self.attach_key_to_type_layout(space_id, type_key, &key)?;
            }
            for opt in &draft.options {
                let has = self.option_objects(&existing_doc.id)?.iter().any(|doc| {
                    doc.id == opt.option_id || crate::model::option_name(doc) == opt.name
                });
                if !has {
                    let id = if opt.option_id.is_empty() {
                        format!("{}-opt-{}", existing_doc.id, slug_property_key(&opt.name))
                    } else {
                        opt.option_id.clone()
                    };
                    let _ = self.create_option_object_with_id(
                        &id,
                        &existing_doc.id,
                        &opt.name,
                        &opt.color_token,
                        "a0",
                    )?;
                }
            }
            return self
                .library_property(space_id, &key)?
                .ok_or_else(|| VaultError::ObjectNotFound(key));
        }

        let created = self.create_property_object(space_id, &key, name, draft.format.clone())?;
        let allowed: Vec<String> = allowed_type_keys
            .iter()
            .map(|type_key| format!("{space_id}-type-{type_key}"))
            .collect();
        let display_format = draft.display_format.clone();
        self.apply_local(&created.id, |managed| {
            managed.set_property(
                false,
                "scope",
                PropertyValue::Text(scope.as_str().to_string()),
            )?;
            if draft.date_includes_time {
                managed.set_property(
                    false,
                    "date_includes_time",
                    PropertyValue::Text("true".into()),
                )?;
            }
            if !allowed.is_empty() {
                managed.set_property(
                    false,
                    "allowed_type_ids",
                    PropertyValue::Objects(allowed.clone()),
                )?;
            }
            if let Some(display) = &display_format {
                managed.set_property(
                    false,
                    "display_format",
                    PropertyValue::Text(display_format_slug(display).to_string()),
                )?;
            }
            Ok(())
        })?;
        for opt in &draft.options {
            let id = if opt.option_id.is_empty() {
                format!("{}-opt-{}", created.id, slug_property_key(&opt.name))
            } else {
                opt.option_id.clone()
            };
            let _ = self.create_option_object_with_id(
                &id,
                &created.id,
                &opt.name,
                &opt.color_token,
                "a0",
            )?;
        }
        for type_key in &used_by_types {
            self.attach_key_to_type_layout(space_id, type_key, &key)?;
        }
        self.library_property(space_id, &key)?
            .ok_or_else(|| VaultError::ObjectNotFound(key))
    }

    pub fn attach_library_property(
        &self,
        space_id: &str,
        property_key: &str,
        type_key: &str,
    ) -> Result<PropertyLibraryRecord, VaultError> {
        let record = self
            .library_property(space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        let canonical = self
            .resolve_type_from_key(space_id, type_key)
            .canonical_name()
            .to_string();
        self.attach_key_to_type_layout(space_id, &canonical, property_key)?;
        self.library_property(space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(record.key))
    }

    pub fn library_property(
        &self,
        space_id: &str,
        property_key: &str,
    ) -> Result<Option<PropertyLibraryRecord>, VaultError> {
        if let Some(doc) = self.property_object_by_key(space_id, property_key)? {
            return Ok(Some(self.library_record_from_property_object(&doc)?));
        }
        if self.indexer.schema_table_exists("property_library")? {
            return Ok(self.indexer.get_property_library(space_id, property_key)?);
        }
        Ok(None)
    }

    pub fn list_library_properties(
        &self,
        space_id: &str,
        include_hidden: bool,
    ) -> Result<Vec<PropertyLibraryRecord>, VaultError> {
        let mut rows = Vec::new();
        // Include binned property objects so uninstall/restore stays visible.
        let kind_json = serde_json::to_string(&crate::model::property_object::PROPERTY_KIND)
            .map_err(|e| VaultError::Indexer(e.into()))?;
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
        let docs = stmt
            .query_map(rusqlite::params![space_id, kind_json], |row| {
                crate::indexer::SqliteIndexer::row_to_object_doc(row)
            })
            .map_err(|e| VaultError::Indexer(e.into()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::Indexer(e.into()))?;
        let types = self.type_objects(space_id)?;
        for doc in docs {
            rows.push(self.library_record_among_types(&doc, &types)?);
        }
        if rows.is_empty() && self.indexer.schema_table_exists("property_library")? {
            rows = self.indexer.list_property_library(space_id)?;
        }
        if !include_hidden {
            rows.retain(|row| !row.hidden);
        }
        Ok(rows)
    }

    /// Objects that store this property. Uses [`Self::query_objects`] only.
    pub fn objects_using_property(
        &self,
        space_id: &str,
        property_key: &str,
        capability: &QueryCapability,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut docs = self.query_objects(space_id, None, &[], Some(capability))?;
        docs.retain(|doc| object_uses_property(doc, property_key));
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(docs)
    }

    pub fn assign_library_value(
        &self,
        object_id: &str,
        property_key: &str,
        raw: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let mut doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let record = self
            .library_property(&doc.space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        let value = if record.format == PropertyFormat::Objects {
            self.merge_objects_assignment(&doc, property_key, &record, raw)?
        } else {
            self.coerce_library_value(&doc.space_id, &record, raw)?
        };
        doc.public_properties
            .insert(property_key.to_string(), value);
        persist(self, &mut doc)?;
        Ok(doc)
    }

    /// Dewey: `ENG.VLT.230.203.COR`.
    pub fn create_collection(&self, space_id: &str, title: &str) -> Result<ObjectDoc, VaultError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(VaultError::ObjectNotFound(
                "collection title is empty".into(),
            ));
        }
        self.create_object(space_id, ObjectType::Collection, title, None)
    }

    pub fn file_object_in_collection(
        &self,
        collection_id: &str,
        object_id: &str,
        values: BTreeMap<String, PropertyValue>,
    ) -> Result<CollectionFiling, VaultError> {
        let collection = self
            .get_object(collection_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(collection_id.to_string()))?;
        if collection.object_type != ObjectType::Collection {
            return Err(VaultError::ObjectNotFound(format!(
                "{collection_id} is not a collection"
            )));
        }
        let object = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        if object.space_id != collection.space_id {
            return Err(VaultError::ObjectNotFound(object_id.to_string()));
        }
        let filing = CollectionFiling {
            space_id: object.space_id,
            collection_id: collection.id,
            object_id: object.id,
            values,
        };
        self.indexer.upsert_collection_filing(&filing)?;
        Ok(filing)
    }

    pub fn filings_for_object(&self, object_id: &str) -> Result<Vec<CollectionFiling>, VaultError> {
        Ok(self.indexer.list_filings_for_object(object_id)?)
    }

    /// Dewey: `ENG.VLT.230.204.COR` and `CVS.SCM.210.203.DSK`.
    pub fn list_type_library(
        &self,
        space_id: &str,
        include_hidden: bool,
    ) -> Result<Vec<TypeLibraryRecord>, VaultError> {
        self.type_library_from_objects(space_id, include_hidden)
    }

    pub fn uninstall_type(&self, space_id: &str, type_key: &str) -> Result<(), VaultError> {
        self.set_type_hidden(space_id, type_key, true)
    }

    pub fn restore_type(&self, space_id: &str, type_key: &str) -> Result<(), VaultError> {
        self.set_type_hidden(space_id, type_key, false)
    }

    pub fn uninstall_property(&self, space_id: &str, property_key: &str) -> Result<(), VaultError> {
        self.set_property_hidden(space_id, property_key, true)
    }

    pub fn restore_property(&self, space_id: &str, property_key: &str) -> Result<(), VaultError> {
        self.set_property_hidden(space_id, property_key, false)
    }

    fn set_type_hidden(
        &self,
        space_id: &str,
        type_key: &str,
        hidden: bool,
    ) -> Result<(), VaultError> {
        let resolved = self.resolve_type_from_key(space_id, type_key);
        let canonical = resolved.canonical_name().to_string();
        let type_doc = self
            .type_object_by_key(space_id, &canonical)?
            .ok_or_else(|| VaultError::TypeNotFound {
                space_id: space_id.to_string(),
                type_key: type_key.to_string(),
            })?;
        if hidden {
            self.reject_locked_schema_doc(&type_doc, crate::schema_tier::SchemaChange::Delete)?;
            let _ = self.indexer.move_to_bin(&type_doc.id, "library")?;
        } else {
            let _ = self.indexer.restore_from_bin(&type_doc.id)?;
        }
        Ok(())
    }

    fn set_property_hidden(
        &self,
        space_id: &str,
        property_key: &str,
        hidden: bool,
    ) -> Result<(), VaultError> {
        let doc = self
            .property_object_by_key(space_id, property_key)?
            .ok_or_else(|| VaultError::ObjectNotFound(property_key.to_string()))?;
        if hidden {
            self.reject_locked_schema_doc(&doc, crate::schema_tier::SchemaChange::Delete)?;
            let _ = self.indexer.move_to_bin(&doc.id, "library")?;
        } else {
            let _ = self.indexer.restore_from_bin(&doc.id)?;
        }
        Ok(())
    }

    fn set_default_template(
        &self,
        space_id: &str,
        type_key: &str,
        template_id: &str,
    ) -> Result<(), VaultError> {
        let type_doc = self
            .type_object_by_key(space_id, type_key)?
            .ok_or_else(|| VaultError::TypeNotFound {
                space_id: space_id.to_string(),
                type_key: type_key.to_string(),
            })?;
        self.apply_local(&type_doc.id, |managed| {
            managed.set_property(
                false,
                "default_template_id",
                PropertyValue::Text(template_id.to_string()),
            )?;
            Ok(())
        })?;
        Ok(())
    }

    fn ensure_template_collection(&self, space_id: &str) -> Result<ObjectDoc, VaultError> {
        let id = hidden_template_collection_id(space_id);
        if let Some(existing) = self.get_object(&id)? {
            return Ok(existing);
        }
        let mut managed = ManagedDoc::new(
            &id,
            space_id,
            ObjectType::Collection,
            visibility_for(space_id),
        )?;
        managed.set_property(false, "title", PropertyValue::Text("Templates".to_string()))?;
        managed.set_property(
            false,
            SYSTEM_ROLE_KEY,
            PropertyValue::Text(TEMPLATE_COLLECTION_ROLE.to_string()),
        )?;
        managed.set_property(false, "hidden", PropertyValue::Boolean(true))?;
        self.commit_new_managed(managed)
    }

    /// True when the object is filed in the hidden template collection (`ENG.VLT.230.201.COR`).
    pub fn object_is_filed_type_template(&self, object_id: &str) -> bool {
        self.template_object(object_id).is_ok()
    }

    pub(crate) fn template_object(&self, template_id: &str) -> Result<ObjectDoc, VaultError> {
        let doc = self
            .get_object(template_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(template_id.to_string()))?;
        let collection_id = hidden_template_collection_id(&doc.space_id);
        let filed = self
            .indexer
            .list_member_ids(&collection_id)?
            .into_iter()
            .any(|member| member == doc.id);
        if !filed {
            return Err(VaultError::ObjectNotFound(template_id.to_string()));
        }
        Ok(doc)
    }

    fn attach_key_to_type_layout(
        &self,
        space_id: &str,
        type_key: &str,
        property_key: &str,
    ) -> Result<(), VaultError> {
        let property_id = if let Some(doc) = self.property_object_by_key(space_id, property_key)? {
            doc.id
        } else {
            format!("{space_id}-prop-{property_key}")
        };
        self.attach_property_to_type_object(space_id, type_key, &property_id)?;
        if self.indexer.schema_table_exists("type_layouts")? {
            let object_type = self.resolve_type_from_key(space_id, type_key);
            if let Some(mut layout) = self.indexer.get_type_layout(space_id, &object_type)? {
                if !layout
                    .panel_properties
                    .iter()
                    .any(|existing| existing == property_key)
                {
                    layout.panel_properties.push(property_key.to_string());
                    self.indexer.upsert_type_layout(space_id, &layout)?;
                }
            }
        }
        Ok(())
    }

    fn coerce_library_value(
        &self,
        space_id: &str,
        record: &PropertyLibraryRecord,
        raw: &str,
    ) -> Result<PropertyValue, VaultError> {
        let raw = raw.trim();
        match record.format {
            PropertyFormat::Url => {
                if !raw.contains("://") {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "url".to_string(),
                    });
                }
                Ok(PropertyValue::Url(raw.to_string()))
            }
            PropertyFormat::Email => {
                let Some((local, host)) = raw.split_once('@') else {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "email".to_string(),
                    });
                };
                if local.is_empty() || !host.contains('.') {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "email".to_string(),
                    });
                }
                Ok(PropertyValue::Email(raw.to_string()))
            }
            PropertyFormat::Phone => {
                let digits = raw.chars().filter(|ch| ch.is_ascii_digit()).count();
                if digits < 7 {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "phone".to_string(),
                    });
                }
                Ok(PropertyValue::Phone(raw.to_string()))
            }
            PropertyFormat::Checkbox => {
                let value = match raw {
                    "true" | "1" | "yes" => true,
                    "false" | "0" | "no" => false,
                    _ => {
                        return Err(VaultError::InvalidPropertyValue {
                            format: "checkbox".to_string(),
                        })
                    }
                };
                Ok(PropertyValue::Boolean(value))
            }
            PropertyFormat::FilesMedia => {
                if raw.is_empty() {
                    return Err(VaultError::InvalidPropertyValue {
                        format: "files".to_string(),
                    });
                }
                Ok(PropertyValue::Files(vec![raw.to_string()]))
            }
            PropertyFormat::Date => {
                let millis: i64 = raw.parse().map_err(|_| VaultError::InvalidPropertyValue {
                    format: "date".to_string(),
                })?;
                let stored = if record.date_includes_time {
                    millis
                } else {
                    floor_utc_day(millis)
                };
                Ok(PropertyValue::DateTime(stored))
            }
            PropertyFormat::Objects => {
                let target = self
                    .get_object(raw)?
                    .ok_or_else(|| VaultError::ObjectNotFound(raw.to_string()))?;
                self.ensure_object_link_allowed(space_id, record, &target)?;
                Ok(PropertyValue::Objects(vec![target.id]))
            }
            PropertyFormat::Number => {
                let number: f64 = raw.parse().map_err(|_| VaultError::InvalidPropertyValue {
                    format: "number".to_string(),
                })?;
                Ok(PropertyValue::Number(number))
            }
            PropertyFormat::Text
            | PropertyFormat::ShortText
            | PropertyFormat::LongText
            | PropertyFormat::Markdown => Ok(PropertyValue::Text(raw.to_string())),
            PropertyFormat::Select => Ok(PropertyValue::Select(raw.to_string())),
            PropertyFormat::MultiSelect => Ok(PropertyValue::MultiSelect(vec![raw.to_string()])),
        }
    }

    /// Append or remove an object id on an Objects-format property.
    ///
    /// `raw` is a target object id. Prefix it with `-` to remove that id.
    pub fn apply_object_property_edit(
        &self,
        object_id: &str,
        property_key: &str,
        raw: &str,
        is_public: bool,
    ) -> Result<ObjectDoc, VaultError> {
        self.reject_member_access_write(object_id, property_key)?;
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let record = self.library_property(&doc.space_id, property_key)?;
        let value = match record {
            Some(record) => self.merge_objects_assignment(&doc, property_key, &record, raw)?,
            None => {
                let dummy = PropertyLibraryRecord {
                    property_id: String::new(),
                    space_id: doc.space_id.clone(),
                    key: property_key.to_string(),
                    name: property_key.to_string(),
                    format: PropertyFormat::Objects,
                    icon_token: String::new(),
                    options: Vec::new(),
                    date_includes_time: false,
                    allowed_type_keys: Vec::new(),
                    display_format: None,
                    used_by_types: Vec::new(),
                    hidden: false,
                    scope: PropertyScope::Space,
                    search_excluded: false,
                };
                self.merge_objects_assignment(&doc, property_key, &dummy, raw)?
            }
        };
        let summary = crate::sprint20::readable_property_change(
            property_key,
            doc.public_properties
                .get(property_key)
                .or_else(|| doc.private_properties.get(property_key)),
            &value,
        );
        let doc = self.apply_local(object_id, |managed| {
            managed.set_property(!is_public, property_key.to_string(), value.clone())?;
            Ok(())
        })?;
        self.append_object_history(&doc, &summary)?;
        Ok(doc)
    }

    /// Empty `allowed_type_keys` means any type, as in Anytype.
    fn ensure_object_link_allowed(
        &self,
        space_id: &str,
        record: &PropertyLibraryRecord,
        target: &ObjectDoc,
    ) -> Result<(), VaultError> {
        if target.space_id != space_id {
            return Err(VaultError::ObjectLinkTypeRejected {
                target_id: target.id.clone(),
            });
        }
        if record.allowed_type_keys.is_empty() {
            return Ok(());
        }
        let type_name = target.object_type.canonical_name();
        let allowed = record.allowed_type_keys.iter().any(|allowed| {
            let key = allowed.rsplit("-type-").next().unwrap_or(allowed);
            crate::types::ObjectType::current_key(key) == type_name
        });
        if allowed {
            Ok(())
        } else {
            Err(VaultError::ObjectLinkTypeRejected {
                target_id: target.id.clone(),
            })
        }
    }

    /// Appends `raw` to an Objects list, or removes it when `raw` starts with `-`.
    fn merge_objects_assignment(
        &self,
        doc: &ObjectDoc,
        property_key: &str,
        record: &PropertyLibraryRecord,
        raw: &str,
    ) -> Result<PropertyValue, VaultError> {
        let raw = raw.trim();
        let (remove, target_id) = match raw.strip_prefix('-') {
            Some(rest) if !rest.is_empty() && !raw.starts_with("--") => (true, rest.trim()),
            _ => (false, raw),
        };
        if target_id.is_empty() {
            return Err(VaultError::InvalidPropertyValue {
                format: "objects".to_string(),
            });
        }
        let mut ids = match doc
            .public_properties
            .get(property_key)
            .or_else(|| doc.private_properties.get(property_key))
        {
            Some(value) => linked_object_ids(value),
            None => Vec::new(),
        };
        if remove {
            ids.retain(|id| id != target_id);
            return Ok(PropertyValue::Objects(ids));
        }
        let target = self
            .get_object(target_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(target_id.to_string()))?;
        self.ensure_object_link_allowed(&doc.space_id, record, &target)?;
        if !ids.iter().any(|id| id == &target.id) {
            ids.push(target.id);
        }
        Ok(PropertyValue::Objects(ids))
    }
}

/// Object ids stored on an object-format value, including a lone [`PropertyValue::Object`].
pub fn linked_object_ids(value: &PropertyValue) -> Vec<String> {
    match value {
        PropertyValue::Object(id) if !id.trim().is_empty() => vec![id.clone()],
        PropertyValue::Objects(ids) => ids
            .iter()
            .filter(|id| !id.trim().is_empty())
            .cloned()
            .collect(),
        _ => Vec::new(),
    }
}
