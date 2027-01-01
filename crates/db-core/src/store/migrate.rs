//! Numbered vault schema migrations (`PRAGMA user_version`).
//!
//! Sprint N uses migration numbers `N01`..=`N99`.
//! Sprint 35: 3500..=3501. Sprint 38: 3801 (SQL) / 3802 (Rust). Sprint 39: 3901..=3903.
//! 5901: `relations` index renamed to `property_links`.
//! 6001: Agent Hub gate (key columns, `local_api_audit`).
//! 6101: access ledger (`access_grants`, `access_exclusions`, `access_log`), #218.

use rusqlite::Connection;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::vault::VaultError;

/// Highest migration number this build knows how to apply.
pub const LATEST_MIGRATION: i32 = 6101;
/// User-version after sprint 38 side tables are dropped (set by Rust migration; may lag 3903).
pub const SCHEMA_OBJECTS_USER_VERSION: i32 = 3802;

const MIGRATION_3500: &str = r#"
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

CREATE TABLE IF NOT EXISTS space_properties (
    space_id TEXT NOT NULL,
    property_key TEXT NOT NULL,
    property_json TEXT NOT NULL,
    PRIMARY KEY (space_id, property_key)
);

CREATE TABLE IF NOT EXISTS type_layouts (
    space_id TEXT NOT NULL,
    type_key TEXT NOT NULL,
    layout_json TEXT NOT NULL,
    PRIMARY KEY (space_id, type_key)
);

CREATE TABLE IF NOT EXISTS channel_preferences (
    space_id TEXT PRIMARY KEY,
    preferences_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS bin_items (
    object_id TEXT PRIMARY KEY,
    space_id TEXT NOT NULL,
    object_title TEXT NOT NULL,
    object_type TEXT NOT NULL,
    deleted_at INTEGER NOT NULL,
    deleted_by TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS removal_history (
    removal_id TEXT PRIMARY KEY,
    object_id TEXT NOT NULL,
    space_id TEXT NOT NULL,
    object_title TEXT NOT NULL,
    object_type TEXT NOT NULL,
    removed_at INTEGER NOT NULL,
    removed_by TEXT NOT NULL,
    permanent INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_objects_space_type
    ON objects(space_id, object_type);

CREATE INDEX IF NOT EXISTS idx_objects_status_json
    ON objects(space_id, json_extract(public_props_json, '$.status.value'));

CREATE INDEX IF NOT EXISTS idx_objects_title_json
    ON objects(space_id, json_extract(public_props_json, '$.title.value'));

CREATE INDEX IF NOT EXISTS idx_objects_access_json
    ON objects(space_id, json_extract(public_props_json, '$.access.value'));

CREATE INDEX IF NOT EXISTS idx_relations_target
    ON relations(target_id, space_id);

CREATE INDEX IF NOT EXISTS idx_share_grants_space
    ON share_grants(source_space, target_space, revoked);

CREATE INDEX IF NOT EXISTS idx_bin_items_space
    ON bin_items(space_id, deleted_at DESC);

CREATE INDEX IF NOT EXISTS idx_removal_history_space
    ON removal_history(space_id, removed_at DESC);

CREATE TABLE IF NOT EXISTS community_hubs (
    hub_id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    relay_url TEXT NOT NULL,
    joined_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS object_change_history (
    revision_id TEXT PRIMARY KEY,
    object_id TEXT NOT NULL,
    space_id TEXT NOT NULL,
    revision_index INTEGER NOT NULL,
    summary TEXT NOT NULL,
    snapshot_json TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_object_change_history_object
    ON object_change_history(object_id, revision_index ASC);

CREATE TABLE IF NOT EXISTS object_history_cursor (
    object_id TEXT PRIMARY KEY,
    revision_index INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS space_members (
    member_id TEXT PRIMARY KEY,
    space_id TEXT NOT NULL,
    display_name TEXT NOT NULL,
    audience_pubkey TEXT NOT NULL,
    capability TEXT NOT NULL,
    ucan_cid TEXT NOT NULL,
    ucan_token_json TEXT NOT NULL,
    left_at INTEGER
);

CREATE TABLE IF NOT EXISTS local_api_keys (
    key_id TEXT PRIMARY KEY,
    token TEXT NOT NULL,
    space_ids_json TEXT NOT NULL,
    access TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS space_chrome_state (
    space_id TEXT NOT NULL,
    state_key TEXT NOT NULL,
    state_value TEXT NOT NULL,
    PRIMARY KEY (space_id, state_key)
);

CREATE TABLE IF NOT EXISTS type_chrome_settings (
    space_id TEXT NOT NULL,
    type_key TEXT NOT NULL,
    settings_json TEXT NOT NULL,
    PRIMARY KEY (space_id, type_key)
);

CREATE TABLE IF NOT EXISTS object_layout_overrides (
    object_id TEXT PRIMARY KEY,
    layout TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS object_chrome_meta (
    object_id TEXT NOT NULL,
    meta_key TEXT NOT NULL,
    meta_value TEXT NOT NULL,
    PRIMARY KEY (object_id, meta_key)
);

CREATE TABLE IF NOT EXISTS object_revisions (
    revision_id TEXT PRIMARY KEY,
    object_id TEXT NOT NULL,
    seq INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    title TEXT NOT NULL,
    properties_json TEXT NOT NULL,
    body_bytes BLOB NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_object_revisions_object
    ON object_revisions(object_id, seq ASC);

CREATE TABLE IF NOT EXISTS object_snapshot_events (
    event_id TEXT PRIMARY KEY,
    object_id TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    space_id TEXT NOT NULL,
    ucan_cid TEXT NOT NULL,
    kind TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_object_snapshot_events
    ON object_snapshot_events(object_id, created_at ASC);

CREATE TABLE IF NOT EXISTS object_covers (
    object_id TEXT PRIMARY KEY,
    source TEXT NOT NULL,
    focal_x REAL NOT NULL,
    focal_y REAL NOT NULL
);

CREATE TABLE IF NOT EXISTS object_filings (
    object_id TEXT NOT NULL,
    collection_id TEXT NOT NULL,
    PRIMARY KEY (object_id, collection_id)
);

CREATE TABLE IF NOT EXISTS object_collection_props (
    object_id TEXT NOT NULL,
    collection_id TEXT NOT NULL,
    prop_key TEXT NOT NULL,
    prop_value TEXT NOT NULL,
    PRIMARY KEY (object_id, collection_id, prop_key)
);

CREATE TABLE IF NOT EXISTS object_file_blobs (
    object_id TEXT NOT NULL,
    blob_key TEXT NOT NULL,
    bytes BLOB NOT NULL,
    PRIMARY KEY (object_id, blob_key)
);

CREATE TABLE IF NOT EXISTS object_saved_views (
    object_id TEXT NOT NULL,
    view_id TEXT NOT NULL,
    PRIMARY KEY (object_id, view_id)
);

CREATE TABLE IF NOT EXISTS object_create_gates (
    object_id TEXT PRIMARY KEY,
    space_id TEXT NOT NULL,
    step TEXT NOT NULL,
    editor_focused INTEGER NOT NULL,
    type_key TEXT NOT NULL,
    template_id TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS collection_filings (
    space_id TEXT NOT NULL,
    collection_id TEXT NOT NULL,
    object_id TEXT NOT NULL,
    values_json TEXT NOT NULL,
    PRIMARY KEY (collection_id, object_id)
);

CREATE INDEX IF NOT EXISTS idx_collection_filings_object
    ON collection_filings(object_id);

CREATE TABLE IF NOT EXISTS property_library (
    space_id TEXT NOT NULL,
    property_key TEXT NOT NULL,
    meta_json TEXT NOT NULL,
    PRIMARY KEY (space_id, property_key)
);

CREATE TABLE IF NOT EXISTS type_installs (
    space_id TEXT NOT NULL,
    type_key TEXT NOT NULL,
    hidden INTEGER NOT NULL DEFAULT 0,
    default_template_id TEXT,
    PRIMARY KEY (space_id, type_key)
);

CREATE TABLE IF NOT EXISTS schema_migrations (
    id TEXT PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS saved_views (
    view_id TEXT PRIMARY KEY,
    space_id TEXT NOT NULL,
    name TEXT NOT NULL,
    layout_mode TEXT NOT NULL,
    target_type TEXT,
    filters_json TEXT NOT NULL DEFAULT '[]',
    sorts_json TEXT NOT NULL DEFAULT '[]',
    group_by TEXT,
    source_object_id TEXT
);

CREATE INDEX IF NOT EXISTS idx_saved_views_space
    ON saved_views(space_id, layout_mode);
"#;

const MIGRATION_3501: &str = r#"
CREATE TABLE IF NOT EXISTS changes (
  hash BLOB PRIMARY KEY,
  space_id TEXT NOT NULL,
  object_id TEXT NOT NULL,
  deps BLOB NOT NULL,
  actor TEXT NOT NULL,
  created_at_ms INTEGER NOT NULL,
  payload BLOB NOT NULL,
  signature BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS changes_by_object ON changes(object_id);
CREATE TABLE IF NOT EXISTS object_heads (
  object_id TEXT NOT NULL,
  hash BLOB NOT NULL,
  PRIMARY KEY(object_id, hash)
);
CREATE TABLE IF NOT EXISTS snapshots (
  object_id TEXT PRIMARY KEY,
  heads BLOB NOT NULL,
  doc BLOB NOT NULL
);
CREATE TABLE IF NOT EXISTS quarantine (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL,
  object_id TEXT,
  payload BLOB,
  reason TEXT NOT NULL,
  quarantined_at_ms INTEGER NOT NULL
);
"#;

const MIGRATION_3801: &str = r#"
CREATE TABLE IF NOT EXISTS last_opened_dates (
  object_id TEXT PRIMARY KEY,
  opened_at_ms INTEGER NOT NULL
);
"#;

const MIGRATION_3901: &str = r#"
CREATE TABLE IF NOT EXISTS object_links (
    source_id TEXT NOT NULL,
    target_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    PRIMARY KEY (source_id, target_id, kind)
);
CREATE INDEX IF NOT EXISTS idx_object_links_target ON object_links(target_id);
CREATE TABLE IF NOT EXISTS sprint39_data_flags (
    flag TEXT PRIMARY KEY,
    applied_at INTEGER NOT NULL
);
"#;

const MIGRATION_3902: &str = r#"
-- File bytes move to CAS in Rust (see model::migrate39); schema marker only.
CREATE TABLE IF NOT EXISTS sprint39_file_migrate (
    done INTEGER NOT NULL DEFAULT 0
);
"#;

// Schema version bump only. Side-table drops run in Rust after data migration
// (`model::migrate39::drop_emptied_side_tables`) so rows can move first.
const MIGRATION_3903: &str = r#"
CREATE TABLE IF NOT EXISTS sprint39_side_tables_pending_drop (
    ready INTEGER NOT NULL DEFAULT 1
);
"#;

/// Sprint 42: seal change payloads at rest. The data rewrite runs in Rust
/// (`VaultManager::run_seal_migration_4201`) after space keys are loaded.
const MIGRATION_4201: &str = r#"
CREATE TABLE IF NOT EXISTS sprint42_seal_pending (
    ready INTEGER NOT NULL DEFAULT 1
);
"#;

/// Sprint 54: persistent full-text index over titles and block body text.
const MIGRATION_5401: &str = r#"
CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(
    object_id UNINDEXED,
    space_id UNINDEXED,
    title,
    body_text,
    tokenize = 'unicode61'
);
"#;

/// Relations are properties now: the object-property link index `relations`
/// becomes `property_links`. Rows are copied across before the old table goes, so existing links keep
/// working. Migration 3500 above still says `relations` because it is the
/// historical first step every vault replays.
const MIGRATION_5901: &str = r#"
CREATE TABLE IF NOT EXISTS property_links (
    source_id TEXT NOT NULL,
    property_key TEXT NOT NULL,
    target_id TEXT NOT NULL,
    space_id TEXT NOT NULL,
    PRIMARY KEY (source_id, property_key, target_id)
);
CREATE TABLE IF NOT EXISTS relations (
    source_id TEXT NOT NULL,
    property_key TEXT NOT NULL,
    target_id TEXT NOT NULL,
    space_id TEXT NOT NULL,
    PRIMARY KEY (source_id, property_key, target_id)
);
INSERT OR IGNORE INTO property_links (source_id, property_key, target_id, space_id)
    SELECT source_id, property_key, target_id, space_id FROM relations;
DROP INDEX IF EXISTS idx_relations_target;
DROP TABLE relations;
CREATE INDEX IF NOT EXISTS idx_property_links_target
    ON property_links(target_id, space_id);
"#;

/// Agent Hub gate (CNTRL-F-013): each local API key carries the agent name it
/// was paired for, its tier, named scopes and allowed types
/// (`SHL.SET.230.203.DSK`), and every call is written to an audit log.
/// The key columns are added by [`ensure_local_api_key_columns`] so a re-run
/// (older `user_version` over a newer table) stays safe.
const MIGRATION_6001: &str = r#"
CREATE TABLE IF NOT EXISTS local_api_audit (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    key_id TEXT NOT NULL,
    label TEXT,
    action TEXT NOT NULL,
    target TEXT,
    outcome TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_local_api_audit_key ON local_api_audit(key_id, at);
"#;

/// Access ledger (#218, `ENG.VLT.420.201.COR`). Side tables: a projection rebuild
/// clears only `objects`, so these survive it. `access_log` is append-only: triggers
/// refuse any UPDATE or DELETE (`ENG.VLT.420.403.COR`).
const MIGRATION_6101: &str = r#"
CREATE TABLE IF NOT EXISTS access_grants (
    grant_id TEXT PRIMARY KEY,
    grantee_key TEXT NOT NULL,
    kind TEXT NOT NULL,
    label TEXT NOT NULL,
    tier TEXT,
    scope_kind TEXT NOT NULL,
    scope_id TEXT NOT NULL,
    space_id TEXT NOT NULL DEFAULT '',
    access TEXT NOT NULL,
    include_private INTEGER NOT NULL DEFAULT 0,
    source TEXT UNIQUE,
    created_at INTEGER NOT NULL,
    created_by TEXT NOT NULL,
    revoked_at INTEGER,
    revoked_by TEXT,
    ucan_cid TEXT,
    last_used_at INTEGER,
    use_count INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_access_grants_grantee ON access_grants(grantee_key);
CREATE INDEX IF NOT EXISTS idx_access_grants_space ON access_grants(space_id);
CREATE INDEX IF NOT EXISTS idx_access_grants_scope ON access_grants(scope_kind, scope_id);

CREATE TABLE IF NOT EXISTS access_exclusions (
    grant_id TEXT NOT NULL,
    object_id TEXT NOT NULL,
    at INTEGER NOT NULL,
    by TEXT NOT NULL,
    PRIMARY KEY (grant_id, object_id)
);

CREATE TABLE IF NOT EXISTS access_log (
    event_id TEXT PRIMARY KEY,
    at INTEGER NOT NULL,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    grant_id TEXT,
    grantee_key TEXT,
    object_id TEXT,
    detail_json TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_access_log_at ON access_log(at);
CREATE TRIGGER IF NOT EXISTS access_log_append_only_u BEFORE UPDATE ON access_log
BEGIN SELECT RAISE(ABORT, 'access_log is append-only'); END;
CREATE TRIGGER IF NOT EXISTS access_log_append_only_d BEFORE DELETE ON access_log
BEGIN SELECT RAISE(ABORT, 'access_log is append-only'); END;
"#;

/// Ordered `(number, sql)` pairs. Each runs in its own transaction and then
/// bumps `PRAGMA user_version`.
pub fn migrations() -> &'static [(i32, &'static str)] {
    &[
        (3500, MIGRATION_3500),
        (3501, MIGRATION_3501),
        (3801, MIGRATION_3801),
        (3901, MIGRATION_3901),
        (3902, MIGRATION_3902),
        (3903, MIGRATION_3903),
        (4201, MIGRATION_4201),
        (5401, MIGRATION_5401),
        (5901, MIGRATION_5901),
        (6001, MIGRATION_6001),
        (6101, MIGRATION_6101),
    ]
}

/// Adds the Agent Hub gate columns to `local_api_keys` when missing.
fn ensure_local_api_key_columns(conn: &Connection) -> Result<(), VaultError> {
    let err = |e: rusqlite::Error| VaultError::InvalidInput(e.to_string());
    let mut stmt = conn
        .prepare("SELECT name FROM pragma_table_info('local_api_keys')")
        .map_err(err)?;
    let have: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    for col in ["label", "tier", "scopes_json", "types_json"] {
        if !have.iter().any(|c| c == col) {
            conn.execute_batch(&format!(
                "ALTER TABLE local_api_keys ADD COLUMN {col} TEXT;"
            ))
            .map_err(err)?;
        }
    }
    Ok(())
}

/// Sets `PRAGMA user_version` after a Rust data migration finishes (e.g. 3802).
pub fn set_user_version_public(conn: &Connection, version: i32) -> Result<(), VaultError> {
    set_user_version(conn, version)
}

pub fn user_version(conn: &Connection) -> Result<i32, VaultError> {
    let v: i32 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(v)
}

fn set_user_version(conn: &Connection, version: i32) -> Result<(), VaultError> {
    conn.execute_batch(&format!("PRAGMA user_version = {version}"))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

/// Stable per-vault tag so parallel opens (e.g. tempdirs under `/tmp`) do not share
/// backup directory names or prune each other's copies.
pub(crate) fn migration_backup_vault_tag(vault_dir: &Path) -> String {
    let mut hasher = DefaultHasher::new();
    vault_dir
        .canonicalize()
        .unwrap_or_else(|_| vault_dir.to_path_buf())
        .hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// Copies the vault directory to a sibling
/// `central-pre-migration-<vault-tag>-<ver>-<ms>/` and retains only the newest two
/// backups for that vault.
pub fn backup_vault_before_migration(
    vault_dir: &Path,
    current_version: i32,
) -> Result<std::path::PathBuf, VaultError> {
    let parent = vault_dir.parent().ok_or_else(|| {
        VaultError::InvalidInput("vault directory has no parent for migration backup".into())
    })?;
    let tag = migration_backup_vault_tag(vault_dir);
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dest = parent.join(format!(
        "central-pre-migration-{tag}-{current_version}-{ms}"
    ));
    copy_dir_recursive(vault_dir, &dest)?;
    prune_old_backups(parent, &tag, 2)?;
    Ok(dest)
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> Result<(), VaultError> {
    fs::create_dir_all(dest)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dest.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &to)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

fn prune_old_backups(parent: &Path, vault_tag: &str, keep: usize) -> Result<(), VaultError> {
    let prefix = format!("central-pre-migration-{vault_tag}-");
    let mut backups = Vec::new();
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(&prefix) && entry.path().is_dir() {
            let meta = entry.metadata()?;
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            backups.push((modified, entry.path()));
        }
    }
    backups.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    for (_, path) in backups.into_iter().skip(keep) {
        let _ = fs::remove_dir_all(path);
    }
    Ok(())
}

/// Applies pending migrations. When `vault_dir` is set and at least one
/// migration is pending, copies the vault first.
pub fn run_migrations(conn: &Connection, vault_dir: Option<&Path>) -> Result<(), VaultError> {
    let current = user_version(conn)?;
    if current > LATEST_MIGRATION {
        return Err(VaultError::InvalidInput(
            "This vault was written by a newer Central".into(),
        ));
    }

    let pending: Vec<(i32, &str)> = migrations()
        .iter()
        .copied()
        .filter(|(n, _)| *n > current)
        .collect();
    if pending.is_empty() {
        return Ok(());
    }

    if let Some(dir) = vault_dir {
        // A vault that is being made has nothing to back up yet.
        if dir.exists() && !crate::vault_creation::is_unfinished_vault(dir) {
            backup_vault_before_migration(dir, current)?;
        }
    }

    for (number, sql) in pending {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        if number == 6001 {
            ensure_local_api_key_columns(&tx)?;
        }
        tx.execute_batch(sql)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        tx.execute_batch(&format!("PRAGMA user_version = {number}"))
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        tx.commit()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        // Ensure pragma persisted even if nested; set again outside.
        set_user_version(conn, number)?;
    }
    Ok(())
}
