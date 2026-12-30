//! Sprint 19 surfaces: sidebar bentos, account favorites, one Space conversation,
//! journal days, wiki placement, and optional type bundles.
//!
//! List and filter reads go through [`VaultManager::query_objects`].

use crate::types::{
    ChannelPreferences, FilterOperator, FilterPredicate, HeaderPosition, ObjectDoc, ObjectLayout,
    ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig, PropertiesViewMode, PropertyFormat,
    PropertyValue, QueryCapability, RegisteredProperty, SidebarViewMode,
};
use crate::vault::{VaultError, VaultManager};
use std::collections::{BTreeMap, BTreeSet};

pub const ACCOUNT_FAVORITES_SPACE: &str = "space-owner-account";
pub const MEETINGS_BUNDLE_ID: &str = "bundle-meetings";
const OWNER_DEVICE_DIR: &str = "owner-device-2";
const SIDEBAR_BENTO_TYPE: &str = "sidebar_bento";
// Names saved by builds from before bentos were renamed; still read, never written.
const OLD_SIDEBAR_BENTO_TYPE: &str = "sidebar_widget";
const ACCOUNT_FAVORITE_TYPE: &str = "account_favorite";
const SPACE_CONVERSATION_TYPE: &str = "space_conversation";
const CONVERSATION_MESSAGE_TYPE: &str = "conversation_message";
const INSTALLED_BUNDLE_TYPE: &str = "installed_type_bundle";
const JOURNAL_COLLECTION_KIND: &str = "journal";
const SHORT_LIST_CAP: usize = 3;

/// Collapsible sections on the space rail (Zone 2), below the flat nav rows.
pub const SIDEBAR_BENTO_SECTION_IDS: &[&str] = &[
    "favorites",
    "types",
    "agents",
    "saved_views",
    "tools",
    "recent",
    "bentos",
];

pub fn sidebar_bento_section_title(section_id: &str) -> &'static str {
    match section_id {
        "favorites" => "Favorites",
        "types" => "Types",
        "agents" => "Agents",
        "saved_views" => "Saved views",
        "tools" => "Tools",
        "recent" => "Recent",
        "bentos" => "Bentos",
        _ => "Section",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarBentoKind {
    SingleLink,
    Tree,
    ShortList,
    CompactList,
    TypeDefault,
}

impl SidebarBentoKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SingleLink => "single_link",
            Self::Tree => "tree",
            Self::ShortList => "short_list",
            Self::CompactList => "compact_list",
            Self::TypeDefault => "type_default",
        }
    }

    pub fn parse(token: &str) -> Option<Self> {
        match token {
            "single_link" => Some(Self::SingleLink),
            "tree" => Some(Self::Tree),
            "short_list" => Some(Self::ShortList),
            "compact_list" => Some(Self::CompactList),
            "type_default" => Some(Self::TypeDefault),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarBento {
    pub id: String,
    pub title: String,
    pub kind: SidebarBentoKind,
    pub target: String,
    pub order: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FavoriteNode {
    pub id: String,
    pub title: String,
    pub parent_id: String,
    pub order: i64,
    pub is_folder: bool,
    pub target_object_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConversationMessage {
    pub id: String,
    pub author: String,
    pub body: String,
    pub posted_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WikiNode {
    pub id: String,
    pub title: String,
    pub parent_id: String,
    pub order: i64,
    pub is_folder: bool,
}

struct BundleTypeSpec {
    key: &'static str,
    name: &'static str,
    properties: &'static [(&'static str, &'static str)],
}

struct BundleSpec {
    id: &'static str,
    name: &'static str,
    types: &'static [BundleTypeSpec],
}

fn meetings_bundle() -> BundleSpec {
    const TYPES: &[BundleTypeSpec] = &[
        BundleTypeSpec {
            key: "meeting",
            name: "Meeting",
            properties: &[("agenda", "text"), ("when", "date")],
        },
        BundleTypeSpec {
            key: "decision",
            name: "Decision",
            properties: &[("outcome", "text")],
        },
    ];
    BundleSpec {
        id: MEETINGS_BUNDLE_ID,
        name: "Meetings",
        types: TYPES,
    }
}

fn optional_bundles() -> Vec<BundleSpec> {
    vec![meetings_bundle()]
}

fn owner_query() -> QueryCapability {
    QueryCapability::owner()
}

fn text_eq(key: &str, value: &str) -> FilterPredicate {
    FilterPredicate {
        property_key: key.to_string(),
        operator: FilterOperator::Eq,
        value: PropertyValue::Text(value.to_string()),
    }
}

fn prop_text(doc: &ObjectDoc, key: &str) -> String {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_text)
        .unwrap_or("")
        .to_string()
}

fn prop_text_or(doc: &ObjectDoc, key: &str, old_key: &str) -> String {
    let value = prop_text(doc, key);
    if value.is_empty() {
        prop_text(doc, old_key)
    } else {
        value
    }
}

fn prop_bool(doc: &ObjectDoc, key: &str) -> bool {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_bool)
        .unwrap_or(false)
}

fn prop_i64(doc: &ObjectDoc, key: &str) -> i64 {
    doc.public_properties
        .get(key)
        .and_then(PropertyValue::as_number)
        .unwrap_or(0.0) as i64
}

fn lowest_by_id(docs: &[ObjectDoc]) -> Option<&ObjectDoc> {
    docs.iter().min_by(|left, right| left.id.cmp(&right.id))
}

fn custom_type(key: &str) -> ObjectType {
    ObjectType::Custom(key.to_string())
}

fn is_ordinary_page(object_type: &ObjectType) -> bool {
    matches!(object_type, ObjectType::Page | ObjectType::Note)
}

fn layout_token(layout: &ObjectLayout) -> &'static str {
    match layout {
        ObjectLayout::Basic => "basic",
        ObjectLayout::Profile => "profile",
        ObjectLayout::Task => "action",
        ObjectLayout::Bookmark => "bookmark",
        ObjectLayout::Set => "set",
        ObjectLayout::Collection => "collection",
    }
}

fn format_token(format: &PropertyFormat) -> &'static str {
    match format {
        PropertyFormat::Text => "text",
        PropertyFormat::Number => "number",
        PropertyFormat::Select => "select",
        PropertyFormat::MultiSelect => "multi_select",
        PropertyFormat::Date => "date",
        PropertyFormat::FilesMedia => "files",
        PropertyFormat::Checkbox => "checkbox",
        PropertyFormat::Url => "url",
        PropertyFormat::Email => "email",
        PropertyFormat::Phone => "phone",
        PropertyFormat::Objects => "objects",
        PropertyFormat::ShortText => "short_text",
        PropertyFormat::LongText => "long_text",
        PropertyFormat::Markdown => "markdown",
    }
}

fn property_format(token: &str) -> PropertyFormat {
    match token {
        "number" => PropertyFormat::Number,
        "select" => PropertyFormat::Select,
        "multi_select" => PropertyFormat::MultiSelect,
        "date" => PropertyFormat::Date,
        "files" => PropertyFormat::FilesMedia,
        "checkbox" => PropertyFormat::Checkbox,
        "url" => PropertyFormat::Url,
        "email" => PropertyFormat::Email,
        "phone" => PropertyFormat::Phone,
        "objects" => PropertyFormat::Objects,
        _ => PropertyFormat::Text,
    }
}

fn default_channel_preferences(space_id: &str) -> ChannelPreferences {
    ChannelPreferences {
        space_id: space_id.to_string(),
        space_name: String::new(),
        space_subtitle: String::new(),
        icon_token: "space".to_string(),
        banner_cid: None,
        homepage_object_id: String::new(),
        homepage_object_title: String::new(),
        sidebar_view_mode: SidebarViewMode::Bentos,
        sidebar_section_order: Vec::new(),
        sidebar_section_hidden: Vec::new(),
        default_object_type: ObjectType::Note,
        notifications_enabled: true,
        remote_storage_relay: None,
    }
}

impl VaultManager {
    pub fn sidebar_view_mode(&self, space_id: &str) -> Result<SidebarViewMode, VaultError> {
        Ok(self
            .indexer()
            .get_channel_preferences(space_id)?
            .map(|prefs| prefs.sidebar_view_mode)
            .unwrap_or(SidebarViewMode::Bentos))
    }

    pub fn set_sidebar_view_mode(
        &self,
        space_id: &str,
        mode: SidebarViewMode,
    ) -> Result<(), VaultError> {
        let mut prefs = self
            .indexer()
            .get_channel_preferences(space_id)?
            .unwrap_or_else(|| default_channel_preferences(space_id));
        prefs.sidebar_view_mode = mode;
        self.indexer().upsert_channel_preferences(&prefs)?;
        Ok(())
    }

    pub fn upsert_sidebar_bento(
        &self,
        space_id: &str,
        bento_id: &str,
        title: &str,
        kind: SidebarBentoKind,
        target: &str,
        order: i64,
    ) -> Result<SidebarBento, VaultError> {
        if self.get_object(bento_id)?.is_none() {
            self.create_object_with_id(
                bento_id,
                space_id,
                custom_type(SIDEBAR_BENTO_TYPE),
                title,
                None,
            )?;
        } else {
            self.update_object_title(bento_id, title)?;
        }
        self.set_property_value(
            bento_id,
            "bento_kind",
            PropertyValue::Text(kind.as_str().to_string()),
            true,
        )?;
        self.set_property_value(
            bento_id,
            "bento_target",
            PropertyValue::Text(target.to_string()),
            true,
        )?;
        self.set_property_value(
            bento_id,
            "sort_order",
            PropertyValue::Number(order as f64),
            true,
        )?;
        Ok(SidebarBento {
            id: bento_id.to_string(),
            title: title.to_string(),
            kind,
            target: target.to_string(),
            order,
        })
    }

    pub fn list_sidebar_bentos(&self, space_id: &str) -> Result<Vec<SidebarBento>, VaultError> {
        let mut docs = Vec::new();
        for type_key in [SIDEBAR_BENTO_TYPE, OLD_SIDEBAR_BENTO_TYPE] {
            docs.extend(self.query_objects(
                space_id,
                Some(&custom_type(type_key)),
                &[],
                Some(&owner_query()),
            )?);
        }
        let mut bentos = Vec::new();
        for doc in docs {
            let kind = prop_text_or(&doc, "bento_kind", "widget_kind");
            let Some(kind) = SidebarBentoKind::parse(&kind) else {
                continue;
            };
            bentos.push(SidebarBento {
                id: doc.id.clone(),
                title: doc.title().to_string(),
                kind,
                target: prop_text_or(&doc, "bento_target", "widget_target"),
                order: prop_i64(&doc, "sort_order"),
            });
        }
        bentos.sort_by(|left, right| {
            left.order
                .cmp(&right.order)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(bentos)
    }

    pub fn sidebar_section_slots(&self, space_id: &str) -> Result<Vec<(String, bool)>, VaultError> {
        let prefs = self
            .indexer()
            .get_channel_preferences(space_id)?
            .unwrap_or_else(|| default_channel_preferences(space_id));
        let hidden: BTreeSet<String> = prefs.sidebar_section_hidden.into_iter().collect();
        let mut order = if prefs.sidebar_section_order.is_empty() {
            SIDEBAR_BENTO_SECTION_IDS
                .iter()
                .map(|id| (*id).to_string())
                .collect::<Vec<_>>()
        } else {
            let mut merged = prefs.sidebar_section_order;
            for id in SIDEBAR_BENTO_SECTION_IDS {
                if !merged.iter().any(|slot| slot == *id) {
                    merged.push((*id).to_string());
                }
            }
            merged
        };
        order.retain(|id| SIDEBAR_BENTO_SECTION_IDS.contains(&id.as_str()));
        Ok(order
            .into_iter()
            .map(|id| (id.clone(), !hidden.contains(&id)))
            .collect())
    }

    pub fn set_sidebar_section_order(
        &self,
        space_id: &str,
        ordered: &[String],
    ) -> Result<(), VaultError> {
        let mut prefs = self
            .indexer()
            .get_channel_preferences(space_id)?
            .unwrap_or_else(|| default_channel_preferences(space_id));
        let mut next = ordered
            .iter()
            .filter(|id| SIDEBAR_BENTO_SECTION_IDS.contains(&id.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        for id in SIDEBAR_BENTO_SECTION_IDS {
            if !next.iter().any(|slot| slot == *id) {
                next.push((*id).to_string());
            }
        }
        prefs.sidebar_section_order = next;
        self.indexer().upsert_channel_preferences(&prefs)?;
        Ok(())
    }

    pub fn move_sidebar_section_before(
        &self,
        space_id: &str,
        source_id: &str,
        target_id: &str,
    ) -> Result<(), VaultError> {
        if source_id == target_id {
            return Ok(());
        }
        let slots = self.sidebar_section_slots(space_id)?;
        let mut order: Vec<String> = slots.into_iter().map(|(id, _)| id).collect();
        if !order.iter().any(|id| id == source_id) || !order.iter().any(|id| id == target_id) {
            return Ok(());
        }
        order.retain(|id| id != source_id);
        let insert_at = order
            .iter()
            .position(|id| id == target_id)
            .unwrap_or(order.len());
        order.insert(insert_at, source_id.to_string());
        self.set_sidebar_section_order(space_id, &order)
    }

    pub fn set_sidebar_section_hidden(
        &self,
        space_id: &str,
        section_id: &str,
        hidden: bool,
    ) -> Result<(), VaultError> {
        if !SIDEBAR_BENTO_SECTION_IDS.contains(&section_id) {
            return Ok(());
        }
        let mut prefs = self
            .indexer()
            .get_channel_preferences(space_id)?
            .unwrap_or_else(|| default_channel_preferences(space_id));
        let mut set: BTreeSet<String> = prefs.sidebar_section_hidden.into_iter().collect();
        if hidden {
            set.insert(section_id.to_string());
        } else {
            set.remove(section_id);
        }
        prefs.sidebar_section_hidden = set.into_iter().collect();
        self.indexer().upsert_channel_preferences(&prefs)?;
        Ok(())
    }

    pub fn sidebar_sections_summary(&self, space_id: &str) -> Result<String, VaultError> {
        let slots = self.sidebar_section_slots(space_id)?;
        let visible: Vec<String> = slots
            .iter()
            .filter(|(_, shown)| *shown)
            .map(|(id, _)| id.clone())
            .collect();
        let hidden: Vec<String> = slots
            .iter()
            .filter(|(_, shown)| !*shown)
            .map(|(id, _)| id.clone())
            .collect();
        Ok(format!(
            "order:{}|hidden:{}",
            visible
                .into_iter()
                .map(|id| sidebar_bento_section_title(&id).to_string())
                .collect::<Vec<_>>()
                .join(","),
            hidden
                .into_iter()
                .map(|id| sidebar_bento_section_title(&id).to_string())
                .collect::<Vec<_>>()
                .join(",")
        ))
    }

    pub fn sidebar_bento_kinds_label(&self, space_id: &str) -> Result<String, VaultError> {
        let kinds = self
            .list_sidebar_bentos(space_id)?
            .into_iter()
            .map(|bento| bento.kind.as_str())
            .collect::<Vec<_>>()
            .join(",");
        Ok(format!("ready:{kinds}"))
    }

    pub fn open_sidebar_bento(&self, space_id: &str, bento_id: &str) -> Result<String, VaultError> {
        let bento = self
            .list_sidebar_bentos(space_id)?
            .into_iter()
            .find(|bento| bento.id == bento_id)
            .ok_or_else(|| VaultError::ObjectNotFound(bento_id.to_string()))?;
        let summary = match bento.kind {
            SidebarBentoKind::SingleLink => {
                let title = self
                    .object_in_space(space_id, &bento.target)?
                    .map(|doc| doc.title().to_string())
                    .unwrap_or_default();
                format!("single_link:{title}")
            }
            SidebarBentoKind::Tree => self.wiki_branch_label(space_id, &bento.target)?,
            SidebarBentoKind::ShortList => {
                let titles = self.titles_for_type(space_id, &bento.target)?;
                let shown = titles.into_iter().take(SHORT_LIST_CAP).collect::<Vec<_>>();
                format!("short_list:{}", shown.join("|"))
            }
            SidebarBentoKind::CompactList => {
                let titles = self.titles_for_type(space_id, &bento.target)?;
                format!("compact_list:{}", titles.join(","))
            }
            SidebarBentoKind::TypeDefault => {
                let object_type = self.resolve_type_from_key(space_id, &bento.target);
                let layout = self
                    .indexer()
                    .get_type_layout(space_id, &object_type)?
                    .unwrap_or_else(|| ObjectTypeLayoutConfig::default_for(object_type.clone()));
                format!(
                    "type_default:{}:{}",
                    object_type.canonical_name(),
                    layout_token(&layout.layout)
                )
            }
        };
        Ok(summary)
    }

    pub fn upsert_account_favorite(&self, node: &FavoriteNode) -> Result<(), VaultError> {
        if self.get_object(&node.id)?.is_none() {
            self.create_object_with_id(
                &node.id,
                ACCOUNT_FAVORITES_SPACE,
                custom_type(ACCOUNT_FAVORITE_TYPE),
                &node.title,
                None,
            )?;
        } else {
            self.update_object_title(&node.id, &node.title)?;
        }
        self.set_property_value(
            &node.id,
            "parent_id",
            PropertyValue::Text(node.parent_id.clone()),
            true,
        )?;
        self.set_property_value(
            &node.id,
            "sort_order",
            PropertyValue::Number(node.order as f64),
            true,
        )?;
        self.set_property_value(
            &node.id,
            "is_folder",
            PropertyValue::Boolean(node.is_folder),
            true,
        )?;
        self.set_property_value(
            &node.id,
            "target_object_id",
            PropertyValue::Text(node.target_object_id.clone()),
            true,
        )?;
        self.set_property_value(
            &node.id,
            "owner_pubkey",
            PropertyValue::Text(self.public_key_hex().to_string()),
            true,
        )?;
        Ok(())
    }

    pub fn list_account_favorites(&self) -> Result<Vec<FavoriteNode>, VaultError> {
        let docs = self.query_objects(
            ACCOUNT_FAVORITES_SPACE,
            Some(&custom_type(ACCOUNT_FAVORITE_TYPE)),
            &[],
            Some(&owner_query()),
        )?;
        let mut nodes = docs
            .into_iter()
            .map(|doc| FavoriteNode {
                id: doc.id.clone(),
                title: doc.title().to_string(),
                parent_id: prop_text(&doc, "parent_id"),
                order: prop_i64(&doc, "sort_order"),
                is_folder: prop_bool(&doc, "is_folder"),
                target_object_id: prop_text(&doc, "target_object_id"),
            })
            .collect::<Vec<_>>();
        nodes.sort_by(|left, right| {
            left.parent_id
                .cmp(&right.parent_id)
                .then(left.order.cmp(&right.order))
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(nodes)
    }

    /// Copies the account favorites tree onto another vault for the same owner.
    /// Space pin flags on either device are left untouched.
    pub fn sync_account_favorites_to(&self, dest: &VaultManager) -> Result<usize, VaultError> {
        let nodes = self.list_account_favorites()?;
        let count = nodes.len();
        for node in nodes {
            dest.upsert_account_favorite(&node)?;
        }
        Ok(count)
    }

    pub fn account_favorites_label(
        &self,
        space_pin_titles: &[String],
    ) -> Result<String, VaultError> {
        let nodes = self.list_account_favorites()?;
        let titles = nodes
            .iter()
            .map(|node| (node.id.as_str(), node.title.as_str()))
            .collect::<BTreeMap<_, _>>();
        let mut parts = Vec::new();
        for node in &nodes {
            if node.is_folder {
                parts.push(format!("folder:{}", node.title));
            } else {
                let parent = titles.get(node.parent_id.as_str()).copied().unwrap_or("");
                parts.push(format!("link:{}:{parent}", node.title));
            }
        }
        parts.push(format!("space-pins:{}", space_pin_titles.join(",")));
        Ok(parts.join("|"))
    }

    pub fn ensure_space_conversation(&self, space_id: &str) -> Result<ObjectDoc, VaultError> {
        let existing = self.conversation_docs(space_id)?;
        if let Some(canonical) = lowest_by_id(&existing) {
            return self
                .get_object(&canonical.id)?
                .ok_or_else(|| VaultError::ObjectNotFound(canonical.id.clone()));
        }
        self.create_object_with_id(
            &format!("conv-{space_id}"),
            space_id,
            custom_type(SPACE_CONVERSATION_TYPE),
            "Space conversation",
            None,
        )
    }

    pub fn space_conversation_label(&self, space_id: &str) -> Result<String, VaultError> {
        let docs = self.conversation_docs(space_id)?;
        let Some(canonical) = lowest_by_id(&docs) else {
            return Ok("count:0".to_string());
        };
        Ok(format!("{}|count:{}", canonical.id, docs.len()))
    }

    pub fn post_conversation_message(
        &self,
        space_id: &str,
        author: &str,
        body: &str,
    ) -> Result<ConversationMessage, VaultError> {
        let conversation = self.ensure_space_conversation(space_id)?;
        let posted_at = self.list_conversation_messages(space_id)?.len() as i64 + 1;
        let message =
            self.create_object(space_id, custom_type(CONVERSATION_MESSAGE_TYPE), body, None)?;
        self.set_property_value(
            &message.id,
            "conversation_id",
            PropertyValue::Text(conversation.id),
            true,
        )?;
        self.set_property_value(
            &message.id,
            "author",
            PropertyValue::Text(author.trim().to_string()),
            true,
        )?;
        self.set_property_value(
            &message.id,
            "body",
            PropertyValue::Text(body.to_string()),
            true,
        )?;
        self.set_property_value(
            &message.id,
            "posted_at",
            PropertyValue::Number(posted_at as f64),
            true,
        )?;
        Ok(ConversationMessage {
            id: message.id,
            author: author.trim().to_string(),
            body: body.to_string(),
            posted_at,
        })
    }

    pub fn list_conversation_messages(
        &self,
        space_id: &str,
    ) -> Result<Vec<ConversationMessage>, VaultError> {
        let docs = self.conversation_docs(space_id)?;
        let Some(canonical) = lowest_by_id(&docs) else {
            return Ok(Vec::new());
        };
        let messages = self.query_objects(
            space_id,
            Some(&custom_type(CONVERSATION_MESSAGE_TYPE)),
            &[text_eq("conversation_id", &canonical.id)],
            Some(&owner_query()),
        )?;
        let mut rows = messages
            .into_iter()
            .map(|doc| ConversationMessage {
                id: doc.id.clone(),
                author: prop_text(&doc, "author"),
                body: prop_text(&doc, "body"),
                posted_at: prop_i64(&doc, "posted_at"),
            })
            .collect::<Vec<_>>();
        rows.sort_by(|left, right| {
            left.posted_at
                .cmp(&right.posted_at)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(rows)
    }

    pub fn mark_conversation_read(&self, space_id: &str) -> Result<(), VaultError> {
        let conversation = self.ensure_space_conversation(space_id)?;
        let messages = self.list_conversation_messages(space_id)?;
        let cursor = messages
            .iter()
            .map(|message| message.posted_at)
            .max()
            .unwrap_or(0);
        self.set_property_value(
            &conversation.id,
            "last_read_posted_at",
            PropertyValue::Number(cursor as f64),
            true,
        )?;
        Ok(())
    }

    pub fn conversation_layout_label(&self, space_id: &str) -> Result<String, VaultError> {
        let docs = self.conversation_docs(space_id)?;
        let read_through = lowest_by_id(&docs)
            .map(|doc| prop_i64(doc, "last_read_posted_at"))
            .unwrap_or(0);
        let messages = self.list_conversation_messages(space_id)?;
        let unread = messages
            .iter()
            .filter(|message| message.posted_at > read_through)
            .count();
        let mut parts = vec![format!("unread:{unread}")];
        for message in &messages {
            parts.push(format!("{}:{}", message.author, message.body));
        }
        Ok(parts.join("|"))
    }

    pub fn conversation_unread_count(&self, space_id: &str) -> Result<i32, VaultError> {
        let label = self.conversation_layout_label(space_id)?;
        let unread = label
            .split('|')
            .next()
            .and_then(|part| part.strip_prefix("unread:"))
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(0);
        Ok(unread)
    }

    pub fn create_journal_page(
        &self,
        space_id: &str,
        day: &str,
        object_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let parsed = chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(|_| {
            VaultError::InvalidInput(format!("journal day must be YYYY-MM-DD, got {day}"))
        })?;
        if parsed.format("%Y-%m-%d").to_string() != day {
            return Err(VaultError::InvalidInput(format!(
                "journal day must be YYYY-MM-DD, got {day}"
            )));
        }
        let collection = self.ensure_journal_collection(space_id)?;
        if self.get_object(object_id)?.is_none() {
            self.create_object_with_id(object_id, space_id, ObjectType::Page, day, None)?;
        }
        self.set_property_value(
            object_id,
            "collection",
            PropertyValue::Text(JOURNAL_COLLECTION_KIND.to_string()),
            true,
        )?;
        self.set_property_value(
            object_id,
            "journal_day",
            PropertyValue::Text(day.to_string()),
            true,
        )?;
        self.set_property_value(
            object_id,
            "journal_collection",
            PropertyValue::Text(collection.id),
            true,
        )?;
        self.get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))
    }

    pub fn journal_pages_for_day(
        &self,
        space_id: &str,
        day: &str,
    ) -> Result<Vec<ObjectDoc>, VaultError> {
        let mut pages = self.query_objects(
            space_id,
            Some(&ObjectType::Page),
            &[
                text_eq("collection", JOURNAL_COLLECTION_KIND),
                text_eq("journal_day", day),
            ],
            Some(&owner_query()),
        )?;
        pages.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(pages)
    }

    /// The page shown for a calendar day. Two devices may each create a page;
    /// the lowest id is the one the collection shows.
    pub fn shown_journal_page(
        &self,
        space_id: &str,
        day: &str,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        Ok(self
            .journal_pages_for_day(space_id, day)?
            .into_iter()
            .next())
    }

    pub fn journal_membership(
        &self,
        space_id: &str,
    ) -> Result<BTreeMap<String, String>, VaultError> {
        let pages = self.query_objects(
            space_id,
            Some(&ObjectType::Page),
            &[text_eq("collection", JOURNAL_COLLECTION_KIND)],
            Some(&owner_query()),
        )?;
        let mut by_day: BTreeMap<String, Vec<ObjectDoc>> = BTreeMap::new();
        for page in pages {
            let day = prop_text(&page, "journal_day");
            if day.is_empty() {
                continue;
            }
            by_day.entry(day).or_default().push(page);
        }
        let mut membership = BTreeMap::new();
        for (day, mut group) in by_day {
            group.sort_by(|left, right| left.id.cmp(&right.id));
            if let Some(shown) = group.first() {
                membership.insert(day, shown.id.clone());
            }
        }
        Ok(membership)
    }

    pub fn ensure_journal_collection(&self, space_id: &str) -> Result<ObjectDoc, VaultError> {
        let existing = self.query_objects(
            space_id,
            Some(&ObjectType::Collection),
            &[text_eq("collection_kind", JOURNAL_COLLECTION_KIND)],
            Some(&owner_query()),
        )?;
        if let Some(canonical) = lowest_by_id(&existing) {
            return self
                .get_object(&canonical.id)?
                .ok_or_else(|| VaultError::ObjectNotFound(canonical.id.clone()));
        }
        let created = self.create_object_with_id(
            &format!("journal-collection-{space_id}"),
            space_id,
            ObjectType::Collection,
            "Journal",
            None,
        )?;
        self.set_property_value(
            &created.id,
            "collection_kind",
            PropertyValue::Text(JOURNAL_COLLECTION_KIND.to_string()),
            true,
        )
    }

    pub fn import_peer_object(
        &self,
        peer: &VaultManager,
        object_id: &str,
    ) -> Result<ObjectDoc, VaultError> {
        let source = peer
            .get_object(object_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(object_id.to_string()))?;
        if self.get_object(&source.id)?.is_some() {
            return self
                .get_object(&source.id)?
                .ok_or_else(|| VaultError::ObjectNotFound(source.id));
        }
        let created = self.create_object_with_id(
            &source.id,
            &source.space_id,
            source.object_type.clone(),
            source.title(),
            None,
        )?;
        for (key, value) in source.public_properties {
            self.set_property_value(&created.id, &key, value, true)?;
        }
        self.get_object(&created.id)?
            .ok_or_else(|| VaultError::ObjectNotFound(created.id))
    }

    pub fn set_wiki_placement(
        &self,
        page_id: &str,
        parent_id: &str,
        order: i64,
        is_folder: bool,
    ) -> Result<WikiNode, VaultError> {
        let doc = self
            .get_object(page_id)?
            .ok_or_else(|| VaultError::ObjectNotFound(page_id.to_string()))?;
        if !is_ordinary_page(&doc.object_type) {
            return Err(VaultError::InvalidInput(format!(
                "wiki placement is for ordinary pages, not {}",
                doc.object_type.canonical_name()
            )));
        }
        self.set_property_value(
            page_id,
            "wiki_parent",
            PropertyValue::Text(parent_id.to_string()),
            true,
        )?;
        self.set_property_value(
            page_id,
            "wiki_order",
            PropertyValue::Number(order as f64),
            true,
        )?;
        self.set_property_value(
            page_id,
            "wiki_folder",
            PropertyValue::Boolean(is_folder),
            true,
        )?;
        Ok(WikiNode {
            id: page_id.to_string(),
            title: doc.title().to_string(),
            parent_id: parent_id.to_string(),
            order,
            is_folder,
        })
    }

    pub fn wiki_tree(&self, space_id: &str) -> Result<Vec<WikiNode>, VaultError> {
        let docs = self.query_objects(space_id, None, &[], Some(&owner_query()))?;
        let mut nodes = Vec::new();
        for doc in docs {
            if !is_ordinary_page(&doc.object_type) {
                continue;
            }
            let participates = doc.public_properties.contains_key("wiki_parent")
                || doc.public_properties.contains_key("wiki_order")
                || doc.public_properties.contains_key("wiki_folder");
            if !participates {
                continue;
            }
            nodes.push(WikiNode {
                id: doc.id.clone(),
                title: doc.title().to_string(),
                parent_id: prop_text(&doc, "wiki_parent"),
                order: prop_i64(&doc, "wiki_order"),
                is_folder: prop_bool(&doc, "wiki_folder"),
            });
        }
        nodes.sort_by(|left, right| {
            left.parent_id
                .cmp(&right.parent_id)
                .then(left.order.cmp(&right.order))
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(nodes)
    }

    pub fn install_type_bundle(&self, space_id: &str, bundle_id: &str) -> Result<(), VaultError> {
        let bundle = optional_bundles()
            .into_iter()
            .find(|bundle| bundle.id == bundle_id)
            .ok_or_else(|| VaultError::InvalidInput(format!("unknown type bundle {bundle_id}")))?;
        for ty in bundle.types {
            self.install_bundle_type(space_id, ty)?;
        }
        let marker_id = format!("installed-{space_id}-{bundle_id}");
        if self.get_object(&marker_id)?.is_none() {
            self.create_object_with_id(
                &marker_id,
                space_id,
                custom_type(INSTALLED_BUNDLE_TYPE),
                bundle.name,
                None,
            )?;
        }
        self.set_property_value(
            &marker_id,
            "bundle_id",
            PropertyValue::Text(bundle_id.to_string()),
            true,
        )?;
        Ok(())
    }

    pub fn bundle_status_label(&self, space_id: &str) -> Result<String, VaultError> {
        let installed = self.installed_bundle_ids(space_id)?;
        let catalog = optional_bundles();
        if installed.is_empty() {
            let available = catalog
                .iter()
                .map(|bundle| bundle.id)
                .collect::<Vec<_>>()
                .join(",");
            return Ok(format!("available:{available}"));
        }
        let mut parts = Vec::new();
        for bundle in &catalog {
            if installed.iter().any(|id| id == bundle.id) {
                let stored = self.stored_bundle_definition(space_id, bundle)?;
                parts.push(format!("installed:{}:{stored}", bundle.id));
            }
        }
        let available = catalog
            .iter()
            .filter(|bundle| installed.iter().all(|id| id != bundle.id))
            .map(|bundle| bundle.id)
            .collect::<Vec<_>>();
        if !available.is_empty() {
            parts.push(format!("available:{}", available.join(",")));
        }
        Ok(parts.join("|"))
    }

    pub fn stored_bundle_definition_summary(&self, space_id: &str) -> Result<String, VaultError> {
        let installed = self.installed_bundle_ids(space_id)?;
        let catalog = optional_bundles();
        let mut parts = Vec::new();
        for bundle_id in installed {
            let Some(bundle) = catalog.iter().find(|bundle| bundle.id == bundle_id) else {
                continue;
            };
            parts.push(self.stored_bundle_definition(space_id, bundle)?);
        }
        Ok(parts.join("|"))
    }

    pub fn adopt_installed_type_bundles(
        &self,
        dest: &VaultManager,
        space_id: &str,
    ) -> Result<String, VaultError> {
        let installed = self.installed_bundle_ids(space_id)?;
        for bundle_id in &installed {
            dest.install_type_bundle(space_id, bundle_id)?;
        }
        dest.stored_bundle_definition_summary(space_id)
    }

    pub fn adopt_bundles_onto_owner_peer(&self, space_id: &str) -> Result<String, VaultError> {
        let peer_dir = self.data_dir().join(OWNER_DEVICE_DIR);
        let peer = VaultManager::init_or_load(&peer_dir)?;
        self.adopt_installed_type_bundles(&peer, space_id)
    }

    pub fn peer_bundle_summary(&self, space_id: &str) -> Result<String, VaultError> {
        let peer_dir = self.data_dir().join(OWNER_DEVICE_DIR);
        if !peer_dir.join("vault.sqlite").exists() {
            return Ok(String::new());
        }
        let peer = VaultManager::init_or_load(&peer_dir)?;
        peer.stored_bundle_definition_summary(space_id)
    }

    fn object_in_space(
        &self,
        space_id: &str,
        object_id: &str,
    ) -> Result<Option<ObjectDoc>, VaultError> {
        let docs = self.query_objects(space_id, None, &[], Some(&owner_query()))?;
        Ok(docs.into_iter().find(|doc| doc.id == object_id))
    }

    fn titles_for_type(&self, space_id: &str, type_key: &str) -> Result<Vec<String>, VaultError> {
        let object_type = self.resolve_type_from_key(space_id, type_key);
        let mut docs =
            self.query_objects(space_id, Some(&object_type), &[], Some(&owner_query()))?;
        docs.sort_by(|left, right| {
            left.title()
                .cmp(right.title())
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(docs
            .into_iter()
            .map(|doc| doc.title().to_string())
            .collect())
    }

    fn wiki_branch_label(&self, space_id: &str, root_id: &str) -> Result<String, VaultError> {
        let nodes = self.wiki_tree(space_id)?;
        let root_title = nodes
            .iter()
            .find(|node| node.id == root_id)
            .map(|node| node.title.as_str())
            .unwrap_or("");
        let mut children = nodes
            .iter()
            .filter(|node| node.parent_id == root_id)
            .collect::<Vec<_>>();
        children.sort_by(|left, right| {
            left.order
                .cmp(&right.order)
                .then_with(|| left.id.cmp(&right.id))
        });
        if children.is_empty() {
            return Ok(format!("tree:{root_title}"));
        }
        let tails = children
            .iter()
            .map(|node| node.title.as_str())
            .collect::<Vec<_>>()
            .join("/");
        Ok(format!("tree:{root_title}/{tails}"))
    }

    fn conversation_docs(&self, space_id: &str) -> Result<Vec<ObjectDoc>, VaultError> {
        self.query_objects(
            space_id,
            Some(&custom_type(SPACE_CONVERSATION_TYPE)),
            &[],
            Some(&owner_query()),
        )
    }

    fn installed_bundle_ids(&self, space_id: &str) -> Result<Vec<String>, VaultError> {
        let markers = self.query_objects(
            space_id,
            Some(&custom_type(INSTALLED_BUNDLE_TYPE)),
            &[],
            Some(&owner_query()),
        )?;
        let mut ids = markers
            .into_iter()
            .map(|doc| prop_text(&doc, "bundle_id"))
            .filter(|id| !id.is_empty())
            .collect::<Vec<_>>();
        ids.sort();
        ids.dedup();
        Ok(ids)
    }

    fn install_bundle_type(&self, space_id: &str, ty: &BundleTypeSpec) -> Result<(), VaultError> {
        let object_type = custom_type(ty.key);
        let mut layout = self
            .indexer()
            .get_type_layout(space_id, &object_type)?
            .unwrap_or_else(|| ObjectTypeLayoutConfig::default_for(object_type.clone()));
        layout.object_type = object_type;
        layout.singular_name = ty.name.to_string();
        layout.plural_name = format!("{}s", ty.name);
        layout.icon_token = "extension".to_string();
        layout.category = ObjectTypeCategory::MyType;
        layout.layout = ObjectLayout::Basic;
        layout.header_position = HeaderPosition::Left;
        layout.properties_view = PropertiesViewMode::Line;
        layout.panel_properties = ty
            .properties
            .iter()
            .map(|(key, _format)| (*key).to_string())
            .collect();
        for (key, format) in ty.properties {
            if self.property_object_by_key(space_id, key)?.is_none() {
                let _ = self.create_property_object(space_id, key, key, property_format(format))?;
            }
            if self.indexer().schema_table_exists("space_properties")? {
                self.indexer()
                    .upsert_registered_property(&RegisteredProperty {
                        property_id: format!("{space_id}-prop-{key}"),
                        space_id: space_id.to_string(),
                        key: (*key).to_string(),
                        name: (*key).to_string(),
                        format: property_format(format),
                        icon_token: "settings".to_string(),
                        options: Vec::new(),
                        is_system: false,
                    })?;
            }
        }
        self.seed_type_object_for_layout(space_id, &layout)?;
        if self.indexer().schema_table_exists("type_layouts")? {
            self.indexer().upsert_type_layout(space_id, &layout)?;
        }
        Ok(())
    }

    fn stored_bundle_definition(
        &self,
        space_id: &str,
        bundle: &BundleSpec,
    ) -> Result<String, VaultError> {
        let registered = self.indexer().list_registered_properties(space_id)?;
        let mut type_parts = Vec::new();
        for ty in bundle.types {
            let object_type = custom_type(ty.key);
            let layout = self
                .indexer()
                .get_type_layout(space_id, &object_type)?
                .ok_or_else(|| VaultError::TypeNotFound {
                    space_id: space_id.to_string(),
                    type_key: ty.key.to_string(),
                })?;
            let props = layout
                .panel_properties
                .iter()
                .map(|key| {
                    let format = registered
                        .iter()
                        .find(|property| &property.key == key)
                        .map(|property| format_token(&property.format))
                        .unwrap_or("text");
                    format!("{key}:{format}")
                })
                .collect::<Vec<_>>()
                .join(",");
            type_parts.push(format!("{}:{props}", ty.key));
        }
        Ok(type_parts.join(";"))
    }
}
