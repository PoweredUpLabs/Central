//! Vault integrity checks and quarantine.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use rusqlite::{params, Connection};

use crate::store::changes::{self, signature_message, ChangeRecord};
use crate::vault::VaultError;

#[derive(Debug, Clone, Default)]
pub struct IntegrityReport {
    pub sqlite_ok: bool,
    pub sqlite_message: String,
    pub bad_change_hashes: Vec<[u8; 32]>,
    pub affected_object_ids: Vec<String>,
    pub quarantined_rows: usize,
}

pub fn check_integrity(conn: &Connection) -> Result<IntegrityReport, VaultError> {
    let mut report = IntegrityReport::default();

    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    report.sqlite_ok = integrity == "ok";
    report.sqlite_message = integrity;

    let mut stmt = conn
        .prepare(
            "SELECT hash, space_id, object_id, deps, actor, created_at_ms, payload, signature FROM changes",
        )
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            let hash_blob: Vec<u8> = row.get(0)?;
            let hash: [u8; 32] = hash_blob
                .as_slice()
                .try_into()
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            let deps_blob: Vec<u8> = row.get(3)?;
            let deps = changes::split_deps(&deps_blob).map_err(|e| {
                rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::other(
                    e.to_string(),
                )))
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
        })
        .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    let mut affected = std::collections::BTreeSet::new();
    let mut bad = Vec::new();
    for r in rows {
        let rec = r.map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        // Verify Automerge change hash matches payload. Sealed payloads (sprint 42)
        // store ciphertext; the Automerge hash remains in `rec.hash` and is checked
        // when the vault opens the seal with the space read key.
        let hash_ok = if crate::store::seal::is_sealed_disk_payload(&rec.payload) {
            true
        } else {
            match automerge::Change::try_from(rec.payload.as_slice()) {
                Ok(ch) => ch.hash().0 == rec.hash,
                Err(_) => false,
            }
        };
        let sig_ok = verify_sig(&rec).is_ok();
        if !hash_ok || !sig_ok {
            bad.push(rec.hash);
            affected.insert(rec.object_id.clone());
            quarantine_change(
                conn,
                &rec,
                if !sig_ok {
                    "bad signature"
                } else {
                    "hash mismatch"
                },
            )?;
            report.quarantined_rows += 1;
            // Remove from live tables.
            conn.execute(
                "DELETE FROM changes WHERE hash = ?1",
                params![rec.hash.as_slice()],
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            conn.execute(
                "DELETE FROM object_heads WHERE object_id = ?1 AND hash = ?2",
                params![rec.object_id, rec.hash.as_slice()],
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        }
    }

    report.bad_change_hashes = bad;
    report.affected_object_ids = affected.into_iter().collect();
    Ok(report)
}

fn verify_sig(record: &ChangeRecord) -> Result<(), VaultError> {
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
        .map_err(|_| VaultError::InvalidInput("bad signature".into()))
}

fn quarantine_change(
    conn: &Connection,
    record: &ChangeRecord,
    reason: &str,
) -> Result<(), VaultError> {
    let now = chrono::Utc::now().timestamp_millis();
    let payload = serde_json::to_vec(record).unwrap_or_else(|_| record.payload.clone());
    conn.execute(
        "INSERT INTO quarantine (kind, object_id, payload, reason, quarantined_at_ms)
         VALUES ('change', ?1, ?2, ?3, ?4)",
        params![record.object_id, payload, reason, now],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    Ok(())
}
