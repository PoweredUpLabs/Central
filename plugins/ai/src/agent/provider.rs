//! Unified provider trait and registry (`AGT.RTR.210.202.COR`).

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::agent::presets::{cloud_preset_by_id, CloudPreset};
use crate::agent::runtime::{LocalRuntime, RuntimeRegistry};

/// Wire format for HTTP adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ProviderWire {
    OpenAiCompat,
    Anthropic,
    Gemini,
    /// One-shot CLI fallback (`AGT.RTR.210.504.COR`): built from a launch template, not a URL.
    OneShotCli,
}

/// Tier names match the issue spec exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ProviderTier {
    Local,
    PrivateRemote,
    PublicRemote,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    CloudPreset,
    LocalRuntime,
    Custom,
}

/// One row in the provider card: cloud preset, detected local runtime, or custom URL.
#[derive(Debug, Clone)]
pub struct ProviderEntry {
    pub id: String,
    pub display_name: String,
    pub wire: ProviderWire,
    pub base_url: String,
    pub tier: ProviderTier,
    pub kind: ProviderKind,
    pub requires_api_key: bool,
    pub default_models: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ProviderConnection {
    pub entry: ProviderEntry,
    pub api_key: Option<String>,
    pub model: String,
}

#[derive(Debug, Clone, Default)]
pub struct ProviderCapabilities {
    pub streaming: bool,
    pub tools: bool,
}

#[derive(Debug, Clone)]
pub struct ProviderRequest {
    pub messages: Vec<ChatMessage>,
    pub tools: Option<Vec<Value>>,
}

/// A tool call the model asked for, as the loop carries it between rounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallRef {
    pub id: String,
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    /// Tool calls the assistant made this round (`AGT.RTR.210.503.COR`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCallRef>,
    /// On a tool result (role `tool`): the call it answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    pub fn new(role: &str, content: impl Into<String>) -> Self {
        Self {
            role: role.to_string(),
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self::new("user", content)
    }

    pub fn assistant_calls(content: impl Into<String>, calls: Vec<ToolCallRef>) -> Self {
        Self {
            tool_calls: calls,
            ..Self::new("assistant", content)
        }
    }

    pub fn tool_result(call_id: &str, content: impl Into<String>) -> Self {
        Self {
            tool_call_id: Some(call_id.to_string()),
            ..Self::new("tool", content)
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProviderUsage {
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ProviderEvent {
    TextDelta(String),
    ToolCall {
        id: String,
        name: String,
        arguments: Value,
    },
    Done {
        usage: ProviderUsage,
    },
    Error(String),
    Cancelled,
}

pub struct ProviderStream {
    pub events: std::vec::IntoIter<ProviderEvent>,
}

impl ProviderStream {
    pub fn from_events(events: Vec<ProviderEvent>) -> Self {
        Self {
            events: events.into_iter(),
        }
    }

    pub fn collect(mut self) -> Vec<ProviderEvent> {
        self.events.by_ref().collect()
    }
}

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("{0}")]
    Message(String),
    #[error("unsupported wire format")]
    UnsupportedWire,
}

/// Streaming chat adapter (cloud or local endpoint).
pub trait AgentProvider: Send + Sync {
    fn wire(&self) -> ProviderWire;
    fn capabilities(&self) -> ProviderCapabilities;
    fn start(&self, request: ProviderRequest) -> Result<ProviderStream, ProviderError>;
    fn cancel(&self);
}

/// Merges cloud presets with local runtimes for the provider card.
#[derive(Default)]
pub struct ProviderRegistry {
    runtimes: RuntimeRegistry,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_builtins() -> Self {
        let mut reg = Self::new();
        reg.runtimes = RuntimeRegistry::with_builtins();
        reg
    }

    pub fn runtime_registry_mut(&mut self) -> &mut RuntimeRegistry {
        &mut self.runtimes
    }

    pub fn register_runtime(&mut self, runtime: Arc<dyn LocalRuntime>) {
        self.runtimes.register(runtime);
    }

    pub fn entries(&self) -> Vec<ProviderEntry> {
        let mut out: Vec<ProviderEntry> = crate::agent::presets::all_cloud_presets()
            .iter()
            .filter(|p| p.id != "custom")
            .map(preset_to_entry)
            .collect();
        for rt in self.runtimes.all() {
            if !rt.detect() {
                continue;
            }
            out.push(ProviderEntry {
                default_models: rt
                    .list_models()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|m| m.id)
                    .collect(),
                ..runtime_to_entry(rt.as_ref())
            });
        }
        out.sort_by(|a, b| a.display_name.cmp(&b.display_name));
        out
    }

    pub fn entry_for_preset(id: &str) -> Option<ProviderEntry> {
        cloud_preset_by_id(id).map(preset_to_entry)
    }

    /// The entry an agent's `provider` names: a cloud preset, or a built-in local runtime
    /// as `runtime:<id>`. Doesn't check that the runtime is up; the call says so itself.
    pub fn entry_for_agent(id: &str) -> Option<ProviderEntry> {
        let Some(runtime) = id.strip_prefix(RUNTIME_PREFIX) else {
            return Self::entry_for_preset(id);
        };
        RuntimeRegistry::with_builtins()
            .all()
            .iter()
            .find(|rt| rt.id() == runtime)
            .map(|rt| runtime_to_entry(rt.as_ref()))
    }
}

/// Provider ids of local runtimes start with this.
pub const RUNTIME_PREFIX: &str = "runtime:";

fn runtime_to_entry(rt: &dyn LocalRuntime) -> ProviderEntry {
    let ep = rt.endpoint();
    ProviderEntry {
        id: format!("{RUNTIME_PREFIX}{}", rt.id()),
        display_name: format!("{} (local)", rt.display_name()),
        wire: ep.provider_api,
        base_url: ep.base_url,
        tier: ProviderTier::Local,
        kind: ProviderKind::LocalRuntime,
        requires_api_key: false,
        default_models: Vec::new(),
    }
}

/// Builds a chat adapter for a connection (preset, runtime endpoint, or custom URL).
pub fn build_provider(
    connection: &ProviderConnection,
) -> Result<Box<dyn AgentProvider>, ProviderError> {
    use crate::agent::anthropic::AnthropicAdapter;
    use crate::agent::gemini::GeminiAdapter;
    use crate::agent::openai_compat::OpenAiCompatAdapter;
    use crate::agent::presets::{cloud_preset_by_id, AuthHeaderStyle};

    let preset_auth = if connection.entry.id.starts_with(RUNTIME_PREFIX) {
        AuthHeaderStyle::Bearer
    } else if let Some(p) = cloud_preset_by_id(&connection.entry.id) {
        p.auth
    } else {
        AuthHeaderStyle::Bearer
    };

    match connection.entry.wire {
        ProviderWire::OpenAiCompat => Ok(Box::new(OpenAiCompatAdapter::new(
            &connection.entry.base_url,
            connection.api_key.clone(),
            &connection.model,
            preset_auth,
        ))),
        ProviderWire::Anthropic => {
            let key = connection
                .api_key
                .clone()
                .ok_or_else(|| ProviderError::Message("Anthropic requires an API key".into()))?;
            Ok(Box::new(AnthropicAdapter::new(
                &connection.entry.base_url,
                key,
                &connection.model,
            )))
        }
        ProviderWire::Gemini => {
            let key = connection
                .api_key
                .clone()
                .ok_or_else(|| ProviderError::Message("Gemini requires an API key".into()))?;
            Ok(Box::new(GeminiAdapter::new(
                &connection.entry.base_url,
                key,
                &connection.model,
            )))
        }
        ProviderWire::OneShotCli => Err(ProviderError::UnsupportedWire),
        #[allow(unreachable_patterns)]
        _ => Err(ProviderError::UnsupportedWire),
    }
}

fn preset_to_entry(p: &CloudPreset) -> ProviderEntry {
    ProviderEntry {
        id: p.id.to_string(),
        display_name: p.display_name.to_string(),
        wire: p.wire,
        base_url: p.base_url.to_string(),
        tier: p.tier,
        kind: ProviderKind::CloudPreset,
        requires_api_key: p.requires_api_key,
        default_models: p.default_models.iter().map(|s| (*s).to_string()).collect(),
    }
}
