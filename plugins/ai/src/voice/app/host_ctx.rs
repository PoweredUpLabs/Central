//! Access to the shell [`PluginHost`] from async voice turns (bound at install).

use std::sync::{Arc, OnceLock};

use central_plugin_sdk::{registry::PluginHost, Host, HostError};

static PLUGIN_HOST: OnceLock<Arc<PluginHost>> = OnceLock::new();

pub const AI_PLUGIN_ID: &str = "central-plugin-ai";

/// Called from central-shell when `central-plugin-ai` is installed.
pub fn bind_plugin_host(host: Arc<PluginHost>) {
    let _ = PLUGIN_HOST.set(host);
}

pub fn plugin_host() -> Option<Arc<PluginHost>> {
    PLUGIN_HOST.get().cloned()
}

/// Runs `f` with the permission-checked AI plugin host, when the shell has bound one.
pub fn with_ai_host<T>(f: impl FnOnce(&dyn Host) -> T) -> Option<T> {
    let host = plugin_host()?;
    Some(f(&host.host_for(AI_PLUGIN_ID)))
}
