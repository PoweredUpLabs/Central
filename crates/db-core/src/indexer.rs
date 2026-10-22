use crate::types::{
    FilterOperator, FilterPredicate, ObjectDoc, ObjectId, ObjectType, PropertyValue, ShareGrant,
    SortOrder, SpaceConfig, SpaceId, ViewProperties, Visibility,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IndexerError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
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

/// SQLite WAL Indexer & Dynamic View Query Engine.
pub struct SqliteIndexer {
    conn: Connection,
}

impl SqliteIndexer {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, IndexerError> {
        let conn = Connection::open(path)?;
        let indexer = Self { conn };
        indexer.initialize_schema()?;
        Ok(indexer)
    }

    pub fn open_in_memory() -> Result<Self, IndexerError> {
        let conn = Connection::open_in_memory()?;
        let indexer = Self { conn };
        indexer.initialize_schema()?;
        Ok(indexer)
    }

    fn initialize_schema(&self) -> Result<(), IndexerError> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS spaces (
                space_id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                visibility TEXT NOT NULL,
                owner_pubkey TEXT NOT NULL,
                ucan_root_cid TEXT NOT NULL,
                relay_url TEXT,
                installed_packs_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS objects (
                id TEXT PRIMARY KEY,
                space_id TEXT NOT NULL,
                object_type TEXT NOT NULL,
                visibility TEXT NOT NULL,
                public_props_json TEXT NOT NULL,
                private_props_json TEXT NOT NULL,
                author_pubkey TEXT NOT NULL,
                signature TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                automerge_bytes BLOB NOT NULL
            );

            CREATE TABLE IF NOT EXISTS relations (
                source_id TEXT NOT NULL,
                property_key TEXT NOT NULL,
                target_id TEXT NOT NULL,
                space_id TEXT NOT NULL,
                PRIMARY KEY (source_id, property_key, target_id)
            );

            CREATE TABLE IF NOT EXISTS share_grants (
                grant_id TEXT PRIMARY KEY,
                object_id TEXT NOT NULL,
                source_space TEXT NOT NULL,
                target_space TEXT NOT NULL,
                shared_properties_json TEXT NOT NULL,
                ucan_token_cid TEXT NOT NULL,
                revoked INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                revoked_at INTEGER
            );

            CREATE INDEX IF NOT EXISTS idx_objects_space_type
                ON objects(space_id, object_type);

            CREATE INDEX IF NOT EXISTS idx_objects_status_json
                ON objects(space_id, json_extract(public_props_json, '$.status.value'));

            CREATE INDEX IF NOT EXISTS idx_objects_title_json
                ON objects(space_id, json_extract(public_props_json, '$.title.value'));

            CREATE INDEX IF NOT EXISTS idx_relations_target
                ON relations(target_id, space_id);

            CREATE INDEX IF NOT EXISTS idx_share_grants_space
                ON share_grants(source_space, target_space, revoked);
            ",
        )?;
        Ok(())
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
            "DELETE FROM relations WHERE source_id = ?1",
            params![doc.id],
        )?;

        for (key, val) in doc
            .public_properties
            .iter()
            .chain(doc.private_properties.iter())
        {
            if let PropertyValue::Relation(target_id) = val {
                self.conn.execute(
                    "INSERT OR IGNORE INTO relations (source_id, property_key, target_id, space_id)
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

    pub fn list_relations_from(
        &self,
        source_id: &str,
    ) -> Result<Vec<(String, ObjectId)>, IndexerError> {
        let mut stmt = self.conn.prepare(
            "SELECT property_key, target_id FROM relations WHERE source_id = ?1 ORDER BY property_key",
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

    /// Dynamic View Query Engine: executes filtered, sorted, and grouped projections in `<1ms`.
    pub fn execute_view_query(
        &self,
        view: &ViewProperties,
    ) -> Result<ViewQueryResult, IndexerError> {
        let started = Instant::now();

        let mut docs = if let Some(target_type) = &view.target_type {
            let type_json = serde_json::to_string(target_type)?;
            let mut stmt = self.conn.prepare_cached(
                "SELECT id, space_id, object_type, visibility, public_props_json, private_props_json,
                        author_pubkey, signature, created_at, updated_at, automerge_bytes
                 FROM objects
                 WHERE space_id = ?1 AND object_type = ?2",
            )?;
            let rows = stmt.query_map(params![view.space_id, type_json], Self::row_to_object_doc)?;
            rows.collect::<Result<Vec<_>, _>>()?
        } else {
            let mut stmt = self.conn.prepare_cached(
                "SELECT id, space_id, object_type, visibility, public_props_json, private_props_json,
                        author_pubkey, signature, created_at, updated_at, automerge_bytes
                 FROM objects
                 WHERE space_id = ?1",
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

    fn row_to_object_doc(row: &rusqlite::Row<'_>) -> Result<ObjectDoc, rusqlite::Error> {
        let type_str: String = row.get(2)?;
        let vis_str: String = row.get(3)?;
        let public_str: String = row.get(4)?;
        let private_str: String = row.get(5)?;

        let object_type: ObjectType =
            serde_json::from_str(&type_str).unwrap_or(ObjectType::Note);
        let visibility: Visibility =
            serde_json::from_str(&vis_str).unwrap_or(Visibility::Private);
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
}

fn lookup_property<'a>(doc: &'a ObjectDoc, key: &str) -> Option<&'a PropertyValue> {
    doc.public_properties
        .get(key)
        .or_else(|| doc.private_properties.get(key))
}

fn evaluate_predicate(doc: &ObjectDoc, predicate: &FilterPredicate) -> bool {
    let Some(actual) = lookup_property(doc, &predicate.property_key) else {
        return false;
    };

    match predicate.operator {
        FilterOperator::Eq => actual == &predicate.value,
        FilterOperator::NotEq => actual != &predicate.value,
        FilterOperator::Contains => match (actual, &predicate.value) {
            (PropertyValue::Text(haystack), PropertyValue::Text(needle)) => {
                haystack.contains(needle.as_str())
            }
            (PropertyValue::MultiSelect(items), PropertyValue::Text(needle)) => {
                items.contains(needle)
            }
            (PropertyValue::MultiSelect(items), PropertyValue::Select(needle)) => {
                items.contains(needle)
            }
            _ => false,
        },
        FilterOperator::Gt => compare_property_values(Some(actual), Some(&predicate.value))
            == std::cmp::Ordering::Greater,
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
