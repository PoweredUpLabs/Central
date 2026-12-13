use crate::agent::types::{AgentProperties, InferenceRoutePreference};
use crate::memory::{QuantizedVectorStore, VectorSearchMatch};
use async_trait::async_trait;
use conn_anytype_mcp::{
    AnytypeConnectorError, AnytypeImportSummary, AnytypeLocalClient, AnytypeMcpToolCall,
    AnytypeMcpToolOutcome, AnytypeObjectDto, AnytypePropertyDto, AnytypeSpaceDto, AnytypeTypeDto,
};
use db_core::{
    ConflictNotification, ObjectDoc, ObjectId, ObjectType, PropertyValue, SpaceId, SqliteIndexer,
    Visibility,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum CentralAgentError {
    #[error("object is not a system/agent object (got {0})")]
    InvalidAgentObject(String),
    #[error("missing required agent property: {0}")]
    MissingAgentProperty(String),
    #[error("MCP tool '{tool}' is not granted to agent '{agent_id}'")]
    UnauthorizedToolCall { agent_id: String, tool: String },
    #[error("unknown MCP tool: {0}")]
    UnknownTool(String),
    #[error("space '{0}' is outside agent's scoped memory spaces")]
    UnauthorizedSpaceScope(String),
    #[error("inference backend failure: {0}")]
    InferenceFailure(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("vector store error: {0}")]
    VectorStore(#[from] crate::memory::VectorStoreError),
    #[error("anytype MCP connector error: {0}")]
    AnytypeConnector(#[from] AnytypeConnectorError),
}

// ============================================================================
// 1. Agent-as-Object (`system/agent`)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuntimeAgent {
    pub properties: AgentProperties,
}

impl RuntimeAgent {
    /// Instantiates a `RuntimeAgent` directly from a `system/agent` (`ObjectType::Agent`) `ObjectDoc`.
    pub fn from_agent_object(doc: &ObjectDoc) -> Result<Self, CentralAgentError> {
        if doc.object_type != ObjectType::Agent {
            return Err(CentralAgentError::InvalidAgentObject(
                doc.object_type.canonical_name().to_string(),
            ));
        }

        let name = doc
            .public_properties
            .get("name")
            .and_then(PropertyValue::as_text)
            .ok_or_else(|| CentralAgentError::MissingAgentProperty("name".to_string()))?
            .to_string();

        let system_prompt = doc
            .public_properties
            .get("system_prompt")
            .and_then(PropertyValue::as_text)
            .ok_or_else(|| CentralAgentError::MissingAgentProperty("system_prompt".to_string()))?
            .to_string();

        let routing_str = doc
            .public_properties
            .get("routing_preference")
            .and_then(PropertyValue::as_text)
            .unwrap_or("hybrid_local_first");

        let routing_preference = match routing_str {
            "local_only" => InferenceRoutePreference::LocalOnly,
            "cloud_only" => InferenceRoutePreference::CloudOnly,
            "hybrid_cloud_first" => InferenceRoutePreference::HybridCloudFirst,
            _ => InferenceRoutePreference::HybridLocalFirst,
        };

        let local_model_id = doc
            .public_properties
            .get("local_model_id")
            .and_then(PropertyValue::as_text)
            .unwrap_or("hermes-3-llama-3.1-8b.Q4_K_M.gguf")
            .to_string();

        let cloud_model_id = doc
            .public_properties
            .get("cloud_model_id")
            .and_then(PropertyValue::as_text)
            .unwrap_or(DEFAULT_GEMINI_MODEL_ID)
            .to_string();

        let temperature = doc
            .public_properties
            .get("temperature")
            .and_then(PropertyValue::as_number)
            .unwrap_or(0.2) as f32;

        let mcp_tool_grants = match doc.public_properties.get("mcp_tool_grants") {
            Some(PropertyValue::MultiSelect(grants)) => grants.clone(),
            _ => vec![
                "query_view".to_string(),
                "create_task".to_string(),
                "inspect_receipt".to_string(),
                "mediate_crdt_conflict".to_string(),
                "anytype_list_spaces".to_string(),
                "anytype_list_types".to_string(),
                "anytype_list_properties".to_string(),
                "anytype_search_objects".to_string(),
                "anytype_get_object".to_string(),
                "anytype_import_space_to_central".to_string(),
            ],
        };

        let scoped_spaces = match doc.public_properties.get("scoped_spaces") {
            Some(PropertyValue::MultiSelect(spaces)) => spaces.clone(),
            _ => vec![doc.space_id.clone()],
        };

        let active_thread_ids = match doc.public_properties.get("active_thread_ids") {
            Some(PropertyValue::MultiSelect(threads)) => threads.clone(),
            _ => Vec::new(),
        };

        Ok(Self {
            properties: AgentProperties {
                agent_id: doc.id.clone(),
                name,
                system_prompt,
                routing_preference,
                local_model_id,
                cloud_model_id,
                temperature,
                mcp_tool_grants,
                scoped_spaces,
                active_thread_ids,
            },
        })
    }

    /// Materializes this `RuntimeAgent` back into a first-class `system/agent` `ObjectDoc`.
    pub fn to_agent_object(&self, space_id: impl Into<SpaceId>) -> ObjectDoc {
        let mut doc = ObjectDoc::new(
            self.properties.agent_id.clone(),
            space_id,
            ObjectType::Agent,
            Visibility::Private,
        );
        let route_str = match self.properties.routing_preference {
            InferenceRoutePreference::LocalOnly => "local_only",
            InferenceRoutePreference::CloudOnly => "cloud_only",
            InferenceRoutePreference::HybridLocalFirst => "hybrid_local_first",
            InferenceRoutePreference::HybridCloudFirst => "hybrid_cloud_first",
        };
        doc.public_properties.insert(
            "name".to_string(),
            PropertyValue::Text(self.properties.name.clone()),
        );
        doc.public_properties.insert(
            "system_prompt".to_string(),
            PropertyValue::Text(self.properties.system_prompt.clone()),
        );
        doc.public_properties.insert(
            "routing_preference".to_string(),
            PropertyValue::Select(route_str.to_string()),
        );
        doc.public_properties.insert(
            "local_model_id".to_string(),
            PropertyValue::Text(self.properties.local_model_id.clone()),
        );
        doc.public_properties.insert(
            "cloud_model_id".to_string(),
            PropertyValue::Text(self.properties.cloud_model_id.clone()),
        );
        doc.public_properties.insert(
            "temperature".to_string(),
            PropertyValue::Number(f64::from(self.properties.temperature)),
        );
        doc.public_properties.insert(
            "mcp_tool_grants".to_string(),
            PropertyValue::MultiSelect(self.properties.mcp_tool_grants.clone()),
        );
        doc.public_properties.insert(
            "scoped_spaces".to_string(),
            PropertyValue::MultiSelect(self.properties.scoped_spaces.clone()),
        );
        doc.public_properties.insert(
            "active_thread_ids".to_string(),
            PropertyValue::MultiSelect(self.properties.active_thread_ids.clone()),
        );
        doc
    }
}

// ============================================================================
// 2. Dual Inference Routing Trait (Local GGUF `llama-cpp-rs` & Cloud `rig-core`)
//    + Gemini Cloud Config & Endpoint Validator (`generativelanguage.googleapis.com`)
// ============================================================================

pub const DEFAULT_GEMINI_API_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const DEFAULT_GEMINI_OPENAI_COMPAT_URL: &str =
    "https://generativelanguage.googleapis.com/v1beta/openai/";
pub const DEFAULT_GEMINI_MODEL_ID: &str = "gemini-2.5-flash";
pub const DEFAULT_GEMINI_EMBEDDING_MODEL_ID: &str = "text-embedding-004";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeminiCloudConfig {
    pub api_key: String,
    pub base_url: String,
    pub model_id: String,
}

impl GeminiCloudConfig {
    /// Normalizes common misconfigured Google AI Studio web console URLs (`aistudio.google.com`)
    /// into the canonical Gemini REST API base URL (`https://generativelanguage.googleapis.com/v1beta`).
    pub fn normalize_endpoint_url(raw_url: &str) -> String {
        let trimmed = raw_url.trim().trim_end_matches('/');
        if trimmed.is_empty() || trimmed.contains("aistudio.google.com") {
            DEFAULT_GEMINI_API_BASE_URL.to_string()
        } else {
            trimmed.to_string()
        }
    }

    /// Strictly validates API key presence, rejects `aistudio.google.com` web console URLs with an
    /// actionable diagnostic error, and rejects retired `gemini-1.5-*` / `gemini-pro` model slugs.
    pub fn validate_strict(
        api_key_opt: Option<&str>,
        model_id_override: Option<&str>,
        base_url_override: Option<&str>,
    ) -> Result<Self, CentralAgentError> {
        Self::build_internal(api_key_opt, model_id_override, base_url_override, false)
    }

    /// Validates API key and model slug while auto-normalizing `aistudio.google.com` URLs to
    /// `https://generativelanguage.googleapis.com/v1beta`.
    pub fn validate_with_auto_normalized_url(
        api_key_opt: Option<&str>,
        model_id_override: Option<&str>,
        base_url_override: Option<&str>,
    ) -> Result<Self, CentralAgentError> {
        Self::build_internal(api_key_opt, model_id_override, base_url_override, true)
    }

    /// Loads and validates Gemini API configuration from environment variables (`GEMINI_API_KEY` or `GOOGLE_API_KEY`).
    pub fn from_env(
        model_id_override: Option<&str>,
        base_url_override: Option<&str>,
    ) -> Result<Self, CentralAgentError> {
        let env_key = std::env::var("GEMINI_API_KEY")
            .or_else(|_| std::env::var("GOOGLE_API_KEY"))
            .ok();
        let env_base = base_url_override
            .map(str::to_string)
            .or_else(|| std::env::var("GEMINI_API_BASE_URL").ok());

        Self::build_internal(
            env_key.as_deref(),
            model_id_override,
            env_base.as_deref(),
            false,
        )
    }

    fn build_internal(
        api_key_opt: Option<&str>,
        model_id_override: Option<&str>,
        base_url_override: Option<&str>,
        auto_normalize_aistudio: bool,
    ) -> Result<Self, CentralAgentError> {
        let api_key = api_key_opt
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .ok_or_else(|| {
                CentralAgentError::InferenceFailure(
                    "Missing GEMINI_API_KEY (or GOOGLE_API_KEY) in environment. \
                     Add GEMINI_API_KEY to Cursor Cloud Environment Secrets \
                     (https://cursor.com/dashboard/cloud-agents/environments/e/6120b744-ce51-11f1-89ee-7aa6f0729b11) \
                     or generate a key at https://aistudio.google.com/apikey."
                        .to_string(),
                )
            })?
            .to_string();

        let raw_base = base_url_override
            .map(str::trim)
            .filter(|b| !b.is_empty())
            .unwrap_or(DEFAULT_GEMINI_API_BASE_URL);

        let base_url = if raw_base.contains("aistudio.google.com") {
            if auto_normalize_aistudio {
                DEFAULT_GEMINI_API_BASE_URL.to_string()
            } else {
                return Err(CentralAgentError::InferenceFailure(format!(
                    "Invalid Gemini base URL '{raw_base}': aistudio.google.com is the web console UI \
                     and returns HTTP 302 redirects to accounts.google.com/ServiceLogin. \
                     Use '{DEFAULT_GEMINI_API_BASE_URL}' (or '{DEFAULT_GEMINI_OPENAI_COMPAT_URL}' for OpenAI-compatible clients) instead."
                )));
            }
        } else {
            raw_base.trim_end_matches('/').to_string()
        };

        let model_id = model_id_override
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .unwrap_or(DEFAULT_GEMINI_MODEL_ID);

        if model_id.starts_with("gemini-1.5-")
            || model_id.starts_with("gemini-1.0-")
            || model_id == "gemini-pro"
        {
            return Err(CentralAgentError::InferenceFailure(format!(
                "Deprecated Gemini model '{model_id}' is retired on v1beta (HTTP 404 NOT_FOUND). \
                 Use 'gemini-2.5-flash', 'gemini-2.5-pro', or 'gemini-flash-latest'."
            )));
        }

        Ok(Self {
            api_key,
            base_url,
            model_id: model_id.to_string(),
        })
    }

    pub fn generate_content_endpoint(&self) -> String {
        let model = self.model_id.trim_start_matches("models/");
        format!("{}/models/{}:generateContent", self.base_url, model)
    }

    pub fn openai_chat_completions_endpoint(&self) -> String {
        format!("{}/openai/chat/completions", self.base_url)
    }

    pub fn required_headers(&self) -> Vec<(String, String)> {
        vec![
            ("x-goog-api-key".to_string(), self.api_key.clone()),
            ("Content-Type".to_string(), "application/json".to_string()),
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InferenceTarget {
    LocalGguf { model_id: String },
    CloudApi { model_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceRequest {
    pub system_prompt: String,
    pub user_prompt: String,
    pub temperature: f32,
    pub touches_private_properties: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InferenceResponse {
    pub routed_to: InferenceTarget,
    pub output_text: String,
    pub suggested_tool_call: Option<McpToolCall>,
}

#[async_trait]
pub trait DualInferenceBackend: Send + Sync {
    async fn infer_local_gguf(
        &self,
        model_id: &str,
        request: &InferenceRequest,
    ) -> Result<InferenceResponse, CentralAgentError>;

    async fn infer_cloud_rig(
        &self,
        model_id: &str,
        request: &InferenceRequest,
    ) -> Result<InferenceResponse, CentralAgentError>;
}

pub struct DualInferenceRouter<B: DualInferenceBackend> {
    backend: B,
}

impl<B: DualInferenceBackend> DualInferenceRouter<B> {
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    /// Routes inference according to agent preference and privacy guardrails:
    /// if a prompt touches `private_properties`, it strictly prefers local GGUF inference.
    pub async fn route(
        &self,
        agent: &RuntimeAgent,
        request: &InferenceRequest,
    ) -> Result<InferenceResponse, CentralAgentError> {
        if request.touches_private_properties
            && agent.properties.routing_preference != InferenceRoutePreference::CloudOnly
        {
            return self
                .backend
                .infer_local_gguf(&agent.properties.local_model_id, request)
                .await;
        }

        match agent.properties.routing_preference {
            InferenceRoutePreference::LocalOnly => {
                self.backend
                    .infer_local_gguf(&agent.properties.local_model_id, request)
                    .await
            }
            InferenceRoutePreference::CloudOnly => {
                self.backend
                    .infer_cloud_rig(&agent.properties.cloud_model_id, request)
                    .await
            }
            InferenceRoutePreference::HybridLocalFirst => {
                match self
                    .backend
                    .infer_local_gguf(&agent.properties.local_model_id, request)
                    .await
                {
                    Ok(resp) => Ok(resp),
                    Err(_) => {
                        self.backend
                            .infer_cloud_rig(&agent.properties.cloud_model_id, request)
                            .await
                    }
                }
            }
            InferenceRoutePreference::HybridCloudFirst => {
                match self
                    .backend
                    .infer_cloud_rig(&agent.properties.cloud_model_id, request)
                    .await
                {
                    Ok(resp) => Ok(resp),
                    Err(_) => {
                        self.backend
                            .infer_local_gguf(&agent.properties.local_model_id, request)
                            .await
                    }
                }
            }
        }
    }
}

// ============================================================================
// 3. Procedural Memory (`Note` objects in Agent's Scoped Space)
// ============================================================================

pub struct ProceduralMemory {
    notes: HashMap<ObjectId, ObjectDoc>,
    vector_store: QuantizedVectorStore,
}

impl Default for ProceduralMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl ProceduralMemory {
    pub fn new() -> Self {
        Self {
            notes: HashMap::new(),
            vector_store: QuantizedVectorStore::with_default_768d(),
        }
    }

    /// Stores a learned workflow as a `Note` (`ObjectType::Note`) inside the agent's scoped `Space`
    /// and indexes its quantized `i8` semantic embedding.
    pub fn store_workflow_note(
        &mut self,
        agent: &RuntimeAgent,
        space_id: &SpaceId,
        workflow_title: &str,
        steps_markdown: &str,
        embedding_f32: &[f32],
    ) -> Result<ObjectDoc, CentralAgentError> {
        if !agent.properties.scoped_spaces.contains(space_id) {
            return Err(CentralAgentError::UnauthorizedSpaceScope(space_id.clone()));
        }

        let note_id = format!("proc-note-{}", Uuid::new_v4());
        let mut note = ObjectDoc::new(
            &note_id,
            space_id.clone(),
            ObjectType::Note,
            Visibility::Private,
        );
        note.public_properties.insert(
            "title".to_string(),
            PropertyValue::Text(workflow_title.to_string()),
        );
        note.public_properties.insert(
            "tags".to_string(),
            PropertyValue::MultiSelect(vec!["Procedure".to_string()]),
        );
        note.public_properties.insert(
            "workflow_body".to_string(),
            PropertyValue::Text(steps_markdown.to_string()),
        );

        self.vector_store.upsert_embedding(
            &note_id,
            space_id.clone(),
            embedding_f32,
            format!("{workflow_title}: {steps_markdown}"),
        )?;
        self.notes.insert(note_id, note.clone());
        Ok(note)
    }

    pub fn recall_workflows(
        &self,
        agent: &RuntimeAgent,
        query_embedding: &[f32],
        top_k: usize,
    ) -> Result<Vec<(ObjectDoc, VectorSearchMatch)>, CentralAgentError> {
        let matches = self.vector_store.search_scoped(
            &agent.properties.scoped_spaces,
            query_embedding,
            top_k,
        )?;
        let mut out = Vec::with_capacity(matches.len());
        for m in matches {
            if let Some(note) = self.notes.get(&m.object_id) {
                out.push((note.clone(), m));
            }
        }
        Ok(out)
    }
}

// ============================================================================
// 4. Strongly Typed MCP Tool Registry & Conflict Mediation (+ Anytype MCP Bridge)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tool", content = "arguments", rename_all = "snake_case")]
pub enum McpToolCall {
    QueryView {
        view_id: ObjectId,
        space_id: SpaceId,
    },
    CreateTask {
        space_id: SpaceId,
        title: String,
        status: String,
        priority: String,
    },
    InspectReceipt {
        receipt_object_id: ObjectId,
    },
    MediateCrdtConflict {
        conflict: ConflictNotification,
    },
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

impl McpToolCall {
    pub fn tool_name(&self) -> &'static str {
        match self {
            Self::QueryView { .. } => "query_view",
            Self::CreateTask { .. } => "create_task",
            Self::InspectReceipt { .. } => "inspect_receipt",
            Self::MediateCrdtConflict { .. } => "mediate_crdt_conflict",
            Self::AnytypeListSpaces => "anytype_list_spaces",
            Self::AnytypeListTypes { .. } => "anytype_list_types",
            Self::AnytypeListProperties { .. } => "anytype_list_properties",
            Self::AnytypeSearchObjects { .. } => "anytype_search_objects",
            Self::AnytypeGetObject { .. } => "anytype_get_object",
            Self::AnytypeImportSpaceToCentral { .. } => "anytype_import_space_to_central",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "result_type", rename_all = "snake_case")]
pub enum McpToolOutcome {
    ViewSummary {
        view_id: ObjectId,
        matched_count: usize,
    },
    TaskCreated {
        task_doc: ObjectDoc,
    },
    ReceiptInspection {
        receipt_id: ObjectId,
        merchant: String,
        total_cents: i64,
        scan_cid: String,
    },
    ConflictMediationPrompt {
        object_id: ObjectId,
        property_key: String,
        user_prompt: String,
        candidate_options: Vec<PropertyValue>,
    },
    AnytypeSpaces {
        spaces: Vec<AnytypeSpaceDto>,
    },
    AnytypeTypes {
        types: Vec<AnytypeTypeDto>,
    },
    AnytypeProperties {
        properties: Vec<AnytypePropertyDto>,
    },
    AnytypeObjectsSearch {
        objects: Vec<AnytypeObjectDto>,
    },
    AnytypeObjectDetail {
        object: AnytypeObjectDto,
    },
    AnytypeSpaceImported {
        summary: AnytypeImportSummary,
    },
}

#[derive(Default)]
pub struct McpToolRegistry {
    receipts: HashMap<ObjectId, ObjectDoc>,
}

impl McpToolRegistry {
    pub fn new() -> Self {
        Self {
            receipts: HashMap::new(),
        }
    }

    pub fn register_receipt_fixture(&mut self, receipt_doc: ObjectDoc) {
        self.receipts.insert(receipt_doc.id.clone(), receipt_doc);
    }

    pub fn dispatch(
        &self,
        agent: &RuntimeAgent,
        call: &McpToolCall,
    ) -> Result<McpToolOutcome, CentralAgentError> {
        let tool_name = call.tool_name();
        if !agent
            .properties
            .mcp_tool_grants
            .iter()
            .any(|g| g == tool_name || g == "*")
        {
            return Err(CentralAgentError::UnauthorizedToolCall {
                agent_id: agent.properties.agent_id.clone(),
                tool: tool_name.to_string(),
            });
        }

        match call {
            McpToolCall::QueryView { view_id, space_id } => {
                if !agent.properties.scoped_spaces.contains(space_id) {
                    return Err(CentralAgentError::UnauthorizedSpaceScope(space_id.clone()));
                }
                Ok(McpToolOutcome::ViewSummary {
                    view_id: view_id.clone(),
                    matched_count: 1,
                })
            }
            McpToolCall::CreateTask {
                space_id,
                title,
                status,
                priority,
            } => {
                if !agent.properties.scoped_spaces.contains(space_id) {
                    return Err(CentralAgentError::UnauthorizedSpaceScope(space_id.clone()));
                }
                let mut task = ObjectDoc::new(
                    format!("task-{}", Uuid::new_v4()),
                    space_id.clone(),
                    ObjectType::Task,
                    Visibility::Private,
                );
                task.public_properties
                    .insert("title".to_string(), PropertyValue::Text(title.clone()));
                task.public_properties
                    .insert("status".to_string(), PropertyValue::Select(status.clone()));
                task.public_properties.insert(
                    "priority".to_string(),
                    PropertyValue::Select(priority.clone()),
                );
                Ok(McpToolOutcome::TaskCreated { task_doc: task })
            }
            McpToolCall::InspectReceipt { receipt_object_id } => {
                let doc = self.receipts.get(receipt_object_id);
                let merchant = doc
                    .and_then(|d| d.public_properties.get("merchant"))
                    .and_then(PropertyValue::as_text)
                    .unwrap_or("Unknown Merchant")
                    .to_string();
                let total_cents = doc
                    .and_then(|d| d.public_properties.get("total_cents"))
                    .and_then(PropertyValue::as_number)
                    .unwrap_or(0.0) as i64;
                let scan_cid = match doc.and_then(|d| d.public_properties.get("scan_cid")) {
                    Some(PropertyValue::CidAttachment(cid)) => cid.to_string(),
                    _ => String::new(),
                };
                Ok(McpToolOutcome::ReceiptInspection {
                    receipt_id: receipt_object_id.clone(),
                    merchant,
                    total_cents,
                    scan_cid,
                })
            }
            McpToolCall::MediateCrdtConflict { conflict } => {
                let prompt = build_conflict_resolution_prompt(conflict);
                Ok(McpToolOutcome::ConflictMediationPrompt {
                    object_id: conflict.object_id.clone(),
                    property_key: conflict.property_key.clone(),
                    user_prompt: prompt,
                    candidate_options: conflict.branches.clone(),
                })
            }
            McpToolCall::AnytypeListSpaces
            | McpToolCall::AnytypeListTypes { .. }
            | McpToolCall::AnytypeListProperties { .. }
            | McpToolCall::AnytypeSearchObjects { .. }
            | McpToolCall::AnytypeGetObject { .. }
            | McpToolCall::AnytypeImportSpaceToCentral { .. } => {
                Err(CentralAgentError::UnknownTool(
                    "use dispatch_anytype_mcp() for async Anytype Local API & MCP bridge calls"
                        .into(),
                ))
            }
        }
    }

    /// Dispatches an Anytype Local API / MCP tool call (`anytype_*`) with agent capability checks.
    pub async fn dispatch_anytype_mcp(
        &self,
        agent: &RuntimeAgent,
        call: &McpToolCall,
        anytype_client: &AnytypeLocalClient,
        indexer: Option<&SqliteIndexer>,
    ) -> Result<McpToolOutcome, CentralAgentError> {
        let tool_name = call.tool_name();
        if !agent
            .properties
            .mcp_tool_grants
            .iter()
            .any(|g| g == tool_name || g == "*")
        {
            return Err(CentralAgentError::UnauthorizedToolCall {
                agent_id: agent.properties.agent_id.clone(),
                tool: tool_name.to_string(),
            });
        }

        let bridge_call = match call {
            McpToolCall::AnytypeListSpaces => AnytypeMcpToolCall::AnytypeListSpaces,
            McpToolCall::AnytypeListTypes { space_id } => AnytypeMcpToolCall::AnytypeListTypes {
                space_id: space_id.clone(),
            },
            McpToolCall::AnytypeListProperties { space_id } => {
                AnytypeMcpToolCall::AnytypeListProperties {
                    space_id: space_id.clone(),
                }
            }
            McpToolCall::AnytypeSearchObjects {
                space_id,
                query,
                types,
                limit,
            } => AnytypeMcpToolCall::AnytypeSearchObjects {
                space_id: space_id.clone(),
                query: query.clone(),
                types: types.clone(),
                limit: *limit,
            },
            McpToolCall::AnytypeGetObject {
                space_id,
                object_id,
            } => AnytypeMcpToolCall::AnytypeGetObject {
                space_id: space_id.clone(),
                object_id: object_id.clone(),
            },
            McpToolCall::AnytypeImportSpaceToCentral { space_id } => {
                AnytypeMcpToolCall::AnytypeImportSpaceToCentral {
                    space_id: space_id.clone(),
                }
            }
            other => {
                return self.dispatch(agent, other);
            }
        };

        let outcome = anytype_client
            .execute_mcp_tool(&bridge_call, indexer)
            .await?;
        Ok(match outcome {
            AnytypeMcpToolOutcome::SpacesList { spaces } => {
                McpToolOutcome::AnytypeSpaces { spaces }
            }
            AnytypeMcpToolOutcome::TypesList { types } => McpToolOutcome::AnytypeTypes { types },
            AnytypeMcpToolOutcome::PropertiesList { properties } => {
                McpToolOutcome::AnytypeProperties { properties }
            }
            AnytypeMcpToolOutcome::ObjectsSearchResults { objects } => {
                McpToolOutcome::AnytypeObjectsSearch { objects }
            }
            AnytypeMcpToolOutcome::ObjectDetail { object } => {
                McpToolOutcome::AnytypeObjectDetail { object }
            }
            AnytypeMcpToolOutcome::SpaceImported { summary } => {
                McpToolOutcome::AnytypeSpaceImported { summary }
            }
        })
    }
}

/// Generates a deterministic Central agent conflict resolution prompt when a `MultiValueConflict` occurs.
pub fn build_conflict_resolution_prompt(conflict: &ConflictNotification) -> String {
    let formatted_branches: Vec<String> = conflict
        .branches
        .iter()
        .enumerate()
        .map(|(i, val)| {
            let rendered = match val {
                PropertyValue::Text(s) | PropertyValue::Select(s) => s.clone(),
                PropertyValue::Number(n) => n.to_string(),
                PropertyValue::Boolean(b) => b.to_string(),
                other => serde_json::to_string(other).unwrap_or_default(),
            };
            format!("Option {}: {}", i + 1, rendered)
        })
        .collect();

    format!(
        "Central agent conflict mediator: Concurrent offline edits detected on object '{}' property '{}' ({} branches: [{}]). Please select a winning value or ask Central agent to synthesize a merged field.",
        conflict.object_id,
        conflict.property_key,
        conflict.branches.len(),
        formatted_branches.join(" | ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::types::{AgentProperties, InferenceRoutePreference};
    use crate::memory::DEFAULT_EMBEDDING_DIM;
    use conn_anytype_mcp::{spawn_mock_anytype_server, MockAnytypeServerState};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockDualBackend;

    #[async_trait]
    impl DualInferenceBackend for MockDualBackend {
        async fn infer_local_gguf(
            &self,
            model_id: &str,
            request: &InferenceRequest,
        ) -> Result<InferenceResponse, CentralAgentError> {
            Ok(InferenceResponse {
                routed_to: InferenceTarget::LocalGguf {
                    model_id: model_id.to_string(),
                },
                output_text: format!("Local GGUF handled: {}", request.user_prompt),
                suggested_tool_call: None,
            })
        }

        async fn infer_cloud_rig(
            &self,
            model_id: &str,
            request: &InferenceRequest,
        ) -> Result<InferenceResponse, CentralAgentError> {
            Ok(InferenceResponse {
                routed_to: InferenceTarget::CloudApi {
                    model_id: model_id.to_string(),
                },
                output_text: format!("Cloud API handled: {}", request.user_prompt),
                suggested_tool_call: None,
            })
        }
    }

    #[tokio::test]
    async fn test_agent_as_object_dual_routing_procedural_memory_and_mcp_conflict_mediation() {
        // 1. Instantiate RuntimeAgent from a `system/agent` ObjectDoc
        let mut agent_doc = ObjectDoc::new(
            "agent-central-core",
            "space-personal",
            ObjectType::Agent,
            Visibility::Private,
        );
        agent_doc.public_properties.insert(
            "name".to_string(),
            PropertyValue::Text("Central Sovereign Assistant".to_string()),
        );
        agent_doc.public_properties.insert(
            "system_prompt".to_string(),
            PropertyValue::Text(
                "You are Central agent, guardian of the local-first vault.".to_string(),
            ),
        );
        agent_doc.public_properties.insert(
            "routing_preference".to_string(),
            PropertyValue::Select("hybrid_cloud_first".to_string()),
        );

        let agent = RuntimeAgent::from_agent_object(&agent_doc).unwrap();
        assert_eq!(agent.properties.name, "Central Sovereign Assistant");

        // 2. Verify Dual Inference Routing (Cloud by default for HybridCloudFirst, but forced Local when touching private properties)
        let router = DualInferenceRouter::new(MockDualBackend);
        let public_req = InferenceRequest {
            system_prompt: agent.properties.system_prompt.clone(),
            user_prompt: "Summarize public tasks".to_string(),
            temperature: 0.2,
            touches_private_properties: false,
        };
        let pub_resp = router.route(&agent, &public_req).await.unwrap();
        assert!(matches!(
            pub_resp.routed_to,
            InferenceTarget::CloudApi { .. }
        ));

        let private_req = InferenceRequest {
            system_prompt: agent.properties.system_prompt.clone(),
            user_prompt: "Analyze private 1099 SSN/EIN notes".to_string(),
            temperature: 0.1,
            touches_private_properties: true,
        };
        let priv_resp = router.route(&agent, &private_req).await.unwrap();
        assert!(matches!(
            priv_resp.routed_to,
            InferenceTarget::LocalGguf { .. }
        ));

        // 3. Verify Procedural Memory storing and recalling workflow Note objects via i8 vector store
        let mut proc_mem = ProceduralMemory::new();
        let emb = vec![0.5_f32; DEFAULT_EMBEDDING_DIM];
        let note = proc_mem
            .store_workflow_note(
                &agent,
                &"space-personal".to_string(),
                "Monthly 1099 Reconciliation",
                "1. Ingest SimpleFIN feed\n2. Match receipts\n3. Export Schedule C",
                &emb,
            )
            .unwrap();
        assert_eq!(note.object_type, ObjectType::Note);

        let recalled = proc_mem.recall_workflows(&agent, &emb, 1).unwrap();
        assert_eq!(recalled.len(), 1);
        assert_eq!(recalled[0].0.id, note.id);

        // 4. Verify MCP Tool serialization & automated CRDT conflict resolution prompt
        let conflict = ConflictNotification {
            object_id: "person-1".to_string(),
            property_key: "phone".to_string(),
            is_private: true,
            branches: vec![
                PropertyValue::Text("+1-303-555-0100".to_string()),
                PropertyValue::Text("+1-720-555-0199".to_string()),
            ],
        };
        let call = McpToolCall::MediateCrdtConflict { conflict };
        let serialized_call = serde_json::to_string(&call).unwrap();
        let deserialized_call: McpToolCall = serde_json::from_str(&serialized_call).unwrap();
        assert_eq!(call, deserialized_call);

        let registry = McpToolRegistry::new();
        let outcome = registry.dispatch(&agent, &deserialized_call).unwrap();
        match outcome {
            McpToolOutcome::ConflictMediationPrompt {
                object_id,
                property_key,
                user_prompt,
                candidate_options,
            } => {
                assert_eq!(object_id, "person-1");
                assert_eq!(property_key, "phone");
                assert_eq!(candidate_options.len(), 2);
                assert!(user_prompt.contains("+1-303-555-0100"));
                assert!(user_prompt.contains("+1-720-555-0199"));
            }
            other => panic!("unexpected MCP outcome: {other:?}"),
        }

        // 5. Verify Central agent dispatching `anytype_import_space_to_central` via McpToolRegistry
        let base_url = spawn_mock_anytype_server(MockAnytypeServerState::powerline_fixture())
            .await
            .unwrap();
        let client =
            AnytypeLocalClient::new(base_url).with_api_key("anytype-local-bearer-key-powerline");
        let indexer = SqliteIndexer::open_in_memory().unwrap();
        let import_call = McpToolCall::AnytypeImportSpaceToCentral {
            space_id: "space-powerline".to_string(),
        };
        let import_res = registry
            .dispatch_anytype_mcp(&agent, &import_call, &client, Some(&indexer))
            .await
            .unwrap();
        match import_res {
            McpToolOutcome::AnytypeSpaceImported { summary } => {
                assert_eq!(summary.space_name, "Powerline");
                assert_eq!(summary.imported_objects_count, 5);
            }
            other => panic!("unexpected Anytype MCP outcome: {other:?}"),
        }
    }

    fn route_request(touches_private_properties: bool) -> InferenceRequest {
        InferenceRequest {
            system_prompt: "You are Central agent.".into(),
            user_prompt: "Summarize the open object".into(),
            temperature: 0.2,
            touches_private_properties,
        }
    }

    fn agent_fixture(route: InferenceRoutePreference) -> RuntimeAgent {
        RuntimeAgent {
            properties: AgentProperties {
                agent_id: "agent-central".into(),
                name: "Central agent".into(),
                system_prompt: "You are Central agent.".into(),
                routing_preference: route,
                local_model_id: "hermes-3-llama-3.1-8b.Q4_K_M.gguf".into(),
                cloud_model_id: "gemini-2.5-flash".into(),
                temperature: 0.2,
                mcp_tool_grants: Vec::new(),
                scoped_spaces: vec!["space-personal".into()],
                active_thread_ids: Vec::new(),
            },
        }
    }

    struct ProbeBackend {
        fail_local: bool,
        fail_cloud: bool,
        local_calls: AtomicUsize,
        cloud_calls: AtomicUsize,
    }

    impl ProbeBackend {
        fn new(fail_local: bool, fail_cloud: bool) -> Self {
            Self {
                fail_local,
                fail_cloud,
                local_calls: AtomicUsize::new(0),
                cloud_calls: AtomicUsize::new(0),
            }
        }

        fn local_calls(&self) -> usize {
            self.local_calls.load(Ordering::SeqCst)
        }

        fn cloud_calls(&self) -> usize {
            self.cloud_calls.load(Ordering::SeqCst)
        }
    }

    #[async_trait]
    impl DualInferenceBackend for ProbeBackend {
        async fn infer_local_gguf(
            &self,
            model_id: &str,
            _request: &InferenceRequest,
        ) -> Result<InferenceResponse, CentralAgentError> {
            self.local_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_local {
                return Err(CentralAgentError::InferenceFailure(
                    "local gguf unavailable".into(),
                ));
            }
            Ok(InferenceResponse {
                routed_to: InferenceTarget::LocalGguf {
                    model_id: model_id.to_string(),
                },
                output_text: "local".into(),
                suggested_tool_call: None,
            })
        }

        async fn infer_cloud_rig(
            &self,
            model_id: &str,
            _request: &InferenceRequest,
        ) -> Result<InferenceResponse, CentralAgentError> {
            self.cloud_calls.fetch_add(1, Ordering::SeqCst);
            if self.fail_cloud {
                return Err(CentralAgentError::InferenceFailure(
                    "cloud api unavailable".into(),
                ));
            }
            Ok(InferenceResponse {
                routed_to: InferenceTarget::CloudApi {
                    model_id: model_id.to_string(),
                },
                output_text: "cloud".into(),
                suggested_tool_call: None,
            })
        }
    }

    /// Dewey: `AGT.RTR.210.201.COR` — route between local GGUF and a cloud API.
    /// Uses the `DualInferenceBackend` trait only; no llama.cpp or rig runtime.
    #[tokio::test]
    async fn agt_rtr_210_201_route_between_local_gguf_and_cloud_api() {
        let local_only = DualInferenceRouter::new(ProbeBackend::new(false, false));
        let local = local_only
            .route(
                &agent_fixture(InferenceRoutePreference::LocalOnly),
                &route_request(false),
            )
            .await
            .unwrap();
        assert!(matches!(
            local.routed_to,
            InferenceTarget::LocalGguf { ref model_id } if model_id == "hermes-3-llama-3.1-8b.Q4_K_M.gguf"
        ));
        assert_eq!(local_only.backend.cloud_calls(), 0);

        let cloud_only = DualInferenceRouter::new(ProbeBackend::new(false, false));
        let cloud = cloud_only
            .route(
                &agent_fixture(InferenceRoutePreference::CloudOnly),
                &route_request(true),
            )
            .await
            .unwrap();
        assert!(matches!(
            cloud.routed_to,
            InferenceTarget::CloudApi { ref model_id } if model_id == "gemini-2.5-flash"
        ));
        assert_eq!(cloud_only.backend.local_calls(), 0);

        let local_miss = DualInferenceRouter::new(ProbeBackend::new(true, false));
        let fallback = local_miss
            .route(
                &agent_fixture(InferenceRoutePreference::HybridLocalFirst),
                &route_request(false),
            )
            .await
            .unwrap();
        assert!(matches!(
            fallback.routed_to,
            InferenceTarget::CloudApi { .. }
        ));
        assert_eq!(local_miss.backend.local_calls(), 1);
        assert_eq!(local_miss.backend.cloud_calls(), 1);

        let cloud_miss = DualInferenceRouter::new(ProbeBackend::new(false, true));
        let local_fallback = cloud_miss
            .route(
                &agent_fixture(InferenceRoutePreference::HybridCloudFirst),
                &route_request(false),
            )
            .await
            .unwrap();
        assert!(matches!(
            local_fallback.routed_to,
            InferenceTarget::LocalGguf { .. }
        ));
        assert_eq!(cloud_miss.backend.cloud_calls(), 1);
        assert_eq!(cloud_miss.backend.local_calls(), 1);

        let private_guard = DualInferenceRouter::new(ProbeBackend::new(false, false));
        let private_local = private_guard
            .route(
                &agent_fixture(InferenceRoutePreference::HybridCloudFirst),
                &route_request(true),
            )
            .await
            .unwrap();
        assert!(matches!(
            private_local.routed_to,
            InferenceTarget::LocalGguf { .. }
        ));
        assert_eq!(private_guard.backend.cloud_calls(), 0);

        let no_cloud_fallback = DualInferenceRouter::new(ProbeBackend::new(true, false));
        let stuck_local = no_cloud_fallback
            .route(
                &agent_fixture(InferenceRoutePreference::LocalOnly),
                &route_request(false),
            )
            .await;
        assert!(stuck_local.is_err());
        assert_eq!(no_cloud_fallback.backend.cloud_calls(), 0);
    }

    #[test]
    fn test_gemini_cloud_config_diagnostics_and_endpoint_normalization() {
        // 1. Missing API key returns clear diagnostic pointing to Cloud Environment Secrets
        let missing_key = GeminiCloudConfig::validate_strict(None, None, None);
        assert!(missing_key.is_err());
        let missing_msg = missing_key.unwrap_err().to_string();
        assert!(missing_msg.contains("Missing GEMINI_API_KEY"));
        assert!(missing_msg.contains("6120b744-ce51-11f1-89ee-7aa6f0729b11"));

        // 2. Passing aistudio.google.com in strict mode returns HTTP 302 diagnostic error
        let bad_host = GeminiCloudConfig::validate_strict(
            Some("AIzaSyDummyTestKey"),
            Some("gemini-2.5-flash"),
            Some("https://aistudio.google.com/v1beta"),
        );
        assert!(bad_host.is_err());
        let bad_host_msg = bad_host.unwrap_err().to_string();
        assert!(bad_host_msg.contains("aistudio.google.com is the web console UI"));
        assert!(bad_host_msg.contains("https://generativelanguage.googleapis.com/v1beta"));

        // 3. Auto-normalization mode rewrites aistudio.google.com to generativelanguage.googleapis.com/v1beta
        let normalized = GeminiCloudConfig::validate_with_auto_normalized_url(
            Some("AIzaSyDummyTestKey"),
            Some("gemini-2.5-flash"),
            Some("https://aistudio.google.com/apikey"),
        )
        .unwrap();
        assert_eq!(normalized.base_url, DEFAULT_GEMINI_API_BASE_URL);
        assert_eq!(
            normalized.generate_content_endpoint(),
            "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent"
        );

        // 4. Retired gemini-1.5-* model slugs fail fast with clear upgrade guidance
        let retired_model = GeminiCloudConfig::validate_strict(
            Some("AIzaSyDummyTestKey"),
            Some("gemini-1.5-flash"),
            None,
        );
        assert!(retired_model.is_err());
        assert!(retired_model
            .unwrap_err()
            .to_string()
            .contains("Deprecated Gemini model 'gemini-1.5-flash' is retired"));
    }
}
