//! Sprint 23 — search states, deep links, sync, Space home, and wiki drag.
//!
//! Object reads go through [`VaultManager::query_objects`]. Each Space has the one
//! conversation Sprint 19 creates with it (`conv-{space_id}`), and that object
//! stays for the life of the Space.

use super::{VaultError, VaultManager};
use crate::types::{
    ObjectDoc, ObjectType, ObjectTypeLayoutConfig, PropertyValue, QueryCapability, SYSTEM_ROLE_KEY,
};
use rusqlite::{params, OptionalExtension};
use std::collections::BTreeSet;

pub const SPACE_CONVERSATION_ROLE: &str = "space_conversation";

const KEY_CONVERSATION: &str = "s23_conversation_id";
const KEY_ICON: &str = "s23_icon";
const KEY_DESCRIPTION: &str = "s23_description";
const KEY_HOME: &str = "s23_home";
const KEY_SYNC_PHASE: &str = "s23_sync_phase";
const KEY_SYNC_RELAY: &str = "s23_sync_relay";
const KEY_SYNC_LAN: &str = "s23_sync_lan";
const KEY_SYNC_DIRECT: &str = "s23_sync_direct";
const KEY_SYNCED_MS: &str = "s23_synced_ms";
const KEY_QUERY: &str = "s23_search_query";
const KEY_AUTHOR: &str = "s23_search_author";
const KEY_OPENED: &str = "s23_opened";
const KEY_LINKS: &str = "s23_links";
const KEY_LINK_INDEX: &str = "s23_link_index";
const KEY_LINK_OPEN: &str = "s23_link_open";
const KEY_FOCUS_OBJECT: &str = "s23_focus_object";
const KEY_BENTO: &str = "s23_bento_type";
const KEY_JOURNAL_CREATED: &str = "s23_journal_created";
const KEY_BIN_ACTION: &str = "s23_bin_action";
const KEY_BIN_IDS: &str = "s23_bin_ids";
const KEY_BIN_DONE: &str = "s23_bin_done";
const KEY_SURFACE_TYPE: &str = "s23_surface_type";
const KEY_ACTIVE_SURFACE: &str = "s23_active_surface";

fn sql<T>(result: Result<T, rusqlite::Error>) -> Result<T, VaultError> {
    result.map_err(|err| VaultError::Indexer(err.into()))
}

fn clean(value: &str) -> String {
    value.replace(['|', ','], " ")
}

fn split_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

fn today() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncPhase {
    Unknown,
    Offline,
    Syncing,
    Synced,
    Error,
}

impl SyncPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Offline => "offline",
            Self::Syncing => "syncing",
            Self::Synced => "synced",
            Self::Error => "error",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw {
            "offline" => Self::Offline,
            "syncing" => Self::Syncing,
            "synced" => Self::Synced,
            "error" => Self::Error,
            _ => Self::Unknown,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Unknown => Self::Offline,
            Self::Offline => Self::Syncing,
            Self::Syncing => Self::Synced,
            Self::Synced => Self::Error,
            Self::Error => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceSyncDetail {
    pub phase: SyncPhase,
    pub relay: u32,
    pub lan: u32,
    pub direct: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchHitKind {
    Title,
    Block,
    Message,
}

impl SearchHitKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Title => "title",
            Self::Block => "block",
            Self::Message => "message",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub kind: SearchHitKind,
    pub space_id: String,
    pub space_name: String,
    pub object_id: String,
    pub title: String,
    pub target_id: String,
    pub snippet: String,
    pub author: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeepLinkKind {
    Space,
    Object,
    Block,
    File,
    Member,
}

impl DeepLinkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Space => "space",
            Self::Object => "object",
            Self::Block => "block",
            Self::File => "file",
            Self::Member => "member",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "space" => Some(Self::Space),
            "object" => Some(Self::Object),
            "block" => Some(Self::Block),
            "file" => Some(Self::File),
            "member" => Some(Self::Member),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedLink {
    pub kind: DeepLinkKind,
    pub id: String,
    pub space_id: String,
    pub title: String,
    pub block_id: Option<String>,
}

pub fn format_deep_link(kind: DeepLinkKind, id: &str, extra: Option<&str>) -> String {
    match kind {
        DeepLinkKind::Space => format!("central://space/{id}"),
        DeepLinkKind::Object => format!("central://object/{id}"),
        DeepLinkKind::Block => format!("central://block/{id}/{}", extra.unwrap_or("")),
        DeepLinkKind::File => format!("central://file/{id}"),
        DeepLinkKind::Member => format!("central://member/{id}"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    Import,
    Export,
}

impl WorkKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Export => "export",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Mention,
    Reaction,
}

impl NoticeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mention => "mention",
            Self::Reaction => "reaction",
        }
    }

    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "mention" => Some(Self::Mention),
            "reaction" => Some(Self::Reaction),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceNotice {
    pub id: String,
    pub kind: NoticeKind,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceProfile {
    pub space_id: String,
    pub name: String,
    pub icon: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceHome {
    Bentos,
    Graph,
    Object(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sprint23Entry {
    pub key: String,
    pub title: String,
    pub kind: String,
    pub meta: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WikiKind {
    Folder,
    Page,
}

impl WikiKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Folder => "folder",
            Self::Page => "page",
        }
    }

    fn parse(raw: &str) -> Self {
        match raw {
            "page" => Self::Page,
            _ => Self::Folder,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikiNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: WikiKind,
    pub title: String,
    pub position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalOpen {
    pub date: String,
    pub object_id: String,
    pub title: String,
    pub created: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinBulkAction {
    Restore,
    Purge,
}

impl BinBulkAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Restore => "restore",
            Self::Purge => "purge",
        }
    }

    fn parse(raw: &str) -> Self {
        match raw {
            "purge" => Self::Purge,
            _ => Self::Restore,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeSurfaceKind {
    Document,
    RecordList,
}

impl TypeSurfaceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::RecordList => "record",
        }
    }

    fn parse(raw: &str) -> Self {
        match raw {
            "record" | "record_list" => Self::RecordList,
            _ => Self::Document,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSurface {
    pub id: String,
    pub type_key: String,
    pub kind: TypeSurfaceKind,
    pub title: String,
    pub position: i64,
}

struct BentoRow {
    id: String,
    type_key: String,
    #[allow(dead_code)]
    position: i64,
    hidden: bool,
    removed: bool,
    row_cap: i64,
}

struct WorkRow {
    progress: i64,
    cancelled: bool,
}

impl VaultManager {
    pub(super) fn ensure_sprint23(&self) -> Result<(), VaultError> {
        self.ensure_schema()?;
        let spaces = self.list_spaces()?;
        for space in spaces {
            let conversation = self.ensure_space_conversation(&space.space_id)?;
            self.put_state(&space.space_id, KEY_CONVERSATION, &conversation.id)?;
        }
        Ok(())
    }

    pub fn space_conversation(
        &self,
        space_id: &str,
        capability: &QueryCapability,
    ) -> Result<ObjectDoc, VaultError> {
        if !capability.allows_space(space_id) {
            return Err(VaultError::ObjectNotFound(space_id.to_string()));
        }
        self.find_conversation(space_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(format!("conversation:{space_id}")))
    }

    pub fn conversation_count(&self, space_id: &str) -> Result<usize, VaultError> {
        let mut count = 0;
        for id in self.object_ids(space_id)? {
            if let Some(doc) = self.get_object(&id)? {
                if doc_is_conversation(&doc) {
                    count += 1;
                }
            }
        }
        Ok(count)
    }

    pub(super) fn reject_conversation_mutation(&self, object_id: &str) -> Result<(), VaultError> {
        if self.is_space_conversation(object_id)? {
            Err(VaultError::ConversationStays)
        } else {
            Ok(())
        }
    }

    pub fn try_delete_space(&self, space_id: &str, typed_name: &str) -> Result<bool, VaultError> {
        let profile = self.space_profile(space_id)?;
        if typed_name.trim() != profile.name {
            return Ok(false);
        }
        self.remove_space(space_id)?;
        Ok(true)
    }

    pub fn set_object_author(&self, object_id: &str, author: &str) -> Result<(), VaultError> {
        self.set_typed_property(
            object_id,
            "author",
            PropertyValue::Text(author.trim().to_string()),
            true,
        )?;
        Ok(())
    }

    pub fn append_block(&self, object_id: &str, body: &str) -> Result<String, VaultError> {
        self.ensure_schema()?;
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        let position: i64 = sql(self.conn().query_row(
            "SELECT COUNT(*) FROM sprint23_blocks WHERE object_id = ?1",
            params![object_id],
            |row| row.get(0),
        ))?;
        let block_id = format!("blk-{}", uuid::Uuid::new_v4());
        sql(self.conn().execute(
            "INSERT INTO sprint23_blocks (block_id, object_id, space_id, position, body)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![block_id, object_id, doc.space_id, position, body],
        ))?;
        Ok(block_id)
    }

    pub fn append_message(
        &self,
        space_id: &str,
        author: &str,
        body: &str,
    ) -> Result<String, VaultError> {
        self.ensure_schema()?;
        let conversation = self.ensure_space_conversation(space_id)?;
        self.put_state(space_id, KEY_CONVERSATION, &conversation.id)?;
        let message_id = format!("msg-{}", uuid::Uuid::new_v4());
        let created_at = chrono::Utc::now().timestamp_millis();
        sql(self.conn().execute(
            "INSERT INTO sprint23_messages (message_id, space_id, author_id, body, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![message_id, space_id, author.trim(), body, created_at],
        ))?;
        Ok(message_id)
    }

    pub fn set_search_query(&self, space_id: &str, query: &str) -> Result<(), VaultError> {
        self.put_state(space_id, KEY_QUERY, query.trim())?;
        self.put_state(space_id, KEY_AUTHOR, "")?;
        self.put_state(space_id, KEY_OPENED, "")?;
        Ok(())
    }

    pub fn search_readable(
        &self,
        query: &str,
        author: Option<&str>,
        capability: &QueryCapability,
    ) -> Result<Vec<SearchHit>, VaultError> {
        self.ensure_schema()?;
        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let author = author.map(str::trim).filter(|value| !value.is_empty());
        let mut titles = Vec::new();
        let mut blocks = Vec::new();
        let mut messages = Vec::new();
        for space in self.list_spaces()? {
            if !capability.allows_space(&space.space_id) {
                continue;
            }
            let docs = self.query_objects(&space.space_id, None, &[], Some(capability))?;
            for doc in docs {
                let object_author = object_author(&doc);
                if !author_matches(&object_author, author) {
                    continue;
                }
                if contains_query(doc.title(), query) {
                    titles.push(SearchHit {
                        kind: SearchHitKind::Title,
                        space_id: space.space_id.clone(),
                        space_name: space.name.clone(),
                        object_id: doc.id.clone(),
                        title: doc.title().to_string(),
                        target_id: doc.id.clone(),
                        snippet: doc.title().to_string(),
                        author: object_author,
                    });
                    continue;
                }
                if let Some((block_id, body)) = self.first_block_match(&doc.id, query)? {
                    blocks.push(SearchHit {
                        kind: SearchHitKind::Block,
                        space_id: space.space_id.clone(),
                        space_name: space.name.clone(),
                        object_id: doc.id.clone(),
                        title: doc.title().to_string(),
                        target_id: block_id,
                        snippet: body,
                        author: object_author,
                    });
                }
            }
            if messages_allowed(capability, &self.state(&space.space_id, KEY_CONVERSATION)?) {
                for (message_id, message_author, body) in self.messages_in(&space.space_id)? {
                    if !author_matches(&message_author, author) || !contains_query(&body, query) {
                        continue;
                    }
                    messages.push(SearchHit {
                        kind: SearchHitKind::Message,
                        space_id: space.space_id.clone(),
                        space_name: space.name.clone(),
                        object_id: self.state(&space.space_id, KEY_CONVERSATION)?,
                        title: body.clone(),
                        target_id: message_id,
                        snippet: body,
                        author: message_author,
                    });
                }
            }
        }
        sort_hits(&mut titles);
        sort_hits(&mut blocks);
        sort_hits(&mut messages);
        titles.append(&mut blocks);
        titles.append(&mut messages);
        Ok(titles)
    }

    pub fn open_first_snippet(&self, space_id: &str) -> Result<(), VaultError> {
        let hits = self.search_hits_for_space(space_id)?;
        let Some(hit) = hits
            .into_iter()
            .find(|hit| hit.kind != SearchHitKind::Title)
        else {
            return Ok(());
        };
        let line = match hit.kind {
            SearchHitKind::Title => String::new(),
            SearchHitKind::Block => format!("open:block:{}@{}", clean(&hit.title), hit.target_id),
            SearchHitKind::Message => {
                format!("open:message:{}@{}", clean(&hit.snippet), hit.target_id)
            }
        };
        self.put_state(space_id, KEY_OPENED, &line)?;
        Ok(())
    }

    pub fn cycle_search_author(&self, space_id: &str) -> Result<(), VaultError> {
        let query = self.state(space_id, KEY_QUERY)?;
        let current = self.state(space_id, KEY_AUTHOR)?;
        let hits = self.search_readable(&query, None, &QueryCapability::owner())?;
        let mut authors: Vec<String> = hits
            .iter()
            .map(|hit| hit.author.clone())
            .filter(|author| !author.is_empty())
            .collect();
        authors.sort();
        authors.dedup();
        let next = if current.is_empty() {
            authors.first().cloned().unwrap_or_default()
        } else {
            match authors.iter().position(|author| author == &current) {
                Some(index) if index + 1 < authors.len() => authors[index + 1].clone(),
                _ => String::new(),
            }
        };
        self.put_state(space_id, KEY_AUTHOR, &next)?;
        Ok(())
    }

    pub fn search_results_line(&self, space_id: &str) -> Result<String, VaultError> {
        let opened = self.state(space_id, KEY_OPENED)?;
        if !opened.is_empty() {
            return Ok(opened);
        }
        Ok(format_results(&self.search_hits_for_space(space_id)?))
    }

    pub fn search_scope_line(&self, space_id: &str) -> Result<String, VaultError> {
        let hits = self.search_hits_for_space(space_id)?;
        let author = self.state(space_id, KEY_AUTHOR)?;
        Ok(format_scope(&hits, &author))
    }

    pub fn stage_deep_links(&self, space_id: &str, urls: &[String]) -> Result<(), VaultError> {
        self.put_state(space_id, KEY_LINKS, &urls.join("\n"))?;
        self.put_state(space_id, KEY_LINK_INDEX, "0")?;
        self.put_state(space_id, KEY_LINK_OPEN, "")?;
        Ok(())
    }

    pub fn resolve_deep_link(
        &self,
        url: &str,
        capability: &QueryCapability,
    ) -> Result<ResolvedLink, VaultError> {
        let rest = url
            .trim()
            .strip_prefix("central://")
            .ok_or_else(|| VaultError::ObjectNotFound(url.to_string()))?;
        let mut parts = rest.split('/');
        let kind = DeepLinkKind::parse(parts.next().unwrap_or(""))
            .ok_or_else(|| VaultError::ObjectNotFound(url.to_string()))?;
        let id = parts.next().unwrap_or("").to_string();
        let extra = parts.next().map(str::to_string);
        if id.is_empty() {
            return Err(VaultError::ObjectNotFound(url.to_string()));
        }
        match kind {
            DeepLinkKind::Space => {
                let space = self
                    .list_spaces()?
                    .into_iter()
                    .find(|space| space.space_id == id)
                    .ok_or_else(|| VaultError::ObjectNotFound(id.clone()))?;
                if !capability.allows_space(&space.space_id) {
                    return Err(VaultError::ObjectNotFound(space.space_id));
                }
                Ok(ResolvedLink {
                    kind,
                    id: space.space_id.clone(),
                    space_id: space.space_id,
                    title: space.name,
                    block_id: None,
                })
            }
            DeepLinkKind::Object => self.resolve_object_link(kind, &id, None, capability, None),
            DeepLinkKind::File => {
                self.resolve_object_link(kind, &id, None, capability, Some(ObjectType::File))
            }
            DeepLinkKind::Member => {
                self.resolve_object_link(kind, &id, None, capability, Some(ObjectType::Profile))
            }
            DeepLinkKind::Block => {
                let block_id = extra.unwrap_or_default();
                if !self.block_exists(&id, &block_id)? {
                    return Err(VaultError::ObjectNotFound(block_id));
                }
                self.resolve_object_link(kind, &id, Some(block_id), capability, None)
            }
        }
    }

    pub fn open_next_deep_link(&self, space_id: &str) -> Result<(), VaultError> {
        let urls = self.link_urls(space_id)?;
        if urls.is_empty() {
            return Ok(());
        }
        let index: usize = self.state(space_id, KEY_LINK_INDEX)?.parse().unwrap_or(0);
        let resolved =
            self.resolve_deep_link(&urls[index % urls.len()], &QueryCapability::owner())?;
        self.put_state(
            space_id,
            KEY_LINK_OPEN,
            &format!("open:{}:{}", resolved.kind.as_str(), resolved.title),
        )?;
        self.put_state(space_id, KEY_LINK_INDEX, &(index + 1).to_string())?;
        Ok(())
    }

    pub fn deep_link_line(&self, space_id: &str) -> Result<String, VaultError> {
        let mut parts = Vec::new();
        for url in self.link_urls(space_id)? {
            let resolved = self.resolve_deep_link(&url, &QueryCapability::owner())?;
            parts.push(format!("{}:{}", resolved.kind.as_str(), resolved.title));
        }
        let open = self.state(space_id, KEY_LINK_OPEN)?;
        if open.is_empty() {
            parts.push("open:none".to_string());
        } else {
            parts.push(open);
        }
        Ok(parts.join("|"))
    }

    pub fn set_space_sync(
        &self,
        space_id: &str,
        detail: &SpaceSyncDetail,
    ) -> Result<(), VaultError> {
        self.put_state(space_id, KEY_SYNC_PHASE, detail.phase.as_str())?;
        self.put_state(space_id, KEY_SYNC_RELAY, &detail.relay.to_string())?;
        self.put_state(space_id, KEY_SYNC_LAN, &detail.lan.to_string())?;
        self.put_state(space_id, KEY_SYNC_DIRECT, &detail.direct.to_string())?;
        Ok(())
    }

    pub fn space_sync(&self, space_id: &str) -> Result<SpaceSyncDetail, VaultError> {
        Ok(SpaceSyncDetail {
            phase: SyncPhase::parse(&self.state(space_id, KEY_SYNC_PHASE)?),
            relay: self.state(space_id, KEY_SYNC_RELAY)?.parse().unwrap_or(0),
            lan: self.state(space_id, KEY_SYNC_LAN)?.parse().unwrap_or(0),
            direct: self.state(space_id, KEY_SYNC_DIRECT)?.parse().unwrap_or(0),
        })
    }

    pub fn cycle_space_sync(&self, space_id: &str) -> Result<(), VaultError> {
        let mut detail = self.space_sync(space_id)?;
        detail.phase = detail.phase.next();
        self.set_space_sync(space_id, &detail)
    }

    pub fn sync_detail_line(&self, space_id: &str) -> Result<String, VaultError> {
        let detail = self.space_sync(space_id)?;
        Ok(format!(
            "phase:{}|relay:{}|lan:{}|direct:{}",
            detail.phase.as_str(),
            detail.relay,
            detail.lan,
            detail.direct
        ))
    }

    pub fn focus_object(&self, space_id: &str, object_id: &str) -> Result<(), VaultError> {
        self.put_state(space_id, KEY_FOCUS_OBJECT, object_id)
    }

    pub fn set_object_sync(
        &self,
        object_id: &str,
        phase: SyncPhase,
        at: Option<i64>,
    ) -> Result<(), VaultError> {
        self.ensure_schema()?;
        sql(self.conn().execute(
            "INSERT INTO sprint23_object_sync (object_id, phase, last_synced_ms)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(object_id) DO UPDATE SET
                phase = excluded.phase,
                last_synced_ms = excluded.last_synced_ms",
            params![object_id, phase.as_str(), at],
        ))?;
        Ok(())
    }

    pub fn object_sync_line(&self, space_id: &str) -> Result<String, VaultError> {
        let object_id = self.state(space_id, KEY_FOCUS_OBJECT)?;
        if object_id.is_empty() {
            return Ok("object:|phase:unknown|synced:never".to_string());
        }
        let title = self
            .get_object(&object_id)?
            .map(|doc| doc.title().to_string())
            .unwrap_or_default();
        let row = self.object_sync_row(&object_id)?;
        let (phase, synced) = match row {
            Some((phase, Some(ms))) => (phase, ms.to_string()),
            Some((phase, None)) => (phase, "never".to_string()),
            None => (SyncPhase::Unknown, "never".to_string()),
        };
        Ok(format!(
            "object:{title}|phase:{}|synced:{synced}",
            phase.as_str()
        ))
    }

    pub fn sync_space_now(&self, space_id: &str) -> Result<(), VaultError> {
        let mut detail = self.space_sync(space_id)?;
        detail.phase = SyncPhase::Synced;
        self.set_space_sync(space_id, &detail)?;
        let now = chrono::Utc::now().timestamp_millis();
        self.put_state(space_id, KEY_SYNCED_MS, &now.to_string())?;
        let docs = self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;
        for doc in docs {
            self.set_object_sync(&doc.id, SyncPhase::Synced, Some(now))?;
        }
        if let Some(conversation) = self.find_conversation(space_id)? {
            self.set_object_sync(&conversation.id, SyncPhase::Synced, Some(now))?;
        }
        Ok(())
    }

    pub fn sync_now_line(&self, space_id: &str) -> Result<String, VaultError> {
        let profile = self.space_profile(space_id)?;
        let detail = self.space_sync(space_id)?;
        let synced = self.state(space_id, KEY_SYNCED_MS)?;
        let synced = if synced.is_empty() {
            "never".to_string()
        } else {
            synced
        };
        Ok(format!(
            "space:{}|phase:{}|relay:{}|lan:{}|direct:{}|synced:{synced}",
            profile.name,
            detail.phase.as_str(),
            detail.relay,
            detail.lan,
            detail.direct
        ))
    }

    pub fn start_work(
        &self,
        space_id: &str,
        kind: WorkKind,
        progress: u8,
    ) -> Result<(), VaultError> {
        self.ensure_schema()?;
        sql(self.conn().execute(
            "DELETE FROM sprint23_jobs WHERE space_id = ?1 AND kind = ?2",
            params![space_id, kind.as_str()],
        ))?;
        let job_id = format!("job-{}", uuid::Uuid::new_v4());
        sql(self.conn().execute(
            "INSERT INTO sprint23_jobs (job_id, space_id, kind, progress, cancelled)
             VALUES (?1, ?2, ?3, ?4, 0)",
            params![job_id, space_id, kind.as_str(), i64::from(progress)],
        ))?;
        Ok(())
    }

    pub fn cancel_next_work(&self, space_id: &str) -> Result<(), VaultError> {
        self.ensure_schema()?;
        let job_id: Option<String> = sql(self
            .conn()
            .query_row(
                "SELECT job_id FROM sprint23_jobs
                 WHERE space_id = ?1 AND cancelled = 0
                 ORDER BY progress ASC, kind ASC LIMIT 1",
                params![space_id],
                |row| row.get(0),
            )
            .optional())?;
        if let Some(job_id) = job_id {
            sql(self.conn().execute(
                "UPDATE sprint23_jobs SET cancelled = 1 WHERE job_id = ?1",
                params![job_id],
            ))?;
        }
        Ok(())
    }

    pub fn work_line(&self, space_id: &str) -> Result<String, VaultError> {
        let import = self.work_token(space_id, WorkKind::Import)?;
        let export = self.work_token(space_id, WorkKind::Export)?;
        Ok(format!("import:{import}|export:{export}"))
    }

    pub fn register_owner_device(&self, device_id: &str) -> Result<(), VaultError> {
        self.ensure_schema()?;
        sql(self.conn().execute(
            "INSERT INTO sprint23_devices (device_id, owner_pubkey) VALUES (?1, ?2)
             ON CONFLICT(device_id) DO UPDATE SET owner_pubkey = excluded.owner_pubkey",
            params![device_id.trim(), self.public_key_hex()],
        ))?;
        Ok(())
    }

    pub fn raise_notice(&self, kind: NoticeKind, body: &str) -> Result<(), VaultError> {
        self.ensure_schema()?;
        let notice_id = format!("ntc-{}", uuid::Uuid::new_v4());
        let now = chrono::Utc::now().timestamp_millis();
        let latest: i64 = sql(self.conn().query_row(
            "SELECT COALESCE(MAX(created_at), 0) FROM sprint23_notices",
            [],
            |row| row.get(0),
        ))?;
        let created_at = now.max(latest + 1);
        sql(self.conn().execute(
            "INSERT INTO sprint23_notices (notice_id, kind, body, created_at, cleared, cleared_by)
             VALUES (?1, ?2, ?3, ?4, 0, NULL)",
            params![notice_id, kind.as_str(), body, created_at],
        ))?;
        Ok(())
    }

    pub fn read_notices(&self, device_id: &str) -> Result<(), VaultError> {
        self.ensure_schema()?;
        let owner: Option<String> = sql(self
            .conn()
            .query_row(
                "SELECT owner_pubkey FROM sprint23_devices WHERE device_id = ?1",
                params![device_id],
                |row| row.get(0),
            )
            .optional())?;
        if owner.as_deref() != Some(self.public_key_hex()) {
            return Err(VaultError::DeviceNotOwner(device_id.to_string()));
        }
        sql(self.conn().execute(
            "UPDATE sprint23_notices SET cleared = 1, cleared_by = ?1 WHERE cleared = 0",
            params![device_id],
        ))?;
        Ok(())
    }

    pub fn open_notices(&self) -> Result<Vec<SpaceNotice>, VaultError> {
        self.ensure_schema()?;
        let mut stmt = sql(self.conn().prepare(
            "SELECT notice_id, kind, body FROM sprint23_notices
             WHERE cleared = 0 ORDER BY created_at ASC, notice_id ASC",
        ))?;
        let rows = sql(stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        }))?;
        let mut notices = Vec::new();
        for row in rows {
            let (id, kind, body) = sql(row)?;
            if let Some(kind) = NoticeKind::parse(&kind) {
                notices.push(SpaceNotice { id, kind, body });
            }
        }
        Ok(notices)
    }

    pub fn notice_line(&self) -> Result<String, VaultError> {
        let parts: Vec<String> = self
            .open_notices()?
            .into_iter()
            .map(|notice| format!("{}:{}", notice.kind.as_str(), clean(&notice.body)))
            .collect();
        Ok(format!("notices:{}", parts.join(",")))
    }

    pub fn space_profile(&self, space_id: &str) -> Result<SpaceProfile, VaultError> {
        let space = self
            .list_spaces()?
            .into_iter()
            .find(|space| space.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        let stored_icon = self.state(space_id, KEY_ICON)?;
        let icon = if stored_icon.is_empty() {
            space
                .name
                .chars()
                .next()
                .map(|ch| ch.to_uppercase().to_string())
                .unwrap_or_else(|| "S".to_string())
        } else {
            stored_icon
        };
        Ok(SpaceProfile {
            space_id: space.space_id,
            name: space.name,
            icon,
            description: self.state(space_id, KEY_DESCRIPTION)?,
        })
    }

    pub fn update_space_profile(
        &self,
        space_id: &str,
        name: &str,
        icon: &str,
        description: &str,
    ) -> Result<SpaceProfile, VaultError> {
        let mut spaces = self.list_spaces()?;
        let space = spaces
            .iter_mut()
            .find(|space| space.space_id == space_id)
            .ok_or_else(|| VaultError::SpaceNotFound(space_id.to_string()))?;
        let name = name.trim();
        if !name.is_empty() {
            space.name = name.to_string();
        }
        self.indexer.upsert_space(space)?;
        self.put_state(space_id, KEY_ICON, icon.trim())?;
        self.put_state(space_id, KEY_DESCRIPTION, description.trim())?;
        self.space_profile(space_id)
    }

    pub fn profile_line(&self, space_id: &str) -> Result<String, VaultError> {
        let profile = self.space_profile(space_id)?;
        Ok(format!(
            "name:{}|icon:{}|description:{}",
            profile.name, profile.icon, profile.description
        ))
    }

    pub fn cycle_space_home(&self, space_id: &str) -> Result<(), VaultError> {
        let next = match self.space_home(space_id)? {
            SpaceHome::Bentos => SpaceHome::Graph,
            SpaceHome::Graph => match self.first_home_object(space_id)? {
                Some(object_id) => SpaceHome::Object(object_id),
                None => SpaceHome::Bentos,
            },
            SpaceHome::Object(_) => SpaceHome::Bentos,
        };
        self.set_space_home(space_id, &next)
    }

    pub fn home_line(&self, space_id: &str) -> Result<String, VaultError> {
        let line = match self.space_home(space_id)? {
            SpaceHome::Bentos => "home:bentos".to_string(),
            SpaceHome::Graph => "home:graph".to_string(),
            SpaceHome::Object(object_id) => {
                let title = self
                    .get_object(&object_id)?
                    .map(|doc| doc.title().to_string())
                    .unwrap_or(object_id);
                format!("home:object:{title}")
            }
        };
        Ok(line)
    }

    pub(super) fn ensure_type_bento(
        &self,
        space_id: &str,
        layout: &ObjectTypeLayoutConfig,
    ) -> Result<(), VaultError> {
        self.ensure_schema()?;
        let type_key = layout.object_type.canonical_name().to_string();
        let existing: Option<String> = sql(self
            .conn()
            .query_row(
                "SELECT bento_id FROM sprint23_bentos WHERE space_id = ?1 AND type_key = ?2",
                params![space_id, type_key],
                |row| row.get(0),
            )
            .optional())?;
        if existing.is_some() {
            return Ok(());
        }
        let position: i64 = sql(self.conn().query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM sprint23_bentos WHERE space_id = ?1",
            params![space_id],
            |row| row.get(0),
        ))?;
        let bento_id = format!("bento-{type_key}");
        sql(self.conn().execute(
            "INSERT INTO sprint23_bentos
                (space_id, bento_id, type_key, position, hidden, removed, row_cap)
             VALUES (?1, ?2, ?3, ?4, 0, 0, 3)",
            params![space_id, bento_id, type_key, position],
        ))?;
        Ok(())
    }

    pub fn focus_bento(&self, space_id: &str, type_key: &str) -> Result<(), VaultError> {
        self.put_state(space_id, KEY_BENTO, type_key)
    }

    pub fn set_bento_cap(
        &self,
        space_id: &str,
        type_key: &str,
        cap: u32,
    ) -> Result<(), VaultError> {
        self.ensure_schema()?;
        sql(self.conn().execute(
            "UPDATE sprint23_bentos SET row_cap = ?1 WHERE space_id = ?2 AND type_key = ?3",
            params![i64::from(cap), space_id, type_key],
        ))?;
        Ok(())
    }

    pub fn cycle_bento(&self, space_id: &str) -> Result<(), VaultError> {
        let type_key = self.state(space_id, KEY_BENTO)?;
        let Some(bento) = self.bento_by_type(space_id, &type_key)? else {
            return Ok(());
        };
        let (hidden, removed) = if bento.removed {
            (bento.hidden, true)
        } else if bento.hidden {
            (true, true)
        } else {
            (true, false)
        };
        let hidden_flag = if hidden { 1 } else { 0 };
        let removed_flag = if removed { 1 } else { 0 };
        sql(self.conn().execute(
            "UPDATE sprint23_bentos SET hidden = ?1, removed = ?2
             WHERE space_id = ?3 AND bento_id = ?4",
            params![hidden_flag, removed_flag, space_id, bento.id],
        ))?;
        Ok(())
    }

    pub fn bento_line(&self, space_id: &str) -> Result<String, VaultError> {
        let type_key = self.state(space_id, KEY_BENTO)?;
        if type_key.is_empty() {
            return Ok("type:|bento:none|rows:|cap:0|type-remains:no".to_string());
        }
        let object_type = self.resolve_type_from_key(space_id, &type_key);
        let layout = self.indexer.get_type_layout(space_id, &object_type)?;
        let remains = if layout.is_some() { "yes" } else { "no" };
        let name = layout
            .as_ref()
            .map(|item| item.singular_name.clone())
            .unwrap_or_else(|| type_key.clone());
        let Some(bento) = self.bento_by_type(space_id, &type_key)? else {
            return Ok(format!(
                "type:{name}|bento:none|rows:|cap:0|type-remains:{remains}"
            ));
        };
        let state = if bento.removed {
            "removed"
        } else if bento.hidden {
            "hidden"
        } else {
            "visible"
        };
        let rows = if state == "visible" {
            self.capped_titles(space_id, &object_type, bento.row_cap)?
                .join(",")
        } else {
            String::new()
        };
        Ok(format!(
            "type:{name}|bento:{state}|rows:{rows}|cap:{}|type-remains:{remains}",
            bento.row_cap
        ))
    }

    pub fn move_bento_before(
        &self,
        space_id: &str,
        source_id: &str,
        target_id: &str,
    ) -> Result<(), VaultError> {
        if source_id == target_id {
            return Ok(());
        }
        let visible = self.visible_bentos(space_id)?;
        let mut ids: Vec<String> = visible.into_iter().map(|bento| bento.id).collect();
        if !ids.iter().any(|id| id == source_id) || !ids.iter().any(|id| id == target_id) {
            return Ok(());
        }
        ids.retain(|id| id != source_id);
        let insert_at = ids
            .iter()
            .position(|id| id == target_id)
            .unwrap_or(ids.len());
        ids.insert(insert_at, source_id.to_string());
        for (index, id) in ids.iter().enumerate() {
            sql(self.conn().execute(
                "UPDATE sprint23_bentos SET position = ?1 WHERE space_id = ?2 AND bento_id = ?3",
                params![index as i64, space_id, id],
            ))?;
        }
        Ok(())
    }

    pub fn sidebar_entries(&self, space_id: &str) -> Result<Vec<Sprint23Entry>, VaultError> {
        let mut entries = Vec::new();
        for bento in self.visible_bentos(space_id)? {
            let object_type = self.resolve_type_from_key(space_id, &bento.type_key);
            let name = self
                .indexer
                .get_type_layout(space_id, &object_type)?
                .map(|layout| layout.singular_name)
                .unwrap_or_else(|| bento.type_key.clone());
            entries.push(Sprint23Entry {
                key: bento.id,
                title: name,
                kind: "bento".to_string(),
                meta: bento.type_key,
            });
        }
        Ok(entries)
    }

    pub fn sidebar_line(&self, space_id: &str) -> Result<String, VaultError> {
        let names: Vec<String> = self
            .sidebar_entries(space_id)?
            .into_iter()
            .map(|entry| entry.title)
            .collect();
        Ok(format!("order:{}", names.join(",")))
    }

    pub fn create_wiki_folder(&self, space_id: &str, title: &str) -> Result<WikiNode, VaultError> {
        self.insert_wiki(space_id, WikiKind::Folder, title, None)
    }

    pub fn create_next_folder(&self, space_id: &str) -> Result<WikiNode, VaultError> {
        let folders = self
            .wiki_nodes(space_id)?
            .into_iter()
            .filter(|node| node.kind == WikiKind::Folder)
            .count();
        let title = if folders == 0 {
            "Notes".to_string()
        } else {
            format!("Folder {}", folders + 1)
        };
        self.create_wiki_folder(space_id, &title)
    }

    pub fn create_wiki_page(
        &self,
        space_id: &str,
        title: &str,
        parent_id: Option<&str>,
    ) -> Result<WikiNode, VaultError> {
        let _page = self.create_object(space_id, ObjectType::Page, title, None)?;
        self.insert_wiki(space_id, WikiKind::Page, title, parent_id)
    }

    pub fn wiki_nodes(&self, space_id: &str) -> Result<Vec<WikiNode>, VaultError> {
        self.ensure_schema()?;
        let mut stmt = sql(self.conn().prepare(
            "SELECT node_id, parent_id, kind, title, position FROM sprint23_wiki
             WHERE space_id = ?1 ORDER BY position ASC, title ASC",
        ))?;
        let rows = sql(stmt.query_map(params![space_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
            ))
        }))?;
        let mut nodes = Vec::new();
        for row in rows {
            let (id, parent_id, kind, title, position) = sql(row)?;
            nodes.push(WikiNode {
                id,
                parent_id: parent_id.filter(|value| !value.is_empty()),
                kind: WikiKind::parse(&kind),
                title,
                position,
            });
        }
        Ok(nodes)
    }

    pub fn move_wiki_before(
        &self,
        space_id: &str,
        source_id: &str,
        target_id: &str,
    ) -> Result<(), VaultError> {
        if source_id == target_id {
            return Ok(());
        }
        let mut nodes = self.wiki_nodes(space_id)?;
        let Some(source) = nodes.iter().find(|node| node.id == source_id).cloned() else {
            return Ok(());
        };
        let Some(target) = nodes.iter().find(|node| node.id == target_id).cloned() else {
            return Ok(());
        };
        if source.kind != WikiKind::Page {
            return Ok(());
        }
        if target.kind == WikiKind::Folder {
            reparent_append(&mut nodes, &source.id, &target.id);
        } else {
            place_before(&mut nodes, &source.id, &target);
        }
        self.save_wiki(space_id, &nodes)
    }

    pub fn wiki_entries(&self, space_id: &str) -> Result<Vec<Sprint23Entry>, VaultError> {
        let nodes = self.wiki_nodes(space_id)?;
        let mut entries: Vec<Sprint23Entry> = nodes
            .iter()
            .map(|node| Sprint23Entry {
                key: node.id.clone(),
                title: node.title.clone(),
                kind: node.kind.as_str().to_string(),
                meta: parent_label(&nodes, node),
            })
            .collect();
        entries.sort_by(|left, right| {
            left.meta
                .cmp(&right.meta)
                .then(left.title.cmp(&right.title))
                .then(left.key.cmp(&right.key))
        });
        Ok(entries)
    }

    pub fn wiki_line(&self, space_id: &str) -> Result<String, VaultError> {
        let nodes = self.wiki_nodes(space_id)?;
        let mut parts: Vec<String> = nodes
            .iter()
            .map(|node| {
                format!(
                    "{}>{}#{}",
                    node.title,
                    parent_label(&nodes, node),
                    node.position
                )
            })
            .collect();
        parts.sort();
        Ok(parts.join(","))
    }

    pub fn folder_line(&self, space_id: &str) -> Result<String, VaultError> {
        let mut titles: Vec<String> = self
            .wiki_nodes(space_id)?
            .into_iter()
            .filter(|node| node.kind == WikiKind::Folder)
            .map(|node| node.title)
            .collect();
        titles.sort();
        Ok(format!("folders:{}", titles.join(",")))
    }

    pub fn open_today_journal(&self, space_id: &str) -> Result<JournalOpen, VaultError> {
        let date = today();
        if let Some(existing) = self.find_journal(space_id, &date)? {
            self.put_state(space_id, KEY_JOURNAL_CREATED, "no")?;
            return Ok(JournalOpen {
                date,
                object_id: existing.id.clone(),
                title: existing.title().to_string(),
                created: false,
            });
        }
        let created = self.create_object(space_id, ObjectType::Page, &date, None)?;
        self.set_typed_property(
            &created.id,
            "journal_date",
            PropertyValue::Text(date.clone()),
            true,
        )?;
        self.put_state(space_id, KEY_JOURNAL_CREATED, "yes")?;
        Ok(JournalOpen {
            date,
            object_id: created.id.clone(),
            title: created.title().to_string(),
            created: true,
        })
    }

    pub fn journal_line(&self, space_id: &str) -> Result<String, VaultError> {
        let date = today();
        let created_flag = self.state(space_id, KEY_JOURNAL_CREATED)?;
        match self.find_journal(space_id, &date)? {
            Some(doc) => {
                let created = if created_flag.is_empty() {
                    "no"
                } else {
                    created_flag.as_str()
                };
                Ok(format!(
                    "date:{date}|title:{}|created:{created}|id:{}",
                    doc.title(),
                    doc.id
                ))
            }
            None => Ok(format!("date:{date}|title:|created:no|id:")),
        }
    }

    pub fn toggle_bin_selection(&self, space_id: &str, object_id: &str) -> Result<(), VaultError> {
        let mut ids = split_csv(&self.state(space_id, KEY_BIN_IDS)?);
        if let Some(index) = ids.iter().position(|id| id == object_id) {
            ids.remove(index);
        } else {
            ids.push(object_id.to_string());
        }
        self.put_state(space_id, KEY_BIN_IDS, &ids.join(","))?;
        Ok(())
    }

    pub fn set_bin_mode(&self, space_id: &str, mode: &str) -> Result<(), VaultError> {
        let action = BinBulkAction::parse(mode);
        self.put_state(space_id, KEY_BIN_ACTION, action.as_str())?;
        self.put_state(space_id, KEY_BIN_IDS, "")?;
        Ok(())
    }

    pub fn commit_bin(&self, space_id: &str) -> Result<(), VaultError> {
        let action = BinBulkAction::parse(&self.state(space_id, KEY_BIN_ACTION)?);
        let ids = split_csv(&self.state(space_id, KEY_BIN_IDS)?);
        let mut done = Vec::new();
        for id in &ids {
            if let Some(doc) = self.get_object(id)? {
                done.push(doc.title().to_string());
            }
        }
        match action {
            BinBulkAction::Restore => {
                for id in &ids {
                    self.restore_object_from_bin(id)?;
                }
            }
            BinBulkAction::Purge => {
                for id in &ids {
                    self.purge_object_from_bin(id)?;
                }
            }
        }
        self.put_state(space_id, KEY_BIN_DONE, &done.join(","))?;
        self.put_state(space_id, KEY_BIN_IDS, "")?;
        Ok(())
    }

    pub fn bin_entries(&self, space_id: &str) -> Result<Vec<Sprint23Entry>, VaultError> {
        let mut entries: Vec<Sprint23Entry> = self
            .list_bin_items(space_id)?
            .into_iter()
            .map(|item| Sprint23Entry {
                key: item.object_id,
                title: item.object_title,
                kind: "bin".to_string(),
                meta: String::new(),
            })
            .collect();
        entries.sort_by(|left, right| left.title.cmp(&right.title).then(left.key.cmp(&right.key)));
        Ok(entries)
    }

    pub fn bin_line(&self, space_id: &str) -> Result<String, VaultError> {
        let action = BinBulkAction::parse(&self.state(space_id, KEY_BIN_ACTION)?);
        let ids = split_csv(&self.state(space_id, KEY_BIN_IDS)?);
        let mut selected = Vec::new();
        for id in ids {
            if let Some(doc) = self.get_object(&id)? {
                selected.push(doc.title().to_string());
            }
        }
        let done = self.state(space_id, KEY_BIN_DONE)?;
        Ok(format!(
            "action:{}|selected:{}|done:{done}",
            action.as_str(),
            selected.join(",")
        ))
    }

    pub fn add_type_surface(
        &self,
        space_id: &str,
        type_key: &str,
        kind: TypeSurfaceKind,
        title: &str,
    ) -> Result<TypeSurface, VaultError> {
        self.ensure_schema()?;
        self.put_state(space_id, KEY_SURFACE_TYPE, type_key)?;
        let position: i64 = sql(self.conn().query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM sprint23_surfaces
             WHERE space_id = ?1 AND type_key = ?2",
            params![space_id, type_key],
            |row| row.get(0),
        ))?;
        let surface = TypeSurface {
            id: format!("surface-{}", uuid::Uuid::new_v4()),
            type_key: type_key.to_string(),
            kind,
            title: title.to_string(),
            position,
        };
        sql(self.conn().execute(
            "INSERT INTO sprint23_surfaces
                (space_id, type_key, surface_id, kind, title, position)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                space_id,
                type_key,
                surface.id,
                kind.as_str(),
                title,
                position
            ],
        ))?;
        self.put_state(space_id, KEY_ACTIVE_SURFACE, &surface.id)?;
        Ok(surface)
    }

    pub fn advance_type_surfaces(&self, space_id: &str) -> Result<(), VaultError> {
        let type_key = self.state(space_id, KEY_SURFACE_TYPE)?;
        let surfaces = self.type_surfaces(space_id, &type_key)?;
        let documents = surfaces
            .iter()
            .filter(|surface| surface.kind == TypeSurfaceKind::Document)
            .count();
        let records = surfaces
            .iter()
            .filter(|surface| surface.kind == TypeSurfaceKind::RecordList)
            .count();
        if documents < 2 {
            self.add_type_surface(space_id, &type_key, TypeSurfaceKind::Document, "Notes")?;
            return Ok(());
        }
        if records < 1 {
            self.add_type_surface(space_id, &type_key, TypeSurfaceKind::RecordList, "Records")?;
        }
        Ok(())
    }

    pub fn type_surfaces(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<Vec<TypeSurface>, VaultError> {
        self.ensure_schema()?;
        let mut stmt = sql(self.conn().prepare(
            "SELECT surface_id, kind, title, position FROM sprint23_surfaces
             WHERE space_id = ?1 AND type_key = ?2 ORDER BY position ASC",
        ))?;
        let rows = sql(stmt.query_map(params![space_id, type_key], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        }))?;
        let mut surfaces = Vec::new();
        for row in rows {
            let (id, kind, title, position) = sql(row)?;
            surfaces.push(TypeSurface {
                id,
                type_key: type_key.to_string(),
                kind: TypeSurfaceKind::parse(&kind),
                title,
                position,
            });
        }
        Ok(surfaces)
    }

    pub fn surface_line(&self, space_id: &str) -> Result<String, VaultError> {
        let type_key = self.state(space_id, KEY_SURFACE_TYPE)?;
        if type_key.is_empty() {
            return Ok("type:|surfaces:|active:".to_string());
        }
        let object_type = self.resolve_type_from_key(space_id, &type_key);
        let name = self
            .indexer
            .get_type_layout(space_id, &object_type)?
            .map(|layout| layout.singular_name)
            .unwrap_or_else(|| type_key.clone());
        let surfaces = self.type_surfaces(space_id, &type_key)?;
        let parts: Vec<String> = surfaces
            .iter()
            .map(|surface| format!("{}:{}", surface.kind.as_str(), surface.title))
            .collect();
        let active_id = self.state(space_id, KEY_ACTIVE_SURFACE)?;
        let active = surfaces
            .iter()
            .find(|surface| surface.id == active_id)
            .or_else(|| surfaces.first())
            .map(|surface| surface.title.clone())
            .unwrap_or_default();
        Ok(format!(
            "type:{name}|surfaces:{}|active:{active}",
            parts.join(",")
        ))
    }

    pub fn delete_line(&self, space_id: &str) -> Result<String, VaultError> {
        let profile = self.space_profile(space_id)?;
        Ok(format!("space:{}|typed:|deleted:no", profile.name))
    }

    /// Carries the table saved before bentos were renamed over to its new name.
    fn rename_old_bento_table(&self) -> Result<(), VaultError> {
        let has = |table: &str| {
            sql(self.conn().query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                params![table],
                |row| row.get::<_, i64>(0),
            ))
            .map(|count| count > 0)
        };
        if has("sprint23_widgets")? && !has("sprint23_bentos")? {
            sql(self.conn().execute_batch(
                "BEGIN;
                 ALTER TABLE sprint23_widgets RENAME TO sprint23_bentos;
                 ALTER TABLE sprint23_bentos RENAME COLUMN widget_id TO bento_id;
                 COMMIT;",
            ))?;
        }
        Ok(())
    }

    fn ensure_schema(&self) -> Result<(), VaultError> {
        self.rename_old_bento_table()?;
        sql(self.conn().execute_batch(
            "
            CREATE TABLE IF NOT EXISTS sprint23_blocks (
                block_id TEXT PRIMARY KEY,
                object_id TEXT NOT NULL,
                space_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                body TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sprint23_messages (
                message_id TEXT PRIMARY KEY,
                space_id TEXT NOT NULL,
                author_id TEXT NOT NULL,
                body TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sprint23_object_sync (
                object_id TEXT PRIMARY KEY,
                phase TEXT NOT NULL,
                last_synced_ms INTEGER
            );
            CREATE TABLE IF NOT EXISTS sprint23_jobs (
                job_id TEXT PRIMARY KEY,
                space_id TEXT NOT NULL,
                kind TEXT NOT NULL,
                progress INTEGER NOT NULL,
                cancelled INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sprint23_notices (
                notice_id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                body TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                cleared INTEGER NOT NULL DEFAULT 0,
                cleared_by TEXT
            );
            CREATE TABLE IF NOT EXISTS sprint23_devices (
                device_id TEXT PRIMARY KEY,
                owner_pubkey TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS sprint23_bentos (
                space_id TEXT NOT NULL,
                bento_id TEXT NOT NULL,
                type_key TEXT NOT NULL,
                position INTEGER NOT NULL,
                hidden INTEGER NOT NULL,
                removed INTEGER NOT NULL,
                row_cap INTEGER NOT NULL,
                PRIMARY KEY (space_id, bento_id)
            );
            CREATE TABLE IF NOT EXISTS sprint23_wiki (
                space_id TEXT NOT NULL,
                node_id TEXT NOT NULL,
                parent_id TEXT,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (space_id, node_id)
            );
            CREATE TABLE IF NOT EXISTS sprint23_surfaces (
                space_id TEXT NOT NULL,
                type_key TEXT NOT NULL,
                surface_id TEXT NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (space_id, surface_id)
            );
            ",
        ))?;
        Ok(())
    }

    fn conn(&self) -> &rusqlite::Connection {
        self.indexer.connection()
    }

    pub(crate) fn put_state(
        &self,
        space_id: &str,
        key: &str,
        value: &str,
    ) -> Result<(), VaultError> {
        self.ensure_schema()?;
        sql(self.conn().execute(
            "INSERT INTO space_chrome_state (space_id, state_key, state_value)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(space_id, state_key) DO UPDATE SET state_value = excluded.state_value",
            params![space_id, key, value],
        ))?;
        Ok(())
    }

    pub(crate) fn state(&self, space_id: &str, key: &str) -> Result<String, VaultError> {
        self.ensure_schema()?;
        let value = sql(self
            .conn()
            .query_row(
                "SELECT state_value FROM space_chrome_state
                 WHERE space_id = ?1 AND state_key = ?2",
                params![space_id, key],
                |row| row.get::<_, String>(0),
            )
            .optional())?;
        Ok(value.unwrap_or_default())
    }

    fn object_ids(&self, space_id: &str) -> Result<Vec<String>, VaultError> {
        let mut stmt = sql(self
            .conn()
            .prepare("SELECT id FROM objects WHERE space_id = ?1"))?;
        let rows = sql(stmt.query_map(params![space_id], |row| row.get::<_, String>(0)))?;
        let mut ids = Vec::new();
        for row in rows {
            ids.push(sql(row)?);
        }
        Ok(ids)
    }

    fn find_conversation(&self, space_id: &str) -> Result<Option<ObjectDoc>, VaultError> {
        self.ensure_schema()?;
        let stored = self.state(space_id, KEY_CONVERSATION)?;
        if !stored.is_empty() {
            if let Some(doc) = self.get_object(&stored)? {
                if doc_is_conversation(&doc) {
                    return Ok(Some(doc));
                }
            }
        }
        for id in self.object_ids(space_id)? {
            if let Some(doc) = self.get_object(&id)? {
                if doc_is_conversation(&doc) {
                    self.put_state(space_id, KEY_CONVERSATION, &doc.id)?;
                    return Ok(Some(doc));
                }
            }
        }
        Ok(None)
    }

    fn is_space_conversation(&self, object_id: &str) -> Result<bool, VaultError> {
        if let Some(doc) = self.get_object(object_id)? {
            if doc_is_conversation(&doc) {
                return Ok(true);
            }
        }
        for space in self.list_spaces()? {
            if self.state(&space.space_id, KEY_CONVERSATION)? == object_id {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn remove_space(&self, space_id: &str) -> Result<(), VaultError> {
        let ids = self.object_ids(space_id)?;
        self.rename_old_bento_table()?;
        // Side tables may already be dropped (sprint 38 schema objects / sprint 39 views).
        for (table, statement) in [
            (
                "sprint23_blocks",
                "DELETE FROM sprint23_blocks WHERE space_id = ?1",
            ),
            (
                "sprint23_messages",
                "DELETE FROM sprint23_messages WHERE space_id = ?1",
            ),
            (
                "sprint23_jobs",
                "DELETE FROM sprint23_jobs WHERE space_id = ?1",
            ),
            (
                "sprint23_bentos",
                "DELETE FROM sprint23_bentos WHERE space_id = ?1",
            ),
            (
                "sprint23_wiki",
                "DELETE FROM sprint23_wiki WHERE space_id = ?1",
            ),
            (
                "sprint23_surfaces",
                "DELETE FROM sprint23_surfaces WHERE space_id = ?1",
            ),
            (
                "space_chrome_state",
                "DELETE FROM space_chrome_state WHERE space_id = ?1",
            ),
            ("bin_items", "DELETE FROM bin_items WHERE space_id = ?1"),
            (
                "type_layouts",
                "DELETE FROM type_layouts WHERE space_id = ?1",
            ),
            (
                "space_properties",
                "DELETE FROM space_properties WHERE space_id = ?1",
            ),
            (
                "channel_preferences",
                "DELETE FROM channel_preferences WHERE space_id = ?1",
            ),
            ("objects", "DELETE FROM objects WHERE space_id = ?1"),
            ("spaces", "DELETE FROM spaces WHERE space_id = ?1"),
        ] {
            if !self.indexer.schema_table_exists(table)? {
                continue;
            }
            sql(self.conn().execute(statement, params![space_id]))?;
        }
        for id in ids {
            sql(self.conn().execute(
                "DELETE FROM sprint23_object_sync WHERE object_id = ?1",
                params![id],
            ))?;
            let path = self.data_dir().join("automerge").join(format!("{id}.am"));
            if path.exists() {
                let _ = std::fs::remove_file(path);
            }
        }
        Ok(())
    }

    fn first_block_match(
        &self,
        object_id: &str,
        query: &str,
    ) -> Result<Option<(String, String)>, VaultError> {
        let mut stmt = sql(self.conn().prepare(
            "SELECT block_id, body FROM sprint23_blocks
             WHERE object_id = ?1 ORDER BY position ASC",
        ))?;
        let rows = sql(stmt.query_map(params![object_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        }))?;
        for row in rows {
            let (block_id, body) = sql(row)?;
            if contains_query(&body, query) {
                return Ok(Some((block_id, body)));
            }
        }
        Ok(None)
    }

    fn messages_in(&self, space_id: &str) -> Result<Vec<(String, String, String)>, VaultError> {
        let mut stmt = sql(self.conn().prepare(
            "SELECT message_id, author_id, body FROM sprint23_messages
             WHERE space_id = ?1 ORDER BY created_at ASC",
        ))?;
        let rows = sql(stmt.query_map(params![space_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        }))?;
        let mut messages = Vec::new();
        for row in rows {
            messages.push(sql(row)?);
        }
        Ok(messages)
    }

    fn block_exists(&self, object_id: &str, block_id: &str) -> Result<bool, VaultError> {
        self.ensure_schema()?;
        let count: i64 = sql(self.conn().query_row(
            "SELECT COUNT(*) FROM sprint23_blocks WHERE object_id = ?1 AND block_id = ?2",
            params![object_id, block_id],
            |row| row.get(0),
        ))?;
        Ok(count > 0)
    }

    fn link_urls(&self, space_id: &str) -> Result<Vec<String>, VaultError> {
        Ok(self
            .state(space_id, KEY_LINKS)?
            .split('\n')
            .filter(|url| !url.is_empty())
            .map(str::to_string)
            .collect())
    }

    fn resolve_object_link(
        &self,
        kind: DeepLinkKind,
        object_id: &str,
        block_id: Option<String>,
        capability: &QueryCapability,
        required: Option<ObjectType>,
    ) -> Result<ResolvedLink, VaultError> {
        let doc = self
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        if !capability.allows_space(&doc.space_id) || !capability.allows_object(&doc.id) {
            return Err(VaultError::ObjectNotFound(doc.id));
        }
        if let Some(required) = required {
            if doc.object_type != required {
                return Err(VaultError::ObjectNotFound(doc.id));
            }
        }
        Ok(ResolvedLink {
            kind,
            id: doc.id.clone(),
            space_id: doc.space_id.clone(),
            title: doc.title().to_string(),
            block_id,
        })
    }

    fn search_hits_for_space(&self, space_id: &str) -> Result<Vec<SearchHit>, VaultError> {
        let query = self.state(space_id, KEY_QUERY)?;
        let author_filter = self.state(space_id, KEY_AUTHOR)?;
        let author = if author_filter.is_empty() {
            None
        } else {
            Some(author_filter.as_str())
        };
        self.search_readable(&query, author, &QueryCapability::owner())
    }

    fn object_sync_row(
        &self,
        object_id: &str,
    ) -> Result<Option<(SyncPhase, Option<i64>)>, VaultError> {
        self.ensure_schema()?;
        let row = sql(self
            .conn()
            .query_row(
                "SELECT phase, last_synced_ms FROM sprint23_object_sync WHERE object_id = ?1",
                params![object_id],
                |record| {
                    Ok((
                        record.get::<_, String>(0)?,
                        record.get::<_, Option<i64>>(1)?,
                    ))
                },
            )
            .optional())?;
        Ok(row.map(|(phase, at)| (SyncPhase::parse(&phase), at)))
    }

    fn work_token(&self, space_id: &str, kind: WorkKind) -> Result<String, VaultError> {
        self.ensure_schema()?;
        let row = sql(self
            .conn()
            .query_row(
                "SELECT progress, cancelled FROM sprint23_jobs
                 WHERE space_id = ?1 AND kind = ?2",
                params![space_id, kind.as_str()],
                |record| {
                    Ok(WorkRow {
                        progress: record.get(0)?,
                        cancelled: record.get::<_, i64>(1)? != 0,
                    })
                },
            )
            .optional())?;
        Ok(match row {
            Some(WorkRow {
                cancelled: true, ..
            }) => "cancelled".to_string(),
            Some(WorkRow { progress, .. }) => progress.to_string(),
            None => "none".to_string(),
        })
    }

    fn space_home(&self, space_id: &str) -> Result<SpaceHome, VaultError> {
        let raw = self.state(space_id, KEY_HOME)?;
        if let Some(object_id) = raw.strip_prefix("object:") {
            return Ok(SpaceHome::Object(object_id.to_string()));
        }
        match raw.as_str() {
            "graph" => Ok(SpaceHome::Graph),
            _ => Ok(SpaceHome::Bentos),
        }
    }

    fn set_space_home(&self, space_id: &str, home: &SpaceHome) -> Result<(), VaultError> {
        let raw = match home {
            SpaceHome::Bentos => "bentos".to_string(),
            SpaceHome::Graph => "graph".to_string(),
            SpaceHome::Object(object_id) => format!("object:{object_id}"),
        };
        self.put_state(space_id, KEY_HOME, &raw)
    }

    fn first_home_object(&self, space_id: &str) -> Result<Option<String>, VaultError> {
        let mut docs = self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;
        docs.retain(|doc| {
            !matches!(
                doc.object_type,
                ObjectType::TypeObject
                    | ObjectType::PropertyObject
                    | ObjectType::OptionObject
                    | ObjectType::MemberObject
                    | ObjectType::View
                    | ObjectType::Template
            )
        });
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        Ok(docs.into_iter().next().map(|doc| doc.id))
    }

    fn bento_by_type(
        &self,
        space_id: &str,
        type_key: &str,
    ) -> Result<Option<BentoRow>, VaultError> {
        self.ensure_schema()?;
        let row = sql(self
            .conn()
            .query_row(
                "SELECT bento_id, type_key, position, hidden, removed, row_cap
                 FROM sprint23_bentos WHERE space_id = ?1 AND type_key = ?2",
                params![space_id, type_key],
                |record| {
                    Ok(BentoRow {
                        id: record.get(0)?,
                        type_key: record.get(1)?,
                        position: record.get(2)?,
                        hidden: record.get::<_, i64>(3)? != 0,
                        removed: record.get::<_, i64>(4)? != 0,
                        row_cap: record.get(5)?,
                    })
                },
            )
            .optional())?;
        Ok(row)
    }

    fn visible_bentos(&self, space_id: &str) -> Result<Vec<BentoRow>, VaultError> {
        self.ensure_schema()?;
        let mut stmt = sql(self.conn().prepare(
            "SELECT bento_id, type_key, position, hidden, removed, row_cap
             FROM sprint23_bentos
             WHERE space_id = ?1 AND hidden = 0 AND removed = 0
             ORDER BY position ASC, type_key ASC",
        ))?;
        let rows = sql(stmt.query_map(params![space_id], |record| {
            Ok(BentoRow {
                id: record.get(0)?,
                type_key: record.get(1)?,
                position: record.get(2)?,
                hidden: record.get::<_, i64>(3)? != 0,
                removed: record.get::<_, i64>(4)? != 0,
                row_cap: record.get(5)?,
            })
        }))?;
        let mut bentos = Vec::new();
        for row in rows {
            bentos.push(sql(row)?);
        }
        Ok(bentos)
    }

    fn capped_titles(
        &self,
        space_id: &str,
        object_type: &ObjectType,
        cap: i64,
    ) -> Result<Vec<String>, VaultError> {
        let mut docs = self.query_objects(
            space_id,
            Some(object_type),
            &[],
            Some(&QueryCapability::owner()),
        )?;
        docs.sort_by(|left, right| left.title().cmp(right.title()).then(left.id.cmp(&right.id)));
        let cap = usize::try_from(cap.max(0)).unwrap_or(0);
        Ok(docs
            .into_iter()
            .take(cap)
            .map(|doc| doc.title().to_string())
            .collect())
    }

    fn insert_wiki(
        &self,
        space_id: &str,
        kind: WikiKind,
        title: &str,
        parent_id: Option<&str>,
    ) -> Result<WikiNode, VaultError> {
        self.ensure_schema()?;
        let position: i64 = sql(self.conn().query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM sprint23_wiki
             WHERE space_id = ?1 AND IFNULL(parent_id, '') = ?2",
            params![space_id, parent_id.unwrap_or("")],
            |row| row.get(0),
        ))?;
        let node = WikiNode {
            id: format!("wiki-{}", uuid::Uuid::new_v4()),
            parent_id: parent_id.map(str::to_string),
            kind,
            title: title.to_string(),
            position,
        };
        sql(self.conn().execute(
            "INSERT INTO sprint23_wiki (space_id, node_id, parent_id, kind, title, position)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                space_id,
                node.id,
                node.parent_id,
                kind.as_str(),
                node.title,
                node.position
            ],
        ))?;
        Ok(node)
    }

    fn save_wiki(&self, space_id: &str, nodes: &[WikiNode]) -> Result<(), VaultError> {
        sql(self.conn().execute(
            "DELETE FROM sprint23_wiki WHERE space_id = ?1",
            params![space_id],
        ))?;
        for node in nodes {
            sql(self.conn().execute(
                "INSERT INTO sprint23_wiki (space_id, node_id, parent_id, kind, title, position)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    space_id,
                    node.id,
                    node.parent_id,
                    node.kind.as_str(),
                    node.title,
                    node.position
                ],
            ))?;
        }
        Ok(())
    }

    fn find_journal(&self, space_id: &str, date: &str) -> Result<Option<ObjectDoc>, VaultError> {
        // Any type: reopening the vault turns a Page into a Note.
        let docs = self.query_objects(space_id, None, &[], Some(&QueryCapability::owner()))?;
        Ok(docs.into_iter().find(|doc| {
            doc.public_properties
                .get("journal_date")
                .and_then(PropertyValue::as_text)
                == Some(date)
        }))
    }
}

fn doc_is_conversation(doc: &ObjectDoc) -> bool {
    let typed = matches!(
        &doc.object_type,
        ObjectType::Custom(key) if key == SPACE_CONVERSATION_ROLE
    );
    let marked = doc
        .public_properties
        .get(SYSTEM_ROLE_KEY)
        .and_then(PropertyValue::as_text)
        == Some(SPACE_CONVERSATION_ROLE);
    typed || marked
}

fn object_author(doc: &ObjectDoc) -> String {
    doc.public_properties
        .get("author")
        .and_then(PropertyValue::as_text)
        .unwrap_or(doc.author_pubkey.as_str())
        .to_string()
}

fn author_matches(author: &str, filter: Option<&str>) -> bool {
    match filter {
        Some(expected) => author == expected,
        None => true,
    }
}

fn contains_query(haystack: &str, query: &str) -> bool {
    haystack.to_lowercase().contains(&query.to_lowercase())
}

fn messages_allowed(capability: &QueryCapability, conversation_id: &str) -> bool {
    match capability {
        QueryCapability::Owner => true,
        QueryCapability::Ucan {
            allowed_object_ids, ..
        } => match allowed_object_ids {
            None => true,
            Some(ids) => ids.iter().any(|id| id == conversation_id),
        },
        // Conversations are not in the access ledger yet: grantees see none.
        QueryCapability::Grantee { .. } => false,
    }
}

fn sort_hits(hits: &mut [SearchHit]) {
    hits.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then(left.target_id.cmp(&right.target_id))
    });
}

fn format_results(hits: &[SearchHit]) -> String {
    let titles: Vec<String> = hits
        .iter()
        .filter(|hit| hit.kind == SearchHitKind::Title)
        .map(|hit| clean(&hit.title))
        .collect();
    let snippets: Vec<String> = hits
        .iter()
        .filter_map(|hit| match hit.kind {
            SearchHitKind::Title => None,
            SearchHitKind::Block => Some(format!(
                "block:{}@{}:{}",
                clean(&hit.title),
                hit.target_id,
                clean(&hit.snippet)
            )),
            SearchHitKind::Message => {
                Some(format!("message:{}:{}", hit.target_id, clean(&hit.snippet)))
            }
        })
        .collect();
    format!(
        "titles:{}|snippets:{}",
        titles.join(","),
        snippets.join(",")
    )
}

fn format_scope(hits: &[SearchHit], author: &str) -> String {
    let author = if author.is_empty() { "all" } else { author };
    let mut spaces = BTreeSet::new();
    for hit in hits {
        spaces.insert(hit.space_name.clone());
    }
    let space_list: Vec<&str> = spaces.iter().map(String::as_str).collect();
    let titles: Vec<String> = hits.iter().map(|hit| clean(&hit.title)).collect();
    format!(
        "spaces:{}|author:{author}|hits:{}",
        space_list.join(","),
        titles.join(",")
    )
}

fn parent_label(nodes: &[WikiNode], node: &WikiNode) -> String {
    match &node.parent_id {
        Some(parent_id) => nodes
            .iter()
            .find(|candidate| &candidate.id == parent_id)
            .map(|parent| parent.title.clone())
            .unwrap_or_else(|| "root".to_string()),
        None => "root".to_string(),
    }
}

fn reparent_append(nodes: &mut Vec<WikiNode>, source_id: &str, folder_id: &str) {
    compact_without(nodes, source_id);
    let position = nodes
        .iter()
        .filter(|node| node.parent_id.as_deref() == Some(folder_id))
        .map(|node| node.position)
        .max()
        .unwrap_or(-1)
        + 1;
    if let Some(source) = nodes.iter_mut().find(|node| node.id == source_id) {
        source.parent_id = Some(folder_id.to_string());
        source.position = position;
    }
}

fn place_before(nodes: &mut Vec<WikiNode>, source_id: &str, target: &WikiNode) {
    let parent = target.parent_id.clone();
    let target_id = target.id.clone();
    let mut sibling_ids: Vec<String> = nodes
        .iter()
        .filter(|node| node.parent_id == parent && node.id != source_id)
        .map(|node| node.id.clone())
        .collect();
    let insert_at = sibling_ids
        .iter()
        .position(|id| id == &target_id)
        .unwrap_or(sibling_ids.len());
    sibling_ids.insert(insert_at, source_id.to_string());
    for (index, id) in sibling_ids.iter().enumerate() {
        if let Some(node) = nodes.iter_mut().find(|node| &node.id == id) {
            node.parent_id = parent.clone();
            node.position = index as i64;
        }
    }
}

fn compact_without(nodes: &mut [WikiNode], source_id: &str) {
    let source_parent = nodes
        .iter()
        .find(|node| node.id == source_id)
        .and_then(|node| node.parent_id.clone());
    let mut sibling_ids: Vec<String> = nodes
        .iter()
        .filter(|node| node.parent_id == source_parent && node.id != source_id)
        .map(|node| node.id.clone())
        .collect();
    sibling_ids.sort_by(|left, right| {
        let left_pos = nodes
            .iter()
            .find(|node| &node.id == left)
            .map(|node| node.position);
        let right_pos = nodes
            .iter()
            .find(|node| &node.id == right)
            .map(|node| node.position);
        left_pos.cmp(&right_pos).then(left.cmp(right))
    });
    for (index, id) in sibling_ids.iter().enumerate() {
        if let Some(node) = nodes.iter_mut().find(|node| &node.id == id) {
            node.position = index as i64;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_saved_before_the_rename_keeps_its_rows() {
        let dir = tempfile::tempdir().expect("vault dir");
        let vault = VaultManager::init_or_load(dir.path()).expect("vault");
        vault
            .conn()
            .execute_batch(
                "DROP TABLE IF EXISTS sprint23_bentos;
                 CREATE TABLE sprint23_widgets (
                     space_id TEXT NOT NULL,
                     widget_id TEXT NOT NULL,
                     type_key TEXT NOT NULL,
                     position INTEGER NOT NULL,
                     hidden INTEGER NOT NULL,
                     removed INTEGER NOT NULL,
                     row_cap INTEGER NOT NULL,
                     PRIMARY KEY (space_id, widget_id)
                 );
                 INSERT INTO sprint23_widgets
                 VALUES ('space', 'widget-note', 'note', 0, 0, 0, 3);",
            )
            .expect("old table");

        let saved = vault
            .bento_by_type("space", "note")
            .expect("read")
            .expect("row");
        assert_eq!(saved.id, "widget-note");
        assert_eq!(saved.row_cap, 3);
    }
}
