//! In-process MCP tool surface over the same vault query path as HTTP.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use db_core::{LocalApiKey, LocalApiKeyAccess, VaultManager};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::routes;

/// Tool names exposed by Central MCP (shape reference only — not copied from anytype-mcp).
pub const MCP_TOOL_NAMES: &[&str] = &[
    "list_spaces",
    "search",
    "get_object",
    "create_object",
    "update_properties",
    "list_views",
    "query_view",
];

#[derive(Clone)]
pub struct McpService {
    vault: Arc<Mutex<VaultManager>>,
    /// Optional key used when the client has already paired; tests inject one.
    session_key: Arc<Mutex<Option<LocalApiKey>>>,
}

impl McpService {
    pub fn new(vault: Arc<Mutex<VaultManager>>) -> Self {
        Self {
            vault,
            session_key: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_session_key(&self, key: LocalApiKey) {
        *self.session_key.lock().unwrap_or_else(|p| p.into_inner()) = Some(key);
    }

    pub fn tool_names(&self) -> &'static [&'static str] {
        MCP_TOOL_NAMES
    }

    pub fn tools_list_json(&self) -> Value {
        let tools: Vec<Value> = MCP_TOOL_NAMES
            .iter()
            .map(|name| {
                json!({
                    "name": name,
                    "description": format!("Central vault tool: {name}"),
                    "inputSchema": { "type": "object" },
                })
            })
            .collect();
        json!({ "tools": tools })
    }

    pub fn call_tool(&self, name: &str, arguments: Value) -> Result<Value, String> {
        let vault = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        let key = {
            let guard = self.session_key.lock().unwrap_or_else(|p| p.into_inner());
            guard.clone().ok_or_else(|| {
                "MCP session has no API key; pair via the local HTTP API first".to_string()
            })?
        };
        match name {
            "list_spaces" => {
                let rows = routes::list_spaces_for_key(&vault, &key)?;
                Ok(json!({ "spaces": rows }))
            }
            "search" => {
                let q = arguments
                    .get("query")
                    .or_else(|| arguments.get("q"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let rows = routes::search_for_key(&vault, &key, q)?;
                Ok(json!({ "hits": rows }))
            }
            "get_object" => {
                let id = arg_str(&arguments, "object_id")?;
                routes::get_object_for_key(&vault, &key, id)
            }
            "create_object" => {
                let space_id = arg_str(&arguments, "space_id")?;
                let object_type = arguments
                    .get("object_type")
                    .and_then(Value::as_str)
                    .unwrap_or("page");
                let title = arguments.get("title").and_then(Value::as_str).unwrap_or("");
                routes::create_object_for_key(&vault, &key, space_id, object_type, title)
            }
            "update_properties" => {
                let id = arg_str(&arguments, "object_id")?;
                let props = arguments
                    .get("properties")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                let map: BTreeMap<String, Value> =
                    serde_json::from_value(props).map_err(|e| e.to_string())?;
                routes::update_properties_for_key(&vault, &key, id, &map)
            }
            "list_views" => {
                let space_id = arg_str(&arguments, "space_id")?;
                let rows = routes::list_views_for_key(&vault, &key, space_id)?;
                Ok(json!({ "views": rows }))
            }
            "query_view" => {
                let view_id = arg_str(&arguments, "view_id")?;
                routes::query_view_for_key(&vault, &key, view_id)
            }
            other => Err(format!("unknown tool: {other}")),
        }
    }

    /// Issue a temporary owner-scoped key for in-process MCP (same process as local API).
    pub fn ensure_owner_session_key(&self) -> Result<LocalApiKey, String> {
        let mut guard = self.session_key.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(key) = guard.clone() {
            return Ok(key);
        }
        let vault = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        let spaces = vault.list_spaces().map_err(|e| e.to_string())?;
        let space_ids: Vec<String> = spaces.into_iter().map(|s| s.space_id).collect();
        if space_ids.is_empty() {
            return Err("no spaces for MCP session key".into());
        }
        let issued = vault
            .create_local_api_key(&space_ids, LocalApiKeyAccess::ReadWrite)
            .map_err(|e| e.to_string())?;
        let stored = vault
            .get_local_api_key(&issued.key_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "missing key after create".to_string())?;
        // Session keeps the stored (hashed) record for capability; HTTP clients use raw.
        // For MCP in-process calls we authenticate via the returned raw by re-wrapping.
        let session = LocalApiKey {
            key_id: stored.key_id,
            // Keep hashed form for display; capability uses space_ids/access only.
            token: stored.token,
            space_ids: stored.space_ids,
            access: stored.access,
            created_at: stored.created_at,
        };
        *guard = Some(session.clone());
        let _ = issued;
        Ok(session)
    }
}

fn arg_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument {key}"))
}

#[derive(Debug, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: &'static str,
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Value>,
}

impl McpService {
    pub fn handle_jsonrpc(&self, req: JsonRpcRequest) -> JsonRpcResponse {
        let id = req.id.clone();
        let result = match req.method.as_str() {
            "tools/list" => Ok(self.tools_list_json()),
            "tools/call" => {
                let name = req.params.get("name").and_then(Value::as_str).unwrap_or("");
                let arguments = req
                    .params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                self.call_tool(name, arguments)
            }
            other => Err(format!("unsupported method {other}")),
        };
        match result {
            Ok(value) => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: Some(value),
                error: None,
            },
            Err(msg) => JsonRpcResponse {
                jsonrpc: "2.0",
                id,
                result: None,
                error: Some(json!({ "code": -32000, "message": msg })),
            },
        }
    }
}
