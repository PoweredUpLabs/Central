//! `delegate` tool: create a Task for another agent (`AGT.RUN.510.502.COR`).

use std::collections::BTreeMap;

use central_plugin_sdk::{Host, HostError, ObjectQuery, ObjectSnapshot};
use serde_json::{json, Value};

use super::{TASK_AGENT_KEY, TASK_CONVERSATION_KEY};
use crate::agent::policy::{decide, AgentScope, EffectClass, PolicyDecision};
use crate::agent::run::{gate_call, AgentSafety, GateOutcome, RunRecorder, RunStatus};
use crate::mcp::schema;

const AGENT_TYPE: &str = "system/agent";
const TASK_TYPE: &str = "task";
const MAX_DEPTH: u8 = 2;

/// Context for a `delegate` call from an agent turn.
#[derive(Debug, Clone)]
pub struct DelegateContext {
    pub caller_agent_id: String,
    pub caller_agent_name: String,
    pub conversation_id: String,
    pub space_id: String,
    pub session_id: String,
    pub delegation_depth: u8,
    pub holds_private_content: bool,
}

/// Outcome of `delegate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DelegateOutcome {
    Created { task_id: String },
    Refused(String),
}

fn agent_spaces(host: &dyn Host, agent_id: &str) -> Vec<String> {
    let Ok(rows) = host.query(&ObjectQuery::of_type(AGENT_TYPE)) else {
        return Vec::new();
    };
    rows.iter()
        .find(|o| o.id == agent_id)
        .map(scoped_spaces)
        .unwrap_or_default()
}

/// Space ids in the agent's Scoped Spaces.
pub(super) fn scoped_spaces(agent: &ObjectSnapshot) -> Vec<String> {
    agent
        .properties
        .get("scoped_spaces")
        .cloned()
        .and_then(|v| match v {
            Value::Array(items) => Some(
                items
                    .into_iter()
                    .filter_map(|i| i.as_str().map(str::to_string))
                    .collect(),
            ),
            Value::String(s) if !s.is_empty() => Some(
                s.split(',')
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(str::to_string)
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default()
}

fn shared_space(caller: &[String], target: &[String], space_id: &str) -> bool {
    if caller.contains(&space_id.to_string()) && target.contains(&space_id.to_string()) {
        return true;
    }
    caller.iter().any(|s| target.contains(s))
}

fn provider_may_see_private(host: &dyn Host, agent_id: &str) -> bool {
    let Ok(agents) = host.query(&ObjectQuery::of_type(AGENT_TYPE)) else {
        return false;
    };
    let Some(agent) = agents.into_iter().find(|a| a.id == agent_id) else {
        return false;
    };
    let tier = agent
        .properties
        .get("provider_tier")
        .and_then(|v| v.as_str())
        .unwrap_or("Public remote");
    tier == "Local"
        || (tier == "Private remote"
            && agent
                .properties
                .get("provider_private_ok")
                .and_then(|v| v.as_bool())
                .unwrap_or(false))
}

pub fn refusal_reason(
    host: &dyn Host,
    scope: &AgentScope,
    ctx: &DelegateContext,
    space_id: &str,
    target_agent_id: &str,
) -> Option<String> {
    if scope.grants.get("delegate") != Some(&crate::agent::policy::ToolGrant::Allow) {
        return Some("delegate is not allowed for this agent.".into());
    }
    if ctx.caller_agent_id == target_agent_id {
        return Some("An agent can't delegate to itself.".into());
    }
    if ctx.delegation_depth >= MAX_DEPTH {
        return Some("Delegation is limited to two hand-offs from the front desk.".into());
    }
    let caller_spaces = agent_spaces(host, &ctx.caller_agent_id);
    let target_spaces = agent_spaces(host, target_agent_id);
    if !shared_space(&caller_spaces, &target_spaces, space_id) {
        return Some("That agent doesn't share a Space with this task.".into());
    }
    if ctx.holds_private_content && !provider_may_see_private(host, target_agent_id) {
        return Some("Pick an agent with a Local provider.".into());
    }
    None
}

/// Run `delegate` through the policy gate and create a Task when allowed.
pub fn delegate_through_gate(
    host: &dyn Host,
    safety: &AgentSafety,
    scope: &AgentScope,
    recorder: &mut RunRecorder,
    ctx: &DelegateContext,
    args: &Value,
) -> DelegateOutcome {
    let space_id = args.get("space_id").and_then(Value::as_str).unwrap_or("");
    let target = args
        .get("target_agent_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    let title = args.get("title").and_then(Value::as_str).unwrap_or("");
    let body = args.get("body").and_then(Value::as_str).unwrap_or("");
    if space_id.is_empty() || target.is_empty() || title.trim().is_empty() {
        return DelegateOutcome::Refused(
            "space_id, target_agent_id and title are required.".into(),
        );
    }
    if let Some(msg) = refusal_reason(host, scope, ctx, space_id, target) {
        return DelegateOutcome::Refused(msg);
    }
    match gate_call(
        safety,
        scope,
        recorder,
        &ctx.session_id,
        "delegate",
        Some(EffectClass::Write),
        Some(space_id),
        Some(target),
        args,
        None,
    ) {
        GateOutcome::Refused(msg) => DelegateOutcome::Refused(msg),
        GateOutcome::Run { call } => match create_task(host, space_id, target, title, body, ctx) {
            Ok(task_id) => {
                recorder.record_created(call, &task_id);
                recorder.status = RunStatus::Done;
                DelegateOutcome::Created { task_id }
            }
            Err(e) => DelegateOutcome::Refused(e.to_string()),
        },
    }
}

pub fn create_task(
    host: &dyn Host,
    space_id: &str,
    target_agent_id: &str,
    title: &str,
    body: &str,
    ctx: &DelegateContext,
) -> Result<String, HostError> {
    let mut props = BTreeMap::new();
    props.insert("title".into(), json!(title));
    props.insert("status".into(), json!("To do"));
    props.insert(TASK_AGENT_KEY.into(), json!(target_agent_id));
    props.insert(
        TASK_CONVERSATION_KEY.into(),
        json!(ctx.conversation_id.clone()),
    );
    if !body.trim().is_empty() {
        props.insert("description".into(), json!(body));
    }
    host.create_object(space_id, TASK_TYPE, props)
}

/// MCP / key path: same refusals without an in-process session.
pub fn delegate_for_key(
    host: &dyn Host,
    scope: &AgentScope,
    ctx: &DelegateContext,
    args: &Value,
) -> Result<Value, String> {
    let space_id = args.get("space_id").and_then(Value::as_str).unwrap_or("");
    let target = args
        .get("target_agent_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    let title = args.get("title").and_then(Value::as_str).unwrap_or("");
    let body = args.get("body").and_then(Value::as_str).unwrap_or("");
    schema::validate_arguments(schema::tool("delegate").expect("delegate tool"), args)?;
    if let Some(msg) = refusal_reason(host, scope, ctx, space_id, target) {
        return Err(msg);
    }
    if title.trim().is_empty() {
        return Err("title is required".into());
    }
    create_task(host, space_id, target, title, body, ctx)
        .map(|task_id| json!({ "task_id": task_id }))
        .map_err(|e| e.to_string())
}
