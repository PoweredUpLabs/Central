//! MCP client for outside servers (`AGT.RTR.210.503.COR`, #142). A CLI agent's owner can
//! offer tools from a stdio MCP server to an agent. Each tool is named `<slug>_<tool>` and
//! gated as `Outside`, so it asks by default. The server's own annotations (for example
//! `readOnlyHint`) are not trusted to loosen that, because the server is not Central's.

use rmcp::model::{CallToolRequestParams, Tool};
use rmcp::service::RunningService;
use rmcp::{RoleClient, ServiceExt};
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};

use crate::agent::policy::{self, AgentScope, PolicyDecision};
use central_plugin_sdk::EffectClass;

#[derive(Debug, thiserror::Error)]
pub enum OutsideError {
    #[error("MCP server `{slug}` did not start: {message}")]
    Start { slug: String, message: String },
    #[error("MCP server `{slug}` failed: {message}")]
    Call { slug: String, message: String },
    #[error(
        "`{0}` is not a valid server name (lowercase letters, digits and hyphens, no underscore)"
    )]
    BadSlug(String),
}

/// One tool an outside server offers, under the name the agent sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferedTool {
    /// `<slug>_<tool>`, the name the policy gate and the agent use.
    pub name: String,
    /// The tool's name on its server.
    pub upstream: String,
    pub description: String,
}

/// The name an outside tool has to the agent.
pub fn qualified_name(slug: &str, tool: &str) -> String {
    format!("{slug}_{tool}")
}

/// Server names are lowercase, digits and hyphens, and never contain `_`, so the qualified
/// name splits back unambiguously.
pub fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The gate for an outside tool: `Outside`, whatever the server says about it.
pub fn decision(scope: &AgentScope, qualified: &str) -> PolicyDecision {
    policy::decide(scope, qualified, Some(EffectClass::Outside), None)
}

/// The tools the agent may be offered: everything except the ones the owner set to never.
/// Ask tools are offered too, so the agent can request them and the owner answers each call.
pub fn offered<'a>(scope: &AgentScope, tools: &'a [OfferedTool]) -> Vec<&'a OfferedTool> {
    tools
        .iter()
        .filter(|t| decision(scope, &t.name) != PolicyDecision::Never)
        .collect()
}

/// A connected outside server.
pub struct OutsideServer {
    slug: String,
    service: RunningService<RoleClient, ()>,
}

impl OutsideServer {
    /// Connect over a stdio pair (the child's stdout and stdin, or a test pipe) and complete
    /// the MCP handshake.
    pub async fn connect<R, W>(slug: &str, reader: R, writer: W) -> Result<Self, OutsideError>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        if !valid_slug(slug) {
            return Err(OutsideError::BadSlug(slug.to_string()));
        }
        let service =
            ().serve((reader, writer))
                .await
                .map_err(|e| OutsideError::Start {
                    slug: slug.to_string(),
                    message: e.to_string(),
                })?;
        Ok(Self {
            slug: slug.to_string(),
            service,
        })
    }

    pub fn slug(&self) -> &str {
        &self.slug
    }

    /// Every tool the server lists, under its qualified name.
    pub async fn offered_tools(&self) -> Result<Vec<OfferedTool>, OutsideError> {
        let tools: Vec<Tool> =
            self.service
                .peer()
                .list_all_tools()
                .await
                .map_err(|e| OutsideError::Call {
                    slug: self.slug.clone(),
                    message: e.to_string(),
                })?;
        Ok(tools
            .into_iter()
            .map(|t| OfferedTool {
                name: qualified_name(&self.slug, &t.name),
                upstream: t.name.to_string(),
                description: t.description.map(|d| d.to_string()).unwrap_or_default(),
            })
            .collect())
    }

    /// Call one tool by its server-side name. Returns the text content, joined.
    /// The caller has already passed the call through [`decision`].
    pub async fn call(&self, upstream: &str, arguments: Value) -> Result<String, OutsideError> {
        let mut params = CallToolRequestParams::new(upstream.to_string());
        if let Value::Object(map) = arguments {
            params = params.with_arguments(map);
        }
        let result =
            self.service
                .peer()
                .call_tool(params)
                .await
                .map_err(|e| OutsideError::Call {
                    slug: self.slug.clone(),
                    message: e.to_string(),
                })?;
        let text: String = result
            .content
            .iter()
            .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
        if result.is_error == Some(true) {
            return Err(OutsideError::Call {
                slug: self.slug.clone(),
                message: text,
            });
        }
        Ok(text)
    }

    pub async fn close(self) {
        let _ = self.service.cancel().await;
    }
}
