use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use db_core::{
    ChannelPreferences, ExtensionCapabilityManifest, HeaderPosition, LegacyViewMode, ManagedDoc,
    ObjectId, ObjectLayout, ObjectType, ObjectTypeCategory, ObjectTypeLayoutConfig,
    PropertiesViewMode, PropertyFormat, PropertyValue, RegisteredProperty, SelectOptionPill,
    SidebarViewMode, SpaceConfig, SpaceId, SqliteIndexer, Visibility,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;

pub const DEFAULT_ANYTYPE_LOCAL_BASE_URL: &str = "http://127.0.0.1:31009/v1";
pub const ANYTYPE_API_VERSION_HEADER: &str = "2025-05-20";

#[derive(Debug, Error)]
pub enum AnytypeConnectorError {
    #[error("I/O or local socket error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid Anytype local API URL: {0}")]
    InvalidUrl(String),
    #[error("HTTP error {status}: {body}")]
    HttpStatus { status: u16, body: String },
    #[error("missing API key; complete 4-digit app key challenge first")]
    MissingApiKey,
    #[error("Central db-core indexer error: {0}")]
    Indexer(#[from] db_core::IndexerError),
    #[error("Central db-core CRDT error: {0}")]
    Crdt(#[from] db_core::CrdtError),
}

// ============================================================================
// 1. Anytype Local REST API Wire Payloads (`/v1/*`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeAuthChallengeRequest {
    pub app_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeAuthChallengeResponse {
    pub challenge_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeCreateApiKeyRequest {
    pub challenge_id: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeCreateApiKeyResponse {
    pub api_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeSpaceDto {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub icon: String,
    pub is_pinned: bool,
    pub homepage_object_id: String,
    pub sidebar_view_mode: SidebarViewMode,
    pub default_object_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeTypeDto {
    pub id: String,
    pub key: String,
    pub name: String,
    pub plural_name: String,
    pub icon: String,
    pub is_system: bool,
    pub layout: ObjectLayout,
    pub header_position: HeaderPosition,
    pub properties_view: PropertiesViewMode,
    pub full_width: bool,
    pub header_properties: Vec<String>,
    pub panel_properties: Vec<String>,
    pub hidden_properties: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypePropertyDto {
    pub id: String,
    pub key: String,
    pub name: String,
    pub format: PropertyFormat,
    pub icon: String,
    pub options: Vec<SelectOptionPill>,
    pub is_system: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnytypeObjectDto {
    pub id: String,
    pub space_id: String,
    pub name: String,
    pub type_key: String,
    pub layout: ObjectLayout,
    pub created_at: i64,
    pub updated_at: i64,
    pub properties: HashMap<String, PropertyValue>,
    pub markdown_body: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnytypeListViewDto {
    pub id: String,
    pub name: String,
    pub layout_mode: LegacyViewMode,
    pub target_type_key: String,
    pub group_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeSearchRequest {
    pub query: String,
    pub types: Vec<String>,
    pub limit: usize,
}

// ============================================================================
// 2. Anytype MCP Tool Schemas (`anytype_*`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tool", content = "arguments", rename_all = "snake_case")]
pub enum AnytypeMcpToolCall {
    AnytypeListSpaces,
    AnytypeListTypes {
        space_id: SpaceId,
    },
    AnytypeListProperties {
        space_id: SpaceId,
    },
    AnytypeSearchObjects {
        space_id: SpaceId,
        query: String,
        types: Vec<String>,
        limit: usize,
    },
    AnytypeGetObject {
        space_id: SpaceId,
        object_id: ObjectId,
    },
    AnytypeImportSpaceToCentral {
        space_id: SpaceId,
    },
}

impl AnytypeMcpToolCall {
    pub fn tool_name(&self) -> &'static str {
        match self {
            Self::AnytypeListSpaces => "anytype_list_spaces",
            Self::AnytypeListTypes { .. } => "anytype_list_types",
            Self::AnytypeListProperties { .. } => "anytype_list_properties",
            Self::AnytypeSearchObjects { .. } => "anytype_search_objects",
            Self::AnytypeGetObject { .. } => "anytype_get_object",
            Self::AnytypeImportSpaceToCentral { .. } => "anytype_import_space_to_central",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnytypeImportSummary {
    pub space_id: SpaceId,
    pub space_name: String,
    pub imported_types_count: usize,
    pub imported_properties_count: usize,
    pub imported_objects_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "result_type", rename_all = "snake_case")]
pub enum AnytypeMcpToolOutcome {
    SpacesList { spaces: Vec<AnytypeSpaceDto> },
    TypesList { types: Vec<AnytypeTypeDto> },
    PropertiesList { properties: Vec<AnytypePropertyDto> },
    ObjectsSearchResults { objects: Vec<AnytypeObjectDto> },
    ObjectDetail { object: AnytypeObjectDto },
    SpaceImported { summary: AnytypeImportSummary },
}

// ============================================================================
// 3. Pure-Rust Anytype Local API & MCP Client (`AnytypeLocalClient`)
// ============================================================================

#[derive(Debug, Clone)]
pub struct AnytypeLocalClient {
    base_url: String,
    api_key: Option<String>,
}

impl Default for AnytypeLocalClient {
    fn default() -> Self {
        Self::new(DEFAULT_ANYTYPE_LOCAL_BASE_URL)
    }
}

impl AnytypeLocalClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key: None,
        }
    }

    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    pub fn set_api_key(&mut self, api_key: impl Into<String>) {
        self.api_key = Some(api_key.into());
    }

    /// Step 1 of Anytype Desktop Local Auth: `POST /v1/auth/challenges` (triggers 4-digit popup in Anytype Desktop).
    pub async fn request_auth_challenge(
        &self,
        app_name: &str,
    ) -> Result<AnytypeAuthChallengeResponse, AnytypeConnectorError> {
        let body = serde_json::to_vec(&AnytypeAuthChallengeRequest {
            app_name: app_name.to_string(),
        })?;
        let resp_bytes = self
            .send_http("POST", "/auth/challenges", Some(&body), false)
            .await?;
        Ok(serde_json::from_slice(&resp_bytes)?)
    }

    /// Step 2 of Anytype Desktop Local Auth: `POST /v1/auth/api_keys` with the 4-digit `code`.
    pub async fn exchange_challenge_for_api_key(
        &mut self,
        challenge_id: &str,
        four_digit_code: &str,
    ) -> Result<String, AnytypeConnectorError> {
        let body = serde_json::to_vec(&AnytypeCreateApiKeyRequest {
            challenge_id: challenge_id.to_string(),
            code: four_digit_code.to_string(),
        })?;
        let resp_bytes = self
            .send_http("POST", "/auth/api_keys", Some(&body), false)
            .await?;
        let parsed: AnytypeCreateApiKeyResponse = serde_json::from_slice(&resp_bytes)?;
        self.api_key = Some(parsed.api_key.clone());
        Ok(parsed.api_key)
    }

    /// `GET /v1/spaces`
    pub async fn list_spaces(&self) -> Result<Vec<AnytypeSpaceDto>, AnytypeConnectorError> {
        let bytes = self.send_http("GET", "/spaces", None, true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// `GET /v1/spaces/{space_id}/types`
    pub async fn list_types(
        &self,
        space_id: &str,
    ) -> Result<Vec<AnytypeTypeDto>, AnytypeConnectorError> {
        let path = format!("/spaces/{space_id}/types");
        let bytes = self.send_http("GET", &path, None, true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// `GET /v1/spaces/{space_id}/properties`
    pub async fn list_properties(
        &self,
        space_id: &str,
    ) -> Result<Vec<AnytypePropertyDto>, AnytypeConnectorError> {
        let path = format!("/spaces/{space_id}/properties");
        let bytes = self.send_http("GET", &path, None, true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// `GET /v1/spaces/{space_id}/objects`
    pub async fn list_objects(
        &self,
        space_id: &str,
    ) -> Result<Vec<AnytypeObjectDto>, AnytypeConnectorError> {
        let path = format!("/spaces/{space_id}/objects");
        let bytes = self.send_http("GET", &path, None, true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// `GET /v1/spaces/{space_id}/objects/{object_id}`
    pub async fn get_object(
        &self,
        space_id: &str,
        object_id: &str,
    ) -> Result<AnytypeObjectDto, AnytypeConnectorError> {
        let path = format!("/spaces/{space_id}/objects/{object_id}");
        let bytes = self.send_http("GET", &path, None, true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// `GET /v1/spaces/{space_id}/lists/{list_id}/views`
    pub async fn list_views(
        &self,
        space_id: &str,
        list_id: &str,
    ) -> Result<Vec<AnytypeListViewDto>, AnytypeConnectorError> {
        let path = format!("/spaces/{space_id}/lists/{list_id}/views");
        let bytes = self.send_http("GET", &path, None, true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// `POST /v1/spaces/{space_id}/search`
    pub async fn search_objects(
        &self,
        space_id: &str,
        request: &AnytypeSearchRequest,
    ) -> Result<Vec<AnytypeObjectDto>, AnytypeConnectorError> {
        let path = format!("/spaces/{space_id}/search");
        let body = serde_json::to_vec(request)?;
        let bytes = self.send_http("POST", &path, Some(&body), true).await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    /// Executes an `AnytypeMcpToolCall` against the local Anytype API and optional `SqliteIndexer`.
    pub async fn execute_mcp_tool(
        &self,
        call: &AnytypeMcpToolCall,
        indexer: Option<&SqliteIndexer>,
    ) -> Result<AnytypeMcpToolOutcome, AnytypeConnectorError> {
        match call {
            AnytypeMcpToolCall::AnytypeListSpaces => {
                let spaces = self.list_spaces().await?;
                Ok(AnytypeMcpToolOutcome::SpacesList { spaces })
            }
            AnytypeMcpToolCall::AnytypeListTypes { space_id } => {
                let types = self.list_types(space_id).await?;
                Ok(AnytypeMcpToolOutcome::TypesList { types })
            }
            AnytypeMcpToolCall::AnytypeListProperties { space_id } => {
                let properties = self.list_properties(space_id).await?;
                Ok(AnytypeMcpToolOutcome::PropertiesList { properties })
            }
            AnytypeMcpToolCall::AnytypeSearchObjects {
                space_id,
                query,
                types,
                limit,
            } => {
                let objects = self
                    .search_objects(
                        space_id,
                        &AnytypeSearchRequest {
                            query: query.clone(),
                            types: types.clone(),
                            limit: *limit,
                        },
                    )
                    .await?;
                Ok(AnytypeMcpToolOutcome::ObjectsSearchResults { objects })
            }
            AnytypeMcpToolCall::AnytypeGetObject {
                space_id,
                object_id,
            } => {
                let object = self.get_object(space_id, object_id).await?;
                Ok(AnytypeMcpToolOutcome::ObjectDetail { object })
            }
            AnytypeMcpToolCall::AnytypeImportSpaceToCentral { space_id } => {
                let summary = match indexer {
                    Some(idx) => self.import_space_to_central(space_id, idx).await?,
                    None => {
                        let tmp_idx = SqliteIndexer::open_in_memory()?;
                        self.import_space_to_central(space_id, &tmp_idx).await?
                    }
                };
                Ok(AnytypeMcpToolOutcome::SpaceImported { summary })
            }
        }
    }

    /// Performs a full 1:1 import of an Anytype Space (`Powerline`), its custom `Object Types`,
    /// its `Properties` (`Access` Multi-select with `Errand`, `Computer`, `Home`, `Phone`),
    /// and its `Objects` into Central's Automerge CRDT (`ManagedDoc`) and SQLite WAL `SqliteIndexer`.
    pub async fn import_space_to_central(
        &self,
        space_id: &str,
        indexer: &SqliteIndexer,
    ) -> Result<AnytypeImportSummary, AnytypeConnectorError> {
        let spaces = self.list_spaces().await?;
        let space_dto = spaces
            .into_iter()
            .find(|s| s.id == space_id)
            .unwrap_or(AnytypeSpaceDto {
                id: space_id.to_string(),
                name: space_id.to_string(),
                subtitle: "Personal Space".to_string(),
                icon: "icon-space-powerline".to_string(),
                is_pinned: true,
                homepage_object_id: "obj-home".to_string(),
                sidebar_view_mode: SidebarViewMode::Widgets,
                default_object_type: "note".to_string(),
            });

        indexer.upsert_space(&SpaceConfig {
            space_id: space_dto.id.clone(),
            name: space_dto.name.clone(),
            visibility: Visibility::Private,
            owner_pubkey: "anytype-local-owner".to_string(),
            ucan_root_cid: "bafy-anytype-root".to_string(),
            relay_url: None,
            installed_packs: Vec::new(),
        })?;

        indexer.upsert_channel_preferences(&ChannelPreferences {
            space_id: space_dto.id.clone(),
            space_name: space_dto.name.clone(),
            space_subtitle: space_dto.subtitle.clone(),
            icon_token: space_dto.icon.clone(),
            banner_cid: None,
            homepage_object_id: space_dto.homepage_object_id.clone(),
            homepage_object_title: "Home".to_string(),
            sidebar_view_mode: space_dto.sidebar_view_mode,
            sidebar_section_order: Vec::new(),
            sidebar_section_hidden: Vec::new(),
            default_object_type: map_anytype_type_key(&space_dto.default_object_type),
            notifications_enabled: true,
            remote_storage_relay: None,
        })?;

        let types = self.list_types(space_id).await?;
        for t in &types {
            let obj_type = map_anytype_type_key(&t.key);
            let layout_cfg = ObjectTypeLayoutConfig {
                object_type: obj_type,
                singular_name: t.name.clone(),
                plural_name: t.plural_name.clone(),
                icon_token: t.icon.clone(),
                category: if t.is_system {
                    ObjectTypeCategory::SystemType
                } else {
                    ObjectTypeCategory::MyType
                },
                layout: t.layout.clone(),
                header_position: t.header_position.clone(),
                properties_view: t.properties_view.clone(),
                full_width: t.full_width,
                template_ids: Vec::new(),
                header_properties: t.header_properties.clone(),
                panel_properties: t.panel_properties.clone(),
                hidden_properties: t.hidden_properties.clone(),
            };
            indexer.upsert_type_layout(space_id, &layout_cfg)?;
        }

        let props = self.list_properties(space_id).await?;
        for p in &props {
            let reg = RegisteredProperty {
                property_id: p.id.clone(),
                space_id: space_id.to_string(),
                key: p.key.clone(),
                name: p.name.clone(),
                format: p.format.clone(),
                icon_token: p.icon.clone(),
                options: p.options.clone(),
                is_system: p.is_system,
            };
            indexer.upsert_registered_property(&reg)?;
        }

        let objects = self.list_objects(space_id).await?;
        for obj in &objects {
            let mapped_type = map_anytype_type_key(&obj.type_key);
            let mut managed = ManagedDoc::new(
                obj.id.clone(),
                space_id.to_string(),
                mapped_type,
                Visibility::Private,
            )?;
            managed.set_property(false, "title", PropertyValue::Text(obj.name.clone()))?;
            for (k, v) in &obj.properties {
                managed.set_property(false, k.clone(), v.clone())?;
            }
            if let Some(md) = &obj.markdown_body {
                managed.record_block_edit(0, md)?;
            }
            managed.doc.created_at = obj.created_at;
            managed.doc.updated_at = obj.updated_at;
            indexer.upsert_object(&managed.doc)?;
        }

        Ok(AnytypeImportSummary {
            space_id: space_id.to_string(),
            space_name: space_dto.name,
            imported_types_count: types.len(),
            imported_properties_count: props.len(),
            imported_objects_count: objects.len(),
        })
    }

    async fn send_http(
        &self,
        method: &str,
        subpath: &str,
        body: Option<&[u8]>,
        require_auth: bool,
    ) -> Result<Vec<u8>, AnytypeConnectorError> {
        let stripped = self
            .base_url
            .strip_prefix("http://")
            .ok_or_else(|| AnytypeConnectorError::InvalidUrl(self.base_url.clone()))?;

        let (host_port, base_path) = match stripped.split_once('/') {
            Some((hp, bp)) => (hp, format!("/{}", bp.trim_end_matches('/'))),
            None => (stripped, String::new()),
        };

        let full_path = format!("{base_path}{subpath}");
        let auth_header = if require_auth {
            let key = self
                .api_key
                .as_ref()
                .ok_or(AnytypeConnectorError::MissingApiKey)?;
            format!("Authorization: Bearer {key}\r\n")
        } else {
            String::new()
        };

        let payload = body.unwrap_or(&[]);
        let request_head = format!(
            "{method} {full_path} HTTP/1.1\r\nHost: {host_port}\r\nAnytype-Version: {ANYTYPE_API_VERSION_HEADER}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{auth_header}\r\n",
            payload.len()
        );

        let mut stream = TcpStream::connect(host_port).await?;
        stream.write_all(request_head.as_bytes()).await?;
        if !payload.is_empty() {
            stream.write_all(payload).await?;
        }
        stream.flush().await?;

        let mut raw_resp = Vec::new();
        stream.read_to_end(&mut raw_resp).await?;

        let header_end = raw_resp
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(|| AnytypeConnectorError::InvalidUrl("malformed HTTP response".into()))?;

        let head_str = String::from_utf8_lossy(&raw_resp[..header_end]);
        let status_line = head_str.lines().next().unwrap_or("");
        let status_code: u16 = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(500);

        let body_bytes = raw_resp[header_end + 4..].to_vec();
        if !(200..300).contains(&status_code) {
            return Err(AnytypeConnectorError::HttpStatus {
                status: status_code,
                body: String::from_utf8_lossy(&body_bytes).to_string(),
            });
        }

        Ok(body_bytes)
    }
}

pub fn map_anytype_type_key(type_key: &str) -> ObjectType {
    match type_key.to_lowercase().as_str() {
        "book" | "ot-book" => ObjectType::Book,
        "organization" | "company" | "ot-company" => ObjectType::Organization,
        "document" | "ot-document" => ObjectType::Document,
        "efforts" | "ot-efforts" => ObjectType::Efforts,
        "errand" | "ot-errand" => ObjectType::Errand,
        "expense" | "ot-expense" => ObjectType::Expense,
        "goal" | "ot-goal" => ObjectType::Goal,
        "human" | "ot-human" => ObjectType::Human,
        "items" | "ot-items" => ObjectType::Items,
        "movie" | "ot-movie" => ObjectType::Movie,
        "note" | "ot-note" => ObjectType::Note,
        "recipe" | "ot-recipe" => ObjectType::Recipe,
        "task" | "ot-task" => ObjectType::Task,
        "audio" | "ot-audio" => ObjectType::Audio,
        "bookmark" | "ot-bookmark" => ObjectType::Bookmark,
        "collection" | "ot-collection" => ObjectType::Collection,
        "file" | "ot-file" => ObjectType::File,
        "image" | "ot-image" => ObjectType::Image,
        "page" | "ot-page" => ObjectType::Page,
        "query" | "ot-query" | "set" => ObjectType::Query,
        "video" | "ot-video" => ObjectType::Video,
        "person" => ObjectType::Person,
        "project" => ObjectType::Project,
        other => ObjectType::Custom(other.to_string()),
    }
}

pub fn capability_manifest() -> ExtensionCapabilityManifest {
    ExtensionCapabilityManifest {
        extension_id: "conn-anytype-mcp".to_string(),
        name: "Anytype Desktop Local API & MCP Bridge".to_string(),
        version: "0.1.0".to_string(),
        is_connector: true,
        wasm_cid: None,
        allowed_read_types: vec![
            ObjectType::Connector,
            ObjectType::Page,
            ObjectType::Note,
            ObjectType::Task,
            ObjectType::Book,
        ],
        allowed_emit_types: vec![
            ObjectType::Page,
            ObjectType::Note,
            ObjectType::Task,
            ObjectType::Book,
            ObjectType::Human,
            ObjectType::Items,
        ],
        allowed_domains: vec!["127.0.0.1:31009".to_string()],
        required_ucan_capabilities: vec![
            "connector/anytype-local".to_string(),
            "object/read".to_string(),
            "object/write".to_string(),
        ],
    }
}

// ============================================================================
// 4. Mock Local Anytype HTTP/MCP Server (for deterministic verification)
// ============================================================================

#[derive(Clone)]
pub struct MockAnytypeServerState {
    pub expected_code: String,
    pub issued_api_key: String,
    pub spaces: Arc<RwLock<Vec<AnytypeSpaceDto>>>,
    pub types: Arc<RwLock<Vec<AnytypeTypeDto>>>,
    pub properties: Arc<RwLock<Vec<AnytypePropertyDto>>>,
    pub objects: Arc<RwLock<Vec<AnytypeObjectDto>>>,
    pub views: Arc<RwLock<Vec<AnytypeListViewDto>>>,
}

impl Default for MockAnytypeServerState {
    fn default() -> Self {
        Self::powerline_fixture()
    }
}

impl MockAnytypeServerState {
    /// Constructs a 1:1 fixture matching the user's 4 Anytype screenshots (`Powerline` Space,
    /// `Book`/`Task`/`Note`/`Page` types, `Access` Multi-select with `Errand`/`Computer`/`Home`/`Phone`,
    /// and the `Home` Bento page + `Tasks`).
    pub fn powerline_fixture() -> Self {
        let spaces = vec![
            AnytypeSpaceDto {
                id: "space-powerline".to_string(),
                name: "Powerline".to_string(),
                subtitle: "Personal Space".to_string(),
                icon: "icon-nebula-powerline".to_string(),
                is_pinned: true,
                homepage_object_id: "obj-home".to_string(),
                sidebar_view_mode: SidebarViewMode::Widgets,
                default_object_type: "note".to_string(),
            },
            AnytypeSpaceDto {
                id: "space-community".to_string(),
                name: "Community Hub".to_string(),
                subtitle: "Community Space".to_string(),
                icon: "icon-community-blue".to_string(),
                is_pinned: true,
                homepage_object_id: "obj-community-home".to_string(),
                sidebar_view_mode: SidebarViewMode::Widgets,
                default_object_type: "page".to_string(),
            },
            AnytypeSpaceDto {
                id: "space-badger".to_string(),
                name: "Badger".to_string(),
                subtitle: "Event Space".to_string(),
                icon: "icon-badger-orange".to_string(),
                is_pinned: true,
                homepage_object_id: "obj-badger-home".to_string(),
                sidebar_view_mode: SidebarViewMode::CompactLinks,
                default_object_type: "task".to_string(),
            },
            AnytypeSpaceDto {
                id: "space-eaccess".to_string(),
                name: "eACCESS Template".to_string(),
                subtitle: "Template Space".to_string(),
                icon: "icon-eaccess-purple".to_string(),
                is_pinned: true,
                homepage_object_id: "obj-eaccess-home".to_string(),
                sidebar_view_mode: SidebarViewMode::Widgets,
                default_object_type: "note".to_string(),
            },
        ];

        let book_cfg = db_core::default_book_layout_config();
        let types = vec![
            AnytypeTypeDto {
                id: "type-book".to_string(),
                key: "book".to_string(),
                name: "Book".to_string(),
                plural_name: "Books".to_string(),
                icon: book_cfg.icon_token,
                is_system: false,
                layout: book_cfg.layout,
                header_position: book_cfg.header_position,
                properties_view: book_cfg.properties_view,
                full_width: book_cfg.full_width,
                header_properties: book_cfg.header_properties,
                panel_properties: book_cfg.panel_properties,
                hidden_properties: book_cfg.hidden_properties,
            },
            AnytypeTypeDto {
                id: "type-task".to_string(),
                key: "task".to_string(),
                name: "Task".to_string(),
                plural_name: "Tasks".to_string(),
                icon: "icon-task-check".to_string(),
                is_system: false,
                layout: ObjectLayout::Task,
                header_position: HeaderPosition::Left,
                properties_view: PropertiesViewMode::Line,
                full_width: false,
                header_properties: vec!["Status".to_string(), "Access".to_string()],
                panel_properties: vec!["Due date".to_string(), "Assignee".to_string()],
                hidden_properties: vec!["Links".to_string(), "Backlinks".to_string()],
            },
            AnytypeTypeDto {
                id: "type-page".to_string(),
                key: "page".to_string(),
                name: "Page".to_string(),
                plural_name: "Pages".to_string(),
                icon: "icon-page".to_string(),
                is_system: true,
                layout: ObjectLayout::Basic,
                header_position: HeaderPosition::Left,
                properties_view: PropertiesViewMode::Line,
                full_width: true,
                header_properties: vec!["Tag".to_string()],
                panel_properties: vec!["Created Date".to_string()],
                hidden_properties: vec!["Links".to_string(), "Backlinks".to_string()],
            },
        ];

        let properties = db_core::default_powerline_property_registry("space-powerline")
            .into_iter()
            .map(|p| AnytypePropertyDto {
                id: p.property_id,
                key: p.key,
                name: p.name,
                format: p.format,
                icon: p.icon_token,
                options: p.options,
                is_system: p.is_system,
            })
            .collect();

        let mut home_props = HashMap::new();
        home_props.insert(
            "subtitle_bar".to_string(),
            PropertyValue::MultiSelect(vec![
                "Page".to_string(),
                "Atlas".to_string(),
                "Spaces +1".to_string(),
                "Library".to_string(),
                "Tag".to_string(),
            ]),
        );

        let mut task_permit_props = HashMap::new();
        task_permit_props.insert(
            "access".to_string(),
            PropertyValue::MultiSelect(vec!["Computer".to_string()]),
        );
        task_permit_props.insert("done".to_string(), PropertyValue::Boolean(true));

        let mut task_chad_props = HashMap::new();
        task_chad_props.insert(
            "access".to_string(),
            PropertyValue::MultiSelect(vec!["Computer".to_string(), "Phone".to_string()]),
        );
        task_chad_props.insert("done".to_string(), PropertyValue::Boolean(true));

        let mut task_clean_props = HashMap::new();
        task_clean_props.insert(
            "access".to_string(),
            PropertyValue::MultiSelect(vec!["Home".to_string()]),
        );
        task_clean_props.insert("done".to_string(), PropertyValue::Boolean(false));

        let mut task_errand_props = HashMap::new();
        task_errand_props.insert(
            "access".to_string(),
            PropertyValue::MultiSelect(vec!["Errand".to_string(), "Phone".to_string()]),
        );
        task_errand_props.insert("done".to_string(), PropertyValue::Boolean(false));

        let objects = vec![
            AnytypeObjectDto {
                id: "obj-home".to_string(),
                space_id: "space-powerline".to_string(),
                name: "Home".to_string(),
                type_key: "page".to_string(),
                layout: ObjectLayout::Basic,
                created_at: 1_740_000_000_000,
                updated_at: 1_747_872_000_000,
                properties: home_props,
                markdown_body: Some(
                    "# Home\nBento widgets: Getting Started, Encounters, Tasks, Debts, Clients, Pricing, Vault, Items, Music".to_string(),
                ),
            },
            AnytypeObjectDto {
                id: "obj-task-permit".to_string(),
                space_id: "space-powerline".to_string(),
                name: "20th Badger Bass Camp Permit".to_string(),
                type_key: "task".to_string(),
                layout: ObjectLayout::Task,
                created_at: 1_747_872_000_000,
                updated_at: 1_747_872_000_000,
                properties: task_permit_props,
                markdown_body: None,
            },
            AnytypeObjectDto {
                id: "obj-task-chad".to_string(),
                space_id: "space-powerline".to_string(),
                name: "Call Chad".to_string(),
                type_key: "task".to_string(),
                layout: ObjectLayout::Task,
                created_at: 1_739_836_800_000,
                updated_at: 1_739_836_800_000,
                properties: task_chad_props,
                markdown_body: None,
            },
            AnytypeObjectDto {
                id: "obj-task-clean".to_string(),
                space_id: "space-powerline".to_string(),
                name: "Clean House".to_string(),
                type_key: "task".to_string(),
                layout: ObjectLayout::Task,
                created_at: 1_739_836_800_000,
                updated_at: 1_739_836_800_000,
                properties: task_clean_props,
                markdown_body: None,
            },
            AnytypeObjectDto {
                id: "obj-task-beacon".to_string(),
                space_id: "space-powerline".to_string(),
                name: "Beacon Post".to_string(),
                type_key: "task".to_string(),
                layout: ObjectLayout::Task,
                created_at: 1_739_836_800_000,
                updated_at: 1_739_836_800_000,
                properties: task_errand_props,
                markdown_body: None,
            },
        ];

        let views = vec![AnytypeListViewDto {
            id: "view-access-table".to_string(),
            name: "Objects 65".to_string(),
            layout_mode: LegacyViewMode::Table,
            target_type_key: "task".to_string(),
            group_by: None,
        }];

        Self {
            expected_code: "4242".to_string(),
            issued_api_key: "anytype-local-bearer-key-powerline".to_string(),
            spaces: Arc::new(RwLock::new(spaces)),
            types: Arc::new(RwLock::new(types)),
            properties: Arc::new(RwLock::new(properties)),
            objects: Arc::new(RwLock::new(objects)),
            views: Arc::new(RwLock::new(views)),
        }
    }
}

pub fn build_mock_anytype_router(state: MockAnytypeServerState) -> Router {
    Router::new()
        .route("/v1/auth/challenges", post(mock_auth_challenge))
        .route("/v1/auth/api_keys", post(mock_auth_api_key))
        .route("/v1/spaces", get(mock_list_spaces))
        .route("/v1/spaces/:space_id/types", get(mock_list_types))
        .route("/v1/spaces/:space_id/properties", get(mock_list_properties))
        .route("/v1/spaces/:space_id/objects", get(mock_list_objects))
        .route(
            "/v1/spaces/:space_id/objects/:object_id",
            get(mock_get_object),
        )
        .route(
            "/v1/spaces/:space_id/lists/:list_id/views",
            get(mock_list_views),
        )
        .route("/v1/spaces/:space_id/search", post(mock_search_objects))
        .with_state(state)
}

pub async fn spawn_mock_anytype_server(
    state: MockAnytypeServerState,
) -> Result<String, std::io::Error> {
    let app = build_mock_anytype_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Ok(format!("http://{addr}/v1"))
}

fn check_bearer(headers: &HeaderMap, expected: &str) -> Result<(), StatusCode> {
    let Some(val) = headers.get("authorization").and_then(|v| v.to_str().ok()) else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    if val == format!("Bearer {expected}") {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn mock_auth_challenge(
    Json(_req): Json<AnytypeAuthChallengeRequest>,
) -> (StatusCode, Json<AnytypeAuthChallengeResponse>) {
    (
        StatusCode::OK,
        Json(AnytypeAuthChallengeResponse {
            challenge_id: "challenge-powerline-001".to_string(),
        }),
    )
}

async fn mock_auth_api_key(
    State(state): State<MockAnytypeServerState>,
    Json(req): Json<AnytypeCreateApiKeyRequest>,
) -> Result<Json<AnytypeCreateApiKeyResponse>, StatusCode> {
    if req.code != state.expected_code {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(Json(AnytypeCreateApiKeyResponse {
        api_key: state.issued_api_key,
    }))
}

async fn mock_list_spaces(
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
) -> Result<Json<Vec<AnytypeSpaceDto>>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let spaces = state.spaces.read().await.clone();
    Ok(Json(spaces))
}

async fn mock_list_types(
    Path(_space_id): Path<String>,
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
) -> Result<Json<Vec<AnytypeTypeDto>>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let types = state.types.read().await.clone();
    Ok(Json(types))
}

async fn mock_list_properties(
    Path(_space_id): Path<String>,
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
) -> Result<Json<Vec<AnytypePropertyDto>>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let props = state.properties.read().await.clone();
    Ok(Json(props))
}

async fn mock_list_objects(
    Path(space_id): Path<String>,
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
) -> Result<Json<Vec<AnytypeObjectDto>>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let objs: Vec<AnytypeObjectDto> = state
        .objects
        .read()
        .await
        .iter()
        .filter(|o| o.space_id == space_id)
        .cloned()
        .collect();
    Ok(Json(objs))
}

async fn mock_get_object(
    Path((space_id, object_id)): Path<(String, String)>,
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
) -> Result<Json<AnytypeObjectDto>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let found = state
        .objects
        .read()
        .await
        .iter()
        .find(|o| o.space_id == space_id && o.id == object_id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(found))
}

async fn mock_list_views(
    Path((_space_id, _list_id)): Path<(String, String)>,
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
) -> Result<Json<Vec<AnytypeListViewDto>>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let views = state.views.read().await.clone();
    Ok(Json(views))
}

async fn mock_search_objects(
    Path(space_id): Path<String>,
    headers: HeaderMap,
    State(state): State<MockAnytypeServerState>,
    Json(req): Json<AnytypeSearchRequest>,
) -> Result<Json<Vec<AnytypeObjectDto>>, StatusCode> {
    check_bearer(&headers, &state.issued_api_key)?;
    let q = req.query.to_lowercase();
    let objs: Vec<AnytypeObjectDto> = state
        .objects
        .read()
        .await
        .iter()
        .filter(|o| {
            o.space_id == space_id
                && (q.is_empty() || o.name.to_lowercase().contains(&q))
                && (req.types.is_empty() || req.types.contains(&o.type_key))
        })
        .take(req.limit.max(1))
        .cloned()
        .collect();
    Ok(Json(objs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_anytype_local_api_challenge_mcp_tools_and_1_to_1_powerline_import() {
        // 1. Spawn mock Anytype Desktop Local HTTP server on an ephemeral localhost port
        let state = MockAnytypeServerState::powerline_fixture();
        let app = build_mock_anytype_router(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let base_url = format!("http://{addr}/v1");
        let mut client = AnytypeLocalClient::new(base_url);

        // 2. Complete the 4-digit Anytype Desktop challenge flow (`/v1/auth/challenges` -> `/v1/auth/api_keys`)
        let challenge = client
            .request_auth_challenge("Central Sovereign OS")
            .await
            .unwrap();
        assert_eq!(challenge.challenge_id, "challenge-powerline-001");

        let api_key = client
            .exchange_challenge_for_api_key(&challenge.challenge_id, "4242")
            .await
            .unwrap();
        assert_eq!(api_key, "anytype-local-bearer-key-powerline");

        // 3. Exercise MCP Tools (`anytype_list_spaces`, `anytype_list_types`, `anytype_list_properties`, `anytype_search_objects`, `anytype_get_object`)
        let spaces_outcome = client
            .execute_mcp_tool(&AnytypeMcpToolCall::AnytypeListSpaces, None)
            .await
            .unwrap();
        match spaces_outcome {
            AnytypeMcpToolOutcome::SpacesList { spaces } => {
                assert_eq!(spaces.len(), 4);
                assert_eq!(spaces[0].name, "Powerline");
                assert_eq!(spaces[1].name, "Community Hub");
            }
            other => panic!("unexpected outcome: {other:?}"),
        }

        let search_outcome = client
            .execute_mcp_tool(
                &AnytypeMcpToolCall::AnytypeSearchObjects {
                    space_id: "space-powerline".to_string(),
                    query: "Badger".to_string(),
                    types: vec!["task".to_string()],
                    limit: 10,
                },
                None,
            )
            .await
            .unwrap();
        match search_outcome {
            AnytypeMcpToolOutcome::ObjectsSearchResults { objects } => {
                assert_eq!(objects.len(), 1);
                assert_eq!(objects[0].name, "20th Badger Bass Camp Permit");
            }
            other => panic!("unexpected outcome: {other:?}"),
        }

        // 4. Execute `anytype_import_space_to_central` into Central's SQLite WAL Indexer & Automerge CRDT
        let indexer = SqliteIndexer::open_in_memory().unwrap();
        let import_outcome = client
            .execute_mcp_tool(
                &AnytypeMcpToolCall::AnytypeImportSpaceToCentral {
                    space_id: "space-powerline".to_string(),
                },
                Some(&indexer),
            )
            .await
            .unwrap();

        match import_outcome {
            AnytypeMcpToolOutcome::SpaceImported { summary } => {
                assert_eq!(summary.space_name, "Powerline");
                assert_eq!(summary.imported_types_count, 3);
                assert!(summary.imported_properties_count >= 25);
                assert_eq!(summary.imported_objects_count, 5);
            }
            other => panic!("unexpected outcome: {other:?}"),
        }

        // 5. Verify ChannelPreferences, Book Type Layout, and `Access` Property Usage Table in Central's SQLite Indexer
        let prefs = indexer
            .get_channel_preferences("space-powerline")
            .unwrap()
            .unwrap();
        assert_eq!(prefs.space_name, "Powerline");
        assert_eq!(prefs.sidebar_view_mode, SidebarViewMode::Widgets);
        assert_eq!(prefs.default_object_type, ObjectType::Note);

        let book_layout = indexer
            .get_type_layout("space-powerline", &ObjectType::Book)
            .unwrap()
            .unwrap();
        assert_eq!(book_layout.plural_name, "Books");
        assert_eq!(book_layout.header_position, HeaderPosition::Center);

        let access_usage = indexer
            .query_property_usage("space-powerline", "access")
            .unwrap();
        assert_eq!(access_usage.len(), 4);

        let chad = access_usage
            .iter()
            .find(|r| r.object_name == "Call Chad")
            .unwrap();
        assert_eq!(chad.object_type, ObjectType::Task);
        assert!(chad.is_completed);
        let pill_names: Vec<&str> = chad
            .resolved_pills
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        assert_eq!(pill_names, vec!["Computer", "Phone"]);
        let pill_colors: Vec<&str> = chad
            .resolved_pills
            .iter()
            .map(|p| p.color_token.as_str())
            .collect();
        assert_eq!(pill_colors, vec!["purple", "red"]);
    }
}
