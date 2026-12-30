use crate::store::at_rest::{self, DbKey};
use crate::types::{
    BinEntry, ChannelPreferences, CollectionFiling, FilterOperator, FilterPredicate,
    JoinedCommunityHub, LegacyViewMode, LocalApiKey, LocalApiKeyAccess, ObjectChangeRevision,
    ObjectDoc, ObjectId, ObjectType, ObjectTypeLayoutConfig, PropertyLibraryRecord,
    PropertyUsageRow, PropertyValue, RegisteredProperty, RemovalHistoryEntry, SelectOptionPill,
    ShareGrant, SortOrder, SpaceConfig, SpaceId, SpaceMember, UcanMemberCapability, ViewProperties,
    Visibility,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum IndexerError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("object not found: {0}")]
    ObjectNotFound(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewGroupBucket {
    pub group_key: String,
    pub objects: Vec<ObjectDoc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewQueryResult {
    pub view_id: ObjectId,
    pub total_matched: usize,
    pub groups: Vec<ViewGroupBucket>,
    pub execution_micros: u128,
}

/// Indexer migration that records `LegacyViewMode::Gallery` (`CVS.QRY.240.201.DSK`).
pub const GALLERY_LAYOUT_MIGRATION: &str = "cvs.qry.240.201.gallery";

/// SQLite WAL Indexer & Dynamic View Query Engine.
pub struct SqliteIndexer {
    conn: Connection,
}

impl SqliteIndexer {
    /// Opens a database that isn't encrypted. Vaults use [`Self::open_keyed`].
    pub fn open(path: impl AsRef<Path>) -> Result<Self, IndexerError> {
        Self::open_with_key(path.as_ref(), None)
    }

    /// Opens a vault database, encrypted with `key` when it is new or already encrypted.
    pub(crate) fn open_keyed(path: &Path, key: &DbKey) -> Result<Self, IndexerError> {
        Self::open_with_key(path, at_rest::needs_key(path).then_some(key))
    }

    fn open_with_key(path: &Path, key: Option<&DbKey>) -> Result<Self, IndexerError> {
        let conn = Connection::open(path)?;
        if let Some(key) = key {
            key.apply(&conn)?;
        }
        let indexer = Self { conn };
        indexer.initialize_connection()?;
        let vault_dir = path.parent();
        indexer.run_numbered_migrations(vault_dir)?;
        Ok(indexer)
    }

    pub fn open_in_memory() -> Result<Self, IndexerError> {
        let conn = Connection::open_in_memory()?;
        let indexer = Self { conn };
        indexer.initialize_connection()?;
        indexer.run_numbered_migrations(None)?;
        Ok(indexer)
    }

    fn initialize_connection(&self) -> Result<(), IndexerError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            ",
        )?;
        Ok(())
    }

    fn run_numbered_migrations(&self, vault_dir: Option<&Path>) -> Result<(), IndexerError> {
        crate::store::migrate::run_migrations(&self.conn, vault_dir).map_err(|e| {
            IndexerError::Sqlite(rusqlite::Error::ToSqlConversionFailure(Box::new(
                std::io::Error::other(e.to_string()),
            )))
        })?;
        let applied_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as i64)
            .unwrap_or(0);
        self.conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (id, applied_at) VALUES (?1, ?2)",
            params![GALLERY_LAYOUT_MIGRATION, applied_at],
        )?;
        Ok(())
    }

    pub fn has_schema_migration(&self, id: &str) -> Result<bool, IndexerError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM schema_migrations WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn schema_table_exists(&self, table: &str) -> Result<bool, IndexerError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![table],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn upsert_saved_view(&self, view: &ViewProperties) -> Result<(), IndexerError> {
        // Sprint 39: views live on owner objects. Keep a best-effort side-table write
        // only while the legacy table still exists (pre-3903).
        if !self.table_exists("saved_views")? {
            return Ok(());
        }
        let layout = view.layout_mode.as_slug();
        let target = view
            .target_type
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        let filters = serde_json::to_string(&view.filters)?;
        let sorts = serde_json::to_string(&view.sorts)?;
        self.conn.execute(
            "INSERT INTO saved_views (
                view_id, space_id, name, layout_mode, target_type, filters_json, sorts_json, group_by, source_object_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?1)
             ON CONFLICT(view_id) DO UPDATE SET
                space_id = excluded.space_id,
                name = excluded.name,
                layout_mode = excluded.layout_mode,
                target_type = excluded.target_type,
                filters_json = excluded.filters_json,
                sorts_json = excluded.sorts_json,
                group_by = excluded.group_by,
                source_object_id = excluded.source_object_id",
            params![
                view.view_id,
                view.space_id,
                view.name,
                layout,
                target,
                filters,
                sorts,
                view.group_by,
            ],
        )?;
        Ok(())
    }

    pub fn saved_view_layout(
        &self,
        view_id: &str,
    ) -> Result<Option<crate::model::view::ViewLayout>, IndexerError> {
        if let Some(doc) = self.get_object(view_id)? {
            if let Some(PropertyValue::Select(slug) | PropertyValue::Text(slug)) =
                doc.public_properties.get("layout_mode")
            {
                return Ok(Some(crate::model::view::ViewLayout::from_legacy_slug(slug)));
            }
            let views = crate::model::query::read_views_from_doc(&doc);
            if let Some(view) = views.first() {
                return Ok(Some(view.layout));
            }
        }
        if !self.table_exists("saved_views")? {
            return Ok(None);
        }
        let slug: Option<String> = self
            .conn
            .query_row(
                "SELECT layout_mode FROM saved_views WHERE view_id = ?1",
                params![view_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(slug
            .as_deref()
            .map(crate::model::view::ViewLayout::from_legacy_slug))
    }

    fn table_exists(&self, name: &str) -> Result<bool, IndexerError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
            params![name],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn journal_mode(&self) -> Result<String, IndexerError> {
        let mode: String = self
            .conn
            .query_row("PRAGMA journal_mode;", [], |row| row.get(0))?;
        Ok(mode)
    }

    pub fn upsert_space(&self, space: &SpaceConfig) -> Result<(), IndexerError> {
        let vis_str = serde_json::to_string(&space.visibility)?;
        let packs_json = serde_json::to_string(&space.installed_packs)?;
        self.conn.execute(
            "INSERT INTO spaces (space_id, name, visibility, owner_pubkey, ucan_root_cid, relay_url, installed_packs_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(space_id) DO UPDATE SET
                name = excluded.name,
                visibility = excluded.visibility,
                owner_pubkey = excluded.owner_pubkey,
                ucan_root_cid = excluded.ucan_root_cid,
                relay_url = excluded.relay_url,
                installed_packs_json = excluded.installed_packs_json",
            params![
                space.space_id,
                space.name,
                vis_str,
                space.owner_pubkey,
                space.ucan_root_cid,
                space.relay_url,
                packs_json,
            ],
        )?;
        Ok(())
    }

    pub fn list_spaces(&self) -> Result<Vec<SpaceConfig>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT space_id, name, visibility, owner_pubkey, ucan_root_cid, relay_url, installed_packs_json
             FROM spaces
             ORDER BY rowid ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let vis_str: String = row.get(2)?;
            let packs_str: String = row.get(6)?;
            let visibility: Visibility =
                serde_json::from_str(&vis_str).unwrap_or(Visibility::Private);
            let installed_packs: Vec<String> = serde_json::from_str(&packs_str).unwrap_or_default();
            Ok(SpaceConfig {
                space_id: row.get(0)?,
                name: row.get(1)?,
                visibility,
                owner_pubkey: row.get(3)?,
                ucan_root_cid: row.get(4)?,
                relay_url: row.get(5)?,
                installed_packs,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_community_hub(
        &self,
        hub: &JoinedCommunityHub,
        joined_at: i64,
    ) -> Result<(), IndexerError> {
        self.conn.execute(
            "INSERT INTO community_hubs (hub_id, display_name, relay_url, joined_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(hub_id) DO UPDATE SET
                display_name = excluded.display_name,
                relay_url = excluded.relay_url",
            params![hub.hub_id, hub.display_name, hub.relay_url, joined_at],
        )?;
        Ok(())
    }

    pub fn list_community_hubs(&self) -> Result<Vec<JoinedCommunityHub>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT hub_id, display_name, relay_url
             FROM community_hubs
             ORDER BY joined_at ASC, hub_id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(JoinedCommunityHub {
                hub_id: row.get(0)?,
                display_name: row.get(1)?,
                relay_url: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn count_objects_in_space(&self, space_id: &str) -> Result<u32, IndexerError> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM objects o
             WHERE o.space_id = ?1 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1",
            params![space_id],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as u32)
    }

    pub fn count_objects_by_type(
        &self,
        space_id: &str,
        object_type: &ObjectType,
    ) -> Result<u32, IndexerError> {
        let type_json = serde_json::to_string(&object_type.clone().folded())?;
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM objects o
             WHERE o.space_id = ?1 AND o.object_type = ?2 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1",
            params![space_id, type_json],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as u32)
    }

    pub fn list_objects_in_space(
        &self,
        space_id: &str,
        filter_type: Option<&ObjectType>,
    ) -> Result<Vec<ObjectDoc>, IndexerError> {
        if let Some(target_type) = filter_type {
            let type_json = serde_json::to_string(&target_type.clone().folded())?;
            let mut stmt = self.conn.prepare_cached(
                "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                        o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
                 FROM objects o
                 WHERE o.space_id = ?1 AND o.object_type = ?2 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1
                 ORDER BY o.updated_at DESC, o.created_at DESC",
            )?;
            let rows = stmt.query_map(params![space_id, type_json], Self::row_to_object_doc)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        } else {
            let mut stmt = self.conn.prepare_cached(
                "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                        o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
                 FROM objects o
                 WHERE o.space_id = ?1 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1
                 ORDER BY o.updated_at DESC, o.created_at DESC",
            )?;
            let rows = stmt.query_map(params![space_id], Self::row_to_object_doc)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        }
    }

    /// Every projected object (including archived) for FTS rebuild.
    pub fn list_all_objects(&self) -> Result<Vec<ObjectDoc>, IndexerError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                    o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
             FROM objects o
             ORDER BY o.updated_at DESC, o.created_at DESC",
        )?;
        let rows = stmt.query_map([], Self::row_to_object_doc)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn count_all_objects(&self) -> Result<usize, IndexerError> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM objects", [], |row| row.get(0))?;
        Ok(count as usize)
    }

    pub fn upsert_object(&self, doc: &ObjectDoc) -> Result<(), IndexerError> {
        let object_type_json = serde_json::to_string(&doc.object_type)?;
        let visibility_json = serde_json::to_string(&doc.visibility)?;
        let public_json = serde_json::to_string(&doc.public_properties)?;
        let private_json = serde_json::to_string(&doc.private_properties)?;

        self.conn.execute(
            "INSERT INTO objects (
                id, space_id, object_type, visibility,
                public_props_json, private_props_json,
                author_pubkey, signature, created_at, updated_at, automerge_bytes
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
                space_id = excluded.space_id,
                object_type = excluded.object_type,
                visibility = excluded.visibility,
                public_props_json = excluded.public_props_json,
                private_props_json = excluded.private_props_json,
                author_pubkey = excluded.author_pubkey,
                signature = excluded.signature,
                updated_at = excluded.updated_at,
                automerge_bytes = excluded.automerge_bytes",
            params![
                doc.id,
                doc.space_id,
                object_type_json,
                visibility_json,
                public_json,
                private_json,
                doc.author_pubkey,
                doc.signature,
                doc.created_at,
                doc.updated_at,
                doc.automerge_bytes,
            ],
        )?;

        self.conn.execute(
            "DELETE FROM property_links WHERE source_id = ?1",
            params![doc.id],
        )?;

        for (key, val) in doc
            .public_properties
            .iter()
            .chain(doc.private_properties.iter())
        {
            if let PropertyValue::Object(target_id) = val {
                self.conn.execute(
                    "INSERT OR IGNORE INTO property_links (source_id, property_key, target_id, space_id)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![doc.id, key, target_id, doc.space_id],
                )?;
            }
        }

        Ok(())
    }

    pub fn get_object(&self, id: &str) -> Result<Option<ObjectDoc>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, space_id, object_type, visibility, public_props_json, private_props_json,
                    author_pubkey, signature, created_at, updated_at, automerge_bytes
             FROM objects WHERE id = ?1",
        )?;

        let row_opt = stmt
            .query_row(params![id], Self::row_to_object_doc)
            .optional()?;
        Ok(row_opt)
    }

    pub fn list_property_links_from(
        &self,
        source_id: &str,
    ) -> Result<Vec<(String, ObjectId)>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT property_key, target_id FROM property_links WHERE source_id = ?1 ORDER BY property_key",
        )?;
        let rows = stmt.query_map(params![source_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn upsert_share_grant(&self, grant: &ShareGrant) -> Result<(), IndexerError> {
        let props_json = serde_json::to_string(&grant.shared_properties)?;
        self.conn.execute(
            "INSERT INTO share_grants (
                grant_id, object_id, source_space, target_space,
                shared_properties_json, ucan_token_cid, revoked, created_at, revoked_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(grant_id) DO UPDATE SET
                revoked = excluded.revoked,
                revoked_at = excluded.revoked_at",
            params![
                grant.grant_id,
                grant.object_id,
                grant.source_space,
                grant.target_space,
                props_json,
                grant.ucan_token_cid,
                i32::from(grant.revoked),
                grant.created_at,
                grant.revoked_at,
            ],
        )?;
        Ok(())
    }

    pub fn revoke_share_grant(
        &self,
        grant_id: &str,
        revoked_at: i64,
    ) -> Result<bool, IndexerError> {
        let updated = self.conn.execute(
            "UPDATE share_grants SET revoked = 1, revoked_at = ?2 WHERE grant_id = ?1",
            params![grant_id, revoked_at],
        )?;
        Ok(updated > 0)
    }

    pub fn list_share_grants(&self, space_id: &SpaceId) -> Result<Vec<ShareGrant>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT grant_id, object_id, source_space, target_space, shared_properties_json,
                    ucan_token_cid, revoked, created_at, revoked_at
             FROM share_grants
             WHERE source_space = ?1 OR target_space = ?1
             ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map(params![space_id], |row| {
            let props_json: String = row.get(4)?;
            let shared_properties: Vec<String> =
                serde_json::from_str(&props_json).unwrap_or_default();
            let revoked_int: i32 = row.get(6)?;
            Ok(ShareGrant {
                grant_id: row.get(0)?,
                object_id: row.get(1)?,
                source_space: row.get(2)?,
                target_space: row.get(3)?,
                shared_properties,
                ucan_token_cid: row.get(5)?,
                revoked: revoked_int != 0,
                created_at: row.get(7)?,
                revoked_at: row.get(8)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // ========================================================================
    // Anytype 1:1 Space Properties, Type Layouts, Channel Preferences, & Bin
    // ========================================================================

    pub fn upsert_registered_property(
        &self,
        prop: &RegisteredProperty,
    ) -> Result<(), IndexerError> {
        if !self.schema_table_exists("space_properties")? {
            // Sprint 38: properties live as objects; VaultManager writes them.
            return Ok(());
        }
        let prop_json = serde_json::to_string(prop)?;
        self.conn.execute(
            "INSERT INTO space_properties (space_id, property_key, property_json)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, property_key) DO UPDATE SET
                property_json = excluded.property_json",
            params![prop.space_id, prop.key, prop_json],
        )?;
        Ok(())
    }

    pub fn get_registered_property(
        &self,
        space_id: &str,
        property_key: &str,
    ) -> Result<Option<RegisteredProperty>, IndexerError> {
        if self.schema_table_exists("space_properties")? {
            let mut stmt = self.conn.prepare(
                "SELECT property_json FROM space_properties WHERE space_id = ?1 AND property_key = ?2",
            )?;
            let raw_opt: Option<String> = stmt
                .query_row(params![space_id, property_key], |r| r.get(0))
                .optional()?;
            return match raw_opt {
                Some(json) => Ok(Some(serde_json::from_str(&json)?)),
                None => Ok(None),
            };
        }
        Ok(self
            .registered_properties_from_objects(space_id)?
            .into_iter()
            .find(|prop| prop.key == property_key))
    }

    pub fn list_registered_properties(
        &self,
        space_id: &str,
    ) -> Result<Vec<RegisteredProperty>, IndexerError> {
        if self.schema_table_exists("space_properties")? {
            let mut stmt = self.conn.prepare(
                "SELECT property_json FROM space_properties WHERE space_id = ?1 ORDER BY property_key ASC",
            )?;
            let rows = stmt.query_map(params![space_id], |r| r.get::<_, String>(0))?;
            let mut out = Vec::new();
            for row in rows {
                let json = row?;
                out.push(serde_json::from_str(&json)?);
            }
            return Ok(out);
        }
        self.registered_properties_from_objects(space_id)
    }

    fn registered_properties_from_objects(
        &self,
        space_id: &str,
    ) -> Result<Vec<RegisteredProperty>, IndexerError> {
        let docs = self.list_objects_in_space(space_id, Some(&ObjectType::PropertyObject))?;
        // Load options once; grouping by property beats N full-table scans.
        let mut options_by_property: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
        for opt in self.list_objects_in_space(space_id, Some(&ObjectType::OptionObject))? {
            if let Some(property_id) = opt
                .public_properties
                .get("property_id")
                .and_then(PropertyValue::as_text)
            {
                options_by_property
                    .entry(property_id.to_string())
                    .or_default()
                    .push(opt);
            }
        }
        let mut out = Vec::new();
        for doc in docs {
            let key = doc
                .public_properties
                .get("key")
                .and_then(PropertyValue::as_text)
                .unwrap_or("")
                .to_string();
            if key.is_empty() {
                continue;
            }
            let name = doc
                .public_properties
                .get("name")
                .and_then(PropertyValue::as_text)
                .unwrap_or(key.as_str())
                .to_string();
            let format_token = doc
                .public_properties
                .get("format")
                .and_then(PropertyValue::as_text)
                .unwrap_or("text");
            let format = crate::model::values::property_format_token(format_token);
            let is_system = doc
                .public_properties
                .get("is_system")
                .and_then(PropertyValue::as_bool)
                .unwrap_or(false);
            let mut option_docs = options_by_property.remove(&doc.id).unwrap_or_default();
            option_docs.sort_by(|a, b| {
                let order_a = a
                    .public_properties
                    .get("order")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("a0");
                let order_b = b
                    .public_properties
                    .get("order")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("a0");
                order_a.cmp(order_b).then_with(|| a.id.cmp(&b.id))
            });
            let options = option_docs
                .into_iter()
                .map(|opt| SelectOptionPill {
                    option_id: opt.id.clone(),
                    name: opt
                        .public_properties
                        .get("name")
                        .and_then(PropertyValue::as_text)
                        .unwrap_or("Untitled")
                        .to_string(),
                    color_token: opt
                        .public_properties
                        .get("color")
                        .and_then(PropertyValue::as_text)
                        .unwrap_or("gray")
                        .to_string(),
                })
                .collect();
            out.push(RegisteredProperty {
                property_id: doc.id,
                space_id: space_id.to_string(),
                key,
                name,
                format,
                icon_token: "settings".to_string(),
                options,
                is_system,
            });
        }
        out.sort_by(|a, b| a.key.cmp(&b.key));
        Ok(out)
    }

    /// Executes the Anytype `Properties` Manager Cross-Object Usage Table query (`Objects N` in Screenshot 04).
    /// Returns every non-binned object in `space_id` that either defines `property_key` or belongs to a type
    /// using `property_key`, resolving colored `SelectOptionPill` tags (`Errand`, `Computer`, `Home`, `Phone`).
    pub fn query_property_usage(
        &self,
        space_id: &str,
        property_key: &str,
    ) -> Result<Vec<PropertyUsageRow>, IndexerError> {
        let reg_prop = self.get_registered_property(space_id, property_key)?;
        let option_lookup: BTreeMap<String, SelectOptionPill> = reg_prop
            .map(|p| {
                p.options
                    .into_iter()
                    .map(|opt| (opt.name.clone(), opt))
                    .collect()
            })
            .unwrap_or_default();

        let mut stmt = self.conn.prepare_cached(
            "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                    o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
             FROM objects o
             WHERE o.space_id = ?1 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1
             ORDER BY o.created_at DESC, o.id ASC",
        )?;
        let docs = stmt
            .query_map(params![space_id], Self::row_to_object_doc)?
            .collect::<Result<Vec<_>, _>>()?;

        let mut rows = Vec::new();
        for doc in docs {
            let val = lookup_property(&doc, property_key).cloned();
            if val.is_none() {
                continue;
            }

            let mut resolved_pills = Vec::new();
            match &val {
                Some(PropertyValue::Select(name)) | Some(PropertyValue::Text(name)) => {
                    if let Some(pill) = option_lookup.get(name) {
                        resolved_pills.push(pill.clone());
                    }
                }
                Some(PropertyValue::MultiSelect(names)) => {
                    for name in names {
                        if let Some(pill) = option_lookup.get(name) {
                            resolved_pills.push(pill.clone());
                        } else {
                            resolved_pills.push(SelectOptionPill {
                                option_id: format!("opt-{}", name.to_lowercase()),
                                name: name.clone(),
                                color_token: "gray".to_string(),
                            });
                        }
                    }
                }
                _ => {}
            }

            let is_completed = lookup_property(&doc, "done")
                .and_then(PropertyValue::as_bool)
                .unwrap_or_else(|| {
                    lookup_property(&doc, "status")
                        .and_then(PropertyValue::as_text)
                        .map(|s| {
                            s.eq_ignore_ascii_case("done") || s.eq_ignore_ascii_case("completed")
                        })
                        .unwrap_or(false)
                });

            rows.push(PropertyUsageRow {
                object_id: doc.id.clone(),
                object_name: doc.title().to_string(),
                object_type: doc.object_type,
                created_at: doc.created_at,
                value: val,
                resolved_pills,
                is_completed,
            });
        }

        Ok(rows)
    }

    pub fn upsert_type_layout(
        &self,
        space_id: &str,
        layout: &ObjectTypeLayoutConfig,
    ) -> Result<(), IndexerError> {
        if !self.schema_table_exists("type_layouts")? {
            return Ok(());
        }
        let json = serde_json::to_string(layout)?;
        self.conn.execute(
            "INSERT INTO type_layouts (space_id, type_key, layout_json)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, type_key) DO UPDATE SET
                layout_json = excluded.layout_json",
            params![space_id, layout.object_type.canonical_name(), json],
        )?;
        Ok(())
    }

    pub fn get_type_layout(
        &self,
        space_id: &str,
        object_type: &ObjectType,
    ) -> Result<Option<ObjectTypeLayoutConfig>, IndexerError> {
        if self.schema_table_exists("type_layouts")? {
            let mut stmt = self.conn.prepare(
                "SELECT layout_json FROM type_layouts WHERE space_id = ?1 AND type_key = ?2",
            )?;
            let raw_opt: Option<String> = stmt
                .query_row(params![space_id, object_type.canonical_name()], |r| {
                    r.get(0)
                })
                .optional()?;
            return match raw_opt {
                Some(json) => Ok(Some(serde_json::from_str(&json)?)),
                None => Ok(None),
            };
        }
        Ok(self
            .type_layouts_from_objects(space_id)?
            .into_iter()
            .find(|layout| layout.object_type.canonical_name() == object_type.canonical_name()))
    }

    pub fn list_type_layouts(
        &self,
        space_id: &str,
    ) -> Result<Vec<ObjectTypeLayoutConfig>, IndexerError> {
        if self.schema_table_exists("type_layouts")? {
            let mut stmt = self.conn.prepare(
                "SELECT layout_json FROM type_layouts WHERE space_id = ?1 ORDER BY rowid ASC",
            )?;
            let rows = stmt.query_map(params![space_id], |r| r.get::<_, String>(0))?;
            let mut out = Vec::new();
            for r in rows {
                let json = r?;
                out.push(serde_json::from_str(&json)?);
            }
            return Ok(out);
        }
        self.type_layouts_from_objects(space_id)
    }

    fn type_layouts_from_objects(
        &self,
        space_id: &str,
    ) -> Result<Vec<ObjectTypeLayoutConfig>, IndexerError> {
        let docs = self.list_objects_in_space(space_id, Some(&ObjectType::TypeObject))?;
        let mut out = Vec::new();
        for doc in docs {
            let key = doc
                .public_properties
                .get("key")
                .and_then(PropertyValue::as_text)
                .unwrap_or("")
                .to_string();
            if key.is_empty() {
                continue;
            }
            let is_system = doc
                .public_properties
                .get("is_system")
                .and_then(PropertyValue::as_bool)
                .unwrap_or(false);
            let object_type = if is_system || ObjectType::is_profile_key(&key) {
                ObjectType::from_canonical_name(&key).unwrap_or(ObjectType::Custom(key))
            } else {
                ObjectType::Custom(key)
            };
            let panel = match doc.public_properties.get("panel_properties") {
                Some(PropertyValue::Objects(ids)) => ids
                    .iter()
                    .map(|id| {
                        id.strip_prefix(&format!("{space_id}-prop-"))
                            .unwrap_or(id)
                            .to_string()
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let featured = match doc.public_properties.get("featured_properties") {
                Some(PropertyValue::Objects(ids)) => ids
                    .iter()
                    .map(|id| {
                        id.strip_prefix(&format!("{space_id}-prop-"))
                            .unwrap_or(id)
                            .to_string()
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let hidden = match doc.public_properties.get("hidden_properties") {
                Some(PropertyValue::Objects(ids)) => ids
                    .iter()
                    .map(|id| {
                        id.strip_prefix(&format!("{space_id}-prop-"))
                            .unwrap_or(id)
                            .to_string()
                    })
                    .collect(),
                _ => Vec::new(),
            };
            let layout_slug = doc
                .public_properties
                .get("layout")
                .and_then(PropertyValue::as_text)
                .unwrap_or("basic");
            let mut layout = ObjectTypeLayoutConfig::default_for(object_type);
            layout.singular_name = doc
                .public_properties
                .get("name")
                .and_then(PropertyValue::as_text)
                .unwrap_or(layout.singular_name.as_str())
                .to_string();
            layout.plural_name = doc
                .public_properties
                .get("plural_name")
                .and_then(PropertyValue::as_text)
                .unwrap_or(layout.plural_name.as_str())
                .to_string();
            layout.icon_token = doc
                .public_properties
                .get("icon")
                .and_then(PropertyValue::as_text)
                .unwrap_or("extension")
                .to_string();
            layout.layout = crate::model::values::object_layout_from_slug(layout_slug);
            layout.full_width = doc
                .public_properties
                .get("full_width")
                .and_then(PropertyValue::as_bool)
                .unwrap_or(false);
            layout.panel_properties = panel;
            layout.header_properties = featured;
            layout.hidden_properties = hidden;
            if let Some(PropertyValue::Text(template_id)) =
                doc.public_properties.get("default_template_id")
            {
                layout.template_ids = vec![template_id.clone()];
            }
            if let Some(PropertyValue::Objects(ids)) = doc.public_properties.get("template_ids") {
                layout.template_ids = ids.clone();
            }
            out.push(layout);
        }
        Ok(out)
    }

    pub fn upsert_channel_preferences(
        &self,
        prefs: &ChannelPreferences,
    ) -> Result<(), IndexerError> {
        let json = serde_json::to_string(prefs)?;
        self.conn.execute(
            "INSERT INTO channel_preferences (space_id, preferences_json)
             VALUES (?1, ?2)
             ON CONFLICT(space_id) DO UPDATE SET
                preferences_json = excluded.preferences_json",
            params![prefs.space_id, json],
        )?;
        Ok(())
    }

    pub fn get_channel_preferences(
        &self,
        space_id: &str,
    ) -> Result<Option<ChannelPreferences>, IndexerError> {
        let mut stmt = self
            .conn
            .prepare("SELECT preferences_json FROM channel_preferences WHERE space_id = ?1")?;
        let raw_opt: Option<String> = stmt.query_row(params![space_id], |r| r.get(0)).optional()?;
        match raw_opt {
            Some(json) => {
                let mut prefs: ChannelPreferences = serde_json::from_str(&json)?;
                // The rail section saved as "widgets" is now "bentos".
                for id in prefs
                    .sidebar_section_order
                    .iter_mut()
                    .chain(prefs.sidebar_section_hidden.iter_mut())
                {
                    if id == "widgets" {
                        *id = "bentos".to_string();
                    }
                }
                Ok(Some(prefs))
            }
            None => Ok(None),
        }
    }

    /// Soft-deletes an object into the Anytype Space `Bin` and logs a non-permanent entry in `Removal History`.
    /// Sprint 39: bin state is `archived` on the object; the side table is optional.
    pub fn move_to_bin(&self, object_id: &str, deleted_by: &str) -> Result<BinEntry, IndexerError> {
        let mut doc = self
            .get_object(object_id)?
            .ok_or_else(|| IndexerError::ObjectNotFound(object_id.to_string()))?;
        let now = chrono::Utc::now().timestamp_millis();
        let entry = BinEntry {
            object_id: doc.id.clone(),
            space_id: doc.space_id.clone(),
            object_title: doc.title().to_string(),
            object_type: doc.object_type.clone(),
            deleted_at: now,
            deleted_by: deleted_by.to_string(),
        };
        let type_json = serde_json::to_string(&entry.object_type)?;

        doc.public_properties.insert(
            crate::model::query::ARCHIVED_KEY.to_string(),
            PropertyValue::Boolean(true),
        );
        doc.updated_at = now;
        self.upsert_object(&doc)?;

        if self.table_exists("bin_items")? {
            let _ = self.conn.execute(
                "INSERT INTO bin_items (object_id, space_id, object_title, object_type, deleted_at, deleted_by)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(object_id) DO UPDATE SET
                    deleted_at = excluded.deleted_at,
                    deleted_by = excluded.deleted_by",
                params![
                    entry.object_id,
                    entry.space_id,
                    entry.object_title,
                    type_json,
                    entry.deleted_at,
                    entry.deleted_by,
                ],
            );
        }

        self.conn.execute(
            "INSERT INTO removal_history (removal_id, object_id, space_id, object_title, object_type, removed_at, removed_by, permanent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0)",
            params![
                format!("rm-{}", Uuid::new_v4()),
                entry.object_id,
                entry.space_id,
                entry.object_title,
                type_json,
                entry.deleted_at,
                entry.deleted_by,
            ],
        )?;

        Ok(entry)
    }

    pub fn restore_from_bin(&self, object_id: &str) -> Result<bool, IndexerError> {
        let Some(mut doc) = self.get_object(object_id)? else {
            return Ok(false);
        };
        let was = crate::model::query::is_archived(&doc)
            || (self.table_exists("bin_items")?
                && self
                    .conn
                    .query_row(
                        "SELECT COUNT(*) FROM bin_items WHERE object_id = ?1",
                        params![object_id],
                        |row| row.get::<_, i64>(0),
                    )
                    .unwrap_or(0)
                    > 0);
        doc.public_properties.insert(
            crate::model::query::ARCHIVED_KEY.to_string(),
            PropertyValue::Boolean(false),
        );
        doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.upsert_object(&doc)?;
        if self.table_exists("bin_items")? {
            let _ = self.conn.execute(
                "DELETE FROM bin_items WHERE object_id = ?1",
                params![object_id],
            );
        }
        Ok(was)
    }

    pub fn purge_from_bin(&self, object_id: &str, removed_by: &str) -> Result<bool, IndexerError> {
        let Some(doc) = self.get_object(object_id)? else {
            return Ok(false);
        };
        let now = chrono::Utc::now().timestamp_millis();
        let type_json = serde_json::to_string(&doc.object_type)?;

        if self.table_exists("bin_items")? {
            let _ = self.conn.execute(
                "DELETE FROM bin_items WHERE object_id = ?1",
                params![object_id],
            );
        }
        self.conn.execute(
            "DELETE FROM property_links WHERE source_id = ?1 OR target_id = ?1",
            params![object_id],
        )?;
        if self.table_exists("object_links")? {
            let _ = self.conn.execute(
                "DELETE FROM object_links WHERE source_id = ?1 OR target_id = ?1",
                params![object_id],
            );
        }
        self.conn
            .execute("DELETE FROM objects WHERE id = ?1", params![object_id])?;
        self.conn.execute(
            "INSERT INTO removal_history (removal_id, object_id, space_id, object_title, object_type, removed_at, removed_by, permanent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1)",
            params![
                format!("rm-{}", Uuid::new_v4()),
                doc.id,
                doc.space_id,
                doc.title(),
                type_json,
                now,
                removed_by,
            ],
        )?;
        Ok(true)
    }

    pub fn get_bin_entry(&self, object_id: &str) -> Result<Option<BinEntry>, IndexerError> {
        // Sprint 39: bin is `archived` on the object; `bin_items` may be gone.
        if let Some(doc) = self.get_object(object_id)? {
            if crate::model::query::is_archived(&doc) {
                return Ok(Some(BinEntry {
                    object_id: doc.id.clone(),
                    space_id: doc.space_id.clone(),
                    object_title: doc.title().to_string(),
                    object_type: doc.object_type.clone(),
                    deleted_at: doc.updated_at,
                    deleted_by: "local-user".to_string(),
                }));
            }
            return Ok(None);
        }
        if !self.table_exists("bin_items")? {
            return Ok(None);
        }
        let mut stmt = self.conn.prepare(
            "SELECT object_id, space_id, object_title, object_type, deleted_at, deleted_by
             FROM bin_items WHERE object_id = ?1",
        )?;
        let row = stmt
            .query_row(params![object_id], |r| {
                let type_json: String = r.get(3)?;
                let object_type: ObjectType =
                    serde_json::from_str(&type_json).unwrap_or(ObjectType::Note);
                Ok(BinEntry {
                    object_id: r.get(0)?,
                    space_id: r.get(1)?,
                    object_title: r.get(2)?,
                    object_type,
                    deleted_at: r.get(4)?,
                    deleted_by: r.get(5)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn list_bin_items(&self, space_id: &str) -> Result<Vec<BinEntry>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, space_id, object_type, public_props_json, updated_at
             FROM objects
             WHERE space_id = ?1
               AND json_extract(public_props_json, '$.archived.value') = 1
             ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map(params![space_id], |row| {
            let type_str: String = row.get(2)?;
            let object_type: ObjectType =
                serde_json::from_str(&type_str).unwrap_or(ObjectType::Note);
            let props_json: String = row.get(3)?;
            let props: BTreeMap<String, PropertyValue> =
                serde_json::from_str(&props_json).unwrap_or_default();
            let title = props
                .get("title")
                .and_then(PropertyValue::as_text)
                .unwrap_or("")
                .to_string();
            Ok(BinEntry {
                object_id: row.get(0)?,
                space_id: row.get(1)?,
                object_title: title,
                object_type,
                deleted_at: row.get(4)?,
                deleted_by: "local-user".to_string(),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn list_removal_history(
        &self,
        space_id: &str,
    ) -> Result<Vec<RemovalHistoryEntry>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT removal_id, object_id, space_id, object_title, object_type, removed_at, removed_by, permanent
             FROM removal_history WHERE space_id = ?1 ORDER BY removed_at DESC",
        )?;
        let rows = stmt.query_map(params![space_id], |row| {
            let type_str: String = row.get(4)?;
            let object_type: ObjectType =
                serde_json::from_str(&type_str).unwrap_or(ObjectType::Note);
            let perm: i32 = row.get(7)?;
            Ok(RemovalHistoryEntry {
                removal_id: row.get(0)?,
                object_id: row.get(1)?,
                space_id: row.get(2)?,
                object_title: row.get(3)?,
                object_type,
                removed_at: row.get(5)?,
                removed_by: row.get(6)?,
                permanent: perm != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Dynamic View Query Engine: executes filtered, sorted, and grouped projections in `<1ms`.
    pub fn execute_view_query(
        &self,
        view: &ViewProperties,
    ) -> Result<ViewQueryResult, IndexerError> {
        let started = Instant::now();

        let mut docs = if let Some(target_type) = &view.target_type {
            let type_json = serde_json::to_string(&target_type.clone().folded())?;
            let mut stmt = self.conn.prepare_cached(
                "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                        o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
                 FROM objects o
                 WHERE o.space_id = ?1 AND o.object_type = ?2 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1",
            )?;
            let rows =
                stmt.query_map(params![view.space_id, type_json], Self::row_to_object_doc)?;
            rows.collect::<Result<Vec<_>, _>>()?
        } else {
            let mut stmt = self.conn.prepare_cached(
                "SELECT o.id, o.space_id, o.object_type, o.visibility, o.public_props_json, o.private_props_json,
                        o.author_pubkey, o.signature, o.created_at, o.updated_at, o.automerge_bytes
                 FROM objects o
                 WHERE o.space_id = ?1 AND COALESCE(json_extract(o.public_props_json, '$.archived.value'), 0) != 1",
            )?;
            let rows = stmt.query_map(params![view.space_id], Self::row_to_object_doc)?;
            rows.collect::<Result<Vec<_>, _>>()?
        };

        // 1. Apply AST filter predicates
        if !view.filters.is_empty() {
            docs.retain(|doc| {
                view.filters
                    .iter()
                    .all(|pred| evaluate_predicate(doc, pred))
            });
        }

        // 2. Apply sorting rules
        if !view.sorts.is_empty() {
            docs.sort_by(|a, b| {
                for rule in &view.sorts {
                    let va = lookup_property(a, &rule.property_key);
                    let vb = lookup_property(b, &rule.property_key);
                    let cmp = compare_property_values(va, vb);
                    if cmp != std::cmp::Ordering::Equal {
                        return match rule.order {
                            SortOrder::Asc => cmp,
                            SortOrder::Desc => cmp.reverse(),
                        };
                    }
                }
                a.id.cmp(&b.id)
            });
        }

        let total_matched = docs.len();

        // 3. Group results (for Kanban columns, Ledger accounts, Timeline buckets, etc.)
        let groups = if let Some(group_key_prop) = &view.group_by {
            let mut buckets: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
            for doc in docs {
                let bucket_name = lookup_property(&doc, group_key_prop)
                    .and_then(PropertyValue::as_text)
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| "Uncategorized".to_string());
                buckets.entry(bucket_name).or_default().push(doc);
            }
            buckets
                .into_iter()
                .map(|(group_key, objects)| ViewGroupBucket { group_key, objects })
                .collect()
        } else {
            vec![ViewGroupBucket {
                group_key: "all".to_string(),
                objects: docs,
            }]
        };

        let execution_micros = started.elapsed().as_micros();

        Ok(ViewQueryResult {
            view_id: view.view_id.clone(),
            total_matched,
            groups,
            execution_micros,
        })
    }

    pub fn upsert_collection_filing(&self, filing: &CollectionFiling) -> Result<(), IndexerError> {
        // Prefer members + filing values on objects (sprint 39).
        if let Some(mut doc) = self.get_object(&filing.collection_id)? {
            let mut members = match doc.public_properties.get(crate::model::query::MEMBERS_KEY) {
                Some(PropertyValue::MultiSelect(ids)) => ids.clone(),
                _ => Vec::new(),
            };
            if !members.iter().any(|id| id == &filing.object_id) {
                members.push(filing.object_id.clone());
            }
            doc.public_properties.insert(
                crate::model::query::MEMBERS_KEY.to_string(),
                PropertyValue::MultiSelect(members),
            );
            self.upsert_object(&doc)?;
        }
        if let Some(mut member) = self.get_object(&filing.object_id)? {
            let values_json = serde_json::to_string(&filing.values)?;
            member.public_properties.insert(
                format!("filing_values__{}", filing.collection_id),
                PropertyValue::Text(values_json),
            );
            member.public_properties.insert(
                format!("filed_in__{}", filing.collection_id),
                PropertyValue::Text(filing.collection_id.clone()),
            );
            self.upsert_object(&member)?;
        }
        if !self.table_exists("collection_filings")? {
            return Ok(());
        }
        let values_json = serde_json::to_string(&filing.values)?;
        self.conn.execute(
            "INSERT INTO collection_filings (space_id, collection_id, object_id, values_json)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(collection_id, object_id) DO UPDATE SET
                space_id = excluded.space_id,
                values_json = excluded.values_json",
            params![
                filing.space_id,
                filing.collection_id,
                filing.object_id,
                values_json
            ],
        )?;
        Ok(())
    }

    pub fn list_filings_for_object(
        &self,
        object_id: &str,
    ) -> Result<Vec<CollectionFiling>, IndexerError> {
        let mut out = Vec::new();
        if let Some(doc) = self.get_object(object_id)? {
            for (key, value) in &doc.public_properties {
                let Some(collection_id) = key.strip_prefix("filing_values__") else {
                    continue;
                };
                let values = match value {
                    PropertyValue::Text(json) => serde_json::from_str(json).unwrap_or_default(),
                    _ => BTreeMap::new(),
                };
                out.push(CollectionFiling {
                    space_id: doc.space_id.clone(),
                    collection_id: collection_id.to_string(),
                    object_id: object_id.to_string(),
                    values,
                });
            }
        }
        if !out.is_empty() {
            out.sort_by(|a, b| a.collection_id.cmp(&b.collection_id));
            return Ok(out);
        }
        // Scan collection objects that list this member.
        let mut stmt = self.conn.prepare(
            "SELECT id, space_id, public_props_json FROM objects
             WHERE object_type LIKE '%ollection%'",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (collection_id, space_id, props_json) = row?;
            let props: BTreeMap<String, PropertyValue> =
                serde_json::from_str(&props_json).unwrap_or_default();
            if let Some(PropertyValue::MultiSelect(ids)) =
                props.get(crate::model::query::MEMBERS_KEY)
            {
                if ids.iter().any(|id| id == object_id) {
                    out.push(CollectionFiling {
                        space_id,
                        collection_id,
                        object_id: object_id.to_string(),
                        values: BTreeMap::new(),
                    });
                }
            }
        }
        if out.is_empty() && self.table_exists("collection_filings")? {
            let mut stmt = self.conn.prepare(
                "SELECT space_id, collection_id, object_id, values_json
                 FROM collection_filings
                 WHERE object_id = ?1
                 ORDER BY collection_id ASC",
            )?;
            let rows = stmt.query_map(params![object_id], |row| {
                let values_json: String = row.get(3)?;
                let values = serde_json::from_str(&values_json).unwrap_or_default();
                Ok(CollectionFiling {
                    space_id: row.get(0)?,
                    collection_id: row.get(1)?,
                    object_id: row.get(2)?,
                    values,
                })
            })?;
            out = rows.collect::<Result<Vec<_>, _>>()?;
        }
        Ok(out)
    }

    pub fn list_member_ids(&self, collection_id: &str) -> Result<Vec<String>, IndexerError> {
        if let Some(doc) = self.get_object(collection_id)? {
            if let Some(PropertyValue::MultiSelect(ids)) =
                doc.public_properties.get(crate::model::query::MEMBERS_KEY)
            {
                return Ok(ids.clone());
            }
        }
        if !self.table_exists("collection_filings")? {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(
            "SELECT object_id FROM collection_filings
             WHERE collection_id = ?1
             ORDER BY object_id ASC",
        )?;
        let rows = stmt.query_map(params![collection_id], |row| row.get::<_, String>(0))?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_property_library(
        &self,
        record: &PropertyLibraryRecord,
    ) -> Result<(), IndexerError> {
        if !self.schema_table_exists("property_library")? {
            return Ok(());
        }
        let json = serde_json::to_string(record)?;
        self.conn.execute(
            "INSERT INTO property_library (space_id, property_key, meta_json)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, property_key) DO UPDATE SET
                meta_json = excluded.meta_json",
            params![record.space_id, record.key, json],
        )?;
        Ok(())
    }

    pub fn get_property_library(
        &self,
        space_id: &str,
        property_key: &str,
    ) -> Result<Option<PropertyLibraryRecord>, IndexerError> {
        if !self.schema_table_exists("property_library")? {
            return Ok(None);
        }
        let mut stmt = self.conn.prepare(
            "SELECT meta_json FROM property_library WHERE space_id = ?1 AND property_key = ?2",
        )?;
        let raw: Option<String> = stmt
            .query_row(params![space_id, property_key], |row| row.get(0))
            .optional()?;
        match raw {
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
            None => Ok(None),
        }
    }

    pub fn list_property_library(
        &self,
        space_id: &str,
    ) -> Result<Vec<PropertyLibraryRecord>, IndexerError> {
        if !self.schema_table_exists("property_library")? {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(
            "SELECT meta_json FROM property_library WHERE space_id = ?1 ORDER BY property_key ASC",
        )?;
        let rows = stmt.query_map(params![space_id], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    pub fn upsert_type_install(
        &self,
        space_id: &str,
        type_key: &str,
        hidden: bool,
        default_template_id: Option<&str>,
    ) -> Result<(), IndexerError> {
        if !self.schema_table_exists("type_installs")? {
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO type_installs (space_id, type_key, hidden, default_template_id)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(space_id, type_key) DO UPDATE SET
                hidden = excluded.hidden,
                default_template_id = excluded.default_template_id",
            params![space_id, type_key, hidden as i32, default_template_id],
        )?;
        Ok(())
    }

    pub fn get_type_install(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<Option<(bool, Option<String>)>, IndexerError> {
        if !self.schema_table_exists("type_installs")? {
            // Derive from type object + bin after sprint 38.
            let type_id = format!("{space_id}-type-{type_key}");
            let hidden = self.get_bin_entry(&type_id)?.is_some();
            let template_id = self.get_object(&type_id)?.and_then(|doc| {
                doc.public_properties
                    .get("default_template_id")
                    .and_then(PropertyValue::as_text)
                    .map(str::to_string)
            });
            if self.get_object(&type_id)?.is_none() && !hidden {
                return Ok(None);
            }
            return Ok(Some((hidden, template_id)));
        }
        let mut stmt = self.conn.prepare(
            "SELECT hidden, default_template_id FROM type_installs
             WHERE space_id = ?1 AND type_key = ?2",
        )?;
        let row = stmt
            .query_row(params![space_id, type_key], |record| {
                let hidden: i32 = record.get(0)?;
                let default_template_id: Option<String> = record.get(1)?;
                Ok((hidden != 0, default_template_id))
            })
            .optional()?;
        Ok(row)
    }

    pub(crate) fn row_to_object_doc(row: &rusqlite::Row<'_>) -> Result<ObjectDoc, rusqlite::Error> {
        let type_str: String = row.get(2)?;
        let vis_str: String = row.get(3)?;
        let public_str: String = row.get(4)?;
        let private_str: String = row.get(5)?;

        let object_type = serde_json::from_str::<ObjectType>(&type_str)
            .map(ObjectType::folded)
            .unwrap_or(ObjectType::Note);
        let visibility: Visibility = serde_json::from_str(&vis_str).unwrap_or(Visibility::Private);
        let public_properties: BTreeMap<String, PropertyValue> =
            serde_json::from_str(&public_str).unwrap_or_default();
        let private_properties: BTreeMap<String, PropertyValue> =
            serde_json::from_str(&private_str).unwrap_or_default();

        Ok(ObjectDoc {
            id: row.get(0)?,
            space_id: row.get(1)?,
            object_type,
            visibility,
            public_properties,
            private_properties,
            author_pubkey: row.get(6)?,
            signature: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
            automerge_bytes: row.get(10)?,
        })
    }

    pub fn next_object_revision_index(&self, object_id: &str) -> Result<i64, IndexerError> {
        let current: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(revision_index), -1) FROM object_change_history WHERE object_id = ?1",
            params![object_id],
            |row| row.get(0),
        )?;
        Ok(current + 1)
    }

    pub fn append_object_revision(
        &self,
        revision: &ObjectChangeRevision,
    ) -> Result<(), IndexerError> {
        self.conn.execute(
            "INSERT INTO object_change_history (
                revision_id, object_id, space_id, revision_index, summary, snapshot_json, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                revision.revision_id,
                revision.object_id,
                revision.space_id,
                revision.index,
                revision.summary,
                revision.snapshot_json,
                revision.created_at,
            ],
        )?;
        self.conn.execute(
            "INSERT INTO object_history_cursor (object_id, revision_index) VALUES (?1, ?2)
             ON CONFLICT(object_id) DO UPDATE SET revision_index = excluded.revision_index",
            params![revision.object_id, revision.index],
        )?;
        Ok(())
    }

    pub fn list_object_revisions(
        &self,
        object_id: &str,
    ) -> Result<Vec<ObjectChangeRevision>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT revision_id, object_id, space_id, revision_index, summary, snapshot_json, created_at
             FROM object_change_history WHERE object_id = ?1 ORDER BY revision_index ASC",
        )?;
        let rows = stmt.query_map(params![object_id], |row| {
            Ok(ObjectChangeRevision {
                revision_id: row.get(0)?,
                object_id: row.get(1)?,
                space_id: row.get(2)?,
                index: row.get(3)?,
                summary: row.get(4)?,
                snapshot_json: row.get(5)?,
                created_at: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn object_revision_by_id(
        &self,
        revision_id: &str,
    ) -> Result<Option<ObjectChangeRevision>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT revision_id, object_id, space_id, revision_index, summary, snapshot_json, created_at
             FROM object_change_history WHERE revision_id = ?1",
        )?;
        let row = stmt
            .query_row(params![revision_id], |row| {
                Ok(ObjectChangeRevision {
                    revision_id: row.get(0)?,
                    object_id: row.get(1)?,
                    space_id: row.get(2)?,
                    index: row.get(3)?,
                    summary: row.get(4)?,
                    snapshot_json: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn object_revision_at(
        &self,
        object_id: &str,
        index: i64,
    ) -> Result<Option<ObjectChangeRevision>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT revision_id, object_id, space_id, revision_index, summary, snapshot_json, created_at
             FROM object_change_history WHERE object_id = ?1 AND revision_index = ?2",
        )?;
        let row = stmt
            .query_row(params![object_id, index], |row| {
                Ok(ObjectChangeRevision {
                    revision_id: row.get(0)?,
                    object_id: row.get(1)?,
                    space_id: row.get(2)?,
                    index: row.get(3)?,
                    summary: row.get(4)?,
                    snapshot_json: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })
            .optional()?;
        Ok(row)
    }

    pub fn object_history_cursor(&self, object_id: &str) -> Result<Option<i64>, IndexerError> {
        let mut stmt = self
            .conn
            .prepare("SELECT revision_index FROM object_history_cursor WHERE object_id = ?1")?;
        let cursor = stmt
            .query_row(params![object_id], |row| row.get(0))
            .optional()?;
        Ok(cursor)
    }

    pub fn set_object_history_cursor(
        &self,
        object_id: &str,
        index: i64,
    ) -> Result<(), IndexerError> {
        self.conn.execute(
            "INSERT INTO object_history_cursor (object_id, revision_index) VALUES (?1, ?2)
             ON CONFLICT(object_id) DO UPDATE SET revision_index = excluded.revision_index",
            params![object_id, index],
        )?;
        Ok(())
    }

    pub fn upsert_space_member(&self, member: &SpaceMember) -> Result<(), IndexerError> {
        if !self.schema_table_exists("space_members")? {
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO space_members (
                member_id, space_id, display_name, audience_pubkey, capability, ucan_cid, ucan_token_json, left_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(member_id) DO UPDATE SET
                display_name = excluded.display_name,
                capability = excluded.capability,
                ucan_cid = excluded.ucan_cid,
                ucan_token_json = excluded.ucan_token_json,
                left_at = excluded.left_at",
            params![
                member.member_id,
                member.space_id,
                member.display_name,
                member.audience_pubkey,
                member.capability.as_str(),
                member.ucan_cid,
                member.ucan_token_json,
                member.left_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_space_member(&self, member_id: &str) -> Result<Option<SpaceMember>, IndexerError> {
        if !self.schema_table_exists("space_members")? {
            return Ok(None);
        }
        let mut stmt = self.conn.prepare(
            "SELECT member_id, space_id, display_name, audience_pubkey, capability, ucan_cid, ucan_token_json, left_at
             FROM space_members WHERE member_id = ?1",
        )?;
        let row = stmt
            .query_row(params![member_id], Self::row_to_space_member)
            .optional()?;
        Ok(row)
    }

    pub fn list_space_members(&self, space_id: &str) -> Result<Vec<SpaceMember>, IndexerError> {
        if !self.schema_table_exists("space_members")? {
            let docs = self.list_objects_in_space(space_id, Some(&ObjectType::MemberObject))?;
            let mut out = Vec::new();
            for doc in docs {
                let member_id = doc
                    .public_properties
                    .get("member_id")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or(doc.id.as_str())
                    .to_string();
                let public_key = doc
                    .public_properties
                    .get("public_key")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("")
                    .to_string();
                let name = doc
                    .public_properties
                    .get("name")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("")
                    .to_string();
                let role = doc
                    .public_properties
                    .get("role")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("read");
                let capability =
                    UcanMemberCapability::parse(role).unwrap_or(UcanMemberCapability::Read);
                let ucan_cid = doc
                    .public_properties
                    .get("ucan_cid")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("")
                    .to_string();
                let ucan_token_json = doc
                    .public_properties
                    .get("ucan_token_json")
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("{}")
                    .to_string();
                let left_at = doc
                    .public_properties
                    .get("left_at")
                    .and_then(PropertyValue::as_datetime);
                out.push(SpaceMember {
                    member_id,
                    space_id: space_id.to_string(),
                    display_name: name,
                    audience_pubkey: public_key,
                    capability,
                    ucan_cid,
                    ucan_token_json,
                    left_at,
                });
            }
            return Ok(out);
        }
        let mut stmt = self.conn.prepare(
            "SELECT member_id, space_id, display_name, audience_pubkey, capability, ucan_cid, ucan_token_json, left_at
             FROM space_members WHERE space_id = ?1 ORDER BY rowid ASC",
        )?;
        let rows = stmt.query_map(params![space_id], Self::row_to_space_member)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    fn row_to_space_member(row: &rusqlite::Row<'_>) -> Result<SpaceMember, rusqlite::Error> {
        let capability_raw: String = row.get(4)?;
        let capability = UcanMemberCapability::parse(&capability_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("unknown UCAN capability {capability_raw}"),
                )),
            )
        })?;
        Ok(SpaceMember {
            member_id: row.get(0)?,
            space_id: row.get(1)?,
            display_name: row.get(2)?,
            audience_pubkey: row.get(3)?,
            capability,
            ucan_cid: row.get(5)?,
            ucan_token_json: row.get(6)?,
            left_at: row.get(7)?,
        })
    }

    pub fn upsert_local_api_key(&self, key: &LocalApiKey) -> Result<(), IndexerError> {
        let spaces = serde_json::to_string(&key.space_ids)?;
        let scopes_json = key.scopes.as_ref().map(serde_json::to_string).transpose()?;
        let types_json = serde_json::to_string(&key.allowed_types)?;
        self.conn.execute(
            "INSERT INTO local_api_keys (key_id, token, space_ids_json, access, created_at, label, tier, scopes_json, types_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(key_id) DO UPDATE SET
                token = excluded.token,
                space_ids_json = excluded.space_ids_json,
                access = excluded.access,
                label = excluded.label,
                tier = excluded.tier,
                scopes_json = excluded.scopes_json,
                types_json = excluded.types_json",
            params![
                key.key_id,
                key.token,
                spaces,
                key.access.as_str(),
                key.created_at,
                key.label,
                key.tier.map(|t| t.as_str()),
                scopes_json,
                types_json
            ],
        )?;
        Ok(())
    }

    pub fn get_local_api_key(&self, key_id: &str) -> Result<Option<LocalApiKey>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT key_id, token, space_ids_json, access, created_at, label, tier, scopes_json, types_json FROM local_api_keys WHERE key_id = ?1",
        )?;
        let row = stmt
            .query_row(params![key_id], |row| {
                let spaces_json: String = row.get(2)?;
                let access_raw: String = row.get(3)?;
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    spaces_json,
                    access_raw,
                    row.get::<_, i64>(4)?,
                    KeyExtra {
                        label: row.get(5)?,
                        tier: row.get(6)?,
                        scopes_json: row.get(7)?,
                        types_json: row.get(8)?,
                    },
                ))
            })
            .optional()?;
        let Some((key_id, token, spaces_json, access_raw, created_at, extra)) = row else {
            return Ok(None);
        };
        Ok(Some(decode_local_api_key(
            key_id,
            token,
            spaces_json,
            access_raw,
            created_at,
            extra,
        )?))
    }

    pub fn list_local_api_keys(&self) -> Result<Vec<LocalApiKey>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT key_id, token, space_ids_json, access, created_at, label, tier, scopes_json, types_json FROM local_api_keys ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                KeyExtra {
                    label: row.get(5)?,
                    tier: row.get(6)?,
                    scopes_json: row.get(7)?,
                    types_json: row.get(8)?,
                },
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (key_id, token, spaces_json, access_raw, created_at, extra) = row?;
            out.push(decode_local_api_key(
                key_id,
                token,
                spaces_json,
                access_raw,
                created_at,
                extra,
            )?);
        }
        Ok(out)
    }

    pub fn insert_local_api_audit(
        &self,
        entry: &crate::types::LocalApiAuditEntry,
    ) -> Result<(), IndexerError> {
        self.conn.execute(
            "INSERT INTO local_api_audit (at, key_id, label, action, target, outcome)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                entry.at,
                entry.key_id,
                entry.label,
                entry.action,
                entry.target,
                entry.outcome
            ],
        )?;
        Ok(())
    }

    pub fn list_local_api_audit(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::types::LocalApiAuditEntry>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT at, key_id, label, action, target, outcome FROM local_api_audit
             ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(crate::types::LocalApiAuditEntry {
                at: row.get(0)?,
                key_id: row.get(1)?,
                label: row.get(2)?,
                action: row.get(3)?,
                target: row.get(4)?,
                outcome: row.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_local_api_key(&self, key_id: &str) -> Result<bool, IndexerError> {
        let changed = self.conn.execute(
            "DELETE FROM local_api_keys WHERE key_id = ?1",
            params![key_id],
        )?;
        Ok(changed > 0)
    }

    pub(crate) fn connection(&self) -> &Connection {
        &self.conn
    }
}

fn decode_local_api_key(
    key_id: String,
    token: String,
    spaces_json: String,
    access_raw: String,
    created_at: i64,
    extra: KeyExtra,
) -> Result<LocalApiKey, IndexerError> {
    let space_ids = serde_json::from_str(&spaces_json)?;
    let access = LocalApiKeyAccess::parse(&access_raw).ok_or_else(|| {
        IndexerError::ObjectNotFound(format!("unknown api key access {access_raw}"))
    })?;
    Ok(LocalApiKey {
        key_id,
        token,
        space_ids,
        access,
        created_at,
        label: extra.label,
        tier: extra.tier.as_deref().and_then(crate::types::AiTier::parse),
        scopes: extra
            .scopes_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?,
        allowed_types: extra
            .types_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?
            .unwrap_or_default(),
    })
}

/// Agent Hub gate columns added by migration 6001.
struct KeyExtra {
    label: Option<String>,
    tier: Option<String>,
    scopes_json: Option<String>,
    types_json: Option<String>,
}

fn lookup_property<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    match key {
        "due" | "due_at" | "due_date" => crate::doc_property(doc, crate::DUE_DATE_KEY)
            .or_else(|| crate::doc_property(doc, crate::DUE_DATE_LEGACY_KEY)),
        "title" | "name" => {
            crate::doc_property(doc, "title").or_else(|| crate::doc_property(doc, "name"))
        }
        other => crate::doc_property(doc, other),
    }
}

pub(crate) fn evaluate_predicate(doc: &ObjectDoc, predicate: &FilterPredicate) -> bool {
    let Some(actual) = lookup_property(doc, &predicate.property_key) else {
        // Unchecked Done (and any other missing boolean false) matches "is false".
        return matches!(
            (&predicate.operator, &predicate.value),
            (FilterOperator::Eq, PropertyValue::Boolean(false))
                | (FilterOperator::NotEq, PropertyValue::Boolean(true))
        );
    };

    match predicate.operator {
        FilterOperator::Eq => {
            if predicate.property_key == "status" {
                match (actual.as_text(), predicate.value.as_text()) {
                    (Some(left), Some(right)) => crate::status_values_eq(left, right),
                    _ => property_eq(actual, &predicate.value),
                }
            } else {
                property_eq(actual, &predicate.value)
            }
        }
        FilterOperator::NotEq => {
            if predicate.property_key == "status" {
                match (actual.as_text(), predicate.value.as_text()) {
                    (Some(left), Some(right)) => !crate::status_values_eq(left, right),
                    _ => !property_eq(actual, &predicate.value),
                }
            } else {
                !property_eq(actual, &predicate.value)
            }
        }
        FilterOperator::Contains | FilterOperator::In => {
            property_contains(actual, &predicate.value)
        }
        FilterOperator::Gt => {
            compare_property_values(Some(actual), Some(&predicate.value))
                == std::cmp::Ordering::Greater
        }
        FilterOperator::Lt => {
            compare_property_values(Some(actual), Some(&predicate.value))
                == std::cmp::Ordering::Less
        }
        FilterOperator::Gte => {
            let ord = compare_property_values(Some(actual), Some(&predicate.value));
            ord == std::cmp::Ordering::Greater || ord == std::cmp::Ordering::Equal
        }
        FilterOperator::Lte => {
            let ord = compare_property_values(Some(actual), Some(&predicate.value));
            ord == std::cmp::Ordering::Less || ord == std::cmp::Ordering::Equal
        }
    }
}

fn property_eq(actual: &PropertyValue, expected: &PropertyValue) -> bool {
    if actual == expected {
        return true;
    }
    list_has_any(actual, expected, false)
}

fn property_contains(actual: &PropertyValue, expected: &PropertyValue) -> bool {
    list_has_any(actual, expected, true)
}

fn list_has_any(actual: &PropertyValue, expected: &PropertyValue, substring: bool) -> bool {
    let needles: Vec<&str> = match expected {
        PropertyValue::Text(s)
        | PropertyValue::Select(s)
        | PropertyValue::Object(s)
        | PropertyValue::Url(s)
        | PropertyValue::Email(s)
        | PropertyValue::Phone(s) => vec![s.as_str()],
        PropertyValue::Objects(ids)
        | PropertyValue::Files(ids)
        | PropertyValue::MultiSelect(ids) => ids.iter().map(String::as_str).collect(),
        _ => return false,
    };
    let haystacks: Vec<&str> = match actual {
        PropertyValue::Text(s)
        | PropertyValue::Select(s)
        | PropertyValue::Object(s)
        | PropertyValue::Url(s)
        | PropertyValue::Email(s)
        | PropertyValue::Phone(s) => vec![s.as_str()],
        PropertyValue::Objects(ids)
        | PropertyValue::Files(ids)
        | PropertyValue::MultiSelect(ids) => ids.iter().map(String::as_str).collect(),
        _ => return false,
    };
    needles.iter().any(|needle| {
        haystacks
            .iter()
            .any(|hay| hay == needle || (substring && hay.contains(needle)))
    })
}

fn compare_property_values(
    a: Option<&PropertyValue>,
    b: Option<&PropertyValue>,
) -> std::cmp::Ordering {
    match (a, b) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (Some(va), Some(vb)) => match (va, vb) {
            (PropertyValue::Number(na), PropertyValue::Number(nb)) => {
                na.partial_cmp(nb).unwrap_or(std::cmp::Ordering::Equal)
            }
            (PropertyValue::DateTime(ta), PropertyValue::DateTime(tb)) => ta.cmp(tb),
            (PropertyValue::Text(sa), PropertyValue::Text(sb))
            | (PropertyValue::Select(sa), PropertyValue::Select(sb))
            | (PropertyValue::Text(sa), PropertyValue::Select(sb))
            | (PropertyValue::Select(sa), PropertyValue::Text(sb)) => sa.cmp(sb),
            (PropertyValue::Boolean(ba), PropertyValue::Boolean(bb)) => ba.cmp(bb),
            _ => std::cmp::Ordering::Equal,
        },
    }
}
