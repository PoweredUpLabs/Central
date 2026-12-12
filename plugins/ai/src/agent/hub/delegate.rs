//! `delegate` tool (`PLG.AIX.510.502.COR`): hand a request to another agent as a Task.

use std::collections::BTreeMap;

use central_plugin_sdk::{serde_json::json, Host, HostError};

use super::{
    agent, AgentRecord, PROP_AGENT, PROP_CONVERSATION, PROP_DESCRIPTION, PROP_STATUS, STATUS_TODO,
    TASK_TYPE,
};

/// Tool name in the tool loop and in Central's MCP server.
pub const DELEGATE_TOOL: &str = "delegate";

/// Deepest chain allowed: front desk (0) → agent (1) → one more (2).
pub const MAX_DEPTH: u8 = 2;

/// What the model asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct DelegateRequest {
    pub space_id: String,
    pub target_agent_id: String,
    pub title: String,
    pub body: String,
}

/// Who is calling, from the chat turn that made the call.
#[derive(Debug, Clone, PartialEq)]
pub struct DelegateCaller {
    pub agent_id: String,
    /// The chat the call came from; the result posts back here.
    pub conversation_id: Option<String>,
    /// 0 for the front-desk chat, 1 for an agent running a delegated Task, and so on.
    pub depth: u8,
    /// The calling turn holds private content (#140 decision 7).
    pub holds_private: bool,
}

impl DelegateCaller {
    pub fn front_desk(agent_id: impl Into<String>, conversation_id: Option<String>) -> Self {
        Self {
            agent_id: agent_id.into(),
            conversation_id,
            depth: 0,
            holds_private: false,
        }
    }
}

/// Why a `delegate` call made no Task. Each message is shown to the model and the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DelegateRefusal {
    UnknownCaller,
    UnknownTarget,
    NoGrant,
    SelfTarget,
    NoSharedSpace,
    TooDeep,
    PrivateContent,
    EmptyTitle,
    Host(String),
}

impl DelegateRefusal {
    pub fn message(&self) -> String {
        match self {
            Self::UnknownCaller => "This chat has no agent to delegate from.".into(),
            Self::UnknownTarget => "There's no agent with that id.".into(),
            Self::NoGrant => "This agent isn't allowed to delegate. Turn on the delegate tool in its Tool grants.".into(),
            Self::SelfTarget => "An agent can't delegate to itself.".into(),
            Self::NoSharedSpace => "That agent doesn't work in this Space.".into(),
            Self::TooDeep => "Delegation stops after two hand-offs.".into(),
            Self::PrivateContent => "This chat holds private content. Pick an agent with a Local provider.".into(),
            Self::EmptyTitle => "The task needs a title.".into(),
            Self::Host(e) => format!("Couldn't create the task: {e}"),
        }
    }
}

impl std::fmt::Display for DelegateRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl From<HostError> for DelegateRefusal {
    fn from(e: HostError) -> Self {
        Self::Host(e.to_string())
    }
}

/// Checks a call without writing anything. Returns the target agent when the call may go.
pub fn check(
    caller: &AgentRecord,
    target: &AgentRecord,
    ctx: &DelegateCaller,
    req: &DelegateRequest,
) -> Result<(), DelegateRefusal> {
    if !caller.has_grant(DELEGATE_TOOL) {
        return Err(DelegateRefusal::NoGrant);
    }
    if caller.id == target.id {
        return Err(DelegateRefusal::SelfTarget);
    }
    if ctx.depth >= MAX_DEPTH {
        return Err(DelegateRefusal::TooDeep);
    }
    if !(caller.works_in(&req.space_id) && target.works_in(&req.space_id)) {
        return Err(DelegateRefusal::NoSharedSpace);
    }
    if ctx.holds_private && !target.can_see_private {
        return Err(DelegateRefusal::PrivateContent);
    }
    if req.title.trim().is_empty() {
        return Err(DelegateRefusal::EmptyTitle);
    }
    Ok(())
}

/// Run the `delegate` tool: check every refusal, then create the Task. Returns its id.
///
/// The Task is an ordinary Task: Status To do, Agent = target, Conversation = the calling
/// chat. Effect class `Write` (#141 logs it and can undo it).
pub fn delegate(
    host: &dyn Host,
    ctx: &DelegateCaller,
    req: &DelegateRequest,
) -> Result<String, DelegateRefusal> {
    let caller = agent(host, &ctx.agent_id)?.ok_or(DelegateRefusal::UnknownCaller)?;
    let target = agent(host, &req.target_agent_id)?.ok_or(DelegateRefusal::UnknownTarget)?;
    check(&caller, &target, ctx, req)?;
    let mut props = BTreeMap::new();
    props.insert("title".into(), json!(req.title.trim()));
    if !req.body.trim().is_empty() {
        props.insert(PROP_DESCRIPTION.into(), json!(req.body.trim()));
    }
    props.insert(PROP_STATUS.into(), json!(STATUS_TODO));
    props.insert(PROP_AGENT.into(), json!([target.id]));
    if let Some(conv) = &ctx.conversation_id {
        props.insert(PROP_CONVERSATION.into(), json!([conv]));
    }
    Ok(host.create_object(&req.space_id, TASK_TYPE, props)?)
}

/// JSON input schema shared by the tool loop and the MCP server.
pub fn input_schema() -> central_plugin_sdk::serde_json::Value {
    json!({
        "type": "object",
        "properties": {
            "space_id": { "type": "string", "description": "Space the task goes in. Both agents must work there." },
            "target_agent_id": { "type": "string", "description": "Id of the Agent that does the task." },
            "title": { "type": "string" },
            "body": { "type": "string", "description": "What to do, in plain words." }
        },
        "required": ["space_id", "target_agent_id", "title"],
        "additionalProperties": false,
    })
}
