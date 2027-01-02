use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

pub type ObjectId = String;
pub type SpaceId = String;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Blake3Hash(pub String);

impl Blake3Hash {
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let hash = blake3::hash(bytes);
        Self(hash.to_hex().to_string())
    }

    pub fn from_hex(hex_str: impl Into<String>) -> Self {
        Self(hex_str.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn shard_prefix(&self) -> &str {
        if self.0.len() >= 2 {
            &self.0[0..2]
        } else {
            "00"
        }
    }
}

impl fmt::Display for Blake3Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Private,
    SharedSpace,
    Public,
}

/// Capability presented to [`crate::VaultManager::query_objects`].
///
/// - Local shell: [`QueryCapability::Owner`] (full Spaces + private fields).
/// - HTTP / MCP: claims from a **verified** UCAN ([`QueryCapability::Ucan`]).
/// - Missing capability (`None` at the call site): the query returns nothing.
///
/// Callers must not pass SQL. Dewey: `ENG.VLT.220.101.COR`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QueryCapability {
    /// Vault owner / in-process shell — unrestricted read of the local index.
    Owner,
    /// Scoped access derived from a verified UCAN token.
    Ucan {
        allowed_space_ids: Vec<SpaceId>,
        /// When false, `private_properties` are stripped from every returned doc.
        allow_private_fields: bool,
        /// When `Some`, only these object IDs may be returned (within allowed spaces).
        allowed_object_ids: Option<Vec<ObjectId>>,
    },
    /// A grantee in the access ledger (API key, plugin, AI provider, connector),
    /// resolved by [`crate::VaultManager::grantee_capability`] at call time. Object
    /// and type scope and exclusions are applied in the query (`ENG.VLT.420.401.COR`).
    Grantee {
        grantee_key: String,
        allowed_space_ids: Vec<SpaceId>,
        allow_private_fields: bool,
    },
}

impl QueryCapability {
    pub fn owner() -> Self {
        Self::Owner
    }

    pub fn allows_space(&self, space_id: &str) -> bool {
        match self {
            Self::Owner => true,
            Self::Ucan {
                allowed_space_ids, ..
            }
            | Self::Grantee {
                allowed_space_ids, ..
            } => allowed_space_ids.iter().any(|s| s == space_id),
        }
    }

    pub fn allow_private_fields(&self) -> bool {
        match self {
            Self::Owner => true,
            Self::Ucan {
                allow_private_fields,
                ..
            }
            | Self::Grantee {
                allow_private_fields,
                ..
            } => *allow_private_fields,
        }
    }

    pub fn allows_object(&self, object_id: &str) -> bool {
        match self {
            Self::Owner => true,
            Self::Ucan {
                allowed_object_ids, ..
            } => match allowed_object_ids {
                None => true,
                Some(ids) => ids.iter().any(|id| id == object_id),
            },
            // Checked against the ledger by the query and by `check_access`.
            Self::Grantee { .. } => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectTypeCategory {
    MyType,
    SystemType,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    // Core PKM & Productivity
    /// Any actor, a person or a bot (`ENG.VLT.310.109.COR`); the `kind` property
    /// says which. Older data and code called it `person`, `human` or `contact`.
    #[serde(alias = "person", alias = "human", alias = "contact")]
    Profile,
    Task,
    Note,
    Project,
    TimeBlock,
    MediaFile,
    // Anytype Custom "My Types" (Screenshot 03)
    Book,
    Organization,
    Document,
    Efforts,
    Errand,
    Expense,
    Goal,
    Items,
    Movie,
    Recipe,
    // Anytype "System Types" (Screenshot 03)
    Audio,
    Bookmark,
    Collection,
    File,
    Image,
    Page,
    Query,
    Video,
    // Financial & Freelance
    Transaction,
    Invoice,
    Receipt,
    // Community & events
    User,
    EventTicket,
    ShowLog,
    VotingTopic,
    // System Primitives
    Agent,
    View,
    Template,
    Connector,
    Pack,
    ShareGrant,
    /// Schema type object (`system/type`). Dewey: `ENG.VLT.330.201.COR`.
    TypeObject,
    /// Schema property object (`system/property`). Dewey: `ENG.VLT.330.202.COR`.
    PropertyObject,
    /// Select option object (`system/option`). Dewey: `ENG.VLT.330.203.COR`.
    OptionObject,
    /// Space member object (`system/member`). Dewey: `ENG.VLT.330.206.COR`.
    MemberObject,
    // Pack-injected or user-defined custom type
    Custom(String),
}

impl ObjectType {
    /// Type keys that mean Profile: its own and the older names for it.
    pub fn is_profile_key(key: &str) -> bool {
        matches!(key, "profile" | "person" | "human" | "contact")
    }

    /// A type key as it is written today.
    pub fn current_key(key: &str) -> &str {
        if Self::is_profile_key(key) {
            "profile"
        } else {
            key
        }
    }

    /// A custom type that only spells Profile another way is Profile.
    pub fn folded(self) -> Self {
        match self {
            Self::Custom(name) if Self::is_profile_key(&name) => Self::Profile,
            other => other,
        }
    }

    pub fn canonical_name(&self) -> &str {
        match self {
            Self::Profile => "profile",
            Self::Task => "task",
            Self::Note => "note",
            Self::Project => "project",
            Self::TimeBlock => "time_block",
            Self::MediaFile => "media_file",
            Self::Book => "book",
            Self::Organization => "organization",
            Self::Document => "document",
            Self::Efforts => "efforts",
            Self::Errand => "errand",
            Self::Expense => "expense",
            Self::Goal => "goal",
            Self::Items => "items",
            Self::Movie => "movie",
            Self::Recipe => "recipe",
            Self::Audio => "audio",
            Self::Bookmark => "bookmark",
            Self::Collection => "collection",
            Self::File => "file",
            Self::Image => "image",
            Self::Page => "page",
            Self::Query => "query",
            Self::Video => "video",
            Self::Transaction => "transaction",
            Self::Invoice => "invoice",
            Self::Receipt => "receipt",
            Self::User => "user",
            Self::EventTicket => "event_ticket",
            Self::ShowLog => "show_log",
            Self::VotingTopic => "voting_topic",
            Self::Agent => "system/agent",
            Self::View => "system/view",
            Self::Template => "system/template",
            Self::Connector => "system/connector",
            Self::Pack => "system/pack",
            Self::ShareGrant => "system/share_grant",
            Self::TypeObject => "system/type",
            Self::PropertyObject => "system/property",
            Self::OptionObject => "system/option",
            Self::MemberObject => "system/member",
            Self::Custom(name) => name.as_str(),
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Profile => "Profile",
            Self::Task => "Task",
            Self::Note => "Note",
            Self::Project => "Project",
            Self::TimeBlock => "TimeBlock",
            Self::MediaFile => "MediaFile",
            Self::Book => "Book",
            Self::Organization => "Organization",
            Self::Document => "Document",
            Self::Efforts => "Efforts",
            Self::Errand => "Errand",
            Self::Expense => "Expense",
            Self::Goal => "Goal",
            Self::Items => "Items",
            Self::Movie => "Movie",
            Self::Recipe => "Recipe",
            Self::Audio => "Audio",
            Self::Bookmark => "Bookmark",
            Self::Collection => "Collection",
            Self::File => "File",
            Self::Image => "Image",
            Self::Page => "Page",
            Self::Query => "Query",
            Self::Video => "Video",
            Self::Transaction => "Transaction",
            Self::Invoice => "Invoice",
            Self::Receipt => "Receipt",
            Self::User => "User",
            Self::EventTicket => "EventTicket",
            Self::ShowLog => "ShowLog",
            Self::VotingTopic => "VotingTopic",
            Self::Agent => "Agent",
            Self::View => "View",
            Self::Template => "Template",
            Self::Connector => "Connector",
            Self::Pack => "Pack",
            Self::ShareGrant => "ShareGrant",
            Self::TypeObject => "Type",
            Self::PropertyObject => "Property",
            Self::OptionObject => "Option",
            Self::MemberObject => "Member",
            Self::Custom(name) => name.as_str(),
        }
    }

    pub fn plural_name(&self) -> String {
        match self {
            Self::Organization => "Organizations".to_string(),
            Self::Efforts => "Efforts".to_string(),
            Self::Items => "Items".to_string(),
            Self::Query => "Queries".to_string(),
            other => format!("{}s", other.display_name()),
        }
    }

    /// Whether a built-in property's "Applies to" column in `properties.md` covers this type.
    /// Unknown keys (custom / pack / type-layout extras) apply so callers can still seed them.
    pub fn property_applies(&self, key: &str) -> bool {
        match key {
            "status" | "priority" => !matches!(self, Self::Note | Self::Page),
            "done" | "due_date" | "assignee" => matches!(self, Self::Task),
            "tag" => matches!(self, Self::Note | Self::Task | Self::Project),
            "linked_projects" => matches!(self, Self::Task | Self::Note),
            "email" | "phone" => matches!(self, Self::Profile),
            "source" => matches!(self, Self::Bookmark),
            "routing_preference" | "temperature" | "system_prompt" => {
                matches!(self, Self::Agent)
            }
            _ => true,
        }
    }

    /// Inverse of [`Self::canonical_name`] for built-in kinds (not `custom/…` wire keys).
    pub fn from_canonical_name(key: &str) -> Option<Self> {
        Some(match key {
            "profile" | "person" | "human" | "contact" => Self::Profile,
            "task" => Self::Task,
            "note" => Self::Note,
            "project" => Self::Project,
            "time_block" => Self::TimeBlock,
            "media_file" => Self::MediaFile,
            "book" => Self::Book,
            "organization" | "company" => Self::Organization,
            "document" => Self::Document,
            "efforts" => Self::Efforts,
            "errand" => Self::Errand,
            "expense" => Self::Expense,
            "goal" => Self::Goal,
            "items" => Self::Items,
            "movie" => Self::Movie,
            "recipe" => Self::Recipe,
            "audio" => Self::Audio,
            "bookmark" => Self::Bookmark,
            "collection" => Self::Collection,
            "file" => Self::File,
            "image" => Self::Image,
            "page" => Self::Page,
            "query" => Self::Query,
            "video" => Self::Video,
            "transaction" => Self::Transaction,
            "invoice" => Self::Invoice,
            "receipt" => Self::Receipt,
            "user" => Self::User,
            "event_ticket" => Self::EventTicket,
            "show_log" => Self::ShowLog,
            "voting_topic" => Self::VotingTopic,
            "system/agent" | "agent" => Self::Agent,
            "system/view" | "view" => Self::View,
            "system/template" | "template" => Self::Template,
            "system/connector" | "connector" => Self::Connector,
            "system/pack" | "pack" => Self::Pack,
            "system/share_grant" | "share_grant" => Self::ShareGrant,
            "system/type" => Self::TypeObject,
            "system/property" => Self::PropertyObject,
            "system/option" => Self::OptionObject,
            "system/member" => Self::MemberObject,
            _ => return None,
        })
    }

    pub fn category(&self) -> ObjectTypeCategory {
        match self {
            Self::Audio
            | Self::Bookmark
            | Self::Collection
            | Self::File
            | Self::Image
            | Self::Page
            | Self::Query
            | Self::Video
            | Self::Agent
            | Self::View
            | Self::Template
            | Self::Connector
            | Self::Pack
            | Self::ShareGrant
            | Self::TypeObject
            | Self::PropertyObject
            | Self::OptionObject
            | Self::MemberObject => ObjectTypeCategory::SystemType,
            _ => ObjectTypeCategory::MyType,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum PropertyValue {
    Text(String),
    Number(f64),
    Boolean(bool),
    DateTime(i64),
    Select(String),
    MultiSelect(Vec<String>),
    /// One linked object (an object property). Stored as `"object"`; vaults
    /// written before relations were renamed to properties stored `"relation"`.
    #[serde(alias = "relation")]
    Object(ObjectId),
    CidAttachment(Blake3Hash),
    MultiValueConflict(Vec<PropertyValue>),
    /// Ordered object ids (replaces single [`Self::Object`] for object-format values).
    Objects(Vec<ObjectId>),
    Url(String),
    Email(String),
    Phone(String),
    /// Ordered file object ids.
    Files(Vec<ObjectId>),
}

impl PropertyValue {
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(v)
            | Self::Select(v)
            | Self::Url(v)
            | Self::Email(v)
            | Self::Phone(v)
            | Self::Object(v) => Some(v.as_str()),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Boolean(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_datetime(&self) -> Option<i64> {
        match self {
            Self::DateTime(ts) => Some(*ts),
            _ => None,
        }
    }

    pub fn as_object_ids(&self) -> Option<&[ObjectId]> {
        match self {
            Self::Objects(ids) | Self::Files(ids) => Some(ids.as_slice()),
            Self::Object(_) => None,
            _ => None,
        }
    }

    /// Read compatibility: a lone [`Self::Object`] is an objects list of one.
    pub fn as_objects_list(&self) -> Vec<ObjectId> {
        match self {
            Self::Objects(ids) | Self::Files(ids) => ids.clone(),
            Self::Object(id) => vec![id.clone()],
            Self::MultiSelect(ids) => ids.clone(),
            _ => Vec::new(),
        }
    }

    pub fn is_conflict(&self) -> bool {
        matches!(self, Self::MultiValueConflict(_))
    }
}

/// Aggregate usage for a property object (`ENG.VLT.330.202.COR`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PropertyUsage {
    pub type_ids: Vec<ObjectId>,
    pub object_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectDoc {
    pub id: ObjectId,
    pub space_id: SpaceId,
    pub object_type: ObjectType,
    pub visibility: Visibility,
    pub private_properties: BTreeMap<String, PropertyValue>,
    pub public_properties: BTreeMap<String, PropertyValue>,
    pub author_pubkey: String,
    pub signature: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub automerge_bytes: Vec<u8>,
}

impl ObjectDoc {
    pub fn new(
        id: impl Into<ObjectId>,
        space_id: impl Into<SpaceId>,
        object_type: ObjectType,
        visibility: Visibility,
    ) -> Self {
        let now = chrono::Utc::now().timestamp_millis();
        Self {
            id: id.into(),
            space_id: space_id.into(),
            object_type,
            visibility,
            private_properties: BTreeMap::new(),
            public_properties: BTreeMap::new(),
            author_pubkey: String::new(),
            signature: String::new(),
            created_at: now,
            updated_at: now,
            automerge_bytes: Vec::new(),
        }
    }

    /// Raw stored Name / title. Empty when the user has not typed one.
    pub fn stored_title(&self) -> &str {
        self.public_properties
            .get("title")
            .or_else(|| self.public_properties.get("name"))
            .or_else(|| self.public_properties.get("full_name"))
            .and_then(PropertyValue::as_text)
            .unwrap_or("")
    }

    pub fn title(&self) -> &str {
        let stored = self.stored_title();
        if stored.is_empty() {
            "Untitled"
        } else {
            stored
        }
    }

    /// Returns a projected copy suitable for sharing into a target space,
    /// stripping all `private_properties` and keeping only authorized `public_properties`.
    pub fn redact_for_shared_space(&self, allowed_keys: Option<&[String]>) -> Self {
        let filtered_public = match allowed_keys {
            Some(keys) => self
                .public_properties
                .iter()
                .filter(|(k, _)| keys.contains(k))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            None => self.public_properties.clone(),
        };

        Self {
            id: self.id.clone(),
            space_id: self.space_id.clone(),
            object_type: self.object_type.clone(),
            visibility: Visibility::SharedSpace,
            private_properties: BTreeMap::new(),
            public_properties: filtered_public,
            author_pubkey: self.author_pubkey.clone(),
            signature: self.signature.clone(),
            created_at: self.created_at,
            updated_at: self.updated_at,
            automerge_bytes: self.automerge_bytes.clone(),
        }
    }

    pub fn has_conflicts(&self) -> bool {
        self.private_properties
            .values()
            .any(PropertyValue::is_conflict)
            || self
                .public_properties
                .values()
                .any(PropertyValue::is_conflict)
    }
}

/// A third-party public community hub the vault has joined.
/// The product does not seed hubs; rows appear only after an explicit join.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinedCommunityHub {
    pub hub_id: String,
    pub display_name: String,
    pub relay_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceConfig {
    pub space_id: SpaceId,
    pub name: String,
    pub visibility: Visibility,
    pub owner_pubkey: String,
    pub ucan_root_cid: String,
    pub relay_url: Option<String>,
    pub installed_packs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareGrant {
    pub grant_id: String,
    pub object_id: ObjectId,
    pub source_space: SpaceId,
    pub target_space: SpaceId,
    pub shared_properties: Vec<String>,
    pub ucan_token_cid: String,
    pub revoked: bool,
    pub created_at: i64,
    pub revoked_at: Option<i64>,
}

/// Pre-sprint-39 saved views. New code uses [`crate::model::view::ViewLayout`].
/// Removed when #212 and #213 step 8 move the remaining callers onto plugin panels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LegacyViewMode {
    Kanban,
    Table,
    Timeline24h,
    Gallery,
    DoubleEntryLedger,
    ReceiptInspector,
    InvoicePreview,
    RoadmapVoting,
}

impl LegacyViewMode {
    pub fn as_slug(&self) -> &'static str {
        match self {
            Self::Kanban => "kanban",
            Self::Table => "table",
            Self::Timeline24h => "timeline24h",
            Self::Gallery => "gallery",
            Self::DoubleEntryLedger => "double_entry_ledger",
            Self::ReceiptInspector => "receipt_inspector",
            Self::InvoicePreview => "invoice_preview",
            Self::RoadmapVoting => "roadmap_voting",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "kanban" => Some(Self::Kanban),
            "table" => Some(Self::Table),
            "timeline" | "timeline24h" => Some(Self::Timeline24h),
            "gallery" => Some(Self::Gallery),
            "double_entry_ledger" => Some(Self::DoubleEntryLedger),
            "receipt_inspector" => Some(Self::ReceiptInspector),
            "invoice_preview" => Some(Self::InvoicePreview),
            "roadmap_voting" => Some(Self::RoadmapVoting),
            _ => None,
        }
    }

    /// Maps the query-view tab id onto a saved layout.
    pub fn from_query_tab(tab: &str) -> Self {
        match tab {
            "kanban" => Self::Kanban,
            "timeline" => Self::Timeline24h,
            "gallery" => Self::Gallery,
            _ => Self::Table,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Eq,
    NotEq,
    Contains,
    Gt,
    Lt,
    Gte,
    Lte,
    /// Membership: an Objects/MultiSelect property contains any of the given ids.
    In,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FilterPredicate {
    pub property_key: String,
    pub operator: FilterOperator,
    pub value: PropertyValue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortRule {
    pub property_key: String,
    pub order: SortOrder,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewProperties {
    pub view_id: ObjectId,
    pub name: String,
    pub space_id: SpaceId,
    pub layout_mode: LegacyViewMode,
    pub target_type: Option<ObjectType>,
    pub filters: Vec<FilterPredicate>,
    pub sorts: Vec<SortRule>,
    pub group_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertyKind {
    Text,
    Number,
    Boolean,
    DateTime,
    Select(Vec<String>),
    MultiSelect(Vec<String>),
    /// Links to objects of one type. Older saved definitions say `"relation"`.
    #[serde(alias = "relation")]
    Object(ObjectType),
    CidAttachment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyDefinition {
    pub key: String,
    pub kind: PropertyKind,
    pub required: bool,
    pub default_private: bool,
    pub description: String,
}

// ============================================================================
// Anytype 1:1 Content Model, Channel Preferences, & Property Registry Types
// ============================================================================

/// Anytype Sidebar View mode (`Bentos` vs `Compact Links` from Screenshot 01 & 02).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidebarViewMode {
    #[serde(alias = "widgets")]
    Bentos,
    CompactLinks,
}

impl SidebarViewMode {
    pub fn as_token(&self) -> &'static str {
        match self {
            Self::Bentos => "bentos",
            Self::CompactLinks => "compact_links",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            // "widgets" is the name saved before bentos were renamed.
            "bentos" | "widgets" => Some(Self::Bentos),
            "compact_links" => Some(Self::CompactLinks),
            _ => None,
        }
    }
}

/// How an object opens when you view it. UI label: Layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectLayout {
    #[serde(alias = "note")]
    Basic,
    Profile,
    #[serde(rename = "action", alias = "task", alias = "todo")]
    Task,
    Bookmark,
    Set,
    Collection,
}

impl ObjectLayout {
    /// Parses a stored type slug or legacy per-object chrome word.
    pub fn parse(raw: &str) -> Option<Self> {
        let slug = raw.trim().to_ascii_lowercase();
        Some(match slug.as_str() {
            "document" | "note" | "media" => Self::Basic,
            "task" | "todo" | "action" => Self::Task,
            "query" => Self::Set,
            "profile" => Self::Profile,
            "bookmark" => Self::Bookmark,
            "collection" => Self::Collection,
            "basic" => Self::Basic,
            "set" => Self::Set,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Basic => "basic",
            Self::Profile => "profile",
            Self::Task => "action",
            Self::Bookmark => "bookmark",
            Self::Set => "set",
            Self::Collection => "collection",
        }
    }
}

/// Where an object's header (title and header properties) sits: left, center or right.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeaderPosition {
    Center,
    Left,
    Right,
}

impl HeaderPosition {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "left" => Some(Self::Left),
            "center" => Some(Self::Center),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

/// How header properties are drawn: `Line` (one horizontal row, the default) or `List`
/// (a grid of two or more columns). `Collapsible` and `Hidden` are older values kept so
/// stored configs still read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertiesViewMode {
    Line,
    List,
    Collapsible,
    Hidden,
}

impl PropertiesViewMode {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::List => "list",
            Self::Collapsible => "collapsible",
            Self::Hidden => "hidden",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug {
            "line" => Some(Self::Line),
            "list" => Some(Self::List),
            "collapsible" => Some(Self::Collapsible),
            "hidden" => Some(Self::Hidden),
            _ => None,
        }
    }
}

/// Anytype 1:1 Property Format (`Text`, `Number`, `Select`, `MultiSelect`, `Date`, `FilesMedia`, `Checkbox`, `Url`, `Email`, `Phone`, `Objects`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertyFormat {
    Text,
    Number,
    Select,
    MultiSelect,
    Date,
    FilesMedia,
    Checkbox,
    Url,
    Email,
    Phone,
    Objects,
    /// Sprint 22 text body. Sprint 16 keeps the first `Text` format.
    ShortText,
    LongText,
    Markdown,
}

/// Colored tag/option pill for `Select` and `MultiSelect` properties (e.g. `Errand` Green, `Computer` Purple, `Home` Blue, `Phone` Red).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOptionPill {
    pub option_id: String,
    pub name: String,
    pub color_token: String,
}

/// First-class Space-wide Property definition in Anytype's Content Model (`Properties` manager in Screenshot 04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredProperty {
    pub property_id: String,
    pub space_id: SpaceId,
    pub key: String,
    pub name: String,
    pub format: PropertyFormat,
    pub icon_token: String,
    pub options: Vec<SelectOptionPill>,
    pub is_system: bool,
}

/// Cross-object usage row for a Property (`Objects N` table in Screenshot 04 showing `Name`, `Object Type`, `Created`, `Value`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyUsageRow {
    pub object_id: ObjectId,
    pub object_name: String,
    pub object_type: ObjectType,
    pub created_at: i64,
    pub value: Option<PropertyValue>,
    pub resolved_pills: Vec<SelectOptionPill>,
    pub is_completed: bool,
}

/// Where a property sits on a type (type editor sections).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertySection {
    Header,
    Panel,
    Hidden,
}

/// Right-hand Object Type Editor configuration (Screenshot 03 `Editing type` panel).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectTypeLayoutConfig {
    pub object_type: ObjectType,
    pub singular_name: String,
    pub plural_name: String,
    pub icon_token: String,
    pub category: ObjectTypeCategory,
    #[serde(rename = "layout_type")]
    pub layout: ObjectLayout,
    pub header_position: HeaderPosition,
    pub properties_view: PropertiesViewMode,
    pub full_width: bool,
    pub template_ids: Vec<ObjectId>,
    pub header_properties: Vec<String>,
    pub panel_properties: Vec<String>,
    pub hidden_properties: Vec<String>,
}

impl ObjectTypeLayoutConfig {
    pub fn default_for(object_type: ObjectType) -> Self {
        let singular_name = object_type.display_name().to_string();
        let plural_name = object_type.plural_name();
        let category = object_type.category();
        let layout = match object_type {
            ObjectType::Task | ObjectType::Errand => ObjectLayout::Task,
            ObjectType::Profile | ObjectType::Organization | ObjectType::User => {
                ObjectLayout::Profile
            }
            ObjectType::Bookmark => ObjectLayout::Bookmark,
            ObjectType::Query | ObjectType::View => ObjectLayout::Set,
            ObjectType::Collection => ObjectLayout::Collection,
            _ => ObjectLayout::Basic,
        };

        Self {
            object_type,
            singular_name,
            plural_name,
            icon_token: "icon-object-default".to_string(),
            category,
            layout,
            header_position: HeaderPosition::Center,
            properties_view: PropertiesViewMode::Line,
            full_width: false,
            template_ids: Vec::new(),
            header_properties: vec![
                "Object type".to_string(),
                "Up".to_string(),
                "X".to_string(),
                "Tag".to_string(),
                "Status".to_string(),
            ],
            panel_properties: vec![
                "Author".to_string(),
                "Created Date".to_string(),
                "Audio genre".to_string(),
                "URL".to_string(),
                "Last modified by".to_string(),
                "Last modified date".to_string(),
                "Last opened date".to_string(),
                "Created by".to_string(),
                "Creation date".to_string(),
                "Owner".to_string(),
            ],
            hidden_properties: vec!["Links".to_string(), "Backlinks".to_string()],
        }
    }
}

/// Channel / Space Settings & Preferences (Screenshot 01 `Powerline` General Settings).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPreferences {
    pub space_id: SpaceId,
    pub space_name: String,
    pub space_subtitle: String,
    pub icon_token: String,
    pub banner_cid: Option<Blake3Hash>,
    pub homepage_object_id: ObjectId,
    pub homepage_object_title: String,
    pub sidebar_view_mode: SidebarViewMode,
    /// Collapsible bento-rail sections (`favorites`, `types`, …), in display order.
    #[serde(default)]
    pub sidebar_section_order: Vec<String>,
    /// Section ids hidden from the left side rail until restored in Edit bentos.
    #[serde(default)]
    pub sidebar_section_hidden: Vec<String>,
    pub default_object_type: ObjectType,
    pub notifications_enabled: bool,
    pub remote_storage_relay: Option<String>,
}

/// Soft-deleted object entry in the Space `Bin` (`Preferences -> Bin`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BinEntry {
    pub object_id: ObjectId,
    pub space_id: SpaceId,
    pub object_title: String,
    pub object_type: ObjectType,
    pub deleted_at: i64,
    pub deleted_by: String,
}

/// Audit log record in `Removal History` (`Preferences -> Removal History`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovalHistoryEntry {
    pub removal_id: String,
    pub object_id: ObjectId,
    pub space_id: SpaceId,
    pub object_title: String,
    pub object_type: ObjectType,
    pub removed_at: i64,
    pub removed_by: String,
    pub permanent: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeSchema {
    pub object_type: ObjectType,
    pub display_name: String,
    pub description: String,
    pub properties: Vec<PropertyDefinition>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateSchema {
    pub template_id: ObjectId,
    pub name: String,
    pub target_type: ObjectType,
    pub default_public_properties: BTreeMap<String, PropertyValue>,
    pub default_private_properties: BTreeMap<String, PropertyValue>,
    pub initial_markdown_blocks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionCapabilityManifest {
    pub extension_id: String,
    pub name: String,
    pub version: String,
    pub is_connector: bool,
    pub wasm_cid: Option<Blake3Hash>,
    pub allowed_read_types: Vec<ObjectType>,
    pub allowed_emit_types: Vec<ObjectType>,
    pub allowed_domains: Vec<String>,
    pub required_ucan_capabilities: Vec<String>,
}

/// UCAN ability granted to a Space member. Invite and leave use this, not an ACL role.
/// `Root` is the Space root (`space/admin`); handing it is Sprint 31, not an ACL role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UcanMemberCapability {
    Read,
    Write,
    Share,
    /// Space root capability (`space/admin`). Holder can hand this root to another member.
    Root,
}

impl UcanMemberCapability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Share => "share",
            Self::Root => "root",
        }
    }

    pub fn ability(self) -> &'static str {
        match self {
            Self::Read => "space/read",
            Self::Write => "space/write",
            Self::Share => "space/share",
            Self::Root => "space/admin",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "read" => Some(Self::Read),
            "write" => Some(Self::Write),
            "share" => Some(Self::Share),
            "root" | "admin" => Some(Self::Root),
            _ => None,
        }
    }

    pub fn is_space_root(self) -> bool {
        matches!(self, Self::Root)
    }
}

/// A Space member held by a UCAN capability. `left_at` is set when they leave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceMember {
    pub member_id: String,
    pub space_id: SpaceId,
    pub display_name: String,
    pub audience_pubkey: String,
    pub capability: UcanMemberCapability,
    pub ucan_cid: String,
    pub ucan_token_json: String,
    pub left_at: Option<i64>,
}

impl SpaceMember {
    pub fn is_active(&self) -> bool {
        self.left_at.is_none() && !self.ucan_token_json.contains("\"revoked\":true")
    }
}

/// Local API key scope: read, or read and write, for the listed Spaces only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalApiKeyAccess {
    Read,
    ReadWrite,
}

impl LocalApiKeyAccess {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ReadWrite => "read-write",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "read" => Some(Self::Read),
            "read-write" | "read_write" => Some(Self::ReadWrite),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalApiKey {
    pub key_id: String,
    pub token: String,
    pub space_ids: Vec<SpaceId>,
    pub access: LocalApiKeyAccess,
    pub created_at: i64,
    /// Agent or tool name given at pairing (for example "Luna"). Shown in Settings > API keys.
    #[serde(default)]
    pub label: Option<String>,
    /// Where the client runs. `None` on keys made before the Agent Hub gate.
    #[serde(default)]
    pub tier: Option<AiTier>,
    /// Named scopes granted to this key. `None` on legacy keys: scopes follow `access`.
    #[serde(default)]
    pub scopes: Option<Vec<String>>,
    /// Object types this key may create or change. Empty means every type.
    #[serde(default)]
    pub allowed_types: Vec<String>,
}

/// One call made with a local API key (MCP tool or HTTP route).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalApiAuditEntry {
    pub at: i64,
    pub key_id: String,
    pub label: Option<String>,
    /// Tool or route name, for example `create_task`.
    pub action: String,
    /// Object or Space the call targeted, when there is one.
    pub target: Option<String>,
    /// `ok`, `denied`, `error` or `rate-limited`.
    pub outcome: String,
}

/// Agent Hub gate tiers (Powerline, Dec 11).
/// * `Local`: same machine; may be granted private properties.
/// * `PrivateRemote`: the owner's own gates (Hermes or Ollama on their tailnet);
///   private properties only when granted per key.
/// * `PublicRemote`: cloud AIs and hosted servers (Claude, Cursor, Grok, …);
///   never sees private properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AiTier {
    Local,
    PrivateRemote,
    PublicRemote,
}

impl AiTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::PrivateRemote => "private-remote",
            Self::PublicRemote => "public-remote",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "local" => Some(Self::Local),
            "private-remote" | "private_remote" => Some(Self::PrivateRemote),
            "public-remote" | "public_remote" | "cloud" => Some(Self::PublicRemote),
            _ => None,
        }
    }

    /// Words shown in Settings.
    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::PrivateRemote => "Private remote",
            Self::PublicRemote => "Public remote",
        }
    }

    pub fn may_read_private(self) -> bool {
        !matches!(self, Self::PublicRemote)
    }
}

/// Read objects, Spaces, types, properties and views.
pub const SCOPE_OBJECTS_READ: &str = "objects:read";
/// Create objects, change properties, link objects, append to notes.
pub const SCOPE_OBJECTS_WRITE: &str = "objects:write";
/// Create and complete tasks.
pub const SCOPE_TASKS_WRITE: &str = "tasks:write";
/// See private properties. Never granted to a public remote client.
pub const SCOPE_PRIVATE_READ: &str = "private:read";
/// Every scope a key can hold, in the order Settings lists them.
pub const LOCAL_API_SCOPES: &[&str] = &[
    SCOPE_OBJECTS_READ,
    SCOPE_OBJECTS_WRITE,
    SCOPE_TASKS_WRITE,
    SCOPE_PRIVATE_READ,
];

/// What a new key is granted. Defaults are the strictest: public remote, read only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalApiKeyGrant {
    pub label: Option<String>,
    pub tier: AiTier,
    pub scopes: Vec<String>,
    pub allowed_types: Vec<String>,
}

impl Default for LocalApiKeyGrant {
    fn default() -> Self {
        Self {
            label: None,
            tier: AiTier::PublicRemote,
            scopes: vec![SCOPE_OBJECTS_READ.to_string()],
            allowed_types: Vec::new(),
        }
    }
}

impl LocalApiKey {
    /// Stored token form: `ph:<prefix>:<blake3_hex>`. Raw secrets are never persisted.
    pub const HASH_PREFIX: &'static str = "ph:";

    /// Hash a raw bearer token for at-rest storage.
    pub fn hash_raw_token(raw: &str) -> String {
        let digest = blake3::hash(raw.as_bytes());
        let prefix = display_prefix_for_raw(raw);
        format!("{}{}:{}", Self::HASH_PREFIX, prefix, digest.to_hex())
    }

    /// Display prefix stored beside the hash (never the full secret).
    pub fn display_prefix(&self) -> String {
        parse_stored_token(&self.token)
            .map(|(prefix, _)| prefix)
            .unwrap_or_else(|| display_prefix_for_raw(&self.token))
    }

    /// Blake3 hex digest when the row is stored hashed.
    pub fn stored_hash(&self) -> Option<String> {
        parse_stored_token(&self.token).map(|(_, hash)| hash)
    }

    /// True when `token` is the hashed at-rest form.
    pub fn is_hashed_at_rest(&self) -> bool {
        self.token.starts_with(Self::HASH_PREFIX)
    }

    /// Grantee key of this API key in the access ledger.
    pub fn grantee_key(&self) -> String {
        format!("key:{}", self.key_id)
    }

    /// Query capability derived from this key's space and access scopes (no
    /// ledger). Local API routes use `VaultManager::grantee_capability` instead.
    pub fn query_capability(&self) -> QueryCapability {
        QueryCapability::Ucan {
            allowed_space_ids: self.space_ids.clone(),
            allow_private_fields: self.has_scope(SCOPE_PRIVATE_READ),
            allowed_object_ids: None,
        }
    }

    /// Scopes in force. Write scopes need read-write access; private needs a tier
    /// that may read private properties. Legacy keys (no scopes) follow `access`.
    pub fn effective_scopes(&self) -> Vec<String> {
        let granted: Vec<String> = match &self.scopes {
            Some(list) => list.clone(),
            None => match self.access {
                LocalApiKeyAccess::Read => vec![SCOPE_OBJECTS_READ.to_string()],
                LocalApiKeyAccess::ReadWrite => {
                    LOCAL_API_SCOPES.iter().map(|s| s.to_string()).collect()
                }
            },
        };
        LOCAL_API_SCOPES
            .iter()
            .filter(|scope| granted.iter().any(|g| g == *scope))
            .filter(|scope| {
                let write = **scope == SCOPE_OBJECTS_WRITE || **scope == SCOPE_TASKS_WRITE;
                !write || matches!(self.access, LocalApiKeyAccess::ReadWrite)
            })
            .filter(|scope| {
                // A key with no tier (made before tiers) counts as public remote.
                **scope != SCOPE_PRIVATE_READ || self.tier.is_some_and(AiTier::may_read_private)
            })
            .map(|s| s.to_string())
            .collect()
    }

    pub fn has_scope(&self, scope: &str) -> bool {
        self.effective_scopes().iter().any(|s| s == scope)
    }

    /// True when the key may create or change objects of this type.
    pub fn allows_type(&self, canonical_type: &str) -> bool {
        self.allowed_types.is_empty() || self.allowed_types.iter().any(|t| t == canonical_type)
    }

    /// `write` is false for a read, true for a mutation. Other Spaces are denied.
    pub fn allows(&self, space_id: &str, write: bool) -> bool {
        if !self.space_ids.iter().any(|id| id == space_id) {
            return false;
        }
        if write {
            self.has_scope(SCOPE_OBJECTS_WRITE) || self.has_scope(SCOPE_TASKS_WRITE)
        } else {
            self.has_scope(SCOPE_OBJECTS_READ)
        }
    }
}

fn display_prefix_for_raw(raw: &str) -> String {
    let body = raw.strip_prefix("ck_").unwrap_or(raw);
    body.chars().take(8).collect()
}

fn parse_stored_token(token: &str) -> Option<(String, String)> {
    let rest = token.strip_prefix(LocalApiKey::HASH_PREFIX)?;
    let (prefix, hash) = rest.split_once(':')?;
    if prefix.is_empty() || hash.is_empty() {
        return None;
    }
    Some((prefix.to_string(), hash.to_string()))
}

/// One readable revision of an object. Restoring an older row keeps later rows
/// so the history panel can move forward again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectChangeRevision {
    pub revision_id: String,
    pub object_id: ObjectId,
    pub space_id: SpaceId,
    pub index: i64,
    pub summary: String,
    pub snapshot_json: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PackManifest {
    pub pack_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub cid: Blake3Hash,
    pub author_pubkey: String,
    pub signature: String,
    pub types: Vec<TypeSchema>,
    pub views: Vec<ViewProperties>,
    pub templates: Vec<TemplateSchema>,
    pub tools: Vec<ExtensionCapabilityManifest>,
    pub connectors: Vec<ExtensionCapabilityManifest>,
}

/// Bookkeeping keys for type templates and the hidden template collection.
pub const TEMPLATE_VERSION_KEY: &str = "template_version";
pub const SOURCE_TEMPLATE_ID_KEY: &str = "source_template_id";
pub const SOURCE_TEMPLATE_VERSION_KEY: &str = "source_template_version";
pub const SYSTEM_ROLE_KEY: &str = "system_role";
pub const TEMPLATE_COLLECTION_ROLE: &str = "template_collection";

/// How a stored value is drawn. The storage format stays on [`PropertyFormat`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayFormat {
    Currency,
    Percent,
    Rating,
    Duration,
    DateRange,
    MapPoint,
}

/// Who can read a property. Fixed when the property is created.
/// Dewey: `ENG.VLT.230.205.COR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PropertyScope {
    /// Everyone in the Space.
    #[default]
    Space,
    /// The owner's devices. Other members do not see the value.
    OwnerDevices,
    /// This device only. The value is not copied to the owner's other devices.
    ThisDevice,
}

impl PropertyScope {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Space => "space",
            Self::OwnerDevices => "owner_devices",
            Self::ThisDevice => "this_device",
        }
    }
}

/// One Space-wide property definition shared by many types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyLibraryRecord {
    pub property_id: String,
    pub space_id: SpaceId,
    pub key: String,
    pub name: String,
    pub format: PropertyFormat,
    pub icon_token: String,
    pub options: Vec<SelectOptionPill>,
    pub date_includes_time: bool,
    /// Types an object property may link to. Older records say `relation_type_keys`.
    #[serde(alias = "relation_type_keys")]
    pub allowed_type_keys: Vec<String>,
    pub display_format: Option<DisplayFormat>,
    pub used_by_types: Vec<String>,
    pub hidden: bool,
    /// Fixed at creation. Missing rows from older vaults are Space-wide.
    #[serde(default)]
    pub scope: PropertyScope,
    /// When set, search skips this property's values. Dewey: `ENG.VLT.230.208.COR`.
    #[serde(default)]
    pub search_excluded: bool,
}

/// Input for creating a library property. Format is fixed after the first save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryPropertyDraft {
    pub name: String,
    pub format: PropertyFormat,
    pub options: Vec<SelectOptionPill>,
    pub date_includes_time: bool,
    pub allowed_type_keys: Vec<String>,
    pub display_format: Option<DisplayFormat>,
    pub type_keys: Vec<String>,
}

/// Property values a collection adds for one filed object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionFiling {
    pub space_id: SpaceId,
    pub collection_id: ObjectId,
    pub object_id: ObjectId,
    pub values: BTreeMap<String, PropertyValue>,
}

/// Installed or hidden type row for the type library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeLibraryRecord {
    pub space_id: SpaceId,
    pub type_key: String,
    pub singular_name: String,
    pub hidden: bool,
    pub default_template_id: Option<ObjectId>,
}

/// Read-only source template stamp on an object created from a type template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateStamp {
    pub template_id: ObjectId,
    pub template_title: String,
    pub stamped_version: u64,
    pub current_version: u64,
}

impl TemplateStamp {
    pub fn version_is_newer(&self) -> bool {
        self.current_version > self.stamped_version
    }
}
