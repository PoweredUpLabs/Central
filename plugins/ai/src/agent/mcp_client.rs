//! MCP client for outside servers (`AGT.RTR.210.503.COR`, #142 decisions 6 and 10).
//!
//! Central connects to the owner's outside MCP servers itself and never hands them to an
//! agent directly. Their tools are offered as `<server>__<tool>`, only to agents whose Tool
//! grants name them; an agent without the grant gets "unknown tool". Every outside tool is
//! effect class `Outside` (asks every time, #141); a tool annotated `destructiveHint: true`
//! is `OutsideDelete` (never). These tools are not added to core's MCP tool registry.
//!
//! Transports: stdio (the server runs under [`ChildSupervisor`], so Stop all ends it) and
//! streamable HTTP with a bearer token. OAuth-only servers come in a later issue.
//!
//! Approvals (#141) are not wired here yet: [`OutsideTools::call`] checks the grant and the
//! effect class, refuses `OutsideDelete`, and leaves the ask-every-time step to the caller
//! until #141's policy gate lands.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use central_plugin_sdk::EffectClass;
use rmcp::model::{CallToolRequestParams, Tool};
use rmcp::service::RunningService;
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::StreamableHttpClientTransport;
use rmcp::{RoleClient, ServiceExt};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::Mutex;

use crate::agent::children::{ChildId, ChildSpec, ChildSupervisor};

/// Separator between server id and tool name in an offered tool name.
pub const NAME_SEPARATOR: &str = "__";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum McpClientError {
    #[error("unknown tool: {0}")]
    UnknownTool(String),
    #[error("{0} deletes outside Central and is never allowed")]
    Never(String),
    #[error("server id {0:?} is not allowed (letters, digits, - and _ only, no {NAME_SEPARATOR})")]
    BadServerId(String),
    #[error("server {0} is already connected")]
    Duplicate(String),
    #[error("could not connect to {server}: {message}")]
    Connect { server: String, message: String },
    #[error("{server} failed: {message}")]
    Call { server: String, message: String },
}

/// One tool of an outside server, as offered to agents.
#[derive(Debug, Clone, PartialEq)]
pub struct OutsideTool {
    /// `<server>__<tool>`.
    pub name: String,
    pub server: String,
    /// The tool's own name on its server.
    pub tool: String,
    pub description: String,
    pub input_schema: Value,
    pub effect: EffectClass,
}

/// Effect class for an outside tool: `OutsideDelete` when the server marks it destructive,
/// otherwise `Outside`.
pub fn effect_for(tool: &Tool) -> EffectClass {
    let destructive = tool
        .annotations
        .as_ref()
        .and_then(|a| a.destructive_hint)
        .unwrap_or(false);
    if destructive {
        EffectClass::OutsideDelete
    } else {
        EffectClass::Outside
    }
}

fn valid_server_id(id: &str) -> bool {
    !id.is_empty()
        && !id.contains(NAME_SEPARATOR)
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

struct Server {
    service: Mutex<RunningService<RoleClient, ()>>,
    tools: Vec<OutsideTool>,
    child: Option<ChildId>,
}

/// The owner's connected outside MCP servers and their tools.
#[derive(Default, Clone)]
pub struct OutsideTools {
    servers: Arc<Mutex<BTreeMap<String, Arc<Server>>>>,
}

impl OutsideTools {
    pub fn new() -> Self {
        Self::default()
    }

    /// Connect over any reader and writer pair (the server's stdout and stdin).
    pub async fn connect_rw<R, W>(
        &self,
        server_id: &str,
        reader: R,
        writer: W,
    ) -> Result<Vec<OutsideTool>, McpClientError>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        self.check_new(server_id).await?;
        let service =
            ().serve((reader, writer))
                .await
                .map_err(|e| McpClientError::Connect {
                    server: server_id.into(),
                    message: e.to_string(),
                })?;
        self.register(server_id, service, None).await
    }

    /// Start a stdio server under `supervisor` and connect to it. Secrets go in
    /// `spec.env` only.
    pub async fn connect_stdio(
        &self,
        supervisor: &ChildSupervisor,
        server_id: &str,
        spec: &ChildSpec,
    ) -> Result<Vec<OutsideTool>, McpClientError> {
        self.check_new(server_id).await?;
        let child = supervisor
            .spawn(spec)
            .map_err(|e| McpClientError::Connect {
                server: server_id.into(),
                message: e.to_string(),
            })?;
        let id = child.id;
        match ().serve((child.stdout, child.stdin)).await {
            Ok(service) => self.register(server_id, service, Some(id)).await,
            Err(e) => {
                let _ = supervisor.kill(id).await;
                Err(McpClientError::Connect {
                    server: server_id.into(),
                    message: e.to_string(),
                })
            }
        }
    }

    /// Connect to a streamable HTTP server, with an optional bearer token.
    pub async fn connect_http(
        &self,
        server_id: &str,
        url: &str,
        bearer: Option<&str>,
    ) -> Result<Vec<OutsideTool>, McpClientError> {
        self.check_new(server_id).await?;
        let mut config = StreamableHttpClientTransportConfig::with_uri(url);
        if let Some(token) = bearer {
            config = config.auth_header(token);
        }
        let transport = StreamableHttpClientTransport::from_config(config);
        let service =
            ().serve(transport)
                .await
                .map_err(|e| McpClientError::Connect {
                    server: server_id.into(),
                    message: e.to_string(),
                })?;
        self.register(server_id, service, None).await
    }

    async fn check_new(&self, server_id: &str) -> Result<(), McpClientError> {
        if !valid_server_id(server_id) {
            return Err(McpClientError::BadServerId(server_id.into()));
        }
        if self.servers.lock().await.contains_key(server_id) {
            return Err(McpClientError::Duplicate(server_id.into()));
        }
        Ok(())
    }

    async fn register(
        &self,
        server_id: &str,
        service: RunningService<RoleClient, ()>,
        child: Option<ChildId>,
    ) -> Result<Vec<OutsideTool>, McpClientError> {
        let listed = service
            .list_all_tools()
            .await
            .map_err(|e| McpClientError::Connect {
                server: server_id.into(),
                message: e.to_string(),
            })?;
        let tools: Vec<OutsideTool> = listed
            .iter()
            .map(|t| OutsideTool {
                name: format!("{server_id}{NAME_SEPARATOR}{}", t.name),
                server: server_id.into(),
                tool: t.name.to_string(),
                description: t.description.as_deref().unwrap_or_default().to_string(),
                input_schema: Value::Object((*t.input_schema).clone()),
                effect: effect_for(t),
            })
            .collect();
        self.servers.lock().await.insert(
            server_id.into(),
            Arc::new(Server {
                service: Mutex::new(service),
                tools: tools.clone(),
                child,
            }),
        );
        Ok(tools)
    }

    /// Every tool of every connected server.
    pub async fn all(&self) -> Vec<OutsideTool> {
        self.servers
            .lock()
            .await
            .values()
            .flat_map(|s| s.tools.iter().cloned())
            .collect()
    }

    /// The tools an agent may see: only those its Tool grants name (by `<server>__<tool>`).
    pub async fn offered(&self, grants: &BTreeSet<String>) -> Vec<OutsideTool> {
        self.all()
            .await
            .into_iter()
            .filter(|t| grants.contains(&t.name))
            .collect()
    }

    /// Look up a tool for an agent. Ungranted and unknown tools read the same:
    /// "unknown tool".
    pub async fn resolve(
        &self,
        name: &str,
        grants: &BTreeSet<String>,
    ) -> Result<OutsideTool, McpClientError> {
        if !grants.contains(name) {
            return Err(McpClientError::UnknownTool(name.into()));
        }
        self.all()
            .await
            .into_iter()
            .find(|t| t.name == name)
            .ok_or_else(|| McpClientError::UnknownTool(name.into()))
    }

    /// Call `<server>__<tool>` for an agent with `grants`. `OutsideDelete` tools are refused.
    /// The caller runs the #141 approval before calling. Returns the tool's text content
    /// joined by newlines, or its structured content when it has no text.
    pub async fn call(
        &self,
        name: &str,
        arguments: Option<serde_json::Map<String, Value>>,
        grants: &BTreeSet<String>,
    ) -> Result<String, McpClientError> {
        let tool = self.resolve(name, grants).await?;
        if tool.effect == EffectClass::OutsideDelete {
            return Err(McpClientError::Never(name.into()));
        }
        let server = self
            .servers
            .lock()
            .await
            .get(&tool.server)
            .cloned()
            .ok_or_else(|| McpClientError::UnknownTool(name.into()))?;
        let mut params = CallToolRequestParams::new(tool.tool.clone());
        if let Some(args) = arguments {
            params = params.with_arguments(args);
        }
        let result = server
            .service
            .lock()
            .await
            .call_tool(params)
            .await
            .map_err(|e| McpClientError::Call {
                server: tool.server.clone(),
                message: e.to_string(),
            })?;
        let value = serde_json::to_value(&result).unwrap_or(Value::Null);
        let text: Vec<String> = value
            .get("content")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|c| c.get("text").and_then(Value::as_str).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        if value.get("isError").and_then(Value::as_bool) == Some(true) {
            return Err(McpClientError::Call {
                server: tool.server,
                message: text.join("\n"),
            });
        }
        if text.is_empty() {
            Ok(value
                .get("structuredContent")
                .map(Value::to_string)
                .unwrap_or_default())
        } else {
            Ok(text.join("\n"))
        }
    }

    /// Disconnect one server and stop its child process, if it has one.
    pub async fn disconnect(&self, server_id: &str, supervisor: Option<&ChildSupervisor>) {
        let removed = self.servers.lock().await.remove(server_id);
        if let Some(server) = removed {
            let _ = server.service.lock().await.close().await;
            if let (Some(id), Some(sup)) = (server.child, supervisor) {
                let _ = sup.kill(id).await;
            }
        }
    }

    /// Ids of connected servers.
    pub async fn server_ids(&self) -> Vec<String> {
        self.servers.lock().await.keys().cloned().collect()
    }
}
