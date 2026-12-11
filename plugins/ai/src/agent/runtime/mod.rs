//! Local model runtime plugins (`AGT.RTR.210.203.COR`).

mod http_util;
mod llama_cpp;
mod lm_studio;
mod ollama;
mod plugin;
mod registry;

pub use llama_cpp::LlamaCppRuntime;
pub use lm_studio::LmStudioRuntime;
pub use ollama::OllamaRuntime;
pub use plugin::PluginLocalRuntimeAdapter;
pub use registry::RuntimeRegistry;

use crate::agent::provider::ProviderWire;

#[derive(Debug, Clone)]
pub struct LocalModel {
    pub id: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LocalRuntimeHealth {
    Unknown,
    Healthy,
    Unreachable,
    Degraded,
}

#[derive(Debug, Clone)]
pub struct LocalRuntimeEndpoint {
    pub base_url: String,
    pub provider_api: ProviderWire,
}

#[derive(Debug, thiserror::Error)]
pub enum LocalRuntimeError {
    #[error("{0}")]
    Http(String),
    #[error("not supported")]
    NotSupported,
}

/// Detect, health, models, and endpoint for a loopback inference server.
pub trait LocalRuntime: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn detect(&self) -> bool;
    fn health(&self) -> LocalRuntimeHealth;
    fn list_models(&self) -> Result<Vec<LocalModel>, LocalRuntimeError>;
    fn endpoint(&self) -> LocalRuntimeEndpoint;
    fn start(&self) -> Result<(), LocalRuntimeError> {
        Err(LocalRuntimeError::NotSupported)
    }
    fn stop(&self) -> Result<(), LocalRuntimeError> {
        Err(LocalRuntimeError::NotSupported)
    }
}
