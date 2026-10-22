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

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    // Core PKM & Productivity
    Person,
    Task,
    Note,
    Project,
    TimeBlock,
    MediaFile,
    // Financial & Freelance
    Transaction,
    Invoice,
    Receipt,
    // SubTerra & Community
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
    // Pack-injected custom type
    Custom(String),
}

impl ObjectType {
    pub fn canonical_name(&self) -> &str {
        match self {
            Self::Person => "person",
            Self::Task => "task",
            Self::Note => "note",
            Self::Project => "project",
            Self::TimeBlock => "time_block",
            Self::MediaFile => "media_file",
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
            Self::Custom(name) => name.as_str(),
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
    Relation(ObjectId),
    CidAttachment(Blake3Hash),
    MultiValueConflict(Vec<PropertyValue>),
}

impl PropertyValue {
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(v) | Self::Select(v) => Some(v.as_str()),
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

    pub fn is_conflict(&self) -> bool {
        matches!(self, Self::MultiValueConflict(_))
    }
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
        self.private_properties.values().any(PropertyValue::is_conflict)
            || self.public_properties.values().any(PropertyValue::is_conflict)
    }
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewLayoutMode {
    Kanban,
    Table,
    Timeline24h,
    DoubleEntryLedger,
    ReceiptInspector,
    InvoicePreview,
    RoadmapVoting,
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
    pub layout_mode: ViewLayoutMode,
    pub target_type: Option<ObjectType>,
    pub filters: Vec<FilterPredicate>,
    pub sorts: Vec<SortRule>,
    pub group_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InferenceRoutePreference {
    LocalOnly,
    CloudOnly,
    HybridLocalFirst,
    HybridCloudFirst,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentProperties {
    pub agent_id: ObjectId,
    pub name: String,
    pub system_prompt: String,
    pub routing_preference: InferenceRoutePreference,
    pub local_model_id: String,
    pub cloud_model_id: String,
    pub temperature: f32,
    pub mcp_tool_grants: Vec<String>,
    pub scoped_spaces: Vec<SpaceId>,
    pub active_thread_ids: Vec<ObjectId>,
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
    Relation(ObjectType),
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
