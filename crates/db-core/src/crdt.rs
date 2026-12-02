use crate::types::{ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId, Visibility};
use automerge::{
    transaction::Transactable, AutoCommit, ObjId, ObjType, ReadDoc, ScalarValue, Value,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub const COMPACTION_MUTATION_THRESHOLD: usize = 100;

#[derive(Debug, Error)]
pub enum CrdtError {
    #[error("automerge error: {0}")]
    Automerge(#[from] automerge::AutomergeError),
    #[error("property serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConflictNotification {
    pub object_id: ObjectId,
    pub property_key: String,
    pub is_private: bool,
    pub branches: Vec<PropertyValue>,
}

/// Wraps an `ObjectDoc` and its underlying `automerge::AutoCommit` CRDT state,
/// enforcing the 100-mutation `save_and_compact()` guardrail and preserving
/// concurrent scalar conflicts in `PropertyValue::MultiValueConflict`.
pub struct ManagedDoc {
    pub doc: ObjectDoc,
    automerge: AutoCommit,
    public_map_id: ObjId,
    private_map_id: ObjId,
    blocks_list_id: ObjId,
    change_count_since_compact: usize,
    compaction_count: usize,
    uncompacted_history_bytes: Vec<u8>,
    conflict_events: Vec<ConflictNotification>,
}

impl ManagedDoc {
    pub fn new(
        id: impl Into<ObjectId>,
        space_id: impl Into<SpaceId>,
        object_type: ObjectType,
        visibility: Visibility,
    ) -> Result<Self, CrdtError> {
        let mut automerge = AutoCommit::new();
        let public_map_id = automerge.put_object(automerge::ROOT, "public_props", ObjType::Map)?;
        let private_map_id =
            automerge.put_object(automerge::ROOT, "private_props", ObjType::Map)?;
        let blocks_list_id = automerge.put_object(automerge::ROOT, "blocks", ObjType::List)?;
        automerge.commit();

        let mut object_doc = ObjectDoc::new(id, space_id, object_type, visibility);
        let initial_bytes = automerge.save();
        object_doc.automerge_bytes = initial_bytes.clone();

        Ok(Self {
            doc: object_doc,
            automerge,
            public_map_id,
            private_map_id,
            blocks_list_id,
            change_count_since_compact: 0,
            compaction_count: 0,
            uncompacted_history_bytes: initial_bytes,
            conflict_events: Vec::new(),
        })
    }

    pub fn with_actor_id(mut self, actor_bytes: &[u8]) -> Self {
        self.automerge
            .set_actor(automerge::ActorId::from(actor_bytes));
        self
    }

    pub fn change_count_since_compact(&self) -> usize {
        self.change_count_since_compact
    }

    pub fn compaction_count(&self) -> usize {
        self.compaction_count
    }

    pub fn uncompacted_byte_len(&self) -> usize {
        self.uncompacted_history_bytes.len()
    }

    pub fn take_conflict_notifications(&mut self) -> Vec<ConflictNotification> {
        std::mem::take(&mut self.conflict_events)
    }

    /// Sets a property in either the `public_properties` or `private_properties` bucket.
    /// Automatically compacts when incremental mutations reach `COMPACTION_MUTATION_THRESHOLD` (100).
    pub fn set_property(
        &mut self,
        is_private: bool,
        key: impl Into<String>,
        value: PropertyValue,
    ) -> Result<(), CrdtError> {
        let key = key.into();
        let encoded = serde_json::to_string(&value)?;
        let map_id = if is_private {
            &self.private_map_id
        } else {
            &self.public_map_id
        };

        self.automerge.put(map_id, key.as_str(), encoded.as_str())?;
        self.automerge.commit();

        if is_private {
            self.doc.private_properties.insert(key, value);
        } else {
            self.doc.public_properties.insert(key, value);
        }
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();

        self.record_mutation_and_maybe_compact()
    }

    /// Records a block edit inside the document's Automerge block list.
    /// Automatically compacts when incremental mutations reach `COMPACTION_MUTATION_THRESHOLD` (100).
    pub fn record_block_edit(
        &mut self,
        block_index: usize,
        content: &str,
    ) -> Result<(), CrdtError> {
        let len = self.automerge.length(&self.blocks_list_id);
        if block_index >= len {
            self.automerge.insert(&self.blocks_list_id, len, content)?;
        } else {
            self.automerge
                .put(&self.blocks_list_id, block_index, content)?;
        }
        self.automerge.commit();
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();

        self.record_mutation_and_maybe_compact()
    }

    fn record_mutation_and_maybe_compact(&mut self) -> Result<(), CrdtError> {
        let incremental = self.automerge.save_incremental();
        self.uncompacted_history_bytes
            .extend_from_slice(&incremental);
        self.change_count_since_compact += 1;

        if self.change_count_since_compact >= COMPACTION_MUTATION_THRESHOLD {
            self.save_and_compact()?;
        } else {
            self.doc.automerge_bytes = self.automerge.save();
        }
        Ok(())
    }

    /// Squashes intermediate micro-commits into a clean, compacted Automerge snapshot
    /// containing only the latest materialized properties and blocks, resetting `change_count_since_compact`.
    pub fn save_and_compact(&mut self) -> Result<Vec<u8>, CrdtError> {
        let current_blocks = self.read_blocks_snapshot()?;

        let mut clean = AutoCommit::new();
        clean.set_actor(self.automerge.get_actor().clone());
        let public_map_id = clean.put_object(automerge::ROOT, "public_props", ObjType::Map)?;
        let private_map_id = clean.put_object(automerge::ROOT, "private_props", ObjType::Map)?;
        let blocks_list_id = clean.put_object(automerge::ROOT, "blocks", ObjType::List)?;

        for (k, v) in &self.doc.public_properties {
            let encoded = serde_json::to_string(v)?;
            clean.put(&public_map_id, k.as_str(), encoded.as_str())?;
        }
        for (k, v) in &self.doc.private_properties {
            let encoded = serde_json::to_string(v)?;
            clean.put(&private_map_id, k.as_str(), encoded.as_str())?;
        }
        for (idx, text) in current_blocks.iter().enumerate() {
            clean.insert(&blocks_list_id, idx, text.as_str())?;
        }
        clean.commit();

        let compacted_bytes = clean.save();
        self.automerge = clean;
        self.public_map_id = public_map_id;
        self.private_map_id = private_map_id;
        self.blocks_list_id = blocks_list_id;
        self.change_count_since_compact = 0;
        self.compaction_count += 1;
        self.doc.automerge_bytes = compacted_bytes.clone();

        Ok(compacted_bytes)
    }

    /// Forks this `ManagedDoc` with a distinct actor ID to simulate or execute offline concurrent edits.
    pub fn fork_with_actor(&mut self, actor_bytes: &[u8]) -> Result<Self, CrdtError> {
        let mut forked_am = self.automerge.fork();
        forked_am.set_actor(automerge::ActorId::from(actor_bytes));
        let public_map_id = match forked_am.get(automerge::ROOT, "public_props")? {
            Some((Value::Object(ObjType::Map), id)) => id,
            _ => forked_am.put_object(automerge::ROOT, "public_props", ObjType::Map)?,
        };
        let private_map_id = match forked_am.get(automerge::ROOT, "private_props")? {
            Some((Value::Object(ObjType::Map), id)) => id,
            _ => forked_am.put_object(automerge::ROOT, "private_props", ObjType::Map)?,
        };
        let blocks_list_id = match forked_am.get(automerge::ROOT, "blocks")? {
            Some((Value::Object(ObjType::List), id)) => id,
            _ => forked_am.put_object(automerge::ROOT, "blocks", ObjType::List)?,
        };

        let saved = forked_am.save();
        Ok(Self {
            doc: self.doc.clone(),
            automerge: forked_am,
            public_map_id,
            private_map_id,
            blocks_list_id,
            change_count_since_compact: 0,
            compaction_count: 0,
            uncompacted_history_bytes: saved,
            conflict_events: Vec::new(),
        })
    }

    /// Merges a remote `ManagedDoc` into `self` without destructive Last-Write-Wins.
    /// Any concurrent edits to the same scalar property are captured in `PropertyValue::MultiValueConflict`
    /// and emitted as `ConflictNotification` events for Pepper AI mediation.
    pub fn merge_remote(
        &mut self,
        remote: &mut ManagedDoc,
    ) -> Result<Vec<ConflictNotification>, CrdtError> {
        self.automerge.merge(&mut remote.automerge)?;

        let mut emitted = Vec::new();
        let (public_props, mut pub_conflicts) =
            self.extract_map_with_conflicts(&self.public_map_id, false)?;
        let (private_props, mut priv_conflicts) =
            self.extract_map_with_conflicts(&self.private_map_id, true)?;

        self.doc.public_properties = public_props;
        self.doc.private_properties = private_props;
        self.doc.automerge_bytes = self.automerge.save();
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();

        emitted.append(&mut pub_conflicts);
        emitted.append(&mut priv_conflicts);
        self.conflict_events.extend(emitted.clone());

        Ok(emitted)
    }

    /// Resolves a `MultiValueConflict` on `property_key` by writing the user- or Pepper-chosen winner.
    pub fn resolve_conflict(
        &mut self,
        is_private: bool,
        property_key: &str,
        chosen_value: PropertyValue,
    ) -> Result<(), CrdtError> {
        self.set_property(is_private, property_key.to_string(), chosen_value)
    }

    fn extract_map_with_conflicts(
        &self,
        map_id: &ObjId,
        is_private: bool,
    ) -> Result<(BTreeMap<String, PropertyValue>, Vec<ConflictNotification>), CrdtError> {
        let mut props = BTreeMap::new();
        let mut conflicts = Vec::new();

        for key in self.automerge.keys(map_id) {
            let all_values = self.automerge.get_all(map_id, key.as_str())?;
            let mut decoded_branches = Vec::new();
            for (val, _) in all_values {
                if let Value::Scalar(s) = val {
                    if let ScalarValue::Str(json_str) = s.as_ref() {
                        if let Ok(parsed) = serde_json::from_str::<PropertyValue>(json_str) {
                            if !decoded_branches.contains(&parsed) {
                                decoded_branches.push(parsed);
                            }
                        }
                    }
                }
            }

            if decoded_branches.len() > 1 {
                // Sort deterministically by serialized representation so both peers see identical conflict order
                decoded_branches.sort_by(|a, b| {
                    serde_json::to_string(a)
                        .unwrap_or_default()
                        .cmp(&serde_json::to_string(b).unwrap_or_default())
                });
                let conflict_val = PropertyValue::MultiValueConflict(decoded_branches.clone());
                props.insert(key.clone(), conflict_val);
                conflicts.push(ConflictNotification {
                    object_id: self.doc.id.clone(),
                    property_key: key,
                    is_private,
                    branches: decoded_branches,
                });
            } else if let Some(single) = decoded_branches.into_iter().next() {
                props.insert(key, single);
            }
        }

        Ok((props, conflicts))
    }

    fn read_blocks_snapshot(&self) -> Result<Vec<String>, CrdtError> {
        let len = self.automerge.length(&self.blocks_list_id);
        let mut blocks = Vec::with_capacity(len);
        for i in 0..len {
            if let Some((Value::Scalar(s), _)) = self.automerge.get(&self.blocks_list_id, i)? {
                if let ScalarValue::Str(text) = s.as_ref() {
                    blocks.push(text.to_string());
                }
            }
        }
        Ok(blocks)
    }
}
