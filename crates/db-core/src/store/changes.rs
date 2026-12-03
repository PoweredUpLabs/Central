//! Append-only Automerge change log helpers.

use automerge::{AutoCommit, Change, ChangeHash};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rusqlite::{params, Connection, OptionalExtension};
use std::cell::Cell;

use crate::vault::VaultError;

thread_local! {
    /// Test-only: when true, fail after inserting a change and before projection upsert.
    static FAIL_AFTER_CHANGE_INSERT: Cell<bool> = const { Cell::new(false) };
}

/// Enable/disable the projection-failure injection hook (tests only).
pub fn set_fail_projection_after_change(fail: bool) {
    FAIL_AFTER_CHANGE_INSERT.with(|c| c.set(fail));
}

pub fn fail_projection_after_change_enabled() -> bool {
    FAIL_AFTER_CHANGE_INSERT.with(|c| c.get())
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ChangeRecord {
    pub hash: [u8; 32],
    pub space_id: String,
    pub object_id: String,
    pub deps: Vec<[u8; 32]>,
    pub actor: String,
    pub created_at_ms: i64,
    pub payload: Vec<u8>,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApplyReport {
    pub applied: usize,
    pub already_had: usize,
    pub rejected: Vec<([u8; 32], String)>,
}

pub fn hash_to_bytes(hash: ChangeHash) -> [u8; 32] {
    hash.0
}

pub fn bytes_to_hash(bytes: [u8; 32]) -> ChangeHash {
    ChangeHash(bytes)
}

pub fn concat_deps(deps: &[[u8; 32]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(deps.len() * 32);
    for d in deps {
        out.extend_from_slice(d);
    }
    out
}

pub fn split_deps(blob: &[u8]) -> Result<Vec<[u8; 32]>, VaultError> {
    if !blob.len().is_multiple_of(32) {
        return Err(VaultError::InvalidInput(
            "change deps blob length is not a multiple of 32".into(),
        ));
    }
    Ok(blob
        .chunks(32)
        .map(|c| {
            let mut a = [0u8; 32];
            a.copy_from_slice(c);
            a
        })
        .collect())
}

pub fn concat_heads(heads: &[[u8; 32]]) -> Vec<u8> {
    concat_deps(heads)
}

pub fn split_heads(blob: &[u8]) -> Result<Vec<[u8; 32]>, VaultError> {
    split_deps(blob)
}

/// Signature message: `hash || space_id || object_id` (UTF-8 ids).
pub fn signature_message(hash: &[u8; 32], space_id: &str, object_id: &str) -> Vec<u8> {
    let mut msg = Vec::with_capacity(32 + space_id.len() + object_id.len());
    msg.extend_from_slice(hash);
    msg.extend_from_slice(space_id.as_bytes());
    msg.extend_from_slice(object_id.as_bytes());
    msg
}

pub fn sign_change(
    signing_key: &SigningKey,
    hash: &[u8; 32],
    space_id: &str,
    object_id: &str,
) -> Vec<u8> {
    let msg = signature_message(hash, space_id, object_id);
    let sig: Signature = signing_key.sign(&msg);
    sig.to_bytes().to_vec()
}

pub fn verify_change_signature(record: &ChangeRecord) -> Result<(), VaultError> {
    let pk_bytes = hex::decode(&record.actor)
        .map_err(|e| VaultError::InvalidInput(format!("bad actor hex: {e}")))?;
    let pk_arr: [u8; 32] = pk_bytes
        .try_into()
        .map_err(|_| VaultError::InvalidInput("actor public key must be 32 bytes".into()))?;
    let verifying = VerifyingKey::from_bytes(&pk_arr)
        .map_err(|e| VaultError::InvalidInput(format!("bad verifying key: {e}")))?;
    let sig_arr: [u8; 64] = record
        .signature
        .as_slice()
        .try_into()
        .map_err(|_| VaultError::InvalidInput("signature must be 64 bytes".into()))?;
    let sig = Signature::from_bytes(&sig_arr);
    let msg = signature_message(&record.hash, &record.space_id, &record.object_id);
    verifying
        .verify(&msg, &sig)
        .map_err(|_| VaultError::InvalidInput("change signature verification failed".into()))
}

pub fn change_exists(conn: &Connection, hash: &[u8; 32]) -> Result<bool, VaultError> {
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM changes WHERE hash = ?1",
            params![hash.as_slice()],
            |row| row.get(0),
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(n > 0)
}

pub fn insert_change(conn: &Connection, record: &ChangeRecord) -> Result<(), VaultError> {
    conn.execute(
        "INSERT INTO changes (hash, space_id, object_id, deps, actor, created_at_ms, payload, signature)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            record.hash.as_slice(),
            record.space_id,
            record.object_id,
            concat_deps(&record.deps),
            record.actor,
            record.created_at_ms,
            record.payload,
            record.signature,
        ],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

pub fn replace_object_heads(
    conn: &Connection,
    object_id: &str,
    heads: &[[u8; 32]],
) -> Result<(), VaultError> {
    conn.execute(
        "DELETE FROM object_heads WHERE object_id = ?1",
        params![object_id],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    for h in heads {
        conn.execute(
            "INSERT INTO object_heads (object_id, hash) VALUES (?1, ?2)",
            params![object_id, h.as_slice()],
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    }
    Ok(())
}

pub fn read_object_heads(conn: &Connection, object_id: &str) -> Result<Vec<[u8; 32]>, VaultError> {
    let mut stmt = conn
        .prepare("SELECT hash FROM object_heads WHERE object_id = ?1 ORDER BY hash")
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows = stmt
        .query_map(params![object_id], |row| {
            let blob: Vec<u8> = row.get(0)?;
            let arr: [u8; 32] = blob
                .as_slice()
                .try_into()
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            Ok(arr)
        })
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| VaultError::InvalidInput(e.to_string()))?);
    }
    Ok(out)
}

pub fn upsert_snapshot(
    conn: &Connection,
    object_id: &str,
    heads: &[[u8; 32]],
    doc: &[u8],
) -> Result<(), VaultError> {
    conn.execute(
        "INSERT INTO snapshots (object_id, heads, doc) VALUES (?1, ?2, ?3)
         ON CONFLICT(object_id) DO UPDATE SET heads = excluded.heads, doc = excluded.doc",
        params![object_id, concat_heads(heads), doc],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}

type SnapshotBlob = (Vec<[u8; 32]>, Vec<u8>);

pub fn load_snapshot(
    conn: &Connection,
    object_id: &str,
) -> Result<Option<SnapshotBlob>, VaultError> {
    let row = conn
        .query_row(
            "SELECT heads, doc FROM snapshots WHERE object_id = ?1",
            params![object_id],
            |row| {
                let heads: Vec<u8> = row.get(0)?;
                let doc: Vec<u8> = row.get(1)?;
                Ok((heads, doc))
            },
        )
        .optional()
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    match row {
        Some((heads_blob, doc)) => Ok(Some((split_heads(&heads_blob)?, doc))),
        None => Ok(None),
    }
}

pub fn load_change_records_for_object(
    conn: &Connection,
    object_id: &str,
) -> Result<Vec<ChangeRecord>, VaultError> {
    let mut stmt = conn
        .prepare(
            "SELECT hash, space_id, object_id, deps, actor, created_at_ms, payload, signature
             FROM changes WHERE object_id = ?1 ORDER BY created_at_ms ASC, hash ASC",
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows = stmt
        .query_map(params![object_id], row_to_change_record)
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| VaultError::InvalidInput(e.to_string()))?);
    }
    Ok(out)
}

pub fn load_change_record(
    conn: &Connection,
    hash: &[u8; 32],
) -> Result<Option<ChangeRecord>, VaultError> {
    let mut stmt = conn
        .prepare(
            "SELECT hash, space_id, object_id, deps, actor, created_at_ms, payload, signature
             FROM changes WHERE hash = ?1",
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let row = stmt
        .query_row(params![hash.as_slice()], row_to_change_record)
        .optional()
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(row)
}

fn row_to_change_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<ChangeRecord> {
    let hash_blob: Vec<u8> = row.get(0)?;
    let hash: [u8; 32] = hash_blob
        .as_slice()
        .try_into()
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    let deps_blob: Vec<u8> = row.get(3)?;
    let deps = split_deps(&deps_blob).map_err(|e| {
        rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::other(e.to_string())))
    })?;
    Ok(ChangeRecord {
        hash,
        space_id: row.get(1)?,
        object_id: row.get(2)?,
        deps,
        actor: row.get(4)?,
        created_at_ms: row.get(5)?,
        payload: row.get(6)?,
        signature: row.get(7)?,
    })
}

pub fn record_from_automerge_change(
    change: &Change,
    space_id: &str,
    object_id: &str,
    actor_hex: &str,
    signing_key: &SigningKey,
) -> ChangeRecord {
    let hash = hash_to_bytes(change.hash());
    let deps = change
        .deps()
        .iter()
        .map(|d| hash_to_bytes(*d))
        .collect::<Vec<_>>();
    let payload = change.raw_bytes().to_vec();
    let created_at_ms = change.timestamp();
    let signature = sign_change(signing_key, &hash, space_id, object_id);
    ChangeRecord {
        hash,
        space_id: space_id.to_string(),
        object_id: object_id.to_string(),
        deps,
        actor: actor_hex.to_string(),
        created_at_ms,
        payload,
        signature,
    }
}

pub fn apply_change_payload_to_doc(doc: &mut AutoCommit, payload: &[u8]) -> Result<(), VaultError> {
    let change = Change::try_from(payload)
        .map_err(|e| VaultError::InvalidInput(format!("invalid automerge change: {e}")))?;
    doc.apply_changes([change])
        .map_err(|e| VaultError::InvalidInput(format!("apply change: {e}")))?;
    Ok(())
}

/// Changes in our log that the peer does not have, given their heads.
pub fn changes_missing_from(
    conn: &Connection,
    object_id: &str,
    their_heads: &[[u8; 32]],
) -> Result<Vec<ChangeRecord>, VaultError> {
    let their_set: std::collections::HashSet<[u8; 32]> = their_heads.iter().copied().collect();
    let all = load_change_records_for_object(conn, object_id)?;
    // Walk dependencies: return every change whose hash is not reachable from their_heads.
    // Practical approach: return changes not in their_heads set and not ancestors they must have.
    // Use Automerge: load our snapshot/doc and get_changes(their_heads).
    if let Some((_, doc_bytes)) = load_snapshot(conn, object_id)? {
        let mut am = AutoCommit::load(&doc_bytes)
            .map_err(|e| VaultError::InvalidInput(format!("load snapshot: {e}")))?;
        let have: Vec<ChangeHash> = their_heads.iter().copied().map(bytes_to_hash).collect();
        let missing = am.get_changes(&have);
        let mut out = Vec::new();
        for ch in missing {
            let hash = hash_to_bytes(ch.hash());
            if let Some(rec) = load_change_record(conn, &hash)? {
                out.push(rec);
            } else {
                // Synthesize from payload if somehow missing from table (should not happen).
                let deps = ch.deps().iter().map(|d| hash_to_bytes(*d)).collect();
                out.push(ChangeRecord {
                    hash,
                    space_id: String::new(),
                    object_id: object_id.to_string(),
                    deps,
                    actor: String::new(),
                    created_at_ms: ch.timestamp(),
                    payload: ch.raw_bytes().to_vec(),
                    signature: Vec::new(),
                });
            }
        }
        return Ok(out);
    }

    // Fallback without snapshot: all changes whose hash is not in their_heads.
    Ok(all
        .into_iter()
        .filter(|c| !their_set.contains(&c.hash))
        .collect())
}
