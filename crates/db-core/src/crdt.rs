use crate::types::{
    Blake3Hash, ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId, Visibility,
};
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
    #[error("document load error: {0}")]
    Load(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConflictNotification {
    pub object_id: ObjectId,
    pub property_key: String,
    pub is_private: bool,
    pub branches: Vec<PropertyValue>,
}

/// Wraps an `ObjectDoc` and its underlying `automerge::AutoCommit` CRDT state.
/// Property values are stored as native Automerge scalars / string lists.
pub struct ManagedDoc {
    pub doc: ObjectDoc,
    automerge: AutoCommit,
    public_map_id: ObjId,
    private_map_id: ObjId,
    public_kinds_id: ObjId,
    private_kinds_id: ObjId,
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
        let id = id.into();
        let space_id = space_id.into();
        let object_type = object_type.folded();
        let mut automerge = AutoCommit::new();
        automerge.put(automerge::ROOT, "id", id.as_str())?;
        automerge.put(automerge::ROOT, "space_id", space_id.as_str())?;
        automerge.put(
            automerge::ROOT,
            "object_type",
            object_type_wire_key(&object_type),
        )?;
        automerge.put(automerge::ROOT, "visibility", visibility_slug(&visibility))?;
        let public_map_id = automerge.put_object(automerge::ROOT, "public_props", ObjType::Map)?;
        let private_map_id =
            automerge.put_object(automerge::ROOT, "private_props", ObjType::Map)?;
        let public_kinds_id =
            automerge.put_object(automerge::ROOT, "public_kinds", ObjType::Map)?;
        let private_kinds_id =
            automerge.put_object(automerge::ROOT, "private_kinds", ObjType::Map)?;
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
            public_kinds_id,
            private_kinds_id,
            blocks_list_id,
            change_count_since_compact: 0,
            compaction_count: 0,
            uncompacted_history_bytes: initial_bytes,
            conflict_events: Vec::new(),
        })
    }

    /// Rebuild a `ManagedDoc` from saved Automerge bytes (snapshot or compacted save).
    pub fn load_from_automerge_bytes(fallback_id: &str, bytes: &[u8]) -> Result<Self, CrdtError> {
        let mut automerge = AutoCommit::load(bytes).map_err(|e| CrdtError::Load(e.to_string()))?;
        let public_map_id = map_or_create(&mut automerge, "public_props")?;
        let private_map_id = map_or_create(&mut automerge, "private_props")?;
        let public_kinds_id = map_or_create(&mut automerge, "public_kinds")?;
        let private_kinds_id = map_or_create(&mut automerge, "private_kinds")?;
        let blocks_list_id = match automerge.get(automerge::ROOT, "blocks")? {
            Some((Value::Object(ObjType::List), id)) => id,
            _ => automerge.put_object(automerge::ROOT, "blocks", ObjType::List)?,
        };

        let id = read_root_str(&automerge, "id")?.unwrap_or_else(|| fallback_id.to_string());
        let space_id =
            read_root_str(&automerge, "space_id")?.unwrap_or_else(|| "space-personal-vault".into());
        let type_key = read_root_str(&automerge, "object_type")?.unwrap_or_else(|| "note".into());
        let object_type = object_type_from_key(&type_key);
        let visibility = match read_root_str(&automerge, "visibility")?
            .unwrap_or_else(|| "private".into())
            .as_str()
        {
            "shared_space" | "shared" => Visibility::SharedSpace,
            "public" => Visibility::Public,
            _ => Visibility::Private,
        };

        let mut object_doc = ObjectDoc::new(id, space_id, object_type, visibility);
        let public_kinds = read_kinds_map(&automerge, &public_kinds_id)?;
        let private_kinds = read_kinds_map(&automerge, &private_kinds_id)?;
        let (public_props, _) = extract_map_with_conflicts_static(
            &automerge,
            &public_map_id,
            &object_doc.id,
            false,
            &public_kinds,
        )?;
        let (private_props, _) = extract_map_with_conflicts_static(
            &automerge,
            &private_map_id,
            &object_doc.id,
            true,
            &private_kinds,
        )?;
        object_doc.public_properties = public_props;
        object_doc.private_properties = private_props;
        object_doc.automerge_bytes = automerge.save();

        Ok(Self {
            doc: object_doc,
            automerge,
            public_map_id,
            private_map_id,
            public_kinds_id,
            private_kinds_id,
            blocks_list_id,
            change_count_since_compact: 0,
            compaction_count: 0,
            uncompacted_history_bytes: bytes.to_vec(),
            conflict_events: Vec::new(),
        })
    }

    pub fn automerge_mut(&mut self) -> &mut AutoCommit {
        &mut self.automerge
    }

    pub fn automerge(&self) -> &AutoCommit {
        &self.automerge
    }

    pub fn with_actor_id(mut self, actor_bytes: &[u8]) -> Self {
        self.automerge
            .set_actor(automerge::ActorId::from(actor_bytes));
        self
    }

    pub fn set_actor_bytes(&mut self, actor_bytes: &[u8]) {
        self.automerge
            .set_actor(automerge::ActorId::from(actor_bytes));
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

    pub fn set_object_type(&mut self, object_type: ObjectType) -> Result<(), CrdtError> {
        let object_type = object_type.folded();
        self.automerge.put(
            automerge::ROOT,
            "object_type",
            object_type_wire_key(&object_type),
        )?;
        self.automerge.commit();
        self.doc.object_type = object_type;
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.record_mutation_and_maybe_compact()
    }

    pub fn set_space_id(&mut self, space_id: impl Into<SpaceId>) -> Result<(), CrdtError> {
        let space_id = space_id.into();
        self.automerge
            .put(automerge::ROOT, "space_id", space_id.as_str())?;
        self.automerge.commit();
        self.doc.space_id = space_id;
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.record_mutation_and_maybe_compact()
    }

    /// Sets a property using native Automerge scalars / lists (not JSON text).
    pub fn set_property(
        &mut self,
        is_private: bool,
        key: impl Into<String>,
        value: PropertyValue,
    ) -> Result<(), CrdtError> {
        let key = key.into();
        let map_id = if is_private {
            self.private_map_id.clone()
        } else {
            self.public_map_id.clone()
        };
        let kinds_id = if is_private {
            self.private_kinds_id.clone()
        } else {
            self.public_kinds_id.clone()
        };

        let other_map = if is_private {
            self.public_map_id.clone()
        } else {
            self.private_map_id.clone()
        };
        let other_kinds = if is_private {
            self.public_kinds_id.clone()
        } else {
            self.private_kinds_id.clone()
        };

        put_native_property(&mut self.automerge, &map_id, &key, &value)?;
        self.automerge
            .put(&kinds_id, key.as_str(), property_kind_slug(&value))?;
        // Remove from the opposite bucket so visibility toggles are not dual-valued.
        let _ = self.automerge.delete(&other_map, key.as_str());
        let _ = self.automerge.delete(&other_kinds, key.as_str());
        self.automerge.commit();

        if is_private {
            self.doc.public_properties.remove(&key);
            self.doc.private_properties.insert(key, value);
        } else {
            self.doc.private_properties.remove(&key);
            self.doc.public_properties.insert(key, value);
        }
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();

        self.record_mutation_and_maybe_compact()
    }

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

    /// Compacts Automerge encoding via `save()` while keeping history.
    pub fn save_and_compact(&mut self) -> Result<Vec<u8>, CrdtError> {
        let compacted_bytes = self.automerge.save();
        self.change_count_since_compact = 0;
        self.compaction_count += 1;
        self.doc.automerge_bytes = compacted_bytes.clone();
        Ok(compacted_bytes)
    }

    pub fn fork_with_actor(&mut self, actor_bytes: &[u8]) -> Result<Self, CrdtError> {
        let mut forked_am = self.automerge.fork();
        forked_am.set_actor(automerge::ActorId::from(actor_bytes));
        let public_map_id = map_or_create(&mut forked_am, "public_props")?;
        let private_map_id = map_or_create(&mut forked_am, "private_props")?;
        let public_kinds_id = map_or_create(&mut forked_am, "public_kinds")?;
        let private_kinds_id = map_or_create(&mut forked_am, "private_kinds")?;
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
            public_kinds_id,
            private_kinds_id,
            blocks_list_id,
            change_count_since_compact: 0,
            compaction_count: 0,
            uncompacted_history_bytes: saved,
            conflict_events: Vec::new(),
        })
    }

    pub fn merge_remote(
        &mut self,
        remote: &mut ManagedDoc,
    ) -> Result<Vec<ConflictNotification>, CrdtError> {
        self.automerge.merge(&mut remote.automerge)?;

        let mut emitted = Vec::new();
        let public_kinds = read_kinds_map(&self.automerge, &self.public_kinds_id)?;
        let private_kinds = read_kinds_map(&self.automerge, &self.private_kinds_id)?;
        let (public_props, mut pub_conflicts) = extract_map_with_conflicts_static(
            &self.automerge,
            &self.public_map_id,
            &self.doc.id,
            false,
            &public_kinds,
        )?;
        let (private_props, mut priv_conflicts) = extract_map_with_conflicts_static(
            &self.automerge,
            &self.private_map_id,
            &self.doc.id,
            true,
            &private_kinds,
        )?;

        self.doc.public_properties = public_props;
        self.doc.private_properties = private_props;
        self.doc.automerge_bytes = self.automerge.save();
        self.doc.updated_at = chrono::Utc::now().timestamp_millis();

        emitted.append(&mut pub_conflicts);
        emitted.append(&mut priv_conflicts);
        self.conflict_events.extend(emitted.clone());

        Ok(emitted)
    }

    pub fn resolve_conflict(
        &mut self,
        is_private: bool,
        property_key: &str,
        chosen_value: PropertyValue,
    ) -> Result<(), CrdtError> {
        self.set_property(is_private, property_key.to_string(), chosen_value)
    }

    pub fn sync_doc_from_automerge(&mut self) -> Result<(), CrdtError> {
        let public_kinds = read_kinds_map(&self.automerge, &self.public_kinds_id)?;
        let private_kinds = read_kinds_map(&self.automerge, &self.private_kinds_id)?;
        let (public_props, mut pub_conflicts) = extract_map_with_conflicts_static(
            &self.automerge,
            &self.public_map_id,
            &self.doc.id,
            false,
            &public_kinds,
        )?;
        let (private_props, mut priv_conflicts) = extract_map_with_conflicts_static(
            &self.automerge,
            &self.private_map_id,
            &self.doc.id,
            true,
            &private_kinds,
        )?;
        self.doc.public_properties = public_props;
        self.doc.private_properties = private_props;
        if let Some(t) = read_root_str(&self.automerge, "object_type")? {
            self.doc.object_type = object_type_from_key(&t);
        }
        if let Some(space_id) = read_root_str(&self.automerge, "space_id")? {
            self.doc.space_id = space_id;
        }
        self.doc.automerge_bytes = self.automerge.save();
        self.conflict_events.append(&mut pub_conflicts);
        self.conflict_events.append(&mut priv_conflicts);
        Ok(())
    }
}

fn map_or_create(doc: &mut AutoCommit, key: &str) -> Result<ObjId, CrdtError> {
    match doc.get(automerge::ROOT, key)? {
        Some((Value::Object(ObjType::Map), id)) => Ok(id),
        _ => Ok(doc.put_object(automerge::ROOT, key, ObjType::Map)?),
    }
}

fn property_kind_slug(value: &PropertyValue) -> &'static str {
    match value {
        PropertyValue::Text(_) => "text",
        PropertyValue::Number(_) => "number",
        PropertyValue::Boolean(_) => "boolean",
        PropertyValue::DateTime(_) => "datetime",
        PropertyValue::Select(_) => "select",
        PropertyValue::MultiSelect(_) => "multi_select",
        PropertyValue::Object(_) => "object",
        PropertyValue::CidAttachment(_) => "cid",
        PropertyValue::MultiValueConflict(_) => "conflict",
        PropertyValue::Objects(_) => "objects",
        PropertyValue::Url(_) => "url",
        PropertyValue::Email(_) => "email",
        PropertyValue::Phone(_) => "phone",
        PropertyValue::Files(_) => "files",
    }
}

fn apply_kind(kind: Option<&str>, value: PropertyValue) -> PropertyValue {
    match (kind, value) {
        (Some("select"), PropertyValue::Text(s)) => PropertyValue::Select(s),
        // "relation" is the kind tag written before the rename to properties.
        (Some("object" | "relation"), PropertyValue::Text(s)) => PropertyValue::Object(s),
        (Some("cid"), PropertyValue::Text(s)) => {
            PropertyValue::CidAttachment(Blake3Hash::from_hex(s))
        }
        (Some("multi_select"), PropertyValue::Text(s)) => PropertyValue::MultiSelect(vec![s]),
        (Some("objects"), PropertyValue::Text(s)) => PropertyValue::Objects(vec![s]),
        (Some("objects"), PropertyValue::MultiSelect(items)) => PropertyValue::Objects(items),
        (Some("url"), PropertyValue::Text(s)) => PropertyValue::Url(s),
        (Some("email"), PropertyValue::Text(s)) => PropertyValue::Email(s),
        (Some("phone"), PropertyValue::Text(s)) => PropertyValue::Phone(s),
        (Some("files"), PropertyValue::Text(s)) => PropertyValue::Files(vec![s]),
        (Some("files"), PropertyValue::MultiSelect(items)) => PropertyValue::Files(items),
        (_, other) => other,
    }
}

fn read_kinds_map(doc: &AutoCommit, map_id: &ObjId) -> Result<BTreeMap<String, String>, CrdtError> {
    let mut out = BTreeMap::new();
    for key in doc.keys(map_id) {
        if let Some((Value::Scalar(s), _)) = doc.get(map_id, key.as_str())? {
            if let ScalarValue::Str(t) = s.as_ref() {
                out.insert(key, t.to_string());
            }
        }
    }
    Ok(out)
}

fn visibility_slug(v: &Visibility) -> &'static str {
    match v {
        Visibility::Private => "private",
        Visibility::SharedSpace => "shared_space",
        Visibility::Public => "public",
    }
}

/// Wire form of an object type for the Automerge root `object_type` field.
/// Custom types are prefixed so they never collide with built-in canonical names
/// (e.g. a user type named "Recipe" vs `ObjectType::Recipe`).
fn object_type_wire_key(object_type: &ObjectType) -> String {
    match object_type {
        ObjectType::Custom(name) => format!("custom/{name}"),
        other => other.canonical_name().to_string(),
    }
}

fn object_type_from_key(key: &str) -> ObjectType {
    if let Some(name) = key.strip_prefix("custom/") {
        return ObjectType::Custom(name.to_string()).folded();
    }
    match key {
        "note" => ObjectType::Note,
        "page" => ObjectType::Page,
        "task" => ObjectType::Task,
        "profile" | "person" | "human" | "contact" => ObjectType::Profile,
        "project" => ObjectType::Project,
        "invoice" => ObjectType::Invoice,
        "transaction" => ObjectType::Transaction,
        "receipt" => ObjectType::Receipt,
        "agent" | "system/agent" => ObjectType::Agent,
        "view" | "system/view" => ObjectType::View,
        "template" | "system/template" => ObjectType::Template,
        "collection" => ObjectType::Collection,
        "query" | "system/query" => ObjectType::Query,
        "time_block" => ObjectType::TimeBlock,
        "media_file" => ObjectType::MediaFile,
        "book" => ObjectType::Book,
        "organization" | "company" => ObjectType::Organization,
        "document" => ObjectType::Document,
        "efforts" => ObjectType::Efforts,
        "errand" => ObjectType::Errand,
        "expense" => ObjectType::Expense,
        "goal" => ObjectType::Goal,
        "items" => ObjectType::Items,
        "movie" => ObjectType::Movie,
        "recipe" => ObjectType::Recipe,
        "bookmark" => ObjectType::Bookmark,
        "file" => ObjectType::File,
        "image" => ObjectType::Image,
        "audio" => ObjectType::Audio,
        "video" => ObjectType::Video,
        "user" => ObjectType::User,
        "event_ticket" => ObjectType::EventTicket,
        "show_log" => ObjectType::ShowLog,
        "voting_topic" => ObjectType::VotingTopic,
        "connector" | "system/connector" => ObjectType::Connector,
        "pack" | "system/pack" => ObjectType::Pack,
        "share_grant" | "system/share_grant" => ObjectType::ShareGrant,
        "system/type" | "type_object" => ObjectType::TypeObject,
        "system/property" | "property_object" => ObjectType::PropertyObject,
        "system/option" | "option_object" => ObjectType::OptionObject,
        "system/member" | "member_object" => ObjectType::MemberObject,
        other => ObjectType::Custom(other.to_string()),
    }
}

fn read_root_str(doc: &AutoCommit, key: &str) -> Result<Option<String>, CrdtError> {
    match doc.get(automerge::ROOT, key)? {
        Some((Value::Scalar(s), _)) => match s.as_ref() {
            ScalarValue::Str(t) => Ok(Some(t.to_string())),
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

fn put_native_property(
    automerge: &mut AutoCommit,
    map_id: &ObjId,
    key: &str,
    value: &PropertyValue,
) -> Result<(), CrdtError> {
    match value {
        PropertyValue::Text(s)
        | PropertyValue::Select(s)
        | PropertyValue::Object(s)
        | PropertyValue::Url(s)
        | PropertyValue::Email(s)
        | PropertyValue::Phone(s) => {
            automerge.put(map_id, key, s.as_str())?;
        }
        PropertyValue::CidAttachment(h) => {
            automerge.put(map_id, key, h.as_str())?;
        }
        PropertyValue::Number(n) => {
            automerge.put(map_id, key, *n)?;
        }
        PropertyValue::Boolean(b) => {
            automerge.put(map_id, key, *b)?;
        }
        PropertyValue::DateTime(ts) => {
            automerge.put(map_id, key, ScalarValue::Timestamp(*ts))?;
        }
        PropertyValue::MultiSelect(items)
        | PropertyValue::Objects(items)
        | PropertyValue::Files(items) => {
            let list_id = automerge.put_object(map_id, key, ObjType::List)?;
            for (i, item) in items.iter().enumerate() {
                automerge.insert(&list_id, i, item.as_str())?;
            }
        }
        PropertyValue::MultiValueConflict(branches) => {
            // Persist as a tagged list of encoded branch maps for round-trip; merges use get_all.
            let list_id = automerge.put_object(map_id, key, ObjType::List)?;
            for (i, branch) in branches.iter().enumerate() {
                let encoded = serde_json::to_string(branch)?;
                automerge.insert(&list_id, i, encoded.as_str())?;
            }
        }
    }
    Ok(())
}

fn decode_scalar(s: &ScalarValue) -> Option<PropertyValue> {
    match s {
        ScalarValue::Str(text) => {
            let t = text.to_string();
            // Legacy JSON-encoded PropertyValue support.
            if let Ok(parsed) = serde_json::from_str::<PropertyValue>(&t) {
                return Some(parsed);
            }
            Some(PropertyValue::Text(t))
        }
        ScalarValue::F64(n) => Some(PropertyValue::Number(*n)),
        ScalarValue::Int(n) => Some(PropertyValue::Number(*n as f64)),
        ScalarValue::Uint(n) => Some(PropertyValue::Number(*n as f64)),
        ScalarValue::Boolean(b) => Some(PropertyValue::Boolean(*b)),
        ScalarValue::Timestamp(ts) => Some(PropertyValue::DateTime(*ts)),
        ScalarValue::Bytes(b) => Some(PropertyValue::CidAttachment(Blake3Hash::from_hex(
            hex::encode(b),
        ))),
        ScalarValue::Null | ScalarValue::Counter(_) | ScalarValue::Unknown { .. } => None,
    }
}

fn decode_value(
    doc: &AutoCommit,
    val: Value<'_>,
    id: &ObjId,
) -> Result<Option<PropertyValue>, CrdtError> {
    match val {
        Value::Scalar(s) => Ok(decode_scalar(s.as_ref())),
        Value::Object(ObjType::List) => {
            let len = doc.length(id);
            let mut items = Vec::with_capacity(len);
            let mut as_conflict_branches = Vec::new();
            let mut all_strings = true;
            for i in 0..len {
                if let Some((Value::Scalar(s), _)) = doc.get(id, i)? {
                    if let ScalarValue::Str(text) = s.as_ref() {
                        let t = text.to_string();
                        if let Ok(parsed) = serde_json::from_str::<PropertyValue>(&t) {
                            as_conflict_branches.push(parsed);
                            all_strings = false;
                        } else {
                            items.push(t);
                        }
                    } else if let Some(pv) = decode_scalar(s.as_ref()) {
                        as_conflict_branches.push(pv);
                        all_strings = false;
                    }
                }
            }
            if !as_conflict_branches.is_empty() && items.is_empty() {
                if as_conflict_branches.len() == 1 {
                    Ok(Some(as_conflict_branches.remove(0)))
                } else {
                    Ok(Some(PropertyValue::MultiValueConflict(
                        as_conflict_branches,
                    )))
                }
            } else if all_strings {
                Ok(Some(PropertyValue::MultiSelect(items)))
            } else {
                Ok(Some(PropertyValue::MultiValueConflict(
                    as_conflict_branches,
                )))
            }
        }
        _ => Ok(None),
    }
}

fn extract_map_with_conflicts_static(
    automerge: &AutoCommit,
    map_id: &ObjId,
    object_id: &str,
    is_private: bool,
    kinds: &BTreeMap<String, String>,
) -> Result<(BTreeMap<String, PropertyValue>, Vec<ConflictNotification>), CrdtError> {
    let mut props = BTreeMap::new();
    let mut conflicts = Vec::new();

    for key in automerge.keys(map_id) {
        let kind = kinds.get(&key).map(String::as_str);
        let all_values = automerge.get_all(map_id, key.as_str())?;
        let mut decoded_branches = Vec::new();
        for (val, id) in all_values {
            if let Some(parsed) = decode_value(automerge, val, &id)? {
                let typed = apply_kind(kind, parsed);
                if !decoded_branches.contains(&typed) {
                    decoded_branches.push(typed);
                }
            }
        }

        if decoded_branches.len() > 1 {
            decoded_branches.sort_by(|a, b| {
                serde_json::to_string(a)
                    .unwrap_or_default()
                    .cmp(&serde_json::to_string(b).unwrap_or_default())
            });
            let conflict_val = PropertyValue::MultiValueConflict(decoded_branches.clone());
            props.insert(key.clone(), conflict_val);
            conflicts.push(ConflictNotification {
                object_id: object_id.to_string(),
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
