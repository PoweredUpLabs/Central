//! Central's MCP server for outside agents (`AGT.CMD.010.*.MCP`).
//!
//! Hand-rolled JSON-RPC 2.0 over streamable HTTP (`POST /mcp`, JSON responses,
//! no SSE) on the loopback local API, plus the `central-mcp` stdio bridge.
//!
//! The gate (Powerline, Dec 11: "very strict permissions" for bring-your-own AI):
//! every request carries one API key from the pairing flow. The key fixes the
//! Spaces, tier (Local, Private remote, Public remote), named scopes and object
//! types the caller may use. Each `tools/call` is rate limited per key and
//! written to the audit log. Revoking a key in Settings blocks the next call.

pub mod bridge;
pub mod http;
pub mod registry;
pub mod schema;
pub mod tools;

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use central_plugin_sdk::EffectClass;
use db_core::{
    LocalApiAuditEntry, LocalApiKey, VaultManager, SCOPE_OBJECTS_READ, SCOPE_OBJECTS_WRITE,
};
use serde_json::{json, Value};

pub use http::router;
pub use registry::{HostRegistry, McpRegistry};
pub use schema::{tool_names, ToolDef, ToolEffect, TOOLS};

/// MCP protocol revision this server speaks.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// `serverInfo.name`.
pub const SERVER_NAME: &str = "central";
/// Default per-key limit on `tools/call`.
pub const DEFAULT_CALLS_PER_MINUTE: usize = 120;

/// JSON-RPC error codes.
pub mod codes {
    pub const PARSE: i64 = -32700;
    pub const INVALID_REQUEST: i64 = -32600;
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INVALID_PARAMS: i64 = -32602;
    /// No key, unknown key, or revoked key.
    pub const UNAUTHORIZED: i64 = -32001;
    /// Key lacks the scope for this tool.
    pub const FORBIDDEN: i64 = -32003;
    /// Too many calls in the last minute.
    pub const RATE_LIMITED: i64 = -32029;
}

/// How a request ended, for the HTTP layer's status code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    Ok,
    Unauthorized,
}

/// Shared MCP server state. Cheap to clone.
#[derive(Clone)]
pub struct McpServer {
    vault: Arc<Mutex<VaultManager>>,
    limiter: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
    calls_per_minute: usize,
    registry: Arc<dyn McpRegistry>,
}

impl McpServer {
    pub fn new(vault: Arc<Mutex<VaultManager>>) -> Self {
        Self::with_registry(vault, Arc::new(HostRegistry))
    }

    pub fn with_registry(vault: Arc<Mutex<VaultManager>>, registry: Arc<dyn McpRegistry>) -> Self {
        Self {
            vault,
            limiter: Arc::new(Mutex::new(HashMap::new())),
            calls_per_minute: DEFAULT_CALLS_PER_MINUTE,
            registry,
        }
    }

    pub fn with_rate_limit(mut self, calls_per_minute: usize) -> Self {
        self.calls_per_minute = calls_per_minute.max(1);
        self
    }

    /// Handle one JSON-RPC message with the bearer token from the request.
    /// Returns `None` for notifications (no response body).
    pub fn handle(&self, bearer: Option<&str>, message: &Value) -> (Option<Value>, Disposition) {
        let Some(obj) = message.as_object() else {
            return (
                Some(error(
                    Value::Null,
                    codes::INVALID_REQUEST,
                    "expected one JSON-RPC object",
                )),
                Disposition::Ok,
            );
        };
        let id = obj.get("id").cloned();
        let method = obj.get("method").and_then(Value::as_str).unwrap_or("");
        if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") || method.is_empty() {
            return (
                Some(error(
                    id.unwrap_or(Value::Null),
                    codes::INVALID_REQUEST,
                    "not a JSON-RPC 2.0 request",
                )),
                Disposition::Ok,
            );
        }
        let key = match self.authenticate(bearer) {
            Ok(key) => key,
            Err(msg) => {
                return (
                    id.map(|id| error(id, codes::UNAUTHORIZED, &msg)),
                    Disposition::Unauthorized,
                )
            }
        };
        // Notifications get no response.
        let Some(id) = id else {
            return (None, Disposition::Ok);
        };
        let params = obj.get("params").cloned().unwrap_or(Value::Null);
        let reply = match method {
            "initialize" => ok(id, initialize_result()),
            "ping" => ok(id, json!({})),
            "tools/list" => ok(id, tools::list(&self.registry.catalog())),
            "tools/call" => self.call_tool(id, &key, &params),
            other => error(
                id,
                codes::METHOD_NOT_FOUND,
                &format!("unsupported method {other}"),
            ),
        };
        (Some(reply), Disposition::Ok)
    }

    fn authenticate(&self, bearer: Option<&str>) -> Result<LocalApiKey, String> {
        let raw = bearer
            .map(|h| {
                h.strip_prefix("Bearer ")
                    .or_else(|| h.strip_prefix("bearer "))
                    .unwrap_or(h)
                    .trim()
            })
            .unwrap_or("");
        if raw.is_empty() {
            return Err(
                "missing API key: pair in Settings > API keys and send it as a Bearer token".into(),
            );
        }
        let vault = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        vault
            .authenticate_local_api_key(raw)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "invalid or revoked API key".to_string())
    }

    fn allow_call(&self, key_id: &str) -> bool {
        let mut map = self.limiter.lock().unwrap_or_else(|p| p.into_inner());
        let window = map.entry(key_id.to_string()).or_default();
        let now = Instant::now();
        while window
            .front()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_secs(60))
        {
            window.pop_front();
        }
        if window.len() >= self.calls_per_minute {
            return false;
        }
        window.push_back(now);
        true
    }

    fn call_tool(&self, id: Value, key: &LocalApiKey, params: &Value) -> Value {
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        let args = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        let vault = self.vault.lock().unwrap_or_else(|p| p.into_inner());
        let audit = |outcome: &str| {
            let _ = vault.record_local_api_call(&LocalApiAuditEntry {
                at: chrono::Utc::now().timestamp_millis(),
                key_id: key.key_id.clone(),
                label: key.label.clone(),
                action: if name.is_empty() {
                    "(none)".into()
                } else {
                    name.to_string()
                },
                target: tools::target_of(&args),
                outcome: outcome.to_string(),
            });
        };
        if !self.allow_call(&key.key_id) {
            audit("rate-limited");
            return error(
                id,
                codes::RATE_LIMITED,
                &format!(
                    "rate limit: at most {} tool calls a minute per key",
                    self.calls_per_minute
                ),
            );
        }
        if let Some(def) = schema::tool(name) {
            if let Err(msg) = schema::validate_arguments(def, &args) {
                audit("error");
                return error(id, codes::INVALID_PARAMS, &msg);
            }
            if !key.has_scope(def.scope) {
                audit("denied");
                return error(
                    id,
                    codes::FORBIDDEN,
                    &format!("this key lacks the {} scope needed for {name}", def.scope),
                );
            }
            return match tools::call(&vault, key, def, &args) {
                Ok(value) => {
                    audit("ok");
                    ok(id, tool_result(value, false))
                }
                Err((status, msg)) => {
                    let refused = status == axum::http::StatusCode::FORBIDDEN
                        || status == axum::http::StatusCode::UNAUTHORIZED;
                    audit(if refused { "denied" } else { "error" });
                    ok(id, tool_result(json!({ "error": msg }), true))
                }
            };
        }

        let Some(reg) = self
            .registry
            .catalog()
            .into_iter()
            .find(|t| t.qualified == name)
        else {
            audit("error");
            return error(id, codes::INVALID_PARAMS, &format!("unknown tool: {name}"));
        };
        if let Err(msg) = schema::validate_arguments_for(&reg.tool.input_schema, name, &args) {
            audit("error");
            return error(id, codes::INVALID_PARAMS, &msg);
        }
        if let Err(msg) = registry_tool_allowed(key, reg.tool.effective_effect(), name) {
            audit("denied");
            return error(id, codes::FORBIDDEN, &msg);
        }
        match self.registry.call(name, args.clone()) {
            Ok(value) => {
                audit("ok");
                ok(id, tool_result(value, false))
            }
            Err(msg) => {
                audit("error");
                ok(id, tool_result(json!({ "error": msg }), true))
            }
        }
    }
}

const OUTSIDE_TOOL_MSG: &str =
    "this tool leaves Central; API keys cannot call it until the approval gate (#141) exists";

fn registry_tool_allowed(key: &LocalApiKey, effect: EffectClass, name: &str) -> Result<(), String> {
    match effect {
        EffectClass::Read => {
            if key.has_scope(SCOPE_OBJECTS_READ) {
                Ok(())
            } else {
                Err(format!(
                    "this key lacks the {SCOPE_OBJECTS_READ} scope needed for {name}"
                ))
            }
        }
        EffectClass::Write => {
            if key.has_scope(SCOPE_OBJECTS_WRITE) {
                Ok(())
            } else {
                Err(format!(
                    "this key lacks the {SCOPE_OBJECTS_WRITE} scope needed for {name}"
                ))
            }
        }
        EffectClass::Outside | EffectClass::OutsideDelete | EffectClass::Money => {
            Err(OUTSIDE_TOOL_MSG.into())
        }
        _ => Err(OUTSIDE_TOOL_MSG.into()),
    }
}

fn initialize_result() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": SERVER_NAME, "title": "Central", "version": env!("CARGO_PKG_VERSION") },
        "instructions": "Central notes, tasks and properties. Each key only sees the Spaces and scopes the owner granted.",
    })
}

/// MCP `CallToolResult`: text content plus `structuredContent`.
fn tool_result(value: Value, is_error: bool) -> Value {
    let text = if is_error {
        value["error"].as_str().unwrap_or("tool failed").to_string()
    } else {
        value.to_string()
    };
    json!({
        "content": [{ "type": "text", "text": text }],
        "structuredContent": value,
        "isError": is_error,
    })
}

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// Parse-error response for a body that is not JSON.
pub fn parse_error(detail: &str) -> Value {
    error(Value::Null, codes::PARSE, &format!("parse error: {detail}"))
}
