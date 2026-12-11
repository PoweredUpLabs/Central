use crate::crdt::{CrdtError, ManagedDoc};
use crate::indexer::{IndexerError, SqliteIndexer, ViewQueryResult};
use crate::types::{
    BinEntry, Blake3Hash, FilterPredicate, HeaderPosition, JoinedCommunityHub, LegacyViewMode,
    ObjectDoc, ObjectLayout, ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig,
    PropertiesViewMode, PropertyFormat, PropertyValue, QueryCapability, RegisteredProperty,
    SelectOptionPill, ShareGrant, SpaceConfig, SpaceId, ViewProperties, Visibility,
};
use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("I/O error in local vault: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite indexer error: {0}")]
    Indexer(#[from] IndexerError),
    #[error("CRDT error: {0}")]
    Crdt(#[from] CrdtError),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("hex decode error: {0}")]
    Hex(#[from] hex::FromHexError),
    #[error("object not found in vault: {0}")]
    ObjectNotFound(String),
    #[error("object type not found in space {space_id}: {type_key}")]
    TypeNotFound { space_id: String, type_key: String },
    #[error("gallery thumbnail is {0} bytes; budget is 20480")]
    ThumbnailBudget(usize),
    #[error("space not found: {0}")]
    SpaceNotFound(String),
    #[error("community hub id, display name, and relay URL are required")]
    InvalidCommunityHub,
    #[error("object revision not found: {0}")]
    RevisionNotFound(String),
    #[error("no newer revision to restore")]
    NothingToRestoreForward,
    #[error("member not found: {0}")]
    MemberNotFound(String),
    #[error("api key not found: {0}")]
    ApiKeyNotFound(String),
    #[error("member name and audience are required")]
    InvalidMember,
    #[error("holder does not have the space root capability")]
    NotSpaceRootHolder,
    #[error("relay URL is required")]
    RelayUrlRequired,
    #[error("portable space folder: {0}")]
    PortableFolder(String),
    #[error("{0}")]
    InvalidInput(String),
    #[error("access denied: {0}")]
    AccessDenied(String),
    #[error("property format is fixed after creation for {key}")]
    FormatFixed { key: String },
    #[error("property scope is fixed after creation for {key}")]
    ScopeFixed { key: String },
    #[error("template stamp is read-only")]
    StampReadOnly,
    #[error("template version is not newer than the stamped version")]
    TemplateVersionNotNewer,
    #[error("object link target {target_id} is not an allowed type")]
    ObjectLinkTypeRejected { target_id: String },
    #[error("value does not match property format {format}")]
    InvalidPropertyValue { format: String },
    #[error("the space conversation stays for the life of the space")]
    ConversationStays,
    /// Dewey: `ENG.VLT.300.201.COR`.
    #[error("{item} is a System item and is locked: it can't be {change}")]
    SchemaLocked { item: String, change: &'static str },
    #[error("device {0} is not one of the owner's devices")]
    DeviceNotOwner(String),
    #[error("disk full: write refused; previous vault state left readable")]
    DiskFull,
}

/// Content-addressed UCAN root for a space. Stable for the same owner and space id.
pub fn derive_ucan_root_cid(owner_pubkey: &str, space_id: &str) -> String {
    let payload = format!(
        "{{\"v\":1,\"typ\":\"ucan-root\",\"iss\":\"{owner_pubkey}\",\"space\":\"{space_id}\",\"can\":\"space/admin\"}}"
    );
    Blake3Hash::from_bytes(payload.as_bytes()).to_string()
}

/// Content-addressed gallery thumbnail returned with a vault query (`CVS.QRY.240.102.DSK`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryThumbnailBinding {
    pub object_id: String,
    pub cid: Blake3Hash,
    pub byte_len: usize,
}

/// Same 20KB ceiling as `storage_cas::MAX_THUMBNAIL_BYTES`.
pub const GALLERY_THUMBNAIL_MAX_BYTES: usize = 20 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredMasterIdentity {
    pub secret_key_hex: String,
    pub public_key_hex: String,
    pub created_at: i64,
}

/// Manages the local-first SQLite WAL database, Automerge change log + projection,
/// master Ed25519 identity keypair, Spaces, System/Custom Object Types, and live Objects.
pub struct VaultManager {
    pub(crate) data_dir: PathBuf,
    pub(crate) indexer: SqliteIndexer,
    pub(crate) signing_key: SigningKey,
    pub(crate) public_key_hex: String,
    /// Per-device Automerge actor (not the account signing key).
    pub(crate) automerge_actor: [u8; 16],
    pub(crate) _lock: crate::store::lock::VaultLock,
    pub(crate) open_integrity: crate::store::IntegrityReport,
    /// Phrase-derived account / device / space keys (sprint 42). Absent only during
    /// construction before crypto is attached.
    pub(crate) crypto: Option<crate::store::account::VaultCryptoState>,
}

impl VaultManager {
    /// Initializes a clean local vault at `data_dir` or loads an existing one.
    ///
    /// Sprint 42: identity comes from a BIP-39 phrase kept in a sibling sealed
    /// secret store (`{data_dir}.secrets`). A legacy `master_identity.json` is
    /// migrated once into that store as a device key and then deleted. A vault
    /// that never had a phrase gets a fresh one on first open (sprint 50 shows it).
    pub fn init_or_load(data_dir: impl AsRef<Path>) -> Result<Self, VaultError> {
        let data_dir = data_dir.as_ref().to_path_buf();
        let secrets_path = crate::store::account::default_secrets_path(&data_dir);
        let store = vault_keys::SealedFileStore::open(
            &secrets_path,
            crate::store::account::LOCAL_SECRETS_PASSPHRASE,
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        Self::init_with_crypto(&data_dir, None, &store)
    }

    /// Open or create a vault whose account identity comes from `phrase`.
    pub fn init_with_phrase(
        data_dir: impl AsRef<Path>,
        phrase: &vault_keys::Phrase,
        store: &dyn vault_keys::SecretStore,
    ) -> Result<Self, VaultError> {
        Self::init_with_crypto(data_dir.as_ref(), Some(phrase), store)
    }

    pub(crate) fn init_with_crypto(
        data_dir: &Path,
        phrase: Option<&vault_keys::Phrase>,
        store: &dyn vault_keys::SecretStore,
    ) -> Result<Self, VaultError> {
        fs::create_dir_all(data_dir)?;
        fs::create_dir_all(data_dir.join("automerge"))?;

        let lock = crate::store::lock::VaultLock::acquire(data_dir)?;
        let crypto = crate::store::account::load_or_create_crypto(data_dir, phrase, store)?;
        let public_key_hex = crypto.account_public_hex();
        let signing_key = crypto.device_signing.clone();
        let automerge_actor = load_or_create_automerge_actor(data_dir)?;

        let db_path = data_dir.join("vault.sqlite");
        let indexer = SqliteIndexer::open(&db_path)?;

        let mut manager = Self {
            data_dir: data_dir.to_path_buf(),
            indexer,
            signing_key,
            public_key_hex,
            automerge_actor,
            _lock: lock,
            open_integrity: crate::store::IntegrityReport::default(),
            crypto: Some(crypto),
        };

        let _ = manager.import_all_legacy_am_files();
        manager.open_integrity = manager.check_integrity()?;
        if !manager.open_integrity.affected_object_ids.is_empty()
            || !manager.open_integrity.sqlite_ok
        {
            tracing::warn!(
                sqlite_ok = manager.open_integrity.sqlite_ok,
                quarantined = manager.open_integrity.quarantined_rows,
                "vault integrity check quarantined rows"
            );
        }

        if manager.indexer.list_spaces()?.is_empty() {
            manager.seed_fresh_vault()?;
        }
        manager.ensure_account_space()?;
        manager.ensure_space_keys_for_all_spaces()?;
        manager.ensure_schema_objects_migrated()?;
        manager.ensure_zettelkasten_migrated()?;
        manager.ensure_sprint23()?;
        crate::model::migrate39::run_data_migrations(&manager)?;
        for space in manager.indexer.list_spaces()? {
            manager.reconcile_schema_tiers(&space.space_id)?;
        }
        manager.ensure_search_index()?;
        manager.reconcile_access_ledger()?;

        Ok(manager)
    }

    /// Wipes the local SQLite database, WAL files, master identity, and Automerge binary store,
    /// then re-bootstraps a fresh empty vault with Personal Vault and the system types.
    pub fn reset_vault(&mut self) -> Result<(), VaultError> {
        // Replace indexer with an in-memory connection first so SQLite file locks are released on Windows & Linux
        self.indexer = SqliteIndexer::open_in_memory()?;

        let data_dir = self.data_dir.clone();
        let db_path = data_dir.join("vault.sqlite");
        let wal_path = data_dir.join("vault.sqlite-wal");
        let shm_path = data_dir.join("vault.sqlite-shm");
        let id_path = data_dir.join("master_identity.json");
        let am_dir = data_dir.join("automerge");
        let lock_path = data_dir.join("central.lock");

        // Release the exclusive lock before wiping so init_or_load can reacquire.
        let dummy = data_dir.join(".reset-lock-tmp");
        let _ = fs::create_dir_all(&dummy);
        let old_lock = std::mem::replace(
            &mut self._lock,
            crate::store::lock::VaultLock::acquire(&dummy)?,
        );
        drop(old_lock);
        let _ = fs::remove_dir_all(&dummy);

        for p in [&db_path, &wal_path, &shm_path, &id_path, &lock_path] {
            if p.exists() {
                let _ = fs::remove_file(p);
            }
        }
        if am_dir.exists() {
            let _ = fs::remove_dir_all(&am_dir);
        }
        let cas_dir = data_dir.join("cas");
        if cas_dir.exists() {
            let _ = fs::remove_dir_all(&cas_dir);
        }

        let fresh = Self::init_or_load(&data_dir)?;
        *self = fresh;
        Ok(())
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn public_key_hex(&self) -> &str {
        &self.public_key_hex
    }

    /// Integrity report captured during [`Self::init_or_load`].
    pub fn open_integrity_report(&self) -> &crate::store::IntegrityReport {
        &self.open_integrity
    }

    /// Low-level SQLite projection access for engines that must mutate the index.
    /// **Do not query objects through this** — callers (UI, HTTP, MCP) must use
    /// [`Self::query_objects`] (`ENG.VLT.220.101.COR`).
    pub fn indexer(&self) -> &SqliteIndexer {
        &self.indexer
    }

    fn seed_fresh_vault(&mut self) -> Result<(), VaultError> {
        // One vault / one shell: seed only the private Personal Vault.
        // Users create additional Spaces/channels via the shell ("+ New Space").
        let space_id = "space-personal-vault";
        let cfg = SpaceConfig {
            space_id: space_id.to_string(),
            name: "Personal Vault".to_string(),
            visibility: Visibility::Private,
            owner_pubkey: self.public_key_hex.clone(),
            ucan_root_cid: derive_ucan_root_cid(&self.public_key_hex, space_id),
            relay_url: None,
            installed_packs: Vec::new(),
        };
        self.indexer.upsert_space(&cfg)?;
        self.register_space_keys(space_id, "Personal Vault")?;
        self.seed_system_types_for_space(space_id)?;
        Ok(())
    }

    pub fn seed_system_types_for_space(&self, space_id: &str) -> Result<(), VaultError> {
        self.ensure_system_property_objects(space_id)?;
        let system_types: &[(ObjectType, &str, &str, &str, ObjectLayout, &[&str])] = &[
            (
                ObjectType::Page,
                "Page",
                "Pages",
                "home",
                ObjectLayout::Basic,
                &[],
            ),
            (
                ObjectType::Note,
                "Note",
                "Notes",
                "home",
                ObjectLayout::Basic,
                &["status", "tag"],
            ),
            (
                ObjectType::Task,
                "Task",
                "Tasks",
                "check_box",
                ObjectLayout::Task,
                &[
                    "status",
                    "priority",
                    "due_date",
                    "start_minute_24h",
                    "duration_minutes",
                ],
            ),
            (
                ObjectType::Person,
                "Person / Contact",
                "Person / Contacts",
                "person",
                ObjectLayout::Profile,
                &["email", "phone", "organization"],
            ),
            (
                ObjectType::Project,
                "Project",
                "Projects",
                "hub",
                ObjectLayout::Basic,
                &["status", "priority", "lead_person"],
            ),
            (
                ObjectType::Invoice,
                "Invoice",
                "Invoices",
                "star",
                ObjectLayout::Basic,
                &["status", "amount", "client"],
            ),
            (
                ObjectType::Transaction,
                "Financial Transaction",
                "Financial Transactions",
                "settings",
                ObjectLayout::Basic,
                &["status", "amount", "debit_account", "credit_account"],
            ),
            (
                ObjectType::Agent,
                "Agent",
                "Agents",
                "stars_filled",
                ObjectLayout::Profile,
                &["routing_preference", "temperature", "system_prompt"],
            ),
        ];

        // Seed typed space-wide properties first so panel stubs do not lock
        // `status` / `priority` in as Text before Select options exist.
        self.seed_default_space_properties(space_id)?;

        for (obj_type, singular, plural, icon, layout_type, panel_props) in system_types {
            // Ensure panel property objects exist before the type references them.
            for prop_key in *panel_props {
                if self.property_object_by_key(space_id, prop_key)?.is_none() {
                    let _ = self.create_property_object(
                        space_id,
                        prop_key,
                        prop_key,
                        PropertyFormat::Text,
                    )?;
                }
            }
            let header_properties = match obj_type {
                ObjectType::Note | ObjectType::Page => Vec::new(),
                _ => vec!["status".to_string(), "priority".to_string()],
            };
            let layout = ObjectTypeLayoutConfig {
                object_type: obj_type.clone(),
                singular_name: (*singular).to_string(),
                plural_name: (*plural).to_string(),
                icon_token: (*icon).to_string(),
                category: ObjectTypeCategory::SystemType,
                layout: layout_type.clone(),
                header_position: HeaderPosition::Left,
                properties_view: PropertiesViewMode::Line,
                full_width: false,
                template_ids: Vec::new(),
                header_properties,
                panel_properties: panel_props.iter().map(|s| (*s).to_string()).collect(),
                hidden_properties: vec!["Links".to_string(), "Backlinks".to_string()],
            };
            let _ = self.seed_type_object_for_layout(space_id, &layout)?;
            // Keep writing layouts while the side table still exists (pre-3802).
            if self.indexer.schema_table_exists("type_layouts")? {
                self.indexer.upsert_type_layout(space_id, &layout)?;
            }
        }

        // CNTRL-F-035 (#198): Up, X and Library on Note's header.
        self.ensure_zettelkasten_properties(space_id)?;
        self.reconcile_schema_tiers(space_id)?;
        Ok(())
    }

    fn seed_default_space_properties(&self, space_id: &str) -> Result<(), VaultError> {
        // Seed standard space-wide property definitions (`status`, `priority`, …).
        let default_props: &[(&str, &str, PropertyFormat, &[(&str, &str, &str)])] = &[
            (
                "status",
                "Status",
                PropertyFormat::Select,
                crate::TASK_STATUS_OPTIONS,
            ),
            (
                "priority",
                "Priority",
                PropertyFormat::Select,
                &[
                    ("opt-low", "Low", "blue"),
                    ("opt-medium", "Medium", "purple"),
                    ("opt-high", "High", "red"),
                ],
            ),
            ("amount", "Amount", PropertyFormat::Number, &[]),
            ("done", "Done", PropertyFormat::Checkbox, &[]),
            ("due_date", "Due date", PropertyFormat::Date, &[]),
            (
                "related_object",
                "Related Object",
                PropertyFormat::Objects,
                &[],
            ),
        ];

        for (key, name, format, options) in default_props {
            let prop = if let Some(existing) = self.property_object_by_key(space_id, key)? {
                existing
            } else {
                let created =
                    self.create_property_object(space_id, key, name, (*format).clone())?;
                self.apply_local(&created.id, |managed| {
                    managed.set_property(false, "is_system", PropertyValue::Boolean(true))?;
                    Ok(())
                })?
            };
            let mut seeded_ids = Vec::new();
            for (index, (option_key, option_label, color)) in options.iter().enumerate() {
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
            if *key == "status" && !seeded_ids.is_empty() {
                let _ = self.reorder_option_objects(&prop.id, &seeded_ids);
            }
            if self.indexer.schema_table_exists("space_properties")? {
                let pills: Vec<SelectOptionPill> = options
                    .iter()
                    .map(|(id, n, c)| SelectOptionPill {
                        option_id: (*id).to_string(),
                        name: (*n).to_string(),
                        color_token: (*c).to_string(),
                    })
                    .collect();
                self.indexer
                    .upsert_registered_property(&RegisteredProperty {
                        property_id: prop.id.clone(),
                        space_id: space_id.to_string(),
                        key: (*key).to_string(),
                        name: (*name).to_string(),
                        format: (*format).clone(),
                        icon_token: "settings".to_string(),
                        options: pills,
                        is_system: true,
                    })?;
            }
        }

        Ok(())
    }

    pub fn list_spaces(&self) -> Result<Vec<SpaceConfig>, VaultError> {
        Ok(self
            .indexer
            .list_spaces()?
            .into_iter()
            .filter(|s| s.space_id != crate::store::account::ACCOUNT_SPACE_ID)
            .collect())
    }

    pub fn create_space(&self, name: &str, is_private: bool) -> Result<SpaceConfig, VaultError> {
        let slug: String = name
            .trim()
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let space_id = format!(
            "space-{}-{}",
            slug.trim_matches('-'),
            &Uuid::new_v4().to_string()[..6]
        );
        let visibility = if is_private {
            Visibility::Private
        } else {
            Visibility::SharedSpace
        };

        let cfg = SpaceConfig {
            space_id: space_id.clone(),
            name: name.trim().to_string(),
            visibility,
            owner_pubkey: self.public_key_hex.clone(),
            ucan_root_cid: derive_ucan_root_cid(&self.public_key_hex, &space_id),
            relay_url: None,
            installed_packs: Vec::new(),
        };
        self.indexer.upsert_space(&cfg)?;
        self.register_space_keys(&space_id, name.trim())?;
        self.seed_system_types_for_space(&space_id)?;
        self.install_central_seed_library(&space_id)?;
        self.ensure_space_conversation(&space_id)?;
        Ok(cfg)
    }

    pub fn join_community_hub(&self, mut hub: JoinedCommunityHub) -> Result<(), VaultError> {
        hub.hub_id = hub.hub_id.trim().to_string();
        hub.display_name = hub.display_name.trim().to_string();
        hub.relay_url = hub.relay_url.trim().to_string();
        if hub.hub_id.is_empty() || hub.display_name.is_empty() || hub.relay_url.is_empty() {
            return Err(VaultError::InvalidCommunityHub);
        }
        let joined_at = chrono::Utc::now().timestamp_millis();
        self.indexer.upsert_community_hub(&hub, joined_at)?;
        Ok(())
    }

    pub fn list_joined_community_hubs(&self) -> Result<Vec<JoinedCommunityHub>, VaultError> {
        Ok(self.indexer.list_community_hubs()?)
    }

    pub fn list_types_with_counts(
        &self,
        space_id: &str,
    ) -> Result<Vec<(ObjectTypeLayoutConfig, u32)>, VaultError> {
        let mut layouts = Vec::new();
        for doc in self.type_objects(space_id)? {
            layouts.push(self.layout_config_from_type_object(&doc)?);
        }
        if layouts.is_empty() && self.indexer.schema_table_exists("type_layouts")? {
            layouts = self.indexer.list_type_layouts(space_id)?;
        }
        let mut out = Vec::with_capacity(layouts.len());
        for layout in layouts {
            let count = self
                .indexer
                .count_objects_by_type(space_id, &layout.object_type)?;
            out.push((layout, count));
        }
        Ok(out)
    }

    /// Type layout from the type object (falls back to the side table before 3802).
    pub fn get_type_layout_config(
        &self,
        space_id: &str,
        object_type: &ObjectType,
    ) -> Result<Option<ObjectTypeLayoutConfig>, VaultError> {
        if let Some(doc) = self.type_object_by_key(space_id, object_type.canonical_name())? {
            return Ok(Some(self.layout_config_from_type_object(&doc)?));
        }
        if self.indexer.schema_table_exists("type_layouts")? {
            return Ok(self.indexer.get_type_layout(space_id, object_type)?);
        }
        Ok(None)
    }

    /// Creates a custom ObjectType layout in a Space (typed object DB write).
    /// Dewey: `ENG.VLT.220.201.COR` (create path).
    pub fn create_custom_type(
        &self,
        space_id: &str,
        type_name: &str,
        default_property_names: Vec<String>,
    ) -> Result<ObjectTypeLayoutConfig, VaultError> {
        let trimmed = type_name.trim();
        let key: String = trimmed
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let obj_type = ObjectType::Custom(key.clone());

        let mut panel_props = Vec::new();
        let mut panel_ids = Vec::new();
        for prop_name in default_property_names {
            let p_trimmed = prop_name.trim();
            if p_trimmed.is_empty() {
                continue;
            }
            let p_key: String = p_trimmed
                .to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let prop = if let Some(existing) = self.property_object_by_key(space_id, &p_key)? {
                existing
            } else {
                self.create_property_object(space_id, &p_key, p_trimmed, PropertyFormat::Text)?
            };
            panel_ids.push(prop.id);
            panel_props.push(p_key);
        }

        let type_doc = self.create_type_object(
            space_id,
            &key,
            trimmed,
            &format!("{trimmed}s"),
            ObjectLayout::Basic,
        )?;
        let featured_ids: Vec<String> = ["status", "priority"]
            .iter()
            .filter_map(|k| {
                self.property_object_by_key(space_id, k)
                    .ok()
                    .flatten()
                    .map(|doc| doc.id)
            })
            .collect();
        let hidden_ids: Vec<String> = ["links", "backlinks", "Links", "Backlinks"]
            .iter()
            .filter_map(|k| {
                self.property_object_by_key(space_id, &k.to_ascii_lowercase())
                    .ok()
                    .flatten()
                    .map(|doc| doc.id)
                    .or_else(|| Some(format!("{space_id}-prop-{k}")))
            })
            .collect();
        self.apply_local(&type_doc.id, |managed| {
            managed.set_property(
                false,
                "panel_properties",
                PropertyValue::Objects(panel_ids.clone()),
            )?;
            managed.set_property(
                false,
                "featured_properties",
                PropertyValue::Objects(featured_ids.clone()),
            )?;
            managed.set_property(
                false,
                "hidden_properties",
                PropertyValue::Objects(hidden_ids.clone()),
            )?;
            Ok(())
        })?;

        let layout = ObjectTypeLayoutConfig {
            object_type: obj_type,
            singular_name: trimmed.to_string(),
            plural_name: format!("{trimmed}s"),
            icon_token: "extension".to_string(),
            category: ObjectTypeCategory::MyType,
            layout: ObjectLayout::Basic,
            header_position: HeaderPosition::Left,
            properties_view: PropertiesViewMode::Line,
            full_width: false,
            template_ids: Vec::new(),
            header_properties: vec!["status".to_string(), "priority".to_string()],
            panel_properties: panel_props,
            hidden_properties: vec!["Links".to_string(), "Backlinks".to_string()],
        };
        if self.indexer.schema_table_exists("type_layouts")? {
            self.indexer.upsert_type_layout(space_id, &layout)?;
        }
        self.ensure_type_widget(space_id, &layout)?;
        Ok(layout)
    }

    /// Updates an existing ObjectType layout in a Space (name and/or panel properties).
    /// Dewey: `ENG.VLT.220.201.COR` (update path).
    /// Sets a type's plural name (`SHL.RSB.310.201`). An empty plural saves as the
    /// name plus "s". Allowed on System types too: only the name is locked (#191).
    /// Returns the plural that was saved.
    pub fn set_type_plural_name(&self, type_id: &str, plural: &str) -> Result<String, VaultError> {
        let doc = self
            .get_object(type_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(type_id.to_string()))?;
        let trimmed = plural.trim();
        let next = if trimmed.is_empty() {
            format!("{}s", crate::model::type_object::type_name(&doc))
        } else {
            trimmed.to_string()
        };
        if crate::model::type_object::type_plural_name(&doc) != next {
            let value = next.clone();
            self.apply_local(type_id, |managed| {
                managed.set_property(false, "plural_name", PropertyValue::Text(value))?;
                Ok(())
            })?;
        }
        Ok(next)
    }

    pub fn update_object_type(
        &self,
        space_id: &str,
        type_key: &str,
        singular_name: Option<&str>,
        panel_property_names: Option<Vec<String>>,
    ) -> Result<ObjectTypeLayoutConfig, VaultError> {
        let resolved = self.resolve_type_from_key(space_id, type_key);
        let canonical = resolved.canonical_name().to_string();
        let type_doc = self
            .type_object_by_key(space_id, &canonical)?
            .ok_or_else(|| VaultError::TypeNotFound {
                space_id: space_id.to_string(),
                type_key: type_key.to_string(),
            })?;

        let mut layout = self.layout_config_from_type_object(&type_doc)?;

        if let Some(name) = singular_name {
            let trimmed = name.trim();
            if !trimmed.is_empty() && trimmed != layout.singular_name.trim() {
                self.reject_locked_schema_doc(&type_doc, crate::schema_tier::SchemaChange::Rename)?;
                layout.singular_name = trimmed.to_string();
                layout.plural_name = format!("{trimmed}s");
                self.apply_local(&type_doc.id, |managed| {
                    managed.set_property(
                        false,
                        "name",
                        PropertyValue::Text(trimmed.to_string()),
                    )?;
                    managed.set_property(
                        false,
                        "title",
                        PropertyValue::Text(trimmed.to_string()),
                    )?;
                    managed.set_property(
                        false,
                        "plural_name",
                        PropertyValue::Text(format!("{trimmed}s")),
                    )?;
                    Ok(())
                })?;
            }
        }

        if let Some(prop_names) = panel_property_names {
            let mut panel_props = Vec::new();
            let mut panel_ids = Vec::new();
            for prop_name in prop_names {
                let p_trimmed = prop_name.trim();
                if p_trimmed.is_empty() {
                    continue;
                }
                let p_key: String = p_trimmed
                    .to_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                    .collect();
                let prop = if let Some(existing) = self.property_object_by_key(space_id, &p_key)? {
                    existing
                } else {
                    self.create_property_object(space_id, &p_key, p_trimmed, PropertyFormat::Text)?
                };
                panel_ids.push(prop.id);
                panel_props.push(p_key);
            }
            layout.panel_properties = panel_props;
            self.apply_local(&type_doc.id, |managed| {
                managed.set_property(
                    false,
                    "panel_properties",
                    PropertyValue::Objects(panel_ids.clone()),
                )?;
                Ok(())
            })?;
        }

        if self.indexer.schema_table_exists("type_layouts")? {
            self.indexer.upsert_type_layout(space_id, &layout)?;
        }
        Ok(layout)
    }

    pub fn resolve_type_from_key(&self, space_id: &str, type_key: &str) -> ObjectType {
        match type_key {
            "note" | "page / note" => ObjectType::Note,
            "page" => ObjectType::Page,
            "task" => ObjectType::Task,
            "person" | "contact" | "person / contact" => ObjectType::Person,
            "project" => ObjectType::Project,
            "invoice" => ObjectType::Invoice,
            "transaction" | "financial_transaction" | "financial transaction" => {
                ObjectType::Transaction
            }
            "system/agent" | "agent" => ObjectType::Agent,
            "system/view" | "view" => ObjectType::View,
            "system/template" | "template" => ObjectType::Template,
            "system/type" => ObjectType::TypeObject,
            "system/property" => ObjectType::PropertyObject,
            "system/option" => ObjectType::OptionObject,
            "system/member" => ObjectType::MemberObject,
            "time_block" => ObjectType::TimeBlock,
            other => {
                if let Ok(Some(doc)) = self.type_object_by_key(space_id, other) {
                    if let Some(key) = crate::model::type_key_of(&doc) {
                        // User-defined types stay Custom even when the slug collides
                        // with a built-in name (e.g. create_custom_type("Recipe")).
                        if crate::model::type_is_system(&doc) {
                            return ObjectType::from_canonical_name(&key)
                                .unwrap_or(ObjectType::Custom(key));
                        }
                        return ObjectType::Custom(key);
                    }
                }
                if self
                    .indexer
                    .schema_table_exists("type_layouts")
                    .unwrap_or(false)
                {
                    if let Ok(layouts) = self.indexer.list_type_layouts(space_id) {
                        if let Some(found) = layouts.into_iter().find(|l| {
                            l.object_type.canonical_name() == other
                                || l.singular_name.eq_ignore_ascii_case(other)
                        }) {
                            return found.object_type;
                        }
                    }
                }
                if let Ok(types) = self.type_objects(space_id) {
                    if let Some(found) = types
                        .into_iter()
                        .find(|doc| crate::model::type_name(doc).eq_ignore_ascii_case(other))
                    {
                        if let Some(key) = crate::model::type_key_of(&found) {
                            return ObjectType::from_canonical_name(&key)
                                .unwrap_or(ObjectType::Custom(key));
                        }
                    }
                }
                ObjectType::Custom(other.to_string())
            }
        }
    }

    /// Creates a new `ObjectDoc` backed by an Automerge CRDT document, signs it with the vault's
    /// master Ed25519 keypair, persists `.am` binary on disk, and indexes into SQLite WAL.
    /// Dewey: `ENG.VLT.220.202.COR`.
    pub fn create_object(
        &self,
        space_id: &str,
        object_type: ObjectType,
        title: &str,
        initial_status: Option<&str>,
    ) -> Result<ObjectDoc, VaultError> {
        let obj_id = format!("obj-{}", Uuid::new_v4());
        self.create_object_with_id(&obj_id, space_id, object_type, title, initial_status)
    }

    /// Same write as [`Self::create_object`] with a caller-chosen id.
    /// Journal days and synced trees use stable ids so two devices can be compared.
    pub fn create_object_with_id(
        &self,
        object_id: &str,
        space_id: &str,
        object_type: ObjectType,
        title: &str,
        initial_status: Option<&str>,
    ) -> Result<ObjectDoc, VaultError> {
        let object_id = object_id.trim();
        if object_id.is_empty() {
            return Err(VaultError::InvalidInput("object id is empty".into()));
        }
        if self.indexer.get_object(object_id)?.is_some() {
            return Err(VaultError::InvalidInput(format!(
                "object id already exists: {object_id}"
            )));
        }
        let obj_id = object_id.to_string();
        let visibility =
            if space_id == "space-personal-vault" || space_id.starts_with("space-owner-") {
                Visibility::Private
            } else {
                Visibility::SharedSpace
            };

        let mut managed = ManagedDoc::new(&obj_id, space_id, object_type.clone(), visibility)?;
        let clean_title = if title.trim().is_empty() {
            if matches!(object_type, ObjectType::Note) {
                String::new()
            } else {
                format!("Untitled {}", object_type.display_name())
            }
        } else {
            title.trim().to_string()
        };

        managed.set_property(false, "title", PropertyValue::Text(clean_title))?;
        let status = crate::canonical_task_status_owned(initial_status.unwrap_or("Backlog"));
        let start_done = object_type == ObjectType::Task
            && crate::status_values_eq(&status, crate::TASK_STATUS_DONE);
        if object_type.property_applies("status") {
            managed.set_property(false, "status", PropertyValue::Select(status))?;
        }
        if object_type.property_applies("priority") {
            managed.set_property(
                false,
                "priority",
                PropertyValue::Select("Medium".to_string()),
            )?;
        }

        match &object_type {
            ObjectType::Task | ObjectType::TimeBlock => {
                managed.set_property(false, "done", PropertyValue::Boolean(start_done))?;
                managed.set_property(false, "start_minute_24h", PropertyValue::Number(540.0))?;
                managed.set_property(false, "duration_minutes", PropertyValue::Number(60.0))?;
            }
            ObjectType::Invoice | ObjectType::Transaction => {
                managed.set_property(false, "amount", PropertyValue::Number(0.0))?;
            }
            ObjectType::Person => {
                managed.set_property(false, "email", PropertyValue::Text(String::new()))?;
                // Phone defaults to private vault property!
                managed.set_property(true, "phone", PropertyValue::Text(String::new()))?;
            }
            ObjectType::Agent => {
                managed.set_property(
                    false,
                    "routing_preference",
                    PropertyValue::Select("hybrid_local_first".to_string()),
                )?;
                managed.set_property(false, "temperature", PropertyValue::Number(0.2))?;
            }
            _ => {}
        }

        // Attach any custom default properties configured on the type layout
        if let Ok(Some(layout)) = self.get_type_layout_config(space_id, &object_type) {
            for prop_key in &layout.panel_properties {
                if let Ok(Some(record)) = self.library_property(space_id, prop_key) {
                    if record.scope != crate::types::PropertyScope::Space {
                        continue;
                    }
                }
                if !object_type.property_applies(prop_key) {
                    continue;
                }
                if !managed.doc.public_properties.contains_key(prop_key)
                    && !managed.doc.private_properties.contains_key(prop_key)
                {
                    let format = panel_property_format(self, space_id, prop_key).or_else(|| {
                        (prop_key == crate::DUE_DATE_KEY).then_some(PropertyFormat::Date)
                    });
                    let value = match format {
                        Some(format) => match empty_panel_property_value(format) {
                            Some(value) => value,
                            None => continue,
                        },
                        None => PropertyValue::Text(String::new()),
                    };
                    managed.set_property(false, prop_key.clone(), value)?;
                }
            }
        }

        // System property values from change metadata.
        let now = chrono::Utc::now().timestamp_millis();
        let author = self.public_key_hex.clone();
        managed.set_property(false, "created_date", PropertyValue::DateTime(now))?;
        managed.set_property(false, "last_modified_date", PropertyValue::DateTime(now))?;
        managed.set_property(false, "created_by", PropertyValue::Text(author.clone()))?;
        managed.set_property(false, "last_modified_by", PropertyValue::Text(author))?;
        managed.set_property(
            false,
            "type",
            PropertyValue::Text(object_type.canonical_name().to_string()),
        )?;
        if let Some(title) = managed.doc.public_properties.get("title").cloned() {
            managed.set_property(false, "name", title)?;
        }

        let doc = self.commit_new_managed(managed)?;
        let summary = format!("Created {}", doc.title());
        self.append_object_history(&doc, &summary)?;
        Ok(doc)
    }

    pub fn get_object(&self, object_id: &str) -> Result<Option<ObjectDoc>, VaultError> {
        Ok(self.indexer.get_object(object_id)?)
    }

    /// One object read for any caller that is not the owner (API key, UCAN, plugin).
    ///
    /// Checks the Space, the object scope and the private-property rule in one place.
    /// `Ok(None)`: no such object. `Err(AccessDenied)`: outside the capability.
    /// `write` asks for write access (the caller checks its own write scope too).
    /// Dewey: `ENG.VLT.420.401.COR`.
    pub fn get_object_with_capability(
        &self,
        object_id: &str,
        capability: &QueryCapability,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        let Some(mut doc) = self.indexer.get_object(object_id)? else {
            return Ok(None);
        };
        if let QueryCapability::Grantee { grantee_key, .. } = capability {
            return match self.check_access(grantee_key, object_id, false)? {
                crate::access::AccessDecision::Allow { include_private } => {
                    if !include_private {
                        doc.private_properties.clear();
                    }
                    Ok(Some(doc))
                }
                crate::access::AccessDecision::Deny => {
                    Err(VaultError::AccessDenied(object_id.to_string()))
                }
            };
        }
        if !capability.allows_space(&doc.space_id) || !capability.allows_object(&doc.id) {
            return Err(VaultError::AccessDenied(object_id.to_string()));
        }
        if !capability.allow_private_fields() {
            doc.private_properties.clear();
        }
        Ok(Some(doc))
    }

    /// Lists objects in a Space (optional type). Delegates to [`Self::query_objects`].
    pub fn list_space_objects(
        &self,
        space_id: &str,
        filter_type: Option<&ObjectType>,
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        self.query_objects(space_id, filter_type, &[], capability)
    }

    pub fn update_object_title(
        &self,
        object_id: &str,
        new_title: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let previous_title = self
            .indexer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?
            .title()
            .to_string();
        let next_title = new_title.trim().to_string();
        self.reject_locked_schema_write(
            object_id,
            "title",
            Some(&PropertyValue::Text(next_title.clone())),
        )?;
        let doc = self.apply_local(object_id, |managed| {
            managed.set_property(false, "title", PropertyValue::Text(next_title.clone()))?;
            Ok(())
        })?;
        let summary = format!("Changed title from \"{previous_title}\" to \"{next_title}\"");
        self.append_object_history(&doc, &summary)?;
        Ok(doc)
    }

    pub fn change_object_type(
        &self,
        object_id: &str,
        new_type: ObjectType,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(object_id, |managed| {
            managed.set_object_type(new_type.clone())?;
            Ok(())
        })
    }

    /// Sets or changes a typed property on an object (CRDT + SQLite projection).
    /// Dewey: `ENG.VLT.220.203.COR`.
    pub fn set_object_property(
        &self,
        object_id: &str,
        prop_key: &str,
        prop_type: &str,
        value_str: &str,
        is_public: bool,
    ) -> Result<ObjectDoc, VaultError> {
        if prop_key == crate::library::SOURCE_TEMPLATE_ID_KEY
            || prop_key == crate::library::SOURCE_TEMPLATE_VERSION_KEY
        {
            return Err(VaultError::StampReadOnly);
        }

        if matches!(
            prop_type.trim().to_ascii_lowercase().as_str(),
            // "relation" is the pre-rename name, still accepted from older callers.
            "object" | "objects" | "relation"
        ) {
            return self.apply_object_property_edit(object_id, prop_key, value_str, is_public);
        }

        let doc = self
            .indexer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;

        let previous = doc
            .public_properties
            .get(prop_key)
            .cloned()
            .or_else(|| doc.private_properties.get(prop_key).cloned());
        let typed_val = typed_status_value(prop_key, parse_property_value(prop_type, value_str));
        self.reject_locked_schema_write(object_id, prop_key, Some(&typed_val))?;
        let summary =
            crate::sprint20::readable_property_change(prop_key, previous.as_ref(), &typed_val);
        let doc = self.apply_local(object_id, |managed| {
            apply_property_write(managed, !is_public, prop_key, typed_val.clone())?;
            Ok(())
        })?;
        self.append_object_history(&doc, &summary)?;
        Ok(doc)
    }

    /// Writes a typed property without parsing it from a string.
    ///
    /// Call [`Self::validate_value`] explicitly when the caller wants format
    /// checks; ordinary writes stay permissive for legacy value shapes.
    pub fn set_property_value(
        &self,
        object_id: &str,
        key: &str,
        value: PropertyValue,
        is_public: bool,
    ) -> Result<ObjectDoc, VaultError> {
        if key == crate::access::SHARED_WITH_KEY {
            // Shared with is computed from the access ledger and never stored.
            return Err(VaultError::InvalidInput(
                "Shared with is set by Central and can't be edited".into(),
            ));
        }
        self.reject_locked_schema_write(object_id, key, Some(&value))?;
        let now = chrono::Utc::now().timestamp_millis();
        let author = self.public_key_hex.clone();
        let value = typed_status_value(key, value);
        let doc = self.apply_local(object_id, |managed| {
            apply_property_write(managed, !is_public, key, value.clone())?;
            managed.set_property(false, "last_modified_date", PropertyValue::DateTime(now))?;
            managed.set_property(
                false,
                "last_modified_by",
                PropertyValue::Text(author.clone()),
            )?;
            Ok(())
        })?;
        Ok(doc)
    }

    /// Toggles a property between `public_properties` (🌐 Shareable) and `private_properties` (🔒 Local Vault Only).
    pub fn toggle_property_visibility(
        &self,
        object_id: &str,
        prop_key: &str,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_local(object_id, |managed| {
            if let Some(val) = managed.doc.public_properties.get(prop_key).cloned() {
                managed.set_property(true, prop_key.to_string(), val)?;
            } else if let Some(val) = managed.doc.private_properties.get(prop_key).cloned() {
                managed.set_property(false, prop_key.to_string(), val)?;
            }
            Ok(())
        })
    }

    pub fn add_property_to_object(
        &self,
        object_id: &str,
        prop_name: &str,
        prop_type: &str,
        initial_value: &str,
        is_public: bool,
        save_to_type_schema: bool,
    ) -> Result<ObjectDoc, VaultError> {
        let doc = self
            .indexer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;

        let prop_key: String = prop_name
            .trim()
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let prop_key = if prop_key.is_empty() {
            "custom_field".to_string()
        } else {
            prop_key
        };

        let format = match prop_type {
            "number" => PropertyFormat::Number,
            "select" => PropertyFormat::Select,
            "date" => PropertyFormat::Date,
            "checkbox" => PropertyFormat::Checkbox,
            // "relation" is the pre-rename name, still accepted from older callers.
            "object" | "relation" => PropertyFormat::Objects,
            "short_text" | "short" => PropertyFormat::ShortText,
            "long_text" | "long" => PropertyFormat::LongText,
            "markdown" | "md" => PropertyFormat::Markdown,
            _ => PropertyFormat::Text,
        };

        self.indexer
            .upsert_registered_property(&RegisteredProperty {
                property_id: format!("{}-prop-{}", doc.space_id, prop_key),
                space_id: doc.space_id.clone(),
                key: prop_key.clone(),
                name: prop_name.trim().to_string(),
                format,
                icon_token: "settings".to_string(),
                options: Vec::new(),
                is_system: false,
            })?;

        if save_to_type_schema {
            if let Ok(Some(mut layout)) = self
                .indexer
                .get_type_layout(&doc.space_id, &doc.object_type)
            {
                if !layout.panel_properties.contains(&prop_key) {
                    layout.panel_properties.push(prop_key.clone());
                    self.indexer.upsert_type_layout(&doc.space_id, &layout)?;
                }
            }
        }

        // "relation" is the pre-rename name, still accepted from older callers.
        let val = match prop_type {
            "object" | "relation" | "objects" => {
                if initial_value.trim().is_empty() {
                    PropertyValue::Objects(Vec::new())
                } else {
                    return self.apply_object_property_edit(
                        object_id,
                        &prop_key,
                        initial_value,
                        is_public,
                    );
                }
            }
            _ => parse_property_value(prop_type, initial_value),
        };
        self.apply_local(object_id, |managed| {
            managed.set_property(!is_public, prop_key.clone(), val.clone())?;
            Ok(())
        })
    }

    pub fn save_object_automerge_bytes(
        &self,
        object_id: &str,
        automerge_bytes: Vec<u8>,
    ) -> Result<ObjectDoc, VaultError> {
        // Keep the projection row's typed properties (e.g. title from apply_template)
        // and only replace the body bytes. Template drafts may store opaque block
        // payloads that are not yet a full Automerge document.
        let mut doc = self
            .indexer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let conn = self.indexer.connection();
        doc.automerge_bytes = automerge_bytes.clone();
        doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_doc_fields(&mut doc)?;
        if let Ok(mut am) = automerge::AutoCommit::load(&automerge_bytes) {
            let heads: Vec<[u8; 32]> = am
                .get_heads()
                .into_iter()
                .map(crate::store::changes::hash_to_bytes)
                .collect();
            let doc_bytes = am.save();
            doc.automerge_bytes = doc_bytes.clone();
            crate::store::changes::upsert_snapshot(conn, object_id, &heads, &doc_bytes)?;
            crate::store::changes::replace_object_heads(conn, object_id, &heads)?;
        }
        self.indexer.upsert_object(&doc)?;
        self.reindex_object_doc(&doc)?;
        Ok(doc)
    }

    /// Soft-deletes an object into the Space bin. The row stays in the vault until purge.
    pub fn move_object_to_bin(&self, object_id: &str) -> Result<BinEntry, VaultError> {
        self.reject_conversation_mutation(object_id)?;
        self.reject_locked_schema_change(object_id, crate::schema_tier::SchemaChange::Delete)?;
        self.set_archived(object_id, true)?;
        Ok(self.indexer.move_to_bin(object_id, "local-user")?)
    }

    pub fn list_bin_items(&self, space_id: &str) -> Result<Vec<BinEntry>, VaultError> {
        Ok(self.indexer.list_bin_items(space_id)?)
    }

    pub fn restore_object_from_bin(&self, object_id: &str) -> Result<bool, VaultError> {
        if self.get_object(object_id)?.is_some() {
            let _ = self.set_archived(object_id, false);
        }
        Ok(self.indexer.restore_from_bin(object_id)?)
    }

    /// Permanently removes a binned object, its index row, and the local Automerge file.
    pub fn purge_object_from_bin(&self, object_id: &str) -> Result<bool, VaultError> {
        self.reject_conversation_mutation(object_id)?;
        self.reject_locked_schema_change(object_id, crate::schema_tier::SchemaChange::Delete)?;
        let purged = self.indexer.purge_from_bin(object_id, "local-user")?;
        if purged {
            let am_file = self
                .data_dir
                .join("automerge")
                .join(format!("{object_id}.am"));
            if am_file.exists() {
                let _ = fs::remove_file(am_file);
            }
        }
        Ok(purged)
    }

    /// Records an installed Tool on the Space so the sidebar can link to it.
    pub fn install_tool_shortcut(&self, space_id: &str, tool_id: &str) -> Result<(), VaultError> {
        let tool_id = tool_id.trim();
        if tool_id.is_empty() {
            return Ok(());
        }
        let mut spaces = self.list_spaces()?;
        let space = spaces
            .iter_mut()
            .find(|candidate| candidate.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        if !space.installed_packs.iter().any(|id| id == tool_id) {
            space.installed_packs.push(tool_id.to_string());
        }
        self.indexer.upsert_space(space)?;
        Ok(())
    }

    pub fn delete_object(&self, object_id: &str) -> Result<bool, VaultError> {
        self.reject_conversation_mutation(object_id)?;
        self.reject_locked_schema_change(object_id, crate::schema_tier::SchemaChange::Delete)?;
        let _ = self.indexer.move_to_bin(object_id, "local-user");
        let purged = self.indexer.purge_from_bin(object_id, "local-user")?;
        let am_file = self
            .data_dir
            .join("automerge")
            .join(format!("{object_id}.am"));
        if am_file.exists() {
            let _ = fs::remove_file(am_file);
        }
        Ok(purged)
    }

    /// Canonical typed-object query from the SQLite projection.
    ///
    /// One-type wrapper around [`Self::query_page`]. Pass several types on
    /// [`crate::store::projection::ObjectQuery::object_types`]. Filter by Space,
    /// optional type, and property predicates. Applies [`QueryCapability`]
    /// scope before returning rows:
    /// - `None` → empty (no capability)
    /// - [`QueryCapability::Owner`] → full local index (shell)
    /// - [`QueryCapability::Ucan`] → only allowed Spaces; private fields only if permitted
    ///
    /// **UI, HTTP API, and MCP must call this** — do not open SQLite, Automerge, or pass SQL.
    /// Dewey: `ENG.VLT.220.101.COR`.
    pub fn query_objects(
        &self,
        space_id: &str,
        object_type: Option<&ObjectType>,
        property_filters: &[FilterPredicate],
        capability: Option<&QueryCapability>,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let query = crate::store::vault_api::object_query_from_legacy(
            space_id,
            object_type,
            property_filters,
        );
        Ok(self.query_page(&query, capability)?.rows)
    }

    /// View-shaped query (sorts / group_by) built on the same SQLite projection as
    /// [`Self::query_objects`]. Prefer `query_objects` for Space/type/property reads.
    pub fn execute_view_query(&self, view: &ViewProperties) -> Result<ViewQueryResult, VaultError> {
        Ok(self.indexer.execute_view_query(view)?)
    }

    pub fn create_share_grant(
        &self,
        object_id: &str,
        target_space: &str,
    ) -> Result<ShareGrant, VaultError> {
        let doc = self
            .indexer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let shared_properties: Vec<String> = doc.public_properties.keys().cloned().collect();
        let now = chrono::Utc::now().timestamp_millis();
        let grant = ShareGrant {
            grant_id: format!("grant-{}-{}-{now}", doc.id, target_space),
            object_id: doc.id.clone(),
            source_space: doc.space_id.clone(),
            target_space: target_space.to_string(),
            shared_properties,
            ucan_token_cid: Blake3Hash::from_bytes(
                format!("ucan:{}:{}:{now}", doc.id, target_space).as_bytes(),
            )
            .to_string(),
            revoked: false,
            created_at: now,
            revoked_at: None,
        };
        self.indexer.upsert_share_grant(&grant)?;
        self.reconcile_access_ledger()?;
        Ok(grant)
    }

    pub fn revoke_share_grant(&self, grant_id: &str) -> Result<bool, VaultError> {
        let now = chrono::Utc::now().timestamp_millis();
        let revoked = self.indexer.revoke_share_grant(grant_id, now)?;
        self.reconcile_access_ledger()?;
        Ok(revoked)
    }

    pub fn list_share_grants(&self, space_id: &SpaceId) -> Result<Vec<ShareGrant>, VaultError> {
        Ok(self.indexer.list_share_grants(space_id)?)
    }

    /// Persists a saved query view and indexes its layout, including `Gallery`.
    ///
    /// The view object is readable through [`Self::query_objects`]. The layout slug
    /// is also stored by the gallery migration (`CVS.QRY.240.201.DSK`).
    pub fn save_query_view(&self, view: &ViewProperties) -> Result<ViewProperties, VaultError> {
        let mut stored = view.clone();
        if stored.name.trim().is_empty() {
            stored.name = "Untitled view".to_string();
        }
        if stored.view_id.is_empty() {
            let doc = self.create_object(
                &stored.space_id,
                ObjectType::View,
                &stored.name,
                Some("Backlog"),
            )?;
            stored.view_id = doc.id;
        }
        self.set_object_property(
            &stored.view_id,
            "layout_mode",
            "select",
            stored.layout_mode.as_slug(),
            true,
        )?;
        if let Some(group) = &stored.group_by {
            self.set_object_property(&stored.view_id, "group_by", "text", group, true)?;
        }
        if let Some(target) = &stored.target_type {
            self.set_object_property(
                &stored.view_id,
                "target_type",
                "text",
                target.canonical_name(),
                true,
            )?;
        }
        // Sprint 39: persist as a ViewDef on the view object itself.
        let def = crate::model::query::view_props_to_def(&stored);
        self.save_view(&stored.view_id, &def)?;
        let _ = self.indexer.upsert_saved_view(&stored);
        Ok(stored)
    }

    pub fn schema_migration_applied(&self, id: &str) -> Result<bool, VaultError> {
        Ok(self.indexer.has_schema_migration(id)?)
    }

    pub fn saved_view_layout(
        &self,
        view_id: &str,
    ) -> Result<Option<crate::model::view::ViewLayout>, VaultError> {
        Ok(self.indexer.saved_view_layout(view_id)?)
    }

    fn thumbnail_path(&self, cid: &Blake3Hash) -> PathBuf {
        self.data_dir
            .join("cas")
            .join(cid.shard_prefix())
            .join(cid.as_str())
    }

    /// Stores a gallery thumbnail in the vault CAS and links it on the object.
    ///
    /// Rejects empty blobs and anything that is not strictly under 20KB.
    /// Dewey: `CVS.QRY.240.102.DSK`.
    pub fn bind_gallery_thumbnail(
        &self,
        object_id: &str,
        bytes: &[u8],
    ) -> Result<GalleryThumbnailBinding, VaultError> {
        if bytes.is_empty() || bytes.len() >= GALLERY_THUMBNAIL_MAX_BYTES {
            return Err(VaultError::ThumbnailBudget(bytes.len()));
        }
        if self.indexer.get_object(object_id)?.is_none() {
            return Err(VaultError::ObjectNotFound(object_id.to_string()));
        }
        let cid = Blake3Hash::from_bytes(bytes);
        let path = self.thumbnail_path(&cid);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, bytes)?;
        self.set_object_property(object_id, "thumbnail_cid", "cid", cid.as_str(), true)?;
        Ok(GalleryThumbnailBinding {
            object_id: object_id.to_string(),
            cid,
            byte_len: bytes.len(),
        })
    }

    /// Resolves the thumbnail linked on a document returned by [`Self::query_objects`].
    pub fn gallery_thumbnail_binding(&self, doc: &ObjectDoc) -> Option<GalleryThumbnailBinding> {
        let cid = match doc
            .public_properties
            .get("thumbnail_cid")
            .or_else(|| doc.private_properties.get("thumbnail_cid"))?
        {
            PropertyValue::CidAttachment(hash) => hash.clone(),
            PropertyValue::Text(text) if !text.is_empty() => Blake3Hash::from_hex(text),
            _ => return None,
        };
        let len = fs::metadata(self.thumbnail_path(&cid)).ok()?.len() as usize;
        if len == 0 || len >= GALLERY_THUMBNAIL_MAX_BYTES {
            return None;
        }
        Some(GalleryThumbnailBinding {
            object_id: doc.id.clone(),
            cid,
            byte_len: len,
        })
    }

    /// Adds one property to a type's panel schema and registers its format.
    /// Dewey: `CVS.SCM.210.202.DSK`.
    pub fn add_type_schema_property(
        &self,
        space_id: &str,
        type_key: &str,
        property_name: &str,
        property_format: &str,
    ) -> Result<ObjectTypeLayoutConfig, VaultError> {
        let resolved = self.resolve_type_from_key(space_id, type_key);
        let canonical = resolved.canonical_name().to_string();
        let type_doc = self
            .type_object_by_key(space_id, &canonical)?
            .ok_or_else(|| VaultError::TypeNotFound {
                space_id: space_id.to_string(),
                type_key: type_key.to_string(),
            })?;
        let mut layout = self.layout_config_from_type_object(&type_doc)?;
        let name = property_name.trim();
        if name.is_empty() {
            return Ok(layout);
        }
        let key = slug_property_key(name);
        let prop = if let Some(existing) = self.property_object_by_key(space_id, &key)? {
            existing
        } else {
            self.create_property_object(
                space_id,
                &key,
                name,
                property_format_from_token(property_format),
            )?
        };
        self.attach_property_to_type_object(space_id, &canonical, &prop.id)?;
        if !layout
            .panel_properties
            .iter()
            .any(|existing| existing == &key)
        {
            layout.panel_properties.push(key);
        }
        if self.indexer.schema_table_exists("type_layouts")? {
            self.indexer.upsert_type_layout(space_id, &layout)?;
        }
        Ok(layout)
    }

    /// Stores a `system/template` object and its block-tree bytes.
    /// Dewey: `CVS.SCM.220.201.DSK`.
    pub fn save_template_bytes(
        &self,
        space_id: &str,
        template_id: Option<&str>,
        name: &str,
        target_type_key: &str,
        automerge_bytes: Vec<u8>,
    ) -> Result<ObjectDoc, VaultError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(VaultError::ObjectNotFound("template name is empty".into()));
        }
        let target_key = {
            let trimmed = target_type_key.trim();
            if trimmed.is_empty() {
                "note"
            } else {
                trimmed
            }
        };

        let doc = if let Some(id) = template_id.map(str::trim).filter(|id| !id.is_empty()) {
            let titled = self.update_object_title(id, name)?;
            let stamped =
                self.set_object_property(&titled.id, "target_type", "text", target_key, true)?;
            self.save_object_automerge_bytes(&stamped.id, automerge_bytes)?
        } else {
            let created = self.create_object(space_id, ObjectType::Template, name, None)?;
            let stamped =
                self.set_object_property(&created.id, "target_type", "text", target_key, true)?;
            self.save_object_automerge_bytes(&stamped.id, automerge_bytes)?
        };

        let target = self.resolve_type_from_key(space_id, target_key);
        if let Some(type_doc) = self.type_object_by_key(space_id, target.canonical_name())? {
            let mut template_ids =
                crate::model::values::read_id_list_prop(&type_doc, "template_ids");
            if !template_ids.iter().any(|id| id == &doc.id) {
                template_ids.push(doc.id.clone());
                self.apply_local(&type_doc.id, |managed| {
                    managed.set_property(
                        false,
                        "template_ids",
                        PropertyValue::Objects(template_ids.clone()),
                    )?;
                    managed.set_property(
                        false,
                        "default_template_id",
                        PropertyValue::Text(doc.id.clone()),
                    )?;
                    Ok(())
                })?;
            }
        } else if let Some(mut layout) = self.indexer.get_type_layout(space_id, &target)? {
            if !layout.template_ids.contains(&doc.id) {
                layout.template_ids.push(doc.id.clone());
                self.indexer.upsert_type_layout(space_id, &layout)?;
            }
        }
        Ok(doc)
    }

    /// Creates an object of the template's target type and copies its block tree.
    /// Dewey: `CVS.SCM.220.202.DSK`.
    pub fn apply_template(
        &self,
        space_id: &str,
        template_id: &str,
        title: Option<&str>,
    ) -> Result<ObjectDoc, VaultError> {
        let template = self
            .indexer
            .get_object(template_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(template_id.to_string()))?;
        if template.object_type != ObjectType::Template {
            return Err(VaultError::ObjectNotFound(template_id.to_string()));
        }
        let target_key = template
            .public_properties
            .get("target_type")
            .and_then(PropertyValue::as_text)
            .unwrap_or("note");
        let target = self.resolve_type_from_key(space_id, target_key);
        let object_title = title
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| template.title());
        let created = self.create_object(space_id, target, object_title, None)?;
        self.save_object_automerge_bytes(&created.id, template.automerge_bytes)
    }

    /// Writes one typed property and persists the object.
    pub fn set_typed_property(
        &self,
        object_id: &str,
        prop_key: &str,
        value: PropertyValue,
        is_public: bool,
    ) -> Result<ObjectDoc, VaultError> {
        let doc = self
            .indexer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        self.reject_locked_schema_write(object_id, prop_key, Some(&value))?;
        let previous = doc
            .public_properties
            .get(prop_key)
            .cloned()
            .or_else(|| doc.private_properties.get(prop_key).cloned());
        let value = typed_status_value(prop_key, value);
        let summary =
            crate::sprint20::readable_property_change(prop_key, previous.as_ref(), &value);
        let doc = self.apply_local(object_id, |managed| {
            apply_property_write(managed, !is_public, prop_key, value.clone())?;
            Ok(())
        })?;
        self.append_object_history(&doc, &summary)?;
        Ok(doc)
    }

    /// Persist an `ObjectDoc` through the change store (no lone SQLite writes).
    pub(crate) fn sign_and_persist_doc(&self, doc: &mut ObjectDoc) -> Result<(), VaultError> {
        let object_id = doc.id.clone();
        let desired = doc.clone();
        let updated = if self.indexer.get_object(&object_id)?.is_some()
            || crate::store::changes::load_snapshot(self.indexer.connection(), &object_id)?
                .is_some()
        {
            self.apply_local(&object_id, |managed| {
                Self::sync_doc_into_managed(managed, &desired)
            })?
        } else {
            let mut managed = ManagedDoc::new(
                desired.id.clone(),
                desired.space_id.clone(),
                desired.object_type.clone(),
                desired.visibility.clone(),
            )?;
            Self::sync_doc_into_managed(&mut managed, &desired)?;
            if !desired.automerge_bytes.is_empty() {
                // Prefer caller-supplied bytes when creating from a stamped template payload.
                managed.doc.automerge_bytes = desired.automerge_bytes.clone();
            }
            self.commit_new_managed(managed)?
        };
        *doc = updated;
        Ok(())
    }
}

fn load_or_create_automerge_actor(data_dir: &Path) -> Result<[u8; 16], VaultError> {
    let path = data_dir.join("automerge_actor.json");
    if path.exists() {
        let raw = fs::read_to_string(&path)?;
        let hex_str: String = serde_json::from_str(&raw).unwrap_or(raw);
        let bytes = hex::decode(hex_str.trim().trim_matches('"'))?;
        let arr: [u8; 16] = bytes.try_into().map_err(|_| {
            VaultError::InvalidInput("automerge_actor.json must hold 16 bytes".into())
        })?;
        return Ok(arr);
    }
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    fs::write(&path, serde_json::to_string(&hex::encode(bytes))?)?;
    Ok(bytes)
}

pub(crate) fn slug_property_key(name: &str) -> String {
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

fn empty_panel_property_value(format: PropertyFormat) -> Option<PropertyValue> {
    match format {
        PropertyFormat::Date => None,
        PropertyFormat::Objects => Some(PropertyValue::Objects(Vec::new())),
        PropertyFormat::Checkbox => Some(PropertyValue::Boolean(false)),
        PropertyFormat::Number => Some(PropertyValue::Number(0.0)),
        PropertyFormat::Select => Some(PropertyValue::Select(String::new())),
        PropertyFormat::MultiSelect => Some(PropertyValue::MultiSelect(Vec::new())),
        PropertyFormat::FilesMedia => Some(PropertyValue::Files(Vec::new())),
        PropertyFormat::Text
        | PropertyFormat::Url
        | PropertyFormat::Email
        | PropertyFormat::Phone
        | PropertyFormat::ShortText
        | PropertyFormat::LongText
        | PropertyFormat::Markdown => Some(PropertyValue::Text(String::new())),
    }
}

fn panel_property_format(
    vault: &VaultManager,
    space_id: &str,
    prop_key: &str,
) -> Option<PropertyFormat> {
    if let Ok(Some(record)) = vault.library_property(space_id, prop_key) {
        return Some(record.format);
    }
    vault
        .property_object_by_key(space_id, prop_key)
        .ok()
        .flatten()
        .map(|doc| crate::model::property_format_of(&doc))
}

fn typed_status_value(prop_key: &str, value: PropertyValue) -> PropertyValue {
    if prop_key != "status" {
        return value;
    }
    match value {
        PropertyValue::Select(s) | PropertyValue::Text(s) => {
            PropertyValue::Select(crate::canonical_task_status_owned(&s))
        }
        other => other,
    }
}

fn current_status_label(managed: &ManagedDoc) -> String {
    match managed
        .doc
        .public_properties
        .get("status")
        .or_else(|| managed.doc.private_properties.get("status"))
    {
        Some(PropertyValue::Select(s) | PropertyValue::Text(s)) => {
            crate::canonical_task_status_owned(s)
        }
        _ => crate::TASK_STATUS_BACKLOG.to_string(),
    }
}

fn current_done(managed: &ManagedDoc) -> bool {
    matches!(
        managed
            .doc
            .public_properties
            .get("done")
            .or_else(|| managed.doc.private_properties.get("done")),
        Some(PropertyValue::Boolean(true))
    )
}

fn previous_status_label(managed: &ManagedDoc) -> Option<String> {
    match managed
        .doc
        .private_properties
        .get(crate::STATUS_BEFORE_DONE_KEY)
        .or_else(|| {
            managed
                .doc
                .public_properties
                .get(crate::STATUS_BEFORE_DONE_KEY)
        }) {
        Some(PropertyValue::Select(s) | PropertyValue::Text(s)) if !s.trim().is_empty() => {
            let mapped = crate::canonical_task_status_owned(s);
            if mapped == crate::TASK_STATUS_DONE {
                None
            } else {
                Some(mapped)
            }
        }
        _ => None,
    }
}

/// Task objects keep Done and Status in agreement. Checklist block lines are
/// not objects and must not call this.
fn sync_task_done_and_status(
    managed: &mut ManagedDoc,
    prop_key: &str,
    previous_status: &str,
) -> Result<(), crate::crdt::CrdtError> {
    if managed.doc.object_type != ObjectType::Task {
        return Ok(());
    }
    match prop_key {
        "done" => {
            if current_done(managed) {
                if previous_status != crate::TASK_STATUS_DONE {
                    managed.set_property(
                        true,
                        crate::STATUS_BEFORE_DONE_KEY,
                        PropertyValue::Select(previous_status.to_string()),
                    )?;
                }
                managed.set_property(
                    false,
                    "status",
                    PropertyValue::Select(crate::TASK_STATUS_DONE.to_string()),
                )?;
            } else {
                let restored = previous_status_label(managed)
                    .filter(|s| s != crate::TASK_STATUS_DONE)
                    .unwrap_or_else(|| crate::TASK_STATUS_TODO.to_string());
                managed.set_property(false, "status", PropertyValue::Select(restored))?;
                managed.set_property(
                    true,
                    crate::STATUS_BEFORE_DONE_KEY,
                    PropertyValue::Text(String::new()),
                )?;
            }
        }
        "status" => {
            let status = current_status_label(managed);
            if status == crate::TASK_STATUS_DONE {
                if previous_status != crate::TASK_STATUS_DONE {
                    managed.set_property(
                        true,
                        crate::STATUS_BEFORE_DONE_KEY,
                        PropertyValue::Select(previous_status.to_string()),
                    )?;
                }
                managed.set_property(false, "done", PropertyValue::Boolean(true))?;
            } else {
                managed.set_property(false, "done", PropertyValue::Boolean(false))?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn apply_property_write(
    managed: &mut ManagedDoc,
    is_private: bool,
    prop_key: &str,
    value: PropertyValue,
) -> Result<(), crate::crdt::CrdtError> {
    let previous_status = current_status_label(managed);
    managed.set_property(is_private, prop_key.to_string(), value)?;
    sync_task_done_and_status(managed, prop_key, &previous_status)?;
    Ok(())
}

fn property_format_from_token(token: &str) -> PropertyFormat {
    match token.trim().to_ascii_lowercase().as_str() {
        "number" => PropertyFormat::Number,
        "select" | "multi_select" | "multiselect" => PropertyFormat::Select,
        "date" | "datetime" => PropertyFormat::Date,
        "checkbox" | "boolean" => PropertyFormat::Checkbox,
        // "relation" is the pre-rename token, still read from older vaults.
        "objects" | "object" | "relation" => PropertyFormat::Objects,
        "short_text" | "short" => PropertyFormat::ShortText,
        "long_text" | "long" => PropertyFormat::LongText,
        "markdown" | "md" => PropertyFormat::Markdown,
        _ => PropertyFormat::Text,
    }
}

#[path = "object_chrome.rs"]
mod object_chrome;

pub use object_chrome::ChromeView;

#[path = "sprint23.rs"]
mod sprint23;

pub use sprint23::{
    format_deep_link, BinBulkAction, DeepLinkKind, JournalOpen, NoticeKind, ResolvedLink,
    SearchHit, SearchHitKind, SpaceHome, SpaceNotice, SpaceProfile, SpaceSyncDetail, Sprint23Entry,
    SyncPhase, TypeSurface, TypeSurfaceKind, WikiKind, WikiNode, WorkKind, SPACE_CONVERSATION_ROLE,
};

/// ENG.VLT.220.203 / CVS.BLK.140.005 — reads a typed date: epoch milliseconds,
/// `2026-12-10`, `Dec 10, 2026` (how dates are shown), `today` or `tomorrow`.
/// Calendar dates are stored as midnight UTC in epoch milliseconds.
pub fn parse_date_input(value_str: &str) -> Option<i64> {
    use chrono::{Duration, Local, NaiveDate};
    let text = value_str.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(ms) = text.parse::<i64>() {
        return Some(ms);
    }
    let day = match text.to_ascii_lowercase().as_str() {
        "today" => Some(Local::now().date_naive()),
        "tomorrow" => Some(Local::now().date_naive() + Duration::days(1)),
        "yesterday" => Some(Local::now().date_naive() - Duration::days(1)),
        _ => None,
    }
    .or_else(|| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
    .or_else(|| NaiveDate::parse_from_str(text, "%b %d, %Y").ok())
    .or_else(|| NaiveDate::parse_from_str(text, "%B %d, %Y").ok())?;
    Some(day.and_hms_opt(0, 0, 0)?.and_utc().timestamp_millis())
}

/// Today's local calendar date as (year, month, day), for date pickers.
pub fn local_today_ymd() -> (i32, u32, u32) {
    use chrono::Datelike;
    let today = chrono::Local::now().date_naive();
    (today.year(), today.month(), today.day())
}

/// Shows a stored date the way Anytype does, e.g. `Dec 10, 2026`.
pub fn format_date_ms(ms: i64) -> String {
    match chrono::DateTime::from_timestamp_millis(ms) {
        Some(dt) => dt.format("%b %-d, %Y").to_string(),
        None => ms.to_string(),
    }
}

pub fn parse_property_value(prop_type: &str, value_str: &str) -> PropertyValue {
    match prop_type {
        "number" => PropertyValue::Number(value_str.trim().parse::<f64>().unwrap_or(0.0)),
        "select" => PropertyValue::Select(value_str.trim().to_string()),
        "date" => match parse_date_input(value_str) {
            Some(ms) => PropertyValue::DateTime(ms),
            None => PropertyValue::Text(value_str.trim().to_string()),
        },
        "checkbox" => {
            let b = matches!(
                value_str.trim().to_lowercase().as_str(),
                "true" | "1" | "yes" | "checked"
            );
            PropertyValue::Boolean(b)
        }
        // "relation" is the pre-rename name, still accepted from older callers.
        "object" | "relation" => PropertyValue::Object(value_str.trim().to_string()),
        "cid" => PropertyValue::CidAttachment(Blake3Hash::from_hex(value_str.trim())),
        _ => PropertyValue::Text(value_str.to_string()),
    }
}
