//! Sprint 20 vault behavior: Central seed library, readable history, portable
//! Space folders, UCAN members, local API keys, and relay pointer updates.

use crate::types::{
    Blake3Hash, FilterPredicate, HeaderPosition, LocalApiKey, LocalApiKeyAccess,
    ObjectChangeRevision, ObjectDoc, ObjectLayout, ObjectType, ObjectTypeCategory,
    ObjectTypeLayoutConfig, PropertiesViewMode, PropertyFormat, PropertyValue, QueryCapability,
    RegisteredProperty, SpaceConfig, SpaceMember, UcanMemberCapability,
};
use crate::vault::{VaultError, VaultManager};
use ed25519_dalek::Signer;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const CENTRAL_SPACE_FOLDER_FORMAT: &str = "central-space-folder";

pub const CENTRAL_SEED_NAMES: &[&str] = &[
    "Page",
    "Note",
    "Task",
    "Profile",
    "Bookmark",
    "File",
    "Image",
    "Audio",
    "Video",
    "Query",
    "Collection",
];

/// System (locked) properties the Central seed installs. Tag ships too, as a
/// User property with the hidden default flag (`ENG.VLT.300.201.COR`).
pub const CENTRAL_SYSTEM_PROPERTY_NAMES: &[&str] = &[
    "name",
    "description",
    "created",
    "modified",
    "created by",
    "modified by",
    "last opened",
    "links",
    "backlinks",
];

const FORBIDDEN_SEED_MARKERS: &[&str] = &["subterra", "axiom", "obsidian", "notion"];

struct SeedSpec {
    object_type: ObjectType,
    singular: &'static str,
    plural: &'static str,
    icon: &'static str,
    layout: ObjectLayout,
}

struct SystemPropertySpec {
    key: &'static str,
    name: &'static str,
    format: PropertyFormat,
}

fn central_seed_specs() -> Vec<SeedSpec> {
    vec![
        SeedSpec {
            object_type: ObjectType::Page,
            singular: "Page",
            plural: "Pages",
            icon: "home",
            layout: ObjectLayout::Basic,
        },
        SeedSpec {
            object_type: ObjectType::Note,
            singular: "Note",
            plural: "Notes",
            icon: "home",
            layout: ObjectLayout::Basic,
        },
        SeedSpec {
            object_type: ObjectType::Task,
            singular: "Task",
            plural: "Tasks",
            icon: "check_box",
            layout: ObjectLayout::Task,
        },
        SeedSpec {
            object_type: ObjectType::Custom("profile".to_string()),
            singular: "Profile",
            plural: "Profiles",
            icon: "person",
            layout: ObjectLayout::Profile,
        },
        SeedSpec {
            object_type: ObjectType::Bookmark,
            singular: "Bookmark",
            plural: "Bookmarks",
            icon: "star",
            layout: ObjectLayout::Bookmark,
        },
        SeedSpec {
            object_type: ObjectType::File,
            singular: "File",
            plural: "Files",
            icon: "extension",
            layout: ObjectLayout::Basic,
        },
        SeedSpec {
            object_type: ObjectType::Image,
            singular: "Image",
            plural: "Images",
            icon: "star",
            layout: ObjectLayout::Basic,
        },
        SeedSpec {
            object_type: ObjectType::Audio,
            singular: "Audio",
            plural: "Audio",
            icon: "notifications",
            layout: ObjectLayout::Basic,
        },
        SeedSpec {
            object_type: ObjectType::Video,
            singular: "Video",
            plural: "Videos",
            icon: "notifications",
            layout: ObjectLayout::Basic,
        },
        SeedSpec {
            object_type: ObjectType::Query,
            singular: "Query",
            plural: "Queries",
            icon: "search",
            layout: ObjectLayout::Set,
        },
        SeedSpec {
            object_type: ObjectType::Collection,
            singular: "Collection",
            plural: "Collections",
            icon: "hub",
            layout: ObjectLayout::Collection,
        },
    ]
}

fn central_system_properties() -> Vec<SystemPropertySpec> {
    vec![
        SystemPropertySpec {
            key: "name",
            name: "name",
            format: PropertyFormat::Text,
        },
        SystemPropertySpec {
            key: "description",
            name: "description",
            format: PropertyFormat::Text,
        },
        SystemPropertySpec {
            key: "created",
            name: "created",
            format: PropertyFormat::Date,
        },
        SystemPropertySpec {
            key: "modified",
            name: "modified",
            format: PropertyFormat::Date,
        },
        SystemPropertySpec {
            key: "created_by",
            name: "created by",
            format: PropertyFormat::Text,
        },
        SystemPropertySpec {
            key: "modified_by",
            name: "modified by",
            format: PropertyFormat::Text,
        },
        SystemPropertySpec {
            key: "last_opened",
            name: "last opened",
            format: PropertyFormat::Date,
        },
        SystemPropertySpec {
            key: "links",
            name: "links",
            format: PropertyFormat::Objects,
        },
        SystemPropertySpec {
            key: "backlinks",
            name: "backlinks",
            format: PropertyFormat::Objects,
        },
        SystemPropertySpec {
            key: "tag",
            name: "tag",
            format: PropertyFormat::MultiSelect,
        },
    ]
}

pub fn readable_property_change(
    key: &str,
    previous: Option<&PropertyValue>,
    next: &PropertyValue,
) -> String {
    match previous {
        Some(prev) => format!(
            "Changed {key} from \"{}\" to \"{}\"",
            property_text(prev),
            property_text(next)
        ),
        None => format!("Set {key} to \"{}\"", property_text(next)),
    }
}

fn property_text(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => number.to_string(),
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(timestamp) => timestamp.to_string(),
        PropertyValue::MultiSelect(items) => items.join(", "),
        PropertyValue::Object(object_id) => object_id.clone(),
        PropertyValue::CidAttachment(cid) => cid.to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(branches) => format!("{} values", branches.len()),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HistorySnapshot {
    public_properties: BTreeMap<String, PropertyValue>,
    private_properties: BTreeMap<String, PropertyValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SpaceFolderManifest {
    format: String,
    version: u32,
    space: SpaceConfig,
}

impl VaultManager {
    /// Installs Central's seed types and system properties on a Space.
    /// Dewey: `ENG.VLT.250.203.COR`.
    pub fn install_central_seed_library(&self, space_id: &str) -> Result<(), VaultError> {
        let specs = central_seed_specs();
        let names: Vec<&str> = specs.iter().map(|spec| spec.singular).collect();
        if names.as_slice() != CENTRAL_SEED_NAMES {
            return Err(VaultError::PortableFolder(
                "Central seed names drifted from the locked list".to_string(),
            ));
        }
        for spec in &specs {
            let lowered = spec.singular.to_ascii_lowercase();
            if FORBIDDEN_SEED_MARKERS
                .iter()
                .any(|marker| lowered.contains(marker))
            {
                return Err(VaultError::PortableFolder(format!(
                    "seed name {} is not a Central seed",
                    spec.singular
                )));
            }
        }

        self.ensure_system_property_objects(space_id)?;
        let system_props = central_system_properties();
        let panel_keys: Vec<String> = system_props
            .iter()
            .map(|prop| prop.key.to_string())
            .collect();
        for prop in &system_props {
            let property =
                if let Some(existing) = self.property_object_by_key(space_id, prop.key)? {
                    self.apply_local(&existing.id, |managed| {
                        managed.set_property(
                            false,
                            "name",
                            PropertyValue::Text(prop.name.to_string()),
                        )?;
                        managed.set_property(
                            false,
                            "title",
                            PropertyValue::Text(prop.name.to_string()),
                        )?;
                        managed.set_property(false, "is_system", PropertyValue::Boolean(true))?;
                        Ok(())
                    })?
                } else {
                    let created = self.create_property_object(
                        space_id,
                        prop.key,
                        prop.name,
                        prop.format.clone(),
                    )?;
                    self.apply_local(&created.id, |managed| {
                        managed.set_property(false, "is_system", PropertyValue::Boolean(true))?;
                        Ok(())
                    })?
                };
            let _ = property;
            if self.indexer.schema_table_exists("space_properties")? {
                self.indexer
                    .upsert_registered_property(&RegisteredProperty {
                        property_id: format!("{space_id}-prop-{}", prop.key),
                        space_id: space_id.to_string(),
                        key: prop.key.to_string(),
                        name: prop.name.to_string(),
                        format: prop.format.clone(),
                        icon_token: "settings".to_string(),
                        options: Vec::new(),
                        is_system: true,
                    })?;
            }
        }

        for spec in specs {
            let layout = ObjectTypeLayoutConfig {
                object_type: spec.object_type,
                singular_name: spec.singular.to_string(),
                plural_name: spec.plural.to_string(),
                icon_token: spec.icon.to_string(),
                category: ObjectTypeCategory::SystemType,
                layout: spec.layout,
                header_position: HeaderPosition::Left,
                properties_view: PropertiesViewMode::Line,
                full_width: false,
                template_ids: Vec::new(),
                header_properties: vec!["name".to_string(), "tag".to_string()],
                panel_properties: panel_keys.clone(),
                hidden_properties: Vec::new(),
            };
            let _ = self.seed_type_object_for_layout(space_id, &layout)?;
            if self.indexer.schema_table_exists("type_layouts")? {
                self.indexer.upsert_type_layout(space_id, &layout)?;
            }
        }
        self.reconcile_schema_tiers(space_id)?;
        Ok(())
    }

    pub fn list_registered_properties(
        &self,
        space_id: &str,
    ) -> Result<Vec<RegisteredProperty>, VaultError> {
        let mut rows = Vec::new();
        for doc in self.property_objects(space_id)? {
            rows.push(self.registered_from_property_object(&doc)?);
        }
        if rows.is_empty() && self.indexer.schema_table_exists("space_properties")? {
            return Ok(self.indexer.list_registered_properties(space_id)?);
        }
        Ok(rows)
    }

    pub(crate) fn append_object_history(
        &self,
        doc: &ObjectDoc,
        summary: &str,
    ) -> Result<(), VaultError> {
        let index = self.indexer.next_object_revision_index(&doc.id)?;
        let snapshot = HistorySnapshot {
            public_properties: doc.public_properties.clone(),
            private_properties: doc.private_properties.clone(),
        };
        let revision = ObjectChangeRevision {
            revision_id: format!("rev-{}-{index}", doc.id),
            object_id: doc.id.clone(),
            space_id: doc.space_id.clone(),
            index,
            summary: summary.to_string(),
            snapshot_json: serde_json::to_string(&snapshot)?,
            created_at: chrono::Utc::now().timestamp_millis(),
        };
        self.indexer.append_object_revision(&revision)?;
        Ok(())
    }

    /// Dewey: `ENG.VLT.260.201.COR`.
    pub fn list_object_history(
        &self,
        object_id: &str,
    ) -> Result<Vec<ObjectChangeRevision>, VaultError> {
        Ok(self.indexer.list_object_revisions(object_id)?)
    }

    /// Restores an older readable revision and keeps every later revision.
    pub fn restore_object_history(
        &self,
        object_id: &str,
        revision_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let revision = self
            .indexer
            .object_revision_by_id(revision_id)?
            .ok_or_else(|| VaultError::RevisionNotFound(revision_id.to_string()))?;
        if revision.object_id != object_id {
            return Err(VaultError::RevisionNotFound(revision_id.to_string()));
        }
        let doc = self.apply_history_revision(&revision)?;
        // The restore is itself a change, so it shows as the newest version
        // (`CVS.BLK.160.201.DSK`); every later version stays.
        self.append_object_history(&doc, &format!("Restored version: {}", revision.summary))?;
        // Keep the cursor on the restored version so restoring forward still steps
        // to the version that came after it.
        self.indexer
            .set_object_history_cursor(&doc.id, revision.index)?;
        Ok(doc)
    }

    /// Moves one revision forward without rewriting the stored history.
    pub fn restore_object_history_forward(&self, object_id: &str) -> Result<ObjectDoc, VaultError> {
        let cursor = self
            .indexer
            .object_history_cursor(object_id)?
            .ok_or(VaultError::NothingToRestoreForward)?;
        let next = self
            .indexer
            .object_revision_at(object_id, cursor + 1)?
            .ok_or(VaultError::NothingToRestoreForward)?;
        self.apply_history_revision(&next)
    }

    fn apply_history_revision(
        &self,
        revision: &ObjectChangeRevision,
    ) -> Result<ObjectDoc, VaultError> {
        let snapshot: HistorySnapshot = serde_json::from_str(&revision.snapshot_json)?;
        let mut doc = self
            .indexer
            .get_object(&revision.object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(revision.object_id.clone()))?;
        doc.public_properties = snapshot.public_properties;
        doc.private_properties = snapshot.private_properties;
        doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_and_persist_doc(&mut doc)?;
        self.indexer
            .set_object_history_cursor(&doc.id, revision.index)?;
        Ok(doc)
    }

    /// Dewey: `ENG.VLT.260.202.COR`.
    pub fn export_space_folder(&self, space_id: &str, dest: &Path) -> Result<(), VaultError> {
        let space = self
            .list_spaces()?
            .into_iter()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        let docs = self.query_objects(
            space_id,
            None,
            &[] as &[FilterPredicate],
            Some(&QueryCapability::owner()),
        )?;
        let types = self.list_types_with_counts(space_id)?;
        let properties = self.list_registered_properties(space_id)?;

        fs::create_dir_all(dest)?;
        fs::create_dir_all(dest.join("objects"))?;
        let manifest = SpaceFolderManifest {
            format: CENTRAL_SPACE_FOLDER_FORMAT.to_string(),
            version: 1,
            space,
        };
        fs::write(
            dest.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        let layouts: Vec<_> = types.into_iter().map(|(layout, _count)| layout).collect();
        fs::write(
            dest.join("types.json"),
            serde_json::to_vec_pretty(&layouts)?,
        )?;
        fs::write(
            dest.join("properties.json"),
            serde_json::to_vec_pretty(&properties)?,
        )?;
        for doc in docs {
            // Object ids may include `/` (e.g. system/* kinds); keep a flat objects/ tree.
            let safe_id = doc.id.replace(['/', '\\'], "_");
            let path = dest.join("objects").join(format!("{safe_id}.json"));
            fs::write(path, serde_json::to_vec_pretty(&doc)?)?;
        }
        Ok(())
    }

    /// Imports a portable Central Space folder into this vault.
    pub fn import_space_folder(&self, src: &Path) -> Result<SpaceConfig, VaultError> {
        let manifest_bytes = fs::read(src.join("manifest.json"))?;
        let manifest: SpaceFolderManifest = serde_json::from_slice(&manifest_bytes)?;
        if manifest.format != CENTRAL_SPACE_FOLDER_FORMAT || manifest.version != 1 {
            return Err(VaultError::PortableFolder(format!(
                "unsupported folder format {}",
                manifest.format
            )));
        }
        let lowered = String::from_utf8_lossy(&manifest_bytes).to_ascii_lowercase();
        if FORBIDDEN_SEED_MARKERS
            .iter()
            .any(|marker| lowered.contains(marker))
        {
            return Err(VaultError::PortableFolder(
                "portable folder is not a Central Space export".to_string(),
            ));
        }

        let mut space = manifest.space;
        if self
            .list_spaces()?
            .iter()
            .any(|existing| existing.space_id == space.space_id)
        {
            space.space_id = format!("{}-imported", space.space_id);
        }
        self.indexer.upsert_space(&space)?;

        let type_bytes = fs::read(src.join("types.json"))?;
        let layouts: Vec<ObjectTypeLayoutConfig> = serde_json::from_slice(&type_bytes)?;
        for layout in layouts {
            let _ = self.seed_type_object_for_layout(&space.space_id, &layout)?;
            if self.indexer.schema_table_exists("type_layouts")? {
                self.indexer.upsert_type_layout(&space.space_id, &layout)?;
            }
        }
        let property_bytes = fs::read(src.join("properties.json"))?;
        let mut properties: Vec<RegisteredProperty> = serde_json::from_slice(&property_bytes)?;
        for property in &mut properties {
            property.space_id = space.space_id.clone();
            property.property_id = format!("{}-prop-{}", space.space_id, property.key);
            if self
                .property_object_by_key(&space.space_id, &property.key)?
                .is_none()
            {
                let created = self.create_property_object(
                    &space.space_id,
                    &property.key,
                    &property.name,
                    property.format.clone(),
                )?;
                self.apply_local(&created.id, |managed| {
                    managed.set_property(
                        false,
                        "is_system",
                        PropertyValue::Boolean(property.is_system),
                    )?;
                    Ok(())
                })?;
            }
            if self.indexer.schema_table_exists("space_properties")? {
                self.indexer.upsert_registered_property(property)?;
            }
        }

        let objects_dir = src.join("objects");
        if objects_dir.is_dir() {
            let automerge_dir = self.data_dir.join("automerge");
            fs::create_dir_all(&automerge_dir)?;
            for entry in fs::read_dir(&objects_dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                    continue;
                }
                let bytes = fs::read(&path)?;
                let mut doc: ObjectDoc = serde_json::from_slice(&bytes)?;
                doc.space_id = space.space_id.clone();
                let safe_am_id = doc.id.replace(['/', '\\'], "_");
                let am_path = automerge_dir.join(format!("{safe_am_id}.am"));
                fs::write(am_path, &doc.automerge_bytes)?;
                self.indexer.upsert_object(&doc)?;
            }
        }
        Ok(space)
    }

    /// Points a Space at another relay. Object rows are not rewritten.
    /// Dewey: `ENG.SYN.210.402.COR` (vault half).
    pub fn set_space_relay_url(
        &self,
        space_id: &str,
        relay_url: &str,
    ) -> Result<SpaceConfig, VaultError> {
        let relay_url = relay_url.trim();
        if relay_url.is_empty() {
            return Err(VaultError::RelayUrlRequired);
        }
        let mut space = self
            .list_spaces()?
            .into_iter()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        space.relay_url = Some(relay_url.to_string());
        self.indexer.upsert_space(&space)?;
        Ok(space)
    }

    /// Issues a UCAN capability for a new Space member.
    /// Dewey: `CVS.SHR.220.201.DSK`.
    pub fn invite_space_member(
        &self,
        space_id: &str,
        display_name: &str,
        audience_pubkey: &str,
        capability: UcanMemberCapability,
    ) -> Result<SpaceMember, VaultError> {
        let display_name = display_name.trim();
        let audience_pubkey = audience_pubkey.trim();
        if display_name.is_empty() || audience_pubkey.is_empty() {
            return Err(VaultError::InvalidMember);
        }
        if !self
            .list_spaces()?
            .iter()
            .any(|space| space.space_id == space_id)
        {
            return Err(VaultError::SpaceNotFound(space_id.to_string()));
        }
        let ability = capability.ability();
        let claims = serde_json::json!({
            "v": 1,
            "typ": "ucan",
            "iss": self.public_key_hex,
            "aud": audience_pubkey,
            "space": space_id,
            "can": [ability],
        });
        let payload = serde_json::to_vec(&claims)?;
        let cid = Blake3Hash::from_bytes(&payload).to_string();
        let signature = hex::encode(self.signing_key.sign(&payload).to_bytes());
        let token = serde_json::json!({
            "v": 1,
            "typ": "ucan",
            "iss": self.public_key_hex,
            "aud": audience_pubkey,
            "space": space_id,
            "can": [ability],
            "cid": cid,
            "signature": signature,
            "revoked": false,
        });
        let member = SpaceMember {
            member_id: format!("member-{}", uuid::Uuid::new_v4()),
            space_id: space_id.to_string(),
            display_name: display_name.to_string(),
            audience_pubkey: audience_pubkey.to_string(),
            capability,
            ucan_cid: cid,
            ucan_token_json: serde_json::to_string(&token)?,
            left_at: None,
        };
        let _ = self.indexer.upsert_space_member(&member);
        self.persist_space_member(&member)?;
        self.reconcile_access_ledger()?;
        Ok(member)
    }

    /// Revokes the member's UCAN capability when they leave.
    pub fn leave_space_member(&self, member_id: &str) -> Result<SpaceMember, VaultError> {
        let mut member = self
            .get_space_member_record(member_id)?
            .ok_or_else(|| VaultError::MemberNotFound(member_id.to_string()))?;
        let mut token: serde_json::Value = serde_json::from_str(&member.ucan_token_json)?;
        if let Some(object) = token.as_object_mut() {
            object.insert("revoked".to_string(), serde_json::Value::Bool(true));
        }
        member.ucan_token_json = serde_json::to_string(&token)?;
        member.left_at = Some(chrono::Utc::now().timestamp_millis());
        let _ = self.indexer.upsert_space_member(&member);
        self.persist_space_member(&member)?;
        self.reconcile_access_ledger()?;
        Ok(member)
    }

    pub fn list_space_members(&self, space_id: &str) -> Result<Vec<SpaceMember>, VaultError> {
        if self.indexer.schema_table_exists("space_members")? {
            return Ok(self.indexer.list_space_members(space_id)?);
        }
        let mut rows = Vec::new();
        for doc in self.member_objects(space_id)? {
            rows.push(self.space_member_from_object(&doc));
        }
        Ok(rows)
    }

    /// Dewey: `SHL.SET.230.201.DSK`.
    pub fn create_local_api_key(
        &self,
        space_ids: &[String],
        access: LocalApiKeyAccess,
    ) -> Result<LocalApiKey, VaultError> {
        self.issue_local_api_key(space_ids, access, None)
    }

    /// New key with an agent name, tier and named scopes (Agent Hub gate,
    /// `SHL.SET.230.203.DSK`). Unknown scope names are dropped. Blank labels
    /// are stored as none.
    pub fn create_local_api_key_with_grant(
        &self,
        space_ids: &[String],
        access: LocalApiKeyAccess,
        grant: &crate::types::LocalApiKeyGrant,
    ) -> Result<LocalApiKey, VaultError> {
        self.issue_local_api_key(space_ids, access, Some(grant))
    }

    fn issue_local_api_key(
        &self,
        space_ids: &[String],
        access: LocalApiKeyAccess,
        grant: Option<&crate::types::LocalApiKeyGrant>,
    ) -> Result<LocalApiKey, VaultError> {
        let label = grant
            .and_then(|g| g.label.as_deref())
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().take(64).collect::<String>());
        let tier = grant.map(|g| g.tier);
        let scopes = grant.map(|g| clean_scopes(&g.scopes));
        let allowed_types = grant.map(|g| g.allowed_types.clone()).unwrap_or_default();
        let space_ids: Vec<String> = space_ids
            .iter()
            .map(|space_id| space_id.trim().to_string())
            .filter(|space_id| !space_id.is_empty())
            .collect();
        if space_ids.is_empty() {
            return Err(VaultError::PortableFolder(
                "an API key needs at least one Space".to_string(),
            ));
        }
        let known = self.list_spaces()?;
        for space_id in &space_ids {
            if !known.iter().any(|space| space.space_id == *space_id) {
                return Err(VaultError::SpaceNotFound(space_id.clone()));
            }
        }
        // Return the raw bearer once; persist only hash + display prefix.
        let raw = format!("ck_{}", uuid::Uuid::new_v4().simple());
        let stored = LocalApiKey {
            key_id: format!("key-{}", uuid::Uuid::new_v4()),
            token: LocalApiKey::hash_raw_token(&raw),
            space_ids,
            access,
            created_at: chrono::Utc::now().timestamp_millis(),
            label,
            tier,
            scopes,
            allowed_types,
        };
        self.indexer.upsert_local_api_key(&stored)?;
        self.reconcile_access_ledger()?;
        Ok(LocalApiKey {
            token: raw,
            ..stored
        })
    }

    pub fn set_local_api_key_access(
        &self,
        key_id: &str,
        access: LocalApiKeyAccess,
    ) -> Result<LocalApiKey, VaultError> {
        let mut key = self
            .indexer
            .get_local_api_key(key_id)?
            .ok_or_else(|| VaultError::ApiKeyNotFound(key_id.to_string()))?;
        key.access = access;
        self.indexer.upsert_local_api_key(&key)?;
        self.reconcile_access_ledger()?;
        Ok(key)
    }

    pub fn get_local_api_key(&self, key_id: &str) -> Result<Option<LocalApiKey>, VaultError> {
        Ok(self.indexer.get_local_api_key(key_id)?)
    }

    pub fn list_local_api_keys(&self) -> Result<Vec<LocalApiKey>, VaultError> {
        Ok(self.indexer.list_local_api_keys()?)
    }

    /// Replace a key's named scopes (Settings > API keys). Unknown names are dropped.
    pub fn set_local_api_key_scopes(
        &self,
        key_id: &str,
        scopes: &[String],
    ) -> Result<LocalApiKey, VaultError> {
        let mut key = self
            .indexer
            .get_local_api_key(key_id)?
            .ok_or_else(|| VaultError::ApiKeyNotFound(key_id.to_string()))?;
        key.scopes = Some(clean_scopes(scopes));
        self.indexer.upsert_local_api_key(&key)?;
        Ok(key)
    }

    /// Record one call made with a key (Agent Hub audit log).
    pub fn record_local_api_call(
        &self,
        entry: &crate::types::LocalApiAuditEntry,
    ) -> Result<(), VaultError> {
        Ok(self.indexer.insert_local_api_audit(entry)?)
    }

    /// Newest calls first.
    pub fn list_local_api_audit(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::types::LocalApiAuditEntry>, VaultError> {
        Ok(self.indexer.list_local_api_audit(limit)?)
    }

    pub fn revoke_local_api_key(&self, key_id: &str) -> Result<bool, VaultError> {
        let deleted = self.indexer.delete_local_api_key(key_id)?;
        self.reconcile_access_ledger()?;
        Ok(deleted)
    }

    /// Resolve a raw bearer token to the stored key row (hash compare).
    pub fn authenticate_local_api_key(
        &self,
        raw_token: &str,
    ) -> Result<Option<LocalApiKey>, VaultError> {
        let raw = raw_token.trim();
        if raw.is_empty() {
            return Ok(None);
        }
        let expected = LocalApiKey::hash_raw_token(raw);
        for key in self.indexer.list_local_api_keys()? {
            if key.token == expected {
                return Ok(Some(key));
            }
            // Legacy plaintext rows (pre-sprint-56) still authenticate until rotated.
            if !key.is_hashed_at_rest() && key.token == raw {
                return Ok(Some(key));
            }
        }
        Ok(None)
    }
}

fn clean_scopes(scopes: &[String]) -> Vec<String> {
    crate::types::LOCAL_API_SCOPES
        .iter()
        .filter(|known| scopes.iter().any(|s| s.trim() == **known))
        .map(|s| s.to_string())
        .collect()
}
