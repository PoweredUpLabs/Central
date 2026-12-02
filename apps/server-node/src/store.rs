//! Persistent SQLite store for sealed envelopes, heads, accounts, and spaces.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use db_core::{heads_digest, Envelope};
use rusqlite::{params, Connection, OptionalExtension};

use crate::NodeError;

const MIGRATIONS: &[(i64, &str)] = &[(
    4601,
    r#"
CREATE TABLE IF NOT EXISTS meta (
  key TEXT PRIMARY KEY NOT NULL,
  value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS accounts (
  account_public BLOB PRIMARY KEY NOT NULL,
  enrolled_at INTEGER NOT NULL,
  quota_bytes INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS spaces (
  space_id TEXT NOT NULL,
  account_public BLOB NOT NULL,
  routing_key_id BLOB NOT NULL,
  PRIMARY KEY (space_id, account_public)
);
CREATE TABLE IF NOT EXISTS envelopes (
  hash BLOB PRIMARY KEY NOT NULL,
  space_id TEXT NOT NULL,
  object_id TEXT NOT NULL,
  deps BLOB NOT NULL,
  bytes BLOB NOT NULL,
  account_public BLOB NOT NULL,
  byte_len INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_envelopes_space_object
  ON envelopes(space_id, object_id);
CREATE TABLE IF NOT EXISTS heads (
  space_id TEXT NOT NULL,
  object_id TEXT NOT NULL,
  hash BLOB NOT NULL,
  PRIMARY KEY (space_id, object_id, hash)
);
CREATE TABLE IF NOT EXISTS blob_meta (
  chunk_id TEXT PRIMARY KEY NOT NULL,
  account_public BLOB NOT NULL,
  byte_len INTEGER NOT NULL
);
"#,
)];

#[derive(Debug, Clone)]
pub struct AccountRow {
    pub account_public: [u8; 32],
    pub enrolled_at: i64,
    pub quota_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub envelopes_bytes: u64,
    pub blobs_bytes: u64,
    pub quota_bytes: u64,
}

impl Usage {
    pub fn total(&self) -> u64 {
        self.envelopes_bytes.saturating_add(self.blobs_bytes)
    }
}

pub struct NodeStore {
    conn: Mutex<Connection>,
    pub data_dir: PathBuf,
    pub blobs_dir: PathBuf,
}

impl NodeStore {
    pub fn open(data_dir: &Path) -> Result<Self, NodeError> {
        std::fs::create_dir_all(data_dir)?;
        let blobs_dir = data_dir.join("blobs");
        std::fs::create_dir_all(&blobs_dir)?;
        let db_path = data_dir.join("node.sqlite");
        let conn = Connection::open(&db_path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA foreign_keys=ON;",
        )?;
        let store = Self {
            conn: Mutex::new(conn),
            data_dir: data_dir.to_path_buf(),
            blobs_dir,
        };
        store.migrate()?;
        Ok(store)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, NodeError> {
        self.conn
            .lock()
            .map_err(|_| NodeError::Store("store lock poisoned".into()))
    }

    fn migrate(&self) -> Result<(), NodeError> {
        let conn = self.lock()?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
               version INTEGER PRIMARY KEY NOT NULL,
               applied_at INTEGER NOT NULL
             );",
        )?;
        for (version, sql) in MIGRATIONS {
            let applied: Option<i64> = conn
                .query_row(
                    "SELECT version FROM schema_migrations WHERE version = ?1",
                    params![version],
                    |row| row.get(0),
                )
                .optional()?;
            if applied.is_some() {
                continue;
            }
            conn.execute_batch(sql)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                params![version, chrono::Utc::now().timestamp_millis()],
            )?;
        }
        Ok(())
    }

    pub fn enroll(&self, account_public: [u8; 32], quota_bytes: u64) -> Result<(), NodeError> {
        let conn = self.lock()?;
        let now = chrono::Utc::now().timestamp_millis();
        conn.execute(
            "INSERT INTO accounts (account_public, enrolled_at, quota_bytes)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(account_public) DO UPDATE SET quota_bytes = excluded.quota_bytes",
            params![account_public.as_slice(), now, quota_bytes as i64],
        )?;
        Ok(())
    }

    pub fn is_enrolled(&self, account_public: &[u8; 32]) -> Result<bool, NodeError> {
        let conn = self.lock()?;
        let found: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM accounts WHERE account_public = ?1",
                params![account_public.as_slice()],
                |row| row.get(0),
            )
            .optional()?;
        Ok(found.is_some())
    }

    pub fn account(&self, account_public: &[u8; 32]) -> Result<Option<AccountRow>, NodeError> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT account_public, enrolled_at, quota_bytes FROM accounts WHERE account_public = ?1",
                params![account_public.as_slice()],
                |row| {
                    let pk: Vec<u8> = row.get(0)?;
                    let mut account_public = [0u8; 32];
                    if pk.len() != 32 {
                        return Err(rusqlite::Error::InvalidQuery);
                    }
                    account_public.copy_from_slice(&pk);
                    Ok(AccountRow {
                        account_public,
                        enrolled_at: row.get(1)?,
                        quota_bytes: row.get::<_, i64>(2)? as u64,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn usage(&self, account_public: &[u8; 32]) -> Result<Usage, NodeError> {
        let conn = self.lock()?;
        let quota = conn
            .query_row(
                "SELECT quota_bytes FROM accounts WHERE account_public = ?1",
                params![account_public.as_slice()],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
            .unwrap_or(0) as u64;
        let envelopes_bytes: i64 = conn.query_row(
            "SELECT COALESCE(SUM(byte_len), 0) FROM envelopes WHERE account_public = ?1",
            params![account_public.as_slice()],
            |row| row.get(0),
        )?;
        let blobs_bytes: i64 = conn.query_row(
            "SELECT COALESCE(SUM(byte_len), 0) FROM blob_meta WHERE account_public = ?1",
            params![account_public.as_slice()],
            |row| row.get(0),
        )?;
        Ok(Usage {
            envelopes_bytes: envelopes_bytes as u64,
            blobs_bytes: blobs_bytes as u64,
            quota_bytes: quota,
        })
    }

    pub fn upsert_space(
        &self,
        space_id: &str,
        account_public: &[u8; 32],
        routing_key_id: &[u8],
    ) -> Result<(), NodeError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO spaces (space_id, account_public, routing_key_id)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, account_public) DO UPDATE SET routing_key_id = excluded.routing_key_id",
            params![space_id, account_public.as_slice(), routing_key_id],
        )?;
        Ok(())
    }

    pub fn spaces_for_account(&self, account_public: &[u8; 32]) -> Result<Vec<String>, NodeError> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare("SELECT space_id FROM spaces WHERE account_public = ?1 ORDER BY space_id")?;
        let rows = stmt
            .query_map(params![account_public.as_slice()], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(rows)
    }

    pub fn put_envelopes(
        &self,
        account_public: &[u8; 32],
        envelopes: &[Envelope],
    ) -> Result<usize, NodeError> {
        if envelopes.is_empty() {
            return Ok(0);
        }
        let usage = self.usage(account_public)?;
        let incoming: u64 = envelopes
            .iter()
            .map(|e| e.sealed_payload.len() as u64)
            .sum();
        if usage.total().saturating_add(incoming) > usage.quota_bytes {
            return Err(NodeError::QuotaExceeded {
                used: usage.total(),
                quota: usage.quota_bytes,
            });
        }

        let mut inserted = 0usize;
        {
            let conn = self.lock()?;
            let tx = conn.unchecked_transaction()?;
            for env in envelopes {
                if !is_well_formed_envelope(env) {
                    continue;
                }
                let bytes = serde_json::to_vec(env)
                    .map_err(|e| NodeError::Store(format!("envelope encode: {e}")))?;
                let deps = concat_hashes(&env.deps);
                let changed = tx.execute(
                    "INSERT OR IGNORE INTO envelopes
                       (hash, space_id, object_id, deps, bytes, account_public, byte_len)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        env.hash.as_slice(),
                        env.space_id,
                        env.object_id,
                        deps,
                        bytes,
                        account_public.as_slice(),
                        bytes.len() as i64
                    ],
                )?;
                if changed > 0 {
                    inserted += 1;
                }
                tx.execute(
                    "INSERT INTO spaces (space_id, account_public, routing_key_id)
                     VALUES (?1, ?2, ?3)
                     ON CONFLICT(space_id, account_public) DO NOTHING",
                    params![
                        env.space_id,
                        account_public.as_slice(),
                        env.key_id.as_slice()
                    ],
                )?;
                self.recompute_heads_tx(&tx, &env.space_id, &env.object_id)?;
            }
            tx.commit()?;
        }
        Ok(inserted)
    }

    fn recompute_heads_tx(
        &self,
        tx: &rusqlite::Transaction<'_>,
        space_id: &str,
        object_id: &str,
    ) -> Result<(), NodeError> {
        let mut stmt =
            tx.prepare("SELECT hash, deps FROM envelopes WHERE space_id = ?1 AND object_id = ?2")?;
        let rows: Vec<(Vec<u8>, Vec<u8>)> = stmt
            .query_map(params![space_id, object_id], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        drop(stmt);

        let mut all = std::collections::HashSet::new();
        let mut deps = std::collections::HashSet::new();
        for (hash, deps_blob) in &rows {
            if hash.len() == 32 {
                let mut h = [0u8; 32];
                h.copy_from_slice(hash);
                all.insert(h);
            }
            for d in split_hashes(deps_blob) {
                deps.insert(d);
            }
        }
        let tips: Vec<[u8; 32]> = all.into_iter().filter(|h| !deps.contains(h)).collect();

        tx.execute(
            "DELETE FROM heads WHERE space_id = ?1 AND object_id = ?2",
            params![space_id, object_id],
        )?;
        for h in &tips {
            tx.execute(
                "INSERT INTO heads (space_id, object_id, hash) VALUES (?1, ?2, ?3)",
                params![space_id, object_id, h.as_slice()],
            )?;
        }
        Ok(())
    }

    pub fn space_digest_page(
        &self,
        space_id: &str,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<(String, [u8; 32])>, NodeError> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT DISTINCT object_id FROM heads WHERE space_id = ?1 ORDER BY object_id",
        )?;
        let ids: Vec<String> = stmt
            .query_map(params![space_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let page: Vec<String> = ids.into_iter().skip(offset).take(limit).collect();
        let mut out = Vec::new();
        for oid in page {
            let heads = self.read_heads_locked(&conn, space_id, &oid)?;
            out.push((oid, heads_digest(&heads)));
        }
        Ok(out)
    }

    fn read_heads_locked(
        &self,
        conn: &Connection,
        space_id: &str,
        object_id: &str,
    ) -> Result<Vec<[u8; 32]>, NodeError> {
        let mut stmt = conn.prepare(
            "SELECT hash FROM heads WHERE space_id = ?1 AND object_id = ?2 ORDER BY hash",
        )?;
        let rows = stmt
            .query_map(params![space_id, object_id], |row| {
                let v: Vec<u8> = row.get(0)?;
                Ok(v)
            })?
            .collect::<Result<Vec<_>, _>>()?;
        let mut out = Vec::new();
        for v in rows {
            if v.len() == 32 {
                let mut h = [0u8; 32];
                h.copy_from_slice(&v);
                out.push(h);
            }
        }
        Ok(out)
    }

    pub fn object_heads(
        &self,
        space_id: &str,
        object_id: &str,
    ) -> Result<Vec<[u8; 32]>, NodeError> {
        let conn = self.lock()?;
        self.read_heads_locked(&conn, space_id, object_id)
    }

    pub fn envelopes_missing(
        &self,
        space_id: &str,
        object_id: &str,
        have_heads: &[[u8; 32]],
    ) -> Result<Vec<Envelope>, NodeError> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT bytes, deps, hash FROM envelopes WHERE space_id = ?1 AND object_id = ?2",
        )?;
        let rows: Vec<(Vec<u8>, Vec<u8>, Vec<u8>)> = stmt
            .query_map(params![space_id, object_id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut by_hash = std::collections::HashMap::new();
        let mut envelopes = Vec::new();
        for (bytes, deps_blob, hash) in rows {
            let env: Envelope = serde_json::from_slice(&bytes)
                .map_err(|e| NodeError::Store(format!("envelope decode: {e}")))?;
            let mut h = [0u8; 32];
            if hash.len() == 32 {
                h.copy_from_slice(&hash);
            } else {
                h = env.hash;
            }
            by_hash.insert(h, split_hashes(&deps_blob));
            envelopes.push(env);
        }

        let mut known: std::collections::HashSet<[u8; 32]> = have_heads.iter().copied().collect();
        let mut stack: Vec<[u8; 32]> = have_heads.to_vec();
        while let Some(h) = stack.pop() {
            if let Some(deps) = by_hash.get(&h) {
                for d in deps {
                    if known.insert(*d) {
                        stack.push(*d);
                    }
                }
            }
        }

        Ok(envelopes
            .into_iter()
            .filter(|e| !known.contains(&e.hash))
            .collect())
    }

    pub fn record_blob(
        &self,
        account_public: &[u8; 32],
        chunk_id: &str,
        byte_len: u64,
    ) -> Result<(), NodeError> {
        let usage = self.usage(account_public)?;
        if usage.total().saturating_add(byte_len) > usage.quota_bytes {
            return Err(NodeError::QuotaExceeded {
                used: usage.total(),
                quota: usage.quota_bytes,
            });
        }
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO blob_meta (chunk_id, account_public, byte_len)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(chunk_id) DO UPDATE SET byte_len = excluded.byte_len",
            params![chunk_id, account_public.as_slice(), byte_len as i64],
        )?;
        Ok(())
    }

    pub fn delete_blob_meta(&self, chunk_id: &str) -> Result<(), NodeError> {
        let conn = self.lock()?;
        conn.execute(
            "DELETE FROM blob_meta WHERE chunk_id = ?1",
            params![chunk_id],
        )?;
        Ok(())
    }

    pub fn store_size_bytes(&self) -> Result<u64, NodeError> {
        let db_path = self.data_dir.join("node.sqlite");
        let mut total = std::fs::metadata(&db_path).map(|m| m.len()).unwrap_or(0);
        if self.blobs_dir.exists() {
            for entry in walkdir_files(&self.blobs_dir)? {
                total = total.saturating_add(std::fs::metadata(&entry)?.len());
            }
        }
        Ok(total)
    }

    /// Copy sqlite + blobs into `dest` while holding the store lock.
    pub fn export_consistent(&self, dest: &Path) -> Result<(), NodeError> {
        std::fs::create_dir_all(dest)?;
        let _guard = self.lock()?;
        let src_db = self.data_dir.join("node.sqlite");
        std::fs::copy(&src_db, dest.join("node.sqlite"))?;
        for suffix in ["-wal", "-shm"] {
            let p = self.data_dir.join(format!("node.sqlite{suffix}"));
            if p.exists() {
                let _ = std::fs::copy(&p, dest.join(format!("node.sqlite{suffix}")));
            }
        }
        let dest_blobs = dest.join("blobs");
        if self.blobs_dir.exists() {
            copy_dir_recursive(&self.blobs_dir, &dest_blobs)?;
        } else {
            std::fs::create_dir_all(&dest_blobs)?;
        }
        Ok(())
    }
}

/// A stored change is a well-formed sealed envelope (no readable object content required).
pub fn is_well_formed_envelope(env: &Envelope) -> bool {
    !env.space_id.is_empty()
        && !env.object_id.is_empty()
        && !env.sealed_payload.is_empty()
        && env.hash != [0u8; 32]
        && env.signature.len() == 64
}

pub fn is_well_formed_envelope_bytes(bytes: &[u8]) -> bool {
    if let Ok(env) = serde_json::from_slice::<Envelope>(bytes) {
        return is_well_formed_envelope(&env);
    }
    // Legacy opaque ciphertext (non-UTF-8) still accepted for push relay.
    !bytes.is_empty() && std::str::from_utf8(bytes).is_err()
}

fn concat_hashes(hashes: &[[u8; 32]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(hashes.len() * 32);
    for h in hashes {
        out.extend_from_slice(h);
    }
    out
}

fn split_hashes(blob: &[u8]) -> Vec<[u8; 32]> {
    blob.chunks_exact(32)
        .map(|c| {
            let mut h = [0u8; 32];
            h.copy_from_slice(c);
            h
        })
        .collect()
}

fn walkdir_files(dir: &Path) -> Result<Vec<PathBuf>, NodeError> {
    let mut out = Vec::new();
    if !dir.exists() {
        return Ok(out);
    }
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), NodeError> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out)?;
            } else if path.is_file() {
                out.push(path);
            }
        }
        Ok(())
    }
    walk(dir, &mut out)?;
    Ok(out)
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> Result<(), NodeError> {
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dest.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}
