//! Change-store API methods on [`VaultManager`].

use automerge::ChangeHash;
use ed25519_dalek::Signer;

use crate::crdt::ManagedDoc;
use crate::store::changes::{
    self, fail_projection_after_change_enabled, ApplyReport, ChangeRecord,
};
use crate::store::integrity::{self, IntegrityReport};
use crate::store::projection::{self, ObjectQuery, QueryPage};
use crate::store::side_file::read_side_file;
use crate::types::{
    Blake3Hash, FilterPredicate, ObjectDoc, ObjectType, PropertyValue, QueryCapability,
};
use crate::vault::{VaultError, VaultManager};

impl VaultManager {
    /// Apply a local edit to an object's Automerge document and append signed changes.
    pub fn apply_local(
        &self,
        object_id: &str,
        edit: impl FnOnce(&mut ManagedDoc) -> Result<(), VaultError>,
    ) -> Result<ObjectDoc, VaultError> {
        let managed = self
            .load_managed_doc(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        self.apply_local_on(managed, edit)
    }

    pub fn apply_remote_changes(
        &self,
        change_list: &[ChangeRecord],
    ) -> Result<ApplyReport, VaultError> {
        let conn = self.indexer.connection();
        let mut report = ApplyReport::default();
        // Group by object for dependency ordering within each object.
        let mut by_object: std::collections::BTreeMap<String, Vec<&ChangeRecord>> =
            std::collections::BTreeMap::new();
        for c in change_list {
            by_object.entry(c.object_id.clone()).or_default().push(c);
        }

        for (object_id, mut records) in by_object {
            records.sort_by_key(|r| (r.created_at_ms, r.hash));

            // Validate and collect new records first (payloads opened to Automerge bytes).
            let mut to_apply: Vec<ChangeRecord> = Vec::new();
            for rec in records {
                if changes::change_exists(conn, &rec.hash)? {
                    report.already_had += 1;
                    continue;
                }
                if let Err(e) = changes::verify_change_signature(rec) {
                    report.rejected.push((rec.hash, e.to_string()));
                    continue;
                }
                let plain =
                    match self.open_payload_bytes(&rec.space_id, &rec.object_id, &rec.payload) {
                        Ok(p) => p,
                        Err(e) => {
                            report.rejected.push((rec.hash, e.to_string()));
                            continue;
                        }
                    };
                match automerge::Change::try_from(plain.as_slice()) {
                    Ok(ch) if ch.hash().0 == rec.hash => {}
                    Ok(_) => {
                        report
                            .rejected
                            .push((rec.hash, "payload hash mismatch".into()));
                        continue;
                    }
                    Err(e) => {
                        report
                            .rejected
                            .push((rec.hash, format!("bad payload: {e}")));
                        continue;
                    }
                }
                let mut opened = (*rec).clone();
                opened.payload = plain;
                to_apply.push(opened);
            }
            if to_apply.is_empty() {
                continue;
            }

            // Start from existing snapshot/changes, or an empty Automerge doc (no local commits).
            let mut am = if let Some((_, doc_bytes)) = changes::load_snapshot(conn, &object_id)? {
                automerge::AutoCommit::load(&doc_bytes)
                    .map_err(|e| VaultError::InvalidInput(format!("load snapshot: {e}")))?
            } else {
                automerge::AutoCommit::new()
            };

            let space_id = to_apply[0].space_id.clone();
            for rec in &to_apply {
                if let Err(e) = changes::apply_change_payload_to_doc(&mut am, &rec.payload) {
                    report.rejected.push((rec.hash, e.to_string()));
                }
            }

            let heads: Vec<[u8; 32]> = am
                .get_heads()
                .into_iter()
                .map(changes::hash_to_bytes)
                .collect();
            let doc_bytes = am.save();
            let mut managed = ManagedDoc::load_from_automerge_bytes(&object_id, &doc_bytes)?;
            if managed.doc.space_id.is_empty() || managed.doc.space_id == "space-personal-vault" {
                // Prefer author-provided space when the doc had no space root yet.
                if !space_id.is_empty() {
                    managed.doc.space_id = space_id;
                }
            }
            self.sign_doc_fields(&mut managed.doc)?;

            let tx = conn
                .unchecked_transaction()
                .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
            for rec in &to_apply {
                if report.rejected.iter().any(|(h, _)| h == &rec.hash) {
                    continue;
                }
                let mut sealed = rec.clone();
                sealed.payload = self.seal_payload_for_record(rec)?;
                changes::insert_change(&tx, &sealed)?;
                report.applied += 1;
            }
            changes::replace_object_heads(&tx, &object_id, &heads)?;
            changes::upsert_snapshot(&tx, &object_id, &heads, &doc_bytes)?;
            upsert_object_on_conn(&tx, &managed.doc)?;
            crate::model::links::refill_links_for_object(&tx, &managed.doc)?;
            let search_payload = crate::search::IndexPayload::from_doc(&managed.doc);
            crate::search::index::upsert_search_row(&tx, &search_payload)?;
            tx.commit()
                .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        }
        Ok(report)
    }

    pub fn object_heads(&self, object_id: &str) -> Result<Vec<[u8; 32]>, VaultError> {
        changes::read_object_heads(self.indexer.connection(), object_id)
    }

    pub fn changes_missing_from(
        &self,
        object_id: &str,
        their_heads: &[[u8; 32]],
    ) -> Result<Vec<ChangeRecord>, VaultError> {
        let mut records =
            changes::changes_missing_from(self.indexer.connection(), object_id, their_heads)?;
        for rec in &mut records {
            rec.payload = self.open_payload_bytes(&rec.space_id, &rec.object_id, &rec.payload)?;
        }
        Ok(records)
    }

    pub fn rebuild_projection(&self) -> Result<usize, VaultError> {
        let conn = self.indexer.connection();
        projection::rebuild_projection(conn, &|doc| self.indexer.upsert_object(doc))
    }

    pub fn query_page(
        &self,
        query: &ObjectQuery,
        capability: Option<&QueryCapability>,
    ) -> Result<QueryPage, VaultError> {
        let mut page =
            projection::query_page_sql(self.indexer.connection(), query, capability, &|row| {
                crate::indexer::SqliteIndexer::row_to_object_doc(row)
            })?;

        // Mirror query_objects template / conversation exclusions.
        let hidden_collection = crate::library::hidden_template_collection_id(&query.space_id);
        let hidden_members: std::collections::HashSet<String> = self
            .indexer
            .list_member_ids(&hidden_collection)?
            .into_iter()
            .collect();
        page.rows.retain(|doc| {
            doc.id != hidden_collection
                && !hidden_members.contains(&doc.id)
                && doc
                    .public_properties
                    .get(crate::library::SYSTEM_ROLE_KEY)
                    .and_then(PropertyValue::as_text)
                    != Some(crate::library::TEMPLATE_COLLECTION_ROLE)
                && doc
                    .public_properties
                    .get(crate::library::SYSTEM_ROLE_KEY)
                    .and_then(PropertyValue::as_text)
                    != Some(crate::vault::SPACE_CONVERSATION_ROLE)
                // Untyped space lists are user-facing: hide schema registry objects.
                && (query.type_filter_active()
                    || !matches!(
                        doc.object_type,
                        ObjectType::TypeObject
                            | ObjectType::PropertyObject
                            | ObjectType::OptionObject
                            | ObjectType::MemberObject
                    ))
        });
        if let Some(capability) = capability {
            crate::sprint24::project_scoped_properties(self, capability, &mut page.rows)?;
        }
        // Adjust total after retain (best-effort; SQL total may include hidden).
        if page.rows.len() < page.total {
            // keep SQL total as authoritative count of matching projection rows
        }
        Ok(page)
    }

    pub fn check_integrity(&self) -> Result<IntegrityReport, VaultError> {
        integrity::check_integrity(self.indexer.connection())
    }

    /// Truncate-checkpoint the WAL (crash / backup helpers and tests).
    pub fn checkpoint_wal(&self) -> Result<(), VaultError> {
        crate::store::crash::checkpoint_wal(self.indexer.connection())
    }

    pub(crate) fn commit_new_managed(
        &self,
        mut managed: ManagedDoc,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_actor(&mut managed);
        let space_id = managed.doc.space_id.clone();
        let object_id = managed.doc.id.clone();
        let changes: Vec<automerge::Change> = managed
            .automerge_mut()
            .get_changes(&[])
            .into_iter()
            .cloned()
            .collect();
        let mut records = Vec::new();
        for ch in &changes {
            records.push(changes::record_from_automerge_change(
                ch,
                &space_id,
                &object_id,
                &self.device_actor_hex(),
                &self.signing_key,
            ));
        }
        managed.sync_doc_from_automerge()?;
        self.persist_records_and_projection(&mut managed, &records)?;
        Ok(managed.doc)
    }

    pub(crate) fn apply_local_on(
        &self,
        mut managed: ManagedDoc,
        edit: impl FnOnce(&mut ManagedDoc) -> Result<(), VaultError>,
    ) -> Result<ObjectDoc, VaultError> {
        self.apply_actor(&mut managed);
        let before_heads: Vec<ChangeHash> = managed.automerge_mut().get_heads();
        edit(&mut managed)?;
        // Capture ids after the edit so moves/renames land on the new space_id.
        let space_id = managed.doc.space_id.clone();
        let object_id = managed.doc.id.clone();
        let new_changes: Vec<automerge::Change> = managed
            .automerge_mut()
            .get_changes(&before_heads)
            .into_iter()
            .cloned()
            .collect();
        let mut records = Vec::new();
        for ch in &new_changes {
            records.push(changes::record_from_automerge_change(
                ch,
                &space_id,
                &object_id,
                &self.device_actor_hex(),
                &self.signing_key,
            ));
        }
        // If the edit produced no new Automerge change (e.g. type-only already committed),
        // still refresh projection from current heads when records empty but doc changed.
        if records.is_empty() {
            if let Some(last) = managed.automerge_mut().get_last_local_change() {
                let rec = changes::record_from_automerge_change(
                    last,
                    &space_id,
                    &object_id,
                    &self.device_actor_hex(),
                    &self.signing_key,
                );
                if !changes::change_exists(self.indexer.connection(), &rec.hash)? {
                    records.push(rec);
                }
            }
        }
        managed.sync_doc_from_automerge()?;
        self.persist_records_and_projection(&mut managed, &records)?;
        Ok(managed.doc)
    }

    fn apply_actor(&self, managed: &mut ManagedDoc) {
        managed.set_actor_bytes(&self.automerge_actor);
    }

    fn persist_records_and_projection(
        &self,
        managed: &mut ManagedDoc,
        records: &[ChangeRecord],
    ) -> Result<(), VaultError> {
        if crate::store::crash::fail_disk_full_enabled() {
            // Refuse before opening a write transaction so the previous
            // projection remains untouched and readable.
            return Err(VaultError::DiskFull);
        }

        let conn = self.indexer.connection();
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

        for rec in records {
            if !changes::change_exists(&tx, &rec.hash)? {
                let mut sealed = rec.clone();
                sealed.payload = self.seal_payload_for_record(rec)?;
                changes::insert_change(&tx, &sealed)?;
            }
        }

        if crate::store::crash::abort_after_change_enabled() {
            // Simulate kill -9 mid-transaction: drop the tx without commit.
            // In-flight uncommitted changes are lost by design.
            return Err(VaultError::InvalidInput(
                "injected abort after change insert (uncommitted lost by design)".into(),
            ));
        }

        if fail_projection_after_change_enabled() {
            // Roll back by not committing — simulate projection failure after change insert.
            return Err(VaultError::InvalidInput(
                "injected projection failure after change insert".into(),
            ));
        }

        let heads: Vec<[u8; 32]> = managed
            .automerge_mut()
            .get_heads()
            .into_iter()
            .map(changes::hash_to_bytes)
            .collect();
        let doc_bytes = managed.automerge_mut().save();
        managed.doc.automerge_bytes = doc_bytes.clone();
        self.sign_doc_fields(&mut managed.doc)?;

        changes::replace_object_heads(&tx, &managed.doc.id, &heads)?;
        changes::upsert_snapshot(&tx, &managed.doc.id, &heads, &doc_bytes)?;
        upsert_object_on_conn(&tx, &managed.doc)?;
        crate::model::links::refill_links_for_object(&tx, &managed.doc)?;
        let search_payload = crate::search::IndexPayload::from_doc(&managed.doc);
        crate::search::index::upsert_search_row(&tx, &search_payload)?;
        tx.commit()
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        Ok(())
    }

    pub(crate) fn sign_doc_fields(&self, doc: &mut ObjectDoc) -> Result<(), VaultError> {
        doc.author_pubkey = self.public_key_hex.clone();
        let digest = Blake3Hash::from_bytes(&serde_json::to_vec(&doc.public_properties)?);
        let sig = self.signing_key.sign(digest.as_str().as_bytes());
        doc.signature = hex::encode(sig.to_bytes());
        Ok(())
    }

    pub(crate) fn load_managed_doc(
        &self,
        object_id: &str,
    ) -> Result<Option<ManagedDoc>, VaultError> {
        let conn = self.indexer.connection();
        if let Some(managed) = projection::load_managed_from_store(conn, object_id)? {
            return Ok(Some(managed));
        }
        // Legacy .am import.
        let am_path = self
            .data_dir
            .join("automerge")
            .join(format!("{object_id}.am"));
        if am_path.exists() {
            let key = self.side_key();
            let bytes = read_side_file(key.as_ref(), "automerge", &am_path)?.unwrap_or_default();
            projection::import_legacy_am_file(conn, object_id, &bytes)?;
            if let Some(managed) = projection::load_managed_from_store(conn, object_id)? {
                // Overlay metadata from projection row when present.
                if let Some(row) = self.indexer.get_object(object_id)? {
                    let mut managed = managed;
                    managed.doc.object_type = row.object_type;
                    managed.doc.visibility = row.visibility;
                    managed.doc.created_at = row.created_at;
                    managed.doc.space_id = row.space_id;
                    return Ok(Some(managed));
                }
                return Ok(Some(managed));
            }
        }
        // Fall back to projection automerge_bytes.
        if let Some(row) = self.indexer.get_object(object_id)? {
            if !row.automerge_bytes.is_empty() {
                let mut managed =
                    ManagedDoc::load_from_automerge_bytes(object_id, &row.automerge_bytes)?;
                managed.doc.object_type = row.object_type.clone();
                managed.doc.visibility = row.visibility.clone();
                managed.doc.space_id = row.space_id.clone();
                managed.doc.created_at = row.created_at;
                managed.doc.public_properties = row.public_properties.clone();
                managed.doc.private_properties = row.private_properties.clone();
                // Seed snapshot from legacy bytes.
                let heads: Vec<[u8; 32]> = managed
                    .automerge_mut()
                    .get_heads()
                    .into_iter()
                    .map(changes::hash_to_bytes)
                    .collect();
                let doc_bytes = managed.automerge_mut().save();
                changes::upsert_snapshot(conn, object_id, &heads, &doc_bytes)?;
                changes::replace_object_heads(conn, object_id, &heads)?;
                return Ok(Some(managed));
            }
            // Last resort: rebuild ManagedDoc from ObjectDoc property maps.
            let mut managed = ManagedDoc::new(
                row.id.clone(),
                row.space_id.clone(),
                row.object_type.clone(),
                row.visibility.clone(),
            )?;
            for (k, v) in row.public_properties {
                managed.set_property(false, k, v)?;
            }
            for (k, v) in row.private_properties {
                managed.set_property(true, k, v)?;
            }
            managed.doc.created_at = row.created_at;
            return Ok(Some(managed));
        }
        Ok(None)
    }

    pub(crate) fn sync_doc_into_managed(
        managed: &mut ManagedDoc,
        desired: &ObjectDoc,
    ) -> Result<(), VaultError> {
        if managed.doc.space_id != desired.space_id {
            managed.set_space_id(desired.space_id.clone())?;
        }
        if managed.doc.object_type != desired.object_type {
            managed.set_object_type(desired.object_type.clone())?;
        }
        for (k, v) in &desired.public_properties {
            if managed.doc.public_properties.get(k) != Some(v) {
                managed.set_property(false, k.clone(), v.clone())?;
            }
        }
        for (k, v) in &desired.private_properties {
            if managed.doc.private_properties.get(k) != Some(v) {
                managed.set_property(true, k.clone(), v.clone())?;
            }
        }
        // Removals: clear properties that disappeared.
        let pub_keys: Vec<String> = managed.doc.public_properties.keys().cloned().collect();
        for k in pub_keys {
            if !desired.public_properties.contains_key(&k)
                && !desired.private_properties.contains_key(&k)
            {
                // Represent deletion as empty text for CRDT purposes.
                managed.set_property(false, k, PropertyValue::Text(String::new()))?;
            }
        }
        Ok(())
    }

    pub(crate) fn import_all_legacy_am_files(&self) -> Result<(), VaultError> {
        let am_dir = self.data_dir.join("automerge");
        if !am_dir.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(am_dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(id) = name.strip_suffix(".am") {
                if changes::load_snapshot(self.indexer.connection(), id)?.is_none() {
                    let key = self.side_key();
                    let bytes = read_side_file(key.as_ref(), "automerge", &entry.path())?
                        .unwrap_or_default();
                    projection::import_legacy_am_file(self.indexer.connection(), id, &bytes)?;
                }
            }
        }
        Ok(())
    }
}

fn upsert_object_on_conn(conn: &rusqlite::Connection, doc: &ObjectDoc) -> Result<(), VaultError> {
    let object_type_json = serde_json::to_string(&doc.object_type)?;
    let visibility_json = serde_json::to_string(&doc.visibility)?;
    let public_json = serde_json::to_string(&doc.public_properties)?;
    let private_json = serde_json::to_string(&doc.private_properties)?;
    conn.execute(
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
        rusqlite::params![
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
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;

    // Refresh property links similar to indexer.upsert_object.
    conn.execute(
        "DELETE FROM property_links WHERE source_id = ?1",
        rusqlite::params![doc.id],
    )
    .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
    for (key, value) in doc
        .public_properties
        .iter()
        .chain(doc.private_properties.iter())
    {
        if let PropertyValue::Object(target) = value {
            conn.execute(
                "INSERT OR IGNORE INTO property_links (source_id, property_key, target_id, space_id)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![doc.id, key, target, doc.space_id],
            )
            .map_err(|e| VaultError::InvalidInput(e.to_string()))?;
        }
    }
    Ok(())
}

/// Build an [`ObjectQuery`] for the legacy one-type `query_objects` signature.
pub fn object_query_from_legacy(
    space_id: &str,
    object_type: Option<&ObjectType>,
    property_filters: &[FilterPredicate],
) -> ObjectQuery {
    let mut query = ObjectQuery::in_space(space_id).with_filters(property_filters.to_vec());
    if let Some(object_type) = object_type {
        query = query.with_type(object_type.clone());
    }
    query
}
