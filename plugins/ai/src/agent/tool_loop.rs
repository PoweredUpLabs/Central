//! The agent tool loop (`AGT.RTR.210.503.COR`, #142). A provider round asks for tool calls;
//! each call is run through [`ToolExecutor`], its result goes back to the model as a tool
//! message, and the loop repeats until the model answers without asking for a tool.
//!
//! [`OutsideExecutor`] runs calls on outside MCP servers. Every call passes [`gate_call`],
//! so it is refused, held for an approval card, or run and recorded on the run record.
//! The loop is synchronous (the provider HTTP is blocking) and must run on a blocking
//! thread, because outside calls use the tokio runtime through `Handle::block_on`.

use std::collections::HashMap;
use std::sync::Mutex;

use central_plugin_sdk::EffectClass;
use serde_json::{json, Value};

use crate::agent::mcp_client::{OfferedTool, OutsideServer};
use crate::agent::policy::AgentScope;
use crate::agent::provider::{
    AgentProvider, ChatMessage, ProviderError, ProviderEvent, ProviderRequest, ToolCallRef,
};
use crate::agent::run::{gate_call, AgentSafety, GateOutcome, RunContext, RunRecorder};

/// Rounds a turn may take before the loop stops and says so.
pub const MAX_ROUNDS: usize = 8;

/// Runs one tool call and returns the text the model sees as the result.
pub trait ToolExecutor {
    fn execute(&self, call: &ToolCallRef) -> String;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEnd {
    /// The model answered without asking for a tool.
    Finished,
    /// The provider reported a cancel.
    Cancelled,
    /// The model kept asking for tools past [`MAX_ROUNDS`].
    RoundLimit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnOutcome {
    /// The model's text across rounds, in order.
    pub text: String,
    pub rounds: usize,
    pub end: TurnEnd,
}

/// Run one turn: provider rounds until the model stops asking for tools.
pub fn run_turn(
    provider: &dyn AgentProvider,
    mut messages: Vec<ChatMessage>,
    tools: Option<Vec<Value>>,
    executor: &dyn ToolExecutor,
    max_rounds: usize,
) -> Result<TurnOutcome, ProviderError> {
    let mut text = String::new();
    for round in 1..=max_rounds {
        let request = ProviderRequest {
            messages: messages.clone(),
            tools: tools.clone(),
        };
        let mut round_text = String::new();
        let mut calls = Vec::new();
        let mut cancelled = false;
        for event in provider.start(request)?.collect() {
            match event {
                ProviderEvent::TextDelta(t) => round_text.push_str(&t),
                ProviderEvent::ToolCall {
                    id,
                    name,
                    arguments,
                } => calls.push(ToolCallRef {
                    id,
                    name,
                    arguments: normalize_arguments(arguments),
                }),
                ProviderEvent::Error(e) => return Err(ProviderError::Message(e)),
                ProviderEvent::Cancelled => cancelled = true,
                ProviderEvent::Done { .. } => {}
            }
        }
        text.push_str(&round_text);
        if cancelled {
            return Ok(TurnOutcome {
                text,
                rounds: round,
                end: TurnEnd::Cancelled,
            });
        }
        if calls.is_empty() {
            return Ok(TurnOutcome {
                text,
                rounds: round,
                end: TurnEnd::Finished,
            });
        }
        messages.push(ChatMessage::assistant_calls(round_text, calls.clone()));
        for call in &calls {
            let result = executor.execute(call);
            messages.push(ChatMessage::tool_result(&call.id, result));
        }
    }
    Ok(TurnOutcome {
        text,
        rounds: max_rounds,
        end: TurnEnd::RoundLimit,
    })
}

/// Streamed arguments arrive as a JSON string; a call with none is an empty object.
fn normalize_arguments(arguments: Value) -> Value {
    match arguments {
        Value::String(s) if s.trim().is_empty() => json!({}),
        Value::String(s) => serde_json::from_str(&s).unwrap_or_else(|_| json!({ "raw": s })),
        other => other,
    }
}

/// Runs calls on outside MCP servers through the policy gate. Build it on a blocking thread.
pub struct OutsideExecutor {
    handle: tokio::runtime::Handle,
    servers: HashMap<String, OutsideServer>,
    offered: Vec<OfferedTool>,
    safety: AgentSafety,
    scope: AgentScope,
    session_id: String,
    recorder: Mutex<RunRecorder>,
}

impl OutsideExecutor {
    pub fn new(
        handle: tokio::runtime::Handle,
        servers: Vec<OutsideServer>,
        offered: Vec<OfferedTool>,
        safety: AgentSafety,
        scope: AgentScope,
        session_id: impl Into<String>,
        ctx: RunContext,
    ) -> Self {
        let servers = servers
            .into_iter()
            .map(|s| (s.slug().to_string(), s))
            .collect();
        Self {
            handle,
            servers,
            offered,
            safety,
            scope,
            session_id: session_id.into(),
            recorder: Mutex::new(RunRecorder::new(ctx)),
        }
    }

    /// The run record for this turn, to finish once the turn ends.
    pub fn into_recorder(self) -> RunRecorder {
        self.recorder
            .into_inner()
            .unwrap_or_else(|e| e.into_inner())
    }
}

impl ToolExecutor for OutsideExecutor {
    fn execute(&self, call: &ToolCallRef) -> String {
        let Some(tool) = self.offered.iter().find(|t| t.name == call.name) else {
            return format!("There is no tool named {}.", call.name);
        };
        // Server slugs carry no underscore, so the first segment names the server.
        let slug = call
            .name
            .split_once('_')
            .map(|(s, _)| s)
            .unwrap_or_default();
        let Some(server) = self.servers.get(slug) else {
            return format!("The server for {} is not connected.", call.name);
        };
        let outcome = {
            let mut rec = match self.recorder.lock() {
                Ok(r) => r,
                Err(poisoned) => poisoned.into_inner(),
            };
            gate_call(
                &self.safety,
                &self.scope,
                &mut rec,
                &self.session_id,
                &call.name,
                Some(EffectClass::Outside),
                None,
                Some(slug),
                &call.arguments,
                None,
            )
        };
        match outcome {
            GateOutcome::Refused(message) => message,
            GateOutcome::Run { .. } => match self
                .handle
                .block_on(server.call(&tool.upstream, call.arguments.clone()))
            {
                Ok(text) => text,
                Err(e) => format!("The tool failed: {e}"),
            },
        }
    }
}
