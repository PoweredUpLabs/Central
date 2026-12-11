//! llama.cpp `llama-server` runtime (reference, `AGT.RTR.210.203.COR`).

use std::sync::Arc;

use crate::agent::provider::ProviderWire;

use super::http_util::{default_agent, probe_models};
use super::{
    LocalModel, LocalRuntime, LocalRuntimeEndpoint, LocalRuntimeError, LocalRuntimeHealth,
};

const DEFAULT_BASE: &str = "http://127.0.0.1:8080/v1";

#[derive(Debug, Clone)]
pub struct LlamaCppRuntime {
    base_url: String,
    agent: Arc<ureq::Agent>,
}

impl Default for LlamaCppRuntime {
    fn default() -> Self {
        Self::new(DEFAULT_BASE)
    }
}

impl LlamaCppRuntime {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            agent: Arc::new(default_agent()),
        }
    }
}

impl LocalRuntime for LlamaCppRuntime {
    fn id(&self) -> &str {
        "llama-cpp"
    }

    fn display_name(&self) -> &str {
        "llama.cpp (llama-server)"
    }

    fn detect(&self) -> bool {
        let (ok, _, _) = probe_models(&self.agent, &self.base_url);
        ok
    }

    fn health(&self) -> LocalRuntimeHealth {
        let (_, health, _) = probe_models(&self.agent, &self.base_url);
        health
    }

    fn list_models(&self) -> Result<Vec<LocalModel>, LocalRuntimeError> {
        let (_, _, models) = probe_models(&self.agent, &self.base_url);
        models
    }

    fn endpoint(&self) -> LocalRuntimeEndpoint {
        LocalRuntimeEndpoint {
            base_url: self.base_url.clone(),
            provider_api: ProviderWire::OpenAiCompat,
        }
    }
}
