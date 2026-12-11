//! Local model runtime registration seam for AI plugins (`AGT.RTR.210.203.COR`).
//!
//! Third-party plugins implement [`ContributedLocalRuntime`] and expose it through
//! [`super::Plugin::contributed_local_runtime`]. The AI crate adapts it into its own
//! [`LocalRuntime`](../../extensions/ai-hub/src/agent/runtime/mod.rs) registry.

use serde::{Deserialize, Serialize};

/// Provider wire kind (mirrors the AI crate; kept SDK-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ContributedProviderApi {
    OpenAiCompat,
    Anthropic,
    Gemini,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ContributedRuntimeHealth {
    Unknown,
    Healthy,
    Unreachable,
    Degraded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributedModel {
    pub id: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributedRuntimeEndpoint {
    pub base_url: String,
    pub provider_api: ContributedProviderApi,
}

/// Runtime a plugin adds without modifying the AI crate.
pub trait ContributedLocalRuntime: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn detect(&self) -> bool;
    fn health(&self) -> ContributedRuntimeHealth;
    fn list_models(&self) -> Result<Vec<ContributedModel>, String>;
    fn endpoint(&self) -> ContributedRuntimeEndpoint;
    fn start(&self) -> Result<(), &'static str> {
        Err("not supported")
    }
    fn stop(&self) -> Result<(), &'static str> {
        Err("not supported")
    }
}
