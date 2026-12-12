//! ACP adapter (`AGT.RTR.210.502.COR`, #142): drives a CLI agent over the Agent Client
//! Protocol. Messages are JSON-RPC 2.0, one per line, on the agent's stdio.
//!
//! The agent's permission requests (`session/request_permission`) go through a
//! [`PermissionGate`]. [`PolicyGate`] applies the same gate as the tool loop
//! ([`policy::decide`] with an `Outside` effect, so an unknown tool asks), and holds an
//! Ask until the owner answers on the approval queue. Agent requests we do not serve get
//! "method not found", so the agent cannot read or write files through this client.

use std::future::Future;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, Lines};

use crate::agent::children::SupervisedChild;
use crate::agent::policy::{self, AgentScope, PolicyDecision};
use crate::agent::run::{AgentSafety, ApprovalAnswer, RunRecorder};
use central_plugin_sdk::EffectClass;
use std::sync::{Arc, Mutex};

/// The ACP protocol version this client speaks.
pub const PROTOCOL_VERSION: u64 = 1;

const METHOD_NOT_FOUND: i64 = -32601;

#[derive(Debug, thiserror::Error)]
pub enum AcpError {
    #[error("the agent closed the connection")]
    Closed,
    #[error("agent error {code}: {message}")]
    Rpc { code: i64, message: String },
    #[error("malformed message from the agent: {0}")]
    Malformed(String),
    #[error("i/o: {0}")]
    Io(#[from] std::io::Error),
}

/// A permission the agent asks for, as the agent describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRequest {
    pub session_id: String,
    pub tool_call_id: String,
    pub title: String,
    pub options: Vec<PermissionOption>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionOption {
    pub id: String,
    /// `allow_once`, `allow_always`, `reject_once` or `reject_always`.
    pub kind: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionReply {
    Allow,
    Reject,
}

/// Answers one permission request. Async so an Ask can wait on the owner.
pub trait PermissionGate: Send + Sync {
    fn decide(&self, request: &PermissionRequest) -> impl Future<Output = PermissionReply> + Send;
}

/// Refuses every permission. Used for the setup calls, which never ask for one.
pub struct DenyAll;

impl PermissionGate for DenyAll {
    async fn decide(&self, _request: &PermissionRequest) -> PermissionReply {
        PermissionReply::Reject
    }
}

/// The policy gate for one agent session (`AGT.RTR.210.502.COR`, #141 approvals). Every
/// permission goes on the run record: the call, and the owner's answer when it asked.
pub struct PolicyGate {
    pub safety: AgentSafety,
    pub scope: AgentScope,
    pub session_id: String,
    pub agent_name: String,
    pub recorder: Arc<Mutex<RunRecorder>>,
}

impl PermissionGate for PolicyGate {
    fn decide(&self, request: &PermissionRequest) -> impl Future<Output = PermissionReply> + Send {
        let title = request.title.clone();
        let args = json!({ "toolCallId": request.tool_call_id, "title": request.title });
        async move {
            if self.safety.sessions.is_stopped(&self.session_id) {
                return PermissionReply::Reject;
            }
            let decision = policy::decide(&self.scope, &title, Some(EffectClass::Outside), None);
            if let Ok(mut rec) = self.recorder.lock() {
                rec.record_call(&title, Some(EffectClass::Outside), None, &args, decision);
            }
            match decision {
                PolicyDecision::Allow => PermissionReply::Allow,
                PolicyDecision::Never => PermissionReply::Reject,
                PolicyDecision::Ask => {
                    let approvals = self.safety.approvals.clone();
                    let id =
                        approvals.request(&self.session_id, &self.agent_name, &title, None, &args);
                    let answer = tokio::task::spawn_blocking(move || approvals.wait(id, None))
                        .await
                        .ok()
                        .flatten();
                    let answer = answer.unwrap_or(ApprovalAnswer::Stopped);
                    if let Ok(mut rec) = self.recorder.lock() {
                        rec.record_approval(&title, None, answer);
                    }
                    match answer {
                        ApprovalAnswer::AllowOnce
                            if !self.safety.sessions.is_stopped(&self.session_id) =>
                        {
                            PermissionReply::Allow
                        }
                        _ => PermissionReply::Reject,
                    }
                }
            }
        }
    }
}

/// What one prompt produced.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PromptOutcome {
    /// The agent's text, in order.
    pub text: String,
    /// `end_turn`, `cancelled`, `max_tokens` and so on, as the agent reports them.
    pub stop_reason: String,
}

/// One ACP connection over a byte stream pair (the agent's stdout and stdin, or a test pipe).
pub struct AcpConnection<R, W> {
    lines: Lines<BufReader<R>>,
    writer: W,
    next_id: i64,
    chunks: String,
}

impl<R: AsyncRead + Unpin, W: AsyncWrite + Unpin> AcpConnection<R, W> {
    pub fn new(reader: R, writer: W) -> Self {
        Self {
            lines: BufReader::new(reader).lines(),
            writer,
            next_id: 0,
            chunks: String::new(),
        }
    }

    /// Negotiate the protocol. The client offers no file-system or terminal capability.
    pub async fn initialize(&mut self) -> Result<Value, AcpError> {
        let params = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "clientCapabilities": {
                "fs": { "readTextFile": false, "writeTextFile": false },
                "terminal": false
            },
            "clientInfo": { "name": "central", "version": env!("CARGO_PKG_VERSION") }
        });
        self.call("initialize", params, &DenyAll).await
    }

    /// Open a session in `cwd` and return its id. No MCP servers are passed to the agent.
    pub async fn new_session(&mut self, cwd: &str) -> Result<String, AcpError> {
        let result = self
            .call(
                "session/new",
                json!({ "cwd": cwd, "mcpServers": [] }),
                &DenyAll,
            )
            .await?;
        result
            .get("sessionId")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| AcpError::Malformed("session/new had no sessionId".into()))
    }

    /// Send one text prompt. Permission requests are answered through `gate` while it runs.
    pub async fn prompt<G: PermissionGate>(
        &mut self,
        session_id: &str,
        text: &str,
        gate: &G,
    ) -> Result<PromptOutcome, AcpError> {
        self.chunks.clear();
        let params = json!({
            "sessionId": session_id,
            "prompt": [{ "type": "text", "text": text }]
        });
        let result = self.call("session/prompt", params, gate).await?;
        Ok(PromptOutcome {
            text: std::mem::take(&mut self.chunks),
            stop_reason: result
                .get("stopReason")
                .and_then(Value::as_str)
                .unwrap_or("end_turn")
                .to_string(),
        })
    }

    /// Ask the agent to stop the running prompt. It answers the prompt with `cancelled`.
    pub async fn cancel(&mut self, session_id: &str) -> Result<(), AcpError> {
        self.send(json!({
            "jsonrpc": "2.0",
            "method": "session/cancel",
            "params": { "sessionId": session_id }
        }))
        .await
    }

    async fn call<G: PermissionGate>(
        &mut self,
        method: &str,
        params: Value,
        gate: &G,
    ) -> Result<Value, AcpError> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
            .await?;
        loop {
            let Some(line) = self.lines.next_line().await? else {
                return Err(AcpError::Closed);
            };
            if line.trim().is_empty() {
                continue;
            }
            let msg: Value =
                serde_json::from_str(&line).map_err(|e| AcpError::Malformed(e.to_string()))?;
            match (msg.get("method").and_then(Value::as_str), msg.get("id")) {
                (Some(method), Some(req_id)) => {
                    let req_id = req_id.clone();
                    self.serve(method, req_id, msg.get("params"), gate).await?;
                }
                (Some(method), None) => self.notification(method, msg.get("params")),
                (None, Some(resp_id)) if resp_id.as_i64() == Some(id) => {
                    if let Some(err) = msg.get("error") {
                        return Err(AcpError::Rpc {
                            code: err.get("code").and_then(Value::as_i64).unwrap_or(0),
                            message: err
                                .get("message")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                        });
                    }
                    return Ok(msg.get("result").cloned().unwrap_or(Value::Null));
                }
                // A response to a request we are not waiting on: nothing to do.
                _ => {}
            }
        }
    }

    /// Answer a request the agent made of us.
    async fn serve<G: PermissionGate>(
        &mut self,
        method: &str,
        req_id: Value,
        params: Option<&Value>,
        gate: &G,
    ) -> Result<(), AcpError> {
        if method != "session/request_permission" {
            return self
                .send(json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "error": { "code": METHOD_NOT_FOUND, "message": format!("{method} is not offered") }
                }))
                .await;
        }
        let request = parse_permission(params.unwrap_or(&Value::Null))?;
        let reply = gate.decide(&request).await;
        let wanted: &[&str] = match reply {
            PermissionReply::Allow => &["allow_once", "allow_always"],
            PermissionReply::Reject => &["reject_once", "reject_always"],
        };
        let chosen = wanted
            .iter()
            .find_map(|kind| request.options.iter().find(|o| o.kind == *kind));
        let outcome = match chosen {
            Some(option) => json!({ "outcome": "selected", "optionId": option.id }),
            None => json!({ "outcome": "cancelled" }),
        };
        self.send(json!({ "jsonrpc": "2.0", "id": req_id, "result": { "outcome": outcome } }))
            .await
    }

    fn notification(&mut self, method: &str, params: Option<&Value>) {
        if method != "session/update" {
            return;
        }
        let Some(update) = params.and_then(|p| p.get("update")) else {
            return;
        };
        if update.get("sessionUpdate").and_then(Value::as_str) != Some("agent_message_chunk") {
            return;
        }
        let content = update.get("content");
        if content.and_then(|c| c.get("type")).and_then(Value::as_str) == Some("text") {
            if let Some(text) = content.and_then(|c| c.get("text")).and_then(Value::as_str) {
                self.chunks.push_str(text);
            }
        }
    }

    async fn send(&mut self, msg: Value) -> Result<(), AcpError> {
        let mut line = msg.to_string();
        line.push('\n');
        self.writer.write_all(line.as_bytes()).await?;
        self.writer.flush().await?;
        Ok(())
    }
}

/// Wrap a supervised agent process. The supervisor still owns the process, so Stop all kills it.
pub fn connect_child(
    child: SupervisedChild,
) -> AcpConnection<tokio::process::ChildStdout, tokio::process::ChildStdin> {
    AcpConnection::new(child.stdout, child.stdin)
}

fn parse_permission(params: &Value) -> Result<PermissionRequest, AcpError> {
    let text = |v: Option<&Value>, what: &str| {
        v.and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| AcpError::Malformed(format!("permission request has no {what}")))
    };
    let call = params
        .get("toolCall")
        .ok_or_else(|| AcpError::Malformed("permission request has no toolCall".into()))?;
    let options = params
        .get("options")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|o| {
                    Some(PermissionOption {
                        id: o.get("optionId")?.as_str()?.to_string(),
                        kind: o.get("kind")?.as_str()?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(PermissionRequest {
        session_id: text(params.get("sessionId"), "sessionId")?,
        tool_call_id: text(call.get("toolCallId"), "toolCallId")?,
        title: text(call.get("title"), "title")?,
        options,
    })
}
