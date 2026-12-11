//! Sprint 15 object chrome. Reads go through [`VaultManager::query_objects`].
//! History restore appends a new revision. It does not update an older row.

use super::{IndexerError, QueryCapability, VaultError, VaultManager};
use crate::types::{ObjectDoc, ObjectType, PropertyValue};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const SPACE_PERSONAL: &str = "space-personal-vault";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectLayout {
    Document,
    Note,
    Task,
    Profile,
    Bookmark,
    Query,
    Collection,
    Media,
}

impl ObjectLayout {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Note => "note",
            Self::Task => "task",
            Self::Profile => "profile",
            Self::Bookmark => "bookmark",
            Self::Query => "query",
            Self::Collection => "collection",
            Self::Media => "media",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "document" => Some(Self::Document),
            "note" => Some(Self::Note),
            "task" => Some(Self::Task),
            "profile" => Some(Self::Profile),
            "bookmark" => Some(Self::Bookmark),
            "query" => Some(Self::Query),
            "collection" => Some(Self::Collection),
            "media" => Some(Self::Media),
            _ => None,
        }
    }
}

pub fn recommended_layout(object_type: &ObjectType) -> ObjectLayout {
    match object_type {
        ObjectType::Document
        | ObjectType::Page
        | ObjectType::Book
        | ObjectType::Project
        | ObjectType::Recipe
        | ObjectType::Goal
        | ObjectType::Items
        | ObjectType::Efforts
        | ObjectType::Expense
        | ObjectType::Invoice
        | ObjectType::Transaction
        | ObjectType::Receipt
        | ObjectType::EventTicket
        | ObjectType::ShowLog
        | ObjectType::VotingTopic
        | ObjectType::Agent
        | ObjectType::Template
        | ObjectType::Connector
        | ObjectType::Pack
        | ObjectType::ShareGrant
        | ObjectType::Custom(_) => ObjectLayout::Document,
        ObjectType::Note => ObjectLayout::Note,
        ObjectType::Task | ObjectType::Errand | ObjectType::TimeBlock => ObjectLayout::Task,
        ObjectType::Person | ObjectType::Human | ObjectType::Company | ObjectType::User => {
            ObjectLayout::Profile
        }
        ObjectType::Bookmark => ObjectLayout::Bookmark,
        ObjectType::Query | ObjectType::View => ObjectLayout::Query,
        ObjectType::Collection => ObjectLayout::Collection,
        ObjectType::MediaFile
        | ObjectType::File
        | ObjectType::Image
        | ObjectType::Audio
        | ObjectType::Video
        | ObjectType::Movie => ObjectLayout::Media,
        ObjectType::TypeObject
        | ObjectType::PropertyObject
        | ObjectType::OptionObject
        | ObjectType::MemberObject => ObjectLayout::Document,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct TypeChromeSettings {
    singular_name: String,
    plural_name: String,
    icon_token: String,
    layout: String,
    header_alignment: String,
    full_width: bool,
    featured_draw: String,
    default_template_id: String,
    default_view: String,
    placements: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct StoredProps {
    public: BTreeMap<String, PropertyValue>,
    private: BTreeMap<String, PropertyValue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RevisionRow {
    revision_id: String,
    seq: i64,
    created_at: i64,
    title: String,
    properties_json: String,
    body_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SnapshotEvent {
    event_id: String,
    snapshot_id: String,
    ucan_cid: String,
    kind: String,
    payload_json: String,
    created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CreateGate {
    object_id: String,
    step: String,
    editor_focused: bool,
    type_key: String,
    template_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChromeView {
    pub layout_catalog: String,
    pub settings_line: String,
    pub placements: String,
    pub defaults_line: String,
    pub layout_choice_line: String,
    pub featured_line: String,
    pub sidebar_groups: String,
    pub menu_actions: String,
    pub allow_open_layout: bool,
    pub allow_duplicate: bool,
    pub allow_copy_link: bool,
    pub allow_save_template: bool,
    pub allow_publish: bool,
    pub allow_history: bool,
    pub allow_restore: bool,
    pub stable_link: String,
    pub duplicate_proof: String,
    pub template_proof: String,
    pub publish_proof: String,
    pub history_line: String,
    pub restore_proof: String,
    pub create_line: String,
    pub cover_line: String,
    pub editor_focused: bool,
    pub object_id: String,
}

impl Default for ChromeView {
    fn default() -> Self {
        Self {
            layout_catalog: String::new(),
            settings_line: String::new(),
            placements: String::new(),
            defaults_line: String::new(),
            layout_choice_line: String::new(),
            featured_line: String::new(),
            sidebar_groups: String::new(),
            menu_actions: String::new(),
            allow_open_layout: false,
            allow_duplicate: false,
            allow_copy_link: false,
            allow_save_template: false,
            allow_publish: false,
            allow_history: false,
            allow_restore: false,
            stable_link: String::new(),
            duplicate_proof: String::new(),
            template_proof: String::new(),
            publish_proof: String::new(),
            history_line: String::new(),
            restore_proof: String::new(),
            create_line: "step:;focused:false;type:;template:".to_string(),
            cover_line: "cover:@;icon:".to_string(),
            editor_focused: false,
            object_id: String::new(),
        }
    }
}

trait Sql<T> {
    fn sql(self) -> Result<T, VaultError>;
}

impl<T> Sql<T> for Result<T, rusqlite::Error> {
    fn sql(self) -> Result<T, VaultError> {
        self.map_err(|err| VaultError::Indexer(IndexerError::from(err)))
    }
}

impl VaultManager {
    pub fn apply_object_chrome(
        &self,
        space_id: &str,
        action: &str,
        payload: &str,
    ) -> Result<ChromeView, VaultError> {
        let payload: Value = if payload.trim().is_empty() {
            Value::Object(serde_json::Map::new())
        } else {
            serde_json::from_str(payload)?
        };
        let space = if space_id.is_empty() {
            SPACE_PERSONAL
        } else {
            space_id
        };
        match action {
            "refresh" | "copy-link" => {}
            "focus" => {
                let object_id = payload_str(&payload, "object_id");
                self.set_state(space, "focus", &object_id)?;
            }
            "save-settings" => self.save_settings_draft(space, &payload)?,
            "assign-zones" => self.assign_zones(space, &payload)?,
            "set-defaults" => self.set_defaults(space, &payload)?,
            "choose-layout" => self.choose_layout(space, &payload)?,
            "duplicate" => self.duplicate_focused(space)?,
            "save-template" => self.save_focused_as_template(space)?,
            "publish" => {
                self.toggle_publish(space)?;
                self.reconcile_access_ledger()?;
            }
            "record-revision" => {
                let object_id = self.focused_id(space)?;
                self.record_object_revision(space, &object_id)?;
            }
            "restore" => self.restore_earliest(space)?,
            "create" => self.advance_create_gate(space, &payload)?,
            "set-cover" => self.set_focused_cover(space, &payload)?,
            "apply-chrome" => self.apply_chrome_action(space, &payload)?,
            "file-under" => {
                self.file_under_collection(
                    space,
                    &payload_str(&payload, "object_id"),
                    &payload_str(&payload, "collection_id"),
                )?;
            }
            "collection-value" => {
                self.set_collection_property(
                    &payload_str(&payload, "object_id"),
                    &payload_str(&payload, "collection_id"),
                    &payload_str(&payload, "key"),
                    &payload_str(&payload, "value"),
                )?;
            }
            other => {
                let _ = other;
                return Err(VaultError::ObjectNotFound(format!(
                    "unknown object chrome action: {action}"
                )));
            }
        }
        Ok(self.object_chrome_view(space))
    }

    pub fn object_chrome_view(&self, space_id: &str) -> ChromeView {
        self.build_view(space_id).unwrap_or_default()
    }

    pub fn focus_object_chrome(&self, space_id: &str, object_id: &str) -> Result<(), VaultError> {
        self.set_state(space_id, "focus", object_id)
    }

    pub fn attach_file_blob(
        &self,
        object_id: &str,
        blob_key: &str,
        bytes: &[u8],
    ) -> Result<(), VaultError> {
        // Sprint 39: file bytes live in CAS; object holds cid/size metadata.
        let cid = crate::model::file_object::put_cas_bytes(self.data_dir(), bytes)?;
        if self.get_object(object_id)?.is_some() {
            self.set_typed_property(
                object_id,
                "cid",
                PropertyValue::CidAttachment(cid.clone()),
                true,
            )?;
            self.set_typed_property(
                object_id,
                "blob_key",
                PropertyValue::Text(blob_key.to_string()),
                true,
            )?;
            self.set_typed_property(
                object_id,
                "size",
                PropertyValue::Number(bytes.len() as f64),
                true,
            )?;
        }
        Ok(())
    }

    pub fn remember_saved_view(&self, object_id: &str, view_id: &str) -> Result<(), VaultError> {
        if self.get_object(object_id)?.is_none() {
            return Ok(());
        }
        let mut views = self.views_of(object_id).unwrap_or_default();
        if !views.iter().any(|v| v.id == view_id) {
            views.push(crate::model::view::ViewDef::new(
                view_id,
                view_id,
                crate::model::view::ViewLayout::Grid,
            ));
            if let Some(view) = views.last() {
                let _ = self.save_view(object_id, view);
            }
        }
        Ok(())
    }

    pub fn file_under_collection(
        &self,
        _space_id: &str,
        object_id: &str,
        collection_id: &str,
    ) -> Result<(), VaultError> {
        if self.get_object(collection_id)?.is_none() {
            return Ok(());
        }
        let _ = self.append_collection_member(collection_id, object_id);
        Ok(())
    }

    pub fn set_collection_property(
        &self,
        object_id: &str,
        collection_id: &str,
        key: &str,
        value: &str,
    ) -> Result<(), VaultError> {
        self.indexer().connection().execute(
            "INSERT INTO object_collection_props (object_id, collection_id, prop_key, prop_value)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(object_id, collection_id, prop_key) DO UPDATE SET prop_value = excluded.prop_value",
            params![object_id, collection_id, key, value],
        ).sql()?;
        Ok(())
    }

    pub fn record_object_revision(
        &self,
        space_id: &str,
        object_id: &str,
    ) -> Result<String, VaultError> {
        let doc = self.load_object(space_id, object_id)?;
        let seq = self.next_revision_seq(object_id)?;
        let revision_id = format!("rev-{}", uuid::Uuid::new_v4());
        let stored = StoredProps {
            public: doc.public_properties.clone(),
            private: doc.private_properties.clone(),
        };
        let properties_json = serde_json::to_string(&stored)?;
        let created_at = chrono::Utc::now().timestamp_millis();
        self.indexer().connection().execute(
            "INSERT INTO object_revisions (revision_id, object_id, seq, created_at, title, properties_json, body_bytes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                revision_id,
                object_id,
                seq,
                created_at,
                doc.title(),
                properties_json,
                doc.automerge_bytes,
            ],
        ).sql()?;
        Ok(revision_id)
    }

    fn build_view(&self, space_id: &str) -> Result<ChromeView, VaultError> {
        let docs = self.space_docs(space_id)?;
        let focus_id = self.get_state(space_id, "focus")?;
        let focused = docs.iter().find(|doc| doc.id == focus_id);
        let mut view = ChromeView::default();
        view.layout_catalog = layout_catalog(&docs, |doc| self.recommended_for(space_id, doc));
        if let Some(doc) = focused {
            view.object_id = doc.id.clone();
            let recommended = self.recommended_for(space_id, doc);
            let active = self.active_layout(space_id, doc);
            view.layout_choice_line = format!(
                "recommended:{};active:{}",
                recommended.as_str(),
                active.as_str()
            );
            let settings = self.settings_for_type(space_id, doc.object_type.canonical_name())?;
            view.settings_line = settings_line(&settings);
            view.placements = placements_line(&settings);
            view.defaults_line = format!(
                "template:{};view:{}",
                settings.default_template_id, settings.default_view
            );
            let (featured, sidebar) = self.sidebar_projection(space_id, doc, &settings, &docs)?;
            view.featured_line = featured;
            view.sidebar_groups = sidebar;
            let revisions = self.list_revisions(&doc.id)?;
            let readonly = is_readonly(doc);
            view.allow_open_layout = !readonly;
            view.allow_duplicate = !readonly && doc.object_type != ObjectType::Template;
            view.allow_copy_link = true;
            view.allow_save_template = !readonly && doc.object_type != ObjectType::Template;
            view.allow_publish = !readonly;
            view.allow_history = true;
            view.allow_restore = !readonly && !revisions.is_empty();
            view.menu_actions = menu_actions(&view);
            view.stable_link = stable_link(space_id, &doc.id);
            view.duplicate_proof = self.get_meta(&doc.id, "duplicate_proof")?;
            view.template_proof = self.get_meta(&doc.id, "template_proof")?;
            view.publish_proof = self.publish_proof(space_id, &doc.id)?;
            view.history_line = history_line(&revisions);
            view.restore_proof = self.get_meta(&doc.id, "restore_proof")?;
            view.cover_line = self.cover_line(space_id, doc)?;
        } else {
            let type_key = self.get_state(space_id, "last_type")?;
            if !type_key.is_empty() {
                let settings = self.settings_for_type(space_id, &type_key)?;
                view.settings_line = settings_line(&settings);
                view.placements = placements_line(&settings);
                view.defaults_line = format!(
                    "template:{};view:{}",
                    settings.default_template_id, settings.default_view
                );
            }
        }
        if let Some(gate) = self.gate_for_focus(space_id, &focus_id)? {
            view.create_line = format!(
                "step:{};focused:{};type:{};template:{}",
                gate.step,
                if gate.editor_focused { "true" } else { "false" },
                gate.type_key,
                gate.template_id
            );
            view.editor_focused = gate.editor_focused;
            if view.object_id.is_empty() {
                view.object_id = gate.object_id;
            }
        }
        Ok(view)
    }

    fn save_settings_draft(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let type_key = self.payload_type_key(space_id, payload)?;
        let mut settings = self.settings_for_type(space_id, &type_key)?;
        let draft = parse_pairs(&payload_str(payload, "draft"), ';', '=');
        if let Some(value) = draft.get("singular") {
            settings.singular_name = value.clone();
        }
        if let Some(value) = draft.get("plural") {
            settings.plural_name = value.clone();
        }
        if let Some(value) = draft.get("icon") {
            settings.icon_token = value.clone();
        }
        if let Some(value) = draft.get("layout") {
            if let Some(layout) = ObjectLayout::parse(value) {
                settings.layout = layout.as_str().to_string();
            }
        }
        if let Some(value) = draft.get("align") {
            if matches!(value.as_str(), "left" | "center") {
                settings.header_alignment = value.clone();
            }
        }
        if let Some(value) = draft.get("width") {
            settings.full_width = value == "full";
        }
        if let Some(value) = draft.get("draw") {
            if matches!(value.as_str(), "line" | "collapsible" | "hidden") {
                settings.featured_draw = value.clone();
            }
        }
        self.write_settings(space_id, &type_key, &settings)?;
        self.set_state(space_id, "last_type", &type_key)?;
        Ok(())
    }

    fn assign_zones(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let type_key = self.payload_type_key(space_id, payload)?;
        let mut settings = self.settings_for_type(space_id, &type_key)?;
        let draft = parse_pairs(&payload_str(payload, "draft"), ',', '=');
        for (key, zone) in draft {
            if matches!(zone.as_str(), "featured" | "sidebar" | "files" | "hidden") {
                settings.placements.insert(key, zone);
            }
        }
        self.write_settings(space_id, &type_key, &settings)?;
        self.set_state(space_id, "last_type", &type_key)
    }

    fn set_defaults(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let type_key = self.payload_type_key(space_id, payload)?;
        let mut settings = self.settings_for_type(space_id, &type_key)?;
        let draft = parse_pairs(&payload_str(payload, "draft"), ';', '=');
        if let Some(value) = draft.get("template") {
            settings.default_template_id = value.clone();
        }
        if let Some(value) = draft.get("view") {
            settings.default_view = value.clone();
        }
        self.write_settings(space_id, &type_key, &settings)?;
        self.set_state(space_id, "last_type", &type_key)
    }

    fn choose_layout(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let object_id = self.focused_id(space_id)?;
        let layout = payload_str(payload, "layout");
        let Some(parsed) = ObjectLayout::parse(&layout) else {
            return Ok(());
        };
        self.indexer()
            .connection()
            .execute(
                "INSERT INTO object_layout_overrides (object_id, layout) VALUES (?1, ?2)
             ON CONFLICT(object_id) DO UPDATE SET layout = excluded.layout",
                params![object_id, parsed.as_str()],
            )
            .sql()?;
        Ok(())
    }

    fn duplicate_focused(&self, space_id: &str) -> Result<(), VaultError> {
        let source_id = self.focused_id(space_id)?;
        let source = self.load_object(space_id, &source_id)?;
        let copy = self.create_object(
            space_id,
            source.object_type.clone(),
            &format!("Copy of {}", source.title()),
            None,
        )?;
        let mut doc = self.load_object(space_id, &copy.id)?;
        doc.public_properties = copied_props(&source.public_properties);
        doc.private_properties = copied_props(&source.private_properties);
        doc.public_properties.insert(
            "duplicated_from".to_string(),
            PropertyValue::Text(source.id.clone()),
        );
        doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_and_persist_doc(&mut doc)?;
        // Preserve the source body bytes even when they are opaque (non-Automerge)
        // editor payloads — sign_and_persist rewrites a fresh Automerge document.
        let copy = self.save_object_automerge_bytes(&copy.id, source.automerge_bytes.clone())?;
        let source_files = self.count_rows("object_file_blobs", &source.id)?;
        let copy_files = self.count_rows("object_file_blobs", &copy.id)?;
        let source_views = self.count_rows("object_saved_views", &source.id)?;
        let copy_views = self.count_rows("object_saved_views", &copy.id)?;
        let body_same = body_text(&source) == body_text(&copy)
            && source.automerge_bytes == copy.automerge_bytes;
        let genre = copy
            .public_properties
            .get("genre")
            .and_then(PropertyValue::as_text)
            .unwrap_or("");
        let proof = format!(
            "copy:{};body:{};genre:{genre};source-files:{source_files};copy-files:{copy_files};source-views:{source_views};copy-views:{copy_views}",
            copy.id,
            if body_same { "same" } else { "diff" }
        );
        self.set_meta(&source.id, "duplicate_proof", &proof)
    }

    fn save_focused_as_template(&self, space_id: &str) -> Result<(), VaultError> {
        let object_id = self.focused_id(space_id)?;
        let doc = self.load_object(space_id, &object_id)?;
        let type_key = doc.object_type.canonical_name().to_string();
        let saved = self.save_template_bytes(
            space_id,
            None,
            &format!("Template of {}", doc.title()),
            &type_key,
            doc.automerge_bytes.clone(),
        )?;
        if let Some(body) = doc
            .public_properties
            .get("body")
            .and_then(PropertyValue::as_text)
        {
            self.set_object_property(&saved.id, "body", "text", body, true)?;
        }
        let proof = format!("template:{};type:{type_key}", saved.id);
        self.set_meta(&object_id, "template_proof", &proof)
    }

    /// Takes a published page down (writes the `down` event) when it is up.
    /// Used by Settings › Privacy & sharing (`ENG.VLT.420.402.COR`).
    pub fn take_down_published(&self, space_id: &str, object_id: &str) -> Result<bool, VaultError> {
        let latest = self.latest_snapshot(object_id)?;
        let Some(origin) = latest.filter(|event| event.kind == "publish") else {
            return Ok(false);
        };
        let event_id = format!("snap-down-{}", uuid::Uuid::new_v4());
        let created_at = chrono::Utc::now().timestamp_millis();
        self.indexer().connection().execute(
            "INSERT INTO object_snapshot_events (event_id, object_id, snapshot_id, space_id, ucan_cid, kind, payload_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'down', ?6, ?7)",
            params![
                event_id,
                object_id,
                origin.snapshot_id,
                space_id,
                origin.ucan_cid,
                origin.payload_json,
                created_at,
            ],
        ).sql()?;
        Ok(true)
    }

    fn toggle_publish(&self, space_id: &str) -> Result<(), VaultError> {
        let object_id = self.focused_id(space_id)?;
        let latest = self.latest_snapshot(&object_id)?;
        if latest.as_ref().is_some_and(|event| event.kind == "publish") {
            let origin = latest.unwrap();
            let event_id = format!("snap-down-{}", uuid::Uuid::new_v4());
            let created_at = chrono::Utc::now().timestamp_millis();
            self.indexer().connection().execute(
                "INSERT INTO object_snapshot_events (event_id, object_id, snapshot_id, space_id, ucan_cid, kind, payload_json, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'down', ?6, ?7)",
                params![
                    event_id,
                    object_id,
                    origin.snapshot_id,
                    space_id,
                    origin.ucan_cid,
                    origin.payload_json,
                    created_at,
                ],
            ).sql()?;
            return Ok(());
        }
        let doc = self.load_object(space_id, &object_id)?;
        let snapshot_id = format!("snap-{}", uuid::Uuid::new_v4());
        let payload_json = serde_json::to_string(&doc.public_properties)?;
        let ucan_body = format!(
            "{{\"v\":1,\"typ\":\"ucan\",\"can\":\"read\",\"src\":\"{object_id}\",\"snap\":\"{snapshot_id}\"}}"
        );
        let ucan_cid = crate::types::Blake3Hash::from_bytes(ucan_body.as_bytes()).to_string();
        let event_id = format!("snap-pub-{}", uuid::Uuid::new_v4());
        let created_at = chrono::Utc::now().timestamp_millis();
        self.indexer().connection().execute(
            "INSERT INTO object_snapshot_events (event_id, object_id, snapshot_id, space_id, ucan_cid, kind, payload_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'publish', ?6, ?7)",
            params![
                event_id,
                object_id,
                snapshot_id,
                space_id,
                ucan_cid,
                payload_json,
                created_at,
            ],
        ).sql()?;
        Ok(())
    }

    fn restore_earliest(&self, space_id: &str) -> Result<(), VaultError> {
        let object_id = self.focused_id(space_id)?;
        let revisions = self.list_revisions(&object_id)?;
        let Some(prior) = revisions.first().cloned() else {
            return Ok(());
        };
        self.write_revision_forward(space_id, &object_id, &prior)?;
        let reread = self
            .list_revisions(&object_id)?
            .into_iter()
            .find(|row| row.revision_id == prior.revision_id);
        let intact = reread.as_ref().is_some_and(|row| row == &prior);
        let doc = self.load_object(space_id, &object_id)?;
        let new_id = self.record_object_revision(space_id, &object_id)?;
        let new_row = self
            .list_revisions(&object_id)?
            .into_iter()
            .find(|row| row.revision_id == new_id);
        let proof = format!(
            "restored:{new_id};seq:{};prior:{}:{}:{}:{};object-title:{};intact:{}",
            new_row.map(|row| row.seq).unwrap_or(0),
            prior.revision_id,
            safe_token(&prior.title),
            prior.seq,
            prior.created_at,
            safe_token(doc.title()),
            if intact { "yes" } else { "no" }
        );
        self.set_meta(&object_id, "restore_proof", &proof)
    }

    fn advance_create_gate(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let attempt = payload_str(payload, "attempt");
        match attempt.as_str() {
            "begin" => {
                let title = {
                    let raw = payload_str(payload, "title");
                    if raw.is_empty() {
                        "Untitled".to_string()
                    } else {
                        raw
                    }
                };
                let doc = self.create_object(space_id, ObjectType::Page, &title, None)?;
                self.write_gate(
                    space_id,
                    &CreateGate {
                        object_id: doc.id.clone(),
                        step: "type".to_string(),
                        editor_focused: false,
                        type_key: String::new(),
                        template_id: String::new(),
                    },
                )?;
                self.set_state(space_id, "focus", &doc.id)?;
            }
            "type" => {
                let Some(mut gate) = self.focused_gate(space_id)? else {
                    return Ok(());
                };
                if gate.step != "type" {
                    return Ok(());
                }
                let type_key = payload_str(payload, "type_key");
                let resolved = self.resolve_type_from_key(space_id, &type_key);
                self.change_object_type(&gate.object_id, resolved)?;
                gate.step = "template".to_string();
                gate.editor_focused = false;
                gate.type_key = type_key;
                self.write_gate(space_id, &gate)?;
            }
            "template" => {
                let Some(mut gate) = self.focused_gate(space_id)? else {
                    return Ok(());
                };
                if gate.step != "template" {
                    return Ok(());
                }
                let template_id = payload_str(payload, "template_id");
                if template_id != "blank" && !template_id.is_empty() {
                    let template = self.load_object(space_id, &template_id)?;
                    if template.object_type != ObjectType::Template {
                        return Ok(());
                    }
                    self.save_object_automerge_bytes(&gate.object_id, template.automerge_bytes)?;
                    self.set_object_property(
                        &gate.object_id,
                        "source_template",
                        "text",
                        &template_id,
                        true,
                    )?;
                }
                gate.step = "editor".to_string();
                gate.editor_focused = true;
                gate.template_id = template_id;
                self.write_gate(space_id, &gate)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn set_focused_cover(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let object_id = self.focused_id(space_id)?;
        let source = payload_str(payload, "source");
        let focal = payload_str(payload, "focal");
        let (focal_x, focal_y) = parse_focal(&focal);
        self.indexer().connection().execute(
            "INSERT INTO object_covers (object_id, source, focal_x, focal_y) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(object_id) DO UPDATE SET source = excluded.source, focal_x = excluded.focal_x, focal_y = excluded.focal_y",
            params![object_id, source, focal_x, focal_y],
        ).sql()?;
        Ok(())
    }

    /// Sprint 57 — real description / icon / cover / width on the focused object.
    fn apply_chrome_action(&self, space_id: &str, payload: &Value) -> Result<(), VaultError> {
        let object_id = {
            let focused = payload_str(payload, "object_id");
            if focused.is_empty() {
                self.focused_id(space_id)?
            } else {
                focused
            }
        };
        let icon = {
            let raw = payload_str(payload, "icon");
            if raw.is_empty() {
                None
            } else {
                Some(raw)
            }
        };
        let description = {
            let raw = payload_str(payload, "description");
            if raw.is_empty() {
                None
            } else {
                Some(raw)
            }
        };
        let cover = {
            let source = payload_str(payload, "cover");
            if source.is_empty() {
                None
            } else {
                let focal = payload_str(payload, "focal");
                let (focal_x, focal_y) = parse_focal(&focal);
                Some(crate::templates_ops::Cover {
                    source,
                    focal_x,
                    focal_y,
                })
            }
        };
        let full_width = payload_str(payload, "width") == "full"
            || payload
                .get("full_width")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
        let _ = self.apply_chrome_fields(&object_id, icon, cover, description, full_width)?;
        Ok(())
    }

    fn recommended_for(&self, space_id: &str, doc: &ObjectDoc) -> ObjectLayout {
        if let Ok(Some(settings)) = self.load_settings(space_id, doc.object_type.canonical_name()) {
            if let Some(layout) = ObjectLayout::parse(&settings.layout) {
                return layout;
            }
        }
        recommended_layout(&doc.object_type)
    }

    fn active_layout(&self, space_id: &str, doc: &ObjectDoc) -> ObjectLayout {
        if let Ok(Some(layout)) = self.layout_override(&doc.id) {
            if let Some(parsed) = ObjectLayout::parse(&layout) {
                return parsed;
            }
        }
        self.recommended_for(space_id, doc)
    }

    fn sidebar_projection(
        &self,
        space_id: &str,
        doc: &ObjectDoc,
        settings: &TypeChromeSettings,
        docs: &[ObjectDoc],
    ) -> Result<(String, String), VaultError> {
        let mut featured = Vec::new();
        let mut sidebar = Vec::new();
        for (key, value) in doc
            .public_properties
            .iter()
            .chain(doc.private_properties.iter())
        {
            if skipped_property(key) {
                continue;
            }
            match zone_for(key, value, settings) {
                "featured" => featured.push(format!("{key}={}", prop_text(value))),
                "sidebar" => sidebar.push(format!("{key}={}", prop_text(value))),
                _ => {}
            }
        }
        featured.sort();
        sidebar.sort();
        let singular = if settings.singular_name.is_empty() {
            doc.object_type.display_name().to_string()
        } else if self
            .load_settings(space_id, doc.object_type.canonical_name())?
            .is_some()
        {
            settings.singular_name.clone()
        } else {
            doc.object_type.display_name().to_string()
        };
        let mut groups = Vec::new();
        groups.push(format!("type:{singular}:{}", sidebar.join(",")));
        let filings = self.filings(&doc.id)?;
        for collection_id in filings {
            let title = docs
                .iter()
                .find(|candidate| candidate.id == collection_id)
                .map(|candidate| candidate.title().to_string())
                .unwrap_or_else(|| collection_id.clone());
            let mut props = self.collection_props(&doc.id, &collection_id)?;
            props.sort();
            groups.push(format!(
                "collection:{}:{}",
                safe_token(&title),
                props.join(",")
            ));
        }
        Ok((featured.join(","), groups.join(";")))
    }

    fn publish_proof(&self, space_id: &str, object_id: &str) -> Result<String, VaultError> {
        let Some(latest) = self.latest_snapshot(object_id)? else {
            return Ok(String::new());
        };
        let origin = self.origin_publish(object_id, &latest.snapshot_id)?;
        let origin_intact = origin.as_ref().is_some_and(|event| event.kind == "publish");
        let doc = self.load_object(space_id, object_id)?;
        let private_marker = doc
            .private_properties
            .values()
            .filter_map(PropertyValue::as_text)
            .find(|text| !text.is_empty())
            .unwrap_or("");
        let stripped = private_marker.is_empty() || !latest.payload_json.contains(private_marker);
        let readable = latest.kind == "publish"
            && self
                .read_snapshot(&latest.snapshot_id, &latest.ucan_cid)?
                .is_some();
        let grants = self.list_share_grants(&space_id.to_string())?.len();
        let state = if latest.kind == "publish" {
            "published"
        } else {
            "down"
        };
        Ok(format!(
            "state:{state};ucan:{};acl:{grants};private:{};readable:{};origin-intact:{}",
            latest.ucan_cid,
            if stripped { "stripped" } else { "leaked" },
            if readable { "yes" } else { "no" },
            if origin_intact { "yes" } else { "no" }
        ))
    }

    fn read_snapshot(
        &self,
        snapshot_id: &str,
        presented_ucan: &str,
    ) -> Result<Option<String>, VaultError> {
        let latest = self.indexer().connection().query_row(
            "SELECT kind, ucan_cid, payload_json FROM object_snapshot_events WHERE snapshot_id = ?1 ORDER BY created_at DESC LIMIT 1",
            params![snapshot_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        ).optional().sql()?;
        Ok(latest.and_then(|(kind, ucan, payload)| {
            if kind == "publish" && ucan == presented_ucan {
                Some(payload)
            } else {
                None
            }
        }))
    }

    fn cover_line(&self, _space_id: &str, doc: &ObjectDoc) -> Result<String, VaultError> {
        let cover = self
            .indexer()
            .connection()
            .query_row(
                "SELECT source, focal_x, focal_y FROM object_covers WHERE object_id = ?1",
                params![doc.id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, f64>(1)?,
                        row.get::<_, f64>(2)?,
                    ))
                },
            )
            .optional()
            .sql()?;
        let icon = doc
            .public_properties
            .get("icon")
            .and_then(PropertyValue::as_text)
            .unwrap_or("");
        let (source, focal) = match cover {
            Some((source, x, y)) => (source, format!("{x:.2},{y:.2}")),
            None => (String::new(), String::new()),
        };
        Ok(format!("cover:{source}@{focal};icon:{icon}"))
    }

    fn write_revision_forward(
        &self,
        space_id: &str,
        object_id: &str,
        revision: &RevisionRow,
    ) -> Result<(), VaultError> {
        let stored: StoredProps = serde_json::from_str(&revision.properties_json)?;
        let mut doc = self.load_object(space_id, object_id)?;
        doc.public_properties = stored.public;
        doc.private_properties = stored.private;
        doc.public_properties.insert(
            "title".to_string(),
            PropertyValue::Text(revision.title.clone()),
        );
        doc.automerge_bytes = revision.body_bytes.clone();
        doc.updated_at = chrono::Utc::now().timestamp_millis();
        self.sign_and_persist_doc(&mut doc)
    }

    fn space_docs(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        let capability = QueryCapability::owner();
        self.query_objects(space_id, None, &[], Some(&capability))
    }

    fn load_object(&self, space_id: &str, object_id: &str) -> Result<ObjectDoc, VaultError> {
        self.space_docs(space_id)?
            .into_iter()
            .find(|doc| doc.id == object_id)
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))
    }

    fn focused_id(&self, space_id: &str) -> Result<String, VaultError> {
        let id = self.get_state(space_id, "focus")?;
        if id.is_empty() {
            Err(VaultError::ObjectNotFound("no focused object".into()))
        } else {
            Ok(id)
        }
    }

    fn payload_type_key(&self, space_id: &str, payload: &Value) -> Result<String, VaultError> {
        let explicit = payload_str(payload, "type_key");
        if !explicit.is_empty() {
            return Ok(explicit);
        }
        let focus = self.get_state(space_id, "focus")?;
        if !focus.is_empty() {
            if let Ok(doc) = self.load_object(space_id, &focus) {
                return Ok(doc.object_type.canonical_name().to_string());
            }
        }
        let last = self.get_state(space_id, "last_type")?;
        if last.is_empty() {
            Ok("note".to_string())
        } else {
            Ok(last)
        }
    }

    fn settings_for_type(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<TypeChromeSettings, VaultError> {
        if let Some(saved) = self.load_settings(space_id, type_key)? {
            return Ok(saved);
        }
        let resolved = self.resolve_type_from_key(space_id, type_key);
        Ok(TypeChromeSettings {
            singular_name: resolved.display_name().to_string(),
            plural_name: resolved.plural_name(),
            icon_token: "star".to_string(),
            layout: recommended_layout(&resolved).as_str().to_string(),
            header_alignment: "left".to_string(),
            full_width: false,
            featured_draw: "line".to_string(),
            default_template_id: String::new(),
            default_view: String::new(),
            placements: BTreeMap::new(),
        })
    }

    fn load_settings(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<Option<TypeChromeSettings>, VaultError> {
        let json = self.indexer().connection().query_row(
            "SELECT settings_json FROM type_chrome_settings WHERE space_id = ?1 AND type_key = ?2",
            params![space_id, type_key],
            |row| row.get::<_, String>(0),
        ).optional().sql()?;
        match json {
            Some(json) => Ok(Some(serde_json::from_str(&json)?)),
            None => Ok(None),
        }
    }

    fn write_settings(
        &self,
        space_id: &str,
        type_key: &str,
        settings: &TypeChromeSettings,
    ) -> Result<(), VaultError> {
        let json = serde_json::to_string(settings)?;
        self.indexer().connection().execute(
            "INSERT INTO type_chrome_settings (space_id, type_key, settings_json) VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, type_key) DO UPDATE SET settings_json = excluded.settings_json",
            params![space_id, type_key, json],
        ).sql()?;
        Ok(())
    }

    fn layout_override(&self, object_id: &str) -> Result<Option<String>, VaultError> {
        self.indexer()
            .connection()
            .query_row(
                "SELECT layout FROM object_layout_overrides WHERE object_id = ?1",
                params![object_id],
                |row| row.get(0),
            )
            .optional()
            .sql()
    }

    fn list_revisions(&self, object_id: &str) -> Result<Vec<RevisionRow>, VaultError> {
        let mut stmt = self
            .indexer()
            .connection()
            .prepare(
                "SELECT revision_id, seq, created_at, title, properties_json, body_bytes
             FROM object_revisions WHERE object_id = ?1 ORDER BY seq ASC",
            )
            .sql()?;
        let rows = stmt
            .query_map(params![object_id], |row| {
                Ok(RevisionRow {
                    revision_id: row.get(0)?,
                    seq: row.get(1)?,
                    created_at: row.get(2)?,
                    title: row.get(3)?,
                    properties_json: row.get(4)?,
                    body_bytes: row.get(5)?,
                })
            })
            .sql()?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.sql()?);
        }
        Ok(out)
    }

    fn next_revision_seq(&self, object_id: &str) -> Result<i64, VaultError> {
        let max_seq: Option<i64> = self
            .indexer()
            .connection()
            .query_row(
                "SELECT MAX(seq) FROM object_revisions WHERE object_id = ?1",
                params![object_id],
                |row| row.get(0),
            )
            .sql()?;
        Ok(max_seq.unwrap_or(0) + 1)
    }

    fn latest_snapshot(&self, object_id: &str) -> Result<Option<SnapshotEvent>, VaultError> {
        self.indexer()
            .connection()
            .query_row(
                "SELECT event_id, snapshot_id, ucan_cid, kind, payload_json, created_at
             FROM object_snapshot_events WHERE object_id = ?1 ORDER BY created_at DESC LIMIT 1",
                params![object_id],
                snapshot_row,
            )
            .optional()
            .sql()
    }

    fn origin_publish(
        &self,
        object_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<SnapshotEvent>, VaultError> {
        self.indexer()
            .connection()
            .query_row(
                "SELECT event_id, snapshot_id, ucan_cid, kind, payload_json, created_at
             FROM object_snapshot_events
             WHERE object_id = ?1 AND snapshot_id = ?2 AND kind = 'publish'
             ORDER BY created_at ASC LIMIT 1",
                params![object_id, snapshot_id],
                snapshot_row,
            )
            .optional()
            .sql()
    }

    fn filings(&self, object_id: &str) -> Result<Vec<String>, VaultError> {
        let filings = self.indexer().list_filings_for_object(object_id)?;
        Ok(filings.into_iter().map(|f| f.collection_id).collect())
    }

    fn collection_props(
        &self,
        object_id: &str,
        collection_id: &str,
    ) -> Result<Vec<String>, VaultError> {
        let mut stmt = self
            .indexer()
            .connection()
            .prepare(
                "SELECT prop_key, prop_value FROM object_collection_props
             WHERE object_id = ?1 AND collection_id = ?2 ORDER BY prop_key ASC",
            )
            .sql()?;
        let rows = stmt
            .query_map(params![object_id, collection_id], |row| {
                Ok(format!(
                    "{}={}",
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?
                ))
            })
            .sql()?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.sql()?);
        }
        Ok(out)
    }

    fn count_rows(&self, table: &str, object_id: &str) -> Result<usize, VaultError> {
        // Sprint 39 dropped these side tables; count from object data instead.
        match table {
            "object_file_blobs" => {
                if let Some(doc) = self.get_object(object_id)? {
                    let has = doc.public_properties.contains_key("cid")
                        || doc.public_properties.contains_key("blob_key");
                    return Ok(usize::from(has));
                }
                return Ok(0);
            }
            "object_saved_views" => {
                return Ok(self.views_of(object_id).map(|v| v.len()).unwrap_or(0));
            }
            _ => {}
        }
        let exists: i64 = self
            .indexer()
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                params![table],
                |row| row.get(0),
            )
            .unwrap_or(0);
        if exists == 0 {
            return Ok(0);
        }
        let sql = match table {
            "object_file_blobs" => "SELECT COUNT(*) FROM object_file_blobs WHERE object_id = ?1",
            "object_saved_views" => "SELECT COUNT(*) FROM object_saved_views WHERE object_id = ?1",
            _ => return Ok(0),
        };
        let count: i64 = self
            .indexer()
            .connection()
            .query_row(sql, params![object_id], |row| row.get(0))
            .sql()?;
        Ok(count as usize)
    }

    fn focused_gate(&self, space_id: &str) -> Result<Option<CreateGate>, VaultError> {
        let focus = self.get_state(space_id, "focus")?;
        self.gate_for_focus(space_id, &focus)
    }

    fn gate_for_focus(
        &self,
        _space_id: &str,
        object_id: &str,
    ) -> Result<Option<CreateGate>, VaultError> {
        if object_id.is_empty() {
            return Ok(None);
        }
        self.indexer().connection().query_row(
            "SELECT object_id, step, editor_focused, type_key, template_id FROM object_create_gates WHERE object_id = ?1",
            params![object_id],
            |row| {
                Ok(CreateGate {
                    object_id: row.get(0)?,
                    step: row.get(1)?,
                    editor_focused: row.get::<_, i64>(2)? != 0,
                    type_key: row.get(3)?,
                    template_id: row.get(4)?,
                })
            },
        ).optional().sql()
    }

    fn write_gate(&self, space_id: &str, gate: &CreateGate) -> Result<(), VaultError> {
        self.indexer().connection().execute(
            "INSERT INTO object_create_gates (object_id, space_id, step, editor_focused, type_key, template_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(object_id) DO UPDATE SET
                step = excluded.step,
                editor_focused = excluded.editor_focused,
                type_key = excluded.type_key,
                template_id = excluded.template_id",
            params![
                gate.object_id,
                space_id,
                gate.step,
                if gate.editor_focused { 1 } else { 0 },
                gate.type_key,
                gate.template_id,
            ],
        ).sql()?;
        Ok(())
    }

    fn set_state(&self, space_id: &str, key: &str, value: &str) -> Result<(), VaultError> {
        self.indexer().connection().execute(
            "INSERT INTO space_chrome_state (space_id, state_key, state_value) VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, state_key) DO UPDATE SET state_value = excluded.state_value",
            params![space_id, key, value],
        ).sql()?;
        Ok(())
    }

    fn get_state(&self, space_id: &str, key: &str) -> Result<String, VaultError> {
        let value = self
            .indexer()
            .connection()
            .query_row(
                "SELECT state_value FROM space_chrome_state WHERE space_id = ?1 AND state_key = ?2",
                params![space_id, key],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .sql()?;
        Ok(value.unwrap_or_default())
    }

    fn set_meta(&self, object_id: &str, key: &str, value: &str) -> Result<(), VaultError> {
        self.indexer().connection().execute(
            "INSERT INTO object_chrome_meta (object_id, meta_key, meta_value) VALUES (?1, ?2, ?3)
             ON CONFLICT(object_id, meta_key) DO UPDATE SET meta_value = excluded.meta_value",
            params![object_id, key, value],
        ).sql()?;
        Ok(())
    }

    fn get_meta(&self, object_id: &str, key: &str) -> Result<String, VaultError> {
        let value = self
            .indexer()
            .connection()
            .query_row(
                "SELECT meta_value FROM object_chrome_meta WHERE object_id = ?1 AND meta_key = ?2",
                params![object_id, key],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .sql()?;
        Ok(value.unwrap_or_default())
    }
}

fn snapshot_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SnapshotEvent> {
    Ok(SnapshotEvent {
        event_id: row.get(0)?,
        snapshot_id: row.get(1)?,
        ucan_cid: row.get(2)?,
        kind: row.get(3)?,
        payload_json: row.get(4)?,
        created_at: row.get(5)?,
    })
}

fn layout_catalog(docs: &[ObjectDoc], recommend: impl Fn(&ObjectDoc) -> ObjectLayout) -> String {
    let present: BTreeSet<&str> = docs.iter().map(|doc| recommend(doc).as_str()).collect();
    const ORDER: [&str; 8] = [
        "document",
        "note",
        "task",
        "profile",
        "bookmark",
        "query",
        "collection",
        "media",
    ];
    ORDER
        .iter()
        .filter(|name| present.contains(*name))
        .map(|name| format!("{name}:{name}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn settings_line(settings: &TypeChromeSettings) -> String {
    format!(
        "singular:{};plural:{};icon:{};layout:{};align:{};width:{};draw:{}",
        settings.singular_name,
        settings.plural_name,
        settings.icon_token,
        settings.layout,
        settings.header_alignment,
        if settings.full_width {
            "full"
        } else {
            "normal"
        },
        settings.featured_draw
    )
}

fn placements_line(settings: &TypeChromeSettings) -> String {
    settings
        .placements
        .iter()
        .map(|(key, zone)| format!("{key}={zone}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn menu_actions(view: &ChromeView) -> String {
    let mut actions = Vec::new();
    if view.allow_open_layout {
        actions.push("open-layout");
    }
    if view.allow_duplicate {
        actions.push("duplicate");
    }
    if view.allow_copy_link {
        actions.push("copy-link");
    }
    if view.allow_save_template {
        actions.push("save-template");
    }
    if view.allow_publish {
        actions.push("publish");
    }
    actions.join(",")
}

fn history_line(revisions: &[RevisionRow]) -> String {
    revisions
        .iter()
        .map(|row| {
            format!(
                "{}:{}:{}:{}",
                row.revision_id,
                safe_token(&row.title),
                row.seq,
                row.created_at
            )
        })
        .collect::<Vec<_>>()
        .join("|")
}

fn stable_link(space_id: &str, object_id: &str) -> String {
    format!("central://space/{space_id}/object/{object_id}")
}

fn is_readonly(doc: &ObjectDoc) -> bool {
    doc.public_properties
        .get("readonly")
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
        || doc
            .private_properties
            .get("readonly")
            .and_then(PropertyValue::as_bool)
            .unwrap_or(false)
}

fn skipped_property(key: &str) -> bool {
    matches!(
        key,
        "title"
            | "name"
            | "full_name"
            | "icon"
            | "icon_color"
            | "body"
            | "readonly"
            | "duplicated_from"
            | "source_template"
            | "awaiting_type"
            | "saved_view"
            | "saved_views"
            | "view_id"
    )
}

fn copied_props(source: &BTreeMap<String, PropertyValue>) -> BTreeMap<String, PropertyValue> {
    source
        .iter()
        .filter(|(key, value)| !skip_copy(key) && !matches!(value, PropertyValue::CidAttachment(_)))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

fn skip_copy(key: &str) -> bool {
    // CVS.BLK.410.203: property values + body copy; file bytes and saved views stay on source.
    matches!(
        key,
        "saved_view"
            | "saved_views"
            | "view_id"
            | "duplicated_from"
            | "cid"
            | "blob_key"
            | "size"
            | crate::model::query::VIEW_ORDER_KEY
    ) || key.starts_with("file_")
        || key.starts_with(crate::model::query::VIEW_PROP_PREFIX)
}

fn zone_for(key: &str, value: &PropertyValue, settings: &TypeChromeSettings) -> &'static str {
    if let Some(zone) = settings.placements.get(key) {
        return match zone.as_str() {
            "featured" => "featured",
            "sidebar" => "sidebar",
            "files" => "files",
            "hidden" => "hidden",
            _ => "sidebar",
        };
    }
    if matches!(value, PropertyValue::CidAttachment(_)) || key.starts_with("file_") {
        return "files";
    }
    if key == "status" || key == "priority" {
        return "featured";
    }
    "sidebar"
}

fn prop_text(value: &PropertyValue) -> String {
    match value {
        PropertyValue::Text(text) | PropertyValue::Select(text) => text.clone(),
        PropertyValue::Number(number) => format!("{number}"),
        PropertyValue::Boolean(flag) => flag.to_string(),
        PropertyValue::DateTime(stamp) => stamp.to_string(),
        PropertyValue::MultiSelect(items) => items.join("|"),
        PropertyValue::Object(id) => id.clone(),
        PropertyValue::CidAttachment(cid) => cid.to_string(),
        PropertyValue::Objects(ids) => ids.join(", "),
        PropertyValue::Url(s) | PropertyValue::Email(s) | PropertyValue::Phone(s) => s.clone(),
        PropertyValue::Files(ids) => ids.join(", "),
        PropertyValue::MultiValueConflict(_) => "conflict".to_string(),
    }
}

fn body_text(doc: &ObjectDoc) -> String {
    doc.public_properties
        .get("body")
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}

fn payload_str(payload: &Value, key: &str) -> String {
    payload
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn parse_pairs(input: &str, pair_sep: char, kv_sep: char) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for part in input.split(pair_sep) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((key, value)) = part.split_once(kv_sep) {
            out.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    out
}

fn parse_focal(raw: &str) -> (f64, f64) {
    let mut parts = raw.split(',');
    let x: f64 = parts
        .next()
        .and_then(|part| part.trim().parse().ok())
        .unwrap_or(0.5);
    let y: f64 = parts
        .next()
        .and_then(|part| part.trim().parse().ok())
        .unwrap_or(0.5);
    (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
}

fn safe_token(value: &str) -> String {
    value.replace(['|', ':', ';', ','], " ")
}
