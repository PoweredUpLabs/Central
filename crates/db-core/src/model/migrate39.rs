//! Sprint 39 data migrations: side tables → object documents and CAS.

use rusqlite::params;

use crate::model::file_object;
use crate::model::query::{ARCHIVED_KEY, MEMBERS_KEY, VIEWS_PROP_MIRROR};
use crate::model::view::{ViewDef, ViewLayout};
use crate::types::{Blake3Hash, LegacyViewMode, ObjectType, PropertyValue, ViewProperties};
use crate::vault::{VaultError, VaultManager};

const FLAG_3901: &str = "data_3901";
const FLAG_3902: &str = "data_3902";
const FLAG_PROFILES: &str = "data_profile_type";

/// Run after SQL migrations 3901..=3903 while VaultManager is available.
pub fn run_data_migrations(vault: &VaultManager) -> Result<(), VaultError> {
    migrate_3901_side_tables_into_objects(vault)?;
    migrate_3902_file_blobs_to_cas(vault)?;
    drop_emptied_side_tables(vault)?;
    migrate_to_profile_type(vault)?;
    Ok(())
}

/// Folds stored `person`, `human` and custom `profile` rows into Profile, and
/// gives the owner's card and current members their Account.
fn migrate_to_profile_type(vault: &VaultManager) -> Result<(), VaultError> {
    if flag_applied(vault, FLAG_PROFILES)? {
        return Ok(());
    }
    let conn = vault.indexer().connection();
    let failed = |e: rusqlite::Error| VaultError::InvalidInput(e.to_string());
    // A grant on the old Person or Human types must not start showing the
    // owner's own card, which neither type covered.
    conn.execute(
        r#"INSERT OR IGNORE INTO access_exclusions (grant_id, object_id, at, by)
           SELECT grant_id, ?1, ?2, 'owner' FROM access_grants
           WHERE scope_kind = 'type' AND scope_id IN ('"person"', '"human"')"#,
        params![
            crate::profile::PROFILE_OBJECT_ID,
            chrono::Utc::now().timestamp_millis()
        ],
    )
    .map_err(failed)?;
    for (table, column, extra) in [
        ("objects", "object_type", ""),
        ("removal_history", "object_type", ""),
        ("access_grants", "scope_id", " AND scope_kind = 'type'"),
    ] {
        conn.execute(
            &format!(
                r#"UPDATE {table} SET {column} = '"profile"'
                   WHERE {column} IN ('"person"', '"human"', '{{"custom":"person"}}',
                       '{{"custom":"human"}}', '{{"custom":"contact"}}',
                       '{{"custom":"profile"}}'){extra}"#
            ),
            [],
        )
        .map_err(failed)?;
    }
    vault.link_owner_account()?;
    for space in vault.indexer().list_spaces()? {
        for member in vault.list_space_members(&space.space_id)? {
            if member.is_active() {
                vault.ensure_member_profile(
                    &space.space_id,
                    &member.display_name,
                    &member.audience_pubkey,
                )?;
            }
        }
    }
    mark_flag(vault, FLAG_PROFILES)
}

/// Migration 3903: drop emptied side tables once object data owns them.
pub fn drop_emptied_side_tables(vault: &VaultManager) -> Result<(), VaultError> {
    let conn = vault.indexer().connection();
    conn.execute_batch(
        r#"
        DROP TABLE IF EXISTS saved_views;
        DROP TABLE IF EXISTS object_saved_views;
        DROP TABLE IF EXISTS collection_filings;
        DROP TABLE IF EXISTS object_filings;
        DROP TABLE IF EXISTS bin_items;
        DROP TABLE IF EXISTS object_file_blobs;
        DROP TABLE IF EXISTS sprint39_file_migrate;
        DROP TABLE IF EXISTS sprint39_side_tables_pending_drop;
        "#,
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

fn flag_applied(vault: &VaultManager, flag: &str) -> Result<bool, VaultError> {
    let conn = vault.indexer().connection();
    let exists: Result<i64, _> = conn.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='sprint39_data_flags'",
        [],
        |row| row.get(0),
    );
    if exists.unwrap_or(0) == 0 {
        return Ok(false);
    }
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sprint39_data_flags WHERE flag = ?1",
            params![flag],
            |row| row.get(0),
        )
        .unwrap_or(0);
    Ok(count > 0)
}

fn mark_flag(vault: &VaultManager, flag: &str) -> Result<(), VaultError> {
    let conn = vault.indexer().connection();
    let now = chrono::Utc::now().timestamp_millis();
    // Table may already be dropped after 3903 on a re-open; ignore then.
    let _ = conn.execute(
        "CREATE TABLE IF NOT EXISTS sprint39_data_flags (
            flag TEXT PRIMARY KEY,
            applied_at INTEGER NOT NULL
        )",
        [],
    );
    let _ = conn.execute(
        "INSERT OR IGNORE INTO sprint39_data_flags (flag, applied_at) VALUES (?1, ?2)",
        params![flag, now],
    );
    Ok(())
}

fn table_exists(vault: &VaultManager, name: &str) -> bool {
    vault
        .indexer()
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
            params![name],
            |row| row.get::<_, i64>(0),
        )
        .unwrap_or(0)
        > 0
}

fn migrate_3901_side_tables_into_objects(vault: &VaultManager) -> Result<(), VaultError> {
    if flag_applied(vault, FLAG_3901)? {
        return Ok(());
    }

    if table_exists(vault, "saved_views") {
        let conn = vault.indexer().connection();
        let mut stmt = conn
            .prepare(
                "SELECT view_id, space_id, name, layout_mode, target_type, filters_json,
                        sorts_json, group_by, source_object_id FROM saved_views",
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let collected: Vec<_> = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        for (
            view_id,
            space_id,
            name,
            layout_mode,
            target_type,
            filters_json,
            sorts_json,
            group_by,
            source,
        ) in collected
        {
            let owner_id = source
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| view_id.clone());
            // Ensure owner exists; create a View object when missing.
            if vault.get_object(&owner_id)?.is_none() {
                let _ = vault.create_object_with_id(
                    &owner_id,
                    &space_id,
                    ObjectType::View,
                    &name,
                    None,
                );
            }
            let layout = ViewLayout::from_legacy_slug(&layout_mode);
            let mut def = ViewDef::new(&view_id, &name, layout);
            def.group_by = group_by;
            def.default_type_id = target_type;
            if let Ok(filters) =
                serde_json::from_str::<Vec<crate::types::FilterPredicate>>(&filters_json)
            {
                def.filter = crate::model::view::predicates_to_tree(&filters);
            }
            if let Ok(sorts) = serde_json::from_str::<Vec<crate::types::SortRule>>(&sorts_json) {
                def.sorts = sorts
                    .into_iter()
                    .map(|s| crate::model::view::SortRule {
                        property_key: s.property_key,
                        descending: matches!(s.order, crate::types::SortOrder::Desc),
                        empty_last: true,
                    })
                    .collect();
            }
            let _ = vault.save_view(&owner_id, &def);
            let _ = vault.indexer().connection().execute(
                "UPDATE saved_views SET source_object_id = ?1 WHERE view_id = ?2",
                params![owner_id, view_id],
            );
            let _ = ViewProperties {
                view_id,
                name,
                space_id,
                layout_mode: LegacyViewMode::from_slug(&layout_mode)
                    .unwrap_or(LegacyViewMode::Table),
                target_type: None,
                filters: Vec::new(),
                sorts: Vec::new(),
                group_by: None,
            };
        }
    }

    if table_exists(vault, "object_saved_views") {
        let conn = vault.indexer().connection();
        let mut stmt = conn
            .prepare("SELECT object_id, view_id FROM object_saved_views")
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let pairs: Vec<_> = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        for (object_id, view_id) in pairs {
            if vault.get_object(&object_id)?.is_none() {
                continue;
            }
            let mut views = vault.views_of(&object_id).unwrap_or_default();
            if !views.iter().any(|v| v.id == view_id) {
                views.push(ViewDef::new(&view_id, &view_id, ViewLayout::Grid));
            }
            for view in &views {
                let _ = vault.save_view(&object_id, view);
            }
            let _ = vault.set_typed_property(
                &object_id,
                VIEWS_PROP_MIRROR,
                PropertyValue::Text(serde_json::to_string(&views)?),
                true,
            );
        }
    }

    if table_exists(vault, "collection_filings") {
        let conn = vault.indexer().connection();
        let mut stmt = conn
            .prepare(
                "SELECT collection_id, object_id FROM collection_filings
                 ORDER BY collection_id, object_id",
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let mut by_collection: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for row in rows {
            let (collection_id, object_id) =
                row.map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            by_collection
                .entry(collection_id)
                .or_default()
                .push(object_id);
        }
        for (collection_id, members) in by_collection {
            if vault.get_object(&collection_id)?.is_none() {
                continue;
            }
            let _ = vault.set_typed_property(
                &collection_id,
                MEMBERS_KEY,
                PropertyValue::MultiSelect(members),
                true,
            );
        }
    }

    if table_exists(vault, "object_filings") {
        let conn = vault.indexer().connection();
        let mut stmt = conn
            .prepare("SELECT object_id, collection_id FROM object_filings")
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let mut by_collection: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for row in rows {
            let (object_id, collection_id) =
                row.map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            by_collection
                .entry(collection_id)
                .or_default()
                .push(object_id);
        }
        for (collection_id, mut members) in by_collection {
            if vault.get_object(&collection_id)?.is_none() {
                continue;
            }
            let mut existing = match vault.get_object(&collection_id)? {
                Some(doc) => match doc.public_properties.get(MEMBERS_KEY) {
                    Some(PropertyValue::MultiSelect(ids)) => ids.clone(),
                    _ => Vec::new(),
                },
                None => Vec::new(),
            };
            for id in members.drain(..) {
                if !existing.iter().any(|e| e == &id) {
                    existing.push(id);
                }
            }
            let _ = vault.set_typed_property(
                &collection_id,
                MEMBERS_KEY,
                PropertyValue::MultiSelect(existing),
                true,
            );
        }
    }

    if table_exists(vault, "bin_items") {
        let conn = vault.indexer().connection();
        let mut stmt = conn
            .prepare("SELECT object_id FROM bin_items")
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let ids: Vec<_> = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        for object_id in ids {
            if vault.get_object(&object_id)?.is_none() {
                continue;
            }
            let _ = vault.set_typed_property(
                &object_id,
                ARCHIVED_KEY,
                PropertyValue::Boolean(true),
                true,
            );
        }
    }

    mark_flag(vault, FLAG_3901)?;
    Ok(())
}

fn migrate_3902_file_blobs_to_cas(vault: &VaultManager) -> Result<(), VaultError> {
    if flag_applied(vault, FLAG_3902)? {
        return Ok(());
    }
    if !table_exists(vault, "object_file_blobs") {
        mark_flag(vault, FLAG_3902)?;
        return Ok(());
    }
    let conn = vault.indexer().connection();
    let mut stmt = conn
        .prepare("SELECT object_id, blob_key, bytes FROM object_file_blobs")
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Vec<u8>>(2)?,
            ))
        })
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let blobs: Vec<_> = rows
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    for (object_id, blob_key, bytes) in blobs {
        let cid = file_object::put_cas_bytes(vault.data_dir(), &bytes)?;
        if vault.get_object(&object_id)?.is_some() {
            let _ = vault.set_typed_property(
                &object_id,
                "cid",
                PropertyValue::CidAttachment(Blake3Hash::from_hex(cid.as_str())),
                true,
            );
            let _ = vault.set_typed_property(
                &object_id,
                "blob_key",
                PropertyValue::Text(blob_key.clone()),
                true,
            );
            let _ = vault.set_typed_property(
                &object_id,
                "size",
                PropertyValue::Number(bytes.len() as f64),
                true,
            );
        }
        let _ = vault.indexer().connection().execute(
            "DELETE FROM object_file_blobs WHERE object_id = ?1 AND blob_key = ?2",
            params![object_id, blob_key],
        );
    }
    mark_flag(vault, FLAG_3902)?;
    Ok(())
}
