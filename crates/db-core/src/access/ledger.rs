//! Ledger store, reconcile from the existing tables, the check and the switches.

use rusqlite::{params, OptionalExtension, Row};

use super::{
    AccessDecision, AccessEvent, AccessGrant, AccessLogFilter, GrantAccess, GrantScope, Grantee,
    GranteeKind, PrivateRule, SharedWithEntry, Tier,
};
use crate::types::{ObjectType, QueryCapability};
use crate::vault::{VaultError, VaultManager};

pub(crate) const GRANT_COLUMNS: &str = "g.grant_id, g.grantee_key, g.kind, g.label, g.tier,
    g.scope_kind, g.scope_id, g.space_id, g.access, g.include_private, g.source,
    g.created_at, g.revoked_at, g.ucan_cid, g.last_used_at, g.use_count";

/// SQL that is true when grant `g` covers object `o` (scope match, no exclusion).
pub(crate) const COVERS_SQL: &str = "g.revoked_at IS NULL AND (
        (g.scope_kind = 'space' AND g.scope_id = o.space_id)
        OR (g.scope_kind = 'type' AND g.scope_id = o.object_type
            AND (g.space_id = '' OR g.space_id = o.space_id))
        OR (g.scope_kind = 'object' AND g.scope_id = o.id))
    AND NOT EXISTS (SELECT 1 FROM access_exclusions e
                    WHERE e.grant_id = g.grant_id AND e.object_id = o.id)";

fn sql<T>(r: rusqlite::Result<T>) -> Result<T, VaultError> {
    r.map_err(|e| VaultError::InvalidInput(e.to_string()))
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub(crate) fn type_scope_id(type_key: &str) -> String {
    let ty = ObjectType::from_canonical_name(type_key)
        .unwrap_or_else(|| ObjectType::Custom(type_key.to_string()));
    serde_json::to_string(&ty).unwrap_or_default()
}

fn type_key_from_scope_id(scope_id: &str) -> String {
    serde_json::from_str::<ObjectType>(scope_id)
        .map(|t| t.canonical_name().to_string())
        .unwrap_or_else(|_| scope_id.to_string())
}

pub(crate) fn grant_from_row(row: &Row<'_>) -> rusqlite::Result<AccessGrant> {
    let kind: String = row.get(2)?;
    let tier: Option<String> = row.get(4)?;
    let scope_kind: String = row.get(5)?;
    let scope_id: String = row.get(6)?;
    let space_id: String = row.get(7)?;
    let access: String = row.get(8)?;
    let scope = match scope_kind.as_str() {
        "space" => GrantScope::Space { space_id: scope_id },
        "type" => GrantScope::Type {
            space_id: (!space_id.is_empty()).then_some(space_id),
            type_key: type_key_from_scope_id(&scope_id),
        },
        _ => GrantScope::Object {
            space_id,
            object_id: scope_id,
        },
    };
    Ok(AccessGrant {
        grant_id: row.get(0)?,
        grantee: Grantee {
            key: row.get(1)?,
            kind: GranteeKind::parse(&kind).unwrap_or(GranteeKind::Ai),
            label: row.get(3)?,
            tier: tier.as_deref().and_then(Tier::parse),
        },
        scope,
        access: GrantAccess::parse(&access).unwrap_or(GrantAccess::Read),
        include_private: row.get::<_, i64>(9)? != 0,
        source: row.get(10)?,
        created_at: row.get(11)?,
        revoked_at: row.get(12)?,
        ucan_cid: row.get(13)?,
        last_used_at: row.get(14)?,
        use_count: row.get(15)?,
    })
}

/// Fills the ledger from today's share grants, members, API keys, published pages
/// and public Spaces, and keeps it in step with them. Idempotent: a row is keyed
/// by its `source`, so a row the owner switched off is never brought back.
const RECONCILE_SQL: &str = r#"
INSERT OR IGNORE INTO access_grants (grant_id, grantee_key, kind, label, tier, scope_kind,
    scope_id, space_id, access, include_private, source, created_at, created_by,
    revoked_at, revoked_by, ucan_cid)
SELECT 'ag-share-' || s.grant_id, 'space:' || s.target_space, 'space',
       COALESCE((SELECT name FROM spaces WHERE space_id = s.target_space), s.target_space),
       NULL, 'object', s.object_id, s.source_space, 'read', 0, 'share_grant:' || s.grant_id,
       s.created_at, 'owner',
       CASE WHEN s.revoked = 1 THEN COALESCE(s.revoked_at, s.created_at) END,
       CASE WHEN s.revoked = 1 THEN 'owner' END, s.ucan_token_cid
FROM share_grants s;

UPDATE access_grants SET revoked_at = (SELECT COALESCE(s.revoked_at, s.created_at)
        FROM share_grants s WHERE 'share_grant:' || s.grant_id = access_grants.source),
    revoked_by = 'owner'
WHERE revoked_at IS NULL AND source LIKE 'share_grant:%'
  AND EXISTS (SELECT 1 FROM share_grants s
              WHERE 'share_grant:' || s.grant_id = access_grants.source AND s.revoked = 1);

INSERT OR IGNORE INTO access_grants (grant_id, grantee_key, kind, label, tier, scope_kind,
    scope_id, space_id, access, include_private, source, created_at, created_by, ucan_cid)
SELECT 'ag-member-' || m.member_id, 'member:' || m.audience_pubkey, 'person', m.display_name,
       NULL, 'space', m.space_id, m.space_id,
       CASE m.capability WHEN 'read' THEN 'read' ELSE 'read_write' END, 0,
       'member:' || m.member_id, CAST(strftime('%s','now') AS INTEGER) * 1000, 'owner', m.ucan_cid
FROM temp.access_members m
WHERE m.active = 1;

UPDATE access_grants SET revoked_at = CAST(strftime('%s','now') AS INTEGER) * 1000,
    revoked_by = 'owner'
WHERE revoked_at IS NULL AND source LIKE 'member:%'
  AND NOT EXISTS (SELECT 1 FROM temp.access_members m
                  WHERE 'member:' || m.member_id = access_grants.source AND m.active = 1);

INSERT OR IGNORE INTO access_grants (grant_id, grantee_key, kind, label, tier, scope_kind,
    scope_id, space_id, access, include_private, source, created_at, created_by)
SELECT 'ag-key-' || k.key_id || '-' || k.space_id, 'key:' || k.key_id, 'ai', k.label, k.tier,
       'space', k.space_id, k.space_id, k.access, k.include_private,
       'key:' || k.key_id || ':' || k.space_id, k.created_at, 'owner'
FROM temp.access_keys k;

UPDATE access_grants SET
    label = (SELECT k.label FROM temp.access_keys k
             WHERE 'key:' || k.key_id || ':' || k.space_id = access_grants.source),
    tier = (SELECT k.tier FROM temp.access_keys k
            WHERE 'key:' || k.key_id || ':' || k.space_id = access_grants.source),
    access = (SELECT k.access FROM temp.access_keys k
              WHERE 'key:' || k.key_id || ':' || k.space_id = access_grants.source),
    include_private = (SELECT k.include_private FROM temp.access_keys k
                       WHERE 'key:' || k.key_id || ':' || k.space_id = access_grants.source)
WHERE source LIKE 'key:%' AND EXISTS (SELECT 1 FROM temp.access_keys k
        WHERE 'key:' || k.key_id || ':' || k.space_id = access_grants.source);

UPDATE access_grants SET revoked_at = CAST(strftime('%s','now') AS INTEGER) * 1000,
    revoked_by = 'owner'
WHERE revoked_at IS NULL AND source LIKE 'key:%'
  AND NOT EXISTS (SELECT 1 FROM temp.access_keys k
                  WHERE 'key:' || k.key_id || ':' || k.space_id = access_grants.source);

INSERT OR IGNORE INTO access_grants (grant_id, grantee_key, kind, label, tier, scope_kind,
    scope_id, space_id, access, include_private, source, created_at, created_by,
    revoked_at, revoked_by, ucan_cid)
SELECT 'ag-pub-' || p.event_id, 'public:page:' || p.object_id, 'public',
       COALESCE((SELECT json_extract(o.public_props_json, '$.title.value') FROM objects o
                 WHERE o.id = p.object_id), 'Published page'),
       'public-remote', 'object', p.object_id, p.space_id, 'read', 0, 'publish:' || p.event_id,
       p.created_at, 'owner',
       (SELECT MIN(d.created_at) FROM object_snapshot_events d WHERE d.object_id = p.object_id
           AND d.kind = 'down' AND d.created_at >= p.created_at),
       CASE WHEN EXISTS (SELECT 1 FROM object_snapshot_events d WHERE d.object_id = p.object_id
           AND d.kind = 'down' AND d.created_at >= p.created_at) THEN 'owner' END,
       p.ucan_cid
FROM object_snapshot_events p WHERE p.kind = 'publish';

UPDATE access_grants SET revoked_at = (SELECT MIN(d.created_at) FROM object_snapshot_events d
        WHERE d.object_id = access_grants.scope_id AND d.kind = 'down'
          AND d.created_at >= access_grants.created_at),
    revoked_by = 'owner'
WHERE revoked_at IS NULL AND source LIKE 'publish:%'
  AND EXISTS (SELECT 1 FROM object_snapshot_events d
              WHERE d.object_id = access_grants.scope_id AND d.kind = 'down'
                AND d.created_at >= access_grants.created_at);

INSERT OR IGNORE INTO access_grants (grant_id, grantee_key, kind, label, tier, scope_kind,
    scope_id, space_id, access, include_private, source, created_at, created_by)
SELECT 'ag-pubspace-' || s.space_id, 'public:space:' || s.space_id, 'public', s.name,
       'public-remote', 'space', s.space_id, s.space_id, 'read', 0,
       'public_space:' || s.space_id, CAST(strftime('%s','now') AS INTEGER) * 1000, 'owner'
FROM spaces s WHERE s.visibility = '"public"';

UPDATE access_grants SET revoked_at = CAST(strftime('%s','now') AS INTEGER) * 1000,
    revoked_by = 'owner'
WHERE revoked_at IS NULL AND source LIKE 'public_space:%'
  AND NOT EXISTS (SELECT 1 FROM spaces s WHERE 'public_space:' || s.space_id = access_grants.source
                  AND s.visibility = '"public"');

UPDATE access_grants SET revoked_at = NULL, revoked_by = NULL
WHERE revoked_at IS NOT NULL AND revoked_by = 'owner' AND source LIKE 'public_space:%'
  AND EXISTS (SELECT 1 FROM spaces s WHERE 'public_space:' || s.space_id = access_grants.source
              AND s.visibility = '"public"');

INSERT OR IGNORE INTO access_log (event_id, at, actor, action, grant_id, grantee_key,
    object_id, detail_json)
SELECT 'grant:' || grant_id, created_at, created_by, 'grant', grant_id, grantee_key,
       CASE scope_kind WHEN 'object' THEN scope_id END, '{"source":"' || COALESCE(source, '') || '"}'
FROM access_grants;

INSERT OR IGNORE INTO access_log (event_id, at, actor, action, grant_id, grantee_key,
    object_id, detail_json)
SELECT 'revoke:' || grant_id || ':' || revoked_at, revoked_at, COALESCE(revoked_by, 'owner'),
       'revoke', grant_id, grantee_key, CASE scope_kind WHEN 'object' THEN scope_id END, '{}'
FROM access_grants WHERE revoked_at IS NOT NULL;
"#;

impl VaultManager {
    fn access_conn(&self) -> &rusqlite::Connection {
        self.indexer().connection()
    }

    /// Brings the ledger in step with share grants, members, API keys, published
    /// pages and public Spaces. Runs at open and after each of their writers.
    pub fn reconcile_access_ledger(&self) -> Result<(), VaultError> {
        // Members live as Member objects, not a table, so stage them for the SQL pass.
        let conn = self.access_conn();
        sql(conn.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS access_members (member_id TEXT PRIMARY KEY,
                space_id TEXT, display_name TEXT, audience_pubkey TEXT, capability TEXT,
                ucan_cid TEXT, active INTEGER);
             DELETE FROM temp.access_members;",
        ))?;
        for space in self.list_spaces()? {
            for m in self.list_space_members(&space.space_id)? {
                sql(conn.execute(
                    "INSERT OR REPLACE INTO temp.access_members VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    params![
                        m.member_id,
                        m.space_id,
                        m.display_name,
                        m.audience_pubkey,
                        m.capability.as_str(),
                        m.ucan_cid,
                        m.is_active() as i64,
                    ],
                ))?;
            }
        }
        // API keys: tier, label and private read follow the key's own grant (#139).
        sql(conn.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS access_keys (key_id TEXT, space_id TEXT,
                label TEXT, tier TEXT, access TEXT, include_private INTEGER,
                created_at INTEGER, PRIMARY KEY (key_id, space_id));
             DELETE FROM temp.access_keys;",
        ))?;
        for key in self.list_local_api_keys()? {
            let tier = key.tier.unwrap_or(Tier::PublicRemote);
            let label = key
                .label
                .clone()
                .filter(|l| !l.trim().is_empty())
                .unwrap_or_else(|| format!("API key {}", key.display_prefix()));
            let write = key.has_scope(crate::types::SCOPE_OBJECTS_WRITE)
                || key.has_scope(crate::types::SCOPE_TASKS_WRITE);
            let private = key.has_scope(crate::types::SCOPE_PRIVATE_READ)
                && PrivateRule::for_grantee(GranteeKind::Ai, Some(tier)) != PrivateRule::Never;
            for space_id in &key.space_ids {
                sql(conn.execute(
                    "INSERT OR REPLACE INTO temp.access_keys VALUES (?1,?2,?3,?4,?5,?6,?7)",
                    params![
                        key.key_id,
                        space_id,
                        label,
                        tier.as_str(),
                        if write { "read_write" } else { "read" },
                        i64::from(private),
                        key.created_at,
                    ],
                ))?;
            }
        }
        sql(conn.execute_batch(RECONCILE_SQL))
    }

    fn log_access(
        &self,
        actor: &str,
        action: &str,
        grant_id: Option<&str>,
        grantee_key: Option<&str>,
        object_id: Option<&str>,
        detail: serde_json::Value,
    ) -> Result<(), VaultError> {
        sql(self.access_conn().execute(
            "INSERT INTO access_log (event_id, at, actor, action, grant_id, grantee_key,
                object_id, detail_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                format!("ev-{}", uuid::Uuid::new_v4()),
                now_ms(),
                actor,
                action,
                grant_id,
                grantee_key,
                object_id,
                detail.to_string(),
            ],
        ))?;
        Ok(())
    }

    /// Adds a direct grant (plugins, AI providers, connectors). Owner action.
    pub fn grant_access(
        &self,
        grantee: &Grantee,
        scope: &GrantScope,
        access: GrantAccess,
    ) -> Result<AccessGrant, VaultError> {
        self.grant_access_with_source(grantee, scope, access, None)
    }

    /// Like [`Self::grant_access`], with an optional provenance label (`plugin:…/grantee:…`, etc.).
    pub fn grant_access_with_source(
        &self,
        grantee: &Grantee,
        scope: &GrantScope,
        access: GrantAccess,
        source: Option<&str>,
    ) -> Result<AccessGrant, VaultError> {
        if grantee.key.trim().is_empty() {
            return Err(VaultError::InvalidInput("a grantee needs a key".into()));
        }
        let (scope_kind, scope_id, space_id) = match scope {
            GrantScope::Space { space_id } => ("space", space_id.clone(), space_id.clone()),
            GrantScope::Type { space_id, type_key } => (
                "type",
                type_scope_id(type_key),
                space_id.clone().unwrap_or_default(),
            ),
            GrantScope::Object {
                space_id,
                object_id,
            } => ("object", object_id.clone(), space_id.clone()),
        };
        let include_private = PrivateRule::for_grantee(grantee.kind, grantee.tier)
            == PrivateRule::Always
            || self.grantee_private_on(&grantee.key)?;
        let grant_id = format!("ag-{}", uuid::Uuid::new_v4());
        let at = now_ms();
        sql(self.access_conn().execute(
            "INSERT INTO access_grants (grant_id, grantee_key, kind, label, tier, scope_kind,
                scope_id, space_id, access, include_private, source, created_at, created_by)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, 'owner')",
            params![
                grant_id,
                grantee.key,
                grantee.kind.as_str(),
                grantee.label,
                grantee.tier.map(Tier::as_str),
                scope_kind,
                scope_id,
                space_id,
                access.as_str(),
                i64::from(include_private),
                source,
                at,
            ],
        ))?;
        self.log_access(
            "owner",
            "grant",
            Some(&grant_id),
            Some(&grantee.key),
            (scope_kind == "object").then_some(scope_id.as_str()),
            serde_json::json!({ "access": access.as_str() }),
        )?;
        self.access_grant(&grant_id)?
            .ok_or_else(|| VaultError::InvalidInput("grant not stored".into()))
    }

    fn grantee_private_on(&self, grantee_key: &str) -> Result<bool, VaultError> {
        let on: Option<i64> = sql(self.access_conn().query_row(
            "SELECT MAX(include_private) FROM access_grants WHERE grantee_key = ?1",
            params![grantee_key],
            |r| r.get(0),
        ))?;
        Ok(on.unwrap_or(0) != 0)
    }

    pub fn access_grant(&self, grant_id: &str) -> Result<Option<AccessGrant>, VaultError> {
        sql(self
            .access_conn()
            .query_row(
                &format!("SELECT {GRANT_COLUMNS} FROM access_grants g WHERE g.grant_id = ?1"),
                params![grant_id],
                grant_from_row,
            )
            .optional())
    }

    /// Every ledger row, optionally for one grantee (owner use).
    pub fn list_access_grants(
        &self,
        grantee_key: Option<&str>,
    ) -> Result<Vec<AccessGrant>, VaultError> {
        let conn = self.access_conn();
        let mut stmt = sql(conn.prepare(&format!(
            "SELECT {GRANT_COLUMNS} FROM access_grants g
             WHERE (?1 IS NULL OR g.grantee_key = ?1) ORDER BY g.created_at"
        )))?;
        let rows = sql(stmt.query_map(params![grantee_key], grant_from_row))?;
        sql(rows.collect())
    }

    /// Switch off a whole grant. A Space share also revokes its share grant (and so
    /// its UCAN CID), a published page is taken down, a member leaves the Space and a
    /// public Space goes private. Takes effect on the next call (no cache).
    pub fn revoke_access_grant(&self, grant_id: &str) -> Result<bool, VaultError> {
        let Some(grant) = self.access_grant(grant_id)? else {
            return Ok(false);
        };
        if !grant.is_active() {
            return Ok(false);
        }
        let source = grant.source.clone().unwrap_or_default();
        if let Some(share_id) = source.strip_prefix("share_grant:") {
            self.indexer().revoke_share_grant(share_id, now_ms())?;
        } else if let Some(member_id) = source.strip_prefix("member:") {
            self.leave_space_member(member_id)?;
        } else if source.starts_with("publish:") {
            if let GrantScope::Object {
                space_id,
                object_id,
            } = &grant.scope
            {
                self.take_down_published(space_id, object_id)?;
            }
        } else if let Some(space_id) = source.strip_prefix("public_space:") {
            if let Some(mut space) = self
                .indexer()
                .list_spaces()?
                .into_iter()
                .find(|s| s.space_id == space_id)
            {
                space.visibility = crate::types::Visibility::Private;
                self.indexer().upsert_space(&space)?;
            }
        }
        let at = now_ms();
        sql(self.access_conn().execute(
            "UPDATE access_grants SET revoked_at = ?2, revoked_by = 'owner'
             WHERE grant_id = ?1 AND revoked_at IS NULL",
            params![grant_id, at],
        ))?;
        self.reconcile_access_ledger()?;
        Ok(true)
    }

    /// Switch off everything a grantee holds.
    pub fn revoke_grantee(&self, grantee_key: &str) -> Result<usize, VaultError> {
        let mut n = 0;
        for grant in self.list_access_grants(Some(grantee_key))? {
            if grant.is_active() && self.revoke_access_grant(&grant.grant_id)? {
                n += 1;
            }
        }
        Ok(n)
    }

    /// Switch a grant back on. A revoked UCAN grant (Space share, member) or a
    /// taken-down page can't be revived: share or publish again instead.
    pub fn restore_access_grant(&self, grant_id: &str) -> Result<bool, VaultError> {
        let Some(grant) = self.access_grant(grant_id)? else {
            return Ok(false);
        };
        if grant.is_active() {
            return Ok(false);
        }
        let source = grant.source.clone().unwrap_or_default();
        if matches!(grant.grantee.kind, GranteeKind::Person | GranteeKind::Space)
            || source.starts_with("publish:")
            || source.starts_with("public_space:")
        {
            return Err(VaultError::InvalidInput(
                "This can't be switched back on. Share it again instead.".into(),
            ));
        }
        if source.starts_with("key:")
            && !sql(self.access_conn().query_row(
                "SELECT EXISTS (SELECT 1 FROM local_api_keys k, json_each(k.space_ids_json) j
                 WHERE 'key:' || k.key_id || ':' || j.value = ?1)",
                params![source],
                |r| r.get::<_, bool>(0),
            ))?
        {
            return Err(VaultError::ApiKeyNotFound(grant.grantee.key));
        }
        sql(self.access_conn().execute(
            "UPDATE access_grants SET revoked_at = NULL, revoked_by = NULL WHERE grant_id = ?1",
            params![grant_id],
        ))?;
        self.log_access(
            "owner",
            "restore",
            Some(grant_id),
            Some(&grant.grantee.key),
            None,
            serde_json::json!({}),
        )?;
        Ok(true)
    }

    /// Leave one object out of a Space- or type-wide grant.
    pub fn exclude_object(&self, grant_id: &str, object_id: &str) -> Result<bool, VaultError> {
        let Some(grant) = self.access_grant(grant_id)? else {
            return Ok(false);
        };
        if let GrantScope::Object { .. } = grant.scope {
            // A single-object grant: switching it off is a revoke.
            return self.revoke_access_grant(grant_id);
        }
        let n = sql(self.access_conn().execute(
            "INSERT OR IGNORE INTO access_exclusions (grant_id, object_id, at, by)
             VALUES (?1, ?2, ?3, 'owner')",
            params![grant_id, object_id, now_ms()],
        ))?;
        if n > 0 {
            self.log_access(
                "owner",
                "exclude",
                Some(grant_id),
                Some(&grant.grantee.key),
                Some(object_id),
                serde_json::json!({}),
            )?;
        }
        Ok(n > 0)
    }

    /// Undo [`Self::exclude_object`].
    pub fn restore_object(&self, grant_id: &str, object_id: &str) -> Result<bool, VaultError> {
        let n = sql(self.access_conn().execute(
            "DELETE FROM access_exclusions WHERE grant_id = ?1 AND object_id = ?2",
            params![grant_id, object_id],
        ))?;
        if n > 0 {
            let grantee = self.access_grant(grant_id)?.map(|g| g.grantee.key);
            self.log_access(
                "owner",
                "restore_object",
                Some(grant_id),
                grantee.as_deref(),
                Some(object_id),
                serde_json::json!({}),
            )?;
        }
        Ok(n > 0)
    }

    /// Turn private properties on or off for a grantee. Refused where the tier
    /// never allows them (Public remote, Person, Space, Public).
    pub fn set_private_rule(&self, grantee_key: &str, on: bool) -> Result<(), VaultError> {
        let grants = self.list_access_grants(Some(grantee_key))?;
        let Some(first) = grants.first() else {
            return Err(VaultError::InvalidInput(format!(
                "no grants for {grantee_key}"
            )));
        };
        match first.private_rule() {
            PrivateRule::Never if on => {
                return Err(VaultError::InvalidInput(format!(
                    "{} can never see private properties",
                    first
                        .grantee
                        .tier
                        .map(Tier::label)
                        .unwrap_or(first.grantee.kind.label())
                )))
            }
            PrivateRule::Always if !on => {}
            _ => {}
        }
        if let Some(key_id) = grantee_key.strip_prefix("key:") {
            // An API key's private read is its `private:read` scope (#139).
            let key = self
                .get_local_api_key(key_id)?
                .ok_or_else(|| VaultError::ApiKeyNotFound(key_id.to_string()))?;
            let mut scopes = key.effective_scopes();
            scopes.retain(|s| s != crate::types::SCOPE_PRIVATE_READ);
            if on {
                scopes.push(crate::types::SCOPE_PRIVATE_READ.to_string());
            }
            self.set_local_api_key_scopes(key_id, &scopes)?;
            self.reconcile_access_ledger()?;
        } else {
            sql(self.access_conn().execute(
                "UPDATE access_grants SET include_private = ?2 WHERE grantee_key = ?1",
                params![grantee_key, i64::from(on)],
            ))?;
        }
        self.log_access(
            "owner",
            "private_rule",
            None,
            Some(grantee_key),
            None,
            serde_json::json!({ "on": on }),
        )
    }

    /// Change where an AI or connector grantee sends data (Local, Private remote,
    /// Public remote). Moving to a tier that never sees private properties turns
    /// them off.
    pub fn set_grantee_tier(&self, grantee_key: &str, tier: Tier) -> Result<(), VaultError> {
        let grants = self.list_access_grants(Some(grantee_key))?;
        let Some(first) = grants.first() else {
            return Err(VaultError::InvalidInput(format!(
                "no grants for {grantee_key}"
            )));
        };
        if !matches!(first.grantee.kind, GranteeKind::Ai | GranteeKind::Connector) {
            return Err(VaultError::InvalidInput(
                "only AI and connectors have a tier".into(),
            ));
        }
        if let Some(key_id) = grantee_key.strip_prefix("key:") {
            // An API key's tier lives on the key (#139); private read goes with it.
            let mut key = self
                .get_local_api_key(key_id)?
                .ok_or_else(|| VaultError::ApiKeyNotFound(key_id.to_string()))?;
            let mut scopes = key.effective_scopes();
            key.tier = Some(tier);
            if !tier.may_read_private() {
                scopes.retain(|s| s != crate::types::SCOPE_PRIVATE_READ);
            }
            key.scopes = Some(scopes);
            self.indexer().upsert_local_api_key(&key)?;
            self.reconcile_access_ledger()?;
            return self.log_access(
                "owner",
                "tier",
                None,
                Some(grantee_key),
                None,
                serde_json::json!({ "tier": tier.as_str() }),
            );
        }
        let rule = PrivateRule::for_grantee(first.grantee.kind, Some(tier));
        let include = match rule {
            PrivateRule::Always => Some(1i64),
            PrivateRule::Never => Some(0),
            PrivateRule::Switchable => None,
        };
        sql(self.access_conn().execute(
            "UPDATE access_grants SET tier = ?2,
                include_private = COALESCE(?3, CASE WHEN tier IN ('local', 'private-remote')
                    THEN include_private ELSE 0 END)
             WHERE grantee_key = ?1",
            params![grantee_key, tier.as_str(), include],
        ))?;
        self.log_access(
            "owner",
            "tier",
            None,
            Some(grantee_key),
            None,
            serde_json::json!({ "tier": tier.as_str() }),
        )
    }

    /// The audit trail, newest first.
    pub fn access_log(&self, filter: &AccessLogFilter) -> Result<Vec<AccessEvent>, VaultError> {
        let limit = if filter.limit == 0 { 200 } else { filter.limit };
        let conn = self.access_conn();
        let mut stmt = sql(conn.prepare(
            "SELECT event_id, at, actor, action, grant_id, grantee_key, object_id, detail_json
             FROM access_log
             WHERE (?1 IS NULL OR grantee_key = ?1) AND (?2 IS NULL OR object_id = ?2)
             ORDER BY at DESC, event_id DESC LIMIT ?3",
        ))?;
        let rows = sql(stmt.query_map(
            params![filter.grantee_key, filter.object_id, limit as i64],
            |r| {
                Ok(AccessEvent {
                    event_id: r.get(0)?,
                    at: r.get(1)?,
                    actor: r.get(2)?,
                    action: r.get(3)?,
                    grant_id: r.get(4)?,
                    grantee_key: r.get(5)?,
                    object_id: r.get(6)?,
                    detail_json: r.get(7)?,
                })
            },
        ))?;
        sql(rows.collect())
    }

    /// The one access check for a grantee and an object. Reads the ledger in the
    /// same call (no cache), so a switch takes effect on the next request.
    pub fn check_access(
        &self,
        grantee_key: &str,
        object_id: &str,
        write: bool,
    ) -> Result<AccessDecision, VaultError> {
        let conn = self.access_conn();
        let mut stmt = sql(conn.prepare(&format!(
            "SELECT g.grant_id, g.access, g.include_private, g.kind, g.tier
             FROM access_grants g JOIN objects o ON o.id = ?2
             WHERE g.grantee_key = ?1 AND {COVERS_SQL}"
        )))?;
        let rows: Vec<(String, String, i64, String, Option<String>)> = sql(sql(stmt
            .query_map(params![grantee_key, object_id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            }))?
        .collect())?;
        let usable: Vec<_> = rows
            .iter()
            .filter(|(_, access, ..)| !write || access == "read_write")
            .collect();
        if usable.is_empty() {
            let minute = now_ms() / 60_000;
            sql(conn.execute(
                "INSERT OR IGNORE INTO access_log (event_id, at, actor, action, grant_id,
                    grantee_key, object_id, detail_json)
                 VALUES (?1, ?2, ?3, 'denied', NULL, ?3, ?4, ?5)",
                params![
                    format!("denied:{grantee_key}:{object_id}:{minute}"),
                    now_ms(),
                    grantee_key,
                    object_id,
                    serde_json::json!({ "write": write }).to_string(),
                ],
            ))?;
            return Ok(AccessDecision::Deny);
        }
        let include_private = usable.iter().any(|(_, _, private, kind, tier)| {
            let rule = PrivateRule::for_grantee(
                GranteeKind::parse(kind).unwrap_or(GranteeKind::Ai),
                tier.as_deref().and_then(Tier::parse),
            );
            match rule {
                PrivateRule::Never => false,
                PrivateRule::Always => true,
                PrivateRule::Switchable => *private != 0,
            }
        });
        for (grant_id, ..) in &usable {
            sql(conn.execute(
                "UPDATE access_grants SET last_used_at = ?2, use_count = use_count + 1
                 WHERE grant_id = ?1",
                params![grant_id, now_ms()],
            ))?;
        }
        Ok(AccessDecision::Allow { include_private })
    }

    /// True when the grantee may read (or write) in a whole Space: used for creating
    /// objects and listing Spaces.
    pub fn check_space_access(
        &self,
        grantee_key: &str,
        space_id: &str,
        write: bool,
    ) -> Result<bool, VaultError> {
        sql(self.access_conn().query_row(
            "SELECT EXISTS (SELECT 1 FROM access_grants g WHERE g.grantee_key = ?1
                AND g.revoked_at IS NULL AND g.scope_kind = 'space' AND g.scope_id = ?2
                AND (?3 = 0 OR g.access = 'read_write'))",
            params![grantee_key, space_id, i64::from(write)],
            |r| r.get(0),
        ))
    }

    /// A capability for a grantee, resolved from the ledger now: the Spaces it can
    /// reach and its private-property rule. Object scope, type scope and exclusions
    /// are applied by the query itself.
    pub fn grantee_capability(&self, grantee_key: &str) -> Result<QueryCapability, VaultError> {
        let conn = self.access_conn();
        let mut stmt = sql(conn.prepare(
            "SELECT DISTINCT space_id FROM access_grants
             WHERE grantee_key = ?1 AND revoked_at IS NULL AND space_id != ''
             UNION SELECT space_id FROM spaces WHERE EXISTS (SELECT 1 FROM access_grants
                WHERE grantee_key = ?1 AND revoked_at IS NULL AND scope_kind = 'type'
                AND space_id = '')",
        ))?;
        let spaces: Vec<String> =
            sql(sql(stmt.query_map(params![grantee_key], |r| r.get(0)))?.collect())?;
        let mut stmt = sql(conn.prepare(
            "SELECT kind, tier, include_private FROM access_grants
             WHERE grantee_key = ?1 AND revoked_at IS NULL",
        ))?;
        let rows: Vec<(String, Option<String>, i64)> = sql(sql(stmt
            .query_map(params![grantee_key], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            }))?
        .collect())?;
        let allow_private_fields = !rows.is_empty()
            && rows.iter().all(|(kind, tier, private)| {
                match PrivateRule::for_grantee(
                    GranteeKind::parse(kind).unwrap_or(GranteeKind::Ai),
                    tier.as_deref().and_then(Tier::parse),
                ) {
                    PrivateRule::Never => false,
                    PrivateRule::Always => true,
                    PrivateRule::Switchable => *private != 0,
                }
            });
        Ok(QueryCapability::Grantee {
            grantee_key: grantee_key.to_string(),
            allowed_space_ids: spaces,
            allow_private_fields,
        })
    }

    /// UCAN CIDs of every revoked share grant and every revoked ledger row that
    /// carries one, for `db-sync`'s revocation list.
    pub fn revoked_ucan_cids(&self) -> Result<Vec<String>, VaultError> {
        let conn = self.access_conn();
        let mut stmt = sql(conn.prepare(
            "SELECT ucan_token_cid FROM share_grants WHERE revoked = 1
             UNION SELECT ucan_cid FROM access_grants
                WHERE revoked_at IS NOT NULL AND ucan_cid IS NOT NULL AND kind = 'space'",
        ))?;
        let rows = sql(stmt.query_map([], |r| r.get::<_, String>(0)))?;
        sql(rows.collect())
    }

    /// The computed **Shared with** System property for one object (owner only;
    /// never stored in the object's document). `ENG.VLT.320.289.COR`.
    pub fn shared_with(&self, object_id: &str) -> Result<Vec<SharedWithEntry>, VaultError> {
        let conn = self.access_conn();
        let mut stmt = sql(conn.prepare(&format!(
            "SELECT {GRANT_COLUMNS} FROM access_grants g JOIN objects o ON o.id = ?1
             WHERE {COVERS_SQL} ORDER BY g.kind, g.label"
        )))?;
        let grants: Vec<AccessGrant> =
            sql(sql(stmt.query_map(params![object_id], grant_from_row))?.collect())?;
        Ok(grants
            .into_iter()
            .map(|g| {
                let via = match g.scope {
                    GrantScope::Object { .. } => "direct",
                    GrantScope::Space { .. } => "space",
                    GrantScope::Type { .. } => "type",
                };
                let private = match g.private_rule() {
                    PrivateRule::Never => "never",
                    PrivateRule::Always => "yes",
                    PrivateRule::Switchable if g.include_private => "yes",
                    PrivateRule::Switchable => "no",
                };
                SharedWithEntry {
                    grant_id: g.grant_id,
                    kind: g.grantee.kind,
                    grantee_key: g.grantee.key,
                    grantee_label: g.grantee.label,
                    tier: g.grantee.tier,
                    via: via.to_string(),
                    access: g.access,
                    private: private.to_string(),
                    since: g.created_at,
                }
            })
            .collect())
    }
}
