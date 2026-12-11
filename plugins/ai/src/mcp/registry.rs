//! Plugin MCP tools exposed on the AI server's `tools/list` and `tools/call`.

use std::sync::Arc;

use central_plugin_sdk::RegisteredMcpTool;
use serde_json::Value;

use crate::voice::app::host_ctx::with_ai_host;

/// Where the MCP server gets plugin-registered tools. Injected so tests need no process-wide host.
pub trait McpRegistry: Send + Sync {
    fn catalog(&self) -> Vec<RegisteredMcpTool>;
    fn call(&self, qualified: &str, args: Value) -> Result<Value, String>;
}

/// Default: the permission-checked AI host from [`with_ai_host`]. No host bound yet => empty catalog.
pub struct HostRegistry;

impl McpRegistry for HostRegistry {
    fn catalog(&self) -> Vec<RegisteredMcpTool> {
        with_ai_host(|host| host.mcp_catalog().unwrap_or_default()).unwrap_or_default()
    }

    fn call(&self, qualified: &str, args: Value) -> Result<Value, String> {
        let Some(result) = with_ai_host(|host| host.call_mcp(qualified, args)) else {
            return Err("plugin host is not available".into());
        };
        result.map_err(|e| e.to_string())
    }
}

/// Cheap to clone when wrapped in [`Arc`].
impl McpRegistry for Arc<dyn McpRegistry> {
    fn catalog(&self) -> Vec<RegisteredMcpTool> {
        (**self).catalog()
    }

    fn call(&self, qualified: &str, args: Value) -> Result<Value, String> {
        (**self).call(qualified, args)
    }
}
