//! Adapter from `central-plugin-sdk` contributed runtimes (`AGT.RTR.210.203.COR`).

use crate::agent::provider::ProviderWire;

use super::{
    LocalModel, LocalRuntime, LocalRuntimeEndpoint, LocalRuntimeError, LocalRuntimeHealth,
};

/// Wraps a plugin-provided runtime for [`RuntimeRegistry`].
pub struct PluginLocalRuntimeAdapter {
    inner: Box<dyn central_plugin_sdk::ContributedLocalRuntime>,
}

impl PluginLocalRuntimeAdapter {
    pub fn new(inner: Box<dyn central_plugin_sdk::ContributedLocalRuntime>) -> Self {
        Self { inner }
    }
}

impl LocalRuntime for PluginLocalRuntimeAdapter {
    fn id(&self) -> &str {
        self.inner.id()
    }

    fn display_name(&self) -> &str {
        self.inner.display_name()
    }

    fn detect(&self) -> bool {
        self.inner.detect()
    }

    fn health(&self) -> LocalRuntimeHealth {
        match self.inner.health() {
            central_plugin_sdk::ContributedRuntimeHealth::Unknown => LocalRuntimeHealth::Unknown,
            central_plugin_sdk::ContributedRuntimeHealth::Healthy => LocalRuntimeHealth::Healthy,
            central_plugin_sdk::ContributedRuntimeHealth::Unreachable => {
                LocalRuntimeHealth::Unreachable
            }
            central_plugin_sdk::ContributedRuntimeHealth::Degraded => LocalRuntimeHealth::Degraded,
            _ => LocalRuntimeHealth::Unknown,
        }
    }

    fn list_models(&self) -> Result<Vec<LocalModel>, LocalRuntimeError> {
        self.inner
            .list_models()
            .map(|rows| {
                rows.into_iter()
                    .map(|m| LocalModel {
                        id: m.id,
                        display_name: m.display_name,
                    })
                    .collect()
            })
            .map_err(|e| LocalRuntimeError::Http(e))
    }

    fn endpoint(&self) -> LocalRuntimeEndpoint {
        let ep = self.inner.endpoint();
        let provider_api = match ep.provider_api {
            central_plugin_sdk::ContributedProviderApi::OpenAiCompat => ProviderWire::OpenAiCompat,
            central_plugin_sdk::ContributedProviderApi::Anthropic => ProviderWire::Anthropic,
            central_plugin_sdk::ContributedProviderApi::Gemini => ProviderWire::Gemini,
            _ => ProviderWire::OpenAiCompat,
        };
        LocalRuntimeEndpoint {
            base_url: ep.base_url,
            provider_api,
        }
    }

    fn start(&self) -> Result<(), LocalRuntimeError> {
        self.inner
            .start()
            .map_err(|_| LocalRuntimeError::NotSupported)
    }

    fn stop(&self) -> Result<(), LocalRuntimeError> {
        self.inner
            .stop()
            .map_err(|_| LocalRuntimeError::NotSupported)
    }
}
