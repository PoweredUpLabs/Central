//! Envelope export/import, space digests, and account-space helpers (sprint 42).

use std::collections::HashMap;

use vault_keys::{derive_space_keys, unwrap_space_keys, wrap_space_keys, DeviceCertificate};

use crate::store::account::{
    encode_device_cert, heads_digest, verify_envelope_signature, Envelope, ACCOUNT_SPACE_ID,
};
use crate::store::changes::{self, ApplyReport, ChangeRecord};
use crate::store::seal::{
    is_sealed_disk_payload, maybe_open_with_read_key, open_change_payload, seal_change_payload,
};
use crate::types::{ObjectType, PropertyValue, QueryCapability, SpaceConfig, Visibility};
use crate::vault::{derive_ucan_root_cid, VaultError, VaultManager};

impl VaultManager {
    pub fn crypto(&self) -> Option<&crate::store::account::VaultCryptoState> {
        self.crypto.as_ref()
    }

    /// Space read/routing keys for sealing file bytes and change payloads.
    pub fn space_keys_for(&self, space_id: &str) -> Option<vault_keys::SpaceKeys> {
        self.crypto().and_then(|c| c.space_keys_for(space_id))
    }

    /// Central Network vault ID for this open vault (`ENG.NET.110.201.COR`).
    pub fn central_network_vault_id(&self) -> Result<String, VaultError> {
        self.crypto()
            .map(|c| c.central_network_vault_id())
            .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))
    }

    /// Account verifying key bytes (32).
    pub fn account_public_bytes(&self) -> Result<[u8; 32], VaultError> {
        self.crypto()
            .map(|c| c.account_signing.verifying_key().to_bytes())
            .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))
    }

    /// Device certificate bytes (104).
    pub fn device_certificate_bytes(&self) -> Result<Vec<u8>, VaultError> {
        self.crypto()
            .map(|c| encode_device_cert(&c.device_cert))
            .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))
    }

    /// Sign a sync-node challenge nonce with this device key (sprint 46).
    pub fn sign_device_challenge(&self, nonce: &[u8; 32]) -> Result<Vec<u8>, VaultError> {
        use ed25519_dalek::Signer;
        let crypto = self
            .crypto()
            .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))?;
        Ok(crypto.device_signing.sign(nonce).to_bytes().to_vec())
    }

    /// Reveal the BIP-39 recovery phrase from the sibling sealed store (proof / settings).
    pub fn recovery_phrase_words(&self) -> Result<String, VaultError> {
        if let Some(notice) = self
            .crypto()
            .and_then(|c| c.generated_phrase_notice.clone())
        {
            return Ok(notice);
        }
        if let Some(phrase) = self.session_phrase() {
            return Ok(phrase.words());
        }
        let store = crate::key_choice::open_secret_store(&self.data_dir, None)?;
        let phrase = vault_keys::reveal_account_phrase(&store)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        Ok(phrase.words())
    }

    pub(crate) fn device_actor_hex(&self) -> String {
        match self.crypto() {
            Some(c) => c.device_public_hex(),
            None => self.public_key_hex.clone(),
        }
    }

    /// Export sealed envelopes for changes the peer lacks.
    pub fn export_envelopes(
        &self,
        space_id: &str,
        object_id: &str,
        have_heads: &[[u8; 32]],
    ) -> Result<Vec<Envelope>, VaultError> {
        let missing = self.changes_missing_from(object_id, have_heads)?;
        let keys = self
            .crypto()
            .and_then(|c| c.space_keys_for(space_id))
            .ok_or_else(|| VaultError::InvalidInput("no space keys for export".into()))?;
        let mut out = Vec::new();
        for mut rec in missing {
            if rec.space_id != space_id {
                continue;
            }
            // changes_missing_from returns opened (plaintext) payloads.
            let sealed = seal_change_payload(
                &keys.read_key,
                &keys.key_id,
                &rec.space_id,
                &rec.object_id,
                &rec.payload,
            );
            let _ = &mut rec;
            let device_cert = encode_device_cert(
                &self
                    .crypto()
                    .map(|c| c.device_cert.clone())
                    .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))?,
            );
            out.push(Envelope {
                hash: rec.hash,
                space_id: rec.space_id,
                object_id: rec.object_id,
                deps: rec.deps,
                actor: rec.actor,
                key_id: keys.key_id,
                created_at_ms: rec.created_at_ms,
                sealed_payload: sealed,
                signature: rec.signature,
                device_cert,
            });
        }
        Ok(out)
    }

    /// Trust a peer device certificate for this account (Hello / bootstrap).
    pub fn register_device_certificate(&self, cert_bytes: &[u8]) -> Result<(), VaultError> {
        let crypto = self
            .crypto()
            .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))?;
        let cert = crate::store::account::decode_device_cert(cert_bytes)?;
        vault_keys::verify_device(&crypto.account_signing.verifying_key(), &cert)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let device_id = format!("device-{}", hex::encode(&cert.device_public[..16]));
        let _ = self.ensure_account_space();
        if self.get_object(&device_id)?.is_none() {
            self.create_object_with_id(
                &device_id,
                ACCOUNT_SPACE_ID,
                ObjectType::Custom("system/device".into()),
                "Peer device",
                None,
            )?;
        }
        self.set_property_value(
            &device_id,
            "public_key",
            PropertyValue::Text(hex::encode(cert.device_public)),
            true,
        )?;
        self.set_property_value(
            &device_id,
            "certificate",
            PropertyValue::Text(hex::encode(cert_bytes)),
            true,
        )?;
        self.set_property_value(&device_id, "revoked", PropertyValue::Boolean(false), true)?;
        Ok(())
    }

    /// Import sealed envelopes after verifying signature and device certificate.
    pub fn import_envelopes(&self, envelopes: &[Envelope]) -> Result<ApplyReport, VaultError> {
        let crypto = self
            .crypto()
            .ok_or_else(|| VaultError::InvalidInput("vault has no crypto state".into()))?;
        let account_vk = crypto.account_signing.verifying_key();
        let mut records = Vec::new();
        let mut report = ApplyReport::default();

        let mut allowed: HashMap<String, DeviceCertificate> = HashMap::new();
        allowed.insert(crypto.device_public_hex(), crypto.device_cert.clone());
        for cert in self.load_account_device_certs()? {
            allowed.insert(hex::encode(cert.device_public), cert);
        }

        for env in envelopes {
            if let Err(e) = verify_envelope_signature(env) {
                report.rejected.push((env.hash, e.to_string()));
                continue;
            }
            // Bootstrap: accept a well-formed cert carried on the envelope.
            if !allowed.contains_key(&env.actor) && !env.device_cert.is_empty() {
                if let Ok(cert) = crate::store::account::decode_device_cert(&env.device_cert) {
                    if vault_keys::verify_device(&account_vk, &cert).is_ok()
                        && hex::encode(cert.device_public) == env.actor
                    {
                        allowed.insert(env.actor.clone(), cert);
                    }
                }
            }
            let Some(cert) = allowed.get(&env.actor) else {
                report
                    .rejected
                    .push((env.hash, "unknown or uncertified device".into()));
                continue;
            };
            if vault_keys::verify_device(&account_vk, cert).is_err() {
                report
                    .rejected
                    .push((env.hash, "device certificate invalid".into()));
                continue;
            }
            if self.device_is_revoked(&env.actor)? {
                report.rejected.push((env.hash, "device revoked".into()));
                continue;
            }
            let Some(read_key) = crypto.read_key_for_space(&env.space_id) else {
                report
                    .rejected
                    .push((env.hash, "missing space read key".into()));
                continue;
            };
            let plain = match open_change_payload(
                &read_key,
                &env.space_id,
                &env.object_id,
                &env.sealed_payload,
            ) {
                Ok(p) => p,
                Err(e) => {
                    report.rejected.push((env.hash, e.to_string()));
                    continue;
                }
            };
            records.push(ChangeRecord {
                hash: env.hash,
                space_id: env.space_id.clone(),
                object_id: env.object_id.clone(),
                deps: env.deps.clone(),
                actor: env.actor.clone(),
                created_at_ms: env.created_at_ms,
                payload: plain,
                signature: env.signature.clone(),
            });
        }
        let applied = self.apply_remote_changes(&records)?;
        report.applied += applied.applied;
        report.already_had += applied.already_had;
        report.rejected.extend(applied.rejected);
        Ok(report)
    }

    /// Page of `(object_id, heads_digest)` for a space.
    pub fn space_digest(
        &self,
        space_id: &str,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<(String, [u8; 32])>, VaultError> {
        let conn = self.indexer.connection();
        let mut stmt = conn
            .prepare(
                "SELECT DISTINCT object_id FROM changes WHERE space_id = ?1 ORDER BY object_id",
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let ids: Vec<String> = stmt
            .query_map(rusqlite::params![space_id], |row| row.get(0))
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let page: Vec<String> = ids.into_iter().skip(offset).take(limit).collect();
        let mut out = Vec::new();
        for oid in page {
            let heads = changes::read_object_heads(conn, &oid)?;
            out.push((oid, heads_digest(&heads)));
        }
        Ok(out)
    }

    /// Seals change payloads written with the old cipher again with AES-256-GCM.
    /// Each payload is opened first and replaced in one transaction; a payload that
    /// can't be opened (its Space key isn't here yet) is left as it is.
    pub(crate) fn reseal_legacy_payloads(&self) -> Result<usize, VaultError> {
        let Some(crypto) = self.crypto() else {
            return Ok(0);
        };
        let conn = self.indexer.connection();
        let map = |e: rusqlite::Error| VaultError::InvalidInput(e.to_string());
        let rows: Vec<(Vec<u8>, String, String, Vec<u8>)> = {
            let mut stmt = conn
                .prepare("SELECT hash, space_id, object_id, payload FROM changes WHERE substr(payload, 1, 4) = X'43343253'")
                .map_err(map)?;
            let rows = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
                .map_err(map)?;
            rows.collect::<Result<_, _>>().map_err(map)?
        };
        let mut done = 0;
        let tx = conn.unchecked_transaction().map_err(map)?;
        for (hash, space_id, object_id, payload) in rows {
            let Some(read) = crypto.read_key_for_space(&space_id) else {
                continue;
            };
            let Ok(Some(new)) =
                crate::store::seal::reseal_legacy_payload(&read, &space_id, &object_id, &payload)
            else {
                continue;
            };
            tx.execute(
                "UPDATE changes SET payload = ?1 WHERE hash = ?2",
                rusqlite::params![new, hash],
            )
            .map_err(map)?;
            done += 1;
        }
        tx.commit().map_err(map)?;
        Ok(done)
    }

    pub(crate) fn seal_payload_for_record(
        &self,
        rec: &ChangeRecord,
    ) -> Result<Vec<u8>, VaultError> {
        if is_sealed_disk_payload(&rec.payload) {
            return Ok(rec.payload.clone());
        }
        match self.crypto().and_then(|c| c.space_keys_for(&rec.space_id)) {
            Some(k) => Ok(seal_change_payload(
                &k.read_key,
                &k.key_id,
                &rec.space_id,
                &rec.object_id,
                &rec.payload,
            )),
            None => Ok(rec.payload.clone()),
        }
    }

    pub(crate) fn open_payload_bytes(
        &self,
        space_id: &str,
        object_id: &str,
        disk: &[u8],
    ) -> Result<Vec<u8>, VaultError> {
        let read = self.crypto().and_then(|c| c.read_key_for_space(space_id));
        maybe_open_with_read_key(read.as_ref(), space_id, object_id, disk)
    }

    pub(crate) fn ensure_account_space(&self) -> Result<(), VaultError> {
        let crypto = match self.crypto() {
            Some(c) => c,
            None => return Ok(()),
        };
        let spaces = self.indexer.list_spaces()?;
        if !spaces.iter().any(|s| s.space_id == ACCOUNT_SPACE_ID) {
            let cfg = SpaceConfig {
                space_id: ACCOUNT_SPACE_ID.to_string(),
                name: "Account".to_string(),
                visibility: Visibility::Private,
                owner_pubkey: self.public_key_hex.clone(),
                ucan_root_cid: derive_ucan_root_cid(&self.public_key_hex, ACCOUNT_SPACE_ID),
                relay_url: None,
                installed_packs: Vec::new(),
            };
            self.indexer.upsert_space(&cfg)?;
        }
        crypto.insert_space_keys(ACCOUNT_SPACE_ID, crypto.account_space_keys());

        let device_id = format!("device-{}", &crypto.device_public_hex()[..16]);
        if self.get_object(&device_id)?.is_none() {
            self.create_object_with_id(
                &device_id,
                ACCOUNT_SPACE_ID,
                ObjectType::Custom("system/device".into()),
                "This device",
                None,
            )?;
            self.set_property_value(
                &device_id,
                "public_key",
                PropertyValue::Text(crypto.device_public_hex()),
                true,
            )?;
            self.set_property_value(
                &device_id,
                "certificate",
                PropertyValue::Text(hex::encode(encode_device_cert(&crypto.device_cert))),
                true,
            )?;
            self.set_property_value(&device_id, "revoked", PropertyValue::Boolean(false), true)?;
        }
        Ok(())
    }

    pub(crate) fn ensure_space_keys_for_all_spaces(&self) -> Result<(), VaultError> {
        let crypto = match self.crypto() {
            Some(c) => c,
            None => return Ok(()),
        };
        for space in self.indexer.list_spaces()? {
            if space.space_id == ACCOUNT_SPACE_ID {
                continue;
            }
            if crypto.space_keys_for(&space.space_id).is_some() {
                continue;
            }
            if let Some(keys) = self.load_wrapped_space_keys(&space.space_id)? {
                crypto.insert_space_keys(&space.space_id, keys);
                continue;
            }
            let account = crypto.account_keys();
            let keys = derive_space_keys(&account, &space.space_id);
            let wrapped = wrap_space_keys(&account, &keys);
            self.upsert_space_record(&space.space_id, &space.name, &wrapped)?;
            crypto.insert_space_keys(&space.space_id, keys);
        }
        self.run_seal_migration_4201()?;
        Ok(())
    }

    pub(crate) fn register_space_keys(&self, space_id: &str, name: &str) -> Result<(), VaultError> {
        let crypto = match self.crypto() {
            Some(c) => c,
            None => return Ok(()),
        };
        if space_id == ACCOUNT_SPACE_ID {
            return Ok(());
        }
        if crypto.space_keys_for(space_id).is_some() {
            return Ok(());
        }
        let account = crypto.account_keys();
        let keys = derive_space_keys(&account, space_id);
        let wrapped = wrap_space_keys(&account, &keys);
        self.upsert_space_record(space_id, name, &wrapped)?;
        crypto.insert_space_keys(space_id, keys);
        Ok(())
    }

    fn upsert_space_record(
        &self,
        space_id: &str,
        name: &str,
        wrapped: &[u8],
    ) -> Result<(), VaultError> {
        let record_id = format!("space-record-{space_id}");
        if self.get_object(&record_id)?.is_none() {
            // Account space must exist first.
            let _ = self.ensure_account_space();
            self.create_object_with_id(
                &record_id,
                ACCOUNT_SPACE_ID,
                ObjectType::Custom("system/space-record".into()),
                name,
                None,
            )?;
        }
        self.set_property_value(
            &record_id,
            "space_id",
            PropertyValue::Text(space_id.to_string()),
            true,
        )?;
        self.set_property_value(
            &record_id,
            "wrapped_keys",
            PropertyValue::Text(hex::encode(wrapped)),
            true,
        )?;
        Ok(())
    }

    fn load_wrapped_space_keys(
        &self,
        space_id: &str,
    ) -> Result<Option<vault_keys::SpaceKeys>, VaultError> {
        let crypto = match self.crypto() {
            Some(c) => c,
            None => return Ok(None),
        };
        let record_id = format!("space-record-{space_id}");
        let Some(doc) = self.get_object(&record_id)? else {
            return Ok(None);
        };
        let Some(hex_wrapped) = doc
            .public_properties
            .get("wrapped_keys")
            .and_then(PropertyValue::as_text)
        else {
            return Ok(None);
        };
        let wrapped = hex::decode(hex_wrapped)?;
        let account = crypto.account_keys();
        let keys = unwrap_space_keys(&account, &wrapped)
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        Ok(Some(keys))
    }

    fn load_account_device_certs(&self) -> Result<Vec<DeviceCertificate>, VaultError> {
        let docs = self.query_objects(
            ACCOUNT_SPACE_ID,
            Some(&ObjectType::Custom("system/device".into())),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        let mut out = Vec::new();
        for doc in docs {
            let revoked = matches!(
                doc.public_properties.get("revoked"),
                Some(PropertyValue::Boolean(true))
            );
            if revoked {
                continue;
            }
            if let Some(hex_cert) = doc
                .public_properties
                .get("certificate")
                .and_then(PropertyValue::as_text)
            {
                if let Ok(bytes) = hex::decode(hex_cert) {
                    if let Ok(cert) = crate::store::account::decode_device_cert(&bytes) {
                        out.push(cert);
                    }
                }
            }
        }
        Ok(out)
    }

    fn device_is_revoked(&self, actor_hex: &str) -> Result<bool, VaultError> {
        let docs = self.query_objects(
            ACCOUNT_SPACE_ID,
            Some(&ObjectType::Custom("system/device".into())),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        for doc in docs {
            let pk = doc
                .public_properties
                .get("public_key")
                .and_then(PropertyValue::as_text)
                .unwrap_or("");
            if pk == actor_hex {
                return Ok(matches!(
                    doc.public_properties.get("revoked"),
                    Some(PropertyValue::Boolean(true))
                ));
            }
        }
        Ok(false)
    }

    /// Reload space keys from the account space after a sync (new spaces).
    pub fn refresh_space_keys_from_account(&self) -> Result<(), VaultError> {
        let crypto = match self.crypto() {
            Some(c) => c,
            None => return Ok(()),
        };
        let docs = self.query_objects(
            ACCOUNT_SPACE_ID,
            Some(&ObjectType::Custom("system/space-record".into())),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        for doc in docs {
            let Some(space_id) = doc
                .public_properties
                .get("space_id")
                .and_then(PropertyValue::as_text)
            else {
                continue;
            };
            if let Some(keys) = self.load_wrapped_space_keys(space_id)? {
                crypto.insert_space_keys(space_id, keys);
            }
            if self
                .indexer
                .list_spaces()?
                .iter()
                .all(|s| s.space_id != space_id)
            {
                let name = doc.title().to_string();
                let cfg = SpaceConfig {
                    space_id: space_id.to_string(),
                    name,
                    visibility: Visibility::Private,
                    owner_pubkey: self.public_key_hex.clone(),
                    ucan_root_cid: derive_ucan_root_cid(&self.public_key_hex, space_id),
                    relay_url: None,
                    installed_packs: Vec::new(),
                };
                self.indexer.upsert_space(&cfg)?;
            }
        }
        Ok(())
    }

    pub(crate) fn run_seal_migration_4201(&self) -> Result<(), VaultError> {
        let conn = self.indexer.connection();
        let pending: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='sprint42_seal_pending'",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if pending == 0 {
            return Ok(());
        }
        let done: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sprint42_seal_pending WHERE ready = 0",
                [],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if done > 0 {
            return Ok(());
        }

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
                Ok(ChangeRecord {
                    hash,
                    space_id: row.get(1)?,
                    object_id: row.get(2)?,
                    deps: changes::split_deps(&deps_blob).map_err(|e| {
                        rusqlite::Error::ToSqlConversionFailure(Box::new(std::io::Error::other(
                            e.to_string(),
                        )))
                    })?,
                    actor: row.get(4)?,
                    created_at_ms: row.get(5)?,
                    payload: row.get(6)?,
                    signature: row.get(7)?,
                })
            })
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        let records: Vec<ChangeRecord> = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        drop(stmt);

        let tx = conn
            .unchecked_transaction()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        for rec in &records {
            if is_sealed_disk_payload(&rec.payload) {
                continue;
            }
            let sealed = self.seal_payload_for_record(rec)?;
            if sealed == rec.payload {
                continue;
            }
            tx.execute(
                "UPDATE changes SET payload = ?1 WHERE hash = ?2",
                rusqlite::params![sealed, rec.hash.as_slice()],
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        }
        tx.execute("UPDATE sprint42_seal_pending SET ready = 0", [])
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        tx.commit()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        Ok(())
    }
}
